fn render(page: Page, stage: &mut Stage) {
    let sky = Ink::rgb(58, 78, 112);
    let brick = Ink::rgb(132, 58, 46);
    let dusk = Ink::rgb(214, 132, 78);
    let t = stage.time();
    stage.flood(sky);
    stage.rect(70, stage.h()/2, 120, stage.h(), brick);
    stage.rect(stage.w()-70, stage.h()/2, 120, stage.h(), brick);
    stage.disc(stage.w()-160, 90, 28+3*sin(t*2), dusk);
    stage.thread(140, 180, stage.w()-140, 200, 3, Ink::rgb(210, 200, 180));
    let sheet = 180 + (t*40)%(stage.w()-360);
    stage.rect(sheet, 230, 70, 90, Ink::rgb(236, 232, 220));
    for (i, el) in page.into_iter().enumerate() {
        match el {
            "h1" => { stage.place(el, stage.w()/2, stage.h()/2-40, 34, Ink::rgb(244, 232, 210)); }
            _ => { stage.place(el, stage.w()/2, stage.h()/2+16, 17, dusk); }
        }
    }
}
