use stage::*;
// Jezioro w przekroju, wszystko z kostek 4×4. Ruch też skacze po kostkach.
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let k = min(stage.w()/1200, stage.h()/680);
    let ink = Ink::rgb(29, 43, 99);
    let snow = Ink::rgb(255, 255, 255);
    let ice = Ink::rgb(98, 193, 241);
    let blue = Ink::rgb(47, 111, 208);
    let wood = Ink::rgb(138, 90, 68);
    let plank = Ink::rgb(201, 143, 94);
    let bark = Ink::rgb(58, 37, 54);
    let red = Ink::rgb(216, 67, 78);
    let glass = Ink::rgba(178, 230, 250, 150);
    let mut game = 0;
    stage.flood(Ink::rgb(238, 247, 252));
    stage.group(stage.w()/2, stage.h()/2, 0, k) {
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "canvas" if el.id() == "far" => { stage.place(el, 0, -216, 16, ink); }
                "section" if el.id() == "shore" => {
                    for (j, pine) in el.into_iter().enumerate() {
                        let s = pine.number("scale");
                        let x = pine.number("x");
                        stage.place(pine, x, -76-12.5*s, 16, ink);
                    }
                    // Mgła: płaskie pasma jadą w dwie strony.
                    for j in 0..11 {
                        let way = j%2*2-1;
                        let x = (j*211 + t*(5+j%3*4)*way) % 1500;
                        let at = floor((x + 1500*(1-way)/2 - 750)/4)*4;
                        stage.rect(at, -116+j%5*12, 260+j%4*90, 8+j%2*4, Ink::rgba(255, 255, 255, 130));
                        stage.rect(at+40, -108+j%5*12, 150+j%3*70, 8, Ink::rgba(255, 255, 255, 110));
                    }
                }
                "canvas" => {
                    stage.place(el, 0, 128, 16, ink);
                    // Siedem przerębli.
                    for j in 0..7 {
                        let x = j*92 - 290;
                        let mut y = 38;
                        if j%2 == 1 { y = 88; }
                        if j == 3 { y = 100; }
                        stage.rect(x, y, 76, 20, Ink::rgb(159, 209, 238));
                        stage.rect(x, y, 60, 28, Ink::rgb(159, 209, 238));
                        stage.rect(x, y, 68, 12, blue);
                        stage.rect(x, y, 52, 20, blue);
                        stage.rect(x, y-4, 52, 8, ink);
                        stage.rect(x-12+floor(sin(t*1.4+j)*3)*4, y+4, 16, 4, ice);
                    }
                }
                "section" if el.id() == "fish" => {
                    for (j, one) in el.into_iter().enumerate() {
                        let x = 760 - (t*(16+j*7) + j*331) % 1520;
                        stage.place(one, floor(x/4)*4, 284+floor(sin(t*0.8+j*2)*3)*4+j%3*10, 16, ink);
                    }
                }
                "section" if el.id() == "crowd" => {
                    for (j, man) in el.into_iter().enumerate() {
                        let x = man.number("spot")*76 - 240;
                        let up = man.rise(0.5);
                        stage.crop(x, -40, 90, 78) {
                            stage.note(man.attr("name"), x, -8, 12.5, ink);
                            stage.place(man, x, -48+(1-up)*70-4*floor(max(0, sin(t*3+j*2)*1.4)), 16, ink);
                        }
                    }
                }
                "img" if el.id() == "shrine" => {
                    let shake = el.number("ring") - el.glide("ring");
                    stage.rect(-478, 76, 230, 12, Ink::rgba(52, 104, 159, 90));
                    stage.place(el, -478, -26, 16, ink);
                    // Sznur z papierkami i dzwonek na wietrze.
                    for j in 0..5 {
                        let y = 28+floor(sin(j*0.785)*3)*4-40;
                        stage.rect(-514+j*18, y-22, 20, 6, Ink::rgb(233, 205, 140));
                        if j%2 == 1 { stage.rect(-514+j*18, y-10, 8, 14, snow); }
                    }
                    stage.group(-398, -58, 0.12*sin(t*1.7)+0.9*shake*sin(t*22), 1) {
                        stage.rect(0, 8, 2, 16, ink);
                        stage.rect(0, 24, 20, 16, ice);
                        stage.rect(0, 20, 12, 16, snow);
                        stage.rect(0, 46, 8, 24, red);
                    }
                }
                "section" if el.id() == "rack" => {
                    stage.rect(346, -14, 8, 190, bark);
                    stage.rect(594, -14, 8, 190, bark);
                    stage.rect(470, -118, 284, 16, wood);
                    stage.rect(470, -126, 292, 12, snow);
                    for (j, one) in el.into_iter().enumerate() {
                        let n = j-1;
                        let x = 386 + n%3*84;
                        let y = floor(n/3)*56 - 74;
                        match one {
                            "h2" => {
                                stage.rect(470, -146, 168, 28, snow);
                                stage.place(one, 470, -147, 15, ink);
                            }
                            _ => {
                                let sway = sin(t*1.1+j)*0.02;
                                stage.rect(x, y-28, 3, 14, red);
                                stage.group(x, y, sway, 1) {
                                    stage.quad(-38, -18, -26, -24, 26, -24, 38, -18, plank);
                                    stage.rect(0, 2, 76, 40, plank);
                                    stage.rect(0, 21, 76, 3, wood);
                                    for (m, line) in one.into_iter().enumerate() { stage.place(line, 0, m*17-7, 13-m*0.5, bark); }
                                }
                            }
                        }
                    }
                }
                "img" if el.id() == "toad" => {
                    let up = el.glide("up");
                    if up < 0.02 { stage.crop(0, 900, 1, 1) { stage.place(el, 0, 900, 16, ink); } } else {
                        let cold = 1 - el.number("hp")/9;
                        let hurt = el.number("hit") - el.glide("hit");
                        let hp = el.number("hp");
                        stage.crop(-14, 6, 260, 188) {
                            stage.group(-14, 192-up*170+floor(sin(t*2)*2)*4, 0, 1+0.06*hurt) {
                                if up > 0.5 { stage.handle(&el, 0, 0, 220, 160); }
                                stage.place(el, 0, 0, 16, ink);
                                stage.rect(0, 80-80*cold, 224, 160*cold, glass);
                            }
                        }
                        for j in 0..9 {
                            let mut c = Ink::rgba(255, 255, 255, 200*up);
                            if j < hp { c = Ink::rgba(232, 80, 91, 255*up); }
                            stage.rect(j*20-94, -84, 14, 14, c);
                        }
                    }
                }
                "section" if el.id() == "pond" => {
                    for (j, frog) in el.into_iter().enumerate() {
                        let face = frog.attr("face");
                        let age = frog.age();
                        let mut x = 0;
                        let mut y = 0;
                        let mut size = 0.8;
                        let mut pop = 0;
                        let cold = frog.number("cold");
                        if cold > 0 {
                            x = frog.glide("x");
                            y = frog.glide("y");
                            pop = frog.glide("pop");
                            size = 0.8+pop*0.3;
                        } else {
                            let q = min(1, age/frog.number("long"));
                            x = frog.number("x0") + (frog.number("x1")-frog.number("x0"))*q;
                            y = frog.number("y0") + (frog.number("y1")-frog.number("y0"))*q - frog.number("high")*4*q*(1-q) - 12;
                            // Plusk: krople przy wyskoku i przy wpadnięciu.
                            let wet = max(0, 1-age*3) + max(0, 1-(1-q)*8);
                            let mut at = frog.number("x0");
                            let mut low = frog.number("y0");
                            if q > 0.5 { at = frog.number("x1"); low = frog.number("y1"); }
                            for m in 0..5 { stage.rect(at+m*14-28, low-14-(1-abs(m-2)*0.3)*34*(1-wet)*min(1, wet*6), 8*wet, 8*wet, snow); }
                            size = min(1, 0.5+age*3)*min(1, 0.4+(1-q)*5);
                        }
                        stage.group(floor(x/2)*2, floor(y/2)*2, 0, size) {
                            if cold == 0 { stage.handle(&frog, 0, 0, 104, 92); }
                            stage.place(frog, 0, 2, 16, ink);
                            if face != "" {
                                let mut plate = snow;
                                if face == "⑨" { plate = Ink::rgb(255, 214, 92); }
                                stage.rect(0, 14, 40, 34, ink);
                                stage.rect(0, 14, 32, 26, plate);
                                stage.note(face, 0, 14, 25, ink);
                            }
                            if cold > 0 {
                                stage.rect(0, 0, 92, 80, Ink::rgba(178, 230, 250, 120));
                                stage.rect(0, -40, 84, 4, snow);
                                stage.rect(-44, 0, 4, 72, snow);
                                stage.rect(44, 2, 4, 72, ice);
                                stage.rect(0, 40, 84, 4, ice);
                                stage.rect(-32, -20, 4, 20, snow);
                                stage.rect(-28, -28, 12, 4, snow);
                                let near = max(0, 1-age*2);
                                for m in 0..8 {
                                    let a = m*0.785+0.3;
                                    let far = 40+110*min(age, 0.5);
                                    if near > 0 { stage.rect(cos(a)*far, sin(a)*far, 14*near, 14*near, ice); }
                                    if pop > 0.01 { stage.rect(cos(a+0.4)*(40+60*pop), sin(a+0.4)*(40+60*pop), 12*pop, 12*pop, Ink::rgb(255, 214, 92)); }
                                }
                            }
                        }
                    }
                }
                "img" if el.id() == "cirno" => {
                    let size = el.glide("size");
                    let x = el.glide("x");
                    let y = el.glide("y") + floor(sin(t*2.2)*2.5)*4;
                    // Sześć skrzydeł z lodu wisi obok pleców i drga.
                    if size < 0.03 { stage.crop(0, 900, 1, 1) { stage.place(el, 0, 900, 16, ink); } } else {
                        stage.rect(x, 74, 92-abs(y+62)*0.2, 8, Ink::rgba(52, 104, 159, 70));
                        stage.group(floor(x/2)*2, floor(y/2)*2, 0, size) {
                            for j in 0..6 {
                                let side = j%2*2-1;
                                let row = floor(j/2);
                                let flap = floor(sin(t*7+row)*2)*4;
                                let wx = side*(72+row%2*18);
                                let wy = 34*row-30-flap*(1-row);
                                stage.quad(wx-side*12, wy+8, wx+side*4, wy-12, wx+side*34, wy-14+14*(row-1)+flap, wx+side*6, wy+14, blue);
                                stage.quad(wx-side*7, wy+7, wx+side*5, wy-8, wx+side*28, wy-11+14*(row-1)+flap, wx+side*6, wy+9, Ink::rgb(178, 230, 250));
                                stage.quad(wx-side*4, wy+4, wx+side*5, wy-6, wx+side*20, wy-9+12*(row-1)+flap, wx+side*8, wy-2, snow);
                            }
                            stage.place(el, 0, 0, 16, ink);
                            // Mruga, kiedy nikt nie patrzy.
                            if t*0.31%1 > 0.965 {
                                stage.rect(-16, 6, 16, 16, Ink::rgb(255, 226, 205));
                                stage.rect(16, 6, 16, 16, Ink::rgb(255, 226, 205));
                                stage.rect(-16, 10, 16, 4, ink);
                                stage.rect(16, 10, 16, 4, ink);
                            }
                        }
                    }
                }
                "section" if el.id() == "shelf" => {
                    // Belka na sople: jeden sopel to dziewięć sekund.
                    game = el.glide("game");
                    let left = el.number("left");
                    stage.rect(-318, -300, 4, 120, bark);
                    stage.rect(318, -300, 4, 120, bark);
                    stage.rect(0, -218, 680, 20, wood);
                    stage.rect(0, -224, 680, 8, plank);
                    stage.rect(0, -230, 688, 8, snow);
                    for j in 0..13 { stage.rect(j*52-312, -225, 20+j%3*8, 6, snow); }
                    for j in 0..9 {
                        let x = j*76-304;
                        let mut long = 1;
                        if j >= left { long = 0.12; }
                        if j == left-1 && game > 0.5 { long = 0.75+0.25*abs(sin(t*4)); }
                        stage.rect(x, -208+6*long, 16, 12*long, ice);
                        stage.rect(x, -204+18*long, 12, 26*long, Ink::rgb(178, 230, 250));
                        stage.rect(x, -198+36*long, 8, 18*long, ice);
                        stage.rect(x-2, -204+12*long, 4, 16*long, snow);
                    }
                    stage.place(el, 0, 0, 1, ink);
                }
                "button" if el.id() == "start" => {
                    let away = el.glide("off");
                    let mut lift = 0;
                    if el.touched() { lift = 4; }
                    if away < 2 {
                        stage.group(0, -270-lift-away*200, 0, 1) {
                            stage.rect(0, 4, 300, 60, ink);
                            stage.rect(0, 0, 308, 52, ink);
                            stage.rect(0, 0, 300, 52, blue);
                            stage.rect(0, -22, 292, 4, ice);
                            stage.handle(&el, 0, 0, 308, 60);
                            for (j, word) in el.into_iter().enumerate() { stage.place(word, 0, 0, 21, snow); }
                        }
                    }
                }
                "section" if el.id() == "sum" => {
                    let at = el.glide("at");
                    for (j, line) in el.into_iter().enumerate() {
                        match line {
                            "b" => { stage.place(line, at+34, -262, 32, ink); }
                            _ => { stage.place(line, 430, -262, 25, blue); }
                        }
                    }
                }
                "section" if el.id() == "gifts" => {
                    for (j, box) in el.into_iter().enumerate() {
                        let spot = box.glide("spot");
                        let col = spot%9;
                        let fall = box.rise(0.9);
                        let x = floor(spot)%9*96 - 226;
                        let y = 152 + floor(spot/9)*58 - (1-fall)*90;
                        let near = box.touched();
                        let label = box.attr("note");
                        stage.rect(x, y+10, 84, 52, Ink::rgba(255, 255, 255, 60));
                        stage.rect(x, y-14, 76, 4, Ink::rgba(255, 255, 255, 190));
                        stage.rect(x-40, y+8, 4, 40, Ink::rgba(255, 255, 255, 190));
                        stage.handle(&box, x, y+8, 88, 56);
                        for (m, part) in box.into_iter().enumerate() {
                            match part {
                                "img" => { stage.place(part, x, y+3, 16, ink); }
                                _ => { stage.place(part, x, y+28, 13, ink); }
                            }
                        }
                        if near {
                            stage.rect(160, 283, 420, 26, ink);
                            stage.note(label, 160, 283, 14, snow);
                        }
                    }
                }
                "section" if el.id() == "desk" => {
                    stage.rect(-448, 196, 280, 116, Ink::rgb(105, 168, 220));
                    stage.rect(-448, 192, 288, 108, Ink::rgb(105, 168, 220));
                    stage.rect(-448, 198, 272, 104, Ink::rgb(52, 104, 159));
                    for (j, part) in el.into_iter().enumerate() {
                        match part {
                            "img" => {
                                let mut grow = 1;
                                if part.touched() { grow = 1.12; }
                                stage.rect(-544, 184, 68, 60, Ink::rgb(178, 230, 250));
                                stage.rect(-544, 156, 60, 4, snow);
                                stage.handle(&part, -544, 184, 72, 64);
                                stage.group(-544, 186, 0, grow) { stage.place(part, 0, 0, 16, ink); }
                            }
                            "input" => {
                                stage.rect(-412, 170, 172, 32, snow);
                                stage.write(part, -492, 159, 16, 160, ink);
                            }
                            "button" => {
                                let mut c = red;
                                if part.touched() { c = Ink::rgb(240, 98, 104); }
                                stage.rect(-412, 210, 172, 30, ink);
                                stage.rect(-412, 207, 172, 28, c);
                                stage.handle(&part, -412, 208, 172, 32);
                                for (m, word) in part.into_iter().enumerate() { stage.place(word, -412, 207, 15, snow); }
                            }
                            _ => { stage.place(part, -448, 238, 13, snow); }
                        }
                    }
                }
                "section" if el.id() == "talk" => {
                    for (j, word) in el.into_iter().enumerate() {
                        let broad = word.number("wide");
                        let tall = stage.measure(&word, 15, broad) + 18;
                        let grow = word.rise(0.18);
                        stage.group(82, -84, 0, grow) {
                            stage.rect(broad/2+12, 0-tall/2, broad+32, tall, ink);
                            stage.rect(broad/2+12, 0-tall/2, broad+24, tall+8, ink);
                            stage.rect(broad/2+12, 0-tall/2, broad+24, tall, snow);
                            stage.rect(4, 6, 20, 12, ink);
                            stage.rect(8, 2, 16, 8, snow);
                            stage.rect(-4, 14, 8, 8, ink);
                            stage.read(word, 12, 9-tall, 15, broad, ink);
                        }
                    }
                }
                "p" if el.id() == "frogs" => {
                    stage.rect(-448, 279, 288, 24, ink);
                    stage.place(el, -448, 279, 13.5, snow);
                }
                "p" => {
                    stage.rect(0, 324, 530, 22, Ink::rgb(28, 58, 112));
                    stage.place(el, 0, 324, 13, Ink::rgb(214, 234, 248));
                }
                "h1" => {
                    stage.rect(-478, -146, 204, 24, snow);
                    stage.place(el, -478, -146, 15, ink);
                }
                _ => { stage.place(el, 0, 0, 16, ink); }
            }
        }
    }
}
