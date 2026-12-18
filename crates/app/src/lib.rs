slint::include_modules!();

#[cfg(target_os = "android")]
mod android_ui {
    use super::*;

    fn device_date(app: &slint::android::AndroidApp) -> Option<String> {
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            let value = env.call_static_method(class, "dateText", "()Ljava/lang/String;", &[])?;
            let object = value.l()?;
            let text = unsafe { jni::objects::JString::from_raw(object.as_raw()) };
            let value = env.get_string(&text)?;
            Ok::<String, jni::errors::Error>(value.to_string_lossy().into_owned())
        })();
        std::mem::forget(activity);
        result.ok()
    }

    fn finish_activity(app: slint::android::AndroidApp) {
        app.clone().run_on_java_main_thread(Box::new(move || {
            let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else {
                return;
            };
            let Ok(mut env) = vm.attach_current_thread() else {
                return;
            };
            let raw = app.activity_as_ptr() as jni::sys::jobject;
            let activity = unsafe { jni::objects::JObject::from_raw(raw) };
            let _ = env.call_method(&activity, "finish", "()V", &[]);
            std::mem::forget(activity);
        }));
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onModelSelected(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _value: jni::objects::JString<'_>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onImageSelected(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _path: jni::objects::JString<'_>,
        _files_dir: jni::objects::JString<'_>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onAudioReady(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _path: jni::objects::JString<'_>,
        _files_dir: jni::objects::JString<'_>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onMicPermission(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _granted: bool,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onSttStatus(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _message: jni::objects::JString<'_>,
    ) {
    }

    pub fn run(app: slint::android::AndroidApp) {
        let window = MainWindow::new().unwrap();
        window.set_date_text(device_date(&app).unwrap_or_default().into());

        let exit_app = app.clone();
        window.on_exit_app(move || finish_activity(exit_app.clone()));

        window.run().unwrap();
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app.clone()).unwrap();
    android_ui::run(app);
}
