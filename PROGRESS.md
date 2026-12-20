# Progres Proyek

## Tahap 0 — Lingkungan dan APK kosong (selesai, 2026-12-12)
- Toolchain terpasang di WSL2 Ubuntu 24.04: rustc 1.100.1, target `aarch64-linux-android`, cargo-apk2 1.6.0, JDK 17.0.21.1, CMake 3.28.3, Ninja 1.11.1, Clang 18.1.3, Android SDK platform 36 / build-tools 36.0.0 / NDK 30.0.16248370, adb 37.0.3.
- Workspace dibuat: `crates/core`, `crates/ai`, `crates/app`.
- UI Slint 1.19.1 (`backend-android-activity-06`): teks "Halo" dan tombol yang menampilkan jumlah tekanan.
- Manifest: minSdk 28, targetSdk 36, `allowBackup=false`, tanpa izin INTERNET/kamera.
- Verifikasi lolos: `cargo fmt --all --check`, `cargo clippy -p core -- -D warnings`, `cargo test -p core`, `cargo apk2 build`, `aapt2 dump permissions`, `adb install -r`, logcat tanpa crash.
- HP: Infinix X6731B terhubung ke WSL via adb TCP `172.16.15.219:5555` setelah izin USB debugging. Teks tampil, tombol bereaksi.
- Belum diuji: mode pesawat, performa/ukuran rilis, seluruh fitur AI (Tahap 1).

## Tahap 1A — LLM llama.cpp (terblokir di HP, 2026-12-12)
- `crates/ai`: trait `ChatModel`, `MockChatModel` untuk uji PC, dan `LlamaChatModel` di balik feature `llm`. Magic GGUF dicek, chat template bawaan model dipakai, n_ctx 2048, 4 thread, token dialirkan ke callback, statistik token/detik dan VmRSS (MB) dikembalikan. 3 unit test lolos.
- `crates/app`: feature `llm` aktif sebagai default; pemilih file SAF lewat Java (`MainActivity`, `ModelPicker`) + JNI; layar uji sementara berisi pilih GGUF, prompt, jawaban, token/detik, RAM, dan tombol Berhenti.
- Dependensi via `cargo add`: `llama-cpp-2 0.1.161` (default-features=false, `android-shared-stdcxx`) dan `jni 0.21.1`; `Cargo.lock` diperbarui.
- Verifikasi PC lolos: `cargo fmt --all --check`, `cargo clippy -p core -- -D warnings`, `cargo test -p core`, `cargo test -p ai`, `cargo apk2 build` (aarch64), `aapt2 dump permissions` (tanpa INTERNET). `libapp.so` sejajar 16 KB (`Align 0x4000`).
- APK debug 245 MB. Build release selesai dikompilasi tetapi gagal saat packaging karena keystore rilis belum dikonfigurasi (Tahap 13).
- Di HP: APK sempat terpasang, layar uji tampil tanpa crash. Model uji kecil (GGUF acak 7,2 MB dari repo TensorBlock) sudah didorong ke `/sdcard/Download/tiny-test-Q2_K.gguf`.
- BLOKIR: `PhoneMaster`/`HiManager_PkgBlackList` dari sistem Transsion meng-uninstall `id.caturo.tahap1a` sekitar 10 detik setelah pemasangan (`APP_UNINSTALL`, `ACTION_PACKAGE_FULLY_REMOVED`). Alur pemilih file + inferensi + uji mode pesawat belum sempat selesai dijalankan.
- Perlu bantuan pengguna: whitelist/nonaktifkan fitur penghapus aplikasi tersebut, pasang ulang APK, lalu uji manual. Untuk uji nyata pakai GGUF sendiri (Qwen2.5-1.5B Q4_K_M); model kecil di atas hanya untuk uji teknis.

## Serah terima ke MacBook (2026-12-12)
- Seluruh kode Tahap 0 dan Tahap 1A sudah di `origin/master` (`https://github.com/rofal-gg/CATURO---Pencatat-Keuanagan.git`). Commit terakhir sebelum serah terima: `cabbc6c` (perbaikan JNI pemilih model dan logging picker). Working tree bersih, tidak ada pekerjaan lanjutan di mesin Windows.
- Di Mac: `git clone https://github.com/rofal-gg/CATURO---Pencatat-Keuanagan.git`, lalu jalankan opencode di folder hasil clone.
- Toolchain TIDAK ikut ter-clone dan harus dipasang ulang di Mac: Rust + target `aarch64-linux-android`, cargo-apk2 1.6.0, JDK 17, CMake, Ninja, Clang (Xcode Command Line Tools), Android SDK platform 36 / build-tools 36.0.0 / NDK 30.0.16248370. Nilai `ANDROID_HOME`, `NDK_HOME`, dan linker berada di lingkungan WSL, bukan di repo.
- Panduan sudah ada di dalam repo: `PROMPTS.md` (Tahap 0 untuk memeriksa toolchain, Tahap 1A untuk melanjutkan verifikasi) dan `.opencode/skills/rust-android-inti/SKILL.md`. Ikuti `AGENTS.md`: satu tahap per prompt, muat skill yang disebut, verifikasi, lalu catat progres di sini.
- Bloker Tahap 1A ada di perangkat, bukan di mesin build: `PhoneMaster`/`HiManager_PkgBlackList` (Transsion) meng-uninstall paket sekitar 10 detik setelah pemasangan. Perlu whitelist/nonaktifkan, pasang ulang APK, lalu uji mode pesawat. Pindah ke Mac tidak menyelesaikan ini.
- `target/`, `*.apk`, dan `.opencode/node_modules/` sengaja tidak dikirim (tercantum di `.gitignore`). Tidak ada path Windows absolut di kode sumber, sehingga source siap untuk macOS.

## Penyiapan lingkungan di MacBook (2026-12-14)
- Clone diverifikasi: `## master...origin/master`, working tree bersih, `origin` = `https://github.com/rofal-gg/CATURO---Pencatat-Keuanagan.git`. 3 commit terakhir: `900c521`, `2a1fc54`, `cabbc6c`.
- Mesin: Apple Silicon `arm64`, Darwin 25.5.0, Xcode 26.5 / Apple clang 21, JDK 17.0.18 (Temurin).
- Terpasang: rustc/cargo 1.100.1 + target `aarch64-linux-android`; cargo-apk2 1.6.0; CMake 4.5.1; Ninja 1.13.2; Android SDK di `~/Library/Android/sdk` dengan platform `android-36`, build-tools `36.0.0`, NDK `30.0.16248370`, adb `36.0.2`, sdkmanager `20.0`.
- `~/.zshrc` ditambah: `. "$HOME/.cargo/env"`, `ANDROID_HOME`, `ANDROID_SDK_ROOT`, `NDK_HOME=$ANDROID_HOME/ndk/30.0.16248370`, dan `PATH` memuat `$ANDROID_HOME/platform-tools`.
- Verifikasi (output asli ada di transcript sesi ini): `cargo fmt --all --check` EXIT=0 tanpa output; `cargo clippy -p core -- -D warnings` EXIT=0; `cargo test -p core` 0 test, ok, EXIT=0; `cargo test -p ai` 3 passed / 0 failed, EXIT=0 (tidak ada kegagalan akibat flag Android); `cargo apk2 build -p app --target aarch64-linux-android` EXIT=0.
- APK: `target/debug/apk/caturo-tahap1a.apk`. Verifikasi kemasan: `16384 lib/arm64-v8a/libapp.so (OK)` = sejajar 16 KB (`Align 0x4000`), `Verification successful`, ditandatangani dengan `$HOME/.android/debug.keystore`.
- Catatan: cargo-apk2 mencetak peringatan "No activities defined" karena activity didefinisikan lewat `manifest_override` (`crates/app/manifest/AndroidManifest.xml`), bukan metadata Cargo.toml; build tetap berhasil.
- Kode sumber tidak diubah, tahap mana pun belum dimulai. Menunggu prompt berikutnya.

## Tahap 1A — LLM llama.cpp (lolos di HP, 2026-12-15)
- Build Mac: `cargo apk2 build -p app --target aarch64-linux-android` EXIT=0; `aapt2 dump permissions` hanya `package: id.caturo.tahap1a` (tanpa INTERNET); `llvm-readelf -l` menunjukkan ketiga segmen LOAD `Align 0x4000`.
- HP: Infinix X6731B tersambung lewat wireless debugging. Pairing adb dengan port `37561`/kode `823710`, koneksi awal `172.16.15.219:40987`, kemudian port berubah ke `37841`. Setelah debugging terputus, disambung ulang lewat koneksi mDNS + `adb tcpip 5555`; alamat aktif `172.16.15.219:5555`.
- Dua perbaikan kode diperlukan (keduanya nyata, bukan pelemahan uji):
  1. `crates/app/java/id/caturo/tahap1a/MainActivity.java`: menambah `static { System.loadLibrary("app"); }`. Sebelumnya pemilihan file memicu `java.lang.UnsatisfiedLinkError: No implementation found for void id.caturo.tahap1a.MainActivity.onModelSelected(java.lang.String)` dan proses crash. `NativeActivity` memuat `libapp.so` lewat `dlopen`, sehingga JNI classloader tidak mendaftarkannya; simbol sudah benar di `.so`.
  2. `crates/ai/src/lib.rs`: `resident_mb()` diubah ke `#[cfg(any(target_os = "linux", target_os = "android"))]`. Di Android `target_os = "android"`, sehingga sebelumnya RAM selalu 0 MB meskipun `VmRSS` proses 197 MB.
- Verifikasi ulang setelah perbaikan: `cargo fmt --all --check` EXIT=0; `cargo clippy -p core -- -D warnings` EXIT=0; `cargo test -p core` 0 test ok; `cargo test -p ai` 3 passed / 0 failed; `cargo apk2 build` EXIT=0.
- Uji teknis `tiny-test-Q2_K.gguf`: alur pilih file → prompt → jawaban berjalan; status `Selesai: 128 token dalam 0.5 detik`, `271.76 token/detik | RAM 196 MB | 128 token | 471 ms`. Jawaban acak sesuai model uji.
- Uji nyata `Qwen2.5-1.5B-Instruct Q4_K_M` (1,12 GB, repo resmi `Qwen/Qwen2.5-1.5B-Instruct-GGUF`, Apache-2.0): status `Selesai: 36 token dalam 5.3 detik`; jawaban: "Anggaran adalah daftar atau rencana biaya yang ditetapkan untuk suatu organisasi, proyek, atau keperluan tertentu."; `6.79 token/detik | RAM 1286 MB | 36 token | 5303 ms`. Tidak ada crash aplikasi.
- Mode pesawat: diaktifkan via adb (`settings put global airplane_mode_on 1` + broadcast `AIRPLANE_MODE`), Wi-Fi dinyalakan kembali agar adb tetap tersambung; koneksi sempat putus dan dipulihkan. Pengguna mengonfirmasi sudah menguji sendiri dalam mode offline dan semua berjalan baik.
- `PhoneMaster`/`HiManager_PkgBlackList` tidak meng-uninstall paket selama sesi ini (`pm path id.caturo.tahap1a` tetap ada). Bloker lama belum diberi whitelist secara permanen; tetap disarankan.
- Belum diuji: 10 pertanyaan kualitas jawaban, build release + keystore (Tahap 13), dan uji ulang mode pesawat yang direkam sendiri oleh sesi ini (kriteria diterima lewat konfirmasi pengguna). Perubahan kode belum di-commit. Menunggu prompt berikutnya.

