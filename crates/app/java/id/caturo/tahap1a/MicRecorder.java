package id.caturo.tahap1a;

import android.Manifest;
import android.app.Activity;
import android.content.pm.PackageManager;
import android.media.AudioFormat;
import android.media.AudioRecord;
import android.media.MediaRecorder;
import android.util.Log;
import java.io.File;
import java.io.RandomAccessFile;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;

public final class MicRecorder {
    public static final int REQUEST_MIC = 1003;
    private static final int RATE = 16000;

    private static AudioRecord recorder;
    private static RandomAccessFile output;
    private static Thread writer;
    private static volatile boolean running;

    private MicRecorder() {
    }

    static void requestPermission(Activity activity) {
        activity.requestPermissions(new String[]{Manifest.permission.RECORD_AUDIO}, REQUEST_MIC);
    }

    static boolean hasPermission(Activity activity) {
        return activity.checkSelfPermission(Manifest.permission.RECORD_AUDIO)
                == PackageManager.PERMISSION_GRANTED;
    }

    static void start(Activity activity) throws Exception {
        if (recorder != null) {
            throw new Exception("Rekam sudah berjalan");
        }
        if (!hasPermission(activity)) {
            throw new Exception("Izin mikrofon belum diberikan");
        }
        int minimum = AudioRecord.getMinBufferSize(RATE,
                AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT);
        if (minimum <= 0) {
            throw new Exception("Mikrofon tidak tersedia");
        }
        int size = Math.max(minimum, RATE);
        recorder = new AudioRecord(MediaRecorder.AudioSource.MIC, RATE,
                AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT, size);
        if (recorder.getState() != AudioRecord.STATE_INITIALIZED) {
            recorder.release();
            recorder = null;
            throw new Exception("AudioRecord gagal diinisialisasi");
        }
        File dir = new File(activity.getFilesDir(), "audio");
        if (!dir.exists() && !dir.mkdirs()) {
            throw new Exception("Gagal membuat folder audio");
        }
        output = new RandomAccessFile(new File(dir, "rekam.wav"), "rw");
        output.setLength(0);
        output.write(new byte[44]);
        running = true;
        recorder.startRecording();
        writer = new Thread(() -> {
            byte[] buffer = new byte[4096];
            try {
                while (running) {
                    int count = recorder.read(buffer, 0, buffer.length);
                    if (count > 0) {
                        output.write(buffer, 0, count);
                    } else if (count < 0) {
                        break;
                    }
                }
            } catch (Exception error) {
                Log.e("CaturoMic", "tulis audio gagal", error);
            }
        }, "caturo-wav");
        writer.start();
    }

    static String stop(Activity activity) {
        if (recorder == null) {
            return null;
        }
        running = false;
        try {
            if (writer != null) {
                writer.join();
            }
        } catch (InterruptedException error) {
            Thread.currentThread().interrupt();
        }
        try {
            recorder.stop();
        } catch (IllegalStateException error) {
            Log.e("CaturoMic", "stop gagal", error);
        }
        recorder.release();
        recorder = null;
        String path = null;
        if (output != null) {
            try {
                long total = output.length();
                int data = (int) Math.max(0, Math.min(Integer.MAX_VALUE, total - 44));
                output.seek(0);
                output.write(wavHeader(data));
                path = new File(activity.getFilesDir(), "audio/rekam.wav").getAbsolutePath();
            } catch (Exception error) {
                Log.e("CaturoMic", "header WAV gagal", error);
            } finally {
                try {
                    output.close();
                } catch (Exception ignored) {
                }
                output = null;
            }
        }
        writer = null;
        return path;
    }

    private static byte[] wavHeader(int data) {
        ByteBuffer buffer = ByteBuffer.allocate(44).order(ByteOrder.LITTLE_ENDIAN);
        buffer.put("RIFF".getBytes(StandardCharsets.US_ASCII));
        buffer.putInt(36 + data);
        buffer.put("WAVE".getBytes(StandardCharsets.US_ASCII));
        buffer.put("fmt ".getBytes(StandardCharsets.US_ASCII));
        buffer.putInt(16);
        buffer.putShort((short) 1);
        buffer.putShort((short) 1);
        buffer.putInt(RATE);
        buffer.putInt(RATE * 2);
        buffer.putShort((short) 2);
        buffer.putShort((short) 16);
        buffer.put("data".getBytes(StandardCharsets.US_ASCII));
        buffer.putInt(data);
        return buffer.array();
    }
}
