use super::*;

pub struct Script {
    start: Instant,
    after: f32,
    path: Option<String>,
    actions: VecDeque<(f32, Pos2, Option<bool>)>,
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
                    script.actions.push_back((t, pos, Some(true)));
                    if arg == "--drag" {
                        pos = pos2(xy[2], xy[3]);
                        script.actions.push_back((t, pos, None));
                    }
                    script.actions.push_back((t, pos, Some(false)));
                }
                _ => panic!("nieznana opcja {arg}"),
            }
        }
        script.actions.make_contiguous().sort_by(|a, b| a.0.total_cmp(&b.0));
        script
    }
    pub fn input(&mut self, input: &mut RawInput) {
        if self.actions.front().is_some_and(|a| a.0 <= self.start.elapsed().as_secs_f32()) {
            let (_, pos, button) = self.actions.pop_front().unwrap();
            input.events.push(Event::PointerMoved(pos));
            if let Some(pressed) = button {
                input.events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
        }
    }
    pub fn shot(&mut self, ctx: &Context) {
        let elapsed = self.start.elapsed().as_secs_f32();
        if let Some((time, _, _)) = self.actions.front() {
            ctx.request_repaint_after(Duration::from_secs_f32((time - elapsed).max(0.)));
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
