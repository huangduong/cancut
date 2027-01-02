//! Tampilan warna: filter bawaan, HSL, kurva, roda warna, dan LUT digabung menjadi satu LUT 3D.
//! Juga koreksi warna otomatis dan pencocokan warna antarklip.
use crate::compositor::Lut3d;
use crate::media::Frame;
use crate::model::*;
use crate::scene::Layer;
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

type Rgb = [f32; 3];

/// Resep filter buatan sendiri.
#[derive(Clone, Copy)]
pub struct Recipe {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    sat: f32,
    contrast: f32,
    /// Hitam terangkat.
    fade: f32,
    /// Hangat (+) atau dingin (-).
    warm: f32,
    /// Warna yang ditambahkan ke area gelap dan terang.
    shade: Rgb,
    light: Rgb,
    gamma: f32,
    /// Terang diganti gradasi dua warna.
    duo: Option<(Rgb, Rgb)>,
    /// Hijau daun menjadi merah muda, seperti film inframerah.
    leaf: bool,
}
const fn f(id: &'static str, label: &'static str, group: &'static str, v: [f32; 5], shade: Rgb, light: Rgb) -> Recipe {
    Recipe { id, label, group, sat: v[0], contrast: v[1], fade: v[2], warm: v[3], gamma: v[4], shade, light, duo: None, leaf: false }
}
const Z: Rgb = [0.0; 3];
pub const FILTERS: [Recipe; 118] = [
    f("cerah", "Tươi sáng", "Tự nhiên", [1.12, 1.04, 0.0, 0.02, 0.88], Z, Z),
    f("bersih", "Trong trẻo", "Tự nhiên", [1.05, 1.08, 0.0, -0.03, 0.92], Z, Z),
    f("lembut", "Dịu nhẹ", "Tự nhiên", [0.92, 0.9, 0.03, 0.02, 0.92], Z, [0.02, 0.01, 0.0]),
    f("segar", "Tươi mát", "Tự nhiên", [1.25, 1.05, 0.0, -0.02, 0.94], [0.0, 0.01, 0.01], Z),
    f("pagi", "Ban mai", "Tự nhiên", [1.05, 0.97, 0.02, 0.07, 0.9], Z, [0.04, 0.02, -0.02]),
    f("sinema", "Điện ảnh", "Điện ảnh", [1.05, 1.14, 0.0, 0.0, 1.02], [-0.03, 0.02, 0.05], [0.06, 0.02, -0.05]),
    f("biru_malam", "Xanh đêm", "Điện ảnh", [0.8, 1.12, 0.0, -0.1, 1.12], [-0.03, 0.0, 0.07], [-0.02, 0.0, 0.03]),
    f("drama", "Kịch tính", "Điện ảnh", [0.72, 1.32, 0.0, 0.0, 1.04], Z, Z),
    f("hijau_kota", "Xanh đô thị", "Điện ảnh", [0.88, 1.12, 0.01, -0.02, 1.02], [-0.02, 0.05, 0.02], [0.02, 0.03, -0.03]),
    f("gurun", "Sa mạc", "Điện ảnh", [0.92, 1.1, 0.01, 0.12, 0.98], [0.02, 0.0, -0.02], [0.05, 0.02, -0.06]),
    f("perak", "Ánh bạc", "Điện ảnh", [0.4, 1.28, 0.0, -0.02, 1.0], Z, Z),
    f("film_hangat", "Phim ấm", "Cổ điển", [0.92, 0.94, 0.06, 0.09, 0.95], [0.03, 0.01, 0.02], [0.03, 0.02, -0.05]),
    f("film_dingin", "Phim lạnh", "Cổ điển", [0.88, 0.94, 0.06, -0.06, 0.95], [0.0, 0.02, 0.05], [0.0, 0.02, 0.0]),
    f("pudar", "Phai màu", "Cổ điển", [0.72, 0.82, 0.12, 0.02, 0.94], [0.01, 0.01, 0.03], Z),
    f("tujuh_puluhan", "Thập niên 70", "Cổ điển", [0.95, 0.95, 0.07, 0.16, 0.98], [0.05, 0.01, -0.02], [0.04, 0.02, -0.08]),
    f("instan", "Ảnh lấy liền", "Cổ điển", [0.85, 1.02, 0.08, 0.04, 0.92], [0.0, 0.03, 0.05], [0.05, 0.04, -0.03]),
    f("sepia", "Nâu cổ điển", "Cổ điển", [0.0, 1.0, 0.04, 0.0, 0.95], [0.05, 0.01, -0.04], [0.06, 0.01, -0.09]),
    f("mono", "Đen trắng", "Đơn sắc", [0.0, 1.08, 0.0, 0.0, 1.0], Z, Z),
    f("mono_keras", "Đơn sắc gắt", "Đơn sắc", [0.0, 1.45, 0.0, 0.0, 1.02], Z, Z),
    f("mono_lembut", "Đơn sắc dịu", "Đơn sắc", [0.0, 0.85, 0.07, 0.0, 0.92], Z, Z),
    f("mono_biru", "Đơn sắc xanh", "Đơn sắc", [0.0, 1.05, 0.02, 0.0, 1.0], [-0.03, 0.0, 0.07], [-0.02, 0.0, 0.03]),
    f("lezat", "Ngon mắt", "Ẩm thực", [1.32, 1.05, 0.0, 0.08, 0.9], Z, [0.03, 0.01, -0.02]),
    f("manis", "Ngọt ngào", "Ẩm thực", [1.15, 0.96, 0.02, 0.05, 0.86], [0.02, 0.0, 0.01], [0.03, 0.0, 0.01]),
    f("renyah", "Sắc nét", "Ẩm thực", [1.18, 1.16, 0.0, 0.05, 0.96], Z, Z),
    f("senja", "Hoàng hôn", "Không khí", [1.12, 1.03, 0.01, 0.12, 0.97], [0.04, 0.0, 0.05], [0.07, 0.01, -0.05]),
    f("neon", "Neon", "Không khí", [1.35, 1.15, 0.0, -0.03, 1.02], [0.03, -0.02, 0.09], [0.04, -0.02, 0.05]),
    f("mimpi", "Mơ màng", "Không khí", [0.95, 0.88, 0.06, 0.03, 0.86], [0.04, 0.01, 0.06], [0.03, 0.0, 0.03]),
    f("hutan", "Rừng xanh", "Không khí", [0.95, 1.06, 0.02, -0.02, 1.0], [-0.01, 0.04, 0.0], [0.01, 0.03, -0.03]),
    f("sejuk", "Mát mẻ", "Tự nhiên", [1.02, 1.02, 0.0, -0.06, 0.9], [0.0, 0.01, 0.03], [-0.01, 0.0, 0.02]),
    f("tenang", "Bình yên", "Tự nhiên", [0.82, 0.95, 0.03, 0.0, 0.92], [0.0, 0.01, 0.02], [0.01, 0.01, 0.0]),
    f("embun", "Sương sớm", "Tự nhiên", [0.96, 0.9, 0.05, -0.04, 0.86], [0.0, 0.02, 0.03], [0.0, 0.02, 0.01]),
    f("madu", "Mật ong", "Tự nhiên", [1.08, 1.0, 0.01, 0.1, 0.9], [0.02, 0.01, -0.01], [0.04, 0.03, -0.03]),
    f("jernih", "Rõ nét", "Tự nhiên", [1.15, 1.16, 0.0, -0.01, 0.98], [0.0, 0.0, 0.01], [0.0, 0.0, 0.0]),
    f("teduh", "Dịu mát", "Tự nhiên", [0.88, 1.04, 0.02, 0.03, 1.06], [0.01, 0.01, 0.0], [0.01, 0.01, -0.02]),
    f("porselen", "Trắng sứ", "Chân dung", [0.86, 0.93, 0.02, 0.01, 0.8], [0.01, 0.0, 0.01], [0.02, 0.01, 0.01]),
    f("merona", "Ửng hồng", "Chân dung", [1.04, 0.95, 0.02, 0.04, 0.86], [0.03, 0.0, 0.01], [0.04, 0.005, 0.02]),
    f("sawo_matang", "Da nâu ấm", "Chân dung", [1.06, 1.07, 0.0, 0.08, 0.96], [0.02, 0.005, -0.01], [0.03, 0.02, -0.02]),
    f("studio", "Studio", "Chân dung", [0.96, 1.14, 0.0, 0.0, 0.9], [0.0, 0.0, 0.01], [0.01, 0.01, 0.01]),
    f("susu", "Trắng sữa", "Chân dung", [0.8, 0.86, 0.06, 0.03, 0.82], [0.02, 0.01, 0.01], [0.02, 0.02, 0.01]),
    f("persik", "Hồng đào", "Chân dung", [1.06, 0.92, 0.03, 0.07, 0.86], [0.04, 0.01, 0.0], [0.05, 0.02, -0.01]),
    f("mawar", "Hoa hồng", "Chân dung", [0.94, 0.97, 0.03, 0.02, 0.92], [0.04, -0.01, 0.03], [0.04, -0.01, 0.02]),
    f("natural_matte", "Lì mịn", "Chân dung", [0.84, 0.9, 0.08, 0.02, 0.96], [0.01, 0.01, 0.01], [0.0, 0.0, 0.0]),
    f("lembah", "Thung lũng", "Phong cảnh", [1.18, 1.1, 0.0, 0.02, 0.98], [0.0, 0.03, 0.01], [0.02, 0.02, -0.03]),
    f("samudra", "Đại dương", "Phong cảnh", [1.16, 1.08, 0.0, -0.07, 0.96], [-0.03, 0.01, 0.05], [-0.02, 0.02, 0.03]),
    f("langit_biru", "Trời xanh", "Phong cảnh", [1.22, 1.04, 0.0, -0.05, 0.9], [0.0, 0.01, 0.03], [-0.02, 0.0, 0.04]),
    f("tropis", "Nhiệt đới", "Phong cảnh", [1.34, 1.08, 0.0, 0.03, 0.92], [0.0, 0.03, 0.04], [0.03, 0.02, -0.04]),
    f("musim_gugur", "Mùa thu", "Phong cảnh", [1.08, 1.08, 0.01, 0.13, 1.0], [0.04, 0.0, -0.03], [0.05, 0.01, -0.06]),
    f("salju", "Tuyết trắng", "Phong cảnh", [0.7, 1.03, 0.02, -0.08, 0.82], [0.0, 0.01, 0.04], [0.0, 0.01, 0.03]),
    f("fajar", "Bình minh", "Phong cảnh", [1.06, 0.96, 0.03, 0.05, 0.92], [0.05, 0.0, 0.06], [0.06, 0.03, -0.02]),
    f("sabana", "Thảo nguyên", "Phong cảnh", [0.96, 1.12, 0.01, 0.1, 0.95], [0.02, 0.02, -0.03], [0.05, 0.04, -0.05]),
    f("kabut_gunung", "Sương núi", "Phong cảnh", [0.66, 0.84, 0.08, -0.03, 0.92], [0.0, 0.02, 0.03], [0.0, 0.01, 0.02]),
    f("zamrud", "Ngọc lục bảo", "Phong cảnh", [1.12, 1.1, 0.0, -0.03, 1.02], [-0.03, 0.05, 0.03], [-0.01, 0.03, 0.0]),
    f("jingga_toska", "Cam xanh ngọc", "Điện ảnh", [1.14, 1.16, 0.0, 0.03, 1.0], [-0.06, 0.03, 0.08], [0.09, 0.02, -0.08]),
    f("layar_lebar", "Màn ảnh rộng", "Điện ảnh", [0.86, 1.18, 0.02, 0.02, 1.04], [-0.01, 0.01, 0.03], [0.03, 0.02, -0.02]),
    f("noir_modern", "Noir hiện đại", "Điện ảnh", [0.5, 1.34, 0.0, -0.04, 1.1], [-0.01, 0.0, 0.03], [0.0, 0.0, 0.01]),
    f("aksi", "Hành động", "Điện ảnh", [0.78, 1.38, 0.0, -0.02, 0.98], [-0.02, 0.01, 0.03], [0.02, 0.02, -0.01]),
    f("fiksi_ilmiah", "Khoa học viễn tưởng", "Điện ảnh", [0.82, 1.16, 0.01, -0.09, 1.02], [-0.05, 0.03, 0.08], [-0.03, 0.03, 0.04]),
    f("epik", "Sử thi", "Điện ảnh", [0.9, 1.24, 0.0, 0.06, 1.05], [0.0, -0.01, 0.02], [0.05, 0.03, -0.03]),
    f("romansa", "Lãng mạn", "Điện ảnh", [0.98, 0.98, 0.04, 0.06, 0.94], [0.04, -0.01, 0.04], [0.05, 0.01, 0.0]),
    f("distopia", "Phản địa đàng", "Điện ảnh", [0.55, 1.2, 0.02, 0.04, 1.08], [0.0, 0.02, -0.01], [0.03, 0.03, -0.04]),
    f("bayangan_ungu", "Bóng tím", "Điện ảnh", [0.95, 1.12, 0.01, 0.0, 1.02], [0.05, -0.02, 0.09], [0.04, 0.03, -0.04]),
    f("barat_liar", "Miền viễn Tây", "Điện ảnh", [0.75, 1.18, 0.03, 0.14, 0.98], [0.03, 0.01, -0.03], [0.05, 0.03, -0.07]),
    f("musim_dingin", "Mùa đông", "Điện ảnh", [0.62, 1.12, 0.01, -0.1, 0.96], [-0.02, 0.01, 0.05], [-0.02, 0.01, 0.04]),
    f("emas_hitam", "Vàng đen", "Điện ảnh", [0.62, 1.3, 0.0, 0.08, 1.06], [0.0, 0.0, 0.0], [0.08, 0.04, -0.06]),
    f("polaroid_lama", "Ảnh flash", "Cổ điển", [0.9, 0.98, 0.09, 0.02, 0.88], [0.02, 0.04, 0.06], [0.06, 0.05, -0.05]),
    f("delapan_puluhan", "Thập niên 80", "Cổ điển", [1.18, 1.02, 0.05, 0.02, 0.94], [0.06, -0.01, 0.08], [0.04, 0.0, 0.02]),
    f("sembilan_puluhan", "Thập niên 90", "Cổ điển", [0.94, 1.06, 0.05, 0.04, 0.96], [0.0, 0.04, 0.02], [0.04, 0.03, -0.03]),
    f("kaset", "Băng cassette", "Cổ điển", [0.8, 0.92, 0.08, -0.02, 0.96], [0.02, 0.0, 0.07], [0.02, 0.02, 0.02]),
    f("koran_lama", "Báo cũ", "Cổ điển", [0.12, 1.06, 0.07, 0.05, 0.96], [0.03, 0.02, -0.01], [0.04, 0.02, -0.05]),
    f("kebun_teh", "Đồi chè", "Cổ điển", [0.84, 0.96, 0.05, 0.03, 0.96], [0.0, 0.05, 0.0], [0.02, 0.04, -0.05]),
    f("album_keluarga", "Album gia đình", "Cổ điển", [0.86, 0.92, 0.08, 0.1, 0.9], [0.05, 0.02, 0.02], [0.04, 0.02, -0.04]),
    f("negatif_lawas", "Tráng chéo", "Cổ điển", [1.2, 1.18, 0.02, 0.0, 0.98], [-0.04, 0.0, 0.1], [0.05, 0.07, -0.1]),
    f("karamel", "Caramel", "Cổ điển", [0.7, 1.02, 0.05, 0.15, 1.0], [0.04, 0.02, -0.02], [0.04, 0.02, -0.05]),
    f("disposable", "Máy ảnh dùng một lần", "Cổ điển", [1.12, 1.12, 0.04, 0.05, 0.86], [0.0, 0.03, 0.04], [0.05, 0.04, -0.02]),
    f("lampu_jalan", "Đèn đường", "Ban đêm", [0.96, 1.14, 0.0, 0.12, 1.06], [0.0, 0.0, 0.05], [0.08, 0.03, -0.08]),
    f("kota_malam", "Phố đêm", "Ban đêm", [1.12, 1.18, 0.0, -0.05, 1.04], [-0.02, 0.0, 0.08], [0.05, 0.01, 0.0]),
    f("tengah_malam", "Nửa đêm", "Ban đêm", [0.72, 1.14, 0.0, -0.12, 1.22], [-0.02, 0.0, 0.06], [-0.03, 0.0, 0.04]),
    f("siber", "Cyberpunk", "Ban đêm", [1.3, 1.2, 0.0, -0.04, 1.04], [0.02, -0.03, 0.12], [0.08, -0.03, 0.06]),
    f("bulan_purnama", "Trăng tròn", "Ban đêm", [0.45, 1.1, 0.02, -0.07, 1.06], [-0.01, 0.01, 0.06], [0.0, 0.01, 0.03]),
    f("pasar_malam", "Chợ đêm", "Ban đêm", [1.26, 1.1, 0.01, 0.08, 0.96], [0.04, 0.0, 0.04], [0.06, 0.02, -0.04]),
    f("bioskop_malam", "Hẻm tối", "Ban đêm", [0.7, 1.26, 0.0, 0.0, 1.24], [-0.01, 0.02, 0.02], [0.02, 0.03, -0.02]),
    f("terang_malam", "Đêm sáng", "Ban đêm", [1.02, 1.02, 0.0, -0.02, 0.72], [0.0, 0.0, 0.02], [0.0, 0.0, 0.0]),
    f("mono_hangat", "Đơn sắc ấm", "Đơn sắc", [0.0, 1.06, 0.02, 0.0, 0.98], [0.03, 0.01, -0.02], [0.03, 0.01, -0.03]),
    f("mono_perak", "Đơn sắc bạc", "Đơn sắc", [0.0, 1.24, 0.03, 0.0, 0.86], [0.0, 0.0, 0.01], [0.01, 0.01, 0.02]),
    f("mono_malam", "Đơn sắc đêm", "Đơn sắc", [0.0, 1.2, 0.0, 0.0, 1.3], [0.0, 0.0, 0.02], [0.0, 0.0, 0.0]),
    f("mono_kabut", "Đơn sắc sương", "Đơn sắc", [0.0, 0.7, 0.14, 0.0, 0.9], [0.0, 0.0, 0.01], [0.0, 0.0, 0.0]),
    f("mono_hijau", "Đơn sắc xanh lá", "Đơn sắc", [0.0, 1.08, 0.02, 0.0, 1.0], [-0.02, 0.05, 0.0], [-0.02, 0.03, -0.02]),
    f("mono_ungu", "Đơn sắc tím", "Đơn sắc", [0.0, 1.06, 0.03, 0.0, 0.98], [0.04, -0.01, 0.08], [0.02, 0.0, 0.03]),
    f("hampir_mono", "Gần đơn sắc", "Đơn sắc", [0.25, 1.12, 0.02, 0.0, 0.98], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
    f("gurih", "Đậm đà", "Ẩm thực", [1.22, 1.1, 0.0, 0.1, 0.94], [0.02, 0.01, -0.02], [0.04, 0.02, -0.03]),
    f("kopi", "Cà phê", "Ẩm thực", [0.82, 1.1, 0.02, 0.12, 1.02], [0.03, 0.01, -0.02], [0.03, 0.01, -0.03]),
    f("buah_segar", "Trái cây tươi", "Ẩm thực", [1.42, 1.04, 0.0, 0.0, 0.9], [0.0, 0.01, 0.0], [0.01, 0.02, -0.01]),
    f("sushi", "Tươi lạnh", "Ẩm thực", [1.1, 1.1, 0.0, -0.04, 0.86], [0.0, 0.01, 0.01], [0.0, 0.01, 0.01]),
    f("panggang", "Nướng", "Ẩm thực", [1.14, 1.2, 0.0, 0.11, 1.04], [0.03, 0.0, -0.02], [0.05, 0.01, -0.04]),
    f("es_krim", "Kem", "Ẩm thực", [1.12, 0.88, 0.05, 0.01, 0.82], [0.03, 0.01, 0.04], [0.03, 0.01, 0.02]),
    f("piknik", "Dã ngoại", "Ẩm thực", [1.2, 1.0, 0.02, 0.05, 0.88], [0.01, 0.03, 0.0], [0.03, 0.03, -0.03]),
    f("badai", "Cơn bão", "Không khí", [0.58, 1.22, 0.0, -0.05, 1.12], [-0.01, 0.01, 0.04], [-0.01, 0.01, 0.02]),
    f("musim_semi", "Mùa xuân", "Không khí", [1.14, 0.94, 0.03, 0.02, 0.86], [0.02, 0.03, 0.02], [0.04, 0.02, 0.01]),
    f("rindu", "Hoài niệm", "Không khí", [0.68, 0.92, 0.07, 0.05, 0.96], [0.03, 0.01, 0.03], [0.03, 0.01, -0.01]),
    f("hening", "Tĩnh lặng", "Không khí", [0.6, 0.9, 0.05, -0.04, 0.98], [0.0, 0.02, 0.03], [0.0, 0.01, 0.01]),
    f("pesta", "Tiệc tùng", "Không khí", [1.4, 1.14, 0.0, 0.02, 0.94], [0.05, -0.02, 0.07], [0.05, 0.0, 0.0]),
    f("magis", "Kỳ ảo", "Không khí", [1.08, 1.0, 0.04, -0.03, 0.94], [0.03, 0.0, 0.1], [0.02, 0.03, 0.05]),
    f("dongeng", "Cổ tích", "Không khí", [1.16, 0.92, 0.05, 0.04, 0.88], [0.02, 0.03, 0.07], [0.06, 0.03, -0.01]),
    f("gersang", "Khô cằn", "Không khí", [0.64, 1.14, 0.03, 0.09, 0.94], [0.01, 0.01, -0.01], [0.04, 0.03, -0.04]),
    Recipe { leaf: true, ..f("inframerah", "Hồng ngoại", "Phong cách", [0.9, 1.08, 0.02, 0.02, 0.92], [0.05, -0.03, 0.03], [0.05, -0.02, 0.02]) },
    f("permen", "Kẹo ngọt", "Phong cách", [1.5, 0.96, 0.02, 0.0, 0.86], [0.04, 0.0, 0.06], [0.03, 0.0, 0.03]),
    f("asam", "Chua sắc", "Phong cách", [1.3, 1.2, 0.0, 0.0, 0.96], [-0.04, 0.05, 0.0], [0.03, 0.07, -0.12]),
    f("logam", "Kim loại", "Phong cách", [0.3, 1.42, 0.01, -0.03, 0.96], [0.0, 0.01, 0.03], [0.01, 0.01, 0.02]),
    f("bubur_warna", "Pastel", "Phong cách", [0.86, 0.74, 0.13, 0.01, 0.82], [0.03, 0.01, 0.05], [0.02, 0.01, 0.01]),
    f("elektrik", "Tia điện", "Phong cách", [1.6, 1.22, 0.0, -0.02, 1.0], [0.02, -0.02, 0.09], [0.02, 0.01, 0.02]),
    Recipe { duo: Some(([0.13, 0.04, 0.36], [1.0, 0.8, 0.42])), ..f("duo_ungu_emas", "Tím vàng", "Phong cách", [0.0, 1.1, 0.0, 0.0, 0.95], Z, Z) },
    Recipe { duo: Some(([0.04, 0.1, 0.42], [1.0, 0.66, 0.8])), ..f("duo_biru_merah_muda", "Xanh hồng", "Phong cách", [0.0, 1.1, 0.0, 0.0, 0.95], Z, Z) },
    Recipe { duo: Some(([0.02, 0.2, 0.18], [0.98, 0.94, 0.78])), ..f("duo_hijau_krem", "Xanh kem", "Phong cách", [0.0, 1.1, 0.0, 0.0, 0.95], Z, Z) },
    Recipe { duo: Some(([0.16, 0.0, 0.03], [1.0, 0.74, 0.66])), ..f("duo_merah", "Đỏ đậm", "Phong cách", [0.0, 1.1, 0.0, 0.0, 0.95], Z, Z) },
    Recipe { duo: Some(([0.0, 0.2, 0.27], [1.0, 0.72, 0.4])), ..f("duo_toska_jingga", "Ngọc cam", "Phong cách", [0.0, 1.1, 0.0, 0.0, 0.95], Z, Z) },
    Recipe { duo: Some(([0.12, 0.0, 0.0], [1.0, 0.86, 0.2])), ..f("duo_api", "Ngọn lửa", "Phong cách", [0.0, 1.1, 0.0, 0.0, 0.95], Z, Z) },
    Recipe { duo: Some(([0.0, 0.05, 0.2], [0.62, 1.0, 0.94])), ..f("duo_lautan", "Biển cả", "Phong cách", [0.0, 1.1, 0.0, 0.0, 0.95], Z, Z) },
    Recipe { duo: Some(([0.1, 0.0, 0.24], [1.0, 0.5, 0.86])), ..f("duo_magenta", "Hồng tím", "Phong cách", [0.0, 1.1, 0.0, 0.0, 0.95], Z, Z) },
];
pub fn recipe(id: &str) -> Option<&'static Recipe> {
    FILTERS.iter().find(|r| r.id == id)
}

