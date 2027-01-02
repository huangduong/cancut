//! Kursor Agent AI: menunjukkan langkah yang sedang dikerjakan di timeline dan panel.
//! Digambar di dalam CanCut; mouse pengguna tidak pernah digerakkan.
use super::ponsel::Sheet;
use super::theme::{bold, icon_btn, pal};
use super::{App, Side, Tab};
use crate::agent::{Laju, Langkah, Phase};
use crate::model::*;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Shape, Stroke, pos2, vec2};
use egui_phosphor::regular as ic;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;

/// Bagian dari satu langkah: sampai di klip, mulai ke panel, sampai di panel.
const DI_KLIP: f32 = 0.35;
const KE_PANEL: f32 = 0.5;
const DI_PANEL: f32 = 0.8;

#[derive(Default)]
pub(crate) struct Kursor {
    /// Nomor dan kemajuan langkah pada frame sebelumnya.
    lalu: Option<(usize, f32)>,
    /// Tempat kursor saat langkah ini dimulai.
    dari: Option<Pos2>,
    di: Option<Pos2>,
    /// Tempat terakhir di klip; dari sini kursor berangkat ke panel.
    singgah: Option<Pos2>,
    keterangan: String,
    /// Sejak kapan tidak ada langkah; kursor memudar.
    sejak: Option<Instant>,
}

fn id_letak(k: &str) -> egui::Id {
    egui::Id::unique(("letak-agent", k))
}
fn id_tuju() -> egui::Id {
    egui::Id::unique("tuju-agent")
}
/// Catat tempat sebuah bagian layar pada frame ini.
pub(super) fn catat(ctx: &egui::Context, k: &str, r: Rect) {
    let n = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(id_letak(k), (n, r)));
}
fn cari(ctx: &egui::Context, k: &str) -> Option<Rect> {
    let n = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, Rect)>(id_letak(k))).filter(|x| x.0 + 1 >= n && x.1.is_positive()).map(|x| x.1)
}
/// Bagian yang mungkin ditunjuk kursor. Yang sedang dituju digulir sampai terlihat.
pub(super) fn letak(ui: &egui::Ui, k: &str, r: Rect) {
    let Some(tuju) = ui.ctx().data(|d| d.get_temp::<Vec<String>>(id_tuju())) else { return };
    if tuju.iter().any(|t| t == k) {
        if !ui.clip_rect().contains_rect(r) {
            ui.scroll_to_rect(r, None);
        }
        catat(ui.ctx(), k, r.intersect(ui.clip_rect()));
    }
}

