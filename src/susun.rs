//! Penyusunan shader: merakitnya dari bagian yang dipakai saja, dan mencari tahu shader mana yang membuat driver crash.
//!
//! Compiler shader di sebagian driver (issue #33) crash dan ikut mematikan CanCut, jadi galatnya tidak bisa
//! ditangkap. Sebelum setiap penyusunan sebuah tanda ditulis ke `log/shader-mulai.json`. Bila tanda itu masih ada
//! saat CanCut dibuka lagi, fitur yang shadernya sedang disusun dimatikan sampai versi berikutnya, supaya proyek
//! tetap bisa dibuka. Tanda dan log hanya memuat nama bagian shader, bukan isi proyek.
use crate::catatan;
use crate::grafis::Henti;
use crate::model::FxKind;
use eframe::wgpu::Backend;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

// ---------- Bagian shader ----------

/// Efek nomor 1 sampai 26, dan rangka yang dipakai semua efek.
pub const FX: u8 = 1;
pub const WARNA: u8 = 2;
/// Kulit, wajah, siluet orang, layar hijau, dan pengurang bintik.
pub const ORANG: u8 = 4;
/// Masker, usapan transisi, dan mode campuran.
pub const BENTUK: u8 = 8;
/// Efek nomor 27 ke atas (efek.wgsl).
pub const EFEK: u8 = 16;
/// Bentuk usapan nomor 11 ke atas (efek.wgsl).
pub const USAP: u8 = 32;
/// Perata gambar untuk buram gerak (rata.wgsl).
pub const GERAK: u8 = 64;
const BAGIAN: [(u8, &str, &str); 7] = [
    (FX, "FX", "hiệu ứng"),
    (WARNA, "WARNA", "điều chỉnh màu"),
    (ORANG, "ORANG", "làm đẹp, màn hình xanh và tách nền"),
    (BENTUK, "BENTUK", "mặt nạ, chuyển cảnh quét và chế độ hòa trộn"),
    (EFEK, "EFEK", "thư viện hiệu ứng"),
    (USAP, "USAP", "hình dạng chuyển cảnh quét"),
    (GERAK, "GERAK", "nhòe chuyển động"),
];

/// Bagian shader yang dibutuhkan satu lapisan. Kosong = shader dasar.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Perlu {
    pub grup: u8,
    /// Satu bit untuk tiap nomor efek.
    #[serde(with = "heksa")]
    pub jenis: u128,
}
mod heksa {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    pub fn serialize<S: Serializer>(v: &u128, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{v:x}"))
    }
    pub fn deserialize<'d, D: Deserializer<'d>>(d: D) -> Result<u128, D::Error> {
        u128::from_str_radix(&String::deserialize(d)?, 16).map_err(D::Error::custom)
    }
}
impl Perlu {
    pub const DASAR: Perlu = Perlu { grup: 0, jenis: 0 };
    /// Semua kecuali efek.wgsl.
    pub const RINGAN: Perlu = Perlu { grup: FX | WARNA | ORANG | BENTUK, jenis: u128::MAX };
    pub const LENGKAP: Perlu = Perlu { grup: FX | WARNA | ORANG | BENTUK | EFEK | USAP, jenis: u128::MAX };

    pub fn efek(&mut self, nomor: u32) {
        self.jenis |= 1 << nomor;
        self.grup |= if nomor > FxKind::VBlur as u32 { FX | EFEK } else { FX };
    }
    pub fn kosong(self) -> bool {
        self == Perlu::DASAR
    }
    pub fn memuat(self, lain: Perlu) -> bool {
        self.grup & lain.grup == lain.grup && self.jenis & lain.jenis == lain.jenis
    }
    pub(crate) fn besar(self) -> u32 {
        self.grup.count_ones() * 8 + self.jenis.count_ones()
    }
    fn nomor(self) -> impl Iterator<Item = u32> {
        (0..128).filter(move |i| self.jenis >> i & 1 == 1)
    }
    fn efek_label(self) -> Vec<&'static str> {
        self.nomor().filter_map(|n| FxKind::ALL.get((n as usize).checked_sub(1)?)).map(|k| k.label()).collect()
    }
    /// Nama untuk log.
    pub fn nama(self) -> String {
        match self {
            Perlu::DASAR => return "lapisan dasar".into(),
            Perlu::RINGAN => return "lapisan ringan utuh".into(),
            Perlu::LENGKAP => return "lapisan lengkap utuh".into(),
            _ => {}
        }
        let mut v: Vec<&str> = BAGIAN.iter().filter(|b| self.grup & b.0 != 0).map(|b| b.1).collect();
        let l = self.efek_label().join(", ");
        v.extend((!l.is_empty()).then_some(l.as_str()));
        format!("lapisan {}", v.join("+"))
    }
    /// Nama untuk pengguna.
    pub fn fitur(self) -> String {
        let mut v: Vec<String> = self.efek_label().iter().map(|l| format!("hiệu ứng {l}")).collect();
        let utama = if v.is_empty() { u8::MAX } else { !(FX | EFEK) };
        v.extend(BAGIAN.iter().filter(|b| self.grup & utama & b.0 != 0).map(|b| b.2.to_string()));
        v.join(", ")
    }
}

