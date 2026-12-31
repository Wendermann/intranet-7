use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let gold = Ink::rgb(254,207,127);
    stage.flood(Ink::rgb(16,54,55));
    stage.group(stage.w()/2,stage.h()/2,0,1) {
        let t = stage.time();
        stage.ring(0,0,59,2,gold);
        for j in 0..7 {
            stage.orbit(38,j*0.8976+t) {
                stage.disc(0,0,6+3*sin(j+t*4),gold);
            }
        }
        for (i,el) in page.into_iter().enumerate() {
            stage.place(el,0,100,18,gold);
        }
    }
}
