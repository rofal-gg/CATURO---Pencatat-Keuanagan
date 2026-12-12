---
name: data-keuangan
description: Skema SQLite, aturan uang, anggaran, tabungan, transaksi rutin, CSV, dan parser nominal Indonesia. Muat saat mengerjakan crates/core atau data apa pun.
---
# Data keuangan

rusqlite dengan feature bundled. Migrasi bernomor memakai PRAGMA user_version. foreign_keys = ON.

## Tabel
wallets(id, name, icon, color, opening_balance, sort_order, is_default, archived)
categories(id, name, kind['income'|'expense'], icon, color, sort_order)
transactions(id, wallet_id NULL, category_id NULL, kind['income'|'expense'|'transfer'|'adjustment'], amount, to_wallet_id NULL, note, occurred_on, created_at, source['manual'|'voice'|'ocr'|'csv'|'recurring'])
budgets(id, name, amount, period, start_on, end_on NULL) + budget_categories(budget_id, category_id)
savings_goals(id, name, target, target_date, color, note) + savings_entries(goal_id, amount, occurred_on)
recurring(id, template..., every, unit, next_on, end_on NULL, mode['remind'|'auto'])
settings(key, value)

## Aturan
- amount i64 selalu positif kecuali adjustment. Arah ditentukan kind.
- Saldo dihitung dari transaksi, tidak disimpan ganda.
- Transfer tidak dihitung sebagai pemasukan atau pengeluaran.
- Menghapus kategori atau dompet tidak menghapus transaksi.
- Transaksi rutin bulanan tanggal 31 jatuh di hari terakhir bulan pendek, dan tidak boleh tercatat dua kali.
- Format tampilan: Rp 1.250.000.

## Kategori awal
Pengeluaran: Belanja & Hiburan, Lain-lain, Makan & Minum, Sosial & Amal, Tagihan & Cicilan, Transportasi.
Pemasukan: Penjualan, Gaji, Bonus, Investasi, Lain-lain.
Dompet awal: Dompet Utama, saldo 0.

## Parser ucapan (parse_utterance)
Keluaran: {amount, kind, category, note}. Aturan deterministik, bukan LLM. Wajib lulus uji:
- "jual nasi bungkus lima belas ribu" : 15000, income, Penjualan, "Jual nasi bungkus"
- "kulakan bahan setengah juta" : 500000, expense
- "token listrik lima puluh ribu" : 50000, expense
- "gaji karyawan sejuta" : 1000000, expense
- "beli bensin dua puluh lima ribu" : 25000, expense, Transportasi
- "satu juta dua ratus ribu" : 1200000
- "15rb", "1,5 juta", "Rp15.000" terbaca benar
- tanpa angka : amount None, jangan menebak
Hasil selalu tampil di form untuk dikonfirmasi pengguna sebelum disimpan.

## CSV
Kolom: tanggal, nominal, jenis, kategori, catatan. Maksimal 5.000 baris. Tampilkan ringkasan dan baris bermasalah sebelum menyimpan. Simpan dalam satu transaksi database.
