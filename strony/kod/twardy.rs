use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let shop = Ink::rgb(22, 38, 48);
    let bench = Ink::rgb(48, 72, 86);
    let metal = Ink::rgb(168, 176, 182);
    let dark = Ink::rgb(28, 34, 38);
    let brass = Ink::rgb(184, 142, 62);
    let paper = Ink::rgb(214, 222, 226);
    let t = stage.time();
    let scale = min(stage.w()/900, stage.h()/513);
    stage.flood(shop);
    stage.dots(22, 1.1, bench);
    stage.group(stage.w()/2, stage.h()/2, 0, scale) {
        stage.rect(0, 20, 760, 280, bench);
        stage.rect(0, 8, 700, 92, metal);
        stage.rect(0, 8, 676, 68, dark);
        stage.rect(0-318, 8, 18, 92, brass);
        stage.rect(318, 8, 18, 92, brass);
        for j in 0..6 {
            stage.rect(0-230 + j*52, 8, 46, 50, metal);
        }
        stage.rect(168, 8, 46, 50, metal);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "slug" => {
                    let out = el.glide("out");
                    let tug = el.pull_x()/80;
                    let mut slide = out + tug;
                    if slide < 0 { slide = 0; }
                    if slide > 1.2 { slide = 1.2; }
                    let x = 108 + slide*128;
                    stage.handle(&el, x, 8, 40, 70);
                    stage.rect(x, 8, 14, 54, brass);
                    stage.disc(x, 8, 6, paper);
                    for (k, rivet) in el.into_iter().enumerate() {
                        stage.place(rivet, x, 52, 11, brass);
                    }
                }
                "p" if el.id() == "left" => {
                    stage.place(el, 0-100, 8, 20, dark);
                }
                "p" if el.id() == "right" => {
                    stage.place(el, 168, 8, 24, dark);
                }
                "p" if el.id() == "mark" => {
                    if el.glide("show") > 0.15 {
                        stage.rect(0, 0-120, 280, 44, brass);
                        stage.place(el, 0, 0-120, 18, dark);
                    } else {
                        stage.place(el, 0, 0-900, 14, brass);
                    }
                }
                "p" if el.id() == "twin" => {
                    stage.place(el, 0, 168, 15, paper);
                }
                "p" => { stage.place(el, 0, 132, 15, brass); }
                _ => { stage.place(el, 0, 0, 14, paper); }
            }
        }
        let shine = 40 + 20*sin(t*2);
        stage.thread(0-300, 0-28, 300, 0-28, 2, Ink::rgba(214, 222, 226, shine));
        stage.note("widok z góry  ·  nit U+00A0", 0, 0-168, 14, metal);
    }
}
