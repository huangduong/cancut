//! Tombol "Tempel" untuk layar sentuh. Papan klip hanya dibaca saat tombol ini diketuk, langsung
//! dimasukkan ke kolom yang sedang diisi, dan isinya tidak pernah disimpan atau dicatat.
use super::theme::pal;
use eframe::egui::{self, Align2, Event, FontId, Rect, pos2, vec2};
use egui_phosphor::regular as ic;

#[derive(Default)]
pub struct Tempel {
    /// Letak tombolnya selama terlihat.
    pub letak: Option<Rect>,
    /// Jari sedang menekan tombol ini.
    tekan: bool,
}
impl Tempel {
    /// Ambil sentuhan di tombol sebelum egui melihatnya, supaya kolom teksnya tetap aktif.
    /// `baca` hanya dipanggil saat tombol selesai diketuk.
    pub fn saring(&mut self, raw: &mut egui::RawInput, baca: impl FnOnce() -> Option<String>) {
        let Some(r) = self.letak else {
            self.tekan = false;
            return;
        };
        let mut ketuk = false;
        raw.events.retain(|e| match e {
            Event::PointerButton { pos, pressed: true, .. } if r.contains(*pos) => {
                self.tekan = true;
                false
            }
            Event::PointerButton { pos, pressed: false, .. } if self.tekan => {
                self.tekan = false;
                ketuk |= r.contains(*pos);
                false
            }
            Event::Touch { pos, .. } => !(self.tekan || r.contains(*pos)),
            _ => true,
        });
        if ketuk && let Some(t) = baca().filter(|t| !t.is_empty()) {
            raw.events.push(Event::Paste(t));
        }
    }

    /// Tampilkan tombolnya di atas papan ketik selama ada kolom teks yang aktif.
    pub fn tampil(&mut self, ctx: &egui::Context) {
        self.letak = None;
        if !ctx.egui_wants_keyboard_input() {
            return;
        }
        let layar = ctx.content_rect();
        let besar = vec2(104.0, 40.0);
        let mut r = Rect::from_min_size(layar.right_bottom() - besar - vec2(10.0, 10.0), besar);
        // Jangan menutupi kolom yang sedang diisi.
        if let Some(k) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).map(|k| k.rect.expand(6.0))
            && k.intersects(r)
        {
            r = r.translate(vec2(0.0, k.top() - r.bottom()));
            if r.top() < layar.top() {
                r = Rect::from_min_size(pos2(r.left(), k.bottom()), besar);
            }
        }
        self.letak = Some(r);
        let c = pal(ctx);
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("tempel")));
        p.rect(r, 20, c.raised, egui::Stroke::new(1.0, c.accent), egui::StrokeKind::Inside);
        let g = p.layout_no_wrap(format!("{} Dán", ic::CLIPBOARD_TEXT), FontId::proportional(14.0), c.text);
        p.galley(Align2::CENTER_CENTER.anchor_size(r.center(), g.size()).min, g, c.text);
    }
}
