package id.ciljieh.holostore;

import android.app.Activity;
import android.app.NativeActivity;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.provider.OpenableColumns;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;

/**
 * NativeActivity subclass that only adds two tiny helpers for the Rust core:
 * the system image picker (for payment proof, Bebas Request and Warna) and
 * opening external links in the phone browser.
 */
public class MainActivity extends NativeActivity {
    private static final int REQ_PICK = 43210;

    private static native void onPickerResult(String path, String name, String error);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
    }

    public void startImagePicker() {
        runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    i.addCategory(Intent.CATEGORY_OPENABLE);
                    i.setType("image/*");
                    i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                    startActivityForResult(i, REQ_PICK);
                } catch (Throwable t) {
                    String m = t.getMessage();
                    try {
                        onPickerResult("", "", m == null ? "Picker tidak tersedia" : m);
                    } catch (Throwable ignored) {}
                }
            }
        });
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        if (requestCode != REQ_PICK) {
            super.onActivityResult(requestCode, resultCode, data);
            return;
        }
        if (resultCode != Activity.RESULT_OK || data == null || data.getData() == null) {
            onPickerResult("", "", "cancelled");
            return;
        }
        Uri uri = data.getData();
        String name = "gambar.jpg";
        try {
            Cursor c = getContentResolver().query(uri, null, null, null, null);
            if (c != null) {
                try {
                    if (c.moveToFirst()) {
                        int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                        if (idx >= 0) {
                            String n = c.getString(idx);
                            if (n != null && n.length() > 0) name = n;
                        }
                    }
                } finally {
                    c.close();
                }
            }
        } catch (Throwable ignored) {}

        String mime = null;
        try {
            mime = getContentResolver().getType(uri);
        } catch (Throwable ignored) {}
        String ext = "jpg";
        if ("image/png".equals(mime)) ext = "png";
        else if ("image/webp".equals(mime)) ext = "webp";

        try {
            File out = new File(getCacheDir(), "pick_" + System.currentTimeMillis() + "." + ext);
            InputStream in = getContentResolver().openInputStream(uri);
            if (in == null) {
                onPickerResult("", "", "Gambar tidak bisa dibaca");
                return;
            }
            FileOutputStream fo = new FileOutputStream(out);
            try {
                byte[] buf = new byte[16384];
                long total = 0;
                int r;
                while ((r = in.read(buf)) > 0) {
                    total += r;
                    if (total > 8L * 1024L * 1024L) {
                        throw new Exception("Ukuran gambar terlalu besar");
                    }
                    fo.write(buf, 0, r);
                }
            } finally {
                try { in.close(); } catch (Throwable ignored) {}
                try { fo.close(); } catch (Throwable ignored) {}
            }
            onPickerResult(out.getAbsolutePath(), name, "");
        } catch (Throwable t) {
            String m = t.getMessage();
            onPickerResult("", "", m == null ? "Gagal membaca gambar" : m);
        }
    }

    public void openExternal(final String url) {
        runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    Intent i = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
                    i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                    startActivity(i);
                } catch (Throwable ignored) {}
            }
        });
    }
}
