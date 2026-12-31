use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let house = Ink::rgb(42, 16, 22);
    let velvet = Ink::rgb(112, 28, 40);
    let gold = Ink::rgb(212, 164, 48);
    let paper = Ink::rgb(232, 196, 112);
    let t = stage.time();
    stage.flood(house);
    stage.group(stage.w()/2, stage.h()/2, 0, min(stage.w()/900, stage.h()/513)) {
        stage.rect(0, 0, 560, 340, velvet);
        stage.rect(0, 0-150, 580, 24, gold);
        stage.thread(0, 0-138, 0, 0-20+8*sin(t*2), 3, gold);
        stage.disc(0, 8+8*sin(t*2), 26, paper);
        stage.rect(0, 62+8*sin(t*2), 54, 70, paper);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "h1" => { stage.place(el, 0, 128, 24, gold); }
                _ => { stage.place(el, 0, 156, 15, paper); }
            }
        }
    }
}
