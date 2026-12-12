# Progres Proyek

## Tahap 0 — Lingkungan dan APK kosong (selesai, 2026-12-12)
- Toolchain terpasang di WSL2 Ubuntu 24.04: rustc 1.100.1, target `aarch64-linux-android`, cargo-apk2 1.6.0, JDK 17.0.21.1, CMake 3.28.3, Ninja 1.11.1, Clang 18.1.3, Android SDK platform 36 / build-tools 36.0.0 / NDK 30.0.16248370, adb 37.0.3.
- Workspace dibuat: `crates/core`, `crates/ai`, `crates/app`.
- UI Slint 1.19.1 (`backend-android-activity-06`): teks "Halo" dan tombol yang menampilkan jumlah tekanan.
- Manifest: minSdk 28, targetSdk 36, `allowBackup=false`, tanpa izin INTERNET/kamera.
- Verifikasi lolos: `cargo fmt --all --check`, `cargo clippy -p core -- -D warnings`, `cargo test -p core`, `cargo apk2 build`, `aapt2 dump permissions`, `adb install -r`, logcat tanpa crash.
- HP: Infinix X6731B terhubung ke WSL via adb TCP `172.16.15.219:5555` setelah izin USB debugging. Teks tampil, tombol bereaksi.
- Belum diuji: mode pesawat, performa/ukuran rilis, seluruh fitur AI (Tahap 1).
