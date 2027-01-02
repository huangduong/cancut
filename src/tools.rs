//! Mencari berkas pendamping (model, whisper) dan mengunduh model suara atas izin pengguna.
use anyhow::{Context, Result, anyhow, bail};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Folder vendor saat program dijalankan dari hasil `cargo build`.
pub fn dev_vendor() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().find(|d| d.join("Cargo.toml").exists() && d.join("vendor").exists()).map(|d| d.join("vendor"))
}

/// Cari di folder program, lalu folder data, lalu folder pengembangan.
pub fn find(dir: &str, file: &str) -> Option<PathBuf> {
    [crate::sistem::home(), Some(crate::store::data_dir()), dev_vendor()].into_iter().flatten().map(|d| d.join(dir).join(file)).find(|p| p.exists())
}

/// Program pendamping: di foldernya sendiri, atau di samping pustaka aplikasi (Android).
pub fn program(dir: &str, name: &str) -> Option<PathBuf> {
    let file = crate::sistem::program_file(name);
    find(dir, &file).or_else(|| crate::sistem::home().map(|h| h.join(file)).filter(|p| p.exists()))
}

pub struct SpeechModel {
    pub id: &'static str,
    pub label: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}
pub const SPEECH_MODELS: [SpeechModel; 7] = [
    SpeechModel { id: "tinyasr-vi", label: "TinyASR Tiếng Việt (35 MB, siêu nhanh)", bytes: 36_794_068, sha256: "57435cb0ccc03aabd571b15fe550dcb5474f7abc75d4e7f541aaa7d5cf6d25fe" },
    SpeechModel { id: "tinyasr-en", label: "TinyASR Anh/Tây Ban Nha/Ý/Bồ (31 MB, siêu nhanh)", bytes: 32_201_841, sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20" },
    SpeechModel { id: "tinyasr-id", label: "TinyASR Indonesia/Mã Lai (30 MB, siêu nhanh)", bytes: 31_307_736, sha256: "5f4dc3a9a59b4ffbac3dfcef3cbd487c1859cb3967f38c1400e7a85230ae7eac" },
    SpeechModel { id: "tiny", label: "Whisper Nhỏ (78 MB, nhanh nhất)", bytes: 77_691_713, sha256: "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21" },
    SpeechModel { id: "base", label: "Whisper Cơ bản (148 MB)", bytes: 147_951_465, sha256: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe" },
    SpeechModel { id: "small", label: "Whisper Tốt (488 MB, khuyên dùng cho tiếng Indonesia)", bytes: 487_601_967, sha256: "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b" },
    SpeechModel { id: "large-v3-turbo-q5_0", label: "Whisper Tốt nhất (574 MB, chậm hơn)", bytes: 574_041_195, sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2" },
];
const MODEL_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1";
const TINYASR_URL: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/a0af25f631486ab93cc7dcc692123e968d31830d/models";
const TINYASR_VAD_FILE: &str = "silero_vad.onnx";
const TINYASR_VAD_BYTES: u64 = 1_936_861;
const TINYASR_VAD_SHA256: &str = "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13";

pub fn is_tinyasr(id: &str) -> bool {
    id.starts_with("tinyasr-")
}

fn tinyasr_remote(id: &str) -> Option<&'static str> {
    match id {
        "tinyasr-vi" => Some("vi.tzf.gz"),
        "tinyasr-en" => Some("en-es-it-pt.tzf.gz"),
        "tinyasr-id" => Some("id-ms.tzf.gz"),
        _ => None,
    }
}

pub fn tinyasr_vad_path() -> Option<PathBuf> {
    find("models", TINYASR_VAD_FILE)
}

pub fn speech_model(id: &str) -> Option<&'static SpeechModel> {
    SPEECH_MODELS.iter().find(|m| m.id == id)
}
pub fn speech_model_path(id: &str) -> Option<PathBuf> {
    if is_tinyasr(id) {
        tinyasr_vad_path()?;
        find("models", &format!("{id}.tzf"))
    } else {
        find("models", &format!("ggml-{id}.bin"))
    }
}

fn download_checked(url: &str, out: &Path, expected_bytes: u64, expected_sha256: &str, gunzip: bool, cancel: &AtomicBool, progress: &dyn Fn(f32)) -> Result<PathBuf> {
    let dir = out.parent().unwrap();
    std::fs::create_dir_all(dir)?;
    let tmp = out.with_extension(if gunzip { "gz.part" } else { "part" });
    let r = ureq::get(url).call().context("Không thể tải xuống mô hình. Hãy kiểm tra kết nối mạng.")?;
    let mut body = r.into_body().into_reader();
    let mut f = std::fs::File::create(&tmp)?;
    let mut h = Sha256::new();
    let (mut buf, mut n) = (vec![0u8; 1 << 18], 0u64);
    loop {
        if cancel.load(Relaxed) {
            drop(f);
            let _ = std::fs::remove_file(&tmp);
            bail!("Đã hủy");
        }
        let k = body.read(&mut buf).context("Quá trình tải xuống bị gián đoạn")?;
        if k == 0 {
            break;
        }
        h.update(&buf[..k]);
        f.write_all(&buf[..k])?;
        n += k as u64;
        progress((n as f32 / expected_bytes.max(1) as f32).min(1.0));
    }
    f.sync_all()?;
    drop(f);
    let got: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != expected_sha256 {
        let _ = std::fs::remove_file(&tmp);
        bail!("Tệp tải xuống bị hỏng (mã kiểm tra không khớp). Vui lòng thử lại.");
    }
    if gunzip {
        let tmp_out = out.with_extension("tmp");
        let gz_in = std::fs::File::open(&tmp)?;
        let mut dec = flate2::read::GzDecoder::new(gz_in);
        let mut f_out = std::fs::File::create(&tmp_out)?;
        let res = std::io::copy(&mut dec, &mut f_out).context("Không thể giải nén mô hình");
        drop(dec);
        let _ = std::fs::remove_file(&tmp);
        if let Err(e) = res {
            drop(f_out);
            let _ = std::fs::remove_file(&tmp_out);
            return Err(e);
        }
        f_out.sync_all()?;
        drop(f_out);
        std::fs::rename(&tmp_out, out)?;
    } else {
        std::fs::rename(&tmp, out)?;
    }
    Ok(out.to_path_buf())
}

/// Unduh model dan cek sidik SHA-256 sebelum dipakai.
pub fn download_model(id: &str, cancel: &AtomicBool, progress: &dyn Fn(f32)) -> Result<PathBuf> {
    let Some(m) = speech_model(id) else { bail!("Mô hình không xác định") };
    let dir = crate::store::data_dir().join("models");
    if is_tinyasr(id) {
        let remote = tinyasr_remote(id).ok_or_else(|| anyhow!("Mô hình TinyASR không xác định"))?;
        if tinyasr_vad_path().is_none() {
            download_checked(&format!("{TINYASR_URL}/silero_vad.onnx.gz"), &dir.join(TINYASR_VAD_FILE), TINYASR_VAD_BYTES, TINYASR_VAD_SHA256, true, cancel, &|p| progress(p * 0.08))?;
        }
        let out = dir.join(format!("{id}.tzf"));
        if !out.exists() {
            download_checked(&format!("{TINYASR_URL}/{remote}"), &out, m.bytes, m.sha256, true, cancel, &|p| progress(0.08 + p * 0.92))?;
        }
        return Ok(out);
    }
    let out = dir.join(format!("ggml-{id}.bin"));
    download_checked(&format!("{MODEL_URL}/ggml-{id}.bin"), &out, m.bytes, m.sha256, false, cancel, progress)
}
