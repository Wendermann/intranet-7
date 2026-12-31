use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let house = Ink::rgb(42, 16, 22);
    let velvet = Ink::rgb(112, 28, 40);
    let gold = Ink::rgb(212, 164, 48);
    let walnut = Ink::rgb(78, 48, 28);
    let paper = Ink::rgb(232, 196, 112);
    let ink = Ink::rgb(32, 20, 14);
    let cordc = Ink::rgb(196, 168, 96);
    let t = stage.time();
    let scale = min(stage.w()/900, stage.h()/513);
    stage.flood(house);
    stage.group(stage.w()/2, stage.h()/2, 0, scale) {
        stage.rect(0, 0, 700, 460, walnut);
        stage.rect(0, 18, 620, 400, velvet);
        stage.rect(0-292, 18, 56, 400, Ink::rgb(86, 20, 30));
        stage.rect(292, 18, 56, 400, Ink::rgb(86, 20, 30));
        stage.rect(0, 0-188, 640, 28, gold);
        for j in 0..9 {
            stage.disc(0-280 + j*70, 0-188, 8, gold);
        }
        stage.rect(0, 168, 620, 36, walnut);
        stage.thread(0, 0-174, 0, 0-40, 3, cordc);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "cord" => {
                    let bow = el.glide("bow");
                    let tug = el.pull_y()/70;
                    let mut drop = bow + tug;
                    if drop < 0 { drop = 0; }
                    if drop > 1.2 { drop = 1.2; }
                    let sway = sin(t*1.6)*0.08;
                    stage.handle(&el, 210, 40, 70, 280);
                    stage.thread(210, 0-174, 210, 40+drop*50, 4, cordc);
                    stage.disc(210, 48+drop*50, 10, gold);
                    stage.group(0, 10+drop*18, sway, 1) {
                        stage.disc(0, 0-52, 28, paper);
                        stage.rect(0, 18, 70, 88, paper);
                        stage.thread(0-34, 8, 0-70, 40+drop*20, 8, paper);
                        stage.thread(34, 8, 70, 40+drop*20, 8, paper);
                        stage.thread(0-16, 62, 0-22, 118, 8, paper);
                        stage.thread(16, 62, 22, 118, 8, paper);
                        stage.disc(0-10, 0-56, 4, ink);
                        stage.disc(10, 0-56, 4, ink);
                        stage.thread(0-8, 0-40, 8, 0-40+drop*6, 2, ink);
                    }
                    for (k, knot) in el.into_iter().enumerate() {
                        stage.place(knot, 210, 78+drop*50, 13, gold);
                    }
                }
                "p" if el.id() == "sign" => {
                    stage.rect(0, 0-128, 168, 36, paper);
                    stage.place(el, 0, 0-128, 20, ink);
                }
                "p" if el.id() == "plaque" => {
                    let show = el.glide("show");
                    if show > 0.08 {
                        stage.group(0-168, 0-8, 0, 0.7+show*0.3) {
                            stage.rect(0, 0, 150, 40, gold);
                            stage.place(el, 0, 0, 20, ink);
                        }
                    } else {
                        stage.place(el, 0, 0-900, 16, gold);
                    }
                }
                "p" if el.id() == "punch" => {
                    if el.glide("show") > 0.2 {
                        stage.place(el, 0, 214, 15, paper);
                    } else {
                        stage.place(el, 0, 0-900, 14, paper);
                    }
                }
                "p" => { stage.place(el, 0, 214, 15, gold); }
                _ => { stage.place(el, 0, 0, 14, paper); }
            }
        }
    }
}
