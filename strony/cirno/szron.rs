use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let t = stage.time();
    let k = min(stage.w()/1200, stage.h()/680);
    let grow = t/(t+0.5);
    let ice = Ink::rgb(98, 193, 241);
    stage.flood(Ink::rgb(211, 233, 248));
    stage.group(stage.w()/2, stage.h()/2, 0, k) {
        for j in 0..60 {
            let x = (j*197) % 1360 - 680;
            let y = (j*89 + floor(t*14)*4) % 720 - 360;
            stage.rect(x-x%4, y-y%4, 4+j%2*4, 4+j%2*4, Ink::rgb(255, 255, 255));
        }
        // Dziewiątka w kółku układa się z kostek lodu.
        for j in 0..44 {
            if j < grow*50 {
                let a = j*0.1428 - 1.57;
                stage.rect(floor(cos(a)*38)*4, floor(sin(a)*38)*4-30, 20, 20, ice);
            }
        }
        for j in 0..30 {
            if j < grow*34 {
                let a = j*0.27 + 0.4;
                let mut x = cos(a)*11;
                let mut y = sin(a)*11 - 9;
                if j > 22 { x = 11 - (j-23)*0.9; y = (j-23)*3.6 - 6; }
                stage.rect(floor(x)*4, floor(y)*4-30, 20, 20, Ink::rgb(47, 111, 208));
            }
        }
        for (i, el) in page.into_iter().enumerate() { stage.place(el, 0, 190, 21, Ink::rgb(29, 43, 99)); }
    }
}
