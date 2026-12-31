use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let k = min(stage.w()/1200, stage.h()/680);
    let up = t/(t+1.4);
    let red = Ink::rgb(228, 68, 46);
    let cream = Ink::rgb(252, 240, 212);
    stage.group(stage.w()/2, stage.h()/2, 0, k) {
        stage.fade(-1700, -900, 1700, -900, 1700, -130, -1700, -130, Ink::rgb(34, 96, 108), Ink::rgb(130, 176, 140));
        stage.fade(-1700, -131, 1700, -131, 1700, 330, -1700, 330, Ink::rgb(130, 176, 140), Ink::rgb(248, 218, 136));
        for j in 0..40 {
            let x = j*40 - 800;
            stage.quad(x, 206+x*x*0.00017, x+41, 206+(x+40)*(x+40)*0.00017, x+41, 420, x, 420, Ink::rgb(92, 152, 88));
        }
        // Powłoka nabiera powietrza na trawie i powoli wstaje.
        stage.group(-10, 184, 1.45*(1-up)+0.03*sin(t*2), 1) {
            stage.canopy(0, -164, 34+48*up, 240, 22, 14, t*0.1, up*(0.7+0.3*sin(t*11)), red, cream);
        }
        for j in 0..2 { stage.thread(j*56-28, 190, j*40-20-10*(1-up), 146, 2, Ink::rgb(110, 84, 56)); }
        stage.limb(0, 176, 6, 34-34*up, 166-26*up, 2, Ink::rgb(255, 200, 90));
        stage.quad(-34, 188, 34, 188, 29, 224, -29, 224, Ink::rgb(158, 104, 56));
        stage.limb(-35, 188, 3.6, 35, 188, 3.6, Ink::rgb(96, 60, 38));
        for (i, el) in page.into_iter().enumerate() { stage.place(el, 0, 274, 21, cream); }
    }
}