/// Panel dan slider untuk satu properti: (bagian, halaman, nama slider).
fn tempat(k: &str) -> Option<(Side, usize, &'static str)> {
    use Side::*;
    Some(match k {
        "volume" => (Audio, 0, "Âm lượng"),
        "fade_in" => (Audio, 0, "Mờ vào"),
        "fade_out" => (Audio, 0, "Mờ ra"),
        "muted" | "denoise_audio" => (Audio, 0, ""),
        "sound" => (Audio, 1, ""),
        "speed" => (Speed, 0, "Tốc độ"),
        "speed_ramp" | "keep_pitch" => (Speed, 0, ""),
        "x" => (Picture, 0, "Vị trí X"),
        "y" => (Picture, 0, "Vị trí Y"),
        "scale" => (Picture, 0, "Tỉ lệ"),
        "rotation" => (Picture, 0, "Xoay"),
        "opacity" => (Picture, 0, "Độ mờ"),
        "video_fade_in" => (Picture, 0, "Mờ vào"),
        "video_fade_out" => (Picture, 0, "Mờ ra"),
        "stabilize" => (Picture, 0, "Cường độ"),
        "motion_blur" => (Picture, 0, "Độ mờ"),
        "denoise_video" => (Picture, 0, "Giảm nhiễu"),
        "remove_bg" | "chroma" | "cutout" | "bg_blur" => (Picture, 1, ""),
        "mask" => (Picture, 2, ""),
        "skin" | "skin_bright" | "skin_tone" => (Picture, 3, ""),
        "figure" => (Picture, 4, ""),
        // Teks
        "size" => (Picture, 0, "Kích thước"),
        "spacing" => (Picture, 0, "Khoảng cách chữ"),
        "outline" => (Picture, 0, "Viền"),
        "background_opacity" => (Picture, 0, "Độ đậm"),
        "color.exposure" | "exposure" => (Color, 0, "Độ phơi sáng"),
        "color.brightness" | "brightness" => (Color, 0, "Độ sáng"),
        "color.contrast" | "contrast" => (Color, 0, "Độ tương phản"),
        "color.saturation" | "saturation" => (Color, 0, "Độ bão hòa"),
        "color.temperature" | "temperature" => (Color, 0, "Nhiệt độ màu"),
        "color.tint" | "tint" => (Color, 0, "Sắc độ"),
        "color.hue" | "hue" => (Color, 0, "Tông màu"),
        "color.brilliance" => (Color, 0, "Độ rực rỡ"),
        "color.highlights" => (Color, 0, "Vùng sáng"),
        "color.shadows" => (Color, 0, "Vùng tối"),
        "color.sharpen" => (Color, 0, "Độ sắc nét"),
        "color.vignette" => (Color, 0, "Tối góc"),
        "color.fade" => (Color, 0, "Mờ dần"),
        "color.grain" => (Color, 0, "Hạt phim"),
        "color.hdr" => (Color, 0, "HDR thông minh"),
        "filter" | "fx" => (Effects, 0, ""),
        "anim_in" => (Anim, 0, ""),
        "anim_out" => (Anim, 1, ""),
        "anim_loop" => (Anim, 2, ""),
        _ => (Picture, 0, ""),
    })
}
fn panel(l: &Langkah) -> Option<(Side, usize, &'static str)> {
    if l.sasaran.klip.is_empty() {
        return None;
    }
    match l.sasaran.perintah.as_str() {
        "set_clip" | "set_text" | "set_keyframe" | "remove_keyframe" => l.sasaran.kunci.first().and_then(|k| tempat(k)),
        "auto_color" | "match_color" => Some((Side::Color, 0, "")),
        _ => None,
    }
}
fn halus(a: f32, b: f32, t: f32) -> f32 {
    let t = ((t - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl App {
    /// Tempat dan keterangan kursor agent yang sedang terlihat.
    pub fn kursor_agent(&self) -> Option<(Pos2, String)> {
        let k = &self.agent_ui.kursor;
        k.di.filter(|_| k.sejak.is_none()).map(|d| (d, k.keterangan.clone()))
    }
    /// Lembar atau tab Agent AI sedang terbuka.
    fn agent_terlihat(&self) -> bool {
        !self.full && self.tab == Tab::Agent && (!self.small || self.sheet == Some(Sheet::Tools))
    }
    /// Agent mulai bekerja: di HP, lembarnya menyingkir supaya timeline terlihat.
    pub(super) fn agent_mulai(&mut self) {
        self.agent_ui.kursor = Default::default();
        self.agent_ui.buka_lagi = self.small;
        if self.small && self.agent.laju() != Laju::Langsung {
            self.sheet = None;
        }
    }
    /// Pindahkan pilihan, garis putar, dan panel ke langkah yang sedang ditunjukkan.
    pub(super) fn ikuti_agent(&mut self, ctx: &egui::Context) {
        let bekerja = self.agent.phase() == Phase::Working;
        let Some(l) = self.agent.langkah().filter(|_| bekerja && self.agent.laju() != Laju::Langsung) else {
            ctx.data_mut(|d| d.remove::<Vec<String>>(id_tuju()));
            if !bekerja && std::mem::take(&mut self.agent_ui.buka_lagi) && self.small && matches!(self.sheet, None | Some(Sheet::Clip)) {
                (self.tab, self.sheet) = (Tab::Agent, Some(Sheet::Tools));
                self.agent_ui.kursor = Default::default();
            }
            return;
        };
        if !self.agent.jeda.load(Relaxed) {
            ctx.request_repaint();
        }
        let s = &l.sasaran;
        let panel = panel(&l);
        let baru = self.agent_ui.kursor.lalu.is_none_or(|(n, m)| n != l.nomor || l.maju < m);
        self.agent_ui.kursor.lalu = Some((l.nomor, l.maju));
        if baru {
            let k = &mut self.agent_ui.kursor;
            k.dari = k.di;
            (k.singgah, k.sejak) = (None, None);
            k.keterangan = format!("{}/{} {}", l.nomor, l.total, l.nama);
            if let Some((.., n)) = panel
                && !n.is_empty()
            {
                k.keterangan += &format!(" · {n}");
            }
        }
        // Pengguna sedang menekan sesuatu: jangan pindahkan apa pun dari bawah jarinya.
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        if baru {
            self.player.pause();
            let klip: Vec<u64> = s.klip.iter().copied().filter(|c| self.p.clip(*c).is_some()).collect();
            let tepat = matches!(s.perintah.as_str(), "split_clip" | "trim_clip" | "set_keyframe" | "remove_keyframe") || klip.is_empty();
            let t = match klip.first().and_then(|c| self.p.clip(*c)) {
                Some(c) if !tepat => (!(c.start..c.end()).contains(&self.playhead)).then(|| c.start + (c.duration() / 2).min(TPS)),
                _ => s.di,
            };
            if let Some(t) = t {
                self.seek(t);
            }
            if !klip.is_empty() {
                self.selection = klip;
            }
            if let Some((side, page, _)) = panel {
                self.side = side;
                self.page.insert(side, page);
            }
            // Timeline digeser bila tempatnya tidak terlihat.
            if !self.small
                && let Some(r) = cari(ctx, "jalur")
            {
                let at = secs(self.playhead);
                let lebar = (r.width() / self.tl.zoom) as f64;
                if at < self.tl.scroll || at > self.tl.scroll + lebar {
                    self.tl.scroll = (at - lebar * 0.3).max(0.0);
                }
            }
        }
        if self.small && matches!(self.sheet, None | Some(Sheet::Clip)) {
            self.sheet = (panel.is_some() && l.maju > (DI_KLIP + KE_PANEL) / 2.0).then_some(Sheet::Clip);
        }
        let mut tuju = vec!["jalur".to_string(), "panel".into()];
        tuju.extend(s.klip.first().map(|c| format!("klip-{c}")));
        tuju.extend(s.track.map(|t| format!("track-{t}")));
        tuju.extend(panel.map(|p| p.2.to_string()));
        ctx.data_mut(|d| d.insert_temp(id_tuju(), tuju));
    }

    /// Kotak yang dikerjakan di timeline atau pratinjau.
    fn kotak_langkah(&self, ctx: &egui::Context, l: &Langkah) -> Option<Rect> {
        let s = &l.sasaran;
        if s.perintah == "set_canvas" {
            return cari(ctx, "pemutar").map(|r| r.shrink(12.0));
        }
        if let Some(r) = s.klip.first().and_then(|c| cari(ctx, &format!("klip-{c}"))) {
            return Some(r);
        }
        self.kotak_waktu(ctx, l)
    }
    /// Tempat di jalur waktu, untuk klip yang belum ada atau tujuan pemindahan.
    fn kotak_waktu(&self, ctx: &egui::Context, l: &Langkah) -> Option<Rect> {
        let jalur = cari(ctx, "jalur")?;
        let baris = l.sasaran.track.and_then(|t| cari(ctx, &format!("track-{t}"))).unwrap_or(Rect::from_center_size(jalur.center(), vec2(jalur.width(), 40.0)));
        let x = l.sasaran.di.map_or(jalur.left() + 40.0, |t| jalur.left() + ((secs(t) - self.tl.scroll) * self.tl.zoom as f64) as f32);
        let r = Rect::from_min_size(pos2(x, baris.top()), vec2(64.0, baris.height())).intersect(jalur);
        r.is_positive().then_some(r)
    }

    /// Gambar kursor dan bilah langkah di atas semua panel.
    pub(super) fn kursor(&mut self, ctx: &egui::Context) {
        self.bilah_agent(ctx);
        let c = pal(ctx);
        let layar = ctx.content_rect();
        let paint = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("kursor-agent")));
        let langkah = self.agent.langkah().filter(|_| self.agent.laju() != Laju::Langsung && self.agent.phase() == Phase::Working);
        let mut kuat = 1.0;
        if let Some(l) = &langkah {
            let a = self.kotak_langkah(ctx, l);
            let b = match panel(l) {
                Some((.., n)) => cari(ctx, n).or(cari(ctx, "panel").map(|r| Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(r.width() - 16.0, 56.0)))),
                None if matches!(l.sasaran.perintah.as_str(), "move_clip" | "trim_clip") => self.kotak_waktu(ctx, l),
                None => None,
            };
            let k = &mut self.agent_ui.kursor;
            // Pusat klip, atau tepat di waktunya bila klip itu lebih panjang dari layar.
            let titik = |r: Rect| pos2(r.center().x.clamp(layar.left() + 4.0, layar.right() - 4.0), r.center().y);
            let dari = *k.dari.get_or_insert(pos2(layar.center().x, layar.bottom() - 80.0));
            let mut kotak = None;
            k.di = Some(if let Some(b) = b.filter(|_| l.maju >= KE_PANEL) {
                kotak = (l.maju > DI_PANEL * 0.9).then_some(b);
                k.singgah.unwrap_or(dari).lerp(titik(b), halus(KE_PANEL, DI_PANEL, l.maju))
            } else if let Some(a) = a {
                kotak = (l.maju >= DI_KLIP * 0.8).then_some(a);
                *k.singgah.insert(dari.lerp(titik(a), halus(0.0, DI_KLIP, l.maju)))
            } else {
                // Di HP klipnya bisa tertutup lembar pengaturan; kursor menunggu di tempat terakhirnya.
                k.di.unwrap_or(dari)
            });
            k.sejak = None;
            if let Some(r) = kotak {
                let denyut = 1.0 + 3.0 * halus(0.85, 1.0, l.maju);
                paint.rect(r.expand(denyut), 6, c.accent.gamma_multiply(0.12), Stroke::new(2.0, c.accent), egui::StrokeKind::Outside);
            }
        } else if self.agent_ui.kursor.di.is_some() {
            let t = self.agent_ui.kursor.sejak.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
            kuat = 1.0 - t / 0.7;
            if kuat <= 0.0 {
                self.agent_ui.kursor = Default::default();
                return;
            }
            ctx.request_repaint();
        }
        let Some(p) = self.agent_ui.kursor.di else { return };
        let warna = c.accent.gamma_multiply(kuat);
        let tepi = Color32::WHITE.gamma_multiply(kuat);
        // Dua segitiga cembung: isi panah tidak boleh cekung supaya tergambar benar.
        let t = |x: f32, y: f32| p + vec2(x, y);
        for v in [vec![t(0.0, 0.0), t(6.0, 14.5), t(0.0, 20.0)], vec![t(0.0, 0.0), t(14.0, 14.5), t(6.0, 14.5)]] {
            paint.add(Shape::convex_polygon(v, warna, Stroke::NONE));
        }
        paint.add(Shape::closed_line(vec![t(0.0, 0.0), t(14.0, 14.5), t(6.0, 14.5), t(0.0, 20.0)], Stroke::new(1.6, tepi)));
        let g = paint.layout_no_wrap(format!("Agent · {}", self.agent_ui.kursor.keterangan), FontId::proportional(12.0), c.on_accent.gamma_multiply(kuat));
        let ukuran = g.size() + vec2(14.0, 8.0);
        let mut q = p + vec2(16.0, 18.0);
        q.x = q.x.min(layar.right() - ukuran.x - 6.0).max(layar.left() + 6.0);
        if q.y + ukuran.y > layar.bottom() - 6.0 {
            q.y = p.y - ukuran.y - 6.0;
        }
        paint.rect_filled(Rect::from_min_size(q, ukuran), 6, warna);
        paint.galley(q + vec2(7.0, 4.0), g, c.on_accent);
    }

    /// Keterangan langkah dengan Jeda dan Hentikan, saat lembar Agent AI tidak terlihat.
    fn bilah_agent(&mut self, ctx: &egui::Context) {
        if self.agent.phase() != Phase::Working || self.agent_terlihat() {
            return;
        }
        let Some(r) = cari(ctx, "pemutar") else { return };
        let c = pal(ctx);
        let lebar = (r.width() - 16.0).min(400.0);
        egui::Area::new(egui::Id::unique("bilah-agent")).order(egui::Order::Foreground).pivot(Align2::CENTER_TOP).fixed_pos(r.center_top() + vec2(0.0, 8.0)).show(ctx, |ui| {
            egui::Frame::new().fill(c.raised).stroke(Stroke::new(1.0, c.accent)).corner_radius(10).inner_margin(egui::Margin::symmetric(10, 3)).show(ui, |ui| {
                if self.small {
                    super::ponsel::touch(ui);
                }
                ui.set_width(lebar - 22.0);
                self.langkah_agent(ui);
            });
        });
    }
    /// Satu baris: langkah yang sedang dikerjakan, Jeda, dan Hentikan.
    pub(super) fn langkah_agent(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        let jeda = self.agent.jeda.load(Relaxed);
        let teks = match self.agent.langkah() {
            Some(l) => format!("{}/{} {}", l.nomor, l.total, l.nama),
            None if jeda => "Tạm dừng trước bước tiếp theo".into(),
            None => "Agent đang suy nghĩ…".into(),
        };
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_btn(ui, true, ic::STOP, "Dừng agent", "") {
                    self.agent.cancel.store(true, Relaxed);
                }
                if icon_btn(ui, true, if jeda { ic::PLAY } else { ic::PAUSE }, if jeda { "Tiếp tục agent" } else { "Tạm dừng agent" }, "") {
                    self.agent.jeda.store(!jeda, Relaxed);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(RichText::new(if jeda { ic::PAUSE_CIRCLE } else { ic::SPARKLE }).color(c.accent));
                    ui.add(egui::Label::new(bold(teks).size(13.0)).truncate());
                });
            });
        });
    }
}
