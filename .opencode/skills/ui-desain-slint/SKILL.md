---
name: ui-desain-slint
description: Token warna, ukuran, komponen, dan navigasi untuk menyalin desain referensi ke Slint. Muat setiap kali membuat atau mengubah layar.
---
# Desain ke Slint

Satuan px pada tabel dipakai sebagai px logis Slint. Lebar acuan 390.

## Warna (buat global `Theme` di theme.slint, jangan tulis hex di layar)
bg #f7f9fa | card #ffffff | primary #38a3a5 | primary-fill #237f81 | primary-dark #1e6f71 | primary-soft #e7f5f4
orange #ff9f68 | orange-ink #c2410c | orange-soft #fff0e8 | blue #6c8ebf | blue-ink #476b9d | blue-soft #edf2f9
text #1f2937 | muted #6b7280 | icon-muted #8a94a3 | line #e6eaf0 | field #f8fafb | subtle #f1f4f6

## Bentuk
Radius: kartu 20, tile 16, kontrol 12. Border kartu 1px line.
Bayangan kartu: y 8, blur 24, rgba(31,41,55,0.06).
Font: DM Sans 400/500/600/700, file TTF ditanam ke aplikasi (lisensi OFL). Teks dasar 15.

## Ukuran hasil ukur
| Elemen | Ukuran |
|---|---|
| Header | padding 16/16/8, gap 16 |
| Tombol ikon header | 44x44, radius 12, border line |
| Judul layar | 24 bold |
| Konten beranda | padding samping 16 (lebar kartu 358) |
| Kartu saldo | tinggi 208, latar primary-fill, teks putih, saldo 40 bold, label 13 semibold |
| Judul seksi | 18 semibold |
| Aksi cepat | tinggi 72, radius 16, teks 13 semibold primary-dark, gap 8 |
| Baris transaksi | tinggi 65, ikon 40x40 radius 13 latar primary-soft, nama 14 bold, waktu 11 muted |
| Chip | tinggi 32, padding 4/12, radius 12, 13 semibold |
| Bottom nav | tinggi 73, item 72x56 radius 12, aktif primary-soft |
| Tombol mikrofon tengah | 64x64 bulat, primary, border 4 warna bg |

## Komponen (components.slint)
Card, Chip(teal/orange/blue/neutral), Segmented, Switch, ListRow, Button(primary/secondary/ghost), EmptyState, BottomSheet, FormField, Fab, Icon.
Perilaku rujuk design-ref/src/components/ui.tsx.

## Ikon
Path SVG ada di fungsi Icon() pada App.tsx. Simpan tiap ikon sebagai file .svg (viewBox 24, stroke 2, ujung bulat), muat dengan Image + colorize.

## Navigasi
Tab: Beranda, Asisten, [mikrofon], Laporan, Realita.
Layar penuh: Catat Transaksi (Manual, Bicara, Scan Nota), Pengaturan dan subhalaman, Pemberitahuan.
Logo: design-ref/public/brand/.

## Cara kerja
1. Lihat screenshot layar terkait, baru baca komponen React-nya.
2. Untuk ukuran yang tidak ada di tabel, grep nama class di index.css. Jika ada definisi ganda, definisi paling bawah yang berlaku.
3. Pakai layout Slint (VerticalLayout, HorizontalLayout), hindari koordinat absolut. Halaman panjang memakai ScrollView atau Flickable.
4. Teks disalin persis. Catatan "Prototipe UI" dan data contoh TIDAK disalin. Tanggal memakai tanggal perangkat.
5. Ikon dan label harus sejajar: ikon di dalam `VerticalLayout` dibungkus `HorizontalLayout` dengan penyangga `horizontal-stretch: 1` di kiri/kanan, atau diberi `x: (parent.width - self.width) / 2`. Jangan biarkan ikon menempel di tepi kiri sementara teksnya ditengahkan.
6. Teks tidak boleh terpotong di tab mana pun: judul panjang memakai `wrap: word-wrap` dan diberi `max-width` sehingga chip di kanan selalu punya ruang. Periksa tab Beranda, Asisten, Laporan, dan Realita pada lebar 360dp dan 390dp; chip seperti "Kerangka laporan" wajib terlihat utuh.
7. Teks di dalam chip dan tombol wajib rata tengah (`horizontal-alignment: center` dan `vertical-alignment: center`). Jangan biarkan satu sisi penuh dan sisi lain kosong: jarak kiri dan kanan teks terhadap tepi wadah harus sama, karena ini menentukan simetri tampilan.
