use stage::*;
// Szafa: prześcieradło na drążku, palta zamiast kurtyny, maszyna do szycia zamiast projektora.
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let k = min(stage.w()/1200, stage.h()/680);
    let ink = Ink::rgb(24, 30, 27);
    let pine = Ink::rgb(26, 70, 62);
    let deep = Ink::rgb(17, 50, 45);
    let camel = Ink::rgb(208, 152, 90);
    let toast = Ink::rgb(172, 116, 62);
    let tomato = Ink::rgb(212, 74, 52);
    let brick = Ink::rgb(164, 48, 38);
    let ivory = Ink::rgb(246, 238, 220);
    let linen = Ink::rgb(222, 208, 180);
    let steel = Ink::rgb(112, 146, 150);
    let slate = Ink::rgb(74, 104, 112);
    let honey = Ink::rgb(238, 184, 76);
    let white = Ink::rgb(255, 255, 255);
    let wood = Ink::rgb(146, 98, 58);
    let bark = Ink::rgb(98, 62, 38);
    let mut lit = 0;
    let mut dusk = 0;
    stage.flood(deep);
    stage.group(stage.w()/2, stage.h()/2, 0, k) {
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "hall" => {
                    lit = el.glide("lit");
                    stage.handle(&el, 0, 0, 1200, 680);
                    // Boazeria szafy i drzwi uchylone po prawej: światło wpada, gdy nie ma seansu.
                    for j in 0..16 {
                        let x = j*124 - 930;
                        stage.rect(x, -30, 118, 760, pine);
                        stage.rect(x-56, -30, 3, 760, Ink::rgba(255, 255, 255, 14));
                    }
                    stage.fade(-960, -420, 960, -420, 960, -250, -960, -250, Ink::rgba(6, 20, 18, 190), Ink::rgba(6, 20, 18, 0));
                    stage.quad(300, -420, 640, -420, 760, 420, 60, 420, Ink::rgba(255, 226, 160, 34*(1-lit)));
                    stage.quad(420, -420, 560, -420, 640, 420, 260, 420, Ink::rgba(255, 226, 160, 30*(1-lit)));
                    stage.rect(0, -318, 1960, 20, bark);
                    stage.limb(-980, -296, 8, 980, -296, 8, wood);
                    stage.limb(-980, -299, 2, 980, -299, 2, camel);
                }
                "section" if el.id() == "bills" => {
                    // Repertuar: kartonowe metki, jedna pod drugą, na sznurku.
                    let now = el.number("now");
                    stage.group(-478, -296, 0.016*sin(t*0.9), 1) {
                        stage.thread(0, 0, 0, 262, 2, ivory);
                        stage.ring(0, 0, 11, 3, honey);
                        for (j, bill) in el.into_iter().enumerate() {
                            stage.group(0, 66+j*84, 0.03*sin(t*1.1+j*1.7) - 0.03 + j%2*0.05, 1) {
                                stage.quad(-100, -28, 104, -28, 104, 40, -100, 40, Ink::rgba(4, 16, 14, 90));
                                let mut card = linen;
                                let mut text = ink;
                                if j == now { card = honey; }
                                stage.rect(0, 0, 208, 68, card);
                                stage.quad(84, -35, 105, -35, 105, -16, 105, -16, pine);
                                stage.disc(0, -26, 5, deep);
                                stage.ring(0, -26, 5, 2, toast);
                                for (n, part) in bill.into_iter().enumerate() {
                                    if n == 0 { stage.place(part, 0, -5, 19, text); }
                                    else { stage.place(part, 0, 18, 14.5, brick); }
                                }
                            }
                        }
                    }
                }
                "canvas" => {
                    // Prześcieradło na klamerkach.
                    stage.rect(52, -94, 604, 352, Ink::rgba(4, 16, 14, 110));
                    let warm = lit*255 + (1-lit)*214;
                    stage.quad(-250, -268, 338, -268, 338, 76, -250, 76, Ink::rgb(warm, warm*0.96, warm*0.88));
                    stage.drape(el, 44, -98, 576, 324, 0.22+0.1*sin(t*0.5), t*0.35, Ink::rgb(warm, warm-(1-lit)*10, warm-(1-lit)*34));
                    for j in 0..5 {
                        stage.group(j*138-232, -276, 0.05*sin(j*2.3), 1) {
                            stage.quad(-6, -26, 6, -26, 7, 14, -7, 14, camel);
                            stage.quad(-1, -26, 1, -26, 1, 14, -1, 14, bark);
                            stage.rect(0, -8, 16, 4, steel);
                        }
                    }
                }
                "section" if el.id() == "notice" => {
                    for (n, line) in el.into_iter().enumerate() {
                        if stage.measure(&line, 24, 560) > 0 && lit < 0.5 {
                            stage.place(line, 44, 20, 24, Ink::rgb(120, 92, 66));
                            // Haftowana ćma na środku prześcieradła.
                            stage.group(44, -112, 0.04*sin(t), 1.3) {
                                for s in 0..2 {
                                    let d = s*2-1;
                                    stage.quad(d*4, -8, d*66, -52, d*80, -16, d*52, 20, Ink::rgba(212, 74, 52, 200));
                                    stage.quad(d*4, 8, d*44, 24, d*38, 62, d*10, 46, Ink::rgba(238, 184, 76, 220));
                                    stage.disc(d*52, -20, 8, ivory);
                                    stage.thread(d*3, -28, d*22, -62, 2.5, slate);
                                }
                                stage.limb(0, -18, 10, 0, 40, 6, slate);
                            }
                        } else { stage.place(line, 9000, 0, 10, ink); }
                    }
                }
                "section" if el.id() == "coats" => {
                    let run = min(1, (el.age()+el.number("late"))/1.7);
                    let slow = run*run*(3-2*run);
                    let open = el.number("from") + (el.number("to")-el.number("from"))*slow;
                    dusk = open;
                    let sway = 10*sin(run*9.42)*(1-run);
                    for s in 0..2 {
                        let d = s*2-1;
                        let edge = 44 + d*(334+open*62);
                        let wide = 338 - open*236;
                        let mut cloth = camel;
                        let mut fold = toast;
                        if s == 1 { cloth = tomato; fold = brick; }
                        stage.thread(edge-d*wide/2, -296, edge-d*wide/2, -262, 5, steel);
                        stage.quad(edge-d*wide*0.12+d*8, -262, edge-d*wide*0.9, -262, edge-d*wide+sway, 84, edge+d*20, 84, Ink::rgba(4, 16, 14, 100));
                        stage.limb(edge-d*wide*0.16, -262, 13, edge-d*wide*0.84, -262, 13, cloth);
                        for j in 0..8 {
                            let a = j/8;
                            let b = (j+1)/8;
                            let mut tone = cloth;
                            if j%2 == 1 { tone = fold; }
                            stage.quad(edge-d*wide*(0.06+a*0.88), -268, edge-d*wide*(0.06+b*0.88), -268, edge+d*14-d*(wide+14)*b+sway*b, 78+5*sin(j*1.9+t), edge+d*14-d*(wide+14)*a+sway*a, 78+5*sin(j*1.9-1.9+t), tone);
                        }
                        // Kratka na czerwonym, klapa i guziki na obu.
                        let inner = edge-d*wide;
                        stage.quad(edge-d*wide*0.5, -272, inner+d*wide*0.06, -272, inner+sway*0.6, -110, edge-d*wide*0.72, -190, ivory);
                        stage.quad(edge-d*wide*0.52, -272, inner+d*wide*0.1, -272, inner+d*wide*0.05+sway*0.6, -140, edge-d*wide*0.72, -204, fold);
                        for j in 0..4 {
                            stage.disc(inner+d*(12+wide*0.03)+sway*(0.5+j*0.12), -84+j*42, 7, ink);
                            stage.disc(inner+d*(12+wide*0.03)+sway*(0.5+j*0.12)-1, -85+j*42, 2.5, linen);
                        }
                        let pocket = edge-d*wide*0.45;
                        stage.quad(pocket-wide*0.16, -26, pocket+wide*0.16, -20, pocket+wide*0.16, -4, pocket-wide*0.16, -10, fold);
                        stage.quad(pocket-wide*0.16, -30, pocket+wide*0.16, -24, pocket+wide*0.16, -18, pocket-wide*0.16, -24, ivory);
                    }
                }
                "section" if el.id() == "tape" => {
                    // Centymetr krawiecki: napisy na taśmie, a podziałka mija jak czas.
                    let tau = el.age() + el.number("late");
                    let long = max(0.1, el.number("long"));
                    stage.quad(-262, 84, 350, 80, 352, 121, -260, 125, Ink::rgba(4, 16, 14, 110));
                    stage.quad(-268, 78, 346, 74, 348, 115, -266, 119, honey);
                    stage.rect(-262, 98, 12, 41, steel);
                    stage.rect(342, 95, 12, 41, steel);
                    stage.group(39, 96, -0.006, 1) {
                        for j in 0..60 {
                            let x = (j*10 + t*lit*7) % 600 - 296;
                            let mut tall = 5;
                            if j%7 == 0 { tall = 11; }
                            if abs(x) < 292 { stage.rect(x, -21+tall/2, 1.5, tall, Ink::rgba(24, 30, 27, 170)); }
                        }
                        for (n, line) in el.into_iter().enumerate() {
                            if tau < long { stage.place(line, 0, 6, 17.5, ink); }
                            else { stage.place(line, 9000, 0, 10, ink); }
                        }
                    }
                }
                "section" if el.id() == "zip" => {
                    // Zamek błyskawiczny pokrowca: im wyżej, tym więcej dźwięku wychodzi.
                    let vol = max(0, min(6, el.glide("vol") - el.pull_y()/52));
                    let y = 116 - vol*52;
                    stage.thread(528, -296, 528, -256, 5, steel);
                    stage.quad(436, -204, 474, -256, 582, -256, 620, -204, slate);
                    stage.quad(436, -205, 620, -205, 626, 172, 430, 172, slate);
                    stage.quad(446, -200, 500, -246, 512, 166, 442, 166, steel);
                    stage.quad(556, -246, 610, -200, 614, 166, 544, 166, steel);
                    let gap = 5 + (166-y)*0.13;
                    stage.quad(526, y, 530, y, 528+gap, 168, 528-gap, 168, deep);
                    stage.quad(527, y+40, 529, y+40, 528+gap*0.6, 168, 528-gap*0.6, 168, tomato);
                    for j in 0..27 {
                        let ty = j*15.5 - 236;
                        let mut off = 0;
                        if ty > y { off = 5*(ty-y)/(166-y+1)*(166-y)*0.026; }
                        stage.rect(524-off, ty, 9, 6, honey);
                        stage.rect(532+off, ty+7, 9, 6, honey);
                    }
                    stage.handle(&el, 528, y+16, 170, 110);
                    stage.quad(512, y-16, 544, y-16, 540, y+14, 516, y+14, linen);
                    stage.rect(528, y, 12, 18, wood);
                    let swing = 0.12*sin(t*1.4) - el.pull_y()/500;
                    stage.group(528, y+10, swing, 1) {
                        stage.quad(-6, 0, 6, 0, 9, 30, -9, 30, linen);
                        stage.quad(-64, 26, 64, 26, 64, 56, -64, 56, tomato);
                        for (n, tag) in el.into_iter().enumerate() { stage.place(tag, 0, 41, 15, ivory); }
                    }
                }
                "section" => {
                    // Snop światła, kurz i maszyna do szycia, która szyje film.
                    let beam = lit*(0.86+0.14*sin(t*31)*sin(t*13));
                    if lit > 0.02 {
                        stage.quad(-354, 118, -244, -260, 332, -260, 332, 64, Ink::rgba(255, 246, 214, 20*beam));
                        stage.quad(-354, 118, -244, -200, -100, -260, 332, -100, Ink::rgba(255, 246, 214, 12*beam));
                        for j in 0..34 {
                            let far = 40 + (j*53 + t*(6+j%5*3)) % 520;
                            let tilt = 0.18 + (j*37%100)*0.0092 + 0.03*sin(t*0.6+j);
                            let x = -354 + far*cos(tilt);
                            let y = 118 - far*sin(tilt);
                            stage.disc(x, y, 1+j%3*0.6, Ink::rgba(255, 250, 226, 130*beam));
                        }
                    }
                    stage.group(-466, 0, 0, 1) {
                        // Pudła po butach pod maszyną.
                        stage.rect(-12, 252, 236, 78, Ink::rgb(186, 98, 70));
                        stage.rect(-12, 220, 250, 20, brick);
                        stage.rect(-60, 262, 76, 34, ivory);
                        stage.note("rozmiar 36", -60, 262, 13, ink);
                        stage.rect(4, 320, 260, 62, steel);
                        stage.rect(4, 296, 272, 18, slate);
                        let run = t*lit;
                        stage.limb(-104, 200, 11, 108, 200, 11, bark);
                        stage.limb(-104, 192, 10, 108, 192, 10, ink);
                        stage.quad(-82, 190, -38, 190, -46, 92, -78, 92, ink);
                        stage.limb(-60, 92, 24, 66, 84, 19, ink);
                        stage.limb(80, 86, 24, 82, 126, 19, ink);
                        stage.limb(-46, 86, 3, 60, 80, 3, honey);
                        for j in 0..3 { stage.ring(j*30-36, 98, 7, 2, honey); }
                        // Koło zamachowe i szpule z filmem.
                        stage.disc(-102, 98, 33, bark);
                        stage.ring(-102, 98, 30, 6, steel);
                        for j in 0..3 { let a = run*7 + j*2.094; stage.thread(-102, 98, -102+27*cos(a), 98+27*sin(a), 4, steel); }
                        stage.disc(-102, 98, 7, honey);
                        for s in 0..2 {
                            let cx = s*96 - 40;
                            stage.rect(cx, 62, 6, 26, steel);
                            stage.disc(cx, 34, 34, slate);
                            stage.disc(cx, 34, 28-s*9+4*sin(t*0.02), ink);
                            for j in 0..5 { let a = run*(3+s*1.4) + j*1.2566; stage.disc(cx+20*cos(a), 34+20*sin(a), 6.5, pine); }
                            stage.disc(cx, 34, 5, honey);
                        }
                        stage.thread(-14, 52, 40, 72, 2.5, tomato);
                        stage.thread(76, 62, 90, 84, 2.5, tomato);
                        // Obiektyw i igła.
                        stage.limb(96, 112, 13, 108, 114, 16, wood);
                        stage.disc(112, 116, 13, ink);
                        stage.disc(112, 116, 9, Ink::rgb(120+135*lit, 130+116*lit, 120+90*lit));
                        if lit > 0.02 { stage.disc(112, 116, 24, Ink::rgba(255, 240, 190, 60*beam)); }
                        let stitch = 9*abs(sin(run*22));
                        stage.thread(82, 142, 82, 164+stitch, 3, linen);
                        stage.quad(64, 180, 104, 180, 110, 188, 58, 188, steel);
                    }
                    // Półki ze swetrami: dwa rzędy foteli.
                    for row in 0..2 {
                        let y = 210 + row*76;
                        for j in 0..8 {
                            let x = j*130 - 326 + row*36;
                            let hue = (j*3 + row*2) % 5;
                            let mut wool = steel;
                            if hue == 1 { wool = honey; }
                            if hue == 2 { wool = tomato; }
                            if hue == 3 { wool = linen; }
                            if hue == 4 { wool = camel; }
                            if x > -330 && x < 640 {
                                stage.limb(x-48, y+12, 17, x+48, y+12, 17, Ink::rgba(4, 16, 14, 110));
                                stage.limb(x-48, y+6, 16, x+48, y+6, 16, wool);
                                stage.limb(x-48, y+34, 17, x+48, y+34, 17, wool);
                                stage.limb(x-54, y+20, 1.5, x+54, y+20, 1.5, Ink::rgba(4, 16, 14, 120));
                                for n in 0..9 { stage.thread(x-44+n*11, y+1, x-39+n*11, y+7, 2, Ink::rgba(4, 16, 14, 60)); stage.thread(x-34+n*11-5, y+7, x-34+n*11, y+1, 2, Ink::rgba(4, 16, 14, 60)); }
                            }
                        }
                        stage.rect(180, y+54, 1100, 8, wood);
                        stage.rect(180, y+60, 1100, 5, bark);
                    }
                    for (j, moth) in el.into_iter().enumerate() {
                        let me = moth.number("me");
                        let goal_x = moth.number("x");
                        let goal_y = moth.number("y");
                        let mut x = moth.glide("x");
                        let mut y = moth.glide("y");
                        let rush = min(1, (abs(goal_x-x)+abs(goal_y-y))/60);
                        if me > 0 { x = x + moth.pull_x(); y = y + moth.pull_y(); }
                        let clap = min(1, abs(moth.number("claps")-moth.glide("claps"))*3);
                        let mut air = max(rush, clap);
                        if moth.held() { air = 1; }
                        // Na swetrze skrzydła są złożone, w locie i przy oklaskach biją.
                        let spread = 0.78 + 0.05*sin(t*1.3+j*2) + air*(0.1+0.42*sin(t*34+j));
                        y = y - air*6*abs(sin(t*17)) - (1-air)*1.2*sin(t*1.7+j);
                        let tone = moth.number("tone");
                        let mut wing = ivory;
                        let mut mark = tomato;
                        if tone == 1 { wing = honey; mark = brick; }
                        if tone == 2 { wing = steel; mark = ivory; }
                        if tone == 3 { wing = linen; mark = slate; }
                        if tone == 4 { wing = camel; mark = ivory; }
                        if tone == 5 { wing = tomato; mark = honey; }
                        // Kto wleci w snop, rzuca cień na prześcieradło.
                        let dx = x + 354;
                        let dy = 118 - y;
                        if lit > 0.5 && dx > 20 && dy > dx*0.08 && dy < dx*3.3 {
                            let blow = 1 + 170/(dx+60);
                            let sx = -354 + dx*blow;
                            let sy = 118 - dy*blow;
                            stage.crop(44, -98, 576, 324) {
                                stage.group(sx, sy, 0, blow*1.25) {
                                    for s in 0..2 {
                                        let d = s*2-1;
                                        stage.quad(0, -14, d*46*spread, -30, d*52*spread, 2, d*6, 14, Ink::rgba(10, 10, 14, 170));
                                        stage.quad(0, 4, d*40*spread, 6, d*30*spread, 34, d*4, 26, Ink::rgba(10, 10, 14, 170));
                                    }
                                    stage.limb(0, -18, 9, 0, 22, 6, Ink::rgba(10, 10, 14, 170));
                                }
                            }
                        }
                        stage.group(x, y, (goal_x-x)*0.002, 0.9) {
                            if me > 0 { stage.handle(&moth, 0, 0, 104, 84); }
                            for s in 0..2 {
                                let d = s*2-1;
                                stage.quad(0, -18, d*48*spread, -34, d*56*spread, 2, d*6, 18, ink);
                                stage.quad(0, 4, d*46*spread, 4, d*34*spread, 38, d*3, 30, ink);
                                stage.quad(d*2, -13, d*45*spread, -29, d*51*spread, 0, d*8, 13, wing);
                                stage.quad(d*2, 10, d*41*spread, 8, d*31*spread, 33, d*5, 26, wing);
                                stage.disc(d*33*spread, -13, 6.5*spread+1.5, mark);
                                stage.disc(d*33*spread, -13, 3*spread, ink);
                                stage.thread(d*10, 20, d*28*spread, 17, 2.5, mark);
                                stage.thread(d*3, -26, d*11, -40, 2, ink);
                                stage.thread(d*11, -40, d*18, -42, 2, ink);
                            }
                            stage.limb(0, -18, 12, 0, 24, 8, ink);
                            stage.limb(0, -18, 9, 0, 23, 5, slate);
                            stage.thread(-7, 6, 7, 6, 2, ink);
                            stage.thread(-6, 15, 6, 15, 2, ink);
                            if me > 0 {
                                stage.limb(-9, -7, 4, 9, -7, 4, tomato);
                                stage.limb(7, -6, 4, 15, 12, 3, tomato);
                            }
                            for (n, part) in moth.into_iter().enumerate() {
                                if n == 0 {
                                    stage.rect(0, 46, part.number("wide"), 20, Ink::rgba(17, 36, 32, 235));
                                    stage.place(part, 0, 46, 14.5, ivory);
                                } else {
                                    stage.quad(-7, -44, 7, -44, 2, -32, 0, -32, ivory);
                                    stage.rect(0, -54, part.number("wide"), 26, ivory);
                                    stage.place(part, 0, -54, 15.5, ink);
                                }
                            }
                        }
                    }
                }
                _ => {
                    stage.rect(120, 325, 720, 26, ivory);
                    stage.rect(120, 325, 712, 20, Ink::rgb(255, 250, 236));
                    stage.place(el, 120, 325, 15, ink);
                }
            }
        }
        // Na seansie kąty szafy gasną.
        stage.fade(-960, -430, -960, 430, -420, 430, -420, -430, Ink::rgba(4, 14, 13, 130*lit), Ink::rgba(4, 14, 13, 0));
        stage.fade(960, -430, 960, 430, 420, 430, 420, -430, Ink::rgba(4, 14, 13, 130*lit), Ink::rgba(4, 14, 13, 0));
    }
}
