package app.archipelago;

import android.app.WallpaperColors;
import android.graphics.Color;
import android.service.wallpaper.WallpaperService;
import android.view.SurfaceHolder;

public class Wallpaper extends WallpaperService {
    @Override public Engine onCreateEngine() { return new Scene(); }

    private final class Scene extends Engine {
        private Stage stage;
        @Override public void onCreate(SurfaceHolder h) { super.onCreate(h); stage = new Stage(Wallpaper.this); }
        @Override public void onSurfaceChanged(SurfaceHolder h, int format, int width, int height) { stage.window(h, width, height); }
        @Override public void onSurfaceDestroyed(SurfaceHolder h) { stage.noWindow(); }
        @Override public void onVisibilityChanged(boolean on) { stage.show(on); }
        /** Swiping between home screens looks a little to the side. */
        @Override public void onOffsetsChanged(float x, float y, float stepX, float stepY, int px, int py) { stage.turn(stepX > 0 && stepX < 1 ? (x - 0.5f) * 0.5f : 0); }
        @Override public WallpaperColors onComputeColors() { return new WallpaperColors(Color.valueOf(0xFF1D5FA8), Color.valueOf(0xFF2FC6CF), Color.valueOf(0xFFFFD58A)); }
        @Override public void onDestroy() { stage.close(); super.onDestroy(); }
    }
}
