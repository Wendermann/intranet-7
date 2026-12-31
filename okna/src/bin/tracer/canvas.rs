use super::*;

pub fn icon(p: &Painter, o: Pos2, k: &str, z: f32) {
    let at = |x, y| o + vec2(x, y) * z;
    let line = |a, b, c| {
        p.line_segment([a, b], Stroke::new(1.7 * z, c));
    };
    let light = C::from_rgb(144, 206, 221);
    let teal = C::from_rgb(46, 134, 165);
    let grey = C::from_rgb(186, 195, 202);
    let box_at = |x, y, w, h, c| {
        p.rect(
            Rect::from_center_size(at(x, y), vec2(w, h) * z),
            2,
            c,
            Stroke::new(1.3 * z, INK),
            StrokeKind::Inside,
        );
    };
    match k {
        "router" => {
            for y in [5., -5.] {
                p.add(Shape::ellipse_filled(at(0., y), vec2(24., 12.) * z, if y > 0. { BLUE } else { teal }));
                p.add(Shape::ellipse_stroke(at(0., y), vec2(24., 12.) * z, Stroke::new(1.3 * z, INK)));
            }
            for x in [-1., 1.] {
                line(at(x * 24., -5.), at(x * 24., 5.), INK);
                p.arrow(at(2. * x, -4.), vec2(x * 14., 6.) * z, Stroke::new(2. * z, C::WHITE));
                p.arrow(at(16. * x, -12.), vec2(-x * 13., 6.) * z, Stroke::new(2. * z, C::WHITE));
            }
        }
        "switch" => {
            box_at(0., 1., 56., 26., BLUE);
            box_at(0., -6., 56., 15., teal);
            for i in 0..8 {
                box_at(-21. + i as f32 * 6., 7., 5., 5., light);
            }
            for d in [-1., 1.] {
                p.arrow(at(-14. * d, -6. + 3. * d), vec2(28. * d, 0.) * z, Stroke::new(1.6 * z, C::WHITE));
            }
        }
        "pc" => {
            box_at(0., 11., 10., 9., grey);
            box_at(0., -5., 40., 29., grey);
            box_at(0., -6., 33., 20., light);
            line(at(-13., 0.), at(-4., -11.), C::WHITE);
            box_at(0., 17., 42., 6., grey);
            line(at(-14., 17.), at(14., 17.), C::WHITE);
        }
        "server" => {
            box_at(0., 0., 28., 43., grey);
            for y in [-14., -5., 4.] {
                box_at(0., y, 22., 7., INK);
                p.circle_filled(at(-7., y), 1.6 * z, C::LIGHT_GREEN);
                line(at(-2., y), at(8., y), light);
            }
            box_at(0., 14., 20., 4., BLUE);
        }
        _ => {
            line(at(-20., 14.), at(20., -14.), INK);
            for d in [-1., 1.] {
                box_at(19. * d, -14. * d, 12., 10., teal);
            }
        }
    }
}
fn world(d: &Value) -> Pos2 {
    pos2(num(&d["x"]), num(&d["y"]))
}

const BADGE_R: f32 = 8.;

fn caption_gap(z: f32) -> f32 {
    3. * z + 2.
}

fn caption_height(title_h: f32, addr_h: f32, z: f32) -> f32 {
    title_h + caption_gap(z) + addr_h + 4.
}

fn caption_offset(height: f32, z: f32) -> f32 {
    (25. * z).max(17. * z + BADGE_R + 2.) + 6. + height * 0.5
}

fn caption_line_dy(title_h: f32, addr_h: f32, z: f32) -> (f32, f32) {
    let h = caption_height(title_h, addr_h, z);
    (-h * 0.5 + 2. + title_h * 0.5, h * 0.5 - 2. - addr_h * 0.5)
}

