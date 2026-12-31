use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let wall = Ink::rgb(36, 48, 34);
    let olive = Ink::rgb(74, 92, 52);
    let enamel = Ink::rgb(118, 138, 78);
    let cavity = Ink::rgb(22, 40, 38);
    let manila = Ink::rgb(196, 156, 86);
    let chalk = Ink::rgb(220, 214, 188);
    let stamp = Ink::rgb(148, 42, 38);
    let ink = Ink::rgb(28, 32, 24);
    let steel = Ink::rgb(168, 172, 150);
    let t = stage.time();
    let scale = min(stage.w()/900, stage.h()/513);
    stage.flood(wall);
    stage.dots(30, 1.2, olive);
    stage.group(stage.w()/2, stage.h()/2, 0, scale) {
        stage.rect(0, 0-20, 560, 400, olive);
        stage.rect(0, 0-20, 528, 368, enamel);
        stage.rect(0, 0-168, 500, 70, olive);
        stage.rect(0, 70, 500, 160, cavity);
        for j in 0..4 {
            stage.disc(0-230, 0-150 + j*86, 6, steel);
            stage.disc(230, 0-150 + j*86, 6, steel);
        }
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "drawer" => {
                    let open = el.glide("open");
                    let tug = el.pull_y()/120;
                    let mut slide = open + tug;
                    if slide < 0 { slide = 0; }
                    if slide > 1.15 { slide = 1.15; }
                    let y = 78 + slide*34;
                    stage.handle(&el, 0, y, 500, 120);
                    if slide > 0.2 {
                        stage.rect(0-140, y-78, 70, 96, manila);
                        stage.rect(0, y-82, 70, 100, Ink::rgb(176, 138, 72));
                        stage.rect(140, y-76, 70, 92, manila);
                    }
                    stage.rect(0, y, 492, 108, olive);
                    stage.rect(0, y, 468, 88, enamel);
                    stage.rect(0, y, 86, 18, steel);
                    for (k, part) in el.into_iter().enumerate() {
                        match part {
                            "p" if part.id() == "pull" => {
                                stage.place(part, 0, y, 14, ink);
                            }
                            "p" if part.id() == "f1" => {
                                if slide > 0.2 { stage.place(part, 0-140, y-78, 13, ink); }
                                else { stage.place(part, 0, 0-900, 13, ink); }
                            }
                            "p" if part.id() == "f2" => {
                                if slide > 0.2 { stage.place(part, 0, y-82, 13, ink); }
                                else { stage.place(part, 0, 0-900, 13, ink); }
                            }
                            _ => {
                                if slide > 0.2 { stage.place(part, 140, y-76, 13, ink); }
                                else { stage.place(part, 0, 0-900, 13, ink); }
                            }
                        }
                    }
                }
                "p" if el.id() == "label" => {
                    stage.rect(0, 0-168, 430, 40, chalk);
                    stage.place(el, 0, 0-168, 16, ink);
                }
                "p" if el.id() == "stamp" => {
                    let bob = 8*sin(t*2.4);
                    stage.group(150, 0-78+bob, 0-0.2, 1) {
                        stage.rect(0, 0, 92, 36, stamp);
                        stage.place(el, 0, 0, 13, chalk);
                    }
                }
                "p" => { stage.place(el, 0, 208, 15, chalk); }
                _ => { stage.place(el, 0, 0, 14, chalk); }
            }
        }
    }
}
