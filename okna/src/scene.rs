use crate::{
    id, list, s,
    style::{Stage, Val},
};
use eframe::egui::{emath::Rot2, *};
use serde_json::Value;
use std::{collections::HashMap, f32::consts::TAU};
mod controls;
mod typecase;
pub use controls::{decode, number};

#[derive(Clone, Copy, Debug)]
pub struct Frame2 {
    pub origin: Pos2,
    pub angle: f32,
    pub zoom: f32,
}
impl Frame2 {
    pub fn at(origin: Pos2) -> Self {
        Self { origin, angle: 0., zoom: 1. }
    }
    pub fn point(self, v: Vec2) -> Pos2 {
        self.origin + Rot2::from_angle(self.angle) * v * self.zoom
    }
    pub fn inverse(self, p: Pos2) -> Vec2 {
        Rot2::from_angle(-self.angle) * (p - self.origin) / self.zoom
    }
    pub fn child(self, v: Vec2, angle: f32, zoom: f32) -> Self {
        Self { origin: self.point(v), angle: self.angle + angle, zoom: (self.zoom * zoom).clamp(0.02, 64.) }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub node: u64,
    pub frame: Frame2,
    pub rect: Rect,
    pub pixels: Vec2,
}
impl Hit {
    pub fn local(self, p: Pos2) -> Vec2 {
        (self.frame.inverse(p) - self.rect.min.to_vec2()) / self.rect.size().max(Vec2::splat(0.001))
            * self.pixels
    }
    pub fn contains(self, p: Pos2) -> bool {
        self.rect.contains(self.frame.inverse(p).to_pos2())
    }
}
#[derive(Default)]
pub struct View {
    pub animated: std::cell::Cell<bool>,
    pub time: f32,
    pub wheel: f32,
    pub pan: Vec2,
    pub mouse: Pos2,
    pub hover: u64,
    pub focus: u64,
    pub caret: usize,
    pub select_all: bool,
    pub selected: u64,
    pub highlight: std::collections::HashSet<u64>,
    pub born: HashMap<u64, f32>,
    pub fields: HashMap<u64, (u64, String)>,
    pub images: HashMap<u64, TextureHandle>,
}
pub struct Scene<'a> {
    pub p: Painter,
    area: Rect,
    v: &'a View,
    f: Frame2,
    stack: Vec<Frame2>,
    pub hits: Vec<Hit>,
    pub lens: Option<(Rect, f32)>,
    anchors: HashMap<String, Pos2>,
    ties: Vec<(String, String, Stroke)>,
    tint: HashMap<u64, Color32>,
    budget: usize,
}
impl<'a> Scene<'a> {
    pub fn new(p: Painter, area: Rect, v: &'a View, lens: Option<(Rect, f32)>) -> Self {
        let mut f = Frame2::at(area.min - v.pan);
        let mut p = p.with_clip_rect(area);
        if let Some((r, z)) = lens {
            p = p.with_clip_rect(r);
            p.rect_filled(r, 0, Color32::WHITE);
            f.origin = r.center() + (f.origin - r.center()) * z;
            f.zoom = z;
        }
        Self {
            p,
            area,
            v,
            f,
            stack: vec![],
            hits: vec![],
            lens: None,
            anchors: HashMap::new(),
            ties: vec![],
            tint: HashMap::new(),
            budget: 60000,
        }
    }
    pub fn finish(&self) {
        for (a, b, stroke) in &self.ties {
            if let (Some(x), Some(y)) = (self.anchors.get(a), self.anchors.get(b)) {
                self.p.line_segment([*x, *y], *stroke);
            }
        }
    }
    fn hit(&mut self, node: u64, f: Frame2, r: Rect, pixels: Vec2, live: bool) {
        if live && self.v.highlight.contains(&node) && node != 0 {
            self.p.add(Shape::convex_polygon(
                [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]
                    .map(|p| f.point(p.to_vec2()))
                    .to_vec(),
                Color32::from_rgba_unmultiplied(46, 153, 255, 50),
                Stroke::new(1., Color32::LIGHT_BLUE),
            ));
        }
        if live && node != 0 {
            self.hits.push(Hit { node, frame: f, rect: r, pixels })
        }
    }
    fn solid(&self, center: Pos2, r: f32, sides: usize, kind: &str, ratio: f32, c: Color32) {
        let n = if kind == "star" { 2 * sides } else { sides };
        let mut mesh = Mesh::default();
        mesh.colored_vertex(center, c);
        let mut outline = Vec::with_capacity(n);
        for i in 0..n {
            let radius = r * match kind {
                "star" if i % 2 == 1 => ratio.clamp(0., 1.),
                "rock" => 0.77 + 0.23 * (i as f32 * 174.3 + ratio).sin(),
                _ => 1.,
            };
            let angle = self.f.angle + TAU * (i as f32 / n as f32 - 0.25);
            outline.push(center + Vec2::angled(angle) * radius);
        }
        // Wachlarz zachowuje wcięcia. Wygładzamy tylko obrys, nie styki trójkątów.
        let half = 0.5 / self.p.pixels_per_point();
        for i in 0..n {
            let v = outline[i];
            let a = (v - outline[(i + n - 1) % n]).normalized().rot90();
            let b = (outline[(i + 1) % n] - v).normalized().rot90();
            let offset = (a + b) * (half / (1. + a.dot(b)).max(0.12));
            mesh.colored_vertex(v - offset, c);
            mesh.colored_vertex(v + offset, Color32::TRANSPARENT);
            let j = 1 + i as u32 * 2;
            let k = 1 + ((i + 1) % n) as u32 * 2;
            mesh.add_triangle(0, j, k);
            mesh.add_triangle(j, j + 1, k);
            mesh.add_triangle(k, j + 1, k + 1);
        }
        self.p.add(mesh);
    }
    pub fn simple(&mut self, root: &Value) {
        let mut y = 30.;
        for node in list(&root["c"]) {
            let size = match s(&node["tag"]) {
                "h1" => 32.,
                "h2" => 26.,
                _ => 18.,
            };
            let f = self.f.child(vec2(32., y), 0., 1.);
            y += self.element(
                node,
                true,
                f,
                size,
                Color32::from_rgb(40, 55, 84),
                Some((self.area.width() - 64.).max(80.)),
            ) + 14.;
        }
    }
    fn element(
        &mut self,
        node: &Value,
        live: bool,
        f: Frame2,
        size: f32,
        c: Color32,
        measure: Option<f32>,
    ) -> f32 {
        let u = id(&node["u"]);
        let c = self.tint.get(&u).copied().unwrap_or(c);
        if live && !s(&node["id"]).is_empty() {
            self.anchors.insert(s(&node["id"]).into(), f.origin);
        }
        match s(&node["tag"]) {
            "input" | "textarea" | "progress" | "button" | "img" | "canvas" | "video" => {
                self.control(node, live, f, size, c, measure)
            }
            _ => self.paragraph(node, live, f, size, c, measure),
        }
    }
}
impl Stage for Scene<'_> {
    fn age(&self, node: u64) -> f32 {
        self.v.animated.set(true);
        self.v.time - self.v.born.get(&node).copied().unwrap_or(self.v.time)
    }
    fn touched(&self, node: u64) -> bool {
        node == self.v.hover
    }
    fn call(&mut self, name: &str, a: &[Val]) -> f32 {
        let f = self.f;
        let z = f.zoom;
        let n = |i: usize| a[i].num();
        let xy = |i| vec2(n(i), n(i + 1));
        let pt = |i| f.point(xy(i));
        let c = a.last().map_or(Color32::WHITE, Val::ink);
        match name {
            "w" => return self.area.width(),
            "h" => return self.area.height(),
            "time" => {
                self.v.animated.set(true);
                return self.v.time;
            }
            "wheel" => return self.v.wheel,
            "mouse_x" => return f.inverse(self.v.mouse).x,
            "mouse_y" => return f.inverse(self.v.mouse).y,
            "pop" => self.f = self.stack.pop().unwrap(),
            "group" | "orbit" | "depth" => {
                self.stack.push(f);
                self.f = match name {
                    "group" => f.child(xy(0), n(2), n(3)),
                    "orbit" => f.child(Vec2::angled(n(1)) * n(0), 0., 1.),
                    _ => {
                        let delta = (self.v.mouse - self.area.center()) * 0.035 - self.v.pan;
                        Frame2 { origin: f.origin + delta * n(0), ..f }
                    }
                };
            }
            "lens" => {
                self.lens = Some((
                    Rect::from_center_size(pt(0), Vec2::splat(n(2).max(1.) * 2. * z)),
                    n(3).clamp(1., 6.),
                ))
            }
            "flood" => {
                self.p.rect_filled(self.area, 0, c);
            }
            "dots" => {
                let d = (n(0) * z).clamp(5., 5000.);
                let r = (n(1) * z).clamp(0., d / 2.);
                let mut y = self.area.top() + (f.origin.y - self.area.top()).rem_euclid(d);
                while y < self.area.bottom() && self.budget > 0 {
                    let mut x = self.area.left() + (f.origin.x - self.area.left()).rem_euclid(d);
                    while x < self.area.right() && self.budget > 0 {
                        self.budget -= 1;
                        self.p.circle_filled(pos2(x, y), r, c);
                        x += d;
                    }
                    y += d;
                }
            }
            "disc" => {
                self.p.circle_filled(pt(0), (n(2) * z).max(0.), c);
            }
            "ring" => {
                self.p.circle_stroke(pt(0), (n(2) * z).max(0.), Stroke::new(n(3) * z, c));
            }
            "thread" => {
                self.p.line_segment([pt(0), pt(2)], Stroke::new(n(4) * z, c));
            }
            "tie" => self.ties.push((a[0].text().into(), a[1].text().into(), Stroke::new(n(2) * z, c))),
            "polygon" | "star" | "rock" => {
                self.solid(pt(0), n(2) * z, n(3).clamp(3., 96.) as usize, name, n(4), c)
            }
            "tint" => {
                self.tint.insert(id(&a[0].node()["u"]), c);
            }
            "note" => {
                let text: String = a[0].text().chars().take(self.budget).collect();
                self.budget -= text.chars().count();
                self.label(f.child(xy(1), 0., 1.), &text, n(3), c);
            }
            "place" | "read" => {
                let read = name == "read";
                return self.element(
                    a[0].node(),
                    matches!(a[0], Val::El(_, true)),
                    f.child(xy(1), 0., 1.),
                    n(3).clamp(4., 200.),
                    c,
                    read.then(|| n(4).max(1.)),
                );
            }
            "arc" | "wave" | "spiral" => self.curve(name, a, c),
            _ => unreachable!(),
        }
        0.
    }
}

#[test]
fn animation_only_when_clock_is_read() {
    let ctx = Context::default();
    let view = View::default();
    let mut scene = Scene::new(ctx.debug_painter(), Rect::EVERYTHING, &view, None);
    scene.call("wheel", &[]);
    assert!(!view.animated.get());
    scene.call("time", &[]);
    assert!(view.animated.replace(false));
    scene.age(2);
    assert!(view.animated.get());
}
