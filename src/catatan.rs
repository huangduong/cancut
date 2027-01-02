//! Log crash di perangkat ini: `log/crash.log` di folder data CanCut. Tidak pernah dikirim ke mana pun,
//! dan tidak memuat isi proyek, nama file pengguna, maupun API key.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// Lebih besar dari ini, log lama disisihkan dan yang baru dimulai.
const MOST: u64 = 256 << 10;
static FILE: OnceLock<PathBuf> = OnceLock::new();
static PERANGKAT: OnceLock<String> = OnceLock::new();

pub fn berkas(data: &Path) -> PathBuf {
    data.join("log").join("crash.log")
}

/// Mulai mencatat. Sebelum dipanggil, `catat` tidak menulis apa pun.
pub fn pasang(data: &Path) {
    if FILE.set(berkas(data)).is_err() {
        return;
    }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        let at = i.location().map_or("tempat tidak dikenal".into(), |l| l.to_string());
        let isi = i.payload().downcast_ref::<String>().map_or("", |s| s);
        // Panik dari pustaka grafis menjelaskan GPU, bukan proyeknya, tetapi tetap disaring.
        let grafis = i.location().is_some_and(|l| l.file().contains("wgpu") || l.file().contains("naga"));
        let text = match i.payload().downcast_ref::<&'static str>() {
            Some(t) => t.to_string(),
            None if grafis => bersih(isi),
            None => aman(isi).into(),
        };
        catat(&format!("panik di utas {} pada {at}: {text}", std::thread::current().name().unwrap_or("tanpa nama")));
        before(i);
    }));
    #[cfg(windows)]
    asli::pasang();
}
/// Saat crash asli, jalankan `perintah` dengan tambahan kode crash supaya pesannya ditampilkan proses lain:
/// proses yang crash tidak bisa dipercaya untuk membuka jendela.
#[cfg(windows)]
pub fn pasang_pelapor(perintah: &str) {
    asli::pasang_pelapor(perintah);
}

/// Pesan panik yang dirakit saat berjalan bisa mengutip isi proyek, jadi hanya jenisnya yang dicatat.
/// Pesan tetap dari kode program tidak lewat sini, dan tempat paniknya selalu tercatat.
fn aman(text: &str) -> &'static str {
    ["index out of bounds", "called `Result::unwrap()` on an `Err` value", "byte index", "range end index", "range start index", "slice index starts at", "assertion `left == right` failed", "already borrowed", "already mutably borrowed"]
        .into_iter()
        .find(|k| text.starts_with(k))
        .unwrap_or("rincian tidak dicatat karena bisa memuat isi proyek")
}

/// Nama perangkat atau kartu grafis: huruf Latin, angka, dan sedikit tanda baca.
pub fn polos(text: &str, most: usize) -> String {
    text.chars().filter(|c| c.is_ascii_alphanumeric() || " ()._+-/:,".contains(*c)).take(most).collect::<String>().trim().into()
}
/// Nama batas GPU seperti `max_texture_dimension_2d`, satu-satunya isi tanda kutip yang boleh dicatat.
fn batas_gpu(w: &str) -> bool {
    use eframe::wgpu::Limits;
    static N: OnceLock<Vec<&'static str>> = OnceLock::new();
    let n = N.get_or_init(|| {
        let mut v = vec![];
        for (a, b) in [(Limits::default(), Limits::downlevel_webgl2_defaults()), (Limits::downlevel_webgl2_defaults(), Limits::default())] {
            a.check_limits_with_fail_fn(&b, false, |n, _, _| v.push(n));
        }
        v
    });
    n.contains(&w)
}
/// Saring pesan galat GPU. Nama yang diberikan program selalu berada di dalam kutip atau setelah `label`, jadi
/// keduanya dibuang; dari sisanya hanya kata biasa, angka, dan nama fungsi GPU yang disimpan.
pub fn bersih(text: &str) -> String {
    let angka = |w: &str| w.bytes().any(|b| b.is_ascii_digit()) && w.len() <= 12 && w.bytes().all(|b| b.is_ascii_digit() || b"x*,.-".contains(&b));
    let huruf = |w: &str| !w.is_empty() && w.len() <= 24 && w.bytes().all(|b| b.is_ascii_alphabetic());
    let fungsi = |w: &str| w.contains("::") && w.len() <= 60 && w.split("::").all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_'));
    let mut out: Vec<String> = vec![];
    for line in text.lines().filter(|l| l.is_ascii()).take(12) {
        let line = &line[..line.to_ascii_lowercase().find("label").unwrap_or(line.len())];
        let kutip = |c: char| matches!(c, '\'' | '"' | '`');
        let mut line = line.to_string();
        if let (Some(a), Some(b)) = (line.find(kutip), line.rfind(kutip)) {
            // Isi kutip bisa memuat kutip lagi, misalnya "ibu's". Bila jumlahnya bukan sepasang, sisanya ikut dibuang.
            let sepasang = line.matches(kutip).count() == 2;
            let isi = if sepasang { line[a + 1..b].to_string() } else { String::new() };
            let sisa = if sepasang { line[b + 1..].to_string() } else { String::new() };
            line = format!("{} {} {sisa}", &line[..a], if batas_gpu(&isi) { &isi } else { "(disaring)" });
        }
        let v: Vec<&str> = line
            .split_whitespace()
            .filter(|w| {
                let w = w.trim_matches(|c: char| "()[]{},.:;".contains(c));
                *w == *"disaring" || angka(w) || huruf(w) || fungsi(w) || batas_gpu(w)
            })
            .collect();
        if !v.is_empty() {
            out.push(v.join(" "));
        }
    }
    out.join(" | ").chars().take(400).collect()
}

