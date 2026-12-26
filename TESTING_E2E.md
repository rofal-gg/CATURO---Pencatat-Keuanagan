# Daftar Testing End-to-End — Caturo

Tujuan: memverifikasi seluruh alur pengguna dari first launch hingga semua fitur, dalam keadaan offline, dengan data nyata, tanpa tombol palsu, dan tanpa kebocoran data atau identitas model.

Cara pakai: centang `[ ]` menjadi `[x]` pada kolom ✓ setelah kasus lulus; bila gagal, tandai `[!]` dan tulis bugnya langsung di kolom "Catatan / Bug (jika gagal)" pada baris yang sama. Total 140 kasus.

## 0. Prasyarat & Lingkungan

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [x] | P1 | Build debug: `CARGO_PROFILE_DEV_DEBUG=0 cargo apk2 build -p app --target aarch64-linux-android` | `BUILD_EXIT=0`, `65536 lib/arm64-v8a/libapp.so (OK)`, `Verification successful` |  |
| [ ] | P2 | `aapt2 dump permissions` | Hanya `RECORD_AUDIO`, `USE_BIOMETRIC`, `BIND_NOTIFICATION_LISTENER_SERVICE`, `POST_NOTIFICATIONS`, `INTERNET` (tanpa `CAMERA`, tanpa izin lain) |  |
| [ ] | P3 | `llvm-readelf -l` pada `libapp.so` | Ketiga segmen LOAD `Align 0x4000` (16 KB) |  |
| [ ] | P4 | `cargo fmt --all --check`, `cargo clippy -p core -- -D warnings`, `cargo test -p core`, `cargo test -p app --no-default-features`, `cargo test -p ai --features ocr,stt` | Semua exit 0; core 88 passed, app 17 passed, ai 5 passed |  |
| [ ] | P5 | `pm clear id.caturo.tahap1a` lalu `adb install -r` APK hasil P1 | Terpasang, ikon launcher Caturo (C putih + titik oranye di latar teal) tampil |  |
| [ ] | P6 | Siapkan koneksi stabil ke perangkat (emulator 1080x2400 @420dpi = 360dp, atau HP fisik) dan aktifkan Wi-Fi untuk tahap unduh model | `adb devices` menampilkan perangkat |  |
| [ ] | P7 | Siapkan data uji: struk foto berisi `TOTAL` + nama toko + tanggal; berkas CSV valid + bermasalah; berkas cadangan `.db`; WAV PCM 16 kHz mono 16 bit berisi ucapan keuangan | Berkas tersedia di `/sdcard/` |  |
| [ ] | P8 | Sepanjang uji, pantau `adb logcat -d -t 500` | 0 `fatal` / `panicked` / `isn't responding` / ANR |  |

## 1. Onboarding, Nama Pengguna & Identitas

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 1.1 | Buka aplikasi pertama kali (`pm clear` sudah dilakukan) | Layar penuh "Caturo / Selamat datang", field "Nama Pengguna", tombol "Mulai"; Back tidak bisa melewati onboarding |  |
| [ ] | 1.2 | Tekan "Mulai" tanpa mengisi nama | Toast "Nama pengguna wajib diisi", tetap di onboarding |  |
| [ ] | 1.3 | Isi `Budi`, tekan "Mulai" | Beranda menampilkan "Halo, Budi", toast "Nama tersimpan" |  |
| [ ] | 1.4 | Pengaturan → "Nama Pengguna" | Menampilkan "Nama saat ini: Budi"; dialog "Ubah Nama Pengguna" tetap terlihat di atas keyboard |  |
| [ ] | 1.5 | Ubah ke `Sari` → Simpan; kembali ke Beranda | "Nama saat ini: Sari" dan "Halo, Sari" |  |
| [ ] | 1.6 | Isi nama >24 karakter / karakter kontrol | Nama dipangkas ke 24 karakter atau ditolak, tidak crash |  |
| [ ] | 1.7 | `am force-stop id.caturo.tahap1a` lalu buka ulang | "Halo, Sari" tetap tampil (persistensi) |  |
| [ ] | 1.8 | Ulangi 1.1–1.7 pada lebar 390dp (`wm size 780x1688; wm density 320`), lalu kembalikan | Onboarding dan dialog tidak terpotong; sesuai `design-ref/screenshots/01-beranda.png` |  |
| [ ] | 1.9 | Setelah uji 6.x (Hapus Data Lokal) | Onboarding nama muncul lagi |  |

