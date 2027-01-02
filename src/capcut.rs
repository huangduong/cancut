//! Kirim ke CapCut (percobaan): membuat proyek CapCut baru dari timeline, dan paket cadangan yang bisa dibuka di mana saja.
//!
//! Kerangka filenya ditulis dari pengamatan proyek kosong buatan CapCut 10.1; nama kolom klip, teks, dan suara dari
//! keterangan format yang terbuka untuk umum. Proyek CapCut yang sudah ada hanya dibaca untuk mengenali formatnya,
//! tidak pernah diubah, dan daftar proyek milik CapCut (`root_meta_info.json`) tidak disentuh.
use crate::commands::{Command, NoServices, coba};
use crate::export::{Progress, canvas, run_audio};
use crate::media::{Library, run_stream, tool};
use crate::model::*;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{SystemTime, UNIX_EPOCH};

/// Versi CapCut dan format proyek yang dikenal.
const APLIKASI: &str = "10.1";
const FORMAT: &str = "199.0.0";
/// Folder CapCut tiruan untuk menguji; hanya dibaca versi pengembangan.
pub const UJI: &str = "CANCUT_CAPCUT_UJI";
const SARAN: &str = "Hãy dùng \"Lưu gói sao lưu\": gồm clip, âm thanh và phụ đề để bạn tự nhập.";

pub fn versi_beta(v: &str) -> bool {
    v.contains("-beta")
}
/// Tombolnya hanya ada di versi beta. Versi pengembangan menampilkannya bila folder uji diisi.
pub fn boleh() -> bool {
    if cfg!(debug_assertions) { pangkal().is_some() } else { versi_beta(env!("CARGO_PKG_VERSION")) }
}
/// Folder data CapCut. Versi pengembangan hanya mengenal folder uji, supaya proyek sungguhan tidak pernah tersentuh.
pub fn pangkal() -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        return std::env::var_os(UJI).map(PathBuf::from);
    }
    sungguhan()
}
fn sungguhan() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("CapCut"))
}
pub fn folder_draft(pangkal: &Path) -> PathBuf {
    pangkal.join("User Data").join("Projects").join("com.lveditor.draft")
}

/// Folder proyek CapCut yang formatnya sudah dipastikan dikenal; hanya bisa didapat dari `siap`.
#[derive(Clone, Debug)]
pub struct Tujuan(PathBuf);

/// Pastikan CapCut di komputer ini memakai format yang dikenal. Tidak menulis apa pun.
pub fn siap(pangkal: &Path) -> Result<Tujuan> {
    let r = folder_draft(pangkal);
    if !r.join("root_meta_info.json").is_file() {
        bail!("Không tìm thấy thư mục dự án CapCut ở vị trí mặc định. Hãy mở CapCut một lần rồi thử lại.\n{SARAN}");
    }
    let angka = |s: &str| s.split('.').map(|x| x.parse::<u32>().ok()).collect::<Option<Vec<_>>>().filter(|v| v.len() >= 2);
    let versi = std::fs::read_dir(pangkal.join("Apps")).into_iter().flatten().flatten().filter_map(|e| angka(&e.file_name().to_string_lossy())).max();
    let Some(v) = versi else { bail!("Không xác định được phiên bản CapCut nên không thể tiếp tục gửi.\n{SARAN}") };
    if format!("{}.{}", v[0], v[1]) != APLIKASI {
        let v: Vec<String> = v.iter().take(3).map(u32::to_string).collect();
        bail!("CapCut trên máy tính này là phiên bản {}, trong khi tính năng gửi mới chỉ hỗ trợ phiên bản {APLIKASI}.\n{SARAN}", v.join("."));
    }
    // Proyek yang terakhir disimpan menunjukkan format yang benar-benar dipakai, kecuali bila asalnya CapCut yang lebih lama.
    let terbaru = std::fs::read_dir(&r)?.flatten().map(|e| e.path().join("draft_content.json")).filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f))).max();
    if let Some((_, f)) = terbaru {
        let j: Option<Value> = std::fs::read(&f).ok().and_then(|b| serde_json::from_slice(&b).ok());
        let kenal = j.is_some_and(|j| j["new_version"] == FORMAT || j["last_modified_platform"]["app_version"].as_str().and_then(angka).is_some_and(|x| x[..2] < v[..2]));
        if !kenal {
            bail!("CapCut trên máy tính này lưu dự án theo định dạng chưa được hỗ trợ.\n{SARAN}");
        }
    }
    Ok(Tujuan(r))
}

// ---------- Yang terbawa dan yang tidak ----------

