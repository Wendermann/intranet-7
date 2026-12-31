use super::*;

#[derive(Default)]
pub struct Device {
    pub key: String,
    data: Value,
    tab: usize,
    name: String,
    addr: String,
    policy: String,
    dir: String,
    grants: Vec<String>,
    prefix: String,
    via: String,
}
fn hint(ui: &mut Ui) {
    ui.colored_label(BLUE,"Po dwukropku: 0 — cały zakres (tylko uprawnienia), 1 — routery, 2 — komputery, 3–6 — wspólne. Sama 6 rozszerza pulę.");
}
impl Device {
    pub fn open(&mut self, c: &Client, key: &str) {
        *self = Self {
            key: key.into(),
            ..Default::default()
        };
        c.send(json!({"t":"watch","id":key}))
    }
    pub fn close(&mut self, c: &Client) {
        c.send(json!({"t":"watch","id":null}));
        *self = Self::default();
    }
    pub fn update(&mut self, m: Value) {
        if self.key != m["id"] {
            return;
        }
        if self.data.is_null() || self.data["name"] != m["name"] {
            self.name = s(&m["name"]).into()
        }
        if self.data.is_null() || self.data["address"] != m["address"] {
            self.addr = s(&m["address"]).into()
        }
        if self.data.is_null() || self.data["policy"] != m["policy"] {
            self.policy = s(&m["policy"]).into()
        }
        if self.data["services"] != m["services"] {
            self.grants = list(&m["services"])
                .iter()
                .map(|v| s(&v["grant"]).to_owned())
                .collect();
        }
        self.data = m;
    }
    fn show(&mut self, ui: &mut Ui, c: &Client, files: &Value) {
        let d = &self.data;
        if d.is_null() {
            ui.spinner();
            return;
        }
        ui.horizontal(|ui| {
            for (i, label) in [
                "Konfiguracja",
                "Nazwy",
                "Usługi i uprawnienia",
                "Trasy",
                "Tablice",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.tab, i, *label);
            }
        });
        ui.separator();
        ui.set_min_height(300.);
        ScrollArea::vertical()
            .id_salt(self.tab)
            .max_height(460.)
            .show(ui, |ui| self.section(ui, c, files));
    }
    fn section(&mut self, ui: &mut Ui, c: &Client, files: &Value) {
        let d = &self.data;
        let key = &self.key;
        ui.add_space(6.);
        match self.tab {
            0 => {
                ui.horizontal(|ui| {
                    let mut on = d["on"] == true;
                    if ui.checkbox(&mut on, "Zasilanie").changed() {
                        c.send(json!({"t":"power","id":key,"on":on}))
                    }
                    ui.separator();
                    ui.label(format!("Adres: {}", d["address"].as_str().unwrap_or("brak")));
                });
                ui.separator();
                Grid::new("config").spacing([18., 14.]).show(ui, |ui| {
                    ui.label("Słowo w URL");
                    ui.text_edit_singleline(&mut self.name);
                    ui.end_row();
                    ui.label("Przyjmowanie nazw");
                    ui.horizontal(|ui| {
                        for (v, label) in [("ask", "Pytaj"), ("all", "Wszystkie"), ("none", "Żadnych")] {
                            ui.radio_value(&mut self.policy, v.into(), label);
                        }
                    });
                    ui.end_row();
                    ui.label("");
                    if ui.button("Zastosuj nazwę i politykę").clicked() {
                        c.send(json!({"t":"configure","id":key,"name":self.name,"policy":self.policy}))
                    }
                    ui.end_row();
                    if d["kind"] != "switch" {
                        ui.label("Adres ręczny");
                        ui.horizontal(|ui| {
                            ui.add(TextEdit::singleline(&mut self.addr).desired_width(175.));
                            for (label, addr) in [("Ustaw", self.addr.as_str()), ("Automatyczny", "auto")] {
                                if ui.button(label).clicked() {
                                    c.send(json!({"t":"configure","id":key,"address":addr}))
                                }
                            }
                        });
                        ui.end_row();
                    }
                });
                ui.add_space(14.);
                hint(ui);
            }
            1 => {
                if list(&d["names"]).is_empty() {
                    ui.label("Brak propozycji nazw.");
                }
                for n in list(&d["names"]) {
                    ui.horizontal_wrapped(|ui|{
                            ui.strong(s(&n["word"]));ui.monospace(s(&n["address"]));
                            ui.label(match s(&n["state"]){"pending"=>"oczekuje","accepted"=>"przyjęta",_=>"odrzucona"});
                            for (label,state) in [("Akceptuj","accepted"),("Odrzuć","rejected")]{
                                if n["state"]!=state&&ui.button(label).clicked(){
                                    c.send(json!({"t":"name_decision","id":key,"word":n["word"],"address":n["address"],"state":state}))
                                }
                            }
                        });
                }
            }
            2 => {
                if d["kind"] == "switch" {
                    ui.label("Przełącznik nie udostępnia stron.");
                    return;
                }
                ui.horizontal(|ui| {
                    ui.label("Folder");
                    ComboBox::from_id_salt("folder")
                        .selected_text(&self.dir)
                        .show_ui(ui, |ui| {
                            for dir in list(&files["sites"]) {
                                ui.selectable_value(&mut self.dir, s(dir).into(), s(dir));
                            }
                        });
                    if ui
                        .add_enabled(!self.dir.is_empty(), Button::new("Dodaj usługę"))
                        .clicked()
                    {
                        c.send(json!({"t":"service_add","id":key,"dir":self.dir}))
                    }
                });
                hint(ui);
                ui.label("Np. 3,4:0 daje adres 3 i całe drzewo 4. Zakresy nie mogą się pokrywać.");
                for (i, svc) in list(&d["services"]).iter().enumerate() {
                    ui.separator();
                    ui.strong(format!(
                        "{}   {}   ·   {}",
                        s(&svc["name"]),
                        s(&svc["dir"]),
                        s(&svc["status"])
                    ));
                    if svc["dir"] == "" {
                        ui.label(format!("Rezerwacja kart: {}", s(&svc["grant"])));
                        continue;
                    }
                    ui.horizontal(|ui| {
                        ui.label("Podadresy");
                        ui.add(TextEdit::singleline(&mut self.grants[i]).desired_width(170.));
                        if ui.button("Przydziel").clicked() {
                            c.send(json!({"t":"service_grant","id":key,"index":i,"grant":self.grants[i]}))
                        }
                        if ui.button("Usuń usługę").clicked() {
                            c.send(json!({"t":"service_remove","id":key,"index":i}))
                        }
                    });
                    for page in list(&svc["pages"]) {
                        ui.label(format!(
                            "{}   ·   {}   ·   {}   {}",
                            s(&page["word"]),
                            s(&page["title"]),
                            page["address"].as_str().unwrap_or("brak adresu"),
                            s(&page["status"])
                        ));
                    }
                }
            }
            3 => {
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.prefix)
                            .hint_text("Prefiks")
                            .desired_width(160.),
                    );
                    ui.add(
                        TextEdit::singleline(&mut self.via)
                            .hint_text("Adres lub ID bramy")
                            .desired_width(160.),
                    );
                    if ui.button("Dodaj trasę").clicked() {
                        c.send(json!({"t":"route_add","id":key,"prefix":self.prefix,"via":self.via}))
                    }
                });
                for (i, r) in list(&d["routes"]).iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.monospace(format!("{}  →  {}", s(&r["prefix"]), s(&r["via"])));
                        if r["kind"] == "static" {
                            if ui.button("Usuń").clicked() {
                                c.send(json!({"t":"route_remove","id":key,"index":i}))
                            }
                        } else {
                            ui.label("automatyczna");
                        }
                    });
                }
            }
            _ => {
                ui.strong("Porty");
                for port in list(&d["ports"]) {
                    ui.monospace(format!(
                        "{}   {}   {}   {}",
                        s(&port["name"]),
                        s(&port["mac"]),
                        s(&port["link"]),
                        if port["up"] == true {
                            "aktywny"
                        } else {
                            "nieaktywny"
                        }
                    ));
                }
                for table in list(&d["tables"]) {
                    ui.separator();
                    ui.strong(s(&table["title"]));
                    Grid::new(s(&table["title"])).striped(true).show(ui, |ui| {
                        for row in std::iter::once(&table["columns"]).chain(list(&table["rows"])) {
                            for cell in list(row) {
                                ui.monospace(s(cell));
                            }
                            ui.end_row();
                        }
                    });
                }
            }
        }
    }
}
fn clip_text(text: &str) -> String {
    const LIMIT: usize = 900;
    if text.contains("pominięto") {
        return text.to_owned();
    }
    let count = text.chars().count();
    if count <= LIMIT {
        text.to_owned()
    } else {
        let kept: String = text.chars().take(LIMIT).collect();
        format!("{kept}\n… pominięto {}", count - LIMIT)
    }
}

