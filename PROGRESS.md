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
