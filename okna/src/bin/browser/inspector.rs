use super::*;
use okna::page::{find, yaml};

#[derive(Default)]
pub struct Inspector {
    pub section: usize,
    pub selected: u64,
    editor: String,
    pending: bool,
    source: Value,
    language: usize,
    requested: bool,
    log: VecDeque<Value>,
    docs: VecDeque<Value>,
    preamble: &'static str,
    command: String,
    history: Vec<String>,
    index: usize,
}
fn tree(ui: &mut Ui, n: &Value, selected: &mut u64, depth: usize) {
    let uid = id(&n["u"]);
    let tag = s(&n["tag"]);
    let name = if tag == "#text" {
        format!("“{}”", s(&n["text"]))
    } else if s(&n["id"]).is_empty() {
        tag.to_owned()
    } else {
        format!("{tag}  #{}", s(&n["id"]))
    };
    ui.horizontal(|ui| {
        ui.add_space(14. * depth as f32);
        let color = if tag == "#text" { MUTED } else { C::from_rgb(103, 56, 162) };
        let label = RichText::new(name).monospace().color(color);
        if ui.selectable_label(*selected == uid, label).clicked() {
            *selected = uid
        }
    });
    for c in list(&n["c"]) {
        tree(ui, c, selected, depth + 1)
    }
}
fn ruby(input: &str) -> String {
    let mut chars = input.chars().peekable();
    let mut quote = None;
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if quote.is_none() && c == '$' && chars.next_if_eq(&'0').is_some() {
            out.push_str("selected");
            continue;
        }
        out.push(c);
        if c == '\\' {
            if let Some(next) = chars.next() {
                out.push(next)
            }
        } else if quote == Some(c) {
            quote = None
        } else if quote.is_none() && matches!(c, '\'' | '"') {
            quote = Some(c)
        }
    }
    out
}
impl Inspector {
    pub fn reset(&mut self) {
        *self = Self {
            section: self.section,
            history: std::mem::take(&mut self.history),
            index: self.index,
            ..Default::default()
        };
    }
    pub fn receive(&mut self, msg: Value) {
        match s(&msg["t"]) {
            "preamble" => {
                self.preamble = match s(&msg["comparison"]) {
                    "waiting" => "zapamiętana · czekam na serwer",
                    "same" => "zapamiętana · zgodna z serwerem",
                    "replaced" => "z serwera · zapamiętana podmieniona na nową",
                    "hard" => "z serwera · pominięto pamięć",
                    "removed" => "usunięta przez serwer",
                    "invalid" => "pominięta z powodu błędu",
                    _ => "z serwera · pierwsze pobranie",
                };
            }
            "sources" => self.source = msg,
            "doc" => {
                if self.docs.len() >= 500 {
                    self.docs.pop_front();
                }
                self.docs.push_back(msg);
                self.requested = false;
            }
            _ => {
                if self.pending && matches!(s(&msg["level"]), "result" | "error") {
                    if msg["level"] == "result" {
                        self.editor = s(&msg["text"]).into()
                    }
                    self.pending = false;
                }
                if self.log.len() >= 500 {
                    self.log.pop_front();
                }
                self.log.push_back(msg);
            }
        }
    }
    pub fn show(&mut self, ui: &mut Ui, client: &Client, state: &Value, page: &Page, open: &mut bool) {
        let tab = &state["id"];
        Panel::right("inspector").default_size(448.).min_size(285.).show(ui,|ui|{
            ui.horizontal(|ui|{
                ui.strong("Inspektor stron");
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if ui.button("×").clicked(){*open=false}
                });
            });
            ui.add_space(5.);
            ui.horizontal_wrapped(|ui|{
                ui.spacing_mut().item_spacing.x=2.;
                for (i,label) in ["Elementy","Konsola","Źródła","Strumień","Certyfikat"].iter().enumerate(){
                    ui.selectable_value(&mut self.section,i,*label);
                }
            });
            ui.separator();
            match self.section{
                0=>{
                    if page.root.is_null(){ui.weak("Brak dokumentu");return}
                    let old=self.selected;
                    ScrollArea::both().id_salt("dom").max_height(ui.available_height()*0.48).show(ui,|ui|{
                        tree(ui,&page.root,&mut self.selected,0);
                    });
                    ui.separator();
                    if let Some(node)=find(&page.root,self.selected)&&old!=self.selected{
                        self.editor=yaml(node);
                        // wire pomija kod on_click itd. Konsola zwraca pełny outer_yaml węzła.
                        self.pending=true;
                        client.send(json!({"t":"eval","tab":tab,"selected":self.selected,"code":"selected"}));
                    }
                    if self.selected==0{ui.weak("Wybierz węzeł, by edytować YAML.");return}
                    ui.horizontal(|ui|{
                        ui.label(format!("YAML   ·   $0 = {}",self.selected));
                        if ui.add_enabled(!self.pending,Button::new("Zastosuj")).clicked(){
                            client.send(json!({"t":"set_yaml","tab":tab,"node":self.selected,"yaml":self.editor}));
                            self.selected=0;
                        }
                    });
                    ScrollArea::vertical().id_salt("edit").show(ui,|ui|{
                        ui.add(TextEdit::multiline(&mut self.editor).code_editor().desired_width(f32::INFINITY).desired_rows(10));
                    });
                }
                1=>{
                    ScrollArea::vertical().stick_to_bottom(true).max_height((ui.available_height()-58.).max(20.)).show(ui,|ui|{
                        for msg in &self.log{
                            let color=match s(&msg["level"]){"error"=>C::DARK_RED,"result"=>BLUE,"warn"=>C::BROWN,_=>TEXT};
                            ui.label(RichText::new(s(&msg["text"])).monospace().color(color));
                            ui.separator();
                        }
                    });
                    ui.label("Ruby   ·   $0 = zaznaczony węzeł");
                    let input=ui.add(TextEdit::singleline(&mut self.command).font(TextStyle::Monospace).desired_width(f32::INFINITY).hint_text("Wpisz polecenie…"));
                    if input.has_focus(){
                        if ui.input(|i|i.key_pressed(Key::ArrowUp)){self.index=self.index.saturating_sub(1)}
                        else if ui.input(|i|i.key_pressed(Key::ArrowDown)){self.index=(self.index+1).min(self.history.len())}
                        else{return}
                        self.command=self.history.get(self.index).cloned().unwrap_or_default();
                    }
                    if input.lost_focus()&&ui.input(|i|i.key_pressed(Key::Enter)){
                        client.send(json!({"t":"eval","tab":tab,"selected":(self.selected!=0).then_some(self.selected),"code":ruby(&self.command)}));
                        self.history.push(std::mem::take(&mut self.command));
                        self.index=self.history.len();
                        input.request_focus();
                    }
                }
                2=>{
                    if !self.requested{
                        client.send(json!({"t":"get_sources","tab":tab}));self.requested=true;
                    }
                    ui.horizontal(|ui|{
                        for (i,k) in ["YAML","Ruby","Rust"].iter().enumerate(){ui.selectable_value(&mut self.language,i,*k);}
                    });
                    ScrollArea::both().show(ui,|ui|{
                        ui.monospace(s(&self.source[["yaml","ruby","rust"][self.language]]));
                    });
                }
                3=>{
                    if !self.preamble.is_empty() {
                        ui.label(format!("Preambuła: {}",self.preamble));
                    }
                    ui.label(format!("{} dokumentów   ·   {} B",state["docs"],state["bytes"]));
                    ScrollArea::vertical().stick_to_bottom(true).show(ui,|ui|{
                        for doc in &self.docs{
                            ui.separator();
                            ui.strong(format!("{}   ·   {} ms   ·   {} B",doc["n"],doc["time"],doc["bytes"]));
                            ui.monospace(s(&doc["head"]));
                        }
                    });
                }
                _=>{
                    if let Some(cert)=state["cert"].as_object(){
                        for (key,value) in cert{
                            ui.strong(key);
                            ui.label(visible(&value.to_string()));
                        }
                    }else{ui.weak("Brak certyfikatu");}
                }
            }
        });
    }
}
