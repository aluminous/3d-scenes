package app.scenes;

import android.annotation.SuppressLint;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Insets;
import android.os.Handler;
import android.os.Looper;
import android.view.MotionEvent;
import android.view.WindowInsets;
import android.webkit.JavascriptInterface;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebResourceRequest;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The controls of a scene, in sections, as they are on its web page: controls/web/panel.js in a WebView that lies over the scene and is see-through where it has nothing to show.
 * The page is panel.html, all in one file. It loads nothing else, and has only the calls of `Phone` below. Whatever is chosen goes where Drawer puts it, so both work on the same settings.
 */
@SuppressLint({ "SetJavaScriptEnabled", "ViewConstructor" })
final class Panel extends WebView {
    /** What the panel wants of the page that it is on. All are called on the main thread. */
    interface Page {
        /** A button: "use", "benchmark" or "license". */
        void act(String what);
        /** The controls have been put aside, or have come back. */
        void aside(boolean on);
        /** There can be no panel on this phone. */
        void fail(String why);
    }

    private static final int PATIENCE = 8000; // milliseconds until it has to be there
    private final Scene scene;
    private final SharedPreferences chosen, general;
    private final Page page;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Runnable late = () -> gone("The controls did not come up.");
    private final float dp;
    private final boolean bright;
    private volatile float[] regions = {};
    /** Why rays can't be traced here, or null. */
    private volatile String noRays;
    private boolean ready, over;
    private String safe = "";

