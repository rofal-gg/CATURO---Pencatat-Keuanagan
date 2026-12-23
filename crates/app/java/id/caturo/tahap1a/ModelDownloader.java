package id.caturo.tahap1a;

import android.app.Activity;
import android.os.StatFs;
import android.util.Log;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;
import java.util.Locale;

public final class ModelDownloader {
    public static final int KIND_LLM = 0;
    public static final int KIND_OCR = 1;
    public static final int KIND_STT = 2;

    private static final String BASE =
            "https://github.com/rofal-gg/CATURO---Pencatat-Keuanagan/releases/download/models-v1/";
    private static final long SAFETY_MARGIN = 32L * 1024L * 1024L;
    private static final int BUFFER_SIZE = 262144;
    private static boolean running = false;

    private static final String[][] LLM_FILES = {
            {"qwen2.5-1.5b-instruct-q4_k_m.gguf", "models",
                    "6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e", "1117320736"}
    };
    private static final String[][] OCR_FILES = {
            {"det.onnx", "ocr",
                    "64f6567942180a60df85cd9fc3474fce97d211e5215aa81c12549568fd649c24", "4826518"},
            {"rec.onnx", "ocr",
                    "26d6341fdfb0ed930d4f682c99b7ec98cbe13b0268de7140bd8d9995421845d9", "7711003"},
            {"rec_dict.txt", "ocr",
                    "5662df9d2d03f0e8ca0d3b0649d6acbab904b6a14b3d3521463c71c37c668ce3", "190"},
            {"libonnxruntime.so", "ocr",
                    "33847ad43bffe204699fd4a27f7f3603452a8cdaf2f9a44983a0bc31ffcf2da1", "22249560"}
    };
    private static final String[][] STT_FILES = {
            {"ggml-small-q5_1.bin", "stt/model",
                    "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb", "190085487"}
    };

    private ModelDownloader() {
    }

    public static long availableBytes(Activity activity) {
        if (activity == null) {
            return 0L;
        }
        try {
            return new StatFs(activity.getFilesDir().getAbsolutePath()).getAvailableBytes();
        } catch (Exception error) {
            Log.e("CaturoModel", "availableBytes failed", error);
            return 0L;
        }
    }

    public static void download(final int kind) {
        final Activity activity = MainActivity.instance;
        if (activity == null) {
            return;
        }
        final String[][] files = filesFor(kind);
        if (files == null) {
            notifyDone(activity, kind, false, "Jenis model tidak dikenal");
            return;
        }
        synchronized (ModelDownloader.class) {
            if (running) {
                notifyDone(activity, kind, false, "Unduh lain sedang berjalan");
                return;
            }
            running = true;
        }
        new Thread(() -> run(activity, kind, files), "caturo-model-download").start();
    }

    private static String[][] filesFor(int kind) {
        if (kind == KIND_LLM) {
            return LLM_FILES;
        }
        if (kind == KIND_OCR) {
            return OCR_FILES;
        }
        if (kind == KIND_STT) {
            return STT_FILES;
        }
        return null;
    }

    private static long totalBytes(String[][] files) {
        long total = 0L;
        for (String[] file : files) {
            total += Long.parseLong(file[3]);
        }
        return total;
    }

