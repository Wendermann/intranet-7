use crate::{Client, id, list, s, scene::*, style};
use eframe::egui::*;
use serde_json::{Value, json};
use std::collections::HashSet;

pub fn find(node: &Value, u: u64) -> Option<&Value> {
    if id(&node["u"]) == u {
        return Some(node);
    }
    list(&node["c"]).iter().find_map(|c| find(c, u))
}
/// Najbliższy przodek (lub sam węzeł), który nasłuchuje zdarzenia.
pub fn listener(node: &Value, u: u64, kind: &str) -> Option<u64> {
    let own = || list(&node["on"]).iter().any(|x| s(x) == kind).then(|| id(&node["u"]));
    if id(&node["u"]) == u {
        return own();
    }
    list(&node["c"]).iter().find(|c| find(c, u).is_some()).and_then(|c| listener(c, u, kind).or_else(own))
}
/// Komu dwa palce przesuwają rzecz wprost: nasłuchuje `pull`, a po drodze nikt nie chce `wheel`.
fn sliding(root: &Value, u: u64) -> Option<u64> {
    listener(root, u, "pull").filter(|_| listener(root, u, "wheel").is_none())
}
/// Rysunki, przez które ręka przechodzi na wylot: `pointer: none` na elemencie albo jego przodku.
fn ghosts(node: &Value, inside: bool, out: &mut Vec<u64>) {
    let inside = inside || s(&node["a"]["pointer"]) == "none";
    if inside {
        out.push(id(&node["u"]));
    }
    list(&node["c"]).iter().for_each(|c| ghosts(c, inside, out));
}
pub fn yaml(node: &Value) -> String {
    fn write(out: &mut String, node: &Value, prefix: &str) {
        if s(&node["tag"]) == "#text" {
            out.push_str(&format!("{}\n", node["text"]));
            return;
        }
        out.push_str(&format!("tag: {}\n", node["tag"]));
        if !s(&node["id"]).is_empty() {
            out.push_str(&format!("{prefix}id: {}\n", node["id"]))
        }
        if !list(&node["cls"]).is_empty() {
            out.push_str(&format!(
                "{prefix}class: {}\n",
                json!(list(&node["cls"]).iter().map(s).collect::<Vec<_>>().join(" "))
            ))
        }
        if let Some(attrs) = node["a"].as_object() {
            for (k, v) in attrs {
                out.push_str(&format!("{prefix}{}: {v}\n", json!(k)))
            }
        }
        if !list(&node["c"]).is_empty() {
            out.push_str(&format!("{prefix}children:\n"));
            for c in list(&node["c"]) {
                out.push_str(&format!("{prefix}  - "));
                write(out, c, &format!("{prefix}    "));
            }
        }
    }
    let mut out = String::new();
    write(&mut out, node, "");
    out
}
#[derive(Default)]
pub struct Page {
    pub root: Value,
    revision: u64,
    pub view: View,
    pub error: String,
    pub program: Option<style::Program>,
    warned: HashSet<String>,
    last_size: Vec2,
    held: Option<Hit>,
    wheel: (Vec2, f64),
    /// Element przesuwany dwoma palcami i chwila ostatniego ruchu.
    slide: Option<(u64, Frame2, f64)>,
    pub hits: Vec<Hit>,
    dirty: bool,
}
fn image(ctx: &Context, v: &mut View, u: u64, data: &Value) {
    if let Some(img) = decode(data) {
        if let Some(tex) = v.images.get_mut(&u) {
            tex.set(img, TextureOptions::NEAREST)
        } else {
            v.images.insert(u, ctx.load_texture("S7", img, TextureOptions::NEAREST));
        }
    }
}
fn sync(ctx: &Context, v: &mut View, node: &Value, alive: &mut HashSet<u64>) {
    let u = id(&node["u"]);
    alive.insert(u);
    v.born.entry(u).or_insert(v.time);
    let a = &node["a"];
    if s(&node["tag"]) == "img" {
        let mut frame = a.clone();
        if frame.is_object() {
            frame["px"] = a["pixels"].clone();
            image(ctx, v, u, &frame)
        }
    }
    if matches!(s(&node["tag"]), "input" | "textarea" | "progress") {
        let vr = id(&node["vr"]);
        if v.fields.get(&u).is_none_or(|(rev, _)| *rev != vr) || s(&node["tag"]) == "progress" {
            let x = &a["value"];
            v.fields
                .insert(u, (vr, if x.is_null() || x.is_string() { s(x).to_owned() } else { x.to_string() }));
            if u == v.focus {
                v.caret = v.fields[&u].1.len();
                v.select_all = false;
            }
        }
    }
    for c in list(&node["c"]) {
        sync(ctx, v, c, alive)
    }
}
impl Page {
    // Mała paczka atrybutów nie zmienia tożsamości elementów, obrazów ani stanu kontrolek.
    fn patch(&mut self, msg: &Value) {
        if self.revision != id(&msg["rev"]) {
            return;
        }
        fn update(node: &mut Value, changes: &mut std::collections::HashMap<u64, &Value>) {
            if let Some(fields) = changes.remove(&id(&node["u"]))
                && let Some(map) = fields.as_object()
            {
                for (key, value) in map {
                    node["a"][key] = value.clone();
                }
            }
            if let Some(children) = node.get_mut("c").and_then(Value::as_array_mut) {
                for child in children {
                    if changes.is_empty() { break }
                    update(child, changes);
                }
            }
        }
        let mut changes = list(&msg["changes"]).iter().map(|v| (id(&v[0]), &v[1])).collect();
        update(&mut self.root, &mut changes);
    }
    pub fn receive(&mut self, ctx: &Context, client: &Client, msg: &Value) {
        match s(&msg["t"]) {
            "patch" => self.patch(msg),
            "dom" => {
                self.revision = id(&msg["rev"]);
                self.root = msg["root"].clone();
                self.view.answer();
                let mut alive = HashSet::new();
                let v = &mut self.view;
                sync(ctx, v, &self.root, &mut alive);
                v.fields.retain(|u, _| alive.contains(u));
                v.born.retain(|u, _| alive.contains(u));
                v.images.retain(|u, _| alive.contains(u));
                v.glides.get_mut().retain(|(u, _), _| alive.contains(u));
                if !alive.contains(&v.focus) {
                    v.focus = 0;
                    self.dirty = false;
                }
            }
            "style" => {
                let source = s(&msg["source"]);
                self.program = None;
                self.error.clear();
                if !source.trim().is_empty() {
                    match style::compile(source) {
                        Ok(p) => self.program = Some(p),
                        Err(err) => {
                            client.send(json!({"t":"style_report","tab":msg["tab"],"errors":[err]}));
                            self.error = err;
                        }
                    }
                }
            }
            "focus" => {
                let v = &mut self.view;
                v.focus = id(&msg["node"]);
                v.caret = v.fields.get(&v.focus).map_or(0, |x| x.1.len());
                v.select_all = false;
            }
            "scroll" => self.view.pan = vec2(number(&msg["x"], 0.), number(&msg["y"], 0.)),
            "frame" => image(ctx, &mut self.view, id(&msg["node"]), msg),
            _ => {}
        }
    }
    pub fn show(&mut self, ui: &mut Ui, client: &Client, tab: u64, blocked: bool) {
        if !self.error.is_empty() {
            ScrollArea::both().show(ui, |ui| {
                Frame::NONE.inner_margin(22).show(ui, |ui| {
                    let mono = |text: &str| RichText::new(text).monospace().size(15.);
                    ui.label(mono(&self.error).color(Color32::from_rgb(174, 43, 50)));
                    ui.add_space(12.);
                    ui.separator();
                    ui.add_space(12.);
                    ui.label(mono(&yaml(&self.root)));
                });
            });
            return;
        }
        let area = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(area, Sense::click_and_drag());
        let event = |u: u64, kind: &str, detail: Value| {
            client
                .send(json!({"t":"event","tab":tab,"node":(u!=0).then_some(u),"type":kind,"detail":detail}));
        };
        let v = &mut self.view;
        v.highlight.clear();
        if v.selected != 0 {
            fn mark(v: &mut View, n: &Value, active: bool) -> bool {
                let u = id(&n["u"]);
                let inside = active || u == v.selected;
                let mut contains = inside;
                for c in list(&n["c"]) {
                    contains |= mark(v, c, inside);
                }
                if contains {
                    v.highlight.insert(u);
                }
                contains
            }
            mark(v, &self.root, false);
        }
        if self.last_size != area.size() {
            event(0, "resize", json!({"w":area.width(),"h":area.height()}));
            self.last_size = area.size();
        }
        let enabled = !blocked && response.hovered();
        // Scena skomponowana na całe okno (`pan: none` na `body`) nie odjeżdża za ręką.
        let still = s(&self.root["a"]["pan"]) == "none";
        if enabled || response.dragged() {
            if ui.input(|i| i.smooth_scroll_delta != Vec2::ZERO) {
                ui.ctx().request_repaint();
            }
            ui.input(|i| {
                v.mouse = i.pointer.interact_pos().unwrap_or(area.center());
                if let Some(g) = &v.grab {
                    let hand = g.frame.inverse(v.mouse) - g.frame.inverse(g.start);
                    v.pulls.entry(g.node).or_default().hand = hand;
                }
                let delta = i.smooth_scroll_delta;
                v.wheel += delta.y;
                if !still && (self.program.is_none() || (i.modifiers.shift && sliding(&self.root, v.hover).is_none())) {
                    v.pan -= delta
                }
                if !still && response.dragged() && self.held.is_none() && v.grab.is_none() {
                    v.pan -= i.pointer.delta()
                }
            });
        } else if v.mouse == Pos2::ZERO {
            v.mouse = area.center()
        }
        // Dwa palce i kółko to też ręka, jeśli element nasłuchuje `pull`, a nikt nie wziął `wheel`.
        let now = ui.input(|i| i.time);
        let scroll = if enabled { ui.input(|i| i.smooth_scroll_delta) } else { Vec2::ZERO };
        if scroll != Vec2::ZERO {
            if self.slide.is_none()
                && let Some(node) = sliding(&self.root, v.hover)
                && let Some(h) = self.hits.iter().rev().find(|h| h.node == node)
            {
                self.slide = Some((node, h.frame, now));
            }
            if let Some((node, frame, last)) = &mut self.slide {
                *last = now;
                v.pulls.entry(*node).or_default().hand += frame.inverse(frame.origin + scroll);
            }
        }
        if let Some((node, _, last)) = self.slide {
            let pull = v.pulls.entry(node).or_default();
            let over = now - last > 0.12;
            // Kolejna porcja dopiero po odpowiedzi na poprzednią: `sent` jest zawsze jedną porcją.
            if pull.sent == Vec2::ZERO && (over || (pull.hand != Vec2::ZERO && now - self.wheel.1 > 0.06)) {
                event(node, "pull", json!({"dx":pull.hand.x,"dy":pull.hand.y,"held":!over}));
                v.commit(node, Vec2::ZERO);
                self.wheel.1 = now;
                if over {
                    self.slide = None;
                }
            }
            ui.ctx().request_repaint();
        }
        let mut hit = None;
        let mut lens = None;
        for pass in 0..2 {
            let mut scene = crate::scene::Scene::new(ui.painter().clone(), area, v, lens);
            if let Some(prog) = &self.program {
                let messages = match prog.draw(&self.root, &mut scene) {
                    Ok(notes) => notes,
                    Err(err) => {
                        self.error = err.clone();
                        vec![err]
                    }
                };
                let fresh: Vec<_> = messages.into_iter().filter(|x| self.warned.insert(x.clone())).collect();
                if !fresh.is_empty() {
                    client.send(json!({"t":"style_report","tab":tab,"errors":fresh}))
                }
            } else {
                scene.simple(&self.root)
            }
            scene.finish();
            let mut out = vec![];
            ghosts(&self.root, false, &mut out);
            scene.hits.retain(|h| !out.contains(&h.node));
            if enabled && lens.is_none_or(|(r, _)| r.contains(v.mouse)) {
                hit = scene.hits.iter().rev().find(|h| h.contains(v.mouse)).copied();
            }
            if lens.is_none_or(|(r, _)| r.contains(v.mouse)) {
                self.hits = std::mem::take(&mut scene.hits);
            }
            if pass == 1 {
                ui.painter().rect_stroke(
                    lens.unwrap().0,
                    0,
                    Stroke::new(2., Color32::GRAY),
                    StrokeKind::Inside,
                );
            }
            lens = scene.lens;
            if lens.is_none() {
                break;
            }
        }
        if blocked {
            return;
        }
        let hovered = hit.map_or(0, |h| h.node);
        let listens = |u, kind: &str| {
            find(&self.root, u).is_some_and(|node| list(&node["on"]).iter().any(|x| s(x) == kind))
        };
        let mouse = v.mouse;
        let coords = |h: Hit| {
            let xy = h.local(mouse);
            json!({"x":xy.x.floor(),"y":xy.y.floor()})
        };
        if v.hover != hovered {
            if listens(v.hover, "mouseleave") {
                event(v.hover, "mouseleave", json!({}))
            }
            if listens(hovered, "mouseenter") {
                event(hovered, "mouseenter", coords(hit.unwrap()))
            }
            v.hover = hovered;
            ui.ctx().request_repaint();
        }
        if let Some(h) = hit {
            let node = find(&self.root, hovered).unwrap();
            if listens(hovered, "mousemove") && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
                event(hovered, "mousemove", coords(h))
            }
            if listens(hovered, "click") || matches!(s(&node["tag"]), "button" | "input" | "a" | "textarea") {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand)
            }
            if ui.input(|i| i.pointer.primary_pressed()) && s(&node["a"]["type"]) == "range" {
                self.held = hit
            }
        }
        if let Some((node, frame)) = v.grab.as_ref().map(|g| (g.node, g.frame)) {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            if !ui.input(|i| i.pointer.primary_down()) {
                v.grab = None;
                let pull = v.pulls.entry(node).or_default();
                if pull.hand.length() > 3. {
                    let speed = frame.inverse(frame.origin + ui.input(|i| i.pointer.velocity()));
                    let hand = pull.hand;
                    event(node, "pull", json!({"dx":hand.x,"dy":hand.y,"vx":speed.x,"vy":speed.y}));
                    v.commit(node, speed);
                } else {
                    pull.ease += std::mem::take(&mut pull.hand);
                }
                ui.ctx().request_repaint();
            }
        } else if let Some(h) = hit
            && let Some(node) = listener(&self.root, hovered, "pull")
        {
            if node == hovered {
                ui.ctx().set_cursor_icon(CursorIcon::Grab)
            }
            if ui.input(|i| i.pointer.primary_pressed()) {
                // Układ chwytu to układ samego elementu, także gdy mysz trafiła w potomka.
                let owner = self.hits.iter().rev().find(|x| x.node == node).copied().unwrap_or(h);
                v.grab = Some(Grab { node, frame: owner.frame, start: v.mouse });
            }
        }
        // Zdarzenie `wheel` najwyżej co 60 ms, z sumą obrotu od poprzedniego.
        if self.slide.is_none() && !ui.input(|i| i.modifiers.shift) {
            self.wheel.0 += scroll;
        }
        if self.wheel.0 != Vec2::ZERO && now - self.wheel.1 > 0.06 {
            if let Some(node) = listener(&self.root, hovered, "wheel") {
                event(node, "wheel", json!({"dx":self.wheel.0.x,"dy":self.wheel.0.y}));
            }
            self.wheel = (Vec2::ZERO, now);
        } else if self.wheel.0 != Vec2::ZERO {
            ui.ctx().request_repaint();
        }
        if let Some(h) = self.held {
            if let Some(node) = find(&self.root, h.node) {
                let a = &node["a"];
                let min = number(&a["min"], 0.);
                let max = number(&a["max"], 100.);
                let value = (min + (max - min) * (h.local(v.mouse).x / h.pixels.x).clamp(0., 1.)).round();
                if let Some((_, x)) = v.fields.get_mut(&h.node)
                    && *x != value.to_string()
                {
                    *x = value.to_string();
                    event(h.node, "input", json!({"value":value}));
                }
                if !ui.input(|i| i.pointer.primary_down()) {
                    event(h.node, "change", json!({"value":value}));
                    self.held = None
                }
            } else {
                self.held = None
            }
        }
        if ui.input(|i| i.pointer.primary_pressed()) && (hovered != v.focus || !enabled) {
            if self.dirty
                && let Some((_, x)) = v.fields.get(&v.focus)
            {
                event(v.focus, "change", json!({"value":x}))
            }
            self.dirty = false;
            v.focus = hovered;
            v.caret = v.fields.get(&hovered).map_or(0, |x| x.1.len());
            v.select_all = false;
        }
        if response.clicked()
            && let Some(h) = hit
        {
            if let Some(node) = find(&self.root, h.node)
                && s(&node["a"]["type"]) == "checkbox"
                && let Some((_, x)) = v.fields.get_mut(&h.node)
            {
                let value = !matches!(x.as_str(), "true" | "on" | "1");
                *x = value.to_string();
                for kind in ["input", "change"] {
                    event(h.node, kind, json!({"value":value}))
                }
            }
            event(h.node, "click", coords(h));
        }
        if ui.ctx().egui_wants_keyboard_input() && !response.has_focus() {
            return;
        }
        let u = v.focus;
        let node = find(&self.root, u).unwrap_or(&Value::Null);
        let multi = s(&node["tag"]) == "textarea";
        let field = multi || (s(&node["tag"]) == "input" && !matches!(s(&node["a"]["type"]), "checkbox" | "range"));
        for ev in ui.input(|i| i.events.clone()) {
            // Enter w polu: najpierw change/submit, potem keydown. Inaczej change
            // nadpisuje wartość, którą skrypt właśnie wyczyścił w keydown.
            let enter_commit = field && !multi && matches!(&ev, Event::Key { key: Key::Enter, pressed: true, .. });
            if let Event::Key { key, pressed, .. } = &ev
                && !enter_commit
            {
                event(u, if *pressed { "keydown" } else { "keyup" }, json!({"key":key.name()}));
            }
            if !field {
                continue;
            }
            let Some((_, x)) = v.fields.get_mut(&u) else { continue };
            let before = || x[..v.caret].char_indices().next_back().map_or(0, |p| p.0);
            let after = || v.caret + x[v.caret..].chars().next().map_or(0, char::len_utf8);
            let (range, insert) = match ev {
                Event::Key { key: Key::A, pressed: true, modifiers, .. } if modifiers.command => {
                    v.select_all = true;
                    continue;
                }
                Event::Copy | Event::Cut if v.select_all => {
                    ui.ctx().copy_text(x.clone());
                    if matches!(ev, Event::Copy) {
                        continue;
                    }
                    (0..x.len(), String::new())
                }
                Event::Key {
                    key: key @ (Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End),
                    pressed: true,
                    ..
                } => {
                    v.caret = match key {
                        Key::Home => 0,
                        Key::End => x.len(),
                        Key::ArrowLeft => before(),
                        _ => after(),
                    };
                    v.select_all = false;
                    continue;
                }
                Event::Text(t) | Event::Paste(t) => {
                    (v.caret..v.caret, if multi { t } else { t.replace(['\n', '\r'], "") })
                }
                Event::Key { key: Key::Backspace, pressed: true, .. } => (before()..v.caret, String::new()),
                Event::Key { key: Key::Delete, pressed: true, .. } => (v.caret..after(), String::new()),
                Event::Key { key: Key::Enter, pressed: true, .. } if multi => (v.caret..v.caret, "\n".into()),
                Event::Key { key: Key::Enter, pressed: true, .. } => {
                    event(u, "change", json!({"value":x}));
                    event(u, "submit", json!({}));
                    event(u, "keydown", json!({"key":"Enter"}));
                    self.dirty = false;
                    continue;
                }
                _ => continue,
            };
            let range = if v.select_all { 0..x.len() } else { range };
            v.caret = range.start + insert.len();
            x.replace_range(range, &insert);
            v.select_all = false;
            self.dirty = true;
            event(u, "input", json!({"value":x}));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patches_only_update_the_current_tree() {
        let mut page = Page::default();
        page.revision = 8;
        page.root = json!({"u":1,"tag":"body","c":[{"u":4,"tag":"section","a":{"x":4,"z":2}}]});
        let mut msg = json!({"rev":7,"changes":[[4,{"z":9}],[1,{"label":"tekst"}],[7,{"x":0}]]});
        page.patch(&msg);
        assert_eq!(page.root["c"][0]["a"]["z"], 2);
        msg["rev"] = 8.into();
        page.patch(&msg);
        assert_eq!(page.root["c"][0]["a"], json!({"x":4,"z":9}));
        assert_eq!(page.root["a"]["label"], "tekst");
        assert_eq!(list(&page.root["c"]).len(), 1);
    }
    #[test]
    fn ghosts_cover_children() {
        let root = json!({"u":1,"tag":"body","c":[{"u":2,"tag":"p"},{"u":3,"tag":"section","a":{"pointer":"none"},"c":[{"u":4,"tag":"b"}]}]});
        let mut out = vec![];
        ghosts(&root, false, &mut out);
        assert_eq!(out, [3, 4]);
    }
}
