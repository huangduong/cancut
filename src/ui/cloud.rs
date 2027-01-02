//! Akun Google dan rak "Cloud" di beranda. CanCut di HP dan komputer tidak saling terhubung;
//! yang mempertemukan proyeknya hanya akun yang sama.
use super::theme::{bold, fit, modal, pal, wide};
use super::home::{Card, ago, card};
use super::{App, Msg, Want, clock};
use crate::akun::{Account, Client, Code, Profile};
use crate::awan::{self, Cloud, Fetched, Item, Sent, Space};
use crate::export::human;
use crate::media::Job;
use crate::model::ticks;
use crate::sistem::{self, PERANGKAT};
use eframe::egui::{self, Align2, FontId, RichText, Sense, vec2};
use egui_phosphor::regular as ic;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Shelf {
    /// Tampilan awal.
    Here,
    /// Semua proyek (HP).
    All,
    Lab,
    Cloud,
    Trash,
    /// Halaman akun di HP.
    Me,
}
enum Ask {
    /// Id proyek lokal yang versi cloud-nya sudah berubah.
    Overwrite(String),
    Delete(Item),
}
pub struct CloudUi {
    pub(crate) shelf: Shelf,
    open: bool,
    account: Arc<Account>,
    cloud: Arc<Cloud>,
    /// Login yang sedang ditunggu; dinyalakan untuk membatalkan.
    login: Option<Arc<AtomicBool>>,
    code: Option<Code>,
    error: String,
    items: Option<Vec<Item>>,
    space: Option<Space>,
    loading: bool,
    trouble: String,
    /// Proyek yang sedang dikirim atau diambil.
    job: Option<(String, Arc<Job>)>,
    ask: Option<Ask>,
    /// Proyek yang menunggu giliran unggah otomatis.
    queue: Vec<String>,
}
impl CloudUi {
    pub fn new(account: Arc<Account>, data: &Path) -> CloudUi {
        CloudUi {
            shelf: Shelf::Here,
            open: false,
            cloud: Arc::new(Cloud::new(account.clone(), data.into())),
            account,
            login: None,
            code: None,
            error: String::new(),
            items: None,
            space: None,
            loading: false,
            trouble: String::new(),
            job: None,
            ask: None,
            queue: vec![],
        }
    }
    pub(crate) fn show(&mut self) {
        self.open = true;
    }
    pub(crate) fn signed_in(&self) -> bool {
        self.account.profile().is_some()
    }
    pub(crate) fn modal(&self) -> bool {
        self.open
    }
    /// Tutup yang paling atas; benar bila ada yang ditutup.
    pub(crate) fn close(&mut self) -> bool {
        if self.ask.take().is_some() {
            return true;
        }
        if let Some(l) = self.login.take() {
            l.store(true, Relaxed);
        }
        self.code = None;
        std::mem::take(&mut self.open)
    }
    pub(crate) fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub(crate) fn stop(&mut self) {
        if let Some(l) = self.login.take() {
            l.store(true, Relaxed);
        }
        self.queue.clear();
        if let Some((_, j)) = &self.job {
            j.cancel.store(true, Relaxed);
        }
    }
    fn holds(&self, project: &str) -> bool {
        self.items.as_ref().is_some_and(|v| v.iter().any(|i| i.project == project))
    }
}

fn plain<T>(r: anyhow::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("{e:#}"))
}

impl App {
    // ---------- Akun ----------

