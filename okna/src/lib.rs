use eframe::egui::*;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::{net::UnixStream, process::CommandExt},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

pub mod audio;
pub mod page;
pub mod scene;
pub mod style;

pub fn theme(ctx: &Context) {
    ctx.set_theme(Theme::Light);
    let mut fonts = FontDefinitions::default();
    for (name, path, family) in [
        ("sym", "/usr/share/fonts/TTF/DejaVuSans.ttf", FontFamily::Proportional),
        ("sans", "/usr/share/fonts/noto/NotoSans-Regular.ttf", FontFamily::Proportional),
        ("mono", "/usr/share/fonts/TTF/DejaVuSansMono.ttf", FontFamily::Monospace),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(name.into(), FontData::from_owned(bytes).into());
            fonts.families.get_mut(&family).unwrap().insert(0, name.into());
        }
    }
    ctx.set_fonts(fonts);
    let mut v = Visuals::light();
    v.panel_fill = Color32::from_rgb(248, 249, 252);
    v.override_text_color = Some(Color32::from_rgb(39, 47, 64));
    v.widgets.inactive.bg_fill = Color32::from_rgb(227, 232, 239);
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    ctx.set_visuals(v);
}

pub struct Client {
    tx: mpsc::Sender<Value>,
    pub rx: mpsc::Receiver<Value>,
}
impl Client {
    pub fn send(&self, msg: Value) {
        let _ = self.tx.send(msg);
    }
    pub fn connect(app: &str, device: Option<String>) -> Self {
        let (tx, out) = mpsc::channel::<Value>();
        let (incoming, rx) = mpsc::channel();
        let client = Self { tx, rx };
        client.send(json!({"t":"hello","app":app,"device":device}));
        thread::spawn(move || {
            let run = || -> std::io::Result<()> {
                let path = std::env::var("INTRANET_SOCK").unwrap_or_else(|_| "dane/rdzen.sock".into());
                let mut sock = UnixStream::connect(&path);
                if sock.is_err() {
                    std::fs::create_dir_all("dane")?;
                    let log = std::fs::OpenOptions::new().append(true).create(true).open("dane/rdzen.log")?;
                    let mut child = Command::new("bin/rdzen")
                        .process_group(0)
                        .stdin(Stdio::null())
                        .stdout(log.try_clone()?)
                        .stderr(log)
                        .spawn()?;
                    thread::spawn(move || child.wait());
                    for _ in 0..100 {
                        thread::sleep(Duration::from_millis(100));
                        sock = UnixStream::connect(&path);
                        if sock.is_ok() {
                            break;
                        }
                    }
                }
                let reader = sock?;
                let mut writer = reader.try_clone()?;
                thread::spawn(move || {
                    for msg in out {
                        if writeln!(writer, "--- {msg}").is_err() {
                            break;
                        }
                    }
                });
                for line in BufReader::new(reader).lines() {
                    let line = line?;
                    if let Some(s) = line.strip_prefix("--- ")
                        && incoming.send(serde_json::from_str(s)?).is_err()
                    {
                        break;
                    }
                }
                Ok(())
            };
            if run().is_err() {
                let _ = incoming.send(json!({"t":"disconnected"}));
            }
        });
        client
    }
}

pub fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
pub fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn id(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}
