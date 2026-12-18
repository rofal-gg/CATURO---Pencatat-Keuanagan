#[cfg(any(feature = "llm", test))]
use std::fs::File;
#[cfg(any(feature = "llm", test))]
use std::io::Read;
#[cfg(any(feature = "ocr", feature = "stt"))]
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

pub const DEFAULT_N_CTX: u32 = 2048;
pub const DEFAULT_THREADS: i32 = 4;
pub const DEFAULT_MAX_TOKENS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GenerationStats {
    pub tokens: usize,
    pub elapsed_ms: u128,
    pub tokens_per_second: f64,
    pub ram_mb: u64,
}

pub trait ChatModel: Send + Sync {
    fn answer_once(
        &self,
        model_path: &str,
        prompt: &str,
        max_tokens: usize,
        stop: &AtomicBool,
        on_token: &dyn Fn(&str),
    ) -> Result<GenerationStats, String>;
}

pub struct MockChatModel;

impl ChatModel for MockChatModel {
    fn answer_once(
        &self,
        _model_path: &str,
        _prompt: &str,
        max_tokens: usize,
        stop: &AtomicBool,
        on_token: &dyn Fn(&str),
    ) -> Result<GenerationStats, String> {
        let parts = ["Ini ", "jawaban ", "uji ", "offline."];
        let started = Instant::now();
        let mut tokens = 0;
        for part in parts {
            if stop.load(Ordering::Relaxed) || tokens >= max_tokens {
                break;
            }
            on_token(part);
            tokens += 1;
        }
        let elapsed_ms = started.elapsed().as_millis();
        let seconds = elapsed_ms as f64 / 1000.0;
        Ok(GenerationStats {
            tokens,
            elapsed_ms,
            tokens_per_second: if seconds > 0.0 {
                tokens as f64 / seconds
            } else {
                0.0
            },
            ram_mb: resident_mb(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct OcrResult {
    pub lines: Vec<String>,
    pub elapsed_ms: u128,
    pub ram_mb: u64,
}

pub trait ReceiptOcr: Send + Sync {
    fn read_receipt(
        &self,
        image_path: &str,
        model_dir: &str,
        on_line: &dyn Fn(&str),
    ) -> Result<OcrResult, String>;
}

pub struct MockReceiptOcr;

impl ReceiptOcr for MockReceiptOcr {
    fn read_receipt(
        &self,
        _image_path: &str,
        _model_dir: &str,
        on_line: &dyn Fn(&str),
    ) -> Result<OcrResult, String> {
        let samples = [
            "INDOMARET",
            "12/12/2026 14:32",
            "TOTAL 45.000",
            "TUNAI 50.000",
            "KEMBALI 5.000",
        ];
        let started = Instant::now();
        let mut lines = Vec::new();
        for line in samples {
            on_line(line);
            lines.push(line.to_string());
        }
        Ok(OcrResult {
            lines,
            elapsed_ms: started.elapsed().as_millis(),
            ram_mb: resident_mb(),
        })
    }
}

#[cfg(feature = "ocr")]
pub struct PpOcrReceiptOcr;

#[cfg(feature = "ocr")]
impl ReceiptOcr for PpOcrReceiptOcr {
    fn read_receipt(
        &self,
        image_path: &str,
        model_dir: &str,
        on_line: &dyn Fn(&str),
    ) -> Result<OcrResult, String> {
        use oar_ocr::oarocr::OAROCRBuilder;
        use oar_ocr::utils::load_image;

        let runtime = Path::new(model_dir).join("libonnxruntime.so");
        if !runtime.is_file() {
            return Err(format!("libonnxruntime.so tidak ada di {model_dir}"));
        }
        unsafe { std::env::set_var("ORT_DYLIB_PATH", &runtime) };

        let detection = Path::new(model_dir).join("det.onnx");
        let recognition = Path::new(model_dir).join("rec.onnx");
        let dictionary = Path::new(model_dir).join("rec_dict.txt");
        for path in [&detection, &recognition, &dictionary] {
            if !path.is_file() {
                return Err(format!("File model tidak ada: {}", path.display()));
            }
        }

        let engine = OAROCRBuilder::new(
            detection.to_str().ok_or("Path det.onnx tidak valid")?,
            recognition.to_str().ok_or("Path rec.onnx tidak valid")?,
            dictionary.to_str().ok_or("Path rec_dict.txt tidak valid")?,
        )
        .image_batch_size(1)
        .region_batch_size(16)
        .build()
        .map_err(|e| format!("OCR gagal dibuat: {e:?}"))?;

        let started = Instant::now();
        let image =
            load_image(Path::new(image_path)).map_err(|e| format!("Gambar gagal dibaca: {e:?}"))?;
        let results = engine
            .predict(vec![image])
            .map_err(|e| format!("OCR gagal dijalankan: {e:?}"))?;

        let mut lines = Vec::new();
        for result in results {
            for region in result.text_regions {
                if let Some(text) = region.text {
                    if text.trim().is_empty() {
                        continue;
                    }
                    on_line(&text);
                    lines.push(text.to_string());
                }
            }
        }
        Ok(OcrResult {
            lines,
            elapsed_ms: started.elapsed().as_millis(),
            ram_mb: resident_mb(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct Transcription {
    pub text: String,
    pub elapsed_ms: u128,
}

pub trait SpeechToText: Send + Sync {
    fn transcribe(
        &self,
        wav_path: &str,
        model_dir: &str,
        lib_path: &str,
    ) -> Result<Transcription, String>;
}

pub struct MockSpeechToText;

impl SpeechToText for MockSpeechToText {
    fn transcribe(
        &self,
        _wav_path: &str,
        _model_dir: &str,
        _lib_path: &str,
    ) -> Result<Transcription, String> {
        let started = Instant::now();
        Ok(Transcription {
            text: "satu dua tiga empat lima".to_string(),
            elapsed_ms: started.elapsed().as_millis(),
        })
    }
}

#[cfg(feature = "stt")]
pub struct SherpaSpeechToText;

#[cfg(feature = "stt")]
impl SpeechToText for SherpaSpeechToText {
    fn transcribe(
        &self,
        wav_path: &str,
        model_dir: &str,
        _lib_path: &str,
    ) -> Result<Transcription, String> {
        use sherpa_onnx::{
            OnlineModelConfig, OnlineRecognizer, OnlineRecognizerConfig,
            OnlineTransducerModelConfig,
        };

        let dir = Path::new(model_dir);
        let pick = |contains: &str, suffix: &str| -> Result<String, String> {
            let mut found = Vec::new();
            let entries =
                std::fs::read_dir(dir).map_err(|e| format!("Folder model tidak dibaca: {e}"))?;
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.contains(contains) && name.ends_with(suffix) {
                    if let Some(path) = entry.path().to_str() {
                        found.push(path.to_string());
                    }
                }
            }
            found.sort();
            found
                .into_iter()
                .next()
                .ok_or_else(|| format!("File model tidak ada: {contains}{suffix}"))
        };
        let encoder = pick("encoder", ".onnx")?;
        let decoder = pick("decoder", ".onnx")?;
        let joiner = pick("joiner", ".onnx")?;
        let tokens = pick("tokens", ".txt")?;
        let bpe_vocab = pick("bpe_vocab", ".txt").ok();
        let hotwords = dir
            .parent()
            .map(|parent| parent.join("hotwords.txt").to_string_lossy().into_owned())
            .filter(|path| Path::new(path).is_file());

        let build = |with_hotwords: bool| -> Option<OnlineRecognizer> {
            let mut model = OnlineModelConfig::default();
            model.transducer = OnlineTransducerModelConfig {
                encoder: Some(encoder.clone()),
                decoder: Some(decoder.clone()),
                joiner: Some(joiner.clone()),
            };
            model.tokens = Some(tokens.clone());
            model.num_threads = 4;
            if with_hotwords {
                model.modeling_unit = Some("bpe".to_string());
                model.bpe_vocab = bpe_vocab.clone();
            }
            let mut config = OnlineRecognizerConfig::default();
            config.model_config = model;
            config.decoding_method = Some("modified_beam_search".to_string());
            config.max_active_paths = 4;
            if with_hotwords {
                config.hotwords_file = hotwords.clone();
                config.hotwords_score = 2.0;
            }
            OnlineRecognizer::create(&config)
        };
        let recognizer = (if hotwords.is_some() {
            build(true).or_else(|| build(false))
        } else {
            build(false)
        })
        .ok_or_else(|| "Recognizer sherpa-onnx gagal dibuat".to_string())?;

        let wav = std::fs::read(wav_path).map_err(|e| format!("Rekam suara tidak dibaca: {e}"))?;
        let pcm = wav_pcm(&wav)?;
        let samples: Vec<f32> = pcm
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.0)
            .collect();

        let started = Instant::now();
        let stream = recognizer.create_stream();
        for chunk in samples.chunks(1600) {
            stream.accept_waveform(16_000, chunk);
            while recognizer.is_ready(&stream) {
                recognizer.decode(&stream);
            }
        }
        stream.input_finished();
        while recognizer.is_ready(&stream) {
            recognizer.decode(&stream);
        }
        let text = recognizer
            .get_result(&stream)
            .map(|result| result.text)
            .unwrap_or_default();
        Ok(Transcription {
            text,
            elapsed_ms: started.elapsed().as_millis(),
        })
    }
}

#[cfg(feature = "stt")]
fn read_u16(bytes: &[u8], at: usize) -> Option<u16> {
    let raw = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([raw[0], raw[1]]))
}

#[cfg(feature = "stt")]
fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let raw = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
}

#[cfg(feature = "stt")]
fn wav_pcm(bytes: &[u8]) -> Result<&[u8], String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("File bukan WAV PCM".to_string());
    }
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = read_u32(bytes, pos + 4).ok_or("Header WAV terpotong")? as usize;
        let start = pos + 8;
        if start + size > bytes.len() {
            break;
        }
        if id == b"fmt " {
            if size < 16 {
                return Err("Header fmt WAV terlalu pendek".to_string());
            }
            let channels = read_u16(bytes, start + 2).ok_or("Header fmt terpotong")?;
            let rate = read_u32(bytes, start + 4).ok_or("Header fmt terpotong")?;
            let bits = read_u16(bytes, start + 14).ok_or("Header fmt terpotong")?;
            if channels != 1 || rate != 16_000 || bits != 16 {
                return Err(format!(
                    "Audio harus PCM 16 kHz mono 16 bit (dapat {rate} Hz, {channels} kanal, {bits} bit)"
                ));
            }
        } else if id == b"data" {
            return Ok(&bytes[start..start + size]);
        }
        pos = start + size + (size % 2);
    }
    Err("Chunk data WAV tidak ditemukan".to_string())
}

#[cfg(feature = "llm")]
pub struct LlamaChatModel;

#[cfg(feature = "llm")]
impl ChatModel for LlamaChatModel {
    fn answer_once(
        &self,
        model_path: &str,
        prompt: &str,
        max_tokens: usize,
        stop: &AtomicBool,
        on_token: &dyn Fn(&str),
    ) -> Result<GenerationStats, String> {
        use llama_cpp_2::context::params::LlamaContextParams;
        use llama_cpp_2::llama_backend::LlamaBackend;
        use llama_cpp_2::llama_batch::LlamaBatch;
        use llama_cpp_2::model::LlamaModel;
        use llama_cpp_2::model::params::LlamaModelParams;
        use llama_cpp_2::sampling::LlamaSampler;
        use std::num::NonZeroU32;
        use std::pin::pin;

        check_gguf(model_path)?;

        let backend = LlamaBackend::init().map_err(|e| format!("Backend gagal: {e:?}"))?;
        let model_params = pin!(LlamaModelParams::default());
        let model = LlamaModel::load_from_file(&backend, model_path, &*model_params)
            .map_err(|e| format!("Model gagal dimuat: {e:?}"))?;

        let full_prompt = match build_prompt(&model, prompt) {
            Ok(value) => value,
            Err(reason) => {
                eprintln!("chat template tidak dipakai: {reason}");
                prompt.to_string()
            }
        };

        let vocab = model.vocab();
        let tokens_list = vocab.tokenize(full_prompt.as_bytes(), true, true);
        if tokens_list.is_empty() {
            return Err("Prompt menghasilkan nol token".to_string());
        }

        let ctx_params = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(DEFAULT_N_CTX))
            .with_n_threads(DEFAULT_THREADS)
            .with_n_threads_batch(DEFAULT_THREADS);
        let mut ctx = model
            .new_context(&backend, ctx_params)
            .map_err(|e| format!("Konteks gagal: {e:?}"))?;

        if tokens_list.len() >= ctx.n_ctx() as usize {
            return Err("Prompt lebih panjang dari konteks".to_string());
        }

        let mut batch = LlamaBatch::new(512, 1);
        let last_index =
            i32::try_from(tokens_list.len()).map_err(|_| "Prompt terlalu panjang".to_string())? - 1;
        for (i, token) in (0_i32..).zip(tokens_list) {
            let is_last = i == last_index;
            batch
                .add(token, i, &[0], is_last)
                .map_err(|e| format!("Batch gagal: {e:?}"))?;
        }
        ctx.decode(&mut batch)
            .map_err(|e| format!("Prompt gagal diproses: {e:?}"))?;

        let mut sampler = LlamaSampler::chain_simple([
            LlamaSampler::temp(0.7),
            LlamaSampler::top_p(0.9, 1),
            LlamaSampler::dist(1234),
        ]);
        let max_pos = i32::try_from(ctx.n_ctx().saturating_sub(8))
            .map_err(|_| "Konteks terlalu besar".to_string())?;
        let mut n_cur = batch.n_tokens();
        let mut generated = 0usize;
        let mut pending = Vec::<u8>::new();
        let started = Instant::now();

        while generated < max_tokens && n_cur < max_pos {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let token = sampler.sample(&ctx, batch.n_tokens() - 1);
            sampler.accept(token);
            if vocab.is_eog(token) {
                break;
            }
            let piece = vocab.token_to_piece(token, true, None);
            pending.extend_from_slice(&piece);
            if let Some(text) = take_valid_utf8(&mut pending) {
                on_token(&text);
            }
            generated += 1;
            batch.clear();
            batch
                .add(token, n_cur, &[0], true)
                .map_err(|e| format!("Batch gagal: {e:?}"))?;
            n_cur += 1;
            ctx.decode(&mut batch)
                .map_err(|e| format!("Dekode gagal: {e:?}"))?;
        }
        if !pending.is_empty() {
            let text = String::from_utf8_lossy(&pending).into_owned();
            on_token(&text);
        }

        let elapsed_ms = started.elapsed().as_millis();
        let seconds = elapsed_ms as f64 / 1000.0;
        Ok(GenerationStats {
            tokens: generated,
            elapsed_ms,
            tokens_per_second: if seconds > 0.0 {
                generated as f64 / seconds
            } else {
                0.0
            },
            ram_mb: resident_mb(),
        })
    }
}

#[cfg(feature = "llm")]
fn build_prompt(model: &llama_cpp_2::model::LlamaModel, prompt: &str) -> Result<String, String> {
    use llama_cpp_2::model::{LlamaChatMessage, LlamaChatTemplate};

    let template: LlamaChatTemplate = model
        .chat_template(None)
        .map_err(|e| format!("template tidak ada: {e:?}"))?;
    let system = LlamaChatMessage::new(
        "system".to_string(),
        "Jawab singkat dalam bahasa Indonesia.".to_string(),
    )
    .map_err(|e| format!("pesan sistem invalid: {e:?}"))?;
    let user = LlamaChatMessage::new("user".to_string(), prompt.to_string())
        .map_err(|e| format!("pesan pengguna invalid: {e:?}"))?;
    model
        .apply_chat_template(&template, &[system, user], true)
        .map_err(|e| format!("template gagal diterapkan: {e:?}"))
}

#[cfg(any(feature = "llm", test))]
fn check_gguf(path: &str) -> Result<(), String> {
    let mut file = File::open(path).map_err(|e| format!("File tidak dibuka: {e}"))?;
    let mut magic = [0_u8; 4];
    file.read_exact(&mut magic)
        .map_err(|e| format!("File terlalu pendek: {e}"))?;
    if &magic != b"GGUF" {
        return Err("File bukan GGUF".to_string());
    }
    Ok(())
}

#[cfg(any(feature = "llm", test))]
fn take_valid_utf8(pending: &mut Vec<u8>) -> Option<String> {
    if pending.is_empty() {
        return None;
    }
    match std::str::from_utf8(pending) {
        Ok(text) => {
            let owned = text.to_owned();
            pending.clear();
            Some(owned)
        }
        Err(error) => {
            let valid = error.valid_up_to();
            if valid == 0 {
                if let Some(length) = error.error_len() {
                    pending.drain(..length);
                }
                return None;
            }
            let owned = String::from_utf8_lossy(&pending[..valid]).into_owned();
            pending.drain(..valid);
            Some(owned)
        }
    }
}

pub fn resident_mb() -> u64 {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
            for line in status.lines() {
                if let Some(value) = line.strip_prefix("VmRSS:") {
                    if let Some(kb) = value
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<u64>().ok())
                    {
                        return kb / 1024;
                    }
                }
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gguf_magic_is_checked() {
        use std::io::Write;
        let path = std::env::temp_dir().join(format!(
            "caturo-gguf-{}-{}.bin",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut file = File::create(&path).unwrap();
        file.write_all(b"GGUFdummy").unwrap();
        drop(file);
        assert!(check_gguf(path.to_str().unwrap()).is_ok());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn utf8_prefix_is_streamed_without_splitting_a_character() {
        let mut pending = vec![0xF0, 0x9F];
        assert_eq!(take_valid_utf8(&mut pending), None);
        pending.extend_from_slice(&[0x98, 0x80, b'o']);
        assert_eq!(take_valid_utf8(&mut pending), Some("😀o".to_string()));
        assert!(pending.is_empty());
    }

    #[test]
    fn mock_stt_returns_transcript() {
        let result = MockSpeechToText
            .transcribe("tidak dipakai", "tidak dipakai", "tidak dipakai")
            .unwrap();
        assert_eq!(result.text, "satu dua tiga empat lima");
    }

    #[test]
    fn mock_ocr_streams_lines_and_reports_time() {
        let lines = std::cell::RefCell::new(Vec::new());
        let result = MockReceiptOcr
            .read_receipt("tidak dipakai", "tidak dipakai", &|line| {
                lines.borrow_mut().push(line.to_string())
            })
            .unwrap();
        assert_eq!(lines.borrow().len(), 5);
        assert_eq!(result.lines, *lines.borrow());
        assert!(result.lines.iter().any(|line| line.contains("TOTAL")));
    }

    #[test]
    fn mock_streams_tokens_and_reports_stats() {
        let stop = AtomicBool::new(false);
        let answer = std::cell::RefCell::new(String::new());
        let stats = MockChatModel
            .answer_once("tidak dipakai", "halo", 128, &stop, &|text| {
                answer.borrow_mut().push_str(text)
            })
            .unwrap();
        assert_eq!(answer.borrow().as_str(), "Ini jawaban uji offline.");
        assert_eq!(stats.tokens, 4);
    }
}