impl std::ops::BitOr for Perlu {
    type Output = Perlu;
    fn bitor(self, b: Perlu) -> Perlu {
        Perlu { grup: self.grup | b.grup, jenis: self.jenis | b.jenis }
    }
}
impl std::ops::BitAnd for Perlu {
    type Output = Perlu;
    fn bitand(self, b: Perlu) -> Perlu {
        Perlu { grup: self.grup & b.grup, jenis: self.jenis & b.jenis }
    }
}

/// Isi shader yang hanya memuat bagian `p`.
pub fn rakit(p: Perlu) -> String {
    let mut out = String::with_capacity(48 << 10);
    saring_bagian(include_str!("shader.wgsl"), p, &mut out);
    if p.grup & (EFEK | USAP) != 0 {
        saring_bagian(include_str!("efek.wgsl"), p, &mut out);
    }
    // Pengganti kosong untuk bagian efek.wgsl yang tidak dimuat.
    saring_bagian(include_str!("ringan.wgsl"), p, &mut out);
    out
}
fn saring_bagian(asli: &str, p: Perlu, out: &mut String) {
    let ada = |s: &str| s.split_whitespace().any(|w| p.grup & BAGIAN.iter().find(|b| b.1 == w).unwrap_or_else(|| panic!("bagian shader tidak dikenal: {w}")).0 != 0);
    let mut buka: Vec<bool> = vec![];
    // Di dalam switch nomor efek: lekuk barisnya, dan kasus yang sedang dibuang.
    let (mut pilih, mut tunggu, mut buang) = (None::<usize>, false, 0i32);
    for l in asli.lines() {
        if let Some(t) = l.trim_start().strip_prefix("//#") {
            match t.split_once(' ').unwrap_or((t, "")) {
                ("bila", s) => buka.push(ada(s)),
                ("tanpa", s) => buka.push(!ada(s)),
                ("akhir", _) => drop(buka.pop()),
                ("jenis", _) => tunggu = true,
                _ => panic!("penanda shader tidak dikenal: {l}"),
            }
            continue;
        }
        if buka.contains(&false) {
            tunggu = false;
            continue;
        }
        let lekuk = l.len() - l.trim_start().len();
        let kurung = l.matches('{').count() as i32 - l.matches('}').count() as i32;
        if buang > 0 {
            buang += kurung;
            continue;
        }
        if std::mem::take(&mut tunggu) {
            pilih = Some(lekuk);
        } else if pilih == Some(lekuk) && l.trim() == "}" {
            pilih = None;
        } else if pilih.is_some_and(|k| lekuk == k + 2)
            && let Some((nomor, _)) = l.trim_start().strip_prefix("case ").and_then(|s| s.split_once(':'))
            && !nomor.split(',').any(|n| p.jenis >> n.trim().parse::<u32>().unwrap() & 1 == 1)
        {
            buang = kurung;
            continue;
        }
        out.push_str(l);
        out.push('\n');
    }
    assert!(buka.is_empty(), "penanda shader tidak ditutup");
}

