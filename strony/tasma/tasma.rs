use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let floor = Ink::rgb(206, 204, 199);
    let rubber = Ink::rgb(42, 43, 47);
    let seam = Ink::rgb(72, 74, 79);
    let steel = Ink::rgb(140, 145, 149);
    let dark = Ink::rgb(28, 28, 31);
    let paper = Ink::rgb(251, 248, 240);
    let yellow = Ink::rgb(248, 197, 38);
    let scale = min(stage.w()/1200, stage.h()/680);
    stage.flood(floor);
    for j in 0..110 {
        let x = abs(sin(j*12.99)*437.58) % 1 * stage.w();
        let y = abs(sin(j*78.23)*437.58) % 1 * stage.h();
        let mut chip = Ink::rgb(182, 178, 171);
        if j%5 == 0 { chip = Ink::rgb(190, 142, 122); }
        if j%7 == 0 { chip = Ink::rgb(135, 145, 140); }
        stage.rock(x, y, 3+j%5, 6, j, chip);
    }
    stage.group(stage.w()/2, stage.h()/2+4, 0, scale) {
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "belt" => {
                    let gap = el.glide("gap");
                    let round = el.glide("round");
                    let turn = el.glide("turn") - el.pull_x()/gap;
                    stage.handle(&el, 0, 0, 4000, 3000);
                    let shade = Ink::rgb(176, 173, 167);
                    stage.thread(-330, 14, 330, 14, 490, shade);
                    stage.disc(-330, 14, 245, shade);
                    stage.disc(330, 14, 245, shade);
                    for j in 0..2 {
                        let mut wide = 146;
                        let mut coat = steel;
                        if j == 1 { wide = 126; coat = rubber; }
                        stage.ring(-330, 0, 172, wide, coat);
                        stage.ring(330, 0, 172, wide, coat);
                        stage.thread(-330, -172, 330, -172, wide, coat);
                        stage.thread(-330, 172, 330, 172, wide, coat);
                    }
                    for j in 0..56 {
                        let run = (j*42.875 - turn*gap) % 2401;
                        let d = run - floor(run/2401 + 0.5)*2401;
                        let mut side = 1;
                        if d < 0 { side = -1; }
                        let a = abs(d);
                        if a < 330 {
                            stage.thread(d, 110, d+12*side, 234, 2, seam);
                        } else {
                            if a < 870.35 {
                                let turnaway = (a-330)/172;
                                let sx = sin(turnaway)*side;
                                let sy = cos(turnaway);
                                stage.thread(330*side+sx*110, sy*110, 330*side+sx*234, sy*234, 2, seam);
                            } else {
                                let u = (1200.35-a)*side;
                                stage.thread(u, -110, u-12*side, -234, 2, seam);
                            }
                        }
                    }
                    stage.thread(-330, 0, 330, 0, 218, steel);
                    stage.disc(-330, 0, 109, steel);
                    stage.disc(330, 0, 109, steel);
                    stage.thread(-330, 0, 330, 0, 198, floor);
                    stage.disc(-330, 0, 99, floor);
                    stage.disc(330, 0, 99, floor);
                    for (j, bag) in el.into_iter().enumerate() {
                        let run = (bag.glide("at") - turn)*gap;
                        let d = run - floor(run/round + 0.5)*round;
                        let mut side = 1;
                        if d < 0 { side = -1; }
                        let a = abs(d);
                        let mut x = a;
                        let mut y = 172;
                        if a > 330 {
                            x = 330 + 172*sin((a-330)/172);
                            y = 172*cos((a-330)/172);
                        }
                        if a > 870.35 {
                            x = 1200.35 - a;
                            y = -172;
                        }
                        let near = max(0, 1-a/171);
                        let mut coat = Ink::rgb(196, 62, 48);
                        if bag.number("hue") == 1 { coat = Ink::rgb(26, 118, 122); }
                        if bag.number("hue") == 2 { coat = Ink::rgb(116, 58, 98); }
                        if bag.number("hue") == 3 { coat = Ink::rgb(52, 84, 142); }
                        if bag.number("hue") == 4 { coat = Ink::rgb(98, 112, 44); }
                        if a < 1170 {
                            let drop = 1 - bag.rise(0.7);
                            let lift = sqrt(bag.pull_x()*bag.pull_x() + bag.pull_y()*bag.pull_y());
                            stage.group(x*side + bag.pull_x()*0.4, y + bag.pull_y() - drop*drop*160,
                                        sin(j*2.3)*0.05*(1-near) + drop*0.7, 1 + near*0.22 + min(lift/900, 0.2)) {
                                stage.thread(-68, 8+lift/12, 78, 8+lift/12, 94, Ink::rgba(0,0,0,90));
                                stage.ring(0, -48, 15, 6, dark);
                                stage.thread(-73, 0, 73, 0, 92, coat);
                                if bag.number("kind") == 0 {
                                    for k in 0..6 {
                                        stage.thread(k*26-65, -46, k*26-65, 46, 3, Ink::rgba(0,0,0,60));
                                    }
                                }
                                if bag.number("kind") == 1 {
                                    stage.thread(-46, -46, -46, 46, 11, Ink::rgb(120, 80, 44));
                                    stage.thread(46, -46, 46, 46, 11, Ink::rgb(120, 80, 44));
                                }
                                if bag.number("kind") == 2 {
                                    for k in 0..4 {
                                        stage.disc((k%2)*138-69, floor(k/2)*84-42, 11, steel);
                                    }
                                }
                                stage.thread(-61, 4, 61, 4, 58, paper);
                                stage.handle(&bag, 0, 0, 150, 100);
                                if bag.attr("ring") == "true" {
                                    stage.thread(60, -40, 72, -10, 7, yellow);
                                    stage.thread(60, -40, 50, -12, 7, yellow);
                                    stage.disc(60, -42, 9, yellow);
                                }
                                stage.read(bag, -55, -21, 16, 112, dark);
                            }
                        } else {
                            stage.place(bag, 0, -9000, 16, dark);
                        }
                    }
                    // Wylot sortowni: tu taśma znika za gumową zasłoną.
                    stage.thread(-112, -182, 112, -182, 164, Ink::rgb(98, 103, 108));
                    stage.thread(-112, -258, 112, -258, 12, yellow);
                    for j in 0..11 {
                        stage.thread(j*20-100, -226, j*20-100+3*sin(j*3+turn*9), -106, 18, dark);
                    }
                    stage.note("SORTOWNIA", 0, -240, 16, paper);
                }
                "section" => {
                    stage.thread(-346, 0, 346, 0, 168, dark);
                    stage.thread(-338, 0, 338, 0, 152, yellow);
                    stage.thread(222, 0, 338, 0, 152, dark);
                    for (j, line) in el.into_iter().enumerate() {
                        let shut = 1 - line.rise(0.12+j*0.09);
                        match line {
                            "h1" => {
                                stage.read(line, -322, -72, 25, 540, dark);
                                stage.thread(-322, -53, 212, -53, 38*shut, dark);
                            }
                            "p" => { stage.read(line, -322, -31, 16.5, 530, dark); }
                            "small" => {
                                stage.thread(-338, 58, 222, 58, 36, dark);
                                stage.read(line, -322, 46, 16, 540, yellow);
                            }
                            _ => {
                                stage.note("pierścień", 280, -42, 17, yellow);
                                stage.place(line, 280, 6, 32, yellow);
                                stage.thread(228, 6, 332, 6, 56*shut, yellow);
                            }
                        }
                    }
                }
                "h2" => { stage.read(el, -580, -336, 32, 420, dark); }
                "p" if el.id() == "count" => { stage.read(el, -580, -287, 17, 400, dark); }
                "p" if el.id() == "lost" => {
                    let mut tilt = 0.05;
                    if el.touched() { tilt = -0.05; }
                    stage.group(470, -291, tilt, 1) {
                        stage.thread(-62, -60, -62, -26, 3, steel);
                        stage.thread(62, -60, 62, -26, 3, steel);
                        stage.thread(-104, 4, 104, 4, 64, Ink::rgb(196, 62, 48));
                        stage.handle(&el, 0, 4, 208, 64);
                        stage.note("Bagaż zaginiony", 0, -11, 16, paper);
                        stage.place(el, 0, 15, 20, paper);
                    }
                }
                "p" if el.id() == "hint" => {
                    stage.handle(&el, 0, 297, 380, 40);
                    stage.place(el, 0, 297, 19, dark);
                }
                _ => {
                    let mut side = 1;
                    if el.id() == "back" { side = -1; }
                    let mut push = 0;
                    if el.touched() { push = 14; }
                    stage.thread(side*300, 297, side*(440+push), 297, 44, yellow);
                    stage.group(side*(456+push), 297, side*1.5708, 1) {
                        stage.polygon(0, 0, 46, 3, yellow);
                    }
                    stage.handle(&el, side*395, 297, 220, 60);
                    stage.place(el, side*380, 297, 22, dark);
                }
            }
        }
    }
}
