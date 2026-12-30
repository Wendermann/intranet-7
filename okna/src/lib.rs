use eframe::egui::*;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::{net::UnixStream, process::CommandExt},
    process::{Command, Stdio},
    sync::{Arc, Mutex, mpsc},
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
    pub fn connect(ctx: &Context, app: &str, device: Option<String>) -> Self {
        Self::with_connector(ctx, json!({"t":"hello","app":app,"device":device}), open_socket)
    }
    fn with_connector(
        ctx: &Context,
        hello: Value,
        connect: impl Fn() -> std::io::Result<UnixStream> + Send + 'static,
    ) -> Self {
        let (tx, out) = mpsc::channel::<Value>();
        let (incoming, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let socket = Arc::new(Mutex::new(None::<UnixStream>));
        let writer = socket.clone();
        thread::spawn(move || {
            for msg in out {
                if let Some(stream) = writer.lock().unwrap().as_mut()
                    && writeln!(stream, "--- {msg}").is_err()
                {
                    let _ = stream.shutdown(std::net::Shutdown::Both);
                }
            }
        });
        thread::spawn(move || {
            let notify = |msg: Value, wake: bool| -> std::io::Result<()> {
                incoming.send(msg).map_err(|_| std::io::ErrorKind::BrokenPipe)?;
                if wake && !ctx.input(|i| i.viewport().minimized == Some(true)) {
                    ctx.request_repaint();
                }
                Ok(())
            };
            let run = || -> std::io::Result<()> {
                let mut reader = connect()?;
                writeln!(reader, "--- {hello}")?;
                *socket.lock().unwrap() = Some(reader.try_clone()?);
                let mut active = 0;
                let mut chrome = Value::Null;
                let mut deferred = std::collections::BTreeMap::new();
                let mut logs = std::collections::VecDeque::new();
                for line in BufReader::new(reader).lines() {
                    let line = line?;
                    let Some(raw) = line.strip_prefix("--- ") else { continue };
                    let msg: Value = serde_json::from_str(raw)?;
                    let tab = id(&msg["tab"]);
                    if msg["t"] == "tabs" {
                        active = id(&msg["active"]);
                        deferred.retain(|&(k, _), _| list(&msg["tabs"]).iter().any(|t| id(&t["id"]) == k));
                        let mut visible = msg.clone();
                        for item in visible["tabs"].as_array_mut().into_iter().flatten() {
                            if id(&item["id"]) != active
                                && let Some(fields) = item.as_object_mut()
                            {
                                fields.remove("bytes");
                                fields.remove("docs");
                            }
                        }
                        if chrome != visible {
                            chrome = visible;
                            notify(msg, true)?;
                        }
                        for key in deferred.keys().copied().filter(|(k, _)| *k == active).collect::<Vec<_>>()
                        {
                            notify(deferred.remove(&key).unwrap(), true)?;
                        }
                        for _ in 0..logs.len() {
                            let entry: Value = logs.pop_front().unwrap();
                            let key = id(&entry["tab"]);
                            if key == active {
                                notify(entry, true)?;
                            } else if list(&chrome["tabs"]).iter().any(|t| id(&t["id"]) == key) {
                                logs.push_back(entry);
                            }
                        }
                    } else if tab != active && matches!(s(&msg["t"]), "frame" | "dom") {
                        // Ukryta karta potrzebuje tylko ostatniego drzewa i obrazu każdego płótna.
                        deferred.insert((tab, id(&msg["node"])), msg);
                    } else if tab != active && matches!(s(&msg["t"]), "doc" | "console") {
                        if logs.len() >= 500 {
                            logs.pop_front();
                        }
                        logs.push_back(msg);
                    } else {
                        let wake =
                            tab == 0 || tab == active || matches!(s(&msg["t"]), "notes" | "audio_stop");
                        notify(msg, wake)?;
                    }
                }
                Ok(())
            };
            loop {
                let _ = run();
                *socket.lock().unwrap() = None;
                if notify(json!({"t":"disconnected"}), true).is_err() {
                    break;
                }
                thread::sleep(Duration::from_secs(1));
            }
        });
        Self { tx, rx }
    }
}

#[test]
fn reconnect_after_eof() {
    let (tx, rx) = mpsc::channel();
    let client =
        Client::with_connector(&Context::default(), json!({"t":"hello","app":"browser"}), move || {
            rx.recv().map_err(|_| std::io::ErrorKind::NotConnected.into())
        });
    for _ in 0..2 {
        let (app, mut server) = UnixStream::pair().unwrap();
        tx.send(app).unwrap();
        server.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
        let mut line = String::new();
        BufReader::new(&server).read_line(&mut line).unwrap();
        assert!(line.contains("hello"));
        writeln!(server, "--- {{\"t\":\"devices\"}}").unwrap();
        assert_eq!(client.rx.recv_timeout(Duration::from_secs(2)).unwrap()["t"], "devices");
        drop(server);
        assert_eq!(client.rx.recv_timeout(Duration::from_secs(2)).unwrap()["t"], "disconnected");
    }
}

fn open_socket() -> std::io::Result<UnixStream> {
    let dir = std::path::PathBuf::from(std::env::var_os("INTRANET_DANE").unwrap_or_else(|| "dane".into()));
    let path = std::env::var_os("INTRANET_SOCK")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| dir.join("rdzen.sock"));
    if let Ok(stream) = UnixStream::connect(&path) {
        return Ok(stream);
    }
    std::fs::create_dir_all(&dir)?;
    let log = std::fs::OpenOptions::new().append(true).create(true).open(dir.join("rdzen.log"))?;
    let mut child = Command::new("bin/rdzen")
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()?;
    thread::spawn(move || child.wait());
    for _ in 0..100 {
        thread::sleep(Duration::from_millis(100));
        if let Ok(stream) = UnixStream::connect(&path) {
            return Ok(stream);
        }
    }
    Err(std::io::ErrorKind::TimedOut.into())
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