## 2. Navigasi, Header & Tombol "Segera hadir"

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 2.1 | Bandingkan Beranda dengan `01-beranda.png` | Header dua baris (identitas + tanggal, 3 ikon kanan + gear), judul/chip "Mulai dari sini", bottom nav 5 item dengan FAB `+` putih di lingkaran teal; ikon sejajar dengan label, tidak ada teks terpotong di 360dp maupun 390dp |  |
| [ ] | 2.2 | Ketuk ikon header sinkronisasi / kartu bisnis / lonceng | Sinkronisasi & Kartu bisnis menampilkan toast "… — Segera hadir"; lonceng membuka halaman "Pemberitahuan" (status pengingat harian + draf) |  |
| [ ] | 2.3 | Ketuk Beranda / Asisten / Laporan / Realita | Tab berpindah, judul = `Beranda`/`Asisten`/`Laporan Keuangan`/`Reality Check`, chip = `Mulai dari sini`/`Tanya apa saja`/`Kerangka laporan`/`Insight usaha` |  |
| [ ] | 2.4 | Tekan Back dari tab non-Beranda | Kembali ke Beranda |  |
| [ ] | 2.5 | Tekan Back dari Beranda | Aplikasi menutup (kembali ke launcher) |  |
| [ ] | 2.6 | Beranda → aksi cepat "Transfer" dan "Rutin"; "Kelola" / baris dompet / "Kelola Dompet" di "Dompet Saya" | "Transfer" membuka sheet "Transfer Antar Dompet"; "Rutin" membuka "Transaksi Rutin"; ketiga item "Dompet Saya" membuka "Kelola Dompet" |  |
| [ ] | 2.7 | Buka sheet "Semua Transaksi", lalu tekan Back; ulangi untuk kalender, pilih dompet, pilih kategori, kalkulator, filter laporan, pengaturan | Sheet tertutup, tetap di halaman sebelumnya (fokus kembali ke `back-scope`) |  |
| [ ] | 2.8 | Isi kolom di sheet "Sesuaikan Saldo" → Simpan → tekan Back | Kembali ke menu Pengaturan, **bukan** keluar aplikasi |  |
| [ ] | 2.9 | Lonceng → "Aktifkan Notifikasi Harian" → izinkan `POST_NOTIFICATIONS`; picu `caturo_test_daily_reminder` | Status "Pengingat harian aktif", notifikasi lokal "Caturo / Jangan lupa catat transaksi hari ini." tampil, tanggal pengingat terakhir tercatat |  |
| [ ] | 2.10 | Cabut izin notifikasi (`pm revoke id.caturo.tahap1a android.permission.POST_NOTIFICATIONS`), buka lonceng → picu `caturo_test_daily_reminder` | Status "Pengingat harian belum diaktifkan", tombol "Aktifkan Notifikasi Harian" tampil, **tidak ada** notifikasi terkirim, tanpa crash |  |
| [ ] | 2.11 | Pengaturan → "Tampilan & Format" | Menampilkan Mata Uang Rupiah (IDR), Tema Terang, switch "Sembunyikan Saldo Saat Dibuka" (berfungsi & bertahan setelah force-stop), serta panduan widget 4x2; Back kembali ke Pengaturan |  |
| [ ] | 2.12 | Pengaturan → "Tingkat Lanjut" | Menampilkan Bantuan & Lapor Kendala (FAQ offline) dan Tentang caturo (versi, kebijakan privasi, lisensi); tidak ada tautan eksternal, iklan, atau tombol palsu; Back kembali ke Pengaturan |  |

