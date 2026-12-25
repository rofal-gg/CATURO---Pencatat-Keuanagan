package id.caturo.tahap1a;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

public class DailyReminderReceiver extends BroadcastReceiver {
    @Override
    public void onReceive(Context context, Intent intent) {
        DailyReminder.show(context);
        DailyReminder.schedule(context);
    }
}
