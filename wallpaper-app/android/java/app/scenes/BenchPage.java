package app.scenes;

import android.app.Activity;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Rect;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/** Measures how fast scenes can be drawn, changing one thing at a time. The drawing happens out of sight, so the display's own pace does not limit it. */
public class BenchPage extends Activity {
    private static final String[] DETAIL = { "Low", "Medium", "High" };
    private static final String EXTRAS = "Ray tracing, baked light and GSR 2";
    /** A frame that takes longer, in milliseconds, is measured only once: a second turn would tell nothing new, and take long. */
    private static final float SLOW = 200;
    /** One thing to measure, and what came of its two turns. */
    private static final class Case {
        final Scene scene;
        final String name;
        final int quality;
        final float hour;
        final float[] values;
        final int extras;
        final List<float[]> turns = new ArrayList<>(); // frame, processor, width, height, loading
        String problem, note = "";
        boolean slow; // only for the thread that measures
        Case(Scene s, String name, int quality, float hour, float[] values, int extras) { scene = s; this.name = name; this.quality = quality; this.hour = hour; this.values = values; this.extras = extras; }
        float mean(int i) { float sum = 0; for (float[] t : turns) sum += t[i]; return sum / turns.size(); }
    }

    private Scene scene;
    private SharedPreferences chosen;
    private int subject; // 0 detail, then time of day if the scene has it, then its settings, then its extras if it has any, then its own trials, then every scene
    private final List<String> subjects = new ArrayList<>();
    private TextView state;
    private LinearLayout rows;
    private Button run;
    private List<Case> cases = new ArrayList<>();
    private String chip = "";
    private boolean running;
    private volatile boolean stopped;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        scene = Scene.find(this, getIntent().getStringExtra("scene"));
        chosen = scene.chosen(this);
        getWindow().setDecorFitsSystemWindows(false);
        subjects.add("Detail");
        if (scene.hour) subjects.add("Time of day");
        for (Scene.Setting s : scene.settings) subjects.add(s.name);
        if (compared() != 0) subjects.add(EXTRAS);
        if (scene.trialsName != null) subjects.add(scene.trialsName);
        subjects.add("Every scene");

