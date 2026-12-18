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
