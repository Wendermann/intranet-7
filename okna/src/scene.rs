use crate::{
    id, list, s,
    style::{Stage, Val},
};
use eframe::egui::{emath::Rot2, *};
use serde_json::Value;
use std::{cell::RefCell, collections::HashMap, f32::consts::TAU};
mod controls;
mod marker;
mod picture;
mod score;
mod shapes;
mod space;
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
    /// Okienko `crop`, poza którym elementu nie widać i nie da się w niego trafić.
    pub crop: Rect,
}
impl Hit {
    pub fn local(self, p: Pos2) -> Vec2 {
        (self.frame.inverse(p) - self.rect.min.to_vec2()) / self.rect.size().max(Vec2::splat(0.001))
            * self.pixels
    }
    pub fn contains(self, p: Pos2) -> bool {
        self.crop.contains(p) && self.rect.contains(self.frame.inverse(p).to_pos2())
    }
}
/// Element trzymany myszą albo dwoma palcami na płytce.
pub struct Grab {
    pub node: u64,
    pub frame: Frame2,
    pub start: Pos2,
}
/// Przesunięcie elementu ręką. `hand` idzie za palcem, `sent` czeka, aż strona uwzględni je
/// w DOM, a `ease` zanika tą samą sprężyną, którą `glide` dogania nową wartość.
/// Suma trzech części jest ciągła, także przy szybkim ponownym chwycie.
#[derive(Default)]
pub struct Pull {
    pub hand: Vec2,
    pub sent: Vec2,
    pub ease: Vec2,
    /// Droga hamowania po puszczeniu w ruchu: tam rzecz dojeżdża, zanim strona odpowie.
    aim: Vec2,
    speed: Vec2,
    wait: f32,
    answered: bool,
}
/// Tempo sprężyny. Rzecz puszczona z prędkością v wyhamowuje bez cofnięcia po drodze v/PACE.
const PACE: f32 = 9.;
/// Sprężyna krytycznie tłumiona: rusza łagodnie, nie przelatuje celu, 95% drogi w około 0,5 s.
/// Jest liniowa, więc odchyłki `glide` i `ease` zawsze sumują się do zera.
fn spring<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>>(
    off: &mut T,
    speed: &mut T,
    dt: f32,
) {
    let (push, fade) = (*speed + *off * PACE, (-PACE * dt).exp());
    *off = (*off + push * dt) * fade;
    *speed = (*speed - push * (PACE * dt)) * fade;
}
/// Tyle czekamy na odpowiedź strony, zanim rzecz wróci na miejsce.
const ANSWER: f32 = 0.5;
#[derive(Default)]
pub struct View {
    pub grab: Option<Grab>,
    pub pulls: HashMap<u64, Pull>,
    /// Położenie, prędkość i cel.
    pub glides: RefCell<HashMap<(u64, String), [f32; 3]>>,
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
    pub scores: score::Scores,
}
impl View {
    pub fn advance(&mut self, dt: f32) {
        self.time += dt;
        for [at, speed, to] in self.glides.get_mut().values_mut() {
            let mut off = *at - *to;
            spring(&mut off, speed, dt);
            *at = *to + off;
            if off.abs() + speed.abs() * 0.1 < to.abs().max(500.) * 1e-6 {
                (*at, *speed) = (*to, 0.);
            }
        }
        let held = self.grab.as_ref().map(|g| g.node);
        self.pulls.retain(|node, pull| {
            let mut off = pull.ease - pull.aim;
            spring(&mut off, &mut pull.speed, dt);
            pull.ease = pull.aim + off;
            if pull.sent != Vec2::ZERO {
                pull.wait += dt;
                if pull.answered || pull.wait > ANSWER {
                    pull.ease += std::mem::take(&mut pull.sent);
                    pull.aim = Vec2::ZERO;
                }
            }
            if pull.ease.length() + pull.speed.length() * 0.1 < 0.05 {
                (pull.ease, pull.speed) = Default::default();
            }
            held == Some(*node) || [pull.hand, pull.sent, pull.ease, pull.speed] != [Vec2::ZERO; 4]
        });
    }
    /// Zdarzenie `pull` wyszło do strony: przesunięcie zostaje na miejscu aż do odpowiedzi.
    /// `speed` to prędkość ręki przy puszczeniu, żeby rzecz nie zatrzymała się na czas odpowiedzi.
    pub fn commit(&mut self, node: u64, speed: Vec2) {
        if let Some(pull) = self.pulls.get_mut(&node) {
            pull.sent += std::mem::take(&mut pull.hand);
            pull.speed += speed;
            pull.aim = speed / PACE;
            pull.wait = 0.;
            pull.answered = false;
        }
    }
    /// Przyszło nowe drzewo, więc `glide` zaraz ruszy do nowych wartości.
    pub fn answer(&mut self) {
        self.pulls.values_mut().for_each(|pull| pull.answered = true);
    }
}
pub struct Scene<'a> {
    pub p: Painter,
    area: Rect,
    v: &'a View,
    f: Frame2,
    stack: Vec<(Frame2, Rect)>,
    pub hits: Vec<Hit>,
    pub lens: Option<(Rect, f32)>,
    anchors: HashMap<String, Pos2>,
    ties: Vec<(String, String, Stroke)>,
    tint: HashMap<u64, Color32>,
    budget: usize,
    space: Option<space::Space>,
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
            space: None,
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
            let clip = self.p.clip_rect();
            let crop = if clip == self.area { Rect::EVERYTHING } else { clip };
            self.hits.push(Hit { node, frame: f, rect: r, pixels, crop })
        }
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
    fn held(&self, node: u64) -> bool {
        self.v.grab.as_ref().is_some_and(|g| g.node == node)
    }
    fn pull(&self, node: u64) -> Vec2 {
        let Some(pull) = self.v.pulls.get(&node) else { return Vec2::ZERO };
        if [pull.sent, pull.ease, pull.speed] != [Vec2::ZERO; 3] {
            self.v.animated.set(true);
        }
        pull.hand + pull.sent + pull.ease
    }
    fn glide(&self, node: u64, key: &str, target: f32) -> f32 {
        let mut glides = self.v.glides.borrow_mut();
        let [at, _, to] = glides.entry((node, key.into())).or_insert([target, 0., target]);
        *to = target;
        if at != to {
            self.v.animated.set(true);
        }
        *at
    }
    fn loud(&self, node: u64, name: &str, ago: f32) -> f32 {
        self.v.animated.set(true);
        self.v.scores.loud(node, name, ago)
    }
    fn pitch(&self, node: u64, name: &str, ago: f32) -> f32 {
        self.v.animated.set(true);
        self.v.scores.pitch(node, name, ago)
    }
    fn rise(&self, node: u64, seconds: f32) -> f32 {
        let age = self.v.time - self.v.born.get(&node).copied().unwrap_or(self.v.time);
        if age < seconds {
            self.v.animated.set(true);
        }
        (age / seconds.max(0.001)).clamp(0., 1.)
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
            "camera" | "fog" | "sun" | "light" | "block" | "beam" | "spire" | "ball" | "cage"
            | "spark" | "panel" | "label" | "show" => self.spatial(name, a, c),
            "mouse_x" => return f.inverse(self.v.mouse).x,
            "mouse_y" => return f.inverse(self.v.mouse).y,
            "pop" => {
                let (outer, clip) = self.stack.pop().unwrap();
                self.f = outer;
                self.p.set_clip_rect(clip);
            }
            "crop" => {
                self.stack.push((f, self.p.clip_rect()));
                let half = vec2(n(2), n(3)).abs() * 0.5;
                let corners = [vec2(-half.x, -half.y), vec2(half.x, -half.y), half, vec2(-half.x, half.y)];
                let hole = Rect::from_points(&corners.map(|v| f.point(xy(0) + v)));
                self.p.set_clip_rect(self.p.clip_rect().intersect(hole));
            }
            "group" | "orbit" | "depth" => {
                self.stack.push((f, self.p.clip_rect()));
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
                // egui rysuje obrys na zewnątrz promienia, a promień ma być środkiem linii.
                self.p.circle_stroke(pt(0), ((n(2) - n(3) / 2.) * z).max(0.), Stroke::new(n(3) * z, c));
            }
            "thread" => {
                self.p.line_segment([pt(0), pt(2)], Stroke::new(n(4) * z, c));
            }
            "rect" => {
                let (hw, hh) = (n(2).abs() * 0.5, n(3).abs() * 0.5);
                let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
                    .map(|(x, y)| f.point(vec2(n(0) + x, n(1) + y)));
                self.p.add(Shape::convex_polygon(corners.to_vec(), c, Stroke::NONE));
            }
            "quad" => {
                self.p.add(Shape::convex_polygon([0, 2, 4, 6].map(pt).to_vec(), c, Stroke::NONE));
            }
            "globe" => self.globe(a, c),
            "drape" => self.drape(a, c),
            "fade" => self.fade([0, 2, 4, 6].map(pt), a[8].ink(), c),
            "limb" => self.limb(pt(0), n(2) * z, pt(3), n(5) * z, c),
            "canopy" => self.canopy(a),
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
            "measure" => return self.height(a[0].node(), n(1).clamp(4., 200.), n(2)),
            "handle" => {
                let size = vec2(n(3), n(4)).abs();
                let rect = Rect::from_center_size(Pos2::ZERO, size);
                self.hit(id(&a[0].node()["u"]), f.child(xy(1), 0., 1.), rect, size, true);
            }
            "write" => return self.field(a[0].node(), f.child(xy(1), 0., 1.), n(3).clamp(4., 200.), n(4), c),
            "scrawl" => return self.scrawl(a, c),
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

#[test]
fn pull_and_glide_settle_together() {
    let ctx = Context::default();
    let mut view = View::default();
    let look = |view: &View, target: f32| {
        let scene = Scene::new(ctx.debug_painter(), Rect::EVERYTHING, view, None);
        scene.glide(3, "at", target) + scene.pull(3).x
    };
    view.grab = Some(Grab { node: 3, frame: Frame2::at(Pos2::ZERO), start: Pos2::ZERO });
    view.pulls.entry(3).or_default().hand = vec2(80., 0.);
    assert_eq!(look(&view, 0.), 80.);
    view.advance(0.1);
    assert_eq!(look(&view, 0.), 80.);
    // Puszczone: stoi w miejscu, aż przyjdzie odpowiedź, a potem dojeżdża bez cofnięcia.
    view.grab = None;
    view.commit(3, Vec2::ZERO);
    for _ in 0..5 {
        view.advance(0.02);
        assert_eq!(look(&view, 0.), 80.);
    }
    view.answer();
    let mut last = 80.;
    for i in 0..200 {
        // Ponowny chwyt w trakcie dojeżdżania dokłada się do ruchu, a nie kasuje go.
        if i == 5 {
            view.pulls.entry(3).or_default().hand = vec2(1., 0.);
        }
        view.advance(0.02);
        let now = look(&view, 100.);
        assert!(now > last - 0.06 && now - last < 4., "{last} -> {now}");
        last = now;
    }
    assert!((last - 101.).abs() < 0.1);
    view.commit(3, Vec2::ZERO);
    view.answer();
    for _ in 0..200 {
        view.advance(0.02);
        look(&view, 100.);
    }
    assert!(view.pulls.is_empty());
    // Rzut: strona dolicza drogę hamowania, więc ruch jest ten sam bez względu na to, kiedy odpowie.
    let mut rest = 100.;
    for late in [1, 4, 12, 25] {
        view.pulls.entry(3).or_default().hand = vec2(20., 0.);
        view.commit(3, vec2(450., 0.));
        let (start, mut last) = (rest, rest + 20.);
        rest += 70.;
        for i in 0..200 {
            if i == late {
                view.answer();
            }
            view.advance(0.016);
            let now = look(&view, if i < late { start } else { rest });
            assert!(now > last - 0.06 && now - last < 7.3, "{late}/{i}: {last} -> {now}");
            last = now;
        }
        view.animated.set(false);
        assert_eq!(look(&view, rest), rest);
        assert!(!view.animated.get() && view.pulls.is_empty());
    }
}
