# Prompt per tahap untuk opencode

Cara pakai: salin isi folder ini ke folder proyek, jalankan opencode di sana, lalu tempel SATU prompt. Lanjut hanya jika tahap sudah lolos di HP kamu. Sebaiknya buka sesi baru untuk tiap tahap.

## Prompt pertama setelah clone di MacBook
Jalankan dua prompt ini berurutan, SATU per sesi. Setelah Tahap 1A lolos, lanjutkan prompt Tahap 1B, 1C, lalu Tahap 2 di bawah.

### 1. Persiapan lingkungan (belum mengerjakan tahap apa pun)
```
Muat skill rust-android-inti dan verifikasi-tahap. Ini sesi pertama di MacBook setelah git clone. Baca AGENTS.md, PROGRESS.md, dan PROMPTS.md terlebih dahulu.
Kerjakan HANYA penyiapan lingkungan. Jangan mengubah kode sumber dan jangan memulai tahap mana pun.
1. Verifikasi clone: `git status --short --branch`, `git remote -v`, `git log --oneline -3`. Pastikan `origin` = https://github.com/rofal-gg/CATURO---Pencatat-Keuanagan.git dan working tree bersih.
2. Periksa di macOS Apple Silicon: rustup dan target `aarch64-linux-android`, cargo-apk2 1.6.0, JDK 17, CMake, Ninja, Clang (Xcode Command Line Tools), Android SDK platform 36 / build-tools 36.0.0 / NDK 30.0.16248370, adb. Jangan pakai asumsi path WSL/Windows.
3. Tampilkan yang kurang beserta perintah instalasinya untuk macOS, lalu tanya saya sebelum memasang.
4. Setelah saya setuju, pasang, lalu verifikasi: `cargo fmt --all --check`, `cargo clippy -p core -- -D warnings`, `cargo test -p core`, `cargo test -p ai`, `cargo apk2 build` untuk `aarch64-linux-android`. Tempel output asli. Jika `cargo test -p ai` gagal karena flag khusus Android, laporkan error lengkapnya dan jangan ubah kode.
5. Catat hasilnya di PROGRESS.md.
Berhenti di sini dan tunggu prompt saya berikutnya.
```

### 2. Lanjut Tahap 1A di MacBook
```
Muat skill ai-offline, rust-android-inti, verifikasi-tahap. Lanjutkan Tahap 1A sesuai catatan terakhir di PROGRESS.md.
1. Build APK aarch64, cek `aapt2 dump permissions` (tidak boleh ada INTERNET) dan keselarasan 16 KB (`Align` segmen LOAD = 0x4000).
2. Pasang ke HP via adb, jalankan, lalu baca logcat.
3. Uji alur: pilih file GGUF, kirim satu prompt, tampilkan jawaban, token/detik, dan RAM; lalu ulangi dalam mode pesawat.
4. Jika `PhoneMaster`/`HiManager_PkgBlackList` menghapus aplikasi, jangan ubah kode. Laporkan error lengkapnya, minta saya whitelist/nonaktifkan fitur tersebut, lalu pasang ulang APK.
Selesai bila Tahap 1A lolos di HP dalam mode pesawat. Catat ke PROGRESS.md, berhenti, dan tunggu prompt berikutnya.
```

## Tahap 0: Lingkungan dan APK kosong
```
Muat skill rust-android-inti dan verifikasi-tahap. Kerjakan Tahap 0.
1. Periksa rustup, target aarch64-linux-android, ANDROID_HOME, NDK, JDK 17, cmake, ninja, adb. Tampilkan yang kurang beserta perintah instalasinya, dan tanya saya sebelum memasang.
2. Buat workspace core, ai, app. Aplikasi Slint menampilkan satu teks "Halo" dan sebuah tombol.
3. Build APK.
Selesai bila: APK terpasang di HP, teks tampil, tombol bereaksi.
```

## Tahap 1: Uji pustaka native (bagian paling berisiko, dikerjakan lebih awal)
Jalankan satu per satu.
```
    Muat skill ai-offline, rust-android-inti, verifikasi-tahap. Kerjakan Tahap 1A.
    Di balik feature "llm", buat llama-cpp-2 terkompilasi untuk arm64. Tambahkan layar uji sementara: pilih file GGUF, kirim satu prompt, tampilkan jawaban, token per detik, dan pemakaian RAM.
    Selesai bila: berjalan di HP dalam mode pesawat.
```
```
Muat skill ai-offline, rust-android-inti, verifikasi-tahap. Kerjakan Tahap 1B.
Di balik feature "ocr", jalankan PP-OCR mobile pada satu foto struk dari galeri. Tampilkan teks per baris dan waktu proses. Beri tahu saya file model apa yang harus saya unduh dan dari mana (sumber resmi).
```
```
Muat skill ai-offline, rust-android-inti, verifikasi-tahap. Kerjakan Tahap 1C.
Di balik feature "stt", rekam suara lalu tampilkan transkrip. Ikuti urutan pilihan model di skill. Sebelum mulai, tanya saya apakah saya sudah punya file model Vosk Indonesia.
Selesai bila: hasil uji 20 kalimat dilaporkan.
```