## 3. Beranda & Catat Transaksi Manual

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 3.1 | Beranda awal (DB kosong) | `TOTAL SALDO Rp 0`, Pemasukan `+Rp 0`, Pengeluaran `-Rp 0`, "Dompet Utama", EmptyState "Belum ada transaksi" |  |
| [ ] | 3.2 | Tekan ikon mata pada kartu saldo | Saldo berubah menjadi `Rp ••••••`; tekan lagi → tampil kembali |  |
| [ ] | 3.3 | Tekan "Tutup" pada kartu promo | Kartu promo hilang |  |
| [ ] | 3.4 | Aksi cepat "Catat" → segmented "Pengeluaran", nominal `25000`, dompet `Dompet Utama`, kategori `Makan & Minum`, catatan `Kopi pagi`, tanggal hari ini → "Simpan Transaksi" | Toast `Kopi pagi tersimpan`; saldo `Rp -25.000`, Pengeluaran `-Rp 25.000`, baris `Kopi pagi · Makan & Minum · Hari ini -Rp 25.000` |  |
| [ ] | 3.5 | Buka "Lihat Semua" → ketuk pensil pada baris `Kopi pagi` | Form terisi (`25000`, `Makan & Minum`, `Kopi pagi`) dan tombol "Hapus Transaksi" tampil |  |
| [ ] | 3.6 | Ubah nominal jadi `30000` → "Simpan Transaksi" | Saldo `Rp -30.000`; baris diperbarui |  |
| [ ] | 3.7 | Buka "Lihat Semua" → ketuk tempat sampah pada baris tersebut | Baris hilang, saldo kembali `Rp 0` |  |
| [ ] | 3.8 | Buat 1 transaksi lalu `am force-stop`, buka ulang | Saldo dan baris tetap ada |  |
| [ ] | 3.9 | Form: ganti segmented ke "Pemasukan" → buka pemilih kategori | Daftar berubah ke 5 kategori pemasukan (bukan 6 pengeluaran) |  |
| [ ] | 3.10 | Form: nominal tanpa angka / `0`, lalu "Simpan Transaksi" | Ditolak dengan pesan, tidak ada transaksi tersimpan |  |
| [ ] | 3.11 | Form: pilih "Hari ini" dan kalender (shift bulan `<`/`>`, pilih tanggal) | Label tanggal mengikuti pilihan |  |
| [ ] | 3.12 | Form: pilih "Tanpa dompet" di sheet dompet | Transaksi tersimpan tanpa dompet, saldo dompet tidak berubah |  |
| [ ] | 3.13 | Catat transaksi nominal sangat besar (mis. `9000000000000000000`) | Beranda tetap menampilkan TOTAL SALDO, arus kas, dan saldo dompet dalam notasi ringkas (mis. `Rp 9e18`), tombol mata terlihat, tidak ada teks terpotong, tidak crash/overflow |  |
| [ ] | 3.14 | Beranda → "Tambah Transaksi" dari sheet "Semua Transaksi" | Sheet tertutup dan form Manual terbuka |  |
| [ ] | 3.15 | Saat form terbuka, tekan tombol Back | Form tertutup, kembali ke Beranda; tidak ada overlay tersisa |  |

## 4. Laporan

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 4.1 | Catat ≥4 transaksi di beberapa tanggal (2 pemasukan, 2 pengeluaran, kategori berbeda) sebagai data uji | Data tersedia |  |
| [ ] | 4.2 | Tab Laporan → periode "Harian" / "Mingguan" / "Bulanan" / "Custom" | Grafik "Tren Alur Kas", ringkasan Pemasukan/Pengeluaran/Laba Bersih, dan "RINGKASAN KATEGORI" sesuai jumlah transaksi pada periode |  |
| [ ] | 4.3 | "Custom" → atur "Dari" dan "Sampai" lewat kalender | Angka hanya menjumlahkan transaksi dalam rentang |  |
| [ ] | 4.4 | Panah `<` / `>` dan ketuk label tanggal | Periode bergeser, angka ikut berubah |  |
| [ ] | 4.5 | Filter dompet, kategori pemasukan, kategori pengeluaran | Ringkasan dan batang kategori mengikuti filter; opsi "Semua" mengembalikan |  |
| [ ] | 4.6 | Pilih periode tanpa transaksi | EmptyState "Belum ada data untuk periode ini" |  |
| [ ] | 4.7 | "Ekspor CSV" | Berkas CSV terunduh/terbagikan, baris sesuai transaksi periode |  |
| [ ] | 4.8 | "Bagikan Laporan" | Dialog bagikan sistem muncul (tanpa pengiriman data ke cloud aplikasi) |  |

## 5. Reality Check

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 5.1 | Tab Realita | Teks "Jujur tanpa filter soal keuanganmu", kartu insight, 4 kartu "Jebakan Langganan", "Bunga Majemuk", "Realita Usia", "Biaya Rokok"; sesuai `04-realita.png` |  |
| [ ] | 5.2 | "Pilih Kategoriku Sendiri" | Berpindah ke Laporan dengan filter kategori pengeluaran terbuka |  |
| [ ] | 5.3 | Jebakan Langganan: isi biaya/langganan/durasi → "HITUNG" | Hasil muncul, angka sesuai rumus; uji batas `Rp 0`, 1 langganan, 1 tahun |  |
| [ ] | 5.4 | Bunga Majemuk: uji imbal hasil `0%` dan investasi `Rp 0` | Hasil tetap muncul, tanpa NaN / infinity / crash |  |
| [ ] | 5.5 | Realita Usia: geser slider usia & harapan hidup | Persentase berubah wajar, tidak melebihi batas |  |
| [ ] | 5.6 | Biaya Rokok: uji input desimal dan `0` bungkus | Hasil uang & umur hilang tampil, tanpa crash |  |
| [ ] | 5.7 | Tutup tiap sheet kalkulator via tombol close dan Back | Sheet tertutup, tetap di Realita |  |

