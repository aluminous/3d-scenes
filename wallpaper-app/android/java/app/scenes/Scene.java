package app.scenes;

import android.content.ComponentName;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Color;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.Scanner;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** What the app knows of one scene: its scene.json, and what was chosen for it. */
final class Scene {
    /** A slider when choices is null. */
    static final class Setting { String name; String[] choices; float from, to, first; }

    static final int REAL_TIME = 0, FIXED = 1, FAST = 2;
    static final int FAST_DAY = 600; // seconds

    String id, name, about;
    int color;
    boolean hour, tilt, down, page, touch, hand;
    final List<Setting> settings = new ArrayList<>();

    private static List<Scene> all;

    /** Every scene in the app, in the order of the picker. */
    static synchronized List<Scene> all(Context c) {
        if (all == null) {
            try (InputStream in = c.getAssets().open("scenes.json")) {
                JSONArray a = new JSONArray(new Scanner(in, "UTF-8").useDelimiter("\\A").next());
                List<Scene> list = new ArrayList<>();
                for (int i = 0; i < a.length(); i++) list.add(new Scene(a.getJSONObject(i)));
                all = list;
            } catch (IOException | JSONException e) { throw new IllegalStateException(e); } // the build checks this file
        }
        return all;
    }
    static Scene find(Context c, String id) {
        for (Scene s : all(c)) if (s.id.equals(id)) return s;
        return all(c).get(0);
    }

    private Scene(JSONObject o) throws JSONException {
        id = o.getString("id");
        name = o.getString("name");
        about = o.getString("about");
        color = Color.parseColor(o.getString("color"));
        String uses = o.getJSONArray("uses").toString();
        hour = uses.contains("\"hour\"");
        tilt = uses.contains("\"tilt\"");
        down = uses.contains("\"down\"");
        page = uses.contains("\"page\"");
        touch = uses.contains("\"touch\"");
        hand = uses.contains("\"hand\"");
        JSONArray a = o.getJSONArray("settings");
        for (int i = 0; i < a.length(); i++) {
            JSONObject s = a.getJSONObject(i);
            Setting t = new Setting();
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
    }

    boolean moves() { return tilt || down; }
    String library() { return "libscene_" + id + ".so"; }
    ComponentName wallpaper(Context c) { return new ComponentName(c, "app.scenes.Wallpaper_" + id); }
    SharedPreferences chosen(Context c) { return c.getSharedPreferences("scene_" + id, Context.MODE_PRIVATE); }
    static String key(Setting s) { return "own " + s.name; }
    float[] values(SharedPreferences p) {
        float[] v = new float[settings.size()];
        for (int i = 0; i < v.length; i++) v[i] = p.getFloat(key(settings.get(i)), settings.get(i).first);
        return v;
    }
    Bitmap thumb(Context c) {
        try (InputStream in = c.getAssets().open("thumb/" + id + ".webp")) { return BitmapFactory.decodeStream(in); }
        catch (IOException e) { return null; }
    }
    File crashFile(Context c) { return new File(c.getFilesDir(), "crash_" + id + ".txt"); }
    /** Compiled shaders, for a quicker start. Android clears this folder whenever the app or the system is updated. */
    File keepFile(Context c) { return new File(c.getCodeCacheDir(), "shaders_" + id + ".bin"); }
}
