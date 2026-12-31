use super::*;
use eframe::egui::epaint::RectShape;

pub fn number(v: &Value, default: f32) -> f32 {
    v.as_f64().map(|n| n as f32).or_else(|| s(v).parse().ok()).filter(|n| n.is_finite()).unwrap_or(default)
}
pub fn decode(frame: &Value) -> Option<ColorImage> {
    let (w, h) = (number(&frame["w"], 0.) as usize, number(&frame["h"], 0.) as usize);
    let count = w.checked_mul(h)?;
    if count == 0 || w > 4096 || h > 4096 || s(&frame["px"]).len() != count.div_ceil(2) {
        return None;
    }
    let rgb = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    let colors = [0x080818, 0xed4545, 0xffab23, 0xfff476, 0x42cc89, 0x548bff, 0xfffaff];
    let mut palette = colors.map(rgb);
    for (v, c) in list(&frame["palette"]).iter().zip(&mut palette) {
        // `none` to dziura: przez ten kolor widać, co jest pod obrazkiem.
        *c = match s(v) {
            "none" => Color32::TRANSPARENT,
            hex => rgb(u32::from_str_radix(hex.strip_prefix('#')?, 16).ok()?),
        };
    }
    let mut pixels = Vec::with_capacity(count + 1);
    for b in s(&frame["px"]).bytes() {
        let idx = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'w' => 26 + b - b'a',
            _ => return None,
        } as usize;
        pixels.extend([palette[idx / 7], palette[idx % 7]]);
    }
    pixels.truncate(count);
    Some(ColorImage::new([w, h], pixels))
}
impl Scene<'_> {
    pub(super) fn control(
        &mut self,
        node: &Value,
        live: bool,
        mut f: Frame2,
        size: f32,
        c: Color32,
        measure: Option<f32>,
    ) -> f32 {
        let u = id(&node["u"]);
        let a = &node["a"];
        let kind = match s(&node["tag"]) {
            "input" => s(&a["type"]),
            tag => tag,
        };
        let value = self.v.fields.get(&u).map_or("", |v| v.1.as_str());
        let hover = self.v.hover == u;
        let active = self.v.focus == u;
        let text = typecase::content(node);
        let texture = self.v.images.get(&u);
        let pixels =
            texture.map_or(vec2(number(&a["w"], 64.), number(&a["h"], 48.)), |t| t.resolution_vec2());
        let dims = match kind {
            "img" | "canvas" | "video" => pixels * number(&a["scale"], 1.).clamp(0.02, 128.),
            "button" => {
                let g = self.p.layout_no_wrap(
                    text.clone(),
                    FontId::proportional((size * f.zoom).clamp(2., 180.)),
                    c,
                );
                vec2((g.size().x / f.zoom + size * 2.).max(size * 7.), size * 2.6)
            }
            "range" | "progress" => vec2(size * 12., size * 1.4),
            "checkbox" => Vec2::splat(size * 1.45),
            "textarea" => vec2(size * 22., size * 7.5),
            _ => vec2(size * 14., size * 2.3),
        };
        if measure.is_some() {
            f = f.child(dims * 0.5, 0., 1.)
        }
        let r = Rect::from_center_size(f.origin, dims * f.zoom);
        let box_shape = |round: f32, fill, stroke| {
            self.p.add(RectShape::new(r, round as u8, fill, stroke, StrokeKind::Inside).with_angle(f.angle));
        };
        let line = Stroke::new(if active || hover { 2. } else { 1. }, c);
        let mut units = dims;
        match kind {
            "img" | "canvas" | "video" => {
                units = pixels;
                if let Some(tex) = texture {
                    let mut mesh = Mesh::with_texture(tex.id());
                    mesh.add_rect_with_uv(r, Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)), Color32::WHITE);
                    mesh.rotate(Rot2::from_angle(f.angle), f.origin);
                    self.p.add(mesh);
                } else {
                    box_shape(0., Color32::BLACK, line)
                }
            }
            "button" => {
                box_shape(r.height() / 2., if hover { c.gamma_multiply(0.83) } else { c }, Stroke::NONE);
                let fg = if c.intensity() > 0.55 { Color32::from_rgb(20, 29, 52) } else { Color32::WHITE };
                self.label(f, &text, size, fg);
            }
            "checkbox" => {
                box_shape(5., Color32::WHITE, line);
                if matches!(value, "true" | "1" | "on") {
                    self.label(f, "✓", size, c);
                }
            }
            "range" | "progress" => {
                let min = number(&a["min"], 0.);
                let max = number(&a["max"], if kind == "range" { 100. } else { 1. });
                let fraction =
                    ((value.parse::<f32>().unwrap_or(min) - min) / (max - min).max(0.001)).clamp(0., 1.);
                let point = |x| f.point(vec2((x - 0.5) * dims.x, 0.));
                self.p.line_segment([point(0.), point(1.)], Stroke::new(5. * f.zoom, c.gamma_multiply(0.35)));
                self.p.line_segment([point(0.), point(fraction)], Stroke::new(5. * f.zoom, c));
                if kind == "range" {
                    self.p.circle_filled(point(fraction), size * 0.55 * f.zoom, c);
                }
            }
            _ => {
                let selected = active && self.v.select_all;
                box_shape(7., if selected { Color32::from_rgb(192, 222, 255) } else { Color32::WHITE }, line);
                let mut show = if value.is_empty() && !active {
                    s(&a["placeholder"]).to_owned()
                } else {
                    value.to_owned()
                };
                if active && !selected && show.is_char_boundary(self.v.caret) {
                    show.insert(self.v.caret, '|');
                }
                let ink = if value.is_empty() && !active { Color32::GRAY } else { Color32::from_gray(30) };
                let face = FontId::proportional((size * f.zoom).clamp(2., 180.));
                let width = r.width() - face.size;
                let mut g = self.p.layout(show.clone(), face.clone(), ink, width.max(1.));
                let rows = if kind == "textarea" { 4 } else { 1 };
                if g.rows.len() > rows {
                    let cursor = if active && !selected && value.is_char_boundary(self.v.caret) {
                        value[..self.v.caret].chars().count()
                    } else {
                        0
                    };
                    let mut line = 0usize;
                    let mut offsets = vec![0];
                    for row in &g.rows {
                        let next =
                            offsets.last().unwrap() + row.glyphs.len() + usize::from(row.ends_with_newline);
                        offsets.push(next);
                        if next <= cursor {
                            line += 1;
                        }
                    }
                    let first = (line + 1).saturating_sub(rows).min(g.rows.len() - rows);
                    let slice: String = show
                        .chars()
                        .skip(offsets[first])
                        .take(offsets[first + rows] - offsets[first])
                        .collect();
                    g = self.p.layout(slice.trim_end_matches('\n').into(), face, ink, width.max(1.));
                }
                let pos = f.point(-dims * 0.5 + Vec2::splat(size * 0.5));
                self.p.add(epaint::TextShape::new(pos, g, ink).with_angle(f.angle));
            }
        }
        self.hit(u, f, Rect::from_center_size(Pos2::ZERO, dims), units, live);
        dims.y
    }
}