## 6. Pengelolaan Keuangan

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 6.1 | Gear → "Pengelolaan Keuangan" | 7 item: Kelola Kategori, Kelola Dompet, Kelola Anggaran, Target Tabungan, Transaksi Rutin, Impor dari CSV, Sesuaikan Saldo; Back kembali ke Pengaturan |  |
| [ ] | 6.2 | Kelola Dompet → FAB `+` → isi nama, saldo awal, pilih **ikon kartu** + warna → Simpan | Dompet baru tampil dengan ikon kartu (bukan ikon dompet), warna sesuai |  |
| [ ] | 6.3 | "Transfer Antar Dompet": pilih asal & tujuan, nominal `25000`, catatan → "Transfer" | Kedua saldo berubah (`-25000` / `+25000`), toast transfer berhasil, transaksi transfer tidak mengubah arus kas |  |
| [ ] | 6.4 | Edit dompet (nama/ikon/warna/saldo) → Simpan; "Atur urutan" → panah `↑`/`↓` → "Selesai" | Perubahan tersimpan, urutan berubah, **tanpa ANR** |  |
| [ ] | 6.5 | Konfirmasi hapus dompet → "Hapus" / "Batal" | Batal mempertahankan dompet; Hapus menghapusnya dan transaksi terkait tetap ada (`ON DELETE SET NULL`) |  |
| [ ] | 6.6 | Kelola Kategori → pill "Pengeluaran"/"Pemasukan", tambah/edit (nama, ikon, warna), "Atur urutan", hapus | 6 pengeluaran + 5 pemasukan awal sesuai seed; perubahan tersimpan, tanpa ANR |  |
| [ ] | 6.7 | Kelola Anggaran → "Buat Anggaran": pilih kategori / "Pilih Semua" / "Hapus Semua", nominal `100000`, periode (Harian/Mingguan/Bulanan/Tahunan/Kustom + tanggal mulai/akhir) → Simpan | Anggaran tampil dengan progress `spent` sesuai pengeluaran kategori & rentang; Edit/Hapus berfungsi |  |
| [ ] | 6.8 | Target Tabungan → buat target (nama, nominal, preset `1 Juta`, setoran awal, tanggal, warna, catatan) → Simpan | Kartu hero menampilkan total setoran; filter "Semua"/"Aktif"/"Selesai" berfungsi |  |
| [ ] | 6.9 | "Tabung" pada target → isi `50000` → Simpan | Hero bertambah `Rp 50000`; "Hapus" dengan konfirmasi berfungsi |  |
| [ ] | 6.10 | Transaksi Rutin → buat (jenis, nominal, kategori, dompet, catatan, "Setiap" Hari/Minggu/Bulan/Tahun, "Mulai", "Tanpa tanggal berakhir"/"Atur", "Ingatkan dulu"/"Catat otomatis") → Simpan; lalu Edit | Tersimpan dan form Edit terisi; tanggal 31 jatuh ke akhir bulan pendek lalu kembali ke 31 |  |
| [ ] | 6.11 | "Sesuaikan Saldo" → pilih dompet, isi saldo aktual, catatan → "Simpan" | Saldo dompet dan Beranda sesuai angka baru; Back kembali ke menu |  |

## 7. Impor CSV, PIN, Biometrik, Cadangan & Hapus Data

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 7.1 | Pengelolaan Keuangan → "Impor dari CSV" dengan berkas uji (baris valid + nominal tidak valid) | Sheet "Pratinjau CSV": ringkasan jumlah baris dibaca/valid, Pemasukan/Pengeluaran, dan daftar baris bermasalah sebelum Simpan |  |
| [ ] | 7.2 | Tekan "Simpan" pada pratinjau CSV | Hanya baris valid tersimpan dalam satu transaksi DB; kategori tak dikenal jatuh ke "Lain-lain"; saldo berubah sesuai ringkasan |  |
| [ ] | 7.3 | Keamanan & Privasi | Teks "Semua data disimpan di perangkat ini…"; **tidak ada** Web, Akun, Pro, Telegram, atau fitur cloud; item PIN 6 Digit, Biometrik (bila tersedia), Ekspor/Pulihkan Cadangan, Hapus Data Lokal |  |
| [ ] | 7.4 | "PIN 6 Digit" → buat PIN 6 digit | Status berubah "Aktif", hash PHC Argon2id tersimpan di `settings` (bukan PIN polos) |  |
| [ ] | 7.5 | `am force-stop` + buka ulang → masukkan PIN salah 5 kali | Layar kunci penuh, pesan "Terlalu banyak percobaan salah", hitung mundur 30 detik; Back diabaikan |  |
| [ ] | 7.6 | Tunggu 30 detik → masukkan PIN benar | Aplikasi terbuka |  |
| [ ] | 7.7 | Ubah PIN / Nonaktifkan PIN | Status mengikuti; PIN lama tidak lagi membuka aplikasi |  |
| [ ] | 7.8 | "Biometrik" (hanya pada perangkat dengan sensor terdaftar) → aktifkan, kunci aplikasi, buka dengan sidik/biometrik | Berhasil membuka; pada emulator tanpa sensor (`Status: 7`) item tidak tampil |  |
| [ ] | 7.9 | "Ekspor Cadangan" → simpan lewat pemilih file | Berkas `.db` dibuat (bisa dibaca ulang), berisi seluruh data |  |
| [ ] | 7.10 | "Hapus Data Lokal" → "Hapus Semua" | Saldo `Rp 0`, PIN "Nonaktif", nama pengguna terhapus, onboarding muncul lagi |  |
| [ ] | 7.11 | "Pulihkan Cadangan" → pilih berkas dari 7.9 | Data, saldo, dan transaksi kembali seperti sebelum dihapus; aplikasi dibuka ulang meminta PIN bila aktif |  |
| [ ] | 7.12 | Pulihkan berkas bukan DB / DB versi salah | Ditolak dengan pesan, tidak merusak data saat ini |  |

