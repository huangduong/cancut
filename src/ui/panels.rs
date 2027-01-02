//! Panel kiri atas: tab ikon, kolom kategori, dan isinya.
use super::cards::{Card, STICKER_GROUPS, STICKERS, TEXT_GROUPS, TEXTS};
use super::theme::{bold, pal, wide};
use super::{App, Tab, Want, clock};
use crate::commands::{ClipPatch, Command, TextPatch};
use crate::look::FILTERS;
use crate::model::*;
use crate::tools::SPEECH_MODELS;
use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind, pos2, vec2};
use egui_phosphor::regular as ic;

pub(super) const TABS: [(Tab, &str, &str); 10] = [
    (Tab::Media, ic::FILM_STRIP, "Media"),
    (Tab::Audio, ic::MUSIC_NOTES, "Âm thanh"),
    (Tab::Text, ic::TEXT_T, "Văn bản"),
    (Tab::Sticker, ic::STICKER, "Nhãn dán"),
    (Tab::Effect, ic::STAR_FOUR, "Hiệu ứng"),
    (Tab::Transition, ic::ARROWS_LEFT_RIGHT, "Chuyển cảnh"),
    (Tab::Subtitle, ic::CLOSED_CAPTIONING, "Phụ đề"),
    (Tab::Filter, ic::CIRCLE_HALF, "Bộ lọc"),
    (Tab::Adjust, ic::SLIDERS_HORIZONTAL, "Điều chỉnh"),
    (Tab::Agent, ic::SPARKLE, "AI Agent"),
];
/// Letak "Rekam suara" di tab Audio dan "Cari" di tab Subtitle.
pub(super) const AUDIO_RECORD: usize = 5;
pub(super) const FIND: usize = 8;
pub(super) const FX_GROUPS: [(&str, &[FxKind]); 13] = {
    use FxKind::*;
    [
        ("Tất cả", FxKind::ALL),
        ("Cơ bản", &[Blur, Glow, EdgeBlur, TiltShift, FocusPulse, MotionBlur, VBlur, ZoomBlur, SpinBlur, Mosaic, Flash, Letterbox, Opening]),
        ("Chuyển động", &[Shake, ZoomPulse, Heartbeat, Jump, Swing, Roll, Handheld, PushIn, SlowSpin, Strobe]),
        ("Hoài cổ", &[OldFilm, Super8, Grain, Dust, Vhs, Camcorder, FilmStrip, Polaroid, CurvedTv, Scanline, Interlace, Static]),
        ("Glitch", &[Glitch, RgbSplit, BrokenBlocks, Hologram, Matrix, ScanBar, Viewfinder, Game8]),
        ("Ánh sáng", &[LightLeak, Rays, Flare, Bokeh, Sparkle, Rainbow, Aurora, Candle, Spotlight, Disco, Laser]),
        ("Thiên nhiên", &[Snow, Rain, Storm, Fog, Smoke, Embers, Petals, Leaves, Bubbles, Fireflies, Underwater]),
        ("Tiệc tùng", &[Confetti, Hearts, Fireworks, StarFall]),
        ("Chia màn hình", &[Split2, Split3, Split4, Split9, PopArt, Mirror, BlurFrame, Binoculars]),
        ("Biến dạng", &[Wave, Ripple, Swirl, Fisheye, Bulge, Pinch, Heat, Glass, GlassBlocks, Shatter, Kaleido, Tunnel, TinyPlanet, Reflection]),
        ("Nghệ thuật", &[Sketch, Oil, Watercolor, Comic, Hatch, Halftone, Neon, Emboss, Stencil, Blueprint, Duotone, Posterize, RedOnly]),
        ("Sắc thái", &[Horror, Flicker, NightVision, Thermal, XRay, Invert]),
        ("Cơ thể", &[BodyNeon, BodyAura, BodyElectric, BodyFire, BodyCutout, BodyClone, BodyColor, BodyDark, BodyPixel, BodyRush]),
    ]
};
const TR_GROUPS: [(&str, &[TransitionKind]); 13] = {
    use TransitionKind::*;
    [
        ("Tất cả", TransitionKind::ALL),
        ("Cơ bản", &[Dissolve, FadeBlack, FadeWhite, Blur, Pixelate, Bloom, Invert]),
        ("Quét", &[WipeLeft, WipeRight, WipeUp, WipeDown, Diagonal, DiagonalBack, Split, SplitV, Clock, Fan, Blinds, VBlinds, Stripes, Zigzag, WaveEdge, Slices]),
        ("Trượt", &[Slide, SlideRight, SlideUp, SlideDown, Push, PushRight, PushUp, PushDown, Drop, Swing]),
        ("Camera", &[Whip, WhipRight, WhipUp, WhipDown, Zoom, ZoomOut, ZoomBlur, ZoomSpin, Spin, SpinBack, FlipH, FlipV, Cube, CubeUp, Stretch, StretchUp, Shake, SpinBlur, MotionBlur, PanZoom, PanTilt, Roll]),
        ("Ánh sáng", &[LightLeak, Flare, Rays, Strobe, Neon, Burn]),
        ("Glitch", &[Glitch, RgbSplit, Static, Blocks, Vhs, Hologram]),
        ("Biến dạng", &[Swirl, Ripple, Wave, Shatter, Fisheye, Glass, GlassBlocks, Heat, Mirror, Kaleido]),
        ("Hình khối", &[Circle, Iris, Star, Heart, Diamond, Triangle, Box, Cross, Hexagons, Dots, Checker, Mosaic, Scatter, Spiral]),
        ("Thiên nhiên", &[Ink, Clouds, Brush, Fog, Petals, Bubbles]),
        ("Tiệc tùng", &[Confetti, Hearts]),
        ("Lớp phủ", &[Snowfall, Sparkles, Film]),
        ("Đồ họa (MG)", &[Bars, BarsUp, Curtain, Ring]),
    ]
};

