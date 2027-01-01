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
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.view.Display;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import java.util.Calendar;
import java.util.function.Consumer;

/** One running copy of a scene: gives it a window and keeps it in step with the settings, the clock, the battery and the sensors. Everything here runs on the main thread. */
final class Stage implements SharedPreferences.OnSharedPreferenceChangeListener, SensorEventListener, PowerManager.OnThermalStatusChangedListener, DisplayManager.DisplayListener {
    private static final float SPARING = 20; // frames a second on battery saver, or when the phone is hot
    private static final float LESS = 0.7f; // the most of a scene's resolution then
    private static final float MILD = 24; // when it is about to get hot, for those who chose no more than 30. The others get 30
    /** How near the phone is to being hot, 1 for hot: from where on to save, and from where on not any more. */
    private static final float WARM = 0.85f, COOL = 0.75f;
    private static final int FEEL = 15000; // milliseconds from one look at that to the next
    /** How many times brighter than a white page a scene is to be at most. */
    private static final float MOST = 4;
    private static final int ENOUGH = 300; // frames after which an extra has shown that it does no harm

    final Scene scene;
    private final Context context;
    private final Display display;
    private final SharedPreferences chosen;
    private SharedPreferences own; // the scene's settings and its time of day: `chosen`, or what was set for a screen
    private final PowerManager power;
    private final SensorManager sensors;
    /** The battery saver went on or off, or the phone's clock was set or moved to another time zone. */
    private final BroadcastReceiver changes = new BroadcastReceiver() { @Override public void onReceive(Context c, Intent i) { if (player != 0) { look(); clock(); } } };
    private long player;
    private final SurfaceView view;
    private final boolean canBright;
    private float asked; // the view for how bright
    private final Consumer<Display> brighter = d -> bright();
    private boolean visible, sensing, hot, warm, warming, trying;
    private int extras;
    private long proven; // the number of the frame with which the trial of the extras ends
    private final Handler later = new Handler(Looper.getMainLooper());
    private final Runnable prove = this::prove, feel = this::feel;

    /** The context must belong to the display it is shown on. view: what the app shows it in; a wallpaper has none, and so no HDR. */
    Stage(Context c, Scene s) { this(c, s, null); }
    Stage(Context c, Scene s, SurfaceView v) {
        context = c;
        scene = s;
        view = v;
        display = c.getDisplay();
        canBright = view != null && s.bright(display);
        own = chosen = s.chosen(c);
        power = c.getSystemService(PowerManager.class);
        sensors = c.getSystemService(SensorManager.class);
        player = Native.open(s.library(), s.color, s.crashFile(c).getPath(), s.keepFile(c).getPath());
        look();
        clock();
        chosen.registerOnSharedPreferenceChangeListener(this);
    }

    void window(SurfaceHolder h, int width, int height) { if (player != 0) Native.window(player, h.getSurface(), width, height, context.getResources().getDisplayMetrics().density); }
    void noWindow() { if (player != 0) Native.window(player, null, 0, 0, 1); }

