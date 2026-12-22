package id.caturo.tahap1a;

import android.app.Notification;
import android.content.ContentValues;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;
import java.io.File;

public class NotificationReaderService extends NotificationListenerService {
    public static boolean forward(File filesDir, String pkg, String title, String body) {
        if (pkg == null || pkg.isEmpty() || body == null || body.isEmpty()) {
            return false;
        }
        File database = new File(filesDir, "caturo.sqlite3");
        if (!database.exists()) {
            return false;
        }
        SQLiteDatabase db = null;
        try {
            db = SQLiteDatabase.openDatabase(database.getAbsolutePath(), null, SQLiteDatabase.OPEN_READWRITE);
            if (!enabledAndSelected(db, pkg)) {
                return false;
            }
            ContentValues values = new ContentValues();
            values.put("package", pkg);
            values.put("title", title == null ? "" : title);
            values.put("body", body);
            values.put("received_at", new java.text.SimpleDateFormat("yyyy-MM-dd HH:mm:ss", java.util.Locale.US).format(new java.util.Date()));
            db.insert("notification_events", null, values);
            return true;
        } catch (Exception error) {
            return false;
        } finally {
            if (db != null) {
                db.close();
            }
        }
    }

    private static boolean enabledAndSelected(SQLiteDatabase db, String pkg) {
        try (Cursor cursor = db.query("settings", new String[]{"value"}, "key = ?",
                new String[]{"notif_enabled"}, null, null, null)) {
            if (cursor == null || !cursor.moveToFirst() || !"1".equals(cursor.getString(0))) {
                return false;
            }
        }
        try (Cursor cursor = db.query("settings", new String[]{"value"}, "key = ?",
                new String[]{"notif_packages"}, null, null, null)) {
            if (cursor == null || !cursor.moveToFirst()) {
                return false;
            }
            String raw = cursor.getString(0);
            if (raw == null) {
                return false;
            }
            for (String item : raw.split(",")) {
                if (pkg.equals(item.trim())) {
                    return true;
                }
            }
        }
        return false;
    }

    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        if (sbn == null) {
            return;
        }
        String pkg = sbn.getPackageName();
        if (pkg == null || pkg.equals(getPackageName())) {
            return;
        }
        Notification notification = sbn.getNotification();
        if (notification == null || notification.extras == null) {
            return;
        }
        CharSequence title = notification.extras.getCharSequence(Notification.EXTRA_TITLE);
        CharSequence text = notification.extras.getCharSequence(Notification.EXTRA_BIG_TEXT);
        if (text == null) {
            text = notification.extras.getCharSequence(Notification.EXTRA_TEXT);
        }
        String body = text == null ? "" : text.toString();
        if (body.isEmpty()) {
            return;
        }
        forward(getFilesDir(), pkg, title == null ? "" : title.toString(), body);
        MainActivity.onNotificationPosted();
    }
}
