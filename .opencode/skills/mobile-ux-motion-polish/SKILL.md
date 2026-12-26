---
name: mobile-ux-motion-polish
description: Mengaudit celah UI/UX mendetail (loading, empty, error, feedback, pencegahan kesalahan) dan menerapkan mikro-animasi Slint yang ringan, responsif, serta mendukung Reduced Motion pada aplikasi Caturo (Android, Rust, Slint, offline). Muat setiap kali mengaudit atau memoles interaksi dan animasi UI.
---

# Audit UX & Poles Motion — Caturo

Bertindak sebagai Senior Mobile UX & Motion Engineer untuk **Caturo**. Auditi dulu, baru beri animasi. Animasi wajib memberi umpan balik yang jelas, tidak mengganggu alur, dan tetap ringan di HP RAM 4GB.

## Konteks tetap Caturo (jangan dilanggar)
- Stack: Rust + **Slint 1.19.1** (`backend-android-activity-06`), bukan React/CSS/View XML. UI ada di `crates/app/ui/`: `theme.slint` (global `Theme` dan `Motion`), `components.slint`, `app.slint` (`MainWindow`). Controller di `crates/app/src/lib.rs`, Java di `crates/app/java/id/caturo/tahap1a/`.
- Bahasa UI **Indonesia**; identifier kode **Inggris**. Uang `i64` Rupiah, tampilan `Rp 1.250.000`, dilarang `f32`/`f64` untuk saldo/transaksi.
- Semua ukuran UI dikalikan `root.scale` (`clamp(width / 390px, 0.85, 1.15)`); warna diambil dari `Theme`, jangan hex di layar.
- Dilarang tombol palsu (fitur belum ada → sembunyikan atau "Segera hadir"). INTERNET **hanya** untuk unduh model AI dari GitHub Release; tanpa analytics/iklan/cloud.
- Izin Android saat ini tepat 5: `RECORD_AUDIO`, `USE_BIOMETRIC`, `BIND_NOTIFICATION_LISTENER_SERVICE`, `POST_NOTIFICATIONS`, `INTERNET`.
- Kerjakan **satu tahap per permintaan**; baca `PROGRESS.md` di awal, catat di akhir. Muat juga `ui-desain-slint`, `verifikasi-tahap`, dan `remote-macos-build` bila relevan.

---

## Bagian 1 — Audit UX Wajib (per layar / per alur)

Periksa 4 dimensi ini **sebelum** menambah animasi:

1. **Kelengkapan UI State**
   - **Loading:** indikator jelas saat asisten berpikir, merekam suara, mengetik/transkrip whisper, memindai nota (OCR), memproses notifikasi, memuat/menyimpan DB, dan mengunduh model. Teksnya harus menyebut apa yang sedang terjadi (mis. "Asisten sedang berpikir…", "Memproses suara…", "Membaca nota…", "Mengunduh model…").
   - **Empty:** daftar kosong menampilkan `EmptyState` + pesan penjelas **dan tombol aksi tambah data**, bukan layar kosong.
   - **Error:** pesan ramah Bahasa Indonesia + opsi "Coba lagi" / "Isi manual". Pesan error model/berkas **tidak boleh membocorkan nama, versi, atau path model** (gunakan `safe_model_detail` di `crates/app/src/lib.rs`).
   - **Feedback:** setiap simpan, edit, hapus, salin, dan unduh memberi konfirmasi visual langsung (toast `show-notice`, perubahan angka, ikon centang).
2. **Pencegahan Kesalahan**
   - Nonaktifkan tombol submit/kirim/unduh (`enabled = false` atau `TouchArea` tidak merespons) saat proses berjalan → cegah *double-tap* / transaksi ganda / unduhan ganda. Guard Rust yang sudah ada: `voice_running`, `scan_running`, `model_download_running`, `llm_running`.
   - Wajibkan konfirmasi pada aksi hapus data (transaksi, "Hapus Data Lokal"), dan pastikan tombol hapus tidak aktif saat proses lain berjalan.
3. **Navigasi & Keyboard**
   - Keyboard tidak boleh menutupi tombol "Simpan" (dialog tengah sudah dipakai untuk field nama; pertahankan pola ini).
   - Tombol Back aman saat proses berjalan: tutup overlay/status lebih dulu, atau batalkan proses dengan aman (jangan membiarkan form tertutup lalu hasil OCR/STT membukanya kembali — pola `close_form_modes` / `scan_discard` / `voice_discard`).
