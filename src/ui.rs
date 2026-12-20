use super::*;

use crate::clipboard::copy_text;
fn action(ui: &mut Ui, label: &str, width: f32, primary: bool) -> bool {
    let text = RichText::new(label).size(14.).strong();
    let button = if primary {
        Button::new(text.color(INK)).fill(MINT)
    } else {
        Button::new(text)
    };
    ui.add(button.min_size(vec2(width, 35.)).corner_radius(8))
        .clicked()
}

impl App {
    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.image((self.logo.id(), vec2(32., 32.)));
            ui.label(RichText::new("Ekran Oku").size(21.).strong());
            let title = ui.allocate_response(
                vec2((ui.available_width() - 137.).max(0.), 34.),
                Sense::drag(),
            );
            if title.drag_started() {
                ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("×").on_hover_text("Kapat").clicked() {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                }
                if ui.button("–").on_hover_text("Küçült").clicked() {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                if ui
                    .button(if self.settings { "Geri" } else { "Ayarlar" })
                    .clicked()
                {
                    self.stop();
                    self.settings = !self.settings;
                    self.draft = self.keys.names.clone();
                }
            });
        });
        ui.add_space(4.);
    }
    fn config(&mut self, ui: &mut Ui) {
        ui.heading("Klavye kısayolları");
        ui.label("Ctrl+Shift, Ctrl+Alt veya Alt+Shift ile bir harf kullanın.");
        for (i, title) in ["Ekrandan alan seç", "Seçili metni oku"].iter().enumerate() {
            ui.add_space(8.);
            ui.label(*title);
            ui.add(
                TextEdit::singleline(&mut self.draft[i])
                    .char_limit(16)
                    .desired_width(f32::INFINITY)
                    .margin(10),
            );
        }
        if action(ui, "Kısayolları uygula", ui.available_width(), true) {
            match self
                .keys
                .apply(self.draft.clone().map(|s| s.trim().to_owned()))
            {
                Ok(()) => {
                    self.status = "Kısayollar kaydedildi.".into();
                    self.settings = false;
                }
                Err(e) => self.status = e.to_string(),
            }
        }
        ui.add_space(10.);
        ui.label(RichText::new("Uygulamayı küçülttüğünüzde kısayollar çalışmaya devam eder. Alan seçimini Esc ile iptal edebilirsiniz.").color(MUTED));
        ui.label("Kayıtlar  ·  %LOCALAPPDATA%\\EkranOku\\Kayitlar");
    }
    fn card(&mut self, ui: &mut Ui, tr: bool) {
        Frame::new()
            .fill(if tr {
                Color32::from_rgb(23, 49, 50)
            } else {
                CARD
            })
            .corner_radius(12)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let s = if tr { &mut self.tr } else { &mut self.source };
                let mut changed = false;
                let mut play = false;
                let active = self.speech.as_ref().is_some_and(|(lang, _)| *lang == tr);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if tr { "TÜRKÇE" } else { "İNGİLİZCE" })
                            .size(12.)
                            .strong()
                            .color(if tr { MINT } else { MUTED }),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(!s.is_empty(), Button::new("Kopyala"))
                            .clicked()
                        {
                            self.status = match copy_text(s) {
                                Ok(()) => "Panoya kopyalandı.".into(),
                                Err(e) => format!("Kopyalanamadı. {e}"),
                            };
                        }
                        play = ui
                            .add_enabled(
                                active || (!s.trim().is_empty() && self.speech.is_none()),
                                if active {
                                    Button::new(RichText::new("Durdur").color(Color32::WHITE))
                                        .fill(Color32::from_rgb(166, 49, 60))
                                } else {
                                    Button::new("Sesli oku")
                                },
                            )
                            .clicked();
                    });
                });
                ScrollArea::vertical()
                    .id_salt(tr)
                    .max_height(68.)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_height(68.);
                        if tr {
                            if s.is_empty() {
                                ui.colored_label(
                                    MUTED,
                                    if self.busy {
                                        "Çevriliyor…"
                                    } else {
                                        "Türkçe çeviri burada görünecek."
                                    },
                                );
                            } else {
                                ui.add(
                                    Label::new(RichText::new(s.as_str()).size(17.))
                                        .selectable(true),
                                );
                            }
                        } else if ui
                            .add_enabled(
                                !self.busy,
                                TextEdit::multiline(s)
                                    .font(FontId::proportional(16.))
                                    .frame(Frame::NONE)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(3)
                                    .hint_text(
                                        "Metni buraya yapıştırın veya ekrandan bir alan seçin.",
                                    ),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                    });
                if changed {
                    self.stop();
                    self.tr.clear();
                    self.status.clear();
                }
                if play {
                    if active {
                        self.stop();
                    } else {
                        self.speak(tr);
                    }
                }
            });
    }
    fn home(&mut self, ui: &mut Ui) {
        ui.add_enabled_ui(!self.busy, |ui| {
            if action(
                ui,
                &format!("Alan seç      {}", self.keys.names[0]),
                ui.available_width(),
                true,
            ) {
                self.capture(ui.ctx());
            }
        });
        ui.label(
            RichText::new(format!("Seçili metni oku     {}", self.keys.names[1]))
                .color(MUTED)
                .size(13.),
        );
        self.card(ui, false);
        self.card(ui, true);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 8.) / 2.;
            ui.add_enabled_ui(!self.source.trim().is_empty() && !self.busy, |ui| {
                if action(ui, "Türkçeye çevir", w, false) {
                    self.run(Task::Text(self.source.clone()));
                }
                if action(ui, "Kaydet", w, false) {
                    self.status = self
                        .save()
                        .unwrap_or_else(|e| format!("Kaydedilemedi. {e}"));
                }
            });
        });
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        while let Ok(e) = self.rx.try_recv() {
            match e {
                Event::Hot(id) if !self.busy && self.overlay.is_none() => {
                    match self.keys.action(id) {
                        Some(0) => self.capture(ctx),
                        Some(1) => {
                            self.anchor = Some(screen::cursor());
                            self.run(Task::Selection);
                        }
                        _ => {}
                    }
                }
                Event::Hot(_) => {}
                Event::Source(s) => {
                    self.source = s;
                    self.status = "Türkçeye çevriliyor…".into();
                }
                Event::Done(r) => {
                    self.busy = false;
                    match r {
                        Ok(s) => {
                            self.tr = s;
                            self.status = "Çeviri hazır.".into();
                        }
                        Err(e) => self.status = e.to_string(),
                    }
                }
                Event::Speech(id, r) => {
                    if id != self.speech_id || self.speech.take().is_none() {
                        continue;
                    }
                    self.status = r
                        .map(|_| "Okuma tamamlandı.".into())
                        .unwrap_or_else(|e| e.to_string());
                }
            }
            if (!self.source.is_empty() || !self.busy)
                && let Some(p) = self.anchor.take()
            {
                screen::popup(self.hwnd, p, ctx.pixels_per_point());
            }
            ctx.request_repaint();
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if self.overlay.is_some() {
            self.select(ui);
            return;
        }
        if self.speech.is_some() && ui.input(|i| i.key_pressed(Key::Escape)) {
            self.stop();
        }
        ui.painter().rect_filled(ui.max_rect(), 0, INK);
        Frame::new().inner_margin(16).show(ui, |ui| {
            self.header(ui);
            ScrollArea::vertical().show(ui, |ui| {
                if self.settings {
                    self.config(ui);
                } else {
                    self.home(ui);
                }
                ui.label(RichText::new(&self.status).size(12.).color(MUTED));
            });
        });
    }
}
