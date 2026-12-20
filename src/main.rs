#![cfg_attr(not(test), windows_subsystem = "windows")]
mod clipboard;
mod keys;
mod language;
mod screen;

use anyhow::{Context as _, Result};
use eframe::egui::{self, *};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    fs::File,
    io::Write,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::SystemTime,
};
use windows_sys::Win32::Foundation::POINT;

enum Task {
    Selection,
    Ocr(Vec<u8>, i32, i32),
    Text(String),
}
enum Event {
    Hot(u32),
    Source(String),
    Done(Result<String>),
    Speech(u64, Result<()>),
}
#[derive(Clone)]
struct Events(Sender<Event>, egui::Context);
impl Events {
    fn post(&self, e: Event) {
        if self.0.send(e).is_ok() {
            self.1.request_repaint();
        }
    }
}

fn worker(rx: Receiver<Task>, events: Events) {
    let initialized = language::init();
    let model = language::load();
    for task in rx {
        let result = (|| {
            let text = match task {
                Task::Text(s) => s,
                other => {
                    if let Err(e) = &initialized {
                        anyhow::bail!("Windows başlatılamadı. {e}");
                    }
                    match other {
                        Task::Selection => language::selected()
                            .context("Seçim okunamadı. Alan seçmeyi deneyin.")?,
                        Task::Ocr(b, w, h) => language::recognize(&b, w, h)?,
                        _ => unreachable!(),
                    }
                }
            };
            events.post(Event::Source(text.clone()));
            let m = model
                .as_ref()
                .map_err(|e| anyhow::anyhow!("Argos modeli açılamadı. {e}"))?;
            language::translate(m, &text)
        })();
        events.post(Event::Done(result));
    }
}

