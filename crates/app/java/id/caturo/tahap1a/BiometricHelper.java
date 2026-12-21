package id.caturo.tahap1a;

import android.app.Activity;
import android.hardware.biometrics.BiometricManager;
import android.hardware.biometrics.BiometricPrompt;
import android.os.CancellationSignal;
import android.util.Log;

import java.util.concurrent.Executor;

public final class BiometricHelper {
    private BiometricHelper() {
    }

    public static boolean available() {
        Activity activity = MainActivity.instance;
        if (activity == null) {
            return false;
        }
        try {
            BiometricManager manager = activity.getSystemService(BiometricManager.class);
            return manager != null && manager.canAuthenticate() == BiometricManager.BIOMETRIC_SUCCESS;
        } catch (Throwable error) {
            Log.w("CaturoBiometric", "available failed", error);
            return false;
        }
    }

    public static void authenticate() {
        Activity activity = MainActivity.instance;
        if (activity == null) {
            return;
        }
        activity.runOnUiThread(() -> {
            try {
                Executor executor = activity.getMainExecutor();
                BiometricPrompt prompt = new BiometricPrompt.Builder(activity)
                        .setTitle("Buka Caturo")
                        .setSubtitle("Gunakan sidik jari atau wajah")
                        .setNegativeButton("Gunakan PIN", executor, (dialog, which) -> {
                            MainActivity main = MainActivity.instance;
                            if (main != null) {
                                main.onBiometricResult(false, "Batal");
                            }
                        })
                        .build();
                prompt.authenticate(new CancellationSignal(), executor,
                        new BiometricPrompt.AuthenticationCallback() {
                            @Override
                            public void onAuthenticationSucceeded(
                                    BiometricPrompt.AuthenticationResult result) {
                                MainActivity main = MainActivity.instance;
                                if (main != null) {
                                    main.onBiometricResult(true, "");
                                }
                            }

                            @Override
                            public void onAuthenticationError(int errorCode, CharSequence message) {
                                MainActivity main = MainActivity.instance;
                                if (main != null) {
                                    String text = message == null ? "Biometrik gagal" : message.toString();
                                    main.onBiometricResult(false, text);
                                }
                            }
                        });
            } catch (Throwable error) {
                Log.e("CaturoBiometric", "authenticate failed", error);
                String text = error.getMessage();
                MainActivity main = MainActivity.instance;
                if (main != null) {
                    main.onBiometricResult(false, text == null ? "Biometrik tidak tersedia" : text);
                }
            }
        });
    }
}