// ---------- Keadaan antar pembukaan ----------

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Keadaan {
    versi: String,
    /// Compiler driver ini pernah crash: shader selalu dipecah sekecil mungkin.
    rapuh: bool,
    mati: Perlu,
    /// Banyaknya crash karena efek.
    kali: u32,
    /// Penyusunan yang terputus tanpa bukti crash. Baru dianggap crash bila terulang.
    ragu: String,
}
/// Satu shader yang sedang disusun.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tanda {
    pub nama: String,
    /// Dibutuhkan untuk membuka CanCut, jadi tidak bisa dimatikan.
    pub inti: bool,
    /// Fitur yang memintanya.
    pub minta: Perlu,
    pub jalur: String,
    /// Tumpukan memori utas penyusunnya (KB).
    tumpukan: u64,
    urut: u64,
}
impl Tanda {
    pub fn inti(nama: impl Into<String>, jalur: Backend) -> Tanda {
        Tanda { nama: nama.into(), inti: true, jalur: format!("{jalur:?}"), ..Default::default() }
    }
    pub fn fitur(nama: impl Into<String>, minta: Perlu, jalur: Backend) -> Tanda {
        Tanda { nama: nama.into(), inti: minta.kosong(), minta, jalur: format!("{jalur:?}"), ..Default::default() }
    }
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Buku {
    aktif: BTreeMap<usize, Tanda>,
    selesai: String,
    urut: u64,
}
/// Yang sempat dicatat saat crash.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Sinyal {
    /// Tempat tanda milik utas yang crash. None = utas lain.
    tempat: Option<usize>,
    sinyal: u32,
    kode: i64,
    habis: bool,
    /// Sisa tumpukan (KB). Hanya diketahui untuk utas penyusun.
    sisa: i64,
}
impl Sinyal {
    fn baca(s: &str) -> Option<Sinyal> {
        let v: Vec<i64> = s.split_whitespace().map_while(|w| w.parse().ok()).collect();
        let [t, sinyal, kode, habis, sisa] = v[..] else { return None };
        Some(Sinyal { tempat: usize::try_from(t).ok(), sinyal: sinyal as u32, kode, habis: habis == 1, sisa })
    }
    fn catatan(self) -> String {
        let s = if cfg!(windows) { format!("kode 0x{:08X}", self.sinyal) } else { format!("sinyal {} kode {}", self.sinyal, self.kode) };
        match self.tempat {
            Some(_) => format!("{s}; tumpukan memori habis: {}, tersisa {} KB", if self.habis { "ya" } else { "tidak" }, self.sisa),
            None => format!("{s} di utas lain"),
        }
    }
}

/// Pembukaan sebelumnya berhenti saat menyusun shader.
#[derive(Clone, PartialEq, Debug)]
pub struct Hasil {
    pub inti: bool,
    /// Fitur yang sekarang dimatikan, dengan nama untuk pengguna.
    pub fitur: Option<String>,
}

fn olah(ada: Option<Keadaan>, versi: &str, buku: Buku, sinyal: Option<Sinyal>, henti: Option<Henti>) -> (Keadaan, Option<Hasil>, Vec<String>) {
    let mut k = ada.filter(|k| k.versi == versi).unwrap_or(Keadaan { versi: versi.into(), ..Default::default() });
    let akhir = buku.aktif.values().max_by_key(|t| t.urut);
    let (tanda, pasti) = match (sinyal.map(|s| s.tempat), henti.map(|h| h.alasan)) {
        (Some(Some(t)), _) => (buku.aktif.get(&t), true),
        (Some(None), _) => (akhir, false),
        // Android: crash di kode asli, atau tidak merespons.
        (None, Some(5 | 6)) => (akhir, true),
        (None, Some(_)) => (None, false),
        (None, None) => (akhir, false),
    };
    let mut log = vec![];
    if let Some(s) = sinyal {
        log.push(s.catatan());
    }
    let Some(t) = tanda else {
        if sinyal.is_some() {
            let s = if buku.selesai.is_empty() { "belum ada" } else { &buku.selesai };
            log.push(format!("tidak ada shader yang sedang disusun; terakhir selesai: {s}"));
        }
        return (k, None, log);
    };
    let sebelum = if buku.selesai.is_empty() { String::new() } else { format!("; terakhir selesai: {}", buku.selesai) };
    log.push(format!("{} saat menyusun shader: {} ({}, tumpukan utas {} KB){sebelum}", if pasti { "crash" } else { "terputus" }, t.nama, t.jalur, t.tumpukan));
    if t.inti {
        return (k, Some(Hasil { inti: true, fitur: None }), log);
    }
    if !pasti && k.ragu != t.nama {
        k.ragu = t.nama.clone();
        return (k, None, log);
    }
    k.ragu.clear();
    k.rapuh = true;
    let fitur = k.matikan(t.minta);
    if let Some(f) = &fitur {
        log.push(format!("dimatikan: {f}"));
    }
    (k, Some(Hasil { inti: false, fitur }), log)
}
impl Keadaan {
    /// Matikan satu fitur dari yang diminta: efeknya dulu, lalu bagian yang paling berat.
    fn matikan(&mut self, minta: Perlu) -> Option<String> {
        let jenis = minta.jenis & !self.mati.jenis;
        if jenis != 0 {
            self.mati.jenis |= jenis;
            self.kali += 1;
            if self.kali >= 3 {
                // Bukan salah satu efek tertentu.
                self.mati.grup |= FX | EFEK;
                return Some("tất cả hiệu ứng".into());
            }
            return Some(Perlu { grup: 0, jenis }.fitur());
        }
        let g = [USAP, ORANG, WARNA, BENTUK, GERAK].into_iter().find(|g| minta.grup & !self.mati.grup & g != 0)?;
        self.mati.grup |= g;
        Some(Perlu { grup: g, jenis: 0 }.fitur())
    }
    /// (yang boleh disusun, yang dilewati)
    fn saring(&self, p: Perlu) -> (Perlu, Perlu) {
        let mut b = Perlu { grup: p.grup & !self.mati.grup, jenis: p.jenis & !self.mati.jenis };
        if b.grup & FX == 0 {
            b.jenis = 0;
        }
        let berat = b.nomor().any(|n| n > FxKind::VBlur as u32);
        if b.jenis == 0 {
            b.grup &= !(FX | EFEK);
        } else if !berat {
            b.grup &= !EFEK;
        }
        if b.grup & BENTUK == 0 {
            b.grup &= !USAP;
        }
        (b, Perlu { grup: p.grup & !b.grup, jenis: p.jenis & !b.jenis })
    }
}