fn luma(c: Rgb) -> f32 {
    c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722
}
fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
fn clamp(c: Rgb) -> Rgb {
    c.map(|v| v.clamp(0.0, 1.0))
}

impl Recipe {
    pub fn apply(&self, c: Rgb) -> Rgb {
        let mut c = c.map(|v| v.max(0.0).powf(self.gamma));
        if self.leaf {
            let g = ((c[1] - c[0].max(c[2])) * 3.0).clamp(0.0, 1.0);
            c = mix(c, [c[1] * 1.15, c[0] * 0.75, c[1] * 0.72], g);
        }
        c[0] *= 1.0 + self.warm;
        c[2] *= 1.0 - self.warm;
        c = c.map(|v| (v - 0.5) * self.contrast + 0.5);
        let l = luma(c);
        c = mix([l; 3], c, self.sat);
        let l = l.clamp(0.0, 1.0);
        if let Some((a, b)) = self.duo {
            c = mix(a, b, l * l * (3.0 - 2.0 * l) * 0.5 + l * 0.5);
        }
        for i in 0..3 {
            c[i] += self.shade[i] * (1.0 - l).powi(2) + self.light[i] * l;
            c[i] = self.fade + c[i] * (1.0 - self.fade * 1.4);
        }
        clamp(c)
    }
}

