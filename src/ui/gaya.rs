//! Contoh teks tambahan: tiap kelompok menggabungkan rancangan dengan warna yang sudah dipilih.
use super::cards::TextPreset;
use crate::commands::TextPatch;
use crate::model::*;

type Rgb = [u8; 3];
/// Nama, warna utama, dan warna pasangannya yang gelap.
const COLORS: [(&str, Rgb, Rgb); 8] = [
    ("vàng", [255, 214, 50], [44, 34, 4]),
    ("xanh ngọc", [40, 210, 200], [4, 44, 46]),
    ("đỏ", [232, 48, 62], [60, 4, 12]),
    ("tím", [130, 84, 240], [26, 10, 66]),
    ("xanh dương", [44, 118, 240], [6, 24, 70]),
    ("cam", [255, 140, 40], [66, 26, 2]),
    ("xanh lá", [52, 186, 96], [4, 48, 20]),
    ("trắng", [255, 255, 255], [26, 28, 34]),
];
fn d() -> TextPatch {
    TextPatch::default()
}
fn light(c: Rgb) -> bool {
    c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32 > 1500
}
/// Warna huruf yang terbaca di atas warna ini.
fn ink(c: Rgb) -> Rgb {
    if light(c) { [22, 22, 26] } else { [255; 3] }
}
struct Maker(Vec<TextPreset>);
impl Maker {
    fn add(&mut self, name: String, group: &'static str, sample: &str, y: f32, style: TextPatch, anim: Option<(AnimKind, f32)>) {
        // Daftarnya dibuat sekali seumur program, jadi namanya boleh tinggal di memori.
        self.0.push(TextPreset { name: name.leak(), group, sample: String::from(sample).leak(), y, style, anim });
    }
}

