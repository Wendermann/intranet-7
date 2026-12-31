use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let gold = Ink::rgb(254,201,133);
    let t = stage.time();
    stage.flood(Ink::rgb(11,14,24));
    stage.group(stage.w()/2,stage.h()/2,0,1) {
        stage.disc(0,-18,42,Ink::rgb(48,22,32));
        stage.ring(0,-18,43,1,Ink::rgb(134,81,63));
        for j in 0..7 {
            let a = 0.898*j-1.57;
            let sun = 0.5+0.5*sin(t*4-a);
            let ink = Ink::rgba(255,194,109,55+200*sun);
            stage.thread(35*cos(a),-18+35*sin(a),35*cos(a+2.693),-18+35*sin(a+2.693),1,ink);
            stage.disc(55*cos(a),-18+55*sin(a),1.5+sun*1.6,ink);
        }
        stage.disc(0,-18,3,gold);
        for (i,el) in page.into_iter().enumerate() {
            stage.place(el,0,75,14,gold);
        }
    }
}