fn to_hsl(c: Rgb) -> Rgb {
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let (l, d) = ((hi + lo) / 2.0, hi - lo);
    if d < 1e-5 {
        return [0.0, 0.0, l];
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-5);
    let h = if hi == c[0] {
        ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if hi == c[1] {
        (c[2] - c[0]) / d + 2.0
    } else {
        (c[0] - c[1]) / d + 4.0
    };
    [h * 60.0, s.min(1.0), l]
}
fn from_hsl(c: Rgb) -> Rgb {
    let [h, s, l] = c;
    let a = s * l.min(1.0 - l);
    [0.0, 8.0, 4.0].map(|n: f32| {
        let k = (n + h / 30.0).rem_euclid(12.0);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    })
}
/// Titik tengah rona tiap warna dalam derajat.
const CENTER: [f32; 9] = [0.0, 30.0, 60.0, 120.0, 180.0, 225.0, 270.0, 315.0, 360.0];

/// Kurva halus tanpa lonjakan (Fritsch-Carlson).
pub fn curve(pts: &[[f32; 2]], x: f32) -> f32 {
    let n = pts.len();
    if n < 2 {
        return x;
    }
    if x <= pts[0][0] {
        return pts[0][1];
    }
    if x >= pts[n - 1][0] {
        return pts[n - 1][1];
    }
    let i = pts.windows(2).position(|w| x <= w[1][0]).unwrap_or(n - 2);
    let slope = |j: usize| (pts[j + 1][1] - pts[j][1]) / (pts[j + 1][0] - pts[j][0]).max(1e-5);
    let tangent = |j: usize| {
        if j == 0 {
            return slope(0);
        }
        if j == n - 1 {
            return slope(n - 2);
        }
        let (a, b) = (slope(j - 1), slope(j));
        if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
    };
    let h = pts[i + 1][0] - pts[i][0];
    let t = (x - pts[i][0]) / h.max(1e-5);
    let (t2, t3) = (t * t, t * t * t);
    ((2.0 * t3 - 3.0 * t2 + 1.0) * pts[i][1] + (t3 - 2.0 * t2 + t) * h * tangent(i) + (3.0 * t2 - 2.0 * t3) * pts[i + 1][1] + (t3 - t2) * h * tangent(i + 1)).clamp(0.0, 1.0)
}

/// Arah di roda warna menjadi geseran RGB yang tidak mengubah terang.
pub fn wheel(x: f32, y: f32) -> Rgb {
    let r = x.hypot(y).min(1.0);
    if r < 1e-4 {
        return Z;
    }
    let c = from_hsl([y.atan2(x).to_degrees().rem_euclid(360.0), 1.0, 0.5]);
    let l = luma(c);
    c.map(|v| (v - l) * r)
}

/// Lift, gamma, dan gain satu saluran.
fn lgg(x: f32, l: f32, m: f32, n: f32) -> f32 {
    let x = (x + l * (1.0 - x)) * n;
    if m == 0.0 { x } else { x.max(0.0).powf((-1.5 * m).exp2()) }
}
fn utama(u: &Utama, c: Rgb) -> Rgb {
    let o: Rgb = std::array::from_fn(|i| c[i] + u.offset[i]);
    let mut c: Rgb = std::array::from_fn(|i| lgg(o[i], u.lift[0] + u.lift[i + 1], u.gamma[0] + u.gamma[i + 1], u.gain[0] * u.gain[i + 1]));
    let berwarna = u.lift[1..] != [0.0; 3] || u.gamma[1..] != [0.0; 3] || u.gain[1..] != [1.0; 3];
    if berwarna && u.lum_mix > 0.0 {
        // Terang yang seharusnya, bila hanya pengatur Y yang dipakai.
        let y = luma(o.map(|v| lgg(v, u.lift[0], u.gamma[0], u.gain[0])));
        let d = (y - luma(c)) * u.lum_mix;
        c = c.map(|v| v + d);
    }
    if u.contrast != 1.0 {
        c = c.map(|v| (v - u.pivot) * u.contrast + u.pivot);
    }
    if u.saturation != 1.0 {
        c = mix([luma(c); 3], c, u.saturation);
    }
    if u.hue != 0.0 {
        // Diputar pada bidang YIQ, sama seperti pengatur Rona.
        let (y, i, q) = (c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114, c[0] * 0.596 - c[1] * 0.274 - c[2] * 0.322, c[0] * 0.211 - c[1] * 0.523 + c[2] * 0.312);
        let (s, k) = (u.hue * std::f32::consts::PI).sin_cos();
        let (i, q) = (i * k - q * s, i * s + q * k);
        c = [y + 0.956 * i + 0.621 * q, y - 0.272 * i - 0.647 * q, y - 1.106 * i + 1.703 * q];
    }
    clamp(c)
}
fn soft_clip(s: &SoftClip, x: f32) -> f32 {
    let lebar = (s.high - s.low) * 0.5;
    // Mendekati batas perlahan; tanpa pelunak langsung dipotong.
    let atas = |x: f32, batas: f32, w: f32| {
        let a = batas - w;
        if w <= 0.0 { x.min(batas) } else if x > a { a + w * (1.0 - (-(x - a) / w).exp()) } else { x }
    };
    -atas(-atas(x, s.high, s.high_soft * lebar), -s.low, s.low_soft * lebar)
}
/// Warna sesudah seluruh rangkaian node.
pub fn warnai(g: &Grade, c: Rgb) -> Rgb {
    crate::simpul::Rencana::baru(g).warna(c)
}

/// Koreksi satu node.
pub(crate) fn isi_grade(g: &Grade, c: Rgb) -> Rgb {
    let mut c = c;
    if g.primaries != Utama::default() {
        c = utama(&g.primaries, c);
    }
    if g.wheels != [[0.0; 3]; 3] {
        let l = luma(c).clamp(0.0, 1.0);
        let w = [(1.0 - l) * (1.0 - l), 4.0 * l * (1.0 - l) * 0.6, l * l];
        for (k, v) in g.wheels.iter().zip(w) {
            let o = wheel(k[0], k[1]);
            for i in 0..3 {
                c[i] += (o[i] * 0.35 + k[2] * 0.3) * v;
            }
        }
        c = clamp(c);
    }
    if g.curves.iter().any(|c| !c.is_empty()) {
        for i in 0..3 {
            let campur = |j: usize, x: f32| {
                let y = curve(&g.curves[j], x);
                if g.curve_mix[j] == 1.0 { y } else { x + (y - x) * g.curve_mix[j] }
            };
            c[i] = campur(i + 1, campur(0, c[i]));
        }
    }
    if g.hsl != [[0.0; 3]; 8] {
        let [h, s, l] = to_hsl(c);
        let i = CENTER.windows(2).position(|w| h <= w[1]).unwrap_or(7);
        let k = ((h - CENTER[i]) / (CENTER[i + 1] - CENTER[i])).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let v: Rgb = std::array::from_fn(|j| g.hsl[i][j] * (1.0 - k) + g.hsl[(i + 1) % 8][j] * k);
        // Abu-abu tidak punya rona, jadi pengaruhnya dipudarkan di sana.
        let m = (s * 3.0).min(1.0);
        let n = from_hsl([(h + v[0] * 30.0 * m).rem_euclid(360.0), (s * (1.0 + v[1] * m)).clamp(0.0, 1.0), (l + v[2] * 0.25 * m * (1.0 - (2.0 * l - 1.0).abs())).clamp(0.0, 1.0)]);
        c = n;
    }
    if g.soft_clip != [SoftClip::default(); 3] {
        c = std::array::from_fn(|i| soft_clip(&g.soft_clip[i], c[i]));
    }
    clamp(c)
}

/// Contoh warna LUT dengan interpolasi trilinear.
fn sample(l: &Lut3d, c: Rgb) -> Rgb {
    let n = l.size as usize;
    let p = clamp(c).map(|v| v * (n - 1) as f32);
    let i = p.map(|v| (v as usize).min(n - 2));
    let k: Rgb = std::array::from_fn(|j| p[j] - i[j] as f32);
    let mut o = Z;
    for q in 0..8 {
        let d = [q & 1, q >> 1 & 1, q >> 2];
        let w: f32 = (0..3).map(|j| if d[j] == 1 { k[j] } else { 1.0 - k[j] }).product();
        let v = l.data[(i[2] + d[2]) * n * n + (i[1] + d[1]) * n + i[0] + d[0]];
        for j in 0..3 {
            o[j] += v[j] * w;
        }
    }
    o
}

const SIZE: usize = 33;
pub fn bake(filter: Option<&Filter>, g: Option<&Grade>, lut: Option<(&Lut3d, f32)>) -> Lut3d {
    let r = filter.and_then(|f| recipe(&f.name).map(|r| (r, f.amount.clamp(0.0, 1.0))));
    let s = (SIZE - 1) as f32;
    let g = g.map(crate::simpul::Rencana::baru);
    let data = (0..SIZE * SIZE * SIZE)
        .into_par_iter()
        .map(|i| {
            let mut c = [(i % SIZE) as f32 / s, (i / SIZE % SIZE) as f32 / s, (i / SIZE / SIZE) as f32 / s];
            if let Some((r, k)) = r {
                c = mix(c, r.apply(c), k);
            }
            if let Some(g) = &g {
                c = g.warna(c);
            }
            if let Some((l, k)) = lut {
                c = mix(c, sample(l, c), k);
            }
            c
        })
        .collect();
    Lut3d { id: Frame::new(0, 0, vec![]).id, size: SIZE as u32, data }
}

/// Cache LUT per kombinasi pengaturan; dipakai pratinjau dan ekspor.
#[derive(Default)]
pub struct Looks {
    files: HashMap<String, Option<Arc<Lut3d>>>,
    baked: HashMap<String, (Arc<Lut3d>, u64)>,
    clock: u64,
}
impl Looks {
    fn file(&mut self, path: &str) -> Result<Arc<Lut3d>> {
        if let Some(Some(l)) = self.files.get(path) {
            return Ok(l.clone());
        }
        if self.files.contains_key(path) {
            anyhow::bail!("Không thể mở tệp LUT: {path}");
        }
        let r = std::fs::read_to_string(path).with_context(|| format!("Không thể mở tệp LUT: {path}")).and_then(|s| Lut3d::parse(&s)).map(Arc::new);
        self.files.insert(path.into(), r.as_ref().ok().cloned());
        r
    }
    /// LUT untuk satu lapisan dan kekuatannya. File .cube murni dipakai apa adanya supaya tetap teliti.
    pub fn get(&mut self, l: &Layer) -> Result<Option<(Arc<Lut3d>, f32)>> {
        let f = l.filter.as_ref().filter(|f| f.amount > 0.0 && recipe(&f.name).is_some());
        let g = l.grade.as_ref().filter(|g| !g.is_empty());
        let file = match l.lut.as_ref().filter(|x| x.amount > 0.0) {
            Some(x) => Some((self.file(&x.path)?, x.amount)),
            None => None,
        };
        if f.is_none() && g.is_none() {
            return Ok(file);
        }
        self.clock += 1;
        let key = format!("{f:?}|{g:?}|{:?}", l.lut);
        if let Some(e) = self.baked.get_mut(&key) {
            e.1 = self.clock;
            return Ok(Some((e.0.clone(), 1.0)));
        }
        let b = Arc::new(bake(f, g, file.as_ref().map(|(l, k)| (&**l, *k))));
        self.baked.insert(key, (b.clone(), self.clock));
        if self.baked.len() > 48 {
            let min = self.clock.saturating_sub(30);
            self.baked.retain(|_, e| e.1 > min);
        }
        Ok(Some((b, 1.0)))
    }
}

// ---------- Otomatis ----------

/// Sebaran kumulatif 256 tingkat per kanal, ditambah terang.
fn spread(f: &Frame) -> [Vec<f32>; 4] {
    let mut h = [const { [0u32; 256] }; 4];
    let mut n = 0u32;
    for p in f.data.chunks_exact(4).step_by(((f.w * f.h) as usize / 60_000).max(1)) {
        for i in 0..3 {
            h[i][p[i] as usize] += 1;
        }
        let l = (p[0] as u32 * 54 + p[1] as u32 * 183 + p[2] as u32 * 19) >> 8;
        h[3][l.min(255) as usize] += 1;
        n += 1;
    }
    h.map(|h| {
        let mut s = 0;
        h.iter()
            .map(|v| {
                s += v;
                s as f32 / n.max(1) as f32
            })
            .collect()
    })
}
fn quantile(c: &[f32], q: f32) -> f32 {
    c.partition_point(|v| *v < q).min(255) as f32 / 255.0
}

/// Koreksi satu klik: terang, kontras, dan keseimbangan warna dari satu gambar.
pub fn auto_color(f: &Frame) -> ColorAdj {
    let c = spread(f);
    let q = |i: usize, k: f32| quantile(&c[i], k);
    let (lo, mid, hi) = (q(3, 0.02), q(3, 0.5), q(3, 0.98));
    // Kejar titik putih dulu, lalu nilai tengah; jangan berlebihan.
    let ev = (0.94 / hi.max(0.05)).log2().min((0.46 / mid.max(0.03)).log2().max(0.0) + 0.25).clamp(-0.6, 1.4);
    let gain = 2f32.powf(ev);
    let range = ((hi - lo) * gain).max(0.05);
    let contrast = ((0.9 / range - 1.0) * 0.6).clamp(-0.1, 0.45);
    let mean = |i: usize| (1..10).map(|k| q(i, k as f32 / 10.0)).sum::<f32>() / 9.0;
    let (r, g, b) = (mean(0), mean(1), mean(2));
    let t = ((b - r) / (r + b).max(0.05) * 2.0).clamp(-0.45, 0.45);
    let tint = ((g - (r + b) / 2.0) / g.max(0.05) * 1.6).clamp(-0.35, 0.35);
    ColorAdj { exposure: ev / 1.5, contrast, saturation: 0.08, temperature: t, tint, shadows: ((0.28 - mid * gain) * 0.8).clamp(0.0, 0.3), ..Default::default() }
}

/// Kurva RGB yang membuat sebaran warna `src` mirip `reference`.
pub fn match_color(src: &Frame, reference: &Frame) -> [Vec<[f32; 2]>; 4] {
    let (a, b) = (spread(src), spread(reference));
    let one = |i: usize| {
        let mut v: Vec<[f32; 2]> = vec![[0.0, 0.0]];
        for q in [0.03, 0.15, 0.35, 0.55, 0.75, 0.9, 0.98] {
            let (x, y) = (quantile(&a[i], q), quantile(&b[i], q));
            let l = v[v.len() - 1];
            if x > l[0] + 0.03 && x < 0.99 {
                v.push([x, y.max(l[1])]);
            }
        }
        let l = v[v.len() - 1];
        v.push([1.0, (l[1] + (1.0 - l[0])).clamp(l[1], 1.0)]);
        v
    };
    [vec![], one(0), one(1), one(2)]
}

/// Warnai gambar kecil untuk kartu filter.
pub fn tint_frame(f: &Frame, r: &Recipe) -> Vec<u8> {
    f.data.chunks_exact(4).flat_map(|p| {
        let c = r.apply([p[0], p[1], p[2]].map(|v| v as f32 / 255.0));
        [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, 255]
    }).collect()
}
