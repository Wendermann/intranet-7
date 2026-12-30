use crate::{id, list, s};
use lewton::inside_ogg::OggStreamReader;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    path::Path,
    sync::Arc,
};

mod live;
pub use live::Audio;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const RELEASE: f64 = 0.10;
const TAIL: f64 = 0.65;
const BANK: &str = "dzwiek/bank";

struct Bank {
    index: Value,
    cache: HashMap<String, Arc<Vec<f32>>>,
}
fn number(v: &Value) -> Result<f64> {
    v.as_f64().ok_or_else(|| "oczekiwano liczby".into())
}
impl Bank {
    fn load(dir: &Path) -> Result<Self> {
        let index = serde_yaml::from_reader(File::open(dir.join("bank.yaml"))?)?;
        Ok(Self {
            index,
            cache: HashMap::new(),
        })
    }
    fn voice(&mut self, dir: &Path, n: &Value, rate: f64, tab: u64) -> Result<Voice> {
        let name = s(&n[2]);
        let pitch = number(&n[3])?.clamp(0., 127.);
        let entry = list(&self.index[name])
            .iter()
            .min_by(|a, b| {
                let distance = |v: &Value| (pitch - v["midi"].as_f64().unwrap_or_default()).abs();
                distance(a).total_cmp(&distance(b))
            })
            .ok_or_else(|| format!("nieznany instrument: {name}"))?;
        let key = s(&entry["plik"]);
        if !self.cache.contains_key(key) {
            let mut ogg = OggStreamReader::new(File::open(dir.join(key))?)?;
            if ogg.ident_hdr.audio_channels != 1 || ogg.ident_hdr.audio_sample_rate != 44100 {
                return Err("oczekiwano mono 44,1 kHz".into());
            }
            let mut data = Vec::new();
            while let Some(block) = ogg.read_dec_packet_itl()? {
                data.extend(block.into_iter().map(|x| x as f32 / 32768.));
            }
            if data.len() < 2 {
                return Err("pusta próbka".into());
            }
            self.cache.insert(key.into(), Arc::new(data));
        }
        let pan: f32 = match name {
            "skrzypce" | "skrzypce_spic" => -0.65,
            "skrzypce_solo" => -0.25,
            "altowki" => 0.18,
            "wiolonczele" | "wiolonczele_pizz" => 0.54,
            "kontrabas" => 0.7,
            "flet" => -0.17,
            "oboj" => 0.14,
            "rog" => -0.4,
            "harfa" => -0.76,
            "kotly" => 0.32,
            _ => 0.,
        };
        // Panorama nie powinna podbijać szczytu instrumentów na skrajach sceny.
        let level = number(&n[4])?.clamp(0., 1.) as f32 * 1.87 / (1. + pan.abs()).sqrt();
        let start = number(&n[0])?;
        let duration = number(&n[1])?;
        if !(0.0..=14400.).contains(&start) || !(0.0..=3600.).contains(&duration) {
            return Err("nieprawidłowy czas nuty".into());
        }
        Ok(Voice {
            tab,
            start: (start * rate) as i64,
            end: ((start + duration + RELEASE) * rate) as i64,
            step: 44100. / rate * 2f64.powf((pitch - number(&entry["midi"])?) / 12.),
            pcm: self.cache[key].clone(),
            level: [
                level * (0.5 - pan * 0.5).sqrt(),
                level * (0.5 + pan * 0.5).sqrt(),
            ],
            sustain: !matches!(
                name,
                "harfa" | "wiolonczele_pizz" | "skrzypce_spic" | "kotly"
            ),
            gain: 1.,
            muted: false,
        })
    }
}
struct Voice {
    tab: u64,
    start: i64,
    end: i64,
    step: f64,
    pcm: Arc<Vec<f32>>,
    level: [f32; 2],
    sustain: bool,
    gain: f32,
    muted: bool,
}
impl Voice {
    fn shift(&mut self, frames: i64) {
        self.start += frames;
        self.end += frames;
    }
    fn read(&self, x: f64) -> f32 {
        let i = x as usize;
        self.pcm[i] + (self.pcm[i + 1] - self.pcm[i]) * x.fract() as f32
    }
    fn sample(&mut self, clock: i64, rate: f64) -> f32 {
        let age = (clock - self.start) as f64;
        let mut x = age * self.step;
        let len = (self.pcm.len() - 1) as f64;
        let mut value;
        if self.sustain && (self.end - self.start) as f64 * self.step > len && x >= len * 0.65 {
            // Przenikanie końca pętli z początkiem stabilnego odcinka.
            x = len * 0.35 + (x - len * 0.35) % (len * 0.4);
            value = self.read(x);
            if x > len * 0.65 {
                let mix = ((x / len - 0.65) * 10.) as f32;
                value += (self.read(x - len * 0.4) - value) * mix;
            }
        } else if x < len {
            value = self.read(x)
        } else {
            return 0.;
        }
        self.gain = (self.gain + if self.muted { -0.003 } else { 0.003 }).clamp(0., 1.);
        let env = (age / (rate * 0.006))
            .min((self.end - clock) as f64 / (rate * RELEASE))
            .min(1.);
        value * self.gain * env as f32
    }
}

