package id.caturo.tahap1a;

import android.app.Activity;
import android.content.ContentResolver;
import android.content.Intent;
import android.net.Uri;
import android.os.StatFs;
import android.provider.OpenableColumns;
import android.util.Log;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Locale;

public final class ModelImporter {
    public static final int REQUEST_PICK_MODEL = 1007;
    private static final long SAFETY_MARGIN = 16L * 1024L * 1024L;

    private ModelImporter() {
    }

    public static void pickModel() {
        try {
            Activity activity = MainActivity.instance;
            if (activity == null) {
                return;
            }
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.setType("*/*");
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            activity.startActivityForResult(intent, REQUEST_PICK_MODEL);
        } catch (Exception error) {
            Log.e("CaturoModel", "pickModel failed", error);
            notifyModel("ERROR: " + message(error));
        }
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

    public static void handleResult(Activity activity, Uri uri) {
        if (uri == null) {
            return;
        }
        File temp = null;
        File target = null;
        try {
            ContentResolver resolver = activity.getContentResolver();
            String name = displayName(resolver, uri);
            if (name == null || !name.toLowerCase(new Locale("id")).endsWith(".gguf")) {
                name = "model-" + System.currentTimeMillis() + ".gguf";
            }
            name = name.replaceAll("[^a-zA-Z0-9._-]", "_");
            File dir = new File(activity.getFilesDir(), "models");
            if (!dir.exists() && !dir.mkdirs()) {
                throw new Exception("Gagal membuat folder models");
            }
            long available = availableBytes(activity);
            temp = new File(dir, ".impor-" + System.currentTimeMillis() + ".tmp");
            try (InputStream in = resolver.openInputStream(uri);
                    OutputStream out = new FileOutputStream(temp)) {
                if (in == null) {
                    throw new Exception("Gagal membaca file model");
                }
                byte[] magic = new byte[4];
                int read = 0;
                while (read < 4) {
                    int count = in.read(magic, read, 4 - read);
                    if (count < 0) {
                        throw new Exception("File terlalu pendek, bukan GGUF");
                    }
                    read += count;
                }
                if (!"GGUF".equals(new String(magic, "US-ASCII"))) {
                    throw new Exception("File bukan model GGUF");
                }
                out.write(magic);
                long written = 4L;
                byte[] buffer = new byte[262144];
                int count;
                while ((count = in.read(buffer)) > 0) {
                    if (written + count > available - SAFETY_MARGIN) {
                        throw new Exception("Ruang penyimpanan tidak cukup");
                    }
                    out.write(buffer, 0, count);
                    written += count;
                }
                if (written < 1024L) {
                    throw new Exception("File model terlalu kecil");
                }
                out.flush();
            }
            target = new File(dir, name);
            if (!temp.renameTo(target)) {
                throw new Exception("Gagal menyimpan file model");
            }
            temp = null;
            notifyModel(target.getAbsolutePath());
        } catch (Exception error) {
            Log.e("CaturoModel", "handleResult failed", error);
            notifyModel("ERROR: " + message(error));
        } finally {
            if (temp != null) {
                temp.delete();
            }
        }
    }

    private static String displayName(ContentResolver resolver, Uri uri) {
        try (android.database.Cursor cursor = resolver.query(uri, null, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                int index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (index >= 0) {
                    return cursor.getString(index);
                }
            }
        } catch (Exception error) {
            Log.w("CaturoModel", "displayName failed", error);
        }
        return null;
    }

    private static String message(Exception error) {
        String text = error.getMessage();
        return text == null ? "gangguan tidak diketahui" : text;
    }

    private static void notifyModel(String value) {
        MainActivity activity = MainActivity.instance;
        if (activity != null) {
            activity.onModelImported(value);
        }
    }
}
