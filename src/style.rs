//! Tipe untuk gaya klip: efek, animasi, mode campuran, gradasi warna, filter, dan pengubah suara.
use crate::model::{TPS, Ticks};
use serde::{Deserialize, Serialize};

/// Enum dengan daftar lengkap dan nama tampilan.
macro_rules! kinds {
    ($(#[$m:meta])* $name:ident { $($(#[$v:meta])* $var:ident = $label:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($(#[$v])* $var),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),*];
            pub fn label(self) -> &'static str {
                match self { $($name::$var => $label),* }
            }
            /// Nama yang dipakai di berkas proyek dan perintah agent.
            pub fn id(self) -> String {
                serde_json::to_value(self).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
            }
        }
    };
}
pub(crate) use kinds;

kinds!(
    /// Efek gambar. Urutannya sama dengan nomor di shader (mulai dari 1).
    FxKind {
        Blur = "Làm mờ",
        MotionBlur = "Mờ chuyển động",
        ZoomBlur = "Mờ thu phóng",
        Glow = "Ánh sáng dịu",
        RgbSplit = "Tách màu RGB",
        Glitch = "Nhiễu glitch",
        Mosaic = "Khảm pixel",
        Grain = "Hạt phim",
        OldFilm = "Phim cũ",
        Vhs = "Băng VHS",
        Shake = "Rung lắc",
        ZoomPulse = "Nhịp thu phóng",
        Flash = "Chớp sáng",
        Mirror = "Gương",
        Kaleido = "Kính vạn hoa",
        Wave = "Sóng",
        Fisheye = "Mắt cá",
        Halftone = "Chấm truyện tranh",
        Neon = "Viền neon",
        Invert = "Âm bản",
        Posterize = "Áp phích",
        LightLeak = "Lọt sáng",
        Letterbox = "Khung điện ảnh",
        Snow = "Tuyết",
        Scanline = "Màn hình CRT",
        Sketch = "Phác thảo chì",
        VBlur = "Làm mờ dọc",
        SpinBlur = "Mờ xoay",
        TiltShift = "Mô hình thu nhỏ",
        EdgeBlur = "Viền mờ",
        FocusPulse = "Lấy nét rung",
        Bokeh = "Bokeh",
        Camcorder = "Máy quay cầm tay",
        FilmStrip = "Cuộn phim",
        Polaroid = "Khung ảnh",
        Super8 = "Phim 8 mm",
        Dust = "Bụi và vết xước",
        Static = "Nhiễu TV",
        CurvedTv = "TV lồi",
        Interlace = "Sọc xen kẽ",
        Swing = "Đung đưa",
        Jump = "Nhảy nảy",
        Roll = "Lắc nghiêng",
        Heartbeat = "Nhịp tim",
        PushIn = "Đẩy chậm vào",
        SlowSpin = "Xoay chậm",
        Handheld = "Cầm tay",
        Strobe = "Đèn chớp",
        Swirl = "Xoáy nước",
        Ripple = "Gợn sóng",
        Bulge = "Phồng lồi",
        Pinch = "Hút lõm",
        Glass = "Kính mờ",
        Shatter = "Kính vỡ",
        Heat = "Hơi nóng",
        GlassBlocks = "Khối kính",
        Underwater = "Dưới đáy biển",
        Tunnel = "Đường hầm",
        TinyPlanet = "Hành tinh nhỏ",
        Split2 = "Chia đôi",
        Split3 = "Chia ba",
        Split4 = "Chia bốn",
        Split9 = "Chia chín",
        PopArt = "Pop art 4 màu",
        Reflection = "Phản chiếu nước",
        BlurFrame = "Khung mờ",
        Rays = "Tia nắng",
        Sparkle = "Sao lấp lánh",
        Rainbow = "Cầu vồng",
        Flare = "Lóe ống kính",
        Disco = "Đèn vũ trường",
        Laser = "Tia laser",
        Spotlight = "Đèn rọi",
        Candle = "Ánh nến",
        Aurora = "Cực quang",
        Rain = "Mưa",
        Fog = "Sương mù",
        Embers = "Tàn lửa",
        Petals = "Cánh hoa",
        Leaves = "Lá rơi",
        Bubbles = "Bong bóng",
        Storm = "Giông bão",
        Fireflies = "Đom đóm",
        Smoke = "Khói",
        Confetti = "Pháo giấy",
        Hearts = "Tim bay",
        Fireworks = "Pháo hoa",
        StarFall = "Mưa sao băng",
        Oil = "Sơn dầu",
        Comic = "Truyện tranh",
        Thermal = "Camera nhiệt",
        NightVision = "Nhìn đêm",
        XRay = "Tia X",
        Duotone = "Hai tông màu",
        Emboss = "Chạm nổi",
        Hatch = "Gạch bóng",
        Game8 = "Game 8-bit",
        Hologram = "Hologram",
        RedOnly = "Chỉ màu đỏ",
        Blueprint = "Bản vẽ xanh",
        Stencil = "Khuôn in",
        Watercolor = "Màu nước",
        Matrix = "Mưa mã",
        Viewfinder = "Kính ngắm",
        BrokenBlocks = "Khối vỡ",
        ScanBar = "Thanh quét",
        Horror = "Kinh dị",
        Flicker = "Chớp tối",
        Binoculars = "Ống nhòm",
        Opening = "Mở màn",
        BodyNeon = "Viền neon cơ thể",
        BodyAura = "Hào quang cơ thể",
        BodyColor = "Nền đen trắng",
        BodyDark = "Nền tối",
        BodyClone = "Bóng phân thân",
        BodyPixel = "Nền điểm ảnh",
        BodyRush = "Nền tốc độ",
        BodyElectric = "Tia điện cơ thể",
        BodyFire = "Lửa cơ thể",
        BodyCutout = "Cắt giấy",
    }
);
impl FxKind {
    /// Efek yang mengikuti siluet orang; butuh pemisahan latar dulu.
    pub fn body(self) -> bool {
        self as u8 >= FxKind::BodyNeon as u8
    }
}

