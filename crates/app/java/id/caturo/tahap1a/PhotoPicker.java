package id.caturo.tahap1a;

import android.app.Activity;
import android.content.ContentResolver;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Matrix;
import android.media.ExifInterface;
import android.net.Uri;
import android.util.Log;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

public final class PhotoPicker {
    public static final int REQUEST_PICK_PHOTO = 1002;
    private static final int MAX_SIDE = 1600;

    private PhotoPicker() {
    }

    public static void pickPhoto() {
        try {
            Activity activity = MainActivity.instance;
            if (activity == null) {
                Log.e("CaturoPicker", "activity null");
                return;
            }
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.setType("image/*");
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            activity.startActivityForResult(intent, REQUEST_PICK_PHOTO);
        } catch (Exception error) {
            Log.e("CaturoPicker", "pickPhoto failed", error);
            throw error;
        }
    }

    public static void handleResult(Activity activity, Uri uri) {
        if (uri == null) {
            return;
        }
        try {
            ContentResolver resolver = activity.getContentResolver();
            String type = resolver.getType(uri);
            if (type == null || !type.startsWith("image/")) {
                throw new Exception("File bukan gambar");
            }
            File dir = new File(activity.getFilesDir(), "photos");
            if (!dir.exists() && !dir.mkdirs()) {
                throw new Exception("Gagal membuat folder photos");
            }
            File target = new File(dir, "struk-" + System.currentTimeMillis() + ".jpg");
            Bitmap bitmap = loadBounded(resolver, uri);
            if (bitmap == null) {
                throw new Exception("Gambar gagal dibaca");
            }
            try (InputStream exifStream = resolver.openInputStream(uri)) {
                if (exifStream != null) {
                    bitmap = rotateByExif(exifStream, bitmap);
                }
            }
            int side = Math.max(bitmap.getWidth(), bitmap.getHeight());
            if (side > MAX_SIDE) {
                float scale = (float) MAX_SIDE / side;
                bitmap = Bitmap.createScaledBitmap(bitmap,
                        Math.max(1, Math.round(bitmap.getWidth() * scale)),
                        Math.max(1, Math.round(bitmap.getHeight() * scale)), true);
            }
            try (OutputStream out = new FileOutputStream(target)) {
                if (!bitmap.compress(Bitmap.CompressFormat.JPEG, 90, out)) {
                    throw new Exception("Gagal menyimpan gambar");
                }
            }
            bitmap.recycle();
            ((MainActivity) activity).onImageSelected(
                    target.getAbsolutePath(), activity.getFilesDir().getAbsolutePath());
        } catch (Exception error) {
            String message = error.getMessage();
            ((MainActivity) activity).onImageSelected(
                    "ERROR: " + (message == null ? "gangguan tidak diketahui" : message), "");
        }
    }

    private static Bitmap loadBounded(ContentResolver resolver, Uri uri) throws IOException {
        BitmapFactory.Options bounds = new BitmapFactory.Options();
        bounds.inJustDecodeBounds = true;
        try (InputStream stream = resolver.openInputStream(uri)) {
            if (stream == null) {
                return null;
            }
            BitmapFactory.decodeStream(stream, null, bounds);
        }
        int side = Math.max(bounds.outWidth, bounds.outHeight);
        int sample = side > MAX_SIDE ? Math.max(1, side / MAX_SIDE) : 1;
        BitmapFactory.Options options = new BitmapFactory.Options();
        options.inSampleSize = sample;
        try (InputStream stream = resolver.openInputStream(uri)) {
            if (stream == null) {
                return null;
            }
            return BitmapFactory.decodeStream(stream, null, options);
        }
    }

    private static Bitmap rotateByExif(InputStream stream, Bitmap bitmap) throws IOException {
        ExifInterface exif = new ExifInterface(stream);
        int orientation = exif.getAttributeInt(
                ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL);
        int degrees;
        switch (orientation) {
            case ExifInterface.ORIENTATION_ROTATE_90:
                degrees = 90;
                break;
            case ExifInterface.ORIENTATION_ROTATE_180:
                degrees = 180;
                break;
            case ExifInterface.ORIENTATION_ROTATE_270:
                degrees = 270;
                break;
            default:
                return bitmap;
        }
        Matrix matrix = new Matrix();
        matrix.postRotate(degrees);
        Bitmap rotated = Bitmap.createBitmap(bitmap, 0, 0, bitmap.getWidth(), bitmap.getHeight(), matrix, true);
        bitmap.recycle();
        return rotated;
    }
}
