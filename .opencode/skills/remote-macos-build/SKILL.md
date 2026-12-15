---
name: remote-macos-build
description: Sinkronisasi kode via GitHub dan jalankan build, compile, atau verifikasi Android/Rust secara remote di macOS melalui SSH.
---

# Panduan Remote Build & Verifikasi di macOS

Gunakan skill ini setiap kali perlu mengompilasi aplikasi, menjalankan tes, atau memverifikasi hasil kerja tahap di lingkungan macOS (`mac@172.16.13.53`).

## Prasyarat Lingkungan
- **Host Remote:** `mac@172.16.13.53`
- **Direktori Proyek di macOS:** `~/PATH_PROYEK_DI_MAC` *(ganti dengan path sebenarnya di Mac)*
- **Shell Wrapper:** Selalu bungkus perintah di macOS dengan `zsh -l -c '...'` agar `PATH` (`cargo`, `rustup`, `java`, `gradle`, `ANDROID_HOME`, `NDK_HOME`) termuat sempurna.

## Langkah Eksekusi Berurutan

### 1. Validasi & Push Perubahan dari Windows
Pastikan tidak ada perubahan yang tertinggal di Windows sebelum memicu build di Mac:
```bash
git status
git add .
git commit -m "chore: sync for macos remote build"
git push
```
*(Catatan: Jika `git status` menunjukkan working tree bersih dan sudah di-push, langsung lanjut ke langkah 2).*

### 2. Tarik Kode (Pull) & Jalankan Compile di macOS
Jalankan perintah berikut lewat tool bash/terminal di Windows:
```bash
ssh -o BatchMode=yes -o ConnectTimeout=10 mac@172.16.13.53 "zsh -l -c 'cd ~/PATH_PROYEK_DI_MAC && git pull --rebase && PERINTAH_COMPILE_KAMU'"
```
*Opsi `-o BatchMode=yes` memastikan SSH langsung gagal dengan pesan jelas (tidak hang menunggu input) jika koneksi atau SSH key bermasalah.*

### 3. Penanganan Output & Error
- **Jika Berhasil (Exit Code 0):** Salin seluruh output ringkasan build/tes dari terminal untuk ditempelkan pada laporan akhir tahap (sesuai Aturan #8).
- **Jika Gagal Kompilasi:**
  1. Analisis pesan error Rust/Gradle/Android dari output SSH.
  2. Perbaiki kode sumber secara lokal di Windows.
  3. Ulangi Langkah 1 dan Langkah 2.
  4. **Batas Percobaan:** Jika gagal **3 kali berturut-turut** dengan penyebab yang sama, segera hentikan proses, laporkan log error lengkap kepada user, dan ajukan 2 pilihan solusi (sesuai Aturan #9).
- **Jika Gagal Koneksi SSH:** Cek apakah IP `172.16.13.53` dapat di-ping dari Windows atau apakah Mac dalam kondisi *sleep*.
