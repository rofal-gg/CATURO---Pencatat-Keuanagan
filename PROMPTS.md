# Prompt per tahap untuk opencode

Cara pakai: salin isi folder ini ke folder proyek, jalankan opencode di sana, lalu tempel SATU prompt. Lanjut hanya jika tahap sudah lolos di HP kamu. Sebaiknya buka sesi baru untuk tiap tahap.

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

## Prompt bila ada error
```
Tahap N gagal. Langkah saya: ... Yang terjadi: ... Yang diharapkan: ...
Log: (tempel adb logcat atau output build)
Cari akar masalah dulu dan jelaskan, baru perbaiki. Jangan ubah hal di luar masalah ini. Jalankan ulang verifikasi-tahap.
```