fn half() -> f32 {
    0.5
}
fn one() -> f32 {
    1.0
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Fx {
    pub kind: FxKind,
    #[serde(default = "half")]
    pub amount: f32,
    /// 0 = diam; dipakai efek yang bergerak.
    #[serde(default = "one")]
    pub speed: f32,
}
pub const MAX_FX: usize = 4;

kinds!(
    #[derive(Default)]
    Blend {
        #[default]
        Normal = "Bình thường",
        Darken = "Làm tối",
        Multiply = "Nhân",
        ColorBurn = "Cháy màu",
        Lighten = "Làm sáng",
        Screen = "Lọc sáng",
        Add = "Cộng",
        Overlay = "Lớp phủ",
        SoftLight = "Ánh sáng dịu",
        HardLight = "Ánh sáng gắt",
        Difference = "Khác biệt",
    }
);

kinds!(
    AnimKind {
        Fade = "Mờ dần",
        SlideLeft = "Từ phải",
        SlideRight = "Từ trái",
        SlideUp = "Từ dưới",
        SlideDown = "Từ trên",
        ZoomIn = "Phóng to",
        ZoomOut = "Thu nhỏ",
        Spin = "Xoay",
        Bounce = "Nảy",
        Blur = "Từ mờ",
        Wipe = "Lộ dần",
        Glitch = "Nhiễu glitch",
        Typewriter = "Máy đánh chữ",
        Pulse = "Nhịp đập",
        Sway = "Đung đưa",
        Float = "Lơ lửng",
        Shake = "Rung",
        Rotate = "Xoay liên tục",
        Blink = "Nhấp nháy",
        Heartbeat = "Nhịp tim",
    }
);
impl AnimKind {
    /// Animasi yang berulang sepanjang klip.
    pub fn is_loop(self) -> bool {
        use AnimKind::*;
        matches!(self, Pulse | Sway | Float | Shake | Rotate | Blink | Heartbeat)
    }
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Anim {
    pub kind: AnimKind,
    /// Lama animasi, atau lama satu putaran untuk animasi berulang (detik).
    pub duration: f32,
}
impl Anim {
    pub fn ticks(self) -> Ticks {
        ((self.duration as f64 * TPS as f64) as Ticks).max(1)
    }
}

/// Filter bawaan; daftarnya ada di `look::FILTERS`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Filter {
    pub name: String,
    #[serde(default = "one")]
    pub amount: f32,
}

/// Gradasi lanjutan: delapan warna HSL, kurva, dan roda warna.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Grade {
    /// Merah, jingga, kuning, hijau, toska, biru, ungu, magenta: rona, saturasi, terang (-1..1).
    pub hsl: [[f32; 3]; 8],
    /// Gabungan, merah, hijau, biru. Kosong = lurus. Titik 0..1.
    pub curves: [Vec<[f32; 2]>; 4],
    /// Bayangan, tengah, terang: arah warna x, y dan terang (-1..1).
    pub wheels: [[f32; 3]; 3],
    #[serde(skip_serializing_if = "netral")]
    pub primaries: Utama,
    /// Kekuatan kurva: gabungan, merah, hijau, biru (0..1).
    #[serde(skip_serializing_if = "penuh")]
    pub curve_mix: [f32; 4],
    /// Merah, hijau, biru.
    #[serde(skip_serializing_if = "netral")]
    pub soft_clip: [SoftClip; 3],
    /// Rangkaian node. Kosong = satu node, yaitu koreksi ini sendiri.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graph: Option<Box<crate::simpul::Rangkaian>>,
}
impl Default for Grade {
    fn default() -> Grade {
        Grade { hsl: Default::default(), curves: Default::default(), wheels: Default::default(), primaries: Default::default(), curve_mix: [1.0; 4], soft_clip: Default::default(), graph: None }
    }
}
fn netral<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}
fn penuh(v: &[f32; 4]) -> bool {
    *v == [1.0; 4]
}
/// Roda utama. Tiap roda berisi terang (Y), merah, hijau, biru.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Utama {
    /// -1..1, netral 0.
    pub lift: [f32; 4],
    /// -1..1, netral 0.
    pub gamma: [f32; 4],
    /// 0..4, netral 1.
    pub gain: [f32; 4],
    /// Merah, hijau, biru, -1..1.
    pub offset: [f32; 3],
    /// 0..2, netral 1.
    pub contrast: f32,
    /// Terang yang tidak berubah saat kontras digeser (0..1).
    pub pivot: f32,
    /// 0..2, netral 1.
    pub saturation: f32,
    /// -1..1 = setengah putaran ke tiap arah.
    pub hue: f32,
    /// 1 = warna roda tidak mengubah terang.
    pub lum_mix: f32,
}
impl Default for Utama {
    fn default() -> Utama {
        Utama { lift: [0.0; 4], gamma: [0.0; 4], gain: [1.0; 4], offset: [0.0; 3], contrast: 1.0, pivot: 0.435, saturation: 1.0, hue: 0.0, lum_mix: 1.0 }
    }
}
impl Utama {
    fn sanitized(self) -> Utama {
        let k = |v: f32, a: f32, b: f32, d: f32| if v.is_finite() { v.clamp(a, b) } else { d };
        Utama {
            lift: self.lift.map(|v| k(v, -1.0, 1.0, 0.0)),
            gamma: self.gamma.map(|v| k(v, -1.0, 1.0, 0.0)),
            gain: self.gain.map(|v| k(v, 0.0, 4.0, 1.0)),
            offset: self.offset.map(|v| k(v, -1.0, 1.0, 0.0)),
            contrast: k(self.contrast, 0.0, 2.0, 1.0),
            pivot: k(self.pivot, 0.0, 1.0, 0.435),
            saturation: k(self.saturation, 0.0, 2.0, 1.0),
            hue: k(self.hue, -1.0, 1.0, 0.0),
            lum_mix: k(self.lum_mix, 0.0, 1.0, 1.0),
        }
    }
}
/// Batas gelap dan terang sebuah warna, dengan pelunaknya (0..1).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SoftClip {
    pub low: f32,
    pub low_soft: f32,
    pub high: f32,
    pub high_soft: f32,
}
impl Default for SoftClip {
    fn default() -> SoftClip {
        SoftClip { low: 0.0, low_soft: 0.0, high: 1.0, high_soft: 0.0 }
    }
}
impl SoftClip {
    fn sanitized(self) -> SoftClip {
        let k = |v: f32, a: f32, b: f32, d: f32| if v.is_finite() { v.clamp(a, b) } else { d };
        SoftClip { low: k(self.low, 0.0, 0.45, 0.0), low_soft: k(self.low_soft, 0.0, 1.0, 0.0), high: k(self.high, 0.55, 1.0, 1.0), high_soft: k(self.high_soft, 0.0, 1.0, 0.0) }
    }
}
pub const HUES: [&str; 8] = ["Đỏ", "Cam", "Vàng", "Xanh lá", "Xanh ngọc", "Xanh dương", "Tím", "Hồng tím"];
/// Koreksi dari file proyek. Yang sah tidak berubah; rangkaian yang melingkar atau terlalu panjang dirapikan.
pub(crate) fn grade_rapi<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Grade>, D::Error> {
    Ok(Option::<Grade>::deserialize(d)?.map(|g| g.sanitized()))
}
impl Grade {
    pub fn is_empty(&self) -> bool {
        *self == Grade::default()
    }
    pub fn sanitized(&self) -> Grade {
        let k = |v: f32| if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
        let mut g = self.clone();
        g.hsl.iter_mut().flatten().chain(g.wheels.iter_mut().flatten()).for_each(|v| *v = k(*v));
        g.primaries = g.primaries.sanitized();
        g.curve_mix = g.curve_mix.map(|v| if v.is_finite() { v.clamp(0.0, 1.0) } else { 1.0 });
        g.soft_clip = g.soft_clip.map(SoftClip::sanitized);
        g.graph = g.graph.as_ref().and_then(|r| r.sanitized()).map(Box::new);
        for c in &mut g.curves {
            c.retain(|p| p[0].is_finite() && p[1].is_finite());
            c.iter_mut().flatten().for_each(|v| *v = v.clamp(0.0, 1.0));
            c.sort_by(|a, b| a[0].total_cmp(&b[0]));
            c.dedup_by(|b, a| (b[0] - a[0]).abs() < 1e-3);
            c.truncate(16);
            if c.len() < 2 || (c.len() == 2 && c[0] == [0.0, 0.0] && c[1] == [1.0, 1.0]) {
                c.clear();
            }
        }
        g
    }
}

