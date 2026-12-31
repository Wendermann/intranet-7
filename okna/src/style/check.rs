use super::*;
use std::collections::HashMap;

// n = number, s = string, b = bool, c = ink, e = element, r = loan
fn signature(name: &str) -> Option<(&'static str, char)> {
    Some(match name {
        "Ink.rgb(" => ("nnn", 'c'),
        "Ink.rgba(" => ("nnnn", 'c'),
        "stage.time(" | "stage.wheel(" | "stage.mouse_x(" | "stage.mouse_y(" | "stage.w(" | "stage.h(" => {
            ("", 'n')
        }
        "sin(" | "cos(" | "abs(" | "sqrt(" | "floor(" => ("n", 'n'),
        "min(" | "max(" | "atan2(" => ("nn", 'n'),
        "not" => ("b", 'b'),
        "neg" => ("n", 'n'),
        "+" | "-" | "*" | "/" | "%" => ("nn", 'n'),
        ">" | "<" | ">=" | "<=" => ("nn", 'b'),
        "&&" | "||" => ("bb", 'b'),
        "stage.group(" | "stage.crop(" => ("nnnn", 'g'),
        "stage.orbit(" => ("nn", 'g'),
        "stage.depth(" => ("n", 'g'),
        "stage.flood(" => ("c", 'v'),
        "stage.camera(" => ("nnnnnn", 'v'),
        "stage.fog(" => ("nnc", 'v'),
        "stage.sun(" | "stage.light(" | "stage.ball(" | "stage.spark(" => ("nnnnc", 'v'),
        "stage.block(" | "stage.beam(" => ("nnnnnnnc", 'v'),
        "stage.spire(" => ("nnnnnnnnc", 'v'),
        "stage.cage(" => ("nnnnnnc", 'v'),
        "stage.panel(" => ("ennnnnnc", 'v'),
        "stage.label(" => ("snnnnc", 'v'),
        "stage.show(" => ("", 'v'),
        "stage.dots(" => ("nnc", 'v'),
        "stage.disc(" => ("nnnc", 'v'),
        "stage.ring(" | "stage.polygon(" | "stage.rect(" => ("nnnnc", 'v'),
        "stage.thread(" | "stage.star(" | "stage.rock(" => ("nnnnnc", 'v'),
        "stage.quad(" => ("nnnnnnnnc", 'v'),
        "stage.fade(" => ("nnnnnnnncc", 'v'),
        "stage.limb(" => ("nnnnnnc", 'v'),
        "stage.canopy(" => ("nnnnnnnncc", 'v'),
        "stage.tie(" => ("ssnc", 'v'),
        "stage.lens(" => ("nnnn", 'v'),
        "stage.note(" => ("snnnc", 'v'),
        "stage.place(" => ("ennnc", 'v'),
        "stage.read(" | "stage.write(" => ("ennnnc", 'n'),
        "stage.measure(" => ("enn", 'n'),
        "stage.handle(" => ("ennnn", 'v'),
        "stage.scrawl(" => ("ennnnnnnc", 'n'),
        "stage.arc(" => ("ennnnnc", 'v'),
        "stage.spiral(" | "stage.wave(" => ("ennnnnnc", 'v'),
        "stage.globe(" => ("ennnnnc", 'v'),
        "stage.drape(" => ("ennnnnnc", 'v'),
        "stage.tint(" => ("mc", 'v'),
        _ => return None,
    })
}
#[derive(Clone)]
struct Var {
    ty: char,
    mutable: bool,
    moved: bool,
    loan: Option<String>,
}
#[derive(Clone)]
struct Env<'a> {
    src: &'a str,
    vars: HashMap<String, Var>,
}
pub(super) fn verify(src: &str, body: &[Stmt]) -> Result<()> {
    let mut env = Env { src, vars: HashMap::new() };
    env.bind(1, "page", 'p', false, None)?;
    env.body(body)
}
impl Env<'_> {
    fn fail(&self, l: usize, code: &str, why: &str) -> String {
        let help = match code {
            "E0382" => "wystaw tylko raz; do odbicia użyj &el przed przeniesieniem",
            "E0384" => "dodaj mut do let albo wybierz inną nazwę",
            "E0499" | "E0502" => "zakończ poprzednią pożyczkę w osobnym bloku grupy",
            "E0596" => "zadeklaruj właściciela jako mut",
            "E0425" => "sprawdź nazwę i zakres let",
            "E0599" => "sprawdź słownik sceny",
            _ => "sprawdź typ i liczbę argumentów",
        };
        diagnostic(self.src, l, code, why, help)
    }
    fn bind(&mut self, l: usize, n: &str, ty: char, mutable: bool, loan: Option<String>) -> Result<()> {
        if self.vars.contains_key(n) || matches!(n, "stage" | "true" | "false" | "Ink" | "neg" | "not") {
            return Err(self.fail(l, "E0384", &format!("nazwa `{n}` jest już zajęta")));
        }
        self.vars.insert(n.into(), Var { ty, mutable, moved: false, loan });
        Ok(())
    }
    fn get(&self, l: usize, n: &str) -> Result<&Var> {
        let v = self.vars.get(n).ok_or_else(|| self.fail(l, "E0425", &format!("nie znam `{n}`")))?;
        if v.moved {
            return Err(self.fail(l, "E0382", &format!("wartość `{n}` już opuściła scenę")));
        }
        Ok(v)
    }
    fn access(&mut self, l: usize, n: &str, mode: char) -> Result<char> {
        let v = self.get(l, n)?;
        let ty = v.ty;
        if mode == 'm' && !v.mutable {
            return Err(self.fail(l, "E0596", "nie mogę pożyczyć niezmiennego eksponatu jako &mut"));
        }
        for other in self.vars.values().filter(|v| v.loan.as_deref() == Some(n)) {
            if mode == 'm' && other.ty == 'm' {
                return Err(self.fail(l, "E0499", "dwie wyłączne pożyczki jednego eksponatu"));
            }
            if mode != 'r' || other.ty == 'm' {
                return Err(self.fail(l, "E0502", "eksponat jest już wypożyczony"));
            }
        }
        if mode == 'e' {
            self.vars.get_mut(n).unwrap().moved = true
        }
        Ok(ty)
    }
    fn expect(&mut self, e: &Expr, t: char) -> Result<()> {
        let ty = self.expr(e)?;
        if t == ty || (t == 'e' && matches!(ty, 'm' | 'r')) {
            Ok(())
        } else {
            Err(self.fail(e.0, "E0308", &format!("zły typ argumentu `{}`", e.1)))
        }
    }
    fn expr(&mut self, Expr(l, n, args): &Expr) -> Result<char> {
        let l = *l;
        let bad =
            || diagnostic(self.src, l, "E0308", "nie pasują argumenty", "sprawdź podpis w słowniku sceny");
        if n.starts_with('"') {
            return Ok('s');
        }
        if n.starts_with(|c: char| c.is_ascii_digit()) {
            return Ok('n');
        }
        if n == "true" || n == "false" {
            return Ok('b');
        }
        if matches!(n.as_str(), "&" | "&mut") {
            let name = &args[0].1;
            let mode = if n == "&" { 'r' } else { 'm' };
            let ty = self.access(l, name, mode)?;
            if ty == 'c' && mode == 'r' {
                return Ok('c');
            }
            if ty != 'e' {
                return Err(bad());
            }
            return Ok(mode);
        }
        if n == "==" || n == "!=" {
            let ty = self.expr(&args[0])?;
            if !matches!(ty, 'n' | 's' | 'b' | 'c') {
                return Err(bad());
            }
            self.expect(&args[1], ty)?;
            return Ok('b');
        }
        let (sig, ty) = if let Some(pair) = signature(n) {
            pair
        } else if let Some((obj, method)) = n.split_once('.')
            && !matches!(obj, "stage" | "Ink")
        {
            if !matches!(self.access(l, obj, 'r')?, 'e' | 'm' | 'r') {
                return Err(bad());
            }
            match method {
                "id(" | "tag(" => ("", 's'),
                "attr(" => ("s", 's'),
                "number(" | "glide(" => ("s", 'n'),
                "age(" | "pull_x(" | "pull_y(" => ("", 'n'),
                "rise(" => ("n", 'n'),
                "loud(" | "pitch(" => ("sn", 'n'),
                "touched(" | "held(" => ("", 'b'),
                _ => return Err(self.fail(l, "E0599", &format!("nie ma metody `{method})`"))),
            }
        } else if n.ends_with('(') {
            return Err(self.fail(l, "E0599", &format!("nie ma takiego narzędzia: `{n})`")));
        } else {
            let ty = self.get(l, n)?.ty;
            if ty == 'e' {
                self.access(l, n, 'e')?;
            }
            return Ok(ty);
        };
        if sig.len() != args.len() {
            return Err(bad());
        }
        // Pożyczka tymczasowa żyje do końca wywołania, także przy obliczaniu
        // kolejnych argumentów (np. read(&el, read(el,...), ...)).
        let mut borrowed = Vec::new();
        for (arg, t) in args.iter().zip(sig.chars()) {
            self.expect(arg, t)?;
            if matches!(arg.1.as_str(), "&" | "&mut") && matches!(t, 'e' | 'm') {
                let key = format!("#{}", self.vars.len());
                self.bind(l, &key, if arg.1 == "&" { 'r' } else { 'm' }, false, Some(arg.2[0].1.clone()))?;
                borrowed.push(key);
            }
        }
        for key in borrowed {
            self.vars.remove(&key);
        }
        Ok(ty)
    }
    fn branches(&mut self, l: usize, branches: Vec<Self>, repeats: bool) -> Result<()> {
        for branch in branches {
            for (n, v) in &mut self.vars {
                if !v.moved && branch.vars[n].moved {
                    if repeats {
                        return Err(self.fail(l, "E0382", "kolejny obrót pętli zastałby pusty cokół"));
                    }
                    v.moved = true;
                }
            }
        }
        Ok(())
    }
    fn body(&mut self, b: &[Stmt]) -> Result<()> {
        for Stmt(l, a) in b {
            let l = *l;
            match a {
                Action::Let(m, n, e) => {
                    let t = self.expr(e)?;
                    let loan = if matches!(t, 'm' | 'r') {
                        if !e.1.starts_with('&') {
                            return Err(self.fail(l, "E0308", "pożyczaj bezpośrednio u właściciela"));
                        }
                        Some(e.2[0].1.clone())
                    } else {
                        None
                    };
                    if matches!(t, 'p' | 'g' | 'v') {
                        return Err(self.fail(l, "E0308", "tego nie można schować w let"));
                    }
                    self.bind(l, n, t, *m, loan)?;
                }
                Action::Set(n, e) => {
                    let v = self.get(l, n)?;
                    if !v.mutable {
                        return Err(self.fail(l, "E0384", "ponowne przypisanie do niezmiennej wartości"));
                    }
                    if !matches!(v.ty, 's' | 'c' | 'b' | 'n') {
                        return Err(self.fail(l, "E0308", "przypisywać można tylko wartości kopiowalne"));
                    }
                    self.expect(e, v.ty)?;
                }
                Action::Do(e) => {
                    if !matches!(self.expr(e)?, 'v' | 'n') || !e.1.starts_with("stage.") {
                        return Err(self.fail(l, "E0308", "oczekiwano polecenia sceny"));
                    }
                }
                Action::Match(n, arms) => {
                    if self.access(l, n, 'r')? != 'e' {
                        return Err(self.fail(l, "E0308", "match wymaga elementu"));
                    }
                    let mut paths = vec![];
                    for Arm(_, guard, body) in arms {
                        let mut path = self.clone();
                        if let Some(g) = guard {
                            path.expect(g, 'b')?;
                            if self.vars.iter().any(|(k, v)| !v.moved && path.vars[k].moved) {
                                return Err(self.fail(l, "E0382", "strażnik nie może przenieść eksponatu"));
                            }
                        }
                        path.body(body)?;
                        paths.push(path)
                    }
                    self.branches(l, paths, false)?;
                }
                Action::If(cond, yes, no) => {
                    self.expect(cond, 'b')?;
                    let mut a = self.clone();
                    let mut b = self.clone();
                    a.body(yes)?;
                    b.body(no)?;
                    self.branches(l, vec![a, b], false)?;
                }
                Action::Each(i, n, m, from, body) => {
                    if !matches!(self.access(l, from, 'e')?, 'p' | 'e') {
                        return Err(self.fail(l, "E0308", "potrzebna strona lub element"));
                    }
                    let mut path = self.clone();
                    path.bind(l, i, 'n', false, None)?;
                    path.bind(l, n, 'e', *m, None)?;
                    path.body(body)?;
                    self.branches(l, vec![path], true)?;
                }
                Action::Group(e, body) | Action::Repeat(_, e, body) => {
                    let repeat = matches!(a, Action::Repeat(..));
                    self.expect(e, if repeat { 'n' } else { 'g' })?;
                    let mut path = self.clone();
                    if let Action::Repeat(i, ..) = a {
                        path.bind(l, i, 'n', false, None)?
                    }
                    path.body(body)?;
                    self.branches(l, vec![path], repeat)?;
                }
            }
        }
        Ok(())
    }
}
