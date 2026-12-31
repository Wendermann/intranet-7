use super::*;

enum Action {
    Click { t: f32, pos: Pos2, pressed: bool },
    Move { t: f32, pos: Pos2 },
    Wheel { t: f32, pos: Pos2, delta: Vec2 },
}
impl Action {
    fn time(&self) -> f32 {
        match self {
            Self::Click { t, .. } | Self::Move { t, .. } | Self::Wheel { t, .. } => *t,
        }
    }
}

pub struct Script {
    start: Instant,
    after: f32,
    path: Option<String>,
    actions: VecDeque<Action>,
}
impl Script {
    pub fn parse() -> Self {
        let mut args = std::env::args().skip(1);
        let mut script = Self { start: Instant::now(), after: 2., path: None, actions: Default::default() };
        while let Some(arg) = args.next() {
            let v = args.next().expect("brak argumentu");
            match arg.as_str() {
                "--shot" => script.path = Some(v),
                "--after" => script.after = v.parse().unwrap(),
                "--click" | "--drag" => {
                    let (points, time) = v.split_once('@').expect("X,Y@SEKUNDY lub X,Y,X2,Y2@SEKUNDY");
                    let xy: Vec<f32> = points.split([',', ':']).map(|s| s.parse().unwrap()).collect();
                    let t = time.parse().unwrap();
                    let mut pos = pos2(xy[0], xy[1]);
                    script.actions.push_back(Action::Click { t, pos, pressed: true });
                    if arg == "--drag" {
                        pos = pos2(xy[2], xy[3]);
                        script.actions.push_back(Action::Move { t, pos });
                    }
                    script.actions.push_back(Action::Click { t, pos, pressed: false });
                }
                "--wheel" => {
                    let (path, time) = v.split_once('@').expect("X,Y:DX,DY@SEKUNDY");
                    let (at, by) = path.split_once(':').expect("X,Y:DX,DY");
                    let xy: Vec<f32> = at.split(',').map(|s| s.parse().unwrap()).collect();
                    let d: Vec<f32> = by.split(',').map(|s| s.parse().unwrap()).collect();
                    let t: f32 = time.parse().unwrap();
                    let pos = pos2(xy[0], xy[1]);
                    let delta = vec2(d[0], d[1]) / 40.;
                    for i in 0..40 {
                        script.actions.push_back(Action::Wheel {
                            t: t + i as f32 * 0.016,
                            pos,
                            delta,
                        });
                    }
                }
                _ => panic!("nieznana opcja {arg}"),
            }
        }
        script.actions.make_contiguous().sort_by(|a, b| a.time().total_cmp(&b.time()));
        script
    }
    pub fn input(&mut self, input: &mut RawInput) {
        while self.actions.front().is_some_and(|a| a.time() <= self.start.elapsed().as_secs_f32()) {
            match self.actions.pop_front().unwrap() {
                Action::Click { pos, pressed, .. } => {
                    input.events.push(Event::PointerMoved(pos));
                    input.events.push(Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    });
                }
                Action::Move { pos, .. } => input.events.push(Event::PointerMoved(pos)),
                Action::Wheel { pos, delta, .. } => {
                    input.events.push(Event::PointerMoved(pos));
                    input.events.push(Event::MouseWheel {
                        unit: MouseWheelUnit::Point,
                        delta,
                        phase: TouchPhase::Move,
                        source: MouseWheelSource::Trackpad,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
        }
    }
    pub fn shot(&mut self, ctx: &Context) {
        let elapsed = self.start.elapsed().as_secs_f32();
        if let Some(action) = self.actions.front() {
            ctx.request_repaint_after(Duration::from_secs_f32((action.time() - elapsed).max(0.)));
        }
        if self.path.is_some() && elapsed < self.after {
            ctx.request_repaint_after(Duration::from_secs_f32(self.after - elapsed));
        }
        if self.start.elapsed().as_secs_f32() >= self.after
            && let Some(path) = self.path.take()
        {
            let done = ctx.clone();
            ctx.request_screenshot(move |img| {
                if let Some(dir) = std::path::Path::new(&path).parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let mut encoder = png::Encoder::new(
                    std::fs::File::create(path).unwrap(),
                    img.width() as u32,
                    img.height() as u32,
                );
                encoder.set_color(png::ColorType::Rgba);
                encoder.write_header().unwrap().write_image_data(img.as_raw()).unwrap();
                done.send_viewport_cmd(ViewportCommand::Close);
            });
        }
    }
}
