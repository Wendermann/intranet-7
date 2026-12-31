use eframe::egui::*;
#[path = "browser/address.rs"]
mod address;
#[path = "browser/input.rs"]
mod input;
use address::{Address, visible};
use okna::{Client, id, list, page::Page, s};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};
#[path = "browser/chrome.rs"]
mod chrome;
#[path = "browser/inspector.rs"]
mod inspector;
#[path = "browser/preamble.rs"]
mod preamble;
#[path = "browser/search.rs"]
mod search;
#[path = "browser/start.rs"]
mod start;
use Color32 as C;
use inspector::Inspector;
const BLUE: C = C::from_rgb(23, 111, 222);
const TEXT: C = C::from_rgb(39, 49, 70);
const MUTED: C = C::from_rgb(89, 101, 123);

#[derive(Default)]
struct Options {
    device: Option<String>,
    url: Option<String>,
    shot: Option<String>,
    /// Chwile zrzutów. Kilka chwil daje kolejne pliki `-1`, `-2`…
    after: VecDeque<f32>,
    shots: usize,
    trace: Option<std::fs::File>,
    size: Option<Vec2>,
    script: VecDeque<(f32, Vec<Event>)>,
    inspector: bool,
    typing: Option<String>,
}
fn point(arg: &str) -> Pos2 {
    let (x, y) = arg.split_once(',').expect("X,Y");
    pos2(x.parse().unwrap(), y.parse().unwrap())
}
fn button(pos: Pos2, pressed: bool) -> Vec<Event> {
    let modifiers = Modifiers::NONE;
    vec![Event::PointerMoved(pos), Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers }]
}
/// Dwa palce na płytce: małe kroki w punktach, bez wygładzania po stronie okna.
fn fingers(delta: Vec2) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase: TouchPhase::Move,
        source: MouseWheelSource::Trackpad,
        modifiers: Modifiers::NONE,
    }
}
fn enter(pressed: bool) -> Event {
    Event::Key { key: Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }
}
impl Options {
    fn parse() -> Self {
        let mut o = Self { after: [2.].into(), ..Default::default() };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            let mut next = || args.next().expect("brak argumentu");
            match arg.as_str() {
                "--device" => o.device = Some(next()),
                "--url" => o.url = Some(next()),
                "--type" => o.typing = Some(next()),
                "--shot" => o.shot = Some(next()),
                "--after" => {
                    o.after = next().split(',').map(|t| t.parse().expect("oczekiwano sekund")).collect();
                    o.shots = if o.after.len() > 1 { 1 } else { 0 };
                }
                "--trace" => o.trace = std::fs::File::create(next()).ok(),
                "--key" => {
                    let arg = next();
                    let (key, span) = arg.split_once('@').expect("KLAWISZ@OD:DO");
                    let key = Key::from_name(key).expect("nieznany klawisz");
                    let (start, end) = span.split_once(':').expect("OD:DO");
                    for (at, pressed) in [(start, true), (end, false)] {
                        o.script.push_back((at.parse().unwrap(), vec![Event::Key {
                            key, physical_key: Some(key), pressed, repeat: false, modifiers: Modifiers::NONE,
                        }]));
                    }
                }
                "--look" => {
                    let arg = next();
                    let (xy, t) = arg.split_once('@').expect("DX,DY@SEKUNDY");
                    o.script.push_back((t.parse().unwrap(), vec![Event::MouseMoved(point(xy).to_vec2())]));
                }
                "--inspector" => o.inspector = true,
                "--click" => {
                    let arg = next();
                    let (xy, t) = arg.split_once('@').expect("X,Y@SEKUNDY");
                    let t = t.parse().unwrap();
                    o.script.push_back((t, button(point(xy), true)));
                    o.script.push_back((t + 0.04, button(point(xy), false)));
                }
                "--drag" => {
                    let arg = next();
                    let (path, t) = arg.split_once('@').expect("X,Y:X,Y@SEKUNDY");
                    let (a, b) = path.split_once(':').expect("X,Y:X,Y");
                    let (a, b, t) = (point(a), point(b), t.parse::<f32>().unwrap());
                    o.script.push_back((t, button(a, true)));
                    for i in 1..=10 {
                        let k = i as f32 / 10.;
                        o.script.push_back((t + k * 0.4, vec![Event::PointerMoved(a + (b - a) * k)]));
                    }
                    o.script.push_back((t + 0.6, button(b, false)));
                }
                "--wheel" => {
                    let arg = next();
                    let (path, t) = arg.split_once('@').expect("X,Y:DX,DY@SEKUNDY");
                    let (at, by) = path.split_once(':').expect("X,Y:DX,DY");
                    let (at, by, t) = (point(at), point(by).to_vec2(), t.parse::<f32>().unwrap());
                    for i in 0..40 {
                        o.script.push_back((t + i as f32 * 0.016, vec![Event::PointerMoved(at), fingers(by / 40.)]));
                    }
                }
                "--write" => {
                    let arg = next();
                    let (text, t) = arg.rsplit_once('@').expect("TEKST@SEKUNDY");
                    let mut events = vec![Event::Text(text.trim_end_matches("\\n").into())];
                    if text.ends_with("\\n") {
                        events.extend([enter(true), enter(false)]);
                    }
                    o.script.push_back((t.parse().unwrap(), events));
                }
                "--size" => o.size = Some(point(&next()).to_vec2()),
                _ => {
                    eprintln!(
                        "przegladarka [--device ID] [--url URL] [--inspector] [--shot PLIK.png --after SEKUNDY,…] [--trace PLIK] [--size W,H] [--click X,Y@SEKUNDY] [--drag X,Y:X,Y@SEKUNDY] [--wheel X,Y:DX,DY@SEKUNDY] [--write TEKST@SEKUNDY]"
                    );
                    std::process::exit(2)
                }
            }
        }
        o.script.make_contiguous().sort_by(|a, b| a.0.total_cmp(&b.0));
        o
    }
}
#[derive(Default)]
struct Tab {
    preview: Option<preamble::Preamble>,
    results: Value,
    page: Page,
    tools: Inspector,
    muted: bool,
    audible_until: Option<Instant>,
    questions: VecDeque<Value>,
    prompt: Option<String>,
}
struct App {
    client: Client,
    audio: okna::audio::Audio,
    opts: Options,
    start: Instant,
    active: u64,
    states: Value,
    tabs: HashMap<u64, Tab>,
    devices: Value,
    library: Value,
    sidebar: bool,
    focus: bool,
    address: Address,
    suggestions: search::Suggestions,
    raw: String,
    disconnected: bool,
    restore: Value,
    restore_muted: bool,
    playing: bool,
    /// Zegar partytury w sekundach: staje razem z symulacją.
    clock: f64,
    frame: Instant,
    hidden: bool,
    locked: Option<u64>,
    focused: bool,
}
impl App {
    fn new(ctx: &Context, mut opts: Options) -> Self {
        okna::theme(ctx);
        let client = Client::connect(ctx, "browser", opts.device.take());
        Self {
            client,
            audio: okna::audio::Audio::new(ctx),
            opts,
            start: Instant::now(),
            active: 0,
            states: Value::Null,
            tabs: HashMap::new(),
            devices: Value::Null,
            library: Value::Null,
            sidebar: false,
            focus: false,
            address: Address::default(),
            suggestions: Default::default(),
            raw: String::new(),
            disconnected: false,
            restore: Value::Null,
            restore_muted: false,
            playing: true,
            clock: 0.,
            frame: Instant::now(),
            hidden: false,
            locked: None,
            focused: true,
        }
    }
    fn current(&self) -> &Value {
        list(&self.states).iter().find(|x| id(&x["id"]) == self.active).unwrap_or(&Value::Null)
    }
    fn command(&self, t: &str) {
        self.client.send(json!({"t":t,"tab":self.active}))
    }
    fn reload(&self, hard: bool) {
        self.client.send(json!({"t":"reload","tab":self.active,"hard":hard}))
    }
    fn navigate(&self, url: &str) {
        self.client.send(json!({"t":"navigate","tab":self.active,"url":url}))
    }
    fn receive(&mut self, ctx: &Context, msg: Value) {
        let key = id(&msg["tab"]);
        match s(&msg["t"]) {
            "pointer_lock" if key == self.active => {
                self.pointer_lock(ctx, msg["node"].as_u64().map(|_| key));
            }
            "devices" => self.devices = msg["devices"].clone(),
            "library" => self.library = msg,
            "sim" => {
                self.playing = msg["playing"] == true;
                self.audio.send(msg);
            }
            "notes" => {
                if let Some(tab) = self.tabs.get_mut(&key) {
                    tab.page.view.scores.receive(&msg);
                }
                self.audio.send(msg)
            }
            "mix" => self.audio.send(msg),
            "audio_stop" => {
                if let Some(tab) = self.tabs.get_mut(&key) {
                    tab.audible_until = None;
                    tab.page.view.scores.clear();
                }
                self.audio.send(msg)
            }
            "disconnected" => {
                self.pointer_lock(ctx, None);
                if !self.disconnected {
                    let url = s(&self.current()["url"]).to_owned();
                    self.restore = self.current()["target"].clone();
                    self.restore_muted = self.tabs.get(&self.active).is_some_and(|tab| tab.muted);
                    self.opts.device = self.current()["device"].as_str().map(str::to_owned);
                    if !url.is_empty() {
                        self.opts.url = Some(url);
                    }
                    for &tab in self.tabs.keys() {
                        self.audio.forget(tab);
                    }
                    self.tabs.clear();
                    self.states = Value::Null;
                    self.active = 0;
                    self.disconnected = true;
                    self.hidden = false;
                }
            }
            "suggestions" if key == self.active && msg["query"] == self.address.original => {
                self.suggestions.items = msg["results"].clone();
            }
            "tabs" => {
                self.disconnected = false;
                let prev = self.active;
                self.active = id(&msg["active"]);
                if prev != self.active {
                    self.pointer_lock(ctx, None);
                }
                let previous = std::mem::replace(&mut self.states, msg["tabs"].clone());
                self.tabs.retain(|k, _| {
                    let open = list(&self.states).iter().any(|x| id(&x["id"]) == *k);
                    if !open {
                        self.audio.forget(*k);
                    }
                    open
                });
                for x in list(&self.states) {
                    let tab = self.tabs.entry(id(&x["id"])).or_default();
                    let old = list(&previous).iter().find(|p| p["id"] == x["id"]);
                    if matches!(s(&x["state"]), "resolving" | "start" | "error" | "dried") {
                        tab.preview = None;
                    }
                    // audio_stop może pochodzić z Ruby bez nawigacji.
                    if matches!(s(&x["state"]), "resolving" | "start" | "error")
                        && old.is_some_and(|p| p["state"] != x["state"] || p["url"] != x["url"])
                    {
                        tab.questions.clear();
                        tab.prompt = None;
                        tab.page = Page::default();
                        tab.page.view.scores.now = self.clock;
                        self.audio.send(json!({"t":"mix","tab":x["id"],"node":null}));
                        tab.tools.reset();
                    }
                }
                let url = self.current()["display"]
                    .as_str()
                    .unwrap_or_else(|| s(&self.current()["url"]))
                    .to_owned();
                if prev != self.active || self.raw != url {
                    self.raw = url;
                    self.address.set(&self.raw);
                    self.suggestions = Default::default();
                }
                if self.opts.typing.is_some() {
                    self.focus = true;
                }
                if let Some(device) = self.opts.device.take()
                    && self.current()["device"] != device
                {
                    self.client.send(json!({"t":"set_device","tab":self.active,"device":device}));
                }
                if let Some(url) = self.opts.url.take() {
                    if std::mem::take(&mut self.restore_muted) {
                        self.tabs.get_mut(&self.active).unwrap().muted = true;
                        self.audio.send(json!({"t":"mute","tab":self.active,"on":true}));
                    }
                    if self.restore.is_null() {
                        self.navigate(&url)
                    } else {
                        self.client.send(
                            json!({"t":"restore","tab":self.active,"url":url,"target":self.restore.take()}),
                        )
                    }
                }
            }
            _ => {
                let Some(tab) = self.tabs.get_mut(&key) else {
                    return;
                };
                match s(&msg["t"]) {
                    "preamble" => tab.preamble(ctx, &self.client, msg),
                    "dom" => {
                        tab.page.receive(ctx, &self.client, &msg);
                        if msg["reveal"] == true {
                            tab.reveal();
                        }
                    }
                    "search" => tab.results = msg,
                    "ask" => tab.questions.push_back(msg),
                    "console" | "doc" | "sources" => tab.tools.receive(msg),
                    _ => tab.page.receive(ctx, &self.client, &msg),
                }
            }
        }
    }
    fn shortcuts(&mut self, ctx: &Context) {
        let key = |modifiers, key| ctx.input_mut(|i| i.consume_key(modifiers, key));
        if key(Modifiers::CTRL | Modifiers::SHIFT, Key::R) {
            self.reload(true);
        } else if key(Modifiers::CTRL, Key::R) {
            self.reload(false);
        }
        for (k, cmd) in [(Key::T, "new_tab"), (Key::W, "close_tab")] {
            if key(Modifiers::CTRL, k) {
                self.command(cmd)
            }
        }
        if key(Modifiers::CTRL, Key::L) {
            self.focus = true
        }
        if key(Modifiers::ALT, Key::ArrowLeft) {
            self.command("back")
        }
        if key(Modifiers::ALT, Key::ArrowRight) {
            self.command("forward")
        }
        if key(Modifiers::NONE, Key::F12) {
            self.opts.inspector ^= true
        }
    }
    fn content(&mut self, ui: &mut Ui, state: &Value) {
        let status = s(&state["status"]);
        let tab = self.tabs.get_mut(&self.active).unwrap();
        if tab.show_preview(ui, &self.client, self.active, self.playing) {
            return;
        }
        match s(&state["state"]) {
            "start" => self.home(ui),
            "search" => {
                if let Some(url) = search::results(ui, &tab.results) {
                    self.navigate(&url);
                }
            }
            "streaming" | "dried" if !tab.page.root.is_null() => {
                tab.page.view.selected =
                    if self.opts.inspector && tab.tools.section == 0 { tab.tools.selected } else { 0 };
                tab.page.show(ui, &self.client, self.active, self.locked.is_some() || !tab.questions.is_empty());
            }
            other => {
                ui.add_space(ui.available_height() * 0.33);
                ui.vertical_centered(|ui| {
                    if other == "error" || other == "dried" {
                        ui.label(RichText::new("⚠").size(42.).color(C::from_rgb(195, 85, 34)));
                        ui.label(RichText::new(status).size(23.));
                        ui.label("Sprawdź adres i połączenie urządzenia w Tracerze albo wróć do poprzedniej strony.");
                        if state["secure"] == "bad" {
                            ui.label(visible(s(&state["cert"]["note"])));
                            if ui.button("Kontynuuj mimo ryzyka").clicked() {
                                self.command("continue_insecure")
                            }
                            if ui.button("Wróć").clicked() {
                                self.command("back")
                            }
                        } else if ui.button("Spróbuj ponownie").clicked() {
                            self.command("reload")
                        }
                    } else {
                        ui.spinner();
                        ui.label(status);
                    }
                });
            }
        }
    }
}
impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let elapsed = self.start.elapsed().as_secs_f32();
        if elapsed > 0.4
            && ctx.memory(|m| m.has_focus(Id::unique("url")))
            && let Some(text) = self.opts.typing.take()
        {
            input.events.push(Event::Text(text));
        }
        // Po jednym kroku na klatkę, żeby przeciąganie przeszło przez wszystkie położenia.
        if self.opts.script.front().is_some_and(|x| elapsed >= x.0) {
            input.events.extend(self.opts.script.pop_front().unwrap().1);
        }
        // Podczas blokady surowe przesunięcia trafiają do strony. Ukryty kursor
        // nie może kliknąć belki okna, nawet gdy X11 dosunie go do krawędzi.
        if self.locked.is_some() {
            input.events.retain(|e| !matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. }));
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let began = self.start.elapsed().as_secs_f32();
        let ctx = ui.ctx().clone();
        let minimized = ctx.input(|i| i.viewport().minimized == Some(true));
        let hidden = minimized || ctx.input(|i| i.viewport().occluded == Some(true));
        if self.hidden != hidden {
            self.hidden = hidden;
            self.client.send(json!({"t":"visibility","on":!hidden}));
        }
        if minimized {
            self.page_input(&ctx, true);
            return;
        }
        let step = std::mem::replace(&mut self.frame, Instant::now()).elapsed().as_secs_f64();
        self.clock += if self.playing { step } else { 0. };
        self.tabs.values_mut().for_each(|tab| tab.page.view.scores.now = self.clock);
        for i in 0..512 {
            if i == 511 {
                ctx.request_repaint();
            }
            match self.client.rx.try_recv() {
                Ok(msg) => self.receive(&ctx, msg),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.disconnected = true;
                    break;
                }
                Err(_) => break,
            }
        }
        if self.tabs.contains_key(&self.active) {
            let view = &mut self.tabs.get_mut(&self.active).unwrap().page.view;
            view.animated.set(false);
            if self.playing {
                view.advance(ctx.input(|i| i.stable_dt));
            }
            if self.tabs[&self.active].questions.is_empty() {
                self.shortcuts(&ctx)
            }
            self.page_input(&ctx, hidden);
            let state = self.current().clone();
            Panel::top("belka")
                .exact_size(87.)
                .frame(Frame::NONE.fill(C::from_rgb(244, 245, 247)))
                .show(ui, |ui| self.chrome(ui, &state));
            if self.sidebar {
                self.side(ui)
            }
            if self.opts.inspector {
                let tab = self.tabs.get_mut(&self.active).unwrap();
                tab.tools.show(ui, &self.client, &state, &tab.page, &mut self.opts.inspector);
            }
            if self.audio.failed() {
                Panel::bottom("audio_error").show(ui, |ui| {
                    ui.colored_label(
                        C::from_rgb(155, 56, 24),
                        "Nie można otworzyć wyjścia dźwięku. Ponowię próbę przy następnej nucie.",
                    );
                });
            }
            CentralPanel::default().frame(Frame::NONE.fill(C::WHITE)).show(ui, |ui| self.content(ui, &state));
            if self.playing && self.tabs[&self.active].page.view.animated.get() {
                ctx.request_repaint_after(Duration::from_millis(16));
            }
            self.dialog(&ctx);
        } else {
            CentralPanel::default().show(ui, |ui| {
                ui.add_space(ui.available_height() * 0.42);
                ui.vertical_centered(|ui| {
                    ui.spinner();
                    ui.label("Łączenie z rdzeniem…");
                });
            });
        }
        if self.disconnected {
            Modal::new(Id::unique("offline")).show(&ctx, |ui| {
                ui.heading("Utracono połączenie z rdzeniem");
                ui.label("Ponawiam połączenie…");
                if ui.button("Zamknij").clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Close)
                }
            });
        }
        let elapsed = self.start.elapsed().as_secs_f32();
        if self.opts.typing.is_some() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
        if let Some((t, _)) = self.opts.script.front() {
            ctx.request_repaint_after(Duration::from_secs_f32((t - elapsed).max(0.)));
        }
        if let Some(file) = &mut self.opts.trace
            && let Some(tab) = self.tabs.get(&self.active)
        {
            use std::io::Write;
            let hits: Vec<_> = tab.page.hits.iter().map(|h| {
                let c = h.frame.point(h.rect.center().to_vec2());
                let size = h.rect.size() * h.frame.zoom;
                json!([h.node, c.x, c.y, size.x, size.y, h.frame.angle])
            }).collect();
            let work = (self.start.elapsed().as_secs_f32() - began) * 1000.;
            let _ = writeln!(file, "{}", json!({"t":elapsed,"ms":work,"locked":self.locked.is_some(),"steps":tab.page.program.as_ref().map(|p| p.1.get()),"root":tab.page.root,"hits":hits}));
        }
        if self.opts.shot.is_some()
            && let Some(after) = self.opts.after.front()
            && elapsed < *after
        {
            ctx.request_repaint_after(Duration::from_secs_f32(after - elapsed));
        }
        if let Some(shot) = &self.opts.shot
            && self.opts.after.front().is_some_and(|after| elapsed >= *after)
        {
            self.opts.after.pop_front();
            let last = self.opts.after.is_empty();
            let mut path = shot.clone();
            if self.opts.shots > 0 {
                path = format!("{}-{:02}.png", shot.trim_end_matches(".png"), self.opts.shots);
                self.opts.shots += 1;
            }
            let done = ctx.clone();
            ctx.request_screenshot(move |img| {
                if let Some(dir) = std::path::Path::new(&path).parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let file = std::fs::File::create(path).expect("nie można zapisać zrzutu");
                let write = move || {
                    let mut encoder = png::Encoder::new(file, img.width() as u32, img.height() as u32);
                    encoder.set_color(png::ColorType::Rgba);
                    encoder.write_header().unwrap().write_image_data(img.as_raw()).unwrap();
                };
                if last {
                    write();
                    done.send_viewport_cmd(ViewportCommand::Close);
                } else {
                    std::thread::spawn(write);
                }
            });
        }
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).is_some_and(|arg| arg == "--render-notes") {
        if args.len() != 4 {
            eprintln!("przegladarka --render-notes PLIK.yaml CEL.wav");
            std::process::exit(2);
        }
        if let Err(e) = okna::audio::render(&args[2], &args[3]) {
            eprintln!("Nie udało się zapisać koncertu: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let opts = Options::parse();
    let viewport = ViewportBuilder::default()
        .with_inner_size(opts.size.unwrap_or(vec2(1280., 800.)))
        // Rozmiar podany wprost obowiązuje także na małym albo wirtualnym ekranie.
        .with_clamp_size_to_monitor_size(opts.size.is_none())
        .with_min_inner_size([780., 520.])
        .with_decorations(false);
    eframe::run_native(
        "Intranet 7",
        eframe::NativeOptions { viewport, depth_buffer: 24, ..Default::default() },
        Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, opts)))),
    )
}
#[test]
fn url_markers() {
    assert_eq!(visible("> a\u{a0}\u{202e}\t b"), "> a⟨U+00A0⟩⟨U+202E⟩⟨U+0009⟩ b")
}
