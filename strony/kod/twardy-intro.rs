use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let shop = Ink::rgb(22, 38, 48);
    let metal = Ink::rgb(168, 176, 182);
    let dark = Ink::rgb(28, 34, 38);
    let brass = Ink::rgb(184, 142, 62);
    let paper = Ink::rgb(214, 222, 226);
    let t = stage.time();
    stage.flood(shop);
    stage.group(stage.w()/2, stage.h()/2, 0, min(stage.w()/900, stage.h()/513)) {
        stage.rect(0, 0, 520, 80, metal);
        stage.rect(0, 0, 496, 56, dark);
        stage.rect(70+6*sin(t*3), 0, 14, 48, brass);
        for (i, el) in page.into_iter().enumerate() {
            match el {
                "h1" => { stage.place(el, 0, 0-80, 24, paper); }
                _ => { stage.place(el, 0, 80, 15, brass); }
            }
        }
    }
}
