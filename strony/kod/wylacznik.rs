use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let soot = Ink::rgb(28, 24, 20);
    let iron = Ink::rgb(62, 48, 38);
    let rust = Ink::rgb(168, 72, 32);
    let brass = Ink::rgb(212, 164, 58);
    let enamel = Ink::rgb(232, 214, 168);
    let ink = Ink::rgb(36, 28, 20);
    let lamp = Ink::rgb(232, 92, 36);
    let steel = Ink::rgb(122, 128, 130);
    let t = stage.time();
    let scale = min(stage.w()/900, stage.h()/513);
    stage.flood(soot);
    stage.dots(26, 1.4, iron);
    stage.group(stage.w()/2, stage.h()/2, 0, scale) {
        stage.rect(0, 8, 640, 430, iron);
        stage.rect(0, 8, 612, 402, Ink::rgb(46, 38, 32));
        for j in 0..8 {
            let x = 0-280 + (j%4)*186;
            let y = 0-176 + floor(j/4)*352;
            stage.disc(x, y, 7, brass);
            stage.disc(x, y, 3, soot);
        }
        for j in 0..3 {
            let gx = 0-196;
            let gy = 0-118 + j*100;
            stage.disc(gx, gy, 42, Ink::rgb(22, 20, 18));
            stage.ring(gx, gy, 40, 4, brass);
            stage.ring(gx, gy, 30, 1, steel);
            let needle = 0.7 + 0.35*sin(t*3.1 + j);
            stage.group(gx, gy, needle, 1) {
                stage.thread(0, 8, 0, 0-26, 3, lamp);
            }
            stage.disc(gx, gy, 5, brass);
        }
        stage.rect(188, 0-20, 18, 230, steel);
        stage.disc(188, 0-122, 16, brass);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "lever" => {
                    let down = el.glide("down");
                    let tug = el.pull_y()/90;
                    let mut swing = down + tug;
                    if swing < 0 { swing = 0; }
                    if swing > 1.15 { swing = 1.15; }
                    stage.handle(&el, 188, 0, 90, 240);
                    stage.group(188, 0-122, 0-0.55 + swing*1.35, 1) {
                        stage.thread(0, 0, 0, 138, 16, brass);
                        stage.disc(0, 146, 26, rust);
                        stage.disc(0, 146, 16, lamp);
                        for (k, grip) in el.into_iter().enumerate() {
                            stage.place(grip, 0, 146, 13, enamel);
                        }
                    }
                }
                "p" if el.id() == "plate" => {
                    stage.rect(70, 168, 250, 40, enamel);
                    stage.place(el, 70, 168, 20, ink);
                }
                "p" if el.id() == "pulse" => {
                    stage.rect(0-196, 146, 168, 30, enamel);
                    stage.place(el, 0-196, 146, 13, ink);
                }
                "p" if el.id() == "tally" => {
                    stage.place(el, 0-20, 0-148, 16, brass);
                }
                "p" => {
                    stage.place(el, 40, 206, 14, enamel);
                }
                _ => { stage.place(el, 0, 0, 14, enamel); }
            }
        }
        let blink = 0.45 + 0.55*abs(sin(t*4.2));
        stage.disc(268, 0-148, 9, Ink::rgba(232, 92, 36, 80+blink*140));
        stage.note("RSA-3 nie gasi żaru", 0-20, 0-124, 13, steel);
    }
}