    private static void run(Activity activity, int kind, String[][] files) {
        long total = totalBytes(files);
        long available = availableBytes(activity);
        if (available < total + SAFETY_MARGIN) {
            synchronized (ModelDownloader.class) {
                running = false;
            }
            finish(activity, kind, false, "Ruang penyimpanan tidak cukup");
            return;
        }

        File[] temps = new File[files.length];
        long[] downloaded = new long[files.length];
        int[] lastPercent = {-1};
        long[] lastReport = {0L};
        try {
            for (int i = 0; i < files.length; i++) {
                String name = files[i][0];
                File dir = new File(activity.getFilesDir(), files[i][1]);
                if (!dir.exists() && !dir.mkdirs()) {
                    throw new Exception("Gagal membuat folder " + files[i][1]);
                }
                temps[i] = new File(dir, ".unduh-" + name + ".tmp");
                if (temps[i].exists() && !temps[i].delete()) {
                    throw new Exception("Gagal menyiapkan berkas sementara");
                }
                final int index = i;
                MessageDigest digest = MessageDigest.getInstance("SHA-256");
                long received = fetch(BASE + name, temps[index], digest, (chunk) -> {
                    downloaded[index] += chunk;
                    long done = 0L;
                    for (long value : downloaded) {
                        done += value;
                    }
                    int percent = (int) Math.min(99L, done * 100L / total);
                    long now = System.currentTimeMillis();
                    if (percent >= lastPercent[0] + 2
                            || (now - lastReport[0] > 400L && percent != lastPercent[0])) {
                        lastPercent[0] = percent;
                        lastReport[0] = now;
                        notifyProgress(activity, kind, percent);
                    }
                });
                if (received <= 0L) {
                    throw new Exception("Berkas " + name + " kosong");
                }
                String hash = hex(digest.digest());
                if (!files[i][2].equals(hash)) {
                    throw new Exception("Checksum " + name + " tidak sesuai");
                }
                lastPercent[0] = Math.max(lastPercent[0], 99);
            }
            for (int i = 0; i < files.length; i++) {
                File target = new File(new File(activity.getFilesDir(), files[i][1]), files[i][0]);
                if (target.exists() && !target.delete()) {
                    throw new Exception("Gagal mengganti berkas lama " + files[i][0]);
                }
                if (!temps[i].renameTo(target)) {
                    throw new Exception("Gagal memasang " + files[i][0]);
                }
                temps[i] = null;
            }
            notifyProgress(activity, kind, 100);
            finish(activity, kind, true, "Unduh selesai");
        } catch (Exception error) {
            Log.e("CaturoModel", "download failed", error);
            String message = error.getMessage();
            finish(activity, kind, false, message == null ? "gangguan tidak diketahui" : message);
        } finally {
            for (File temp : temps) {
                if (temp != null) {
                    temp.delete();
                }
            }
            synchronized (ModelDownloader.class) {
                running = false;
            }
        }
    }

    private interface ProgressListener {
        void onChunk(long bytes);
    }

    private static long fetch(String urlText, File target, MessageDigest digest, ProgressListener listener)
            throws Exception {
        HttpURLConnection connection = null;
        long received = 0L;
        try (OutputStream out = new FileOutputStream(target)) {
            URL url = new URL(urlText);
            connection = (HttpURLConnection) url.openConnection();
            connection.setInstanceFollowRedirects(true);
            connection.setConnectTimeout(15000);
            connection.setReadTimeout(30000);
            connection.setRequestProperty("User-Agent", "CaturoOffline/1.0");
            int status = connection.getResponseCode();
            if (status != HttpURLConnection.HTTP_OK) {
                throw new Exception("Server mengembalikan kode " + status);
            }
            if (!"https".equalsIgnoreCase(connection.getURL().getProtocol())) {
                throw new Exception("Tautan model harus HTTPS");
            }
            byte[] buffer = new byte[BUFFER_SIZE];
            try (InputStream in = connection.getInputStream()) {
                int count;
                while ((count = in.read(buffer)) > 0) {
                    out.write(buffer, 0, count);
                    digest.update(buffer, 0, count);
                    received += count;
                    listener.onChunk(count);
                }
            }
            out.flush();
            return received;
        } finally {
            if (connection != null) {
                connection.disconnect();
            }
        }
    }

    private static String hex(byte[] bytes) {
        StringBuilder text = new StringBuilder(bytes.length * 2);
        for (byte value : bytes) {
            text.append(String.format(Locale.US, "%02x", value & 0xff));
        }
        return text.toString();
    }

    private static void notifyProgress(Activity activity, int kind, int percent) {
        activity.runOnUiThread(() -> {
            if (MainActivity.instance != null) {
                MainActivity.instance.onModelDownloadProgress(kind, percent);
            }
        });
    }

    private static void finish(Activity activity, int kind, boolean ok, String message) {
        notifyDone(activity, kind, ok, message);
    }

    private static void notifyDone(Activity activity, int kind, boolean ok, String message) {
        activity.runOnUiThread(() -> {
            if (MainActivity.instance != null) {
                MainActivity.instance.onModelDownloadDone(kind, ok, message);
            }
        });
    }
}