## Tahap 1B — OCR PP-OCRv4 mobile (KODE DITULIS, BELUM DIVERIFIKASI, 2026-12-15)
- Kesepakatan baru: seluruh tahap ditulis di Windows tanpa kompilasi; verifikasi, build APK, dan uji HP dilakukan di macOS. Karena itu tahap ini **tidak dinyatakan selesai**.
- Skill dimuat: ai-offline, rust-android-inti, verifikasi-tahap.
- Perubahan kode:
  - `crates/ai/src/lib.rs`: trait `ReceiptOcr`, `OcrResult`, `MockReceiptOcr` (5 baris contoh, dipakai bila feature `ocr` mati), `PpOcrReceiptOcr` di balik feature `ocr` (oar-ocr, `ORT_DYLIB_PATH`, model `det.onnx`/`rec.onnx`/`rec_dict.txt`), 1 unit test mock.
  - `crates/ai/Cargo.toml`: `cargo add oar-ocr@0.11.2 --optional --no-default-features --features simd` dan `cargo add ort@=2.0.0-rc.15 --optional --no-default-features --features load-dynamic,api-31`; `Cargo.lock` ikut diperbarui. Feature `ocr = ["dep:oar-ocr", "dep:ort"]`.
  - `crates/app/Cargo.toml`: feature `ocr = ["ai/ocr"]`.
  - `crates/app/ui/app.slint`: bagian uji OCR (pilih foto struk, Pindai, Berhenti OCR, teks per baris, statistik).
  - `crates/app/src/lib.rs`: JNI `onImageSelected(path, filesDir)`, picker foto, worker OCR di thread terpisah, `RUNNING` mencegah LLM dan OCR berjalan bersamaan.
  - `crates/app/java/id/caturo/tahap1a/PhotoPicker.java` (baru): `ACTION_OPEN_DOCUMENT` image/*, perbaikan orientasi EXIF, batas sisi 1600 px, JPEG ke `filesDir/photos/`. `MainActivity.java`: `pickPhoto()`, `onImageSelected`, penanganan `REQUEST_PICK_PHOTO`. Tanpa izin CAMERA/INTERNET baru.
- Static check di Windows: `cargo fmt --all --check` EXIT=0 (cargo diakses lewat WSL Ubuntu, tidak untuk kompilasi).
- BELUM dijalankan: `cargo clippy`, `cargo test`, `cargo apk2 build --features ocr`, `aapt2 dump permissions`, adb.
- File model yang harus disiapkan pengguna (sumber resmi, sudah diverifikasi URL-nya):
  1. `PP-OCRv4_mobile_det_infer.tar` — https://paddle-model-ecology.bj.bcebos.com/paddlex/official_inference_model/paddle3.0.0/PP-OCRv4_mobile_det_infer.tar → konversi menjadi `det.onnx`.
  2. `en_PP-OCRv4_mobile_rec_infer.tar` — https://paddle-model-ecology.bj.bcebos.com/paddlex/official_inference_model/paddle3.0.0/en_PP-OCRv4_mobile_rec_infer.tar → `rec.onnx`.
  3. `rec_dict.txt` — https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/main/ppocr/utils/en_dict.txt (kamus Latin resmi untuk model rec English).
  4. Perintah konversi resmi PaddleOCR: `paddle2onnx --model_dir <ekstraksi> --model_filename inference.pdmodel --params_filename inference.pdiparams --save_file <det.onnx|rec.onnx> --opset_version 11 --enable_onnx_checker True`.
  5. `libonnxruntime.so` arm64. **Risiko:** ort rc.15 dengan `api-31` mensyaratkan ONNX Runtime >= 1.31, tetapi AAR Maven `com.microsoft.onnxruntime:onnxruntime-android` hanya sampai 1.22.0. Perlu diputuskan di Mac: pakai .so 1.31 arm64 dari sumber resmi, atau turunkan ke `api-22` + AAR 1.22 (bisa gagal kompilasi oar-ocr-core), atau ikuti fallback skill (ort langsung). Jangan mengarang URL.
  6. Push ke HP: `adb push <file> /data/local/tmp/` lalu `adb shell run-as id.caturo.tahap1a mkdir -p files/ocr` dan `adb shell run-as id.caturo.tahap1a cp /data/local/tmp/<file> files/ocr/<file>`.
- Langkah uji manual di HP (maksimal 5): pasang APK `--features ocr`, siapkan 4 file di `filesDir/ocr/`, buka aplikasi → "Pilih foto struk" → "Pindai", cek teks per baris + waktu, ulangi mode pesawat.
- Menunggu verifikasi macOS; kirim error kompilasi/runtime ke sesi ini untuk diperbaiki.

## Tahap 1C — STT Vosk (KODE DITULIS, BELUM DIVERIFIKASI, 2026-12-15)
- Skill dimuat: ai-offline, rust-android-inti, verifikasi-tahap. Ditanya dulu soal model Vosk Indonesia; jawaban pengguna: **belum punya** → pakai urutan ke-2 sesuai skill.
- Sumber model (sudah diverifikasi): repo `bookbot-kids/speech-recognizer-bahasa-indonesian`, lisensi **Apache-2.0** (tertera di GitHub API). Model: `speech_recognizer/android/models/src/main/assets/model-id-id/` (berisi `am/`, `conf/`, `graph/`; perlu `git lfs pull`). **Model dilatih dari suara anak**, akurasi suara dewasa bisa buruk.
- Pustaka native: AAR resmi `com.alphacephei:vosk-android:0.3.75` dari Maven Central — sudah diverifikasi berisi `jni/arm64-v8a/libvosk.so`. Audio WAV PCM 16 kHz mono 16 bit.
- Perubahan kode:
  - `crates/ai/src/lib.rs`: trait `SpeechToText`, `Transcription`, `MockSpeechToText`, `VoskSpeechToText` (feature `stt`), FFI `dlopen`/`dlsym` ke API C Vosk resmi (`vosk_api.h`), parser WAV tanpa crate, parsing JSON `text` via serde_json. 1 unit test mock.
  - `crates/ai/Cargo.toml`: `cargo add serde_json@1 --optional -p ai`; feature `stt = ["dep:serde_json"]`; `Cargo.lock` diperbarui.
  - `crates/app/Cargo.toml`: feature `stt = ["ai/stt"]`.
  - `crates/app/ui/app.slint`: bagian uji STT (izin mikrofon, mulai/stop rekam, transkripkan, transkrip, statistik).
  - `crates/app/src/lib.rs`: JNI `onAudioReady`, `onMicPermission`, `onSttStatus`; worker transkrip di thread; `RUNNING` mencegah LLM/OCR/STT bersamaan.
  - `crates/app/java/id/caturo/tahap1a/MicRecorder.java` (baru): `AudioRecord` 16 kHz mono 16 bit → WAV di `filesDir/audio/rekam.wav`, header ditulis saat stop. `MainActivity.java`: `requestMic()`, `startRecord()`, `stopRecord()`, `onRequestPermissionsResult`.
  - Manifest: `RECORD_AUDIO` + `uses-feature microphone` (required=false). **INTERNET/CAMERA tetap tidak ada.**
- Static check di Windows: `cargo fmt --all --check` EXIT=0. Belum dijalankan: clippy, test, apk2 build `--features stt`, aapt2, adb.
- Penyiapan di HP: `libvosk.so` dari AAR → `filesDir/stt/libvosk.so`; folder model `model-id-id/` (isinya `am/`, `conf/`, `graph/`) → `filesDir/stt/model/`. Pakai `adb push` ke `/data/local/tmp/` lalu `adb shell run-as id.caturo.tahap1a ... cp`.
- Kriteria Tahap 1C **belum terpenuhi di sini**: uji 20 kalimat rekaman sendiri harus dilakukan di HP dan laporkan berapa yang nominalnya benar. **Di bawah 16 dari 20 → ganti ke pilihan ke-3 skill: whisper.cpp (`whisper-rs`, model base/small, language "id").**
- Menunggu verifikasi macOS + hasil uji 20 kalimat; kirim error ke sesi ini untuk diperbaiki.

## Perbaikan kompilasi pasca-1B/1C (2026-12-15)
- Error dari `cargo apk2 build -p app --target aarch64-linux-android` (feature default `llm`): `let read` tidak mutable di `crates/app/src/lib.rs:57` dan `:98` (E0596), serta `app` dipindahkan ke closure `move` di `open_picker` (`:167`, E0505).
- Perbaikan: `let mut read` pada dua callback JNI; `app.clone().run_on_java_main_thread(...)` agar pinjaman dan pemilik terpisah. Tidak ada perubahan logika atau feature.
- Commit `56bff90` di-push ke `origin/master`; Mac di-`pull --rebase` ke commit yang sama.
- Verifikasi via SSH macOS (wrapper `zsh -lic` + `export ANDROID_NDK_ROOT=$NDK_HOME`): `cargo fmt --all --check` EXIT=0; `cargo clippy -p core -- -D warnings` EXIT=0; `cargo test -p core` EXIT=0; `cargo test -p ai` 5 passed / 0 failed EXIT=0; `cargo apk2 build -p app --target aarch64-linux-android` EXIT=0 dengan `Verification successful`; `aapt2 dump permissions` hanya `android.permission.RECORD_AUDIO` (tanpa INTERNET); `llvm-readelf -l` ketiga segmen LOAD `Align 0x4000`.
- Catatan lingkungan: `zsh -l -c` tidak memuat `.zshrc` karena non-interaktif, sehingga `ANDROID_HOME`/`NDK_HOME` kosong dan cargo-apk2 meminta `ANDROID_NDK_ROOT`. Wrapper benar: `zsh -lic '<perintah> && export ANDROID_NDK_ROOT=$NDK_HOME && ...'`. Skill `remote-macos-build` masih memakai `zsh -l -c` dan perlu diperbarui.
- Belum diuji: build dengan `--features ocr` dan `--features stt` (implementasi nyata, bukan mock), uji di HP, serta kriteria penerimaan Tahap 1B/1C.

## Uji build feature OCR/STT (2026-12-15)
- Error baru dari build feature: `crates/ai/src/lib.rs:174` `Vec<Arc<str>>` vs `Vec<String>` (E0308) dan `:285` `extern "C"` harus `unsafe extern "C"` di edisi 2024 (E0380). Perbaikan: `lines.push(text.to_string())` dan `unsafe extern "C"`. Commit `78cd000` di-push.
- Build macOS via SSH (`zsh -lic` + `export ANDROID_NDK_ROOT=$NDK_HOME`), semua `Verification successful` dan `16384 lib/arm64-v8a/libapp.so (OK)`:
  - `cargo apk2 build -p app --target aarch64-linux-android --features stt` → sukses
  - `cargo apk2 build -p app --target aarch64-linux-android --features ocr` → sukses
  - `cargo apk2 build -p app --target aarch64-linux-android --features ocr,stt` → sukses (APK akhir, 448 MB)
- Verifikasi ulang: `cargo fmt --all --check` EXIT=0; `cargo clippy -p core -- -D warnings` EXIT=0; `cargo test -p core` EXIT=0; `cargo test -p ai` 5 passed EXIT=0; `cargo test -p ai --features ocr,stt` 5 passed EXIT=0; `aapt2 dump permissions` hanya `RECORD_AUDIO` (tanpa INTERNET).
- Catatan: risiko `ort rc.15` + `api-31` (butuh ONNX Runtime >=1.31) tidak muncul saat kompilasi karena `load-dynamic`; tetap harus dibuktikan di HP dengan `libonnxruntime.so` yang sesuai.
- **Uji HP belum bisa dilakukan**: tidak ada perangkat di `adb devices` di Mac; `adb connect 172.16.15.219:5555` gagal `No route to host` (Mac di jaringan 172.16.13.x, HP di 172.16.15.x). Windows bisa menjangkau port 5555 HP (`Test-NetConnection` True), tetapi tidak ada biner `adb` di Windows/WSL maupun untuk tool REA (`REA_ADB_PATH` belum diset).
- Perlu pengguna: sambungkan HP ke jaringan yang sama dengan Mac (atau berikan alamat/IP wireless debugging yang terjangkau Mac), atau sediakan biner adb Windows, agar `adb install -r`, uji OCR/STT, dan 20 kalimat STT bisa dijalankan. Kriteria 1B/1C dengan demikian **belum terpenuhi**.

## Uji pemasangan dan peluncuran di HP (2026-12-15)
- Pengguna memberikan rincian wireless debugging: `172.16.15.219:39711` (koneksi), `172.16.15.219:42611` + kode `679216` (pairing). `adb pair`/`adb connect` manual tetap gagal `No route to host`, tetapi `ping` dan `nc -z` ke ketiga port berhasil.
- **Solusi:** `adb kill-server; adb start-server` di Mac membuat perangkat muncul lewat penemuan mDNS: `adb-11100253B3015174-uskUzP._adb-tls-connect._tcp` (Infinix X6731B). Koneksi drop bila dibiarkan antar-perintah SSH, sehingga setiap sesi uji diawali restart server adb dalam satu perintah yang sama.
- `adb install -r target/debug/apk/caturo-tahap1a.apk` (APK semua fitur, 448 MB) → `Success`, `Install command complete in 5273 ms`, `EXIT=0`. `pm path` menunjukkan paket terpasang.
- `adb shell monkey -p id.caturo.tahap1a -c android.intent.category.LAUNCHER 1` → `Events injected: 1`; `dumpsys activity activities` menunjukkan `topResumedActivity=.../ MainActivity`. `adb logcat -d -t 300` tidak mengandung `fatal`. Screenshot (`screencap -p`) menampilkan tiga bagian: "Uji LLM Offline", "Uji OCR Struk", "Uji STT Offline" — tampilan benar, tidak crash.
- Isi `files/` HP hanya `models/qwen2.5-1.5b-instruct-q4_k_m.gguf` dan `models/tiny-test-Q2_K.gguf`. Tidak ada `ocr/` maupun `stt/`; pencarian file `det.onnx`, `rec.onnx`, `rec_dict.txt`, `libonnxruntime.so`, `libvosk.so`, `model-id-id` di Mac dan Windows juga kosong.
- Kriteria fungsional 1B/1C masih belum bisa diuji: perlu file model OCR/STT disiapkan pengguna sesuai daftar di bagian Tahap 1B/1C. LLM sudah terverifikasi di sesi sebelumnya. Tidak ada perubahan kode pada sesi ini; commit terakhir `6948158`.

## Uji fungsional OCR/STT dengan model nyata (2026-12-17)
- Model OCR disiapkan di Mac: unduh `PP-OCRv4_mobile_det_infer.tar` dan `en_PP-OCRv4_mobile_rec_infer.tar` (URL terverifikasi di bagian 1B) serta `en_dict.txt` (95 baris). Keduanya berisi `inference.json`/`inference.pdiparams` (format PaddleX baru), dikonversi dengan `paddle2onnx 2.1.0` di venv Python 3.11 (`/tmp/paddle311`, karena Python 3.14 gagal membangun wheel `onnx`) memakai `--model_filename inference.json --opset_version 11 --enable_onnx_checker True` → `det.onnx` (4,6 MB), `rec.onnx` (7,4 MB).
- `libonnxruntime.so` arm64 diambil dari AAR Maven Central resmi `com.microsoft.onnxruntime:onnxruntime-android:1.22.0`. `ort` rc.15 tadinya `api-31`; setelah diturunkan ke `api-22` aplikasi masih crash `SIGSEGV` di `libonnxruntime.so` saat `SessionBuilder::commit_from_file` (lihat tombstone di logcat), lalu diturunkan lagi ke **`api-17`** → OCR berjalan. Commit `89735bc`, `1445ee2`.
- Model STT: daftar file diambil dari GitHub API `bookbot-kids/speech-recognizer-bahasa-indonesian`, path yang benar `speech_recognizer/android/app/src/main/assets/model-id-id/` (bukan `.../models/...` seperti catatan lama); 37 file (`am/`, `conf/`, `graph/`, `ivector/`, `uuid`) diunduh via `raw.githubusercontent.com`. `libvosk.so` arm64 dari AAR `com.alphacephei:vosk-android:0.3.75`.
- Semua file didorong ke HP: `files/ocr/{det.onnx,rec.onnx,rec_dict.txt,libonnxruntime.so}` dan `files/stt/{libvosk.so,model/...}`. `adb install -r` APK semua fitur sukses.
- Hook uji (hanya aktif lewat intent extra, tidak mengubah alur normal): `caturo_test_image` → `pickPhoto()` memanggil `onImageSelected` langsung, dan `caturo_test_audio` → `onCreate()` menjadwalkan `onAudioReady` setelah UI siap. Tombol "Transkripkan" dipindah ke baris sendiri karena sebelumnya terpotong di layar 1080 px. Commit `35cb305`, `3ccc74d`, `6e20217`.
- **Hasil di HP** (foto uji = screenshot UI yang berisi teks; audio uji = kalimat TTS `say -v Damayanti`, WAV PCM 16 kHz mono 16 bit):
  - OCR: `Selesai: 25 baris teks.`, `4909 ms | RAM 382 MB`, baris terbaca antara lain "Proses debug nirkabel terhubung…". Tidak ada `fatal`/crash.
  - STT: `Selesai: 81 karakter.`, `982 ms`, transkrip terbaca "…hari ini saya membeli kopi seharga dua puluh ribu rupiah." (sebagian sesuai kalimat uji). Tidak ada `fatal`/crash.
- Verifikasi akhir via SSH macOS: `cargo fmt --all --check` EXIT=0; `cargo clippy -p core -- -D warnings` EXIT=0; `cargo test -p core` EXIT=0; `cargo test -p ai --features ocr,stt` 5 passed / 0 failed EXIT=0; `cargo apk2 build -p app --target aarch64-linux-android --features ocr,stt` EXIT=0, `16384 lib/arm64-v8a/libapp.so (OK)`, `Verification successful`; `aapt2 dump permissions` hanya `RECORD_AUDIO` (tanpa INTERNET).
- **Belum terpenuhi**: kriteria 20 kalimat suara pengguna sendiri untuk STT (TTS bukan pengganti; model dilatih suara anak, akurasi suara dewasa bisa buruk — bila <16/20 harus pindah ke whisper.cpp sesuai skill), uji OCR pada struk nyata + `parse_receipt` menjadi draf, dan build rilis + keystore (Tahap 13). VMs/aktivitas pemilih file Transsion sempat mengganggu otomasi; sudah diatasi dengan `am force-stop` sebelum tiap uji.

## Perbaikan tata letak UI (2026-12-17)
- Masalah yang dilaporkan pengguna: teks hasil tidak terlihat karena saling tumpang tindih. Penyebab: `crates/app/ui/app.slint` memakai satu `VerticalLayout` berisi tiga `TextEdit` dengan `vertical-stretch: 1`; total tinggi melebihi layar sehingga Slint memaksa ruang negatif dan elemen bertumpukan.
- Perbaikan (commit `778d09c`): seluruh konten dibungkus `Flickable` (`viewport-height: 1780px`) dengan `VerticalLayout` bertinggi tetap; setiap `Text`/`TextEdit`/tombol diberi `height` eksplisit; tombol panjang dipisah per baris agar tidak terpotong lebar 1080 px. Teks dan callback tidak diubah.
- Verifikasi macOS: `cargo fmt --all --check` EXIT=0; `cargo apk2 build -p app --target aarch64-linux-android --features ocr,stt` EXIT=0, `16384 lib/arm64-v8a/libapp.so (OK)`, `Verification successful`; `aapt2 dump permissions` hanya `RECORD_AUDIO`.
- Verifikasi HP: APK di-install ulang; screenshot bagian atas, tengah, dan bawah menunjukkan tidak ada tumpang tindih. Uji ulang OCR memakai hook `caturo_test_image`: `Selesai: 25 baris teks.` dengan 25 baris terbaca rapi di dalam kotak `Teks per baris` (ada scrollbar), statistik `5143 ms | RAM 388 MB` terpisah di bawahnya. Tombol "Pindai", "Transkripkan", dan tombol LLM tetap dapat diketuk.
- Status: perbaikan UI selesai dan terverifikasi; kriteria yang masih tertunda seperti tercantum di bagian sebelumnya tetap berlaku.

## Penggantian STT Vosk → sherpa-onnx (2026-12-18)
- Keputusan pengguna: Vosk terlalu buruk. Pakai sherpa-onnx 2.0.4 + model `spacewave/sherpa-onnx-streaming-zipformer2-id` int8 (suara dewasa), dengan hotwords untuk kata kunci keuangan. Onnx Runtime disatukan ke 1.28.2 untuk OCR + STT.
- Gate ORT: `libonnxruntime.so` 1.28.2 diambil dari arsip `sherpa-onnx-v2.0.4-android.tar.bz2`, di-push ke `files/ocr/` (backup lama `.122`). Uji OCR di HP: `Selesai: 25 baris teks.`, `4321 ms | RAM 391 MB`, tanpa fatal → `ort api-17` kompatibel dengan ORT 1.28.2. (api-31/api-22 tetap tidak dipakai.)
- Dependensi: `cargo add sherpa-onnx@2.0.4 --optional --no-default-features --features shared -p ai`; `serde_json` dihapus; feature `stt = ["dep:sherpa-onnx"]`. `crates/app/runtime_libs/arm64-v8a/` berisi `libsherpa-onnx-c-api.so` (6,2 MB) dan `libonnxruntime.so` (21 MB); `runtime_libs = "runtime_libs"` ditambah ke `[package.metadata.android]`. Commit `304303e`.
- Kode: `VoskSpeechToText` dan modul `vosk_ffi` dihapus; `SherpaSpeechToText` baru memakai `OnlineRecognizer`/`OnlineStream`, WAV i16 → f32 (32768.0), potongan 1600 sample, `modified_beam_search`. File model dicari otomatis di folder (encoder/decoder/joiner `.onnx`, `tokens.txt`), hotwords dari `files/stt/hotwords.txt`. Commit `6acb590`, `2eea262`, `d5b13e2`.
- Model di HP: `files/stt/model/` berisi `encoder-...int8.onnx` (67 MB), `decoder-...int8.onnx` (528 KB), `joiner-...int8.onnx` (253 KB), `tokens.txt`, plus `bpe_vocab.txt` turunan (skor =-id, karena repo model tidak menyediakan `bpe.model`); `files/stt/hotwords.txt` berisi 25 kata kunci (RUPIAH, RIBU, JUTA, BELI, PENGELUARAN, PEMASUKAN, angka, dll). `libvosk.so` dan model lama sengaja dibiarkan untuk rollback sampai kriteria 20 kalimat terpenuhi.
- Fakta penting: Android memaksa shared linking → `libapp.so` butuh `libsherpa-onnx-c-api.so` **dan** `libonnxruntime.so`; klaim "tanpa library native tambahan" tidak benar. build.rs 2.0.4 sudah memancarkan `-Wl,-rpath,$ORIGIN`, jadi workaround issue #4494 tidak diperlukan. Hotwords hanya aktif dengan `modified_beam_search` + `bpe_vocab`.
- **Hasil uji HP** (TTS `say -v Damayanti`, WAV 16 kHz mono 16 bit): transkrip `SATU DUA TIGA EMPAT LIMA HARI INI SAYA MEMBELI KOPI SEHARGA DUA PULUH`, `Selesai: 69 karakter.`, `994 ms`, tanpa fatal. Jauh lebih akurat dari Vosk, tetapi kata akhir "RIBU RUPIAH" belum terbaca (kemungkinan endpoint/audio). Hotwords dengan `bpe_vocab` turunan tidak mengubah hasil pada uji ini — efektivitasnya belum terbukti.
- Verifikasi akhir via SSH macOS: `cargo fmt --all --check` EXIT=0; `cargo clippy -p core -- -D warnings` EXIT=0; `cargo test -p core` EXIT=0; `cargo test -p ai --features stt` 5 passed; `cargo test -p ai --features ocr,stt` 5 passed; `cargo apk2 build -p app --target aarch64-linux-android --features ocr,stt` EXIT=0 + `Verification successful`; `aapt2 dump permissions` hanya `RECORD_AUDIO`; `llvm-readelf -l` segmen LOAD `Align 0x4000`. APK 476 MB.
- **Belum terpenuhi**: 20 kalimat suara pengguna sendiri (target ≥16/20 benar) — TTS bukan pengganti; bila <16/20 evaluasi model `bookbot` atau whisper `small-q5_1`. Setelah kriteria lolos, hapus `libvosk.so` dan model lama dari HP. Uji OCR struk nyata + `parse_receipt`, dan build rilis + keystore (Tahap 13) juga masih tertunda.

## Pivot STT ke whisper.cpp — Tahap 1 & 2 (2026-12-18)
- Hasil uji 20 kalimat pada sherpa-onnx: **6/20 benar**. "ribu" sering jadi "NOL", "ratus" tidak bisa dibentuk. `tokens.txt` model hanya 500 token tanpa `RIBU`/`RATUS`/`JUTA`/`RUPIAH`; hotwords gagal karena `bpe_vocab` dibuat tebakan, bukan dari `bpe.model` resmi. Keputusan pengguna: pivot ke opsi 3 skill, `whisper-rs` + `ggml-small-q5_1.bin`, digit dianggap benar, target ≥16/20.
- Tahap 1: `cargo add whisper-rs@0.16.0 --optional -p ai --no-default-features`, `sherpa-onnx` dihapus, `stt = ["dep:whisper-rs"]`. `crates/app/runtime_libs/` (berisi `libsherpa-onnx-c-api.so` dan `libonnxruntime.so`) dan entri `runtime_libs` di `crates/app/Cargo.toml` dihapus; OCR tetap memuat `libonnxruntime.so` dari `files/ocr/` via `ORT_DYLIB_PATH`. `Cargo.lock`: whisper-rs 0.16.0, whisper-rs-sys 0.15.0, fs_extra 1.3.0, tanpa sherpa. Commit `e1342e3`.
- Verifikasi lokal Tahap 1: `cargo fmt --all --check` EXIT=0; `cargo tree -p ai --features stt` → `ai → whisper-rs v0.16.0 → whisper-rs-sys v0.15.0`; `grep -c sherpa Cargo.lock` = 0.
- Tahap 2: `SherpaSpeechToText` diganti `WhisperSpeechToText` di `crates/ai/src/lib.rs`: cari `ggml-*.bin` di folder model, WAV i16 → `Vec<f32>` via `convert_integer_to_float_audio(&[i16], &mut [f32])`, `WhisperContext::new_with_params` + `create_state`, `FullParams` beam 5 / bahasa `id` / 4 thread / `print_progress=false` / initial prompt keuangan, `state.full`, gabung `state.as_iter()` dengan `to_str_lossy`. `wav_pcm`, `MockSpeechToText`, dan argumen `lib_path` yang diabaikan tetap dipertahankan. Pesan status di `crates/app/src/lib.rs` diperbarui ke model whisper. Commit `c9b44c7`, `6ab9513`.
- Verifikasi macOS via SSH (`zsh -lic` + `export ANDROID_NDK_ROOT=$NDK_HOME`): `cargo fmt --all --check` `FMT_EXIT=0`; `cargo test -p ai --features stt` 5 passed / 0 failed `TEST_STT_EXIT=0`; `cargo test -p ai --features ocr,stt` 5 passed / 0 failed `TEST_OCR_STT_EXIT=0`. Fallback build `WHISPER_DONT_GENERATE_BINDINGS=1` belum diperlukan (bindgen lolos).
- Belum dilakukan: Tahap 3 (unduh model 190.085.487 B dan push ke `files/stt/model/` di HP) dan Tahap 4 (`apk2 build`, `aapt2`, `llvm-readelf`, uji TTS lalu 20 kalimat ≥16/20). Model dan library sherpa lama sengaja dipertahankan di HP sampai kriteria lolos.

## Pivot STT ke whisper.cpp — Tahap 3 (2026-12-18)
- Model diunduh di macOS: `curl -L --fail --retry 3 -o ~/ggml-small-q5_1.bin https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin`. Verifikasi: `SIZE=190085487` (sesuai HF API) dan `shasum -a 256` = `ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb` (sama dengan LFS oid HF).
- Push ke HP dalam satu sesi SSH (`adb kill-server; adb start-server` agar mDNS menemukan `adb-11100253B3015174-uskUzP._adb-tls-connect._tcp`): `adb push` 190.085.487 B ke `/data/local/tmp/`, lalu `run-as id.caturo.tahap1a mkdir -p files/stt/model` dan `cp` ke `files/stt/model/ggml-small-q5_1.bin`. `PUSH_EXIT=0`, `MKDIR_EXIT=0`, `CP_EXIT=0`.
- Verifikasi di HP: `run-as ... sha256sum files/stt/model/ggml-small-q5_1.bin` = `ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb` (`HASH_EXIT=0`); `df -h /data` masih punya 1,5 GB kosong.
- File model sherpa lama (`encoder/decoder/joiner int8.onnx`, `tokens.txt`, `bpe_vocab.txt`) sengaja dibiarkan di `files/stt/model/` untuk rollback; kode whisper hanya mencari `ggml-*.bin`, sehingga tidak bentrok.
- Belum: Tahap 4 — build APK `ocr,stt`, `aapt2 dump permissions`, `llvm-readelf -l`, install di HP, uji TTS dulu lalu 20 kalimat yang sama (digit diperbolehkan, target ≥16/20). Hapus model lama hanya setelah lolos.

## Pivot STT ke whisper.cpp — Tahap 4 (verifikasi, 2026-12-18)
- Build Android gagal dua kali sebelum lolos: bindgen tidak menemukan `stdio.h` (jatuh ke `bindings.rs` bawaan), lalu linker gagal `could not find native static library ggml-blas`. Penyebab kedua: `whisper-rs-sys 0.15.0` memakai `cfg!(target_os = "macos")` pada **host** build script, sehingga tetap meminta `ggml-blas` walaupun targetnya Android. Perbaikan hanya di lingkungan Mac (repo tidak diubah): `BINDGEN_EXTRA_CLANG_ARGS="--sysroot=$NDK_HOME/toolchains/llvm/prebuilt/darwin-x86_64/sysroot --target=aarch64-linux-android28"`, stub `libggml-blas.a` dari objek kosong (NDK `clang` + `llvm-ar`) diletakkan di `target/cargo-apk-temp-extra-link-libraries/`, serta `PATH` Homebrew + JDK 17. `WHISPER_DONT_GENERATE_BINDINGS=1` tidak dipakai.
- Verifikasi macOS: `cargo fmt --all --check` `FMT_EXIT=0`; `cargo clippy -p core -- -D warnings` `CLIPPY_EXIT=0`; `cargo test -p core` `TEST_CORE_EXIT=0`; `cargo test -p ai --features stt` 5 passed `TEST_STT_EXIT=0`; `cargo apk2 build -p app --target aarch64-linux-android --features ocr,stt` `BUILD_EXIT=0` + `Verification successful` + `16384 lib/arm64-v8a/libapp.so (OK)`; `aapt2 dump permissions` hanya `android.permission.RECORD_AUDIO`; `llvm-readelf -l` ketiga segmen LOAD `Align 0x4000`; isi APK hanya `lib/arm64-v8a/libapp.so` (tanpa `.so` sherpa/ORT).
- Insiden saat install: upaya backup ke `/data/local/tmp/caturo_backup` gagal (`Permission denied`, direktori dimiliki shell), tetapi skrip tetap menghapus `qwen2.5-1.5b-instruct-q4_k_m.gguf`, `libvosk.so`, dan `libonnxruntime.so.122`. Ketiga file sudah dipulihkan dari sumber resmi dan ukurannya persis sama: Qwen 1.117.320.736 B SHA-256 `6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e` (HF), `libvosk.so` 10.042.800 B (AAR Maven `vosk-android:0.3.75`), `libonnxruntime.so.122` 18.214.224 B (AAR Maven `onnxruntime-android:1.22.0`). Pelajaran: wajib memverifikasi backup sebelum menghapus.
- HP: APK terpasang (`INSTALL_EXIT=0`) setelah ruang dibebaskan. Uji TTS memakai `say -v Damayanti` → WAV PCM 16 kHz mono 16 bit: transkrip **"Hari ini saya membeli kopi seharga 12 ribu rupiah."**, status `Selesai: 50 karakter.`, `26312 ms`, tanpa `fatal`/crash. Kata "ribu" terbaca benar (digit `12` diperbolehkan sesuai keputusan pengguna).
- **Belum terpenuhi**: 20 kalimat suara pengguna sendiri dengan teks yang sama seperti daftar di sesi sebelumnya; skor benar jika kata kunci/nominal sesuai (digit diperbolehkan), target **≥16/20**. File sherpa lama sengaja belum dihapus. Bila lolos: hapus model+`libvosk.so`+sherpa lama, commit, push; bila <16/20: berhenti dan ajukan opsi `bookbot` fonem atau `large-v3-turbo-q5_0` (574 MB).

## Finalisasi pivot whisper.cpp (2026-12-18)
- Hasil uji 20 kalimat suara pengguna: **19/20 benar**, hanya nomor 14 ("Beli apel lima puluh ribu.") salah pada kata "apel". Dengan aturan penilaian kata kunci + nominal (digit diperbolehkan), target **≥16/20 terpenuhi** → kriteria diterima, tidak perlu opsi `bookbot` maupun `large-v3-turbo-q5_0`.
- Catatan pengguna: noise ikut terdeteksi tetapi bisa difokuskan ke kata kunci; format output kadang "12 ribu", "12.000", atau "Rp.12.000" namun dinyatakan boleh; waktu pemrosesan rata-rata ±25 detik per kalimat. Tidak ada perubahan kode untuk catatan ini.
- Pembersihan HP: pre-check berupa `sha256sum` model whisper `ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb` dan daftar lengkap `files/stt/` serta `files/ocr/` dilakukan **sebelum** penghapusan. File dihapus satu per satu dengan path eksplisit via `run-as` (`set -e`): `encoder/decoder/joiner-...int8.onnx`, `tokens.txt`, `bpe_vocab.txt`, `libvosk.so`, `hotwords.txt`, `test.wav`, `libonnxruntime.so.122`.
- Pasca-pembersihan: `files/stt/` hanya berisi `model/ggml-small-q5_1.bin` (hash tidak berubah); `files/ocr/` hanya `det.onnx`, `rec.onnx`, `rec_dict.txt`, `libonnxruntime.so` 1.28.2; model Qwen dan `files/audio/` dipertahankan. Penggunaan `files/` turun dari 1,3 GB menjadi 1,2 GB.
- Smoke test ulang setelah penghapusan: TTS yang sama menghasilkan **"Hari ini saya membeli kopi seharga 12 ribu rupiah."**, `Selesai: 50 karakter.`, `26542 ms`, tanpa `fatal`/crash — aplikasi tidak lagi bergantung pada library atau model sherpa/vosk.
- Status: pivot STT ke whisper.cpp selesai dan diterima. Kode aplikasi tidak berubah pada sesi finalisasi ini, hanya pembersihan file HP dan `PROGRESS.md`.

## Tahap 2 — Sistem desain dan kerangka (selesai, 2026-12-18)
- Skill dimuat: ui-desain-slint, verifikasi-tahap, remote-macos-build. Kode awal tahap sudah ada di commit `6de5aa4`, `4d5f85a`, `371d3d6`; sesi ini merapikan tampilan agar cocok dengan screenshot dan menyelesaikan verifikasi.
- Isi: `theme.slint` (global `Theme`), `components.slint` (`Icon`, `Card`, `Chip`, `HeaderIconButton`, `NavItem`, `EmptyState`), 9 ikon SVG, font `DMSans-variable.ttf` + `OFL.txt`, header dua baris (identitas + 4 tombol ikon sejajar kanan), judul layar, bottom nav 5 item dengan tombol mikrofon, 4 tab kosong, tanggal perangkat dari `MainActivity.dateText()`, tombol Back di `FocusScope` yang memanggil `finish()` via JNI.
- Perbaikan sesi ini: latar `Window` diubah ke `Theme.bg` (sebelumnya gelap), header jadi dua baris sesuai flex-wrap CSS, ukuran eyebrow 13px/600 dan tanggal 13px, badge 8px `orange-ink` di kanan-atas, label nav 13px dan lebar item fleksibel agar muat di layar 360dp, `EmptyState` ikon ditengahkan, judul tab panjang dibungkus kata dengan tinggi dinamis (chip tidak terpotong).
- Verifikasi macOS: `cargo fmt --all --check` `FMT_EXIT=0`; `cargo clippy -p core -- -D warnings` `CLIPPY_EXIT=0`; `cargo test -p core` `TEST_CORE_EXIT=0` (0 test); `cargo test -p ai` `TEST_AI_EXIT=0` (5 passed); `cargo test -p ai --features ocr,stt` `TEST_OCR_STT_EXIT=0` (5 passed); `cargo apk2 build -p app --target aarch64-linux-android` `BUILD_EXIT=0`; build semua fitur `--features ocr,stt` `BUILD_ALL_EXIT=0`; keduanya `16384 lib/arm64-v8a/libapp.so (OK)` dan `Verification successful`; `aapt2 dump permissions` hanya `android.permission.RECORD_AUDIO` (tanpa INTERNET).
- Verifikasi HP (Infinix X6731B, `adb connect 172.16.15.219:5555`): APK terpasang, aplikasi diluncurkan, screenshot dibandingkan dengan `design-ref/screenshots/01-beranda.png` — susunan header (tiga baris teks, empat tombol ikon di bawah kanan), judul/chip, dan navigasi bawah (item aktif, FAB mikrofon dengan lingkaran lembut) sesuai; `logcat` tanpa `fatal`/`panic`. Back dari tab Laporan kembali ke Beranda; Back berikutnya menutup aplikasi (fokus launcher).
- Yang belum diuji: build rilis + keystore (Tahap 13), tombol header dan mikrofon memang sengaja berlabel "Segera hadir", konten tiap tab masih kosong sesuai lingkup tahap. Status bar HP menimpa sebagian tulisan "RUANG USAHA" karena screenshot desain tanpa status bar; bukan perbedaan komponen header.
- Langkah uji manual di HP (maksimal 5): buka aplikasi dan bandingkan header/navigasi dengan screenshot 01; ketuk Beranda/Asisten/Laporan/Realita; tekan Back dari tab bukan Beranda; tekan Back dari Beranda; ketuk tombol header/mikrofon dan pastikan muncul pemberitahuan "Segera hadir".

### Perbaikan responsif Tahap 2 (2026-12-19)
- Permintaan pengguna: tampilan belum bersih dan ingin ui responsif sesuai ukuran layar. Kotak berwarna merah/biru di screenshot berasal dari opsi pengembang "Tampilkan batas tata letak" (`debug.layout=true`), bukan bug aplikasi; opsi tersebut sengaja dikembalikan ke `true` setelah verifikasi.
- `app.slint`: faktor `scale = clamp(width / 390px, 0.85, 1.15)` dipakai untuk semua ukuran teks, padding, jarak, tinggi, ikon, dan radius; `safe-area-insets.top`/`bottom` menjaga konten dari status bar dan area navigasi sistem; root `VerticalLayout` diberi `x/y=0` untuk memutus binding loop Slint; lebar tiap item nav dihitung `(width - 16px*scale)/5` agar 5 item + FAB mikrofon merata di layar 360dp maupun 390dp.
- `components.slint`: `Chip`, `HeaderIconButton`, `NavItem`, `EmptyState`, dan `Card` menerima properti `scale` dan mengalikannya ke tinggi, font, ikon, badge, dan radius.
- Verifikasi layar: pada 1080x2400 @480dpi (360dp) tidak ada tumpang tindih status bar dan label nav merata; pada emulasi `wm size 780x1688` + `wm density 320` (= 390dp, sama dengan screenshot referensi) header, tombol ikon, judul/chip, dan bottom nav sesuai dengan `01-beranda.png`. Pengaturan layar HP dikembalikan ke 1080x2400 @480dpi.
- Verifikasi ulang: `FMT_EXIT=0`; `CLIPPY_EXIT=0`; `TEST_CORE_EXIT=0`; `TEST_OCR_STT_EXIT=0` (5 passed); `BUILD_ALL_EXIT=0` (`16384 lib/arm64-v8a/libapp.so (OK)`, `Verification successful`); `aapt2 dump permissions` hanya `RECORD_AUDIO`; Back dari Laporan → Beranda dan Back kedua → launcher; logcat tanpa `fatal`/`panic`. Tidak ada peringatan binding loop Slint lagi.

### Detail ikon dan chip Tahap 2 (2026-12-19)
- Permintaan pengguna: ikon nav tidak sejajar dengan labelnya, dan chip "Kerangka laporan" di tab Laporan Keuangan terpotong.
- `components.slint`: `Icon` di `NavItem` dibungkus `HorizontalLayout` dengan penyangga `horizontal-stretch: 1` agar ikon sejajar dengan teks yang ditengahkan; `Icon` di `HeaderIconButton` diberi `x/y` tengah eksplisit.
- `app.slint`: kolom judul diberi `max-width: root.width - 198px * root.scale` sehingga judul panjang ("Laporan Keuangan", "Reality Check") membungkus kata dan chip di kanan selalu mendapat ruang.
- Skill `.opencode/skills/ui-desain-slint/SKILL.md` ditambah aturan: ikon wajib sejajar dengan label, dan tidak boleh ada teks/chip terpotong di keempat tab pada lebar 360dp maupun 390dp.
- Verifikasi HP: pada 360dp dan emulasi 390dp (780x1688 @320dpi), keempat ikon nav sejajar dengan labelnya dan "Kerangka laporan" tampil utuh; ukuran/density layar serta `debug.layout` dikembalikan ke nilai sebelumnya.
- Verifikasi ulang: `FMT_EXIT=0`; `CLIPPY_EXIT=0`; `TEST_CORE_EXIT=0`; `TEST_OCR_STT_EXIT=0` (5 passed); `BUILD_ALL_EXIT=0` (`16384 lib/arm64-v8a/libapp.so (OK)`, `Verification successful`); `aapt2 dump permissions` hanya `RECORD_AUDIO`.

### Simetri teks chip Tahap 2 (2026-12-19)
- Permintaan pengguna: tulisan "Mulai dari sini" di chip Beranda belum rata tengah dan mengganggu simetri.
- `components.slint`: teks di `Chip` diberi `horizontal-alignment: center` (sebelumnya hanya `vertical-alignment: center`), sehingga jarak kiri-kanan terhadap tepi chip sama.
- `app.slint`: kolom judul memakai lebar tetap `root.width - 198px * root.scale`, ditambah penyangga `horizontal-stretch: 1` sebelum `Chip`; chip kembali selebar teks aslinya dan tetap menempel di kanan, tidak meregang.
- Skill `ui-desain-slint` ditambah aturan: teks dalam chip/tombol wajib rata tengah kedua sumbu agar simetris.
- Verifikasi HP: pada 360dp dan 390dp, "Mulai dari sini" dan "Kerangka laporan" terlihat rata tengah dan utuh; pengaturan layar serta `debug.layout` dikembalikan.
- Verifikasi ulang: `FMT_EXIT=0`; `CLIPPY_EXIT=0`; `TEST_CORE_EXIT=0`; `TEST_OCR_STT_EXIT=0` (5 passed); `BUILD_ALL_EXIT=0` (`16384 lib/arm64-v8a/libapp.so (OK)`, `Verification successful`); `aapt2 dump permissions` hanya `RECORD_AUDIO`.

## Tahap 3 — Database dan logika (2026-12-19)
- Skill dimuat: data-keuangan, verifikasi-tahap. Lingkup: **hanya `crates/core`**; `crates/ai` dan `crates/app` tidak diubah (keduanya tidak bergantung pada `core`, jadi APK tidak perlu dibangun ulang).
- Dependensi via `cargo add`: `rusqlite 0.44.0` dengan feature `bundled` dan `chrono 0.4.46`; `Cargo.lock` diperbarui. Tidak ada dependensi baru di luar itu.
- Modul baru: `error.rs`, `models.rs`, `money.rs`, `migrations.rs`, `repository.rs`, `balance.rs`, `budget.rs`, `recurring.rs`, `csv.rs`, `utterance.rs`.
- Migrasi bernomor memakai `PRAGMA user_version` (versi 2): skema tabel `wallets`, `categories`, `transactions`, `budgets` + `budget_categories`, `savings_goals` + `savings_entries`, `recurring`, `settings`; `foreign_keys = ON`; seed 6 kategori pengeluaran, 5 kategori pemasukan, dan dompet `Dompet Utama` saldo 0. `ON DELETE SET NULL` menjaga transaksi tetap ada saat kategori/dompet dihapus.
- Aturan uang: `i64` Rupiah, `amount > 0` kecuali `adjustment`, arah dari `kind`, transfer tidak masuk arus kas, saldo dihitung dari transaksi (tidak ada kolom saldo tersimpan), tampilan `Rp 1.250.000`.
- Anggaran: rentang `daily`/`weekly`/`monthly`/`custom` dengan `end_on` eksplisit; `spent` hanya menjumlahkan expense pada kategori terpilih dan tanggal dalam rentang; status `remaining`/`exceeded`.
- Transaksi rutin: tanggal 31 jatuh ke akhir bulan pendek namun **kembali ke tanggal 31** pada bulan berikutnya (anchor ke tanggal asli, bukan tanggal hasil clamp); `end_on` dihormati; mode `auto` membuat transaksi sekali saja (guard `recurring_id` + `occurred_on`), mode `remind` tidak membuat transaksi.
- `parse_utterance`: deterministik, mengenali kata angka Indonesia, `15rb`, `1,5 juta`, `Rp15.000`, dan tidak menebak saat tidak ada angka; menghasilkan draf `{amount, kind, category, note}` untuk dikonfirmasi (`into_new_transaction` dengan `Source::Voice`).
- CSV: maksimal 5000 baris, ringkasan + baris bermasalah dikembalikan sebelum simpan, kategori tak dikenal jatuh ke `Lain-lain`, seluruh baris valid disimpan dalam satu transaksi database.
- Verifikasi lokal: `FMT_EXIT=0`; `CLIPPY_EXIT=0` (`cargo clippy -p core -- -D warnings`); `TEST_EXIT=0` — **36 passed / 0 failed**, doc-test 0. `cargo test` lolos → kriteria Tahap 3 terpenuhi.
- Belum diuji: integrasi UI Tahap 4+, build APK, aapt2, dan uji HP — sesuai permintaan, tahap ini hanya `crates/core`. Belum di-commit; menunggu perintah berikutnya.

## Tahap 4 — Beranda dan Catat Transaksi Manual dengan data asli (2026-12-19)
- Skill dimuat: ui-desain-slint, data-keuangan, verifikasi-tahap, remote-macos-build (we're directly on Mac).
- Lingkup: `crates/core` + `crates/app`. Dependensi baru di app via `cargo add`: `core` (path, di-alias `caturo_core` agar tidak tabrah dengan crate `core` bawaan) dan `chrono 0.4.46`; `Cargo.lock` diperbarui.
- `crates/core`: `balance.rs` ternyata belum dideklarasikan di `lib.rs` — sekarang `pub mod balance` + re-export `Cashflow/cashflow/total_balance/wallet_balance`. `Cashflow` diberi derive `Default`. `Repository::update_transaction(id, &NewTransaction)` ditambahkan dengan validasi yang sama seperti insert (helper `validate_transaction`), mengembalikan `InvalidTransaction("id")` bila tidak ada baris. 1 uji baru: **41 passed / 0 failed**.
- JNI: `MainActivity.filesDir()` baru; Rust membuka SQLite di `<filesDir>/caturo.sqlite3` lewat `Repository::open`, sehingga data bertahan setelah force-stop.
- UI (`app.slint`, `components.slint`, 16 ikon SVG baru): Beranda memakai saldo/arus kas/dompet/transaksi asli dari SQLite (kartu saldo + eye toggle, Dompet Saya, 4 aksi cepat, Transaksi Terbaru, sheet "Semua Transaksi" dengan tombol edit/hapus per baris). Layar penuh "Catat Transaksi" memakai segmented Pengeluaran/Pemasukan, input nominal, pemilih dompet (sheet), pemilih kategori (sheet, kategori sesuai `kind` dari DB), catatan, pemilih tanggal (DD/MM/YYYY + "Hari ini"), "Simpan Transaksi", dan tombol "Hapus Transaksi" saat mengedit. Tab Bicara/Scan Nota dan fitur Transfer/Rutin/Kelola diberi pemberitahuan "Segera hadir" (tidak ada tombol palsu aktif).
- Controller Rust (`crates/app/src/lib.rs`) memetakan `Transaction` → `TxRow`, mengisi `VecModel`, serta callback refresh/save/edit/delete/picker. Semua uang tetap `i64` Rupiah; tampilan `Rp 25.000` melalui `money::format_rupiah`.
- Perbaikan selama uji: (1) notifikasi tidak hilang karena Rust menulis `notice-text` langsung, melewati timer Slint — diubah menjadi callback `show-notice(string)` yang memulai ulang timer; (2) detail dompet menampilkan saldo asli (`Rp -25.000`) bukan "Utama"; (3) `alignment: start` + `vertical-stretch: 0` pada aksi cepat agar tidak ada jarak kosong besar.

### Verifikasi build (output ringkas)
- `cargo fmt --all --check` `FMT_EXIT=0` (setelah `cargo fmt --all`); `cargo clippy -p core -- -D warnings` `CLIPPY_EXIT=0`; `cargo test -p core` 41 passed / 0 failed `TEST_CORE_EXIT=0`; `cargo test -p ai` `TEST_AI_EXIT=0`.
- `export ANDROID_NDK_ROOT=$NDK_HOME && cargo apk2 build -p app --target aarch64-linux-android --no-default-features` → `16384 lib/arm64-v8a/libapp.so (OK)`, `Verification successful`.
- Build default (`--features llm`) `BUILD_EXIT=0`, `16384 lib/arm64-v8a/libapp.so (OK)`, `Verification successful`.
- `aapt2 dump permissions`: hanya `android.permission.RECORD_AUDIO` (tanpa INTERNET).

### Uji di HP (Infinix X6731B, sebelum perangkat offline)
- APK terpasang, aplikasi diluncurkan, `logcat` tanpa `fatal`/`panic`.
- Form manual: nominal `25000`, kategori `Makan & Minum` (sheet menampilkan 6 kategori pengeluaran asli), dompet `Dompet Utama`, tanggal `19/12/2026`, catatan `Kopi pagi` → tombol "Simpan Transaksi" → toast `Kopi pagi tersimpan`.
- Saldo Beranda berubah `Rp 0` → **`Rp -25.000`**, arus kas `Pemasukan +Rp 0` / `Pengeluaran -Rp 25.000`, dompet `Rp -25.000`.
- Sheet "Semua Transaksi" menampilkan baris `Kopi pagi · Makan & Minum · Hari ini`, `-Rp 25.000`, tombol pensil & tempat sampah hadir.
- **Persistensi teruji**: aplikasi di-`force-stop`, APK di-install ulang (`-r`), aplikasi dibuka lagi → saldo dan baris transaksi tetap `Rp -25.000` / `Kopi pagi`. Kriteria selesai Tahap 4 terpenuhi.

### Belum teruji / tindak lanjut
- Sesudah perbaikan notifikasi + tata letak terakhir, perangkat sudah tidak lagi terlihat di `adb devices` (wireless debugging mati; `ping 172.16.15.219` timeout), jadi APK hasil build terakhir **belum** sempat di-install ulang. Edit/hapus lewat tombol pensil/tempat sampah serta perbaikan tersebut perlu diuji ulang di HP saat perangkat tersedia.
- Build rilis + keystore masih Tahap 13.
- Langkah uji manual di HP (maksimal 5): pasang APK terakhir; buka "Lihat Semua" → ketuk pensil → ubah nominal jadi `30000` → Simpan, cek saldo `Rp -30.000`; buka "Lihat Semua" → ketuk tempat sampah → cek saldo `Rp 0` dan daftar kosong; ketuk tombol header dan pastikan toast hilang dalam ±2 detik; `am force-stop id.caturo.tahap1a` lalu buka lagi dan cek saldo tetap; pastikan sheet kategori berubah saat segmented "Pemasukan" dipilih.
- Perubahan belum di-commit pada saat catatan ini dibuat.

### Perapian tata letak dan ikon Tahap 4 (2026-12-19)
- Masalah yang dilaporkan pengguna: ikon di hampir semua layar terkesan keluar dari batas/wadahnya, tidak simetris, dan banyak ruang kosong yang tidak jelas.
- Metode: karena HP offline (`adb devices` kosong, `ping 172.16.15.219` timeout), dibuat harness pratinjau headless sementara di `/var/folders/.../opencode/caturo-preview` yang menyalin `crates/app/ui` dan merender `MainWindow` dengan `MinimalSoftwareWindow` ke PNG. Ini hanya alat uji di luar repo, bukan bagian aplikasi.
- Perbaikan kode:
  1. `components.slint`: `Icon` diberi `horizontal-stretch: 0` dan `vertical-stretch: 0` sehingga layout tidak meregangkan SVG melebihi ukuran `size`.
  2. `app.slint`: `alignment: start` pada `VerticalLayout` form dan Beranda; `vertical-stretch: 0` pada baris aksi cepat — menghilangkan jurang kosong antara label "Aksi cepat" dengan ubin, dan antara "Catatan (opsional)" dengan kolomnya.
  3. Tinggi sheet sekarang mengikuti jumlah baris, bukan tinggi tetap: `all-sheet-height`, `category-sheet-height`, `wallet-sheet-height` (dibatasi `0.86 * height`). Sheet "Semua Transaksi" yang hanya berisi 1 baris tidak lagi menyisakan ±400 px ruang kosong.
  4. `ModeButton` dinaikkan 60→68 px dan bilah mode bawah 80→88 px; label "Scan Nota (2/2)" diperkecil ke 12 px agar tidak terpotong dan tidak bertabrakan dengan FAB.
  5. Tab kosong (Asisten/Laporan/Realita): `EmptyState` kini rata atas dengan `padding-top`, judul "Segera hadir", sehingga tidak mengambang di tengah ruang kosong.
  6. Halo FAB mikrofon diperkecil 92→80 px dan `padding-bottom` Beranda diperbesar 20→100 px (`content-height` 950→1030 px) agar konten tidak lewat di bawah FAB.
- Verifikasi pratinjau headless 390×844: Beranda, form Manual, sheet Semua Transaksi, sheet Kategori, sheet Dompet, dan tab Laporan — ikon sejajar dan berada di dalam wadahnya, tanpa jurang kosong; sheet pas dengan isi.
- Verifikasi build ulang: `FMT_EXIT=0`; `CLIPPY_EXIT=0`; `cargo test -p core` ok `TEST_CORE_EXIT=0`; `cargo check -p app --no-default-features` `CHECK_APP_EXIT=0`; `cargo apk2 build -p app --target aarch64-linux-android` `BUILD_EXIT=0` + `Verification successful` + `16384 lib/arm64-v8a/libapp.so (OK)`; `aapt2 dump permissions` hanya `RECORD_AUDIO`.
- Belum teruji di HP: perangkat masih offline, jadi APK hasil perapian ini belum dipasang. Perlu `adb` tersambung lalu pasang ulang; pastikan opsi pengembang "Tampilkan batas tata letak" (`debug.layout`) dimatikan agar kotak merah/biru tidak mengganggu penilaian visual (kotak tersebut bukan bagian dari aplikasi).

### Verifikasi HP akhir untuk perapian Tahap 4 (2026-12-19)
- HP kembali tersedia lewat mDNS (`adb-11100253B3015174-uskUzP._adb-tls-connect._tcp`) setelah mencoba `adb connect 172.16.15.219:5555`.
- APK commit `8ee3b4c` di-install (`adb install -r`), aplikasi diluncurkan, `logcat -t 200` tanpa `fatal`/`panic`.
- Opsi pengembang "Tampilkan batas tata letak" dimatikan (`settings put global debug.layout 0` + `setprop debug.layout false`, lalu reboot HP). Kotak merah/biru yang sebelumnya mengganggu tampilan memang overlay sistem, bukan bug aplikasi; sekarang hilang.
- Tampilan bersih terkonfirmasi: Beranda (atas dan bawah), form Catat Transaksi, sheet Semua Transaksi dengan 2 baris, sheet Kategori/Dompet lewat pratinjau headless, dan tab Laporan. Ikon sejajar di dalam wadahnya, tidak ada jurang kosong, sheet pas dengan isi, label "Scan Nota (2/2)" utuh, toast hilang dalam ±2 detik.
- Edit teruji: sheet → pensil pada `Kopi pagi` → form terisi (`25000`, `Makan & Minum`, catatan `Kopi pagi`, `19/12/2026`) → nominal diubah `30000` → "Simpan Transaksi" → toast `Kopi pagi diperbarui`, baris berubah `-Rp 30.000`.
- Hapus teruji: sheet → tempat sampah pada `Kopi pagi` → toast `Transaksi dihapus`, baris hilang, saldo `Rp 25.000` → `Rp 50.000`.
- Persistensi akhir: `am force-stop` + peluncuran ulang → saldo tetap `Rp 50.000`, pemasukan `+Rp 50.000`, pengeluaran `-Rp 0`, dompet `Rp 50.000`, satu transaksi `Penjualan`. Semua kriteria Tahap 4 terpenuhi dan teruji di perangkat.

### Perbaikan ikon terpotong / keluar wadah (2026-12-19, lanjutan)
- Masalah spesifik pengguna: ikon Dompet Utama di Beranda terlalu tinggi hingga terpotong, dan masih banyak ikon lain yang melebihi kotaknya.
- Akar masalah yang ditemukan: (1) `EmptyState` menaruh `Icon` di dalam `Rectangle` 56px **tanpa x/y**, sehingga ikon menempel di kiri-atas kotak; (2) `Rectangle` wadah ikon di dalam layout tidak memiliki `horizontal-stretch/vertical-stretch: 0`, sehingga berisiko ikut meregang saat ruang layout berubah (misal skala font/density perangkat berbeda).
- Perbaikan:
  1. `components.slint`: `EmptyState` sekarang membungkus ikon dengan `VerticalLayout { alignment: center; HorizontalLayout { alignment: center; ... } }`, ukuran ikon 28→26 px.
  2. Semua `Rectangle` wadah ikon (transaksi, edit/hapus, ChoiceRow, tombol header, sheet, FAB, mode nav) diberi `horizontal-stretch: 0; vertical-stretch: 0`.
  3. `ChoiceRow` (termasuk ikon dompet) dan `TxRowView` kini memakai penyangga layout terpusat, bukan perhitungan `x/y` manual; ikon ChoiceRow 22→20 px dan TxRowView 21→20 px agar ada batas aman terhadap kotaknya.
- Verifikasi: `FMT_EXIT=0`; `cargo check -p app --no-default-features` `CHECK_EXIT=0`; `cargo apk2 build -p app --target aarch64-linux-android` `BUILD_EXIT=0` + `Verification successful`.
- Verifikasi visual via pratinjau headless 390×844: Beranda (atas/bawah), form, sheet Semua Transaksi, sheet Kategori, sheet Dompet, tab Laporan. Zoom 10× pada ikon dompet menunjukkan ikon tepat di tengah kotak dengan jarak aman; ikon `EmptyState` juga terpusat.
- Verifikasi HP: APK dengan perbaikan stretch + EmptyState sudah dipasang dan diperiksa (ikon dompet terpusat, ikon Realita terpusat). APK terakhir (konversi ChoiceRow/TxRowView ke penyangga layout) belum sempat dipasang karena wireless debugging HP putus lagi saat build selesai; perubahan bersifat ekuivalen dengan pola EmptyState yang sudah teruji di HP.

### Akar bug sebenarnya: cross-axis-alignment HorizontalLayout (2026-12-19)
- Screenshot beranotasi dari pengguna di `/sdcard/bug caturo` (5 file, di-pull ke pratinjau) menunjukkan pointer `X:129.1 Y:1922.5` di sekitar ikon Dompet Utama. Pengguna menjelaskan: ikon, chip "Dipilih", dan chevron ">" tidak rata atas-bawah di dalam kartunya, di semua halaman.
- Pengukuran screenshot pengguna vs kartu: kartu Dompet Utama y 1834–2003 (tengah 1918,5 px); kotak ikon y 1830–1933 (tengah 1881,5); chip y 1840–1915 (tengah 1877,5); ikon y 1865–1905 (tengah 1885). Semua anak kartu menempel **~33–41 px di atas tengah kartu**.
- Penyebab: di Slint 1.19, `HorizontalLayout.cross-axis-alignment` defaultnya `stretch`, sehingga anak dengan tinggi eksplisit (kotak ikon, chip, chevron, teks) ditempatkan di atas, bukan ditengahkan. Selama ini saya mengira defaultnya `center` — itu kesalahan analisis saya.
- Perbaikan: `cross-axis-alignment: center;` ditambahkan ke **29 `HorizontalLayout`** (9 di `components.slint`, 20 di `app.slint`), mencakup ChoiceRow, TxRowView, SectionHeading, NavItem, header, heading, promo, saldo, aksi cepat, sheet, form, dan mode nav.
- Verifikasi HP setelah install: kartu y 1834–2003 (tengah 1918,5); kotak ikon tengah 1918,5; chip tengah 1918,5; ikon tengah 1918,0 — selisih ≤0,5 px. Chevron, ikon aksi cepat, dan ikon baris transaksi juga terpusat.
- Verifikasi build: `FMT_EXIT=0`; `CLIPPY_EXIT=0`; `cargo test -p core` `TEST_EXIT=0`; `cargo apk2 build -p app --target aarch64-linux-android` `BUILD_EXIT=0` + `Verification successful`; `aapt2` tetap tanpa INTERNET.

### Perbaikan navbar form, label Scan Nota, tanggal, dan input nominal (2026-12-19)
- Permintaan pengguna: (1) 3 navbar bawah di Catat Transaksi tidak simetris/condong ke kiri, (2) hapus "(2/2)" dari "Scan Nota", (3) baris Tanggal Transaksi terlalu renggang, (4) keyboard nominal cukup angka, tolak huruf/simbol, dan beri titik pemisah ribuan otomatis.
- Perubahan `app.slint`:
  1. `mode-button-width: (root.width - 36px * scale) / 3`; `ModeButton` memakai lebar tetap itu dan `horizontal-stretch: 0`, sehingga Manual/Bicara/Scan Nota memiliki lebar identik.
  2. Label "Scan Nota (2/2)" → "Scan Nota".
  3. `DateBox` 44/64 px → 40/56 px, spasi 6→4 px, "/" lebar tetap 8 px dengan `horizontal-stretch: 0`, plus penyangga kanan; tanggal jadi rapat dan rata kiri.
  4. Input nominal `input-type: number` (Slint menolak semua karakter non-angka) dan callback `amount-edited(string)`.
- Perubahan `lib.rs`: `data::format_amount_input` membuang semua non-angka, membuang nol di depan, lalu mengelompokkan per 3 digit dengan titik; callback `on_amount_edited` menulis kembali ke `form-amount`. 1 unit test: `1500000 → 1.500.000`, `abc12!x → 12`, kosong/`000` → `0`.
- Verifikasi build: `FMT_EXIT=0`; `CLIPPY_EXIT=0`; `cargo test -p core` ok `TEST_CORE_EXIT=0`; `cargo test -p app --no-default-features` **1 passed** `TEST_APP_EXIT=0`; `cargo apk2 build -p app --target aarch64-linux-android` `BUILD_EXIT=0` + `Verification successful` + `16384 lib/arm64-v8a/libapp.so (OK)`; `aapt2 dump permissions` hanya `android.permission.RECORD_AUDIO`.
- Sesuai instruksi pengguna, uji visual/interaktif dilakukan oleh pengguna, bukan oleh sesi ini. Prosedur uji manual: buka Catat Transaksi → cek 3 nav sama lebar dan "Scan Nota" tanpa "(2/2)"; cek tanggal rapat `19 / 12 / 2026`; ketuk Nominal → keyboard angka saja; ketik `1500000` → tampil `1.500.000`; coba mengetik huruf/simbol → tidak masuk; simpan → cek saldo.
- Catatan: during verification sesi ini sempat menjalankan AVD `Medium_Phone_API_36.1` karena HP dijadikan hotspot; hasilnya tidak dipakai sebagai bukti. Emulator dihentikan kembali.

### Perbaikan UX lanjutan Tahap 4 (2026-12-19)
- Permintaan pengguna (lanjutan): (1) kotak EmptyState "Transaksi terbarumu akan muncul di sini" terlalu mopet atas-bawah; (2) nominal sangat panjang membuat konten melebar/over — harusnya teks mengecil; (3) tanggal pakai input date yang memunculkan kalender saat diketuk; (4) segmented Pengeluaran/Pemasukan penandanya kurang lebar dan "glass"-nya terlalu sempit; (5) tombol "Hari ini" butuh penanda seperti animasi klik; (6) halaman Catat Transaksi Manual dibedakan temanya: merah untuk Pengeluaran, hijau untuk Pemasukan; (7) UX keseluruhan diperbaiki.
- Skill dimuat: ui-desain-slint, data-keuangan, verifikasi-tahap, remote-macos-build.
- Kode dari commit `a92dcba` sudah menyiapkan properti `amount-font-scale`, `today-pressed`, `tx-accent`, `tx-accent-soft`, dan ikon `calendar`, tetapi belum dihubungkan. Sesi ini menyelesaikan kabelannya.
- Perubahan `theme.slint`: `expense-tint: #fff7f5` dan `income-tint: #f3fbf6`.
- Perubahan `components.slint`: tidak ada (komponen existing dipakai ulang).
- Perubahan `app.slint`:
  1. EmptyState Beranda: wadah 176→220 px·scale, padding 20→28 px, `alignment: center`; `content-height` 1030→1074 px agar tidak terpotong.
  2. `SegmentButton`: tinggi 52→60 px, pill aktif penuh dengan bayangan lebih besar, garis penanda 48×3→64×4 px; wadah 64→76 px, padding 6→8 px dan latar mengikuti `tx-accent-soft`.
  3. Komponen baru `DateField` (field tanggal satu baris `DD/MM/YYYY` + ikon kalender) menggantikan tiga `DateBox` + pemisah `/`; komponen baru `TodayButton` dengan centang, teks "Hari ini dipilih", border, dan latar lembut saat `today-pressed`.
  4. Kalender sheet baru: judul "Pilih Tanggal", navigasi bulan `<`/`>` via `calendar-shift(int)`, header Sen–Min, grid 7×6 dari `calendar-cells`, hari terpilih `tx-accent`, hari ini ber-border, tap tanggal memanggil `calendar-pick(int)`. Tinggi sheet `min(0.9*height, 480px*scale + inset)`. Back menutup sheet ini lebih dulu.
  5. Tema manual: latar halaman `tx-page-bg`, garis bawah header `tx-accent`, label "Rp"/border nominal/button Simpan/ikon dompet-kategori memakai `tx-accent`; segmented dan judul sheet kategori mengikuti aksen.
  6. Nominal: `clip: true`, `min-width: 0px`, `font-size: 40px * scale * amount-font-scale`, dan `set-selection-offsets(amount-caret, amount-caret)` pada `edited` agar caret tetap di akhir.
- Perubahan `lib.rs` (`data`): `amount_font_scale`, `set_amount` (menulis nominal + skala + caret), `month_length`, `calendar_cells`, `month_label`, `form_year_month`, `render_calendar`, `open_date_picker`, `shift_calendar`, `pick_calendar_day`; callback `on_pick_date`, `on_calendar_shift`, `on_calendar_pick`; `today-pressed` direset saat buka form/edit. `format_amount_input` kini membatasi 19 digit (batas aman i64).
- Bug yang ditemukan dan diperbaiki saat uji: (a) `%` tidak dikenal Slint → `Math.mod` (dan `Math.floor`); (b) string Slint tidak punya `.length` → skala font dihitung Rust; (c) referensi `data::set_amount` di dalam modul `data` → `set_amount`; (d) auto-format pada tiap ketikan memindahkan caret ke tengah sehingga digit tersisip di tempat salah → `set-selection-offsets` ke akhir; (e) `min-width` TextInput memaksa layout melebar saat 19 digit → `min-width: 0px` + batas 19 digit.
- Verifikasi macOS via SSH (`zsh -lic` + `export ANDROID_NDK_ROOT=$NDK_HOME`): `cargo fmt --all --check` `FMT_EXIT=0`; `cargo clippy -p core -- -D warnings` `CLIPPY_EXIT=0`; `cargo test -p core` 41 passed `TEST_CORE_EXIT=0`; `cargo test -p app --no-default-features` 4 passed `TEST_APP_EXIT=0`; `cargo apk2 build -p app --target aarch64-linux-android` `BUILD_EXIT=0` + `Verification successful` + `16384 lib/arm64-v8a/libapp.so (OK)`; `aapt2 dump permissions` hanya `android.permission.RECORD_AUDIO`, `AAPT_EXIT=0`.
- Uji di emulator `emulator-5554` (terhubung di Mac): EmptyState bernapas (ikon, judul, deskripsi tidak mepet); form merah saat Pengeluaran dan hijau saat Pemasukan; segmented lebih tinggi dengan penanda lebar; kalender sheet muncul, "Desember 2026" dengan hari 1 di kolom Sel, pilih 22 → field jadi `22/12/2026`; tombol "Hari ini" menampilkan centang + "Hari ini dipilih"; ketik 1–7 lambat → `1.234.567` dengan caret di akhir; tambah until 19 digit → `1.234.567.890.123.456.789` mengecil dan tetap di dalam kartu (tidak melebar). Simpan `25.000` + kategori Makan & Minum → saldo `Rp -25.000`, toast `Makan & Minum tersimpan`; `am force-stop` + peluncuran ulang → saldo tetap `Rp -25.000`. Logcat tanpa `fatal`.
- **HP fisik tidak terjangkau dari Mac pada sesi ini**: `adb devices` hanya menampilkan emulator; `adb connect 172.16.15.219:5555` → `No route to host` dan `ping` 100% packet loss. Perlu pengguna menyalakan wireless debugging / menyambung HP ke jaringan yang sama dengan Mac untuk uji pada perangkat asli.
- Belum diuji: build rilis + keystore (Tahap 13), edit/hapus setelah perubahan ini pada HP fisik.
- Langkah uji manual di HP (maksimal 5): sambungkan HP ke Mac lalu pasang APK; buka Catat Transaksi dan pastikan latar merah, ketuk Pemasukan → hijau; ketuk kolom tanggal → kalender tampil, pilih tanggal lain; ketuk "Hari ini" → centang muncul; ketik nominal 19 digit → angka mengecil dan tidak melebar; simpan transaksi → cek saldo berubah, force-stop → buka lagi → saldo tetap.

### Header Beranda — sapaan pengguna (2026-12-19)
- Permintaan pengguna: hapus "RUANG USAHA" dan "percobaan" di kiri atas, ganti dengan teks lebih besar; 4 tombol ikon nav disejajarkan satu baris dengan teks itu; teks tersebut nanti jadi nama pengguna, untuk sekarang pakai placeholder (bukan "achsony"). Setelah dikonfirmasi: placeholder `"Halo, Rofal"` dan tanggal tetap di bawah sapaan.
- `app.slint`: properti baru `header-greeting: "Halo, Rofal"` (mudah diganti nama asli kemudian); `header-height` 140→92 px·scale; blok header dua baris diganti `HorizontalLayout` satu baris berisi `Text` sapaan 22px/700 (`horizontal-stretch: 1`, `overflow: elide`) + 4 `HeaderIconButton` sejajar di kanan, lalu `Text` tanggal 13px muted di bawahnya. Judul "caturo"/"Beranda" di seksi berikutnya tidak diubah.
- Verifikasi macOS: `FMT_EXIT=0`; `cargo apk2 build -p app --target aarch64-linux-android` `BUILD_EXIT=0` + `Verification successful` + `16384 lib/arm64-v8a/libapp.so (OK)`.
- Verifikasi visual emulator 1080×2400 (360dp): "Halo, Rofal" besar di kiri, empat ikon nav sejajar di kanan (tidak bertumpukan/terpotong), tanggal "Minggu, 20 Desember 2026" di bawahnya; "RUANG USAHA"/"percobaan" tidak muncul. Saldo dan transaksi tetap terbaca normal.
- Belum diuji di HP fisik (Masih tidak terjangkau dari Mac). Commit `107881c`.
- Koreksi pengguna (`b5d93a7`): posisi dua teks tertukar. Sekarang teks besar di header = `header-title: "Caturo"`, sedangkan `user-greeting: "Halo, Rofal"` dipakai sebagai eyebrow kecil di atas judul "Beranda". Properti terpisah memudahkan penggantian nama asli nanti. Verifikasi ulang: `FMT_EXIT=0`, `BUILD_EXIT=0` + `Verification successful`, install emulator sukses, screenshot 360dp menampilkan "Caturo" besar + nav sejajar + tanggal, dan "Halo, Rofal" di atas "Beranda".
- Warna (`75ff803`): permintaan pengguna, "Caturo" memakai `Theme.primary-dark` (hijau/teal) dan "Halo, Rofal" memakai `Theme.text` (hitam). Verifikasi: `FMT_EXIT=0`, `BUILD_EXIT=0` + `Verification successful`, APK terpasang di emulator, screenshot 360dp sesuai.
