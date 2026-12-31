use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let wall = Ink::rgb(36, 48, 34);
    let olive = Ink::rgb(74, 92, 52);
    let enamel = Ink::rgb(118, 138, 78);
    let chalk = Ink::rgb(220, 214, 188);
    let steel = Ink::rgb(168, 172, 150);
    let t = stage.time();
    stage.flood(wall);
    stage.group(stage.w()/2, stage.h()/2, 0, min(stage.w()/900, stage.h()/513)) {
        stage.rect(0, 0, 480, 300, olive);
        stage.rect(0, 0, 448, 268, enamel);
        stage.rect(0, 40+4*sin(t*5), 400, 70, olive);
        stage.rect(0, 40+4*sin(t*5), 70, 14, steel);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "h1" => { stage.place(el, 0, 0-70, 24, chalk); }
                _ => { stage.place(el, 0, 120, 15, chalk); }
            }
        }
    }
}
