package app.scenes;

import android.view.Surface;

/** The drawing thread in shell/. A player is one running copy of one scene. */
final class Native {
    static { System.loadLibrary("shell"); }
    static native long open(String library, int color, String crashFile);
    static native void close(long player);
    /** Hands over the window, or takes it away when surface is null. Returns once the old one is no longer in use. */
    static native void window(long player, Surface surface, int width, int height, float density);
    static native void show(long player, boolean visible);
    static native void look(long player, int quality, float fps, float[] settings);
    /** The hour now, and how many hours pass in a second. */
    static native void clock(long player, float hour, float rate);
    /** Acceleration in g along the screen's right and up edges and out of the screen. */
    static native void sense(long player, float right, float up, float out);
    static native void touch(long player, float x, float y, boolean down);
    static native void page(long player, float page);
    static native void trim(long player);
    static native long frames(long player);
    static native String problem(long player);
}
