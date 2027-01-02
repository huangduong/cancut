//! Subtitle otomatis lokal dengan whisper.cpp. Suara tidak pernah keluar dari komputer.
use crate::media::{Asset, Job, Library, spawn, tail, tool};
use crate::model::*;
use anyhow::{Context, Result, anyhow, bail};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

pub fn available() -> bool {
    true
}

/// Bahasa yang dikenali: kode dan namanya. Yang paling sering dipakai di sini ada di atas.
pub const LANGUAGES: [(&str, &str); 100] = [
    ("vi", "Tiếng Việt"), ("id", "Tiếng Indonesia"), ("en", "Tiếng Anh"), ("jv", "Tiếng Java"), ("su", "Tiếng Sunda"), ("ms", "Tiếng Mã Lai"), ("ar", "Tiếng Ả Rập"), ("ja", "Tiếng Nhật"), ("ko", "Tiếng Hàn"), ("zh", "Tiếng Trung"), ("auto", "Tự động phát hiện"),
    ("af", "Tiếng Afrikaans"), ("sq", "Tiếng Albania"), ("am", "Tiếng Amharic"), ("hy", "Tiếng Armenia"), ("as", "Tiếng Assam"), ("az", "Tiếng Azerbaijan"), ("ba", "Tiếng Bashkir"), ("eu", "Tiếng Basque"), ("be", "Tiếng Belarus"), ("nl", "Tiếng Hà Lan"),
    ("bn", "Tiếng Bengal"), ("bs", "Tiếng Bosnia"), ("br", "Tiếng Breton"), ("bg", "Tiếng Bulgaria"), ("my", "Tiếng Miến Điện"), ("cs", "Tiếng Séc"), ("da", "Tiếng Đan Mạch"), ("et", "Tiếng Estonia"), ("fo", "Tiếng Faroe"), ("fi", "Tiếng Phần Lan"),
    ("gl", "Tiếng Galicia"), ("ka", "Tiếng Gruzia"), ("gu", "Tiếng Gujarat"), ("ha", "Tiếng Hausa"), ("haw", "Tiếng Hawaii"), ("hi", "Tiếng Hindi"), ("hu", "Tiếng Hungary"), ("he", "Tiếng Do Thái"), ("is", "Tiếng Iceland"), ("it", "Tiếng Ý"),
    ("de", "Tiếng Đức"), ("kn", "Tiếng Kannada"), ("yue", "Tiếng Quảng Đông"), ("ca", "Tiếng Catalunya"), ("kk", "Tiếng Kazakh"), ("km", "Tiếng Khmer"), ("hr", "Tiếng Croatia"), ("ht", "Tiếng Creole Haiti"), ("lo", "Tiếng Lào"), ("la", "Tiếng Latinh"),
    ("lv", "Tiếng Latvia"), ("ln", "Tiếng Lingala"), ("lt", "Tiếng Litva"), ("lb", "Tiếng Luxembourg"), ("mk", "Tiếng Macedonia"), ("mg", "Tiếng Malagasy"), ("ml", "Tiếng Malayalam"), ("mt", "Tiếng Malta"), ("mi", "Tiếng Maori"), ("mr", "Tiếng Marathi"),
    ("mn", "Tiếng Mông Cổ"), ("ne", "Tiếng Nepal"), ("no", "Tiếng Na Uy"), ("nn", "Tiếng Nynorsk"), ("oc", "Tiếng Occitan"), ("ps", "Tiếng Pashto"), ("fa", "Tiếng Ba Tư"), ("pl", "Tiếng Ba Lan"), ("pt", "Tiếng Bồ Đào Nha"), ("fr", "Tiếng Pháp"),
    ("pa", "Tiếng Punjab"), ("ro", "Tiếng Romania"), ("ru", "Tiếng Nga"), ("sa", "Tiếng Phạn"), ("sr", "Tiếng Serbia"), ("sn", "Tiếng Shona"), ("sd", "Tiếng Sindhi"), ("si", "Tiếng Sinhala"), ("sk", "Tiếng Slovakia"), ("sl", "Tiếng Slovenia"),
    ("so", "Tiếng Somali"), ("es", "Tiếng Tây Ban Nha"), ("sw", "Tiếng Swahili"), ("sv", "Tiếng Thụy Điển"), ("tl", "Tiếng Tagalog"), ("tg", "Tiếng Tajik"), ("ta", "Tiếng Tamil"), ("tt", "Tiếng Tatar"), ("te", "Tiếng Telugu"), ("th", "Tiếng Thái"),
    ("bo", "Tiếng Tây Tạng"), ("tr", "Tiếng Thổ Nhĩ Kỳ"), ("tk", "Tiếng Turkmen"), ("uk", "Tiếng Ukraina"), ("ur", "Tiếng Urdu"), ("uz", "Tiếng Uzbek"), ("cy", "Tiếng Wales"), ("yi", "Tiếng Yiddish"), ("yo", "Tiếng Yoruba"),
];

