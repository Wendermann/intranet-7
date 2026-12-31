use super::*;
use std::f32::consts::PI;

impl Scene<'_> {
    pub(super) fn solid(&self, center: Pos2, r: f32, sides: usize, kind: &str, ratio: f32, c: Color32) {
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
    /// Czworokąt przechodzący od jednego tuszu (rogi 1 i 2) do drugiego (rogi 3 i 4).
    pub(super) fn fade(&self, corners: [Pos2; 4], from: Color32, to: Color32) {
        let mut mesh = Mesh::default();
        for (i, p) in corners.into_iter().enumerate() {
            mesh.colored_vertex(p, if i < 2 { from } else { to });
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        self.p.add(mesh);
    }
    /// Dwa koła różnej wielkości objęte wspólnym, napiętym obrysem.
    pub(super) fn limb(&self, a: Pos2, ra: f32, b: Pos2, rb: f32, c: Color32) {
        let (ra, rb) = (ra.max(0.), rb.max(0.));
        let axis = b - a;
        if axis.length() <= (ra - rb).abs() + 0.01 {
            let (center, r) = if ra > rb { (a, ra) } else { (b, rb) };
            self.p.circle_filled(center, r, c);
            return;
        }
        let turn = ((ra - rb) / axis.length()).acos();
        let steps = ((ra.max(rb)).sqrt() * 3.).clamp(8., 40.) as usize;
        let arc = |center: Pos2, r: f32, from: f32, sweep: f32| {
            (0..=steps).map(move |i| center + Vec2::angled(from + sweep * i as f32 / steps as f32) * r)
        };
        let points = arc(b, rb, axis.angle() - turn, 2. * turn)
            .chain(arc(a, ra, axis.angle() + turn, 2. * (PI - turn)))
            .collect();
        self.p.add(Shape::convex_polygon(points, c, Stroke::NONE));
    }
}
