slint::include_modules!();

#[cfg(target_os = "android")]
mod android_ui {
    use super::*;
    use ai::{ChatModel, ReceiptOcr, SpeechToText};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, OnceLock};

    static WINDOW: OnceLock<Mutex<Option<slint::Weak<MainWindow>>>> = OnceLock::new();
    static STOP: OnceLock<Mutex<Option<Arc<AtomicBool>>>> = OnceLock::new();
    static OCR_STOP: OnceLock<Mutex<Option<Arc<AtomicBool>>>> = OnceLock::new();
    static OCR_DIR: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    static STT_DIR: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    static RUNNING: AtomicBool = AtomicBool::new(false);

    fn show(weak: slint::Weak<MainWindow>, action: impl FnOnce(&MainWindow) + Send + 'static) {
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(window) = weak.upgrade() {
                action(&window);
            }
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onModelSelected(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        value: jni::objects::JString<'_>,
    ) {
        let text = env
            .get_string(&value)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_else(|_| "ERROR: nilai tidak terbaca".to_string());
        let weak = WINDOW
            .get()
            .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()));
        if let Some(weak) = weak {
            show(weak, move |window| {
                if let Some(reason) = text.strip_prefix("ERROR: ") {
                    window.set_status(format!("Gagal memilih: {reason}").into());
                } else {
                    window.set_model_path(text.into());
                    window.set_status("Model siap. Tulis prompt lalu kirim.".into());
                }
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onImageSelected(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        path: jni::objects::JString<'_>,
        files_dir: jni::objects::JString<'_>,
    ) {
        let mut read = |value: &jni::objects::JString<'_>| {
            env.get_string(value)
                .map(|text| text.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        let image = read(&path);
        let base = read(&files_dir);
        if !image.is_empty() && !base.is_empty() {
            if let Some(slot) = OCR_DIR.get() {
                if let Ok(mut guard) = slot.lock() {
                    guard.replace(format!("{base}/ocr"));
                }
            }
        }
        let weak = WINDOW
            .get()
            .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()));
        if let Some(weak) = weak {
            show(weak, move |window| {
                if let Some(reason) = image.strip_prefix("ERROR: ") {
                    window.set_ocr_status(format!("Gagal memilih: {reason}").into());
                } else if image.is_empty() {
                    window.set_ocr_image_path("".into());
                    window.set_ocr_status("Foto tidak dipilih.".into());
                } else {
                    window.set_ocr_image_path(image.into());
                    window.set_ocr_lines("".into());
                    window.set_ocr_stats("".into());
                    window.set_ocr_status("Foto siap. Letakkan model OCR di folder ocr/. ".into());
                }
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onAudioReady(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        path: jni::objects::JString<'_>,
        files_dir: jni::objects::JString<'_>,
    ) {
        let mut read = |value: &jni::objects::JString<'_>| {
            env.get_string(value)
                .map(|text| text.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        let audio = read(&path);
        let base = read(&files_dir);
        if !audio.is_empty() && !base.is_empty() {
            if let Some(slot) = STT_DIR.get() {
                if let Ok(mut guard) = slot.lock() {
                    guard.replace(format!("{base}/stt"));
                }
            }
        }
        let weak = WINDOW
            .get()
            .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()));
        if let Some(weak) = weak {
            show(weak, move |window| {
                if let Some(reason) = audio.strip_prefix("ERROR: ") {
                    window.set_stt_status(format!("Gagal: {reason}").into());
                } else {
                    window.set_stt_audio_path(audio.into());
                    window.set_stt_transcript("".into());
                    window.set_stt_stats("".into());
                    window.set_stt_status("Rekam siap. Tekan Transkripkan.".into());
                }
            });
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onMicPermission(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        granted: bool,
    ) {
        let weak = WINDOW
            .get()
            .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()));
        if let Some(weak) = weak {
            let message = if granted {
                "Izin mikrofon diberikan."
            } else {
                "Izin mikrofon ditolak."
            };
            show(weak, move |window| window.set_stt_status(message.into()));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onSttStatus(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        value: jni::objects::JString<'_>,
    ) {
        let text = env
            .get_string(&value)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        let weak = WINDOW
            .get()
            .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()));
        if let Some(weak) = weak {
            show(weak, move |window| window.set_stt_status(text.into()));
        }
    }

    fn open_picker(app: slint::android::AndroidApp, method: &'static str) {
        app.clone().run_on_java_main_thread(Box::new(move || {
            let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
            let Ok(vm) = vm else {
                eprintln!("JNI VM tidak tersedia");
                return;
            };
            let mut guard = match vm.attach_current_thread() {
                Ok(guard) => guard,
                Err(error) => {
                    eprintln!("JNI attach gagal: {error:?}");
                    return;
                }
            };
            let env = &mut *guard;
            let raw = app.activity_as_ptr() as jni::sys::jobject;
            let activity = unsafe { jni::objects::JObject::from_raw(raw) };
            let result = (|| {
                let class = env.get_object_class(&activity)?;
                env.call_static_method(class, method, "()V", &[])
            })();
            std::mem::forget(activity);
            if let Err(error) = result {
                eprintln!("JNI picker gagal: {error:?}");
                let _ = env.exception_describe();
                let _ = env.exception_clear();
            }
        }));
    }

    pub fn run(app: slint::android::AndroidApp) {
        let window = MainWindow::new().unwrap();
        WINDOW
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .replace(window.as_weak());
        STOP.get_or_init(Default::default);
        OCR_STOP.get_or_init(Default::default);
        OCR_DIR.get_or_init(Default::default);
        STT_DIR.get_or_init(Default::default);

        let picker_app = app.clone();
        window.on_pick_model(move || open_picker(picker_app.clone(), "pick"));

        let picker_app = app.clone();
        window.on_pick_receipt(move || open_picker(picker_app.clone(), "pickPhoto"));

        let weak = window.as_weak();
        window.on_send_prompt(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if RUNNING.swap(true, Ordering::SeqCst) {
                window.set_status("Proses lain masih berjalan.".into());
                return;
            }
            let model = window.get_model_path().to_string();
            let prompt = window.get_prompt().to_string();
            if model.is_empty() || prompt.is_empty() {
                RUNNING.store(false, Ordering::SeqCst);
                return;
            }
            let flag = Arc::new(AtomicBool::new(false));
            if let Some(slot) = STOP.get() {
                *slot.lock().unwrap() = Some(flag.clone());
            }
            window.set_busy(true);
            window.set_answer("".into());
            window.set_stats("".into());
            window.set_status("Memuat model dan memproses prompt…".into());

            let weak = window.as_weak();
            std::thread::spawn(move || {
                #[cfg(feature = "llm")]
                let engine: Box<dyn ChatModel> = Box::new(ai::LlamaChatModel);
                #[cfg(not(feature = "llm"))]
                let engine: Box<dyn ChatModel> = Box::new(ai::MockChatModel);

                let result =
                    engine.answer_once(&model, &prompt, ai::DEFAULT_MAX_TOKENS, &flag, &|piece| {
                        let weak = weak.clone();
                        let piece = piece.to_string();
                        show(weak, move |window| {
                            let mut answer = window.get_answer().to_string();
                            answer.push_str(&piece);
                            window.set_answer(answer.into());
                        });
                    });
                let message = match &result {
                    Ok(value) => format!(
                        "Selesai: {} token dalam {:.1} detik.",
                        value.tokens,
                        value.elapsed_ms as f64 / 1000.0
                    ),
                    Err(reason) => format!("Gagal: {reason}"),
                };
                let stats = match &result {
                    Ok(value) => format!(
                        "{:.2} token/detik | RAM {} MB | {} token | {} ms",
                        value.tokens_per_second, value.ram_mb, value.tokens, value.elapsed_ms
                    ),
                    Err(_) => String::new(),
                };
                let weak = weak.clone();
                show(weak, move |window| {
                    RUNNING.store(false, Ordering::SeqCst);
                    window.set_busy(false);
                    window.set_status(message.into());
                    window.set_stats(stats.into());
                });
            });
        });

        let weak = window.as_weak();
        window.on_scan_receipt(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if RUNNING.swap(true, Ordering::SeqCst) {
                window.set_ocr_status("Proses lain masih berjalan.".into());
                return;
            }
            let image = window.get_ocr_image_path().to_string();
            let model_dir = OCR_DIR
                .get()
                .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()))
                .unwrap_or_default();
            if image.is_empty() || model_dir.is_empty() {
                RUNNING.store(false, Ordering::SeqCst);
                window.set_ocr_status("Pilih foto dan model OCR terlebih dahulu.".into());
                return;
            }
            let flag = Arc::new(AtomicBool::new(false));
            if let Some(slot) = OCR_STOP.get() {
                *slot.lock().unwrap() = Some(flag.clone());
            }
            window.set_busy(true);
            window.set_ocr_lines("".into());
            window.set_ocr_stats("".into());
            window.set_ocr_status("Membaca struk…".into());

            let weak = window.as_weak();
            std::thread::spawn(move || {
                #[cfg(feature = "ocr")]
                let engine: Box<dyn ReceiptOcr> = Box::new(ai::PpOcrReceiptOcr);
                #[cfg(not(feature = "ocr"))]
                let engine: Box<dyn ReceiptOcr> = Box::new(ai::MockReceiptOcr);

                let result = engine.read_receipt(&image, &model_dir, &|line| {
                    let weak = weak.clone();
                    let line = line.to_string();
                    show(weak, move |window| {
                        let mut text = window.get_ocr_lines().to_string();
                        if !text.is_empty() {
                            text.push('\n');
                        }
                        text.push_str(&line);
                        window.set_ocr_lines(text.into());
                    });
                });
                let message = match &result {
                    Ok(value) => format!("Selesai: {} baris teks.", value.lines.len()),
                    Err(reason) => format!("Gagal: {reason}"),
                };
                let stats = match &result {
                    Ok(value) => format!("{} ms | RAM {} MB", value.elapsed_ms, value.ram_mb),
                    Err(_) => String::new(),
                };
                let weak = weak.clone();
                show(weak, move |window| {
                    RUNNING.store(false, Ordering::SeqCst);
                    window.set_busy(false);
                    window.set_ocr_status(message.into());
                    window.set_ocr_stats(stats.into());
                });
            });
        });

        let mic_app = app.clone();
        window.on_request_mic(move || open_picker(mic_app.clone(), "requestMic"));

        let record_app = app.clone();
        window.on_start_record(move || open_picker(record_app.clone(), "startRecord"));

        let record_app = app.clone();
        window.on_stop_record(move || open_picker(record_app.clone(), "stopRecord"));

        let weak = window.as_weak();
        window.on_transcribe(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if RUNNING.swap(true, Ordering::SeqCst) {
                window.set_stt_status("Proses lain masih berjalan.".into());
                return;
            }
            let audio = window.get_stt_audio_path().to_string();
            let base = STT_DIR
                .get()
                .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()))
                .unwrap_or_default();
            if audio.is_empty() || base.is_empty() {
                RUNNING.store(false, Ordering::SeqCst);
                window.set_stt_status("Rekam suara dan siapkan model Vosk terlebih dahulu.".into());
                return;
            }
            window.set_busy(true);
            window.set_stt_transcript("".into());
            window.set_stt_stats("".into());
            window.set_stt_status("Mengubah suara menjadi teks…".into());

            let weak = window.as_weak();
            std::thread::spawn(move || {
                #[cfg(feature = "stt")]
                let engine: Box<dyn SpeechToText> = Box::new(ai::VoskSpeechToText);
                #[cfg(not(feature = "stt"))]
                let engine: Box<dyn SpeechToText> = Box::new(ai::MockSpeechToText);

                let model_dir = format!("{base}/model");
                let library = format!("{base}/libvosk.so");
                let result = engine.transcribe(&audio, &model_dir, &library);
                let message = match &result {
                    Ok(value) => format!("Selesai: {} karakter.", value.text.chars().count()),
                    Err(reason) => format!("Gagal: {reason}"),
                };
                let stats = match &result {
                    Ok(value) => format!("{} ms", value.elapsed_ms),
                    Err(_) => String::new(),
                };
                let transcript = match result {
                    Ok(value) => value.text,
                    Err(_) => String::new(),
                };
                let weak = weak.clone();
                show(weak, move |window| {
                    RUNNING.store(false, Ordering::SeqCst);
                    window.set_busy(false);
                    window.set_stt_transcript(transcript.into());
                    window.set_stt_status(message.into());
                    window.set_stt_stats(stats.into());
                });
            });
        });

        window.on_stop_generation(move || {
            if let Some(slot) = STOP.get() {
                if let Some(flag) = slot.lock().unwrap().as_ref() {
                    flag.store(true, Ordering::Relaxed);
                }
            }
        });

        window.on_stop_ocr(move || {
            if let Some(slot) = OCR_STOP.get() {
                if let Some(flag) = slot.lock().unwrap().as_ref() {
                    flag.store(true, Ordering::Relaxed);
                }
            }
        });

        window.run().unwrap();
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app.clone()).unwrap();
    android_ui::run(app);
}
