package app.scenes;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.hardware.display.DisplayManager;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.view.Display;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import java.util.Calendar;

/** One running copy of a scene: gives it a window and keeps it in step with the settings, the clock, the battery and the sensors. Everything here runs on the main thread. */
final class Stage implements SharedPreferences.OnSharedPreferenceChangeListener, SensorEventListener, PowerManager.OnThermalStatusChangedListener, DisplayManager.DisplayListener {
    private static final float SPARING = 20; // frames a second on battery saver, or when the phone is hot
    private static final int ENOUGH = 300; // frames after which an extra has shown that it does no harm

    final Scene scene;
    private final Context context;
    private final Display display;
    private final SharedPreferences chosen;
    private final PowerManager power;
    private final SensorManager sensors;
    /** The battery saver went on or off, or the phone's clock was set or moved to another time zone. */
    private final BroadcastReceiver changes = new BroadcastReceiver() { @Override public void onReceive(Context c, Intent i) { if (player != 0) { look(); clock(); } } };
    private long player;
    private boolean visible, sensing, hot, trying;
    private int extras;
    private long proven; // the number of the frame with which the trial of the extras ends
    private final Handler later = new Handler(Looper.getMainLooper());
    private final Runnable prove = this::prove;

    /** The context must belong to the display it is shown on. */
    Stage(Context c, Scene s) {
        context = c;
        scene = s;
        display = c.getDisplay();
        chosen = s.chosen(c);
        power = c.getSystemService(PowerManager.class);
        sensors = c.getSystemService(SensorManager.class);
        player = Native.open(s.library(), s.color, s.crashFile(c).getPath(), s.keepFile(c).getPath());
        look();
        clock();
        chosen.registerOnSharedPreferenceChangeListener(this);
    }

    void window(SurfaceHolder h, int width, int height) { if (player != 0) Native.window(player, h.getSurface(), width, height, context.getResources().getDisplayMetrics().density); }
    void noWindow() { if (player != 0) Native.window(player, null, 0, 0, 1); }

    void show(boolean on) {
        if (player == 0 || on == visible) return;
        visible = on;
        prove();
        if (on) {
            IntentFilter f = new IntentFilter(PowerManager.ACTION_POWER_SAVE_MODE_CHANGED);
            f.addAction(Intent.ACTION_TIME_CHANGED);
            f.addAction(Intent.ACTION_TIMEZONE_CHANGED);
            context.registerReceiver(changes, f);
            context.getSystemService(DisplayManager.class).registerDisplayListener(this, later);
            onDisplayChanged(display.getDisplayId());
            power.addThermalStatusListener(this); // answers at once with how things stand
            look();
            clock();
        } else {
            context.unregisterReceiver(changes);
            context.getSystemService(DisplayManager.class).unregisterDisplayListener(this);
            power.removeThermalStatusListener(this);
        }
        sense();
        Native.show(player, on);
    }
    void page(float page) { if (player != 0) Native.page(player, page); }
    void touch(MotionEvent e, int width, int height) {
        if (player == 0 || !scene.touch || width < 1 || height < 1) return;
        int a = e.getActionMasked();
        Native.touch(player, e.getX() / width, e.getY() / height, a != MotionEvent.ACTION_UP && a != MotionEvent.ACTION_CANCEL);
    }
    /** From now on it can be controlled by hand, if there is anything to control. */
    void control() { if (player != 0 && scene.byHand()) Native.control(player, scene.walk); }
    void size(float width, float height) { if (player != 0) Native.size(player, width, height); }
    void finger(int id, int by, int phase, float x, float y, long ms) { if (player != 0) Native.finger(player, id, by, phase, x, y, ms); }
    float[] thumb() { return player == 0 ? null : Native.thumb(player); }
    boolean key(String name, boolean down) { return player != 0 && Native.key(player, name, down); }
    void wheel(float down) { if (player != 0) Native.wheel(player, down); }
    void lift(float by) { if (player != 0) Native.lift(player, by); }
    void sticks(float x, float y, float across, float down, float rise) { if (player != 0) Native.sticks(player, x, y, across, down, rise); }
    void pause() { if (player != 0) Native.pause(player); }
    void letGo() { if (player != 0) Native.letGo(player); }
    void trim() { if (player != 0) Native.trim(player); }
    long frames() { return player == 0 ? 0 : Native.frames(player); }
    void watch(boolean on) { if (player != 0) Native.watch(player, on); }
    /** See Native.speed. */
    float[] speed() { return player == 0 ? null : Native.speed(player); }
    String problem() { return player == 0 ? null : Native.problem(player); }
    /** The extras that the scene can do on this phone, or -1 while that is not known yet. */
    int extras() { return player == 0 ? -1 : Native.extras(player); }
    void close() {
        if (player == 0) return;
        show(false);
        chosen.unregisterOnSharedPreferenceChangeListener(this);
        Native.close(player);
        player = 0;
    }