impl App {
    pub(crate) fn left_panel(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.spacing_mut().item_spacing.y = 0.0;
        if !self.small {
        // Lebar tab mengikuti panjang namanya.
        let f = FontId::proportional(11.0);
        let text: Vec<f32> = TABS.iter().map(|t| ui.painter().layout_no_wrap(t.2.into(), f.clone(), c.text).size().x).collect();
        let pad = ((ui.available_width() - 12.0 - text.iter().sum::<f32>()) / TABS.len() as f32).clamp(6.0, 26.0);
        egui::ScrollArea::horizontal().id_salt("tab-kiri").auto_shrink([false, true]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(6.0);
                for ((t, icon, l), w) in TABS.into_iter().zip(text) {
                    let on = self.tab == t;
                    let (r, resp) = ui.allocate_exact_size(vec2(w + pad, 52.0), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, format!("Thẻ {l}")));
                    let p = ui.painter();
                    let col = if on { c.accent } else if resp.hovered() { c.text } else { c.dim };
                    if resp.has_focus() {
                        p.rect_stroke(r.shrink(2.0), 6, Stroke::new(1.5, c.accent), StrokeKind::Inside);
                    }
                    p.text(pos2(r.center().x, r.top() + 19.0), Align2::CENTER_CENTER, icon, FontId::proportional(19.0), col);
                    p.text(pos2(r.center().x, r.bottom() - 13.0), Align2::CENTER_CENTER, l, f.clone(), col);
                    if resp.clicked() {
                        self.tab = t;
                        self.search.clear();
                    }
                }
            });
        });
        let y = ui.cursor().top();
        ui.painter().hline(ui.max_rect().expand(2.0).x_range(), y, Stroke::new(1.0, c.line));
        }
        let subs: Vec<&str> = match self.tab {
            Tab::Media => vec!["Tất cả", "Video", "Ảnh", "Âm thanh"],
            Tab::Audio => vec!["Nhạc của tôi", "Nhạc", "Hiệu ứng âm thanh", "Tìm trực tuyến", "Văn bản thành giọng", "Ghi âm", "Nhịp điệu", "Bản quyền"],
            Tab::Text => TEXT_GROUPS.to_vec(),
            Tab::Sticker => STICKER_GROUPS.to_vec(),
            Tab::Effect => FX_GROUPS.iter().map(|g| g.0).collect(),
            Tab::Transition => TR_GROUPS.iter().map(|g| g.0).collect(),
            Tab::Subtitle => vec!["Tự động", "Danh sách", "Kiểu dáng", "Kiểu theo từ", "Dịch thuật", "Sửa bằng văn bản", "Lời bài hát", "Làm gọn lời nói", "Tìm kiếm"],
            Tab::Filter => filter_groups(),
            Tab::Adjust => vec!["Lớp", "LUT"],
            Tab::Agent => vec![],
        };
        let sub = if subs.is_empty() { 0 } else { self.subnav(ui, &subs) };
        egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(egui::Margin { left: 10, right: 8, top: 10, bottom: 6 })).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 7.0;
            match self.tab {
                Tab::Media => self.media_tab(ui, sub),
                Tab::Audio => self.audio_tab(ui, sub),
                Tab::Text => self.text_tab(ui, sub),
                Tab::Sticker => {
                    let v: Vec<Card> = (0..STICKERS.len()).filter(|i| STICKERS[*i].group == STICKER_GROUPS[sub]).map(Card::Sticker).collect();
                    self.placing_grid(ui, if self.small { "Chạm nhãn dán để đặt tại đầu phát." } else { "Nhấp hoặc kéo nhãn dán vào timeline." }, &v);
                }
                Tab::Effect => self.effect_tab(ui, sub),
                Tab::Transition => self.transition_tab(ui, sub),
                Tab::Subtitle => self.subtitle_tab(ui, sub),
                Tab::Filter => self.filter_tab(ui, subs[sub]),
                Tab::Adjust => self.adjust_tab(ui, sub),
                Tab::Agent => self.agent_tab(ui),
            }
        });
    }
    /// Kolom kategori di sisi kiri panel.
    fn subnav(&mut self, ui: &mut egui::Ui, items: &[&str]) -> usize {
        let c = pal(ui.ctx());
        let mut cur = self.sub.get(&self.tab).copied().unwrap_or(0).min(items.len() - 1);
        if self.small {
            // Layar sempit: kategori berderet ke samping.
            egui::Panel::top("kategori-hp").exact_size(42.0).show_separator_line(false).frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(4, 3))).show(ui, |ui| {
                egui::ScrollArea::horizontal().id_salt(("kategori", self.tab)).auto_shrink([false, true]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (i, l) in items.iter().enumerate() {
                            let r = ui.add(egui::Button::selectable(i == cur, *l));
                            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, i == cur, format!("Mục {l}")));
                            if r.clicked() {
                                cur = i;
                            }
                        }
                    });
                });
            });
            self.sub.insert(self.tab, cur);
            return cur;
        }
        egui::Panel::left("kategori").exact_size(98.0).resizable(false).show_separator_line(false).frame(egui::Frame::new().inner_margin(egui::Margin { left: 2, right: 4, top: 10, bottom: 4 })).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            egui::ScrollArea::vertical().id_salt(("kategori", self.tab)).auto_shrink(false).show(ui, |ui| {
            for (i, l) in items.iter().enumerate() {
                let on = i == cur;
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, format!("Mục {l}")));
                if on || resp.hovered() {
                    ui.painter().rect_filled(r, 6, if on { c.raised } else { c.raised.gamma_multiply(0.5) });
                }
                if resp.has_focus() {
                    ui.painter().rect_stroke(r, 6, Stroke::new(1.5, c.accent), StrokeKind::Inside);
                }
                ui.painter().text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, *l, FontId::proportional(12.0), if on { c.text } else { c.dim });
                if resp.clicked() {
                    cur = i;
                    self.search.clear();
                }
            }
            });
        });
        self.sub.insert(self.tab, cur);
        cur
    }
    /// Kartu yang ditaruh di garis putar atau dipasang ke klip terpilih.
    fn placing_grid(&mut self, ui: &mut egui::Ui, hint: &str, v: &[Card]) {
        let c = pal(ui.ctx());
        if v.is_empty() {
            ui.label(RichText::new(format!("Không tìm thấy \"{}\".", self.search.trim())).color(c.dim));
            return;
        }
        ui.label(RichText::new(hint).color(c.dim).small());
        let sel = self.visual_selection();
        let cl = sel.and_then(|id| self.p.clip(id)).cloned();
        let on = |k: Card| {
            cl.as_ref().is_some_and(|c| match k {
                Card::Fx(k) => c.fx.iter().any(|f| f.kind == k),
                Card::Filter(i) => c.filter.as_ref().is_some_and(|f| f.name == FILTERS[i].id),
                Card::Transition(k) => c.transition.is_some_and(|t| t.kind == k),
                _ => false,
            })
        };
        let hit = egui::ScrollArea::vertical().id_salt(("kisi", self.sub.get(&self.tab).copied())).auto_shrink(false).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 4.0);
            self.card_grid(ui, v, on)
        });
        if let Some(k) = hit.inner {
            self.apply_card(k, sel, self.titik_isi());
        }
    }

    /// Kolom cari. Selagi diisi, semua kartu tab ini disaring menurut namanya.
    fn searched(&mut self, ui: &mut egui::Ui, all: impl Iterator<Item = Card>, group: Vec<Card>) -> Vec<Card> {
        if !self.effects_ready() {
            ui.label(RichText::new("Đang chuẩn bị mẫu hiệu ứng…").color(pal(ui.ctx()).dim).small());
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        if self.preview.as_ref().is_some_and(|p| p.hemat()) {
            ui.label(RichText::new("Xem trước hiệu ứng sẽ hiển thị sau khi áp dụng").color(pal(ui.ctx()).dim).small());
        }
        let r = ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(format!("{} Tìm kiếm", ic::MAGNIFYING_GLASS)).desired_width(ui.available_width() - 8.0));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Tìm kiếm"));
        let q = self.search.trim().to_lowercase();
        if q.is_empty() { group } else { all.filter(|k| k.label().to_lowercase().contains(&q)).collect() }
    }
    fn effect_tab(&mut self, ui: &mut egui::Ui, sub: usize) {
        let v = self.searched(ui, FxKind::ALL.iter().map(|k| Card::Fx(*k)), FX_GROUPS[sub].1.iter().map(|k| Card::Fx(*k)).collect());
        let hint = if FX_GROUPS[sub].0 == "Cơ thể" { "Đi theo dáng người trong clip video đã chọn. Dáng người sẽ được nhận diện trên thiết bị này trước." } else if self.visual_selection().is_some() { "Áp dụng cho clip đã chọn. Nhấp lại để gỡ." } else { "Nếu chưa chọn clip, hiệu ứng sẽ thành lớp tại đầu phát." };
        self.placing_grid(ui, hint, &v);
    }
    fn filter_tab(&mut self, ui: &mut egui::Ui, group: &str) {
        let v = self.searched(ui, (0..FILTERS.len()).map(Card::Filter), (0..FILTERS.len()).filter(|i| group == "Tất cả" || FILTERS[*i].group == group).map(Card::Filter).collect());
        if let Some((id, f)) = self.visual_selection().and_then(|id| Some((id, self.p.clip(id)?.filter.clone()?))) {
            let mut k = f.amount * 100.0;
            ui.horizontal(|ui| {
                ui.label("Cường độ");
                ui.spacing_mut().slider_width = (ui.available_width() - 70.0).max(60.0);
                let r = ui.add(egui::Slider::new(&mut k, 0.0..=100.0).fixed_decimals(0).suffix("%"));
                if r.changed() {
                    self.patch(id, ClipPatch { filter: Some(Some(Filter { amount: k / 100.0, ..f })), ..Default::default() }, "filter");
                }
                if r.drag_stopped() {
                    self.seal();
                }
            });
        }
        let hint = if self.visual_selection().is_some() { "Áp dụng cho clip đã chọn. Nhấp lại để gỡ." } else { "Nếu chưa chọn clip, bộ lọc sẽ thành lớp tại đầu phát." };
        self.placing_grid(ui, hint, &v);
    }

    fn adjust_tab(&mut self, ui: &mut egui::Ui, sub: usize) {
        let c = pal(ui.ctx());
        if sub == 1 {
            ui.label(RichText::new("Tệp .cube từ máy ảnh hoặc bản chỉnh màu của riêng bạn.").color(c.dim));
            if wide(ui, true, "Chọn tệp .cube") {
                self.pick_lut(self.visual_selection());
            }
            ui.label(RichText::new("Áp dụng cho clip đã chọn. Nếu chưa chọn, sẽ tạo lớp điều chỉnh.").color(c.dim).small());
            return;
        }
        if let Some(id) = self.visual_selection()
            && ui.button(format!("{} Chỉnh màu clip đã chọn", ic::SLIDERS_HORIZONTAL)).clicked()
        {
            self.selection = vec![id];
            self.side = super::Side::Color;
            self.sheet = Some(super::Sheet::Clip);
        }
        ui.label(RichText::new("Lớp điều chỉnh thay đổi màu sắc của mọi hình ảnh bên dưới trong suốt thời gian lớp hiển thị trên timeline.").color(c.dim));
        if wide(ui, true, "Thêm lớp điều chỉnh") {
            let v = self.run(Command::AddAdjustment { start: secs(self.titik_isi()), duration: 5.0, set: Default::default() });
            self.selection = v.and_then(|v| v["clip"].as_u64()).into_iter().collect();
            self.side = super::Side::Color;
        }
    }
    /// Pilih LUT untuk klip, atau untuk lapisan baru.
    pub(crate) fn pick_lut(&mut self, clip: Option<u64>) {
        self.ask(Want::Lut(clip));
    }
    pub(crate) fn use_lut(&mut self, f: std::path::PathBuf, clip: Option<u64>) {
        if let Err(e) = std::fs::read_to_string(&f).map_err(anyhow::Error::from).and_then(|s| crate::compositor::Lut3d::parse(&s)) {
            return self.fail(format!("{e:#}"));
        }
        let set = ClipPatch { lut: Some(Some(Lut { path: f.to_string_lossy().into_owned(), amount: 1.0 })), ..Default::default() };
        match clip {
            Some(clip) => self.run(Command::SetClip { clip, set }),
            None => self.run(Command::AddAdjustment { start: secs(self.titik_isi()), duration: 5.0, set: Box::new(set) }),
        };
    }

    fn audio_tab(&mut self, ui: &mut egui::Ui, sub: usize) {
        let c = pal(ui.ctx());
        match sub {
            0 => self.media_tab(ui, 3),
            1 => self.music_library(ui),
            2 => self.sfx_library(ui),
            3 => self.sound_online(ui),
            5 => self.record_tab(ui),
            7 => self.copyright(ui),
            4 => self.tab_bicara(ui),
            _ => {
                ui.label(RichText::new("Tìm nhịp nhạc rồi cắt video theo nhịp. Bạn cũng có thể tự đặt dấu bằng phím M.").color(c.dim));
                let music = self.selection.iter().copied().find(|id| self.p.clip(*id).and_then(|c| c.media_id()).and_then(|m| self.p.media(m)).is_some_and(|m| m.has_audio)).or_else(|| self.p.tracks.iter().filter(|t| t.kind == TrackKind::Audio).flat_map(|t| &t.clips).next().map(|c| c.id));
                if wide(ui, music.is_some(), "Tìm nhịp") {
                    self.find_beats(music.unwrap());
                }
                let marks = !self.p.markers.is_empty();
                let main = self.main_track();
                if ui.add_enabled(marks && main.is_some(), egui::Button::new("Cắt video theo nhịp")).clicked()
                    && let Some(track) = main
                    && let Some(v) = self.run(Command::CutToBeat { track, min: 0.4 })
                {
                    self.say(format!("{} điểm chuyển clip khớp nhịp", v["on_beat"]));
                }
                if ui.add_enabled(marks, egui::Button::new("Xóa tất cả dấu")).clicked() {
                    self.run(Command::SetMarkers { at: vec![] });
                }
                if marks {
                    ui.label(RichText::new(format!("{} dấu trên timeline", self.p.markers.len())).color(c.dim));
                }
            }
        }
    }
    pub(crate) fn find_beats(&mut self, clip: u64) {
        if let Some(v) = self.run(Command::AddBeats { clip }) {
            self.say(format!("Tìm thấy {} nhịp", v["count"]));
        }
    }
    /// Track video utama: yang paling bawah.
    pub(crate) fn main_track(&self) -> Option<u64> {
        self.p.tracks.iter().find(|t| t.kind == TrackKind::Video).map(|t| t.id)
    }
    /// Baris subtitle untuk dibacakan: (mulai, ruang sampai baris berikutnya, teks).
    pub(super) fn baris_ucapan(&self) -> Vec<(Ticks, Option<Ticks>, String)> {
        let v = self.subtitles();
        v.iter().enumerate().map(|(i, s)| (s.1, v.get(i + 1).map(|n| n.1 - s.1), s.3.clone())).filter(|x| !x.2.trim().is_empty()).collect()
    }

    fn media_tab(&mut self, ui: &mut egui::Ui, sub: usize) {
        let c = pal(ui.ctx());
        if ui.add_sized([ui.available_width(), 34.0], egui::Button::new(bold(format!("{} Nhập", ic::PLUS)).color(c.accent))).on_hover_text("Ctrl+I, hoặc kéo tệp vào cửa sổ").clicked() {
            self.pick_files();
        }
        let p = self.p.clone();
        if p.media.is_empty() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| ui.label(RichText::new("Chưa có media.\nVideo, ảnh và nhạc đã nhập sẽ hiện ở đây.\nTệp gốc không bao giờ bị thay đổi.").color(c.dim)));
            return;
        }
        let mut cmds = vec![];
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            super::theme::reveal(ui);
            let n = (ui.available_width() / 118.0).floor().max(2.0);
            let w = ((ui.available_width() - 4.0 - 8.0 * (n - 1.0)) / n).floor();
            ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP).with_main_wrap(true), |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 10.0);
                for m in p.media.iter().filter(|m| match sub {
                    1 => m.kind == MediaKind::Video,
                    2 => m.kind == MediaKind::Image,
                    3 => m.kind == MediaKind::Audio,
                    _ => true,
                }) {
                    let (r, resp) = ui.allocate_exact_size(vec2(w, w * 0.56 + 22.0), if self.small { Sense::click() } else { Sense::click_and_drag() });
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Media {}", m.name)));
                    let img = Rect::from_min_size(r.min, vec2(w, w * 0.56));
                    let paint = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                    paint.rect_filled(img, 6, c.raised);
                    let a = self.lib.asset(m);
                    let tex = match (&a.proxy, &*a.image.read().unwrap()) {
                        (Some(reel), _) if !reel.is_empty() => {
                            // Seperempat awal video biasanya lebih mewakili daripada frame pertama.
                            let k = (reel.index(m.duration / 4)).min(reel.len() - 1);
                            let k = if reel.done.load(std::sync::atomic::Ordering::Acquire) { k } else { 0 };
                            self.thumb(ui, reel.id, k, || reel.decode(k).ok())
                        }
                        (_, Some(f)) => self.thumb(ui, f.id, 0, || Some(crate::media::Frame::new(f.w, f.h, f.data.clone()))),
                        _ => None,
                    };
                    match tex {
                        Some(t) => {
                            let k = (img.width() / m.width.max(1) as f32).min(img.height() / m.height.max(1) as f32);
                            let q = Rect::from_center_size(img.center(), vec2(m.width as f32 * k, m.height as f32 * k));
                            paint.image(t, q, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        None => {
                            let i = if m.kind == MediaKind::Audio { ic::MUSIC_NOTES } else { ic::HOURGLASS };
                            paint.text(img.center(), Align2::CENTER_CENTER, i, FontId::proportional(26.0), c.dim);
                        }
                    }
                    let lost = a.error.lock().unwrap().is_some() || !a.media.path.is_empty() && self.tl_missing(&a.media.path);
                    if lost {
                        paint.rect_filled(img, 6, Color32::from_black_alpha(150));
                        paint.text(img.center(), Align2::CENTER_CENTER, "Thiếu tệp", FontId::proportional(13.0), Color32::from_rgb(255, 140, 140));
                    }
                    if m.kind != MediaKind::Image {
                        let g = paint.layout_no_wrap(clock(m.duration), FontId::proportional(11.0), Color32::WHITE);
                        let b = Rect::from_min_size(img.right_bottom() - g.size() - vec2(12.0, 8.0), g.size() + vec2(8.0, 4.0));
                        paint.rect_filled(b, 4, Color32::from_black_alpha(170));
                        paint.galley(b.min + vec2(4.0, 2.0), g, Color32::WHITE);
                    }
                    let used = p.clips().any(|x| x.media_id() == Some(m.id));
                    let name: String = if m.name.chars().count() > 17 { m.name.chars().take(16).chain(['…']).collect() } else { m.name.clone() };
                    paint.text(pos2(r.left() + 2.0, r.bottom() - 9.0), Align2::LEFT_CENTER, name, FontId::proportional(12.0), if used { c.text } else { c.dim });
                    if resp.hovered() {
                        paint.rect_stroke(img, 6, Stroke::new(1.5, c.accent), StrokeKind::Inside);
                    }
                    let plus = ui.place(Rect::from_min_size(img.right_top() + vec2(-32.0, 5.0), vec2(27.0, 25.0)), egui::Button::new(RichText::new(ic::PLUS).color(c.on_accent)).fill(c.accent.gamma_multiply(0.95)));
                    plus.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Thêm {}", m.name)));
                    if plus.on_hover_text("Thêm vào timeline").clicked() || resp.double_clicked() {
                        cmds.push(Command::AddClip { media: m.id, track: None, start: None, src_in: None, src_out: None });
                    }
                    if !self.small {
                        resp.dnd_set_drag_payload(m.id);
                    }
                    let info = match m.kind {
                        MediaKind::Audio => m.name.clone(),
                        _ => format!("{}\n{}x{}{}", m.name, m.width, m.height, if m.kind == MediaKind::Video { format!(", {:.4} fps", (m.fps * 100.0).round() / 100.0) } else { String::new() }),
                    };
                    resp.context_menu(|ui| {
                        if ui.button("Thêm vào timeline").clicked() {
                            cmds.push(Command::AddClip { media: m.id, track: None, start: None, src_in: None, src_out: None });
                            ui.close();
                        }
                        if ui.button("Liên kết lại tệp…").clicked() {
                            self.ask(Want::Relink(m.id));
                            ui.close();
                        }
                        if ui.button(RichText::new("Gỡ khỏi dự án").color(c.danger)).on_hover_text("Tệp gốc sẽ không bị xóa").clicked() {
                            cmds.push(Command::RemoveMedia { media: m.id });
                            ui.close();
                        }
                    });
                    resp.on_hover_text(info);
                }
            });
        });
        for x in cmds {
            if let Some(v) = self.run(x)
                && let Some(id) = v["clip"].as_u64()
            {
                self.selection = vec![id];
                if self.p.clips().count() == 1 {
                    self.tl.fit = true;
                }
            }
        }
    }
    /// Cek keberadaan file paling sering sekali per beberapa detik.
    fn tl_missing(&self, path: &str) -> bool {
        use std::collections::HashMap;
        use std::sync::Mutex;
        use std::time::Instant;
        static C: Mutex<Option<HashMap<String, (Instant, bool)>>> = Mutex::new(None);
        let mut g = C.lock().unwrap();
        let m = g.get_or_insert_default();
        match m.get(path) {
            Some((t, v)) if t.elapsed().as_secs() < 4 => *v,
            _ => {
                let v = !std::path::Path::new(path).exists();
                m.insert(path.into(), (Instant::now(), v));
                v
            }
        }
    }

    fn text_tab(&mut self, ui: &mut egui::Ui, sub: usize) {
        let v = self.searched(ui, (0..TEXTS.len()).filter(|i| TEXT_GROUPS.contains(&TEXTS[*i].group)).map(Card::Text), (0..TEXTS.len()).filter(|i| TEXTS[*i].group == TEXT_GROUPS[sub]).map(Card::Text).collect());
        self.placing_grid(ui, if self.small { "Chạm để đặt văn bản tại đầu phát." } else { "Nhấp để đặt văn bản tại đầu phát, hoặc kéo vào timeline." }, &v);
    }

    fn transition_tab(&mut self, ui: &mut egui::Ui, sub: usize) {
        // Transisi menempel di awal klip; pilih klip kedua dari sambungan.
        let cl = self.visual_selection().and_then(|id| self.p.clip(id)).cloned();
        if let Some((cl, t)) = cl.as_ref().and_then(|c| Some((c, c.transition?))) {
            let mut d = secs(t.duration);
            ui.horizontal(|ui| {
                ui.label("Thời lượng");
                ui.spacing_mut().slider_width = (ui.available_width() - 160.0).max(50.0);
                let r = ui.add(egui::Slider::new(&mut d, 0.1..=3.0).fixed_decimals(1).suffix(" giây"));
                if r.changed() {
                    self.run_merged(Command::SetTransition { clip: cl.id, kind: Some(t.kind), duration: Some(d) }, Some(format!("{}-transisi", cl.id)));
                }
                if r.drag_stopped() {
                    self.seal();
                }
                if ui.button("Xóa").on_hover_text("Xóa chuyển cảnh này").clicked() {
                    self.run(Command::SetTransition { clip: cl.id, kind: None, duration: None });
                }
            });
        }
        let hint = if cl.is_some() { "Đặt ở đầu clip đã chọn." } else { if self.small { "Chọn clip thứ hai tại điểm nối, rồi chạm vào chuyển cảnh." } else { "Chọn clip thứ hai tại điểm nối, hoặc kéo chuyển cảnh vào clip đó." } };
        let v = self.searched(ui, TransitionKind::ALL.iter().map(|k| Card::Transition(*k)), TR_GROUPS[sub].1.iter().map(|k| Card::Transition(*k)).collect());
        self.placing_grid(ui, hint, &v);
    }

    pub(crate) fn model_picker(&mut self, ui: &mut egui::Ui) {
        let cur = SPEECH_MODELS.iter().find(|m| m.id == self.settings.whisper_model).unwrap_or(&SPEECH_MODELS[0]);
        let old = (self.settings.whisper_model.clone(), self.settings.language.clone());
        ui.label("Mô hình giọng nói");
        egui::ComboBox::from_id_salt("model-suara").width(ui.available_width() - 10.0).selected_text(cur.label).show_ui(ui, |ui| {
            for m in &SPEECH_MODELS {
                ui.selectable_value(&mut self.settings.whisper_model, m.id.to_string(), m.label);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Ngôn ngữ nói");
            let langs = crate::speech::LANGUAGES;
            let l = langs.iter().find(|l| l.0 == self.settings.language).map_or("Tiếng Việt", |l| l.1);
            egui::ComboBox::from_id_salt("bahasa").selected_text(l).show_ui(ui, |ui| {
                for (id, n) in langs {
                    ui.selectable_value(&mut self.settings.language, id.to_string(), n);
                }
            });
        });
        let c = pal(ui.ctx());
        if crate::tools::speech_model_path(&self.settings.whisper_model).is_none() {
            ui.label(RichText::new(format!("Chưa có mô hình này. Tải một lần {} từ Hugging Face khi dùng lần đầu.", crate::export::human(cur.bytes))).color(c.dim).small());
        }
        if crate::tools::is_tinyasr(&self.settings.whisper_model) {
            ui.label(RichText::new("TinyASR chạy rất nhanh và nhẹ cho hội thoại; khi bóc lời bài hát hoặc dò từ đệm nên chọn Whisper.").color(c.dim).small());
        }
        if old != (self.settings.whisper_model.clone(), self.settings.language.clone()) {
            self.save_settings();
        }
    }

    fn subtitle_tab(&mut self, ui: &mut egui::Ui, sub: usize) {
        match sub {
            0 => self.subtitle_auto(ui),
            1 => self.subtitle_list(ui),
            2 | 3 => {
                let (group, hint) = if sub == 2 { ("Phụ đề", "Kiểu dáng áp dụng cho tất cả phụ đề cùng lúc.") } else { ("Kata", "Từ sáng lên lần lượt theo giọng nói. Áp dụng cho tất cả phụ đề.") };
                let v: Vec<Card> = (0..TEXTS.len()).filter(|i| TEXTS[*i].group == group).map(Card::Subtitle).collect();
                self.placing_grid(ui, hint, &v);
            }
            4 => self.subtitle_translate(ui),
            5 => self.transcript_edit(ui),
            6 => self.lyrics_tab(ui),
            7 => self.clutter_tab(ui),
            _ => self.find_tab(ui),
        }
    }
    fn subtitle_auto(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.label(RichText::new("Phụ đề được tạo ngay trên thiết bị này. Âm thanh không được tải lên đâu cả.").color(c.dim));
        self.model_picker(ui);
        let voiced = |id: &u64| self.p.clip(*id).and_then(|c| c.media_id()).and_then(|m| self.p.media(m)).is_some_and(|m| m.has_audio);
        let sel: Vec<u64> = self.selection.iter().copied().filter(voiced).collect();
        let label: String = if sel.is_empty() { "Tạo phụ đề cho tất cả video".into() } else { format!("Tạo phụ đề cho {} clip đã chọn", sel.len()) };
        let busy = self.want_subtitle.is_some();
        if wide(ui, !busy, &label) {
            self.request_subtitle(sel, true);
        }
        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Đang nghe giọng nói…");
            });
        }
        ui.separator();
        self.caption_files(ui);
    }
    fn subtitle_translate(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        let n = self.subtitles().len();
        ui.label(RichText::new("Được dịch bởi AI bạn kết nối trong thẻ AI Agent. Chỉ văn bản phụ đề được gửi đi sau khi bạn cho phép.").color(c.dim));
        ui.horizontal(|ui| {
            ui.label("Sang ngôn ngữ");
            egui::ComboBox::from_id_salt("bahasa-tujuan").selected_text(&self.translate_to).show_ui(ui, |ui| {
                for l in crate::translate::LANGUAGES {
                    ui.selectable_value(&mut self.translate_to, l.to_string(), l);
                }
            });
        });
        ui.checkbox(&mut self.translate_two, "Hiển thị song ngữ");
        let cl = self.client();
        self.check_provider();
        let ready = self.ready(&cl);
        if wide(ui, n > 0 && ready, "Dịch phụ đề") {
            self.ask_translate = true;
        }
        if n == 0 {
            ui.label(RichText::new("Chưa có phụ đề để dịch.").color(c.dim));
        } else if !ready && ui.button("Kết nối AI").clicked() {
            self.tab = Tab::Agent;
        }
    }
    /// Memotong video dengan mencoret kalimat yang tidak dipakai.
    fn transcript_edit(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.label(RichText::new("Chọn clip có giọng nói. Gạch bỏ câu không dùng, video sẽ tự cắt theo.").color(c.dim));
        let p = self.p.clone();
        let Some((cl, m)) = self.selection.first().and_then(|id| p.clip(*id)).and_then(|c| Some((c, p.media(c.media_id()?).filter(|m| m.has_audio)?))) else {
            ui.label(bold("Chưa chọn clip có âm thanh."));
            return;
        };
        let a = self.lib.asset(m);
        let Some(t) = a.transcript.read().unwrap().clone() else {
            if self.lib.is_running(&a, "transcript") {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Đang nghe giọng nói…");
                });
            } else {
                self.model_picker(ui);
                if wide(ui, true, "Chuyển giọng nói thành văn bản") {
                    crate::speech::transcribe(&self.lib, &a, &self.settings.whisper_model, &self.settings.language);
                }
            }
            return;
        };
        if self.struck.0 != cl.id {
            self.struck = (cl.id, Default::default());
        }
        let lines: Vec<&(Ticks, Ticks, String)> = t.iter().filter(|l| l.1 > cl.src_in && l.0 < cl.src_out).collect();
        let n = self.struck.1.len();
        if wide(ui, n > 0, &format!("Cắt bỏ {n} đoạn đã gạch")) {
            let ranges = lines.iter().filter(|l| self.struck.1.contains(&l.0)).map(|l| (secs(l.0), secs(l.1))).collect();
            if self.run(Command::CutRanges { clip: cl.id, ranges }).is_some() {
                self.struck.1.clear();
                self.say("Đã cắt bỏ các đoạn đã gạch");
            }
            return;
        }
        egui::ScrollArea::vertical().id_salt("naskah").auto_shrink(false).show(ui, |ui| {
            super::theme::reveal(ui);
            for l in lines {
                ui.horizontal(|ui| {
                    let gone = self.struck.1.contains(&l.0);
                    let b = ui.add(egui::Button::new(if gone { ic::ARROW_COUNTER_CLOCKWISE } else { ic::SCISSORS }).fill(Color32::TRANSPARENT));
                    b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} {}", if gone { "Giữ lại" } else { "Gạch bỏ" }, l.2)));
                    if b.clicked() && !self.struck.1.remove(&l.0) {
                        self.struck.1.insert(l.0);
                    }
                    let mut s = RichText::new(&l.2);
                    if gone {
                        s = s.strikethrough().color(c.dim);
                    }
                    if ui.add(egui::Label::new(s).wrap().sense(Sense::click())).clicked() {
                        self.seek(cl.timeline_time(l.0.max(cl.src_in)));
                    }
                });
            }
        });
    }
    fn subtitle_list(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        let mut subs: Vec<(u64, u64, Ticks, Ticks, String)> = self
            .p
            .tracks
            .iter()
            .flat_map(|t| t.clips.iter().map(move |cl| (t.id, cl)))
            .filter_map(|(tid, cl)| cl.text().filter(|tx| tx.subtitle).map(|tx| (cl.id, tid, cl.start, cl.end(), tx.text.clone())))
            .collect();
        subs.sort_by_key(|x| (x.2, x.0));
        if subs.is_empty() {
            ui.label(RichText::new("Chưa có phụ đề. Hãy tạo ở mục Tự động hoặc nhập tệp phụ đề.").color(c.dim));
            self.caption_files(ui);
            return;
        }
        ui.horizontal(|ui| {
            ui.label(bold(format!("{} dòng", subs.len())));
            if ui.button("Đọc").on_hover_text("Chuyển tất cả phụ đề thành giọng đọc").clicked() {
                self.speech.voices.get_or_insert_with(crate::tts::voices);
                if self.speech.voice.is_empty() {
                    self.speech.voice = self.speech.voices.as_ref().and_then(|v| v.first()).map(|v| v.id.clone()).unwrap_or_default();
                }
                let v = self.baris_ucapan();
                self.speak(v);
            }
        });
        ui.label(RichText::new("Enter: tách phụ đề • Shift+Enter: xuống dòng • Backspace đầu dòng: gộp với dòng trước.").color(c.dim).small());
        // Tìm & thay thế hàng loạt trong phụ đề (lưu tạm trong egui để không đụng struct App).
        let fr_id = egui::Id::unique("sub-fr-state");
        let (mut find_s, mut repl_s, mut case_sens): (String, String, bool) = ui.ctx().data(|d| d.get_temp(fr_id)).unwrap_or_default();
        egui::CollapsingHeader::new("Tìm & thay thế").id_salt("sub-fr-box").default_open(false).show(ui, |ui| {
            ui.add(egui::TextEdit::singleline(&mut find_s).hint_text("Từ cần tìm").desired_width(ui.available_width() - 6.0));
            ui.add(egui::TextEdit::singleline(&mut repl_s).hint_text("Thay bằng").desired_width(ui.available_width() - 6.0));
            let (mut total_hits, mut hit_lines) = (0usize, 0usize);
            if !find_s.is_empty() {
                for (_, _, _, _, tx) in &subs {
                    let (_, n) = replace_sub(tx, &find_s, &repl_s, case_sens);
                    if n > 0 {
                        total_hits += n;
                        hit_lines += 1;
                    }
                }
            }
            ui.horizontal(|ui| {
                ui.checkbox(&mut case_sens, "Phân biệt hoa/thường");
                if ui.add_enabled(total_hits > 0, egui::Button::new("Thay tất cả")).clicked() {
                    self.seal();
                    let key = Some(format!("sub-replace-{}", self.editor.lock().unwrap().revision));
                    for (id, _, _, _, tx) in &subs {
                        let (next, n) = replace_sub(tx, &find_s, &repl_s, case_sens);
                        if n > 0 && next != *tx {
                            self.run_merged(Command::SetText { clip: *id, set: TextPatch { text: Some(next), ..Default::default() } }, key.clone());
                        }
                    }
                    self.editor.lock().unwrap().relabel("Thay thế phụ đề");
                    self.seal();
                    self.say(format!("Đã thay thế {total_hits} lần trong {hit_lines} dòng"));
                }
            });
            if !find_s.is_empty() {
                let msg = if total_hits == 0 { "Không tìm thấy kết quả nào.".to_string() } else { format!("Tìm thấy {total_hits} lần trong {hit_lines} dòng.") };
                ui.label(RichText::new(msg).color(c.dim).small());
            }
        });
        ui.ctx().data_mut(|d| d.insert_temp(fr_id, (find_s, repl_s, case_sens)));
        self.caption_files(ui);
        let sel_id = (self.selection.len() == 1).then(|| self.selection[0]).filter(|sid| subs.iter().any(|x| x.0 == *sid));
        let sel_mem = egui::Id::unique("sub-last-sel");
        let last_sel: Option<u64> = ui.ctx().data(|d| d.get_temp::<Option<u64>>(sel_mem)).flatten();
        let need_scroll = sel_id.is_some() && sel_id != last_sel;
        ui.ctx().data_mut(|d| d.insert_temp(sel_mem, sel_id));
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            super::theme::reveal(ui);
            for (idx, &(id, tid, t, end, ref s)) in subs.iter().enumerate() {
                let eid = egui::Id::unique(("sub-edit", id));
                let is_sel = sel_id == Some(id);
                let focused = ui.ctx().memory(|m| m.focused() == Some(eid));
                if focused && let Some(cr) = egui::TextEdit::load_state(ui.ctx(), eid).and_then(|st| st.cursor.char_range()) {
                    let cut = cr.primary.index.0.min(cr.secondary.index.0);
                    let sel_end = cr.primary.index.0.max(cr.secondary.index.0);
                    let plain = ui.input(|i| !i.modifiers.shift && !i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.mac_cmd && !i.modifiers.command);
                    if plain && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        let chars: Vec<char> = s.chars().collect();
                        let left: String = chars[..cut.min(chars.len())].iter().collect();
                        let right: String = chars[sel_end.min(chars.len())..].iter().collect();
                        let (left, right) = (left.trim_end().to_string(), right.trim_start().to_string());
                        let dur = secs(end - t);
                        if !left.is_empty() && !right.is_empty() && dur >= 0.2 {
                            ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                            let (lc, rc) = (left.chars().count(), right.chars().count());
                            let frac = (lc as f64 / (lc + rc) as f64).clamp(0.05, 0.95);
                            let at = (secs(t) + dur * frac).clamp(secs(t) + 0.08, secs(end) - 0.08);
                            self.seal();
                            let key = Some(format!("sub-split-{}", self.editor.lock().unwrap().revision));
                            if let Some(res) = self.run_merged(Command::SplitClip { clip: Some(id), at }, key.clone()) {
                                let new_id = res["new_clips"].as_array().and_then(|a| a.first()).and_then(|x| x.as_u64());
                                self.run_merged(Command::SetText { clip: id, set: TextPatch { text: Some(left), ..Default::default() } }, key.clone());
                                if let Some(nid) = new_id {
                                    self.run_merged(Command::SetText { clip: nid, set: TextPatch { text: Some(right), ..Default::default() } }, key);
                                    self.selection = vec![nid];
                                    self.seek(ticks(at));
                                    let neid = egui::Id::unique(("sub-edit", nid));
                                    ui.ctx().memory_mut(|m| m.request_focus(neid));
                                    let mut st = egui::TextEdit::load_state(ui.ctx(), neid).unwrap_or_default();
                                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(0))));
                                    st.store(ui.ctx(), neid);
                                }
                                self.editor.lock().unwrap().relabel("Tách phụ đề");
                                self.seal();
                                return;
                            }
                        }
                    } else if plain && idx > 0 && cut == 0 && sel_end == 0 && subs[idx - 1].1 == tid && ui.input(|i| i.key_pressed(egui::Key::Backspace)) {
                        ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace));
                        let (prev_id, _, _, prev_end, ref prev_text) = subs[idx - 1];
                        let need_space = !prev_text.is_empty() && !s.is_empty() && !prev_text.ends_with(char::is_whitespace) && !s.starts_with(char::is_whitespace);
                        let join_pos = prev_text.chars().count() + usize::from(need_space);
                        let merged = if need_space { format!("{prev_text} {s}") } else { format!("{prev_text}{s}") };
                        self.seal();
                        let key = Some(format!("sub-merge-{}", self.editor.lock().unwrap().revision));
                        self.run_merged(Command::DeleteClips { clips: vec![id], ripple: false }, key.clone());
                        self.run_merged(Command::TrimClip { clip: prev_id, edge: crate::commands::Edge::End, to: secs(end.max(prev_end)), ripple: false }, key.clone());
                        self.run_merged(Command::SetText { clip: prev_id, set: TextPatch { text: Some(merged), ..Default::default() } }, key);
                        self.editor.lock().unwrap().relabel("Gộp phụ đề");
                        self.seal();
                        self.selection = vec![prev_id];
                        let peid = egui::Id::unique(("sub-edit", prev_id));
                        ui.ctx().memory_mut(|m| m.request_focus(peid));
                        let mut st = egui::TextEdit::load_state(ui.ctx(), peid).unwrap_or_default();
                        st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(join_pos))));
                        st.store(ui.ctx(), peid);
                        return;
                    }
                }
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new(clock(t)).small().color(if is_sel { c.accent } else { c.dim })).frame(false)).clicked() {
                        self.selection = vec![id];
                        self.seek(t);
                    }
                    let mut v = s.clone();
                    let r = ui.add(egui::TextEdit::multiline(&mut v).id(eid).desired_rows(1).desired_width(ui.available_width() - 6.0));
                    if is_sel && need_scroll {
                        r.scroll_to_me(Some(egui::Align::Center));
                    }
                    if r.changed() {
                        self.run_merged(Command::SetText { clip: id, set: TextPatch { text: Some(v), ..Default::default() } }, Some(format!("{id}-isi")));
                    }
                    if r.lost_focus() {
                        self.seal();
                    }
                });
            }
        });
    }

    /// Mulai transkrip yang belum ada; subtitle dipasang setelah semuanya siap.
    pub(crate) fn request_subtitle(&mut self, clips: Vec<u64>, again: bool) {
        let p = self.p.clone();
        let targets = subtitle_media(&p, &clips);
        if targets.is_empty() {
            self.fail("Không có clip có âm thanh trên timeline");
            return;
        }
        for m in targets {
            let a = self.lib.asset(p.media(m).unwrap());
            if again {
                *a.transcript.write().unwrap() = None;
            }
            crate::speech::transcribe(&self.lib, &a, &self.settings.whisper_model, &self.settings.language);
        }
        self.want_subtitle = Some(clips);
    }
    pub(crate) fn pending_subtitle(&mut self) {
        let Some(clips) = self.want_subtitle.clone() else { return };
        let p = self.p.clone();
        let mut ready = true;
        for m in subtitle_media(&p, &clips) {
            let a = self.lib.asset(p.media(m).unwrap());
            if a.transcript.read().unwrap().is_none() {
                ready = false;
                if !self.lib.is_running(&a, "transcript") {
                    // Selesai tanpa hasil: gagal atau dibatalkan.
                    if a.transcript.read().unwrap().is_none() {
                        self.want_subtitle = None;
                        return;
                    }
                }
            }
        }
        if ready {
            self.want_subtitle = None;
            if let Some(v) = self.run(Command::AutoSubtitle { clips, style: Default::default() }) {
                match v["count"].as_u64().unwrap_or(0) {
                    0 => self.fail("Không nghe thấy giọng nói rõ ràng"),
                    n => self.say(format!("Đã thêm {n} dòng phụ đề")),
                }
            }
        }
    }
}