4. **UX Writing**
   - Seluruh teks Indonesia, natural, konsisten (lihat `design-ref/src/App.tsx` untuk kosakata rujukan). Hindari istilah teknis ("OCR", "GGUF", "whisper") di teks yang tampil ke pengguna.

### Status implementasi di codebase Caturo (Tahap 15)
Tabel ini adalah **laporan temuan + bukti implementasi** yang sudah ada di working tree. Saat mengaudit ulang, pakai tabel ini sebagai baseline dan cari celah baru, bukan mengulang yang sudah diterapkan.

| Lokasi (file:baris) | Masalah UX / Komponen Statis | Solusi UX & Animasi yang Diterapkan |
|---|---|---|
| `app.slint:1449–1720` (`AssistantChatView`, `assistant-busy`) | Saat AI menjawab hanya ada **3 titik statis**; tidak ada teks "sedang berpikir", tidak ada gerakan | `ThinkingDots` (`components.slint:753`) + label "Asisten sedang berpikir…" (`app.slint:1614`); input & tombol kirim nonaktif (`app.slint:1642–1704`), tombol "Berhenti" tetap aktif (`app.slint:1709`) |
| `app.slint:434–490` (`VoiceHoldRow`), `3803–3958` (`voice-stage`) | Indikator "Mendengarkan..." / "Memproses suara..." statis; FAB tidak berdenyut saat tahan | `Ripple` + `MicBars` saat `voice-listening` (`app.slint:3890–3908`); `SweepLoader` saat `voice-busy`/`scan-busy`; teks status jelas |
| `app.slint:3961–4115` (`scan-active`, `scan-status`, `scan-failed`, `scan-busy`) | Pemindaian nota tanpa loader khusus | `SweepLoader` + "Membaca nota…"; tombol Kamera/Galeri nonaktif saat `scan_running`; error + "Coba lagi"/"Isi manual"; guard `scan_running`/`scan_discard` |
| `app.slint:1397–1447` (`ModelDownloadCard`) | Progress persen ada, tapi tombol/bar tidak beranimasi halus | Bar `animate width` 180ms (`app.slint:1431`), tombol nonaktif saat unduh, `model-download-failed` + pesan ramah lewat `safe_model_detail` |
| `components.slint:905–967` (`MorphSaveButton`), `app.slint:3704–3730`, `lib.rs:1626–1647` | Tombol "Simpan Transaksi" langsung berubah tanpa transisi; sebelumnya form langsung ditutup sehingga loading/centang tidak terlihat | `save-start-timer` 160ms menampilkan state `busy` (menyusut jadi lingkaran 48px + `SweepLoader`), lalu `save-feedback-tick` menampilkan centang hijau 650ms sebelum `close-form()`; cegah double-tap lewat `enabled` + guard Rust |
| `components.slint:695–751` (`EmptyState`) | Hanya ikon + judul + deskripsi, **tanpa tombol aksi tambah data** | Properti `action-text` + `callback action()` + tombol primary di bawah deskripsi; dipakai di Beranda, Laporan, Manage, Inbox |
| `app.slint:6351–6392` (`delete-confirm-open`) | Hapus transaksi langsung tanpa konfirmasi | `DialogFrame` konfirmasi hapus + `confirm_delete_transaction` (`lib.rs`), tombol Hapus nonaktif saat proses lain |
| `app.slint` angka Beranda/Laporan (`amount-pulse`, `balance-text`, `income-text`, `expense-text`, `report-*-text`) | Angka berubah seketika saat transaksi baru | `fade`/`scale` halus pada perubahan (`app.slint:2568, 2637, 2683`; lihat batas odometer di Bagian 2) |
| `app.slint:2150–2158` (`category/wallet/date-sheet-open`) | Keyboard tetap terbuka saat sheet dibuka sehingga daftar bawah tertutup | Fokus dipindah ke `back-scope` saat sheet dibuka (keyboard tertutup, sheet tampil penuh) |
| `TxRowView` (`components.slint:227`), `recent-transactions`, `all-transactions` | Baris muncul seketika, tidak ada stagger / pergeseran halus | Belum ada stagger baris (tidak dipaksakan); umpan balik yang ada: ikon Trash miring saat ditekan dan angka Beranda/Laporan fade/scale halus |
| `NavItem` (`components.slint:633`), ikon `Trash`/`Search` | Ikon navigasi & aksi kaku | `Hop` ringan pada tab aktif (`components.slint:661`), `Trash` miring (`components.slint:329`), `Search` putar halus (`app.slint:548`) |
| `SheetFrame` / `DialogFrame` (`components.slint:850–903`), semua `*-sheet-open` | Muncul/hilang seketika; konten sempat hilang saat animasi keluar | Masuk ~250ms `spring(0.2)`, keluar ~150ms `ease-in`; konten `visible: root.open || root.opacity > 0` agar tetap terlihat selama keluar; Reduced Motion → fade 100ms / instan |

