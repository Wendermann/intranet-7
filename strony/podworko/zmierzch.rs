fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let w = stage.w();
    let h = stage.h();
    let lamp = Ink::rgb(255, 206, 120);
    let iron = Ink::rgb(48, 48, 56);
    stage.fade(0, 0, w, 0, w, h, 0, h, Ink::rgb(58, 82, 112), Ink::rgb(240, 176, 126));
    for j in 0..9 {
        stage.quad(w*j/8-90, h, w*j/8-50, h*0.7-j%3*24, w*j/8+50, h*0.7-j%3*24, w*j/8+90, h, Ink::rgb(92, 62, 76));
        if t > j*0.16 { stage.rect(w*j/8, h*0.8, 17, 24, lamp); }
    }
    let y = h*0.24;
    stage.thread(0, y, w, y, 3, Ink::rgb(236, 220, 186));
    for j in 0..5 {
        let x = w*0.92 + 60 - min(t*700, w*0.92) + j*150;
        stage.group(x, y, 0.04*sin(t*3+j), 1) {
            stage.quad(-52, 0, 52, 0, 50, 88, -54, 84, Ink::rgb(250-j%3*40, 236-j%2*24, 214+j%3*14));
            stage.rect(-42, 2, 7, 24, Ink::rgb(208, 160, 98));
            stage.rect(42, 2, 7, 24, Ink::rgb(208, 160, 98));
        }
    }
    let wall = max(60, w/2-400*min(w/1200, h/680));
    stage.rect(wall/2, h/2, wall, h, Ink::rgb(176, 112, 78));
    stage.rect(w-wall/2, h/2, wall, h, Ink::rgb(126, 60, 52));
    stage.rect(wall, h/2, 9, h, iron);
    stage.rect(w-wall, h/2, 9, h, iron);
    stage.rect(w/2, h, w, h*0.28, Ink::rgb(44, 76, 78));
    for (i, el) in page.into_iter().enumerate() {
        match el {
            "h1" => { stage.place(el, w/2, h*0.47, 40, Ink::rgb(255, 244, 224)); }
            _ => { stage.place(el, w/2, h*0.93, 19, lamp); }
        }
    }
}