/// Siapkan model suara; diunduh bila pengguna baru pertama memakainya.
fn model(j: &Job, id: &str) -> Result<std::path::PathBuf> {
    if let Some(m) = crate::tools::speech_model(id)
        && crate::tools::speech_model_path(m.id).is_none()
    {
        crate::tools::download_model(m.id, &j.cancel, &|p| j.set(p * 0.3))?;
    }
    crate::tools::speech_model_path(id).ok_or_else(|| anyhow!("Chưa có mô hình giọng nói"))
}
/// Dengarkan sebuah WAV 16 kHz; hasilnya JSON dari whisper.cpp.
fn listen(l: &Library, wav: &Path, mp: &Path, lang: &str, extra: &[&str], length: f64, j: &Job) -> Result<String> {
    let exe = crate::tools::program("whisper", "whisper-cli").ok_or_else(|| anyhow!("Không tìm thấy công cụ phụ đề. Hãy cài đặt lại CanCut."))?;
    let base = l.dir.join(format!("dengar-{}", crate::store::new_id()));
    let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(2));
    let mut c = Command::new(&exe);
    crate::media::background(&mut c).current_dir(exe.parent().unwrap());
    c.arg("-m").arg(mp).arg("-f").arg(wav).args(["-l", lang, "-t", &threads.to_string()]).args(extra).args(["-oj", "-pp", "-np", "-of"]).arg(&base);
    let mut r = spawn(c, false, true)?;
    // Kemajuan ditulis ke stderr; stdout dibuang sambil memantau pembatalan.
    let o = r.output.take().unwrap();
    let t = std::thread::spawn(move || BufReader::new(o).lines().map_while(Result::ok).count());
    let start = std::time::Instant::now();
    while r.child.try_wait()?.is_none() {
        if j.cancelled() {
            let _ = r.child.kill();
            let _ = r.child.wait();
            bail!("Đã hủy");
        }
        let k = start.elapsed().as_secs_f64() / (length.max(1.0) * 0.4 + 5.0);
        j.set(0.3 + 0.7 * (1.0 - (-k).exp()) as f32);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = t.join();
    let (ok, msg) = r.wait()?;
    if !ok {
        bail!("Tạo bản chép lời thất bại: {}", tail(&msg));
    }
    let json = l.dir.join(format!("{}.json", base.file_name().unwrap().to_string_lossy()));
    let b = std::fs::read(&json).context("Không thể đọc kết quả chép lời")?;
    let _ = std::fs::remove_file(&json);
    Ok(String::from_utf8_lossy(&b).into_owned())
}
/// Suara satu media sebagai WAV 16 kHz untuk didengarkan.
fn voice(l: &Library, a: &Asset, name: &str) -> Result<std::path::PathBuf> {
    let wav = l.file(&a.key, name);
    let out = tool("ffmpeg")?.args(["-v", "error", "-y", "-f", "s16le", "-ar", "48000", "-ac", "2", "-i"]).arg(l.file(&a.key, "pcm")).args(["-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le"]).arg(&wav).output()?;
    if !out.status.success() {
        bail!("{}", tail(&String::from_utf8_lossy(&out.stderr)));
    }
    Ok(wav)
}

