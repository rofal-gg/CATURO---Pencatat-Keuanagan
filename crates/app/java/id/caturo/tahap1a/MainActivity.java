package id.caturo.tahap1a;

import android.app.NativeActivity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Bundle;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;

public class MainActivity extends NativeActivity {
    static MainActivity instance;
    static String testImage;

    static {
        System.loadLibrary("app");
    }

    public static String dateText() {
        return new SimpleDateFormat("EEEE, d MMMM yyyy", new Locale("id")).format(new Date());
    }

    public static String filesDir() {
        return instance != null ? instance.getFilesDir().getAbsolutePath() : "";
    }

    public native void onModelSelected(String path);

    public native void onImageSelected(String path, String filesDir);

    public native void onAudioReady(String path, String filesDir);

    public native void onMicPermission(boolean granted);

    public native void onSttStatus(String message);

    public static void pick() {
        ModelPicker.pick();
    }

    public static void pickPhoto() {
        if (instance != null && testImage != null && !testImage.isEmpty()) {
            instance.onImageSelected(testImage, instance.getFilesDir().getAbsolutePath());
            return;
        }
        PhotoPicker.pickPhoto();
    }

    public static void requestMic() {
        if (instance != null) {
            MicRecorder.requestPermission(instance);
        }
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
        testImage = getIntent().getStringExtra("caturo_test_image");
        String testAudio = getIntent().getStringExtra("caturo_test_audio");
        if (testAudio != null && !testAudio.isEmpty()) {
            final String audio = testAudio;
            getWindow().getDecorView().postDelayed(
                    () -> onAudioReady(audio, getFilesDir().getAbsolutePath()), 2000);
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == ModelPicker.REQUEST_PICK && resultCode == RESULT_OK && data != null) {
            ModelPicker.handleResult(this, data.getData());
        }
        if (requestCode == PhotoPicker.REQUEST_PICK_PHOTO && resultCode == RESULT_OK && data != null) {
            PhotoPicker.handleResult(this, data.getData());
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
    }
}
