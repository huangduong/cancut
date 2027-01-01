//! Pembaruan otomatis di layar: cek dan unduh di latar, lalu tawarkan pemasangan.
//! CanCut Windows dan HP memperbarui dirinya masing-masing dari alamat yang sama.
use super::theme::{bold, fit, modal, pal};
use super::{App, Msg};
use crate::sistem::PONSEL;
use crate::update::{self, Device, Release, Updater, VERSION};
use eframe::egui::{self, RichText};
use egui_phosphor::regular as ic;
use std::path::PathBuf;
use std::sync::atomic::Ordering::Release as Done;
use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(6 * 3600);

#[derive(Clone)]
pub(crate) enum Stage {
    Idle,
    Checking,
    Downloading(String),
    Ready(Release, PathBuf),
    Latest,
    Failed(String),
}
pub(crate) struct Updates {
    pub stage: Stage,
    pub open: bool,
    key: Vec<u8>,
    next: Instant,
}
impl Updates {
    pub fn new(key: Vec<u8>) -> Updates {
        Updates { stage: Stage::Idle, open: false, key, next: Instant::now() }
    }
}

impl App {
    fn update_address(&self) -> String {
        let a = self.settings.update_url.trim();
        if a.is_empty() { update::default_address().into() } else { a.into() }
    }
    /// Dipanggil tiap frame; bekerja hanya saat waktunya tiba dan ada tempat untuk bertanya.
    pub(crate) fn auto_update(&mut self) {
        if self.settings.auto_update && Instant::now() >= self.updates.next && !self.update_address().is_empty() {
            self.check_update();
        }
    }
    pub(crate) fn check_update(&mut self) {
        self.updates.next = Instant::now() + EVERY;
        if matches!(self.updates.stage, Stage::Checking | Stage::Downloading(_) | Stage::Ready(..)) {
            return;
        }
        self.updates.stage = Stage::Checking;
        let u = Updater { device: Device::HERE, address: self.update_address(), key: self.updates.key.clone(), current: VERSION.into(), dir: self.lib.dir.join("pembaruan") };
        let (tx, lib) = (self.tx.clone(), self.lib.clone());
        std::thread::spawn(move || {
            let r = (|| {
                let Some(r) = u.check()? else {
                    u.clear();
                    return Ok(None);
                };
                let _ = tx.send(Msg::Updating(r.version.clone()));
                let job = lib.track_job(format!("Đang tải xuống CanCut {}", r.version));
                lib.ping();
                let f = u.fetch(&r, &|| job.cancelled(), &|p| job.set(p));
                job.finished.store(true, Done);
                Ok(Some((r, f?)))
            })();
            let _ = tx.send(Msg::Updated(r.map_err(|e: anyhow::Error| format!("{e:#}"))));
            lib.ping();
        });
    }
    /// Versi yang sudah diunduh dipasang saat CanCut ditutup, kecuali pembaruan otomatis dimatikan
    /// atau pemasangannya baru saja dimulai dari tombol.
    pub(crate) fn update_on_exit(&mut self) {
        if let (Stage::Ready(r, p), true) = (&self.updates.stage, self.settings.auto_update) {
            // Gagal di sini tidak merugikan: versi lama tetap utuh dan dicoba lagi lain kali.
            let _ = update::install_on_exit(p, r);
        }
    }
    pub(crate) fn updated(&mut self, r: Result<Option<(Release, PathBuf)>, String>) {
        self.updates.stage = match r {
            Ok(Some((r, p))) => {
                // Di HP langsung ditawarkan, kecuali sedang mengedit.
                self.updates.open |= PONSEL && !self.in_project;
                Stage::Ready(r, p)
            }
            Ok(None) => Stage::Latest,
            Err(e) => Stage::Failed(e),
        };
    }
    /// Tombol kecil di bilah atas saat versi baru sudah siap dipasang.
    pub(crate) fn update_pill(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        if let Stage::Ready(r, _) = &self.updates.stage {
            let t = if self.small { format!("{} {}", ic::DOWNLOAD_SIMPLE, r.version) } else { format!("{} Phiên bản {} đã sẵn sàng", ic::DOWNLOAD_SIMPLE, r.version) };
            if ui.add(egui::Button::new(RichText::new(t).color(c.accent)).stroke(egui::Stroke::new(1.0, c.accent))).clicked() {
                self.updates.open = true;
            }
        }
    }
    pub(crate) fn update_settings(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.label(bold("Cập nhật"));
        let busy = matches!(self.updates.stage, Stage::Checking | Stage::Downloading(_));
        ui.horizontal_wrapped(|ui| {
            ui.label("Địa chỉ");
            let hint = if update::default_address().is_empty() { "https://github.com/NAMA/PROYEK" } else { update::default_address() };
            let r = ui.add(egui::TextEdit::singleline(&mut self.settings.update_url).desired_width(270f32.min(ui.available_width() - 12.0)).hint_text(hint));
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Địa chỉ cập nhật"));
            if r.changed() && matches!(self.updates.stage, Stage::Failed(_) | Stage::Latest) {
                self.updates.stage = Stage::Idle;
            }
            if r.lost_focus() {
                self.save_settings();
            }
            let can = !self.update_address().is_empty();
            if ui.add_enabled(!busy && can, egui::Button::new("Kiểm tra ngay")).on_disabled_hover_text(if busy { "Đang chạy" } else { "Nhập địa chỉ cập nhật trước" }).clicked() {
                self.save_settings();
                self.check_update();
            }
        });
        if ui.checkbox(&mut self.settings.auto_update, if PONSEL { "Tự động kiểm tra và tải xuống phiên bản mới" } else { "Tự động cập nhật (cài đặt khi đóng CanCut)" }).changed() {
            self.save_settings();
        }
        let (t, col) = match &self.updates.stage {
            _ if self.update_address().is_empty() => ("Chưa kích hoạt: hãy nhập địa chỉ lưu phiên bản mới của CanCut.".into(), c.dim),
            Stage::Idle => ("Chưa kiểm tra.".into(), c.dim),
            Stage::Checking => ("Đang kiểm tra phiên bản mới…".into(), c.dim),
            Stage::Downloading(v) => (format!("Đang tải xuống phiên bản {v}…"), c.dim),
            Stage::Latest => (format!("CanCut {VERSION} là phiên bản mới nhất."), c.ok),
            Stage::Failed(e) => (e.clone(), c.danger),
            Stage::Ready(r, _) => (format!("Đã tải xuống phiên bản {}.", r.version), c.ok),
        };
        ui.horizontal(|ui| {
            if matches!(self.updates.stage, Stage::Ready(..)) && ui.button("Xem").clicked() {
                self.updates.open = true;
                self.show_settings = false;
            }
            ui.add(egui::Label::new(RichText::new(t).color(col)).wrap());
        });
    }
    pub(crate) fn update_dialog(&mut self, ctx: &egui::Context) {
        let Stage::Ready(r, path) = self.updates.stage.clone() else { return };
        if !self.updates.open {
            return;
        }
        let c = pal(ctx);
        let mut go = false;
        let m = modal(ctx, "pembaruan").show(ctx, |ui| {
            fit(ui, 440.0);
            ui.heading(format!("CanCut {} đã sẵn sàng cài đặt", r.version));
            ui.label(RichText::new(format!("Phiên bản hiện tại: {VERSION}. Dự án và cài đặt vẫn được giữ nguyên.")).color(c.dim));
            if !r.notes.is_empty() {
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| ui.label(&r.notes));
            }
            if !PONSEL && self.settings.auto_update {
                ui.label(RichText::new("Nếu chọn Để sau, phiên bản này sẽ được cài đặt khi đóng CanCut.").color(c.dim).small());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                go = ui.add(egui::Button::new(bold(if PONSEL { "Cài đặt" } else { "Cài đặt và mở lại" }).color(c.on_accent)).fill(c.accent)).clicked();
                ui.button("Để sau").clicked()
            })
            .inner
        });
        if m.inner || m.should_close() {
            self.updates.open = false;
        }
        if go && self.export.running() {
            self.fail("Quá trình xuất đang chạy. Hãy đợi hoàn tất rồi cài đặt bản cập nhật.");
        } else if go {
            self.updates.open = false;
            // Android mengganti aplikasinya tanpa menunggu, jadi proyek disimpan lebih dulu.
            if self.in_project {
                self.store.save(self.p.clone());
                self.store.flush();
            }
            match update::install(&path, &r) {
                Ok(true) => {
                    self.updates.stage = Stage::Idle;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Ok(false) => self.say(if PONSEL { "CanCut sẽ đóng tạm trong lúc cài phiên bản mới, sau đó bạn có thể mở lại. Nếu Android hỏi, hãy cho phép cài đặt." } else { "Trình cài đặt đã mở. Làm theo hướng dẫn để cài phiên bản mới." }),
                Err(e) => {
                    if !path.exists() {
                        self.updates.stage = Stage::Idle;
                    }
                    self.fail(format!("{e:#}"));
                }
            }
        }
    }
}