fn tempat(data: &Path, n: &str) -> PathBuf {
    data.join("log").join(n)
}
const KEADAAN: &str = "shader.json";
const MULAI: &str = "shader-mulai.json";
const SINYAL: &str = "shader-sinyal.txt";
fn baca<T: for<'a> Deserialize<'a>>(data: &Path, n: &str) -> Option<T> {
    serde_json::from_slice(&std::fs::read(tempat(data, n)).ok()?).ok()
}
fn tulis(data: &Path, k: &Keadaan) {
    let _ = serde_json::to_vec(k).map_err(anyhow::Error::from).and_then(|b| crate::store::write_atomic(&tempat(data, KEADAAN), &b));
}
fn kunci(data: &Path) -> Option<File> {
    let f = File::options().create(true).truncate(false).write(true).open(tempat(data, "shader.lock")).ok()?;
    f.try_lock().ok()?;
    Some(f)
}
/// Olah tanda dari pembukaan sebelumnya, lalu hapus. `henti` hanya kabar berhenti yang belum pernah diolah.
pub fn periksa(data: &Path, versi: &str, henti: Option<Henti>) -> Option<Hasil> {
    // Tanda milik CanCut lain yang masih terbuka tidak disentuh.
    let _kunci = kunci(data)?;
    let sinyal = std::fs::read_to_string(tempat(data, SINYAL)).ok().and_then(|s| Sinyal::baca(&s));
    let (k, hasil, log) = olah(baca(data, KEADAAN), versi, baca(data, MULAI).unwrap_or_default(), sinyal, henti);
    log.iter().for_each(|l| catatan::catat(l));
    tulis(data, &k);
    for n in [MULAI, SINYAL] {
        let _ = std::fs::remove_file(tempat(data, n));
    }
    hasil
}

