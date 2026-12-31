use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let k = min(stage.w()/1200, stage.h()/680);
    let ink = Ink::rgb(28, 34, 30);
    stage.flood(Ink::rgb(24, 62, 55));
    stage.group(stage.w()/2, stage.h()/2, 0, k) {
        for j in 0..11 {
            let x = j*124 - 620;
            stage.group(x, -300, 0.03*sin(t*2.2+j), 1) {
                let mut cloth = Ink::rgb(202, 148, 88);
                if j%2 == 1 { cloth = Ink::rgb(206, 72, 52); }
                if j%3 == 2 { cloth = Ink::rgb(96, 128, 132); }
                stage.thread(0, -34, 0, 10, 4, Ink::rgb(210, 214, 206));
                stage.quad(-34, 4, 34, 4, 74, 420, -74, 420, cloth);
                stage.quad(-34, 4, 0, 90, 34, 4, 0, 20, Ink::rgb(244, 234, 212));
                stage.thread(0, 90, 0, 414, 2, ink);
                for i in 0..4 { stage.disc(12, 130+i*66, 7, ink); }
            }
        }
        stage.limb(-640, -318, 8, 640, -318, 8, Ink::rgb(150, 104, 62));
        stage.rect(0, 232, 620, 66, Ink::rgb(246, 238, 220));
        for (i, el) in page.into_iter().enumerate() { stage.place(el, 0, 232, 20, ink); }
    }
}
