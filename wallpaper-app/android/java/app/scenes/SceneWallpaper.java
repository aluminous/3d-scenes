package app.scenes;

import android.app.WallpaperColors;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.service.wallpaper.WallpaperService;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import java.util.ArrayList;
import java.util.List;

/** A scene as a live wallpaper. The build makes one subclass per scene, Wallpaper_id, so Android lists each by its own name. */
public abstract class SceneWallpaper extends WallpaperService {
    private final List<Stage> stages = new ArrayList<>();

    @Override public Engine onCreateEngine() { return new Show(); }
    @Override public void onTrimMemory(int level) {
        super.onTrimMemory(level);
        if (level == TRIM_MEMORY_RUNNING_CRITICAL || level >= TRIM_MEMORY_MODERATE) for (Stage s : stages) s.trim();
    }

    private final class Show extends Engine {
        private final Scene scene = Scene.find(SceneWallpaper.this, SceneWallpaper.this.getClass().getSimpleName().substring("Wallpaper_".length()));
        private Stage stage;
        private int width, height;

        @Override public void onCreate(SurfaceHolder h) {
            super.onCreate(h);
            setTouchEventsEnabled(scene.touch);
            setOffsetNotificationsEnabled(scene.page);
            stage = new Stage(getDisplayContext(), scene);
            stages.add(stage);
        }
        @Override public void onSurfaceChanged(SurfaceHolder h, int format, int w, int ht) { width = w; height = ht; stage.window(h, w, ht); }
        @Override public void onSurfaceDestroyed(SurfaceHolder h) { stage.noWindow(); }
        @Override public void onVisibilityChanged(boolean on) { stage.show(on); }
        /** A launcher with one page, or that does not say, sends no useful step. */
        @Override public void onOffsetsChanged(float x, float y, float stepX, float stepY, int px, int py) { stage.page(stepX > 0 && stepX < 1 ? x : 0.5f); }
        @Override public void onTouchEvent(MotionEvent e) { stage.touch(e, width, height); }
        @Override public WallpaperColors onComputeColors() {
            Bitmap b = scene.thumb(SceneWallpaper.this);
            return b != null ? WallpaperColors.fromBitmap(b) : new WallpaperColors(Color.valueOf(scene.color), null, null);
        }
        @Override public void onDestroy() {
            stages.remove(stage);
            stage.close();
            super.onDestroy();
        }
    }
}