    Panel(Context c, Scene scene, Page page) {
        super(c);
        this.scene = scene;
        this.page = page;
        chosen = scene.chosen(c);
        bright = scene.bright(c.getDisplay());
        general = c.getSharedPreferences("app", Context.MODE_PRIVATE);
        dp = getResources().getDisplayMetrics().density;
        setBackgroundColor(0);
        setVerticalScrollBarEnabled(false);
        setHorizontalScrollBarEnabled(false);
        setOverScrollMode(OVER_SCROLL_NEVER);
        getSettings().setJavaScriptEnabled(true);
        getSettings().setAllowFileAccess(false);
        getSettings().setAllowContentAccess(false);
        getSettings().setTextZoom(Math.min(Math.round(getResources().getConfiguration().fontScale * 100), 130));
        addJavascriptInterface(new Phone(), "Phone");
        setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest r) { return true; } // it goes nowhere
            /** Without this the whole app would end along with it. */
            @Override public boolean onRenderProcessGone(WebView v, RenderProcessGoneDetail d) { gone("The controls stopped."); return true; }
        });
        loadDataWithBaseURL("https://scenes.invalid/", Scene.asset(c, "panel.html"), "text/html", "utf-8", null);
        main.postDelayed(late, PATIENCE);
    }

    private void gone(String why) {
        if (over) return;
        over = true;
        main.removeCallbacks(late);
        page.fail(why);
    }
    void close() { over = true; main.removeCallbacks(late); destroy(); }
    private void run(String script) { if (ready && !over) evaluateJavascript(script, null); }
    /** Somebody has tapped the scene, to see it alone. */
    void tapped() { run("controls.tapped()"); }
    void toggle() { requestFocus(); run("controls.toggle()"); }
    void noRays(String why) { noRays = why; }

    /** A finger that comes down beside the controls is for the scene, which lies below. Each finger is asked for by itself. */
    @Override public boolean dispatchTouchEvent(MotionEvent e) { return (e.getActionMasked() != MotionEvent.ACTION_DOWN || on(e.getX(), e.getY())) && super.dispatchTouchEvent(e); }
    @Override public boolean dispatchGenericMotionEvent(MotionEvent e) { return on(e.getX(), e.getY()) && super.dispatchGenericMotionEvent(e); }
    private boolean on(float x, float y) {
        float[] r = regions;
        x /= dp;
        y /= dp;
        for (int i = 0; i + 3 < r.length; i += 4) if (x >= r[i] && x < r[i + 2] && y >= r[i + 1] && y < r[i + 3]) return true;
        return false;
    }

    /** The page keeps clear of the bars by itself, and of the edge where a swipe up leaves the app. */
    @Override public WindowInsets onApplyWindowInsets(WindowInsets in) {
        Insets s = Ui.bars(in), g = in.getInsets(WindowInsets.Type.mandatorySystemGestures());
        safe = "safe(" + s.left / dp + "," + s.top / dp + "," + s.right / dp + "," + Math.max(s.bottom, g.bottom) / dp + ")";
        run(safe);
        return WindowInsets.CONSUMED;
    }

    /** What the page may ask for. Android calls these on a thread of their own. */
    private final class Phone {
        @JavascriptInterface public String about() {
            try { return new JSONObject(scene.json).put("hands", scene.about + " " + scene.controls()).toString(); }
            catch (JSONException e) { throw new IllegalStateException(e); } // the build checks this file
        }
        /** How all of it stands. What is not in here is not shown. */
        @JavascriptInterface public String state() {
            try {
                JSONObject v = new JSONObject(), no = new JSONObject();
                for (Scene.Setting s : scene.settings) v.put(s.id, chosen.getFloat(Scene.key(s), s.first));
                if (scene.hour) {
                    int day = chosen.getInt("day", Scene.REAL_TIME);
                    v.put("day", day);
                    if (day == Scene.FIXED) v.put("hour", chosen.getFloat("hour", 12));
                }
                if (scene.moves()) v.put("motion", on(chosen, "motion", true));
                v.put("quality", chosen.getInt("quality", 1));
                v.put("rate", chosen.getInt("fps", 30));
                if (scene.resolution) v.put("resolution", chosen.getFloat("resolution", 0));
                if ((scene.can & Scene.RAYS) != 0) v.put("rays", on(chosen, "rays", false));
                if ((scene.can & Scene.BAKED) != 0) v.put("baked", on(chosen, "baked", false));
                if ((scene.can & Scene.GSR2) != 0) v.put("gsr2", on(chosen, "gsr2", false)).put("license", 1);
                if (bright) v.put("hdr", on(chosen, "hdr", false));
                v.put("overlay", on(general, "speed", false)).put("benchmark", 1);
                if (noRays != null) no.put("rays", noRays).put("baked", noRays);
                return new JSONObject().put("values", v).put("refuses", no).toString();
            } catch (JSONException e) { throw new IllegalStateException(e); }
        }
        private int on(SharedPreferences p, String key, boolean first) { return p.getBoolean(key, first) ? 1 : 0; }
        @JavascriptInterface public void set(String id, float v) {
            SharedPreferences.Editor e = chosen.edit();
            switch (id) {
                case "day": e.putInt("day", Math.round(v)); break;
                case "hour": e.putFloat("hour", Math.min(v, 23.99f)); break;
                case "motion": case "rays": case "baked": case "gsr2": case "hdr": Scene.choose(e, id, v > 0.5f); break;
                case "quality": e.putInt("quality", Math.round(v)); break;
                case "rate": e.putInt("fps", Math.round(v)); break;
                case "resolution": e.putFloat("resolution", v); break;
                case "overlay": general.edit().putBoolean("speed", v > 0.5f).apply(); main.post(() -> page.act("overlay")); return;
                default: for (Scene.Setting s : scene.settings) if (id.equals(s.id)) e.putFloat(Scene.key(s), v);
            }
            e.apply();
        }
        @JavascriptInterface public void act(String what) { main.post(() -> page.act(what)); }
        @JavascriptInterface public void aside(boolean on) { main.post(() -> page.aside(on)); }
        @JavascriptInterface public void fail(String why) { main.post(() -> gone(why)); }
        @JavascriptInterface public void ready() { main.post(() -> { main.removeCallbacks(late); ready = true; run(safe); }); }
        @JavascriptInterface public void regions(String all) {
            String[] n = all.isEmpty() ? new String[0] : all.split(",");
            float[] r = new float[n.length];
            for (int i = 0; i < r.length; i++) r[i] = Float.parseFloat(n[i]);
            regions = r;
        }
    }
}
