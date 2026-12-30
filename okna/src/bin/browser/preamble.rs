use super::*;
use okna::{scene::Scene, style};

pub(super) struct Preamble {
    page: Page,
    token: u64,
    origin: String,
    reveal: bool,
    fade: Option<Instant>,
}

impl Preamble {
    fn error(client: &Client, tab: u64, token: u64, origin: &str, error: &str) {
        client.send(json!({"t":"preamble_error","tab":tab,"token":token,"origin":origin,"error":error}));
    }

    // Widok nie przechodzi przez Page::show: żadnych eventów, obsługi wejścia
    // ani zmian rozmiaru wysyłanych do właściwego dokumentu.
    fn draw(&mut self, ui: &Ui, playing: bool) -> Result<bool, String> {
        let area = ui.available_rect_before_wrap();
        let mut painter = ui.painter_at(area);
        if self.reveal {
            let start = self.fade.get_or_insert_with(Instant::now);
            let opacity = 1. - start.elapsed().as_secs_f32() / 0.18;
            if opacity <= 0. {
                return Ok(false);
            }
            painter.set_opacity(opacity);
        }
        let view = &mut self.page.view;
        if playing {
            view.advance(ui.input(|i| i.stable_dt));
        }
        view.animated.set(false);
        view.mouse = area.center();
        let mut scene = Scene::new(painter, area, view, None);
        if let Some(program) = &self.page.program {
            program.draw(&self.page.root, &mut scene)?;
        } else {
            scene.p.rect_filled(area, 0, C::WHITE);
            scene.simple(&self.page.root);
        }
        scene.finish();
        if self.reveal || playing && view.animated.get() {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
        Ok(true)
    }
}

impl Tab {
    pub(super) fn preamble(&mut self, ctx: &Context, client: &Client, msg: Value) {
        self.tools.receive(msg.clone());
        match s(&msg["comparison"]) {
            "same" => return, // zachowaj fazę animacji i program
            "removed" | "invalid" => {
                self.preview = None;
                return;
            }
            _ => {}
        }
        let token = id(&msg["token"]);
        let origin = s(&msg["origin"]);
        let source = s(&msg["source"]);
        let mut page = Page::default();
        if !source.trim().is_empty() {
            match style::compile(source) {
                Ok(program) => page.program = Some(program),
                Err(error) => {
                    Preamble::error(client, id(&msg["tab"]), token, origin, &error);
                    self.preview = None;
                    return;
                }
            }
        }
        page.receive(ctx, client, &json!({"t":"dom","root":msg["root"]}));
        self.preview = Some(Preamble { page, token, origin: origin.into(), reveal: false, fade: None });
    }

    pub(super) fn reveal(&mut self) {
        if let Some(preview) = self.preview.as_mut() {
            preview.reveal = true;
        }
    }

    pub(super) fn show_preview(&mut self, ui: &mut Ui, client: &Client, tab: u64, playing: bool) -> bool {
        let Some(preview) = &mut self.preview else { return false };
        let area = ui.available_rect_before_wrap();
        if preview.reveal {
            ui.scope_builder(UiBuilder::new().max_rect(area), |ui| self.page.show(ui, client, tab, true));
        }
        let overlay = ui.new_child(UiBuilder::new().max_rect(area));
        match preview.draw(&overlay, playing) {
            Ok(true) => {}
            Ok(false) => self.preview = None,
            Err(error) => {
                Preamble::error(client, tab, preview.token, &preview.origin, &error);
                self.preview = None;
                ui.ctx().request_repaint();
            }
        }
        true
    }
}
