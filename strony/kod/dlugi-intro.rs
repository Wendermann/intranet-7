use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let room = Ink::rgb(48, 28, 24);
    let oak = Ink::rgb(92, 58, 36);
    let leather = Ink::rgb(122, 42, 48);
    let linen = Ink::rgb(214, 196, 164);
    let copper = Ink::rgb(184, 112, 64);
    let t = stage.time();
    stage.flood(room);
    stage.group(stage.w()/2, stage.h()/2, 0, min(stage.w()/900, stage.h()/513)) {
        stage.rect(0, 10, 220, 300, oak);
        stage.rect(0, 10, 192, 272, leather);
        stage.thread(0-70, 0-110, 0-70, 130, 5, linen);
        stage.thread(70, 0-110, 70, 130, 5, linen);
        stage.rect(0-50, 0-20+6*sin(t*2), 54, 110, linen);
        stage.rect(58, 0-8-6*sin(t*2), 54, 110, linen);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "h1" => { stage.place(el, 0, 148, 22, linen); }
                _ => { stage.place(el, 0, 176, 14, copper); }
            }
        }
    }
}
