package app.scenes;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.WallpaperManager;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Insets;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.view.Gravity;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowMetrics;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.io.File;
import java.io.IOException;
import java.nio.file.Files;

/** One scene, playing, with its settings over the lower part. Android's wallpaper screen opens it too, through an alias per scene named Settings_id. */
public class ScenePage extends Activity implements SurfaceHolder.Callback {
    private static final String ALIAS = "Settings_";
    private Scene scene;
    private SharedPreferences chosen;
    private Stage stage;
    private SurfaceView view;
    private View panel, hour;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        String id = getIntent().getStringExtra("scene"), from = getComponentName().getClassName();
        if (from.contains(ALIAS)) id = from.substring(from.indexOf(ALIAS) + ALIAS.length());
        scene = Scene.find(this, id);
        chosen = scene.chosen(this);
        getWindow().setDecorFitsSystemWindows(false);

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(scene.color);
        view = new SurfaceView(this);
        view.setContentDescription(scene.name + ". Tap to hide or show the settings.");
        view.getHolder().addCallback(this);
        view.setOnClickListener(v -> panel.setVisibility(panel.getVisibility() == View.VISIBLE ? View.GONE : View.VISIBLE));
        view.setOnTouchListener((v, e) -> { stage.touch(e, v.getWidth(), v.getHeight()); return false; });
        root.addView(view, new FrameLayout.LayoutParams(-1, -1));
        panel = panel();
        root.addView(panel, new FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL));
        setContentView(root);
        stage = new Stage(this, scene);
        lastCrash();
    }
    @Override protected void onStart() { super.onStart(); stage.show(true); view.postDelayed(check, 4000); }
    @Override protected void onStop() { view.removeCallbacks(check); stage.show(false); super.onStop(); }
    @Override protected void onDestroy() { stage.close(); super.onDestroy(); }
    @Override public void surfaceCreated(SurfaceHolder h) {}
    @Override public void surfaceChanged(SurfaceHolder h, int format, int width, int height) { stage.window(h, width, height); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { stage.noWindow(); }

    private View panel() {
        LinearLayout list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.addView(Ui.text(this, scene.name, 22, Color.WHITE));
        TextView about = Ui.text(this, scene.about, 14, Ui.SOFT);
        about.setPadding(0, Ui.dp(this, 2), 0, 0);
        list.addView(about);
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

        // measured each time, as the phone may turn: the settings scroll once they would cover half the screen, and stay narrow on a wide one
        ScrollView scroll = new ScrollView(this) {
            @Override protected void onMeasure(int w, int h) { super.onMeasure(w, MeasureSpec.makeMeasureSpec(free() * 45 / 100, MeasureSpec.AT_MOST)); }
        };
        scroll.addView(list);
        LinearLayout p = new LinearLayout(this) {
            @Override protected void onMeasure(int w, int h) { super.onMeasure(MeasureSpec.makeMeasureSpec(Math.min(MeasureSpec.getSize(w), Ui.dp(ScenePage.this, 480)), MeasureSpec.EXACTLY), h); }
        };
        p.setOrientation(LinearLayout.VERTICAL);
        GradientDrawable back = new GradientDrawable();
        back.setColor(0xE614181F);
        float r = Ui.dp(this, 24);
        back.setCornerRadii(new float[] { r, r, r, r, 0, 0, 0, 0 });
        p.setBackground(back);
        p.setClickable(true);
        int side = Ui.dp(this, 20);
        p.setPadding(side, side, side, 0);
        p.setOnApplyWindowInsetsListener((v, in) -> { // clear of the bars and the camera cutout: beside them, and with the panel's color below
            Insets s = Ui.bars(in);
            FrameLayout.LayoutParams at = (FrameLayout.LayoutParams) v.getLayoutParams();
            at.setMargins(s.left, 0, s.right, 0);
            v.setLayoutParams(at);
            v.setPadding(side, side, side, Ui.dp(this, 14) + s.bottom);
            return in;
        });
        p.addView(scroll);
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, Ui.dp(this, 52));
        at.topMargin = Ui.dp(this, 14);
        p.addView(Ui.button(this, "Set as wallpaper", v -> use()), at);
        return p;
    }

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
            if (p != null) message(scene.name + " can't be shown", p);
            else if (stage.frames() == 0) view.postDelayed(this, 4000);
        }
    };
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
            .setNeutralButton("Copy", (d, w) -> getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText(title, text))).show();
    }
}
