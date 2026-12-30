use super::*;

fn landscape(p: &Painter, r: Rect) {
    let mut sky = Mesh::default();
    for (y, c) in [
        (0., C::from_rgb(207, 230, 252)),
        (0.62, C::from_rgb(255, 240, 226)),
        (1., C::from_rgb(255, 190, 160)),
    ] {
        sky.colored_vertex(r.left_top() + vec2(0., r.height() * y), c);
        sky.colored_vertex(r.right_top() + vec2(0., r.height() * y), c);
    }
    for i in [0, 2] {
        sky.add_triangle(i, i + 1, i + 2);
        sky.add_triangle(i + 1, i + 2, i + 3)
    }
    p.add(sky);
    p.circle_filled(r.min + r.size() * vec2(0.83, 0.59), r.height() * 0.118, C::from_rgb(255, 250, 222));
    for (i, c) in [
        C::from_rgb(232, 175, 164),
        C::from_rgb(188, 154, 176),
        C::from_rgb(124, 133, 172),
        C::from_rgb(83, 102, 151),
        C::from_rgb(42, 69, 115),
    ]
    .into_iter()
    .enumerate()
    {
        let mut m = Mesh::default();
        for j in 0..=180 {
            let x = j as f32 / 180.;
            let a = i as f32;
            let y = 0.74 + a * 0.066 - 0.24 * (x * 2. - 1.).powi(2)
                + 0.055 * (x * 9. + a * 2.).sin()
                + 0.024 * (x * 21. + a).cos()
                + 0.008 * (x * 67. + a).cos();
            m.colored_vertex(r.min + r.size() * vec2(x, y), c);
            m.colored_vertex(r.min + r.size() * vec2(x, 1.2), c);
            let k = j * 2;
            if j > 0 {
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k, k + 1)
            }
        }
        p.add(m);
    }
}
impl App {
    pub(super) fn home(&self, ui: &mut Ui) {
        let r = ui.available_rect_before_wrap();
        landscape(ui.painter(), r);
        let width = (r.width() - 50.).clamp(160., 680.);
        let x = r.center().x - width / 2.;
        let mut y = r.top() + (r.height() * 0.115).min(78.);
        let paint = ui.painter().clone();
        let heading = |y, text: &str| {
            paint.text(pos2(x, y), Align2::LEFT_TOP, text, FontId::proportional(23.), TEXT);
        };
        heading(y, "Ulubione");
        y += 47.;
        let fav = list(&self.library["favorites"]);
        let suggestion = json!([{"title":"Próba głosu","url":"> proba me izbi"}]);
        let entries = if fav.is_empty() { list(&suggestion) } else { fav };
        for (i, entry) in entries.iter().take((width / 100.) as usize).enumerate() {
            let center = pos2(x + 45. + i as f32 * 106., y + 32.);
            let tile = Rect::from_center_size(center, Vec2::splat(64.));
            let resp = ui
                .interact(tile, Id::unique(("favorite", i)), Sense::click())
                .on_hover_text(visible(s(&entry["url"])));
            paint.rect_filled(tile.translate(vec2(0., 3.)), 16, C::from_black_alpha(20));
            paint.rect_filled(tile, 16, if resp.hovered() { BLUE } else { C::from_rgb(41, 64, 126) });
            if s(&entry["title"]) == "Próba głosu" {
                for (j, h) in [7., 16., 29., 18., 38., 25., 9.].into_iter().enumerate() {
                    paint.rect_filled(
                        Rect::from_center_size(center + vec2(j as f32 * 6. - 18., 0.), vec2(3., h)),
                        2,
                        C::from_rgb(255, 211, 130),
                    );
                }
            } else {
                paint.text(
                    center,
                    Align2::CENTER_CENTER,
                    s(&entry["title"]).chars().next().unwrap_or('★'),
                    FontId::proportional(30.),
                    C::WHITE,
                );
            }
            paint.with_clip_rect(Rect::from_center_size(center + vec2(0., 49.), vec2(102., 27.))).text(
                center + vec2(0., 49.),
                Align2::CENTER_CENTER,
                visible(s(&entry["title"])),
                FontId::proportional(13.),
                TEXT,
            );
            if resp.clicked() {
                self.navigate(s(&entry["url"]))
            }
        }
        y += 128.;
        heading(y, "Ostatnio odwiedzane");
        y += 43.;
        let history = list(&self.library["history"]);
        let mut seen = std::collections::HashSet::new();
        let count = (width / 210.).max(1.) as usize;
        for (i, entry) in history.iter().filter(|x| seen.insert(s(&x["url"]))).take(count).enumerate() {
            let w = (width + 12.) / count as f32;
            let item = Rect::from_min_size(pos2(x + w * i as f32, y), vec2(w - 12., 65.));
            let resp = ui.interact(item, Id::unique(("visit", i)), Sense::click());
            paint.rect_filled(item, 12, C::from_white_alpha(if resp.hovered() { 240 } else { 168 }));
            let p = paint.with_clip_rect(item.shrink(7.));
            for (k, dy, size, color) in [("title", 10., 15., TEXT), ("url", 34., 13., MUTED)] {
                p.text(
                    item.min + vec2(14., dy),
                    Align2::LEFT_TOP,
                    visible(s(&entry[k])),
                    FontId::proportional(size),
                    color,
                );
            }
            if resp.clicked() {
                self.navigate(s(&entry["url"]))
            }
        }
        if history.is_empty() {
            paint.text(
                pos2(x, y + 8.),
                Align2::LEFT_TOP,
                "Odwiedzone strony pojawią się tutaj.",
                FontId::proportional(15.),
                MUTED,
            );
        }
        y += 97.;
        heading(y, "Raport prywatności");
        y += 43.;
        let card = Rect::from_min_size(pos2(x, y), vec2(width, 74.));
        paint.rect_filled(card, 14, C::from_white_alpha(215));
        let mid = card.left_center() + vec2(35., 0.);
        paint.add(Shape::convex_polygon(
            [(-14., -13.), (0., -18.), (14., -13.), (12., 7.), (0., 18.), (-12., 7.)]
                .map(|(x, y)| mid + vec2(x, y))
                .to_vec(),
            BLUE,
            Stroke::NONE,
        ));
        paint.text(mid, Align2::CENTER_CENTER, "✓", FontId::proportional(17.), C::WHITE);
        let g = paint.layout(
            "Symulacja lokalna. RSA-3 i SHA-2-bit nie zapewniają poufności.".into(),
            FontId::proportional(15.),
            TEXT,
            width - 78.,
        );
        paint.galley(card.left_center() + vec2(65., -g.size().y / 2.), g, TEXT);
        ui.allocate_rect(r, Sense::hover());
    }
}
