package id.caturo.tahap1a;

import android.app.NativeActivity;
import android.content.Intent;
import android.os.Bundle;

public class MainActivity extends NativeActivity {
    static MainActivity instance;

    static {
        System.loadLibrary("app");
    }

    public native void onModelSelected(String path);

    public native void onImageSelected(String path, String filesDir);

    public static void pick() {
        ModelPicker.pick();
    }

    public static void pickPhoto() {
        PhotoPicker.pickPhoto();
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        instance = this;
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
}
