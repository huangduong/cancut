//! Bagian tambahan tab Subtitle: impor dan simpan takarir, lirik, kata pengisi, dan pencarian ucapan.
use super::theme::{bold, pal, wide};
use super::{App, Msg, Tab, clock};
use crate::commands::{Command, SubtitleItem, TextPatch};
use crate::model::*;
use crate::takarir::{self, Cut, score};
use eframe::egui::{self, Color32, RichText, Sense};
use egui_phosphor::regular as ic;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub(crate) struct State {
    query: String,
    /// Jeda terpanjang yang dibiarkan (detik).
    gap: f32,
    pauses: bool,
    /// Klip dan bagian yang tidak ikut dibuang.
    spare: (u64, BTreeSet<Ticks>),
    listening: Option<u64>,
}
impl Default for State {
    fn default() -> Self {
        State { query: String::new(), gap: 0.7, pauses: true, spare: Default::default(), listening: None }
    }
}

impl App {
    // ---------- Impor dan simpan ----------

    pub fn use_captions(&mut self, f: PathBuf) {
        let v = match std::fs::read(&f).map_err(anyhow::Error::from).and_then(|b| takarir::read(&takarir::decode(&b))) {
            Ok(v) => v,
            Err(e) => return self.fail(format!("{e:#}")),
        };
        let lyric = f.extension().is_some_and(|e| e.eq_ignore_ascii_case("lrc"));
        let items: Vec<SubtitleItem> = v.into_iter().map(|(a, b, text)| SubtitleItem { start: secs(a), end: secs(b), text }).collect();
        let n = items.len();
        if self.run(Command::AddSubtitles { items, style: if lyric { lyric_style() } else { Default::default() } }).is_some() {
            self.say(format!("Đã nhập {n} dòng phụ đề"));
            (self.tab, self.sheet) = (Tab::Subtitle, self.sheet);
            self.sub.insert(Tab::Subtitle, 1);
        }
    }
    pub(super) fn caption_files(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(format!("{} Nhập SRT, VTT, LRC hoặc TXT…", ic::DOWNLOAD_SIMPLE)).on_hover_text("TXT: mỗi dòng bắt đầu bằng thời gian, ví dụ: 00:05 Xin chào mọi người").clicked() {
                self.ask(super::Want::Captions);
            }
            let any = takarir::count(&self.p) > 0;
            for (l, ext, name, f) in [("Lưu .srt…", "srt", "SubRip", takarir::srt as fn(&Project) -> String), ("Lưu .txt…", "txt", "Văn bản có mốc thời gian", takarir::txt)] {
                if any && ui.button(l).clicked() {
                    self.save_small(&format!("{}.{ext}", self.p.name), name, ext, f(&self.p).as_bytes());
                }
            }
        });
    }

    // ---------- Lirik ----------

    fn voiced(&self) -> Option<(Clip, Media)> {
        let p = &self.p;
        let get = |id: u64| p.clip(id).and_then(|c| Some((c.clone(), p.media(c.media_id()?).filter(|m| m.has_audio)?.clone())));
        self.selection.iter().find_map(|id| get(*id))
    }
    pub(super) fn lyrics_tab(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.label(RichText::new("Lời bài hát sẽ được tự động chép và sáng lên theo nhạc. Mọi xử lý đều diễn ra trên thiết bị này.").color(c.dim));
        self.model_picker(ui);
        let now = self.voiced().or_else(|| self.p.tracks.iter().filter(|t| t.kind == TrackKind::Audio).flat_map(|t| &t.clips).find_map(|c| Some((c.clone(), self.p.media(c.media_id()?).filter(|m| m.has_audio)?.clone()))));
        match &now {
            Some((_, m)) => ui.label(format!("Bài hát: {}", m.name)),
            None => ui.label("Hãy chọn clip bài hát trên timeline trước."),
        };
        let busy = self.naskah.listening.is_some();
        if wide(ui, now.is_some() && !busy, "Tự động tạo lời bài hát")
            && let Some((cl, m)) = now
        {
            let (id, lang, clip, range) = (self.settings.whisper_model.clone(), self.settings.language.clone(), cl.id, (cl.src_in, cl.src_out));
            self.naskah.listening = Some(clip);
            self.background(format!("Đang nghe lời bài hát {}", m.name), move |l, j| crate::speech::lyrics(l, &m, range, &id, &lang, j), move |r| Msg::Lyrics(clip, r));
        }
        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Đang nghe bài hát…");
            });
        }
        ui.label(RichText::new("Kết quả tốt nhất với bài hát có giọng hát rõ và mô hình giọng nói lớn hơn. Hãy kiểm tra lại lời ở mục Danh sách.").color(c.dim).small());
    }
    pub(crate) fn sung(&mut self, clip: u64, r: Result<Vec<(Ticks, Ticks, String)>, String>) {
        self.naskah.listening = None;
        let v = match r {
            Ok(v) => v,
            Err(e) => return self.fail(e),
        };
        let Some(cl) = self.p.clip(clip).cloned() else { return };
        let items: Vec<SubtitleItem> = v.into_iter().map(|(a, b, text)| SubtitleItem { start: secs(cl.timeline_time(cl.src_in + a)), end: secs(cl.timeline_time(cl.src_in + b).min(cl.end())), text }).filter(|i| i.end > i.start).collect();
        let n = items.len();
        if self.run(Command::AddSubtitles { items, style: lyric_style() }).is_some() {
            self.say(format!("Đã thêm {n} dòng lời bài hát"));
        }
    }

    // ---------- Kata pengisi ----------

    pub(super) fn clutter_tab(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        ui.label(RichText::new("Loại bỏ các từ đệm (\"à\", \"ờ\", \"um\", \"uh\") và khoảng lặng khỏi clip nói chuyện. Video cũng được cắt và thu gọn theo.").color(c.dim));
        let Some((cl, m)) = self.voiced() else {
            ui.label(bold("Hãy chọn clip có lời nói trước."));
            return;
        };
        let a = self.lib.asset(&m);
        let Some(w) = a.words.read().unwrap().clone() else {
            if self.lib.is_running(&a, "words") {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Đang nghe từng từ…");
                });
            } else {
                self.model_picker(ui);
                if wide(ui, true, "Tìm từ đệm và khoảng lặng") {
                    crate::speech::words(&self.lib, &a, &self.settings.whisper_model, &self.settings.language);
                }
            }
            return;
        };
        ui.checkbox(&mut self.naskah.pauses, "Bao gồm khoảng lặng");
        if self.naskah.pauses {
            ui.horizontal(|ui| {
                ui.label("Khoảng lặng dài hơn");
                ui.spacing_mut().slider_width = (ui.available_width() - 70.0).max(50.0);
                ui.add(egui::Slider::new(&mut self.naskah.gap, 0.3..=3.0).fixed_decimals(1).suffix(" giây"));
            });
        }
        if self.naskah.spare.0 != cl.id {
            self.naskah.spare = (cl.id, Default::default());
        }
        let pcm = a.pcm.read().unwrap().clone();
        let v: Vec<Cut> = takarir::clutter(&w, pcm.as_deref(), (cl.src_in, cl.src_out), self.naskah.gap as f64).into_iter().filter(|x| self.naskah.pauses || !x.pause).collect();
        if v.is_empty() {
            ui.label("Không có từ đệm hoặc khoảng lặng dài nào trong clip này.");
            return;
        }
        let out: Vec<&Cut> = v.iter().filter(|x| !self.naskah.spare.1.contains(&x.from)).collect();
        let len: Ticks = out.iter().map(|x| x.to - x.from).sum();
        if wide(ui, !out.is_empty(), &format!("Xóa {} đoạn ({:.1} giây)", out.len(), secs(len))) {
            let (n, ranges) = (out.len(), out.iter().map(|x| (secs(x.from), secs(x.to))).collect());
            if self.run(Command::CutRanges { clip: cl.id, ranges }).is_some() {
                self.say(format!("Đã xóa {n} đoạn"));
            }
            return;
        }
        egui::ScrollArea::vertical().id_salt("pengisi").auto_shrink(false).show(ui, |ui| {
            for x in &v {
                ui.horizontal(|ui| {
                    let mut on = !self.naskah.spare.1.contains(&x.from);
                    if ui.checkbox(&mut on, &x.label).changed() {
                        if on {
                            self.naskah.spare.1.remove(&x.from);
                        } else {
                            self.naskah.spare.1.insert(x.from);
                        }
                    }
                    let t = cl.timeline_time(x.from);
                    if ui.add(egui::Button::new(RichText::new(format!("{} {}", ic::PLAY, clock(t))).small().color(c.dim)).fill(Color32::TRANSPARENT)).on_hover_text("Nhảy đến đoạn này").clicked() {
                        self.seek(t - TPS / 2);
                    }
                });
            }
        });
    }

    // ---------- Cari ----------

    pub(super) fn find_tab(&mut self, ui: &mut egui::Ui) {
        let c = pal(ui.ctx());
        let r = ui.add(egui::TextEdit::singleline(&mut self.naskah.query).hint_text(format!("{} Từ hoặc câu được nói", ic::MAGNIFYING_GLASS)).desired_width(ui.available_width() - 8.0));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Tìm lời nói"));
        ui.label(RichText::new("Tìm trong phụ đề, văn bản và lời nói của mọi clip. Gõ sai nhẹ vẫn tìm thấy.").color(c.dim).small());
        let p = self.p.clone();
        let mut deaf = 0;
        let mut v: Vec<(f32, Ticks, u64, &str, String)> = vec![];
        let q = self.naskah.query.trim().to_string();
        for cl in p.clips() {
            if let Some(t) = cl.text().filter(|t| !super::cards::is_sticker(t)) {
                v.push((score(&t.text, &q), cl.start, cl.id, if t.subtitle { "Phụ đề" } else { "Văn bản" }, t.text.replace('\n', " ")));
            }
            let Some(m) = cl.media_id().and_then(|m| p.media(m)).filter(|m| m.has_audio && !cl.muted) else { continue };
            match &*self.lib.asset(m).transcript.read().unwrap() {
                Some(t) => v.extend(t.iter().filter(|l| l.1 > cl.src_in && l.0 < cl.src_out).map(|l| (score(&l.2, &q), cl.timeline_time(l.0.max(cl.src_in)), cl.id, "Lời nói", l.2.clone()))),
                None => deaf += 1,
            }
        }
        if deaf > 0 {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{deaf} clip chưa được nhận diện lời nói.")).color(c.dim).small());
                if ui.button("Nhận diện tất cả").clicked() {
                    for m in p.clips().filter(|c| !c.muted).filter_map(|c| p.media(c.media_id()?)).filter(|m| m.has_audio) {
                        let a = self.lib.asset(m);
                        if a.transcript.read().unwrap().is_none() {
                            crate::speech::transcribe(&self.lib, &a, &self.settings.whisper_model, &self.settings.language);
                        }
                    }
                }
            });
        }
        if q.is_empty() {
            return;
        }
        v.retain(|x| x.0 >= 0.45);
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        ui.label(bold(if v.is_empty() { "Không tìm thấy".to_string() } else { format!("{} kết quả", v.len()) }));
        egui::ScrollArea::vertical().id_salt("hasil-cari").auto_shrink(false).show(ui, |ui| {
            for (_, t, id, what, s) in v.iter().take(200) {
                let r = egui::Frame::new().inner_margin(egui::Margin::symmetric(4, 3)).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(RichText::new(format!("{} · {what}", clock(*t))).color(c.accent).small());
                    ui.add(egui::Label::new(s).wrap());
                });
                let r = r.response.interact(Sense::click());
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Mở {s}")));
                if r.hovered() || r.has_focus() {
                    ui.painter().rect_stroke(r.rect, 6, egui::Stroke::new(1.0, c.accent), egui::StrokeKind::Inside);
                }
                if r.clicked() {
                    self.selection = vec![*id];
                    self.seek(*t);
                }
            }
        });
    }
}

fn lyric_style() -> TextPatch {
    TextPatch { lyric: Some(true), size: Some(0.066), outline: Some(0.08), shadow: Some(true), highlight: Some(Some([64, 224, 208])), word: Some(WordFx::Karaoke), ..Default::default() }
}
