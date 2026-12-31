use eframe::egui::*;
use okna::{
    scene::{Frame2, Hit, View, decode},
    style::{Stage, Val, compile},
};
use serde_json::json;

fn program(code: &str) -> String {
    format!("use stage::*;\nfn render(page: Page, stage: &mut Stage) {{\n{code}\n}}")
}
fn each(code: &str) -> String {
    program(&format!("for (i, mut el) in page.into_iter().enumerate() {{\n{code}\n}}"))
}
#[test]
fn diagnostics() {
    for (code, body) in [
        ("E0382", "stage.place(el,0,0,14,ink); stage.place(el,0,0,14,ink);"),
        ("E0384", "let x = 3; x = 4;"),
        ("E0499", "let a = &mut el; let b = &mut el;"),
        ("E0502", "let a = &el; let b = &mut el;"),
        ("E0596", "let x = el; let y = &mut x;"),
        ("E0425", "let x = missing;"),
        ("E0599", "stage.fly();"),
        ("E0308", "stage.place(2,0,0,20,ink);"),
        ("E0001", "let x = 4"),
        ("E0765", "let x = \""),
    ] {
        let source = each(&format!("let ink=Ink::rgb(1,2,3);\n{body}"));
        let err = compile(&source).err().expect(body);
        assert!(
            err.contains(code) && err.contains("styl.rs:") && err.contains('^') && err.contains("pomoc:"),
            "{err}"
        );
    }
}
#[derive(Default)]
struct Recorder(Vec<(String, f32)>);
impl Stage for Recorder {
    fn call(&mut self, n: &str, args: &[Val]) -> f32 {
        self.0.push((n.into(), args.get(1).map_or(0., Val::num)));
        0.
    }
    fn touched(&self, u: u64) -> bool {
        u == 2
    }
    fn age(&self, _: u64) -> f32 {
        3.
    }
}
#[test]
fn interpreter() {
    let source = each(
        r#"
        // zagnieżdżone pożyczki i precedencja
        let ink=Ink::rgb(1,2,3);
        match el {
            "p" if el.touched() && el.id()=="ż" => {
                stage.group(1,2,0,1) {
                    let copy = &el;
                    stage.place(copy, 1+2*3,0,12,ink);
                }
                let x=el.age()+el.number("a");
                stage.tint(&mut el,ink);
                stage.place(el,x,0,12,ink);
            },
            _ => {}
        }
    "#,
    );
    let mut s = Recorder::default();
    let warnings = compile(&source)
        .unwrap()
        .draw(&json!({"u":1,"c":[{"u":2,"tag":"p","id":"ż","a":{"a":9}},{"u":3,"tag":"a"}]}), &mut s)
        .unwrap();
    assert_eq!(warnings.len(), 1);
    assert_eq!(s.0[1], ("place".into(), 7.));
    assert_eq!(s.0[4], ("place".into(), 12.));
}
#[test]
fn paths_and_limit() {
    for body in ["if true { let x=el; } let y=el;", "for k in 0..2 {let x=el;}", "let a=&el; let b=el;"] {
        assert!(compile(&each(body)).is_err());
    }
    let code = compile(&program("for i in 0..1000000 {}")).unwrap();
    assert!(code.draw(&json!({}), &mut Recorder::default()).unwrap_err().contains("E0080"));
}
#[test]
fn rotated_pixel_hit() {
    let f = Frame2::at(pos2(45., 90.)).child(vec2(7., 4.), 0.65, 1.5).child(vec2(2., 7.), 1., 3.);
    let hit = Hit {
        frame: f,
        node: 4,
        rect: Rect::from_center_size(Pos2::ZERO, vec2(40., 20.)),
        pixels: vec2(8., 4.),
        crop: Rect::EVERYTHING,
    };
    let p = f.point(vec2(5., -5.));
    assert!(hit.contains(p));
    assert!(!hit.contains(f.point(vec2(0., 11.))));
    assert!((hit.local(p) - vec2(5., 1.)).length() < 0.001);
}
#[test]
fn s7_odd() {
    let img = decode(&json!({"w":3,"h":1,"px":"Aw"})).unwrap();
    assert_eq!(img.pixels().len(), 3);
    assert_eq!(img.pixels()[0], img.pixels()[1]);
    assert_ne!(img.pixels()[1], img.pixels()[2]);
    assert!(decode(&json!({"w":1,"h":1,"px":"x"})).is_none());
}

