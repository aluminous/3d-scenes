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
import android.view.ViewGroup;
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
    /** Shares of the screen's resolution. 0: as the phone manages. The same as on the pages, see controls/web/hands.js. */
    private static final float[] RESOLUTIONS = { 0, 0.5f, 0.67f, 0.77f, 1 };
    private Scene scene;
    private SharedPreferences chosen, general; // for this scene, and for the app
    private Stage stage;
    private SurfaceView view;
    private View hour, rays, baked, gsr2, hdr; // all but the first: switches for what the scene can do besides, if it can
    private TextView speed, aboutRays, aboutBaked;
    private FrameLayout root;
    private Hands hands;
    private Panel panel; // or a Drawer, on phones that can't show the panel
    private boolean measuring;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        String id = getIntent().getStringExtra("scene"), from = getComponentName().getClassName();
        if (from.contains(ALIAS)) id = from.substring(from.indexOf(ALIAS) + ALIAS.length());
        scene = Scene.find(this, id);
        chosen = scene.chosen(this);
        general = getSharedPreferences("app", MODE_PRIVATE);
        getWindow().setDecorFitsSystemWindows(false);

        root = new FrameLayout(this);
        root.setBackgroundColor(scene.color);
        view = new SurfaceView(this);
        view.setContentDescription(scene.name);
        view.getHolder().addCallback(this);
        view.setOnTouchListener((v, e) -> { stage.touch(e, v.getWidth(), v.getHeight()); return true; });
        root.addView(view, new FrameLayout.LayoutParams(-1, -1));
        stage = new Stage(this, scene, view);
        if (scene.byHand()) {
            stage.control();
            view.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO); // what lies over it has the name
            hands = new Hands(this, scene, stage);
            root.addView(hands, new FrameLayout.LayoutParams(-1, -1));
            hands.post(hands::requestFocus);
        }
        speed = Ui.text(this, "", 13, Color.WHITE);
        speed.setFontFeatureSettings("tnum");
        speed.setBackground(Ui.round(this, 0x80000000, 10));
        int in = Ui.dp(this, 10);
        speed.setPadding(in, in * 7 / 10, in, in * 7 / 10);
        FrameLayout corner = new FrameLayout(this);
        corner.addView(speed, new FrameLayout.LayoutParams(-2, -2));
        Ui.inset(corner, in);
        FrameLayout.LayoutParams at = new FrameLayout.LayoutParams(-2, -2);
        at.topMargin = Ui.dp(this, 130); // the panel has its title there
        root.addView(corner, at);
        try { panel(); }
        catch (RuntimeException e) { panel = null; } // a phone without a WebView
        if (panel == null) addDrawer();
        setContentView(root);
        lastCrash();
    }
    private void addDrawer() {
        Drawer drawer = drawer();
        if (hands != null) drawer.onMove = hands::makeWay;
        root.addView(drawer, new FrameLayout.LayoutParams(-1, -1));
        drawer.requestApplyInsets(); // when it takes over from the panel, the others have been told of the bars long ago
    }
    private void panel() {
        panel = new Panel(this, scene, new Panel.Page() {
            @Override public void act(String what) {
                switch (what) {
                    case "use": use(); break;
                    case "benchmark": bench(); break;
                    case "license": license(); break;
                    case "overlay": watch(true); break;
                }
            }
            @Override public void aside(boolean on) {
                if (hands == null) return;
                hands.makeWay(on ? 0 : 1);
                if (on) hands.requestFocus();
            }
            @Override public void fail(String why) {
                if (panel == null || isDestroyed()) return;
                android.util.Log.w("scenes", why + " The drawer takes over.");
                root.removeView(panel);
                panel.close();
                panel = null;
                addDrawer();
                if (hands != null) hands.onTap = hands.onH = () -> {};
                if ((scene.can & Scene.TRACED) != 0) view.post(able);
            }
        });
        root.addView(panel, new FrameLayout.LayoutParams(-1, -1));
        if (hands == null) return;
        hands.onTap = panel::tapped;
        hands.onH = panel::toggle;
    }
    @Override protected void onStart() {
        super.onStart();
        measuring = false;
        chosen.registerOnSharedPreferenceChangeListener(fallen);
        fell("");
        stage.show(true);
        watch(true);
        view.postDelayed(check, 4000);
        if ((scene.can & Scene.TRACED) != 0) view.post(able);
        if (panel != null) panel.onResume();
    }
    @Override protected void onStop() {
        if (panel != null) panel.onPause();
        view.removeCallbacks(check);
        view.removeCallbacks(able);
        watch(false);
        stage.show(false);
        chosen.unregisterOnSharedPreferenceChangeListener(fallen); // what happens out of sight is told in onStart
        if (measuring) stage.trim(); // the benchmark gets the memory
        super.onStop();
    }
    @Override protected void onDestroy() { if (panel != null) { root.removeView(panel); panel.close(); panel = null; } stage.close(); super.onDestroy(); }
    @Override public void surfaceCreated(SurfaceHolder h) {}
    @Override public void surfaceChanged(SurfaceHolder h, int format, int width, int height) { stage.window(h, width, height); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { stage.noWindow(); }

    private Drawer drawer() {
        LinearLayout list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.addView(Ui.text(this, scene.about, 14, Ui.SOFT));
        if (scene.byHand()) list.addView(note(scene.controls()));
        list.addView(note("The home and the lock screen each keep what is chosen here when you set the wallpaper. To change one, set it again. Detail, resolution, frames a second and the like count for both at once."));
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
        if (scene.resolution) {
            float now = chosen.getFloat("resolution", 0);
            int at = 0;
            for (int i = 0; i < RESOLUTIONS.length; i++) if (RESOLUTIONS[i] == now) at = i;
            list.addView(Ui.choice(this, "Resolution", new String[] { "Dynamic", "50 %", "67 %", "77 %", "100 %" }, at, i -> chosen.edit().putFloat("resolution", RESOLUTIONS[i]).apply()));
            list.addView(note("Dynamic draws as many pixels as the phone can in time. The others are shares of the screen's, along an edge."));
        }
        int fps = chosen.getInt("fps", 30);
        float highest = Stage.highest(getDisplay());
        String[] rates = highest > 61 ? new String[] { "30", "60", "Highest, " + Math.round(highest) } : new String[] { "30", "60" };
        list.addView(Ui.choice(this, "Frames a second", rates, fps == 30 ? 0 : fps == 60 || rates.length < 3 ? 1 : 2, i -> chosen.edit().putInt("fps", i == 0 ? 30 : i == 1 ? 60 : 0).apply()));
        if ((scene.can & Scene.RAYS) != 0) {
            list.addView(rays = extra(Scene.names(Scene.RAYS), "rays"));
            list.addView(aboutRays = note("True reflections, soft shadows and light from all sides. Much more work for the phone."));
        }
        if ((scene.can & Scene.BAKED) != 0) {
            list.addView(baked = extra(Scene.names(Scene.BAKED), "baked"));
            list.addView(aboutBaked = note("Light from all sides, as rays find it, but looked for only when the sun has moved on. Hardly any more work. Ray tracing takes its place."));
        }
        if ((scene.can & Scene.GSR2) != 0) {
            list.addView(gsr2 = extra(Scene.names(Scene.GSR2), "gsr2"));
            TextView about = note("Draws fewer pixels and fills in the others: less work for the phone, and a little softer. Snapdragon Game Super Resolution 2, by Qualcomm. Tap here for its license.");
            about.setOnClickListener(v -> license());
            list.addView(about);
        }
        if (scene.bright(getDisplay())) {
            list.addView(hdr = extra(Scene.names(Scene.HDR), "hdr"));
            list.addView(note("The sun and lamps are brighter than white, as far as the screen goes. Only here in the app: Android has no HDR for live wallpapers."));
        }

        list.addView(Ui.choice(this, "Show the speed, for every scene", new String[] { "Off", "On" }, general.getBoolean("speed", false) ? 1 : 0, i -> { general.edit().putBoolean("speed", i == 1).apply(); watch(true); }));
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, Ui.dp(this, 48));
        at.topMargin = Ui.dp(this, 16);
        list.addView(Ui.quiet(this, "Benchmark", v -> bench()), at);
        return new Drawer(this, Ui.text(this, scene.name, 22, Color.WHITE), list, Ui.button(this, "Set as wallpaper", v -> use()), this::free);
    }

    private void bench() { measuring = true; startActivity(new Intent(this, BenchPage.class).putExtra("scene", scene.id)); }
    private void license() { message("The license of GSR 2", Scene.asset(this, "gsr2-license.txt")); }
    private View extra(String name, String key) { return Ui.choice(this, name, new String[] { "Off", "On" }, chosen.getBoolean(key, false) ? 1 : 0, i -> {
        SharedPreferences.Editor e = chosen.edit();
        Scene.choose(e, key, i == 1);
        e.apply();
        // the other one of the two may be off now
        if (key.equals("rays")) baked = again(baked, Scene.names(Scene.BAKED), "baked");
        if (key.equals("baked")) rays = again(rays, Scene.names(Scene.RAYS), "rays");
    }); }
    /** Puts a switch up once more, as it is set now. */
    private View again(View old, String name, String key) {
        if (old == null) return null; // the panel sees it by itself
        ViewGroup list = (ViewGroup) old.getParent();
        View now = extra(name, key);
        int at = list.indexOfChild(old);
        list.removeViewAt(at);
        list.addView(now, at);
        return now;
    }
    /** A few words under a control. */
    private TextView note(String s) {
        TextView t = Ui.text(this, s, 13, Ui.SOFT);
        t.setPadding(0, Ui.dp(this, 6), 0, 0);
        return t;
    }
    /** Whether rays can be traced turns out once the scene has its graphics device. */
    private final Runnable able = new Runnable() {
        @Override public void run() {
            int can = stage.extras();
            if (can < 0) view.postDelayed(this, 500);
            else if ((can & Scene.TRACED) == 0) {
                if (chosen.getBoolean("rays", false) || chosen.getBoolean("baked", false)) { // a quick finger, or the driver has changed its mind
                    chosen.edit().putBoolean("rays", false).putBoolean("baked", false).apply();
                    rays = again(rays, Scene.names(Scene.RAYS), "rays");
                    baked = again(baked, Scene.names(Scene.BAKED), "baked");
                }
                String why = "This phone's graphics chip can't trace rays, or its driver doesn't say so.";
                if (panel != null) panel.noRays(why);
                else {
                    if (rays != null) { Ui.off(rays); aboutRays.setText(why); }
                    if (baked != null) { Ui.off(baked); aboutBaked.setText(why); }
                }
            }
        }
    };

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
            if (s != null && s[4] > 0) speed.setText(String.format(Locale.ROOT, "%.0f frames a second\nlongest gap %.0f ms\ngraphics %s\nprocessor %.1f ms\npicture %.0f x %.0f", s[0], s[1], s[3] > 0 ? String.format(Locale.ROOT, "%.1f ms", s[3]) : "not known", s[2], s[4], s[5]) + (stage.brightness() > 0 ? String.format(Locale.ROOT, "\nHDR, up to %.1f x white", stage.brightness()) : ""));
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
    /** A scene that stopped the app may have left the reason in a file. */
    private void lastCrash() {
        File f = scene.crashFile(this);
        String why = "";
        try { if (f.exists()) why = new String(Files.readAllBytes(f.toPath())); }
        catch (IOException e) { /* nothing to show */ }
        f.delete();
        if (!fell(why) && !why.isEmpty()) message(scene.name + " stopped last time", why);
    }
    /** An extra may be taken back while the page is open, by this copy of the scene or by the wallpaper. */
    private final SharedPreferences.OnSharedPreferenceChangeListener fallen = (p, key) -> { if ("fell".equals(key)) fell(""); };
    /** Tells if an extra has been taken back, see Scene.takeBack, and shows its switch as it is now. */
    private boolean fell(String crash) {
        int which = chosen.getInt("fell", 0);
        if (which == 0) return false;
        String loss = chosen.getString("why", "");
        chosen.edit().remove("fell").remove("why").apply();
        if (which == Scene.RAYS) rays = again(rays, Scene.names(which), "rays");
        else if (which == Scene.BAKED) baked = again(baked, Scene.names(which), "baked");
        else if (which == Scene.GSR2) gsr2 = again(gsr2, Scene.names(which), "gsr2");
        else hdr = again(hdr, Scene.names(which), "hdr");
        String title = Scene.names(which) + " is switched off again";
        String text = (loss.isEmpty() ? "The app stopped shortly after " + scene.name + " had started with it." : "The graphics chip gave up on " + scene.name + " with it.")
            + " Perhaps this phone's graphics driver can't do it well enough. You can switch it on once more.";
        if (loss.isEmpty()) message(title, crash.isEmpty() ? text : text + "\n\n" + crash);
        else new Thread(() -> { String all = text + "\n\n" + loss + driver(); runOnUiThread(() -> message(title, all)); }).start();
        return true;
    }
    private void message(String title, String text) {
        if (isFinishing() || isDestroyed()) return;
        new AlertDialog.Builder(this).setTitle(title).setMessage(text).setPositiveButton("OK", null)
            .setNeutralButton("Copy", (d, w) -> Ui.copy(this, title, text)).show();
    }
}
