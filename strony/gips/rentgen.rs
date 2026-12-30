fn render(page: Page, stage: &mut Stage) {
    let film = Ink::rgb(10, 24, 52);
    let bone = Ink::rgb(186, 214, 232);
    let glow = Ink::rgb(92, 148, 188);
    let t = stage.time();
    stage.flood(film);
    stage.rect(stage.w()/2, stage.h()/2, stage.w()-48, stage.h()-48, Ink::rgb(16, 36, 72));
    stage.group(stage.w()/2, stage.h()/2+10, 0, min(stage.w()/900, stage.h()/620)) {
        stage.thread(-210, -40, 40, 10, 18, glow);
        stage.thread(40, 10, 200, -20, 16, glow);
        stage.thread(-180, 30, -20, 70, 7, bone);
        stage.thread(-20, 70, 150, 40, 7, bone);
        for j in 0..7 {
            let x = j*28-90;
            stage.thread(x, -8, x+10, 18, 3, bone);
        }
        stage.disc(-40, 18, 9+2*sin(t*4), Ink::rgb(220, 236, 246));
        stage.disc(70, 28, 7, Ink::rgb(220, 236, 246));
        stage.disc(150, 8, 6, Ink::rgb(220, 236, 246));
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "h1" => { stage.place(el, 0, -210, 36, bone); }
                _ => { stage.place(el, 0, 210, 18, glow); }
            }
        }
    }
}