struct Mixer {
    rate: f64,
    clock: i64,
    pending: VecDeque<Voice>,
    voices: Vec<Voice>,
    muted: HashSet<u64>,
    delay: [Vec<f32>; 2],
    tail: i64,
    limit: f32,
    playing: bool,
    volume: f32,
}
impl Mixer {
    fn new(rate: f64) -> Self {
        Self {
            rate,
            clock: 0,
            pending: Default::default(),
            voices: vec![],
            muted: Default::default(),
            delay: [0.071, 0.089].map(|t| vec![0.; (rate * t) as usize]),
            tail: 0,
            limit: 1.,
            playing: true,
            volume: 1.,
        }
    }
    fn queue(&mut self, notes: Vec<Voice>) {
        self.pending.extend(notes);
        self.pending.make_contiguous().sort_by_key(|v| v.start);
    }
    fn busy(&self) -> bool {
        (self.playing || self.volume > 0.)
            && (!self.pending.is_empty() || !self.voices.is_empty() || self.clock < self.tail)
    }
    fn frame(&mut self) -> [f32; 2] {
        if !self.playing && self.volume == 0. {
            return [0.; 2];
        }
        self.volume = (self.volume + if self.playing { 0.003 } else { -0.003 }).clamp(0., 1.);
        while self.pending.front().is_some_and(|v| v.start <= self.clock) {
            let mut v = self.pending.pop_front().unwrap();
            v.muted = self.muted.contains(&v.tab);
            if v.muted {
                v.gain = 0.;
            }
            self.voices.push(v);
        }
        let mut out = [0.; 2];
        self.voices.retain_mut(|v| {
            if v.end <= self.clock {
                return false;
            }
            let x = v.sample(self.clock, self.rate);
            for i in 0..2 {
                out[i] += x * v.level[i]
            }
            true
        });
        if !self.voices.is_empty() {
            self.tail = self.clock + (TAIL * self.rate) as i64
        }
        for (i, line) in self.delay.iter_mut().enumerate() {
            let slot = self.clock as usize % line.len();
            let echo = line[slot];
            line[slot] = out[i] + echo * 0.32;
            out[i] += echo * 0.14;
        }
        let peak = out[0].abs().max(out[1].abs());
        // Szybki atak, powrót proporcjonalny do wzmocnienia (6 dB/s).
        self.limit = (self.limit * (1. + 0.69 / self.rate as f32)).min(0.96 / peak.max(0.96));
        self.clock += 1;
        out.map(|v| v * self.limit * self.volume)
    }
}