impl State {
    pub fn windows(&mut self, ctx: &Context, c: &Client) {
        if !self.dialog.key.is_empty() {
            let mut open = true;
            Window::new(format!(
                "{}   ·   {}",
                s(&self.dialog.data["name"]),
                self.dialog.key
            ))
            .id(Id::unique("device"))
            .default_pos([320., 168.])
            .default_width(620.)
            .open(&mut open)
            .show(ctx, |ui| {
                self.dialog.show(ui, c, &self.files);
            });
            if !open {
                self.dialog.close(c)
            }
        }
        if !self.pdu.is_null() {
            let mut open = true;
            let m = &self.pdu;
            Window::new(format!("PDU   ·   {}   #{}", s(&m["title"]), m["n"]))
                .id(Id::unique("pdu"))
                .default_pos([276., 130.])
                .default_width(670.)
                .default_height(550.)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.strong(s(&m["summary"]));
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.fields, false, "Opis warstw");
                        ui.selectable_value(&mut self.fields, true, "Pola");
                    });
                    if !s(&m["cipher"]).is_empty() {
                        ui.separator();
                        ui.columns(2, |cols| {
                            cols[0].strong("Tekst jawny");
                            cols[1].strong("Szyfrogram");
                        });
                        ScrollArea::vertical()
                            .id_salt("porownanie")
                            .max_height(116.)
                            .show(ui, |ui| {
                                ui.columns(2, |cols| {
                                    for (i, key) in ["plain", "cipher"].into_iter().enumerate() {
                                        cols[i].add(Label::new(RichText::new(clip_text(s(&m[key]))).monospace()).wrap());
                                    }
                                });
                            });
                    }
                    ScrollArea::vertical()
                        .id_salt(("warstwy", self.fields))
                        .max_height(if s(&m["cipher"]).is_empty() { 491. } else { 372. })
                        .show(ui, |ui| {
                            for layer in list(&m["layers"]) {
                                ui.separator();
                                let name = s(&layer["name"]);
                                ui.colored_label(BLUE, RichText::new(name).strong());
                                if self.fields {
                                    for pair in list(&layer["fields"]) {
                                        if pair[0] != "Bloki" {
                                            ui.monospace(format!("{}: {}", s(&pair[0]), clip_text(s(&pair[1]))));
                                        }
                                    }
                                } else {
                                    ui.label(match name {
                                    "Kabel" => {
                                        "Przenosi ramkę między portami. Czas zależy od opóźnienia łącza."
                                    }
                                    "Ramka" => {
                                        "Wskazuje adresy sprzętowe na tym odcinku i sumę kontrolną SHA-2."
                                    }
                                    "Pakiet" => "Niesie adres docelowy. Router wybiera następny skok.",
                                    "Strumień" => {
                                        "Numeruje fragmenty i potwierdza ich odbiór w oknie transmisji."
                                    }
                                    "RSA-3" => {
                                        "Trzy bity klucza: cyfry po zaszyfrowaniu pozostają takie same."
                                    }
                                    _ => "Zawartość przesyłki i decyzja urządzenia widoczna w podsumowaniu.",
                                });
                                }
                            }
                            if s(&m["cipher"]).is_empty() && !s(&m["plain"]).is_empty() {
                                ui.monospace(clip_text(s(&m["plain"])));
                            }
                        });
                });
            if !open {
                self.pdu = Value::Null
            }
        }
        if !self.file_action.is_empty() {
            let action = self.file_action;
            let mut open = true;
            Window::new(action)
                .default_width(340.)
                .open(&mut open)
                .show(ctx, |ui| {
                    if action == "Otwórz" {
                        for name in list(&self.files["topologies"]) {
                            if ui.button(s(name)).clicked() {
                                c.send(json!({"t":"load","name":name}));
                                self.file_action = "";
                            }
                        }
                    } else {
                        if action == "Resetuj" {
                            ui.label("Przywrócić sieć startową i zamknąć karty?");
                        } else {
                            ui.label("Nazwa topologii");
                            ui.text_edit_singleline(&mut self.file);
                        }
                        if ui.button(action).clicked() {
                            c.send(if action == "Resetuj" {
                                json!({"t":"reset"})
                            } else {
                                json!({"t":"save","name":self.file})
                            });
                            self.file_action = "";
                        }
                    }
                });
            if self.file_action.is_empty() && action != "Zapisz jako" {
                self.choose("");
                self.fit = true;
                self.events.clear();
                self.pdu = Value::Null;
                self.dialog.close(c);
            }
            if !open {
                self.file_action = ""
            }
        }
    }
}