---

## Bagian 2 — Sistem Motion Caturo (Slint 1.19.1)

### Fakta API Slint 1.19.1 (terverifikasi di `~/.cargo/registry`, jangan mengarang)
- `animate <properti> { duration: 250ms; easing: ease-out; }` dideklarasikan **di elemen yang propertinya berubah**.
- **Gunakan `states [ nama when kondisi: { ... in { animate ... } out { animate ... } } ]`**. Blok `transitions [ ... ]` **sudah tidak didukung** di 1.19 → kompilasi error. `animate *` maksimal satu per state per arah (`in`/`out`).
- Easing tersedia: `linear`, `ease-in`, `ease-out`, `ease-in-out`, `ease-out-quad`, `ease-out-quart`, `ease-out-expo`, `ease-out-back`, **`spring(<bounce>)`** (argumen angka tunggal −1..1; pakai `spring(0.2)` untuk pegas *low bounce*), dan `cubic-bezier(a, b, c, d)`. **Hindari** `ease-out-back` besar, `ease-in-out-back`, dan `*-bounce`/`*-elastic` pada Caturo (pantulan berlebihan).
- `animation-tick()` mengembalikan `duration` yang terus berjalan selama ada animasi aktif dan otomatis menjaga driver tetap hidup → dasar loader berulang (`DotsWave`, `Sweep`, `MicBars`).
- Properti GPU-friendly: `opacity`, `transform-rotation`, `transform-scale-x`, `transform-scale-y`, `transform-origin`, `x`/`y` pada elemen overlay. **Jangan** menganimasikan `width`/`height` pada daftar panjang (memicu re-layout).
- Gotcha Slint: properti yang tidak di-bind bersifat konstan; `x`/`y` eksplisit **di dalam layout** menimpa posisi hitungan layout. Maka animasi posisi/rotasi/skala dilakukan pada **overlay/child dengan koordinat eksplisit** atau lewat `transform-*`, bukan pada item di dalam `VerticalLayout`/`HorizontalLayout`.

### Token & Reduced Motion

Global `Motion` **sudah ada** di `crates/app/ui/theme.slint`:

```slint
export global Motion {
    in-out property <bool> reduced-motion: false;
    out property <duration> enter: root.reduced-motion ? 100ms : 250ms;
    out property <duration> exit: root.reduced-motion ? 100ms : 150ms;
    out property <duration> fade: 100ms;
    out property <duration> subtle: root.reduced-motion ? 0ms : 180ms;
}
```

Easing pegas dipakai inline sebagai `spring(0.2)` pada blok `states`, bukan properti `Motion`. Deteksi pengaturan sistem Android **sudah terpasang**: `MainActivity.reducedMotion()` membaca `Settings.Global.ANIMATOR_DURATION_SCALE` (API 17+, minSdk Caturo = 28), dipanggil dari JNI `onMotionPreferenceChanged` di `crates/app/src/lib.rs` saat `run()` dan `MainActivity.onResume()`:

```java
// MainActivity.java
public static boolean reducedMotion() {
    if (instance == null) { return false; }
    try {
        float scale = Settings.Global.getFloat(
            instance.getContentResolver(), Settings.Global.ANIMATOR_DURATION_SCALE);
        return scale == 0.0f;
    } catch (Settings.SettingNotFoundException error) {
        return false;
    }
}
```

Bila mengubah implementasi ini, pertahankan kontrak: `window.global::<Motion>().set_reduced_motion(reduced)` pada awal `run()` dan setiap `onResume()`.

**Aturan Reduced Motion (wajib):** bila `Motion.reduced-motion == true`, semua gerakan skala/posisi/putar/stagger/rolling diganti **fade 100ms** atau pembaruan instan, dan **semua ekspresi berbasis `animation-tick()` dibekukan** (titik tetap diam, loader memakai teks/progres statis). Jangan pernah membiarkan loop berjalan saat animasi sistem dimatikan.

### Kurasi 56 animasi → yang relevan untuk Caturo
Tidak perlu semua. Terapkan hanya yang memberi umpan balik nyata:

