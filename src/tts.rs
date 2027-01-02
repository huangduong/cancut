//! Teks menjadi suara: suara yang terpasang di sistem (semuanya di perangkat ini), atau suara Gemini bila dipilih.
use crate::gemini::Gemini;
use crate::media::probe;
use crate::model::Media;
pub use crate::sistem::VoiceInfo;
use anyhow::{Result, bail};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Siapa yang membacakan. Tidak pernah berpindah sendiri bila gagal.
#[derive(Clone)]
pub enum Sumber {
    Perangkat(String),
    Gemini { mesin: Gemini, suara: String, gaya: String },
}

pub fn voices() -> Vec<VoiceInfo> {
    let mut v = crate::sistem::voices();
    // Suara Indonesia paling atas.
    v.sort_by_key(|x| (!x.language.starts_with("id"), x.language.clone(), x.name.clone()));
    v
}

/// Ucapkan `text` ke file WAV di `dir`. `rate` 0,5..2.
pub fn speak(dir: &Path, text: &str, by: &Sumber, rate: f32, cancel: &AtomicBool) -> Result<Media> {
    let text = text.trim();
    if text.is_empty() {
        bail!("Hãy nhập câu văn trước");
    }
    std::fs::create_dir_all(dir)?;
    let out = match by {
        Sumber::Perangkat(voice) => {
            let h = Sha256::digest(format!("v1|{voice}|{rate:.2}|{text}"));
            let out = dir.join(format!("suara-{}.wav", h[..8].iter().map(|b| format!("{b:02x}")).collect::<String>()));
            if !out.exists() {
                crate::sistem::speak(&out, text, voice, rate)?;
            }
            out
        }
        Sumber::Gemini { mesin, suara, gaya } => tempo(mesin.ucapkan(dir, text, suara, gaya, cancel)?, rate, cancel)?,
    };
    let mut m = probe(&out)?;
    let short: String = text.chars().take(28).collect();
    m.name = format!("Giọng nói: {short}{}", if text.chars().count() > 28 { "…" } else { "" });
    Ok(m)
}
/// Ubah tempo di perangkat ini, supaya menggeser tempo tidak memakai jatah lagi.
fn tempo(f: PathBuf, rate: f32, cancel: &AtomicBool) -> Result<PathBuf> {
    if (rate - 1.0).abs() < 0.01 {
        return Ok(f);
    }
    let out = f.with_extension(format!("{:.0}.wav", rate * 100.0));
    if !out.exists() {
        // Dua langkah, karena satu langkah di atas 2x membuang sebagian suara.
        let k = rate.clamp(0.25, 4.0).sqrt();
        let tmp = f.with_extension(format!("{}.part", crate::store::new_id()));
        let mut c = crate::media::tool("ffmpeg")?;
        c.args(["-v", "error", "-y", "-i"]).arg(&f).args(["-af", &format!("atempo={k:.4},atempo={k:.4}"), "-c:a", "pcm_s16le", "-f", "wav"]).arg(&tmp);
        let r = crate::media::run_stream(c, cancel, |_| Ok(())).and_then(|_| Ok(std::fs::rename(&tmp, &out)?));
        if r.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        r?;
    }
    Ok(out)
}
