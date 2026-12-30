use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let night = Ink::rgb(13, 25, 48);
    let deep = Ink::rgb(20, 40, 68);
    let wire = Ink::rgb(58, 91, 115);
    let mint = Ink::rgb(98, 225, 204);
    let paper = Ink::rgb(255, 241, 211);
    let gold = Ink::rgb(255, 183, 97);
    let t = stage.time();
    let scale = min(stage.w() / 855, stage.h() / 686);
    stage.flood(night);
    stage.depth(0.6) {
        stage.dots(28, 1, deep);
    }
    stage.group(stage.w()/2, stage.h()/2, 0, scale) {
        let phase = t * 1.7 + stage.wheel() / 120;
        stage.disc(0, 0, 241, night);
        stage.ring(0, 0, 238, 1, wire);
        stage.ring(0, 0, 216, 2, gold);
        stage.disc(0, 0, 207, deep);
        for j in 0..84 {
            stage.group(0, 0, j*6.283185/84, 1) {
                if j%7 == 0 {
                    stage.thread(0, 222, 0, 232, 3, gold);
                } else {
                    stage.thread(0, 224, 0, 229, 1.5, wire);
                }
            }
        }
        stage.group(0, 0, t/12, 1) {
            for j in 0..7 {
                stage.orbit(264, j*6.283185/7) {
                    stage.star(0, 0, 9, 4, 0.33, gold);
                }
            }
        }
        stage.note("I N T R A N E T    /    7", 0, -311, 14, mint);
        stage.note("Stuknij, żeby zagrać we wszystkich kartach. Wycisz głośnikiem na karcie.", 0, 309, 16, paper);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "h1" => {
                    stage.arc(el, 0, 0, 44, 165, -1.5708, paper);
                }
                "button" if el.touched() => {
                    stage.group(0, 6, -0.05, 1.06) {
                        stage.place(el, 0, 0, 19, mint);
                    }
                }
                "button" => {
                    stage.place(&el, 0, 11, 19, night);
                    stage.place(el, 0, 6, 19, gold);
                }
                "canvas" => { stage.place(el, 0, 43, 14, mint); }
                "small" => { stage.place(el, 0, 68, 14, paper); }
                "p" => {
                    let age = el.age();
                    let pulse = sqrt(el.number("gain")) * max(0, 1-age/0.85);
                    let pitch = el.number("pitch") / 60;
                    for j in 0..171 {
                        let x = (j - 85) * 9;
                        if abs(x) > 241 {
                            let h = 3 + pulse * (24 + 18*cos(x/35)) * (1 + sin(x*pitch/19 + phase));
                            stage.thread(x, -h, x, h, 3, wire);
                        }
                    }
                    for j in 0..4 {
                        stage.ring(0, 0, 94 + 8*j + pulse*(10+6*sin(phase+j*pitch)), 1+pulse, wire);
                    }
                    for j in 0..11 {
                        let x = j*8 - 40;
                        let h = 3 + pulse*(1+cos(x/17)) * (7+5*sin(phase+x*pitch));
                        stage.thread(x, -51-h, x, -51+h, 3, mint);
                    }
                    stage.wave(el, 0, 150, 21, 5, 205, age, mint);
                }
                _ => { stage.place(el, 0, 150, 16, mint); }
            }
        }
    }
}
