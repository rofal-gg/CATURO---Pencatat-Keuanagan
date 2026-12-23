# Proyek: Aplikasi Pencatat Keuangan (Android, Rust, offline)

## Aturan yang selalu berlaku
1. Kerjakan SATU tahap per permintaan. Berhenti setelah tahap selesai dan tunggu perintah.
2. Sebelum menulis kode, muat skill yang disebut di prompt tahap.
3. Jangan mengarang API, nama crate, versi, atau opsi konfigurasi. Baca docs.rs, README, atau source di ~/.cargo/registry. Tambah dependensi dengan `cargo add`, lalu commit Cargo.lock.
4. Izin INTERNET hanya diperbolehkan untuk mengunduh berkas model AI dari GitHub Release resmi proyek ini lewat tombol di aplikasi. Dilarang analytics, iklan, layanan cloud, dan pengiriman data pengguna keluar HP. Semua pemrosesan terjadi di HP.
5. Bahasa UI: Indonesia. Bahasa identifier kode: Inggris.
6. Uang disimpan sebagai i64 dalam Rupiah. Dilarang memakai f32 atau f64 untuk saldo dan transaksi.
7. Dilarang membuat tombol palsu. Fitur yang belum ada harus disembunyikan atau diberi label "Segera hadir".
8. Jangan menyatakan "selesai" tanpa menempelkan output perintah verifikasi (muat skill `verifikasi-tahap` dan `remote-macos-build` untuk push ke GitHub lalu compile/verifikasi via SSH di macOS).
9. Jika perintah gagal 3 kali dengan penyebab sama, berhenti, laporkan error lengkap, dan ajukan 2 pilihan solusi.
10. Catat kemajuan di PROGRESS.md di akhir setiap tahap, dan baca file itu di awal tahap.

## Acuan desain
design-ref/src/App.tsx (layar dan teks), design-ref/src/index.css (gaya), design-ref/screenshots/ (hasil tampilan).
Folder design-ref hanya dibaca. Kode React tidak boleh masuk ke aplikasi.