fn labeled_bounds(devices: &[Value], zoom: f32) -> Rect {
    let z = zoom.clamp(0.48, 1.25);
    let mut bounds = Rect::NOTHING;
    for d in devices {
        let p = world(d);
        let name = s(&d["name"]);
        let addr = d["address"].as_str().unwrap_or(if d["kind"] == "switch" { "L2" } else { "bez adresu" });
        let width = (name.chars().count().max(addr.chars().count()) as f32) * 8.6 * z;
        let half_w = (width * 0.5 + 18. * z).max(36. * z) + width * 0.5 + 9. * z;
        let height = caption_height(16. * z, 14. * z, z);
        let reach = caption_offset(height, z) + height * 0.5 + 10. * z;
        bounds.extend_with(pos2(p.x - half_w / zoom, p.y - reach / zoom));
        bounds.extend_with(pos2(p.x + half_w / zoom, p.y + reach / zoom));
    }
    bounds
}

fn caption(o: Pos2, width: f32, height: f32, z: f32, cables: &[(Pos2, Pos2)], occupied: &[Rect]) -> Pos2 {
    let dx = width / 2. + 9. * z;
    let dist = caption_offset(height, z);
    let below = o + vec2(0., dist);
    let above = o - vec2(0., dist);
    [below, below + vec2(dx, 0.), below - vec2(dx, 0.), above, above + vec2(dx, 0.), above - vec2(dx, 0.)]
        .into_iter()
        .find(|&center| {
            let label = Rect::from_center_size(center, vec2(width + 6., height));
            !occupied.iter().any(|r| label.intersects(*r))
                && !cables.iter().any(|&(a, b)| {
                    let v = b - a;
                    let t = ((center - a).dot(v) / v.length_sq().max(1.)).clamp(0., 1.);
                    label.contains(a + v * t)
                })
        })
        .unwrap_or(below)
}

#[test]
fn caption_avoids_vertical_link() {
    let origin = pos2(100., 100.);
    let c = caption(origin, 60., 36., 1., &[(origin, pos2(100., 300.))], &[]);
    assert!((c.x - origin.x).abs() > 30.);
}