/// Urai klip gabungan di salinan proyek. Kembalikan juga banyaknya yang tidak bisa diurai.
fn urai(p: &Project) -> (Project, usize) {
    let mut q = Arc::new(p.clone());
    let mut gagal = vec![];
    loop {
        let id = q.clips().find(|c| matches!(c.content, Content::Group(_)) && !gagal.contains(&c.id)).map(|c| c.id);
        let Some(id) = id else { break };
        match coba(&q, &Command::Ungroup { clip: id }, &NoServices) {
            Ok(s) if s.berubah() => q = s.project,
            _ => gagal.push(id),
        }
    }
    (Arc::unwrap_or_clone(q), gagal.len())
}
/// (yang dibawa, yang tidak dibawa), untuk ditunjukkan sebelum pengguna mengirim.
pub fn ringkas(asli: &Project) -> (Vec<String>, Vec<String>) {
    let (p, gagal) = urai(asli);
    let (mut klip, mut teks, mut suara) = (0, 0, 0);
    for t in &p.tracks {
        for c in &t.clips {
            match (&c.content, t.kind) {
                (Content::Text(_), _) => teks += 1,
                (Content::Media(_), TrackKind::Audio) => suara += 1,
                (Content::Media(_), _) => klip += 1,
                _ => {}
            }
        }
    }
    let mut ya = vec![];
    if klip > 0 {
        ya.push(format!("{klip} clip video và ảnh: đoạn cắt, thứ tự, tốc độ, âm lượng, vị trí, tỷ lệ và xoay"));
    }
    if teks > 0 {
        ya.push(format!("{teks} văn bản và phụ đề: nội dung, thời gian, vị trí, màu sắc và kích thước ước tính"));
    }
    if suara > 0 {
        ya.push(format!("{suara} nhạc và âm thanh: đoạn cắt, thời gian, tốc độ và âm lượng"));
    }
    let semua: Vec<&Clip> = p.clips().collect();
    let mut tidak = vec![];
    let mut catat = |nama: &str, f: &dyn Fn(&Clip) -> bool| {
        let n = semua.iter().filter(|c| f(c)).count();
        if n > 0 {
            tidak.push(format!("{nama} ({n} klip)"));
        }
    };
    let gaya = |c: &Clip, f: &dyn Fn(&TextStyle) -> bool| c.text().is_some_and(f);
    catat("Hiệu ứng", &|c| !c.fx.is_empty());
    catat("Bộ lọc và LUT", &|c| c.filter.is_some() || c.lut.is_some());
    catat("Điều chỉnh màu", &|c| c.color != ColorAdj::default() || c.grade.is_some());
    catat("Chuyển cảnh", &|c| c.transition.is_some());
    catat("Hoạt ảnh vào, ra và lặp lại", &|c| c.anim_in.is_some() || c.anim_out.is_some() || c.anim_loop.is_some());
    catat("Chuyển động keyframe (chỉ giữ giá trị đầu clip)", &|c| c.keys.values().any(|k| !k.is_empty()));
    catat("Mờ dần hình ảnh và âm thanh", &|c| c.fade_in + c.fade_out + c.video_fade_in + c.video_fade_out > 0);
    catat("Đường cong tốc độ (chuyển thành tốc độ trung bình)", &|c| matches!(c.speed, Speed::Ramp(_)));
    catat("Xóa nền, mặt nạ và chế độ hòa trộn", &|c| c.remove_bg || c.chroma.is_some() || c.mask.is_some() || c.cutout.is_some() || c.bg_blur > 0.0 || c.blend != Blend::Normal);
    catat("Làm đẹp, dáng người và ánh sáng", &|c| c.skin > 0.0 || c.skin_bright != 0.0 || c.skin_tone != 0.0 || c.figure != Default::default() || c.relight.is_some());
    catat("Chống rung, nhòe chuyển động và khử nhiễu hình", &|c| c.stabilize > 0.0 || c.motion_blur > 0.0 || c.denoise_video > 0.0);
    catat("Biến đổi và làm sạch giọng nói", &|c| c.sound != Default::default() || c.denoise_audio);
    catat("Theo dõi chuyển động", &|c| c.follow.is_some());
    catat("Lớp điều chỉnh", &|c| c.content == Content::Adjust);
    catat("Phông chữ (CapCut dùng phông mặc định)", &|c| c.text().is_some());
    catat("Bóng đổ, phát sáng, chuyển màu, tô sáng từ và khung bóng thoại", &|c| gaya(c, &|s| s.shadow || s.glow.is_some() || s.gradient.is_some() || s.highlight.is_some() || s.bubble.is_some() || s.spacing != 0.0));
    if gagal > 0 {
        tidak.push(format!("Clip nhóm đã đổi tốc độ ({gagal} clip)"));
    }
    if asli.clips().any(|c| matches!(c.content, Content::Group(_)) && *c != Clip { transform: Transform::default(), ..c.clone() }) {
        tidak.push("Vị trí và kích thước của clip nhóm như một khối thống nhất".into());
    }
    if asli.background != [0; 3] || asli.background_blur > 0.0 {
        tidak.push("Màu nền và độ mờ nền canvas".into());
    }
    if let Some(t) = p.tracks.iter().find(|t| t.kind == TrackKind::Video && !t.clips.is_empty())
        && t.clips.iter().scan(0, |a, c| Some(c.start - std::mem::replace(a, c.end()))).any(|x| x > p.frame_ticks())
    {
        tidak.push("Khoảng trống trên track chính có thể bị CapCut tự khép lại".into());
    }
    (ya, tidak)
}

