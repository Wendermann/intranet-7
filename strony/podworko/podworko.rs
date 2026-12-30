use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let sky = Ink::rgb(62, 86, 122);
    let dusk = Ink::rgb(196, 112, 72);
    let brick = Ink::rgb(142, 62, 48);
    let mortar = Ink::rgb(112, 52, 42);
    let yard = Ink::rgb(86, 74, 64);
    let rope = Ink::rgb(214, 200, 168);
    let sheet = Ink::rgb(240, 236, 226);
    let towel = Ink::rgb(214, 196, 150);
    let floral = Ink::rgb(232, 214, 206);
    let shirt = Ink::rgb(226, 230, 232);
    let ink = Ink::rgb(42, 36, 32);
    let glow = Ink::rgb(236, 188, 96);
    let t = stage.time();
    let scale = min(stage.w()/1200, stage.h()/680);
    stage.flood(sky);
    stage.disc(stage.w()-120, 70, 36, dusk);
    stage.rect(stage.w()/2, stage.h()*0.90, stage.w()+4, stage.h()*0.22, yard);
    stage.group(stage.w()/2, stage.h()/2+2, 0, scale) {
        stage.rect(-530, 0, 150, 640, brick);
        stage.rect(530, 0, 150, 640, brick);
        for j in 0..14 {
            stage.thread(-605, -300+j*44, -455, -300+j*44, 2, mortar);
            stage.thread(455, -300+j*44, 605, -300+j*44, 2, mortar);
        }
        for k in 0..3 {
            let y = -168 + k*118;
            for s in 0..12 {
                let x0 = -390 + s*65;
                let sag0 = 8*sin(s*3.14/12);
                let sag1 = 8*sin((s+1)*3.14/12);
                stage.thread(x0, y+sag0, x0+65, y+sag1, 3, rope);
            }
        }
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "yard" => {
                    let _turn = el.glide("turn");
                    stage.handle(&el, 0, -20, 4000, 3000);
                    for (j, msg) in el.into_iter().enumerate() {
                        let slot = msg.glide("at");
                        if slot > -0.4 && slot < 8.6 {
                            let line = floor(slot/3);
                            let along = slot - line*3;
                            let mut col = along;
                            if line%2 == 1 { col = 2-along; }
                            let x = -285 + col*285;
                            let y = 68 - line*118 + 7*sin((col+1)*1.05);
                            let sway = sin(t*1.6+j)*0.03;
                            let h = stage.measure(&msg, 13, 208);
                            stage.group(x, y+14, sway, 1) {
                                let mut cloth = shirt;
                                if msg.number("who") == 0 { cloth = floral; }
                                if msg.number("who") == 1 { cloth = towel; }
                                if msg.number("who") == 3 { cloth = floral; }
                                if msg.attr("kind") == "user" {
                                    stage.rect(-124, 8, 22, 30, cloth);
                                    stage.rect(124, 8, 22, 30, cloth);
                                }
                                stage.rect(0, h/2-2, 232, h+16, cloth);
                                stage.disc(-106, -6, 5, Ink::rgb(92, 72, 48));
                                stage.disc(106, -6, 5, Ink::rgb(92, 72, 48));
                                stage.read(msg, -104, 2, 13, 208, ink);
                            }
                        } else {
                            stage.place(msg, 0, -9000, 12, ink);
                        }
                    }
                }
                "section" if el.id() == "left" || el.id() == "right" => {
                    let mut side = -1;
                    if el.id() == "right" { side = 1; }
                    for (j, bot) in el.into_iter().enumerate() {
                        let y = -168 + j*200;
                        let open = bot.glide("open");
                        let lit = 0.35 + open*0.65;
                        stage.rect(side*530, y, 74, 92, Ink::rgb(36, 32, 40));
                        stage.rect(side*530, y, 60, 78, Ink::rgba(236, 188, 96, 80+lit*140));
                        stage.rect(side*530-20*(1-open), y, 16, 82, brick);
                        stage.rect(side*530+20*(1-open), y, 16, 82, brick);
                        if open > 0.4 {
                            stage.disc(side*512, y+6, 11, Ink::rgb(214, 176, 140));
                            stage.rect(side*504, y+26, 26, 32, Ink::rgb(92, 70, 58));
                        }
                        stage.place(bot, side*530, y+56, 13, glow);
                    }
                }
                "section" => {
                    stage.rect(-20, 312, 500, 58, Ink::rgb(64, 56, 50));
                    stage.rect(400, 312, 168, 58, Ink::rgb(48, 44, 42));
                    for (j, item) in el.into_iter().enumerate() {
                        match item {
                            "input" => {
                                stage.rect(-50, 312, 270, 38, sheet);
                                stage.write(item, -176, 298, 15, 246, ink);
                            }
                            "p" if item.id() == "hang" => {
                                stage.rect(150, 312, 86, 36, dusk);
                                stage.handle(&item, 150, 312, 86, 36);
                                stage.place(item, 150, 312, 16, sheet);
                            }
                            "p" => { stage.read(item, 328, 294, 13, 150, glow); }
                            _ => { stage.place(item, -20, 260, 13, rope); }
                        }
                    }
                }
                _ => { stage.place(el, 0, -9000, 12, ink); }
            }
        }
    }
}
