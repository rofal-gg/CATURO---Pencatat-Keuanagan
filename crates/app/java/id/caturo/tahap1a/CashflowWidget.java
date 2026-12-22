package id.caturo.tahap1a;

import android.app.PendingIntent;
import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProvider;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.widget.RemoteViews;
import java.io.File;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;

public class CashflowWidget extends AppWidgetProvider {
    public static void refresh(Context context) {
        if (context == null) {
            return;
        }
        AppWidgetManager manager = AppWidgetManager.getInstance(context);
        int[] ids = manager.getAppWidgetIds(new ComponentName(context, CashflowWidget.class));
        if (ids == null || ids.length == 0) {
            return;
        }
        Intent update = new Intent(context, CashflowWidget.class);
        update.setAction(AppWidgetManager.ACTION_APPWIDGET_UPDATE);
        update.putExtra(AppWidgetManager.EXTRA_APPWIDGET_IDS, ids);
        context.sendBroadcast(update);
    }

    @Override
    public void onUpdate(Context context, AppWidgetManager manager, int[] appWidgetIds) {
        long income = 0;
        long expense = 0;
        String today = new SimpleDateFormat("yyyy-MM-dd", Locale.US).format(new Date());
        String label = new SimpleDateFormat("d MMMM yyyy", new Locale("id")).format(new Date());
        try {
            SQLiteDatabase db = SQLiteDatabase.openDatabase(
                    new File(context.getFilesDir(), "caturo.sqlite3").getAbsolutePath(),
                    null, SQLiteDatabase.OPEN_READONLY);
            try (Cursor cursor = db.rawQuery(
                    "SELECT kind, SUM(amount) FROM transactions "
                            + "WHERE occurred_on = ? AND kind IN ('income', 'expense') GROUP BY kind",
                    new String[]{today})) {
                if (cursor != null) {
                    while (cursor.moveToNext()) {
                        if ("income".equals(cursor.getString(0))) {
                            income = cursor.getLong(1);
                        } else if ("expense".equals(cursor.getString(0))) {
                            expense = cursor.getLong(1);
                        }
                    }
                }
            } finally {
                db.close();
            }
        } catch (Exception error) {
            income = 0;
            expense = 0;
        }
        for (int id : appWidgetIds) {
            RemoteViews views = new RemoteViews(context.getPackageName(), R.layout.widget_cashflow);
            views.setTextViewText(R.id.widget_date, label);
            views.setTextViewText(R.id.widget_income, "+Rp " + rupiah(income));
            views.setTextViewText(R.id.widget_expense, "-Rp " + rupiah(expense));
            views.setTextViewText(R.id.widget_net, "Rp " + rupiah(income - expense));
            Intent open = new Intent(context, MainActivity.class);
            open.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TOP);
            PendingIntent pending = PendingIntent.getActivity(context, 0, open,
                    PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
            views.setOnClickPendingIntent(R.id.widget_root, pending);
            manager.updateAppWidget(id, views);
        }
    }

    private static String rupiah(long value) {
        String digits = Long.toString(Math.abs(value));
        StringBuilder grouped = new StringBuilder();
        for (int i = 0; i < digits.length(); i++) {
            if (i > 0 && (digits.length() - i) % 3 == 0) {
                grouped.append('.');
            }
            grouped.append(digits.charAt(i));
        }
        return (value < 0 ? "-" : "") + grouped;
    }
}