| Kategori | Dipakai di Caturo | Tidak dipakai (tidak relevan / dilarang memaksa) |
|---|---|---|
| Loaders | **Sweep** (OCR/STT), **Wave** (asisten berpikir), **Spinner/Dash** (unduh model bila tanpa persen) | Chase, Orbit, Split, Trail, Spark (tumpang tindih dengan Wave/Sweep) |
| Dots | **Wave**, **Fade** (titik "sedang berpikir"), **Steps** (progres unduh bertahap) | Merge, Trip, Shuffle, Switch, Scale (berlebih untuk indikator teks) |
| Pulses | **Ripple** (tahan mikrofon), **Halo** (FAB saat merekam), **Pulse** (status pengingat aktif) | Bloom, Hollow, Zoom, Beat, Echo |
| Bounce | **Hop** (tab navigasi aktif), **Float** (orb mikrofon saat menunggu), **Squash** ringan (tekan tombol) | Bounce, Drop, Spin, Roll, Twin |
| Controls | **Toggle** (SwitchRow), **Check** (simpan berhasil), **Counter** (angka finansial), **Slider** (bar unduh) | Heart, Star, Radio, Bell (lonceng cukup ikon + badge, bukan ayunan) |
| Signals | **Mic** (bar audio saat tahan mikrofon), **Volume** (bila indikator amplitude tersedia) | Wi-Fi, Battery, Signal, Pin, Radar, Broadcast (Caturo offline, tanpa peta/konektivitas) |
| UI Icons | **Trash** (hapus transaksi), **Search** (filter), **Home** (tab Beranda), **Download** (unduh model) | Mail, Send, Cart, Lock (tidak ada fitur terkait) |

### Pola siap pakai
Komponen di bawah **sudah diimplementasikan** di `components.slint` (`ThinkingDots`, `SweepLoader`, `MicBars`, `Ripple`, `SheetFrame`, `DialogFrame`, `MorphSaveButton`). Gunakan kode ini sebagai rujukan bila mengaudit/merapikan, jangan menimpa dengan duplikat.

**A. `ThinkingDots` — indikator "Asisten sedang berpikir…"** (dipakai di `AssistantChatView`, `app.slint:1614`):
```slint
component ThinkingDots inherits Rectangle {
    in property <float> scale: 1;
    in property <bool> reduced-motion: false;
    width: 72px * root.scale;
    height: 38px * root.scale;
    border-width: 1px;
    border-color: Theme.line;
    border-radius: 16px * root.scale;
    background: Theme.card;
    HorizontalLayout {
        alignment: center;
        cross-axis-alignment: center;
        spacing: 5px * root.scale;
        for i in 3 : Rectangle {
            width: 6px * root.scale;
            height: 6px * root.scale;
            Rectangle {
                property <float> phase: root.reduced-motion ? 0.5 :
                    Math.mod(animation-tick() / 1s - i * 0.18, 1);
                x: 0;
                width: parent.width;
                height: parent.height;
                border-radius: 3px * root.scale;
                y: root.reduced-motion ? 0px :
                   (0.5 - 0.5 * Math.cos(phase * 360deg)) * -7px * root.scale;
                opacity: root.reduced-motion ? 0.55 : 0.35 + 0.65 * phase * (1 - phase) * 4;
                background: Theme.primary;
            }
        }
    }
}
```
Tampilkan bersama `Text { text: "Asisten sedang berpikir…"; }` hanya saat `assistant-busy`, dan nonaktifkan input (`enabled: !root.assistant-busy && !root.assistant-voice-holding`) serta tombol kirim.

**B. `SweepLoader` — OCR / transkrip suara:**
```slint
component SweepLoader inherits Rectangle {
    in property <float> scale: 1;
    in property <bool> reduced-motion: false;
    width: 28px * root.scale;
    height: 28px * root.scale;
    border-radius: 14px * root.scale;
    border-width: 3px * root.scale;
    border-color: Theme.line;
    Rectangle {
        property <float> t: root.reduced-motion ? 0.25 : Math.mod(animation-tick() / 1.2s, 1);
        width: parent.width;
        height: parent.height;
        border-radius: parent.border-radius;
        border-width: parent.border-width;
        border-color: Theme.primary;
        opacity: 0.25 + 0.75 * Math.sin(t * 180deg);
        transform-rotation: root.reduced-motion ? 0deg : t * 360deg;
        transform-origin: { x: 50%, y: 50% };
    }
}
```
*(Untuk busur lengkung penuh, pakai `Path` + `ArcTo` seperti `SpinnerBase` di registry Slint; jangan mengarang properti `ArcTo`.)*