    /** From now on it plays on another screen, with what was set for that. Call `show` next. goOn: that is the same, so nothing has to stop. */
    void move(String screen, SurfaceHolder h, int width, int height, float page, boolean goOn) {
        if (player == 0) return;
        if (!goOn) show(false);
        if (own != chosen) own.unregisterOnSharedPreferenceChangeListener(this);
        own = scene.chosen(context, screen);
        own.registerOnSharedPreferenceChangeListener(this);
        Native.still(player, scene.stillFile(context, screen).getPath());
        if (h != null) window(h, width, height); else noWindow();
        page(page);
        look();
        clock();
    }
    void cover(boolean covered) { if (player != 0) Native.cover(player, covered); }
    void show(boolean on) { show(on, true); }
    void show(boolean on, boolean atOnce) { show(on, atOnce, false); }
    void show(boolean on, boolean atOnce, boolean goOn) {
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
            feel();
            if (canBright && display.isHdrSdrRatioAvailable()) display.registerHdrSdrRatioChangedListener(context.getMainExecutor(), brighter);
            look();
            clock();
        } else {
            context.unregisterReceiver(changes);
            context.getSystemService(DisplayManager.class).unregisterDisplayListener(this);
            power.removeThermalStatusListener(this);
            later.removeCallbacks(feel);
            if (canBright) display.unregisterHdrSdrRatioChangedListener(brighter);
        }
        sense();
        if (on && goOn) Native.goOn(player); else Native.show(player, on, atOnce);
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
        own.unregisterOnSharedPreferenceChangeListener(this);
        Native.close(player);
        player = 0;
    }

    private void look() {
        float fps = chosen.getInt("fps", 30);
        if (fps == 0) fps = highest(display);
        if (hot || power.isPowerSaveMode()) fps = Math.min(fps, SPARING);
        else if (warm) fps = fps > 30 ? 30 : Math.min(fps, MILD);
        int now = scene.extras(chosen);
        if (canBright && chosen.getBoolean("hdr", false)) now |= Scene.HDR;
        if (now != extras) { extras = now; proven = frames() + ENOUGH; Native.loss(player); prove(); } // what was lost before is not their fault
        bright();
        Native.look(player, chosen.getInt("quality", 1), fps, scene.values(own), extras, chosen.getFloat("resolution", 0), hot || power.isPowerSaveMode() ? LESS : 1);
    }
    /** Brighter than a white page only as far as the display goes just now, and not at all while there is something to save. */
    private void bright() {
        if (player == 0 || !canBright) return;
        boolean on = (extras & Scene.HDR) != 0;
        float most = hot || warm || power.isPowerSaveMode() ? 1 : MOST;
        Native.headroom(player, on ? Math.min(display.getHdrSdrRatio(), most) : 1);
        if (asked != (asked = on ? most : 0)) view.setDesiredHdrHeadroom(asked);
    }
    /** How many times brighter than a white page the scene can be at this moment, or 0 without HDR. */
    float brightness() { return (extras & Scene.HDR) == 0 ? 0 : Math.max(1, Math.min(display.getHdrSdrRatio(), asked)); }
    /**
     * Keeps a trial going for as long as the scene is on show and has drawn too little with its extras. It has to begin before the drawing thread hears of them. See Scene.trial.
     * If the graphics device is lost meanwhile, the extra does not get to try again. Rays never quite pass: a chip may hang only once the scene comes to some other place.
     */
    private void prove() {
        later.removeCallbacks(prove);
        boolean still = visible && extras != 0 && frames() < proven, rays = (extras & Scene.TRACED) != 0;
        String loss = still || rays ? Native.loss(player) : null;
        if (loss != null) { scene.takeBack(context, loss); return; } // which leads back here, by way of `look`
        if (still != trying) scene.trial(context, trying = still);
        if (still || visible && rays) later.postDelayed(prove, 500); // sooner than the drawing thread tries again
    }
    private void clock() {
        int day = own.getInt("day", Scene.REAL_TIME);
        Native.clock(player, hour(own), day == Scene.FIXED ? 0 : day == Scene.FAST ? 24f / Scene.FAST_DAY : 1 / 3600f);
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
        if (Build.VERSION.SDK_INT >= 36) { // what the display itself suggests for things that move fast
            float suggested = d.getSuggestedFrameRate(Display.FRAME_RATE_CATEGORY_HIGH);
            if (suggested >= 30) return Math.round(suggested);
        }
        for (Display.Mode m : d.getSupportedModes()) if (m.getPhysicalWidth() == now.getPhysicalWidth() && m.getPhysicalHeight() == now.getPhysicalHeight()) most = Math.max(most, m.getRefreshRate());
        return Math.round(most);
    }
    /** Listens to the motion sensor only while the scene is on show and uses it. */
    private void sense() {
        boolean want = visible && scene.moves() && own.getBoolean("motion", true);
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
        warming = status >= PowerManager.THERMAL_STATUS_MODERATE;
        if (player != 0) { temper(Float.NaN); look(); }
    }
    /** Asks every now and then how near the phone is to being hot. Doing a little less early on may well keep it from that. */
    private void feel() {
        later.removeCallbacks(feel);
        if (!visible || player == 0) return;
        if (temper(power.getThermalHeadroom(10))) look();
        later.postDelayed(feel, FEEL);
    }
    /** near: NaN if the phone does not say. Returns whether that changes anything. */
    private boolean temper(float near) {
        boolean was = warm;
        warm = warming || near >= WARM || warm && near > COOL;
        return warm != was;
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
