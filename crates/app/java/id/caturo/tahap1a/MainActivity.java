package id.caturo.tahap1a;

import android.app.NativeActivity;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.List;
import java.util.Locale;

public class MainActivity extends NativeActivity {
    static MainActivity instance;

    static {
        System.loadLibrary("app");
    }

    public static String dateText() {
        return new SimpleDateFormat("EEEE, d MMMM yyyy", new Locale("id")).format(new Date());
    }

    public static String filesDir() {
        return instance != null ? instance.getFilesDir().getAbsolutePath() : "";
    }

    public native void onImageSelected(String path, String filesDir);

    public native void onAudioReady(String path, String filesDir);

    public native void onMicPermission(boolean granted);

    public native void onSttStatus(String message);

    public native void onVoiceUtterance(String text);

    public native void onVoiceAudio(String path, String filesDir);

    public native void onCsvSelected(String path);

    public native void onBackupSelected(String path);

    public native void onBackupExported(String message);

    public native void onBiometricResult(boolean success, String message);

    public native void onModelDownloadProgress(int kind, int percent);

    public native void onModelDownloadDone(int kind, boolean ok, String message);

    public native void onAssistantAsk(String question);

    public native void onNotificationDraftReady();

    public native void onDailyReminderPermission(boolean granted);

    public native void onDailyReminderShown();

    public native void onMotionPreferenceChanged();

    public static boolean reducedMotion() {
        if (instance == null) {
            return false;
        }
        try {
            float scale = Settings.Global.getFloat(
                    instance.getContentResolver(), Settings.Global.ANIMATOR_DURATION_SCALE);
            return scale == 0.0f;
        } catch (Settings.SettingNotFoundException error) {
            return false;
        }
    }

    public static String notificationListenerComponent() {
        return "id.caturo.tahap1a/id.caturo.tahap1a.NotificationReaderService";
    }

    public static boolean notificationAccessGranted() {
        if (instance == null) {
            return false;
        }
        String enabled = Settings.Secure.getString(
                instance.getContentResolver(), "enabled_notification_listeners");
        if (enabled == null) {
            return false;
        }
        for (String item : enabled.split(":")) {
            if (notificationListenerComponent().equals(item.trim())) {
                return true;
            }
        }
        return false;
    }