pub(super) fn filter_groups() -> Vec<&'static str> {
    let mut v = vec!["Tất cả"];
    for r in &FILTERS {
        if !v.contains(&r.group) {
            v.push(r.group);
        }
    }
    v
}

fn subtitle_media(p: &Project, clips: &[u64]) -> Vec<u64> {
    let mut v: Vec<u64> = p
        .tracks
        .iter()
        .filter(|t| !t.muted && (t.kind == TrackKind::Video || !clips.is_empty()))
        .flat_map(|t| &t.clips)
        .filter(|c| if clips.is_empty() { !c.muted } else { clips.contains(&c.id) })
        .filter_map(|c| c.media_id())
        .filter(|m| p.media(*m).is_some_and(|m| m.has_audio))
        .collect();
    v.sort();
    v.dedup();
    v
}

pub use crate::takarir::srt;

/// Thay thế chuỗi trong phụ đề (hỗ trợ Unicode tiếng Việt không phân biệt hoa/thường).
fn replace_sub(hay: &str, needle: &str, repl: &str, case_sensitive: bool) -> (String, usize) {
    if needle.is_empty() {
        return (hay.to_string(), 0);
    }
    if case_sensitive {
        let count = hay.matches(needle).count();
        return if count == 0 { (hay.to_string(), 0) } else { (hay.replace(needle, repl), count) };
    }
    let h: Vec<char> = hay.chars().collect();
    let n: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if n.is_empty() {
        return (hay.to_string(), 0);
    }
    let mut out = String::with_capacity(hay.len());
    let (mut i, mut count) = (0usize, 0usize);
    while i < h.len() {
        let mut hi = i;
        let mut ni = 0;
        let mut matched = true;
        while ni < n.len() {
            if hi >= h.len() {
                matched = false;
                break;
            }
            let lc: Vec<char> = h[hi].to_lowercase().collect();
            if ni + lc.len() > n.len() || lc.iter().enumerate().any(|(k, c)| n[ni + k] != *c) {
                matched = false;
                break;
            }
            ni += lc.len();
            hi += 1;
        }
        if matched && hi > i {
            out.push_str(repl);
            count += 1;
            i = hi;
        } else {
            out.push(h[i]);
            i += 1;
        }
    }
    (out, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Setiap efek dan transisi harus bisa ditemukan di salah satu kategori, tepat sekali.
    #[test]
    fn semua_kartu_punya_kategori() {
        for k in FxKind::ALL {
            assert_eq!(FX_GROUPS[1..].iter().filter(|g| g.1.contains(k)).count(), 1, "{k:?}");
        }
        for k in TransitionKind::ALL {
            assert_eq!(TR_GROUPS[1..].iter().filter(|g| g.1.contains(k)).count(), 1, "{k:?}");
        }
        assert!(TEXTS.iter().filter(|t| TEXT_GROUPS.contains(&t.group)).count() >= 200);
        for (i, t) in TEXTS.iter().enumerate() {
            assert!(TEXTS[..i].iter().all(|x| x.name != t.name), "{}", t.name);
        }
        for (i, r) in FILTERS.iter().enumerate() {
            assert!(FILTERS[..i].iter().all(|x| x.id != r.id && x.label != r.label), "{}", r.label);
        }
    }
}