kinds!(
    /// Cara kata yang sedang diucapkan ditonjolkan.
    #[derive(Default)]
    WordFx {
        #[default]
        Color = "Đổi màu",
        Box = "Khung từ",
        Pop = "Phóng to từ",
        Underline = "Gạch chân",
        Karaoke = "Karaoke",
        Reveal = "Hiện từng từ",
        Single = "Từng từ một",
        Glow = "Phát sáng từ",
        Dim = "Làm mờ từ khác",
    }
);

/// Garis di sekeliling orang yang latarnya dihapus.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Outline {
    pub color: [u8; 3],
    pub width: f32,
}

kinds!(
    #[derive(Default)]
    Voice {
        #[default]
        Off = "Gốc",
        Deep = "Trầm",
        High = "Cao",
        Monster = "Quái vật",
        Robot = "Robot",
        Echo = "Vang",
        Hall = "Hội trường",
        Phone = "Điện thoại",
        Megaphone = "Loa phóng thanh",
        Radio = "Radio cũ",
        Underwater = "Dưới nước",
        LoFi = "Lo-Fi",
        Electronic = "Điện tử",
        Synth = "Tổng hợp",
        Tremble = "Run rẩy",
        Chipmunk = "Sóc chuột",
        Trickster = "Tinh nghịch",
        Elf = "Yêu tinh",
    }
);
kinds!(
    #[derive(Default)]
    Vocals {
        #[default]
        Keep = "Giữ nguyên",
        Remove = "Giảm giọng hát",
        Only = "Chỉ giọng hát",
    }
);

