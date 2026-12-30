use super::*;
use eframe::egui::epaint::{
    TextShape,
    text::{LayoutJob, TextFormat},
};

fn runs<'a>(node: &'a Value, parent: u64, out: &mut Vec<(&'a str, u64)>) {
    let tag = s(&node["tag"]);
    let target = if tag == "a" || !list(&node["on"]).is_empty() { id(&node["u"]) } else { parent };
    if tag == "br" {
        out.push(("\n", target))
    }
    if tag == "#text" {
        out.push((s(&node["text"]), target))
    }
    for child in list(&node["c"]) {
        runs(child, target, out)
    }
}
pub(super) fn content(node: &Value) -> String {
    let mut out = vec![];
    runs(node, 0, &mut out);
    out.iter().map(|x| x.0).collect()
}
fn font(size: f32) -> FontId {
    FontId::proportional(size.clamp(2., 180.))
}
impl Scene<'_> {
    pub(super) fn label(&self, f: Frame2, text: &str, size: f32, c: Color32) -> Vec2 {
        let g = self.p.layout_no_wrap(text.into(), font(size * f.zoom), c);
        let dims = g.size();
        self.p.add(
            TextShape::new(f.origin - Rot2::from_angle(f.angle) * (dims * 0.5), g, c).with_angle(f.angle),
        );
        dims / f.zoom
    }
    pub(super) fn height(&self, node: &Value, size: f32, width: f32) -> f32 {
        let zoom = self.f.zoom;
        let face = font(size * zoom);
        let mut job = LayoutJob::simple(content(node), face.clone(), Color32::WHITE, width.max(1.) * zoom);
        job.sections[0].format.line_height = Some(face.size * 1.5);
        self.p.layout_job(job).size().y / zoom
    }
    /// Pole bez ramki: pismo leży wprost na tym, co narysowała strona.
    pub(super) fn field(&mut self, node: &Value, f: Frame2, size: f32, width: f32, c: Color32) -> f32 {
        let u = id(&node["u"]);
        let value = self.v.fields.get(&u).map_or("", |v| v.1.as_str());
        let active = self.v.focus == u;
        let mut text = value.to_owned();
        let mut ink = c;
        if active && !self.v.select_all && text.is_char_boundary(self.v.caret) {
            text.insert(self.v.caret, '|');
        } else if text.is_empty() {
            text = s(&node["a"]["placeholder"]).into();
            ink = c.gamma_multiply(0.62);
        }
        let face = font(size * f.zoom);
        let mut job = LayoutJob::simple(text, face.clone(), ink, width.max(1.) * f.zoom);
        job.sections[0].format.line_height = Some(face.size * 1.5);
        if active && self.v.select_all {
            job.sections[0].format.background = c.gamma_multiply(0.25);
        }
        let g = self.p.layout_job(job);
        let dims = vec2(width, (g.size().y / f.zoom).max(size * 1.5));
        self.p.add(TextShape::new(f.origin, g, ink).with_angle(f.angle));
        self.hit(u, f, Rect::from_min_size(Pos2::ZERO, dims), dims, true);
        dims.y
    }
    pub(super) fn paragraph(
        &mut self,
        node: &Value,
        live: bool,
        f: Frame2,
        size: f32,
        c: Color32,
        measure: Option<f32>,
    ) -> f32 {
        let u = id(&node["u"]);
        let mut parts = vec![];
        runs(node, u, &mut parts);
        let mut targets = vec![];
        let mut job = LayoutJob::default();
        job.wrap.max_width = measure.map_or(f32::INFINITY, |w| w * f.zoom);
        let face = font(size * f.zoom);
        for (text, target) in parts {
            if self.budget == 0 {
                break;
            }
            let text: String = text.chars().take(self.budget).collect();
            self.budget -= text.chars().count();
            let link = target != u || s(&node["tag"]) == "a";
            let color = if link {
                if target == self.v.hover {
                    Color32::from_rgb(245, 120, 45)
                } else {
                    Color32::from_rgb(204, 68, 109)
                }
            } else {
                c
            };
            targets.extend(text.chars().map(|_| target));
            job.append(
                &text,
                0.,
                TextFormat {
                    font_id: face.clone(),
                    color,
                    line_height: Some(face.size * 1.5),
                    ..Default::default()
                },
            );
        }
        let g = self.p.layout_job(job);
        let dims = g.size() / f.zoom;
        let start = if measure.is_some() { Vec2::ZERO } else { -dims * 0.5 };
        let origin = f.child(start, 0., 1.);
        self.p.add(TextShape::new(origin.origin, g.clone(), c).with_angle(f.angle));
        self.hit(u, origin, Rect::from_min_size(Pos2::ZERO, dims), dims, live);
        let mut idx = 0;
        for row in &g.rows {
            let mut span = Rect::NOTHING;
            let mut current = u;
            for glyph in &row.glyphs {
                let target = targets.get(idx).copied().unwrap_or(u);
                idx += 1;
                if target != current {
                    if current != u {
                        self.hit(current, origin, span, span.size(), live)
                    }
                    span = Rect::NOTHING;
                    current = target;
                }
                let pos = (row.pos.to_vec2() + vec2(glyph.pos.x, 0.)) / f.zoom;
                span = span.union(Rect::from_min_size(
                    pos.to_pos2(),
                    vec2(glyph.advance_width, row.size.y) / f.zoom,
                ));
            }
            if current != u {
                self.hit(current, origin, span, span.size(), live)
            }
            idx += usize::from(row.ends_with_newline);
        }
        dims.y
    }
    pub(super) fn curve(&mut self, name: &str, a: &[Val], c: Color32) {
        let node = a[0].node();
        let u = id(&node["u"]);
        let live = matches!(a[0], Val::El(_, true));
        let n = |i: usize| a[i].num();
        let f = self.f.child(vec2(n(1), n(2)), 0., 1.);
        if live && !s(&node["id"]).is_empty() {
            self.anchors.insert(s(&node["id"]).into(), f.origin);
        }
        let size = n(3).clamp(4., 180.);
        let mut parts = vec![];
        runs(node, u, &mut parts);
        let mut letters = vec![];
        let mut advance = 0.;
        for (text, target) in parts {
            for ch in text.chars().take(self.budget.min(4096)) {
                self.budget -= 1;
                let g = self.p.layout_no_wrap(ch.to_string(), font(size * f.zoom), c);
                let w = g.size().x / f.zoom;
                letters.push((ch, target, advance + w / 2., w));
                advance += w;
            }
        }
        let mut angle = n(5);
        for (ch, target, offset, w) in letters {
            let x = offset - advance / 2.;
            let (v, turn) = match name {
                "wave" => {
                    let k = TAU / n(5).max(1.);
                    let phase = x * k + n(6);
                    (vec2(x, n(4) * phase.sin()), (k * n(4) * phase.cos()).atan())
                }
                "spiral" => {
                    let r = (n(4) + n(6) * (angle - n(5)) / TAU).max(1.);
                    let theta = angle + w / (2. * r);
                    angle += w / r;
                    (Vec2::angled(theta) * r, theta + r.atan2(n(6) / TAU))
                }
                _ => {
                    let theta = angle + x / n(4).max(1.);
                    (Vec2::angled(theta) * n(4), theta + TAU / 4.)
                }
            };
            let local = f.child(v, turn, 1.);
            let dims =
                self.label(local, &ch.to_string(), size, if target == u { c } else { Color32::LIGHT_RED });
            self.hit(target, local, Rect::from_center_size(Pos2::ZERO, dims), dims, live);
        }
    }
}