## 8. Unduh Model & Catat dengan Suara

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 8.1 | Pastikan belum ada model (`files/stt/model/`, `files/ocr/`, `files/models/`) | Kartu "Model Suara belum terpasang" di form Manual, "Model OCR belum terpasang" di Scan Nota, "Model Asisten belum terpasang" di Asisten; **tidak ada** pilih file/direktori manual |  |
| [ ] | 8.2 | Tekan "Unduh Model Suara" (±190 MB) | Progres persen naik hingga 100%, kartu hilang, file `ggml-small-q5_1.bin` SHA-256 `ae85e4a9…1104bb` |  |
| [ ] | 8.3 | Form Manual → tahan baris "Isi dengan suara" ±3 detik | Gelembung "Coba ucapkan…" dengan 4 contoh bergilir tampil di atas tombol, form tetap terlihat, status "Mendengarkan…" |  |
| [ ] | 8.4 | Ucapkan "jual nasi bungkus lima belas ribu" lalu lepas | "Memproses suara…" → ±25 detik → form Manual terisi (Pemasukan, Penjualan, nominal, catatan, tanggal hari ini) untuk dikonfirmasi → "Simpan Transaksi" berhasil |  |
| [ ] | 8.5 | Tahan FAB mikrofon navbar ±4 detik lalu lepas | Rekam & isi form seperti 8.4 |  |
| [ ] | 8.6 | Tap cepat (<400 ms) pada FAB / baris suara | Rekam dibatalkan, toast "Tahan sedikit lebih lama", tidak mengirim audio |  |
| [ ] | 8.7 | Cabut izin mikrofon (`pm revoke`), tahan tombol suara | Kartu "Izin mikrofon ditolak" dengan "Buka Pengaturan", "Coba lagi", "Isi manual"; tombol "Buka Pengaturan" membuka pengaturan aplikasi; "Isi manual" mengembalikan form |  |
| [ ] | 8.8 | Beri izin lagi → tahan tombol suara | Tidak auto-mulai rekam, toast "Izin diberikan. Tahan mikrofon untuk bicara." |  |
| [ ] | 8.9 | Saat kartu status suara tampil, tekan Back | Kartu status tertutup, tetap di form |  |
| [ ] | 8.10 | Hapus/mindahkan file model suara lalu rekam | Kartu error umum "Berkas model belum lengkap…" **tanpa** menyebut nama/versi/path model; "Coba lagi" / "Isi manual" berfungsi |  |
| [ ] | 8.11 | Matikan Wi-Fi / aktifkan mode pesawat, ulangi 8.4 | Pengenalan tetap berjalan offline, tanpa `fatal`/`panicked` |  |

