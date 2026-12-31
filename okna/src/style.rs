mod check;
mod run;
pub use run::*;

type Result<T> = std::result::Result<T, String>;
/// Program i liczba kroków ostatniej klatki.
pub struct Program(Vec<Stmt>, pub std::cell::Cell<usize>);
struct Expr(usize, String, Vec<Expr>);
struct Stmt(usize, Action);
struct Arm(String, Option<Expr>, Vec<Stmt>);
enum Action {
    Let(bool, String, Expr),
    Set(String, Expr),
    Do(Expr),
    Group(Expr, Vec<Stmt>),
    Repeat(String, Expr, Vec<Stmt>),
    Each(String, String, bool, String, Vec<Stmt>),
    Match(String, Vec<Arm>),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
}

fn diagnostic(src: &str, line: usize, code: &str, what: &str, hint: &str) -> String {
    let text = src.lines().nth(line - 1).unwrap_or("");
    let col = text.len() - text.trim_start().len();
    format!(
        "error[{code}]: {what}\n --> styl.rs:{line}:{}\n     |\n{line:4} | {text}\n     | {}^\n     = pomoc: {hint}",
        col + 1,
        " ".repeat(col)
    )
}
fn lex(src: &str) -> Result<Vec<(usize, String)>> {
    let mut tokens = vec![];
    for (i, line) in src.lines().enumerate() {
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if c.is_whitespace() {
                continue;
            }
            if c == '/' && chars.peek() == Some(&'/') {
                break;
            }
            let mut t = c.to_string();
            if c == '"' {
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some('n') => t.push('\n'),
                            Some(c) => t.push(c),
                            None => continue,
                        },
                        Some(c) => t.push(c),
                        None => {
                            return Err(diagnostic(
                                src,
                                i + 1,
                                "E0765",
                                "niedomknięty napis",
                                "dopisz cudzysłów",
                            ));
                        }
                    }
                }
            } else if c.is_ascii_digit() {
                while let Some(d) = chars.next_if(char::is_ascii_digit) {
                    t.push(d)
                }
                if chars.peek() == Some(&'.') && chars.clone().nth(1).is_some_and(|d| d.is_ascii_digit()) {
                    t.push(chars.next().unwrap());
                    while let Some(d) = chars.next_if(char::is_ascii_digit) {
                        t.push(d)
                    }
                }
            } else if c.is_alphabetic() || c == '_' {
                while let Some(d) = chars.next_if(|d| d.is_alphanumeric() || *d == '_') {
                    t.push(d)
                }
            } else if let Some(d) = chars.next_if(|d| {
                matches!(
                    (c, *d),
                    ('.', '.')
                        | (':', ':')
                        | ('=', '>')
                        | ('=' | '!' | '<' | '>', '=')
                        | ('&', '&')
                        | ('|', '|')
                )
            }) {
                t.push(d);
            }
            tokens.push((i + 1, t));
            if tokens.len() > 20000 {
                return Err(diagnostic(src, i + 1, "E0080", "za dużo słów", "skróć program"));
            }
        }
    }
    tokens.push((src.lines().count().max(1), String::new()));
    Ok(tokens)
}
struct Parser<'a> {
    src: &'a str,
    tokens: Vec<(usize, String)>,
    pos: usize,
    depth: usize,
}
pub fn compile(src: &str) -> Result<Program> {
    let mut p = Parser { src, tokens: lex(src)?, pos: 0, depth: 0 };
    if p.eat("use") {
        p.seq("stage :: * ;")?
    }
    p.seq("fn render ( page : Page , stage : & mut Stage )")?;
    let body = p.block()?;
    if !p.at("") {
        return p.error("koniec pliku");
    }
    check::verify(src, &body)?;
    Ok(Program(body, Default::default()))
}
impl Parser<'_> {
    fn line(&self) -> usize {
        self.tokens[self.pos].0
    }
    fn peek(&self) -> &str {
        &self.tokens[self.pos].1
    }
    fn at(&self, s: &str) -> bool {
        self.peek() == s
    }
    fn eat(&mut self, s: &str) -> bool {
        if !self.at(s) {
            return false;
        }
        self.pos += 1;
        true
    }
    fn error<T>(&self, what: &str) -> Result<T> {
        Err(diagnostic(
            self.src,
            self.line(),
            "E0001",
            &format!("oczekiwano: {what}, jest: `{}`", self.peek()),
            "sprawdź składnię i nawiasy",
        ))
    }
    fn seq(&mut self, s: &str) -> Result<()> {
        for x in s.split_whitespace() {
            if !self.eat(x) {
                return self.error(x);
            }
        }
        Ok(())
    }
    fn take(&mut self) -> Result<String> {
        if self.at("") {
            return self.error("dalszy ciąg programu");
        }
        self.pos += 1;
        Ok(self.tokens[self.pos - 1].1.clone())
    }
    fn name(&mut self) -> Result<String> {
        if self.peek().starts_with(|c: char| c.is_alphabetic() || c == '_') {
            self.take()
        } else {
            self.error("nazwa")
        }
    }
    fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > 40 {
            return self.error("mniej zagnieżdżeń");
        }
        Ok(())
    }
    fn block(&mut self) -> Result<Vec<Stmt>> {
        self.enter()?;
        self.seq("{")?;
        let mut body = vec![];
        while !self.eat("}") {
            let l = self.line();
            let a = if self.eat("let") {
                let m = self.eat("mut");
                let name = self.name()?;
                self.seq("=")?;
                let e = self.expr(0)?;
                self.seq(";")?;
                Action::Let(m, name, e)
            } else if self.eat("for") {
                if self.eat("(") {
                    let i = self.name()?;
                    self.seq(",")?;
                    let mutable = self.eat("mut");
                    let n = self.name()?;
                    self.seq(") in")?;
                    let from = self.name()?;
                    self.seq(". into_iter ( ) . enumerate ( )")?;
                    Action::Each(i, n, mutable, from, self.block()?)
                } else {
                    let i = self.name()?;
                    self.seq("in 0 ..")?;
                    Action::Repeat(i, self.expr(0)?, self.block()?)
                }
            } else if self.eat("if") {
                let cond = self.expr(0)?;
                let yes = self.block()?;
                let no = if self.eat("else") { self.block()? } else { vec![] };
                Action::If(cond, yes, no)
            } else if self.eat("match") {
                let n = self.name()?;
                self.seq("{")?;
                let mut arms = vec![];
                while !self.eat("}") {
                    let tag = self.take()?;
                    if !tag.starts_with('"') && tag != "_" {
                        return self.error("znacznik w cudzysłowie lub _");
                    }
                    let guard = if self.eat("if") { Some(self.expr(0)?) } else { None };
                    self.seq("=>")?;
                    arms.push(Arm(tag, guard, self.block()?));
                    self.eat(",");
                }
                Action::Match(n, arms)
            } else if self.tokens.get(self.pos + 1).is_some_and(|x| x.1 == "=") {
                let name = self.name()?;
                self.seq("=")?;
                let e = self.expr(0)?;
                self.seq(";")?;
                Action::Set(name, e)
            } else {
                let e = self.expr(0)?;
                if self.at("{") {
                    Action::Group(e, self.block()?)
                } else {
                    self.seq(";")?;
                    Action::Do(e)
                }
            };
            body.push(Stmt(l, a))
        }
        self.depth -= 1;
        Ok(body)
    }
    fn expr(&mut self, min: u8) -> Result<Expr> {
        self.enter()?;
        let l = self.line();
        let mut name = self.take()?;
        let mut lhs = match name.as_str() {
            "(" => {
                let e = self.expr(0)?;
                self.seq(")")?;
                e
            }
            "-" | "!" => Expr(l, if name == "-" { "neg" } else { "not" }.into(), vec![self.expr(7)?]),
            "&" => {
                let m = self.eat("mut");
                Expr(l, if m { "&mut" } else { "&" }.into(), vec![Expr(l, self.name()?, vec![])])
            }
            _ if name.starts_with('"') || name.starts_with(|c: char| c.is_ascii_digit()) => {
                Expr(l, name, vec![])
            }
            _ => {
                if !name.starts_with(|c: char| c.is_alphabetic() || c == '_') {
                    return self.error("wyrażenie");
                }
                if self.eat(".") || self.eat("::") {
                    name.push('.');
                    name.push_str(&self.name()?);
                }
                let mut args = vec![];
                if self.eat("(") {
                    name.push('(');
                    while !self.eat(")") {
                        args.push(self.expr(0)?);
                        if self.eat(")") {
                            break;
                        }
                        self.seq(",")?;
                    }
                }
                Expr(l, name, args)
            }
        };
        for _ in 0..32 {
            let p = match self.peek() {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" => 3,
                "<" | ">" | "<=" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                _ => 0,
            };
            if p <= min {
                self.depth -= 1;
                return Ok(lhs);
            }
            lhs = Expr(l, self.take()?, vec![lhs, self.expr(p)?]);
        }
        self.error("krótszy wzór")
    }
}
