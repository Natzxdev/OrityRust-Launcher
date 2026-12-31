// Copyright © 2026 Modification by Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher) from Starling (https://github.com/starling-client/starling).
// Licensed under the PolyForm Shield License 1.0.0 with the Starling Additional Terms (see LICENSE); code that predates that licence stays MIT (see LICENSES/).
package com.Natzxdev.OrityRustLauncher;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.AlertDialog;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.database.Cursor;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.provider.OpenableColumns;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * What runs before the game (OrityRustActivity) when it is handed something, in a process and a
 * task of its own: a file opened with OrityRust or shared to it (a resource pack, a world, a mod,
 * the prepared resources) is copied into the game's import inbox, which the game installs from
 * (crates/horizon-client/src/import.rs); and a restart the game asked for starts it again once
 * its old process has ended.
 */
public final class LauncherActivity extends Activity {
    /** The game's process id: start the game again once it has ended. */
    static final String AFTER = "com.Natzxdev.OrityRustLauncher.AFTER";
    /** What the restart screen says while the game starts again (OrityRustActivity.restart). */
    static final String MESSAGE = "com.Natzxdev.OrityRustLauncher.MESSAGE";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Intent intent = getIntent();
        final int after = intent == null ? 0 : intent.getIntExtra(AFTER, 0);
        Uri file = handedFile(intent);
        if (after != 0) {
            showRestarting(intent.getStringExtra(MESSAGE));
            new Thread(new Runnable() {
                @Override
                public void run() {
                    // A few seconds at most: the game saves and ends as its activity finishes.
                    for (int i = 0; i < 100 && alive(after); i++) {
                        try {
                            Thread.sleep(50);
                        } catch (InterruptedException e) {
                            break;
                        }
                    }
                    runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            play();
                        }
                    });
                }
            }, "starling-restart").start();
        } else if (file != null) {
            final AlertDialog copying =
                    new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
                            .setMessage("Handing the file to OrityRust...")
                            .setCancelable(false)
                            .show();
            receive(this, file, new Runnable() {
                @Override
                public void run() {
                    copying.dismiss();
                    play();
                }
            });
        } else if (StartupRecovery.interrupted(this)) {
            startActivity(new Intent(this, DiagnosticsActivity.class)
                    .putExtra(StartupRecovery.RECOVERY, true));
            finish();
        } else {
            play();
        }
    }

    /**
     * Whether this app's process `pid` still runs, as Android lists it. On some phones /proc stops
     * showing it while it is still ending; GameActivity asked for then goes to that process and
     * nothing starts (Starling 27733daefe).
     */
    private boolean alive(int pid) {
        ActivityManager manager = (ActivityManager) getSystemService(Context.ACTIVITY_SERVICE);
        if (manager != null) {
            try {
                java.util.List<ActivityManager.RunningAppProcessInfo> running =
                        manager.getRunningAppProcesses();
                if (running != null) {
                    for (ActivityManager.RunningAppProcessInfo process : running) {
                        if (process.pid == pid) {
                            return true;
                        }
                    }
                }
            } catch (RuntimeException e) {
                // /proc, then.
            }
        }
        return new File("/proc/" + pid).exists();
    }

    private void play() {
        // The game's own task (singleTask): it stays in the recents, this one does not.
        Intent game = new Intent(this, GameActivity.class);
        game.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        startActivity(game);
        finish();
        // Straight into the game's black first frame, no window animation between.
        overridePendingTransition(0, 0);
    }

    /**
     * While the game starts again (a world whose mods are not the running ones): a screen of its
     * own, black, landscape and without bars as the game is, so the phone does not show what is
     * under this see-through activity between the two processes, as if the game had closed.
     */
    @SuppressWarnings("deprecation")
    private void showRestarting(String message) {
        // Android 8.0 refuses an orientation to a see-through activity (it throws).
        if (Build.VERSION.SDK_INT != Build.VERSION_CODES.O) {
            try {
                setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE);
            } catch (IllegalStateException e) {
                // As it is, then.
            }
        }
        // The game says why it starts again (the world's mods, the launcher...); else, generic.
        setContentView(new RestartView(this,
                message != null && !message.isEmpty() ? message : "Starting OrityRust again…",
                restartLook(this)));
        View decor = getWindow().getDecorView();
        // Over the camera cutout too, as the game's window is: else a black strip on that side.
        if (Build.VERSION.SDK_INT >= 28) {
            android.view.WindowManager.LayoutParams attributes = getWindow().getAttributes();
            attributes.layoutInDisplayCutoutMode =
                    android.view.WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(attributes);
        }
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController bars = decor.getWindowInsetsController();
            if (bars != null) {
                bars.hide(WindowInsets.Type.systemBars());
                bars.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            decor.setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    | View.SYSTEM_UI_FLAG_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
    }

    /**
     * The launcher's colours as the game kept them before asking for the restart (android.rs
     * `keep_restart_look`): background, plate, plate border, accent, text, muted text and bar
     * track. Horizon Android's default dark theme when there are none.
     */
    private static int[] restartLook(Context context) {
        int[] look = {0xFF13111C, 0xFF1E1A2B, 0xFF5A5468, 0xFF8B78F0, 0xFFF5F2FC, 0xFFA39BBF,
                0xFF2C2839};
        File file = new File(context.getFilesDir(), "restart-look");
        try (FileInputStream in = new FileInputStream(file)) {
            byte[] bytes = new byte[256];
            int n = in.read(bytes);
            String[] parts = new String(bytes, 0, Math.max(n, 0), "UTF-8").trim().split(" ");
            if (parts.length == look.length) {
                int[] read = new int[look.length];
                for (int i = 0; i < read.length; i++) {
                    read[i] = (int) Long.parseLong(parts[i], 16);
                }
                return read;
            }
        } catch (Exception e) {
            // The default look, then.
        }
        return look;
    }

    /**
     * The restart screen: Horizon Android's launcher intro as it ends (android_control_theme.rs
     * `draw_horizon_intro`, its first frame in the new process), the bar moving until the game
     * is back, and the game's line under it.
     */
    private static final class RestartView extends View {
        private final String message;
        private final int[] look;
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF rect = new RectF();
        // Reused for the logo: onDraw runs every frame of the restart screen.
        private final Paint logoPaint = new Paint(Paint.FILTER_BITMAP_FLAG);
        private final RectF logoRect = new RectF();
        private final long start = SystemClock.uptimeMillis();

        RestartView(Context context, String message, int[] look) {
            super(context);
            this.message = message;
            this.look = look;
        }

        private static int alpha(int color, float a) {
            return (Math.round((color >>> 24) * a) << 24) | (color & 0x00FFFFFF);
        }

        private void rounded(float x, float y, float w, float h, float r, int color) {
            paint.setStyle(Paint.Style.FILL);
            paint.setColor(color);
            rect.set(x, y, x + w, y + h);
            canvas.drawRoundRect(rect, r, r, paint);
        }

        private void stroke(float x, float y, float w, float h, float r, float width, int color) {
            paint.setStyle(Paint.Style.STROKE);
            paint.setStrokeWidth(width);
            paint.setColor(color);
            rect.set(x, y, x + w, y + h);
            canvas.drawRoundRect(rect, r, r, paint);
        }

        /** Text centred on `cx` with its top at `top`, as the launcher's `text_centered`. */
        private void text(String s, float cx, float top, float size, Typeface face, int color) {
            paint.setStyle(Paint.Style.FILL);
            paint.setTypeface(face);
            paint.setTextSize(size);
            paint.setTextAlign(Paint.Align.CENTER);
            paint.setColor(color);
            canvas.drawText(s, cx, top - paint.ascent(), paint);
        }

        private Canvas canvas;
        private android.graphics.Bitmap logo;
        private boolean logoTried;

        private android.graphics.Bitmap logoBitmap() {
            if (!logoTried) {
                logoTried = true;
                try {
                    String[] parts = {
                        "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",
                    };
                    StringBuilder sb = new StringBuilder();
                    for (String p : parts) {
                        sb.append(p);
                    }
                    byte[] data = android.util.Base64.decode(sb.toString(), android.util.Base64.DEFAULT);
                    logo = android.graphics.BitmapFactory.decodeByteArray(data, 0, data.length);
                } catch (RuntimeException ignored) {
                    logo = null;
                }
            }
            return logo;
        }


        @Override
        protected void onDraw(Canvas canvas) {
            this.canvas = canvas;
            int bg = look[0], plate = look[1], plateBorder = look[2], accent = look[3];
            int textColor = look[4], muted = look[5], track = look[6];
            float width = getWidth(), height = getHeight();
            // The launcher's units: its screen is about 450 of them tall in landscape.
            float u = Math.max(height / 450f, 1f);
            float w = width / u, h = height / u;
            canvas.drawColor(bg);
            // Play sends a blank message: only the background while the game starts.
            if (message.trim().isEmpty()) {
                return;
            }

            float cx = w * 0.5f;
            float cy = Math.max(110f, Math.min(h * 0.37f, h - 150f));
            float size = Math.max(64f, Math.min(h * 0.19f, 88f));
            // The mark: OrityRust's cube logo.
            android.graphics.Bitmap logoImage = logoBitmap();
            if (logoImage != null) {
                float lh = size * 1.9f * u;
                float lw = lh * logoImage.getWidth() / logoImage.getHeight();
                logoRect.set(cx * u - lw / 2f, cy * u - lh / 2f, cx * u + lw / 2f, cy * u + lh / 2f);
                canvas.drawBitmap(logoImage, null, logoRect, logoPaint);
            }

            float titleY = cy + size * 0.68f;
            text("ORITYRUST", cx * u, titleY * u, 24f * u,
                    Typeface.create("sans-serif-medium", Typeface.BOLD), textColor);
            float subY = titleY + 32f;
            text("RUST EDITION  •  ANDROID LAUNCHER", cx * u, subY * u, 11.5f * u,
                    Typeface.create("sans-serif-medium", Typeface.NORMAL), alpha(muted, 0.9f));
            // Android is switching processes, so there is no percentage to report.
            float t = (SystemClock.uptimeMillis() - start) / 1000f;
            float bw = Math.max(180f, Math.min(w * 0.34f, 260f)), bh = 6f;
            float bx = cx - bw / 2, by = subY + 28f;
            rounded(bx * u, by * u, bw * u, bh * u, 3f * u, track);
            float segment = bw * 0.30f;
            float phase = 0.5f - 0.5f * (float) Math.cos(t * Math.PI);
            rounded((bx + (bw - segment) * phase) * u, by * u, segment * u, bh * u,
                    3f * u, accent);
            text(message, cx * u, (by + 12f) * u, 11f * u, Typeface.DEFAULT, alpha(muted, 0.88f));
            postInvalidateOnAnimation();
        }
    }

    /** The file an "Open with" or a share hands to Horizon, if any. */
    @SuppressWarnings("deprecation")
    private static Uri handedFile(Intent intent) {
        if (intent == null) {
            return null;
        }
        if (Intent.ACTION_VIEW.equals(intent.getAction())) {
            return intent.getData();
        }
        if (Intent.ACTION_SEND.equals(intent.getAction())) {
            return intent.getParcelableExtra(Intent.EXTRA_STREAM);
        }
        return null;
    }

    /**
     * Copy a file into the game's import inbox as `name.part`, renamed to `name` once complete,
     * on a thread of its own; then `done` on the UI thread (if any).
     */
    static void receive(final Activity activity, final Uri file, final Runnable done) {
        final File inbox = new File(activity.getFilesDir(), "import-inbox");
        final String name = displayName(activity, file);
        new Thread(new Runnable() {
            @Override
            public void run() {
                inbox.mkdirs();
                File part = new File(inbox, name + ".part");
                try (InputStream in = activity.getContentResolver().openInputStream(file);
                        OutputStream out = new FileOutputStream(part)) {
                    if (in == null) {
                        throw new java.io.IOException("nothing to read");
                    }
                    byte[] buffer = new byte[1 << 16];
                    for (int n; (n = in.read(buffer)) > 0; ) {
                        out.write(buffer, 0, n);
                    }
                } catch (Exception e) {
                    part.delete();
                    android.util.Log.w("starling", "could not receive " + name, e);
                }
                if (part.exists() && !part.renameTo(new File(inbox, name))) {
                    part.delete();
                }
                if (done != null) {
                    activity.runOnUiThread(done);
                }
            }
        }, "starling-receive").start();
    }

    /** The file's name as the app it came from shows it, without folders. */
    private static String displayName(Context context, Uri file) {
        String name = null;
        try (Cursor cursor = context.getContentResolver().query(
                file, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                name = cursor.getString(0);
            }
        } catch (Exception e) {
            // A file:// or an odd provider: the path below.
        }
        if (name == null) {
            name = file.getLastPathSegment();
        }
        if (name == null || name.isEmpty()) {
            name = "imported";
        }
        name = name.replaceAll("[/\\\\:*?\"<>|]", "_");
        // ".part" is the inbox's mark for a file still arriving.
        return name.endsWith(".part") ? name + "_" : name;
    }
}
