use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let scale = min(stage.w()/1200, stage.h()/680);
    let hw = stage.w()/2/scale + 2;
    // Taca stoi na dole okna; wyższe okno pokazuje więcej ściany nad wyciągiem.
    let up = 338 - stage.h()/scale;
    let ink = Ink::rgb(30, 52, 60);
    let wall = Ink::rgb(224, 236, 231);
    let tile = Ink::rgb(142, 193, 187);
    let grout = Ink::rgb(170, 210, 204);
    let steel = Ink::rgb(150, 166, 174);
    let shine = Ink::rgb(214, 224, 228);
    let dark = Ink::rgb(92, 110, 120);
    let sheet = Ink::rgb(247, 250, 250);
    let quilt = Ink::rgb(66, 104, 158);
    let weave = Ink::rgb(92, 132, 184);
    let gold = Ink::rgb(222, 172, 62);
    let tape = Ink::rgb(236, 128, 78);
    let plaster = Ink::rgb(243, 241, 233);
    let shade = Ink::rgb(166, 180, 184);
    let seam = Ink::rgba(84, 104, 112, 62);
    let gleam = Ink::rgba(255, 255, 255, 120);
    let clear = Ink::rgba(40, 60, 70, 0);
    stage.flood(tile);
    stage.group(stage.w()/2, stage.h()-340*scale, 0, scale) {
        stage.fade(0-hw, up, hw, up, hw, 24, 0-hw, 24, Ink::rgb(208, 224, 219), wall);
        for j in 0..9 { stage.thread(0-hw, 24+j*38, hw, 24+j*38, 2, grout); }
        for j in 0..hw/28 {
            stage.thread(j*56-hw, 24, j*56-hw, 340, 2, grout);
        }
        stage.rect(0, 22, hw*2, 8, dark);
        // Zegar na ścianie ma siedem godzin.
        stage.group(150, -236, 0, 1) {
            stage.disc(3, 5, 41, Ink::rgba(40, 60, 70, 40));
            stage.disc(0, 0, 41, dark);
            stage.disc(0, 0, 36, sheet);
            for k in 0..7 {
                let a = k*0.8976 - 1.5708;
                stage.thread(28*cos(a), 28*sin(a), 33*cos(a), 33*sin(a), 3, ink);
            }
            stage.thread(0, 0, 15*cos(t/420), 15*sin(t/420), 4, ink);
            stage.thread(0, 0, 25*cos(t/60), 25*sin(t/60), 2.5, ink);
            stage.thread(0, 0, 28*cos(floor(t)*0.8976), 28*sin(floor(t)*0.8976), 1.5, tape);
            stage.disc(0, 0, 3.5, ink);
        }
        for (i, part) in page.into_iter().enumerate() {
            match part {
                "section" if part.id() == "cast" => {
                    stage.handle(&part, 0, -80, 8000, 540);
                    // Ręka na końcach historii obraca gips coraz ciężej.
                    let mut dy = part.pull_y();
                    let mut more = part.glide("older");
                    if dy > more { dy = more + 60*(dy-more)/(dy-more+140); }
                    more = part.glide("newer");
                    if 0-dy > more { dy = 0 - more - 60*(0-dy-more)/(140-dy-more); }
                    let turn = part.glide("turn") - dy;
                    let spin = turn/116;
                    // Rama wyciągu, bloczki i ciężarek.
                    stage.rect(-470, -56, 14, 520, steel);
                    stage.rect(-474, -56, 3, 520, shine);
                    stage.rect(0, -300, 1090, 14, steel);
                    stage.rect(0, -304, 1090, 3, shine);
                    stage.thread(-538, -282, 306, -282, 2.5, ink);
                    let sway = 0.035*sin(t*1.3) + 0.05*sin(spin)*sin(t*2.1);
                    stage.group(-552, -270, sway, 1) {
                        stage.thread(0, 0, 0, 150, 2.5, ink);
                        stage.ring(0, 158, 8, 4, dark);
                        stage.quad(-18, 168, 18, 168, 32, 240, -32, 240, Ink::rgb(72, 84, 96));
                        stage.quad(-18, 168, -8, 168, -18, 240, -32, 240, Ink::rgb(104, 118, 130));
                        stage.note("10₇ kg", 1, 212, 17, sheet);
                    }
                    for j in 0..3 {
                        let mut x = -538;
                        if j == 1 { x = -288; }
                        if j == 2 { x = 306; }
                        stage.rect(x, -290, 6, 22, dark);
                        stage.disc(x, -272, 15, dark);
                        stage.group(x, -272, spin*1.6, 1) {
                            stage.disc(0, 0, 11, shine);
                            stage.rect(0, 0, 20, 3, dark);
                            stage.rect(0, 0, 3, 20, dark);
                        }
                    }
                    // Łóżko i router oparty o poduszkę.
                    stage.rect(hw/2-190, 172, hw+400, 74, sheet);
                    stage.fade(-390, 136, hw, 136, hw, 172, -390, 172, Ink::rgba(70, 100, 116, 90), clear);
                    stage.limb(604, -132, 66, 610, 60, 74, shine);
                    stage.limb(598, -136, 62, 604, 56, 70, sheet);
                    stage.group(528, -128, 0.03*sin(t*0.8)-0.05, 1) {
                        for k in 0..2 {
                            let s = k*2 - 1;
                            stage.limb(s*46, -40, 5, s*62, -134+4*sin(t*1.1+k), 3.5, ink);
                            stage.disc(s*62, -134+4*sin(t*1.1+k), 6, tape);
                        }
                        stage.limb(-52, -28, 18, 52, -28, 18, Ink::rgb(48, 60, 72));
                        stage.limb(-52, 34, 18, 52, 34, 18, Ink::rgb(48, 60, 72));
                        stage.rect(0, 3, 140, 64, Ink::rgb(48, 60, 72));
                        stage.rect(0, -36, 112, 4, Ink::rgb(92, 108, 122));
                        // Oczy patrzą za kursorem i mrugają, port trzyma termometr.
                        let gaze = max(-5, min(5, stage.mouse_x()/90));
                        for k in 0..2 {
                            let x = k*58 - 29;
                            stage.disc(x, -6, 16, sheet);
                            stage.disc(x+gaze, -4, 8, ink);
                            stage.disc(x+gaze-2, -7, 2.5, sheet);
                            let mut lid = 11;
                            if (t*0.21) % 1 < 0.04 { lid = 33; }
                            stage.group(x, -23, (k*2-1)*0.3, 1) { stage.rect(0, lid/2-4, 42, lid+8, Ink::rgb(48, 60, 72)); }
                        }
                        stage.rect(0, 25, 32, 16, ink);
                        stage.limb(4, 26, 4, -46, 38, 3, sheet);
                        stage.limb(2, 26, 1.5, -20, 31, 1.5, Ink::rgb(206, 62, 62));
                        for k in 0..5 {
                            let mut lamp = Ink::rgb(84, 98, 108);
                            if sin(t*(3+k*1.7) + k*2) > 0 { lamp = Ink::rgb(126, 226, 140); }
                            stage.disc(k*10+30, 42, 3, lamp);
                        }
                    }
                    stage.group(0, -64, 0, 1) {
                        // Udo wychodzi spod koca, kolano jest lekko ugięte.
                        stage.limb(318, 2, 124, 452, 112, 128, shade);
                        stage.limb(316, -3, 118, 450, 104, 120, plaster);
                        stage.limb(322, -34, 72, 440, 44, 70, gleam);
                        for k in 0..5 {
                            let a = k*0.17 - 0.72 + 0.03*sin(spin);
                            stage.thread(330+30*cos(a), 10+30*sin(a), 330+(118+k*3)*cos(a-0.3), (118+k*3)*sin(a-0.3), 2, seam);
                        }
                        // Stopa: podeszwa w lewo, palce w górę.
                        for k in 0..5 {
                            let size = 1.12 - k*0.1;
                            stage.group(-436+k*23, -164-k*2, 0.05*sin(t*1.7+k*0.9) + (k-2)*0.045, size) {
                                stage.rect(0, -14, 20, 46, Ink::rgb(176, 202, 212));
                                stage.rect(-1, -15, 16, 42, Ink::rgb(222, 236, 240));
                                for m in 0..4 { stage.rect(m*4-6, -30, 2.4, 13, gold); }
                                stage.quad(-5, -14, 5, -14, 4, 6, -4, 6, Ink::rgb(188, 212, 222));
                                let mut link = Ink::rgb(120, 140, 146);
                                if sin(t*(2.3+k) + k*1.3) > 0.1 { link = Ink::rgb(96, 204, 116); }
                                stage.disc(0, 11, 2.6, link);
                            }
                        }
                        for k in 0..6 { stage.disc(k*21-444, -150+4*sin(k*2.3), 14, sheet); }
                        stage.limb(-346, 5, 104, -392, -104, 64, shade);
                        stage.limb(-346, 0, 104, -290, 0, 105, shade);
                        stage.limb(-346, 0, 98, -391, -106, 58, plaster);
                        stage.limb(-346, -2, 98, -290, -2, 100, plaster);
                        stage.limb(-356, -14, 66, -397, -106, 36, gleam);
                        for k in 0..6 {
                            let mid = k*25;
                            let wide = 104 - k*7.5;
                            let mut fx = -352 - k*8 - wide;
                            let mut fy = 24 - mid + wide*0.36;
                            for m in 0..6 {
                                let a = (m+1)/3 - 1;
                                let gx = -352 - k*8 + a*wide*0.97;
                                let gy = 24 - mid - a*wide*0.36 + 16*(1-a*a);
                                if m > 0 { stage.thread(fx, fy, gx, gy, 2, seam); }
                                fx = gx;
                                fy = gy;
                            }
                        }
                        // Łydka: walec jaśniejszy od góry.
                        for k in 0..5 {
                            let mut a = -1;
                            let mut b = -0.86;
                            let mut from = Ink::rgb(188, 200, 202);
                            let mut to = Ink::rgb(232, 235, 231);
                            if k == 1 { a = b; b = -0.42; from = to; to = Ink::rgb(255, 254, 249); }
                            if k == 2 { a = -0.42; b = 0.3; from = Ink::rgb(255, 254, 249); to = Ink::rgb(241, 240, 232); }
                            if k == 3 { a = 0.3; b = 0.78; from = Ink::rgb(241, 240, 232); to = Ink::rgb(204, 211, 210); }
                            if k == 4 { a = 0.78; b = 1; from = Ink::rgb(204, 211, 210); to = Ink::rgb(146, 162, 168); }
                            stage.fade(-296, 105*a, 316, 123.5*a, 316, 123.5*b, -296, 105*b, from, to);
                        }
                        // Zwoje bandaża biegną śrubą, więc przy obrocie wędrują wzdłuż nogi.
                        let pitch = 88;
                        let slide = (spin/6.2832 - floor(spin/6.2832))*pitch;
                        for k in 0..9 {
                            let x = k*pitch - 402 + slide;
                            let mut fx = x - pitch/4;
                            let mut fy = 0 - 114 - 0.03*fx;
                            for m in 0..8 {
                                let a = (m+1)*0.3927 - 1.5708;
                                let gx = x + pitch*a/6.2832;
                                let gy = (114+0.03*gx)*sin(a);
                                if gx > -296 && gx < 312 && fx > -296 {
                                    stage.thread(fx, fy, gx, gy, 2.5, seam);
                                    stage.thread(fx+3, fy, gx+3, gy, 2, gleam);
                                }
                                fx = gx;
                                fy = gy;
                            }
                        }
                        // Grudki gipsu i pęknięcie siedzą w jednym miejscu, jadą więc razem z podpisami.
                        for k in 0..26 {
                            let x = (k*173) % 560 - 290;
                            let a = k*2.399 - spin;
                            if cos(a) > 0.12 {
                                let y = (114+0.03*x)*sin(a);
                                stage.limb(x, y, 1.6+(k%3)*cos(a), x+9+(k%4)*4, y+1, 1.4, Ink::rgba(120, 138, 144, 46));
                                stage.limb(x, y-1.6, 1.2+(k%3)*cos(a), x+8+(k%4)*4, y-1, 1, gleam);
                            }
                        }
                        for (j, item) in part.into_iter().enumerate() {
                            let x = item.number("x") + 5;
                            let tilt = item.number("tilt");
                            let total = item.number("total");
                            let mark = item.number("mark");
                            let high = item.number("high");
                            let side = item.number("side");
                            let wide = item.number("wide");
                            let long = item.number("long");
                            let angle = item.number("s")/116 - spin;
                            let color = item.number("ink");
                            let mut pen = Ink::rgb(28, 62, 140);
                            if color == 1 { pen = Ink::rgb(158, 30, 62); }
                            if color == 2 { pen = Ink::rgb(16, 104, 74); }
                            if color == 3 { pen = Ink::rgb(42, 42, 50); }
                            let solid = pen;
                            let mut done = 1;
                            if item.attr("fresh") == "true" { done = item.rise(2.2); }
                            if item.id() == "draft" {
                                pen = Ink::rgba(28, 62, 140, 130);
                                if color == 1 { pen = Ink::rgba(158, 30, 62, 130); }
                                if color == 2 { pen = Ink::rgba(16, 104, 74, 130); }
                                if color == 3 { pen = Ink::rgba(42, 42, 50, 130); }
                            }
                            let round = 114 + 0.03*x;
                            let y = round*sin(angle);
                            let wet = item.attr("wet") == "true" && item.rise(2.4) < 1;
                            let draft = item.id() == "draft";
                            let dry = item.rise(2.4);
                            for (m, words) in item.into_iter().enumerate() {
                                if m == 0 {
                                    let ly = (high-total)/2;
                                    stage.scrawl(words, x-ly*sin(tilt), angle+ly*cos(tilt)/round, wide, high, tilt, round, done, pen);
                                } else {
                                    let ly = (total-mark)/2;
                                    stage.scrawl(words, x+side*cos(tilt)-ly*sin(tilt), angle+(side*sin(tilt)+ly*cos(tilt))/round, long, mark, tilt, round, max(0, done*2-1), pen);
                                }
                            }
                            if draft {
                                // Marker czeka przy słowie, z tej strony, z której jest miejsce.
                                let mut at = x + wide/2 + 14;
                                let mut lean = 0.03*sin(t*3) - 0.5;
                                if x > 0 { at = x - wide/2 - 14; lean = 0.03*sin(t*3) + 3.64; }
                                stage.group(at, y, lean, 1) {
                                    stage.limb(24, 6, 10, 116, 6, 10, Ink::rgba(40, 60, 70, 50));
                                    stage.quad(4, -3, 18, -8, 18, 8, 4, 3, shine);
                                    stage.limb(0, 0, 1.8, 5, 0, 2.8, pen);
                                    stage.limb(24, 0, 10, 116, 0, 10, solid);
                                    stage.rect(70, -6, 90, 2, Ink::rgba(255, 255, 255, 60));
                                }
                            }
                            if wet {
                                for m in 0..7 {
                                    let go = (dry*2.2 + m*0.143) % 1;
                                    let puff = Ink::rgba(178, 214, 224, 150*(1-go)*(1-dry));
                                    stage.limb(x-wide*0.6+go*wide*1.1, y+(m-3)*total*0.14+4*sin(go*7+m), 2+go*4, x-wide*0.6+go*wide*1.1+26, y+(m-3)*total*0.14+4*sin(go*7+m+0.8), 1+go*3, puff);
                                }
                            }
                        }
                        // Taśma owija nogę na obu końcach gipsu, szelki trzymają ją w powietrzu.
                        for k in 0..2 {
                            let x = k*513 - 251;
                            let r = 115 + 0.03*x;
                            stage.quad(x-13, 0-r, x+13, 0-r, x+13, r, x-13, r, tape);
                            for m in 0..9 {
                                let a = m*0.6981 - spin;
                                if cos(a) > 0 { stage.thread(x-7, (r-1)*sin(a), x+7, (r-1)*sin(a)-6*cos(a), 0.5+4*cos(a), Ink::rgb(250, 190, 150)); }
                            }
                            let y = r*sin(0.4-spin);
                            if cos(0.4-spin) > 0.1 { stage.quad(x-13, y-3, x+13, y+4, x+13, y+6, x-13, y+1, Ink::rgb(170, 82, 44)); }
                            stage.fade(x-13, 0-r, x+13, 0-r, x+13, 0-r*0.4, x-13, 0-r*0.4, Ink::rgba(40, 60, 70, 60), clear);
                            stage.fade(x-13, r*0.2, x+13, r*0.2, x+13, r, x-13, r, clear, Ink::rgba(40, 60, 70, 130));
                            let belt = k*594 - 288;
                            let wide = 116 + 0.03*belt;
                            stage.thread(belt-19, 0-wide, belt, -196, 3, ink);
                            stage.thread(belt+19, 0-wide, belt, -196, 3, ink);
                            stage.ring(belt, -198, 6, 3, dark);
                            stage.quad(belt-21, 0-wide, belt+21, 0-wide, belt+21, wide+3, belt-21, wide+3, Ink::rgb(44, 118, 138));
                            for m in 0..2 { stage.thread(belt-15+m*30, 0-wide, belt-15+m*30, wide, 1.5, Ink::rgba(255, 255, 255, 110)); }
                            stage.fade(belt-21, 0-wide, belt+21, 0-wide, belt+21, 0-wide*0.4, belt-21, 0-wide*0.4, Ink::rgba(255, 255, 255, 0), Ink::rgba(255, 255, 255, 50));
                            stage.fade(belt-21, wide*0.1, belt+21, wide*0.1, belt+21, wide+3, belt-21, wide+3, clear, Ink::rgba(20, 40, 50, 120));
                        }
                    }
                    // Koc przykrywa udo i kolana routera.
                    stage.limb(474, 54, 126, 700, 120, 130, quilt);
                    stage.quad(349, 60, hw, 60, hw, 340, 356, 340, quilt);
                    for k in 0..9 {
                        let a = k*30;
                        stage.thread(372+a, 340, 384+a*1.1, 60-min(94, 34+a*0.9)+a*0.1, 5, weave);
                    }
                    for k in 0..8 { stage.thread(350, 70+k*36, hw, 78+k*36, 3, weave); }
                    stage.limb(356, 200, 11, 352, 62, 11, sheet);
                    stage.limb(352, 62, 11, 384, -22, 11, sheet);
                    stage.limb(384, -22, 11, 456, -68, 11, sheet);
                }
                "section" if part.id() == "chart" => {
                    stage.group(-497, 214, 0.006*sin(t*0.9)-0.012, 1) {
                        stage.rect(4, 5, 198, 238, Ink::rgba(30, 60, 66, 70));
                        stage.rect(0, 0, 198, 238, Ink::rgb(150, 104, 66));
                        stage.rect(0, 5, 184, 218, sheet);
                        stage.rect(0, -112, 74, 16, dark);
                        stage.rect(0, -117, 74, 4, shine);
                        let mut y = -96;
                        for (j, item) in part.into_iter().enumerate() {
                            if j == 0 { y = y + stage.read(item, -82, y, 19, 168, Ink::rgb(178, 52, 60)) + 5; }
                            else {
                                stage.thread(-82, y-2, 82, y-2, 1, shine);
                                y = y + stage.read(item, -82, y, 15.5, 168, ink) + 5;
                            }
                        }
                    }
                }
                _ => {
                    stage.rect(94, 274, 980, 134, Ink::rgba(30, 60, 66, 70));
                    stage.rect(94, 274, 976, 140, steel);
                    stage.rect(94, 206, 976, 4, sheet);
                    stage.fade(-382, 214, 570, 214, 570, 328, -382, 328, Ink::rgb(176, 190, 197), Ink::rgb(206, 217, 222));
                    // Rolka gipsu i nożyczki czekają na zdjęcie opatrunku.
                    stage.rect(518, 262, 74, 62, plaster);
                    for k in 0..5 { stage.thread(488+k*15, 232, 488+k*15, 292, 1.5, seam); }
                    stage.quad(481, 292, 555, 292, 562, 316, 496, 316, sheet);
                    stage.thread(434, 236, 454, 308, 5, dark);
                    stage.thread(454, 236, 434, 308, 5, dark);
                    stage.ring(431, 312, 8, 3.5, tape);
                    stage.ring(457, 312, 8, 3.5, tape);
                    for (j, item) in part.into_iter().enumerate() {
                        match item {
                            "p" if item.id() == "hint" => {
                                let mut thread = Ink::rgb(30, 104, 116);
                                if item.attr("away") == "true" {
                                    let long = 260;
                                    stage.rect(40, 178, long, 34, tape);
                                    for k in 0..16 {
                                        stage.thread(k*16-82, 164, k*16-74, 164, 1.5, sheet);
                                        stage.thread(k*16-82, 192, k*16-74, 192, 1.5, sheet);
                                    }
                                    thread = ink;
                                }
                                stage.handle(&item, 40, 178, 500, 36);
                                stage.place(item, 40, 178, 17, thread);
                            }
                            "p" if item.id() == "blow" => {
                                // Plaster z opatrunkiem; pod kursorem lekko się unosi.
                                let mut rise = 0;
                                if item.touched() { rise = 3; }
                                stage.handle(&item, 312, 250, 206, 66);
                                stage.limb(244, 252, 31, 380, 252, 31, Ink::rgba(40, 60, 70, 70));
                                stage.limb(244, 249-rise, 31, 380, 249-rise, 31, Ink::rgb(238, 186, 146));
                                stage.rect(312, 249-rise, 118, 62, Ink::rgb(250, 214, 182));
                                for k in 0..6 {
                                    let x = 226 + (k%2)*12;
                                    stage.disc(x, 236+floor(k/2)*13-rise, 2, Ink::rgb(196, 140, 104));
                                    stage.disc(x+160, 236+floor(k/2)*13-rise, 2, Ink::rgb(196, 140, 104));
                                }
                                stage.place(item, 312, 249-rise, 23, ink);
                            }
                            "p" => {
                                let k = j - 1;
                                let mut color = Ink::rgb(28, 62, 140);
                                if k == 1 { color = Ink::rgb(158, 30, 62); }
                                if k == 2 { color = Ink::rgb(16, 104, 74); }
                                if k == 3 { color = Ink::rgb(42, 42, 50); }
                                let mut x = -372;
                                if item.attr("chosen") == "true" { x = -356; }
                                let y = 229 + k*27.5;
                                stage.handle(&item, -302, y, 150, 27);
                                stage.limb(x+10, y+2, 10, x+110, y+2, 10, Ink::rgba(40, 60, 70, 60));
                                stage.quad(x+116, y-7, x+129, y-3, x+129, y+3, x+116, y+7, shine);
                                stage.limb(x+129, y, 2.6, x+134, y, 1.6, color);
                                stage.limb(x+10, y, 10, x+110, y, 10, color);
                                stage.rect(x+58, y-6, 100, 2, Ink::rgba(255, 255, 255, 60));
                                if item.attr("chosen") == "true" {
                                    for m in 0..4 { stage.thread(x+138+m*5, y+5-(m%2)*10, x+143+m*5, y-5+(m%2)*10, 3, color); }
                                }
                                stage.place(item, x+54, y, 15, sheet);
                            }
                            "input" if item.id() == "note" => {
                                stage.rect(2, 249, 400, 70, Ink::rgba(40, 60, 70, 60));
                                stage.rect(0, 246, 400, 68, sheet);
                                stage.handle(&item, 0, 246, 400, 68);
                                let mut size = 15.5;
                                if item.attr("tight") == "true" { size = 12; }
                                stage.write(item, -190, 214, size, 382, ink);
                            }
                            "input" => {
                                stage.rect(-93, 309, 214, 32, Ink::rgba(40, 60, 70, 60));
                                stage.rect(-95, 306, 210, 32, sheet);
                                stage.handle(&item, -95, 306, 210, 32);
                                stage.write(item, -190, 295, 16, 192, ink);
                            }
                            _ => { stage.read(item, 214, 284, 14.5, 206, ink); }
                        }
                    }
                }
            }
        }
    }
}
