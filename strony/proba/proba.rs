use stage::*;
fn render(page: Page, stage: &mut Stage) {
    let night = Ink::rgb(12, 20, 44);
    stage.flood(&night);
    for (i, el) in page.into_iter().enumerate() {
        stage.ring(90.0 + 34.0 * i as f32).set(el);
    }
}
