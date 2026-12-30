use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let wall = Ink::rgb(214, 224, 186);
    let gloss = Ink::rgb(78, 102, 58);
    let shine = Ink::rgb(112, 138, 82);
    let plaster = Ink::rgb(236, 230, 216);
    let shade = Ink::rgb(196, 188, 170);
    let wrap = Ink::rgb(214, 206, 188);
    let ink0 = Ink::rgb(32, 48, 92);
    let ink1 = Ink::rgb(132, 36, 48);
    let ink2 = Ink::rgb(28, 84, 62);
    let ink3 = Ink::rgb(36, 34, 32);
    let paper = Ink::rgb(244, 238, 220);
    let clip = Ink::rgb(92, 78, 52);
    let steel = Ink::rgb(120, 124, 118);
    let t = stage.time();
    let scale = min(stage.w()/1200, stage.h()/680);
    stage.flood(wall);
    stage.rect(stage.w()/2, stage.h()*0.78, stage.w()+8, stage.h()*0.46, gloss);
    stage.rect(stage.w()/2, stage.h()*0.56, stage.w()+8, 10, shine);
    stage.group(stage.w()/2, stage.h()/2+4, 0, scale) {
        stage.rect(-455, -248, 168, 118, Ink::rgb(168, 196, 214));
        stage.rect(-455, -248, 150, 100, Ink::rgb(92, 132, 158));
        for j in 0..5 {
            stage.thread(-518, -286+j*18, -392, -286+j*18, 3, Ink::rgb(70, 96, 118));
        }
        stage.thread(-170, -292, 230, -292, 10, steel);
        stage.thread(-170, -292, -170, -214, 8, steel);
        stage.thread(230, -292, 230, -214, 8, steel);
        let swing = sin(t*1.4)*0.18;
        stage.group(228, -214, swing, 1) {
            stage.thread(0, 0, 0, 78, 3, steel);
            stage.disc(0, 94, 16, Ink::rgb(88, 84, 76));
            stage.rect(0, 94, 20, 26, Ink::rgb(70, 66, 60));
        }
        stage.thread(-120, -214, -120, -92, 3, steel);
        stage.thread(120, -214, 120, -92, 3, steel);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "section" if el.id() == "cast" => {
                    let turn = el.glide("turn") + el.pull_y()/90;
                    stage.handle(&el, 0, -20, 4000, 3000);
                    stage.thread(-250, 10, 200, 10, 248, shade);
                    stage.disc(-250, 10, 124, shade);
                    stage.disc(200, 10, 124, shade);
                    stage.thread(-250, 0, 200, 0, 236, plaster);
                    stage.disc(-250, 0, 118, plaster);
                    stage.disc(200, 0, 118, plaster);
                    stage.disc(262, 22, 34, plaster);
                    stage.disc(286, 10, 12, plaster);
                    stage.disc(298, 26, 11, plaster);
                    stage.disc(286, 40, 12, plaster);
                    for k in 0..8 {
                        stage.thread(-220+k*50, -92, -210+k*50, 48, 2, wrap);
                    }
                    for (j, row) in el.into_iter().enumerate() {
                        let slot = row.glide("at") - turn;
                        let y = 24 + slot*42;
                        if slot < -0.15 && slot > -5.2 && y > -128 && y < 52 {
                            let mut ink = ink0;
                            if row.number("ink") == 1 { ink = ink1; }
                            if row.number("ink") == 2 { ink = ink2; }
                            if row.number("ink") == 3 { ink = ink3; }
                            let fade = 1 - abs(slot)*0.08;
                            stage.group(0, y, sin(j*1.7)*0.025, 0.9+fade*0.1) {
                                stage.read(row, -214, -16, 13, 420, ink);
                            }
                        } else {
                            stage.place(row, 0, -9000, 13, ink0);
                        }
                    }
                    stage.rect(0, 78, 448, 44, Ink::rgb(244, 238, 226));
                }
                "section" if el.id() == "desk" => {
                    stage.rect(-40, 292, 700, 70, Ink::rgb(92, 74, 48));
                    stage.rect(-40, 288, 680, 58, Ink::rgb(168, 140, 92));
                    for (j, item) in el.into_iter().enumerate() {
                        match item {
                            "input" if item.id() == "note" => {
                                stage.write(item, -206, 64, 15, 268, ink0);
                            }
                            "input" => {
                                stage.write(item, 86, 64, 15, 118, ink1);
                            }
                            "p" if item.id() == "blow" => {
                                let puff = 1 + 0.04*sin(t*6);
                                stage.group(250, 288, 0, puff) {
                                    stage.rect(0, 0, 168, 38, Ink::rgb(214, 196, 120));
                                    stage.handle(&item, 0, 0, 168, 38);
                                    stage.place(item, 0, 0, 15, ink3);
                                }
                            }
                            "p" if item.id() == "hint" => {
                                stage.place(item, 40, 236, 14, Ink::rgb(32, 40, 24));
                            }
                            "p" => {
                                let mut tone = ink0;
                                if item.id() == "ink1" { tone = ink1; }
                                if item.id() == "ink2" { tone = ink2; }
                                if item.id() == "ink3" { tone = ink3; }
                                let x = -300 + (j-3)*42;
                                let mut lift = 0;
                                if item.attr("chosen") == "true" { lift = -10; }
                                stage.group(x, 288+lift, 0.35, 1) {
                                    stage.rect(0, 0, 13, 50, tone);
                                    stage.polygon(0, -30, 7, 3, tone);
                                    stage.handle(&item, 0, 0, 26, 64);
                                    stage.place(item, 0, 9000, 10, tone);
                                }
                            }
                            _ => { stage.place(item, 0, 9000, 12, ink3); }
                        }
                    }
                }
                "section" => {
                    stage.thread(-508, 42, -508, 128, 3, clip);
                    stage.rect(-508, 172, 188, 208, paper);
                    stage.rect(-508, 78, 64, 16, clip);
                    stage.disc(-508, 72, 7, steel);
                    let mut pen = 114;
                    for (j, line) in el.into_iter().enumerate() {
                        match line {
                            "h2" => { stage.place(line, -508, 96, 15, ink3); }
                            "small" => { stage.read(line, -590, max(pen+6, 228), 12, 168, ink1); }
                            _ => { pen = pen + stage.read(line, -590, pen, 13, 168, ink3) + 7; }
                        }
                    }
                }
                _ => { stage.place(el, 0, 9000, 12, ink3); }
            }
        }
    }
}