#[test]
fn strony_etapu_sie_kompiluja() {
    use std::{fs, path::Path};
    let sites = Path::new(env!("CARGO_MANIFEST_DIR")).join("../strony");
    let mut checked = 0;
    for entry in fs::read_dir(sites).unwrap() {
        let dir = entry.unwrap().path();
        let manifest = dir.join("site.yaml");
        if !manifest.is_file() {
            continue;
        }
        let site: serde_json::Value = serde_yaml::from_str(&fs::read_to_string(manifest).unwrap()).unwrap();
        let read = |file: &str| fs::read_to_string(dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        for page in site["pages"].as_array().unwrap() {
            if let Some(file) = page["preamble_style"].as_str() {
                compile(&read(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
                checked += 1;
            }
            if let Some(files) = page["styles"].as_array() {
                let src = files.iter().map(|f| read(f.as_str().unwrap())).collect::<Vec<_>>().join("\n");
                compile(&src).unwrap_or_else(|e| panic!("{files:?}: {e}"));
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn preamble_has_its_own_program() {
    let source = include_str!("../../strony/proba/strojenie.rs");
    let yaml = include_str!("../../strony/proba/strojenie.yaml");
    assert!(source.len()+yaml.len() <= 2048);
    let program = compile(source).unwrap();
    let mut stage = Recorder::default();
    let root = json!({"u":1,"tag":"body","c":[{"u":2,"tag":"h1"},{"u":3,"tag":"p"}]});
    assert!(program.draw(&root,&mut stage).unwrap().is_empty());
    assert_eq!(stage.0.iter().filter(|(name,_)| name=="place").count(),2);
}

#[test]
fn bubbling_to_listener() {
    let root = json!({"u":1,"tag":"body","on":["wheel"],"c":[
        {"u":2,"tag":"section","on":["pull"],"c":[{"u":3,"tag":"p"}]},{"u":4,"tag":"p"}]});
    let find = |u, kind| okna::page::listener(&root, u, kind);
    assert_eq!(find(3, "pull"), Some(2));
    assert_eq!(find(3, "wheel"), Some(1));
    assert_eq!(find(4, "pull"), None);
    assert_eq!(find(9, "wheel"), None);
    let body = json!({"u":1,"tag":"body","on":["pull"],"c":[{"u":4,"tag":"p"}]});
    assert_eq!(okna::page::listener(&body, 4, "pull"), Some(1));
}

#[test]
fn demo_and_all_instruments() {
    let ctx = Context::default();
    let mut v = okna::scene::View::default();
    let root = json!({"u":1,"tag":"body","c":[
        {"u":2,"tag":"p","id":"one","c":[{"u":3,"tag":"#text","text":"Gęślą "},
            {"u":4,"tag":"a","c":[{"u":5,"tag":"#text","text":"jaźń"}]}]},
        {"u":6,"tag":"button","id":"two","c":[{"u":7,"tag":"#text","text":"Głos"}]},
        {"u":8,"tag":"input","a":{"type":"range"}},
        {"u":9,"tag":"input","a":{"type":"checkbox"}},
        {"u":10,"tag":"textarea"},{"u":11,"tag":"img"},{"u":12,"tag":"video"},
        {"u":13,"tag":"canvas"},{"u":14,"tag":"input"},{"u":16,"tag":"input","a":{"placeholder":"Pisz"}},{"u":15,"tag":"progress"}
    ]});
    let demo = compile(include_str!("../../strony/proba/proba.rs")).unwrap();
    let controls = compile(&program(
        r#"
        let ink=Ink::rgba(10,80,60,255);
        stage.lens(80,60,30,2);
        stage.polygon(10,10,10,7,ink);
        stage.rect(40,40,24,16,ink);
        stage.quad(0,0,40,4,36,30,2,26,ink);
        stage.fade(0,0,40,0,40,30,0,30,ink,Ink::rgba(0,0,0,0));
        stage.limb(10,10,8,60,40,3,ink);
        stage.rock(50,50,25,8,2,ink);
        stage.tie("one","two",1,ink);
        stage.group(10,10,0.6,1.5){
            let mut y=0;
            for (i,el) in page.into_iter().enumerate(){
                match el {
                    "p" => {
                        stage.spiral(&el,0,0,18,20,0,30,ink);
                        let pen=stage.scrawl(&el,200,120,160,60,0.1,0,1,ink);
                        stage.scrawl(&el,200,0.4,160,60,0.1,110,pen,ink);
                        y=stage.read(el,0,0,20,100,ink);
                    }
                    "input" if el.attr("placeholder")=="Pisz" => {
                        let height=stage.measure(&el,18,200);
                        stage.handle(&el,300,40,50+el.pull_x()+el.glide("at"),height*el.rise(1));
                        if !el.held() {stage.write(el,200,200,18,200,ink);}
                    }
                    _ => {stage.place(el,0,y+60*i,18,ink);}
                }
            }
        }
    "#,
    ))
    .unwrap();
    let mut output = ctx.run_ui(RawInput::default(), |ui| {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(900., 700.));
        for uid in [11, 12, 13] {
            let img = decode(&json!({"w":2,"h":1,"px":"A"})).unwrap();
            v.images.insert(uid, ctx.load_texture("s7", img, TextureOptions::NEAREST));
        }
        let scene = || okna::scene::Scene::new(ui.painter().clone(), area, &v, None);
        let mut d = scene();
        assert!(demo.draw(&root, &mut d).unwrap().is_empty());
        let mut scene = scene();
        assert!(controls.draw(&root, &mut scene).unwrap().is_empty());
        scene.finish();
        assert!(scene.lens.is_some());
        for u in [4, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16] {
            let h = scene.hits.iter().find(|h| h.node == u).unwrap();
            let p = h.frame.point(h.rect.center().to_vec2());
            assert!(h.contains(p));
            assert!((h.local(p) - h.pixels * 0.5).length() < 0.01);
        }
    });
    output.textures_delta.clear();
}

/// Kula, tkanina i wycięcie: obraz łapie wskaźnik tylko tam, gdzie go widać.
#[test]
fn globe_drape_and_crop() {
    let ctx = eframe::egui::Context::default();
    let program = compile(
        r#"use stage::*; fn render(page: Page, stage: &mut Stage) {
            let white = Ink::rgb(255,255,255);
            for (i,el) in page.into_iter().enumerate() {
                match el {
                    "canvas" if i == 0 => { stage.globe(el,100,100,80,0.6,2,white); }
                    "canvas" if i == 1 => { stage.drape(el,400,100,200,100,4,1,white); }
                    _ => { stage.crop(100,400,40,40) { stage.handle(&el,100,400,200,200); } }
                }
            }
        }"#,
    )
    .unwrap();
    let root = json!({"u":1,"tag":"body","c":[{"u":2,"tag":"canvas"},{"u":3,"tag":"canvas"},{"u":4,"tag":"p"}]});
    let mut view = View::default();
    let mut output = ctx.run_ui(RawInput::default(), |ui| {
        for uid in [2, 3] {
            let img = decode(&json!({"w":2,"h":1,"px":"A"})).unwrap();
            view.images.insert(uid, ctx.load_texture("s7", img, TextureOptions::NEAREST));
        }
        let area = Rect::from_min_size(Pos2::ZERO, vec2(900., 700.));
        let mut scene = okna::scene::Scene::new(ui.painter().clone(), area, &view, None);
        program.draw(&root, &mut scene).unwrap();
        let on = |node, x, y| scene.hits.iter().any(|h| h.node == node && h.contains(pos2(x, y)));
        assert!(on(2, 100., 100.) && on(3, 480., 120.));
        assert!(on(4, 110., 410.) && !on(4, 150., 400.));
    });
    output.textures_delta.clear();
}
