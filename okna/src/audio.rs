use crate::{id, list, s};
use lewton::inside_ogg::OggStreamReader;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    path::Path,
    sync::Arc,
};

mod hall;
mod live;
use hall::Hall;
pub use live::Audio;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const RELEASE: f64 = 0.10;
const TAIL: f64 = 0.65;
const BANK: &str = "dzwiek/bank";

/// Nagranie jednego dźwięku. `start` omija ciszę przed smyczkiem, `body` to miejsce,
/// w którym dźwięk już brzmi: od niego zaczyna się nuta legato.
struct Sample {
    pcm: Vec<f32>,
    start: f64,
    body: f64,
}
impl Sample {
    fn new(pcm: Vec<f32>) -> Self {
        const STEP: usize = 220;
        let power: Vec<_> = pcm.chunks(STEP).map(|c| c.iter().map(|x| x * x).sum::<f32>()).collect();
        let smooth: Vec<_> = power.windows(4).map(|w| w.iter().sum::<f32>()).collect();
        let top = smooth.iter().take(200).fold(0_f32, |a, b| a.max(*b));
        let first = |part: f32| smooth.iter().position(|e| *e > top * part).unwrap_or(0) * STEP;
        Self { start: first(0.08).saturating_sub(STEP) as f64, body: first(0.45) as f64, pcm }
    }
}
struct Bank {
    index: Value,
    cache: HashMap<String, Arc<Sample>>,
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
    fn voice(&mut self, dir: &Path, n: &Value, rate: f64, tab: u64, hall: f32) -> Result<Voice> {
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
            self.cache.insert(key.into(), Arc::new(Sample::new(data)));
        }
        // Panorama i oddalenie od słuchacza (im dalej, tym więcej sali).
        let (pan, far): (f32, f32) = match name {
            "skrzypce" | "skrzypce_spic" => (-0.65, 0.8),
            "skrzypce_solo" => (-0.25, 0.55),
            "altowki" => (0.18, 0.9),
            "wiolonczele" | "wiolonczele_pizz" => (0.54, 0.8),
            "kontrabas" => (0.7, 0.7),
            "flet" => (-0.17, 1.1),
            "oboj" => (0.14, 1.1),
            "rog" => (-0.4, 1.5),
            "harfa" => (-0.76, 1.),
            "kotly" => (0.32, 1.3),
            _ => (0., 1.),
        };
        // Panorama nie powinna podbijać szczytu instrumentów na skrajach sceny.
        let level = 1.87 / (1. + pan.abs()).sqrt();
        let loud = number(&n[4])?.clamp(0., 1.) as f32;
        let last = n[6].as_f64().map_or(loud, |x| x.clamp(0., 1.) as f32);
        let soft = n[5].as_f64().unwrap_or(0.).clamp(0., 5.);
        // Barwa: im ciszej grany dźwięk, tym mniej wysokich składowych.
        let cut = n[7].as_f64().map_or(1., |x| {
            let hz = 400. * 45f64.powf(x.clamp(0., 1.));
            1. - (-std::f64::consts::TAU * hz / rate).exp()
        });
        let start = number(&n[0])?;
        let duration = number(&n[1])?;
        if !(0.0..=14400.).contains(&start) || !(0.0..=3600.).contains(&duration) {
            return Err("nieprawidłowy czas nuty".into());
        }
        let pcm = self.cache[key].clone();
        Ok(Voice {
            tab,
            node: 0,
            name: name.into(),
            start: (start * rate) as i64,
            end: ((start + duration + RELEASE) * rate) as i64,
            step: 44100. / rate * 2f64.powf((pitch - number(&entry["midi"])?) / 12.),
            skip: if soft > 0. { pcm.body } else { pcm.start },
            pcm,
            rise: rate * soft.max(0.006),
            loud: [loud, last - loud],
            cut: cut as f32,
            low: 0.,
            hall: hall * far,
            level: [
                level * (0.5 - pan * 0.5).sqrt(),
                level * (0.5 + pan * 0.5).sqrt(),
            ],
            sustain: !matches!(
                name,
                "harfa" | "wiolonczele_pizz" | "skrzypce_spic" | "kotly"
            ),
            gain: 1.,
            aim: 1.,
            muted: false,
        })
    }
}
struct Voice {
    tab: u64,
    node: u64,
    name: String,
    start: i64,
    end: i64,
    step: f64,
    pcm: Arc<Sample>,
    skip: f64,
    rise: f64,
    /// Głośność na początku i jej zmiana do końca nuty.
    loud: [f32; 2],
    cut: f32,
    low: f32,
    hall: f32,
    level: [f32; 2],
    sustain: bool,
    gain: f32,
    aim: f32,
    muted: bool,
}
impl Voice {
    fn shift(&mut self, frames: i64) {
        self.start += frames;
        self.end += frames;
    }
    fn read(&self, x: f64) -> f32 {
        let i = x as usize;
        self.pcm.pcm[i] + (self.pcm.pcm[i + 1] - self.pcm.pcm[i]) * x.fract() as f32
    }
    fn sample(&mut self, clock: i64, rate: f64) -> f32 {
        let age = (clock - self.start) as f64;
        let mut x = self.skip + age * self.step;
        let len = (self.pcm.pcm.len() - 1) as f64;
        let mut value;
        if self.sustain && self.skip + (self.end - self.start) as f64 * self.step > len && x >= len * 0.65 {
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
        let aim = if self.muted { 0. } else { self.aim };
        self.gain += (aim - self.gain).clamp(-0.003, 0.003);
        let env = (age / self.rise)
            .min((self.end - clock) as f64 / (rate * RELEASE))
            .min(1.);
        self.low += (value - self.low) * self.cut;
        let loud = self.loud[0] + self.loud[1] * (age / (self.end - self.start) as f64) as f32;
        self.low * loud * self.gain * env as f32
    }
}

struct Mixer {
    rate: f64,
    clock: i64,
    pending: VecDeque<Voice>,
    voices: Vec<Voice>,
    muted: HashSet<u64>,
    /// Głośność ustawiona przez stronę dla elementu i jego instrumentów (`*` = wszystkie).
    gains: HashMap<(u64, u64), Value>,
    delay: [Vec<f32>; 2],
    hall: Hall,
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
            gains: Default::default(),
            hall: Hall::new(rate),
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
    fn aim(&self, v: &Voice) -> f32 {
        let part = |key: &str| {
            let gains = self.gains.get(&(v.tab, v.node));
            gains.and_then(|g| g[key].as_f64()).map_or(1., |x| x.clamp(0., 4.) as f32)
        };
        part("*") * part(&v.name)
    }
    fn mix(&mut self, gains: &HashMap<(u64, u64), Value>) {
        self.gains = gains.clone();
        let aims: Vec<_> = self.voices.iter().map(|v| self.aim(v)).collect();
        self.voices.iter_mut().zip(aims).for_each(|(v, aim)| v.aim = aim);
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
            v.aim = self.aim(&v);
            v.gain = if v.muted { 0. } else { v.aim };
            self.voices.push(v);
        }
        let mut out = [0.; 2];
        let mut far = [0.; 2];
        self.voices.retain_mut(|v| {
            if v.end <= self.clock {
                return false;
            }
            let x = v.sample(self.clock, self.rate);
            for i in 0..2 {
                out[i] += x * v.level[i];
                far[i] += x * v.level[i] * v.hall;
            }
            true
        });
        if !self.voices.is_empty() {
            let tail = if self.voices.iter().any(|v| v.hall > 0.) { hall::TAIL } else { TAIL };
            self.tail = self.tail.max(self.clock + (tail * self.rate) as i64)
        }
        let room = self.hall.frame(far);
        for (i, line) in self.delay.iter_mut().enumerate() {
            let slot = self.clock as usize % line.len();
            let echo = line[slot];
            line[slot] = out[i] + echo * 0.32;
            out[i] += echo * 0.14 + room[i];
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
        let hall = bar["hall"].as_f64().unwrap_or_default().clamp(0., 1.) as f32;
        if !(0.0..=14400.).contains(&offset) {
            return Err("nieprawidłowy czas taktu".into());
        }
        for n in list(if bar.is_object() { &bar["notes"] } else { bar }) {
            let mut v = bank.voice(dir, n, rate, 0, hall)?;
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
            mix.queue(vec![bank.voice(dir, &n, mix.rate, 1, 0.).unwrap()]);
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
        mix.queue(vec![bank.voice(dir, &n, mix.rate, 1, 0.).unwrap()]);
        for _ in 0..40000 {
            assert_eq!(mix.frame(), [0.; 2]);
        }
        let mut solo = bank.voice(dir, &n, mix.rate, 2, 0.).unwrap();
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
            mix.queue(vec![bank.voice(dir, &note, mix.rate, 1, 0.).unwrap()]);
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
    fn swell_tone_and_live_mix() {
        let dir = Path::new("../dzwiek/bank");
        let mut bank = Bank::load(dir).unwrap();
        let mut power = |note: Value, gains: Option<Value>, from: usize| {
            let mut mix = Mixer::new(44100.);
            mix.queue(vec![bank.voice(dir, &note, mix.rate, 1, 0.).unwrap()]);
            for _ in 0..from {
                mix.frame();
            }
            if let Some(gains) = gains {
                mix.mix(&HashMap::from([((1, 0), gains)]));
                for _ in 0..2000 {
                    mix.frame();
                }
            }
            (0..8000).map(|_| mix.frame()[1].powi(2)).sum::<f32>()
        };
        let flat = json!([0, 2, "altowki", 62, 0.5]);
        let plain = power(flat.clone(), None, 60000);
        // Narastanie w trakcie nuty, ciemniejsza barwa i głośność zmieniana na żywo.
        assert!(power(json!([0, 2, "altowki", 62, 0.1, 0.05, 0.5]), None, 60000) > 0.3 * plain);
        assert!(power(json!([0, 2, "altowki", 62, 0.1, 0.05, 0.5]), None, 4000) < 0.15 * plain);
        assert!(power(json!([0, 2, "altowki", 62, 0.5, null, null, 0.1]), None, 60000) < 0.8 * plain);
        assert!(power(flat.clone(), Some(json!({"altowki":0.5})), 58000) < 0.3 * plain);
        assert!(power(flat.clone(), Some(json!({"*":0.0})), 58000) < 0.05 * plain);
        assert!(power(flat, Some(json!({"flet":0.0})), 58000) > 0.8 * plain);
    }
    #[test]
    fn limiter_and_pause() {
        let dir = Path::new("../dzwiek/bank");
        let mut bank = Bank::load(dir).unwrap();
        let mut mix = Mixer::new(44100.);
        mix.queue(
            (0..40)
                .map(|_| {
                    bank.voice(dir, &json!([0, 1, "flet", 72, 1]), 44100., 1, 0.)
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
