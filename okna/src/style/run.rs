use super::*;
use crate::{id, list, s};
use eframe::egui::*;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Clone, PartialEq)]
pub enum Val<'a> {
    N(f32),
    S(String),
    B(bool),
    C(Color32),
    El(&'a Value, bool),
}
use Val::*;
impl<'a> Val<'a> {
    pub fn num(&self) -> f32 {
        if let N(n) = self { *n } else { 0. }
    }
    pub fn text(&self) -> &str {
        if let S(x) = self { x } else { "" }
    }
    pub fn ink(&self) -> Color32 {
        if let C(c) = self { *c } else { Color32::WHITE }
    }
    pub fn node(&self) -> &'a Value {
        if let El(v, _) = self { v } else { &Value::Null }
    }
}
pub trait Stage {
    fn call(&mut self, name: &str, args: &[Val]) -> f32;
    fn age(&self, node: u64) -> f32;
    fn touched(&self, node: u64) -> bool;
    fn held(&self, _node: u64) -> bool {
        false
    }
    fn pull(&self, _node: u64) -> Vec2 {
        Vec2::ZERO
    }
    fn glide(&self, _node: u64, _key: &str, target: f32) -> f32 {
        target
    }
    fn rise(&self, _node: u64, _seconds: f32) -> f32 {
        1.
    }
    fn loud(&self, _node: u64, _name: &str, _ago: f32) -> f32 {
        0.
    }
    fn pitch(&self, _node: u64, _name: &str, _ago: f32) -> f32 {
        0.
    }
}
const STEPS: usize = 60000;
struct Machine<'a, 'b> {
    stage: &'b mut dyn Stage,
    vars: HashMap<String, Val<'a>>,
    left: usize,
    seen: HashSet<u64>,
    warnings: Vec<String>,
}
impl Program {
    pub fn draw(&self, root: &Value, stage: &mut dyn Stage) -> Result<Vec<String>> {
        let mut m = Machine {
            stage,
            vars: HashMap::from([("page".into(), El(root, true))]),
            left: STEPS,
            seen: HashSet::new(),
            warnings: vec![],
        };
        m.body(&self.0)?;
        self.1.set(STEPS - m.left);
        if !m.seen.contains(&id(&root["u"])) {
            m.warn(root)
        }
        Ok(m.warnings)
    }
}
impl<'a> Machine<'a, '_> {
    fn step(&mut self) -> Result<()> {
        self.left = self.left.checked_sub(1).ok_or("E0080: wyczerpano 60 000 kroków klatki")?;
        Ok(())
    }
    fn warn(&mut self, node: &Value) {
        if self.warnings.len() < 32 {
            self.warnings.push(format!("warning: na zapleczu został {} (u={})", s(&node["tag"]), node["u"]))
        }
    }
    fn body(&mut self, body: &[Stmt]) -> Result<()> {
        for Stmt(_, a) in body {
            self.step()?;
            match a {
                Action::Let(_, n, e) | Action::Set(n, e) => {
                    let v = self.eval(e)?;
                    self.vars.insert(n.clone(), v);
                }
                Action::Do(e) => {
                    self.eval(e)?;
                }
                Action::Group(e, b) => {
                    self.eval(e)?;
                    self.body(b)?;
                    self.stage.call("pop", &[]);
                }
                Action::If(cond, yes, no) => {
                    let test = self.eval(cond)? == B(true);
                    self.body(if test { yes } else { no })?;
                }
                Action::Match(n, arms) => {
                    let node = self.vars[n].node();
                    for Arm(tag, g, b) in arms {
                        if tag != "_" && &tag[1..] != s(&node["tag"]) {
                            continue;
                        }
                        if let Some(e) = g
                            && self.eval(e)? != B(true)
                        {
                            continue;
                        }
                        self.body(b)?;
                        break;
                    }
                }
                Action::Repeat(i, e, b) => {
                    let count = self.eval(e)?.num() as usize;
                    for j in 0..count {
                        self.step()?;
                        self.vars.insert(i.clone(), N(j as f32));
                        self.body(b)?;
                    }
                }
                Action::Each(i, n, _, from, b) => {
                    let parent = self.vars[from].node();
                    self.seen.insert(id(&parent["u"]));
                    for (j, node) in list(&parent["c"]).iter().enumerate() {
                        self.step()?;
                        self.vars.insert(i.clone(), N(j as f32));
                        self.vars.insert(n.clone(), El(node, true));
                        self.body(b)?;
                        if !self.seen.contains(&id(&node["u"])) {
                            self.warn(node)
                        }
                    }
                }
            }
        }
        Ok(())
    }
    fn eval(&mut self, Expr(_, name, args): &Expr) -> Result<Val<'a>> {
        self.step()?;
        let n = name.as_str();
        if let Some(text) = n.strip_prefix('"') {
            return Ok(S(text.into()));
        }
        if n.starts_with(|c: char| c.is_ascii_digit()) {
            return Ok(N(n.parse::<f32>().unwrap_or_default().min(1e6)));
        }
        if n == "true" || n == "false" {
            return Ok(B(n == "true"));
        }
        if let Some(v) = self.vars.get(n) {
            return Ok(v.clone());
        }
        let a = args.iter().map(|arg| self.eval(arg)).collect::<Result<Vec<_>>>()?;
        let x = a.first().map_or(0., Val::num);
        let y = a.get(1).map_or(0., Val::num);
        let number = match n {
            "&" | "&mut" => {
                return Ok(match &a[0] {
                    El(e, _) => El(e, false),
                    v => v.clone(),
                });
            }
            "==" => return Ok(B(a[0] == a[1])),
            "!=" => return Ok(B(a[0] != a[1])),
            ">" => return Ok(B(x > y)),
            "<" => return Ok(B(x < y)),
            ">=" => return Ok(B(x >= y)),
            "<=" => return Ok(B(x <= y)),
            "not" => return Ok(B(a[0] == B(false))),
            "&&" => return Ok(B(a[0] == B(true) && a[1] == B(true))),
            "||" => return Ok(B(a[0] == B(true) || a[1] == B(true))),
            "Ink.rgb(" | "Ink.rgba(" => {
                return Ok(C(Color32::from_rgba_unmultiplied(
                    x as u8,
                    y as u8,
                    a[2].num() as u8,
                    a.get(3).map_or(255, |v| v.num() as u8),
                )));
            }
            "+" => x + y,
            "-" => x - y,
            "*" => x * y,
            "/" => x / y,
            "%" => x % y,
            "neg" => -x,
            "sin(" => x.sin(),
            "cos(" => x.cos(),
            "floor(" => x.floor(),
            "sqrt(" => x.sqrt(),
            "abs(" => x.abs(),
            "min(" => x.min(y),
            "max(" => x.max(y),
            "atan2(" => x.atan2(y),
            _ if n.starts_with("stage.") => {
                if let Some(El(e, true)) = a.first() {
                    self.seen.insert(id(&e["u"]));
                }
                self.stage.call(&n[6..n.len() - 1], &a)
            }
            _ => {
                let (obj, method) = n.split_once('.').unwrap();
                let el = self.vars[obj].node();
                match method {
                    "tag(" => return Ok(S(s(&el["tag"]).into())),
                    "id(" => return Ok(S(s(&el["id"]).into())),
                    "age(" => self.stage.age(id(&el["u"])),
                    "touched(" => return Ok(B(self.stage.touched(id(&el["u"])))),
                    "held(" => return Ok(B(self.stage.held(id(&el["u"])))),
                    "pull_x(" => self.stage.pull(id(&el["u"])).x,
                    "pull_y(" => self.stage.pull(id(&el["u"])).y,
                    "rise(" => self.stage.rise(id(&el["u"]), x),
                    "loud(" => self.stage.loud(id(&el["u"]), a[0].text(), y),
                    "pitch(" => self.stage.pitch(id(&el["u"]), a[0].text(), y),
                    _ => {
                        let v = &el["a"][a[0].text()];
                        let text =
                            if v.is_null() || v.is_string() { s(v).to_string() } else { v.to_string() };
                        if method == "attr(" {
                            return Ok(S(text));
                        }
                        let value = text.parse().unwrap_or_default();
                        if method == "glide(" {
                            self.stage.glide(id(&el["u"]), a[0].text(), value)
                        } else {
                            value
                        }
                    }
                }
            }
        };
        if !number.is_finite() {
            return Err("E0080: wynik nie jest liczbą skończoną".into());
        }
        Ok(N(number.clamp(-1e6, 1e6)))
    }
}