// ---------- Proyek CapCut ----------

/// Tick ke mikrodetik, satuan waktu CapCut.
fn us(t: Ticks) -> i64 {
    ((t as i128 * 1_000_000 + TPS as i128 / 2).div_euclid(TPS as i128)) as i64
}
fn uuid() -> Result<String> {
    use ring::rand::SecureRandom;
    let mut b = [0u8; 16];
    ring::rand::SystemRandom::new().fill(&mut b).ok().context("Không tạo được số ngẫu nhiên")?;
    (b[6], b[8]) = (b[6] & 0x0f | 0x40, b[8] & 0x3f | 0x80);
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    Ok(format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]))
}
fn garis(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}
/// Nama folder yang aman dan belum dipakai siapa pun.
fn nama_baru(dir: &Path, nama: &str, akhiran: &str) -> (String, PathBuf) {
    let v: String = nama.chars().map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '-' } else { c }).take(60).collect();
    let v = v.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let dasar = format!("{} {akhiran}", if v.is_empty() { "Dự án" } else { v });
    (1..).map(|i| if i == 1 { dasar.clone() } else { format!("{dasar} {i}") }).map(|n| (n.clone(), dir.join(n))).find(|x| std::fs::symlink_metadata(&x.1).is_err()).unwrap()
}
/// Folder yang dibuat di sini dan belum jadi; terhapus sendiri bila gagal di tengah.
struct Sementara(Option<PathBuf>);
impl Sementara {
    fn baru(dir: &Path) -> Result<Sementara> {
        let d = dir.join(format!(".cancut-{}", crate::store::new_id()));
        std::fs::create_dir(&d).context("Không thể ghi vào thư mục đích")?;
        Ok(Sementara(Some(d)))
    }
    fn di(&self) -> &Path {
        self.0.as_deref().unwrap()
    }
    /// Pasang dengan nama akhirnya. Folder yang sudah ada tidak pernah ditimpa.
    fn jadi(mut self, ke: &Path) -> Result<()> {
        if std::fs::symlink_metadata(ke).is_ok() {
            bail!("Thư mục có tên đó vừa được chương trình khác tạo ra. Vui lòng thử lại.");
        }
        std::fs::rename(self.di(), ke).context("Không thể đổi tên thư mục kết quả")?;
        self.0 = None;
        Ok(())
    }
}
impl Drop for Sementara {
    fn drop(&mut self) {
        if let Some(d) = &self.0 {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
fn cek_media(p: &Project) -> Result<()> {
    let hilang = p.media.iter().filter(|m| p.clips().any(|c| c.media_id() == Some(m.id)) && !Path::new(&m.path).is_file()).count();
    if hilang > 0 {
        bail!("Không tìm thấy {hilang} tệp phương tiện. Hãy liên kết lại trong tab Phương tiện.");
    }
    if p.clips().next().is_none() {
        bail!("Dòng thời gian đang trống");
    }
    Ok(())
}

struct Penulis<'a> {
    p: &'a Project,
    bahan: serde_json::Map<String, Value>,
    /// (media, dipakai sebagai suara) -> id bahan.
    ada: HashMap<(u64, bool), String>,
    lokasi: HashMap<u64, String>,
}
impl Penulis<'_> {
    fn tambah(&mut self, jenis: &str, v: Value) {
        self.bahan[jenis].as_array_mut().unwrap().push(v);
    }
    fn media(&mut self, c: &Clip, suara: bool) -> Result<Option<String>> {
        let Some(m) = c.media_id().and_then(|m| self.p.media(m)) else { return Ok(None) };
        // Potongan tepi disimpan di bahan, jadi klip yang dipotong memakai bahannya sendiri.
        let polos = suara || c.crop == Crop::default();
        if polos && let Some(id) = self.ada.get(&(m.id, suara)) {
            return Ok(Some(id.clone()));
        }
        let (id, lokasi) = (uuid()?, self.lokasi[&m.id].clone());
        if suara {
            let v = json!({"app_id": 0, "category_id": "", "category_name": "local", "check_flag": 3, "copyright_limit_type": "none", "duration": us(m.duration), "effect_id": "", "formula_id": "", "id": id, "local_material_id": id, "music_id": id, "name": m.name, "path": lokasi, "source_platform": 0, "type": "extract_music", "wave_points": []});
            self.tambah("audios", v);
        } else {
            let k = c.crop;
            let (l, t, r, b) = (k.left, k.top, 1.0 - k.right, 1.0 - k.bottom);
            let foto = m.kind == MediaKind::Image;
            let v = json!({
                "audio_fade": null, "category_id": "", "category_name": "local", "check_flag": 63487,
                "crop": {"upper_left_x": l, "upper_left_y": t, "upper_right_x": r, "upper_right_y": t, "lower_left_x": l, "lower_left_y": b, "lower_right_x": r, "lower_right_y": b},
                "crop_ratio": "free", "crop_scale": 1.0, "duration": if foto { 10_800_000_000 } else { us(m.duration) }, "height": m.height, "width": m.width,
                "id": id, "local_material_id": "", "material_id": id, "material_name": m.name, "media_path": "", "path": lokasi, "type": if foto { "photo" } else { "video" }
            });
            self.tambah("videos", v);
        }
        if polos {
            self.ada.insert((m.id, suara), id.clone());
        }
        Ok(Some(id))
    }
    fn teks(&mut self, s: &TextStyle) -> Result<String> {
        let id = uuid()?;
        let isi = if s.upper { s.text.to_uppercase() } else { s.text.clone() };
        let warna = |c: [u8; 3]| c.map(|v| (v as f64 / 255.0 * 1e4).round() / 1e4);
        let padat = |c: [u8; 3]| json!({"alpha": 1.0, "color": warna(c)});
        let garis_tepi = if s.outline > 0.0 { json!([{"content": {"solid": padat(s.outline_color)}, "width": s.outline.min(0.2)}]) } else { json!([]) };
        // CapCut menghitung panjang teks dalam satuan UTF-16.
        let gaya = json!({"fill": {"alpha": 1.0, "content": {"render_type": "solid", "solid": padat(s.color)}}, "range": [0, isi.encode_utf16().count()], "size": s.size * 100.0, "bold": s.bold, "italic": s.italic, "underline": false, "strokes": garis_tepi});
        let mut v = json!({
            "id": id, "content": json!({"styles": [gaya], "text": isi}).to_string(), "typesetting": 0, "alignment": s.align, "letter_spacing": 0.0, "line_spacing": 0.02, "line_feed": 1,
            "line_max_width": 0.9, "force_apply_line_max_width": false, "check_flag": 7 + if s.outline > 0.0 { 8 } else { 0 } + if s.background { 16 } else { 0 },
            "type": if s.subtitle { "subtitle" } else { "text" }, "global_alpha": 1.0
        });
        if s.background {
            let [r, g, b] = s.background_color;
            for (k, x) in [("background_style", json!(1)), ("background_color", json!(format!("#{r:02X}{g:02X}{b:02X}"))), ("background_alpha", json!(s.background_opacity)), ("background_round_radius", json!(0.0)), ("background_height", json!(0.14)), ("background_width", json!(0.14)), ("background_horizontal_offset", json!(0.0)), ("background_vertical_offset", json!(0.0))] {
                v[k] = x;
            }
        }
        self.tambah("texts", v);
        Ok(id)
    }
    fn klip(&mut self, t: &Track, c: &Clip, urutan: usize) -> Result<Option<Value>> {
        let suara = t.kind == TrackKind::Audio;
        let teks = c.text();
        let bahan = match teks {
            Some(s) => Some(self.teks(s)?),
            None => self.media(c, suara)?,
        };
        let Some(bahan) = bahan else { return Ok(None) };
        let (mulai, lama) = (us(c.start), us(c.end()) - us(c.start));
        let mut v = json!({
            "enable_adjust": true, "enable_color_correct_adjust": false, "enable_color_curves": true, "enable_color_match_adjust": false, "enable_color_wheels": true, "enable_lut": true, "enable_smart_color_adjust": false,
            "last_nonzero_volume": 1.0, "reverse": false, "track_attribute": 0, "track_render_index": urutan, "visible": !t.hidden, "id": uuid()?, "material_id": bahan,
            "target_timerange": {"start": mulai, "duration": lama}, "source_timerange": null, "common_keyframes": [], "keyframe_refs": [], "extra_material_refs": [],
            "speed": 1.0, "volume": 1.0, "clip": null, "hdr_settings": null, "render_index": urutan + if teks.is_some() { 15_000 } else { 0 }
        });
        let foto = c.media_id().and_then(|m| self.p.media(m)).is_some_and(|m| m.kind == MediaKind::Image);
        if teks.is_none() {
            let laju = if foto || matches!(c.speed, Speed::Constant(v) if v == 1.0) { 1.0 } else { c.src_len() / c.duration() as f64 };
            let id = uuid()?;
            self.tambah("speeds", json!({"curve_speed": null, "id": id, "mode": 0, "speed": laju, "type": "speed"}));
            v["extra_material_refs"] = json!([id]);
            v["speed"] = json!(laju);
            let dari = if foto { 0 } else { us(c.src_in) };
            v["source_timerange"] = json!({"start": dari, "duration": if laju == 1.0 { lama } else { us(c.src_out) - dari }});
            let volume = if c.muted || t.muted { 0.0 } else { c.value(Prop::Volume, c.start) };
            v["volume"] = json!(volume);
            v["last_nonzero_volume"] = json!(if volume > 0.0 { volume } else { 1.0 });
            v["is_tone_modify"] = json!(!c.keep_pitch);
        }
        if !suara {
            let n = |p: Prop| c.value(p, c.start) as f64;
            let s = n(Prop::Scale);
            // CanCut: 0,5 = tepi kanvas dan y ke bawah. CapCut: 1 = tepi kanvas dan y ke atas.
            v["clip"] = json!({"alpha": n(Prop::Opacity), "flip": {"horizontal": c.transform.flip_h, "vertical": c.transform.flip_v}, "rotation": n(Prop::Rotation), "scale": {"x": s, "y": s}, "transform": {"x": n(Prop::X) * 2.0, "y": n(Prop::Y) * -2.0}});
            v["uniform_scale"] = json!({"on": true, "value": 1.0});
            if teks.is_none() {
                v["hdr_settings"] = json!({"intensity": 1.0, "mode": 1, "nits": 1000});
            }
        }
        Ok(Some(v))
    }
}

const BAHAN: [&str; 55] = [
    "flowers", "videos", "tail_leaders", "audios", "images", "texts", "effects", "stickers", "canvases", "transitions", "audio_effects", "audio_fades", "beats", "material_animations", "placeholders", "placeholder_infos", "speeds", "common_mask", "chromas",
    "text_templates", "realtime_denoises", "audio_pannings", "audio_pitch_shifts", "video_trackings", "hsl", "drafts", "color_curves", "hsl_curves", "primary_color_wheels", "log_color_wheels", "video_effects", "ai_text_effects", "ai_generate_holders",
    "audio_balances", "handwrites", "manual_deformations", "manual_beautys", "plugin_effects", "sound_channel_mappings", "green_screens", "shapes", "material_colors", "digital_humans", "digital_human_model_dressing", "smart_crops", "ai_translates",
    "audio_track_indexes", "loudnesses", "vocal_beautifys", "vocal_separations", "smart_relights", "time_marks", "multi_language_refs", "video_shadows", "video_strokes",
];

fn isi_draft(p: &Project, id: &str, lokasi: HashMap<u64, String>) -> Result<Value> {
    let mut bahan: serde_json::Map<String, Value> = BAHAN.iter().map(|k| (k.to_string(), json!([]))).collect();
    bahan.insert("video_radius".into(), json!([]));
    let mut w = Penulis { p, bahan, ada: HashMap::new(), lokasi };
    let mut tracks = vec![];
    // Track utama harus yang pertama, lalu lapisan di atasnya, teks, dan suara.
    for (kind, jenis) in [(TrackKind::Video, "video"), (TrackKind::Text, "text"), (TrackKind::Audio, "audio")] {
        for (i, t) in p.tracks.iter().filter(|t| t.kind == kind && !t.clips.is_empty()).enumerate() {
            // Teks boleh berada di track video; di CapCut teks punya track sendiri.
            for (teks, jenis) in [(false, jenis), (true, "text")] {
                let mut v = vec![];
                for c in t.clips.iter().filter(|c| c.text().is_some() == teks) {
                    v.extend(w.klip(t, c, i)?);
                }
                if !v.is_empty() {
                    tracks.push(json!({"attribute": t.muted as i32, "flag": 0, "id": uuid()?, "is_default_name": true, "name": "", "segments": v, "type": jenis}));
                }
            }
        }
    }
    let (lebar, tinggi) = canvas(p, 1080);
    let perangkat = json!({"os": "windows", "os_version": "", "app_id": 359289, "app_version": "10.1.0", "app_source": "cc", "device_id": "", "hard_disk_id": "", "mac_address": ""});
    Ok(json!({
        "id": id, "version": 360000, "new_version": FORMAT, "name": "", "duration": us(p.duration()), "create_time": 0, "update_time": 0, "fps": p.fps as f64, "is_drop_frame_timecode": false, "color_space": -1,
        "config": {
            "video_mute": false, "record_audio_last_index": 1, "extract_audio_last_index": 1, "original_sound_last_index": 1, "subtitle_recognition_id": "", "subtitle_taskinfo": [], "lyrics_recognition_id": "", "lyrics_taskinfo": [],
            "subtitle_sync": true, "lyrics_sync": true, "voice_change_sync": false, "sticker_max_index": 1, "adjust_max_index": 1, "material_save_mode": 0, "export_range": null, "maintrack_adsorb": false, "combination_max_index": 1,
            "attachment_info": [], "zoom_info_params": null, "system_font_list": [], "multi_language_mode": "none", "multi_language_main": "none", "multi_language_current": "none", "multi_language_list": [], "subtitle_keywords_config": null,
            "use_float_render": false, "hdr_vivid": false
        },
        "canvas_config": {"ratio": "original", "width": lebar, "height": tinggi, "background": null},
        "tracks": tracks, "group_container": null, "materials": w.bahan,
        "keyframes": {"videos": [], "audios": [], "texts": [], "stickers": [], "filters": [], "adjusts": [], "handwrites": [], "effects": []}, "keyframe_graph_list": [],
        "platform": perangkat, "last_modified_platform": perangkat, "mutable_config": null, "cover": null, "retouch_cover": null, "extra_info": null, "relationships": [],
        "mixed_track_mode_on": false, "render_index_track_mode_on": true, "free_render_index_mode_on": false, "static_cover_image_path": "", "source": "default", "time_marks": null, "path": "", "lyrics_effects": [],
        "uneven_animation_template_info": {"composition": "", "content": "", "order": "", "sub_template_info_list": []}, "draft_type": "video", "smart_ads_info": {"page_from": "", "routine": "", "draft_url": ""}
    }))
}

/// Buat proyek CapCut baru. File yang sudah ada tidak diubah; media tetap di tempatnya, kecuali yang berada di folder
/// CanCut sendiri (`milik`), yang disalin karena bisa dibersihkan sewaktu-waktu.
pub fn kirim(asli: &Project, ke: &Tujuan, milik: &[PathBuf]) -> Result<PathBuf> {
    let akar = &ke.0;
    if cfg!(debug_assertions) && sungguhan().is_some_and(|s| akar.starts_with(s)) {
        bail!("Bản phát triển chỉ được ghi vào thư mục thử nghiệm");
    }
    cek_media(asli)?;
    let (p, _) = urai(asli);
    let (nama, tujuan) = nama_baru(akar, &p.name, "(từ CanCut)");
    let tmp = Sementara::baru(akar)?;
    let di = tmp.di().to_path_buf();
    let mut lokasi = HashMap::new();
    for m in p.media.iter().filter(|m| p.clips().any(|c| c.media_id() == Some(m.id))) {
        let f = Path::new(&m.path);
        let f = if milik.iter().any(|d| f.starts_with(d)) {
            let n = format!("{}-{}", m.id, f.file_name().unwrap_or_default().to_string_lossy());
            std::fs::create_dir_all(di.join("Resources/CanCut"))?;
            std::fs::copy(f, di.join("Resources/CanCut").join(&n)).context("Không thể sao chép phương tiện do CanCut tạo")?;
            tujuan.join("Resources").join("CanCut").join(n)
        } else {
            f.to_path_buf()
        };
        lokasi.insert(m.id, garis(&f));
    }
    let (id, proyek) = (uuid()?, uuid()?);
    let isi = serde_json::to_vec(&isi_draft(&p, &id, lokasi)?)?;
    let kini = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_micros() as i64;
    let garis_waktu = di.join("Timelines").join(&id);
    for d in [garis_waktu.join("common_attachment"), di.join("common_attachment")] {
        std::fs::create_dir_all(&d)?;
        std::fs::write(d.join("attachment_id_mapping.json"), json!({"id_mapping": {"mapping": [], "next_index": 1000, "version": "1.0.0"}}).to_string())?;
    }
    for d in [&di, &garis_waktu] {
        std::fs::write(d.join("draft_content.json"), &isi)?;
        std::fs::write(d.join("template-2.tmp"), &isi)?;
    }
    let config = json!({"color_space": -1, "hdr_vivid": false, "mixed_track_mode_on": false, "render_index_track_mode_on": false, "use_float_render": false});
    std::fs::write(di.join("Timelines/project.json"), json!({"config": config, "create_time": kini, "id": proyek, "main_timeline_id": id, "timelines": [{"create_time": kini, "id": id, "is_marked_delete": false, "name": "Timeline 01", "update_time": kini}], "update_time": kini, "version": 0}).to_string())?;
    std::fs::write(di.join("timeline_layout.json"), json!({"dockItems": [{"dockIndex": 0, "ratio": 1, "timelineIds": [id], "timelineNames": ["Timeline 01"]}], "layoutOrientation": 1}).to_string())?;
    std::fs::write(di.join("draft_agency_config.json"), json!({"is_auto_agency_enabled": false, "is_auto_agency_popup": false, "is_single_agency_mode": false, "marterials": null, "use_converter": false, "video_resolution": 720}).to_string())?;
    std::fs::write(di.join("draft_settings"), format!("[General]\ndraft_create_time={0}\ndraft_last_edit_time={0}\nreal_edit_seconds=0\nreal_edit_keys=0\n", kini / 1_000_000))?;
    std::fs::write(di.join("draft_meta_info.json"), meta(&nama, &tujuan, akar, kini, us(p.duration()))?.to_string())?;
    tmp.jadi(&tujuan)?;
    Ok(tujuan)
}
fn meta(nama: &str, tujuan: &Path, akar: &Path, kini: i64, lama: i64) -> Result<Value> {
    let bahan = [0, 1, 2, 3, 6].map(|t| json!({"type": t, "value": []})).to_vec();
    let mut v = json!({
        "cloud_draft_cover": false, "cloud_draft_sync": false, "cloud_package_completed_time": "", "draft_cloud_capcut_purchase_info": "", "draft_cloud_last_action_download": false, "draft_cloud_package_type": "", "draft_cloud_purchase_info": "",
        "draft_cloud_template_id": "", "draft_cloud_tutorial_info": "", "draft_cloud_videocut_purchase_info": "", "draft_cover": "", "draft_deeplink_url": "",
        "draft_enterprise_info": {"draft_enterprise_extra": "", "draft_enterprise_id": "", "draft_enterprise_name": "", "enterprise_material": []},
        "draft_fold_path": garis(tujuan), "draft_has_unfinished_aigc_video_effect": false, "draft_id": uuid()?, "draft_is_ae_produce": false, "draft_is_ai_packaging_used": false, "draft_is_ai_shorts": false, "draft_is_ai_translate": false,
        "draft_is_article_video_draft": false, "draft_is_cloud_temp_draft": false, "draft_is_from_deeplink": "false", "draft_is_infinite_canvas_draft": false, "draft_is_invisible": false, "draft_is_pippit_draft": false, "draft_is_web_article_video": false
    });
    let sisa = json!({
        "draft_materials": bahan, "draft_materials_copied_info": [], "draft_name": nama, "draft_need_rename_folder": false, "draft_new_version": "", "draft_removable_storage_device": "",
        "draft_root_path": akar.to_string_lossy().replace('/', "\\"), "draft_segment_extra_info": [], "draft_timeline_materials_size_": 0, "draft_type": "", "draft_web_article_video_enter_from": "",
        "pippit_avatar_url": "", "pippit_extra_info": "", "pippit_id": "", "pippit_user_name": "",
        "tm_draft_cloud_completed": "", "tm_draft_cloud_entry_id": -1, "tm_draft_cloud_modified": 0, "tm_draft_cloud_parent_entry_id": -1, "tm_draft_cloud_space_id": -1, "tm_draft_cloud_user_id": -1,
        "tm_draft_create": kini, "tm_draft_modified": kini, "tm_draft_removed": 0, "tm_duration": lama
    });
    v.as_object_mut().unwrap().extend(sisa.as_object().unwrap().clone());
    Ok(v)
}

// ---------- Paket cadangan ----------

/// Klip yang sudah dipotong, suara, dan subtitle dalam satu folder biasa, untuk diimpor di aplikasi apa pun.
pub fn paket(asli: &Project, lib: &Arc<Library>, dir: &Path, pr: &Progress) -> Result<PathBuf> {
    cek_media(asli)?;
    let (p, _) = urai(asli);
    std::fs::create_dir_all(dir).context("Không thể dùng thư mục đích")?;
    let (_, tujuan) = nama_baru(dir, &p.name, "(gói)");
    let tmp = Sementara::baru(dir)?;
    let di = tmp.di().to_path_buf();
    let mut klip: Vec<(usize, &Clip, &Media)> = p.tracks.iter().filter(|t| t.kind != TrackKind::Audio).enumerate().flat_map(|(i, t)| t.clips.iter().map(move |c| (i, c))).filter_map(|(i, c)| Some((i, c, p.media(c.media_id()?)?))).collect();
    klip.sort_by_key(|(i, c, _)| (c.start, *i));
    pr.done.store(0, Relaxed);
    pr.total.store(klip.len() as u64 + 1, Relaxed);
    let mut daftar = String::new();
    let jam = |t: Ticks| format!("{:02}:{:05.2}", t / TPS / 60, secs(t % (60 * TPS)));
    for (n, (i, c, m)) in klip.iter().enumerate() {
        if pr.cancel.load(Relaxed) {
            bail!("Đã hủy");
        }
        *pr.stage.lock().unwrap() = format!("Đang cắt clip {} / {}", n + 1, klip.len());
        std::fs::create_dir_all(di.join("klip"))?;
        let stem = Path::new(&m.name).file_stem().unwrap_or_default().to_string_lossy().chars().map(|c| if "<>:\"/\\|?*%".contains(c) || c.is_control() { '-' } else { c }).take(50).collect::<String>();
        let foto = m.kind == MediaKind::Image;
        let ext = if foto { Path::new(&m.path).extension().unwrap_or_default().to_string_lossy().into_owned() } else { "mp4".into() };
        let nama = format!("{:02} {}.{ext}", n + 1, stem.trim_end_matches(['.', ' ']));
        let f = di.join("klip").join(&nama);
        if foto {
            std::fs::copy(&m.path, &f)?;
        } else {
            potong(c, m, &f, pr)?;
        }
        daftar += &format!("{} đến {}  lớp {}  klip/{nama}\r\n", jam(c.start), jam(c.end()), i + 1);
        pr.done.store(n as u64 + 1, Relaxed);
    }
    // Suara tiap klip video sudah ada di filenya; ini gabungan semuanya, seperti yang terdengar di CanCut.
    let bersuara = p.tracks.iter().filter(|t| !t.muted).flat_map(|t| &t.clips).any(|c| !c.muted && c.media_id().and_then(|m| p.media(m)).is_some_and(|m| m.has_audio));
    if bersuara {
        run_audio(&p, lib, &di.join("suara.wav"), crate::ubah::Format::Wav, 0, pr)?;
    }
    if crate::takarir::count(&p) > 0 {
        std::fs::write(di.join("subtitle.srt"), crate::takarir::srt(&p))?;
    }
    let mut judul = p.clone();
    for t in &mut judul.tracks {
        t.clips.retain(|c| c.text().is_some_and(|s| !s.subtitle));
        for c in &mut t.clips {
            if let Content::Text(s) = &mut c.content {
                s.subtitle = true;
            }
        }
    }
    if crate::takarir::count(&judul) > 0 {
        std::fs::write(di.join("judul.srt"), crate::takarir::srt(&judul))?;
    }
    let (_, tidak) = ringkas(asli);
    let baca = format!(
        "Gói sao lưu từ CanCut\r\n\r\nCách dùng trong CapCut hoặc trình dựng khác:\r\n1. Nhập tất cả tệp trong thư mục klip, sau đó sắp xếp theo danh sách bên dưới.\r\n2. Nhập suara.wav và đặt ở giây 0. Tệp này gồm toàn bộ âm thanh đã trộn, hãy tắt tiếng của các clip để tránh nghe lặp hai lần.\r\n3. Nhập subtitle.srt và judul.srt qua menu nhập văn bản.\r\n\r\nVị trí clip (bắt đầu đến kết thúc, lớp từ dưới lên):\r\n{daftar}\r\nKhông bao gồm trong gói này: vị trí và kích thước của clip.\r\n{}",
        tidak.iter().map(|x| format!("- {x}\r\n")).collect::<String>()
    );
    std::fs::write(di.join("BACA SAYA.txt"), baca)?;
    if pr.cancel.load(Relaxed) {
        bail!("Đã hủy");
    }
    tmp.jadi(&tujuan)?;
    Ok(tujuan)
}
fn potong(c: &Clip, m: &Media, f: &Path, pr: &Progress) -> Result<()> {
    let laju = c.src_len() / c.duration() as f64;
    let mut x = tool("ffmpeg")?;
    x.args(["-y", "-v", "error", "-ss", &format!("{:.6}", secs(c.src_in)), "-t", &format!("{:.6}", secs(c.src_out - c.src_in)), "-i"]).arg(&m.path);
    x.args(["-map", "0:v:0", "-vf", &format!("setpts=(PTS-STARTPTS)/{laju:.6},scale=trunc(iw/2)*2:trunc(ih/2)*2,format=yuv420p")]);
    if m.has_audio {
        x.args(["-map", "0:a:0?", "-c:a", "aac", "-b:a", "256k"]);
        // atempo paling lambat 0,5x, jadi yang lebih lambat dibagi beberapa kali.
        let mut sisa = laju;
        let mut v = vec![];
        while sisa < 0.5 {
            v.push("atempo=0.5".to_string());
            sisa *= 2.0;
        }
        v.push(format!("atempo={:.6}", sisa.min(100.0)));
        x.args(["-af", &v.join(",")]);
    }
    x.args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "17", "-movflags", "+faststart", "-t", &format!("{:.6}", secs(c.duration()))]).arg(f);
    run_stream(x, &pr.cancel, |_| Ok(())).with_context(|| format!("Không thể cắt clip từ \"{}\"", m.name))
}