## 9. Scan Nota

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 9.1 | Tekan "Unduh Model OCR" (±33 MB) | Progres naik, keempat berkas (`det.onnx`, `rec.onnx`, `rec_dict.txt`, `libonnxruntime.so` 1.28.2) sesuai `checksums.sha256`, kartu hilang |  |
| [ ] | 9.2 | Form → "Scan Nota" | Layar "SCAN NOTA / Pilih sumber gambar untuk scan nota" dengan tombol "Kamera" dan "Galeri", catatan privasi; teks utuh pada 360dp & 390dp |  |
| [ ] | 9.3 | "Galeri" → pilih foto struk uji lalu "Done" (Photo Picker) | Setelah gambar dipilih muncul panel "Gambar diterima / Membaca nota… mohon tunggu" (loader berputar, tombol Kamera/Galeri & mode bawah nonaktif), lalu panel hijau "Nota selesai dibaca / Menyiapkan draf transaksi…" ±0,7 detik, baru form Manual terisi draf (nominal dari TOTAL, kategori, nama toko, tanggal) + toast "Nota terbaca… Periksa draf sebelum menyimpan."; label "Hapus Transaksi" belum tampil |  |
| [ ] | 9.4 | Edit catatan draf lalu "Simpan Transaksi" | Transaksi tersimpan dengan `source = ocr`, saldo berubah, toast tersimpan |  |
| [ ] | 9.5 | "Kamera" → ambil foto struk nyata | Foto diproses lewat `CaptureProvider` tanpa izin CAMERA, draf muncul, tanpa crash |  |
| [ ] | 9.6 | Pindahkan salah satu file model OCR → "Galeri" | Pesan "Gagal membaca nota…" + "Coba lagi" / "Isi manual", **tanpa** nama/path model yang bocor ke UI |  |
| [ ] | 9.7 | Pulihkan file model → "Coba lagi" | Error bersih, pemindaian bisa diulang |  |
| [ ] | 9.8 | Dari layar Scan tekan "Manual" / "Bicara" / Back | Overlay Scan tertutup, form Manual kembali; tahan Bicara menampilkan kartu "Mendengarkan…" di bawah header (tombol Back tidak tertutup) |  |
| [ ] | 9.9 | Ulangi 9.3 dalam mode pesawat | OCR tetap berjalan offline |  |
| [ ] | 9.10 | Pilih foto struk dengan label dan angka pada baris OCR terpisah (`TOTAL` lalu `184.800` di baris berikutnya) | Nominal terisi `Rp 184.800` (bukan Rp 0), kategori `Makan & Minum`, catatan `KEDAI NUSANTARA`, tanggal `20/11/2026`; toast "Nota terbaca: 184.800. Periksa draf sebelum menyimpan." |  |
| [ ] | 9.11 | Mulai scan → saat panel "Gambar diterima" tekan Back → segera Scan Nota → Galeri → pilih gambar lagi | Scanner tidak tertahan di "Gambar diterima"; gambar kedua diproses dan draf terisi; hasil scan pertama yang dibatalkan tidak menimpa draf |  |

## 10. Asisten

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 10.1 | Tekan "Unduh Model Asisten" (±1,1 GB) | Progres 0% → 100%, kartu hilang, status "Tersimpan di perangkat", file `qwen2.5-1.5b-instruct-q4_k_m.gguf` SHA-256 `6a1a2eb6…9407e` |  |
| [ ] | 10.2 | Cek seluruh UI Asisten & pesan error | **Tidak ada** nama keluarga/versi model, ekstensi `.gguf`, atau path berkas ("rahasia dapur") |  |
| [ ] | 10.3 | Ketik "Apa itu anggaran?" → kirim | Gelembung chat lebar penuh, jawaban mengalir, konteks keuangan dari Rust; tidak ada `fatal`/`panicked` |  |
| [ ] | 10.4 | Saat menjawab, tekan tombol berhenti (`close` oranye) | Stream berhenti, tombol kirim kembali tampil |  |
| [ ] | 10.5 | Ketuk 4 prompt cepat ("Roast pengeluaranmu", "Kasih semangat", "Tips hemat", "Cara investasi") | Masing-masing mengirim dan dijawab |  |
| [ ] | 10.6 | Tahan tombol mikrofon di bar input Asisten | Ucapan ditranskrip Offline menjadi prompt lalu dijawab |  |
| [ ] | 10.7 | Matikan Wi-Fi / mode pesawat, ulangi 10.3–10.5 | Semua tetap bekerja offline |  |
| [ ] | 10.8 | Ruang penyimpanan < ukuran model → tekan unduh | Toast "Ruang penyimpanan tidak cukup", tidak ada `.tmp` sisa |  |

## 11. Draf dari Notifikasi & Widget Arus Kas

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 11.1 | Pengaturan → "Draf dari Notifikasi" | Sakelar "Nonaktif secara default", 0 draf; teks privasi jelas; tombol "Akses Notifikasi Sistem" membuka pengaturan akses notifikasi Android |  |
| [ ] | 11.2 | Izinkan akses notifikasi untuk Caturo, aktifkan sakelar | Status "Aktif"; catatan: dengan sakelar mati, notifikasi tidak menghasilkan event/draf |  |
| [ ] | 11.3 | "Pilih Aplikasi Bank / E-Wallet" → pilih 1–2 aplikasi, lalu "Hapus" salah satu | Daftar "Aplikasi dipilih" sesuai; hanya paket terpilih yang dibaca |  |
| [ ] | 11.4 | Terima notifikasi transaksi dari aplikasi pilihan (atau hook uji) berisi nominal, merchant, arah | Kartu "Draf menunggu konfirmasi" muncul; draf **tidak** langsung tersimpan; notifikasi OTP/promo/tanpa nominal diabaikan; draf berulang tidak menduplikasi |  |
| [ ] | 11.5 | "Gunakan" pada draf | Form Manual terbuka terisi (nominal, arah, kategori, catatan) dan Pengaturan tertutup → "Simpan Transaksi" → transaksi tercatat, draf hilang |  |
| [ ] | 11.6 | "Abaikan" pada draf | Draf hilang, tidak ada transaksi baru |  |
| [ ] | 11.7 | Matikan sakelar | Draf lama terhapus |  |
| [ ] | 11.8 | Tambahkan widget "Arus Kas Hari Ini" di layar utama | Menampilkan tanggal hari ini, Pemasukan, Pengeluaran, Selisih sesuai DB |  |
| [ ] | 11.9 | Simpan/Hapus transaksi lalu cek widget | Widget langsung diperbarui; ketuk widget membuka aplikasi |  |