#[test]
fn labeled_bounds_include_lotnisko_caption() {
    let devices = [json!({"name":"lotnisko","kind":"server","address":"2.0.0.0.1:2","x":640,"y":50})];
    let bounds = labeled_bounds(&devices, 1.);
    assert!(bounds.min.y < 50.);
    assert!(bounds.max.y > 50.);
    assert!(bounds.min.x < 640.);
    assert!(bounds.max.x > 640.);
}
impl State {
    pub fn canvas(&mut self, ui: &mut Ui, c: &Client, t: f64) {
        let (r, b) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let p = ui.painter_at(r);
        if self.net.is_null() {
            p.text(r.center(), Align2::CENTER_CENTER, "Łączenie z rdzeniem…", FontId::proportional(16.), INK);
            return;
        }
        let devices = list(&self.net["devices"]);
        if self.fit {
            let mut bounds = Rect::NOTHING;
            for d in devices {
                bounds.extend_with(world(d))
            }
            if devices.is_empty() {
                bounds = r
            } else {
                for _ in 0..4 {
                    let zoom = ((r.width() - 148.) / bounds.width().max(1.))
                        .min((r.height() - 118.) / bounds.height().max(1.))
                        .clamp(0.2, 1.45);
                    bounds = labeled_bounds(devices, zoom);
                }
            }
            self.zoom = ((r.width() - 148.) / bounds.width().max(1.))
                .min((r.height() - 118.) / bounds.height().max(1.))
                .clamp(0.2, 1.45);
            self.pan = -bounds.center().to_vec2() - vec2(0., 14.) / self.zoom;
            self.fit = false;
        }
        let mouse = b.interact_pointer_pos().or_else(|| b.hover_pos()).unwrap_or(Pos2::ZERO);
        if b.hovered() {
            let dz = ui.input(|i| i.smooth_scroll_delta.y);
            let old = self.zoom;
            self.zoom = (old * (dz * 0.003).exp()).clamp(0.2, 4.);
            self.pan += (mouse - r.center()) * (1. / self.zoom - 1. / old);
        }
        let zoom = self.zoom;
        let z = zoom.clamp(0.48, 1.25);
        let origin = r.center() + self.pan * zoom;
        let position = |d: &Value| origin + world(d).to_vec2() * zoom;
        let hit = |a: Pos2| {
            devices.iter().rev().find(|d| {
                let v = (position(d) - a) / z;
                v.x.abs() < 32. && (-90. ..=40.).contains(&v.y)
            })
        };
        if b.drag_started() {
            let start = ui.input(|i| i.pointer.press_origin()).unwrap_or(mouse);
            if let Some(d) = hit(start)
                && self.tool.is_empty()
            {
                self.selected = s(&d["id"]).into();
                self.link.clear();
                self.drag = Some((self.selected.clone(), position(d) - start.to_vec2()));
            }
        }
        let mut points: HashMap<_, _> = devices.iter().map(|d| (s(&d["id"]), position(d))).collect();
        if let Some((key, delta)) = &self.drag {
            let target = mouse + delta.to_vec2();
            if let Some(point) = points.get_mut(key.as_str()) {
                *point = target;
            }
            if b.drag_stopped() {
                let v = (target - origin) / zoom;
                c.send(json!({"t":"move","id":key,"x":v.x,"y":v.y}));
                self.drag = None;
            }
        } else if b.dragged() {
            self.pan += b.drag_delta() / zoom
        }
        let mut cable = None;
        let mut occupied = Vec::new();
        let mut cables = Vec::new();
        for l in list(&self.net["links"]) {
            let key = s(&l["id"]);
            let (Some(&a), Some(&end)) = (points.get(s(&l["a"][0])), points.get(s(&l["b"][0]))) else {
                continue;
            };
            let v = end - a;
            cables.push((a, end));
            let mid = a + v * ((mouse - a).dot(v) / v.length_sq().max(1.)).clamp(0., 1.);
            if mid.distance(mouse) < 6. {
                cable = Some(key)
            }
            let selected = key == self.link;
            p.line_segment([a, end], if selected { Stroke::new(4., BLUE) } else { Stroke::new(2., INK) });
            let lamp = if l["blocked"] == true {
                C::ORANGE
            } else if l["up"] != true {
                C::RED
            } else if !self.sim() && self.blink.get(key).is_some_and(|end| *end > t) {
                C::YELLOW
            } else {
                C::from_rgb(36, 210, 80)
            };
            for x in [a, end] {
                let dir = ((a + v * 0.5) - x).normalized();
                let d = if dir.y > 0.85 {
                    62. / dir.y
                } else if dir.y > 0.6 {
                    44.
                } else {
                    35.
                };
                let point = x + dir * (d * z).min(v.length() * 0.46);
                occupied.push(Rect::from_center_size(point, Vec2::splat(9. * z)));
                p.circle(point, 4. * z, lamp, Stroke::new(1., INK));
            }
        }
        if let Some(&start) = points.get(self.first.as_str())
            && b.hovered()
        {
            p.add(Shape::dashed_line(&[start, mouse], Stroke::new(2., BLUE), 7., 4.));
        }
        for d in devices {
            let key = s(&d["id"]);
            let o = points[key];
            let a = Rect::from_center_size(o, vec2(62., 50.) * z);
            occupied.push(a);
            if self.selected == key || self.first == key || b.hovered() && a.contains(mouse) {
                p.rect(a, 5, C::from_rgb(225, 241, 253), Stroke::new(1.5, BLUE), StrokeKind::Inside);
            }
            icon(&p, o, s(&d["kind"]), z);
            if d["on"] != true {
                let pos = o + vec2(20., -15.) * z;
                occupied.push(Rect::from_center_size(pos, Vec2::splat(14.)));
                p.circle(pos, 6., C::RED, Stroke::new(1., C::WHITE));
            }
            if id(&d["pending"]) > 0 {
                let pos = o + vec2(-22., -17.) * z;
                occupied.push(Rect::from_center_size(pos, Vec2::splat(BADGE_R * 2. + 2.)));
                p.circle_filled(pos, BADGE_R, C::from_rgb(254, 193, 83));
                p.text(pos, Align2::CENTER_CENTER, id(&d["pending"]), FontId::proportional(11.), INK);
            }
        }
        for d in devices {
            let o = points[s(&d["id"])];
            let addr =
                d["address"].as_str().unwrap_or(if d["kind"] == "switch" { "L2" } else { "bez adresu" });
            let title = p.layout_no_wrap(s(&d["name"]).into(), FontId::proportional(14. * z), INK);
            let number = p.layout_no_wrap(addr.into(), FontId::proportional(12. * z), BLUE);
            let height = caption_height(title.size().y, number.size().y, z);
            let (name_dy, addr_dy) = caption_line_dy(title.size().y, number.size().y, z);
            let center = caption(o, title.size().x.max(number.size().x), height, z, &cables, &occupied);
            let name_rect = Rect::from_center_size(center + vec2(0., name_dy), title.size());
            let addr_rect = Rect::from_center_size(center + vec2(0., addr_dy), number.size());
            occupied.push(Rect::from_center_size(center, vec2(title.size().x.max(number.size().x) + 6., height)));
            p.rect_filled(name_rect.expand(1.), 1, C::WHITE);
            p.rect_filled(addr_rect.expand(1.), 1, C::WHITE);
            p.galley(name_rect.min, title, INK);
            p.galley(addr_rect.min, number, BLUE);
        }
        let mut envelope = None;
        if self.sim() {
            let now = self.now(t);
            for f in &self.flights {
                let (Some(&a), Some(&end)) = (points.get(s(&f["from"])), points.get(s(&f["to"]))) else {
                    continue;
                };
                let start = f["t0"].as_f64().unwrap_or_default();
                if now + 0.0001 < start {
                    continue;
                }
                let frac =
                    ((now - start) / (f["t1"].as_f64().unwrap_or_default() - start)).clamp(0., 1.) as f32;
                let v = end - a;
                let margin = (45. * z / v.length()).min(0.43);
                let center = a + v * (margin + frac * (1. - 2. * margin));
                let normal = v.normalized().rot90();
                let packet = |offset| Rect::from_center_size(center + normal * offset, vec2(26., 17.));
                let rect = [0., 16., -16., 32., -32., 48., -48., 64., -64.]
                    .into_iter()
                    .map(packet)
                    .find(|r| !occupied.iter().any(|other| r.expand(2.).intersects(*other)))
                    .unwrap_or_else(|| packet(0.));
                let pt = rect.center();
                if center.distance(pt) > 20. {
                    p.line_segment([center, pt], Stroke::new(1., color(s(&f["kind"]))));
                }
                occupied.push(rect);
                if rect.contains(mouse) {
                    envelope = Some(id(&f["id"]))
                }
                p.rect(rect, 2, color(s(&f["kind"])), Stroke::new(1., INK), StrokeKind::Outside);
                p.add(Shape::line(
                    vec![rect.left_top(), pt + vec2(0., 2.), rect.right_top()],
                    Stroke::new(1.5, C::WHITE),
                ));
            }
        }
        if !b.clicked() {
            return;
        }
        if let Some(n) = envelope {
            c.send(json!({"t":"pdu","n":n}));
            return;
        }
        if TOOLS[..4].iter().any(|(k, _)| *k == self.tool) {
            let v = (mouse - origin) / zoom;
            c.send(json!({"t":"add","kind":self.tool,"x":v.x,"y":v.y}));
            self.choose("");
            return;
        }
        if let Some(d) = hit(mouse) {
            let key = s(&d["id"]);
            if !self.tool.is_empty() {
                if self.first.is_empty() {
                    self.first = key.into()
                } else if self.first != key {
                    c.send(if self.tool == "connect" {
                        json!({"t":"connect","a":self.first,"b":key})
                    } else {
                        json!({"t":"ping","from":self.first,"to":key})
                    });
                    self.choose("");
                }
            } else {
                self.selected = key.into();
                self.link.clear();
                if b.double_clicked() {
                    if d["kind"] == "pc" {
                        let device = key.to_owned();
                        std::thread::spawn(move || {
                            std::process::Command::new("bin/przegladarka")
                                .args(["--device", &device])
                                .status()
                        });
                    } else {
                        self.dialog.open(c, key)
                    }
                }
            }
        } else if self.tool.is_empty() {
            self.selected.clear();
            self.link = cable.unwrap_or_default().into()
        }
    }
}