/// Fitur yang akan dimatikan pada pembukaan berikutnya, tanpa mengubah apa pun. Untuk proses pelapor crash.
pub fn intip(data: &Path) -> Option<String> {
    let buku: Buku = baca(data, MULAI)?;
    // CanCut yang crash baru menulis kodenya setelah pelapor ini dipanggil.
    let batas = std::time::Instant::now();
    while !buku.aktif.is_empty() && !tempat(data, SINYAL).exists() && batas.elapsed().as_millis() < 1500 {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let sinyal = Sinyal::baca(&std::fs::read_to_string(tempat(data, SINYAL)).ok()?);
    let k: Option<Keadaan> = baca(data, KEADAAN);
    let versi = k.as_ref().map_or(String::new(), |k| k.versi.clone());
    olah(k, &versi, buku, sinyal, None).1?.fitur
}

// ---------- CanCut yang sedang berjalan ----------

struct Penanda {
    data: PathBuf,
    /// Terkunci selama CanCut terbuka. None = CanCut lain yang memegang tandanya.
    kunci: Option<File>,
    k: Keadaan,
    buku: Buku,
}
static KINI: Mutex<Option<Penanda>> = Mutex::new(None);
fn kini<T>(f: impl FnOnce(&mut Penanda) -> T) -> Option<T> {
    KINI.lock().unwrap_or_else(|e| e.into_inner()).as_mut().map(f)
}
impl Penanda {
    /// Berkas biasa sudah cukup: yang mati hanya prosesnya, bukan perangkatnya.
    fn simpan(&self) {
        if self.kunci.is_some() {
            let _ = serde_json::to_vec(&self.buku).map(|b| std::fs::write(tempat(&self.data, MULAI), b));
        }
    }
}
/// Mulai menandai penyusunan shader di folder data ini. Sebelum dipanggil, tidak ada yang ditulis.
pub fn pasang(data: &Path, versi: &str) {
    lepas();
    let k = baca::<Keadaan>(data, KEADAAN).filter(|k| k.versi == versi).unwrap_or(Keadaan { versi: versi.into(), ..Default::default() });
    let p = Penanda { data: data.into(), kunci: kunci(data), k, buku: Buku::default() };
    #[cfg(target_os = "android")]
    if p.kunci.is_some() {
        sinyal::pasang(&tempat(data, SINYAL));
    }
    *KINI.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
}
/// CanCut ditutup dengan benar: penyusunan yang belum selesai bukan crash.
pub fn lepas() {
    if let Some(p) = KINI.lock().unwrap_or_else(|e| e.into_inner()).take()
        && p.kunci.is_some()
    {
        let _ = std::fs::remove_file(tempat(&p.data, MULAI));
    }
}
/// Driver ini pernah crash saat menyusun shader.
pub fn rapuh() -> bool {
    kini(|p| p.k.rapuh).unwrap_or_default()
}
/// Fitur yang sedang dimatikan, dengan nama untuk pengguna.
pub fn mati() -> Option<String> {
    kini(|p| p.k.mati).filter(|m| !m.kosong()).map(|m| if m.grup & FX != 0 { Perlu { jenis: 0, grup: m.grup & !EFEK }.fitur() } else { m.fitur() })
}
/// Buang fitur yang dimatikan. Mengembalikan (yang boleh disusun, yang dilewati).
pub fn saring(p: Perlu) -> (Perlu, Perlu) {
    kini(|s| s.k.saring(p)).unwrap_or((p, Perlu::DASAR))
}
/// Pengguna ingin mencoba lagi fitur yang dimatikan.
pub fn nyalakan() {
    kini(|p| {
        (p.k.mati, p.k.kali) = (Perlu::DASAR, 0);
        p.k.ragu.clear();
        tulis(&p.data, &p.k);
    });
}
/// Driver menolak shader ini tanpa crash: matikan satu fiturnya sampai CanCut ditutup. Salah bila tidak ada yang bisa dimatikan.
pub fn tolak(minta: Perlu) -> bool {
    let f = kini(|p| p.k.matikan(minta)).flatten();
    if let Some(f) = &f {
        catatan::catat(&format!("dimatikan sampai CanCut ditutup: {f}"));
    }
    f.is_some()
}

const BANYAK: usize = 8;
/// Nomor utas penyusun dan batas tumpukannya. Dibaca penangkap sinyal, jadi tanpa kunci.
static UTAS: [[AtomicU64; 3]; BANYAK] = [const { [const { AtomicU64::new(0) }; 3] }; BANYAK];

/// Tandai penyusunan yang dimulai di utas ini. Pasangannya `selesai`.
pub fn mulai(mut t: Tanda) -> Option<usize> {
    let (bawah, atas) = utas::siapkan();
    t.tumpukan = (atas - bawah) >> 10;
    kini(|p| {
        let i = (0..BANYAK).find(|i| !p.buku.aktif.contains_key(i))?;
        for (a, v) in UTAS[i].iter().zip([utas::nomor(), bawah, atas]) {
            a.store(v, SeqCst);
        }
        p.buku.urut += 1;
        t.urut = p.buku.urut;
        p.buku.aktif.insert(i, t);
        p.simpan();
        Some(i)
    })
    .flatten()
}
pub fn selesai(i: Option<usize>) {
    let Some(i) = i else { return };
    kini(|p| {
        if let Some(t) = p.buku.aktif.remove(&i) {
            if p.k.ragu == t.nama {
                p.k.ragu.clear();
                tulis(&p.data, &p.k);
            }
            p.buku.selesai = t.nama;
            UTAS[i][0].store(0, SeqCst);
            p.simpan();
        }
    });
}
/// Tanda untuk shader wgpu dan egui, yang disusun sebelum bagian CanCut dimulai.
static AWAL: Mutex<Option<usize>> = Mutex::new(None);
pub fn mulai_awal(jalur: Backend) {
    selesai_awal();
    *AWAL.lock().unwrap() = mulai(Tanda::inti("wgpu dan egui", jalur));
}
pub fn selesai_awal() {
    selesai(AWAL.lock().unwrap().take());
}

/// Tumpukan utas penyusun. Utas biasa hanya 2 MB, dan compiler driver bisa sangat dalam.
const TUMPUKAN: usize = 16 << 20;
fn jalankan<T>(t: Tanda, f: impl FnOnce() -> T) -> Option<T> {
    let i = mulai(t.clone());
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    selesai(i);
    match r {
        Ok(r) => Some(r),
        Err(_) if !t.inti => {
            catatan::catat(&format!("shader ditolak driver: {} ({})", t.nama, t.jalur));
            None
        }
        Err(e) => std::panic::resume_unwind(e),
    }
}
/// Susun di utas bertumpukan besar dan tunggu sampai selesai. None = ditolak driver.
///
/// Aman untuk OpenGL: wgpu memasang konteksnya di utas mana pun yang memanggil dan melepasnya lagi sesudahnya,
/// sedangkan utas pemanggil hanya menunggu.
pub fn tunggu<T: Send>(t: Tanda, f: impl FnOnce() -> T + Send) -> Option<T> {
    let mut f = Some(f);
    let r = std::thread::scope(|s| {
        let (g, u) = (&mut f, t.clone());
        // Bila utas baru tidak bisa dibuat, `f` masih ada dan dikerjakan di bawah.
        let h = std::thread::Builder::new().name("susun-shader".into()).stack_size(TUMPUKAN).spawn_scoped(s, move || g.take().and_then(|f| jalankan(u, f)));
        h.ok().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
    });
    match f {
        Some(f) => jalankan(t, f),
        None => r.flatten(),
    }
}
/// Susun di belakang layar. `jadi` selalu dipanggil; None = ditolak driver.
pub fn latar<T>(t: Tanda, f: impl FnOnce() -> T + Send + 'static, jadi: impl FnOnce(Option<T>) + Send + 'static) {
    let kerja = Arc::new(Mutex::new(Some(move || jadi(jalankan(t, f)))));
    let k = kerja.clone();
    let ambil = |k: &Mutex<Option<_>>| k.lock().unwrap_or_else(|e| e.into_inner()).take();
    let r = std::thread::Builder::new().name("susun-shader".into()).stack_size(TUMPUKAN).spawn(move || {
        if let Some(f) = ambil(&k) {
            f();
        }
    });
    if r.is_err()
        && let Some(f) = ambil(&kerja)
    {
        f();
    }
}

mod utas {
    #[cfg(target_os = "android")]
    pub fn nomor() -> u64 {
        unsafe { libc::gettid() as u64 }
    }
    #[cfg(target_os = "android")]
    pub fn siapkan() -> (u64, u64) {
        unsafe extern "C" {
            fn pthread_getattr_np(t: libc::pthread_t, a: *mut libc::pthread_attr_t) -> i32;
            fn pthread_attr_getstack(a: *const libc::pthread_attr_t, bawah: *mut *mut libc::c_void, besar: *mut libc::size_t) -> i32;
        }
        unsafe {
            let mut a: libc::pthread_attr_t = std::mem::zeroed();
            let (mut b, mut n) = (std::ptr::null_mut(), 0);
            if pthread_getattr_np(libc::pthread_self(), &mut a) != 0 {
                return (0, 0);
            }
            pthread_attr_getstack(&a, &mut b, &mut n);
            libc::pthread_attr_destroy(&mut a);
            (b as u64, b as u64 + n as u64)
        }
    }
    #[cfg(windows)]
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
        fn GetCurrentThreadStackLimits(bawah: *mut usize, atas: *mut usize);
        fn SetThreadStackGuarantee(besar: *mut u32) -> i32;
    }
    #[cfg(windows)]
    pub fn nomor() -> u64 {
        unsafe { GetCurrentThreadId() as u64 }
    }
    #[cfg(windows)]
    pub fn siapkan() -> (u64, u64) {
        let (mut a, mut b) = (0, 0);
        // Sisakan tempat untuk mencatat bila tumpukannya habis.
        let mut sisa = 64 << 10;
        unsafe {
            SetThreadStackGuarantee(&mut sisa);
            GetCurrentThreadStackLimits(&mut a, &mut b);
        }
        (a as u64, b as u64)
    }
    #[cfg(not(any(windows, target_os = "android")))]
    pub fn nomor() -> u64 {
        0
    }
    #[cfg(not(any(windows, target_os = "android")))]
    pub fn siapkan() -> (u64, u64) {
        (0, 0)
    }
}
/// Tempat tanda milik utas ini dan batas bawah tumpukannya. Aman dipanggil dari penangkap crash.
fn utas_ini() -> Option<(usize, u64)> {
    let n = utas::nomor();
    UTAS.iter().position(|u| n != 0 && u[0].load(SeqCst) == n).map(|i| (i, UTAS[i][1].load(SeqCst)))
}