## 12. Privasi, Keamanan & Mode Pesawat (lintas fitur)

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 12.1 | Aktifkan mode pesawat (Wi-Fi mati), jalankan 3.4, 8.4, 9.3, 10.3, 11.5 | Semua berjalan offline; INTERNET hanya dipakai saat unduh model dari GitHub Release `models-v1` |  |
| [ ] | 12.2 | Periksa semua pesan error UI (suara, OCR, asisten, unduh, CSV, PIN) | Tidak ada nama model, nama berkas, path, token, atau data pengguna yang keluar/ketampil |  |
| [ ] | 12.3 | Periksa `logcat` selama seluruh sesi | 0 `fatal` / `panicked` / ANR; tidak ada log isi transaksi atau PIN |  |
| [ ] | 12.4 | `aapt2 dump permissions` pada APK final | Tetap hanya 5 izin; tidak ada analytics/iklan/cloud |  |

## 13. Rilis (Tahap 13)

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 13.1 | Build release dengan LTO + strip + keystore dari environment variable (`CARGO_APK_RELEASE_KEYSTORE`, kata sandi tidak di-commit), `debuggable=false` | Build sukses, APK ditandatangani dengan keystore rilis |  |
| [ ] | 13.2 | `aapt2 dump permissions`, `aapt2 dump badging`, `llvm-readelf -l`, ukuran APK, daftar lisensi crate & model | 5 izin, label `Caturo` + ikon launcher, `Align 0x4000`, ukuran terdokumentasi, lisensi tercatat |  |
| [ ] | 13.3 | Pasang APK rilis di HP fisik, ulangi ringkas 1.1, 3.4, 7.4–7.5, 8.4, 9.3, 10.3, 11.5, 12.1 | Semua lolos dalam mode pesawat, tanpa crash |  |

## 14. UX, Loading State & Motion (Tahap 15)