        LinearLayout list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.addView(Ui.text(this, "Benchmark: " + scene.name, 22, Color.WHITE));
        TextView about = Ui.text(this, "Draws out of sight, as fast as the phone can. One thing changes, the rest stays as you set it. Every choice gets two turns, the second in reverse order, so a phone that slows down is fair to all. What is very slow gets only one.", 14, Ui.SOFT);
        about.setPadding(0, Ui.dp(this, 4), 0, 0);
        list.addView(about);
        list.addView(Ui.choice(this, "Compare", subjects.toArray(new String[0]), 0, i -> subject = i));
        run = Ui.button(this, "Start", v -> start());
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, Ui.dp(this, 52));
        at.topMargin = Ui.dp(this, 18);
        list.addView(run, at);
        state = Ui.text(this, "", 14, Ui.SOFT);
        state.setPadding(0, Ui.dp(this, 14), 0, 0);
        list.addView(state);
        rows = new LinearLayout(this);
        rows.setOrientation(LinearLayout.VERTICAL);
        list.addView(rows);
        ScrollView page = new ScrollView(this);
        page.setClipToPadding(false);
        page.addView(list);
        Ui.inset(page, Ui.dp(this, 20));
        setContentView(page);
    }
    @Override protected void onStop() { stopped = true; super.onStop(); } // a scene behind another app must not draw

    private List<Case> cases() {
        List<Case> l = new ArrayList<>();
        int quality = chosen.getInt("quality", 1), first = scene.hour ? 2 : 1, extras = scene.extras(chosen);
        float hour = Stage.hour(chosen);
        float[] now = scene.values(chosen);
        if (subject == 0) for (int i = 0; i < 3; i++) l.add(new Case(scene, DETAIL[i], i, hour, now, extras));
        else if (subject == subjects.size() - 1) for (Scene s : Scene.all(this)) l.add(new Case(s, s.name, quality, Stage.hour(s.chosen(this)), s.values(s.chosen(this)), s.extras(s.chosen(this))));
        else if (subjects.get(subject).equals(EXTRAS)) { for (int e = 0; e <= compared(); e++) if ((e & ~compared()) == 0 && (e & Scene.TRACED) != Scene.TRACED) l.add(new Case(scene, Scene.names(e), quality, hour, now, e)); }
        else if (own()) for (Scene.Trial t : scene.trials) l.add(new Case(scene, t.name, quality, Float.isNaN(t.hour) ? hour : t.hour, now, t.extras));
        else if (subject < first) for (int h = 0; h < 24; h += 6) l.add(new Case(scene, h + ":00", quality, h, now, extras));
        else {
            Scene.Setting s = scene.settings.get(subject - first);
            int n = s.choices != null ? s.choices.length : 3;
            for (int i = 0; i < n; i++) {
                float[] v = now.clone();
                v[subject - first] = s.choices != null ? i : s.from + (s.to - s.from) * i / 2;
                l.add(new Case(scene, s.choices != null ? s.choices[i] : String.format(Locale.ROOT, "%.2f", v[subject - first]), quality, hour, v, extras));
            }
        }
        return l;
    }

    /** The extras that EXTRAS compares. HDR is not one: it is about how bright the picture may get, and is off in everything that is measured here. */
    private int compared() { return scene.can & (Scene.TRACED | Scene.GSR2); }
    private boolean own() { return subjects.get(subject).equals(scene.trialsName); }

    private void start() {
        if (running) return;
        running = true;
        stopped = false;
        cases = cases();
        chip = "";
        String about = about();
        run.setEnabled(false);
        run.setAlpha(0.4f);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        show("Getting ready", about);
        List<Case> all = cases;
        Rect size = getWindowManager().getCurrentWindowMetrics().getBounds();
        float density = getResources().getDisplayMetrics().density;
        new Thread(() -> measure(all, about, size, density), "benchmark").start();
    }
    /** There and back again. A scene stays open for as long as the next turn is its own. */
    private void measure(List<Case> all, String about, Rect size, float density) {
        int n = all.size();
        float seconds = Math.min(Math.max(15f / n, 1.5f), 3);
        long bench = 0;
        Scene open = null;
        for (int k = 0; k < 2 * n && !stopped; k++) {
            Case c = all.get(k < n ? k : 2 * n - 1 - k);
            if (c.problem != null || c.slow) continue;
            String text = "Turn " + (k + 1) + " of " + 2 * n + ": " + c.name;
            runOnUiThread(() -> show(text, about));
            try {
                if (open != c.scene) {
                    if (bench != 0) Native.benchClose(bench);
                    bench = 0;
                    open = c.scene;
                    bench = Native.benchOpen(c.scene.library(), c.scene.crashFile(this).getPath(), c.scene.keepFile(this).getPath(), size.width(), size.height(), density);
                }
                float[] t = Native.benchMeasure(bench, c.quality, c.hour, c.values, c.extras, seconds);
                String name = Native.benchChip(bench), note = Native.benchNote(bench);
                c.slow = t[0] > SLOW;
                runOnUiThread(() -> { c.turns.add(t); c.note = note; chip = name; });
            } catch (IllegalStateException | LinkageError e) {
                if (bench == 0) open = null;
                String why = String.valueOf(e.getMessage());
                c.problem = why;
            }
        }
        if (bench != 0) Native.benchClose(bench);
        runOnUiThread(() -> {
            running = false;
            run.setEnabled(true);
            run.setAlpha(1);
            getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            show(stopped ? "Stopped, because the app was left. Start again for a full result." : "Done" + slowing(), about);
        });
    }
    /** How much slower the second turns were, when that is worth knowing. */
    private String slowing() {
        double sum = 0;
        int n = 0;
        for (Case c : cases) if (c.turns.size() == 2) { sum += Math.log(c.turns.get(1)[0] / c.turns.get(0)[0]); n++; }
        long percent = n == 0 ? 0 : Math.round((Math.exp(sum / n) - 1) * 100);
        return percent < 6 ? "" : ". The phone slowed down on the way: second turns took " + percent + "% longer.";
    }

    private String about() {
        StringBuilder s = new StringBuilder("Compared: ").append(subjects.get(subject));
        boolean every = subject == subjects.size() - 1;
        if (subject != 0) s.append("\nDetail: ").append(DETAIL[chosen.getInt("quality", 1)]);
        if (every) return s.append("\nEach scene with its own settings").toString();
        if (scene.hour && subject != 1 && !own()) { float h = Stage.hour(chosen); s.append(String.format(Locale.ROOT, "\nTime of day: %d:%02d", (int) h, (int) (h * 60) % 60)); }
        float[] v = scene.values(chosen);
        for (int i = 0; i < v.length; i++) {
            Scene.Setting t = scene.settings.get(i);
            if (subject != i + (scene.hour ? 2 : 1)) s.append("\n").append(t.name).append(": ").append(t.choices != null ? t.choices[Math.min(Math.max(Math.round(v[i]), 0), t.choices.length - 1)] : String.format(Locale.ROOT, "%.2f", v[i]));
        }
        int on = scene.extras(chosen);
        if (!subjects.get(subject).equals(EXTRAS) && !own()) for (int e : new int[] { Scene.RAYS, Scene.BAKED, Scene.GSR2 }) if ((scene.can & e) != 0) s.append("\n").append(Scene.names(e)).append((on & e) != 0 ? ": on" : ": off");
        return s.toString();
    }
    private void show(String now, String about) {
        if (isDestroyed()) return;
        state.setText(now);
        rows.removeAllViews();
        float most = 0;
        for (Case c : cases) if (!c.turns.isEmpty()) most = Math.max(most, c.mean(0));
        StringBuilder all = new StringBuilder("3D scenes, benchmark of ").append(scene.name).append("\n").append(about).append("\n\n");
        for (Case c : cases) {
            String big = "\u2013", small = "";
            if (!c.turns.isEmpty()) {
                float ms = c.mean(0);
                float[] a = c.turns.get(0);
                big = String.format(Locale.ROOT, "%.1f ms", ms);
                small = String.format(Locale.ROOT, "%.0f frames a second, processor %.1f ms, picture %.0f x %.0f", 1000 / ms, c.mean(1), a[2], a[3]);
                if (c.turns.size() == 2) small += String.format(Locale.ROOT, ", turns %.1f and %.1f", a[0], c.turns.get(1)[0]);
                if (a[4] > 0) small += String.format(Locale.ROOT, ", ready in %.1f s", a[4]);
            }
            if (!c.note.isEmpty()) small += "\n" + c.note;
            if (c.problem != null) small = c.problem;
            rows.addView(row(c.name, big, small, most > 0 && !c.turns.isEmpty() ? c.mean(0) / most : 0));
            all.append(c.name).append(": ").append(big).append(small.isEmpty() ? "" : " (" + small + ")").append("\n");
        }
        if (running || cases.isEmpty()) return;
        String device = Build.MANUFACTURER + " " + Build.MODEL + ", Android " + Build.VERSION.RELEASE + "\nVulkan on " + chip;
        TextView t = Ui.text(this, device, 13, Ui.SOFT);
        t.setPadding(0, Ui.dp(this, 16), 0, 0);
        rows.addView(t);
        String text = all.append("\n").append(now).append("\n").append(device).toString();
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, Ui.dp(this, 48));
        at.topMargin = Ui.dp(this, 14);
        rows.addView(Ui.quiet(this, "Copy the result", v -> Ui.copy(this, "Benchmark", text)), at);
    }
    private View row(String name, String big, String small, float part) {
        LinearLayout l = new LinearLayout(this), top = new LinearLayout(this), bar = new LinearLayout(this);
        l.setOrientation(LinearLayout.VERTICAL);
        l.setPadding(0, Ui.dp(this, 14), 0, 0);
        top.addView(Ui.text(this, name, 16, Color.WHITE), new LinearLayout.LayoutParams(0, -2, 1));
        top.addView(Ui.text(this, big, 16, Color.WHITE));
        l.addView(top);
        View done = new View(this);
        done.setBackground(Ui.round(this, Ui.ACCENT, 3));
        bar.setBackground(Ui.round(this, Ui.FAINT, 3));
        bar.setWeightSum(1);
        bar.addView(done, new LinearLayout.LayoutParams(0, -1, part));
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, Ui.dp(this, 6));
        at.setMargins(0, Ui.dp(this, 6), 0, Ui.dp(this, 4));
        l.addView(bar, at);
        if (!small.isEmpty()) l.addView(Ui.text(this, small, 13, Ui.SOFT));
        return l;
    }
}
