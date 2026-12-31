use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let soot = Ink::rgb(28, 24, 20);
    let iron = Ink::rgb(62, 48, 38);
    let brass = Ink::rgb(212, 164, 58);
    let enamel = Ink::rgb(232, 214, 168);
    let lamp = Ink::rgb(232, 92, 36);
    let t = stage.time();
    stage.flood(soot);
    stage.group(stage.w()/2, stage.h()/2, 0, min(stage.w()/900, stage.h()/513)) {
        stage.rect(0, 0, 520, 340, iron);
        stage.rect(0, 0, 492, 312, Ink::rgb(46, 38, 32));
        stage.disc(150, 0-70, 14, brass);
        stage.group(150, 0-70, 0-0.2+0.15*sin(t*2), 1) {
            stage.thread(0, 0, 0, 130, 14, brass);
            stage.disc(0, 138, 22, lamp);
        }
        stage.disc(0-150, 0-40, 40, soot);
        stage.ring(0-150, 0-40, 38, 4, brass);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "h1" => { stage.place(el, 0, 118, 26, enamel); }
                _ => { stage.place(el, 0, 152, 15, brass); }
            }
        }
    }
}