pub(super) fn more() -> Vec<TextPreset> {
    let mut m = Maker(vec![]);
    let kotak = |c: Rgb, a: f32| TextPatch { background: Some(true), background_color: Some(c), background_opacity: Some(a), shadow: Some(false), ..d() };

    // Sepertiga bawah: nama dan jabatan.
    for (n, c, dark) in &COLORS[..7] {
        let two = "Họ và tên\nChức danh";
        let base = |s: TextPatch| TextPatch { size: Some(0.045), align: Some(0), ..s };
        m.add(format!("Khối tên {n}"), "Dải tên", two, 0.33, base(TextPatch { color: Some(ink(*c)), ..kotak(*c, 1.0) }), Some((AnimKind::SlideRight, 0.5)));
        m.add(format!("Tên kính mờ {n}"), "Dải tên", two, 0.33, base(TextPatch { color: Some(*c), ..kotak([12, 14, 20], 0.55) }), Some((AnimKind::Fade, 0.5)));
        m.add(format!("Tên có viền {n}"), "Dải tên", two, 0.33, base(TextPatch { outline: Some(0.12), outline_color: Some(if light(*c) { *dark } else { *c }), color: Some(if light(*c) { *c } else { [255; 3] }), ..d() }), Some((AnimKind::SlideUp, 0.4)));
        m.add(format!("Nhãn tên {n}"), "Dải tên", "Họ và tên", 0.34, base(TextPatch { color: Some(ink(*c)), bubble: Some(Some(Bubble::Tag)), background_color: Some(*c), shadow: Some(false), ..d() }), Some((AnimKind::Wipe, 0.6)));
    }

    // Kinetik: kata bergerak satu per satu.
    for (i, w) in WordFx::ALL.iter().enumerate() {
        for (n, c, _) in &COLORS[..4] {
            let font = ["Segoe UI", "Arial Black", "Impact"][i % 3];
            let s = TextPatch { size: Some(if *w == WordFx::Single { 0.15 } else { 0.09 }), font: Some(font.into()), bold: Some(font == "Segoe UI"), highlight: Some(Some(*c)), word: Some(*w), outline: Some(if matches!(w, WordFx::Box | WordFx::Glow) { 0.0 } else { 0.08 }), shadow: Some(false), upper: Some(i % 2 == 0), ..d() };
            m.add(format!("Chữ động {} {n}", w.label().to_lowercase()), "Chữ động", "Từng từ một", 0.0, s, if i % 3 == 2 { Some((AnimKind::Bounce, 0.4)) } else { None });
        }
    }

    // Balon bicara.
    for (i, b) in Bubble::ALL.iter().enumerate() {
        let say = ["Xin chào!", "OK, sẵn sàng", "Thật không?", "Hmm...", "COI CHỪNG!", "Suỵt...", "Ghi chú", "25.000đ"][i];
        for k in [7, i % 3, 3 + i % 2, 5 + i % 2] {
            let (n, c, _) = COLORS[k];
            m.add(format!("Bong bóng {} {n}", b.label().to_lowercase()), "Bong bóng", say, -0.12, TextPatch { size: Some(0.075), color: Some(ink(c)), bubble: Some(Some(*b)), background_color: Some(c), shadow: Some(false), ..d() }, Some((AnimKind::ZoomIn, 0.3)));
        }
    }

    // Ajakan untuk media sosial.
    let social = ["Theo dõi tôi", "Thích & chia sẻ", "Lưu lại ngay", "Vuốt lên", "Link ở bio", "Bình luận bên dưới", "Phần 1", "Phần 2", "Xem đến cuối", "Khuyến mãi hôm nay", "Giảm 50%", "Miễn phí vận chuyển", "Hàng mới về", "Số lượng có hạn", "Trước", "Sau", "Mẹo nhanh", "Bước 1"];
    for (i, n) in social.iter().enumerate() {
        let (_, c, dark) = COLORS[(i * 3 + 1) % 8];
        let s = match i % 3 {
            0 => TextPatch { bubble: Some(Some(Bubble::Round)), background_color: Some(c), color: Some(ink(c)), shadow: Some(false), ..d() },
            1 => TextPatch { color: Some(ink(c)), upper: Some(true), ..kotak(c, 1.0) },
            _ => TextPatch { color: Some(if light(c) { c } else { [255; 3] }), outline: Some(0.13), outline_color: Some(if light(c) { dark } else { c }), upper: Some(true), ..d() },
        };
        m.add(n.to_string(), "Mạng xã hội", n, 0.26, TextPatch { size: Some(0.07), ..s }, Some(([AnimKind::Bounce, AnimKind::SlideUp, AnimKind::ZoomIn][i % 3], 0.45)));
    }

    // Judul untuk momen tertentu.
    let moments = ["Chúc mừng sinh nhật", "Chúc mừng Eid", "Ramadan an lành", "Giáng sinh an lành", "Chúc mừng năm mới", "Ngày Quốc khánh", "Chúc mừng đám cưới", "Chúc mừng tốt nghiệp", "Chào mừng", "Chào buổi sáng", "Chúc ngủ ngon", "Cảm ơn bạn", "Hẹn gặp lại", "Kỳ nghỉ", "Đi chơi", "Ẩm thực hôm nay", "Cùng nấu ăn", "Thể dục sáng", "Gia đình nhỏ", "Kỷ niệm", "Câu chuyện hôm nay", "Ngày đầu tiên", "Hậu trường", "Hết"];
    let pairs: [(Rgb, Rgb); 6] = [([255, 240, 178], [196, 132, 36]), ([255, 220, 240], [255, 80, 160]), ([220, 255, 236], [40, 170, 110]), ([225, 245, 255], [60, 140, 255]), ([255, 226, 130], [255, 92, 40]), ([244, 228, 255], [150, 80, 240])];
    for (i, n) in moments.iter().enumerate() {
        let (a, b) = pairs[i % 6];
        let s = match i % 4 {
            0 => TextPatch { font: Some("Georgia".into()), color: Some(a), gradient: Some(Some(b)), ..d() },
            1 => TextPatch { font: Some("Georgia".into()), italic: Some(true), color: Some([255; 3]), glow: Some(Some(b)), shadow: Some(false), ..d() },
            2 => TextPatch { bold: Some(false), spacing: Some(0.22), upper: Some(true), size: Some(0.06), color: Some(a), ..d() },
            _ => TextPatch { color: Some(a), outline: Some(0.09), outline_color: Some(b.map(|v| v / 3)), ..d() },
        };
        m.add(n.to_string(), "Khoảnh khắc", n, 0.0, TextPatch { size: s.size.or(Some(0.1)), ..s }, Some(([AnimKind::Fade, AnimKind::Blur, AnimKind::Wipe, AnimKind::SlideUp][i % 4], 0.9)));
    }

    // Judul bergradasi dalam lima jenis huruf.
    for (label, font) in [("Cổ điển", "Georgia"), ("Áp phích", "Impact"), ("Cứng cáp", "Arial Black"), ("Mã lệnh", "Consolas"), ("Vui tươi", "Comic Sans MS")] {
        for (n, a, b) in [("lửa", [255, 226, 90], [255, 66, 30]), ("biển", [190, 255, 246], [30, 110, 255]), ("kẹo", [255, 214, 238], [240, 60, 170]), ("lá", [232, 255, 170], [30, 160, 90])] {
            m.add(format!("{label} {n}"), "Tiêu đề", "TIÊU ĐỀ", 0.0, TextPatch { size: Some(0.13), font: Some(font.into()), bold: Some(font == "Georgia" || font == "Consolas"), color: Some(a), gradient: Some(Some(b)), outline: Some(0.035), outline_color: Some(b.map(|v: u8| v / 4)), ..d() }, None);
        }
    }
    for (n, core, glow) in [("cam", [255, 240, 224], [255, 120, 0]), ("vàng", [255, 252, 224], [255, 200, 0]), ("xanh ngọc", [226, 255, 250], [0, 220, 190]), ("đỏ", [255, 230, 230], [255, 20, 40]), ("trắng", [255; 3], [190, 200, 220]), ("xanh chanh", [246, 255, 220], [150, 255, 0]), ("hồng tím", [255, 226, 255], [255, 0, 220]), ("chàm", [232, 230, 255], [80, 60, 255])] {
        m.add(format!("Neon {n}"), "Neon", "NEON", 0.0, TextPatch { size: Some(0.13), color: Some(core), glow: Some(Some(glow)), shadow: Some(false), spacing: Some(0.04), ..d() }, Some((AnimKind::Glitch, 0.6)));
    }
    for (i, k) in [AnimKind::SlideLeft, AnimKind::SlideRight, AnimKind::SlideDown, AnimKind::SlideUp, AnimKind::ZoomIn, AnimKind::ZoomOut, AnimKind::Spin, AnimKind::Blur, AnimKind::Glitch].into_iter().enumerate() {
        let (_, c, dark) = COLORS[(i * 5) % 8];
        let l = k.label().to_lowercase();
        m.add(format!("Tiêu đề {l}"), "Chuyển động", "Tiêu đề", 0.0, TextPatch { size: Some(0.14), color: Some(c), outline: Some(0.06), outline_color: Some(dark), ..d() }, Some((k, 0.7)));
        m.add(format!("Hộp {l}"), "Chuyển động", "Chú thích", 0.2, TextPatch { size: Some(0.06), color: Some(ink(c)), ..kotak(c, 1.0) }, Some((k, 0.5)));
    }
    m.0
}