/// Tambah satu catatan; `text` tidak boleh memuat isi proyek, nama file pengguna, atau API key. Kegagalan menulis diabaikan: pencatat tidak boleh membuat galat baru.
pub fn catat(text: &str) {
    let Some(f) = FILE.get() else { return };
    let _ = tulis(f, text);
}
/// Tipe perangkat dan versi sistemnya, untuk dicatat bersama setiap kegagalan.
pub fn perangkat(text: &str) {
    let _ = PERANGKAT.set(polos(text, 300));
}
/// Catat CanCut yang tertutup, beserta perangkatnya.
pub fn gagal(text: &str) {
    catat(text);
    catat(&format!("perangkat: {}", PERANGKAT.get().map_or("tidak diketahui", |p| p)));
}
fn tulis(f: &Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    if f.metadata().is_ok_and(|m| m.len() > MOST) {
        std::fs::rename(f, f.with_extension("lama.log"))?;
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    let line = format!("[{}] CanCut {} {}-{}: {}\n", waktu(now), env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH, samarkan(text, &home));
    std::fs::OpenOptions::new().create(true).append(true).open(f)?.write_all(line.as_bytes())
}
/// Log bisa saja dibagikan saat meminta bantuan, jadi nama akun di lokasi file dibuang.
fn samarkan(text: &str, home: &str) -> String {
    if home.len() < 4 {
        return text.into();
    }
    [home.replace('\\', "\\\\"), home.into(), home.replace('\\', "/")].iter().fold(text.to_string(), |t, h| t.replace(h.as_str(), "~"))
}
fn waktu(s: u64) -> String {
    // Hitungan hari sejak 0000-03-01, supaya hari kabisat jatuh di akhir tahun.
    let z = s / 86_400 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as u64;
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC", s / 3600 % 24, s / 60 % 60, s % 60)
}

/// Penjelasan bila program pendamping (FFmpeg, whisper) dihentikan Windows, bukan selesai dengan galat biasa.
pub fn mati(code: Option<i32>) -> Option<String> {
    let code = code? as u32;
    if !cfg!(windows) || code < 0xC000_0000 {
        return None;
    }
    let text = match code {
        0xC000_0135 => "Không tìm thấy tệp hỗ trợ Windows (thường là VCRUNTIME140.dll hoặc MSVCP140.dll). Hãy cài đặt lại CanCut bằng bộ cài mới nhất.".into(),
        0xC000_0139 | 0xC000_007B => format!("Tệp hỗ trợ Windows không khớp hoặc bị hỏng (mã 0x{code:08X}). Hãy cài đặt lại CanCut bằng bộ cài mới nhất."),
        0xC000_001D => "Bộ xử lý của máy tính này không hỗ trợ chương trình đi kèm của CanCut (mã 0xC000001D).".into(),
        _ => format!("Chương trình đi kèm đã dừng đột ngột (mã 0x{code:08X})."),
    };
    catat(&format!("program pendamping: {text}"));
    Some(text)
}

/// Crash di luar Rust, misalnya di driver kartu grafis, tidak melewati panik; Windows yang mengabarkannya.
#[cfg(windows)]
mod asli {
    use std::ffi::c_void;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use windows::Win32::System::Threading::{CreateProcessW, PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, STARTUPINFOW};
    use windows::core::PWSTR;

    /// Bagian awal EXCEPTION_RECORD; sisanya tidak dibaca.
    #[repr(C)]
    struct Record {
        code: u32,
        flags: u32,
        next: *const Record,
        address: *const c_void,
    }
    #[repr(C)]
    struct Pointers {
        record: *const Record,
        context: *const c_void,
    }
    type Filter = unsafe extern "system" fn(*const Pointers) -> i32;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetUnhandledExceptionFilter(f: Option<Filter>) -> *const c_void;
        fn GetModuleHandleExW(flags: u32, address: *const c_void, module: *mut *mut c_void) -> i32;
        fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, size: u32) -> u32;
    }

    pub fn pasang() {
        unsafe { SetUnhandledExceptionFilter(Some(saring)) };
    }
    static PELAPOR: OnceLock<Vec<u16>> = OnceLock::new();
    pub fn pasang_pelapor(perintah: &str) {
        let _ = PELAPOR.set(perintah.encode_utf16().collect());
    }
    /// Tanpa memesan memori: kunci pengelola memori bisa saja sedang dipegang utas yang crash.
    fn panggil(code: u32) {
        let mut b = [0u16; 1024];
        let Some(p) = PELAPOR.get().filter(|p| p.len() + 10 < b.len()) else { return };
        b[..p.len()].copy_from_slice(p);
        b[p.len()] = b' ' as u16;
        for i in 0..8 {
            b[p.len() + 1 + i] = b"0123456789ABCDEF"[(code >> (28 - 4 * i) & 15) as usize] as u16;
        }
        let si = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
        let mut pi = PROCESS_INFORMATION::default();
        let _ = unsafe { CreateProcessW(None, Some(PWSTR(b.as_mut_ptr())), None, None, false, PROCESS_CREATION_FLAGS(0), None, None, &si, &mut pi) };
    }
    unsafe extern "system" fn saring(p: *const Pointers) -> i32 {
        static ONCE: AtomicBool = AtomicBool::new(false);
        if !ONCE.swap(true, SeqCst) && !p.is_null() {
            let r = unsafe { (*p).record };
            if !r.is_null() {
                let (code, at) = unsafe { ((*r).code, (*r).address) };
                panggil(code);
                crate::susun::rekam(code);
                super::catat(&format!("berhenti mendadak: kode 0x{code:08X} di {}", tempat(at)));
            }
        }
        // EXCEPTION_CONTINUE_SEARCH: Windows melanjutkan penanganannya sendiri.
        0
    }
    /// Nama file program atau DLL tempat crash, dan jaraknya dari awal file itu.
    fn tempat(at: *const c_void) -> String {
        let (mut module, mut name) = (std::ptr::null_mut(), [0u16; 512]);
        // FROM_ADDRESS | UNCHANGED_REFCOUNT
        if unsafe { GetModuleHandleExW(4 | 2, at, &mut module) } == 0 {
            return "alamat tidak dikenal".into();
        }
        let n = unsafe { GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) } as usize;
        let path = String::from_utf16_lossy(&name[..n.min(name.len())]);
        format!("{}+0x{:X}", path.rsplit('\\').next().unwrap_or("?"), (at as usize).wrapping_sub(module as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waktu_dan_nama_akun() {
        assert_eq!(waktu(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(waktu(1_709_208_000), "2024-02-29 12:00:00 UTC");
        assert_eq!(waktu(1_798_329_600), "2026-12-27 00:00:00 UTC");
        assert_eq!(samarkan(r#"C:\Akun\budi\a.mp4 "C:\\Akun\\budi\\b" C:/Akun/budi/c"#, r"C:\Akun\budi"), r#"~\a.mp4 "~\\b" ~/c"#);
        assert_eq!(samarkan("tetap", ""), "tetap");
    }
    #[test]
    fn isi_proyek_tidak_dicatat() {
        assert_eq!(aman("byte index 1 is not a char boundary; it is inside 'é' of `ucapan rahasia`"), "byte index");
        assert_eq!(aman("called `Result::unwrap()` on an `Err` value: \"kunci-123\""), "called `Result::unwrap()` on an `Err` value");
        assert!(!aman("ucapan rahasia").contains("ucapan"));
    }
    #[test]
    fn galat_gpu_dicatat_tanpa_isi_pengguna() {
        assert_eq!(bersih("wgpu error: Limit 'max_texture_dimension_2d' value 8192 is better than allowed 4096"), "wgpu error: Limit max_texture_dimension_2d value 8192 is better than allowed 4096");
        let t = bersih("wgpu error: Validation Error\n\nCaused by:\n  In Device::create_texture, label = 'liburan'\n    Dimension X value 9000 exceeds the limit of 4096\n");
        assert_eq!(t, "wgpu error: Validation Error | Caused by: | In Device::create_texture, | Dimension X value 9000 exceeds the limit of 4096");
        for rahasia in ["liburan", "ibu's video.mp4", "max_liburan", "C:\\Akun\\budi\\liburan.mp4", "/storage/emulated/0/liburan.mp4", "sk-ant-api03-AbCdEf", "AIzaSyD4liburan99", "gsk_liburan", "video-liburan", "h\u{e9}liburan"] {
            for bentuk in ["In Device::create_texture, label = '{}'", "Texture with '{}' label is invalid", "shader `{}` gagal", "tidak ada \"{}\" di sini", "sisa '{}"] {
                let t = bersih(&format!("wgpu error: {}", bentuk.replace("{}", rahasia)));
                for potong in ["liburan", "budi", "ibu", "sk-", "AIza", "gsk", "AbCdEf"] {
                    assert!(!t.contains(potong), "{rahasia} di {bentuk}: {t}");
                }
            }
            // Tanpa kutip pun nama file, lokasi, dan kunci tidak lolos.
            if rahasia != "liburan" && !rahasia.contains(' ') {
                let t = bersih(&format!("wgpu error: Device lost {rahasia} now"));
                assert_eq!(t.contains("liburan") || t.contains("budi") || t.contains("sk-"), false, "{t}");
            }
        }
        assert!(bersih(&"kata ".repeat(500)).len() <= 400);
        assert_eq!(polos("PowerVR Rogue GE8320 <\u{1F600}>\n", 40), "PowerVR Rogue GE8320");
    }
    /// Bukan tes: dijalankan `crash_asli_memanggil_pelapor` di proses lain, lalu sengaja dibuat crash.
    #[test]
    #[ignore]
    #[cfg(windows)]
    fn anak_yang_crash() {
        let Some(d) = std::env::var_os("CANCUT_UJI_CRASH").map(PathBuf::from) else { return };
        pasang(&d);
        pasang_pelapor(&format!("cmd.exe /d /c echo dilaporkan> \"{}\" & rem", d.join("lapor.txt").display()));
        unsafe { std::ptr::null_mut::<u32>().write_volatile(1) };
    }
    #[test]
    #[cfg(windows)]
    fn crash_asli_memanggil_pelapor() {
        let d = std::env::temp_dir().join(format!("cancut-asli-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let s = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "catatan::tests::anak_yang_crash", "--ignored"]).env("CANCUT_UJI_CRASH", &d).output().unwrap().status;
        assert!(!s.success(), "seharusnya crash");
        let batas = std::time::Instant::now();
        while !d.join("lapor.txt").exists() && batas.elapsed().as_secs() < 10 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let log = std::fs::read_to_string(berkas(&d)).unwrap();
        assert!(d.join("lapor.txt").exists() && log.contains("berhenti mendadak: kode 0x"), "{log}");
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn log_ditambah_dan_digilir() {
        let d = std::env::temp_dir().join(format!("cancut-log-{}", std::process::id()));
        let f = berkas(&d);
        tulis(&f, "satu").unwrap();
        tulis(&f, "dua").unwrap();
        let t = std::fs::read_to_string(&f).unwrap();
        assert!(t.lines().count() == 2 && t.contains("satu") && t.contains("dua"), "{t}");
        std::fs::write(&f, vec![b'x'; MOST as usize + 1]).unwrap();
        tulis(&f, "tiga").unwrap();
        assert!(std::fs::read_to_string(&f).unwrap().contains("tiga") && f.with_extension("lama.log").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    #[cfg(windows)]
    fn kode_windows_dijelaskan() {
        assert!(mati(Some(0xC000_0135u32 as i32)).unwrap().contains("VCRUNTIME140.dll"));
        assert!(mati(Some(0xC000_0005u32 as i32)).unwrap().contains("0xC0000005"));
        assert_eq!((mati(Some(1)), mati(Some(0)), mati(None)), (None, None, None));
    }
}