/// Chuyển PCM stereo 48 kHz (i16 xen kẽ) sang mono 16 kHz (f32 [-1, 1]).
fn pcm_to_16k(s: &[i16]) -> Vec<f32> {
    let mut out = Vec::with_capacity(s.len() / 6);
    for c in s.chunks_exact(6) {
        let sum: f32 = c.iter().map(|&v| v as f32).sum();
        out.push(sum / (6.0 * 32768.0));
    }
    out
}

/// Chuyển stereo 48 kHz (f32) sang mono 16 kHz (f32 [-1, 1]).
fn stereo_to_16k(d: &[[f32; 2]]) -> Vec<f32> {
    let mut out = Vec::with_capacity(d.len() / 3);
    for c in d.chunks_exact(3) {
        let sum: f32 = c.iter().map(|v| v[0] + v[1]).sum();
        out.push((sum / 6.0).clamp(-1.0, 1.0));
    }
    out
}

fn tinyasr_lang<'a>(requested: &str, supported: &[&'a str]) -> Result<&'a str> {
    if requested == "auto" {
        if supported.len() == 1 {
            return Ok(supported[0]);
        }
        bail!("Mô hình này hỗ trợ nhiều ngôn ngữ ({}). Hãy chọn Ngôn ngữ nói cụ thể.", supported.join(", "));
    }
    if let Some(c) = supported.iter().find(|c| c.eq_ignore_ascii_case(requested)) {
        return Ok(c);
    }
    bail!("Mô hình TinyASR đã chọn chỉ hỗ trợ: {}. Hãy đổi Ngôn ngữ nói hoặc chọn mô hình khác.", supported.join(", "))
}

fn to_ticks(sec: f32) -> Ticks {
    ((sec.max(0.0) as f64) * TPS as f64).round() as Ticks
}

fn push_grouped_words(out: &mut Vec<(Ticks, Ticks, String)>, words: &[tinyasr::Word], max_chars: usize) {
    if max_chars == 0 {
        for w in words {
            let t = w.text.trim();
            if t.is_empty() {
                continue;
            }
            let a = to_ticks(w.start);
            let b = to_ticks(w.end).max(a + TPS / 20);
            out.push((a, b, t.to_string()));
        }
        return;
    }
    let mut cur = String::new();
    let (mut start_s, mut end_s) = (0.0f32, 0.0f32);
    for w in words {
        let t = w.text.trim();
        if t.is_empty() {
            continue;
        }
        if cur.is_empty() {
            cur.push_str(t);
            start_s = w.start;
            end_s = w.end;
            continue;
        }
        let sep = if w.join { 0 } else { 1 };
        let too_long = cur.chars().count() + sep + t.chars().count() > max_chars;
        let long_pause = w.start - end_s > 0.8;
        if too_long || long_pause {
            let a = to_ticks(start_s);
            let b = to_ticks(end_s).max(a + TPS / 20);
            out.push((a, b, std::mem::take(&mut cur)));
            cur.push_str(t);
            start_s = w.start;
            end_s = w.end;
        } else {
            if !w.join {
                cur.push(' ');
            }
            cur.push_str(t);
            end_s = end_s.max(w.end);
        }
    }
    if !cur.is_empty() {
        let a = to_ticks(start_s);
        let b = to_ticks(end_s).max(a + TPS / 20);
        out.push((a, b, cur));
    }
}

