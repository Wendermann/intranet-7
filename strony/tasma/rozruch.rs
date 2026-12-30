fn render(page: Page, stage: &mut Stage) {
    let black = Ink::rgb(35, 36, 39);
    let steel = Ink::rgb(132, 137, 141);
    let yellow = Ink::rgb(248, 197, 38);
    let t = stage.time();
    let w = stage.w();
    stage.flood(Ink::rgb(206, 204, 199));
    stage.group(0, stage.h()/2, 0, 1) {
        stage.thread(0, 60, w, 60, 190, steel);
        stage.thread(0, 60, w, 60, 170, black);
        for j in 0..40 {
            let x = (j*70 + t*160) % 2800 - 90;
            stage.thread(x, -24, x+22, 144, 3, steel);
        }
        let bag = (t*160) % (w+500) - 250;
        stage.thread(bag-75, 50, bag+75, 50, 100, Ink::rgb(196, 62, 48));
        stage.thread(bag-50, 50, bag+50, 50, 44, Ink::rgb(250, 247, 238));
        stage.ring(bag, -6, 15, 6, black);
        stage.note("?", bag, 50, 30, black);
        stage.disc(60, -150, 13+5*sin(t*9), yellow);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "h1" => { stage.place(el, w/2, -150, 44, black); }
                _ => { stage.place(el, w/2, -88, 18, black); }
            }
        }
    }
}
