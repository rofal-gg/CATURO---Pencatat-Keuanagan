package id.caturo.tahap1a;

import android.app.Activity;
import android.content.ContentResolver;
import android.content.Intent;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.util.Log;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;

public final class FilePicker {
    public static final int REQUEST_PICK_CSV = 1004;
    public static final int REQUEST_PICK_BACKUP = 1005;
    public static final int REQUEST_CREATE_BACKUP = 1006;
    private static final long MAX_SIZE = 8L * 1024L * 1024L;
    private static String backupSource;

    private FilePicker() {
    }

    public static void pickCsv() {
        try {
            Activity activity = MainActivity.instance;
            if (activity == null) {
                return;
            }
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.setType("*/*");
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.putExtra(Intent.EXTRA_MIME_TYPES, new String[] {
                    "text/csv", "text/plain", "application/vnd.ms-excel", "application/octet-stream"
            });
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
            activity.startActivityForResult(intent, REQUEST_PICK_CSV);
        } catch (Exception error) {
            Log.e("CaturoFile", "pickCsv failed", error);
            notifyCsv("ERROR: " + message(error));
        }
    }

    public static void pickBackup() {
        try {
            Activity activity = MainActivity.instance;
            if (activity == null) {
                return;
            }
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.setType("application/octet-stream");
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
            activity.startActivityForResult(intent, REQUEST_PICK_BACKUP);
        } catch (Exception error) {
            Log.e("CaturoFile", "pickBackup failed", error);
            notifyBackup("ERROR: " + message(error));
        }
    }

    public static void createBackup(String source) {
        try {
            Activity activity = MainActivity.instance;
            if (activity == null) {
                return;
            }
            File file = new File(source);
            if (!file.exists()) {
                notifyExported("ERROR: file cadangan belum tersedia");
                return;
            }
            backupSource = source;
            String stamp = new SimpleDateFormat("yyyyMMdd-HHmm", new Locale("id")).format(new Date());
            Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
            intent.setType("application/octet-stream");
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.putExtra(Intent.EXTRA_TITLE, "caturo-cadangan-" + stamp + ".db");
            intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            activity.startActivityForResult(intent, REQUEST_CREATE_BACKUP);
        } catch (Exception error) {
            Log.e("CaturoFile", "createBackup failed", error);
            notifyExported("ERROR: " + message(error));
        }
    }

    public static void handleResult(Activity activity, int requestCode, Uri uri) {
        if (uri == null) {
            return;
        }
        if (requestCode == REQUEST_PICK_CSV) {
            copyIntoFiles(activity, uri, "import", "csv", true);
        } else if (requestCode == REQUEST_PICK_BACKUP) {
            copyIntoFiles(activity, uri, "restore", "db", false);
        } else if (requestCode == REQUEST_CREATE_BACKUP) {
            copyOutOfFiles(activity, uri);
        }
    }

    private static void copyIntoFiles(Activity activity, Uri uri, String folder,
                                      String extension, boolean isCsv) {
        try {
            ContentResolver resolver = activity.getContentResolver();
            String name = displayName(resolver, uri);
            if (name == null || !name.toLowerCase(new Locale("id")).endsWith("." + extension)) {
                name = "caturo-" + System.currentTimeMillis() + "." + extension;
            }
            File dir = new File(activity.getFilesDir(), folder);
            if (!dir.exists() && !dir.mkdirs()) {
                throw new Exception("Gagal membuat folder " + folder);
            }
            File target = new File(dir, name);
            long written = 0;
            try (InputStream in = resolver.openInputStream(uri);
                    OutputStream out = new FileOutputStream(target)) {
                if (in == null) {
                    throw new Exception("Gagal membaca file");
                }
                byte[] buffer = new byte[65536];
                int count;
                while ((count = in.read(buffer)) > 0) {
                    written += count;
                    if (written > MAX_SIZE) {
                        throw new Exception("File terlalu besar (maksimal 8 MB)");
                    }
                    out.write(buffer, 0, count);
                }
            }
            if (written == 0) {
                target.delete();
                throw new Exception("File kosong");
            }
            if (isCsv) {
                notifyCsv(target.getAbsolutePath());
            } else {
                notifyBackup(target.getAbsolutePath());
            }
        } catch (Exception error) {
            Log.e("CaturoFile", "copyIntoFiles failed", error);
            String text = "ERROR: " + message(error);
            if (isCsv) {
                notifyCsv(text);
            } else {
                notifyBackup(text);
            }
        }
    }

    private static void copyOutOfFiles(Activity activity, Uri uri) {
        String source = backupSource;
        backupSource = null;
        try {
            if (source == null) {
                throw new Exception("file cadangan tidak ditemukan");
            }
            ContentResolver resolver = activity.getContentResolver();
            try (InputStream in = new FileInputStream(source);
                    OutputStream out = resolver.openOutputStream(uri)) {
                if (out == null) {
                    throw new Exception("Gagal menulis file");
                }
                byte[] buffer = new byte[65536];
                int count;
                while ((count = in.read(buffer)) > 0) {
                    out.write(buffer, 0, count);
                }
                out.flush();
            }
            notifyExported("");
        } catch (Exception error) {
            Log.e("CaturoFile", "copyOutOfFiles failed", error);
            notifyExported("ERROR: " + message(error));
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
            Log.w("CaturoFile", "displayName failed", error);
        }
        return null;
    }

    private static String message(Exception error) {
        String text = error.getMessage();
        return text == null ? "gangguan tidak diketahui" : text;
    }

    private static void notifyCsv(String value) {
        MainActivity activity = MainActivity.instance;
        if (activity != null) {
            activity.onCsvSelected(value);
        }
    }

    private static void notifyBackup(String value) {
        MainActivity activity = MainActivity.instance;
        if (activity != null) {
            activity.onBackupSelected(value);
        }
    }

    private static void notifyExported(String value) {
        MainActivity activity = MainActivity.instance;
        if (activity != null) {
            activity.onBackupExported(value);
        }
    }
}
