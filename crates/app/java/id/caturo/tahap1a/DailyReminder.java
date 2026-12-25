package id.caturo.tahap1a;

import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.os.Build;
import java.text.SimpleDateFormat;
import java.util.Calendar;
import java.util.Date;
import java.util.Locale;

public final class DailyReminder {
    public static final String CHANNEL_ID = "caturo_harian";
    public static final String ACTION_DAILY = "id.caturo.tahap1a.DAILY_REMINDER";
    public static final int REQUEST_PERMISSION = 1007;
    private static final int REQUEST_ALARM = 2001;
    private static final int NOTIFICATION_ID = 2027;
    private static final int HOUR = 9;
    private static final String PREFS = "caturo_daily";
    public static final String KEY_LAST_SHOWN = "last_shown";

    private DailyReminder() {
    }

    public static boolean hasPermission(Context context) {
        if (context == null) {
            return false;
        }
        if (Build.VERSION.SDK_INT < 33) {
            return true;
        }
        return context.checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS)
                == PackageManager.PERMISSION_GRANTED;
    }

    public static void requestPermission(MainActivity activity) {
        if (activity == null || Build.VERSION.SDK_INT < 33 || hasPermission(activity)) {
            return;
        }
        activity.requestPermissions(
                new String[]{android.Manifest.permission.POST_NOTIFICATIONS}, REQUEST_PERMISSION);
    }

    public static void schedule(Context context) {
        if (context == null) {
            return;
        }
        AlarmManager alarms = (AlarmManager) context.getSystemService(Context.ALARM_SERVICE);
        if (alarms == null) {
            return;
        }
        PendingIntent pending = alarmPendingIntent(context);
        if (!hasPermission(context)) {
            alarms.cancel(pending);
            return;
        }
        Calendar calendar = Calendar.getInstance();
        calendar.set(Calendar.HOUR_OF_DAY, HOUR);
        calendar.set(Calendar.MINUTE, 0);
        calendar.set(Calendar.SECOND, 0);
        calendar.set(Calendar.MILLISECOND, 0);
        if (calendar.getTimeInMillis() <= System.currentTimeMillis()) {
            calendar.add(Calendar.DAY_OF_YEAR, 1);
        }
        alarms.setInexactRepeating(
                AlarmManager.RTC_WAKEUP,
                calendar.getTimeInMillis(),
                AlarmManager.INTERVAL_DAY,
                pending);
    }

    public static void show(Context context) {
        if (!hasPermission(context)) {
            return;
        }
        NotificationManager manager =
                (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (manager == null) {
            return;
        }
        if (Build.VERSION.SDK_INT >= 26) {
            NotificationChannel channel = new NotificationChannel(
                    CHANNEL_ID, "Pengingat harian Caturo", NotificationManager.IMPORTANCE_DEFAULT);
            channel.setDescription("Pengingat lokal untuk mencatat keuangan.");
            manager.createNotificationChannel(channel);
        }
        Intent open = new Intent(context, MainActivity.class);
        open.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
        PendingIntent launch = PendingIntent.getActivity(
                context, 0, open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        Notification.Builder builder = Build.VERSION.SDK_INT >= 26
                ? new Notification.Builder(context, CHANNEL_ID)
                : new Notification.Builder(context);
        builder.setSmallIcon(android.R.drawable.ic_menu_today)
                .setContentTitle("Caturo")
                .setContentText("Jangan lupa catat transaksi hari ini.")
                .setContentIntent(launch)
                .setAutoCancel(true);
        manager.notify(NOTIFICATION_ID, builder.build());
        SharedPreferences prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        String today = new SimpleDateFormat("yyyy-MM-dd", Locale.getDefault()).format(new Date());
        prefs.edit().putString(KEY_LAST_SHOWN, today).apply();
        if (context instanceof MainActivity) {
            ((MainActivity) context).onDailyReminderShown();
        }
    }

    public static String lastShown(Context context) {
        if (context == null) {
            return "";
        }
        SharedPreferences prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        String value = prefs.getString(KEY_LAST_SHOWN, "");
        if (value == null || value.isEmpty()) {
            return "";
        }
        try {
            Date parsed = new SimpleDateFormat("yyyy-MM-dd", Locale.getDefault()).parse(value);
            if (parsed == null) {
                return "";
            }
            return new SimpleDateFormat("d MMMM yyyy", new Locale("id")).format(parsed);
        } catch (Exception error) {
            return "";
        }
    }

    public static PendingIntent alarmPendingIntent(Context context) {
        Intent intent = new Intent(context, DailyReminderReceiver.class);
        intent.setAction(ACTION_DAILY);
        return PendingIntent.getBroadcast(
                context,
                REQUEST_ALARM,
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
    }
}
