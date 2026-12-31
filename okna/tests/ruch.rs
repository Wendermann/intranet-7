use eframe::egui::*;
use okna::{
    scene::{Frame2, Grab, Scene, View},
    style::{Program, compile},
};
use serde_json::{Value, json};
use std::collections::HashMap;

const SIZE: Vec2 = vec2(1200., 680.);
const LAP: f32 = 1130.;
const DROP: f32 = 180.;

/// Dziesięć pełnych odcinków sznura po trzy kartki, tak jak układa je `podworko.rb`.
fn yard(climb: f32, along: f32) -> Value {
    let low = climb - along / LAP;
    let cards: Vec<_> = (0..30)
        .map(|i| {
            let at = (i / 3 - 9) as f32 * LAP + (i % 3 - 1) as f32 * 252.;
            json!({"u":100+i,"tag":"p","a":{"seq":i,"at":at,"wide":200,"pen":16,"who":i%7},
                "c":[{"u":200+i,"tag":"#text","text":"Drabina znowu na cudzej wycieraczce"}]})
        })
        .collect();
    json!({"u":1,"tag":"body","c":[{"u":2,"tag":"section","id":"yard","on":["pull"],
        "a":{"climb":climb,"along":along,"older":low+7.,"newer":-low},
        "c":[{"u":3,"tag":"section","id":"line","c":cards},{"u":4,"tag":"section","id":"windows"},
            {"u":5,"tag":"section","id":"sill"}]}]})
}
type Cards = HashMap<u64, Vec2>;
/// Położenie widocznych kartek: lewy górny róg napisu w punktach sceny.
fn draw(program: &Program, view: &View, root: &Value) -> Cards {
    let ctx = Context::default();
    let mut out = Cards::new();
    let mut output = ctx.run_ui(RawInput::default(), |ui| {
        let area = Rect::from_min_size(Pos2::ZERO, SIZE);
        let mut scene = Scene::new(ui.painter().clone(), area, view, None);
        assert!(program.draw(root, &mut scene).unwrap().is_empty());
        for hit in &scene.hits {
            let p = hit.frame.origin - vec2(500., 0.);
            if hit.node >= 200 && p.x.abs() < 500. && (-40.0..600.).contains(&p.y) {
                out.insert(hit.node, p.to_vec2());
            }
        }
    });
    output.textures_delta.clear();
    out
}
/// Żadna widoczna kartka nie skacze i nie wchodzi na sąsiednią. Zwraca najdłuższy krok.
fn smooth(before: &Cards, after: &Cards, limit: f32) -> f32 {
    let mut longest = 0f32;
    for (node, p) in after {
        for (other, q) in after {
            assert!(node == other || (p.y - q.y).abs() > 90. || (p.x - q.x).abs() > 199., "{p} {q}");
        }
        if let Some(q) = before.get(node) {
            longest = longest.max((*p - *q).length());
            assert!((*p - *q).length() < limit, "kartka {node}: {q} -> {p}");
        }
    }
    longest
}
#[test]
fn podworko_moves_along_one_rope() {
    let program = compile(include_str!("../../strony/podworko/podworko.rs")).unwrap();
    for (hand, climb, along) in [
        (vec2(9., 0.), 0., LAP),
        (vec2(-9., 0.), -5., -LAP),
        (vec2(0., 7.), -3., 0.),
        (vec2(0., -7.), -2., 0.),
        (vec2(8., 5.), -4., 0.),
    ] {
        let from = if hand.x + hand.y > 0. { 0. } else { -5. };
        let mut root = yard(from, 0.);
        let mut view = View::default();
        let mut last = draw(&program, &view, &root);
        assert!(last.len() >= 9);
        view.grab = Some(Grab { node: 2, frame: Frame2::at(Pos2::ZERO), start: Pos2::ZERO });
        for step in 1..=100 {
            view.pulls.entry(2).or_default().hand = hand * step as f32;
            view.advance(1. / 60.);
            let now = draw(&program, &view, &root);
            // Kartka idzie dokładnie za ręką; reszta kroku to kołysanie i zwis sznura.
            for (node, p) in &now {
                if let Some(q) = last.get(node) {
                    assert!((*p - *q - hand).length() < 3.5, "{hand}: {q} -> {p}");
                }
            }
            smooth(&last, &now, hand.length() + 3.5);
            last = now;
        }
        // Puszczone w pełnym ruchu: strona odpowiada po pięciu klatkach, sznur dojeżdża do odcinka.
        view.grab = None;
        view.commit(2, hand * 60.);
        for step in 0..120 {
            if step == 5 {
                root = yard(climb, along);
                view.answer();
            }
            view.advance(1. / 60.);
            let now = draw(&program, &view, &root);
            smooth(&last, &now, 60.);
            last = now;
        }
        view.advance(1. / 60.);
        assert!(smooth(&last, &draw(&program, &view, &root), 0.5) < 0.5);
        assert_eq!(last.values().filter(|p| p.y > 400. && p.y < 520.).count(), 3);
    }
}
#[test]
fn podworko_ends_are_elastic() {
    let program = compile(include_str!("../../strony/podworko/podworko.rs")).unwrap();
    let root = yard(0., 0.);
    let mut view = View::default();
    let rest = draw(&program, &view, &root);
    view.pulls.entry(2).or_default().hand = vec2(0., -3. * DROP);
    let pulled = draw(&program, &view, &root);
    let moved = rest.iter().filter_map(|(n, p)| Some(p.y - pulled.get(n)?.y)).fold(0f32, f32::max);
    assert!((30.0..90.).contains(&moved), "sznur na końcu historii uciekł o {moved}");
}
/// Podpisy na nodze: ten sam program co strona `gips`. Zwraca (numer, obrót gipsu odczytany z ekranu).
fn cast(program: &Program, view: &View, turn: f32) -> Vec<(u64, f32)> {
    let sign = |i: u64| {
        json!({"u":100+i,"tag":"p","a":{"x":(i%2) as f32*220.-110.,"s":i as f32*-60.,"wide":180,"high":50,"long":90,"mark":26,
            "tilt":0,"side":40,"total":70,"ink":i%4},"c":[{"u":200+i,"tag":"span","c":[{"u":300+i,"tag":"#text","text":"Trzymaj się"}]},
            {"u":400+i,"tag":"b","c":[{"u":500+i,"tag":"#text","text":"Dozór"}]}]})
    };
    let root = json!({"u":1,"tag":"body","c":[{"u":2,"tag":"section","id":"cast","on":["pull"],
        "a":{"turn":turn,"older":2000,"newer":2000},"c":(0..30).map(sign).collect::<Vec<_>>()}]});
    let ctx = Context::default();
    let mut out = vec![];
    let mut output = ctx.run_ui(RawInput::default(), |ui| {
        let area = Rect::from_min_size(Pos2::ZERO, SIZE);
        let mut scene = Scene::new(ui.painter().clone(), area, view, None);
        assert!(program.draw(&root, &mut scene).unwrap().is_empty());
        for hit in scene.hits.iter().filter(|h| (200..300).contains(&h.node)) {
            let i = hit.node - 200;
            let round = 114. + 0.03 * ((i % 2) as f32 * 220. - 105.);
            let sine = (hit.frame.origin.y - 276.) / round;
            // Na samej krawędzi walca z położenia nie da się odczytać kąta.
            if sine.abs() < 0.95 {
                out.push((i, i as f32 * -60. - (sine.asin() + 10. / round) * 116.));
            }
        }
    });
    output.textures_delta.clear();
    out
}
#[test]
fn gips_turns_as_one_piece() {
    let program = compile(include_str!("../../strony/gips/gips.rs")).unwrap();
    let mut view = View::default();
    let mut turn = -300.;
    let mut last = turn;
    let _ = cast(&program, &view, turn);
    view.grab = Some(Grab { node: 2, frame: Frame2::at(Pos2::ZERO), start: Pos2::ZERO });
    for frame in 0..200 {
        // Ręka ciągnie w dół 8 punktów na klatkę, puszcza w ruchu, a strona odpowiada po 12 klatkach.
        if frame < 60 {
            view.pulls.entry(2).or_default().hand += vec2(0., 8.);
        } else if frame == 60 {
            view.grab = None;
            view.commit(2, vec2(0., 480.));
        } else if frame == 72 {
            turn -= 480. + 480. / 9.;
            view.answer();
        }
        view.advance(1. / 60.);
        let seen = cast(&program, &view, turn);
        assert!((2..=7).contains(&seen.len()), "widać {} podpisów", seen.len());
        let now = seen[0].1;
        for (i, at) in &seen {
            assert!((at - now).abs() < 0.2, "podpis {i} zjechał z gipsu: {at} i {now}");
        }
        let step = last - now;
        assert!((-0.1..8.3).contains(&step), "klatka {frame}: krok {step}");
        assert!(frame >= 60 || (step - 8.).abs() < 0.2, "klatka {frame}: ręka uciekła, krok {step}");
        last = now;
    }
    assert!((last - turn).abs() < 0.2);
}