## Tahap 2: Sistem desain dan kerangka
```
Muat skill ui-desain-slint dan verifikasi-tahap. Kerjakan Tahap 2.
Buat theme.slint, components.slint, ikon SVG, font DM Sans, header, bottom nav dengan tombol mikrofon, dan 4 tab kosong. Tombol Back berfungsi benar.
Selesai bila: tampilan cocok dengan design-ref/screenshots/01-beranda.png pada header dan navigasi.
```

## Tahap 3: Database dan logika
```
Muat skill data-keuangan dan verifikasi-tahap. Kerjakan Tahap 3, hanya crates/core.
Buat migrasi, repository, hitung saldo, anggaran, transaksi rutin, dan parse_utterance. Tulis unit test untuk semua aturan dan contoh di skill.
Selesai bila: cargo test lolos.
```

## Tahap 4: Beranda dan Catat Manual
```
Muat skill ui-desain-slint, data-keuangan, verifikasi-tahap. Kerjakan Tahap 4.
Bangun Beranda dan Catat Transaksi mode Manual dengan data asli, termasuk pemilih kategori, dompet, tanggal, daftar semua transaksi, edit dan hapus.
Selesai bila: transaksi tersimpan, saldo berubah, data tetap ada setelah aplikasi ditutup paksa.
```

## Tahap 5: Laporan
```
Muat skill ui-desain-slint, data-keuangan, verifikasi-tahap. Kerjakan Tahap 5.
Bangun tab Laporan: periode Harian, Mingguan, Bulanan, Custom, filter dompet dan kategori, grafik arus kas, ringkasan, batang per kategori, keadaan kosong. Tambahkan ekspor CSV dan bagikan. Sembunyikan ekspor PDF dan Excel.
Selesai bila: angka laporan sama dengan jumlah transaksi uji.
```

## Tahap 6: Reality Check
```
Muat skill ui-desain-slint dan verifikasi-tahap. Kerjakan Tahap 6.
Bangun 4 kalkulator sesuai komponen CalculatorSheet dan RealityCheck. Pindahkan rumus ke crates/core dengan unit test, tangani bunga 0 persen dan input di luar batas.
```

## Tahap 7: Pengelolaan keuangan
```
Muat skill ui-desain-slint, data-keuangan, verifikasi-tahap. Kerjakan Tahap 7.
Bangun Pengaturan dan: Kelola Dompet (termasuk transfer), Kelola Kategori, Anggaran, Target Tabungan, Transaksi Rutin, Sesuaikan Saldo. Semua tombol harus benar-benar bekerja.
```

## Tahap 8: Impor, keamanan, cadangan
```
Muat skill rust-android-inti, data-keuangan, verifikasi-tahap. Kerjakan Tahap 8.
Impor CSV, PIN 6 digit (hash Argon2, jeda setelah 5 kali salah), biometrik, ekspor dan pulihkan cadangan lewat pemilih file, Hapus Data Lokal dengan konfirmasi.
Sembunyikan fitur cloud, akun, Pro, Telegram, dan Web karena aplikasi ini offline.
```

## Tahap 9: Catat dengan suara
```
Muat skill ai-offline, data-keuangan, ui-desain-slint, verifikasi-tahap. Kerjakan Tahap 9.
Sambungkan mesin STT dari Tahap 1C ke layar Bicara: izin mikrofon, status mendengarkan, parse_utterance, form terisi untuk dikonfirmasi. Tangani izin ditolak.
```

## Tahap 10: Scan nota
```
Muat skill ai-offline, data-keuangan, ui-desain-slint, verifikasi-tahap. Kerjakan Tahap 10.
Kamera atau galeri, OCR, parse_receipt dengan unit test dari minimal 10 contoh teks struk, lalu draf transaksi yang bisa diedit. Buang layar uji sementara Tahap 1.
```

## Tahap 11: Asisten
```
Muat skill ai-offline, data-keuangan, ui-desain-slint, verifikasi-tahap. Kerjakan Tahap 11.
Bangun tab Asisten: layar impor model, jawaban mengalir, tombol berhenti, tombol prompt cepat, mikrofon. Konteks keuangan dibuat oleh Rust. Uji 10 pertanyaan dan laporkan jawaban yang angkanya salah.
```