    fn login(&mut self) {
        let stop = Arc::new(AtomicBool::new(false));
        self.awan.login = Some(stop.clone());
        self.awan.code = None;
        self.awan.error.clear();
        let (a, tx, lib) = (self.awan.account.clone(), self.tx.clone(), self.lib.clone());
        std::thread::spawn(move || {
            let quit = || stop.load(Relaxed);
            let show = |c| {
                let _ = tx.send(Msg::Code(stop.clone(), c));
                lib.ping();
            };
            let r = plain(if a.by_code { a.login_code(&show, &quit) } else { a.login_browser(&quit) });
            let _ = tx.send(Msg::Signed(stop.clone(), r));
            lib.ping();
        });
    }
    fn ours(&self, flag: &Arc<AtomicBool>) -> bool {
        self.awan.login.as_ref().is_some_and(|l| Arc::ptr_eq(l, flag))
    }
    pub(crate) fn show_code(&mut self, flag: Arc<AtomicBool>, c: Code) {
        if self.ours(&flag) {
            self.awan.code = Some(c);
        }
    }
    pub(crate) fn signed(&mut self, ctx: &egui::Context, flag: Arc<AtomicBool>, r: Result<Profile, String>) {
        if !self.ours(&flag) {
            return;
        }
        self.awan.login = None;
        self.awan.code = None;
        match r {
            Ok(p) => {
                self.awan.open = false;
                if !self.in_project {
                    self.awan.shelf = Shelf::Cloud;
                }
                self.say(format!("Đã đăng nhập với {}", p.email));
                self.cloud_list();
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            Err(e) => self.awan.error = e,
        }
    }
    fn logout(&mut self) {
        self.awan.stop();
        self.awan.items = None;
        self.awan.space = None;
        self.awan.trouble.clear();
        self.awan.open = false;
        self.awan.shelf = Shelf::Here;
        match self.awan.account.logout() {
            Ok(()) => self.say(format!("Đã đăng xuất. Dự án trên {PERANGKAT} này vẫn được giữ lại.")),
            Err(e) => self.fail(format!("{e:#}")),
        }
    }
    /// File JSON dari Google Cloud, untuk mengaktifkan login pertama kali.
    pub fn use_client(&mut self, f: &Path) {
        let r = std::fs::metadata(f).map_err(anyhow::Error::from).and_then(|m| {
            anyhow::ensure!(m.len() < 64 << 10, "Đây không phải tệp JSON từ Google Cloud");
            self.awan.account.set_client(Some(Client::from_json(&std::fs::read_to_string(f)?)?))
        });
        match r {
            Ok(()) => self.awan.error.clear(),
            Err(e) => self.awan.error = format!("{e:#}"),
        }
    }
    /// Kotak akun di beranda.
    pub(crate) fn account_card(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        let who = self.awan.account.profile();
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
        let name = who.as_ref().map_or("Đăng nhập tài khoản".into(), |p| format!("Tài khoản {}", p.email));
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
        ui.painter().rect_filled(r, 10, if resp.hovered() || resp.has_focus() { c.raised } else { c.panel });
        let at = r.left_center() + vec2(26.0, 0.0);
        ui.painter().circle_filled(at, 16.0, if who.is_some() { c.accent } else { c.hover });
        let (first, a, b) = match &who {
            Some(p) => (p.name.chars().next().unwrap_or('?').to_uppercase().to_string(), p.name.clone(), p.email.clone()),
            None => (ic::USER.to_string(), "Đăng nhập".into(), "Bằng tài khoản Google".into()),
        };
        ui.painter().text(at, Align2::CENTER_CENTER, first, FontId::proportional(16.0), if who.is_some() { c.on_accent } else { c.text });
        let text = egui::Rect::from_min_max(egui::pos2(r.left() + 52.0, r.top() + 9.0), r.max - vec2(8.0, 6.0));
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(text));
        inner.spacing_mut().item_spacing.y = 2.0;
        inner.add(egui::Label::new(bold(a)).truncate().selectable(false));
        inner.add(egui::Label::new(RichText::new(b).color(c.dim).small()).truncate().selectable(false));
        if resp.clicked() {
            self.awan.open = true;
        }
    }
    pub(crate) fn account_settings(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.label(bold("Tài khoản"));
        ui.horizontal(|ui| {
            let who = self.awan.account.profile();
            if ui.button(if who.is_some() { "Quản lý" } else { "Đăng nhập bằng Google" }).clicked() {
                self.awan.open = true;
                self.show_settings = false;
            }
            let t = who.map_or("Chưa đăng nhập".into(), |p| p.email);
            ui.add(egui::Label::new(RichText::new(t).color(c.dim)).truncate());
        });
    }

