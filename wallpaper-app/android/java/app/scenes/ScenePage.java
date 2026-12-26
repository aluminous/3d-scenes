package app.scenes;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.WallpaperManager;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Insets;
import android.os.Bundle;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowMetrics;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.BufferedReader;
import java.io.File;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.file.Files;
import java.util.ArrayDeque;
import java.util.Deque;
import java.util.Locale;
import java.util.regex.Pattern;

/** One scene, playing, with its settings in a drawer. Android's wallpaper screen opens it too, through an alias per scene named Settings_id. */
public class ScenePage extends Activity implements SurfaceHolder.Callback {
    private static final String ALIAS = "Settings_";
    private Scene scene;
    private SharedPreferences chosen, general; // for this scene, and for the app
    private Stage stage;
    private SurfaceView view;
    private View hour;
    private TextView speed;
    private boolean measuring;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        String id = getIntent().getStringExtra("scene"), from = getComponentName().getClassName();
        if (from.contains(ALIAS)) id = from.substring(from.indexOf(ALIAS) + ALIAS.length());
        scene = Scene.find(this, id);
        chosen = scene.chosen(this);
        general = getSharedPreferences("app", MODE_PRIVATE);
        getWindow().setDecorFitsSystemWindows(false);

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(scene.color);
        view = new SurfaceView(this);
        view.setContentDescription(scene.name);
        view.getHolder().addCallback(this);
        view.setOnTouchListener((v, e) -> {
            stage.touch(e, v.getWidth(), v.getHeight());
            stage.hand(e, v.getWidth(), v.getHeight());
            return true;
        });
        root.addView(view, new FrameLayout.LayoutParams(-1, -1));
        speed = Ui.text(this, "", 13, Color.WHITE);
        speed.setFontFeatureSettings("tnum");
        speed.setBackground(Ui.round(this, 0x80000000, 10));
        int in = Ui.dp(this, 10);
        speed.setPadding(in, in * 7 / 10, in, in * 7 / 10);
        FrameLayout corner = new FrameLayout(this);
        corner.addView(speed, new FrameLayout.LayoutParams(-2, -2));
        Ui.inset(corner, in);
        root.addView(corner, new FrameLayout.LayoutParams(-2, -2));
        root.addView(drawer(), new FrameLayout.LayoutParams(-1, -1));
        setContentView(root);
        stage = new Stage(this, scene);
        lastCrash();
    }
    @Override protected void onStart() { super.onStart(); measuring = false; stage.show(true); watch(true); view.postDelayed(check, 4000); }
    @Override protected void onStop() {
        view.removeCallbacks(check);
        watch(false);
        stage.show(false);
        if (measuring) stage.trim(); // the benchmark gets the memory
        super.onStop();
    }
    @Override protected void onDestroy() { stage.close(); super.onDestroy(); }
    @Override public void surfaceCreated(SurfaceHolder h) {}
    @Override public void surfaceChanged(SurfaceHolder h, int format, int width, int height) { stage.window(h, width, height); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { stage.noWindow(); }

    private View drawer() {
        LinearLayout list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.addView(Ui.text(this, scene.about, 14, Ui.SOFT));
        if (scene.hand) list.addView(Ui.text(this, "Drag the picture to look around. Two fingers move you over it, and closer when they spread. Tap twice to go back.", 14, Ui.SOFT));
        for (Scene.Setting s : scene.settings) {
            float now = chosen.getFloat(Scene.key(s), s.first);
            list.addView(s.choices != null
                ? Ui.choice(this, s.name, s.choices, Math.round(now), i -> chosen.edit().putFloat(Scene.key(s), i).apply())
                : Ui.slider(this, s.name, s.from, s.to, now, v -> chosen.edit().putFloat(Scene.key(s), v).apply()));
        }
        if (scene.hour) {
            int day = chosen.getInt("day", Scene.REAL_TIME);
            list.addView(Ui.choice(this, "Time of day", new String[] { "Real time", "Fixed", "Fast" }, day, i -> {
                chosen.edit().putInt("day", i).apply();
                hour.setVisibility(i == Scene.FIXED ? View.VISIBLE : View.GONE);
            }));
            hour = Ui.slider(this, "Hour", 0, 24, chosen.getFloat("hour", 12), v -> chosen.edit().putFloat("hour", Math.min(v, 23.99f)).apply());
            hour.setVisibility(day == Scene.FIXED ? View.VISIBLE : View.GONE);
            list.addView(hour);
        }
        if (scene.moves()) list.addView(Ui.choice(this, "Move with the phone", new String[] { "On", "Off" }, chosen.getBoolean("motion", true) ? 0 : 1, i -> chosen.edit().putBoolean("motion", i == 0).apply()));
        list.addView(Ui.choice(this, "Detail", new String[] { "Low", "Medium", "High" }, chosen.getInt("quality", 1), i -> chosen.edit().putInt("quality", i).apply()));
        list.addView(Ui.choice(this, "Frames a second", new String[] { "30", "60" }, chosen.getInt("fps", 30) == 60 ? 1 : 0, i -> chosen.edit().putInt("fps", i == 1 ? 60 : 30).apply()));

        list.addView(Ui.choice(this, "Show the speed, for every scene", new String[] { "Off", "On" }, general.getBoolean("speed", false) ? 1 : 0, i -> { general.edit().putBoolean("speed", i == 1).apply(); watch(true); }));
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, Ui.dp(this, 48));
        at.topMargin = Ui.dp(this, 16);
        list.addView(Ui.quiet(this, "Benchmark", v -> { measuring = true; startActivity(new Intent(this, BenchPage.class).putExtra("scene", scene.id)); }), at);
        return new Drawer(this, Ui.text(this, scene.name, 22, Color.WHITE), list, Ui.button(this, "Set as wallpaper", v -> use()), this::free);
    }

    /** Measures while the page is on show and the overlay is wanted. */
    private void watch(boolean shown) {
        boolean on = shown && general.getBoolean("speed", false);
        speed.setVisibility(on ? View.VISIBLE : View.GONE);
        speed.setText("Measuring");
        speed.removeCallbacks(tell);
        stage.watch(on);
        if (on) speed.postDelayed(tell, 1000);
    }
    private final Runnable tell = new Runnable() {
        @Override public void run() {
            float[] s = stage.speed();
            if (s != null && s[4] > 0) speed.setText(String.format(Locale.ROOT, "%.0f frames a second\nlongest gap %.0f ms\ngraphics %s\nprocessor %.1f ms\n%.0f x %.0f", s[0], s[1], s[3] > 0 ? String.format(Locale.ROOT, "%.1f ms", s[3]) : "not known", s[2], s[4], s[5]));
            speed.postDelayed(this, 1000);
        }
    };

    /** The height between the system bars. The display's own number counts the bars from Android 15 on, and did not before. */
    private int free() {
        WindowMetrics m = getWindowManager().getCurrentWindowMetrics();
        Insets s = Ui.bars(m.getWindowInsets());
        return m.getBounds().height() - s.top - s.bottom;
    }

    /** Android shows its own preview, and asks whether it is for the home screen, the lock screen or both. */
    private void use() {
        Intent i = new Intent(WallpaperManager.ACTION_CHANGE_LIVE_WALLPAPER).putExtra(WallpaperManager.EXTRA_LIVE_WALLPAPER_COMPONENT, scene.wallpaper(this));
        try { startActivity(i); }
        catch (RuntimeException e) {
            try { startActivity(new Intent(WallpaperManager.ACTION_LIVE_WALLPAPER_CHOOSER)); }
            catch (RuntimeException e2) { message("This phone has no live wallpaper screen", "Look for " + scene.name + " under live wallpapers in the phone's own wallpaper settings."); }
        }
    }

    private final Runnable check = new Runnable() {
        @Override public void run() {
            String p = stage.problem();
            if (p != null) new Thread(() -> { String all = p + driver(); runOnUiThread(() -> message(scene.name + (stage.frames() == 0 ? " can't be shown" : p.contains("refused") ? " is missing something" : ": a note about this phone"), all)); }).start();
            else if (stage.frames() < 150) view.postDelayed(this, 4000); // some things turn out only while it plays
        }
    };
    /** What the graphics driver has said about it: warnings and errors of this app in the phone's log, which every app may read for itself. */
    private static String driver() {
        StringBuilder s = new StringBuilder();
        try {
            Process log = new ProcessBuilder("logcat", "-d", "-t", "400", "-v", "tag", "--pid", String.valueOf(android.os.Process.myPid()), "*:W").redirectErrorStream(true).start();
            try (BufferedReader in = new BufferedReader(new InputStreamReader(log.getInputStream()))) {
                Deque<String> last = new ArrayDeque<>();
                for (String line; (line = in.readLine()) != null; ) {
                    if (!DRIVER.matcher(line).find()) continue;
                    if (last.size() == 12) last.removeFirst();
                    last.add(line.length() > 300 ? line.substring(0, 300) : line);
                }
                for (String line : last) s.append('\n').append(line);
            }
        } catch (IOException e) { /* then without */ }
        return s.length() == 0 ? "" : "\n\nFrom the graphics driver:" + s;
    }
    private static final Pattern DRIVER = Pattern.compile("^[WEF]/[^:]*(adreno|vulkan|vk|gsl|qgl|llvm|gpu|mali|libEGL|kgsl)", Pattern.CASE_INSENSITIVE);
    /** A scene that stopped the app left the reason in a file. */
    private void lastCrash() {
        File f = scene.crashFile(this);
        if (!f.exists()) return;
        try { message(scene.name + " stopped last time", new String(Files.readAllBytes(f.toPath()))); }
        catch (IOException e) { /* nothing to show */ }
        f.delete();
    }
    private void message(String title, String text) {
        if (isFinishing()) return;
        new AlertDialog.Builder(this).setTitle(title).setMessage(text).setPositiveButton("OK", null)
            .setNeutralButton("Copy", (d, w) -> Ui.copy(this, title, text)).show();
    }
}
