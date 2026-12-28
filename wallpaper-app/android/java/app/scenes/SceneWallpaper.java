package app.scenes;

import android.app.KeyguardManager;
import android.app.WallpaperColors;
import android.app.WallpaperManager;
import android.app.wallpaper.WallpaperDescription;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.service.wallpaper.WallpaperService;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import java.util.ArrayList;
import java.util.List;

/**
 * A scene as a live wallpaper. The build makes one subclass per scene, Wallpaper_id, so Android lists each by its own name.
 *
 * The home and the lock screen may show the same scene with different settings. Android then has two engines, of which one is on show. They take turns with one running copy
 * of the scene, so that it is in memory only once.
 */
public abstract class SceneWallpaper extends WallpaperService {
    private static final int BOTH = WallpaperManager.FLAG_SYSTEM | WallpaperManager.FLAG_LOCK;
    private static final String REAPPLY = "android.wallpaper.reapply"; // a command of Android's that it has no public name for
    private static final int JUST_NOW = 10000; // milliseconds
    /** How far out the wallpaper is zoomed while something lies over it, 1 for all the way. Launchers differ in how far they go. */
    private static final float COVERED = 0.25f, BACK = 0.04f;
    /** Milliseconds out of sight that do not count: while the phone is unlocked, one screen may go before the other comes. */
    private static final long BLINK = 1000;
    private static final int SETTLED = 350; // milliseconds without any further zoom

    private final List<Stage> stages = new ArrayList<>();
    private final List<Show> shows = new ArrayList<>(); // without previews
    private Scene scene;
    /** The copy of the scene that all shows but the previews share, and the one that has it. */
    private Stage shared;
    private Show holder;
    private boolean showing; // the shared copy
    private long hidden = -BLINK; // since when it is not
    private int previews; // open now
    private long previewed = -JUST_NOW; // when the last one was closed
    private boolean told; // Android has said which screen the latest preview was for, so there is no need to guess

    @Override public void onCreate() {
        super.onCreate();
        scene = Scene.find(this, getClass().getSimpleName().substring("Wallpaper_".length()));
    }
    @Override public Engine onCreateEngine() { return new Show(); }
    @Override public void onTrimMemory(int level) {
        super.onTrimMemory(level);
        if (level == TRIM_MEMORY_RUNNING_CRITICAL || level >= TRIM_MEMORY_MODERATE) for (Stage s : stages) s.trim();
    }

    /** Keeps what is chosen now for these screens. */
    private void set(int which) {
        if ((which & BOTH) == 0) which = BOTH;
        if ((which & WallpaperManager.FLAG_SYSTEM) != 0) scene.set(this, Scene.HOME);
        if ((which & WallpaperManager.FLAG_LOCK) != 0) scene.set(this, Scene.LOCK);
    }
    /** Whether a wallpaper that appears now is most likely the one that was just looked at, on a phone that does not say. */
    private boolean guess() { return !told && (previews > 0 || SystemClock.elapsedRealtime() - previewed < JUST_NOW); }

    private final class Show extends Engine {
        private final Handler later = new Handler(Looper.getMainLooper());
        private final Runnable cover = () -> cover(true);
        private Stage own; // a preview's
        private SurfaceHolder window;
        private int width, height;
        private boolean visible, covered;
        private float page = 0.5f, furthest;
        private String screen, playing; // the second: whose settings the scene has got

