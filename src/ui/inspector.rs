//! Panel kanan: pengaturan klip terpilih, atau detail proyek bila tidak ada yang dipilih.
use super::cards::{Card, clip_name};
use super::theme::{Palette, bold, pal, segments, tabs};
use super::{App, Goal, Pick, Side, Tab, clock};
use crate::commands::{ClipPatch, Command, TextPatch};
use crate::derive::Kind;
use crate::look::curve;
use crate::model::*;
use eframe::egui::{self, Color32, RichText, Sense, Stroke, StrokeKind, pos2, vec2};
use egui_phosphor::regular as ic;
use std::ops::RangeInclusive;

/// Baris slider dengan label di kiri. Mengembalikan (berubah, selesai digeser).
pub(super) fn row(ui: &mut egui::Ui, label: &str, v: &mut f32, range: RangeInclusive<f32>, unit: Unit) -> (bool, bool) {
    let mut out = (false, false);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(104.0, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(104.0);
            ui.add(egui::Label::new(label).truncate());
        });
        ui.spacing_mut().slider_width = (ui.available_width() - 74.0).max(50.0);
        let s = egui::Slider::new(v, range);
        let s = match unit {
            Unit::Percent => s.custom_formatter(|v, _| format!("{:.0}%", v * 100.0)).custom_parser(|s| s.trim_end_matches('%').trim().replace(',', ".").parse::<f64>().ok().map(|v| v / 100.0)),
            Unit::Degrees => s.custom_formatter(|v, _| format!("{v:.0}°")).custom_parser(|s| s.trim_end_matches('°').trim().replace(',', ".").parse().ok()),
            Unit::Seconds => s.custom_formatter(|v, _| format!("{v:.1} giây")).custom_parser(|s| s.trim_end_matches("giây").trim().replace(',', ".").parse().ok()),
            Unit::Plain(u) => s.custom_formatter(move |v, _| format!("{v:.0}{u}")).custom_parser(move |s| s.trim_end_matches(u).trim().replace(',', ".").parse().ok()),
            Unit::Times => s.logarithmic(true).custom_formatter(|v, _| format!("{v:.2}x")).custom_parser(|s| s.trim_end_matches('x').trim().replace(',', ".").parse().ok()),
        };
        let r = ui.add(s);
        super::kursor::letak(ui, label, r.rect);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, label));
        out = (r.changed(), r.drag_stopped() || r.lost_focus());
    });
    out
}
#[derive(Clone, Copy)]
pub(super) enum Unit {
    Percent,
    Degrees,
    Seconds,
    Times,
    Plain(&'static str),
}
/// Bagian yang bisa dilipat.
pub(super) fn section(ui: &mut egui::Ui, title: &str, open: bool, f: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(bold(title).size(13.0)).id_salt(title).default_open(open).show_unindented(ui, |ui| {
        f(ui);
        ui.add_space(4.0);
    });
    ui.separator();
}
pub(super) fn note(ui: &mut egui::Ui, s: &str) {
    let c = pal(ui.ctx());
    ui.label(RichText::new(s).color(c.dim).small());
}

/// Pilihan gerak dengan kurva yang ditarik sendiri.
const BEBAS: &str = "Đường cong tự do";
/// Bentuk siap pakai kurva kecepatan.
const RAMPS: [(&str, &[(f64, f64)]); 7] = [
    ("Căn lề", &[(0.0, 1.0), (0.25, 1.0), (0.5, 1.0), (0.75, 1.0), (1.0, 1.0)]),
    ("Montage", &[(0.0, 1.0), (0.15, 5.0), (0.4, 5.0), (0.5, 0.5), (0.6, 0.5), (0.8, 5.0), (1.0, 1.0)]),
    ("Hero", &[(0.0, 1.0), (0.2, 5.0), (0.4, 0.4), (0.6, 0.4), (0.8, 5.0), (1.0, 1.0)]),
    ("Bullet", &[(0.0, 5.0), (0.35, 5.0), (0.45, 0.4), (0.6, 0.4), (0.7, 5.0), (1.0, 5.0)]),
    ("Jump Cut", &[(0.0, 0.7), (0.3, 0.7), (0.42, 6.0), (0.58, 6.0), (0.7, 0.7), (1.0, 0.7)]),
    ("Flash In", &[(0.0, 5.0), (0.3, 5.0), (0.55, 1.0), (0.75, 0.6), (1.0, 0.6)]),
    ("Flash Out", &[(0.0, 0.6), (0.25, 0.6), (0.45, 1.0), (0.7, 5.0), (1.0, 5.0)]),
];

impl App {
    pub(crate) fn inspector(&mut self, ui: &mut egui::Ui) {
        super::kursor::catat(ui.ctx(), "panel", ui.max_rect());
        let c = pal(ui.ctx());
        let p = self.p.clone();
        let Some((t, cl)) = self.selection.first().and_then(|id| p.find(*id)) else {
            self.details(ui);
            return;
        };
        let cl = cl.clone();
        let media = cl.media_id().and_then(|m| p.media(m)).cloned();
        let video = media.as_ref().is_some_and(|m| m.kind == MediaKind::Video) && t.kind == TrackKind::Video;
        let group = matches!(cl.content, Content::Group(_));
        let sound = group || media.as_ref().is_some_and(|m| m.has_audio);
        let text = cl.text();
        let adjust = cl.content == Content::Adjust;
        let timed = group || media.as_ref().is_some_and(|m| m.kind != MediaKind::Image);
        let mut v: Vec<(Side, &str)> = vec![];
        if t.kind != TrackKind::Audio && !adjust {
            v.push((Side::Picture, match text {
                Some(s) if super::cards::is_sticker(s) => "Nhãn dán",
                Some(_) => "Văn bản",
                None if group => "Ghép",
                None if video => "Video",
                None => "Ảnh",
            }));
        }
        if sound {
            v.push((Side::Audio, "Âm thanh"));
        }
        if timed {
            v.push((Side::Speed, "Tốc độ"));
        }
        if t.kind != TrackKind::Audio && !adjust {
            v.push((Side::Anim, "Hoạt ảnh"));
        }
        if t.kind == TrackKind::Video {
            v.push((Side::Color, "Điều chỉnh"));
        }
        if t.kind != TrackKind::Audio {
            v.push((Side::Effects, "Hiệu ứng"));
        }
        if !v.iter().any(|x| x.0 == self.side) {
            self.side = v[0].0;
        }
        tabs(ui, &v, &mut self.side, 12.5);
        if self.mode_warna() && !t.locked {
            return self.warna_hp(ui, &cl);
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(RichText::new(clip_name(&p, &cl)).color(c.dim).small()).truncate()).on_hover_text(format!("{} đến {} · {:.2} giây", clock(cl.start), clock(cl.end()), secs(cl.duration())));
        });
        if self.selection.len() > 1 {
            note(ui, &format!("Đã chọn {} clip. Cài đặt này áp dụng cho clip đầu tiên.", self.selection.len()));
        }
        if t.locked {
            ui.label(RichText::new("Track này đang bị khóa").color(c.dim));
            return;
        }
        let pages: &[&str] = match self.side {
            Side::Picture if group => &["Cơ bản", "Xóa nền", "Mặt nạ"],
            Side::Picture if text.is_none() => &["Cơ bản", "Xóa nền", "Mặt nạ", "Làm đẹp", "Cơ thể"],
            Side::Audio if group => &["Cơ bản"],
            Side::Audio => &["Cơ bản", "Đổi giọng", "Nhạc"],
            Side::Color => &["Cơ bản", "HSL", "Đường cong", "Bánh xe màu"],
            Side::Anim => &["Vào", "Ra", "Lặp lại"],
            _ => &[],
        };
        let mut page = self.page.get(&self.side).copied().unwrap_or(0);
        if pages.len() == 1 {
            page = 0;
        } else if !pages.is_empty() {
            let items: Vec<(usize, &str)> = pages.iter().copied().enumerate().collect();
            page = page.min(items.len() - 1);
            segments(ui, &items, &mut page);
            self.page.insert(self.side, page);
        }
        if self.side == Side::Color {
            self.catatan_lanjutan(ui, &cl);
            self.skop(ui);
        }
        egui::ScrollArea::vertical().id_salt(("atur", self.side, page)).auto_shrink(false).show(ui, |ui| {
            super::theme::reveal(ui);
            ui.set_max_width(ui.available_width() - 6.0);
            match (self.side, page) {
                (Side::Picture, _) if text.is_some() => {
                    self.text_settings(ui, &cl, text.unwrap());
                    ui.separator();
                    self.picture(ui, &cl, true, false);
                }
                (Side::Picture, 0) => self.picture(ui, &cl, false, video),
                (Side::Picture, 1) => self.cutout(ui, &cl, video),
                (Side::Picture, 2) => self.mask(ui, &cl),
                (Side::Picture, 3) => self.retouch(ui, &cl),
                (Side::Picture, _) => self.body(ui, &cl),
                (Side::Audio, 0) => self.audio(ui, &cl, video),
                (Side::Audio, 1) => self.voice(ui, &cl),
                (Side::Audio, _) => self.music(ui, &cl),
                (Side::Speed, _) => self.speed(ui, &cl),
                (Side::Anim, n) => self.anim(ui, &cl, n),
                (Side::Color, 0) => self.color(ui, &cl, media.is_some()),
                (Side::Color, 1) => self.hsl(ui, &cl),
                (Side::Color, 2) => self.curves(ui, &cl, c),
                (Side::Color, _) => self.wheels(ui, &cl, c),
                (Side::Effects, _) => self.effects(ui, &cl),
            }
        });
    }

    /// Detail proyek, tampil saat tidak ada klip yang dipilih.
    fn details(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.label(bold("Chi tiết").size(13.0));
        ui.separator();
        let canvas = |fps, background, background_blur| Command::SetCanvas { ratio: None, follow: None, fps, background, background_blur };
        let line = |ui: &mut egui::Ui, l: &str, f: &mut dyn FnMut(&mut egui::Ui)| {
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(vec2(96.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_width(96.0);
                    ui.label(RichText::new(l).color(c.dim));
                });
                f(ui);
            });
        };
        let p = self.p.clone();
        line(ui, "Tên", &mut |ui| {
            ui.add(egui::Label::new(&p.name).truncate());
        });
        line(ui, "Thời lượng", &mut |ui| {
            ui.label(clock(p.duration()));
        });
        line(ui, "Nội dung", &mut |ui| {
            ui.label(format!("{} media, {} clip", p.media.len(), p.clips().count()));
        });
        line(ui, "Lưu", &mut |ui| {
            ui.label(format!("Tự động, trên {} này", crate::sistem::PERANGKAT));
        });
        line(ui, "Không gian màu", &mut |ui| {
            ui.label("SDR, Rec.709");
        });
        line(ui, "Proxy", &mut |ui| {
            ui.label(if self.settings.proxy { "Bật, khi xuất sẽ dùng tệp gốc" } else { "Tắt, xem trước sắc nét hơn" });
        });
        ui.separator();
        ui.label(RichText::new("Tỉ lệ khung hình").color(c.dim));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            if ui.selectable_label(p.follow, "Gốc").on_hover_text("Theo kích thước clip đầu tiên").clicked() {
                self.set_ratio(None);
            }
            for r in Ratio::ALL {
                if ui.selectable_label(!p.follow && p.ratio == r, r.label()).clicked() {
                    self.set_ratio(Some(r));
                }
            }
        });
        self.ratio_custom(ui);
        line(ui, "FPS dự án", &mut |ui| {
            for f in FPS {
                if ui.selectable_label(p.fps == f, f.to_string()).clicked() {
                    self.run(canvas(Some(f), None, None));
                }
            }
        });
        let mut b = p.background;
        line(ui, "Màu nền", &mut |ui| {
            if ui.color_edit_button_srgb(&mut b).changed() {
                self.run_merged(canvas(None, Some(b), None), Some("latar".into()));
            }
        });
        let mut k = p.background_blur;
        let (ch, end) = row(ui, "Nền mờ", &mut k, 0.0..=1.0, Unit::Percent);
        if ch {
            self.run_merged(canvas(None, None, Some(k)), Some("latar-buram".into()));
        }
        if end {
            self.seal();
        }
        note(ui, "Nền mờ sẽ lấp đầy viền trống bằng hình ảnh của clip chính.");
        ui.separator();
        let mut o = p.outro;
        super::dialogs::pilih_outro(ui, &mut o);
        self.atur_outro(o);
    }

    /// Slider properti dengan tombol keyframe.
    fn prop(&mut self, ui: &mut egui::Ui, cl: &Clip, p: Prop, range: RangeInclusive<f32>, unit: Unit) {
        let c = pal(ui.ctx());
        let at = self.playhead.clamp(cl.start, cl.end());
        let mut v = cl.value(p, at);
        let keys = cl.keys.get(&p);
        let rel = at - cl.start;
        let on = keys.is_some_and(|k| k.iter().any(|k| (k.t - rel).abs() < self.p.frame_ticks() / 2));
        ui.horizontal(|ui| {
            let col = if on { c.accent } else if keys.is_some() { c.text } else { c.dim };
            let b = ui.add(egui::Button::new(RichText::new(ic::DIAMOND).color(col).size(13.0)).frame(false));
            b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Keyframe {}", p.label())));
            if b.on_hover_text(if on { "Xóa keyframe tại đây" } else { "Đặt keyframe tại đầu phát" }).clicked() {
                self.run(if on { Command::RemoveKeyframe { clip: cl.id, prop: p, at: Some(secs(at)) } } else { Command::SetKeyframe { clip: cl.id, prop: p, at: secs(at), value: v, ease: Ease::Smooth, bezier: None } });
            }
            let (ch, end) = row(ui, p.label(), &mut v, range, unit);
            if ch {
                self.set_prop(cl.id, p, v, p.label());
            }
            if end {
                self.seal();
            }
        });
    }
    /// Grafik keyframe: tarik titiknya, dan pilih cara geraknya.
    fn graph(&mut self, ui: &mut egui::Ui, cl: &Clip, props: &[Prop]) {
        let v: Vec<Prop> = props.iter().copied().filter(|p| cl.keys.get(p).is_some_and(|k| !k.is_empty())).collect();
        if v.is_empty() {
            return;
        }
        let c = pal(ui.ctx());
        section(ui, "Biểu đồ keyframe", true, |ui| {
            let id = egui::Id::unique(("grafik", cl.id, v.len() > 1));
            let (mut p, mut i) = ui.data(|d| d.get_temp::<(Prop, usize)>(id)).filter(|x| v.contains(&x.0)).unwrap_or((v[0], 0));
            if v.len() > 1 {
                egui::ComboBox::from_id_salt("grafik-properti").selected_text(p.label()).show_ui(ui, |ui| {
                    for q in &v {
                        ui.selectable_value(&mut p, *q, q.label());
                    }
                });
            }
            let mut keys = cl.keys[&p].clone();
            i = i.min(keys.len() - 1);
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 120.0), Sense::click_and_drag());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, "Biểu đồ keyframe"));
            let paint = ui.painter_at(r);
            paint.rect_filled(r, 6, c.bg);
            let g = r.shrink(12.0);
            let len = cl.duration().max(1);
            // Rentang dibekukan selama titik ditarik supaya grafiknya tidak lari.
            let hold = id.with("rentang");
            let samples: Vec<f32> = (0..=120).map(|k| cl.value(p, cl.start + len * k / 120)).collect();
            let (lo, hi) = samples.iter().chain(keys.iter().map(|k| &k.v)).fold((f32::MAX, f32::MIN), |s, v| (s.0.min(*v), s.1.max(*v)));
            let pad = ((hi - lo) * 0.15).max((p.range().1 - p.range().0).min(2.0) * 0.05);
            let span = (lo - pad, hi + pad);
            let span = if resp.dragged() { ui.data_mut(|d| *d.get_temp_mut_or(hold, span)) } else { ui.data_mut(|d| { d.insert_temp(hold, span); span }) };
            let x = |t: Ticks| g.left() + (t as f64 / len as f64) as f32 * g.width();
            let y = |v: f32| g.bottom() - (v - span.0) / (span.1 - span.0) * g.height();
            let line: Vec<_> = samples.iter().enumerate().map(|(k, v)| pos2(g.left() + k as f32 / 120.0 * g.width(), y(*v))).collect();
            paint.add(egui::Shape::line(line, Stroke::new(2.0, c.accent)));
            let now = self.playhead - cl.start;
            if (0..=len).contains(&now) {
                paint.vline(x(now), g.y_range(), Stroke::new(1.0, c.dim));
            }
            for (k, q) in keys.iter().enumerate() {
                paint.circle(pos2(x(q.t), y(q.v)), if k == i { 6.5 } else { 4.5 }, if k == i { c.accent } else { c.text }, Stroke::new(1.5, c.panel));
            }
            let near = |q: egui::Pos2| (0..keys.len()).min_by(|a, b| pos2(x(keys[*a].t), y(keys[*a].v)).distance(q).total_cmp(&pos2(x(keys[*b].t), y(keys[*b].v)).distance(q))).filter(|k| pos2(x(keys[*k].t), y(keys[*k].v)).distance(q) < 26.0);
            let press = if resp.drag_started() { ui.input(|i| i.pointer.press_origin()) } else if resp.clicked() { resp.interact_pointer_pos() } else { None };
            if let Some(k) = press.and_then(near) {
                i = k;
                if resp.clicked() {
                    self.seek(cl.start + keys[i].t);
                }
            }
            let put = |cl: u64, from: Key, to: Key, start: Ticks| {
                let mut commands = vec![];
                if from.t != to.t {
                    commands.push(Command::RemoveKeyframe { clip: cl, prop: p, at: Some(secs(start + from.t)) });
                }
                commands.push(Command::SetKeyframe { clip: cl, prop: p, at: secs(start + to.t), value: to.v, ease: to.ease, bezier: to.bezier });
                Command::Batch { label: "Sửa keyframe".into(), commands, atomic: true }
            };
            if resp.dragged()
                && let Some(q) = resp.interact_pointer_pos()
            {
                let old = keys[i];
                let fr = self.p.frame_ticks();
                let t = ((q.x - g.left()) / g.width()).clamp(0.0, 1.0) as f64 * len as f64;
                // Urutan titik tidak berubah.
                let (a, b) = (if i == 0 { 0 } else { keys[i - 1].t + fr }, if i + 1 == keys.len() { len } else { keys[i + 1].t - fr });
                let t = if a <= b { (t as Ticks / fr * fr).clamp(a, b) } else { old.t };
                let value = (span.0 + (g.bottom() - q.y) / g.height() * (span.1 - span.0)).clamp(p.range().0, p.range().1);
                keys[i] = Key { t, v: value, ..old };
                self.run_merged(put(cl.id, old, keys[i], cl.start), Some(format!("{}-grafik", cl.id)));
            }
            if resp.drag_stopped() {
                self.seal();
            }
            ui.horizontal(|ui| {
                ui.label("Chuyển động sau điểm");
                let lama = (keys[i].ease, keys[i].bezier);
                let mut e = lama;
                egui::ComboBox::from_id_salt("cara-gerak").width(120.0).selected_text(if e.1.is_some() { BEBAS } else { e.0.label() }).show_ui(ui, |ui| {
                    // Kurva bebas dimulai dari gerak yang sedang dipakai.
                    ui.selectable_value(&mut e, (lama.0, lama.1.or(Some(lama.0.bezier()))), BEBAS);
                    for k in Ease::ALL {
                        ui.selectable_value(&mut e, (*k, None), k.label());
                    }
                });
                if e != lama {
                    keys[i] = Key { ease: e.0, bezier: e.1, ..keys[i] };
                    self.run(put(cl.id, keys[i], keys[i], cl.start));
                }
                if keys.len() > 2 && ui.button("Áp dụng cho tất cả").clicked() {
                    let commands = keys.iter().map(|k| Command::SetKeyframe { clip: cl.id, prop: p, at: secs(cl.start + k.t), value: k.v, ease: e.0, bezier: e.1 }).collect();
                    self.run(Command::Batch { label: "Chuyển động keyframe".into(), commands, atomic: true });
                }
            });
            if let Some(b) = keys[i].bezier {
                if i + 1 < keys.len() {
                    let (baru, selesai) = super::kunci::kurva_bebas(ui, b);
                    if baru.is_some() {
                        self.run_merged(put(cl.id, keys[i], Key { bezier: baru, ..keys[i] }, cl.start), Some(format!("{}-bezier", cl.id)));
                    }
                    if selesai {
                        self.seal();
                    }
                    note(ui, "Tarik dua titiknya. Garis datar = pelan, garis tegak = cepat, di atas kotak = melewati tujuan lalu kembali.");
                } else {
                    note(ui, "Ini titik terakhir. Pilih titik sebelumnya untuk mengatur kurvanya.");
                }
            }
            ui.data_mut(|d| d.insert_temp(id, (p, i)));
        });
    }
    /// Slider biasa untuk satu nilai di `ClipPatch`.
    pub(super) fn value(&mut self, ui: &mut egui::Ui, id: u64, label: &str, mut v: f32, range: RangeInclusive<f32>, unit: Unit, f: impl FnOnce(f32) -> ClipPatch) {
        let (ch, end) = row(ui, label, &mut v, range, unit);
        if ch {
            self.patch(id, f(v), label);
        }
        if end {
            self.seal();
        }
    }

    fn picture(&mut self, ui: &mut egui::Ui, cl: &Clip, text: bool, video: bool) {
        let d = Default::default;
        let asset = cl.media_id().and_then(|m| self.p.media(m)).map(|m| self.lib.asset(m));
        let still = cl.media_id().and_then(|m| self.p.media(m)).is_some_and(|m| m.kind == MediaKind::Image);
        if text || still {
            let mut v = secs(cl.duration()) as f32;
            let max = v.max(15.0);
            let (ch, end) = row(ui, "Thời lượng hiển thị", &mut v, 0.1..=max, Unit::Seconds);
            if ch {
                // Klip sesudahnya di track video ikut bergeser.
                let ripple = self.p.find(cl.id).is_some_and(|(t, _)| t.kind == TrackKind::Video);
                self.run_merged(Command::TrimClip { clip: cl.id, edge: crate::commands::Edge::End, to: secs(cl.start) + v as f64, ripple }, Some(format!("{}-lama", cl.id)));
            }
            if end {
                self.seal();
            }
        }
        section(ui, "Vị trí và kích thước", true, |ui| {
            self.prop(ui, cl, Prop::Scale, 0.05..=4.0, Unit::Percent);
            self.prop(ui, cl, Prop::X, -1.0..=1.0, Unit::Percent);
            self.prop(ui, cl, Prop::Y, -1.0..=1.0, Unit::Percent);
            self.prop(ui, cl, Prop::Rotation, -180.0..=180.0, Unit::Degrees);
            ui.horizontal_wrapped(|ui| {
                if !text && ui.button("Vừa kín khung vẽ").clicked() {
                    let m = cl.media_id().and_then(|m| self.p.media(m)).map_or(1.0, |m| m.width as f32 / m.height.max(1) as f32);
                    let (w, h) = crate::scene::fitted(self.p.ratio.aspect() as f32, m, cl.crop);
                    self.patch(cl.id, ClipPatch { scale: Some(1.0 / w.min(h)), x: Some(0.0), y: Some(0.0), ..d() }, "penuhi");
                    self.seal();
                }
                if ui.button("Đặt lại").clicked() {
                    let commands = Prop::PLACE.iter().map(|p| Command::RemoveKeyframe { clip: cl.id, prop: *p, at: None }).chain([Command::SetClip { clip: cl.id, set: ClipPatch { x: Some(0.0), y: Some(0.0), scale: Some(1.0), rotation: Some(0.0), opacity: Some(1.0), flip_h: Some(false), flip_v: Some(false), crop: Some(Crop::default()), ..d() } }]).collect();
                    self.run(Command::Batch { label: "Đặt lại vị trí".into(), commands, atomic: true });
                }
                if video && ui.button(format!("{} Tự động căn khung", ic::USER_FOCUS)).on_hover_text("Máy quay theo dõi người hoặc đối tượng chuyển động. Hãy chọn tỉ lệ khung vẽ trước, ví dụ 9:16.").clicked() {
                    self.reframe(cl.id);
                }
            });
        });
        section(ui, "Hòa trộn", true, |ui| {
            let mut b = cl.blend;
            ui.horizontal(|ui| {
                ui.label("Chế độ");
                egui::ComboBox::from_id_salt("campuran").width(ui.available_width() - 10.0).selected_text(b.label()).show_ui(ui, |ui| {
                    for k in Blend::ALL {
                        ui.selectable_value(&mut b, *k, k.label());
                    }
                });
            });
            if b != cl.blend {
                self.run(Command::SetClip { clip: cl.id, set: ClipPatch { blend: Some(b), ..d() } });
            }
            self.prop(ui, cl, Prop::Opacity, 0.0..=1.0, Unit::Percent);
        });
        if video {
            section(ui, "Ổn định hình ảnh", false, |ui| {
                ui.horizontal(|ui| {
                    for (l, v) in [("Tắt", 0.0), ("Nhẹ", 0.35), ("Trung tính", 0.65), ("Mạnh", 1.0)] {
                        if ui.selectable_label((cl.stabilize - v).abs() < 0.01, l).clicked() {
                            self.run(Command::SetClip { clip: cl.id, set: ClipPatch { stabilize: Some(v), ..d() } });
                        }
                    }
                });
                self.value(ui, cl.id, "Cường độ", cl.stabilize, 0.0..=1.0, Unit::Percent, |v| ClipPatch { stabilize: Some(v), ..d() });
                if cl.stabilize > 0.0
                    && let Some(a) = &asset
                {
                    crate::analysis::stabilize(&self.lib, a);
                    if a.motion.read().unwrap().is_none() {
                        note(ui, "Đang phân tích chuyển động máy quay…");
                    }
                }
            });
        }
        self.graph(ui, cl, &Prop::PLACE);
        if video || matches!(cl.content, Content::Group(_)) {
            section(ui, "Mờ chuyển động", cl.motion_blur > 0.0, |ui| {
                self.value(ui, cl.id, "Độ mờ", cl.motion_blur, 0.0..=1.0, Unit::Percent, |v| ClipPatch { motion_blur: Some(v), ..d() });
                note(ui, "Hiển thị trên clip được tăng tốc hoặc chuyển động bằng keyframe.");
            });
        }
        if asset.is_some() {
            section(ui, "Ánh sáng", cl.relight.is_some(), |ui| self.light(ui, cl));
        }
        if !text {
            section(ui, "Cải thiện hình ảnh", false, |ui| {
                if ui.button(format!("{} Cải thiện một chạm", ic::MAGIC_WAND)).on_hover_text("Tự động chỉnh màu, giảm nhiễu và tăng nhẹ độ nét").clicked() {
                    let color = ColorAdj { sharpen: 0.25, ..cl.color };
                    let commands = vec![Command::SetClip { clip: cl.id, set: ClipPatch { color: Some(color), denoise_video: Some(if video { 0.35 } else { 0.0 }), ..d() } }, Command::AutoColor { clip: cl.id }];
                    self.run(Command::Batch { label: "Cải thiện hình ảnh".into(), commands, atomic: true });
                }
                self.value(ui, cl.id, "Giảm nhiễu", cl.denoise_video, 0.0..=1.0, Unit::Percent, |v| ClipPatch { denoise_video: Some(v), ..d() });
                if video && ui.button("Khử nhấp nháy").on_hover_text("Làm đều độ sáng dao động do đèn hoặc màn hình. Tạo thành tệp mới.").clicked() {
                    self.derive(cl.id, Kind::Deflicker);
                }
            });
            section(ui, "Cắt khung", false, |ui| {
                let k = cl.crop;
                for (l, v, i) in [("Trái", k.left, 0), ("Phải", k.right, 1), ("Trên", k.top, 2), ("Dưới", k.bottom, 3)] {
                    self.value(ui, cl.id, &format!("Cắt {}", l.to_lowercase()), v, 0.0..=0.9, Unit::Percent, |v| {
                        let mut n = k;
                        *[&mut n.left, &mut n.right, &mut n.top, &mut n.bottom][i] = v;
                        ClipPatch { crop: Some(n), ..d() }
                    });
                }
                if ui.selectable_label(cl.transform.flip_h, format!("{} Lật ngang", ic::FLIP_HORIZONTAL)).clicked() {
                    self.patch(cl.id, ClipPatch { flip_h: Some(!cl.transform.flip_h), ..d() }, "balik");
                    self.seal();
                }
                if ui.selectable_label(cl.transform.flip_v, format!("{} Lật dọc", ic::FLIP_VERTICAL)).clicked() {
                    self.patch(cl.id, ClipPatch { flip_v: Some(!cl.transform.flip_v), ..d() }, "balik-tegak");
                    self.seal();
                }
            });
        }
        section(ui, "Mờ dần hình ảnh", false, |ui| {
            let m = (secs(cl.duration()) as f32).min(10.0);
            self.value(ui, cl.id, "Mờ vào", secs(cl.video_fade_in) as f32, 0.0..=m, Unit::Seconds, |v| ClipPatch { video_fade_in: Some(v as f64), ..d() });
            self.value(ui, cl.id, "Mờ ra", secs(cl.video_fade_out) as f32, 0.0..=m, Unit::Seconds, |v| ClipPatch { video_fade_out: Some(v as f64), ..d() });
        });
        section(ui, "Theo dõi và khóa máy quay", text || !cl.trackers.is_empty(), |ui| {
            if video {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(format!("{} Theo dõi đối tượng", ic::CROSSHAIR)).on_hover_text("Sau đó kéo khung trên cửa sổ xem trước").clicked() {
                        self.into_clip(cl);
                        self.player.pause();
                        self.pick = Pick::Track(cl.id, Goal::Follow);
                    }
                    if ui.button(format!("{} Theo dõi khuôn mặt", ic::SMILEY)).clicked() {
                        self.lock_face(cl, false);
                    }
                });
                for t in &cl.trackers {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} ({:.1} giây)", t.name, t.samples.last().zip(t.samples.first()).map_or(0.0, |(b, a)| secs(b.t - a.t))));
                        if ui.button("Gắn văn bản").on_hover_text("Thêm văn bản đi theo đối tượng này").clicked() {
                            let s = secs(cl.start);
                            if let Some(id) = self.run(Command::AddText { text: "Văn bản".into(), start: s, duration: secs(cl.duration()), track: None, style: TextPatch { size: Some(0.06), ..Default::default() }, x: 0.0, y: 0.0 }).and_then(|v| v["clip"].as_u64()) {
                                self.run(Command::SetClip { clip: id, set: ClipPatch { follow: Some(Some(Follow { clip: cl.id, tracker: t.id })), ..d() } });
                                self.selection = vec![id];
                            }
                        }
                        if ui.button(ic::TRASH).on_hover_text("Xóa bộ theo dõi").clicked() {
                            self.run(Command::RemoveTracker { clip: cl.id, tracker: t.id });
                        }
                    });
                }
            }
            if video {
                ui.separator();
                self.camera(ui, cl);
            }
            // Ikuti objek yang sudah dilacak di klip lain.
            let p = self.p.clone();
            let tr: Vec<(u64, u64, String)> = p.clips().filter(|c| c.id != cl.id).flat_map(|c| c.trackers.iter().map(move |t| (c.id, t.id, t.name.clone()))).collect();
            if !tr.is_empty() {
                let cur = cl.follow.and_then(|f| tr.iter().find(|t| t.1 == f.tracker)).map_or("Không", |t| &t.2);
                ui.horizontal(|ui| {
                    ui.label("Đi theo đối tượng");
                    egui::ComboBox::from_id_salt("ikuti").selected_text(cur).show_ui(ui, |ui| {
                        if ui.selectable_label(cl.follow.is_none(), "Không").clicked() {
                            self.run(Command::SetClip { clip: cl.id, set: ClipPatch { follow: Some(None), ..d() } });
                        }
                        for (c, t, n) in &tr {
                            if ui.selectable_label(cl.follow.is_some_and(|f| f.tracker == *t), n).clicked() {
                                self.run(Command::SetClip { clip: cl.id, set: ClipPatch { follow: Some(Some(Follow { clip: *c, tracker: *t })), ..d() } });
                            }
                        }
                    });
                });
            }
            if text && tr.is_empty() {
                note(ui, "Hãy theo dõi một đối tượng trong clip video trước, sau đó văn bản này có thể đi theo.");
            }
        });
        if text && !cl.text().is_some_and(super::cards::is_sticker) {
            section(ui, "Chuyển văn bản thành giọng nói", false, |ui| {
                let ok = self.pembaca_teks(ui);
                if ui.add_enabled(ok, egui::Button::new(format!("{} Đọc văn bản này", ic::SPEAKER_HIGH))).clicked()
                    && let Some(t) = cl.text()
                {
                    self.speak(vec![(cl.start, None, t.text.clone())]);
                }
            });
        }
    }

    fn cutout(&mut self, ui: &mut egui::Ui, cl: &Clip, video: bool) {
        let c = pal(ui.ctx());
        let d = Default::default;
        if cl.media_id().is_some() {
            let mut b = cl.remove_bg;
            ui.label(bold("Tự động xóa nền"));
            if ui.checkbox(&mut b, "Chỉ giữ lại người").on_hover_text("Xử lý trực tiếp trên thiết bị này. Hiệu quả nhất khi người hiển thị rõ ràng.").changed() {
                self.patch(cl.id, ClipPatch { remove_bg: Some(b), ..d() }, "latar");
                self.seal();
            }
            if cl.remove_bg {
                let mut on = cl.cutout.is_some();
                let mut o = cl.cutout.unwrap_or(Outline { color: [255; 3], width: 0.4 });
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut on, "Đường viền quanh người").changed() {
                        self.run(Command::SetClip { clip: cl.id, set: ClipPatch { cutout: Some(on.then_some(o)), ..d() } });
                    }
                    if cl.cutout.is_some() && ui.color_edit_button_srgb(&mut o.color).changed() {
                        self.patch(cl.id, ClipPatch { cutout: Some(Some(o)), ..d() }, "warna-garis");
                    }
                });
                if cl.cutout.is_some() {
                    self.value(ui, cl.id, "Độ dày viền", o.width, 0.05..=1.0, Unit::Percent, |v| ClipPatch { cutout: Some(Some(Outline { width: v, ..o })), ..d() });
                }
            }
            ui.separator();
            ui.label(bold("Làm mờ nền"));
            self.value(ui, cl.id, "Mờ nền", cl.bg_blur, 0.0..=1.0, Unit::Percent, |v| ClipPatch { bg_blur: Some(v), ..d() });
            if cl.needs_matte()
                && let Some(m) = cl.media_id().and_then(|m| self.p.media(m))
            {
                let a = self.lib.asset(m);
                crate::matte::start(&self.lib, &a);
                if a.matte.read().unwrap().is_none() {
                    note(ui, "Đang tách nền. Video dài sẽ cần thêm thời gian.");
                }
            }
            ui.separator();
            self.cut_brush(ui, cl, video);
            ui.separator();
        }
        ui.label(bold("Chroma key").color(c.text));
        let mut on = cl.chroma.is_some();
        if ui.checkbox(&mut on, "Xóa một màu (phông xanh)").changed() {
            self.run(Command::SetClip { clip: cl.id, set: ClipPatch { chroma: Some(on.then(Chroma::default)), ..d() } });
        }
        if let Some(k) = cl.chroma {
            let mut col = k.color;
            ui.horizontal(|ui| {
                ui.label("Màu sắc");
                if ui.color_edit_button_srgb(&mut col).changed() {
                    self.patch(cl.id, ClipPatch { chroma: Some(Some(Chroma { color: col, ..k })), ..d() }, "warna-kunci");
                }
                if ui.button(format!("{} Lấy mẫu từ ảnh", ic::EYEDROPPER)).clicked() {
                    self.into_clip(cl);
                    self.pick = Pick::Color(cl.id);
                }
            });
            self.value(ui, cl.id, "Cường độ", k.similarity, 0.0..=1.0, Unit::Percent, |v| ClipPatch { chroma: Some(Some(Chroma { similarity: v, ..k })), ..d() });
            self.value(ui, cl.id, "Độ mịn", k.smoothness, 0.0..=1.0, Unit::Percent, |v| ClipPatch { chroma: Some(Some(Chroma { smoothness: v, ..k })), ..d() });
            self.value(ui, cl.id, "Đổ bóng", k.shadow, 0.0..=1.0, Unit::Percent, |v| ClipPatch { chroma: Some(Some(Chroma { shadow: v, ..k })), ..d() });
            self.value(ui, cl.id, "Khử ám màu", k.spill, 0.0..=1.0, Unit::Percent, |v| ClipPatch { chroma: Some(Some(Chroma { spill: v, ..k })), ..d() });
        }
    }

    fn mask(&mut self, ui: &mut egui::Ui, cl: &Clip) {
        let c = pal(ui.ctx());
        let d = Default::default;
        let cur = cl.mask.map(|m| m.shape);
        let w = ((ui.available_width() - 18.0) / 4.0).floor();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (s, l, icon) in [(None, "Không", ic::PROHIBIT), (Some(MaskShape::Linear), "Tách", ic::MINUS), (Some(MaskShape::Mirror), "Dải phim", ic::EQUALS), (Some(MaskShape::Ellipse), "Hình elip", ic::CIRCLE), (Some(MaskShape::Rectangle), "Hình chữ nhật", ic::RECTANGLE), (Some(MaskShape::Heart), "Trái tim", ic::HEART), (Some(MaskShape::Star), "Ngôi sao", ic::STAR)] {
                let on = cur == s;
                let (r, resp) = ui.allocate_exact_size(vec2(w, 54.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, l));
                let hot = on || resp.hovered() || resp.has_focus();
                ui.painter().rect(r, 6, c.raised, if hot { Stroke::new(1.5, c.accent) } else { Stroke::NONE }, StrokeKind::Inside);
                ui.painter().text(r.center() - vec2(0.0, 8.0), egui::Align2::CENTER_CENTER, icon, egui::FontId::proportional(20.0), if hot { c.text } else { c.dim });
                ui.painter().text(pos2(r.center().x, r.bottom() - 11.0), egui::Align2::CENTER_CENTER, l, egui::FontId::proportional(11.0), if hot { c.text } else { c.dim });
                if resp.clicked() && !on {
                    let m = s.map(|shape| Mask { shape, ..cl.mask.unwrap_or_default() });
                    self.run(Command::SetClip { clip: cl.id, set: ClipPatch { mask: Some(m), ..d() } });
                }
            }
        });
        ui.add_space(4.0);
        if let Some(m) = cl.mask {
            let set = |m: Mask| ClipPatch { mask: Some(Some(m)), ..Default::default() };
            self.value(ui, cl.id, "Mặt nạ X", m.x, -0.5..=0.5, Unit::Percent, |v| set(Mask { x: v, ..m }));
            self.value(ui, cl.id, "Mặt nạ Y", m.y, -0.5..=0.5, Unit::Percent, |v| set(Mask { y: v, ..m }));
            if !matches!(m.shape, MaskShape::Linear | MaskShape::Mirror) {
                self.value(ui, cl.id, "Chiều rộng", m.width, 0.02..=1.5, Unit::Percent, |v| set(Mask { width: v, ..m }));
            }
            if m.shape != MaskShape::Linear {
                self.value(ui, cl.id, "Chiều cao", m.height, 0.02..=1.5, Unit::Percent, |v| set(Mask { height: v, ..m }));
            }
            self.value(ui, cl.id, "Xoay mặt nạ", m.rotation, -180.0..=180.0, Unit::Degrees, |v| set(Mask { rotation: v, ..m }));
            self.value(ui, cl.id, "Làm mịn viền", m.feather, 0.0..=0.5, Unit::Percent, |v| set(Mask { feather: v, ..m }));
            let mut inv = m.invert;
            if ui.checkbox(&mut inv, "Đảo ngược mặt nạ").changed() {
                self.run(Command::SetClip { clip: cl.id, set: set(Mask { invert: inv, ..m }) });
            }
        }
    }

    fn text_settings(&mut self, ui: &mut egui::Ui, cl: &Clip, s: &TextStyle) {
        let mut n = s.clone();
        let mut end = false;
        let sticker = super::cards::is_sticker(s);
        if sticker {
            end |= row(ui, "Kích thước", &mut n.size, 0.05..=0.5, Unit::Percent).1;
            ui.horizontal(|ui| {
                ui.label("Màu sắc");
                ui.color_edit_button_srgb(&mut n.color).on_hover_text("Chỉ dành cho nhãn dán hình dạng");
            });
        } else {
        let r = ui.add(egui::TextEdit::multiline(&mut n.text).desired_rows(3).desired_width(f32::INFINITY).hint_text("Nhập văn bản"));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Nội dung văn bản"));
        end |= r.lost_focus();
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("huruf").width(150.0).selected_text(crate::sistem::font(&n.font)).show_ui(ui, |ui| {
                for f in &self.families {
                    ui.selectable_value(&mut n.font, f.clone(), f);
                }
            });
            if ui.button(ic::PLUS).on_hover_text("Thêm phông chữ từ tệp .ttf hoặc .otf").clicked() {
                self.ask(super::Want::Font(Some(cl.id)));
            }
            ui.toggle_value(&mut n.bold, ic::TEXT_B).on_hover_text("Đậm");
            ui.toggle_value(&mut n.italic, ic::TEXT_ITALIC).on_hover_text("Nghiêng");
        });
        end |= row(ui, "Kích thước", &mut n.size, 0.02..=0.4, Unit::Percent).1;
        end |= row(ui, "Khoảng cách chữ", &mut n.spacing, -0.1..=0.6, Unit::Percent).1;
        ui.horizontal(|ui| {
            ui.label("Căn lề");
            for (i, icon, tip) in [(0, ic::TEXT_ALIGN_LEFT, "Trái"), (1, ic::TEXT_ALIGN_CENTER, "Giữa"), (2, ic::TEXT_ALIGN_RIGHT, "Phải")] {
                ui.selectable_value(&mut n.align, i, icon).on_hover_text(tip);
            }
            ui.add_space(10.0);
            ui.label("Màu sắc");
            ui.color_edit_button_srgb(&mut n.color);
        });
        ui.horizontal(|ui| {
            ui.color_edit_button_srgb(&mut n.outline_color);
            end |= row(ui, "Viền", &mut n.outline, 0.0..=0.25, Unit::Percent).1;
        });
        }
        ui.checkbox(&mut n.shadow, "Đổ bóng");
        let extra = |ui: &mut egui::Ui, label: &str, v: &mut Option<[u8; 3]>, first: [u8; 3], tip: &str| {
            ui.horizontal(|ui| {
                let mut on = v.is_some();
                if ui.checkbox(&mut on, label).on_hover_text(tip).changed() {
                    *v = on.then_some(first);
                }
                if let Some(c) = v {
                    ui.color_edit_button_srgb(c);
                }
            });
        };
        if !sticker {
            extra(ui, "Chuyển sắc", &mut n.gradient, [255, 74, 130], "Màu phần dưới của chữ");
        }
        extra(ui, "Phát sáng neon", &mut n.glow, [0, 150, 255], "Ánh sáng xung quanh chữ");
        if !sticker {
            extra(ui, "Làm nổi từ", &mut n.highlight, [64, 224, 208], "Các từ lần lượt sáng lên trong lúc chạy clip");
            if n.highlight.is_some() {
                egui::ComboBox::from_id_salt("cara-sorot").width(170.0).selected_text(n.word.label()).show_ui(ui, |ui| {
                    for k in WordFx::ALL {
                        ui.selectable_value(&mut n.word, *k, k.label());
                    }
                });
            }
            ui.checkbox(&mut n.upper, "Viết hoa toàn bộ");
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut n.background, "Nền chữ");
            if n.background {
                ui.color_edit_button_srgb(&mut n.background_color);
            }
        });
        if !sticker {
            ui.horizontal(|ui| {
                ui.label("Bong bóng");
                egui::ComboBox::from_id_salt("balon").width(170.0).selected_text(n.bubble.map_or("Không dùng bong bóng", Bubble::label)).show_ui(ui, |ui| {
                    ui.selectable_value(&mut n.bubble, None, "Không dùng bong bóng");
                    for k in Bubble::ALL {
                        ui.selectable_value(&mut n.bubble, Some(*k), k.label());
                    }
                });
                if n.bubble.is_some() && !n.background {
                    ui.color_edit_button_srgb(&mut n.background_color).on_hover_text("Màu bong bóng");
                }
            });
        }
        if n.background {
            end |= row(ui, "Độ đậm", &mut n.background_opacity, 0.0..=1.0, Unit::Percent).1;
        }
        if n != *s {
            let same_words = n.text == s.text;
            let mut set = TextPatch::style_of(&n);
            if !same_words {
                set = TextPatch { text: Some(n.text), ..Default::default() };
            }
            self.run_merged(Command::SetText { clip: cl.id, set }, Some(format!("{}-gaya-{same_words}", cl.id)));
        }
        if end {
            self.seal();
        }
        if s.subtitle && ui.button("Áp dụng kiểu này cho tất cả phụ đề").clicked() {
            let set = TextPatch::style_of(s);
            let pos = ClipPatch { x: Some(cl.transform.x), y: Some(cl.transform.y), ..Default::default() };
            let commands = self.p.clips().filter(|c| c.text().is_some_and(|t| t.subtitle)).flat_map(|c| [Command::SetText { clip: c.id, set: set.clone() }, Command::SetClip { clip: c.id, set: pos.clone() }]).collect();
            self.run(Command::Batch { label: "Kiểu phụ đề".into(), commands, atomic: true });
        }
    }

    fn set_sound(&mut self, id: u64, s: Sound, key: &str) {
        self.patch(id, ClipPatch { sound: Some(s), ..Default::default() }, key);
    }
    fn audio(&mut self, ui: &mut egui::Ui, cl: &Clip, video: bool) {
        let d = Default::default;
        let mut m = cl.muted;
        if ui.checkbox(&mut m, "Tắt tiếng clip này").changed() {
            self.patch(cl.id, ClipPatch { muted: Some(m), ..d() }, "bisu");
            self.seal();
        }
        self.prop(ui, cl, Prop::Volume, 0.0..=3.0, Unit::Percent);
        self.graph(ui, cl, &[Prop::Volume]);
        let l = (secs(cl.duration()) as f32).min(15.0);
        self.value(ui, cl.id, "Mờ vào", secs(cl.fade_in) as f32, 0.0..=l, Unit::Seconds, |v| ClipPatch { fade_in: Some(v as f64), ..d() });
        self.value(ui, cl.id, "Mờ ra", secs(cl.fade_out) as f32, 0.0..=l, Unit::Seconds, |v| ClipPatch { fade_out: Some(v as f64), ..d() });
        if cl.media_id().is_none() {
            note(ui, "Âm thanh của từng clip bên trong được chỉnh bằng cách tách clip ghép trước.");
            return;
        }
        ui.separator();
        let mut lv = cl.sound.level;
        if ui.checkbox(&mut lv, "Chuẩn hóa âm lượng").on_hover_text("Đưa âm lượng clip về -14 LUFS, mức chuẩn cho video trực tuyến").changed() {
            self.set_sound(cl.id, Sound { level: lv, ..cl.sound }, "keras");
            self.seal();
        }
        let mut n = cl.denoise_audio;
        if ui.checkbox(&mut n, "Giảm tiếng ồn").on_hover_text("Giảm tiếng rít, tiếng quạt và tiếng ù. Phù hợp cho giọng nói, không nên dùng cho nhạc.").changed() {
            self.patch(cl.id, ClipPatch { denoise_audio: Some(n), ..d() }, "noise");
            self.seal();
        }
        if cl.denoise_audio
            && let Some(m) = cl.media_id().and_then(|m| self.p.media(m))
        {
            let a = self.lib.asset(m);
            crate::audio::denoise(&self.lib, &a);
            if a.clean.read().unwrap().is_none() {
                note(ui, "Đang lọc nhiễu. Tạm thời dùng âm thanh gốc.");
            }
        }
        self.value(ui, cl.id, "Làm trong giọng nói", cl.sound.enhance, 0.0..=1.0, Unit::Percent, |v| ClipPatch { sound: Some(Sound { enhance: v, ..cl.sound }), ..d() });
        ui.horizontal(|ui| {
            ui.label("Giọng hát");
            let mut v = cl.sound.vocals;
            egui::ComboBox::from_id_salt("vokal").selected_text(v.label()).show_ui(ui, |ui| {
                for k in Vocals::ALL {
                    ui.selectable_value(&mut v, *k, k.label());
                }
            });
            if v != cl.sound.vocals {
                self.set_sound(cl.id, Sound { vocals: v, ..cl.sound }, "vokal");
                self.seal();
            }
        })
        .response
        .on_hover_text("Hoạt động với nhạc stereo có giọng hát ở kênh giữa");
        section(ui, "Equalizer", true, |ui| {
            for (i, l) in ["Âm trầm", "Âm trung", "Âm cao"].into_iter().enumerate() {
                self.value(ui, cl.id, l, cl.sound.eq[i], -12.0..=12.0, Unit::Plain(" dB"), |v| {
                    let mut s = cl.sound;
                    s.eq[i] = v;
                    ClipPatch { sound: Some(s), ..d() }
                });
            }
        });
        if ui.button(format!("{} Xóa khoảng lặng", ic::WAVEFORM)).on_hover_text("Cắt các khoảng nghỉ dài hơn 0,6 giây rồi xếp sát lại").clicked()
            && let Some(v) = self.run(Command::RemoveSilence { clip: cl.id, threshold_db: -38.0, min_silence: 0.6, padding: 0.12 })
        {
            match v["cuts"].as_u64().unwrap_or(0) {
                0 => self.say("Không có khoảng nghỉ dài trong clip này"),
                n => self.say(format!("Đã xóa {n} khoảng nghỉ, video ngắn hơn {:.1} giây", v["removed_seconds"].as_f64().unwrap_or(0.0))),
            }
        }
        if video && !cl.muted && ui.button("Tách âm thanh sang track riêng").clicked() {
            self.run(Command::DetachAudio { clip: cl.id });
        }
    }
    fn voice(&mut self, ui: &mut egui::Ui, cl: &Clip) {
        let w = ((ui.available_width() - 12.0) / 3.0).floor();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for k in Voice::ALL {
                if ui.add(egui::Button::new(k.label()).selected(cl.sound.voice == *k).min_size(vec2(w, 40.0))).clicked() {
                    self.set_sound(cl.id, Sound { voice: *k, ..cl.sound }, "suara");
                    self.seal();
                }
            }
        });
        ui.add_space(6.0);
        self.value(ui, cl.id, "Cao độ", cl.sound.pitch, -12.0..=12.0, Unit::Plain(""), |v| ClipPatch { sound: Some(Sound { pitch: v.round(), ..cl.sound }), ..Default::default() });
        note(ui, "Một đơn vị = nửa cung.");
        ui.separator();
        ui.label(bold("Biến giọng nói thành bài hát"));
        note(ui, "Lời nói trong clip này sẽ được hát theo giai điệu kèm nhạc đệm. Tạo trực tiếp trên thiết bị này.");
        ui.horizontal(|ui| {
            let all = crate::musik::Mood::ALL;
            let i = self.sounds.song.min(all.len() - 1);
            egui::ComboBox::from_id_salt("gaya-lagu").width(130.0).selected_text(all[i].label()).show_ui(ui, |ui| {
                for (k, m) in all.iter().enumerate() {
                    ui.selectable_value(&mut self.sounds.song, k, m.label());
                }
            });
            if ui.button(format!("{} Tạo thành bài hát", ic::MICROPHONE_STAGE)).clicked() {
                self.derive(cl.id, Kind::Song(all[self.sounds.song.min(all.len() - 1)]));
            }
        });
    }
    fn music(&mut self, ui: &mut egui::Ui, cl: &Clip) {
        if ui.button(format!("{} Tìm nhịp", ic::METRONOME)).on_hover_text("Đánh dấu nhịp nhạc trên timeline").clicked() {
            self.find_beats(cl.id);
        }
        if ui.button("Giảm nhỏ khi có giọng nói").on_hover_text("Âm lượng clip này tự giảm khi có người nói ở clip khác").clicked()
            && let Some(v) = self.run(Command::Duck { clip: cl.id, level: 0.25 })
        {
            self.say(format!("Đã giảm nhạc ở {} đoạn. Bạn có thể chỉnh lại bằng keyframe âm lượng.", v["parts"]));
        }
        ui.separator();
        ui.label(bold("Đồng bộ với bản ghi âm khác"));
        note(ui, "Dành cho máy quay và máy ghi âm rời: clip này sẽ được dịch chuyển cho khớp âm thanh.");
        let p = self.p.clone();
        for o in p.clips().filter(|o| o.id != cl.id && o.media_id().and_then(|m| p.media(m)).is_some_and(|m| m.has_audio)) {
            let l = clip_name(&p, o);
            if ui.add(egui::Button::new(format!("Đồng bộ với {l}")).truncate()).clicked() && self.run(Command::SyncAudio { clip: cl.id, reference: o.id }).is_some() {
                self.say("Hai bản ghi đã khớp nhau");
            }
        }
    }

    fn speed(&mut self, ui: &mut egui::Ui, cl: &Clip) {
        let c = pal(ui.ctx());
        let d = Default::default;
        let ramp = matches!(cl.speed, Speed::Ramp(_));
        ui.horizontal(|ui| {
            if ui.selectable_label(!ramp, "Cố định").clicked() && ramp {
                self.run(Command::SetClip { clip: cl.id, set: ClipPatch { speed: Some(1.0), ..d() } });
            }
            if ui.selectable_label(ramp, "Đường cong tốc độ").clicked() && !ramp {
                let v = RAMPS[1].1.iter().map(|(p, v)| SpeedPoint { p: *p, v: *v }).collect();
                self.run(Command::SetClip { clip: cl.id, set: ClipPatch { speed_ramp: Some(v), ..d() } });
            }
        });
        match &cl.speed {
            Speed::Constant(v) => {
                self.value(ui, cl.id, "Tốc độ", *v as f32, 0.1..=100.0, Unit::Times, |v| ClipPatch { speed: Some(v as f64), ..d() });
                ui.horizontal_wrapped(|ui| {
                    for v in [0.1, 0.5, 1.0, 1.5, 2.0, 5.0, 10.0, 50.0, 100.0] {
                        if ui.button(format!("{v}x")).clicked() {
                            self.run(Command::SetClip { clip: cl.id, set: ClipPatch { speed: Some(v), ..d() } });
                        }
                    }
                });
            }
            Speed::Ramp(pts) => {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 130.0), Sense::click_and_drag());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, "Đường cong tốc độ"));
                let paint = ui.painter_at(r);
                paint.rect_filled(r, 6, c.bg);
                let g = r.shrink(12.0);
                // Skala logaritmik: 0,1x di bawah, 10x di atas, 1x tepat di tengah.
                let y = |v: f64| g.center().y - (v.log10() as f32) * g.height() / 2.0;
                let v_of = |y: f32| 10f64.powf(((g.center().y - y) / (g.height() / 2.0)) as f64).clamp(MIN_SPEED, MAX_CURVE);
                let x = |p: f64| g.left() + p as f32 * g.width();
                paint.hline(g.x_range(), y(1.0), Stroke::new(1.0, c.line));
                paint.text(pos2(g.left(), y(1.0) - 2.0), egui::Align2::LEFT_BOTTOM, "1x", egui::FontId::proportional(10.0), c.dim);
                let curve: Vec<_> = (0..=80).map(|i| i as f64 / 80.0).map(|p| pos2(x(p), y(cl.speed.value_at(p)))).collect();
                paint.add(egui::Shape::line(curve, Stroke::new(2.0, c.accent)));
                for p in pts {
                    paint.circle(pos2(x(p.p), y(p.v)), 5.0, c.text, Stroke::new(1.5, c.accent));
                }
                let id = resp.id.with("titik");
                if resp.drag_started()
                    && let Some(q) = ui.input(|i| i.pointer.press_origin())
                {
                    let i = (0..pts.len()).min_by(|a, b| (x(pts[*a].p) - q.x).abs().total_cmp(&(x(pts[*b].p) - q.x).abs())).unwrap_or(0);
                    ui.data_mut(|m| m.insert_temp(id, i));
                }
                let put = |v: Vec<SpeedPoint>| Command::SetClip { clip: cl.id, set: ClipPatch { speed_ramp: Some(v), ..d() } };
                let near = |q: egui::Pos2| (0..pts.len()).find(|i| pos2(x(pts[*i].p), y(pts[*i].v)).distance(q) < 14.0);
                // Titik terpilih, untuk tombol hapus di bawah grafik.
                let held = ui.data(|m| m.get_temp::<usize>(id)).filter(|i| *i > 0 && *i + 1 < pts.len());
                if let Some(i) = held {
                    paint.circle_stroke(pos2(x(pts[i].p), y(pts[i].v)), 8.0, Stroke::new(1.5, c.text));
                }
                let add = |at: f64| {
                    let mut n = pts.clone();
                    let i = n.partition_point(|q| q.p < at);
                    n.insert(i, SpeedPoint { p: at, v: cl.speed.value_at(at) });
                    n
                };
                let room = |at: f64| (0.03..=0.97).contains(&at) && pts.len() < 24 && pts.iter().all(|q| (q.p - at).abs() >= 0.03);
                let drop = |i: usize| {
                    let mut n = pts.clone();
                    n.remove(i);
                    n
                };
                if resp.clicked()
                    && let Some(i) = resp.interact_pointer_pos().and_then(near)
                {
                    ui.data_mut(|m| m.insert_temp(id, i));
                }
                if resp.double_clicked()
                    && let Some(q) = resp.interact_pointer_pos()
                {
                    let at = ((q.x - g.left()) / g.width()) as f64;
                    match near(q) {
                        Some(i) if i > 0 && i + 1 < pts.len() => {
                            self.run(put(drop(i)));
                        }
                        None if room(at) => {
                            self.run(put(add(at)));
                        }
                        _ => {}
                    }
                }
                if resp.dragged()
                    && let (Some(q), Some(i)) = (resp.interact_pointer_pos(), ui.data(|m| m.get_temp::<usize>(id)))
                    && i < pts.len()
                {
                    let mut n = pts.clone();
                    n[i].v = v_of(q.y);
                    if i > 0 && i + 1 < n.len() {
                        n[i].p = (((q.x - g.left()) / g.width()) as f64).clamp(n[i - 1].p + 0.03, n[i + 1].p - 0.03);
                    }
                    paint.text(q - vec2(0.0, 12.0), egui::Align2::CENTER_BOTTOM, format!("{:.2}x", n[i].v), egui::FontId::proportional(12.0), c.text);
                    self.patch(cl.id, ClipPatch { speed_ramp: Some(n), ..d() }, "ramp");
                }
                if resp.drag_stopped() {
                    self.seal();
                }
                ui.horizontal(|ui| {
                    // Tambah di garis putar, atau di celah terlebar bila di sana sudah ada titik.
                    let now = if (cl.start..cl.end()).contains(&self.playhead) { ((cl.source_time(self.playhead) - cl.src_in) as f64 / cl.src_len()).clamp(0.0, 1.0) } else { 0.5 };
                    let wide = pts.windows(2).max_by(|a, b| (a[1].p - a[0].p).total_cmp(&(b[1].p - b[0].p))).map_or(0.5, |w| (w[0].p + w[1].p) / 2.0);
                    let at = if room(now) { now } else { wide };
                    if ui.add_enabled(room(at), egui::Button::new("Thêm điểm")).clicked() {
                        self.run(put(add(at)));
                    }
                    if ui.add_enabled(held.is_some(), egui::Button::new("Xóa điểm")).clicked()
                        && let Some(i) = held
                    {
                        self.run(put(drop(i)));
                    }
                });
                ui.label(RichText::new("Kéo điểm để đổi tốc độ. Nhấp đúp để thêm hoặc xóa điểm.").color(c.dim).small());
                ui.horizontal_wrapped(|ui| {
                    for (n, v) in RAMPS {
                        if ui.button(n).clicked() {
                            let v = v.iter().map(|(p, v)| SpeedPoint { p: *p, v: *v }).collect();
                            self.run(Command::SetClip { clip: cl.id, set: ClipPatch { speed_ramp: Some(v), ..d() } });
                        }
                    }
                });
            }
        }
        ui.label(format!("Thời lượng clip: {:.2} giây", secs(cl.duration())));
        if let Some(need) = self.smooth_need(cl) {
            if ui.button(format!("{} Làm mượt chuyển động", ic::MAGIC_WAND)).on_hover_text("Tạo khung hình trung gian để chuyển động chậm không bị giật. Xử lý trên thiết bị này và cần thời gian.").clicked() {
                self.derive(cl.id, Kind::Smooth(need));
            }
            ui.label(RichText::new("Ở tốc độ này hình ảnh có thể bị giật.").color(c.dim).small());
        }
        let mut k = cl.keep_pitch;
        if ui.checkbox(&mut k, "Giữ nguyên cao độ").on_hover_text("Giọng nói không bị méo cao hay trầm khi thay đổi tốc độ").changed() {
            self.patch(cl.id, ClipPatch { keep_pitch: Some(k), ..d() }, "nada");
            self.seal();
        }
    }

    fn anim(&mut self, ui: &mut egui::Ui, cl: &Clip, slot: usize) {
        let text = cl.text().is_some();
        let cur = [cl.anim_in, cl.anim_out, cl.anim_loop][slot];
        let set = |a: Option<Anim>| {
            let mut s = ClipPatch::default();
            *[&mut s.anim_in, &mut s.anim_out, &mut s.anim_loop][slot] = Some(a);
            s
        };
        if let Some(a) = cur {
            let max = if slot == 2 { 5.0 } else { (secs(cl.duration()) as f32).clamp(0.2, 5.0) };
            self.value(ui, cl.id, if slot == 2 { "Một vòng" } else { "Thời lượng" }, a.duration, 0.1..=max, Unit::Seconds, |v| set(Some(Anim { duration: v, ..a })));
            if ui.button("Không dùng hoạt ảnh").clicked() {
                self.run(Command::SetClip { clip: cl.id, set: set(None) });
            }
        }
        let v: Vec<Card> = AnimKind::ALL.iter().filter(|k| k.is_loop() == (slot == 2) && (text || **k != AnimKind::Typewriter)).map(|k| Card::Anim(*k, slot as u8, text)).collect();
        let hit = self.card_grid(ui, &v, |k| matches!(k, Card::Anim(k, ..) if cur.is_some_and(|a| a.kind == k)));
        if let Some(k) = hit {
            self.apply_card(k, Some(cl.id), self.playhead);
            // Tampilkan hasilnya langsung.
            let at = if slot == 1 { cl.end() - TPS * 3 / 2 } else { cl.start };
            self.seek(at.max(cl.start));
            if !self.player.playing() {
                self.toggle_play();
            }
        }
    }

    pub(super) fn color(&mut self, ui: &mut egui::Ui, cl: &Clip, media: bool) {
        let d = Default::default;
        let k = cl.color;
        if media {
            ui.horizontal(|ui| {
                if ui.button(format!("{} Tự động", ic::MAGIC_WAND)).on_hover_text("Tự động điều chỉnh độ sáng và cân bằng màu").clicked() {
                    self.run(Command::AutoColor { clip: cl.id });
                }
                let p = self.p.clone();
                let others: Vec<&Clip> = p.tracks.iter().filter(|t| t.kind == TrackKind::Video).flat_map(|t| &t.clips).filter(|o| o.id != cl.id && o.media_id().is_some()).collect();
                ui.add_enabled_ui(!others.is_empty(), |ui| {
                    ui.menu_button("Khớp màu", |ui| {
                        ui.label("Khớp theo clip:");
                        for o in others {
                            if ui.button(format!("{} ({})", clip_name(&p, o), clock(o.start))).clicked() {
                                self.run(Command::MatchColor { clip: cl.id, reference: o.id });
                                ui.close();
                            }
                        }
                    });
                });
            });
        }
        if let Some(f) = &cl.filter {
            let f = f.clone();
            self.value(ui, cl.id, &format!("Bộ lọc {}", crate::look::recipe(&f.name).map_or("", |r| r.label)), f.amount, 0.0..=1.0, Unit::Percent, |v| ClipPatch { filter: Some(Some(Filter { amount: v, ..f })), ..d() });
        }
        section(ui, "Màu sắc", true, |ui| {
            for q in [Prop::Temperature, Prop::Tint, Prop::Hue, Prop::Saturation] {
                self.prop(ui, cl, q, -1.0..=1.0, Unit::Percent);
            }
        });
        section(ui, "Vùng sáng", true, |ui| {
            for q in [Prop::Exposure, Prop::Brightness, Prop::Contrast] {
                // Layar Warna punya kontras sendiri dengan pivot; yang lama hanya tampil bila sudah dipakai.
                if q == Prop::Contrast && self.mode_warna() && k.contrast == 0.0 && !cl.keys.contains_key(&q) {
                    continue;
                }
                self.prop(ui, cl, q, -1.0..=1.0, Unit::Percent);
            }
            self.value(ui, cl.id, "Độ rực rỡ", k.brilliance, -1.0..=1.0, Unit::Percent, |v| ClipPatch { color: Some(ColorAdj { brilliance: v, ..k }), ..d() });
            self.value(ui, cl.id, "Vùng sáng", k.highlights, -1.0..=1.0, Unit::Percent, |v| ClipPatch { color: Some(ColorAdj { highlights: v, ..k }), ..d() });
            self.value(ui, cl.id, "Vùng tối", k.shadows, -1.0..=1.0, Unit::Percent, |v| ClipPatch { color: Some(ColorAdj { shadows: v, ..k }), ..d() });
            self.value(ui, cl.id, "HDR thông minh", k.hdr, 0.0..=1.0, Unit::Percent, |v| ClipPatch { color: Some(ColorAdj { hdr: v, ..k }), ..d() });
        });
        self.graph(ui, cl, &Prop::COLOR);
        section(ui, "Chi tiết hình ảnh", true, |ui| {
            self.value(ui, cl.id, "Độ sắc nét", k.sharpen, -1.0..=1.0, Unit::Percent, |v| ClipPatch { color: Some(ColorAdj { sharpen: v, ..k }), ..d() });
            self.value(ui, cl.id, "Tối góc", k.vignette, -1.0..=1.0, Unit::Percent, |v| ClipPatch { color: Some(ColorAdj { vignette: v, ..k }), ..d() });
            self.value(ui, cl.id, "Mờ dần", k.fade, 0.0..=1.0, Unit::Percent, |v| ClipPatch { color: Some(ColorAdj { fade: v, ..k }), ..d() });
            self.value(ui, cl.id, "Hạt phim", k.grain, 0.0..=1.0, Unit::Percent, |v| ClipPatch { color: Some(ColorAdj { grain: v, ..k }), ..d() });
        });
        section(ui, "LUT", cl.lut.is_some(), |ui| {
            if ui.button(format!("{} Chọn tệp .cube…", ic::FOLDER_OPEN)).clicked() {
                self.pick_lut(Some(cl.id));
            }
            if let Some(l) = &cl.lut {
                ui.label(std::path::Path::new(&l.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                self.value(ui, cl.id, "Cường độ LUT", l.amount, 0.0..=1.0, Unit::Percent, |v| ClipPatch { lut: Some(Some(Lut { path: l.path.clone(), amount: v })), ..d() });
                if ui.button("Gỡ LUT").clicked() {
                    self.run(Command::SetClip { clip: cl.id, set: ClipPatch { lut: Some(None), ..d() } });
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Đặt lại màu").clicked() {
                let commands = Prop::COLOR.iter().map(|p| Command::RemoveKeyframe { clip: cl.id, prop: *p, at: None }).chain([Command::SetClip { clip: cl.id, set: ClipPatch { color: Some(ColorAdj::default()), lut: Some(None), filter: Some(None), grade: Some(None), ..d() } }]).collect();
                self.run(Command::Batch { label: "Đặt lại màu".into(), commands, atomic: true });
            }
            if ui.button("Áp dụng cho tất cả").on_hover_text("Sao chép toàn bộ màu của clip này sang các clip video và ảnh khác").clicked() {
                let set = ClipPatch { color: Some(k), lut: Some(cl.lut.clone()), filter: Some(cl.filter.clone()), grade: Some(cl.grade.clone()), ..d() };
                let commands = self.p.tracks.iter().filter(|t| t.kind == TrackKind::Video && !t.locked).flat_map(|t| &t.clips).filter(|c| c.media_id().is_some()).map(|c| Command::SetClip { clip: c.id, set: set.clone() }).collect();
                self.run(Command::Batch { label: "Màu cho tất cả clip".into(), commands, atomic: true });
            }
        });
    }

    pub(super) fn set_grade(&mut self, id: u64, g: Grade, key: &str) {
        // Di layar Warna, `g` adalah isi node yang dipilih.
        let g = self.ke_node(id, g);
        let key = self.kunci_node(id, key);
        self.patch(id, ClipPatch { grade: Some((!g.is_empty()).then_some(g)), ..Default::default() }, &key);
    }
    pub(super) fn hsl(&mut self, ui: &mut egui::Ui, cl: &Clip) {
        let c = pal(ui.ctx());
        const DOTS: [[u8; 3]; 8] = [[232, 66, 66], [240, 146, 52], [238, 212, 60], [84, 190, 84], [66, 200, 200], [70, 120, 232], [142, 88, 224], [226, 84, 180]];
        let id = ui.scope_id().with("rona");
        let mut i = ui.data(|m| m.get_temp::<usize>(id)).unwrap_or(0);
        let g = cl.grade.clone().unwrap_or_default();
        ui.horizontal(|ui| {
            let w = ui.available_width() / 8.0;
            ui.spacing_mut().item_spacing.x = 0.0;
            for (k, rgb) in DOTS.into_iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, k == i, format!("Sắc độ {}", HUES[k])));
                if k == i || resp.has_focus() {
                    ui.painter().circle_stroke(r.center(), 13.0, Stroke::new(2.0, c.text));
                }
                ui.painter().circle_filled(r.center(), 9.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                if g.hsl[k] != [0.0; 3] {
                    ui.painter().circle_filled(r.center_bottom() - vec2(0.0, 1.0), 1.8, c.accent);
                }
                if resp.on_hover_text(HUES[k]).clicked() {
                    i = k;
                }
            }
        });
        ui.data_mut(|m| m.insert_temp(id, i));
        ui.label(bold(HUES[i]));
        for (j, l) in ["Sắc độ", "Độ bão hòa", "Vùng sáng"].into_iter().enumerate() {
            let mut v = g.hsl[i][j];
            let (ch, end) = row(ui, l, &mut v, -1.0..=1.0, Unit::Percent);
            if ch {
                let mut n = g.clone();
                n.hsl[i][j] = v;
                self.set_grade(cl.id, n, &format!("hsl{i}{j}"));
            }
            if end {
                self.seal();
            }
        }
        if ui.button("Đặt lại HSL").clicked() {
            self.set_grade(cl.id, Grade { hsl: Default::default(), ..g }, "hsl-ulang");
            self.seal();
        }
    }
    fn curves(&mut self, ui: &mut egui::Ui, cl: &Clip, c: Palette) {
        let id = ui.scope_id().with("saluran");
        let mut i = ui.data(|m| m.get_temp::<usize>(id)).unwrap_or(0);
        segments(ui, &[(0, "Tất cả"), (1, "Đỏ"), (2, "Xanh lá"), (3, "Xanh dương")], &mut i);
        ui.data_mut(|m| m.insert_temp(id, i));
        let g = cl.grade.clone().unwrap_or_default();
        let side = ui.available_width().min(300.0);
        let (r, resp) = ui.allocate_exact_size(vec2(side, side * 0.8), Sense::click_and_drag());
        ui.painter().rect_filled(r, 6, c.raised);
        self.kanvas_kurva(ui, cl, i, r, resp, c);
        note(ui, "Kéo đường cong để thêm điểm. Nhấp đúp vào điểm để xóa.");
        if ui.button("Đặt lại đường cong").clicked() {
            self.set_grade(cl.id, Grade { curves: Default::default(), ..g }, "kurva-ulang");
            self.seal();
        }
    }
    /// Kurva saluran `i` di dalam `r`, bisa ditarik.
    pub(super) fn kanvas_kurva(&mut self, ui: &mut egui::Ui, cl: &Clip, i: usize, r: egui::Rect, resp: egui::Response, c: Palette) {
        let g = cl.grade.clone().unwrap_or_default();
        let mut pts = g.curves[i].clone();
        if pts.is_empty() {
            pts = vec![[0.0, 0.0], [1.0, 1.0]];
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, "Đường cong màu"));
        let paint = ui.painter_at(r);
        let q = r.shrink(10.0);
        for k in 1..4 {
            let t = k as f32 / 4.0;
            paint.hline(q.x_range(), q.top() + q.height() * t, Stroke::new(1.0, c.line));
            paint.vline(q.left() + q.width() * t, q.y_range(), Stroke::new(1.0, c.line));
        }
        let to = |p: [f32; 2]| pos2(q.left() + p[0] * q.width(), q.bottom() - p[1] * q.height());
        let from = |p: egui::Pos2| [((p.x - q.left()) / q.width()).clamp(0.0, 1.0), ((q.bottom() - p.y) / q.height()).clamp(0.0, 1.0)];
        let col = [c.text, Color32::from_rgb(240, 90, 90), Color32::from_rgb(70, 190, 90), Color32::from_rgb(90, 140, 250)][i];
        let line: Vec<_> = (0..=64).map(|k| k as f32 / 64.0).map(|x| to([x, curve(&pts, x)])).collect();
        paint.add(egui::Shape::line(line, Stroke::new(if self.layar_warna() { 1.4 } else { 2.0 }, col)));
        for p in &pts {
            let (r, t) = if self.layar_warna() { (3.2, 1.3) } else if self.small { (6.5, 2.0) } else { (4.5, 2.0) };
            paint.circle(to(*p), r, c.panel, Stroke::new(t, col));
        }
        let held = resp.id.with("titik");
        let mut out = None;
        if resp.drag_started()
            && let Some(o) = ui.input(|i| i.pointer.press_origin())
        {
            let near = (0..pts.len()).filter(|k| to(pts[*k]).distance(o) < 14.0).min_by(|a, b| to(pts[*a]).distance(o).total_cmp(&to(pts[*b]).distance(o)));
            let k = near.unwrap_or_else(|| {
                let p = from(o);
                let k = pts.partition_point(|x| x[0] < p[0]);
                pts.insert(k, p);
                k
            });
            ui.data_mut(|m| m.insert_temp(held, k));
        }
        if resp.dragged()
            && let (Some(o), Some(k)) = (resp.interact_pointer_pos(), ui.data(|m| m.get_temp::<usize>(held)))
            && k < pts.len()
        {
            let mut p = from(o);
            // Urutan titik dijaga, dan titik ujung tetap di tepi.
            let (lo, hi) = (if k == 0 { 0.0 } else { pts[k - 1][0] + 0.02 }, if k + 1 == pts.len() { 1.0 } else { pts[k + 1][0] - 0.02 });
            p[0] = if k == 0 { 0.0 } else if k + 1 == pts.len() { 1.0 } else { p[0].clamp(lo, hi.max(lo)) };
            pts[k] = p;
            out = Some(pts.clone());
        }
        if resp.double_clicked()
            && let Some(o) = resp.interact_pointer_pos()
            && let Some(k) = (1..pts.len().saturating_sub(1)).find(|k| to(pts[*k]).distance(o) < 14.0)
        {
            pts.remove(k);
            out = Some(pts.clone());
        }
        if let Some(v) = out {
            let mut n = g.clone();
            n.curves[i] = v;
            self.set_grade(cl.id, n, &format!("kurva{i}"));
        }
        if resp.drag_stopped() {
            self.seal();
        }
    }
    pub(super) fn wheels(&mut self, ui: &mut egui::Ui, cl: &Clip, c: Palette) {
        let g = cl.grade.clone().unwrap_or_default();
        let d = ((ui.available_width() - 20.0) / 3.0).floor();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for (i, l) in ["Vùng tối", "Trung tính", "Vùng sáng"].into_iter().enumerate() {
                ui.vertical(|ui| {
                    ui.set_width(d);
                    ui.vertical_centered(|ui| ui.label(RichText::new(l).small()));
                    let (r, resp) = ui.allocate_exact_size(vec2(d, d), Sense::click_and_drag());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, format!("Bánh xe {l}")));
                    let (o, k) = (r.center(), d / 2.0 - 2.0);
                    // Lingkaran rona: pucat di tengah, pekat di tepi.
                    let mut m = egui::Mesh::default();
                    m.colored_vertex(o, Color32::from_gray(150));
                    for s in 0..=48 {
                        let a = s as f32 / 48.0 * std::f32::consts::TAU;
                        let rgb = crate::look::wheel(a.cos(), a.sin()).map(|v| ((0.5 + v * 0.55).clamp(0.0, 1.0) * 255.0) as u8);
                        m.colored_vertex(o + vec2(a.cos(), -a.sin()) * k, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                        if s > 0 {
                            m.add_triangle(0, s, s + 1);
                        }
                    }
                    ui.painter().add(egui::Shape::mesh(m));
                    ui.painter().circle_stroke(o, k, Stroke::new(1.5, c.line));
                    let w = g.wheels[i];
                    ui.painter().circle(o + vec2(w[0], -w[1]) * k, 5.0, Color32::WHITE, Stroke::new(1.5, Color32::BLACK));
                    if resp.double_clicked() {
                        let mut n = g.clone();
                        n.wheels[i] = [0.0, 0.0, w[2]];
                        self.set_grade(cl.id, n, &format!("roda{i}"));
                        self.seal();
                    } else if resp.dragged()
                        && let Some(q) = resp.interact_pointer_pos()
                    {
                        let mut v = (q - o) / k;
                        if v.length() > 1.0 {
                            v = v.normalized();
                        }
                        let mut n = g.clone();
                        n.wheels[i] = [v.x, -v.y, w[2]];
                        self.set_grade(cl.id, n, &format!("roda{i}"));
                    }
                    if resp.drag_stopped() {
                        self.seal();
                    }
                });
            }
        });
        ui.label(RichText::new("Độ sáng từng vùng").color(c.dim));
        for (i, l) in ["Vùng tối", "Vùng trung", "Vùng sáng"].into_iter().enumerate() {
            let mut v = g.wheels[i][2];
            let (ch, end) = row(ui, l, &mut v, -1.0..=1.0, Unit::Percent);
            if ch {
                let mut n = g.clone();
                n.wheels[i][2] = v;
                self.set_grade(cl.id, n, &format!("roda-terang{i}"));
            }
            if end {
                self.seal();
            }
        }
        note(ui, "Kéo điểm về hướng màu muốn chỉnh. Nhấp đúp để đưa về giữa.");
        if ui.button("Đặt lại bánh xe màu").clicked() {
            self.set_grade(cl.id, Grade { wheels: Default::default(), ..g }, "roda-ulang");
            self.seal();
        }
    }

    pub(super) fn effects(&mut self, ui: &mut egui::Ui, cl: &Clip) {
        let c = pal(ui.ctx());
        if cl.fx.is_empty() {
            ui.label(RichText::new("Chưa có hiệu ứng nào trên clip này.").color(c.dim));
        }
        for (i, f) in cl.fx.iter().enumerate() {
            let put = |f: Option<Fx>| {
                let mut v = cl.fx.clone();
                match f {
                    Some(f) => v[i] = f,
                    None => {
                        v.remove(i);
                    }
                }
                ClipPatch { fx: Some(v), ..Default::default() }
            };
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.label(bold(f.kind.label()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if super::theme::icon_btn(ui, true, ic::TRASH, &format!("Xóa hiệu ứng {}", f.kind.label()), "") {
                            self.run(Command::SetClip { clip: cl.id, set: put(None) });
                        }
                    });
                });
                self.value(ui, cl.id, "Cường độ hiệu ứng", f.amount, 0.0..=1.0, Unit::Percent, |v| put(Some(Fx { amount: v, ..*f })));
                self.value(ui, cl.id, "Tốc độ hiệu ứng", f.speed, 0.0..=4.0, Unit::Percent, |v| put(Some(Fx { speed: v, ..*f })));
            });
            ui.separator();
        }
        if cl.fx.len() < MAX_FX && ui.button(format!("{} Thêm hiệu ứng", ic::PLUS)).clicked() {
            self.tab = Tab::Effect;
            self.warna.pengaturan = false;
        }
    }
}
