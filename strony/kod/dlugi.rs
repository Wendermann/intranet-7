use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let room = Ink::rgb(48, 28, 24);
    let oak = Ink::rgb(92, 58, 36);
    let leather = Ink::rgb(122, 42, 48);
    let linen = Ink::rgb(214, 196, 164);
    let copper = Ink::rgb(184, 112, 64);
    let ink = Ink::rgb(36, 22, 18);
    let t = stage.time();
    let scale = min(stage.w()/900, stage.h()/513);
    stage.flood(room);
    stage.group(stage.w()/2, stage.h()/2-8, 0, scale) {
        stage.rect(0, 0, 280, 360, oak);
        stage.rect(0, 0, 248, 328, leather);
        stage.thread(0-90, 0-140, 0-90, 140, 6, linen);
        stage.thread(90, 0-140, 90, 140, 6, linen);
        stage.rect(0-70, 0-36, 70, 140, linen);
        stage.rect(86, 0-24, 70, 140, linen);
        for j in 0..5 {
            let y = 0-86 + j*28;
            stage.thread(0-104, y, 0-36, y, 2, copper);
            stage.thread(52, y+8, 120, y+8, 2, copper);
        }
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "slug" => {
                    let out = el.glide("out");
                    let tug = 0 - el.pull_y()/80;
                    let mut lift = out + tug;
                    if lift < 0 { lift = 0; }
                    if lift > 1.2 { lift = 1.2; }
                    let y = 28 - lift*70;
                    stage.handle(&el, 8, y, 90, 120);
                    stage.rect(8, y, 78, 18, copper);
                    stage.thread(8, y, 8, 130, 3, linen);
                    for (k, cord) in el.into_iter().enumerate() {
                        stage.place(cord, 8, y, 13, ink);
                    }
                }
                "p" if el.id() == "left" => {
                    stage.place(el, 0-70, 0-36, 18, ink);
                }
                "p" if el.id() == "right" => {
                    stage.place(el, 86, 0-24, 22, ink);
                }
                "p" if el.id() == "mark" => {
                    if el.glide("show") > 0.15 {
                        stage.rect(0, 0-208, 280, 34, copper);
                        stage.place(el, 0, 0-208, 16, linen);
                    } else {
                        stage.place(el, 0, 0-900, 14, copper);
                    }
                }
                "p" if el.id() == "twin" => {
                    stage.place(el, 0, 214, 15, linen);
                }
                "p" => { stage.place(el, 0, 188, 14, copper); }
                _ => { stage.place(el, 0, 0, 14, linen); }
            }
        }
        stage.note("widok z boku  ·  szpara U+2003", 0, 0-238, 14, linen);
        let sway = 4*sin(t*1.8);
        stage.disc(0-90, 0-148+sway, 8, copper);
        stage.disc(90, 0-148-sway, 8, copper);
    }
}
