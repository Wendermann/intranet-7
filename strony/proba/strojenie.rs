use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let night = Ink::rgb(13, 25, 48);
    let deep = Ink::rgb(20, 40, 68);
    let wire = Ink::rgb(58, 91, 115);
    let mint = Ink::rgb(98, 225, 204);
    let paper = Ink::rgb(255, 241, 211);
    let gold = Ink::rgb(255, 183, 97);
    let t = stage.time();
    stage.flood(night);
    stage.dots(28, 1, deep);
    stage.group(stage.w()/2, stage.h()/2, 0, min(stage.w()/690,stage.h()/610)) {
        for j in 0..161 {
            let x = (j-80)*10;
            let h = 4 + 18*(1+sin(x/27 - t*3));
            stage.thread(x,-h,x,h,2,wire);
        }
        stage.disc(0,0,212,night);
        stage.ring(0,0,209,1,wire);
        stage.ring(0,0,185,2,gold);
        stage.disc(0,0,177,deep);
        for j in 0..56 {
            stage.group(0,0,j*6.283185/56,1) {
                stage.thread(0,191,0,198,2,wire);
            }
        }
        stage.orbit(197,t*2) {
            stage.star(0,0,10,4,0.4,gold);
        }
        for j in 0..13 {
            let x = (j-6)*11;
            let h = 5 + (1+cos(x/21))*(9+8*sin(t*5+x/12));
            stage.thread(x,-h,x,h,4,mint);
        }
        for (i,el) in page.into_iter().enumerate() {
            match el {
                "h1" => { stage.place(el,0,-88,32,paper); }
                _ => { stage.place(el,0,84,17,mint); }
            }
        }
    }
}
