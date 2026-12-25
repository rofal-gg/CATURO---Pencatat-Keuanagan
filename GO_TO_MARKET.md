# Caturo — Panduan Serius Publish & Go to Market

Dokumen ini adalah rencana kerja nyata untuk membawa Caturo dari build lokal ke aplikasi yang terdaftar secara hukum, siap rilis, dan bisa dipasarkan. Ditulis berdasarkan kondisi proyek per 23 Desember 2026. Bukan teori umum: setiap langkah memakai fakta konfigurasi repo ini.

---

## 0. Kondisi aktual (fakta, bukan asumsi)

| Item | Nilai saat ini | Catatan |
|---|---|---|
| Package | `id.caturo.tahap1a` | `crates/app/manifest/AndroidManifest.xml:3`, `crates/app/Cargo.toml:26` |
| Nama tampilan | `Caturo` | `android:label="Caturo"` |
| Ikon launcher | Adaptive icon + mipmap 48–192 px | `crates/app/res/mipmap-*`, `drawable/ic_launcher_foreground.xml` |
| minSdk / targetSdk | 28 / 36 | Android 9 ke atas |
| Izin | `RECORD_AUDIO`, `USE_BIOMETRIC`, `BIND_NOTIFICATION_LISTENER_SERVICE`, `INTERNET` | `INTERNET` **hanya** untuk unduh berkas model AI dari GitHub Release resmi `rofal-gg/CATURO---Pencatat-Keuanagan` lewat tombol di aplikasi |
| Penyimpanan & pemrosesan | Lokal di `filesDir` (SQLite + berkas model) | Tanpa akun, tanpa cloud, tanpa analytics, tanpa iklan |
| Align halaman 16 KB | Lolos (`Align 0x4000` / offset kelipatan 16384) | Diperiksa lewat `llvm-readelf -l` |
| UI | Bahasa Indonesia, identitas model disembunyikan | Sesuai keputusan "rahasia dapur" |
| Fitur utama | Beranda (saldo/dompet/transaksi), Catat Manual, Catat Suara, Scan Nota, Asisten chat, Laporan + CSV, Reality Check, Pengaturan (PIN/biometrik/cadangan), Draf Notifikasi, Widget Arus Kas | Semua pemrosesan AI berjalan offline di perangkat |
| Belum beres | **Tahap 13**: build release + keystore, `android:debuggable="false"`, daftar lisensi pustaka & model, uji penuh mode pesawat | `android:debuggable="true"` masih ada di manifest; versi belum ditetapkan (`version` di `crates/app/Cargo.toml` = `0.1.0`, `versionCode`/`versionName` di manifest kosong) |

Keputusan penting yang sudah diambil sebelumnya dan **tidak boleh dilanggar** (lihat `AGENTS.md`):
- INTERNET hanya untuk unduh model dari GitHub Release resmi; dilarang analytics, iklan, layanan cloud, dan pengiriman data pengguna keluar HP.
- Uang selalu `i64` Rupiah.
- Tidak ada tombol palsu; fitur belum jadi wajib disembunyikan atau berlabel "Segera hadir".
- Nama/keluarga model **tidak ditampilkan di UI** ("rahasia dapur").

---

## 1. Batasan hukum yang harus dipahami dulu

Ada **tiga lapis perlindungan yang berbeda**. Jangan campur aduk:

1. **Hak Cipta (DJKI)** — melindungi *karya orisinal*: kode sumber, struktur UI, teks/deskripsi, dan desain ikon sebagai karya seni. Timbul **otomatis** sejak karya diwujudkan (UU No. 28 Tahun 2014 Pasal 64 ayat 2). Pencatatan di DJKI **opsional**, tetapi menjadi **bukti awal kepemilikan** (Pasal 69 ayat 4). **Gratis (Rp0) sejak 30 November 2026** — Permenkum No. 26 Tahun 2026 menghapus PNBP untuk seluruh jenis ciptaan, termasuk Program Komputer (sebelumnya Rp200.000). Sumber resmi: <https://dgip.go.id/artikel/detail-artikel-berita/sah-djki-berlakukan-tarif-rp0-untuk-seluruh-pencatatan-ciptaan-dan-produk-hak-terkait?kategori=>.
2. **Merek (DJKI)** — melindungi **nama "Caturo" dan ikon** saat dipakai untuk membedakan usaha/aplikasi di pasaran. Ini **jalur terpisah dan berbayar**, bukan hak cipta (Pasal 65 UU Hak Cipta: logo yang dipakai sebagai merek tidak dicatat sebagai ciptaan). Perlu dicek dulu apakah "Caturo" sudah dipakai pihak lain.
3. **Lisensi pihak ketiga** — Slint, Rust crates, pustaka native, dan berkas model **tidak ikut menjadi milik kita** lewat sertifikat DJKI. Sertifikat hanya untuk karya orisinal Caturo. Kewajiban atribusi lisensi pihak ketiga tetap berlaku.

