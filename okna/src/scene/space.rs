//! Geometria sceny w jednostkach świata. Współrzędne kamery to prawo, góra, przód.
use super::*;
use std::ops::{Add, Mul, Sub};
mod gpu;

#[derive(Clone, Copy, Debug, Default)]
struct V(f32, f32, f32);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + b * (-1.)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        V(self.0 * k, self.1 * k, self.2 * k)
    }
}
impl V {
    const Y: V = V(0., 1., 0.);
    fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    fn cross(self, b: Self) -> Self {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    fn unit(self) -> Self {
        self * (1. / self.dot(self).sqrt().max(1e-8))
    }
    fn turn(a: f32) -> Self {
        V(a.sin(), 0., a.cos())
    }
    fn array(self) -> [f32; 3] {
        [self.0, self.1, self.2]
    }
}
struct Camera {
    eye: V,
    right: V,
    up: V,
    forward: V,
    focus: f32,
}
impl Camera {
    fn new(eye: V, yaw: f32, pitch: f32, fov: f32) -> Self {
        let right = V(yaw.cos(), 0., -yaw.sin());
        let forward = V::turn(yaw) * pitch.cos() + V::Y * pitch.sin();
        Self {
            eye,
            right,
            forward,
            up: forward.cross(right),
            focus: 1. / (0.5 * fov.clamp(0.1, 3.)).tan(),
        }
    }
}
fn rgb(c: Color32) -> V {
    V(c.r() as f32, c.g() as f32, c.b() as f32) * (1. / 255.)
}

// Jedna tablica wierzchołków dla całej warstwy. Przezroczyste bryły sortujemy od najdalszej.
struct Batch {
    start: usize,
    len: usize,
    depth: Option<f32>,
    texture: Option<TextureId>,
}
type Vertex = [f32; 13];
pub(super) struct Space {
    camera: Camera,
    sun: (V, f32, V),
    fog: (f32, f32, V),
    lights: Vec<(V, f32, V)>,
    vertices: Vec<Vertex>,
    batches: Vec<Batch>,
    color: Color32,
}
impl Space {
    fn new(camera: Camera) -> Self {
        Self {
            camera,
            sun: (V::Y, 1., V::default()),
            fog: (1e6, 2e6, V::default()),
            lights: vec![],
            vertices: vec![],
            batches: vec![],
            color: Color32::WHITE,
        }
    }
    fn vertex(&mut self, p: V, normal: V, uv: [f32; 2], mode: f32) {
        let V(r, g, b) = rgb(self.color);
        self.vertices.push([
            p.0,
            p.1,
            p.2,
            normal.0,
            normal.1,
            normal.2,
            r,
            g,
            b,
            self.color.a() as f32 / 255.,
            uv[0],
            uv[1],
            mode,
        ]);
    }
    fn quad(&mut self, corners: [V; 4], normals: [V; 4], mode: f32) {
        let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
        for i in [0, 1, 2, 0, 2, 3] {
            self.vertex(corners[i], normals[i], uv[i], mode);
        }
    }
    fn plane(&mut self, p: V, r: V, u: V, normal: V, mode: f32) {
        self.quad([p - r + u, p + r + u, p + r - u, p - r - u], [normal; 4], mode);
    }
    fn block(&mut self, p: V, size: V, yaw: f32) {
        let z = V::turn(yaw);
        let x = V::Y.cross(z);
        let (w, h, d) = (
            x * (0.5 * size.0.abs()),
            V::Y * (0.5 * size.1.abs()),
            z * (0.5 * size.2.abs()),
        );
        for side in [-1., 1.] {
            self.plane(p + d * side, w, h, z * side, 0.);
            self.plane(p + w * side, d, h, x * side, 0.);
            self.plane(p + h * side, w, d, V::Y * side, 0.);
        }
    }
    fn spire(&mut self, p: V, lo: f32, hi: f32, height: f32, n: usize, yaw: f32) {
        let (base, top) = (p - V::Y * (height * 0.5), p + V::Y * (height * 0.5));
        let axis = |i: usize| V::turn(yaw + TAU * (i % n) as f32 / n as f32);
        let normal = |r: V| (r * height + V::Y * (lo - hi)).unit();
        for i in 0..n {
            let (a, b) = (axis(i), axis(i + 1));
            let (u, v) = if n < 9 {
                (normal((a + b) * 0.5), normal((a + b) * 0.5))
            } else {
                (normal(a), normal(b))
            };
            self.quad(
                [top + a * hi, top + b * hi, base + b * lo, base + a * lo],
                [u, v, v, u],
                0.,
            );
            for (center, r, dir) in [(top, hi, V::Y), (base, lo, V::Y * (-1.))] {
                if r > 0. {
                    for pt in [center, center + a * r, center + b * r] {
                        self.vertex(pt, dir, [0.; 2], 0.);
                    }
                }
            }
        }
    }
    fn sphere(&mut self, p: V, r: f32, cage: Option<(f32, f32)>) {
        let (yaw, pitch) = cage.unwrap_or_default();
        let size = r * self.camera.focus / (p - self.camera.eye).dot(self.camera.forward).max(0.01);
        let n = if cage.is_some() {
            12
        } else if size < 0.05 {
            6
        } else if size < 0.25 {
            10
        } else {
            18
        };
        let basis = Camera::new(p, yaw, pitch, 1.);
        let at = |i: usize, j: usize| {
            let lat = TAU * (j as f32 / n as f32 - 0.5) * 0.5;
            let lon = TAU * (i % (n * 2)) as f32 / (2 * n) as f32;
            basis.up * lat.sin() + (basis.right * lon.cos() + basis.forward * lon.sin()) * lat.cos()
        };
        let mut row: Vec<_> = (0..=2 * n).map(|i| at(i, 0)).collect();
        for j in 1..=n {
            let mut last = at(0, j);
            for i in 0..2 * n {
                let next = at(i + 1, j);
                let normals = [row[i], row[i + 1], next, last];
                if cage.is_some() {
                    if j % 2 == 0 {
                        self.beam(p + last * r, p + next * r, r * 0.006);
                    }
                    if i % 2 == 0 {
                        self.beam(p + row[i] * r, p + last * r, r * 0.006);
                    }
                } else {
                    self.quad(normals.map(|v| p + v * r), normals, 0.);
                }
                row[i] = last;
                last = next;
            }
            row[2 * n] = last;
        }
    }
    fn beam(&mut self, a: V, b: V, width: f32) {
        let side = (b - a).cross(self.camera.eye - a).unit() * (width * 0.5);
        self.quad([a - side, b - side, b + side, a + side], [V::default(); 4], 1.);
    }
    fn text(&mut self, paint: &Painter, p: V, text: &str, size: f32) {
        let galley = paint.layout_no_wrap(
            text.chars().take(256).collect(),
            FontId::proportional(44.),
            Color32::WHITE,
        );
        for row in &galley.rows {
            let mesh = &row.visuals.mesh;
            for &idx in &mesh.indices {
                let v = mesh.vertices[idx as usize];
                let d = (row.pos + v.pos.to_vec2() - galley.rect.center()) * (size / 44.);
                self.vertex(
                    p + self.camera.right * d.x - self.camera.up * d.y,
                    V::default(),
                    [v.uv.x, v.uv.y],
                    4.,
                );
            }
        }
    }
    fn batch(&mut self, start: usize, center: V, alpha: bool, texture: Option<TextureId>) {
        let len = self.vertices.len() - start;
        if len == 0 {
            return;
        }
        let depth = alpha.then(|| (center - self.camera.eye).dot(self.camera.forward));
        if !alpha
            && let Some(last) = self.batches.last_mut()
            && last.depth.is_none()
            && last.texture == texture
        {
            last.len += len;
        } else {
            self.batches.push(Batch {
                start,
                len,
                depth,
                texture,
            });
        }
    }
}

impl Scene<'_> {
    pub(super) fn spatial(&mut self, name: &str, a: &[Val], c: Color32) {
        let n = |i: usize| a[i].num();
        let v = |i: usize| V(n(i), n(i + 1), n(i + 2));
        if name == "camera" {
            self.space = Some(Space::new(Camera::new(v(0), n(3), n(4), n(5))));
            return;
        }
        if name == "show" {
            if let Some(space) = self.space.take() {
                space.paint(&self.p, self.area);
            }
            return;
        }
        let Some(world) = self.space.as_mut() else { return };
        let p = v(if matches!(name, "panel" | "label") { 1 } else { 0 });
        match name {
            "fog" => {
                world.fog = (n(0), n(1).max(n(0) + 0.01), rgb(c));
                return;
            }
            "sun" => {
                world.sun = (p.unit(), n(3).clamp(0., 1.), rgb(c));
                return;
            }
            "light" => {
                if world.lights.len() < 32 {
                    world.lights.push((p, n(3).max(0.001), rgb(c)))
                }
                return;
            }
            _ => {}
        }
        let start = world.vertices.len();
        if self.budget == 0 || start > 400_000 || c.a() == 0 {
            return;
        }
        world.color = c;
        let mut texture = None;
        match name {
            "block" => world.block(p, v(3), n(6)),
            "spire" => world.spire(
                p,
                n(3).abs(),
                n(4).abs(),
                n(5).abs(),
                n(6).clamp(3., 64.) as usize,
                n(7),
            ),
            "beam" => world.beam(p, v(3), n(6)),
            "ball" => world.sphere(p, n(3), None),
            "cage" => world.sphere(p, n(3), Some((n(4), n(5)))),
            "spark" => world.plane(p, world.camera.right * n(3), world.camera.up * n(3), V::default(), 2.),
            "panel" => {
                let Some(image) = self.v.images.get(&id(&a[0].node()["u"])) else {
                    return;
                };
                texture = Some(image.id());
                world.plane(
                    p,
                    V::Y.cross(V::turn(n(6))) * (n(4) * 0.5),
                    V::Y * (n(5) * 0.5),
                    V::default(),
                    3.,
                );
            }
            "label" => {
                texture = Some(TextureId::default());
                world.text(&self.p, p, a[0].text(), n(4));
            }
            _ => return,
        }
        self.budget = self.budget.saturating_sub((world.vertices.len() - start).div_ceil(6));
        world.batch(start, p, c.a() < 255 || name == "spark" || texture.is_some(), texture);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_axes_and_projection() {
        let v = Camera::new(V::default(), TAU / 4., 0., TAU / 4.);
        assert!((v.focus - 1.).abs() < 1e-5);
        assert!(v.forward.0 > 0.999 && v.right.2 < -0.999);
        for pitch in [-1.4, -0.45, 0., 0.3, 1.4] {
            let c = Camera::new(V::Y, 1.3, pitch, 1.12);
            assert!(c.forward.dot(c.up).abs() < 1e-5);
            assert!(c.forward.dot(c.right).abs() < 1e-5);
            assert!(c.up.cross(c.forward).dot(c.right) > 0.999);
        }
    }

    #[test]
    fn geometry_is_finite_even_on_the_camera_axis() {
        let mut w = Space::new(Camera::new(V::default(),0.,0.,1.));
        w.block(V::Y, V(3.,1.,2.), 0.9);
        assert_eq!(w.vertices.len(),36);
        w.spire(V::Y,2.,0.,3.,7,0.);
        w.sphere(V::default(),1.,None);
        w.sphere(V::Y,1.,Some((0.2,0.4)));
        w.beam(V::Y,V::Y*2.,0.05);
        assert!(w.vertices.iter().flatten().all(|v| v.is_finite()));
        assert_eq!(w.vertices.len()%3,0);
    }
}
