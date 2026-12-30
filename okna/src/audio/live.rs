use super::*;
use cpal::{
    Device, SampleFormat, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    sync::{Mutex, mpsc},
    time::{Duration, Instant},
};

pub struct Audio(mpsc::Sender<Value>);
impl Audio {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<Value>();
        std::thread::spawn(move || {
            let mut playing = true;
            let mut muted = HashSet::new();
            while let Ok(m) = rx.recv() {
                match s(&m["t"]) {
                    "sim" => playing = m["playing"] == true,
                    "mute" => set_mute(&mut muted, &m),
                    "notes" => {
                        if run(rx, m, playing, muted).is_err() {
                            eprintln!("Dźwięk niedostępny.");
                        }
                        break;
                    }
                    _ => (),
                }
            }
        });
        Self(tx)
    }
    pub fn send(&self, msg: Value) {
        let _ = self.0.send(msg);
    }
}
fn set_mute(muted: &mut HashSet<u64>, m: &Value) {
    let tab = id(&m["tab"]);
    if m["on"] == true {
        muted.insert(tab);
    } else {
        muted.remove(&tab);
    }
}
fn stream<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &Device,
    config: &StreamConfig,
    mix: Arc<Mutex<Mixer>>,
) -> Result<Stream> {
    let channels = config.channels as usize;
    Ok(device.build_output_stream(
        config,
        move |buf: &mut [T], _| {
            let mut mixer = mix.lock().unwrap();
            for frame in buf.chunks_exact_mut(channels) {
                let [l, r] = mixer.frame();
                if channels == 1 {
                    frame[0] = T::from_sample((l + r) * 0.5)
                } else {
                    frame[0] = T::from_sample(l);
                    frame[1] = T::from_sample(r);
                    frame[2..].fill(T::from_sample(0.));
                }
            }
        },
        |_| eprintln!("Przerwano odtwarzanie dźwięku."),
        None,
    )?)
}

fn run(rx: mpsc::Receiver<Value>, first: Value, playing: bool, muted: HashSet<u64>) -> Result<()> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("brak wyjścia")?;
    let output = device.default_output_config()?;
    let config = output.config();
    let rate = config.sample_rate as f64;
    let dir = Path::new(BANK);
    let mut bank = Bank::load(dir)?;
    let mix = Arc::new(Mutex::new(Mixer {
        playing,
        muted,
        volume: if playing { 1. } else { 0. },
        ..Mixer::new(rate)
    }));
    let mut bases = HashMap::new();
    let mut active = None;
    let mut idle = Instant::now();
    let mut wake = None;
    let mut next = Some(first);
    loop {
        // Bez nut i po wybrzmieniu pogłosu zwalniamy wyjście i śpimy na kanale.
        let msg = if let Some(first) = next.take() {
            Some(first)
        } else if let Some(timeout) = wake {
            match rx.recv_timeout(timeout) {
                Ok(m) => Some(m),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(_) => break,
            }
        } else {
            match rx.recv() {
                Ok(m) => Some(m),
                Err(_) => break,
            }
        };
        if active.is_none() {
            let mut mixer = mix.lock().unwrap();
            if mixer.playing {
                mixer.clock += (idle.elapsed().as_secs_f64() * rate) as i64;
            }
            idle = Instant::now();
        }
        if let Some(m) = msg {
            let tab = id(&m["tab"]);
            let mut notes = vec![];
            if m["t"] == "notes" {
                // Dekoder nigdy nie blokuje wątku karty.
                for n in list(&m["notes"]) {
                    if let Ok(v) = bank.voice(dir, n, rate, tab) {
                        notes.push(v)
                    }
                }
            }
            let mut mixer = mix.lock().unwrap();
            let now = mixer.clock;
            match s(&m["t"]) {
                "notes" => {
                    let t0 = (m["t0"].as_f64().unwrap_or_default().clamp(0., 86400.) * rate) as i64;
                    let base = bases
                        .entry((tab, id(&m["node"])))
                        .or_insert(now + (1.5 * rate) as i64 - t0);
                    if *base + t0 < now {
                        *base = now + (1.5 * rate) as i64 - t0
                    }
                    for v in &mut notes {
                        v.shift(*base + t0)
                    }
                    mixer.queue(notes)
                }
                "audio_stop" => {
                    bases.retain(|(k, _), _| *k != tab);
                    mixer.pending.retain(|v| v.tab != tab);
                    for v in mixer.voices.iter_mut().filter(|v| v.tab == tab) {
                        v.muted = true;
                        v.end = v.end.min(now + (rate * RELEASE) as i64);
                    }
                }
                "sim" => {
                    mixer.playing = m["playing"] == true;
                    if !mixer.playing && active.is_none() {
                        mixer.volume = 0.;
                    }
                }
                "mute" => {
                    set_mute(&mut mixer.muted, &m);
                    for v in mixer.voices.iter_mut().filter(|v| v.tab == tab) {
                        v.muted = m["on"] == true
                    }
                }
                _ => (),
            }
        }
        let mixer = mix.lock().unwrap();
        let mut busy = mixer.busy();
        wake = None;
        // Dłuższa pauza w partyturze: obudź sterownik tuż przed wejściem orkiestry.
        if busy
            && mixer.voices.is_empty()
            && mixer.tail <= mixer.clock
            && let Some(v) = mixer.pending.front()
        {
            let wait = (v.start - mixer.clock) as f64 / rate;
            if wait > 0.3 {
                busy = false;
                if mixer.playing {
                    wake = Some(Duration::from_secs_f64(wait - 0.15));
                }
            }
        }
        drop(mixer);
        if busy {
            wake = Some(Duration::from_millis(80));
        }
        if busy && active.is_none() {
            let out = match output.sample_format() {
                SampleFormat::F32 => stream::<f32>(&device, &config, mix.clone()),
                SampleFormat::I16 => stream::<i16>(&device, &config, mix.clone()),
                SampleFormat::U16 => stream::<u16>(&device, &config, mix.clone()),
                SampleFormat::I32 => stream::<i32>(&device, &config, mix.clone()),
                _ => return Err("format karty".into()),
            }?;
            out.play()?;
            active = Some(out);
        } else if !busy && active.take().is_some() {
            idle = Instant::now()
        }
    }
    Ok(())
}