        @Override public void onCreate(SurfaceHolder h) {
            super.onCreate(h);
            setTouchEventsEnabled(scene.touch);
            setOffsetNotificationsEnabled(scene.page);
            if (isPreview()) {
                previews++;
                told = false;
                stages.add(own = new Stage(getDisplayContext(), scene));
                return;
            }
            if (shared == null) stages.add(shared = new Stage(getDisplayContext(), scene));
            shows.add(this);
            // an older app knew only one choice for all, which goes on
            if (guess() || !scene.isSet(SceneWallpaper.this, screen())) set(flags());
            settle();
        }
        private int flags() { return Build.VERSION.SDK_INT >= 34 ? getWallpaperFlags() & BOTH : BOTH; }
        private String screen() { return flags() == WallpaperManager.FLAG_LOCK ? Scene.LOCK : Scene.HOME; }
        /** Finds out which screen this is for. */
        private void settle() {
            // should they part one day, the lock screen stays as it is
            if (flags() == BOTH) Scene.copy(scene.chosen(SceneWallpaper.this, Scene.HOME), scene.chosen(SceneWallpaper.this, Scene.LOCK));
            if (screen().equals(screen)) return;
            screen = screen();
            if (holder == this) take();
        }
        private Stage stage() { return own != null ? own : holder == this ? shared : null; }
        /** From now on the scene plays here. */
        private void take() {
            boolean goOn = recent() && holder != null && scene.chosen(SceneWallpaper.this, screen).getAll().equals(scene.chosen(SceneWallpaper.this, holder.playing).getAll());
            holder = this;
            playing = screen;
            shared.move(screen, window, width, height, page, goOn);
            if (!goOn) hide();
            if (visible) appear(goOn);
        }
        private void appear(boolean goOn) { shared.show(true, atOnce(), goOn); showing = true; }
        private void hide() { shared.show(false); if (showing) hidden = SystemClock.elapsedRealtime(); showing = false; }
        /** It is on show, or was so a moment ago. */
        private boolean recent() { return showing || SystemClock.elapsedRealtime() - hidden < BLINK; }
        /** A look at the lock screen may be short, so it moves right away. The home screen comes to life by and by. */
        private boolean atOnce() { return isPreview() || Scene.LOCK.equals(screen) || getSystemService(KeyguardManager.class).isKeyguardLocked(); }
        /** Leaves the scene to another one that is on show, if there is one. */
        private boolean leave() {
            for (Show s : shows) if (s != this && s.visible) { s.take(); return true; }
            return false;
        }

        @Override public void onSurfaceChanged(SurfaceHolder h, int format, int w, int ht) {
            window = h;
            width = w;
            height = ht;
            if (stage() != null) stage().window(h, w, ht);
        }
        @Override public void onSurfaceDestroyed(SurfaceHolder h) {
            window = null;
            if (stage() != null) stage().noWindow();
        }
        @Override public void onVisibilityChanged(boolean on) {
            visible = on;
            if (!on) cover(false);
            if (own != null) own.show(on);
            else if (on && holder != this) take();
            else if (on) appear(recent());
            else if (holder == this && !leave()) hide();
        }
        /** The app drawer or the notifications lie over it, or are about to go. */
        @Override public void onZoomChanged(float zoom) {
            later.removeCallbacks(cover);
            if (covered && zoom < furthest - BACK) cover(false);
            furthest = covered ? Math.max(furthest, zoom) : zoom;
            if (!covered && visible && zoom > COVERED) later.postDelayed(cover, SETTLED);
        }
        private void cover(boolean on) {
            later.removeCallbacks(cover);
            covered = on;
            if (stage() != null) stage().cover(on);
        }
        /** A launcher with one page, or that does not say, sends no useful step. */
        @Override public void onOffsetsChanged(float x, float y, float stepX, float stepY, int px, int py) {
            page = stepX > 0 && stepX < 1 ? x : 0.5f;
            if (stage() != null) stage().page(page);
        }
        @Override public void onTouchEvent(MotionEvent e) { if (stage() != null) stage().touch(e, width, height); }

        /** Android 16 and later: this preview is about to become the wallpaper of these screens. */
        @Override public WallpaperDescription onApplyWallpaper(int which) {
            told = true;
            set(which);
            return null;
        }
        @Override public void onWallpaperFlagsChanged(int which) { if (own == null) settle(); }
        @Override public Bundle onCommand(String action, int x, int y, int z, Bundle extras, boolean wanted) {
            if (REAPPLY.equals(action) && own == null && guess()) set(flags());
            return super.onCommand(action, x, y, z, extras, wanted);
        }
        @Override public WallpaperColors onComputeColors() {
            Bitmap b = scene.thumb(SceneWallpaper.this);
            return b != null ? WallpaperColors.fromBitmap(b) : new WallpaperColors(Color.valueOf(scene.color), null, null);
        }
        @Override public void onDestroy() {
            later.removeCallbacks(cover);
            visible = false;
            if (own != null) {
                previews--;
                previewed = SystemClock.elapsedRealtime();
                close(own);
            } else {
                shows.remove(this);
                if (holder == this && !leave()) {
                    holder = null;
                    hide();
                    shared.noWindow();
                }
                if (shows.isEmpty()) { close(shared); shared = null; }
            }
            super.onDestroy();
        }
        private void close(Stage s) { stages.remove(s); s.close(); }
    }
}