**C. `MicBars` + `Ripple` — tahan mikrofon (`VoiceHoldRow` / FAB):**
```slint
for i in 4 : Rectangle {
    property <float> t: root.reduced-motion ? 0.5 :
        Math.mod(animation-tick() / 0.7s + i * 0.23, 1);
    width: 3px * root.scale;
    height: (4 + 10 * Math.abs(Math.sin(t * 180deg))) * root.scale;
    border-radius: 2px * root.scale;
    background: Theme.card;
}
```
Bungkus tombol dengan cincin `Ripple` (`opacity`/`transform-scale-x`/`transform-scale-y`) hanya saat `voice-listening || assistant-voice-holding`; saat `voice-busy` ganti ke `SweepLoader` + "Memproses suara…".

**D. `MorphSaveButton` — tombol "Simpan Transaksi":**
```slint
component MorphSaveButton inherits Rectangle {
    in property <string> text: "Simpan Transaksi";
    in property <bool> busy: false;
    in property <bool> done: false;
    in property <bool> enabled: true;
    in property <float> scale: 1;
    in property <bool> reduced-motion: false;
    callback clicked();
    height: 48px * root.scale;
    states [
        busy when root.busy: {
            width: 48px * root.scale;
            border-radius: 24px * root.scale;
            in { animate width, border-radius { duration: root.reduced-motion ? 0ms : Motion.enter; easing: spring(0.2); } }
            out { animate width, border-radius { duration: root.reduced-motion ? 0ms : Motion.exit; easing: Easing.ease-in; } }
        }
        done when root.done: {
            width: 48px * root.scale;
            border-radius: 24px * root.scale;
            background: Theme.income-green;
            in { animate width, background { duration: root.reduced-motion ? 0ms : Motion.enter; easing: spring(0.2); } }
            out { animate width, background { duration: root.reduced-motion ? 0ms : Motion.exit; easing: Easing.ease-in; } }
        }
    ]
    TouchArea { enabled: root.enabled && !root.busy && !root.done; clicked => { root.clicked(); } }
}
```
Ikon centang digambar progresif dengan `Path` (garis `LineTo` dipotong dari 0→1 via `animation-tick()`), atau sederhana: `opacity` fade 100ms bila `reduced-motion`.

**E. Bottom sheet / dialog — masuk 250ms, keluar 150ms:**
```slint
states [
    shown when root.sheet-open: {
        y: root.sheet-top;
        opacity: 1;
        in  { animate y, opacity { duration: Motion.enter; easing: spring(0.2); } }
        out { animate y, opacity { duration: Motion.exit; easing: Easing.ease-in; } }
    }
]
```
Bila `reduced-motion`: `y` berubah instan (`duration: 0ms`) dan hanya `opacity` yang fade `Motion.fade` (100ms). Terapkan ke `all-sheet-open`, `category-sheet-open`, `wallet-sheet-open`, `date-sheet-open`, filter Laporan, Pengaturan, dan dialog nama pengguna. Pastikan setiap `changed <overlay>` dan handler `Key.Back` tetap mengembalikan fokus `back-scope`.

**F. Stagger daftar transaksi (maks 8 item pertama, 35–40ms):**
Slint tidak punya `animate` dengan `delay` per item bawaan. Dua pilihan yang jujur dan ringan:
- **Stagger satu kali:** controller menaikkan `list-enter-tick` saat daftar berubah; tiap baris `i < 8` memakai `states [ masuk when ... ]` dengan `in { animate opacity { duration: 180ms + i * 38ms; easing: Easing.ease-out; } }` (hanya sekali, bukan loop). Item ke-9+ tampil instan. Reduced Motion → `opacity` instan tanpa penundaan.
- **Lebih aman bila daftar panjang:** fade 100ms seluruh daftar tanpa per-item delay, agar tidak menambah beban frame di RAM 4GB. Ukur dulu di emulator sebelum memilih.