## Tahap 12: Tambahan (boleh dilewati)
```
Muat skill rust-android-inti, data-keuangan, verifikasi-tahap. Kerjakan Tahap 12.
Notification listener untuk membuat DRAF transaksi dari aplikasi bank atau e-wallet yang saya pilih sendiri. Nonaktif secara default. Setelah itu widget arus kas hari ini.
```

## Tahap 13: Rilis
```
Muat skill rust-android-inti dan verifikasi-tahap. Kerjakan Tahap 13.
Build release dengan LTO dan strip, tanda tangani dengan keystore yang saya buat (kata sandi dari environment variable, jangan di-commit), periksa keselarasan 16 KB, ukuran APK, daftar lisensi pustaka dan model, lalu uji penuh dalam mode pesawat.
```

## Tahap 15: Audit UX & poles motion (mikro-animasi)
```
Muat skill mobile-ux-motion-polish, ui-desain-slint, verifikasi-tahap, dan remote-macos-build. Baca AGENTS.md dan PROGRESS.md terlebih dahulu. Kerjakan Tahap 15, HANYA crates/app (UI Slint + controller + JNI/Java bila perlu reduced motion); crates/core tidak diubah.

Lakukan AUDIT DULU sebelum menambah animasi, lalu berikan Laporan Temuan UX & Peluang Animasi (tabel: Lokasi | Masalah UX / Komponen Statis | Solusi UX & Animasi yang Diterapkan) di akhir sesi.

Prioritas utama (keluhan saya):
1. Saat tanya jawab di Asisten, harus ada indikator jelas bahwa AI sedang berpikir — ganti 3 titik statis di AssistantChatView (app.slint ~1516–1563) dengan animasi Dots Wave + teks "Asisten sedang berpikir…", nonaktifkan input & tombol kirim saat assistant-busy, tombol "Berhenti" tetap aktif.
2. Lengkapi loading/empty/error/feedback di seluruh alur: suara tahan–lepas (Ripple + MicBars + Sweep), Scan Nota OCR (Sweep + "Membaca nota…"), unduh model (bar halus + tombol nonaktif + "Coba lagi"), EmptyState wajib punya tombol aksi tambah data, konfirmasi hapus, dan cegah double-tap lewat guard yang sudah ada.
3. Terapkan mikro-animasi kurasi yang relevan saja (tidak perlu 56 semuanya): Morph tombol Simpan → loading → centang, angka finansial fade/scale halus, ikon Trash/Search/Hop, bottom sheet masuk ~250ms / keluar ~150ms dengan spring(0.2) low bounce. Jangan pakai animasi yang tidak relevan (Wi-Fi, baterai, sinyal, mail, keranjang, dll) dan jangan tambah animasi pada tombol "Segera hadir".
4. Reduced Motion WAJIB: deteksi Settings.Global.ANIMATOR_DURATION_SCALE lewat JNI/Java → global Motion.reduced-motion di theme.slint. Bila aktif, semua gerakan menjadi fade 100ms / instan dan semua loop animation-tick() berhenti.

Aturan keras: Slint 1.19.1 (pakai states ... in/out, animation-tick(), spring(0.2), jangan transitions []), semua ukuran × root.scale, warna dari Theme, bahasa UI Indonesia, uang tetap i64 Rupiah (dilarang f32/f64), tanpa tombol palsu, izin Android tetap tepat 5 (RECORD_AUDIO, USE_BIOMETRIC, BIND_NOTIFICATION_LISTENER_SERVICE, POST_NOTIFICATIONS, INTERNET), tanpa binding loop Slint.

Verifikasi wajib — tempel output asli setiap perintah: cargo fmt --all --check; cargo clippy -p core -- -D warnings; cargo test -p core; cargo test -p app --no-default-features; CARGO_PROFILE_DEV_DEBUG=0 cargo apk2 build -p app --target aarch64-linux-android; aapt2 dump permissions; llvm-readelf -l (Align 0x4000). Uji visual di emulator/HP pada 360dp dan 390dp: semua state (loading, empty, error, sukses), Reduced Motion ON (animator_duration_scale 0) dan OFF (1), tidak ada teks terpotong, logcat tanpa fatal/panicked.

Selesai bila laporan temuan + implementasi + output verifikasi ditempel dan dicatat di PROGRESS.md. Berhenti di sini dan tunggu prompt saya berikutnya.
```

## Prompt bila ada error
```
Tahap N gagal. Langkah saya: ... Yang terjadi: ... Yang diharapkan: ...
Log: (tempel adb logcat atau output build)
Cari akar masalah dulu dan jelaskan, baru perbaiki. Jangan ubah hal di luar masalah ini. Jalankan ulang verifikasi-tahap.
```
