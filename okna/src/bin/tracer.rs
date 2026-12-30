use Color32 as C;
use eframe::egui::*;
use okna::{Client, id, list, s};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};
#[path = "tracer/canvas.rs"]
mod canvas;
#[path = "tracer/dialog.rs"]
mod dialog;
#[path = "tracer/script.rs"]
mod script;

const INK: C = C::from_rgb(32, 52, 69);
const BLUE: C = C::from_rgb(30, 97, 152);
const TOOLS: [(&str, &str); 5] = [
    ("router", "Router"),
    ("switch", "Przełącznik"),
    ("pc", "Komputer"),
    ("server", "Serwer"),
    ("connect", "Kabel"),
];
const TYPES: [&str; 10] = ["NAZWA", "ARP", "ECHO", "PYTANIE", "SUB", "CERT", "DANE", "ACK", "TETNO", "STOP"];
fn num(v: &Value) -> f32 {
    v.as_f64().unwrap_or_default() as f32
}
fn color(kind: &str) -> C {
    let (r, g, b) = match kind {
        "NAZWA" => (138, 85, 187),
        "ARP" => (207, 120, 22),
        "ECHO" => (23, 151, 111),
        "PYTANIE" => (204, 70, 130),
        "SUB" => (37, 140, 167),
        "CERT" => (150, 110, 40),
        "DANE" => (39, 104, 200),
        "ACK" => (100, 148, 42),
        "STOP" => (200, 60, 42),
        _ => (108, 120, 141),
    };
    C::from_rgb(r, g, b)
}

