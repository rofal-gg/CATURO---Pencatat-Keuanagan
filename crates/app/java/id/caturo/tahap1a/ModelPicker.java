package id.caturo.tahap1a;

import android.app.Activity;
import android.content.ContentResolver;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.util.Log;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

public final class ModelPicker {
    public static final int REQUEST_PICK = 1001;

    private ModelPicker() {
    }

    public static void pick() {
        try {
            Activity activity = MainActivity.instance;
            if (activity == null) {
                Log.e("CaturoPicker", "activity null");
                return;
            }
            Log.i("CaturoPicker", "pick called");
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.setType("application/octet-stream");
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
            activity.startActivityForResult(intent, REQUEST_PICK);
        } catch (Exception error) {
            Log.e("CaturoPicker", "pick failed", error);
            throw error;
        }
    }

    public static void handleResult(Activity activity, Uri uri) {
        if (uri == null) {
            return;
        }
        try {
            ContentResolver resolver = activity.getContentResolver();
            String name = "model.gguf";
            try (Cursor cursor = resolver.query(uri, null, null, null, null)) {
                if (cursor != null && cursor.moveToFirst()) {
                    int index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                    if (index >= 0) {
                        String value = cursor.getString(index);
                        if (value != null && value.endsWith(".gguf")) {
                            name = value;
                        }
                    }
                }
            }
            File dir = new File(activity.getFilesDir(), "models");
            if (!dir.exists() && !dir.mkdirs()) {
                throw new Exception("Gagal membuat folder models");
            }
            File target = new File(dir, name);
            try (InputStream in = resolver.openInputStream(uri);
                    OutputStream out = new FileOutputStream(target)) {
                if (in == null) {
                    throw new Exception("Gagal membaca file");
                }
                byte[] head = new byte[4];
                int read = in.read(head);
                if (read < 4 || !"GGUF".equals(new String(head, "US-ASCII"))) {
                    target.delete();
                    throw new Exception("File bukan GGUF");
                }
                out.write(head);
                byte[] buffer = new byte[65536];
                int count;
                while ((count = in.read(buffer)) > 0) {
                    if (dir.getFreeSpace() < count) {
                        throw new Exception("Ruang penyimpanan tidak cukup");
                    }
                    out.write(buffer, 0, count);
                }
            }
            ((MainActivity) activity).onModelSelected(target.getAbsolutePath());
        } catch (Exception error) {
            String message = error.getMessage();
            ((MainActivity) activity).onModelSelected("ERROR: " + (message == null ? "gangguan tidak diketahui" : message));
        }
    }
}
