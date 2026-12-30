use super::*;

fn tool(ui: &mut Ui, p: Pos2, symbol: &str, tip: &str, on: bool) -> bool {
    icon(ui, p, symbol, tip, on).clicked() && on
}
fn icon(ui: &mut Ui, p: Pos2, symbol: &str, tip: &str, on: bool) -> Response {
    let r = Rect::from_center_size(p, vec2(30., 30.));
    let response = ui.interact(r, ui.scope_id().with(tip), Sense::click()).on_hover_text(tip);
    if response.hovered() && on {
        ui.painter().rect_filled(r, 6, C::from_gray(225));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    ui.painter().text(
        p,
        Align2::CENTER_CENTER,
        symbol,
        FontId::proportional(21.),
        if on { MUTED } else { C::from_gray(182) },
    );
    response
}
fn speaker(p: &Painter, center: Pos2, muted: bool) {
    let at = |x, y| center + vec2(x, y);
    let ink = if muted { MUTED } else { BLUE };
    p.add(Shape::convex_polygon(
        vec![at(-8., -3.), at(-1., -8.), at(-1., 8.), at(-8., 3.)],
        ink,
        Stroke::NONE,
    ));
    let line = Stroke::new(1.6, ink);
    if muted {
        p.line_segment([at(-9., -9.), at(9., 9.)], Stroke::new(4., C::WHITE));
        p.line_segment([at(-9., -9.), at(9., 9.)], line);
    } else {
        for radius in [5., 9.] {
            p.add(Shape::line(
                (-5..=5)
                    .map(|i| {
                        let a = i as f32 * 0.16;
                        at(radius * a.cos(), radius * a.sin())
                    })
                    .collect(),
                line,
            ));
        }
    }
}
fn lock(p: &Painter, center: Pos2, color: C) {
    p.rect_stroke(
        Rect::from_center_size(center - vec2(0., 3.), vec2(7., 8.)),
        4,
        Stroke::new(1.5, color),
        StrokeKind::Outside,
    );
    p.rect_filled(Rect::from_center_size(center + vec2(0., 2.), vec2(12., 9.)), 2, color);
}
impl App {
    pub(super) fn chrome(&mut self, ui: &mut Ui, state: &Value) {
        let r = ui.max_rect();
        let w = r.width();
        let p = ui.painter().clone();
        let center = |x| r.min + vec2(x, 26.);
        let drag =
            ui.interact(Rect::from_min_size(r.min, vec2(w, 52.)), ui.scope_id().with("drag"), Sense::drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag)
        }
        for (i, color) in [C::from_rgb(255, 95, 87), C::from_rgb(255, 189, 46), C::from_rgb(39, 201, 63)]
            .into_iter()
            .enumerate()
        {
            let pos = center(20. + i as f32 * 21.);
            let response = ui.interact(
                Rect::from_center_size(pos, Vec2::splat(17.)),
                ui.scope_id().with(i),
                Sense::click(),
            );
            p.circle_filled(pos, 6.5, color);
            if response.hovered() {
                p.text(pos, Align2::CENTER_CENTER, ["×", "−", "+"][i], FontId::proportional(13.), TEXT);
            }
            if response.clicked() {
                ui.ctx().send_viewport_cmd(match i {
                    0 => ViewportCommand::Close,
                    1 => ViewportCommand::Minimized(true),
                    _ => ViewportCommand::Maximized(!ui.input(|i| i.viewport().maximized.unwrap_or(false))),
                });
            }
        }
        if tool(ui, center(103.), "◫", "Pasek boczny", true) {
            self.sidebar ^= true
        }
        if tool(ui, center(146.), "❮", "Wstecz", state["back"] == true) {
            self.command("back")
        }
        if tool(ui, center(178.), "❯", "Dalej", state["forward"] == true) {
            self.command("forward")
        }
        let field = Rect::from_center_size(center(w / 2. - 80.), vec2((w - 610.).min(644.), 33.));
        let addr_id = Id::unique("url");
        let focused = ui.memory(|m| m.has_focus(addr_id));
        p.rect_filled(field, 9, C::WHITE);
        p.rect_stroke(
            field,
            9,
            if focused { Stroke::new(2., BLUE) } else { Stroke::new(1., C::from_gray(216)) },
            StrokeKind::Inside,
        );
        let color = match s(&state["secure"]) {
            "ok" => C::from_rgb(31, 131, 95),
            "bad" => C::from_rgb(200, 60, 40),
            _ => MUTED,
        };
        let key = center(field.left() + 18.);
        let certificate = !matches!(s(&state["state"]), "error" | "start") && state["secure"] == "ok";
        if certificate {
            lock(&p, key, color);
        }
        if certificate
            && ui
                .interact(Rect::from_center_size(key, Vec2::splat(26.)), Id::unique("lock"), Sense::click())
                .on_hover_text("Certyfikat")
                .clicked()
        {
            self.opts.inspector = true;
            self.tabs.get_mut(&self.active).unwrap().tools.section = 4;
        }
        let edit = field.shrink2(vec2(36., 4.));
        if focused && !list(&self.suggestions.items).is_empty() {
            for (key, down) in [(Key::ArrowDown, true), (Key::ArrowUp, false)] {
                if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                    self.suggestions.step(down);
                }
            }
        }
        let addr = ui.put(
            edit,
            TextEdit::singleline(&mut self.address)
                .id(addr_id)
                .frame(Frame::NONE)
                .font(FontId::proportional(14.))
                .align(Align2::CENTER_CENTER)
                .desired_width(edit.width())
                .hint_text("Wyszukaj lub wpisz adres"),
        );
        if self.focus || addr.gained_focus() {
            addr.request_focus();
            if let Some(mut st) = TextEdit::load_state(ui.ctx(), addr_id) {
                st.cursor.set_char_range(Some(text::CCursorRange::select_all_str(self.address.as_str())));
                TextEdit::store_state(ui.ctx(), addr_id, st);
            }
            self.focus = false;
        }
        if addr.changed() {
            self.suggestions = Default::default();
            if !self.address.original.is_empty() {
                self.client.send(json!({"t":"suggest","tab":self.active,"query":self.address.original}));
            }
        }
        let choice = self.suggestions.popup(ui.ctx(), field);
        if let Some(url) = choice {
            self.navigate(&url);
            self.suggestions = Default::default();
            addr.surrender_focus();
        } else if addr.lost_focus() {
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                self.navigate(self.suggestions.chosen().unwrap_or(&self.address.original));
                self.suggestions = Default::default();
            } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                self.address.set(&self.raw);
                self.suggestions = Default::default();
            }
        } else if !ui.memory(|m| m.has_focus(addr_id)) && !ui.input(|i| i.pointer.any_down()) {
            self.suggestions = Default::default();
        }
        let loading = matches!(s(&state["state"]), "resolving" | "connecting");
        if loading {
            p.line_segment(
                [field.left_bottom() + vec2(9., 0.), field.center_bottom()],
                Stroke::new(2., BLUE),
            );
            if tool(ui, center(field.right() - 17.), "×", "Zatrzymaj", true) {
                self.command("stop")
            }
        } else {
            let refresh = icon(ui, center(field.right() - 17.), "↻", "Odśwież", true);
            if refresh.clicked() {
                self.reload(false);
            }
            refresh.context_menu(|ui| {
                if ui.button("Odśwież    Ctrl+R").clicked() {
                    self.reload(false);
                    ui.close();
                }
                if ui.button("Odśwież bez pamięci preambuły    Ctrl+Shift+R").clicked() {
                    self.reload(true);
                    ui.close();
                }
            });
        }
        let label = |dev: &Value| {
            format!("{}  ·  {}", visible(s(&dev["name"])), dev["address"].as_str().unwrap_or("bez adresu"))
        };
        let selected = list(&self.devices)
            .iter()
            .find(|d| d["id"] == state["device"])
            .map(label)
            .unwrap_or_else(|| "Brak urządzenia".into());
        let device_rect = Rect::from_center_size(center(w - 205.), vec2(220., 30.));
        ui.scope_builder(
            UiBuilder::new().max_rect(device_rect).layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ComboBox::from_id_salt("device").width(214.).truncate().selected_text(selected).show_ui(
                    ui,
                    |ui| {
                        for dev in list(&self.devices) {
                            let text = label(dev);
                            if ui.selectable_label(state["device"] == dev["id"], text).clicked() {
                                self.client
                                    .send(json!({"t":"set_device","tab":self.active,"device":dev["id"]}))
                            }
                        }
                    },
                );
            },
        );
        let saved = list(&self.library["favorites"]).iter().any(|v| v["url"] == state["url"]);
        if tool(ui, center(w - 69.), if saved { "★" } else { "☆" }, "Zakładka", !self.raw.is_empty()) {
            self.client.send(json!({"t":"favorite","url":state["url"],"title":state["title"],"on":!saved}))
        }
        if tool(ui, center(w - 26.), "+", "Nowa karta", true) {
            self.command("new_tab")
        }
        let tabs = list(&self.states);
        let dx = w / tabs.len().max(1) as f32;
        for (idx, entry) in tabs.iter().enumerate() {
            let active = id(&entry["id"]) == self.active;
            let rect = Rect::from_min_size(r.min + vec2(idx as f32 * dx, 52.), vec2(dx, 35.));
            let resp = ui.interact(rect, Id::unique(("tab", idx)), Sense::click());
            let close = Rect::from_center_size(rect.left_center() + vec2(17., 0.), Vec2::splat(22.));
            p.rect_filled(
                rect,
                0,
                if active {
                    C::WHITE
                } else if resp.hovered() {
                    C::from_gray(235)
                } else {
                    C::from_rgb(226, 229, 234)
                },
            );
            p.vline(rect.left(), rect.y_range(), Stroke::new(1., C::from_gray(210)));
            let key = id(&entry["id"]);
            let tab = self.tabs.get_mut(&key).unwrap();
            let audio = Rect::from_center_size(rect.right_center() - vec2(18., 0.), Vec2::splat(28.));
            // Nie chowaj przycisku pod kursorem w przerwie między taktami.
            let now = Instant::now();
            if self.audio.playing(key) {
                tab.audible_until = Some(now + Duration::from_millis(1800));
            } else if let Some(end) = tab.audible_until {
                if end > now {
                    ui.ctx().request_repaint_after(end - now);
                } else {
                    tab.audible_until = None;
                }
            }
            if dx >= 36. && (tab.muted || tab.audible_until.is_some()) {
                speaker(&p, audio.center(), tab.muted);
                if resp.hover_pos().is_some_and(|pt| audio.contains(pt)) {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    resp.clone().on_hover_text(if tab.muted {
                        "Włącz dźwięk karty"
                    } else {
                        "Wycisz kartę"
                    });
                }
                if resp.clicked() && resp.interact_pointer_pos().is_some_and(|pt| audio.contains(pt)) {
                    tab.muted ^= true;
                    self.audio.send(json!({"t":"mute","tab":key,"on":tab.muted}));
                    continue;
                }
            }
            if dx > 60. {
                p.text(close.center(), Align2::CENTER_CENTER, "×", FontId::proportional(16.), MUTED);
                let title = if entry["state"] == "dried" {
                    format!("{} · {}", s(&entry["title"]), s(&entry["status"]))
                } else {
                    visible(s(&entry["title"]))
                };
                p.with_clip_rect(rect.shrink2(vec2(30., 0.))).text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    title,
                    FontId::proportional(13.),
                    if active { TEXT } else { MUTED },
                );
            }
            if resp.clicked() {
                let action = if dx > 60. && resp.interact_pointer_pos().is_some_and(|pt| close.contains(pt)) {
                    "close_tab"
                } else {
                    "activate"
                };
                self.client.send(json!({"t":action,"tab":entry["id"]}))
            }
        }
        p.hline(r.x_range(), r.top() + 52., Stroke::new(1., C::from_gray(214)));
        ui.allocate_rect(r, Sense::hover());
    }
    pub(super) fn side(&mut self, ui: &mut Ui) {
        Panel::left("library").default_size(227.).show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                for (k, title) in [("favorites", "Zakładki"), ("history", "Historia")] {
                    ui.add_space(12.);
                    ui.heading(title);
                    ui.add_space(6.);
                    for item in list(&self.library[k]) {
                        let url = s(&item["url"]);
                        if ui
                            .selectable_label(url == s(&self.current()["url"]), visible(s(&item["title"])))
                            .on_hover_text(visible(url))
                            .clicked()
                        {
                            self.navigate(url)
                        }
                    }
                    if list(&self.library[k]).is_empty() {
                        ui.weak("Brak wpisów");
                    }
                }
                ui.add_space(10.);
                if ui.button("Wyczyść historię").clicked() {
                    self.command("clear_history")
                }
            });
        });
    }
    pub(super) fn dialog(&mut self, ctx: &Context) {
        let tab = self.tabs.get_mut(&self.active).unwrap();
        let Some(q) = tab.questions.front() else { return };
        let kind = s(&q["kind"]);
        let name = kind == "name";
        let mut answer = None;
        Modal::new(Id::unique(("pytanie", id(&q["id"]))))
            .frame(Frame::NONE.fill(C::WHITE).inner_margin(26).corner_radius(16))
            .show(ctx, |ui| {
                ui.set_width(390.);
                ui.heading(if name { "Zaufać tej nazwie?" } else { "Wiadomość ze strony" });
                ui.add_space(12.);
                if name {
                    ui.label(format!("Urządzenie „{}” proponuje powiązanie:", visible(s(&q["from"]))));
                    ui.add_space(8.);
                    ui.label(
                        RichText::new(format!("{}   →   {}", visible(s(&q["word"])), s(&q["address"])))
                            .size(20.)
                            .color(BLUE),
                    );
                    if !q["current"].is_null() {
                        ui.label(format!("Wcześniej: {}", s(&q["current"])));
                    }
                    ui.add_space(8.);
                    ui.label("Po akceptacji ta nazwa będzie prowadzić do podanego adresu.");
                } else {
                    ui.label(s(&q["message"]));
                }
                if kind == "prompt" {
                    ui.text_edit_singleline(tab.prompt.get_or_insert_with(|| s(&q["default"]).to_owned()));
                }
                ui.add_space(18.);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let yes = if name { "Akceptuj" } else { "OK" };
                    if ui
                        .add_sized([106., 32.], Button::new(RichText::new(yes).color(C::WHITE)).fill(BLUE))
                        .clicked()
                    {
                        answer = Some(if kind == "prompt" { json!(&tab.prompt) } else { json!(true) });
                    }
                    if kind != "alert"
                        && ui
                            .add_sized([94., 32.], Button::new(if name { "Odrzuć" } else { "Anuluj" }))
                            .clicked()
                    {
                        answer = Some(if kind == "prompt" { Value::Null } else { json!(false) });
                    }
                });
            });
        if let Some(value) = answer {
            self.client.send(json!({"t":"answer","id":q["id"],"value":value}));
            tab.questions.pop_front();
            tab.prompt = None;
        }
    }
}
