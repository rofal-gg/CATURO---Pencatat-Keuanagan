---
name: verifikasi-tahap
description: Pemeriksaan wajib sebelum sebuah tahap dinyatakan selesai. Muat di akhir setiap tahap.
---
# Verifikasi

Jalankan dan tempel output ringkasnya:
1. cargo fmt --all --check
2. cargo clippy -p core -- -D warnings
3. cargo test -p core
4. Build APK: cargo apk2 build untuk crates/app, target aarch64-linux-android (sesuaikan sintaks dengan README cargo-apk2)
5. aapt2 dump permissions <apk> : hanya boleh ada RECORD_AUDIO, USE_BIOMETRIC, BIND_NOTIFICATION_LISTENER_SERVICE, POST_NOTIFICATIONS (pengingat harian lokal), dan INTERNET (khusus unduh model AI dari GitHub Release); tidak boleh ada izin lain
6. Jika HP tersambung: adb install -r, buka aplikasi, adb logcat untuk memastikan tidak ada crash

Lalu laporkan:
- Yang sudah berfungsi
- Yang belum diuji (terutama yang butuh HP)
- Langkah uji manual di HP, maksimal 5 butir
Perbarui PROGRESS.md dan commit git.
Dilarang menghapus atau melemahkan uji agar lolos.