Pencatatan **bukan pengesahan isi/kualitas karya** (Pasal 72). Jadi sertifikat bukan "stempel resmi aplikasi aman/valid", melainkan bukti siapa pencipta dan kapan karyanya ada.

### Keputusan komersial yang wajib diambil sebelum rilis: lisensi Slint

`slint 1.19.1` berlisensi **GPL-3.0-only OR Slint Royalty-free 2.0 OR Slint Software 3.0** (terbaca di `Cargo.toml` crate di `~/.cargo/registry`, dan dikonfirmasi di <https://github.com/slint-ui/slint/blob/master/LICENSE.md>). Selama sumber aplikasi mau tetap tertutup ("rahasia dapur"), **jangan memilih GPL-3.0-only** — itu mewajibkan pembukaan source code saat distribusi.

Kabar baik: **Slint Royalty-free 2.0 GRATIS (Rp0)** untuk aplikasi mobile *proprietary* yang berjalan di ponsel pengguna (bukan sistem embedded), dengan satu kewajiban: **tampilkan atribusi Slint** — lewat widget `AboutSlint` di aplikasi **atau** badge Slint di halaman publik tempat biner aplikasi diunduh (<https://slint.dev/pricing>, <https://slint.dev/legal/license/>). Untuk menjaga UI tetap bersih tanpa menyebut detail "dapur", pasang badge Slint di halaman GitHub/unduhan atau halaman "Tentang Caturo". Lisensi berbayar (**Slint Software / Commercial**) **tidak diperlukan** selama Caturo tetap aplikasi ponsel umum dan atribusi dipenuhi.

---

## 1.1 Ringkasan biaya nyata (per 23 Desember 2026)

| Kebutuhan | Biaya resmi | Wajib? | Catatan |
|---|---|---|---|
| Hak Cipta DJKI (Program Komputer) | **Rp0** | Opsional (disarankan) | Permenkum 26/2026, berlaku sejak 30 Nov 2026 |
| Lisensi Slint Royalty-free 2.0 | **Rp0** | **Wajib** bila source tertutup | Cukup tampilkan atribusi Slint |
| Keystore rilis + build release | **Rp0** | Wajib | `keytool` ada di JDK 17 yang sudah terpasang |
| Hosting Kebijakan Privasi & halaman unduh | **Rp0** | Wajib | GitHub Pages / README publik |
| Distribusi APK via GitHub Release | **Rp0** | Opsional | Repo publik sudah ada |
| **Google Play Console** | **USD 25 Sekali** (~Rp 400 ribu, mengikuti kurs) | Hanya bila masuk Play Store | Biaya pendaftaran akun developer |
| **Merek DJKI "Caturo"** (opsional) | **Rp500.000/kelas** (UMK) atau **Rp2.800.000/kelas** (Umum) | Opsional | PP 30/2026; 1 kelas (kelas 9) cukup untuk perangkat lunak |
| Jasa konsultan HKI / kuasa | Variabel (jika dipakai) | Tidak wajib | Bisa mengajukan mandiri online |

**Total minimum untuk rilis & perlindungan hukum: Rp0** (DJKI Hak Cipta + Slint + GitHub Release). **Bila mau di Google Play: ±Rp 400 ribu sekali** (USD 25). **Bila sekalian mendaftarkan merek "Caturo": tambah Rp 500 ribu (UMK) atau Rp 2,8 juta (Umum) per kelas.** Tidak ada biaya berulang bulanan.

---

## 2. Fase 1 — Pengajuan Hak Cipta DJKI (bisa saya bantu siapkan berkasnya)

Biaya: **Rp0**. Waktu pemeriksaan: **maksimal 3 hari** sejak permohonan diterima (Pasal 43 Permenkum 26/2026); bila ada kekurangan, diberi waktu **maksimal 7 hari** untuk melengkapi. Hasil: **Surat Pencatatan Ciptaan**.

### 2.1 Langkah di e-HakCipta

1. Buka <https://hakcipta.dgip.go.id> → buat akun pemohon (pakai KTP & email aktif yang kamu pegang sendiri).
2. Menu **Hak Cipta** → **Permohonan Baru**.
3. Pilih jenis ciptaan **Program Komputer**.
4. Isi formulir memakai draf di bagian 2.2.
5. Unggah dokumen:
   - KTP pencipta dan pemegang hak cipta;
   - **Pernyataan kepemilikan ciptaan** (bila pencipta = pemegang hak, cukup pernyataan sendiri; bila ada pihak lain, sertakan surat pengalihan hak);
   - **Contoh ciptaan / uraian**: deskripsi fungsi + cuplikan *source code* inti dan/atau screenshot tampilan. **Jangan unggah seluruh repo atau berkas konfigurasi sensitif** — cukup potongan yang membuktikan orisinalitas, mis. potongan `crates/core/src/money.rs` dan `crates/app/ui/theme.slint`, plus 3–5 screenshot UI.
6. Ajukan, pantau status, dan unduh Surat Pencatatan setelah terbit.

> Saya **tidak bisa** membuat akun, menandatangani, atau mengunggah atas namamu (butuh KTP, email, dan persetujuan hukumu). Yang bisa saya kerjakan: menyiapkan seluruh teks isian, pernyataan kepemilikan, deskripsi fungsi, dan memilih cuplikan kode yang aman diunggah — tinggal *copy-paste*.

### 2.2 Draf isian siap pakai (sesuaikan bagian `[...]`)

- **Judul ciptaan**: `Caturo — Aplikasi Pencatat Keuangan Offline untuk Android`
- **Jenis ciptaan**: Program Komputer
- **Pencipta**: `[Nama lengkap sesuai KTP]`
- **Pemegang Hak Cipta**: `[Nama lengkap / nama badan usaha, sesuai KTP/Akta]`
- **Tanggal dan tempat pertama kali diumumkan/dipakai**: `[Tanggal rilis pertama, mis. 23 Desember 2026]`, `[Kota]`, `[media: perangkat Android / GitHub Release]`
- **Uraian ciptaan (siap tempel)**:

> Caturo adalah aplikasi Android untuk mencatat dan mengelola keuangan pribadi maupun usaha mikro yang berjalan sepenuhnya offline di perangkat pengguna. Aplikasi menyediakan: (1) ringkasan total saldo, arus kas pemasukan/pengeluaran, dan daftar dompet yang dihitung dari transaksi tersimpan dalam basis data SQLite lokal; (2) pencatatan transaksi manual dengan pemilihan kategori, dompet, nominal Rupiah, catatan, dan tanggal, serta sunting dan hapus; (3) pencatatan transaksi melalui perintah suara yang diproses lokal menjadi draf yang dikonfirmasi pengguna; (4) pemindaian nota dari kamera atau galeri yang menghasilkan draf transaksi yang dapat diedit; (5) asisten tanya-jawab keuangan dengan konteks ringkasan keuangan yang disusun di perangkat; (6) laporan keuangan per periode Harian, Mingguan, Bulanan, dan Kustom beserta filter dompet/kategori, grafik arus kas, dan ekspor/impor CSV; (7) kalkulator Reality Check (langganan, bunga majemuk, usia, biaya rokok); (8) pengelolaan anggaran, target tabungan, transaksi rutin, transfer antar dompet, dan penyesuaian saldo; (9) pengamanan PIN 6 digit dengan Argon2id, biometrik, ekspor/pulihkan cadangan, dan hapus data lokal; (10) draf transaksi dari notifikasi aplikasi pilihan pengguna dan widget arus kas hari ini. Seluruh pemrosesan data pengguna terjadi di dalam ponsel; satu-satunya akses jaringan adalah pengunduhan berkas model kecerdasan buatan dari repositori rilis resmi proyek ini atas permintaan tombol di aplikasi. Aplikasi tidak memuat iklan, analitik, akun pengguna, maupun layanan awan.

- **Pernyataan kepemilikan (siap tempel)**:

> Saya yang bertanda tangan di bawah ini menyatakan bahwa karya berjudul "Caturo — Aplikasi Pencatat Keuangan Offline untuk Android" adalah hasil ciptaan saya sendiri, tidak menjiplak karya pihak lain, dan tidak melanggar hak cipta pihak ketiga. Karya ini menggunakan pustaka dan model pihak ketiga di bawah lisensi masing-masing yang tidak termasuk dalam klaim kepemilikan atas karya orisinal ini. Hak ekonomi atas karya orisinal ini saya pegang sendiri / dialihkan kepada `[pemegang hak]`.

### 2.3 Setelah sertifikat terbit

- Simpan PDF Surat Pencatatan + bukti tanggal pengajuan di luar repo publik (atau di folder privat yang tidak di-commit bila mengandung data pribadi).
- Nomor pencatatan **boleh** ditampilkan di halaman "Tentang Caturo" bila kamu mau, tetapi **jangan menulis "Terdaftar DJKI" sebelum surat benar-benar terbit**.
- Cek merek "Caturo" di <https://merek.dgip.go.id> sebelum investasi branding besar. Bila ingin nama/ikon dilindungi sebagai merek, ajukan permohonan Merek terpisah (berbayar, kelas 9 / perangkat lunak).

---

## 3. Fase 2 — Kepatuhan lisensi pustaka & model (Tahap 13)

Buat daftar atribusi yang **tidak ditampilkan di UI aplikasi** (menjaga "rahasia dapur"), tetapi tersedia untuk kewajiban hukum dan pemeriksaan toko aplikasi — mis. berkas `NOTICE.md` internal atau lampiran kebijakan privasi bila diwajibkan. Berdasarkan metadata crate yang terpasang:

| Komponen | Lisensi (dari metadata resmi) |
|---|---|
| Slint 1.19.1 | GPL-3.0-only **ATAU** Slint Royalty-free 2.0 (gratis, wajib atribusi) **ATAU** Slint Software 3.0 (berbayar) → **pilih Royalty-free 2.0** untuk source tertutup |
| whisper-rs 0.16.0 | Unlicense |
| llama-cpp-2 0.1.161 | MIT OR Apache-2.0 |
| oar-ocr 0.11.2 | Apache-2.0 |
| ort 2.0.0-rc.15 | MIT OR Apache-2.0 |
| rusqlite 0.44.0 | MIT |
| argon2 0.6.0 | MIT OR Apache-2.0 |
| chrono 0.4.46 | MIT OR Apache-2.0 |
| jni 0.21.1 | MIT / Apache-2.0 |
| Font DM Sans | OFL (`crates/app/ui/fonts/OFL.txt`) |
| Berkas model AI | Cek lisensi tiap berkas di repositori sumber resminya sebelum didistribusikan; jangan mengklaim kepemilikan atas model pihak ketiga |

Untuk rilis penuh, hasilkan juga daftar lengkap otomatis dari `cargo metadata` dan simpan bersama artefak rilis internal. Pastikan `design-ref/` tetap hanya dibaca (kode React tidak masuk APK).

---

## 4. Fase 3 — Release engineering (Tahap 13)

1. **Keystore rilis** — buat sekali, simpan di luar repo (mis. `~/.android/caturo-release.keystore`), **jangan pernah commit**. `cargo-apk2 1.6.0` mendukung `CARGO_APK_RELEASE_KEYSTORE` dan `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` (lihat README crate). Bila nanti pakai Google Play App Signing, simpan juga upload keystore dengan aman karena tidak bisa diganti tanpa mengganti ID aplikasi.
2. **Matikan debug**: di `crates/app/manifest/AndroidManifest.xml`, ubah `android:debuggable="true"` menjadi `false` untuk rilis. Isi `android:versionCode` dan `android:versionName` (atau lewat konfigurasi metadata Android yang sesuai), mis. `1` / `1.0.0`.
3. **Profil rilis**: aktifkan `lto = true`, `strip = "symbols"`, `opt-level = "z"`/`"s"` pada `[profile.release]` di `Cargo.toml` workspace, dan `strip = "strip"` pada `[package.metadata.android]` bila simbol masih tertinggal.
4. **Build & verifikasi** (perintah memakai opsi yang benar-benar ada di `cargo-apk2 1.6.0`):
   ```bash
   export ANDROID_NDK_ROOT=$NDK_HOME
   export CARGO_APK_RELEASE_KEYSTORE="$HOME/.android/caturo-release.keystore"
   export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="..."   # dari environment, jangan di-commit
   cargo apk2 build -p app --target aarch64-linux-android --release
   "$ANDROID_HOME/build-tools/36.0.0/aapt2" dump permissions target/release/apk/caturo-tahap1a.apk
   "$ANDROID_HOME/ndk/30.0.16248370/toolchains/llvm/prebuilt/darwin-x86_64/bin/llvm-readelf" -l <path>/libapp.so
   shasum -a 256 target/release/apk/caturo-tahap1a.apk
   ```
    Kriteria lolos: hanya 5 izin yang diizinkan (`RECORD_AUDIO`, `USE_BIOMETRIC`, `BIND_NOTIFICATION_LISTENER_SERVICE`, `POST_NOTIFICATIONS`, `INTERNET`); segmen LOAD `Align 0x4000`; ukuran APK masuk akal; `logcat` tanpa `fatal`/`panicked`.
5. **Uji penuh mode pesawat** (kriteria Tahap 13): pasang APK rilis, unduh ketiga model lewat tombol di aplikasi saat online, lalu aktifkan mode pesawat dan uji berurutan: tanya Asisten, tahan mikrofon untuk bicara, pindai nota, catat manual, edit/hapus, force-stop lalu buka ulang (persistensi), PIN/biometrik, ekspor/pulihkan cadangan, widget, draf notifikasi.
6. **Uji perangkat nyata** selain emulator: HP fisik Android 9+ dengan ruang kosong cukup (±1,5 GB untuk ketiga model), dan perangkat dengan halaman 16 KB bila tersedia.

---

## 5. Fase 4 — Kebijakan privasi & Data Safety

Karena Caturo memproses data keuangan pribadi, dokumen ini wajib ada sebelum publikasi:

- **Kebijakan Privasi** (bisa di-host di GitHub Pages/Repo publik atau halaman sederhana; harus bisa diakses lewat URL publik untuk Play Console): jelaskan dengan bahasa Indonesia yang jelas:
  - semua data transaksi, catatan, PIN, dan hasil suara/OCR **disimpan hanya di perangkat**, tidak pernah dikirim ke server kami;
  - izin mikrofon dipakai untuk merekam suara yang langsung diproses offline;
  - izin notifikasi (opsional, nonaktif default) hanya membaca isi notifikasi dari aplikasi yang **kamu pilih sendiri**, dan hanya untuk membuat draf;
  - izin INTERNET **hanya** untuk mengunduh berkas model AI dari GitHub Release resmi proyek ini saat tombol unduh ditekan;
  - tidak ada iklan, pelacak, analitik, akun, atau layanan awan;
  - pengguna bisa menghapus seluruh data lewat "Hapus Data Lokal" di Pengaturan.
- **Form Data Safety di Google Play Console**: *Data collected = None*, *Data shared = None*, *Security practices = Data encrypted at rest (SQLite lokal, tidak dienkripsi khusus kecuali ditambahkan)* — isi jujur sesuai implementasi; nyatakan bahwa tidak ada pengumpulan data oleh pengembang.
- **Kontak dukungan**: siapkan email resmi (bukan alamat pribadi yang tidak dipantau) untuk keperluan Play Console dan dukungan pengguna.

---

## 6. Fase 5 — Publikasi

### Opsi A — Google Play Store (rekomendasi untuk pasar Indonesia)

1. Daftar akun **Google Play Console** (biaya pendaftaran satu kali USD 25) + identitas penulis/developer yang valid.
2. Buat aplikasi baru dengan package `id.caturo.tahap1a`. **Package tidak bisa diganti setelah rilis** — pastikan sudah final.
3. Isi: judul `Caturo — Pencatat Keuangan`, deskripsi pendek (≤80 karakter), deskripsi lengkap (tanpa menyebut nama model), kategori *Finance*, kontak dukungan, URL Kebijakan Privasi.
4. Aset grafis: ikon 512×512 (bisa diekspor dari `design-ref/public/brand/caturo-app-icon-1024.png`), *feature graphic* 1024×500, 2–8 screenshot ponsel dari hasil build rilis (Beranda, Catat Manual, Laporan, Asisten, Reality Check), opsional video promosi.
5. Kuesioner konten (content rating), kuesioner Data Safety, pernyataan *target API level*, dan deklarasi **tidak ada iklan / tidak ada in-app purchase** bila memang belum ada.
6. Uji rilis bertahap: **Internal testing** (uji sendiri + few tester) → **Closed testing** (minimal sesuai persyaratan akun developer baru) → **Production** dengan *staged rollout* 10% → 50% → 100%.
7. Aktifkan **App Signing by Google Play** bila memungkinkan; simpan kunci unggahan dengan aman.

### Opsi B — Distribusi langsung (GitHub Release)

Cocok sebagai kanal paralel / untuk pengguna yang tidak punya Play Store:
- Terbitkan APK rilis bertanda tangan + `checksums.sha256` di GitHub Release resmi yang sama dengan host model (`models-v1` terpisah dari rilis aplikasi).
- Cantumkan versi, changelog, ukuran APK, izin, dan tautan Kebijakan Privasi.
- Perlu diingat: Android memblokir install APK dari sumber tidak dikenal secara default; berikan panduan singkat.

### Opsi C — F-Droid

Hanya layak bila seluruh dependensi memenuhi syarat *free/libre open source*. **Slint Royalty-free 2.0 dan model berlisensi terbatas kemungkinan tidak memenuhi syarat F-Droid** — jangan jadikan target utama sebelum memperoleh kepastian hukum.

---

## 7. Fase 6 — Go to market & pasca-rilis

**Positioning (jujur, tanpa klaim berlebih):** "Caturo — pencatat keuangan offline untuk usaha kecil dan pribadi. Data tetap di HP, tidak butuh akun, tidak ada iklan, bisa bicara dan scan nota tanpa internet setelah model diunduh."

**Kanal yang masuk akal untuk Indonesia:**
- Komunitas UMKM, grup Telegram/Discord keuangan & produktivitas, forum Android Indonesia;
- Konten demo pendek (Reels/TikTok/YouTube Shorts) menampilkan alur "tahan mikrofon → draf transaksi" dan "scan nota → draf", soroti mode pesawat;
- Halaman proyek GitHub + README yang menjelaskan privasi dan cara unduh model;
- Umpan balik terstruktur: formulir masukan/email dukungan, bukan analitik otomatis (sesuai Aturan #4).

**Yang dilarang (Aturan #4):** analytics SDK, iklan, layanan cloud, pengiriman data pengguna keluar HP, dan menyebut nama model di UI/teks publik bila masih dijaga sebagai "rahasia dapur".

**Ritme rilis:** versionCode naik tiap APK; simpan changelog; sebelum tiap rilis ulang jalankan ulang `verifikasi-tahap` + uji mode pesawat + cek izin `aapt2` + keselarasan 16 KB.

---

## 8. Checklist ringkas (cetak / centang)

- [ ] Pilih Slint Royalty-free 2.0 (bukan GPL) dan pasang atribusi Slint di halaman unduhan / "Tentang Caturo"
- [ ] Cek ketersediaan merek "Caturo" di `merek.dgip.go.id`
- [ ] Siapkan KTP + pernyataan kepemilikan + deskripsi + cuplikan kode aman
- [ ] Ajukan Hak Cipta "Program Komputer" di `hakcipta.dgip.go.id` (Rp0) → tunggu Surat Pencatatan ≤3 hari
- [ ] Buat keystore rilis di luar repo; kata sandi hanya dari environment variable
- [ ] `android:debuggable="false"`, isi `versionCode`/`versionName`, aktifkan LTO + strip
- [ ] Build `--release`, verifikasi 5 izin + `Align 0x4000` + SHA-256
- [ ] Uji penuh mode pesawat di HP fisik + persistensi + PIN + cadangan + widget
- [ ] Tulis Kebijakan Privasi & siapkan email dukungan
- [ ] Siapkan aset Play Console (ikon 512, feature graphic 1024×500, screenshot)
- [ ] Internal testing → Closed testing → Production (staged rollout)
- [ ] Terbitkan also APK + checksums di GitHub Release (opsional paralel)
- [ ] Update halaman "Tentang Caturo" dengan `© 2026 Caturo. Seluruh hak cipta dilindungi.` (dan nomor DJKI hanya setelah surat terbit)