// Lista nut, pojedynczy takt lub lista taktów z pozycjami t0.
pub fn render(input: &str, output: &str) -> Result<()> {
    let dir = Path::new(BANK);
    let mut bank = Bank::load(dir)?;
    let rate = 44100.;
    let score: Value = serde_yaml::from_reader(File::open(input)?)?;
    let bars = if score[0].is_object() {
        list(&score)
    } else {
        std::slice::from_ref(&score)
    };
    let mut notes = vec![];
    for bar in bars {
        let offset = bar["t0"].as_f64().unwrap_or_default();
        if !(0.0..=14400.).contains(&offset) {
            return Err("nieprawidłowy czas taktu".into());
        }
        for n in list(if bar.is_object() { &bar["notes"] } else { bar }) {
            let mut v = bank.voice(dir, n, rate, 0)?;
            v.shift((rate * offset) as i64);
            notes.push(v);
        }
    }
    if notes.is_empty() {
        return Err("brak nut".into());
    }
    let mut mix = Mixer::new(rate);
    mix.queue(notes);
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: rate as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(output, spec)?;
    while mix.busy() {
        for x in mix.frame() {
            writer.write_sample((x * 32767.) as i16)?
        }
    }
    writer.finalize()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn cents(pcm: &[f32], pitch: f64, drum: bool) -> i32 {
        let score = |c: i32| {
            let f = 440. * 2f64.powf((pitch - 69. + c as f64 / 100.) / 12.);
            if drum {
                let k = 2. * (std::f64::consts::TAU * f / 44100.).cos();
                let (mut a, mut b) = (0., 0.);
                for (i, &x) in pcm.iter().enumerate() {
                    let w = 1. - (std::f64::consts::TAU * i as f64 / pcm.len() as f64).cos();
                    (a, b) = (x as f64 * w + k * a - b, a);
                }
                return a * a + b * b - k * a * b;
            }
            let lag = 44100. / f;
            let j = lag as usize;
            let mut diff = 0.;
            for i in (3000..pcm.len() - 1200).step_by(3) {
                let x = pcm[i + j] + (pcm[i + j + 1] - pcm[i + j]) * lag.fract() as f32;
                diff += ((x - pcm[i]) as f64).powi(2);
            }
            -diff
        };
        (-100..=100)
            .map(|c| (c, score(c)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap()
            .0
    }
    #[test]
    fn orchestra() {
        let dir = Path::new("../dzwiek/bank");
        let mut bank = Bank::load(dir).unwrap();
        let mut errors = vec![];
        for (name, entries) in bank.index.clone().as_object().unwrap() {
            let rows = list(entries);
            let pitch = number(&rows[rows.len() / 2]["midi"]).unwrap().round() + 1.;
            let drum = name == "kotly";
            let duration = if drum { 2.2 } else { 0.8 };
            let n = json!([0, duration, name, pitch, 1]);
            let mut mix = Mixer::new(44100.);
            mix.queue(vec![bank.voice(dir, &n, mix.rate, 1).unwrap()]);
            let pcm: Vec<_> = (0..(duration * mix.rate) as usize)
                .map(|_| mix.frame()[0])
                .collect();
            let delta = cents(&pcm, pitch, drum);
            assert!(pcm.iter().any(|v| v.abs() > 0.01));
            if delta.abs() > 15 {
                errors.push((name.clone(), delta))
            }
        }
        assert!(errors.is_empty(), "{errors:?}");
    }
    #[test]
    fn solo_and_mute() {
        let dir = Path::new("../dzwiek/bank");
        let mut bank = Bank::load(dir).unwrap();
        let mut mix = Mixer::new(44100.);
        let n = json!([0, 0.65, "flet", 60, 1]);
        mix.muted.insert(1);
        mix.queue(vec![bank.voice(dir, &n, mix.rate, 1).unwrap()]);
        for _ in 0..40000 {
            assert_eq!(mix.frame(), [0.; 2]);
        }
        let mut solo = bank.voice(dir, &n, mix.rate, 2).unwrap();
        solo.shift(mix.clock);
        mix.queue(vec![solo]);
        let peak = (0..40000)
            .flat_map(|_| mix.frame())
            .map(f32::abs)
            .fold(0., f32::max);
        let db = 20. * peak.log10();
        assert!((-7. ..-5.).contains(&db), "{db} dBFS");
    }
    #[test]
    fn ensemble_headroom() {
        let dir = Path::new("../dzwiek/bank");
        let mut bank = Bank::load(dir).unwrap();
        let mut mix = Mixer::new(44100.);
        for (name, entries) in bank.index.clone().as_object().unwrap() {
            let rows = list(entries);
            let pitch = &rows[rows.len() / 2]["midi"];
            let note = json!([0, 1, name, pitch, 1]);
            mix.queue(vec![bank.voice(dir, &note, mix.rate, 1).unwrap()]);
        }
        let mut minimum = 1.0_f32;
        while mix.busy() {
            let previous = mix.limit;
            assert!(mix.frame().iter().all(|x| x.abs() <= 0.961));
            // Powrót nie szybszy niż 6,1 dB/s, także między szczytami.
            assert!(mix.limit <= previous * 1.000016);
            minimum = minimum.min(mix.limit);
        }
        assert!(minimum < 1.);
    }
    #[test]
    fn limiter_and_pause() {
        let dir = Path::new("../dzwiek/bank");
        let mut bank = Bank::load(dir).unwrap();
        let mut mix = Mixer::new(44100.);
        mix.queue(
            (0..40)
                .map(|_| {
                    bank.voice(dir, &json!([0, 1, "flet", 72, 1]), 44100., 1)
                        .unwrap()
                })
                .collect(),
        );
        for _ in 0..12000 {
            assert!(mix.frame().iter().all(|x| x.abs() < 0.961))
        }
        assert!(mix.limit < 1.);
        mix.playing = false;
        for _ in 0..500 {
            mix.frame();
        }
        let time = mix.clock;
        assert_eq!(mix.frame(), [0.; 2]);
        assert_eq!(mix.clock, time);
        assert!(!mix.busy());
        mix.playing = true;
        assert!(mix.busy());
    }
}