/// Windows mengabarkan crash di utas ini.
#[cfg(windows)]
pub fn rekam(kode: u32) {
    let sini = 0u8;
    let (t, bawah) = utas_ini().map_or((-1, 0), |u| (u.0 as i64, u.1));
    let sisa = (&raw const sini as u64).saturating_sub(bawah) >> 10;
    // Kunci bisa sedang dipegang utas yang crash.
    let Some(d) = KINI.try_lock().ok().and_then(|p| p.as_ref().filter(|p| p.kunci.is_some()).map(|p| p.data.clone())) else { return };
    let _ = std::fs::write(tempat(&d, SINYAL), format!("{t} {kode} 0 {} {sisa}\n", (kode == 0xC000_00FD) as u8));
}

/// Android 10 dan 11 tidak menyimpan jejak crash, jadi sinyalnya ditangkap sendiri lalu diteruskan ke Android.
#[cfg(target_os = "android")]
mod sinyal {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

    const SEMUA: [i32; 5] = [libc::SIGSEGV, libc::SIGBUS, libc::SIGILL, libc::SIGFPE, libc::SIGABRT];
    static BERKAS: OnceLock<CString> = OnceLock::new();
    static LAMA: OnceLock<Vec<libc::sigaction>> = OnceLock::new();

    pub fn pasang(f: &Path) {
        if BERKAS.set(CString::new(f.as_os_str().as_bytes()).unwrap_or_default()).is_err() {
            return;
        }
        unsafe {
            let lama = SEMUA.map(|s| {
                let mut l: libc::sigaction = std::mem::zeroed();
                libc::sigaction(s, std::ptr::null(), &mut l);
                l
            });
            let _ = LAMA.set(lama.to_vec());
            for s in SEMUA {
                let mut a: libc::sigaction = std::mem::zeroed();
                a.sa_sigaction = tangkap as *const () as usize;
                // Tumpukannya sendiri bisa sudah habis; Android menyediakan tumpukan cadangan untuk setiap utas.
                a.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
                libc::sigaction(s, &a, std::ptr::null_mut());
            }
        }
    }
    unsafe fn puncak(c: *mut libc::c_void) -> u64 {
        let c = c as *const libc::ucontext_t;
        #[cfg(target_arch = "aarch64")]
        return unsafe { (*c).uc_mcontext.sp as u64 };
        #[cfg(target_arch = "x86_64")]
        return unsafe { (*c).uc_mcontext.gregs[libc::REG_RSP as usize] as u64 };
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        return 0;
    }
    /// Hanya memakai fungsi yang aman di dalam penangkap sinyal: tanpa memesan memori dan tanpa kunci.
    unsafe extern "C" fn tangkap(s: i32, i: *mut libc::siginfo_t, c: *mut libc::c_void) {
        static SEKALI: AtomicBool = AtomicBool::new(false);
        unsafe {
            if !SEKALI.swap(true, SeqCst)
                && let Some(f) = BERKAS.get()
            {
                let (sp, alamat) = (puncak(c), (*i).si_addr() as u64);
                let (t, sisa, habis) = match super::utas_ini() {
                    Some((t, bawah)) => {
                        let sisa = sp as i64 - bawah as i64;
                        // Halaman penjaga ada tepat di bawah tumpukan; fungsi berbingkai besar bisa melompat agak jauh.
                        let penjaga = s != libc::SIGABRT && alamat.wrapping_sub(bawah.wrapping_sub(256 << 10)) < (260 << 10);
                        (t as i64, sisa >> 10, sisa < 4096 || penjaga)
                    }
                    None => (-1, 0, false),
                };
                let mut b = [0u8; 120];
                let mut n = 0;
                for v in [t, s as i64, (*i).si_code as i64, habis as i64, sisa] {
                    angka(v, &mut b, &mut n);
                }
                let fd = libc::open(f.as_ptr(), libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC, 0o600);
                if fd >= 0 {
                    libc::write(fd, b.as_ptr().cast(), n);
                    libc::close(fd);
                }
            }
            // Kembalikan penangkap Android supaya jejak crash dan laporannya tetap dibuat.
            if let Some(l) = LAMA.get() {
                for (s, l) in SEMUA.iter().zip(l) {
                    libc::sigaction(*s, l, std::ptr::null_mut());
                }
            }
            // Crash di alamat memori terulang sendiri setelah ini; sinyal yang dikirim harus dikirim ulang.
            if s == libc::SIGABRT || (*i).si_code <= 0 {
                libc::syscall(libc::SYS_tgkill, libc::getpid(), libc::gettid(), s);
            }
        }
    }
    fn angka(v: i64, b: &mut [u8], n: &mut usize) {
        let mut d = [0u8; 20];
        let (mut u, mut k) = (v.unsigned_abs(), 0);
        loop {
            d[k] = b'0' + (u % 10) as u8;
            (u, k) = (u / 10, k + 1);
            if u == 0 {
                break;
            }
        }
        if v < 0 {
            b[*n] = b'-';
            *n += 1;
        }
        for c in d[..k].iter().rev() {
            b[*n] = *c;
            *n += 1;
        }
        b[*n] = b' ';
        *n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perlu(grup: u8, nomor: &[u32]) -> Perlu {
        let mut p = Perlu { grup, jenis: 0 };
        nomor.iter().for_each(|n| p.efek(*n));
        p
    }
    fn buku(t: Tanda) -> Buku {
        Buku { aktif: [(2, t)].into(), selesai: "lapisan dasar".into(), urut: 1 }
    }
    fn henti(alasan: i32) -> Option<Henti> {
        Some(Henti { waktu: 9, alasan, status: 11 })
    }
    fn fitur(r: &(Keadaan, Option<Hasil>, Vec<String>)) -> Option<String> {
        r.1.as_ref().and_then(|h| h.fitur.clone())
    }

    #[test]
    fn android_membedakan_crash_dan_ditutup() {
        let t = Tanda::fitur("lapisan ORANG", perlu(ORANG, &[]), Backend::Gl);
        for (alasan, mati) in [(5, true), (6, true), (3, false), (10, false), (2, false)] {
            let r = olah(None, "1", buku(t.clone()), None, henti(alasan));
            assert_eq!(fitur(&r).is_some(), mati, "alasan {alasan}: {r:?}");
        }
        // Android 10 tidak memberi keterangan, tetapi sinyalnya sempat dicatat.
        let r = olah(None, "1", buku(t.clone()), Sinyal::baca("2 11 2 1 3 "), None);
        assert_eq!(fitur(&r).as_deref(), Some("rias, layar hijau, dan pemisah latar"));
        println!("{:#?}", r.2);
        assert!(r.0.rapuh && r.2[1].contains("lapisan ORANG (Gl") && r.2[1].contains("terakhir selesai: lapisan dasar"));
        // Crash di utas lain bukan salah shader yang kebetulan sedang disusun.
        assert_eq!(fitur(&olah(None, "1", buku(t), Sinyal::baca("-1 11 1 0 0 "), None)), None);
    }

    #[test]
    fn shader_untuk_membuka_tidak_mematikan_fitur() {
        for nama in ["wgpu dan egui", "lapisan dasar"] {
            let (k, h, log) = olah(None, "1", buku(Tanda::inti(nama, Backend::Gl)), Sinyal::baca("2 11 1 0 900 "), henti(5));
            assert_eq!((h, k.mati), (Some(Hasil { inti: true, fitur: None }), Perlu::DASAR));
            assert!(log.iter().any(|l| l.contains(nama)), "{log:?}");
        }
    }

    #[test]
    fn crash_berulang_mematikan_lebih_banyak_sampai_tenang() {
        let mut k = Keadaan::default();
        let p = perlu(WARNA | BENTUK, &[1]);
        let mut mati = vec![];
        while let Some(f) = k.matikan(k.saring(p).0) {
            mati.push(f);
        }
        assert_eq!(mati, ["efek Buram", "penyesuaian warna", "masker, usapan transisi, dan mode campuran"]);
        assert!(k.saring(p).0.kosong());
        // Tiga efek berbeda crash: efeknya sendiri yang tidak bisa disusun.
        let mut k = Keadaan::default();
        for n in [1, 2] {
            k.matikan(perlu(0, &[n]));
        }
        assert_eq!(k.matikan(perlu(0, &[40])).as_deref(), Some("semua efek"));
        assert!(k.saring(perlu(0, &[90])).0.kosong() && k.saring(perlu(WARNA, &[90])).0 == perlu(WARNA, &[]));
    }

    #[test]
    fn versi_baru_mulai_bersih() {
        let k = Keadaan { versi: "1".into(), rapuh: true, mati: perlu(0, &[1]), ..Default::default() };
        assert_eq!(olah(Some(k.clone()), "1", Buku::default(), None, None).0, k);
        assert_eq!(olah(Some(k), "2", Buku::default(), None, None).0, Keadaan { versi: "2".into(), ..Default::default() });
    }

    #[test]
    fn efek_yang_tidak_dipakai_tidak_ikut_disusun() {
        let s = rakit(perlu(0, &[1, 27]));
        assert!(s.contains("case 1:") && s.contains("case 2, 27:") && !s.contains("case 51:") && !s.contains("case 119:"));
        assert!(!s.lines().any(|l| l.starts_with("//#")));
        assert!(!rakit(Perlu::DASAR).contains("fn stylize"));
    }

    /// Driver yang menolak shader tanpa crash tidak mematikan CanCut, dan yang menunggu tetap dikabari.
    #[test]
    fn shader_ditolak_tidak_membuat_panik() {
        let t = || Tanda::fitur("uji", perlu(0, &[1]), Backend::Gl);
        assert_eq!(tunggu(t(), || -> u8 { panic!("ditolak") }), None);
        assert_eq!(tunggu(t(), || 7), Some(7));
        let (a, b) = std::sync::mpsc::channel();
        latar(t(), || -> u8 { panic!("ditolak") }, move |r| a.send(r).unwrap());
        assert_eq!(b.recv_timeout(std::time::Duration::from_secs(10)), Ok(None));
    }
}