    public static void openNotificationSettings() {
        if (instance == null) {
            return;
        }
        Intent intent = new Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS);
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        instance.startActivity(intent);
    }

    public static boolean dailyReminderGranted() {
        return DailyReminder.hasPermission(instance);
    }

    public static void requestDailyReminder() {
        DailyReminder.requestPermission(instance);
    }

    public static String dailyReminderLastShown() {
        return DailyReminder.lastShown(instance);
    }

    public static void openNotificationPermissionSettings() {
        if (instance == null) {
            return;
        }
        if (Build.VERSION.SDK_INT >= 26) {
            Intent intent = new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS);
            intent.putExtra(Settings.EXTRA_APP_PACKAGE, instance.getPackageName());
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            instance.startActivity(intent);
        } else {
            openAppSettings();
        }
    }

    public static void onNotificationPosted() {
        if (instance != null) {
            instance.onNotificationDraftReady();
        }
    }

    public static String[] installedPackages() {
        if (instance == null) {
            return new String[0];
        }
        PackageManager pm = instance.getPackageManager();
        List<String> result = new ArrayList<>();
        for (PackageInfo info : pm.getInstalledPackages(0)) {
            if (info.packageName == null) {
                continue;
            }
            CharSequence label = info.applicationInfo == null
                    ? null : info.applicationInfo.loadLabel(pm);
            String name = label == null ? info.packageName : label.toString();
            result.add(name.replace("|", " ") + "|" + info.packageName);
        }
        return result.toArray(new String[0]);
    }

    public static String appLabel(String pkg) {
        if (instance == null || pkg == null) {
            return pkg == null ? "" : pkg;
        }
        try {
            ApplicationInfo info = instance.getPackageManager().getApplicationInfo(pkg, 0);
            CharSequence label = info.loadLabel(instance.getPackageManager());
            return label == null ? pkg : label.toString();
        } catch (Exception error) {
            return pkg;
        }
    }

    public static void refreshWidget() {
        CashflowWidget.refresh(instance);
    }

    public static void pickPhoto() {
        PhotoPicker.pickPhoto();
    }

    public static void takePhoto() {
        PhotoPicker.takePhoto();
    }

    public static void requestMic() {
        if (instance != null) {
            MicRecorder.requestPermission(instance);
        }
    }

    public static boolean micPermissionGranted() {
        return instance != null && MicRecorder.hasPermission(instance);
    }

    public static void openAppSettings() {
        if (instance == null) {
            return;
        }
        Intent settings = new Intent(android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS);
        settings.setData(android.net.Uri.parse("package:" + instance.getPackageName()));
        settings.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        instance.startActivity(settings);
    }

    public static void pickCsv() {
        FilePicker.pickCsv();
    }

    public static void downloadModel(int kind) {
        ModelDownloader.download(kind);
    }

    public static long availableBytes() {
        return ModelDownloader.availableBytes(instance);
    }


    public static void pickBackup() {
        FilePicker.pickBackup();
    }

    public static void createBackup(String source) {
        FilePicker.createBackup(source);
    }

    public static boolean biometricAvailable() {
        return BiometricHelper.available();
    }

    public static void authenticateBiometric() {
        BiometricHelper.authenticate();
    }

    public static void shareReport(String subject, String text) {
        if (instance == null) {
            return;
        }
        Intent sendIntent = new Intent(Intent.ACTION_SEND);
        sendIntent.setType("text/plain");
        sendIntent.putExtra(Intent.EXTRA_SUBJECT, subject);
        sendIntent.putExtra(Intent.EXTRA_TEXT, text);
        Intent chooser = Intent.createChooser(sendIntent, "Bagikan laporan");
        chooser.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        instance.startActivity(chooser);
    }

    public static void startRecord() {
        if (instance == null) {
            return;
        }
        try {
            MicRecorder.start(instance);
        } catch (Exception error) {
            String message = error.getMessage();
            instance.onSttStatus("ERROR: " + (message == null ? "gagal merekam" : message));
        }
    }

    public static void stopRecord() {
        if (instance == null) {
            return;
        }
        String path = MicRecorder.stop(instance);
        if (path != null) {
            instance.onAudioReady(path, instance.getFilesDir().getAbsolutePath());
        }
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        instance = this;
        DailyReminder.schedule(this);
        String testDailyReminder = getIntent().getStringExtra("caturo_test_daily_reminder");
        if (testDailyReminder != null && !testDailyReminder.isEmpty()) {
            getWindow().getDecorView().postDelayed(() -> DailyReminder.show(this), 2500);
        }
        String testAudio = getIntent().getStringExtra("caturo_test_audio");
        if (testAudio != null && !testAudio.isEmpty()) {
            final String audio = testAudio;
            getWindow().getDecorView().postDelayed(
                    () -> onAudioReady(audio, getFilesDir().getAbsolutePath()), 2000);
        }
        String testVoice = getIntent().getStringExtra("caturo_test_voice");
        if (testVoice != null && !testVoice.isEmpty()) {
            final String utterance = testVoice;
            getWindow().getDecorView().postDelayed(() -> onVoiceUtterance(utterance), 3000);
        }
        String testVoiceAudio = getIntent().getStringExtra("caturo_test_voice_audio");
        if (testVoiceAudio != null && !testVoiceAudio.isEmpty()) {
            final String audio = testVoiceAudio;
            getWindow().getDecorView().postDelayed(
                    () -> onVoiceAudio(audio, getFilesDir().getAbsolutePath()), 2500);
        }
        String testCsv = getIntent().getStringExtra("caturo_test_csv");
        if (testCsv != null && !testCsv.isEmpty()) {
            final String csv = testCsv;
            getWindow().getDecorView().postDelayed(() -> onCsvSelected(csv), 5500);
        }
        String testBackup = getIntent().getStringExtra("caturo_test_backup");
        if (testBackup != null && !testBackup.isEmpty()) {
            final String backup = testBackup;
            getWindow().getDecorView().postDelayed(() -> onBackupSelected(backup), 5500);
        }
        String testAsk = getIntent().getStringExtra("caturo_test_ask");
        if (testAsk != null && !testAsk.isEmpty()) {
            final String question = testAsk;
            getWindow().getDecorView().postDelayed(() -> onAssistantAsk(question), 4500);
        }
        String testNotif = getIntent().getStringExtra("caturo_test_notification");
        if (testNotif != null && !testNotif.isEmpty()) {
            final String payload = testNotif;
            getWindow().getDecorView().postDelayed(() -> {
                String[] parts = payload.split("\\|", 3);
                if (parts.length == 3
                        && NotificationReaderService.forward(getFilesDir(), parts[0], parts[1], parts[2])) {
                    onNotificationPosted();
                }
            }, 4500);
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        onMotionPreferenceChanged();
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == PhotoPicker.REQUEST_PICK_PHOTO && resultCode == RESULT_OK) {
            android.net.Uri picked = data != null ? data.getData() : null;
            if (picked == null && data != null && data.getClipData() != null
                    && data.getClipData().getItemCount() > 0) {
                picked = data.getClipData().getItemAt(0).getUri();
            }
            PhotoPicker.handleResult(this, picked);
        }
        if (requestCode == PhotoPicker.REQUEST_CAPTURE_PHOTO) {
            PhotoPicker.handleCapture(this, resultCode);
        }
        if (resultCode == RESULT_OK && data != null && (requestCode == FilePicker.REQUEST_PICK_CSV
                || requestCode == FilePicker.REQUEST_PICK_BACKUP
                || requestCode == FilePicker.REQUEST_CREATE_BACKUP)) {
            FilePicker.handleResult(this, requestCode, data.getData());
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == MicRecorder.REQUEST_MIC) {
            boolean granted = grantResults.length > 0
                    && grantResults[0] == PackageManager.PERMISSION_GRANTED;
            onMicPermission(granted);
        }
        if (requestCode == DailyReminder.REQUEST_PERMISSION) {
            boolean granted = grantResults.length > 0
                    && grantResults[0] == PackageManager.PERMISSION_GRANTED;
            DailyReminder.schedule(this);
            onDailyReminderPermission(granted);
        }
    }
}
