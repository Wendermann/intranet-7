//! Obraz (`canvas`, `video`, `img`) rozpięty na szkle albo na tkaninie zamiast na płaskim prostokącie.
use super::*;

/// Punkt siatki: miejsce w układzie elementu, miejsce w obrazie i jasność.
type Knot = (Vec2, Vec2, f32);

impl Scene<'_> {
    fn stretched(&mut self, el: &Val, f: Frame2, size: Vec2, grid: [usize; 2], ink: Color32, knot: impl Fn(f32, f32) -> Knot) {
        let Val::El(node, live) = el else { return };
        let u = id(&node["u"]);
        let Some(tex) = self.v.images.get(&u) else { return };
        let [cols, rows] = grid;
        let mut mesh = Mesh::with_texture(tex.id());
        for j in 0..=rows {
            for i in 0..=cols {
                let (at, uv, light) = knot(i as f32 / cols as f32, j as f32 / rows as f32);
                let [r, g, b, _] = ink.to_array().map(|c| (c as f32 * light) as u8);
                let color = Color32::from_rgba_premultiplied(r, g, b, ink.a());
                mesh.vertices.push(epaint::Vertex { pos: f.point(at), uv: uv.to_pos2(), color });
            }
        }
        let step = cols as u32 + 1;
        for j in 0..rows as u32 {
            for i in 0..cols as u32 {
                let a = j * step + i;
                mesh.add_triangle(a, a + 1, a + step);
                mesh.add_triangle(a + 1, a + step, a + step + 1);
            }
        }
        let pixels = tex.resolution_vec2();
        self.p.add(mesh);
        self.hit(u, f, Rect::from_center_size(Pos2::ZERO, size), pixels, *live);
    }
    /// Kula: środek obrazu powiększony, brzeg ściśnięty, a `twist` skręca go jak wir.
    pub(super) fn globe(&mut self, a: &[Val], ink: Color32) {
        let n = |i: usize| a[i].num();
        let (r, bend, twist) = (n(3).max(1.), n(4).clamp(0., 1.), n(5));
        let f = self.f.child(vec2(n(1), n(2)), 0., 1.);
        let grid = [64, if twist == 0. { 12 } else { 24 }];
        self.stretched(&a[0], f, Vec2::splat(2. * r), grid, ink, |turn, far| {
            let deep = far * (1. - bend) + bend * far.asin() * 2. / std::f32::consts::PI;
            let angle = turn * TAU;
            let from = Vec2::angled(angle + twist * (1. - far) * (1. - far));
            (Vec2::angled(angle) * far * r, Vec2::splat(0.5) + from * deep * 0.5, 1.)
        });
    }
    /// Tkanina wisząca za górny brzeg: im niżej, tym mocniej faluje, a fałdy łapią cień.
    pub(super) fn drape(&mut self, a: &[Val], ink: Color32) {
        let n = |i: usize| a[i].num();
        let (w, h, fold, phase) = (n(3).max(1.), n(4).max(1.), n(5), n(6));
        let f = self.f.child(vec2(n(1), n(2)), 0., 1.);
        self.stretched(&a[0], f, vec2(w, h), [36, 14], ink, |x, y| {
            let sway = fold * (0.25 + 0.75 * y);
            let at = vec2(
                (x - 0.5) * w + sway * 0.7 * (x * 7. + y * 2.6 + phase * 0.8).sin(),
                (y - 0.5) * h + sway * 0.6 * (x * 11. + phase).sin() * y,
            );
            let shade = (x * 21. + y * 1.8 + phase * 0.6).sin() * 0.5 + 0.5;
            (at, vec2(x, y), 1. - (fold.abs() * 0.022).min(0.25) * shade * (0.4 + 0.6 * y))
        });
    }
}