/// Pengolahan suara lanjutan.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    pub voice: Voice,
    /// Setengah nada, -12..12.
    pub pitch: f32,
    pub vocals: Vocals,
    /// Bas, tengah, tinggi dalam dB, -12..12.
    pub eq: [f32; 3],
    /// Samakan kerasnya ke -14 LUFS.
    pub level: bool,
    /// Penguat suara bicara: jernih, rata, dan dekat, 0..1.
    #[serde(skip_serializing_if = "zero")]
    pub enhance: f32,
}
fn zero(v: &f32) -> bool {
    *v == 0.0
}
impl Sound {
    pub fn is_empty(&self) -> bool {
        *self == Sound::default()
    }
    pub fn sanitized(mut self) -> Sound {
        let k = |v: f32| if v.is_finite() { v.clamp(-12.0, 12.0) } else { 0.0 };
        self.pitch = k(self.pitch);
        self.eq = self.eq.map(k);
        self.enhance = if self.enhance.is_finite() { self.enhance.clamp(0.0, 1.0) } else { 0.0 };
        self
    }
}

kinds!(
    /// Balon bicara.
    Bubble {
        Round = "Tròn",
        Box = "Vuông",
        Oval = "Bầu dục",
        Think = "Đám mây suy nghĩ",
        Shout = "Hét lớn",
        Whisper = "Thì thầm",
        Note = "Giấy ghi chú",
        Tag = "Thẻ giá",
    }
);

