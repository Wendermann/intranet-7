fn render(page: Page, stage: &mut Stage) {
    let z = min(stage.w()/1200, stage.h()/680);
    let hw = stage.w()/2/z + 2;
    let t = stage.time();
    let bone = Ink::rgba(222, 240, 240, 205);
    let haze = Ink::rgba(190, 222, 224, 60);
    let film = Ink::rgb(58, 92, 104);
    stage.flood(Ink::rgb(142, 193, 187));
    stage.group(stage.w()/2, stage.h()-340*z, 0, z) {
        stage.rect(0, 24-stage.h()/2/z, hw*2, stage.h()/z, Ink::rgb(224, 236, 231));
        stage.rect(0, 22, hw*2, 8, Ink::rgb(92, 110, 120));
        stage.rect(0, -64, 1010, 440, Ink::rgb(250, 254, 252));
        stage.rect(0, -64, 970, 400, film);
        stage.limb(-346, -64, 92, -390, -150, 60, haze);
        stage.limb(-346, -64, 92, 310, -64, 112, haze);
        stage.limb(310, -64, 112, 400, 0, 112, haze);
        stage.limb(-344, -40, 40, -352, -60, 32, bone);
        for k in 0..5 {
            stage.limb(k*8-372, -100, 9, k*22-436, -180, 7, bone);
            for m in 0..4 { stage.rect(k*22+m*4-442, -206, 2, 18, bone); }
        }
        for k in 0..4 {
            let x = k*150 - 290;
            stage.limb(x, -84+(k%2)*9, 22-k%2*4, x+136, -84-(k%2)*7, 20, bone);
            stage.limb(x, -20+(k%2)*6, 9, x+138, -20-(k%2)*5, 9, bone);
        }
        stage.disc(322, -60, 52, bone);
        stage.limb(350, -40, 40, 440, 30, 44, bone);
        let x = (t*300) % 970 - 485;
        stage.rect(x, -64, 5, 400, haze);
        for (i, el) in page.into_iter().enumerate() {
            stage.place(el, 0, 196+i*44, 30-i*10, Ink::rgb(30, 52, 60));
        }
    }
}
