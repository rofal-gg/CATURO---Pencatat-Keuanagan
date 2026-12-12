---
name: rust-android-inti
description: Struktur proyek, toolchain, build APK, izin Android, dan jembatan Java untuk aplikasi Rust + Slint. Muat saat menyiapkan proyek, mengubah build, manifest, izin, atau JNI.
---
# Inti Rust Android

## Struktur
```
Cargo.toml            (workspace)
crates/core/          logika murni: database, uang, parser. Tanpa Android, bisa diuji di PC.
crates/ai/            llm, ocr, stt, masing-masing di balik trait dan feature flag.
crates/app/           UI Slint, android_main, JNI. crate-type = ["cdylib"].
crates/app/ui/*.slint
crates/app/java/      shim Java minimal.
```

## Toolchain
- Target: aarch64-linux-android saja. minSdk 28, targetSdk terbaru yang terpasang.
- Butuh: rustup, Android SDK, NDK r28 atau lebih baru, JDK 17, CMake, Ninja, Clang.
- Pengguna Windows: build di WSL2 atau Linux, karena kompilasi silang llama.cpp jauh lebih mudah di sana.
- Packaging: cargo-apk2 (mendukung sumber Java dan service). Baca README-nya sebelum menulis [package.metadata.android].
- Pustaka .so wajib selaras 16 KB (syarat perangkat Android baru). Periksa dengan llvm-readelf -l, nilai Align pada segmen LOAD harus 0x4000.

## UI thread
Database besar, OCR, STT, dan LLM dijalankan di thread pekerja. Hasil dikirim kembali dengan slint::invoke_from_event_loop. UI dilarang membeku.

## Jembatan Java (hanya bila Rust tidak bisa)
Kamera (ACTION_IMAGE_CAPTURE), pemilih foto, pemilih file (Storage Access Framework), permintaan izin mikrofon, biometrik, notification listener, widget, bagikan file.
Gunakan crate jni. Setiap fungsi Java hanya meneruskan data, logika tetap di Rust.

## Manifest
- Izin yang boleh: RECORD_AUDIO, POST_NOTIFICATIONS, USE_BIOMETRIC.
- TIDAK ADA INTERNET. TIDAK ADA CAMERA (kamera lewat intent).
- android:allowBackup="false".
- Tangani insets status bar, navigation bar, dan keyboard. Tombol Back menutup sheet dulu, lalu layar, lalu aplikasi.