**G. Rolling / Fade Counter angka finansial:**
Caturo menerima angka dari Rust sebagai **string terformat** (`balance-text`, `income-text`, `expense-text`, `wallet-balance`, `report-*-text`). Maka:
- Implementasi aman & ringan: pada `changed balance-text` / `income-text` / `expense-text`, lakukan `opacity` + `transform-scale-y` halus (100–180ms, `spring(0.2)`) pada `Text` angka tersebut; Reduced Motion → pembaruan instan tanpa animasi.
- Odometer digit per-digit **hanya** bila controller mengirim nilai `i64` terpisah ke UI (jangan mengurai string `Rp 1.250.000` di Slint, dan jangan pernah memakai `f32`/`f64`). Ini kandidat perbaikan opsional, bukan prasyarat.

**H. Ikon aksi:** `Trash` → `transform-rotation: -12deg` + `opacity` saat item dihapus (150ms); `Search` → `transform-rotation: 0deg → 12deg` saat filter aktif; `NavItem` aktif → `Hop` (`transform-scale-y` 100%→106%→100% dengan `spring(0.2)`, 180ms, sekali saat tab berubah).

### Catatan koreografi yang jujur untuk Slint
- **Shared Element:** Slint **tidak** punya transisi shared-element otomatis (tidak ada Hero/element-motion). Jangan menjanjikan "kartu membesar menjadi header" tanpa implementasi manual: bila diinginkan, simulasikan dengan overlay `Rectangle` yang berpindah `x/y/width/height` saat transisi, **atau** sederhanakan menjadi fade + scale halus pada header detail. Pilih yang tidak menambah binding loop.
- **Layout Animation:** Slint juga tidak menggeser sisa item otomatis seperti `RecyclerView`. Hindari menganimasikan `height` pada daftar panjang; cukup fade keluar item yang dihapus (150ms) lalu perbarui model, atau terima pembaruan instan bila daftar > 8 baris.

---

## Bagian 3 — Performa & Aksesibilitas (wajib)
1. **Reduced Motion** lewat `Motion.reduced-motion` (dari `Settings.Global.ANIMATOR_DURATION_SCALE`), diuji dengan `adb shell settings put global animator_duration_scale 0` lalu kembali ke `1`. Semua loop `animation-tick()` berhenti, semua gerakan → fade 100ms / instan.
2. **GPU-only:** utamakan `opacity`, `transform-rotation`, `transform-scale-x/y`. Dilarang animasi `width`/`height` berulang pada daftar panjang atau `Flickable` karena memicu re-layout dan drop frame di RAM 4GB.
3. **Durasi:** masuk 250ms, keluar 150ms (keluar lebih cepat), sentuhan/tombol 120–180ms, loader loop 0,7–1,5s (tidak terlalu cepat sehingga mengganggu).
4. **Semua ukuran animasi mengikuti `root.scale`** agar konsisten di 360dp maupun 390dp.
5. Tidak ada animasi yang menutupi tombol Back, tombol Simpan, atau teks error; tidak ada perubahan pada logika `i64`, skema SQLite, atau izin Android.

---

## Bagian 4 — Alur kerja & Format Output

1. Baca `PROGRESS.md`, muat `ui-desain-slint` + skill ini, lalu **audit dulu** seluruh alur yang terdampak (Bagian 1).
2. Terapkan perbaikan UX lebih dulu (loading/empty/error/feedback/guard), baru mikro-animasi kurasi (Bagian 2). Dilarang menambah animasi pada tombol palsu atau fitur "Segera hadir".
3. Verifikasi wajib (tempel **output asli** perintah, sesuai Aturan #8 `AGENTS.md`):
   - `cargo fmt --all --check`
   - `cargo clippy -p core -- -D warnings`
   - `cargo test -p core` dan `cargo test -p app --no-default-features`
   - `CARGO_PROFILE_DEV_DEBUG=0 cargo apk2 build -p app --target aarch64-linux-android`
   - `aapt2 dump permissions` (tetap tepat 5 izin, tanpa izin baru)
   - `llvm-readelf -l` (ketiga segmen LOAD `Align 0x4000`)
   - Uji visual emulator/HP pada **360dp dan 390dp**: semua state (loading, empty, error, sukses), Reduced Motion ON/OFF, tidak ada teks terpotong, tidak ada binding loop Slint, logcat tanpa `fatal`/`panicked`.
4. Catat hasil di `PROGRESS.md`.

**Format laporan ke pengguna:**
1. **Laporan Temuan UX & Peluang Animasi** — tabel: `Lokasi | Masalah UX / Komponen Statis | Solusi UX & Animasi yang Diterapkan`.
2. **Implementasi Kode** — perubahan yang diterapkan (atau potongan siap pakai).
3. **Output Verifikasi** — salinan output perintah di atas + ringkasan uji visual.
