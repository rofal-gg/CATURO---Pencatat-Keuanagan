slint::include_modules!();

#[cfg(target_os = "android")]
mod android_ui {
    use super::*;
    use ai::ChatModel;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, OnceLock};

    static WINDOW: OnceLock<Mutex<Option<slint::Weak<MainWindow>>>> = OnceLock::new();
    static STOP: OnceLock<Mutex<Option<Arc<AtomicBool>>>> = OnceLock::new();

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
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    if let Some(reason) = text.strip_prefix("ERROR: ") {
                        window.set_status(format!("Gagal memilih: {reason}").into());
                    } else {
                        window.set_model_path(text.into());
                        window.set_status("Model siap. Tulis prompt lalu kirim.".into());
                    }
                }
            });
        }
    }

    fn open_model_picker(app: slint::android::AndroidApp) {
        let app_for_java = app.clone();
        app.run_on_java_main_thread(Box::new(move || {
            let app = app_for_java;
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
                env.call_static_method(class, "pick", "()V", &[])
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

        let picker_app = app.clone();
        window.on_pick_model(move || open_model_picker(picker_app.clone()));

        let weak = window.as_weak();
        window.on_send_prompt(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let model = window.get_model_path().to_string();
            let prompt = window.get_prompt().to_string();
            if model.is_empty() || prompt.is_empty() {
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
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(window) = weak.upgrade() {
                                let mut answer = window.get_answer().to_string();
                                answer.push_str(&piece);
                                window.set_answer(answer.into());
                            }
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
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(window) = weak.upgrade() {
                        window.set_busy(false);
                        window.set_status(message.into());
                        window.set_stats(stats.into());
                    }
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

        window.run().unwrap();
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app.clone()).unwrap();
    android_ui::run(app);
}
