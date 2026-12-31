use stage::*;
// Łąka o zmierzchu: siedem balonów, w każdym koszu ktoś gra. Wysokość lotu to wysokość dźwięku.
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let k = min(stage.w()/1200, stage.h()/680);
    let hw = stage.w()/k/2;
    let wide = min(1.25, hw/600);
    let ink = Ink::rgb(24, 30, 34);
    let cream = Ink::rgb(252, 240, 212);
    let straw = Ink::rgb(246, 214, 120);
    let wicker = Ink::rgb(158, 104, 56);
    let bark = Ink::rgb(96, 60, 38);
    let brass = Ink::rgb(226, 172, 72);
    let honey = Ink::rgb(188, 98, 40);
    let mut down = 0;
    let mut night = 0;
    let mut day = 0;
    let mut hour = 0;
    let mut bx = 0;
    let mut by = 0;
    stage.group(stage.w()/2, stage.h()/2, 0, k) {
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "sky" => {
                    down = el.glide("down");
                    hour = el.glide("hour");
                    let storm = el.glide("storm");
                    let fog = el.glide("fog");
                    let sun = el.glide("sun");
                    let falling = el.glide("stars");
                    // Cztery pory: wieczór, zmierzch, noc, wschód. Każda ma wagę zależną od godziny.
                    let e = max(0, 1-hour) + max(0, 1-abs(hour-4));
                    let d = max(0, 1-abs(hour-1));
                    let n = max(0, 1-abs(hour-2));
                    let s = max(0, 1-abs(hour-3));
                    night = min(1, n + d*0.45 + e*0.1);
                    day = min(1, s + e*0.3);
                    let dim = 1 - storm*0.45;
                    let top = Ink::rgb((34*e+16*d+14*n+72*s)*dim, (96*e+52*d+16*n+148*s)*dim, (108*e+76*d+48*n+178*s)*dim);
                    let mid = Ink::rgb((130*e+66*d+36*n+246*s)*dim, (176*e+110*d+42*n+204*s)*dim, (140*e+120*d+92*n+150*s)*dim);
                    let low = Ink::rgb((248*e+220*d+88*n+255*s)*dim, (218*e+196*d+92*n+230*s)*dim, (136*e+122*d+146*n+132*s)*dim);
                    stage.fade(-1700, -900, 1700, -900, 1700, -130, -1700, -130, top, mid);
                    stage.fade(-1700, -131, 1700, -131, 1700, 260, -1700, 260, mid, low);
                    if night > 0.2 { for j in 0..60 {
                        let x = (j*197.3) % 1500 - 750;
                        let y = (j*j*31.7) % 420 - 360;
                        stage.disc(x, y, 0.9+j%3*0.6, Ink::rgba(255, 250, 226, max(0, n*1.25-0.25+d*0.12)*(150+90*sin(t*1.3+j*2))));
                    } }
                    if falling > 0.05 {
                        for j in 0..5 {
                            let fly = (t*0.42 + j*0.37) % 1;
                            let x = (j*331 + floor(t*0.42+j*0.37)*173) % 1300 - 700;
                            stage.limb(x+fly*300, fly*190-350, 2.4*falling, x+fly*300-70, fly*190-394, 0.3, Ink::rgba(255, 246, 210, 230*(1-fly)*falling));
                        }
                    }
                    // Księżyc idzie przez noc, słońce przez przerwę.
                    let mx = (hour-1.9)*620;
                    let my = (hour-1.9)*(hour-1.9)*240 - 258;
                    stage.disc(mx, my, 62, Ink::rgba(255, 246, 206, 26*night));
                    stage.disc(mx, my, 36, Ink::rgba(252, 244, 214, 255*min(1, night*1.6)*max(0, 1-s*2)));
                    stage.disc(mx-11, my-8, 7, Ink::rgba(214, 200, 164, 200*n));
                    stage.disc(mx+12, my+10, 10, Ink::rgba(214, 200, 164, 200*n));
                    stage.disc(mx+9, my-17, 4, Ink::rgba(214, 200, 164, 200*n));
                    if hour > 2.5 {
                        let go = max(0, hour-3);
                        let sx = 150 + go*560;
                        let sy = 330 - min(1, max(0, hour-2.55)*2.3)*370 - go*(1-go)*260 + go*go*330;
                        for j in 0..18 {
                            let a = j*0.349 + t*0.04;
                            stage.quad(sx+cos(a)*66, sy+sin(a)*66, sx+cos(a+0.1)*66, sy+sin(a+0.1)*66, sx+cos(a+0.17)*900, sy+sin(a+0.17)*900, sx+cos(a-0.07)*900, sy+sin(a-0.07)*900, Ink::rgba(255, 240, 180, 30*sun));
                        }
                        stage.disc(sx, sy, 88, Ink::rgba(255, 236, 160, 90));
                        stage.disc(sx, sy, 62, Ink::rgb(255, 226, 112));
                    }
                    for j in 0..6 {
                        let x = (j*337 + t*(5+j%3*3)) % 1900 - 950;
                        let y = j*53%190 - 250;
                        let puff = Ink::rgba(255*(1-n*0.6), 250*(1-n*0.6), 236*(1-n*0.4), (26+40*day)*(1+storm));
                        stage.limb(x-70, y, 13, x+80, y+4, 9, puff);
                        stage.limb(x-20, y-12, 16, x+34, y-10, 12, puff);
                    }
                    if storm > 0.05 {
                        let hit = el.loud("kotly", 0)*storm;
                        stage.fade(-1700, -900, 1700, -900, 1700, 260, -1700, 260, Ink::rgba(236, 240, 255, 150*hit), Ink::rgba(236, 240, 255, 40*hit));
                        for j in 0..70 {
                            let x = (j*131.7 - t*260) % 1500;
                            let y = (j*77.3 + t*900) % 640 - 380;
                            stage.thread(x+750, y, x+738, y+34, 1.4, Ink::rgba(206, 226, 236, 110*storm));
                        }
                    }
                    if fog > 0.03 {
                        for j in 0..9 {
                            let y = 70 + j*19;
                            stage.limb(-760+sin(t*0.16+j)*90, y, 16, 760+cos(t*0.13+j*2)*90, y+6, 22, Ink::rgba(196, 200, 226, 34*fog));
                        }
                    }
                    // Dalekie wzgórza i wzgórze, na którym mieszka publiczność.
                    let g = 1 - night*0.72;
                    let mut ridge = 172 + 26*sin(0) + 12*sin(0);
                    for j in 0..52 {
                        let x = j*36 - 936;
                        let next = 172 + 26*sin((j+1)*0.29) + 12*sin((j+1)*0.71);
                        stage.quad(x, ridge, x+37, next, x+37, 420, x, 420, Ink::rgb(74*g+10, 124*g+18, 98*g+30));
                        ridge = next;
                        if j%7 == 3 || j%17 == 5 { stage.limb(x+18, next-17-j%3*5, 1, x+18, next+8, 6, Ink::rgb(40*g+8, 82*g+14, 66*g+24)); }
                    }
                    for j in 0..40 {
                        let x = j*40 - 800;
                        stage.quad(x, 206+x*x*0.00017, x+41, 206+(x+40)*(x+40)*0.00017, x+41, 420, x, 420, Ink::rgb(78*g+14, 128*g+24, 58*g+30));
                    }
                    for j in 0..7 {
                        let x = j*230 - 700;
                        stage.quad(x, 420, x+130, 420, x*0.86+76, 209+x*x*0.00013, x*0.86, 209+x*x*0.00013, Ink::rgba(232*g, 206*g, 90*g, 34+22*(j%2)));
                    }
                    // Wstęga: ostatnie siedem sekund melodii solisty zostaje na niebie.
                    let solo = "skrzypce_solo";
                    let mut py = 140 - (el.pitch(solo, 0)-34)*4.1;
                    let mut pv = 0;
                    let mut lamp = 0;
                    for j in 0..80 {
                        let v = el.loud(solo, j*0.09);
                        let y = py*0.55 + (140 - (el.pitch(solo, j*0.09)-34)*4.1)*0.45;
                        let wave = 5*sin(t*2.4-j*0.22);
                        let next = 5*sin(t*2.4-j*0.22+0.22);
                        if j > 0 && max(v, pv) > 0.02 {
                            let thin = (1-j/80)*(1-down)*8;
                            stage.quad(-36-j*8.2, y+wave-0.4-v*thin, -27-j*8.2, py+next-0.4-pv*thin, -27-j*8.2, py+next+0.4+pv*thin, -36-j*8.2, y+wave+0.4+v*thin, Ink::rgb(250, 98, 62));
                        }
                        py = y;
                        pv = v;
                        if j == 10 { lamp = y; }
                    }
                    let alone = el.glide("alone");
                    if alone > 0.02 {
                        for j in 0..2 {
                            let from = j*472 - 236;
                            stage.quad(from-3, 184, from+3, 184, 96-j*20, lamp-190, -96+20-j*20, lamp-190+j*4, Ink::rgba(255, 240, 180, 46*alone));
                        }
                    }
                    stage.place(el, 0, 0, 1, ink);
                }
                "section" if el.attr("kind") == "balloon" => {
                    let one = el.attr("one");
                    let two = el.attr("two");
                    let three = el.attr("three");
                    let va = el.loud(one, 0);
                    let vb = el.loud(two, 0);
                    let vc = el.loud(three, 0);
                    let loud = max(va, max(vb, vc));
                    // Środek ciężkości ostatnich dźwięków: balon płynie za frazą, nie za każdą szesnastką.
                    let mut sum = 0;
                    let mut mass = 0;
                    let mut heat = 0;
                    for j in 0..8 {
                        let ago = j*0.2 - 0.25;
                        let wa = el.loud(one, ago);
                        let wb = el.loud(two, ago);
                        let wc = el.loud(three, ago);
                        let pa = el.pitch(one, ago);
                        let pb = el.pitch(two, ago);
                        let pc = el.pitch(three, ago);
                        if pa > 0 { sum = sum + pa*(wa+0.01); mass = mass + wa+0.01; }
                        if pb > 0 { sum = sum + pb*(wb+0.01); mass = mass + wb+0.01; }
                        if pc > 0 { sum = sum + pc*(wc+0.01); mass = mass + wc+0.01; }
                        heat = heat + max(wa, max(wb, wc))*0.4;
                    }
                    let mut note = 46;
                    if mass > 0 { note = sum/mass; }
                    let near = max(0, min(6, el.glide("near") + el.pull_y()/36));
                    let z = (0.7 + near*0.1)*(1-down*0.3);
                    let x = el.number("x")*wide + sin(t*0.35+i*2)*7*(1-down);
                    let y = (140 - (note-34)*4.1 + (1-min(1, heat))*22 + sin(t*0.9+i)*3)*(1-down) + (146 + 9*min(1, max(0, abs(x)/60-4)))*down - 30*(z-1);
                    let w = el.number("wide")/2;
                    let r = el.number("r");
                    let h = el.number("h")*(1-down*0.22);
                    let spin = t*0.06*(i%2*2-1);
                    if el.number("said") > 0 { bx = x; by = y; }
                    let mut a = Ink::rgb(228, 68, 46);
                    let mut b = Ink::rgb(252, 238, 210);
                    if el.id() == "snail" { a = Ink::rgb(202, 112, 58); b = Ink::rgb(244, 222, 172); }
                    if el.id() == "hens" { a = Ink::rgb(38, 122, 158); b = Ink::rgb(238, 240, 224); }
                    if el.id() == "heron" { a = Ink::rgb(54, 162, 142); b = Ink::rgb(246, 222, 120); }
                    if el.id() == "goat" { a = Ink::rgb(136, 172, 62); b = Ink::rgb(52, 104, 78); }
                    if el.id() == "bear" { a = Ink::rgb(116, 78, 156); b = Ink::rgb(214, 190, 232); }
                    if el.id() == "mouse" { a = Ink::rgb(232, 166, 44); b = Ink::rgb(104, 58, 92); }
                    stage.group(x, y, sin(t*0.7+i*1.7)*0.025*(1-down), z) {
                        if loud > 0.02 {
                            for j in 0..6 { stage.disc(0, -66-h*0.55, r*(1.1+j*0.17), Ink::rgba(255, 218, 134, 17*loud*(0.35+night))); }
                        }
                        // Na ziemi powłoka wiotczeje i kładzie się na wiatr.
                        stage.group(0, -66, down*(0.62+0.12*sin(t*0.8+i*2.1)), 1) {
                            stage.canopy(0, 0-h/2, r*(1-down*0.1), h, el.number("mouth"), el.number("stripes"), spin, min(1, loud*1.25+0.1*night), a, b);
                        }
                        let rope = Ink::rgb(92+150*night, 70+140*night, 52+70*night);
                        stage.thread(-w, -2, -el.number("mouth"), -67, 1.4, rope);
                        stage.thread(w, -2, el.number("mouth"), -67, 1.4, rope);
                        stage.rect(0, -53, 22, 5, ink);
                        if loud > 0.03 {
                            stage.limb(0, -57, 4+5*loud, sin(t*31+i)*3, -66-52*loud, 1, Ink::rgba(255, 178, 60, 230));
                            stage.limb(0, -57, 2+3*loud, sin(t*31+i)*2, -62-30*loud, 1, Ink::rgb(255, 250, 220));
                        }
                        let bow = sin(t*9+i)*min(1, va*3);
                        if el.id() == "fox" {
                            let fur = Ink::rgb(232, 122, 48);
                            stage.limb(18, -4, 9, 34, -32+4*bow, 4, fur);
                            stage.limb(33, -30+4*bow, 5, 38, -42+4*bow, 1, cream);
                            stage.limb(1, 2, 15, 0, -22, 10, ink);
                            stage.quad(-6, -26, 5, -26, 1, -2, -4, -2, cream);
                            stage.quad(-4, -27, 4, -27, 4, -22, -4, -22, Ink::rgb(198, 50, 60));
                            stage.group(0, -38, 0.06*bow, 1) {
                                stage.quad(-9, -6, 0, -10, -7, -25, -7, -25, fur);
                                stage.quad(3, -9, 11, -4, 11, -23, 11, -23, fur);
                                stage.quad(-7, -9, -2, -11, -6, -20, -6, -20, ink);
                                stage.limb(1, 0, 12, -17, 5, 3, fur);
                                stage.limb(-4, 6, 6, -17, 6, 2, cream);
                                stage.disc(-20, 4, 2.4, ink);
                                stage.disc(-4, -2, 1.8+0.6*(1-abs(bow)), ink);
                            }
                            stage.limb(-14, -23, 6.5, -24, -18, 5, honey);
                            stage.thread(-26, -18, -46, -9, 2.6, ink);
                            stage.disc(-47, -8, 2.6, bark);
                            stage.limb(9, -20, 4, 2-8*bow, -8, 3, ink);
                            stage.thread(2-8*bow, -8, -32-8*bow, -34, 1.5, cream);
                            stage.disc(2-8*bow, -8, 3.2, fur);
                        }
                        if el.id() == "snail" {
                            let skin = Ink::rgb(168, 186, 112);
                            stage.limb(14, -2, 9, -14, -4, 8, skin);
                            stage.limb(-14, -4, 8, -19, -26, 6, skin);
                            stage.thread(-21, -30, -27, -44+va*4, 2.2, skin);
                            stage.thread(-17, -31, -15, -46+va*4, 2.2, skin);
                            stage.disc(-27, -45+va*4, 4, cream);
                            stage.disc(-15, -47+va*4, 4, cream);
                            stage.disc(-28, -45+va*4, 1.8, ink);
                            stage.disc(-16, -47+va*4, 1.8, ink);
                            stage.disc(-24, -22, 3+4*va, Ink::rgb(224, 156, 122));
                            stage.disc(10, -20, 21+va*2, brass);
                            stage.ring(10, -20, 16, 2.4, honey);
                            stage.ring(12, -18, 10, 2.4, honey);
                            stage.ring(13, -17, 5, 2.2, honey);
                            stage.limb(24, -34, 4, 36, -48, 13+va*3, brass);
                            stage.limb(38, -50, 9+va*2, 40, -52, 7, bark);
                            stage.thread(-24, -20, -8, -22, 2.4, brass);
                        }
                        if el.id() == "heron" {
                            let ash = Ink::rgb(188, 204, 214);
                            stage.limb(7, 0, 13, 12, -14, 8, Ink::rgb(112, 136, 158));
                            stage.limb(8, -14, 5, -3, -30, 3.4, ash);
                            stage.limb(-3, -30, 3.4, 4, -50, 4, ash);
                            stage.limb(3, -54, 6.4, -2, -54, 5, ash);
                            stage.limb(-6, -54, 2.6, -25, -49, 0.7, Ink::rgb(238, 160, 60));
                            stage.thread(6, -58, 22, -56-3*bow, 2, ink);
                            stage.disc(-1, -56, 1.6, ink);
                            stage.thread(-36, -45, 14, -40, 3.2, Ink::rgb(236, 240, 240));
                            for j in 0..4 { stage.disc(-14+j*7, -43+j*0.7-2.4*va*(floor(t*7+j*1.7)%2), 2, ash); }
                        }
                        if el.id() == "goat" {
                            stage.limb(4, 2, 14, 3, -20, 9, Ink::rgb(176, 62, 52));
                            stage.limb(7, -44, 3.4, 20, -56, 1, bark);
                            stage.limb(1, -46, 3.4, 9, -62, 1, bark);
                            stage.limb(3, -36, 10, -11, -27, 6.4, cream);
                            stage.limb(10, -36, 3.4, 20, -30, 2, Ink::rgb(226, 206, 172));
                            stage.disc(-1, -38, 1.9, ink);
                            stage.limb(-7, -20, 4, -5, -9-3*va, 0.8, Ink::rgb(222, 214, 196));
                            stage.limb(-16, -25, 1.4, -31, 0-4*va, 2.6, ink);
                            stage.limb(-31, 0-4*va, 2.6, -34, 6-4*va, 5, ink);
                            stage.disc(-22, -14-2*va, 3.2, cream);
                        }
                        if el.id() == "hens" {
                            for j in 0..3 {
                                let mut v = va;
                                let mut coat = Ink::rgb(246, 240, 226);
                                if j == 1 { v = vb; coat = Ink::rgb(88, 84, 98); }
                                if j == 2 { v = vc; coat = Ink::rgb(212, 122, 62); }
                                let go = sin(t*10+j*2)*min(1, v*3);
                                stage.group(j*29-29, -3-abs(go)*4, go*0.07, 1) {
                                    stage.limb(2, 0, 12, 6, -12, 8, coat);
                                    stage.limb(9, -10, 6, 15, -20, 2, coat);
                                    stage.limb(1, -12, 7, -1, -26, 6, coat);
                                    stage.disc(-3, -33, 2.6, Ink::rgb(216, 50, 48));
                                    stage.disc(1, -34, 3, Ink::rgb(216, 50, 48));
                                    stage.limb(-6, -26, 2.6, -13, -24, 0.6, straw);
                                    stage.disc(-3, -28, 1.4, ink);
                                    stage.limb(-6, -15, 4.4, -13, -11, 3.6, honey);
                                    stage.thread(-14, -11, -24, -6, 1.8, ink);
                                    stage.thread(1-6*go, -4, -18-6*go, -22, 1.3, cream);
                                }
                            }
                        }
                        if el.id() == "bear" {
                            let bass = sin(t*5)*min(1, max(vb, vc)*3);
                            stage.limb(20, 4, 24, 21, -26, 17, bark);
                            stage.disc(9, -58, 5.4, bark);
                            stage.disc(33, -58, 5.4, bark);
                            stage.limb(21, -48, 14, 19, -44, 13, Ink::rgb(118, 76, 48));
                            stage.limb(13, -42, 6.4, 10, -41, 5, Ink::rgb(214, 172, 126));
                            stage.disc(7, -44, 2.6, ink);
                            stage.disc(15, -51, 1.8, ink);
                            stage.limb(4, -2, 14, 1, -24, 9, honey);
                            stage.limb(0, -30, 2.6, -5, -70, 2.2, ink);
                            stage.disc(-6, -72, 4, bark);
                            stage.thread(24+bass*12, -14, -14+bass*12, -10, 1.8, cream);
                            stage.disc(24+bass*12, -14, 4.6, bark);
                            stage.limb(-32, 2, 11, -32, -12, 8, Ink::rgb(120, 124, 132));
                            stage.disc(-32, -24, 9.4, cream);
                            stage.limb(-36, -31, 1.8, -39, -20, 1.8, ink);
                            stage.limb(-28, -32, 1.8, -29, -20, 1.8, ink);
                            stage.disc(-34, -18, 2.2, ink);
                            stage.limb(-21, 0, 8, -22, -12, 5, Ink::rgb(206, 124, 58));
                            stage.thread(-22, -14, -25, -38, 2.2, ink);
                            stage.thread(-36+bow*8, -3, -10+bow*8, -8, 1.4, cream);
                        }
                        if el.id() == "mouse" {
                            stage.limb(-14, -2, 10, -13, -14, 7, Ink::rgb(150, 150, 164));
                            stage.disc(-5, -33, 7, Ink::rgb(226, 156, 156));
                            stage.disc(-20, -31, 6, Ink::rgb(150, 150, 164));
                            stage.limb(-13, -24, 8, -23, -20, 3, Ink::rgb(150, 150, 164));
                            stage.disc(-26, -19, 1.8, ink);
                            stage.disc(-16, -26, 1.5, ink);
                            for j in 0..7 { stage.thread(-40+j*4.6+sin(t*50+j)*va*2, -54+j*2.8, -38+j*4.2, 0, 1, cream); }
                            stage.limb(-44, 2, 3, -44, -60, 3, brass);
                            stage.limb(-44, -60, 4, -8, -40, 2.4, brass);
                            stage.limb(-8, -40, 2.4, -10, 0, 2.6, brass);
                            stage.limb(30, 2, 16, 29, -20, 12, Ink::rgb(86, 62, 58));
                            stage.limb(29, -32, 11, 20, -29, 7, Ink::rgb(108, 78, 70));
                            stage.disc(13, -28, 4.6, Ink::rgb(216, 150, 140));
                            stage.limb(18, -23, 1.6, 15, -30, 0.6, cream);
                            stage.quad(34, -40, 41, -36, 40, -48, 40, -48, bark);
                            stage.disc(24, -34, 1.7, ink);
                            stage.quad(5, -12, 44, -12, 36, 6, 13, 6, Ink::rgb(196, 98, 58));
                            stage.limb(7, -13, 3, 42, -13, 3, cream);
                            let lift = 16*(1-min(1, vb*3));
                            stage.thread(34, -24, 20, -17-lift, 2, straw);
                            stage.disc(20, -17-lift, 4, cream);
                            stage.thread(42, -22, 34, -17-lift*sin(t*20), 2, straw);
                        }
                        stage.quad(-w-3, -3, w+3, -3, w-3, 30, 3-w, 30, wicker);
                        for j in 0..4 { stage.thread(-w-1+j, 3+j*8, w+1-j, 3+j*8, 1.4, Ink::rgba(96, 60, 38, 130)); }
                        stage.limb(-w-3, -3, 3.6, w+3, -3, 3.6, bark);
                        stage.limb(-w-6, 12, 2, -w-6, 24+3*sin(t+i), 5, Ink::rgb(196, 176, 136));
                        stage.limb(w+6, 12, 2, w+6, 24+3*sin(t+i), 5, Ink::rgb(196, 176, 136));
                        stage.limb(0-el.number("sign")/z, 32+13/z, 10/z, el.number("sign")/z, 32+13/z, 10/z, Ink::rgba(20, 30, 36, 190));
                        stage.note(el.attr("name"), 0, 32+13/z, 13.5/z, cream);
                        if el.touched() || el.held() {
                            for j in 0..7 {
                                let mut ball = Ink::rgba(20, 30, 36, 170);
                                if j <= near { ball = Ink::rgb(255, 186, 60); }
                                stage.disc(w+20, 28-j*11, 3.6, ball);
                            }
                        }
                        stage.handle(&el, 0, -10-h/2, r*2, h+130);
                        stage.place(el, 0, 0, 1, ink);
                    }
                }
                "section" if el.id() == "bulbs" => {
                    // Siedem żarówek na siedem nut solisty. Ósma nie świeci od dawna.
                    let g = 1 - night*0.5;
                    let post = Ink::rgb(110*g, 78*g, 54*g);
                    stage.limb(-236, 262, 4, -236, 184, 3, post);
                    stage.limb(236, 262, 4, 236, 184, 3, post);
                    let eight = el.glide("eight");
                    if eight > 0.05 {
                        for j in 0..42 {
                            let fall = (j*0.137 + t*(0.09+j%5*0.012)) % 1;
                            let x = (j*173.3) % (hw*2) - hw + 26*sin(t*1.6+j);
                            let mut c = Ink::rgb(232, 74, 48);
                            if j%3 == 1 { c = Ink::rgb(46, 150, 160); }
                            if j%3 == 2 { c = cream; }
                            stage.group(x, fall*760-400, t*2+j, eight) { stage.rect(0, 0, 11, 6*sin(t*5+j), c); }
                        }
                    }
                    for j in 0..9 {
                        let x = j*52.4 - 236;
                        let q = (j-4.5)/4.5;
                        let p = (j-3.5)/4.5;
                        stage.thread(x, 188+18*(1-q*q), x+52.4, 188+18*(1-p*p), 1.6, ink);
                    }
                    for j in 0..8 {
                        let q = (j-3.5)/4.5;
                        let x = j*52.4 - 183.6;
                        let y = 190 + 18*(1-q*q);
                        let mut lit = 0;
                        for m in 0..5 {
                            let p = floor(el.pitch("skrzypce_solo", m*0.07)+0.5);
                            let step = (floor((p%12*7+3)/12) + 6) % 7;
                            if step == j && p != 86 { lit = max(lit, el.loud("skrzypce_solo", m*0.07)*(1.5-m*0.28)); }
                            if p == 86 && j == 7 { lit = max(lit, 1.3*eight); }
                        }
                        if j == 7 { lit = max(lit, eight*0.7); }
                        lit = min(1, lit);
                        let swing = 0.12*sin(t*1.1+j) + 0.5*max(0, j-6)*(1-eight);
                        stage.group(x, y, swing, 1) {
                            stage.disc(0, 14, 26+8*lit, Ink::rgba(255, 220, 130, 70*lit));
                            stage.rect(0, 4, 7, 8, ink);
                            stage.disc(0, 14, 8.4, Ink::rgb(92+163*lit, 100+128*lit, 100+40*lit));
                            stage.disc(-2.6, 11, 2, Ink::rgba(255, 255, 255, 120));
                        }
                    }
                    for (j, mark) in el.into_iter().enumerate() {
                        let q = (j-3.5)/4.5;
                        stage.place(mark, j*52.4-183.6, 224+18*(1-q*q), 13.5, cream);
                    }
                }
                "section" if el.id() == "village" => {
                    let g = 1 - night*0.6;
                    for (j, house) in el.into_iter().enumerate() {
                        let spot = house.number("spot");
                        let mut x = spot*72 + 38 - hw;
                        if spot > 3 { x = spot*72 + hw - 550; }
                        let y = 238 + x*x*0.0001;
                        let flash = house.number("lamp") - house.glide("lamp");
                        stage.group(x, y, 0, 1) {
                            stage.rect(12, -36, 7, 22, Ink::rgb(120*g, 70*g, 58*g));
                            stage.rect(0, 6, 50, 34, Ink::rgb(236*g, 224*g, 196*g));
                            stage.quad(-31, -9, 31, -9, 20, -32, -20, -32, Ink::rgb((150+40*house.number("me"))*g, (76-20*house.number("me"))*g, 52*g));
                            for m in 0..4 { stage.disc(-8, 6, 13+m*5+70*flash, Ink::rgba(255, 224, 130, 20*night+60*flash)); }
                            stage.rect(-8, 6, 17, 16, Ink::rgb(70+185*min(1, night+flash), 80+140*min(1, night+flash), 90+40*night+90*flash));
                            stage.thread(-8, -2, -8, 14, 1.6, Ink::rgb(236*g, 224*g, 196*g));
                            stage.thread(-17, 6, 1, 6, 1.6, Ink::rgb(236*g, 224*g, 196*g));
                            stage.rect(14, 11, 11, 24, Ink::rgb(92*g, 62*g, 46*g));
                            stage.handle(&house, 0, -2, 62, 60);
                            for (m, name) in house.into_iter().enumerate() { stage.place(name, 0, 35, 13.5, cream); }
                        }
                    }
                    for j in 0..2 {
                        // Krowy: publiczność z własnym zdaniem.
                        let side = j*2-1;
                        let hop = abs(sin(t*2.1+j*2))*1.6;
                        stage.group(side*281, 268-hop, 0, 1) {
                            for m in 0..4 { stage.thread(m*8-14, 6, m*8-14, 20+hop, 3.4, Ink::rgb(226*g, 220*g, 206*g)); }
                            stage.limb(-12, 0, 11, 12, 0, 10, Ink::rgb(240*g, 236*g, 224*g));
                            stage.disc(-6, -4, 5.4, Ink::rgb(52*g, 44*g, 44*g));
                            stage.disc(9, 3, 4.6, Ink::rgb(52*g, 44*g, 44*g));
                            stage.thread(side*22, -4, side*26, 12+3*sin(t*3+j), 1.8, Ink::rgb(226*g, 220*g, 206*g));
                            stage.group(-side*24, -10+2*sin(t*1.3+j), -side*0.2, 1) {
                                stage.limb(-6, -7, 2, -11, -10, 1.2, cream);
                                stage.limb(6, -7, 2, 11, -10, 1.2, cream);
                                stage.limb(0, -3, 7.4, 0, 6, 5.6, Ink::rgb(240*g, 236*g, 224*g));
                                stage.limb(-1.6, 8, 4.4, 1.6, 8, 4.4, Ink::rgb(232*g, 168*g, 160*g));
                                stage.disc(-3, -2, 1.3, ink);
                                stage.disc(3, -2, 1.3, ink);
                            }
                        }
                    }
                }
                "section" if el.id() == "sock" => {
                    let vol = max(0, min(6, el.glide("vol") - el.pull_y()/26));
                    let y = 262 - vol*24;
                    stage.limb(hw-54, 300, 3.4, hw-54, 92, 2.4, Ink::rgb(214, 214, 206));
                    for j in 0..7 { stage.thread(hw-60, 262-j*24, hw-48, 262-j*24, 1.6, Ink::rgb(214, 214, 206)); }
                    let lift = 0.15 + (6-vol)*0.2;
                    stage.group(hw-54, y, lift + 0.05*sin(t*3), 1) {
                        for j in 0..5 {
                            let mut c = Ink::rgb(228, 78, 48);
                            if j%2 == 1 { c = cream; }
                            let wave = sin(t*5-j)*2*vol/6;
                            stage.quad(j*10, wave-9+j, j*10+10.5, wave-8+j, j*10+10.5, wave+8-j, j*10, wave+9-j, c);
                        }
                    }
                    stage.handle(&el, hw-40, y+12, 80, 64);
                    for (j, word) in el.into_iter().enumerate() {
                        stage.limb(hw-96, 314, 10, hw-22, 314, 10, Ink::rgba(20, 30, 36, 190));
                        stage.place(word, hw-59, 314, 13.5, cream);
                    }
                }
                "section" if el.id() == "sign" => {
                    // Napis wykoszony w łące.
                    stage.limb(-216, 288, 38, 216, 288, 38, Ink::rgba(214, 226, 130, 60));
                    for (j, line) in el.into_iter().enumerate() {
                        match line {
                            "h1" => { stage.place(line, 0, 268, 23, cream); }
                            "p" => { stage.place(line, 0, 293, 16, Ink::rgb(250, 226, 140)); }
                            _ => { stage.place(line, 0, 316, 13.5, cream); }
                        }
                    }
                }
                "section" if el.id() == "talk" => {
                    for (j, word) in el.into_iter().enumerate() {
                        let broad = word.number("wide");
                        let at = max(10-hw+broad/2, min(hw-10-broad/2, bx));
                        let grow = word.rise(0.25);
                        stage.group(at, min(214, by+84), 0, grow) {
                            stage.quad(-8, -14, 8, -14, 0, -26, 0, -26, cream);
                            stage.limb(14-broad/2, 0, 16, broad/2-14, 0, 16, cream);
                            stage.place(word, 0, 0, 15, ink);
                        }
                    }
                }
                _ => { stage.place(el, 0, 334, 13, cream); }
            }
        }
    }
}