    pub(crate) fn account_dialog(&mut self, ctx: &egui::Context) {
        self.cloud_ask(ctx);
        if !self.awan.open {
            return;
        }
        let c = pal(ctx);
        let r = modal(ctx, "akun").show(ctx, |ui| {
            fit(ui, 400.0);
            if self.small {
                super::ponsel::touch(ui);
            }
            if let Some(p) = self.awan.account.profile() {
                ui.heading(&p.name);
                ui.label(RichText::new(&p.email).color(c.dim));
                if let Some(s) = self.awan.space {
                    ui.label(match s.limit {
                        Some(l) => format!("Google Drive đã dùng {} / {}", human(s.used), human(l)),
                        None => format!("Google Drive đã dùng {}", human(s.used)),
                    });
                }
                ui.add_space(8.0);
                return ui
                    .horizontal(|ui| {
                        let close = ui.button("Đóng").clicked();
                        if ui.button(RichText::new("Đăng xuất khỏi tài khoản").color(c.danger)).on_hover_text("Chỉ trên thiết bị này").clicked() {
                            self.logout();
                        }
                        close
                    })
                    .inner;
            }
            ui.heading("Đăng nhập vào CanCut");
            ui.label(RichText::new("Dùng cùng tài khoản Google trên điện thoại và máy tính để mở dự án từ đám mây. Bạn vẫn có thể chỉnh sửa mà không cần đăng nhập.").color(c.dim));
            ui.add_space(6.0);
            if !self.awan.account.ready() {
                self.setup(ui);
            } else if let Some(k) = self.awan.code.clone() {
                self.code_steps(ui, &k);
            } else if self.awan.login.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(if self.awan.account.by_code { "Đang yêu cầu mã…" } else { "Hoàn tất đăng nhập trong trình duyệt. CanCut đang chờ tại đây." });
                });
            } else {
                if wide(ui, true, "Tiếp tục với Google") {
                    self.login();
                }
                ui.label(RichText::new("CanCut chỉ có thể xem tên, email và thư mục riêng của ứng dụng trong Google Drive của bạn.").color(c.dim).small());
                if self.awan.account.own_client() && ui.button("Đổi tệp JSON…").clicked() {
                    self.ask(Want::Client);
                }
            }
            if !self.awan.error.is_empty() {
                ui.label(RichText::new(&self.awan.error).color(c.danger));
            }
            ui.add_space(8.0);
            ui.button(if self.awan.login.is_some() { "Hủy" } else { "Đóng" }).clicked()
        });
        if r.inner || r.should_close() {
            // Menutup dialog membatalkan login yang sedang ditunggu.
            if let Some(l) = self.awan.login.take() {
                l.store(true, Relaxed);
            }
            self.awan.code = None;
            self.awan.error.clear();
            self.awan.open = false;
        }
    }
    fn browse(&mut self, url: &str) {
        if let Err(e) = self.awan.account.browse(url) {
            self.awan.error = format!("{e:#}");
        }
    }
    fn code_steps(&mut self, ui: &mut egui::Ui, k: &Code) {
        let c = pal(ui.ctx());
        let site = k.url.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.");
        ui.label(format!("Mở {site} và nhập mã này:"));
        egui::Frame::new().fill(c.raised).corner_radius(8).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| ui.add(egui::Label::new(bold(&k.code).size(24.0)).selectable(true)));
        });
        if wide(ui, true, "Sao chép mã và mở Google") {
            ui.ctx().copy_text(k.code.clone());
            self.browse(&k.url);
        }
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new("Sau khi cho phép, hãy quay lại CanCut.").color(c.dim));
        });
    }
    /// Pengenal Google belum ada: langkah untuk pemilik CanCut.
    fn setup(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.label(bold("Đăng nhập Google chưa được kích hoạt"));
        ui.label(RichText::new("Chủ sở hữu CanCut cần đăng ký một lần trên Google Cloud:").color(c.dim));
        for t in [
            "1. Tạo dự án, sau đó bật Google Drive API.".to_string(),
            "2. Trong Google Auth Platform, nhập tên ứng dụng rồi nhấn Publish app.".into(),
            format!("3. Trong Clients, tạo client loại {}, sau đó tải tệp JSON về.", Client::kind()),
            "4. Chọn tệp JSON đó tại đây.".into(),
        ] {
            ui.label(t);
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(format!("{} Mở Google Cloud", ic::ARROW_SQUARE_OUT)).clicked() {
                self.browse("https://console.cloud.google.com/auth/clients");
            }
            if ui.add(egui::Button::new(bold("Chọn tệp JSON…").color(c.on_accent)).fill(c.accent)).clicked() {
                self.ask(Want::Client);
            }
        });
    }

    // ---------- Cloud ----------

    pub(crate) fn cloud_list(&mut self) {
        if self.awan.loading || self.awan.account.profile().is_none() {
            return;
        }
        self.awan.loading = true;
        self.awan.trouble.clear();
        let (a, tx, lib) = (self.awan.cloud.clone(), self.tx.clone(), self.lib.clone());
        std::thread::spawn(move || {
            let r = plain(a.list());
            let items = r.as_ref().map(|r| r.0.clone()).unwrap_or_default();
            let _ = tx.send(Msg::Shelf(r));
            lib.ping();
            if a.covers(&items) {
                let _ = tx.send(Msg::Cover(false));
                lib.ping();
            }
        });
    }
    pub(crate) fn shelf(&mut self, r: Result<(Vec<Item>, Option<Space>), String>) {
        self.awan.loading = false;
        // Jawaban yang datang sesudah keluar akun tidak ditampilkan.
        if self.awan.account.profile().is_none() {
            self.awan.items = None;
            if let Err(e) = r {
                self.awan.error = e;
            }
            return;
        }
        match r {
            Ok((v, s)) => (self.awan.items, self.awan.space) = (Some(v), s),
            Err(e) => self.awan.trouble = e,
        }
    }
    /// Jalankan satu pekerjaan cloud di latar.
    fn cloud_job(&mut self, project: &str, label: String, f: impl FnOnce(&Cloud, &dyn Fn() -> bool, &dyn Fn(f32)) -> Msg + Send + 'static) {
        if self.awan.busy() {
            return self.fail("Vui lòng đợi tác vụ đám mây hiện tại hoàn tất trước.");
        }
        let job = self.lib.track_job(label);
        self.awan.job = Some((project.into(), job.clone()));
        let (a, tx, lib) = (self.awan.cloud.clone(), self.tx.clone(), self.lib.clone());
        std::thread::spawn(move || {
            sistem::busy(true);
            let m = f(&a, &|| job.cancelled(), &|p| job.set(p));
            sistem::busy(false);
            job.finished.store(true, std::sync::atomic::Ordering::Release);
            let _ = tx.send(m);
            lib.ping();
        });
    }
    fn upload(&mut self, id: &str, over: bool) {
        if self.awan.account.profile().is_none() {
            self.awan.open = true;
            return;
        }
        match self.store.load(id) {
            Ok(p) => {
                let key = id.to_string();
                self.cloud_job(id, format!("Đang tải lên {}", p.name), move |a, stop, tell| Msg::Sent(key, plain(a.upload(&p, over, stop, tell))));
            }
            Err(e) => self.fail(format!("{e:#}")),
        }
    }
    pub(crate) fn sent(&mut self, id: String, r: Result<Sent, String>) {
        let stopped = self.awan.job.take().is_some_and(|j| j.1.cancelled());
        match r {
            Ok(Sent::Done) => {
                self.say("Đã lưu dự án lên đám mây");
                self.cloud_list();
            }
            Ok(Sent::Conflict) => self.awan.ask = Some(Ask::Overwrite(id)),
            Err(_) if stopped => self.say("Đã hủy tải lên"),
            Err(e) => self.fail(e),
        }
        self.next_upload();
    }
    /// Setelah proyek ditutup, bila pengguna sudah menyalakan unggah otomatis.
    pub(crate) fn auto_upload(&mut self) {
        if self.settings.auto_cloud && self.awan.account.profile().is_some() && self.p.duration() > 0 && !self.awan.cloud.same(&self.p) {
            self.awan.queue.retain(|i| *i != self.p.id);
            self.awan.queue.push(self.p.id.clone());
            self.next_upload();
        }
    }
    fn next_upload(&mut self) {
        if !self.awan.busy() && !self.awan.queue.is_empty() {
            let id = self.awan.queue.remove(0);
            self.upload(&id, false);
        }
    }
    fn fetch(&mut self, i: &Item) {
        let i = i.clone();
        self.cloud_job(&i.project.clone(), format!("Đang tải xuống {}", i.brief.name), move |a, stop, tell| Msg::Fetched(plain(a.download(&i, stop, tell)).map(Box::new)));
    }
    pub(crate) fn fetched(&mut self, r: Result<Box<Fetched>, String>) {
        let stopped = self.awan.job.take().is_some_and(|j| j.1.cancelled());
        match r {
            Ok(f) => {
                // Proyek yang sedang dibuka tidak diganti di bawah tangan pengguna.
                self.store.flush();
                let keep = self.in_project && self.p.id == f.project.id;
                match self.awan.cloud.place(*f, keep) {
                    Ok((p, copy)) => {
                        self.entries = self.store.list();
                        self.awan.shelf = if self.small { Shelf::All } else { Shelf::Here };
                        self.say(if copy { format!("\"{}\" đã được lưu thành bản sao vì dự án tương tự trên {PERANGKAT} này đã bị chỉnh sửa.", p.name) } else { format!("\"{}\" đã sẵn sàng chỉnh sửa trên {PERANGKAT} này", p.name) });
                    }
                    Err(e) => self.fail(format!("{e:#}")),
                }
            }
            Err(_) if stopped => self.say("Đã hủy tải xuống"),
            Err(e) => self.fail(e),
        }
        self.next_upload();
    }
    pub(crate) fn removed(&mut self, r: Result<(), String>) {
        self.awan.job = None;
        match r {
            Ok(()) => self.say("Đã xóa dự án khỏi đám mây"),
            Err(e) => self.fail(e),
        }
        self.cloud_list();
        self.next_upload();
    }
    /// Media unduhan yang tidak dipakai lagi dibuang sesudah sebuah proyek dihapus permanen.
    pub(crate) fn sweep(&self) {
        if !self.awan.busy() {
            awan::sweep(&self.data);
        }
    }

    /// Kemajuan pekerjaan cloud untuk satu proyek, atau tombolnya.
    pub(crate) fn upload_button(&mut self, ui: &mut egui::Ui, id: &str) {
        if self.progress(ui, id) {
            return;
        }
        let there = self.awan.holds(id);
        let (icon, tip) = if there { (ic::CLOUD_CHECK, "Đã có trên đám mây. Nhấn để tải lên phiên bản mới nhất.") } else { (ic::CLOUD_ARROW_UP, "Tải lên đám mây") };
        let r = ui.add_enabled(!self.awan.busy(), egui::Button::new(icon));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Tải lên đám mây"));
        if r.on_hover_text(tip).clicked() {
            self.upload(id, false);
        }
    }
    fn progress(&self, ui: &mut egui::Ui, id: &str) -> bool {
        let Some((_, j)) = self.awan.job.as_ref().filter(|j| j.0 == id) else { return false };
        if ui.add_enabled(!j.cancelled(), egui::Button::new(if j.cancelled() { "Đang hủy…" } else { "Hủy" })).clicked() {
            j.cancel.store(true, Relaxed);
        }
        ui.add(egui::ProgressBar::new(j.progress()).desired_width(if self.small { 70.0 } else { 140.0 }).show_percentage());
        true
    }
    pub(crate) fn cloud_shelf(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        let empty = |ui: &mut egui::Ui, title: &str, text: &str| {
            ui.add_space(ui.available_height() * 0.2);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(ic::CLOUD).size(64.0).color(c.dim));
                ui.label(bold(title).size(16.0));
                ui.label(RichText::new(text).color(c.dim));
            });
        };
        if self.awan.account.profile().is_none() {
            empty(ui, "Dự án trên mọi thiết bị", "Đăng nhập bằng tài khoản Google để lưu dự án lên đám mây.");
            ui.add_space(8.0);
            ui.vertical_centered(|ui| {
                if ui.add(egui::Button::new(bold("Đăng nhập").color(c.on_accent)).fill(c.accent).min_size(vec2(150.0, 36.0))).clicked() {
                    self.awan.open = true;
                }
                if !self.awan.error.is_empty() {
                    ui.label(RichText::new(&self.awan.error).color(c.danger));
                }
            });
            return;
        }
        if self.awan.items.is_none() && !self.awan.loading && self.awan.trouble.is_empty() {
            self.cloud_list();
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.awan.loading, egui::Button::new(format!("{} Tải lại", ic::ARROW_CLOCKWISE))).clicked() {
                self.cloud_list();
            }
            if self.awan.loading {
                ui.spinner();
            }
            if let Some(Space { used, limit: Some(l) }) = self.awan.space {
                ui.label(RichText::new(format!("{} / {}", human(used), human(l))).color(c.dim).small()).on_hover_text("Toàn bộ dung lượng Google Drive của bạn");
            }
        });
        if !self.awan.trouble.is_empty() {
            ui.label(RichText::new(&self.awan.trouble).color(c.danger));
        }
        if ui.checkbox(&mut self.settings.auto_cloud, "Tự động tải lên mỗi khi đóng dự án").on_hover_text("Dự án và tệp phương tiện sẽ được gửi lên Google Drive của bạn").changed() {
            self.save_settings();
        }
        let Some(items) = self.awan.items.clone() else { return };
        if items.is_empty() {
            return empty(ui, "Đám mây đang trống", &format!("Nhấn {} trên một dự án để tải lên.", ic::CLOUD_ARROW_UP));
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            super::home::grid(ui, self.small, &items, |ui, w, i| {
                let from = if i.brief.device.is_empty() { "thiết bị khác" } else { &i.brief.device };
                let cover = self.awan.cloud.cover_path(i).and_then(|p| self.cover(ui.ctx(), p));
                let k = Card { name: &i.brief.name, about: format!("{} · {from} · {}", human(i.brief.bytes), ago(i.modified)), badge: clock(ticks(i.brief.seconds)), cover };
                card(ui, self.small, w, k, |ui| {
                    if self.progress(ui, &i.project) {
                        return;
                    }
                    let idle = !self.awan.busy();
                    let r = ui.add_enabled(idle, egui::Button::new(ic::TRASH));
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, idle, "Xóa khỏi đám mây"));
                    if r.on_hover_text("Xóa khỏi đám mây").clicked() {
                        self.awan.ask = Some(Ask::Delete(i.clone()));
                    }
                    if ui.add_enabled(idle, egui::Button::new(if self.small { ic::CLOUD_ARROW_DOWN } else { "Tải xuống" })).clicked() {
                        self.fetch(i);
                    }
                });
            });
        });
    }
    fn cloud_ask(&mut self, ctx: &egui::Context) {
        // Pertanyaan dari unggah otomatis menunggu sampai pengguna kembali ke beranda.
        let Some(a) = self.awan.ask.as_ref().filter(|_| !self.in_project) else { return };
        let (title, text, go) = match a {
            Ask::Overwrite(_) => ("Ghi đè phiên bản trên đám mây?", "Dự án này trên đám mây đã được chỉnh sửa từ thiết bị khác. Để xem phiên bản đó trước, hãy hủy rồi tải xuống; bản trên máy này sẽ không bị ghi đè.".to_string(), "Ghi đè"),
            Ask::Delete(i) => ("Xóa khỏi đám mây?", format!("\"{}\" và các tệp phương tiện của nó sẽ bị xóa vĩnh viễn khỏi Google Drive của bạn. Dự án đã có trên thiết bị vẫn được giữ lại.", i.brief.name), "Xóa"),
        };
        let r = modal(ctx, "tanya-cloud").show(ctx, |ui| {
            fit(ui, 380.0);
            ui.heading(title);
            ui.label(text);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let yes = ui.button(RichText::new(go).color(pal(ui.ctx()).danger)).clicked();
                (yes, ui.button("Hủy").clicked())
            })
            .inner
        });
        if r.inner.0 {
            match self.awan.ask.take() {
                Some(Ask::Overwrite(id)) => self.upload(&id, true),
                Some(Ask::Delete(i)) => self.cloud_job(&i.project.clone(), format!("Đang xóa {} khỏi đám mây", i.brief.name), move |a, _, _| Msg::Removed(plain(a.remove(&i)))),
                None => {}
            }
        } else if r.inner.1 || r.should_close() {
            self.awan.ask = None;
        }
    }
}
