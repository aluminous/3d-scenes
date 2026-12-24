package app.archipelago;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.WallpaperManager;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.ComponentName;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.ColorStateList;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.graphics.drawable.StateListDrawable;
import android.os.Build;
import android.os.Bundle;
import android.view.Gravity;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.widget.*;
import java.io.File;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;

/** The app's one screen: the scene itself, with its settings in a panel over the lower part. */
public class Main extends Activity implements SurfaceHolder.Callback {
    private static final int INK = 0xFF0B2A55, SUN = 0xFFFFD58A, SOFT = 0xFFC5D6EE;
    private SharedPreferences set;
    private FrameLayout root;
    private SurfaceView view;
    private Stage stage;
    private View panel;
    private boolean shown, testing;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        set = Stage.settings(this);
        getWindow().setDecorFitsSystemWindows(false);
        root = new FrameLayout(this);
        setContentView(root);
        panel = panel();
        root.addView(panel, place());
        root.setOnApplyWindowInsetsListener((v, in) -> {
            android.graphics.Insets s = in.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            ((ScrollView) panel).getChildAt(0).setPadding(dp(20), dp(18), dp(20), dp(14) + s.bottom);
            return in;
        });
        String crash = read(Stage.crashFile(this));
        if (crash != null) {
            Stage.crashFile(this).delete();
            message("The scene stopped last time", crash, null);
        }
    }
    /** The panel lies along the bottom, no wider than reads well. */
    private FrameLayout.LayoutParams place() { return new FrameLayout.LayoutParams(Math.min(getResources().getDisplayMetrics().widthPixels, dp(480)), -2, Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL); }
    @Override public void onConfigurationChanged(android.content.res.Configuration c) { super.onConfigurationChanged(c); panel.setLayoutParams(place()); }
    private void start() {
        stage = new Stage(this);
        view = new SurfaceView(this);
        view.setContentDescription("The scene. Tap to hide or show the settings.");
        view.setOnClickListener(v -> panel.setVisibility(panel.getVisibility() == View.VISIBLE ? View.GONE : View.VISIBLE));
        view.getHolder().addCallback(this);
        root.addView(view, 0, new FrameLayout.LayoutParams(-1, -1));
        stage.show(true);
    }
    private void stop() {
        if (stage == null) return;
        root.removeView(view); // takes its window away first
        stage.close();
        stage = null;
    }
    @Override protected void onStart() { super.onStart(); shown = true; if (!testing) start(); }
    /** Out of sight, the app gives back all its graphics memory: the wallpaper has its own copy. */
    @Override protected void onStop() { shown = false; stop(); super.onStop(); }
    @Override public void surfaceCreated(SurfaceHolder h) {}
    @Override public void surfaceChanged(SurfaceHolder h, int format, int width, int height) { if (stage != null) stage.window(h, width, height); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { if (stage != null) stage.noWindow(); }

    private View panel() {
        LinearLayout p = new LinearLayout(this);
        p.setOrientation(LinearLayout.VERTICAL);
        GradientDrawable back = new GradientDrawable();
        back.setColor(0xE60B2A55);
        float r = dp(24);
        back.setCornerRadii(new float[] { r, r, r, r, 0, 0, 0, 0 });
        p.setBackground(back);
        p.setClickable(true);
        choice(p, "Time of day", "day", 0, new String[] { "Real time", "10 min day", "1 min day" }, 0, 600, 60);
        choice(p, "Detail", "detail", 1, new String[] { "Low", "Medium", "High", "Ultra" }, 0, 1, 2, 3);
        choice(p, "Frame rate", "fps", 30, new String[] { "30", "60" }, 30, 60);
        choice(p, "Squalls", "squalls", 0, new String[] { "Off", "A few", "Many" }, 0, 1, 2);
        LinearLayout row = row(p, "Clouds");
        SeekBar bar = new SeekBar(this);
        bar.setMax(100);
        bar.setProgress(set.getInt("cover", 50));
        bar.setContentDescription("Clouds");
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override public void onProgressChanged(SeekBar s, int v, boolean user) { if (user) put("cover", v); }
            @Override public void onStartTrackingTouch(SeekBar s) {}
            @Override public void onStopTrackingTouch(SeekBar s) {}
        });
        row.addView(bar, new LinearLayout.LayoutParams(0, dp(44), 1));
        LinearLayout more = row(p, null);
        more.addView(button("New islands", false, v -> put("seed", 1 + (int) (Math.random() * 9999))), new LinearLayout.LayoutParams(0, dp(48), 1));
        LinearLayout.LayoutParams next = new LinearLayout.LayoutParams(0, dp(48), 1);
        next.leftMargin = dp(10);
        more.addView(button("Speed test", false, v -> test()), next);
        LinearLayout.LayoutParams wide = new LinearLayout.LayoutParams(-1, dp(52));
        wide.topMargin = dp(12);
        p.addView(button("Set as wallpaper", true, v -> use()), wide);
        ScrollView all = new ScrollView(this);
        all.addView(p);
        return all;
    }
    private LinearLayout row(LinearLayout p, String label) {
        LinearLayout row = new LinearLayout(this);
        row.setGravity(Gravity.CENTER_VERTICAL);
        if (label != null) {
            TextView t = new TextView(this);
            t.setText(label);
            t.setTextColor(SOFT);
            t.setTextSize(14);
            row.addView(t, new LinearLayout.LayoutParams(dp(92), -2));
        }
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, -2);
        at.topMargin = dp(8);
        p.addView(row, at);
        return row;
    }
    private void choice(LinearLayout p, String label, String key, int first, String[] names, int... values) {
        RadioGroup g = new RadioGroup(this);
        g.setOrientation(LinearLayout.HORIZONTAL);
        g.setContentDescription(label);
        int now = set.getInt(key, first);
        for (int i = 0; i < names.length; i++) {
            RadioButton b = new RadioButton(this);
            int value = values[i];
            b.setId(View.generateViewId());
            b.setText(names[i]);
            b.setTextSize(14);
            b.setGravity(Gravity.CENTER);
            b.setPadding(0, 0, 0, 0);
            b.setButtonDrawable(null);
            StateListDrawable s = new StateListDrawable();
            s.addState(new int[] { android.R.attr.state_checked }, round(0xFFFFFFFF, 12));
            s.addState(new int[] {}, round(0x24FFFFFF, 12));
            b.setBackground(s);
            b.setTextColor(new ColorStateList(new int[][] { { android.R.attr.state_checked }, {} }, new int[] { INK, Color.WHITE }));
            RadioGroup.LayoutParams at = new RadioGroup.LayoutParams(0, dp(44), 1);
            if (i > 0) at.leftMargin = dp(6);
            g.addView(b, at);
            if (value == now) b.setChecked(true);
            b.setOnClickListener(v -> put(key, value));
        }
        row(p, label).addView(g, new LinearLayout.LayoutParams(0, -2, 1));
    }
    private Button button(String text, boolean main, View.OnClickListener go) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextSize(16);
        b.setStateListAnimator(null);
        b.setTextColor(main ? INK : Color.WHITE);
        b.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33000000), round(main ? SUN : 0x24FFFFFF, 26), null));
        b.setOnClickListener(go);
        return b;
    }
    private GradientDrawable round(int color, int radius) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(color);
        d.setCornerRadius(dp(radius));
        return d;
    }
    private int dp(float v) { return Math.round(v * getResources().getDisplayMetrics().density); }
    private void put(String key, int v) { set.edit().putInt(key, v).apply(); }

    private void use() {
        Intent i = new Intent(WallpaperManager.ACTION_CHANGE_LIVE_WALLPAPER).putExtra(WallpaperManager.EXTRA_LIVE_WALLPAPER_COMPONENT, new ComponentName(this, Wallpaper.class));
        try { startActivity(i); }
        catch (RuntimeException e) {
            try { startActivity(new Intent(WallpaperManager.ACTION_LIVE_WALLPAPER_CHOOSER)); }
            catch (RuntimeException e2) { message("This phone has no live wallpaper screen", "Look for Archipelago under Live wallpapers in the phone's own wallpaper settings.", null); }
        }
    }

    /** Times the engine with nothing else drawing, then shows the result with the picture it drew. */
    private void test() {
        stop();
        testing = true;
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        panel.setVisibility(View.GONE);
        TextView wait = new TextView(this);
        wait.setText("Testing, about 20 seconds.\nLeave the app open.");
        wait.setTextSize(20);
        wait.setGravity(Gravity.CENTER);
        root.addView(wait, new FrameLayout.LayoutParams(-1, -1));
        File file = new File(getCacheDir(), "test.rgba");
        new Thread(() -> {
            String text;
            Bitmap pic = null;
            try {
                text = Native.bench(file.getPath(), getIntent().getBooleanExtra("quick", false) ? 1 : 4);
                if (file.exists()) {
                    ByteBuffer d = ByteBuffer.wrap(Files.readAllBytes(file.toPath())).order(ByteOrder.LITTLE_ENDIAN);
                    pic = Bitmap.createBitmap(d.getInt(), d.getInt(), Bitmap.Config.ARGB_8888);
                    pic.copyPixelsFromBuffer(d);
                    text += "\npicture: " + compare(pic);
                }
            } catch (Exception e) { text = "The test could not run: " + e; }
            file.delete();
            String result = text + "\n" + Build.MANUFACTURER + " " + Build.MODEL + ", Android " + Build.VERSION.RELEASE;
            Bitmap shot = pic;
            runOnUiThread(() -> {
                testing = false;
                if (isDestroyed()) return;
                getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                root.removeView(wait);
                panel.setVisibility(View.VISIBLE);
                if (shown) start();
                message("Speed test result", result, shot);
            });
        }).start();
    }
    /** How far the picture is from the same view drawn on another computer. */
    private String compare(Bitmap a) {
        BitmapFactory.Options o = new BitmapFactory.Options();
        o.inScaled = false;
        Bitmap b = BitmapFactory.decodeResource(getResources(), R.drawable.reference, o);
        int w = a.getWidth(), h = a.getHeight();
        if (b == null || b.getWidth() != w || b.getHeight() != h) return "sizes differ";
        int[] p = new int[w * h], q = new int[w * h];
        a.getPixels(p, 0, w, 0, 0, w, h);
        b.getPixels(q, 0, w, 0, 0, w, h);
        long sum = 0; int same = 0, off = 0;
        for (int i = 0; i < p.length; i++) {
            int top = 0;
            for (int s = 0; s < 24; s += 8) { int d = Math.abs((p[i] >> s & 255) - (q[i] >> s & 255)); sum += d; top = Math.max(top, d); }
            if (top <= 2) same++;
            if (top > 32) off++;
        }
        return String.format(java.util.Locale.US, "average difference %.2f of 255, %.1f%% of pixels match, %.2f%% clearly differ", sum / 3.0 / p.length, same * 100.0 / p.length, off * 100.0 / p.length);
    }
    private void message(String title, String text, Bitmap pic) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(24), dp(12), dp(24), 0);
        TextView t = new TextView(this);
        t.setText(text);
        t.setTextIsSelectable(true);
        t.setTextSize(13);
        box.addView(t);
        if (pic != null) {
            ImageView i = new ImageView(this);
            i.setImageBitmap(pic);
            i.setAdjustViewBounds(true);
            i.setContentDescription("The picture drawn in the test");
            LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, dp(320));
            at.topMargin = dp(12);
            box.addView(i, at);
        }
        ScrollView s = new ScrollView(this);
        s.addView(box);
        new AlertDialog.Builder(this).setTitle(title).setView(s).setNegativeButton("Close", null)
            .setPositiveButton("Copy text", (d, w) -> getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Archipelago", text))).show();
    }
    private static String read(File f) { try { return f.exists() ? new String(Files.readAllBytes(f.toPath())) : null; } catch (Exception e) { return null; } }
}
