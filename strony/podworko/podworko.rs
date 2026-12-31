use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let scale = min(stage.w()/1200, stage.h()/680);
    let hw = stage.w()/2/scale + 2;
    // Parapet stoi na dole okna, a wyższe okno pokazuje więcej nieba i sznurów.
    let up = 0 - stage.h()/scale + 338;
    let ink = Ink::rgb(44, 36, 40);
    let far = Ink::rgb(158, 100, 102);
    let near = Ink::rgb(92, 62, 76);
    let lamp = Ink::rgb(255, 206, 120);
    let iron = Ink::rgb(48, 48, 56);
    let rope = Ink::rgb(236, 220, 186);
    let stone = Ink::rgb(206, 178, 146);
    let brick = Ink::rgb(126, 60, 52);
    let mortar = Ink::rgb(98, 46, 44);
    let paint = Ink::rgb(44, 76, 78);
    let edge = Ink::rgb(84, 122, 118);
    let cream = Ink::rgb(248, 242, 228);
    let wood = Ink::rgb(208, 160, 98);
    let crease = Ink::rgba(60, 40, 60, 26);
    let clear = Ink::rgba(60, 40, 60, 0);
    let sign = Ink::rgb(128, 62, 52);
    stage.flood(paint);
    stage.group(stage.w()/2, stage.h()-340*scale, 0, scale) {
        stage.fade(0-hw, up, hw, up, hw, -40, 0-hw, -40, Ink::rgb(58, 82, 112), Ink::rgb(214, 142, 116));
        stage.fade(0-hw, -41, hw, -41, hw, 240, 0-hw, 240, Ink::rgb(214, 142, 116), Ink::rgb(252, 208, 142));
        for j in 0..3 {
            stage.disc(150, 128, 96-j*26, Ink::rgba(255, 232, 176, 60+j*70));
        }
        for j in 0..4 {
            let x = (t*4 + j*347) % 1300 - 650;
            let y = -300 + j*58;
            stage.limb(x-110, y+3, 2, x+60, y, 6, Ink::rgba(255, 224, 206, 44));
            stage.limb(x-40, y-5, 5, x+150, y+2, 1, Ink::rgba(255, 224, 206, 36));
        }
        for j in 0..3 {
            let x = (t*17 + j*36) % 1500 - 700;
            let y = -60 + j*13 + 26*sin(t*0.21 + j*0.4);
            let flap = 5*sin(t*7 + j*2);
            stage.thread(x-9, y-flap, x, y, 2, near);
            stage.thread(x+9, y-flap, x, y, 2, near);
        }
        for j in 0..5 {
            let drift = (t*9 + j*31) % 155;
            stage.disc(-236+drift*0.5+6*sin(drift*0.06), 26-drift, 5+drift*0.11, Ink::rgba(250, 226, 206, 74-drift*0.47));
        }
        for j in 0..7 {
            let x = -390 + j*128;
            let y = 84 + 34*sin(j*2.4);
            stage.rect(x, y+90, 126, 180, far);
            stage.quad(x-66, y+2, x-34, y-34, x+34, y-34, x+66, y+2, far);
            stage.rect(x+18, y-42, 14, 30, far);
        }
        stage.rect(-238, 48, 16, 40, near);
        stage.rect(-238, 27, 22, 6, near);
        for j in 0..5 {
            let x = -330 + j*166;
            let y = 146 + 22*cos(j*1.9);
            stage.rect(x, y+80, 168, 160, near);
            stage.quad(x-92, y+2, x-50, y-52, x+58, y-52, x+92, y+2, near);
            for k in 0..3 {
                if sin(floor(t/9 + k*0.37 + j*0.61)*7.3 + j*5 + k*3) > -0.2 {
                    stage.rect(x-48+k*48, y+32, 17, 24, lamp);
                }
            }
        }
        stage.thread(96, 96, 96, 30, 3, near);
        stage.thread(78, 38, 114, 38, 2, near);
        stage.thread(84, 48, 108, 48, 2, near);
        for (i, yard) in page.into_iter().enumerate() {
            stage.handle(&yard, 0, 0, 8000, 8000);
            // Ręka na końcach historii rozciąga sznur coraz słabiej.
            let mut dx = yard.pull_x();
            let mut dy = yard.pull_y();
            let mut more = yard.glide("older");
            let mut over = dy - more*180;
            if over > 0 { dy = more*180 + 90*over/(over+180); }
            over = dx - more*1130;
            if over > 0 { dx = more*1130 + 130*over/(over+260); }
            more = yard.glide("newer");
            over = 0-dy - more*180;
            if over > 0 { dy = 0 - more*180 - 90*over/(over+180); }
            over = 0-dx - more*1130;
            if over > 0 { dx = 0 - more*1130 - 130*over/(over+260); }
            let run = yard.glide("along") + dx;
            let climb = yard.glide("climb");
            let lift = dy - climb*180;
            let first = lift - floor(lift/180)*180 - 1016;
            for j in 0..8 {
                let y = first + j*180;
                if y < 250 && y > up-20 {
                    let mut from = y;
                    for k in 0..10 {
                        let a = k*80 - 320;
                        let to = y + 14*(1-a*a/160000);
                        stage.thread(a-81, from, a, to, 3, rope);
                        from = to;
                    }
                }
            }
            for (n, part) in yard.into_iter().enumerate() {
                match part {
                    "section" if part.id() == "line" => {
                        for (j, card) in part.into_iter().enumerate() {
                            let seq = card.number("seq");
                            let wide = card.number("wide");
                            let mut s = card.glide("at") + run;
                            if card.attr("fresh") == "true" {
                                let late = 1 - card.rise(1.2);
                                let rest = s - floor(s/1130 + 0.5)*1130;
                                s = s + late*late*(3-2*late)*(400 + wide/2 - rest);
                            }
                            let k = floor(s/1130 + 0.5);
                            let x = s - k*1130;
                            let y = 64 + k*180 + lift;
                            if y > up-200 && y < 262 {
                                let mut sag = 0;
                                if abs(x) < 400 { sag = 14*(1 - x*x/160000); }
                                let who = card.number("who");
                                let pen = card.number("pen");
                                let mut cloth = Ink::rgb(250, 247, 240);
                                if who == 0 { cloth = Ink::rgb(246, 214, 132); }
                                if who == 1 { cloth = Ink::rgb(158, 186, 206); }
                                if who == 2 { cloth = Ink::rgb(196, 222, 200); }
                                if who == 3 { cloth = Ink::rgb(246, 196, 186); }
                                if who == 5 { cloth = Ink::rgb(224, 234, 242); }
                                if who == 6 { cloth = Ink::rgb(240, 228, 206); }
                                stage.group(x, y+sag, 0.02*sin(t*1.1 + seq*1.7) - x*0.0001, 1) {
                                    let high = stage.measure(&card, pen, wide-26) + 24;
                                    let half = wide/2;
                                    let fold = wide/5;
                                    if who > 3 {
                                        stage.quad(4-half, 2, 6-half, 34, -20-half, 46, -24-half, 14, cloth);
                                        stage.quad(half-4, 2, half-6, 34, half+20, 46, half+24, 14, cloth);
                                    }
                                    let mut hem = high + 3*sin(t*1.9 + seq);
                                    for f in 0..5 {
                                        let a = f*fold - half;
                                        let from = hem;
                                        hem = high + 3*sin(t*1.9 + seq + f + 1);
                                        stage.quad(a, 0, a+fold+0.6, 0, a+fold+0.6, hem, a, from, cloth);
                                        stage.fade(a, 0, a, from, a+fold*0.6, hem-2, a+fold*0.6, 0, crease, clear);
                                    }
                                    for f in 0..2 {
                                        let a = f*(wide-16) + 8 - half;
                                        stage.rect(a, -2, 7, 24, wood);
                                        stage.rect(a, -4, 9, 3, iron);
                                    }
                                    for (m, line) in card.into_iter().enumerate() {
                                        match line {
                                            "b" => { stage.read(line, 13-half, 9, 14, wide, sign); }
                                            "br" => { stage.place(line, 0, 0, 4, ink); }
                                            _ => { stage.read(line, 13-half, 31, pen, wide-26, ink); }
                                        }
                                    }
                                }
                            } else {
                                stage.place(card, 0, -9000, 12, ink);
                            }
                        }
                    }
                    "section" if part.id() == "windows" => {
                        stage.fade(0-hw, up, 0-hw, 340, -400, 340, -400, up, Ink::rgb(150, 92, 66), Ink::rgb(196, 128, 86));
                        // Tynk odpadł w kilku miejscach.
                        for j in 0..14 {
                            let row = floor(j/4);
                            stage.rect((j%4)*29 - 594 + (row%2)*13, 0-79 + (row%2)*15 - floor(row/2)*250, 26, 12, brick);
                        }
                        stage.rect(200+hw/2, up/2+170, hw-400, 340-up, brick);
                        for j in 0..floor((270-up)/28) {
                            let y = 240 - j*28;
                            stage.thread(400, y, hw, y, 2, mortar);
                            for k in 0..(hw-400)/62 {
                                let x = 424 + k*62 + (j%2)*31;
                                stage.thread(x, y, x, y+28, 2, mortar);
                            }
                        }
                        for (j, bot) in part.into_iter().enumerate() {
                            let mut side = -505;
                            if j > 1 { side = 505; }
                            let open = bot.glide("open");
                            stage.group(side, (j%2)*236-206, 0, 1) {
                                let mut skin = Ink::rgb(232, 178, 142);
                                let mut coat = Ink::rgb(112, 142, 172);
                                let mut drape = Ink::rgb(120, 134, 92);
                                if j == 1 { skin = Ink::rgb(214, 158, 124); coat = Ink::rgb(46, 60, 88); drape = Ink::rgb(150, 96, 62); }
                                if j == 2 { skin = Ink::rgb(240, 196, 164); coat = Ink::rgb(240, 240, 234); drape = Ink::rgb(74, 112, 122); }
                                if j == 3 { skin = Ink::rgb(242, 192, 166); coat = Ink::rgb(176, 58, 88); drape = Ink::rgb(226, 170, 164); }
                                stage.rect(0, 0, 150, 160, stone);
                                stage.fade(-65, -70, 65, -70, 65, 72, -65, 72, Ink::rgb(196, 132, 74), Ink::rgb(255, 212, 134));
                                stage.disc(0, -20, 49, Ink::rgba(255, 238, 178, 50+110*open));
                                // Za plecami: pożyczona drabina, miotła, rysunek techniczny.
                                if j == 0 {
                                    stage.thread(22, -70, 34, 70, 5, brick);
                                    stage.thread(46, -70, 58, 70, 5, brick);
                                    for k in 0..5 { stage.thread(24+k*2, -58+k*25, 48+k*2, -58+k*25, 4, brick); }
                                }
                                if j == 1 {
                                    stage.thread(-40, 70, -44, -34, 5, wood);
                                    stage.quad(-52, -34, -37, -34, -31, -64, -59, -64, Ink::rgb(214, 182, 92));
                                }
                                if j == 2 {
                                    stage.rect(34, -30, 46, 58, Ink::rgb(52, 92, 142));
                                    stage.ring(34, -34, 13, 1.5, cream);
                                    stage.thread(16, -12, 52, -12, 1.5, cream);
                                    stage.thread(34, -54, 34, -8, 1.5, cream);
                                }
                                let breath = sin(t*1.3 + j*1.9);
                                stage.group(2*breath, 70, breath*0.012, 1 + open*0.2) {
                                    let gaze = max(-2.5, min(2.5, stage.mouse_x()/160));
                                    let blink = (t*0.23 + j*0.31) % 1;
                                    if j == 3 { stage.disc(0, -62, 30, Ink::rgb(150, 84, 52)); }
                                    stage.limb(-27, -9, 15, 27, -9, 15, coat);
                                    stage.rect(0, -8, 54, 30, coat);
                                    stage.rect(0, -32, 17, 20, skin);
                                    stage.disc(-23, -58, 5, skin);
                                    stage.disc(23, -58, 5, skin);
                                    stage.limb(0, -64, 23, 0, -52, 20, skin);
                                    if j == 0 {
                                        for k in 0..4 { stage.thread(k*16-24, -22, k*16-24, 6, 3, cream); }
                                        stage.disc(-21, -71, 8, stone);
                                        stage.disc(21, -71, 8, stone);
                                    }
                                    if j == 1 {
                                        stage.limb(0, -46, 15, 0, -43, 14, Ink::rgb(176, 138, 118));
                                        stage.limb(-16, -82, 9, 16, -82, 9, coat);
                                        stage.quad(-26, -76, 26, -76, 33, -70, -30, -70, ink);
                                        stage.disc(0, -83, 4, lamp);
                                    }
                                    if j == 2 {
                                        stage.limb(-14, -80, 9, 12, -84, 9, ink);
                                        stage.disc(-20, -72, 7, ink);
                                        stage.quad(-5, -24, 5, -24, 7, 6, -7, 6, Ink::rgb(186, 62, 48));
                                        stage.thread(16, -74, 34, -68, 4, Ink::rgb(248, 190, 60));
                                    }
                                    if j == 3 {
                                        for k in 0..5 {
                                            let a = k*0.62 - 2.81;
                                            stage.limb(27*cos(a)-5, 27*sin(a)-64, 6, 27*cos(a)+5, 27*sin(a)-64, 6, Ink::rgb(244, 138, 158));
                                        }
                                        for k in 0..4 { stage.star(k*17-26, -4-(k%2)*11, 5, 5, 0.5, cream); }
                                    }
                                    if blink > 0.04 {
                                        stage.disc(gaze-8, -63, 2.7, ink);
                                        stage.disc(gaze+8, -63, 2.7, ink);
                                    } else {
                                        stage.thread(-11, -63, -5, -63, 2, ink);
                                        stage.thread(5, -63, 11, -63, 2, ink);
                                    }
                                    stage.disc(gaze*0.6, -55, 4, Ink::rgba(150, 60, 40, 90));
                                    if j == 2 {
                                        stage.ring(-9, -63, 9, 2.5, ink);
                                        stage.ring(9, -63, 9, 2.5, ink);
                                    }
                                    let talk = open*(1.6 + 1.6*sin(t*13));
                                    let mut lips = Ink::rgb(126, 52, 44);
                                    if j == 3 { lips = Ink::rgb(206, 32, 52); }
                                    stage.limb(-5, -44, 1.8+talk, 5, -44, 1.8+talk, lips);
                                    if j == 0 {
                                        stage.limb(-3, -49, 4.5, -17, -46, 2, Ink::rgb(92, 58, 42));
                                        stage.limb(3, -49, 4.5, 17, -46, 2, Ink::rgb(92, 58, 42));
                                    }
                                }
                                for k in 0..2 {
                                    let s = k*2 - 1;
                                    let reach = 40 - 24*open;
                                    stage.quad(s*65, -70, s*(65-reach), -70, s*(65-reach*0.55), 6, s*65, 72, drape);
                                    stage.fade(s*(65-reach*0.5), -70, s*(65-reach*0.3), 40, s*65, 72, s*65, -70, Ink::rgba(40, 20, 30, 0), Ink::rgba(40, 20, 30, 70));
                                }
                                if j == 3 {
                                    let tail = 5*sin(t*1.7);
                                    stage.limb(40, 58, 13, 50, 62, 11, ink);
                                    stage.disc(36, 42, 11, ink);
                                    stage.polygon(29, 32, 6, 3, ink);
                                    stage.polygon(43, 32, 6, 3, ink);
                                    stage.disc(32, 41, 2, lamp);
                                    stage.disc(40, 41, 2, lamp);
                                    stage.limb(58, 66, 4, 68+tail, 88, 3, ink);
                                }
                                stage.rect(0, 77, 164, 13, stone);
                                stage.rect(0, 85, 164, 4, Ink::rgba(60, 30, 40, 90));
                                stage.rect(0, 101, 168, 25, iron);
                                stage.place(bot, 0, 101, 16, lamp);
                            }
                        }
                        for j in 0..2 {
                            let side = j*2 - 1;
                            stage.rect(side*400, up/2+170, 9, 340-up, iron);
                            for k in 0..8 {
                                let y = first + k*180;
                                stage.disc(side*400, y, 15, iron);
                                stage.group(side*400, y, run/13, 1) {
                                    stage.disc(0, 0, 11, stone);
                                    stage.rect(0, 0, 22, 3, iron);
                                    stage.rect(0, 0, 3, 22, iron);
                                }
                            }
                        }
                    }
                    _ => {
                        stage.fade(0-hw, 214, hw, 214, hw, 240, 0-hw, 240, Ink::rgba(40, 26, 44, 0), Ink::rgba(40, 26, 44, 120));
                        stage.rect(0, 300, hw*2, 120, paint);
                        stage.rect(0, 244, hw*2, 9, edge);
                        // Pelargonia i herbata na parapecie.
                        for j in 0..6 {
                            let a = j*0.42 - 2.62 + 0.03*sin(t*0.9 + j);
                            let r = 44 + (j%2)*14;
                            stage.thread(-468, 288, r*cos(a)-468, 290+r*sin(a), 3, Ink::rgb(70, 104, 66));
                            stage.disc(r*0.6*cos(a)-468, 290+r*0.6*sin(a), 10, Ink::rgb(82, 126, 78));
                            stage.rock(r*cos(a)-468, 288+r*sin(a), 10, 9, j, Ink::rgb(206, 52, 58));
                        }
                        stage.quad(-502, 288, -434, 288, -444, 336, -492, 336, Ink::rgb(186, 98, 66));
                        stage.rect(-468, 286, 78, 13, Ink::rgb(206, 116, 80));
                        for j in 0..3 {
                            let puff = (t*0.4 + j*0.33) % 1;
                            stage.disc(520+7*sin(puff*6+j), 270-puff*46, 4+puff*7, Ink::rgba(255, 255, 255, 60*(1-puff)));
                        }
                        stage.quad(496, 274, 544, 274, 539, 334, 501, 334, Ink::rgb(186, 88, 40));
                        stage.quad(496, 268, 544, 268, 543, 280, 497, 280, Ink::rgba(255, 255, 255, 90));
                        stage.quad(495, 304, 545, 304, 541, 336, 499, 336, stone);
                        stage.ring(550, 306, 12, 5, stone);
                        for (j, item) in part.into_iter().enumerate() {
                            match item {
                                "input" => {
                                    stage.rect(-66, 294, 588, 84, Ink::rgba(20, 30, 34, 90));
                                    stage.rect(-70, 290, 588, 82, cream);
                                    stage.rect(-70, 322, 588, 4, Ink::rgb(74, 112, 160));
                                    stage.rect(-70, 328, 588, 2, Ink::rgb(74, 112, 160));
                                    for k in 0..49 { stage.thread(k*12-363, 330, k*12-364+2*sin(k*5), 337, 2, cream); }
                                    stage.handle(&item, -70, 290, 588, 82);
                                    stage.write(item, -350, 250, 16.5, 560, ink);
                                }
                                "p" if item.id() == "hang" => {
                                    // Klamerka: pod kursorem otwiera szczęki.
                                    let mut jaw = 0.03;
                                    if item.touched() { jaw = 0.13; }
                                    stage.handle(&item, 344, 293, 190, 74);
                                    stage.group(392, 296, jaw, 1) {
                                        stage.quad(-140, -8, 42, 0, 42, 22, -140, 26, Ink::rgb(160, 112, 62));
                                    }
                                    stage.group(392, 292, 0-jaw, 1) {
                                        stage.quad(-140, -28, 42, -24, 42, 8, -140, 14, wood);
                                        stage.quad(-140, -28, 42, -24, 42, -21, -140, -24, Ink::rgb(236, 196, 138));
                                        stage.place(item, -66, -7, 22, ink);
                                    }
                                    for k in 0..3 { stage.thread(382+k*8, 262, 380+k*8, 320, 4, Ink::rgb(150, 152, 158)); }
                                }
                                "p" if item.id() == "folk" => {
                                    stage.rect(505, 186, 184, 78, iron);
                                    stage.rect(505, 186, 178, 72, Ink::rgb(188, 186, 178));
                                    for k in 0..4 { stage.thread(552, 164+k*7, 584, 164+k*7, 2.5, iron); }
                                    stage.disc(568, 206, 7, Ink::rgb(186, 62, 48));
                                    stage.read(item, 424, 151, 14.5, 122, ink);
                                }
                                "p" if item.id() == "tip" => {
                                    let mut sheet = cream;
                                    if item.attr("away") == "true" { sheet = lamp; }
                                    stage.handle(&item, -505, 186, 190, 84);
                                    stage.group(-505, 150, 0.02+0.01*sin(t*0.8), 1) {
                                        stage.quad(-90, 0, 90, 0, 88, 74, -90, 72, sheet);
                                        stage.disc(0, 5, 4, brick);
                                        stage.read(item, -80, 6, 15, 164, ink);
                                    }
                                }
                                _ => { stage.place(item, 150, 308, 14, brick); }
                            }
                        }
                    }
                }
            }
        }
    }
}