| ✓ | ID | Langkah | Hasil diharapkan | Catatan / Bug (jika gagal) |
|----|----|---------|------------------|----------------------------|
| [ ] | 14.1 | Asisten (model siap) → kirim "Apa itu anggaran?" | Sebelum token pertama muncul indikator 3 titik beranimasi + teks "Asisten sedang berpikir…"; input & tombol kirim nonaktif/tersembunyi, tombol berhenti (close oranye) tetap aktif; indikator hilang saat jawaban mulai mengalir; tekan tombol berhenti → stream berhenti dan tombol kirim kembali tampil |  |
| [ ] | 14.2 | Model belum terpasang / ruang cukup: tekan "Unduh Model …" dari kartu dan dari banner Asisten; lalu coba mode pesawat agar unduhan gagal | Tombol kartu berubah "Mengunduh…" (nonaktif) + bar progres halus + persen; banner Asisten menampilkan persen dan tombol 55% opasitas tidak bisa ditekan; tap berulang tidak memulai unduhan kedua (toast "Unduh model sedang berjalan"); saat gagal, kartu & banner menampilkan "Coba lagi" dan penjelasan tanpa nama model/path; "Coba lagi" memulai ulang unduhan |  |
| [ ] | 14.3 | Form Manual → tahan "Isi dengan suara" / FAB mikrofon ±3 detik lalu lepas | Saat menahan: ring Ripple + bar MicBars beranimasi + teks "Mendengarkan…"; saat dilepas: SweepLoader berputar + "Memproses suara…"; tombol Manual / Scan Nota / Bicara nonaktif selama memproses; selesai → hasil muncul dan kontrol aktif lagi; tap cepat (<400 ms) → toast "Tahan sedikit lebih lama" tanpa mengirim audio |  |
| [ ] | 14.4 | Form → Scan Nota → "Galeri" pilih foto (atau rusak model agar gagal) | Saat memproses: panel "Gambar diterima" + SweepLoader + "Membaca nota… mohon tunggu", tombol Kamera & Galeri serta mode bawah nonaktif, teks status lama disembunyikan; sukses → panel hijau centang "Nota selesai dibaca" + "Menyiapkan draf transaksi…" ±0,7 detik lalu form terisi; gagal → pesan "Gagal membaca nota" + "Coba lagi" / "Isi manual" aktif kembali; tekan Back saat memproses → overlay scan tertutup, form bersih, hasil OCR tidak menimpa/membuka form lagi, tidak crash |  |
| [ ] | 14.5 | Form transaksi valid → tap "Simpan Transaksi" dua kali cepat; lalu ulangi dengan nominal `0` | Tap pertama: tombol menyusut jadi pil lingkaran berisi loader (≥160 ms), sukses → berubah hijau dengan ikon centang ±650 ms → form tertutup, kembali ke Beranda + toast tersimpan; tidak ada transaksi ganda; nominal 0 → error, tombol kembali ke bentuk normal dan tidak macet di loading |  |
| [ ] | 14.6 | Beranda / Semua Transaksi → tap ikon tempat sampah pada transaksi; lalu tekan Back; ulangi dan pilih "Hapus" | Ikon tempat sampah bergoyang saat ditekan; dialog konfirmasi hapus muncul dengan fade (transaksi belum langsung terhapus); Back menutup dialog lebih dulu (bukan form/sheet); "Batal" mempertahankan transaksi; "Hapus" menghapus dan saldo langsung berubah |  |
| [ ] | 14.7 | Uji semua EmptyState + tombol aksinya (gunakan data kosong): Beranda, Semua Transaksi, Laporan periode kosong, Kelola Dompet kosong, Kelola Kategori kosong (kedua tab), Kelola Anggaran, Target Tabungan, Transaksi Rutin, Draf Notifikasi | Tiap EmptyState tampil di dalam kartu rapi dan tombol aksinya membuka form/sheet yang sesuai: "Catat Transaksi"/"Tambah Transaksi", "Buat Anggaran", "Buat Target Pertama", "Buat Transaksi Rutin", "Tambah Dompet" (sheet Tambah Dompet), "Tambah Kategori" (sheet Tambah Kategori), "Pilih Aplikasi"; pada sheet "Semua Transaksi" saat kosong hanya ada tombol aksi di EmptyState, dan saat ada transaksi tombol "Tambah Transaksi" tampil di bawah daftar; tautan "Atur urutan" hilang bila daftar dompet/kategori kosong; daftar kategori kosong di form menampilkan EmptyState "Tambah Kategori" yang membuka sheet Tambah Kategori |  |
| [ ] | 14.8 | Buka/tutup sheet Kategori, Dompet, Tanggal, dan semua bottom sheet lain; buka dialog nama pengguna | Sheet masuk dari bawah dengan pegas lembut (±250 ms) dan backdrop menggelap; saat ditutup (±150 ms) isi sheet tetap terlihat sampai animasi selesai (bukan bingkai kosong); backdrop/tap luar & tombol silang menutup sheet; membuka sheet Kategori/Dompet/Tanggal menutup keyboard; dialog nama muncul/hilang dengan fade tanpa tersangkut |  |
| [ ] | 14.9 | Amati mikro-animasi: pindah tab bottom nav, ubah saldo/transaksi, tekan ikon tempat sampah, ganti nominal; lalu tap ikon header Sinkronisasi & Kartu bisnis | Item nav yang dipilih melakukan hop halus (scale-y ±1,06); angka finansial berubah dengan fade halus; bar progres kartu model bergerak halus; ikon header Sinkronisasi & Kartu bisnis tetap statis dan hanya menampilkan toast "… — Segera hadir"; tidak ada animasi pada ikon status sistem yang tidak relevan |  |
| [ ] | 14.10 | `adb shell settings put global animator_duration_scale 0` → buka ulang aplikasi → uji 14.1, 14.3–14.6 (termasuk ThinkingDots, SweepLoader, MicBars, Ripple, tombol Simpan) | Semua loop berhenti/diam tanpa menguras CPU: tiga titik Asisten diam, SweepLoader diam, MicBars & Ripple diam, tombol Simpan langsung berbentuk lingkaran/centang tanpa animasi ukuran, nav tidak hop, sheet/dialog nyaris instan (fade 100 ms/instan); seluruh fungsi tetap berjalan normal; kembalikan `animator_duration_scale 1` setelah uji |  |
| [ ] | 14.11 | Saat aplikasi di depan, ubah `animator_duration_scale` ke `0`, tekan Home lalu buka lagi aplikasi (tanpa force-stop); lalu ubah ke `1` dan ulangi | Perubahan Reduced Motion terdeteksi saat aplikasi kembali ke depan (onResume) tanpa restart; animasi langsung mengikuti nilai baru |  |
| [ ] | 14.12 | Ulangi uji visual utama (14.1–14.9) pada lebar 360dp dan 390dp (HP fisik atau `wm size`/`wm density`), pantau `adb logcat -d -t 500` | Tidak ada teks terpotong/tumpang tindih di kartu EmptyState, tombol "Tambah Transaksi" sheet, banner/kartu model, maupun Asisten; logcat 0 `FATAL EXCEPTION`/`panicked`/ANR |  |
