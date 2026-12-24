package app.archipelago;

import android.content.Context;
import android.content.SharedPreferences;
import android.view.SurfaceHolder;
import java.io.File;
import java.util.Calendar;

/** One running copy of the scene: gives it a window and keeps it in step with the settings. */
final class Stage implements SharedPreferences.OnSharedPreferenceChangeListener {
    private final Context context;
    private final SharedPreferences set;
    private long player;

    Stage(Context c) {
        context = c;
        set = settings(c);
        Native.init(crashFile(c).getPath());
        player = Native.open();
        look();
        set.registerOnSharedPreferenceChangeListener(this);
    }
    static SharedPreferences settings(Context c) { return c.getSharedPreferences("look", Context.MODE_PRIVATE); }
    static File crashFile(Context c) { return new File(c.getFilesDir(), "crash.txt"); }

    private void look() {
        Native.look(player, set.getInt("detail", 1), set.getInt("fps", 30), set.getInt("squalls", 0), set.getInt("cover", 50) / 100f, set.getInt("day", 0), set.getInt("seed", 7), hour());
    }
    @Override public void onSharedPreferenceChanged(SharedPreferences s, String key) { if (player != 0) look(); }

    void window(SurfaceHolder h, int width, int height) { if (player != 0) Native.surface(player, h.getSurface(), width, height, context.getResources().getDisplayMetrics().density); }
    void noWindow() { if (player != 0) Native.surface(player, null, 0, 0, 1); }
    void show(boolean on) { if (player != 0) Native.show(player, on ? 1 : 0, hour()); }
    private static float hour() {
        Calendar c = Calendar.getInstance();
        return c.get(Calendar.HOUR_OF_DAY) + c.get(Calendar.MINUTE) / 60f + c.get(Calendar.SECOND) / 3600f;
    }
    void turn(float yaw) { if (player != 0) Native.turn(player, yaw); }
    void close() {
        set.unregisterOnSharedPreferenceChangeListener(this);
        if (player != 0) Native.close(player);
        player = 0;
    }
}
