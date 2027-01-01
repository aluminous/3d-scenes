package app.scenes;

import android.content.ComponentName;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Color;
import android.os.Build;
import android.view.Display;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Scanner;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** What the app knows of one scene: its scene.json, and what was chosen for it. */
final class Scene {
    /** A slider when choices is null. */
    static final class Setting { String id, name; String[] choices; float from, to, first; }
    /** One thing that the scene wants compared in its benchmark, on top of what every scene has. hour is NaN if it stays as it was chosen. */
    static final class Trial { String name; float hour; int extras; }

    static final int REAL_TIME = 0, FIXED = 1, FAST = 2;
    static final int FAST_DAY = 600; // seconds
    /** Extras: what some scenes can do on some phones, if it is switched on. The same bits as in adapter/abi.rs. */
    static final int RAYS = 1, GSR2 = 2, HDR = 8, BAKED = 16;
    /** Those that need a graphics chip that can trace rays. Only one of them can be on. */
    static final int TRACED = RAYS | BAKED;
    /** From this bit on, each leaves out one part of what a scene does with rays. */
    private static final int PARTS = 8;

    String id, name, about;
    /** All of its scene.json, for Panel. */
    final String json;
    int color;
    boolean hour, tilt, down, page, touch;
    /** What can be done by hand while the scene has the whole screen to itself. walk: with a thumb stick. */
    boolean look, zoom, walk, fly;
    /** Whether it can draw at another resolution than its own choice. */
    boolean resolution;
    /** The extras that it can do. */
    int can;
    final List<Setting> settings = new ArrayList<>();
    /** What these are called together, or null if there are none. */
    String trialsName;
    final List<Trial> trials = new ArrayList<>();

    private static List<Scene> all;

    /** Every scene in the app, in the order of the picker. */
    static synchronized List<Scene> all(Context c) {
        if (all == null) {
            try {
                JSONArray a = new JSONArray(asset(c, "scenes.json"));
                List<Scene> list = new ArrayList<>();
                for (int i = 0; i < a.length(); i++) list.add(new Scene(a.getJSONObject(i)));
                for (Scene s : list) s.recover(c);
                all = list;
            } catch (JSONException e) { throw new IllegalStateException(e); } // the build checks this file
        }
        return all;
    }
    static Scene find(Context c, String id) {
        for (Scene s : all(c)) if (s.id.equals(id)) return s;
        return all(c).get(0);
    }

    /** A text that comes with the app. */
    static String asset(Context c, String name) {
        try (InputStream in = c.getAssets().open(name)) { return new Scanner(in, "UTF-8").useDelimiter("\\A").next(); }
        catch (IOException e) { throw new IllegalStateException(e); }
    }

    private Scene(JSONObject o) throws JSONException {
        id = o.getString("id");
        name = o.getString("name");
        json = o.toString();
        about = o.getString("about");
        color = Color.parseColor(o.getString("color"));
        String uses = o.getJSONArray("uses").toString();
        hour = uses.contains("\"hour\"");
        tilt = uses.contains("\"tilt\"");
        down = uses.contains("\"down\"");
        page = uses.contains("\"page\"");
        touch = uses.contains("\"touch\"");
        look = uses.contains("\"look\"");
        zoom = uses.contains("\"zoom\"");
        walk = uses.contains("\"walk\"");
        fly = uses.contains("\"fly\"");
        resolution = uses.contains("\"resolution\"");
        can = (uses.contains("\"rays\"") ? RAYS : 0) | (uses.contains("\"baked\"") ? BAKED : 0) | (uses.contains("\"gsr2\"") ? GSR2 : 0) | (uses.contains("\"hdr\"") ? HDR : 0);
        JSONArray a = o.getJSONArray("settings");
        for (int i = 0; i < a.length(); i++) {
            JSONObject s = a.getJSONObject(i);
            Setting t = new Setting();
            t.id = s.optString("id");
            t.name = s.getString("name");
            t.first = (float) s.getDouble("default");
            JSONArray names = s.optJSONArray("choices");
            if (names != null) {
                t.choices = new String[names.length()];
                for (int k = 0; k < t.choices.length; k++) t.choices[k] = names.getString(k);
            } else {
                t.from = (float) s.getDouble("from");
                t.to = (float) s.getDouble("to");
            }
            settings.add(t);
        }
        JSONObject b = o.optJSONObject("benchmark");
        if (b == null) return;
        trialsName = b.getString("name");
        JSONArray parts = b.getJSONArray("parts"), cases = b.getJSONArray("cases");
        for (int i = 0; i < cases.length(); i++) {
            JSONObject c = cases.getJSONObject(i);
            Trial t = new Trial();
            t.name = c.getString("name");
            t.hour = (float) c.optDouble("hour", Double.NaN);
            JSONArray with = c.optJSONArray("with"); // without this, no rays at all
            if (with != null) {
                t.extras = RAYS;
                String names = with.toString();
                for (int k = 0; k < parts.length(); k++) if (!names.contains("\"" + parts.getString(k) + "\"")) t.extras |= 1 << (PARTS + k);
            }
            trials.add(t);
        }
    }

