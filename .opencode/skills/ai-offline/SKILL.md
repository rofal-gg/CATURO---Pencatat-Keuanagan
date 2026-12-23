---
name: ai-offline
description: Integrasi chatbot GGUF (llama.cpp), OCR struk (PaddleOCR ONNX), dan speech to text (Vosk) secara offline di Android. Muat saat mengerjakan crates/ai.
---
# AI di perangkat

Tiap mesin berada di balik trait (ChatModel, ReceiptOcr, SpeechToText) dengan implementasi tiruan untuk uji di PC.
Muat model saat dibutuhkan, lepaskan saat aplikasi ke latar belakang. Dilarang memuat LLM, OCR, dan STT sekaligus.
Bila model tidak ada atau RAM kurang, aplikasi tetap berjalan untuk pencatatan manual dan memberi pesan jelas.

## Chatbot (llama.cpp, crate llama-cpp-2)
- Model TIDAK dimasukkan ke APK. Aplikasi mengunduhnya sendiri dari GitHub Release `models-v1` lewat tombol "Unduh Model" di layar Asisten, lalu menyimpan ke filesDir/models. Periksa SHA-256, magic "GGUF", dan ruang kosong. Tidak ada pemilih file/direktori.
- Semua berkas model (LLM, OCR, STT) diunduh dari satu GitHub Release yang sama dan diverifikasi dengan `checksums.sha256`. Izin INTERNET hanya untuk unduh ini; pemrosesan tetap offline.
- Default: Qwen2.5-1.5B-Instruct Q4_K_M (sekitar 1 GB).
- Opsional: Qwen2.5-Coder-7B-Instruct Q4_K_M (4,68 GB), hanya bila RAM total minimal 12 GB.
- 14B (sekitar 9 GB) tidak didukung.
- n_ctx 2048, thread = jumlah core performa (mulai dari 4), token dikirim bertahap ke UI, ada tombol berhenti.
- Pakai chat template bawaan model (ChatML untuk Qwen).
- LLM dilarang menghitung. Rust membuat ringkasan (total, per kategori, sisa anggaran) lalu memasukkannya ke prompt sistem. Jawaban hanya boleh memakai angka dari ringkasan.
- LLM tidak boleh menulis ke database.

## OCR struk (PP-OCRv4 mobile, ONNX Runtime)
- Coba crate oar-ocr. Jika gagal dikompilasi untuk Android, pakai crate ort langsung dengan load-dynamic dan libonnxruntime.so dari AAR resmi onnxruntime-android.
- Untuk struk Indonesia pakai model recognition huruf Latin (en PP-OCRv4 atau PP-OCRv3 mobile) beserta kamus yang cocok.
- Perbaiki orientasi EXIF, batasi sisi panjang gambar sekitar 1600 px.
- parse_receipt ada di crates/core: cari TOTAL atau GRAND TOTAL, abaikan SUBTOTAL, TUNAI, KEMBALI, NPWP, nomor telepon. Ambil juga tanggal dan nama toko.
- Hasil selalu berupa draf yang bisa diedit. Jangan simpan foto struk tanpa persetujuan.

## Speech to text
PERINGATAN: daftar model resmi Vosk (alphacephei.com/vosk/models) tidak memuat bahasa Indonesia. Jangan mengarang URL.
Urutan pilihan:
1. File Vosk bahasa Indonesia yang sudah dimiliki pengguna (periksa isinya: am/, conf/, graph/).
2. Model Vosk Indonesia dari repo bookbot-kids/speech-recognizer-bahasa-indonesian. Model ini dilatih dengan suara anak, jadi akurasi suara dewasa bisa buruk. Periksa lisensinya.
3. whisper.cpp (crate whisper-rs) model multibahasa base atau small dengan language "id".
Untuk 1 dan 2: libvosk.so arm64 dari paket resmi vosk-android, audio PCM 16 kHz mono 16 bit.
Ukur dengan 20 kalimat rekaman sendiri, laporkan berapa yang nominalnya benar. Di bawah 16 dari 20, ganti ke pilihan 3.