#[derive(Default)]
struct State {
    net: Value,
    files: Value,
    clock: Value,
    tick: f64,
    blink: HashMap<String, f64>,
    flights: Vec<Value>,
    events: VecDeque<Value>,
    filter: String,
    tool: &'static str,
    first: String,
    selected: String,
    link: String,
    zoom: f32,
    pan: Vec2,
    drag: Option<(String, Pos2)>,
    fit: bool,
    dialog: dialog::Device,
    pdu: Value,
    fields: bool,
    file: String,
    file_action: &'static str,
    notice: String,
    until: f64,
}
struct App {
    client: Client,
    st: State,
    script: script::Script,
}
impl State {
    fn sim(&self) -> bool {
        self.clock["mode"] == "sim"
    }
    fn now(&self, t: f64) -> f64 {
        self.clock["now"].as_f64().unwrap_or_default()
            + if self.clock["playing"] == true {
                (t - self.tick) * 1000. * num(&self.clock["speed"]) as f64
            } else {
                0.
            }
    }
    fn device(&self, key: &str) -> Option<&Value> {
        list(&self.net["devices"]).iter().find(|v| v["id"] == key)
    }
    fn receive(&mut self, m: Value, t: f64) {
        match s(&m["t"]) {
            "disconnected" => {
                self.notice = "Utracono połączenie z rdzeniem. Ponawiam…".into();
                self.until = f64::INFINITY;
                self.clock = Value::Null;
                self.dialog = Default::default();
                self.flights.clear();
                self.events.clear();
                self.pdu = Value::Null;
            }
            "topology" => {
                if self.until.is_infinite() {
                    self.until = 0.;
                }
                self.net = m;
                if self.device(&self.selected).is_none() {
                    self.selected.clear()
                }
                if self.device(&self.first).is_none() {
                    self.first.clear()
                }
                if self.device(&self.dialog.key).is_none() {
                    self.dialog = Default::default()
                }
            }
            "clock" => {
                if m["mode"] == "real" {
                    self.flights.clear()
                }
                if num(&m["now"]) < num(&self.clock["now"]) {
                    self.events.clear();
                    self.fit = true;
                }
                self.clock = m;
                self.tick = t;
            }
            "blink" => {
                for l in list(&m["links"]) {
                    self.blink.insert(s(l).into(), t + 0.14);
                }
            }
            "flights" => self.flights.extend_from_slice(list(&m["list"])),
            "events" => {
                for e in list(&m["list"]) {
                    self.flights.retain(|f| f["id"] != e["n"]);
                    self.events.push_front(e.clone());
                    self.events.truncate(1000)
                }
            }
            "events_clear" => self.events.clear(),
            "files" => self.files = m,
            "device" => self.dialog.update(m),
            "pdu" => self.pdu = m,
            "toast" => {
                self.notice = s(&m["text"]).replace(
                    "Konflikt przydziału",
                    "Ten zakres pokrywa się z innym przydziałem. Sprawdź strony, karty i urządzenia podrzędne.",
                );
                self.until = t + 6.;
            }
            _ => (),
        }
    }
    fn choose(&mut self, tool: &'static str) {
        self.first.clear();
        self.tool = tool;
        self.drag = None;
        self.selected.clear();
        self.link.clear();
    }
    fn remove(&mut self, c: &Client) {
        if !self.selected.is_empty() {
            c.send(json!({"t":"remove","id":self.selected}))
        } else if !self.link.is_empty() {
            c.send(json!({"t":"remove_link","id":self.link}))
        }
        self.choose("");
    }
    fn toggle(&self, c: &Client) {
        c.send(json!({"t":"play","on":self.clock["playing"]!=true}))
    }
    fn top(&mut self, ui: &mut Ui, c: &Client, t: f64) {
        MenuBar::new().ui(ui,|ui|{
            ui.menu_button("Plik",|ui|{
                for action in ["Zapisz jako","Otwórz","Resetuj"]{
                    if ui.button(action).clicked(){self.file_action=action;ui.close();}
                }
            });
            ui.menu_button("Edycja",|ui|{
                if ui.button("Usuń zaznaczenie   Delete").clicked(){self.remove(c);ui.close()}
                if ui.button("Anuluj   Esc").clicked(){self.choose("");ui.close()}
            });
            ui.menu_button("Widok",|ui|{
                if ui.button("Dopasuj sieć").clicked(){self.fit=true;ui.close()}
            });
            ui.menu_button("Pomoc",|ui|{
                ui.label("Wybierz urządzenie z palety i kliknij płótno.\nKabel lub PDU: wskaż dwa urządzenia.\nPrzeciągnij tło, kółkiem zmień skalę.\nDwuklik komputera otwiera przeglądarkę.\nSpacja: start / pauza. Strzałka w prawo: krok.");
            });
            ui.separator();ui.strong(format!("Intranet 7   /   {}",s(&self.net["file"])));
        });
        ui.separator();
        ui.horizontal(|ui| {
            for (label, action) in [("Otwórz", "Otwórz"), ("Zapisz", "Zapisz jako"), ("Reset", "Resetuj")] {
                if ui.button(label).clicked() {
                    self.file_action = action
                }
            }
            ui.separator();
            if ui.selectable_label(self.tool.is_empty(), "Wskaźnik").clicked() {
                self.choose("")
            }
            if ui.selectable_label(self.tool == "ping", "✉  Prosty PDU").clicked() {
                self.choose("ping")
            }
            let d = self.device(&self.selected);
            let active = d.is_some();
            let on = d.is_some_and(|d| d["on"] == true);
            if ui.add_enabled(active, Button::new("Ustawienia")).clicked() {
                self.dialog.open(c, &self.selected)
            }
            if ui.add_enabled(active, Button::new(if on { "Wyłącz" } else { "Włącz" })).clicked() {
                c.send(json!({"t":"power","id":self.selected,"on":!on}))
            }
            if ui.add_enabled(active || !self.link.is_empty(), Button::new("Usuń")).clicked() {
                self.remove(c)
            }
            ui.separator();
            if ui.button(" − ").clicked() {
                self.zoom = (self.zoom / 1.2).max(0.2)
            }
            ui.label(format!("{:.0}%", self.zoom * 100.));
            if ui.button(" + ").clicked() {
                self.zoom = (self.zoom * 1.2).min(4.)
            }
            if ui.button("Dopasuj").clicked() {
                self.fit = true
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.monospace(format!("{:.3} s", self.now(t) / 1000.));
                ui.separator();
                ui.strong("Logiczna");
            });
        });
    }
    fn bottom(&mut self, ui: &mut Ui, c: &Client) {
        ui.horizontal(|ui| {
            for (kind, name) in TOOLS {
                let (r, b) = ui.allocate_exact_size(vec2(92., 68.), Sense::click());
                if b.clicked() {
                    self.choose(kind)
                }
                let p = ui.painter();
                p.rect(
                    r,
                    3,
                    if self.tool == kind {
                        C::from_rgb(187, 223, 249)
                    } else if b.hovered() {
                        C::WHITE
                    } else {
                        C::from_gray(244)
                    },
                    Stroke::new(1., C::from_gray(175)),
                    StrokeKind::Inside,
                );
                canvas::icon(p, r.center() - vec2(0., 10.), kind, 0.88);
                p.text(
                    r.center_bottom() - vec2(0., 5.),
                    Align2::CENTER_BOTTOM,
                    name,
                    FontId::proportional(13.),
                    INK,
                );
            }
            ui.separator();
            ui.vertical(|ui| {
                ui.add_space(10.);
                ui.strong(match self.tool {
                    "connect" if self.first.is_empty() => "Wskaż początek kabla",
                    "connect" => "Wskaż koniec kabla",
                    "ping" if self.first.is_empty() => "Wskaż nadawcę",
                    "ping" => "Wskaż odbiorcę",
                    "" if !self.link.is_empty() => "Zaznaczono kabel",
                    "" => "Wybierz lub przeciągnij urządzenie",
                    _ => "Kliknij miejsce na płótnie",
                });
                if let Some(link) = list(&self.net["links"]).iter().find(|l| l["id"] == self.link) {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}   Opóźnienie", self.link));
                        let mut delay = num(&link["delay"]);
                        if ui.add(DragValue::new(&mut delay).range(0.0..=60000.).suffix(" ms")).changed() {
                            c.send(json!({"t":"link","id":self.link,"delay":delay}));
                        }
                    });
                } else {
                    ui.label("Kółko: skala   ·   Przeciągnij tło: przesuń   ·   Esc: anuluj");
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (mode, label) in [("sim", "Symulacja"), ("real", "Czas rzeczywisty")] {
                    let selected = self.clock["mode"] == mode;
                    if ui.add_sized([135., 40.], Button::new(label).selected(selected)).clicked() && !selected
                    {
                        c.send(json!({"t":"set_mode","mode":mode}));
                        if mode == "sim" {
                            c.send(json!({"t":"speed","value":0.02}))
                        }
                        self.fit = true;
                    }
                }
            });
        });
    }
    fn simulation(&mut self, ui: &mut Ui, c: &Client) {
        ui.heading("Symulacja");
        ui.horizontal(|ui| {
            if ui.button(if self.clock["playing"] == true { "Ⅱ   Pauza" } else { "▶   Odtwórz" }).clicked()
            {
                self.toggle(c)
            }
            if ui.button("Krok  →").clicked() {
                c.send(json!({"t":"step"}))
            }
            if ui.button("Wyczyść").clicked() {
                c.send(json!({"t":"clear_events"}))
            }
        });
        let mut speed = num(&self.clock["speed"]);
        if ui
            .add(Slider::new(&mut speed, 0.01..=10.).logarithmic(true).text("Prędkość").suffix("×"))
            .changed()
        {
            c.send(json!({"t":"speed","value":speed}))
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.strong("Zdarzenia");
            ComboBox::from_id_salt("filtr")
                .selected_text(if self.filter.is_empty() { "Wszystkie" } else { &self.filter })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.filter, String::new(), "Wszystkie");
                    for k in TYPES {
                        ui.selectable_value(&mut self.filter, k.into(), k);
                    }
                });
        });
        ui.label("Czas (ms)       Typ              Urządzenie");
        ScrollArea::vertical().show(ui, |ui| {
            if self.events.is_empty() {
                ui.label("Wyślij prosty PDU lub wykonaj krok.");
            }
            for e in self.events.iter().filter(|e| self.filter.is_empty() || e["kind"] == self.filter) {
                let k = s(&e["kind"]);
                let line = format!(
                    "{:>8.1}  {:<8} {}{}",
                    num(&e["time"]),
                    k,
                    s(&e["at"]),
                    if e["result"] == "drop" { " ×" } else { "" }
                );
                if ui
                    .selectable_label(
                        self.pdu["n"] == e["n"],
                        RichText::new(line).monospace().color(color(k)),
                    )
                    .on_hover_text(s(&e["info"]))
                    .clicked()
                {
                    c.send(json!({"t":"pdu","n":e["n"]}))
                }
            }
        });
    }
}
impl eframe::App for App {
    fn raw_input_hook(&mut self, _: &Context, input: &mut RawInput) {
        self.script.input(input)
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            return;
        }
        let t = ctx.input(|i| i.time);
        let c = &self.client;
        let st = &mut self.st;
        for index in 0..2048 {
            if index == 2047 {
                ctx.request_repaint();
            }
            match c.rx.try_recv() {
                Ok(m) => st.receive(m, t),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    st.notice = "Brak połączenia z rdzeniem".into();
                    st.until = f64::INFINITY;
                    break;
                }
                Err(_) => break,
            }
        }
        if st.sim() && st.clock["playing"] == true && !st.flights.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        st.blink.retain(|_, end| *end > t);
        for end in st.blink.values().copied().chain([st.until]) {
            if end.is_finite() && end > t {
                ctx.request_repaint_after(Duration::from_secs_f64(end - t));
            }
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if !st.pdu.is_null() {
                st.pdu = Value::Null
            } else if !st.file_action.is_empty() {
                st.file_action = ""
            } else if !st.dialog.key.is_empty() {
                st.dialog.close(c)
            } else {
                st.choose("")
            }
        }
        if !ctx.egui_wants_keyboard_input() && st.file_action.is_empty() {
            if st.dialog.key.is_empty() && st.pdu.is_null() && ctx.input(|i| i.key_pressed(Key::Delete)) {
                st.remove(c)
            }
            if st.sim() {
                if ctx.input(|i| i.key_pressed(Key::Space)) {
                    st.toggle(c)
                }
                if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                    c.send(json!({"t":"step"}))
                }
            }
        }
        let frame = Frame::new()
            .inner_margin(7)
            .fill(C::from_rgb(231, 234, 237))
            .stroke(Stroke::new(1., C::from_gray(165)));
        Panel::top("menu").frame(frame).show(ui, |ui| st.top(ui, c, t));
        Panel::bottom("paleta").frame(frame).show(ui, |ui| st.bottom(ui, c));
        if st.sim() {
            Panel::right("symulacja").exact_size(282.).resizable(false).show(ui, |ui| st.simulation(ui, c));
        }
        CentralPanel::default().frame(Frame::NONE.fill(C::WHITE)).show(ui, |ui| st.canvas(ui, c, t));
        st.windows(&ctx, c);
        if t < st.until {
            Area::new(Id::unique("uwaga")).order(Order::Tooltip).anchor(Align2::CENTER_TOP, [0., 74.]).show(
                &ctx,
                |ui| {
                    Frame::popup(ui.style()).show(ui, |ui| {
                        ui.colored_label(C::DARK_RED, &st.notice);
                    });
                },
            );
        }
        self.script.shot(&ctx);
    }
}
fn main() -> eframe::Result {
    let viewport =
        ViewportBuilder::default().with_inner_size([1280., 800.]).with_min_inner_size([1190., 650.]);
    eframe::run_native(
        "Intranet 7 — Tracer",
        eframe::NativeOptions { viewport, ..Default::default() },
        Box::new(move |cc| {
            okna::theme(&cc.egui_ctx);
            Ok(Box::new(App {
                client: Client::connect(&cc.egui_ctx, "tracer", None),
                st: State { fit: true, zoom: 1., file: "moja-siec".into(), ..Default::default() },
                script: script::Script::parse(),
            }))
        }),
    )
}

#[test]
fn delivery_removes_only_its_envelope() {
    let mut st = State::default();
    st.receive(json!({"t":"clock","mode":"sim","now":10,"speed":0.02,"playing":true}), 1.);
    assert!((st.now(1.5) - 20.).abs() < 0.001);
    st.receive(json!({"t":"flights","list":[{"id":9},{"id":8}]}), 1.);
    st.receive(json!({"t":"events","list":[{"n":8}]}), 1.5);
    assert_eq!(st.flights, [json!({"id":9})]);
    assert_eq!(st.events[0]["n"], 8);
    st.receive(json!({"t":"clock","mode":"sim","now":20,"playing":false}), 1.5);
    assert_eq!(st.now(9.), 20.);
    st.receive(json!({"t":"clock","mode":"real","now":20,"playing":true}), 9.);
    assert!(st.flights.is_empty());
    st.receive(json!({"t":"disconnected"}), 2.);
    assert!(st.until.is_infinite());
    st.receive(json!({"t":"topology","devices":[]}), 3.);
    assert_eq!(st.until, 0.);
}