kinds!(
    /// Susunan layar terbagi.
    Layout {
        TwoH = "2 cột",
        TwoV = "2 hàng",
        ThreeH = "3 cột",
        ThreeV = "3 hàng",
        OneTwo = "1 lớn + 2",
        TwoOne = "2 + 1 lớn",
        Four = "4 ô",
        Six = "6 ô",
        Nine = "9 ô",
        Corner = "Nhỏ ở góc",
    }
);
impl Layout {
    /// Kotak-kotaknya: kiri, atas, lebar, tinggi (0..1).
    pub fn cells(self) -> Vec<[f32; 4]> {
        let grid = |n: usize, m: usize| (0..n * m).map(|i| [(i % n) as f32 / n as f32, (i / n) as f32 / m as f32, 1.0 / n as f32, 1.0 / m as f32]).collect();
        match self {
            Layout::TwoH => grid(2, 1),
            Layout::TwoV => grid(1, 2),
            Layout::ThreeH => grid(3, 1),
            Layout::ThreeV => grid(1, 3),
            Layout::OneTwo => vec![[0.0, 0.0, 0.62, 1.0], [0.62, 0.0, 0.38, 0.5], [0.62, 0.5, 0.38, 0.5]],
            Layout::TwoOne => vec![[0.38, 0.0, 0.62, 1.0], [0.0, 0.0, 0.38, 0.5], [0.0, 0.5, 0.38, 0.5]],
            Layout::Four => grid(2, 2),
            Layout::Six => grid(3, 2),
            Layout::Nine => grid(3, 3),
            Layout::Corner => vec![[0.0, 0.0, 1.0, 1.0], [0.68, 0.66, 0.29, 0.29], [0.03, 0.66, 0.29, 0.29]],
        }
    }
}