fn run_tinyasr(asr_path: &Path, pcm16: &[f32], lang: &str, max_chars: usize, j: &Job) -> Result<Vec<(Ticks, Ticks, String)>> {
    if pcm16.is_empty() {
        return Ok(vec![]);
    }
    let vad_path = crate::tools::tinyasr_vad_path().ok_or_else(|| anyhow!("Chưa có mô hình VAD cho TinyASR"))?;
    let mut models = tinyasr::Models::load_file(asr_path, &vad_path).map_err(|e| anyhow!("Không thể tải mô hình TinyASR: {e}"))?;
    let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(2));
    models.set_threads(threads);
    let supported = models.langs();
    let chosen = tinyasr_lang(lang, &supported)?;
    let mut tr = tinyasr::Transcription::new(&models, chosen, tinyasr::DEFAULT_BEAM).map_err(|e| anyhow!("Không thể khởi tạo TinyASR: {e}"))?;
    let mut out = vec![];
    let total = pcm16.len() as f32;
    let mut done = 0usize;
    for chunk in pcm16.chunks(160_000) {
        if j.cancelled() {
            bail!("Đã hủy");
        }
        tr.push(chunk);
        for piece in tr.by_ref() {
            push_grouped_words(&mut out, &piece, max_chars);
        }
        done += chunk.len();
        j.set(0.3 + 0.65 * (done as f32 / total).min(1.0));
    }
    if j.cancelled() {
        bail!("Đã hủy");
    }
    tr.finish();
    for piece in tr {
        push_grouped_words(&mut out, &piece, max_chars);
    }
    j.set(1.0);
    Ok(out)
}

pub fn transcribe(lib: &Arc<Library>, a: &Arc<Asset>, id: &str, lang: &str) {
    let (id, lang) = (id.to_string(), lang.to_string());
    lib.job(a, "transcript", format!("Chép lời {}", a.media.name), move |l, a, j| {
        let mp = model(j, &id)?;
        l.wait_ready(a, &j.cancel)?;
        let v = if crate::tools::is_tinyasr(&id) {
            let pcm = a.pcm.read().unwrap().clone().ok_or_else(|| anyhow!("Clip này không có âm thanh"))?;
            let pcm16 = pcm_to_16k(pcm.samples());
            run_tinyasr(&mp, &pcm16, &lang, 42, j)?
        } else {
            let wav = voice(l, a, "speech.wav")?;
            // Potongan pendek per kata supaya enak dibaca sebagai subtitle.
            let r = listen(l, &wav, &mp, &lang, &["-ml", "42", "-sow"], secs(a.media.duration), j);
            let _ = std::fs::remove_file(&wav);
            parse(&r?)?
        };
        std::fs::write(l.file(&a.key, "transcript.json"), serde_json::to_vec(&v)?)?;
        *a.transcript.write().unwrap() = Some(Arc::new(v));
        // Boleh diulang, misalnya dengan model yang lebih besar.
        l.finish(a, "transcript");
        Ok(())
    });
}

/// Dengarkan kata demi kata, termasuk bunyi ragu seperti "eee" dan "um".
pub fn words(lib: &Arc<Library>, a: &Arc<Asset>, id: &str, lang: &str) {
    let (id, lang) = (id.to_string(), lang.to_string());
    lib.job(a, "words", format!("Đang tìm từ đệm trong {}", a.media.name), move |l, a, j| {
        let mp = model(j, &id)?;
        l.wait_ready(a, &j.cancel)?;
        let v = if crate::tools::is_tinyasr(&id) {
            let pcm = a.pcm.read().unwrap().clone().ok_or_else(|| anyhow!("Clip này không có âm thanh"))?;
            let pcm16 = pcm_to_16k(pcm.samples());
            run_tinyasr(&mp, &pcm16, &lang, 0, j)?
        } else {
            let wav = voice(l, a, "words.wav")?;
            // Contoh kalimat membuat mesin menuliskan bunyi ragu, yang biasanya dilewati.
            let hint = if lang == "id" { "Eee, jadi, em, anu... hmm, ya, ehm, begitu. Um, uh, eee, terus..." } else { "Um, so, uh, like... hmm, you know, er, ah. Umm, uhh, well..." };
            let r = listen(l, &wav, &mp, &lang, &["-ml", "1", "-sow", "--prompt", hint], secs(a.media.duration), j);
            let _ = std::fs::remove_file(&wav);
            parse(&r?)?
        };
        std::fs::write(l.file(&a.key, "words.json"), serde_json::to_vec(&v)?)?;
        *a.words.write().unwrap() = Some(Arc::new(v));
        l.finish(a, "words");
        Ok(())
    });
}

