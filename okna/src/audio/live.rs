use super::*;
use cpal::{
    Device, SampleFormat, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

#[derive(Default, PartialEq)]
struct Status {
    tabs: HashSet<u64>,
    failed: bool,
}
#[derive(Clone)]
struct Feedback(Arc<Mutex<Status>>, eframe::egui::Context);
impl Feedback {
    fn update(&self, next: Status) {
        let mut state = self.0.lock().unwrap();
        if *state != next {
            *state = next;
            drop(state);
            self.1.request_repaint();
        }
    }
}
pub struct Audio(mpsc::Sender<Value>, Feedback);
impl Audio {
    pub fn new(ctx: &eframe::egui::Context) -> Self {
        let (tx, rx) = mpsc::channel::<Value>();
        let feedback = Feedback(Default::default(), ctx.clone());
        let ui = feedback.clone();
        std::thread::spawn(move || {
            let mut playing = true;
            let mut muted = HashSet::new();
            let mut gains = HashMap::new();
            while let Ok(m) = rx.recv() {
                match s(&m["t"]) {
                    "sim" => playing = m["playing"] == true,
                    "mute" => set_mute(&mut muted, &m),
                    "mix" => set_gains(&mut gains, &m),
                    "forget" => forget_tab(&mut muted, &mut gains, id(&m["tab"])),
                    "notes" => {
                        if let Err(e) = run(&rx, m, &mut playing, &mut muted, &mut gains, &ui) {
                            ui.update(Status {
                                failed: true,
                                ..Default::default()
                            });
                            eprintln!("Dźwięk niedostępny: {e}");
                        }
                    }
                    _ => (),
                }
            }
        });
        Self(tx, feedback)
    }
    pub fn failed(&self) -> bool {
        self.1.0.lock().unwrap().failed
    }
    pub fn playing(&self, tab: u64) -> bool {
        self.1.0.lock().unwrap().tabs.contains(&tab)
    }
    pub fn send(&self, msg: Value) {
        let _ = self.0.send(msg);
    }
    /// Zamknięcie karty usuwa też ustawienia, które mają przetrwać zwykłe audio_stop.
    pub fn forget(&self, tab: u64) {
        self.send(serde_json::json!({"t":"forget","tab":tab}));
    }
}
fn forget_tab(muted: &mut HashSet<u64>, gains: &mut HashMap<(u64, u64), Value>, tab: u64) {
    muted.remove(&tab);
    gains.retain(|(t, _), _| *t != tab);
}
fn set_mute(muted: &mut HashSet<u64>, m: &Value) {
    let tab = id(&m["tab"]);
    if m["on"] == true {
        muted.insert(tab);
    } else {
        muted.remove(&tab);
    }
}
fn set_gains(gains: &mut HashMap<(u64, u64), Value>, m: &Value) {
    let tab = id(&m["tab"]);
    if m["node"].is_null() {
        gains.retain(|(t, _), _| *t != tab);
    } else {
        gains.insert((tab, id(&m["node"])), m["gains"].clone());
    }
}
fn stream<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &Device,
    config: &StreamConfig,
    mix: Arc<Mutex<Mixer>>,
    broken: Arc<AtomicBool>,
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
        move |_| broken.store(true, Ordering::Relaxed),
        None,
    )?)
}

fn run(
    rx: &mpsc::Receiver<Value>,
    first: Value,
    playing: &mut bool,
    muted: &mut HashSet<u64>,
    gains: &mut HashMap<(u64, u64), Value>,
    ui: &Feedback,
) -> Result<()> {
    let broken = Arc::new(AtomicBool::new(false));
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("brak wyjścia")?;
    let output = device.default_output_config()?;
    let config = output.config();
    let rate = config.sample_rate as f64;
    let dir = Path::new(BANK);
    let mut bank = Bank::load(dir)?;
    let mix = Arc::new(Mutex::new(Mixer {
        playing: *playing,
        muted: muted.clone(),
        gains: gains.clone(),
        volume: if *playing { 1. } else { 0. },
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
        if broken.load(Ordering::Relaxed) {
            return Err("Przerwano odtwarzanie".into());
        }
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
                let hall = m["hall"].as_f64().unwrap_or_default().clamp(0., 1.) as f32;
                for n in list(&m["notes"]) {
                    if let Ok(mut v) = bank.voice(dir, n, rate, tab, hall) {
                        v.node = id(&m["node"]);
                        notes.push(v)
                    }
                }
            }
            let mut mixer = mix.lock().unwrap();
            let now = mixer.clock;
            match s(&m["t"]) {
                "notes" if m["t0"].is_null() => {
                    for v in &mut notes {
                        v.shift(now)
                    }
                    mixer.queue(notes)
                }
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
                "audio_stop" | "forget" => {
                    bases.retain(|(k, _), _| *k != tab);
                    mixer.pending.retain(|v| v.tab != tab);
                    for v in mixer.voices.iter_mut().filter(|v| v.tab == tab) {
                        v.muted = true;
                        v.end = v.end.min(now + (rate * RELEASE) as i64);
                    }
                    if m["t"] == "forget" {
                        forget_tab(muted, gains, tab);
                        let mixer = &mut *mixer;
                        forget_tab(&mut mixer.muted, &mut mixer.gains, tab);
                    }
                }
                "sim" => {
                    mixer.playing = m["playing"] == true;
                    *playing = mixer.playing;
                    if !mixer.playing && active.is_none() {
                        mixer.volume = 0.;
                    }
                }
                "mix" => {
                    set_gains(gains, &m);
                    mixer.mix(gains)
                }
                "mute" => {
                    set_mute(muted, &m);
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
        let tabs = mixer
            .voices
            .iter()
            .chain(&mixer.pending)
            .filter(|v| mixer.playing && !v.muted && v.start <= mixer.clock + (0.08 * rate) as i64)
            .map(|v| v.tab)
            .collect();
        drop(mixer);
        if busy {
            wake = Some(Duration::from_millis(80));
        }
        if busy && active.is_none() {
            let out = match output.sample_format() {
                SampleFormat::F32 => stream::<f32>(&device, &config, mix.clone(), broken.clone()),
                SampleFormat::I16 => stream::<i16>(&device, &config, mix.clone(), broken.clone()),
                SampleFormat::U16 => stream::<u16>(&device, &config, mix.clone(), broken.clone()),
                SampleFormat::I32 => stream::<i32>(&device, &config, mix.clone(), broken.clone()),
                _ => return Err("format karty".into()),
            }?;
            out.play()?;
            active = Some(out);
        } else if !busy && active.take().is_some() {
            idle = Instant::now()
        }
        ui.update(Status {
            tabs,
            failed: false,
        });
    }
    Ok(())
}

#[test]
fn closing_a_tab_discards_only_its_audio_settings() {
    let mut muted = HashSet::from([1, 2]);
    let mut gains = HashMap::from([((1, 3), 0.into()), ((1, 4), 2.into()), ((2, 3), 1.into())]);
    forget_tab(&mut muted, &mut gains, 1);
    assert_eq!(muted, HashSet::from([2]));
    assert_eq!(gains, HashMap::from([((2, 3), 1.into())]));
}