    boolean byHand() { return look || zoom || walk || fly; }
    /** What can be done by hand, in words. */
    String controls() {
        List<String> all = new ArrayList<>();
        if (look) all.add("Drag to look around.");
        if (zoom) all.add("Pinch to come closer.");
        if (walk) all.add("Hold and push in the lower left to move.");
        if (fly) all.add("The arrows on the right go up and down.");
        return String.join(" ", all) + " A keyboard, a mouse or a game controller work, too.";
    }
    boolean moves() { return tilt || down; }
    String library() { return "libscene_" + id + ".so"; }
    ComponentName wallpaper(Context c) { return new ComponentName(c, "app.scenes.Wallpaper_" + id); }
    SharedPreferences chosen(Context c) { return c.getSharedPreferences("scene_" + id, Context.MODE_PRIVATE); }
    static final String HOME = "home", LOCK = "lock";
    /** What concerns the phone more than the picture. There is one choice of these for all screens, so that they can share one running copy of the scene. */
    private static final Set<String> SHARED = Set.of("quality", "fps", "resolution", "rays", "baked", "gsr2", "hdr", "why", "fell");
    /** What was chosen for a wallpaper when it was set, for one screen. What is SHARED is not in here. */
    SharedPreferences chosen(Context c, String screen) { return c.getSharedPreferences("scene_" + id + "_" + screen, Context.MODE_PRIVATE); }
    boolean isSet(Context c, String screen) { return chosen(c, screen).getBoolean("set", false); }
    /** Gives a screen what is chosen on the scene's page just now. */
    void set(Context c, String screen) { copy(chosen(c), chosen(c, screen)); }
    static void copy(SharedPreferences from, SharedPreferences to) {
        SharedPreferences.Editor e = to.edit().clear().putBoolean("set", true);
        for (Map.Entry<String, ?> one : from.getAll().entrySet()) {
            Object v = one.getValue();
            if (SHARED.contains(one.getKey())) continue;
            if (v instanceof Boolean) e.putBoolean(one.getKey(), (Boolean) v);
            else if (v instanceof Integer) e.putInt(one.getKey(), (Integer) v);
            else if (v instanceof Float) e.putFloat(one.getKey(), (Float) v);
        }
        e.apply();
    }
    static String key(Setting s) { return "own " + s.name; }
    float[] values(SharedPreferences p) {
        float[] v = new float[settings.size()];
        for (int i = 0; i < v.length; i++) v[i] = p.getFloat(key(settings.get(i)), settings.get(i).first);
        return v;
    }
    /** Whether the scene can be brighter than a white page on this display, in the app. The call that keeps white as bright as it is elsewhere came with Android 15, and not for wallpapers. */
    boolean bright(Display d) { return (can & HDR) != 0 && Build.VERSION.SDK_INT >= 35 && d.isHdrSdrRatioAvailable(); }
    /** The extras that are switched on, without HDR. */
    int extras(SharedPreferences p) { return can & ((p.getBoolean("rays", false) ? RAYS : p.getBoolean("baked", false) ? BAKED : 0) | (p.getBoolean("gsr2", false) ? GSR2 : 0)); }
    /** Switches an extra on or off. Rays and baked light do the same: the one that was switched on last does it. */
    static void choose(SharedPreferences.Editor e, String key, boolean on) {
        e.putBoolean(key, on);
        if (on && key.equals("rays")) e.putBoolean("baked", false);
        if (on && key.equals("baked")) e.putBoolean("rays", false);
    }
    static String names(int extras) {
        List<String> all = new ArrayList<>();
        if ((extras & RAYS) != 0) all.add("Ray tracing");
        if ((extras & BAKED) != 0) all.add("Baked light");
        if ((extras & GSR2) != 0) all.add("GSR 2");
        if ((extras & HDR) != 0) all.add("HDR");
        return all.isEmpty() ? "None of them" : String.join(" and ", all);
    }

    /** How many copies of the scene are new to their extras. */
    private int onTrial;
    /**
     * Begins or ends a trial. A graphics driver that fails at an extra can take the whole app with it, the wallpaper as well, and would do so again at every start. So there is a file for as long
     * as the scene has not drawn for a while with its extras. If it is still there when the app starts, the app did not survive them, and one is switched off.
     */
    void trial(Context c, boolean on) {
        onTrial += on ? 1 : -1;
        if (onTrial == 0) { trialFile(c).delete(); return; }
        try (FileOutputStream f = new FileOutputStream(trialFile(c))) { f.getFD().sync(); } // some drivers take the whole phone along
        catch (IOException e) { /* then without */ }
    }
    private void recover(Context c) { if (trialFile(c).delete()) takeBack(c, ""); }
    /** Switches an extra off that the graphics driver has failed at. Without a word about which it was, rays are the most daring, and then HDR. The scene's page tells. why: in the driver's words, or empty if the app did not live to hear them. */
    void takeBack(Context c, String why) {
        SharedPreferences p = chosen(c);
        boolean bright = p.getBoolean("hdr", false);
        int on = extras(p), off = bright && (why.startsWith("HDR") || (on & TRACED) == 0) ? HDR : (on & TRACED) != 0 ? on & TRACED : on;
        SharedPreferences.Editor e = p.edit();
        if (off == HDR) e.putBoolean("hdr", false);
        else e.putBoolean("rays", false).putBoolean("baked", false).putBoolean("gsr2", (on & ~off & GSR2) != 0);
        e.putString("why", why).putInt("fell", off).apply();
    }
    private File trialFile(Context c) { return new File(c.getFilesDir(), "trial_" + id); }

    Bitmap thumb(Context c) {
        try (InputStream in = c.getAssets().open("thumb/" + id + ".webp")) { return BitmapFactory.decodeStream(in); }
        catch (IOException e) { return null; }
    }
    /** The last picture on a screen, see Native.still. */
    File stillFile(Context c, String screen) { return new File(c.getCacheDir(), "still_" + id + "_" + screen); }
    File crashFile(Context c) { return new File(c.getFilesDir(), "crash_" + id + ".txt"); }
    /** Compiled shaders, for a quicker start. Android clears this folder whenever the app or the system is updated. */
    File keepFile(Context c) { return new File(c.getCodeCacheDir(), "shaders_" + id + ".bin"); }
}