    private void look() {
        float fps = chosen.getInt("fps", 30);
        if (fps == 0) fps = highest(display);
        if (hot || power.isPowerSaveMode()) fps = Math.min(fps, SPARING);
        int now = scene.extras(chosen);
        if (now != extras) { extras = now; proven = frames() + ENOUGH; Native.loss(player); prove(); } // what was lost before is not their fault
        Native.look(player, chosen.getInt("quality", 1), fps, scene.values(chosen), extras, chosen.getFloat("resolution", 0));
    }
    /**
     * Keeps a trial going for as long as the scene is on show and has drawn too little with its extras. It has to begin before the drawing thread hears of them. See Scene.trial.
     * If the graphics device is lost meanwhile, the extra does not get to try again. Rays never quite pass: a chip may hang only once the scene comes to some other place.
     */
    private void prove() {
        later.removeCallbacks(prove);
        boolean still = visible && extras != 0 && frames() < proven, rays = (extras & Scene.RAYS) != 0;
        String loss = still || rays ? Native.loss(player) : null;
        if (loss != null) { scene.takeBack(context, loss); return; } // which leads back here, by way of `look`
        if (still != trying) scene.trial(context, trying = still);
        if (still || visible && rays) later.postDelayed(prove, 500); // sooner than the drawing thread tries again
    }
    private void clock() {
        int day = chosen.getInt("day", Scene.REAL_TIME);
        Native.clock(player, hour(chosen), day == Scene.FIXED ? 0 : day == Scene.FAST ? 24f / Scene.FAST_DAY : 1 / 3600f);
    }
    /** The time of day in a scene at this moment. */
    static float hour(SharedPreferences chosen) {
        int day = chosen.getInt("day", Scene.REAL_TIME);
        if (day == Scene.FIXED) return chosen.getFloat("hour", 12);
        Calendar c = Calendar.getInstance();
        if (day == Scene.FAST) return c.getTimeInMillis() % (Scene.FAST_DAY * 1000L) * 24f / (Scene.FAST_DAY * 1000f);
        return c.get(Calendar.HOUR_OF_DAY) + c.get(Calendar.MINUTE) / 60f + c.get(Calendar.SECOND) / 3600f;
    }
    /** Frames a second that the display can show at its present resolution. */
    static float highest(Display d) {
        Display.Mode now = d.getMode();
        float most = now.getRefreshRate();
        for (Display.Mode m : d.getSupportedModes()) if (m.getPhysicalWidth() == now.getPhysicalWidth() && m.getPhysicalHeight() == now.getPhysicalHeight()) most = Math.max(most, m.getRefreshRate());
        return Math.round(most);
    }
    /** Listens to the motion sensor only while the scene is on show and uses it. */
    private void sense() {
        boolean want = visible && scene.moves() && chosen.getBoolean("motion", true);
        if (want == sensing) return;
        if (want) {
            Sensor s = sensors.getDefaultSensor(Sensor.TYPE_ACCELEROMETER);
            want = s != null && sensors.registerListener(this, s, scene.down ? SensorManager.SENSOR_DELAY_GAME : SensorManager.SENSOR_DELAY_UI);
        } else sensors.unregisterListener(this);
        sensing = want;
    }

    @Override public void onSharedPreferenceChanged(SharedPreferences p, String key) {
        if (player == 0) return;
        look();
        if (key == null || key.equals("day") || key.equals("hour")) clock();
        sense();
    }
    /** Many displays go faster or slower as they are asked to, or to save power. */
    @Override public void onDisplayChanged(int id) { if (player != 0 && id == display.getDisplayId()) Native.screen(player, display.getRefreshRate()); }
    @Override public void onDisplayAdded(int id) {}
    @Override public void onDisplayRemoved(int id) {}
    @Override public void onThermalStatusChanged(int status) {
        hot = status >= PowerManager.THERMAL_STATUS_SEVERE;
        if (player != 0) look();
    }
    /** The sensor's axes belong to the phone. Turn them to the screen's. */
    @Override public void onSensorChanged(SensorEvent e) {
        if (player == 0) return;
        float g = SensorManager.GRAVITY_EARTH, x = e.values[0] / g, y = e.values[1] / g, z = e.values[2] / g;
        switch (display.getRotation()) {
            case Surface.ROTATION_90: Native.sense(player, -y, x, z); break;
            case Surface.ROTATION_180: Native.sense(player, -x, -y, z); break;
            case Surface.ROTATION_270: Native.sense(player, y, -x, z); break;
            default: Native.sense(player, x, y, z);
        }
    }
    @Override public void onAccuracyChanged(Sensor s, int accuracy) {}
}
