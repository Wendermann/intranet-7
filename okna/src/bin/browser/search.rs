use super::*;

#[derive(Default)]
pub(super) struct Suggestions {
    pub items: Value,
    selected: Option<usize>,
}

impl Suggestions {
    pub fn step(&mut self, down: bool) {
        let n = list(&self.items).len();
        self.selected = match (down, self.selected) {
            (_, _) if n == 0 => None,
            (true, None) => Some(0),
            (false, None) => Some(n - 1),
            (true, Some(i)) => (i + 1 < n).then_some(i + 1),
            (false, Some(i)) => i.checked_sub(1),
        };
    }

    pub fn chosen(&self) -> Option<&str> {
        self.items.get(self.selected?)?["url"].as_str()
    }

    pub fn popup(&mut self, ctx: &Context, field: Rect) -> Option<String> {
        if list(&self.items).is_empty() {
            return None;
        }
        let mut url = None;
        Area::new(Id::unique("podpowiedzi"))
            .order(Order::Foreground)
            .fixed_pos(field.left_bottom() + vec2(0., 5.))
            .show(ctx, |ui| {
                Frame::popup(ui.style()).fill(C::WHITE).corner_radius(12).inner_margin(6).show(ui, |ui| {
                    ui.set_width((field.width() - 12.).max(348.));
                    for (i, item) in list(&self.items).iter().enumerate() {
                        let (r, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 49.), Sense::click());
                        let p = ui.painter();
                        if self.selected == Some(i) || response.hovered() {
                            p.rect_filled(r, 7, C::from_rgb(227, 239, 255));
                        }
                        let source = visible(s(&item["source"]));
                        let edge = p.text(
                            r.right_center() - vec2(12., 0.),
                            Align2::RIGHT_CENTER,
                            source,
                            FontId::proportional(12.),
                            MUTED,
                        );
                        let text = p.with_clip_rect(r.with_max_x(edge.left() - 8.));
                        text.text(
                            r.left_top() + vec2(12., 5.),
                            Align2::LEFT_TOP,
                            visible(s(&item["title"])),
                            FontId::proportional(15.),
                            TEXT,
                        );
                        text.text(
                            r.left_bottom() + vec2(12., -5.),
                            Align2::LEFT_BOTTOM,
                            visible(s(&item["url"])),
                            FontId::proportional(13.),
                            BLUE,
                        );
                        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            url = Some(s(&item["url"]).to_owned());
                        }
                    }
                });
            });
        url
    }
}

fn magnifier(p: &Painter, center: Pos2) {
    let stroke = Stroke::new(2.4, BLUE);
    p.circle_stroke(center - vec2(2., 2.), 8., stroke);
    p.line_segment([center + vec2(4., 4.), center + vec2(11., 11.)], stroke);
}

pub(super) fn results(ui: &mut Ui, msg: &Value) -> Option<String> {
    let mut chosen = None;
    let area = ui.available_rect_before_wrap();
    let width = (area.width() - 48.).clamp(240., 730.);
    let left = area.center().x - width / 2.;
    ScrollArea::vertical().id_salt(("wyniki", s(&msg["query"]))).show(ui, |ui| {
        ui.add_space(48.);
        let top = ui.cursor().top();
        let p = ui.painter().clone();
        magnifier(&p, pos2(left + 12., top + 20.));
        let header = Rect::from_min_size(pos2(left + 42., top), vec2(width - 42., 44.));
        p.with_clip_rect(header).text(
            header.left_center(),
            Align2::LEFT_CENTER,
            visible(s(&msg["query"])),
            FontId::proportional(29.),
            TEXT,
        );
        let rows = list(&msg["results"]);
        let waiting = list(&msg["pending"]).iter().map(|n| visible(s(n))).collect::<Vec<_>>();
        let mut status = format!("Wyniki: {}", rows.len());
        if !waiting.is_empty() {
            status += &format!("     ·     Pytam jeszcze: {}", waiting.join(", "));
        }
        p.text(pos2(left + 42., top + 47.), Align2::LEFT_TOP, status, FontId::proportional(14.), MUTED);
        ui.add_space(87.);
        if rows.is_empty() && waiting.is_empty() {
            p.text(
                pos2(left + 42., ui.cursor().top()),
                Align2::LEFT_TOP,
                "Brak wyników. Spróbuj innego słowa lub sprawdź przyjęte nazwy.",
                FontId::proportional(16.),
                TEXT,
            );
        }
        for row in rows {
            let desc =
                p.layout(visible(s(&row["description"])), FontId::proportional(15.), MUTED, width - 66.);
            let h = 88. + if s(&row["description"]).is_empty() { 0. } else { desc.size().y + 6. };
            let rect = Rect::from_min_size(pos2(left, ui.cursor().top()), vec2(width, h));
            let response = ui.interact(rect, ui.scope_id().with(s(&row["url"])), Sense::click());
            if response.hovered() {
                p.rect_filled(rect.shrink(2.), 10, C::from_rgb(243, 247, 253));
            }
            p.hline(rect.x_range(), rect.top(), Stroke::new(1., C::from_gray(227)));
            let base = rect.min + vec2(42., 17.);
            let source = p.text(
                rect.right_top() + vec2(-12., 22.),
                Align2::RIGHT_TOP,
                visible(s(&row["source"])),
                FontId::proportional(14.),
                MUTED,
            );
            p.circle_filled(
                pos2(left + 16., base.y + 14.),
                4.,
                if row["local"] == true { C::from_rgb(26, 152, 119) } else { BLUE },
            );
            p.with_clip_rect(rect.with_max_x(source.left() - 12.)).text(
                base,
                Align2::LEFT_TOP,
                visible(s(&row["title"])),
                FontId::proportional(20.),
                TEXT,
            );
            p.with_clip_rect(rect).text(
                base + vec2(0., 30.),
                Align2::LEFT_TOP,
                visible(s(&row["url"])),
                FontId::proportional(14.),
                BLUE,
            );
            if !s(&row["description"]).is_empty() {
                p.galley(base + vec2(0., 56.), desc, MUTED);
            }
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                chosen = Some(s(&row["url"]).to_owned());
            }
            ui.add_space(h);
        }
    });
    chosen
}

#[test]
fn arrows_choose_full_url() {
    let mut menu = Suggestions::default();
    menu.step(true);
    assert_eq!(menu.chosen(), None);
    menu.items = json!([{"url":"> proba me izbi"},{"url":"> x y pl"}]);
    menu.step(true);
    assert_eq!(menu.chosen(), Some("> proba me izbi"));
    menu.step(true);
    assert_eq!(menu.chosen(), Some("> x y pl"));
    menu.step(false);
    assert_eq!(menu.chosen(), Some("> proba me izbi"));
}
