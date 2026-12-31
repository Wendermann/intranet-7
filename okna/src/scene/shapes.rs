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
    /// Klosz w pionowe pasy: kopuła zwężająca się do otworu u dołu, z cieniem na brzegach
    /// i światłem od środka. Tak wygląda balon, lampion albo parasol.
    pub(super) fn canopy(&self, a: &[Val]) {
        let n = |i: usize| a[i].num();
        let (x, y, r, h, mouth, turn, light) = (n(0), n(1), n(2).abs(), n(3).abs(), n(4), n(6), n(7).clamp(0., 1.));
        let stripes = (n(5).abs() as usize).clamp(2, 48);
        let inks = [a[8].ink(), a[9].ink()].map(|c| c.to_array().map(f32::from));
        const ROWS: usize = 16;
        const COLS: usize = 4;
        let mut mesh = Mesh::default();
        for stripe in 0..stripes {
            let edge = |i: f32| turn + TAU * (stripe as f32 + i / COLS as f32) / stripes as f32;
            // Pas odwrócony tyłem zasłaniają te z przodu.
            if edge(0.).cos() < -0.05 && edge(COLS as f32).cos() < -0.05 {
                continue;
            }
            let first = mesh.vertices.len() as u32;
            let ink = inks[stripe % 2];
            for row in 0..=ROWS {
                // Kopuła jest krótsza niż reszta i mocniej wygięta, więc dostaje więcej wierszy.
                let v = (row as f32 / ROWS as f32).powf(1.6);
                let deep = if v * h < r { v * h / r - 1. } else { (v * h - r) / (h - r).max(0.01) };
                let wide = if deep < 0. {
                    r * (1. - deep * deep).max(0.).sqrt()
                } else {
                    mouth + (r - mouth) * (deep.min(1.) * PI / 2.).cos().powf(0.85)
                };
                for col in 0..=COLS {
                    let angle = edge(col as f32);
                    let (side, front) = angle.sin_cos();
                    let side = if front < 0. { side.signum() } else { side };
                    let puff = 1. - 0.035 * ((col as f32 / COLS as f32 - 0.5) * 2.).powi(2);
                    let lit = 0.56 + 0.44 * front.max(0.).sqrt() - 0.16 * side - 0.1 * v;
                    let seam = if col == 0 || col == COLS { 0.93 } else { 1. };
                    let warm = light * (0.35 + 0.65 * v) * (0.55 + 0.45 * front.max(0.));
                    let mix = |i: usize, glow: f32| {
                        (ink[i] * lit * seam * (1. - warm * 0.35) + glow * warm * 0.62 + ink[i] * warm * 0.3).min(255.) as u8
                    };
                    let c = Color32::from_rgba_unmultiplied(mix(0, 255.), mix(1, 214.), mix(2, 130.), ink[3] as u8);
                    mesh.colored_vertex(self.f.point(vec2(x + side * wide * puff, y - h / 2. + v * h)), c);
                }
            }
            let wide = COLS as u32 + 1;
            for row in 0..ROWS as u32 {
                for col in 0..COLS as u32 {
                    let k = first + row * wide + col;
                    mesh.add_triangle(k, k + 1, k + wide);
                    mesh.add_triangle(k + 1, k + wide, k + wide + 1);
                }
            }
        }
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