struct Overlay {
    shot: screen::Shot,
    texture: TextureHandle,
    start: Option<Pos2>,
}
struct App {
    logo: TextureHandle,
    hwnd: isize,
    keys: keys::Keys,
    draft: [String; 2],
    settings: bool,
    events: Events,
    rx: Receiver<Event>,
    jobs: Sender<Task>,
    overlay: Option<Overlay>,
    anchor: Option<POINT>,
    busy: bool,
    speech_id: u64,
    speech: Option<(bool, Sender<()>)>,
    source: String,
    tr: String,
    status: String,
}
const MINT: Color32 = Color32::from_rgb(105, 230, 194);
const INK: Color32 = Color32::from_rgb(16, 22, 31);
const MUTED: Color32 = Color32::from_rgb(168, 183, 202);
const CARD: Color32 = Color32::from_rgb(29, 39, 53);

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Result<Self> {
        let RawWindowHandle::Win32(handle) = cc.window_handle()?.as_raw() else {
            anyhow::bail!("Windows gerekli")
        };
        let ctx = cc.egui_ctx.clone();
        let icon = app_icon();
        let logo = ctx.load_texture(
            "logo",
            ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            ),
            TextureOptions::LINEAR,
        );
        ctx.set_visuals(Visuals::dark());
        ctx.global_style_mut(|s| {
            s.spacing.item_spacing = vec2(8., 8.);
            s.spacing.button_padding = vec2(9., 6.);
            s.visuals.panel_fill = INK;
            s.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(44, 57, 74);
            s.visuals.override_text_color = Some(Color32::from_rgb(234, 241, 250));
            s.visuals.selection.bg_fill = Color32::from_rgb(27, 114, 110);
        });
        let (tx, rx) = mpsc::channel();
        let events = Events(tx, ctx);
        let keys = keys::Keys::new()?;
        let draft = keys.names.clone();
        let (jobs, inbox) = mpsc::channel();
        let send = events.clone();
        thread::spawn(move || worker(inbox, send));
        let send = events.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
            if e.state() == HotKeyState::Pressed {
                send.post(Event::Hot(e.id()));
            }
        }));
        let status = if keys.ready() {
            "Hazır · İşlemler bu bilgisayarda yapılır."
        } else {
            "Kısayol çakışması var. Ayarlardan değiştirin."
        }
        .into();
        Ok(Self {
            logo,
            hwnd: handle.hwnd.get(),
            keys,
            draft,
            settings: false,
            events,
            rx,
            jobs,
            overlay: None,
            anchor: None,
            busy: false,
            speech_id: 0,
            speech: None,
            source: String::new(),
            tr: String::new(),
            status,
        })
    }
    fn run(&mut self, task: Task) {
        self.stop();
        self.settings = false;
        self.tr.clear();
        if !matches!(task, Task::Text(_)) {
            self.source.clear();
        }
        self.busy = self.jobs.send(task).is_ok();
        self.status = if self.busy {
            "Metin işleniyor…"
        } else {
            "İşlem durdu. Uygulamayı yeniden açın."
        }
        .into();
    }
    fn capture(&mut self, ctx: &egui::Context) {
        self.stop();
        self.settings = false;
        match screen::Shot::capture(self.hwnd) {
            Ok(shot) => {
                let texture = ctx.load_texture("Kare", shot.image(), TextureOptions::NEAREST);
                screen::show(self.hwnd, shot.area, true);
                self.overlay = Some(Overlay {
                    shot,
                    texture,
                    start: None,
                });
            }
            Err(e) => {
                screen::popup(self.hwnd, screen::cursor(), ctx.pixels_per_point());
                self.status = e.to_string();
            }
        }
        ctx.request_repaint();
    }
    fn select(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let o = self.overlay.as_mut().unwrap();
        let view = ctx.content_rect();
        let paint = ui.painter();
        paint.image(
            o.texture.id(),
            view,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        paint.rect_filled(view, 0, Color32::from_black_alpha(96));
        ctx.set_cursor_icon(CursorIcon::Crosshair);
        let (mouse, down, up, cancel) = ctx.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.key_pressed(Key::Escape) || i.pointer.secondary_pressed(),
            )
        });
        if down {
            o.start = mouse;
        }
        let rect = o
            .start
            .zip(mouse)
            .map(|(a, b)| Rect::from_two_pos(a, b).intersect(view));
        if let Some(r) = rect {
            paint.with_clip_rect(r).image(
                o.texture.id(),
                view,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
            paint.rect_stroke(r, 1, Stroke::new(2., MINT), StrokeKind::Outside);
        } else {
            let p = view.center_top() + vec2(0., 48.);
            paint.rect_filled(Rect::from_center_size(p, vec2(354., 40.)), 10, INK);
            paint.text(
                p,
                Align2::CENTER_CENTER,
                "Okunacak alanı sürükleyin    ·    Esc ile iptal",
                FontId::proportional(15.),
                MINT,
            );
        }
        if cancel || up {
            let crop = rect.map(|r| o.shot.crop(r, view));
            self.overlay = None;
            screen::popup(self.hwnd, screen::cursor(), ctx.pixels_per_point());
            if !cancel && let Some(result) = crop {
                match result {
                    Ok((buf, w, h)) => self.run(Task::Ocr(buf, w, h)),
                    Err(e) => self.status = e.to_string(),
                }
            }
            ctx.request_repaint();
        }
    }
    fn speak(&mut self, turkish: bool) {
        let (s, lang) = if turkish {
            (self.tr.clone(), "tr")
        } else {
            (self.source.clone(), "en")
        };
        let (tx, rx) = mpsc::channel();
        self.speech = Some((turkish, tx));
        self.status = "Sesli okunuyor…".into();
        let send = self.events.clone();
        self.speech_id += 1;
        let id = self.speech_id;
        thread::spawn(move || send.post(Event::Speech(id, language::speak(&s, lang, rx))));
    }
    fn stop(&mut self) {
        if let Some((_, tx)) = self.speech.take() {
            let _ = tx.send(());
            self.status = "Okuma durduruldu.".into();
        }
    }
    fn save(&self) -> Result<String> {
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_millis();
        let dir = keys::directory()?.join("Kayitlar");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("Ekran-{stamp}.txt"));
        let mut f = File::create_new(&path)?;
        writeln!(f, "İngilizce\n{}\n\nTürkçe\n{}", self.source, self.tr)?;
        f.sync_all()?;
        Ok(format!("Kaydedildi · {}", path.display()))
    }
}

mod ui;
fn app_icon() -> IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("embedded icon")
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(app_icon())
            .with_inner_size([442., 504.])
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "Ekran Oku",
        options,
        Box::new(|cc| {
            let mut app = App::new(cc)?;
            if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--demo")) {
                app.run(Task::Text("Hello, how are you?".into()));
            }
            Ok(Box::new(app))
        }),
    )
}