/// Lirik sebuah lagu: vokalnya ditonjolkan dulu, lalu didengarkan. Waktu dihitung dari awal rentang.
pub fn lyrics(l: &Arc<Library>, m: &Media, range: (Ticks, Ticks), id: &str, lang: &str, j: &Job) -> Result<Vec<(Ticks, Ticks, String)>> {
    let a = l.asset(m);
    let mp = model(j, id)?;
    l.wait_ready(&a, &j.cancel)?;
    let pcm = a.pcm.read().unwrap().clone().ok_or_else(|| anyhow!("Clip này không có âm thanh"))?;
    let mut d: Vec<[f32; 2]> = (range.0 / TICKS_PER_SAMPLE..range.1 / TICKS_PER_SAMPLE).map(|i| pcm.get(i)).collect();
    // Hanya lagu stereo yang vokalnya bisa ditonjolkan; rekaman mono didengarkan apa adanya.
    let side = d.iter().step_by(7).map(|v| (v[0] - v[1]).abs()).sum::<f32>() / d.iter().step_by(7).map(|v| v[0].abs() + v[1].abs()).sum::<f32>().max(1e-6);
    if side > 0.05 {
        let v = d.clone();
        crate::sound::process(&mut d, &Sound { vocals: Vocals::Only, ..Default::default() });
        d.iter_mut().zip(v).for_each(|(x, o)| *x = [x[0] + o[0] * 0.15, x[1] + o[1] * 0.15]);
    }
    let v = if crate::tools::is_tinyasr(id) {
        let pcm16 = stereo_to_16k(&d);
        run_tinyasr(&mp, &pcm16, lang, 46, j)?
    } else {
        let (full, wav) = (l.file(&a.key, "lirik48.wav"), l.file(&a.key, "lirik.wav"));
        crate::derive::wav(&full, d.iter().copied(), d.len())?;
        let o = tool("ffmpeg")?.args(["-v", "error", "-y", "-i"]).arg(&full).args(["-ar", "16000", "-ac", "1"]).arg(&wav).output()?;
        let _ = std::fs::remove_file(&full);
        if !o.status.success() {
            bail!("{}", tail(&String::from_utf8_lossy(&o.stderr)));
        }
        let hint = if lang == "id" { "Lirik lagu:" } else { "Song lyrics:" };
        let r = listen(l, &wav, &mp, lang, &["-ml", "46", "-sow", "--prompt", hint], secs(range.1 - range.0), j);
        let _ = std::fs::remove_file(&wav);
        parse(&r?)?
    };
    if v.is_empty() {
        bail!("Không nghe rõ lời nào trong bài hát này");
    }
    Ok(v)
}

/// Baca keluaran JSON whisper.cpp; buang penanda bunyi seperti [MUSIC].
pub fn parse(s: &str) -> Result<Vec<(Ticks, Ticks, String)>> {
    let j: serde_json::Value = serde_json::from_str(s)?;
    let items = j["transcription"].as_array().ok_or_else(|| anyhow!("Định dạng bản chép lời không xác định"))?;
    Ok(items
        .iter()
        .filter_map(|i| {
            let (a, b) = (i["offsets"]["from"].as_i64()?, i["offsets"]["to"].as_i64()?);
            let t = i["text"].as_str()?.trim();
            // Lirik ditulis di antara not balok; hanya notnya yang dibuang.
            let t = if t.starts_with('♪') { t.trim_matches(|c: char| c == '♪' || c.is_whitespace()) } else { t };
            let noise = t.is_empty() || (t.starts_with(['[', '(', '*']) && t.ends_with([']', ')', '*']));
            (!noise && b > a).then(|| (a * TPS / 1000, b * TPS / 1000, t.to_string()))
        })
        .collect())
}
