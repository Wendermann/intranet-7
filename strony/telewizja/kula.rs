use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let scale = min(stage.w()/1200, stage.h()/680);
    let hw = stage.w()/2/scale + 2;
    let hh = stage.h()/2/scale + 2;
    let ink = Ink::rgb(52, 26, 40);
    let wall = Ink::rgb(240, 186, 176);
    let berry = Ink::rgb(196, 70, 96);
    let apricot = Ink::rgb(242, 142, 98);
    let blush = Ink::rgb(252, 220, 206);
    let loop_a = Ink::rgb(247, 204, 192);
    let loop_b = Ink::rgb(242, 172, 146);
    let loop_c = Ink::rgb(224, 136, 138);
    let lacquer = Ink::rgb(58, 28, 44);
    let shine = Ink::rgb(112, 60, 80);
    let brass = Ink::rgb(232, 184, 92);
    let old = Ink::rgb(158, 108, 52);
    let enamel = Ink::rgb(246, 248, 246);
    let teak = Ink::rgb(150, 78, 50);
    let grain = Ink::rgb(122, 58, 40);
    let snow = Ink::rgb(244, 248, 252);
    let shadow = Ink::rgba(60, 14, 36, 60);
    let white = Ink::rgb(255, 255, 255);
    let coal = Ink::rgb(34, 30, 42);
    // Stan kuli, zbierany po drodze z kolejnych elementów.
    let mut calm = 9;
    let mut chan = 0;
    let mut ready = 0 - 1;
    let mut gx = 0;
    let mut gy = 0;
    let mut turn = 0;
    let mut fuzz = 0;
    let mut goal = 0;
    stage.flood(wall);
    stage.group(stage.w()/2, stage.h()/2, 0, scale) {
        // Tapeta z lat siedemdziesiątych.
        let cols = floor(hw/75) + 2;
        for i in 0..cols {
            for j in 0..7 {
                let x = (i - floor(cols/2))*150;
                let y = j*128 - 440 + (i%2)*64;
                if y < 300 && abs(x) < hw + 60 {
                    stage.limb(x, y-22, 50, x, y+22, 50, loop_a);
                    stage.limb(x, y-20, 38, x, y+20, 38, loop_b);
                    stage.limb(x, y-18, 25, x, y+18, 25, loop_c);
                    stage.limb(x, y-14, 11, x, y+14, 11, loop_a);
                }
            }
        }
        stage.fade(0-hw, 0-hh, hw, 0-hh, hw, -80, 0-hw, -80, Ink::rgba(120, 30, 60, 70), Ink::rgba(120, 30, 60, 0));
        // Półka meblościanki na wysoki połysk.
        stage.fade(0-hw, 120, hw, 120, hw, 262, 0-hw, 262, Ink::rgba(90, 20, 50, 0), Ink::rgba(90, 20, 50, 90));
        stage.rect(0, 262+hh/2, hw*2, hh, teak);
        for j in 0..5 {
            let y = 270 + j*17;
            stage.quad(0-hw, y, hw, y+4*sin(j*2.3), hw, y+3+4*sin(j*2.3), 0-hw, y+2, grain);
        }
        stage.fade(0-hw, 262, hw, 262, hw, 276, 0-hw, 276, Ink::rgb(226, 150, 104), teak);
        stage.rect(0, 262, hw*2, 2, Ink::rgb(255, 206, 160));

        // Antena wyrasta zza cokołu, a na ścianie wisi rodzinne zdjęcie cyfr.
        let sway = 0.012*sin(t*0.9);
        for j in 0..2 {
            let side = j*2 - 1;
            stage.group(side*150, 150, side*(0.33+sway), 1) {
                stage.limb(0, 0, 4, 0, -230, 4, Ink::rgb(150, 152, 164));
                stage.limb(0, -230, 3, 0, -390, 3, Ink::rgb(190, 194, 204));
                stage.limb(0, -390, 2, 0, -486, 2, Ink::rgb(226, 230, 236));
                stage.disc(0, -488, 7, berry);
                stage.disc(-2, -490, 2, blush);
            }
        }
        stage.group(446, -150, 0.03, 1) {
            stage.thread(-60, -98, 0, -138, 2, ink);
            stage.thread(60, -98, 0, -138, 2, ink);
            stage.disc(0, -138, 4, old);
            stage.rect(8, 10, 262, 198, shadow);
            stage.rect(0, 0, 262, 198, old);
            stage.rect(0, 0, 254, 190, brass);
            stage.rect(0, 0, 230, 166, Ink::rgb(120, 146, 150));
            stage.fade(-115, 30, 115, 30, 115, 83, -115, 83, Ink::rgb(120, 146, 150), Ink::rgb(82, 100, 112));
            for j in 0..7 {
                let mut x = j*50 - 78;
                let mut y = 34;
                if j < 3 { x = j*50 - 70; y = -34; }
                if j > 2 { x = (j-3)*46 - 90; }
                stage.thread(x-6, y+14, x-8, y+34, 3, coal);
                stage.thread(x+6, y+14, x+8, y+34, 3, coal);
                stage.disc(x-10, y+35, 3.5, coal);
                stage.disc(x+10, y+35, 3.5, coal);
                stage.thread(x-12, y+2, x-20, y+14, 2.5, coal);
                stage.thread(x+12, y+2, x+20, y+14, 2.5, coal);
            }
            stage.note("0", -70, -34, 42, blush);
            stage.note("1", -20, -34, 42, apricot);
            stage.note("2", 30, -34, 42, Ink::rgb(255, 222, 130));
            stage.note("3", -90, 34, 42, Ink::rgb(255, 222, 130));
            stage.note("4", -44, 34, 42, blush);
            stage.note("5", 2, 34, 42, Ink::rgb(196, 226, 206));
            stage.note("6", 48, 34, 42, apricot);
            // Ktoś wyciął ósemkę.
            stage.limb(97, -26, 19, 97, -26, 19, blush);
            stage.disc(97, 8, 23, blush);
            stage.quad(84, 26, 110, 26, 116, 72, 78, 72, blush);
            stage.disc(97, -26, 16, wall);
            stage.disc(97, 8, 20, wall);
            stage.quad(87, 24, 107, 24, 112, 69, 82, 69, wall);
            stage.rect(0, 116, 190, 24, Ink::rgb(250, 236, 226));
            stage.note("rodzina w komplecie", 0, 116, 14, ink);
        }
        // Ryba ze szkła i kryształ: bez nich żaden odbiornik nie działał.
        stage.group(-440, 196, 0, 1) {
            stage.limb(-60, 66, 5, 80, 66, 5, shadow);
            stage.quad(56, -4, 118, -56, 104, 6, 118, 50, Ink::rgb(38, 150, 142));
            stage.quad(66, -2, 108, -40, 98, 6, 108, 36, Ink::rgb(240, 176, 74));
            stage.limb(-52, 6, 46, 50, 2, 18, Ink::rgb(24, 116, 128));
            stage.limb(-50, 0, 38, 40, 0, 13, Ink::rgb(54, 176, 164));
            stage.limb(-44, 12, 22, 20, 8, 9, Ink::rgb(240, 176, 74));
            stage.quad(-40, -40, 10, -58, 36, -48, 24, -16, Ink::rgb(38, 150, 142));
            stage.quad(-24, 40, 6, 62, 20, 60, 10, 26, Ink::rgb(38, 150, 142));
            stage.limb(-68, -24, 6, -20, -30, 4, Ink::rgba(255, 255, 255, 150));
            stage.disc(-70, -6, 9, enamel);
            stage.disc(-72, -6, 4.5, coal);
            stage.limb(-100, 8, 5, -92, 14, 5, Ink::rgb(214, 70, 90));
            stage.quad(-58, 48, -30, 48, -20, 66, -70, 66, Ink::rgb(24, 116, 128));
        }
        stage.group(506, 206, 0, 1) {
            stage.limb(-36, 58, 4, 52, 58, 4, shadow);
            stage.quad(-58, -50, 58, -50, 38, 44, -38, 44, Ink::rgba(206, 232, 244, 170));
            stage.quad(-58, -50, 58, -50, 56, -42, -56, -42, Ink::rgb(240, 250, 254));
            for j in 0..6 {
                stage.quad(j*20-50, -36, j*20-41, -16, j*20-50, 6, j*20-59+j*0.5, -16, Ink::rgba(255, 255, 255, 130));
                stage.quad(j*15-37, 2, j*15-30, 16, j*15-37, 32, j*15-44, 16, Ink::rgba(120, 170, 200, 120));
            }
            stage.quad(-26, 44, 26, 44, 40, 57, -40, 57, Ink::rgba(190, 220, 236, 220));
        }

        for (i, el) in page.into_iter().enumerate() {
            match el {
                "i" => { calm = el.age(); }
                "section" if el.id() == "guide" => {
                    let spot = el.glide("at")*46 - 124;
                    stage.group(-441, -92, -0.022, 1) {
                        stage.quad(-144, -204, 158, -200, 156, 206, -148, 202, shadow);
                        stage.quad(-152, -212, 150, -208, 152, 196, -154, 198, Ink::rgb(236, 230, 226));
                        for j in 0..18 {
                            stage.group(j*17-145, 196, 0, 1) { stage.polygon(0, 0, 9, 4, Ink::rgb(236, 230, 226)); }
                        }
                        stage.quad(-152, -212, 150, -208, 150, -158, -152, -158, berry);
                        stage.group(-134, -210, -0.6, 1) { stage.rect(0, 0, 70, 20, Ink::rgba(255, 236, 170, 190)); }
                        stage.group(132, -206, 0.6, 1) { stage.rect(0, 0, 70, 20, Ink::rgba(255, 236, 170, 190)); }
                        for (j, row) in el.into_iter().enumerate() {
                            match row {
                                "h1" => { stage.place(row, 0, -184, 26, enamel); }
                                _ => {
                                    let y = j*46 - 170;
                                    stage.handle(&row, 0, y, 298, 46);
                                    if row.touched() { stage.rect(0, y, 296, 44, Ink::rgba(242, 142, 98, 60)); }
                                    if j > 1 { stage.rect(4, y-23, 276, 1.8, Ink::rgba(52, 26, 40, 40)); }
                                    let mut lead = Ink::rgb(104, 80, 90);
                                    if row.number("busy") > 0 { lead = Ink::rgb(30, 74, 150); }
                                    for (k, bit) in row.into_iter().enumerate() {
                                        match bit {
                                            "i" => { stage.place(bit, -124, y, 32, berry); }
                                            "b" => { stage.read(bit, -96, y-23, 18.5, 240, ink); }
                                            _ => { stage.read(bit, -96, y-1, 14.5, 250, lead); }
                                        }
                                    }
                                }
                            }
                        }
                        // Kółko czerwonym długopisem wędruje na oglądany kanał.
                        for j in 0..26 {
                            let a = j*0.262 - 2.2;
                            let b = a + 0.262;
                            let ra = 19 + j*0.12 + 1.5*sin(a*3);
                            let rb = 19 + (j+1)*0.12 + 1.5*sin(b*3);
                            stage.thread(-124 + ra*cos(a)*1.12, spot + ra*sin(a), -124 + rb*cos(b)*1.12, spot + rb*sin(b), 2.4, Ink::rgb(214, 38, 46));
                        }
                    }
                }
                "section" if el.id() == "glass" => {
                    chan = el.number("chan");
                    ready = el.number("ready");
                    let reach = 1 + sqrt(el.pull_x()*el.pull_x() + el.pull_y()*el.pull_y())/90;
                    gx = el.pull_x()/reach;
                    gy = el.pull_y()/reach;
                    let r = el.glide("red");
                    let g = el.glide("green");
                    let b = el.glide("blue");
                    let beat = 1 + 0.05*sin(t*7.3) + 0.04*sin(t*11.7);
                    for j in 0..7 {
                        stage.disc(0, -85, (470 - j*36)*beat, Ink::rgba(r, g, b, 17));
                    }
                    stage.handle(&el, gx, gy-85, 440, 440);
                }
                "section" if el.id() == "ring" => {
                    goal = el.number("at");
                    turn = el.glide("at") - el.pull_x()/180;
                    fuzz = min(1, abs(turn - goal)*2.6);
                    stage.handle(&el, gx, gy+168, 420, 52);
                }
                "section" if el.id() == "show" => {
                    let tau = el.age() + el.number("late");
                    let mut open = 0;
                    if tau > el.number("a0") && tau < el.number("b0") { open = abs(sin((tau-el.number("a0"))*17.65)); }
                    if tau > el.number("a1") && tau < el.number("b1") { open = abs(sin((tau-el.number("a1"))*17.65)); }
                    if tau > el.number("a2") && tau < el.number("b2") { open = abs(sin((tau-el.number("a2"))*17.65)); }
                    if tau > el.number("a3") && tau < el.number("b3") { open = abs(sin((tau-el.number("a3"))*17.65)); }
                    if tau > el.number("a4") && tau < el.number("b4") { open = abs(sin((tau-el.number("a4"))*17.65)); }
                    let kind = el.attr("kind");
                    let span = max(1, el.number("span"));
                    let price = el.attr("price");
                    let name = el.attr("name");
                    let left = el.attr("left");
                    let frogs = el.number("press") + (el.number("next_press") - el.number("press"))*min(1, tau/span);
                    stage.group(gx, gy-85, gx/900, 1) {
                        if kind == "news" {
                            // Studio Septetu Dziś: bałwan, który nie jest żadną cyfrą.
                            stage.disc(0, 0, 227, Ink::rgb(28, 74, 104));
                            for j in 0..6 {
                                stage.disc(-100, -20, 190-j*24, Ink::rgba(96, 178, 200, 22));
                            }
                            for j in 0..7 {
                                let a = j*0.42 - 2.9;
                                stage.quad(210*cos(a), 210*sin(a), 210*cos(a+0.12), 210*sin(a+0.12), 0, 0, 0, 0, Ink::rgba(150, 214, 226, 20));
                            }
                            stage.rect(47, -84, 222, 148, coal);
                            stage.rect(47, -84, 214, 140, brass);
                            stage.thread(-20, -158, -44, -196, 3, coal);
                            stage.thread(114, -158, 118, -190, 3, coal);
                            let nod = open*2.4 + 1.5*sin(t*1.7);
                            stage.disc(-108, 62, 66, Ink::rgb(184, 210, 226));
                            stage.disc(-104, 58, 64, snow);
                            stage.group(-104, -28+nod, sin(t*0.9)*0.05 + (open-0.4)*0.03, 1) {
                                stage.disc(-3, 3, 45, Ink::rgb(184, 210, 226));
                                stage.disc(0, 0, 43, snow);
                                stage.rect(0, -38, 74, 8, coal);
                                stage.rect(0, -60, 46, 42, coal);
                                stage.rect(0, -45, 46, 8, berry);
                                let mut lid = 6.5;
                                if t%3.7 < 0.13 { lid = 1; }
                                stage.limb(-14, -10-lid/3, 5, -14, -10+lid/3, 5, coal);
                                stage.limb(16, -10-lid/3, 5, 16, -10+lid/3, 5, coal);
                                if lid > 2 {
                                    stage.disc(-12, -13, 1.8, white);
                                    stage.disc(18, -13, 1.8, white);
                                }
                                stage.thread(-22, -23-open*3, -7, -21-open*4, 3, coal);
                                stage.thread(9, -21-open*4, 25, -23-open*2, 3, coal);
                                stage.limb(2, 1, 7, 40, 5+open*2, 1.5, Ink::rgb(240, 128, 52));
                                stage.thread(14, 0, 16, 5, 1.5, Ink::rgb(196, 92, 34));
                                stage.limb(-9, 22, 2.5+open*4, 11, 22, 2.5+open*4, coal);
                                if open > 0.35 { stage.disc(1, 25, 3.5, berry); }
                            }
                            stage.quad(-140, 12, -70, 8, -68, 22, -142, 26, berry);
                            stage.group(-84, 22, 0.25+0.06*sin(t*2+nod), 1) { stage.quad(-9, 0, 9, 0, 11, 44, -11, 44, berry); stage.rect(0, 34, 20, 4, apricot); }
                            stage.disc(-108, 44, 4, coal);
                            stage.disc(-108, 62, 4, coal);
                            stage.thread(-160, 46, -190+open*8, 26-open*16, 5, Ink::rgb(112, 78, 58));
                            stage.thread(-186+open*7, 29-open*15, -198+open*10, 14-open*20, 3, Ink::rgb(112, 78, 58));
                            stage.thread(-186+open*7, 29-open*15, -206+open*9, 28-open*12, 3, Ink::rgb(112, 78, 58));
                            // Biurko, kubek z herbatą trzymany z daleka i pasek z tytułem.
                            stage.quad(-206, 80, 206, 80, 186, 146, -186, 146, Ink::rgb(126, 44, 66));
                            stage.quad(-212, 74, 212, 74, 208, 86, -208, 86, Ink::rgb(226, 120, 104));
                            stage.quad(-52, 64, 0, 62, 6, 74, -56, 74, enamel);
                            stage.thread(-44, 68, -8, 67, 1.5, Ink::rgb(150, 160, 170));
                            stage.rect(172, 60, 26, 28, apricot);
                            stage.ring(188, 60, 8, 4, apricot);
                            for j in 0..3 {
                                let rise = (t*14 + j*12) % 36;
                                stage.disc(170+5*sin(rise*0.2+j), 42-rise, 4+rise*0.12, Ink::rgba(255, 255, 255, 70-rise*1.9));
                            }
                            stage.rect(96, 26, 88, 24, coal);
                            stage.disc(64, 26, 5, Ink::rgb(255, 70+60*sin(t*4), 80));
                            stage.note("na żywo", 104, 26, 14, blush);
                        }
                        if kind == "deal" {
                            let grow = 1 + 0.05*sin(t*8.8);
                            stage.group(122, 62, sin(t*2.2)*0.12, grow) {
                                stage.star(4, 5, 74, 14, 0.8, Ink::rgba(40, 0, 20, 90));
                                stage.star(0, 0, 74, 14, 0.8, Ink::rgb(214, 38, 70));
                                stage.star(0, 0, 64, 14, 0.84, Ink::rgb(255, 224, 92));
                                stage.note("tylko", 0, -30, 16, ink);
                                stage.note(price, 0, 0, 36, ink);
                                stage.note("septetów", 0, 30, 15, ink);
                            }
                            stage.group(-30, -176, -0.05, 1) {
                                stage.rect(0, 0, 210, 40, Ink::rgb(214, 38, 70));
                                stage.note(name, 0, 0, 20, white);
                            }
                            stage.group(-112, 112, 0.05, 1) {
                                stage.rect(0, 0, 150, 30, ink);
                                stage.note("zostało sztuk:", -20, 0, 13.5, blush);
                                stage.note(left, 50, 0, 17, Ink::rgb(255, 224, 92));
                            }
                        }
                        if kind == "sky" {
                            let night = 0.5 + 0.5*sin(tau/span*0.9);
                            stage.disc(0, 0, 227, Ink::rgb(96, 158, 206));
                            for j in 0..7 { stage.disc(0, 70+j*8, 196-j*22, Ink::rgba(214, 236, 246, 34)); }
                            stage.disc(0, 0, 227, Ink::rgba(30, 40, 96, 60*night));
                            // Kable między sieciami, a nimi wędruje front.
                            stage.thread(-96, -36, 96, -36, 5, Ink::rgb(66, 92, 132));
                            stage.thread(-96, 92, 96, 92, 5, Ink::rgb(66, 92, 132));
                            stage.thread(-96, -36, -96, 92, 5, Ink::rgb(66, 92, 132));
                            stage.thread(96, -36, 96, 92, 5, Ink::rgb(66, 92, 132));
                            for j in 0..4 {
                                let run = (t*34 + j*48) % 192 - 96;
                                stage.rect(run, -36, 10, 6, Ink::rgb(255, 224, 92));
                                stage.rect(0-run, 92, 10, 6, Ink::rgb(255, 224, 92));
                            }
                        }
                        for (j, part) in el.into_iter().enumerate() {
                            match part {
                                "b" if kind == "news" => {
                                    stage.quad(-184, 90, 184, 90, 178, 116, -178, 116, Ink::rgb(206, 38, 52));
                                    stage.place(part, 0, 103, 18, white);
                                }
                                "small" => {
                                    stage.quad(-178, 116, 178, 116, 172, 138, -172, 138, Ink::rgb(255, 224, 92));
                                    stage.crop(0, 127, 346, 22) { stage.read(part, 172-tau*58, 115.5, 14.5, 6000, ink); }
                                }
                                "b" => {
                                    // Wyspa jednej sieci: pogoda przechodzi z „teraz” w „zaraz” przez całą porę.
                                    let k = min(1, tau/span);
                                    let cx = (j%2)*196 - 98;
                                    let cy = floor(j/2)*128 - 48;
                                    let wet = part.number("wet") + (part.number("next_wet") - part.number("wet"))*k;
                                    let mut sort = part.number("kind");
                                    if k > 0.86 { sort = part.number("next_kind"); }
                                    let mut land = Ink::rgb(118, 168, 98);
                                    if sort == 4 { land = Ink::rgb(232, 240, 248); }
                                    stage.limb(cx-48, cy+12, 14, cx+48, cy+12, 14, Ink::rgb(120, 82, 66));
                                    stage.limb(cx-50, cy+6, 13, cx+50, cy+6, 13, land);
                                    if j == 0 {
                                        stage.rect(cx-30, cy-14, 24, 34, berry); stage.rect(cx-6, cy-8, 24, 22, apricot); stage.rect(cx+20, cy-18, 26, 42, Ink::rgb(150, 78, 90));
                                        for w in 0..4 { stage.rect(cx-35+w*17, cy-14+(w%2)*5, 5, 7, Ink::rgb(255, 224, 140)); }
                                    }
                                    if j == 1 {
                                        stage.thread(cx-22, cy+2, cx-18, cy-28, 6, Ink::rgb(206, 38, 52)); stage.thread(cx+22, cy+2, cx+18, cy-28, 6, Ink::rgb(206, 38, 52));
                                        stage.rect(cx, cy-20, 48, 5, Ink::rgb(206, 38, 52)); stage.quad(cx-36, cy-36, cx+36, cy-36, cx+31, cy-28, cx-31, cy-28, coal);
                                    }
                                    if j == 2 {
                                        stage.rect(cx, cy-14, 46, 30, Ink::rgb(248, 214, 96)); stage.quad(cx-28, cy-28, cx+28, cy-28, cx, cy-46, cx, cy-46, coal);
                                        stage.rect(cx, cy-16, 24, 14, enamel); stage.thread(cx-12, cy-23, cx, cy-14, 2, berry); stage.thread(cx+12, cy-23, cx, cy-14, 2, berry);
                                    }
                                    if j == 3 {
                                        for w in 0..3 { let h = 26 + (w%2)*18; stage.quad(cx-34+w*24, cy+2, cx-18+w*24, cy+2, cx-22+w*24, cy-h, cx-30+w*24, cy-h, Ink::rgb(78, 70, 104)); stage.disc(cx-26+w*24, cy-h-5, 3, apricot); }
                                    }
                                    if sort < 2 {
                                        stage.group(cx+34, cy-54, t*0.3, 1) { stage.star(0, 0, 21+sin(t*3), 7, 0.62, Ink::rgb(255, 206, 74)); stage.disc(0, 0, 12, Ink::rgb(255, 238, 150)); }
                                    }
                                    let puff = min(1, wet/55);
                                    let mut tone = Ink::rgb(248, 250, 252);
                                    if wet > 60 { tone = Ink::rgb(188, 200, 216); }
                                    if sort == 3 { tone = Ink::rgb(98, 104, 132); }
                                    if wet > 30 {
                                        let slide = 7*sin(t*0.4+j*2);
                                        stage.limb(cx-34*puff+slide, cy-50, 11*puff, cx+34*puff+slide, cy-50, 12*puff, tone);
                                        stage.disc(cx-10+slide, cy-58, 17*puff, tone);
                                        stage.disc(cx+13+slide, cy-56, 13*puff, tone);
                                        if sort > 1 && sort < 5 {
                                            for w in 0..9 {
                                                let fall = (t*(74-sort*8+sort*sort*2) + w*37) % 44;
                                                let dx = cx - 32 + w*8 + slide;
                                                if sort == 4 { stage.disc(dx+3*sin(fall*0.2+w), cy-40+fall, 2.2, white); }
                                                else {
                                                    if w%2 == 0 { stage.note("1", dx, cy-38+fall, 11, Ink::rgb(20, 52, 120)); }
                                                    else { stage.note("0", dx, cy-38+fall, 11, Ink::rgb(20, 52, 120)); }
                                                }
                                            }
                                        }
                                        if sort == 3 && (t*1.7+j) % 2.3 < 0.16 {
                                            stage.quad(cx-2, cy-42, cx+10, cy-42, cx+2, cy-22, cx-8, cy-22, Ink::rgb(255, 240, 130));
                                            stage.quad(cx-3, cy-24, cx+8, cy-24, cx-8, cy+4, cx-8, cy+4, Ink::rgb(255, 240, 130));
                                        }
                                    }
                                    if sort == 5 {
                                        for w in 0..4 { stage.limb(cx-40+6*sin(t*0.7+w), cy-26+w*10, 4, cx+40+6*sin(t*0.6+w*2), cy-26+w*10, 5, Ink::rgba(236, 240, 246, 170)); }
                                    }
                                    stage.rect(cx, cy+38, 122, 26, enamel);
                                    stage.place(part, cx, cy+38, 16, ink);
                                }
                                _ => { stage.place(part, 9000, 0, 10, ink); }
                            }
                        }
                        if kind == "sky" {
                            // Żaba-barometr: szczebel drabiny to ciśnienie.
                            stage.thread(-15, 132, -11, -172, 5, teak);
                            stage.thread(15, 132, 11, -172, 5, teak);
                            for j in 0..7 { stage.thread(-15+j*0.5, 112-j*42, 15-j*0.5, 112-j*42, 4, teak); }
                            stage.group(0, 0, 0, 1) {
                                let up = 92 - frogs*42 - 4*open;
                                stage.limb(-17, up+8, 7, -20, up+18, 4, Ink::rgb(66, 136, 62));
                                stage.limb(17, up+8, 7, 20, up+18, 4, Ink::rgb(66, 136, 62));
                                stage.limb(0, up-2, 17, 0, up+4, 20, Ink::rgb(98, 176, 78));
                                stage.disc(0, up+8, 13, Ink::rgb(214, 232, 150));
                                stage.disc(-10, up-20, 8, Ink::rgb(98, 176, 78)); stage.disc(10, up-20, 8, Ink::rgb(98, 176, 78));
                                stage.disc(-10, up-21, 5.5, white); stage.disc(10, up-21, 5.5, white);
                                stage.disc(-9+2*sin(t*0.8), up-21, 2.8, coal); stage.disc(11+2*sin(t*0.8), up-21, 2.8, coal);
                                stage.limb(-9, up-5, 1.5+open*4, 9, up-5, 1.5+open*4, Ink::rgb(120, 30, 52));
                            }
                        }
                    }
                }
                "canvas" if el.id() == "screen" => {
                    let mut lit = 0;
                    if chan > 1 && ready == chan { lit = 255; }
                    let whirl = max(0, 1.4-calm);
                    stage.group(gx, gy-85, gx/900, 1) {
                        stage.disc(0, 0, 226, Ink::rgb(38, 44, 66));
                        stage.globe(el, 0, 0, 226, 0.5, whirl*whirl*5, Ink::rgba(255, 255, 255, lit));
                    }
                }
                "canvas" if el.id() == "photo" => {
                    stage.group(gx, gy-85, gx/900, 1) {
                        if el.number("pic") < 0 { stage.place(el, 9000, 0, 10, ink); }
                        else {
                            let slide = 1 - el.rise(0.4);
                            stage.place(el, 47, -84, 10, ink);
                            stage.fade(-55, -147, 60, -147, 10, -21, -55, -21, Ink::rgba(255, 255, 255, 60), Ink::rgba(255, 255, 255, 0));
                            stage.rect(47, -84, 202*slide, 126, coal);
                        }
                    }
                }
                "canvas" => {
                    // Śnieg na ekranie: jedna klatka szumu obracana co chwilę o inny kąt.
                    let held = min(1, (abs(gx)+abs(gy))/50);
                    let mut haze = max(max(fuzz, held*0.8), min(1, 1.5-calm*1.1));
                    if ready != chan { haze = max(haze, 0.9); }
                    stage.group(gx, gy-85, floor(t*26)*2.399, 1) {
                        stage.globe(el, 0, 0, 226, 0.3, 0, Ink::rgba(255, 255, 255, 255*max(0, haze)));
                    }
                }
                "section" if el.id() == "names" => {
                    stage.group(gx, gy-85, gx/900, 1) {
                        // Zaspa na dnie i płatki, które po potrząśnięciu wirują i opadają.
                        for j in 0..8 {
                            let y = 152 + j*9;
                            let a = sqrt(max(0, 51000 - y*y));
                            let b = sqrt(max(0, 51000 - (y+10)*(y+10)));
                            stage.quad(0-a, y, a, y, b, y+10, 0-b, y+10, snow);
                        }
                        for j in 0..7 { stage.disc(j*46-138, 158+4*sin(j*2.1), 21-abs(j-3)*2.4, snow); }
                        let held = min(1, (abs(gx)+abs(gy))/60);
                        let air = calm*(1-held);
                        let spin = 6*air/(1+air);
                        for j in 0..64 {
                            let seed = abs(sin(j*12.99)*437.58) % 1;
                            let salt = abs(sin(j*78.23)*917.31) % 1;
                            let mut y = seed*330 - 190 + air*(16+salt*22) + 14*sin(spin+j)*held;
                            if j < 14 { y = (y+190) % 345 - 190; }
                            if y < 152 {
                                let x = sin(j*2.4 + spin + 0.25*sin(t*0.8+j)) * sqrt(max(0, 47000 - y*y)) - gx*0.2;
                                stage.disc(x, y, 1.6+salt*2.2, Ink::rgba(255, 255, 255, 225));
                            }
                        }
                        // Szkło.
                        stage.ring(0, 0, 226, 12, Ink::rgba(210, 236, 250, 80));
                        stage.ring(0, 0, 231, 5, Ink::rgb(226, 240, 246));
                        stage.ring(0, 0, 234, 2, Ink::rgb(120, 96, 120));
                        for j in 0..16 {
                            let a = 3.45 + j*0.072;
                            let b = a + 0.072;
                            let ra = 214 - 13*sin(j*0.196);
                            let rb = 214 - 13*sin((j+1)*0.196);
                            stage.quad(214*cos(a), 214*sin(a), 214*cos(b), 214*sin(b), rb*cos(b), rb*sin(b), ra*cos(a), ra*sin(a), Ink::rgba(255, 255, 255, 120));
                        }
                        stage.quad(-140, -112, -108, -142, -86, -116, -118, -86, Ink::rgba(255, 255, 255, 54));
                        for j in 0..10 {
                            let a = 0.45 + j*0.08;
                            let b = a + 0.08;
                            let ra = 217 - 6*sin(j*0.314);
                            let rb = 217 - 6*sin((j+1)*0.314);
                            stage.quad(217*cos(a), 217*sin(a), 217*cos(b), 217*sin(b), rb*cos(b), rb*sin(b), ra*cos(a), ra*sin(a), Ink::rgba(255, 255, 255, 90));
                        }
                    }
                    stage.group(gx, gy, 0, 1) {
                        // Cokół: górny pierścień to gałka z nazwami kanałów.
                        stage.limb(-214, 262, 7, 214, 262, 7, shadow);
                        stage.quad(-226, 198, 226, 198, 262, 262, -262, 262, lacquer);
                        stage.fade(-226, 198, 226, 198, 232, 210, -232, 210, shine, lacquer);
                        stage.limb(-222, 196, 6, 222, 196, 6, brass);
                        stage.limb(-262, 260, 5, 262, 260, 5, old);
                        stage.rect(0, 168, 404, 48, lacquer);
                        stage.fade(-202, 144, -202, 192, -110, 192, -110, 144, Ink::rgb(26, 10, 20), Ink::rgba(26, 10, 20, 0));
                        stage.fade(202, 144, 202, 192, 110, 192, 110, 144, Ink::rgb(26, 10, 20), Ink::rgba(26, 10, 20, 0));
                        for j in 0..35 {
                            let a = (j*0.1795 - turn*0.8976);
                            if cos(a) > 0.04 {
                                let x = 201*sin(a);
                                stage.thread(x, 146, x, 151, 2.4*cos(a)+0.4, old);
                                stage.thread(x, 185, x, 190, 2.4*cos(a)+0.4, old);
                            }
                        }
                        stage.rect(0, 168, 158, 32, Ink::rgb(255, 236, 196));
                        for (j, name) in el.into_iter().enumerate() {
                            let a = (j - turn)*0.8976;
                            let near = cos(a);
                            if near > 0.12 {
                                let mut tone = Ink::rgba(250, 206, 190, 235*min(1, near*1.6));
                                if near > 0.94 { tone = Ink::rgb(150, 24, 48); }
                                stage.place(name, 176*sin(a), 168, 11.5+8*near, tone);
                            } else { stage.place(name, 9000, 0, 10, ink); }
                        }
                        stage.polygon(0, 200, 9, 3, brass);
                        stage.limb(-158, 141, 7, 158, 141, 7, old);
                        stage.limb(-160, 138, 6, 160, 138, 6, brass);
                        stage.limb(-120, 136, 1.5, 40, 136, 1.5, Ink::rgb(255, 236, 190));
                        stage.quad(-234, 207, 234, 207, 246, 254, -246, 254, enamel);
                        stage.quad(-234, 207, 234, 207, 235, 210, -235, 210, Ink::rgb(200, 196, 200));
                        for j in 0..2 { stage.disc(j*468-234, 231, 2.6, old); }
                    }
                }
                "section" if el.id() == "talk" => {
                    let tau = el.age() + el.number("late");
                    stage.group(gx, gy, 0, 1) {
                        for (j, line) in el.into_iter().enumerate() {
                            if tau >= line.number("from") && tau < line.number("till") {
                                let tall = stage.measure(&line, 15, 448);
                                stage.read(line, -224, 230.5-tall/2, 15, 448, ink);
                            } else { stage.place(line, 9000, 0, 10, ink); }
                        }
                    }
                }
                "p" if el.id() == "key" => {
                    let vol = el.number("vol");
                    stage.group(gx+204, gy+169, 0, 1) {
                        let mut wind = el.glide("vol")*2.1 - el.pull_y()/14;
                        if vol > 0 { wind = wind + t*0.9; }
                        let c = cos(wind);
                        let wide = 9 + 6*abs(c);
                        stage.handle(&el, 90, 24, 200, 150);
                        stage.rect(2, 0, 12, 30, old);
                        stage.limb(0, 0, 6, 44, 0, 6, brass);
                        stage.limb(44, 0, 8, 66, 30*c, wide, old);
                        stage.limb(44, 0, 8, 66, -30*c, wide, brass);
                        stage.disc(67, 30*c, wide-7, lacquer);
                        stage.disc(67, -30*c, wide-7, lacquer);
                        stage.limb(36, 0, 8, 46, 0, 8, old);
                        stage.limb(8, -2, 1.5, 34, -2, 1.5, Ink::rgb(255, 236, 190));
                        stage.group(44, 6, 0.05*sin(t*1.3) + el.pull_y()/900, 1) {
                            stage.thread(0, 0, 40, 40, 1.6, ink);
                            stage.quad(38, 38, 188, 38, 188, 98, 38, 98, shadow);
                            stage.quad(46, 34, 184, 34, 184, 94, 34, 94, blush);
                            stage.quad(46, 34, 46, 34, 34, 46, 34, 94, blush);
                            stage.disc(46, 44, 3, wall);
                            stage.place(el, 113, 52, 15.5, ink);
                            for j in 0..6 {
                                let mut pip = Ink::rgba(52, 26, 40, 46);
                                if j < vol { pip = berry; }
                                stage.rect(144+j*6.5, 84-j*1.2, 4.5, 6+j*2.4, pip);
                            }
                            stage.note("przekręć klucz", 90, 78, 13, Ink::rgb(120, 70, 86));
                        }
                    }
                }
                _ => {
                    stage.rect(0, 306, 560, 30, old);
                    stage.rect(0, 305, 554, 25, brass);
                    stage.disc(-268, 305, 2.5, old);
                    stage.disc(268, 305, 2.5, old);
                    stage.place(el, 0, 305, 15.5, ink);
                }
            }
        }
    }
}
