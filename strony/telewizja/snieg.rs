use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let k = min(stage.w()/1200, stage.h()/680);
    stage.flood(Ink::rgb(240, 186, 176));
    stage.group(stage.w()/2, stage.h()/2, 0, k) {
        stage.rect(0, 462, 4000, 400, Ink::rgb(150, 78, 50));
        for j in 0..2 {
            let s = j*2-1;
            stage.thread(s*150, 150, s*316, -312, 5, Ink::rgb(190, 194, 204));
            stage.disc(s*316, -312, 7, Ink::rgb(196, 70, 96));
        }
        stage.quad(-226, 198, 226, 198, 262, 262, -262, 262, Ink::rgb(58, 28, 44));
        stage.rect(0, 168, 404, 60, Ink::rgb(58, 28, 44));
        stage.group(0, -85, sin(t*9)*0.03/(1+t), 1) {
            stage.disc(0, 0, 226, Ink::rgb(38, 44, 66));
            for j in 0..150 {
                let y = (j*37 + t*(30+j%7*9)) % 400 - 200;
                let x = sin(j*2.4+t*0.5) * sqrt(max(0, 46000-y*y));
                stage.disc(x, y, 1.5+j%4*0.8, Ink::rgba(255, 255, 255, 220));
            }
            stage.ring(0, 0, 230, 7, Ink::rgb(226, 240, 246));
        }
        for (i, el) in page.into_iter().enumerate() {
            stage.place(el, 0, 231, 17, Ink::rgb(246, 248, 246));
        }
    }
}
