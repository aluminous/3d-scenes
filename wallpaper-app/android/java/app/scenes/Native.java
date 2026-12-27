package app.scenes;

import android.view.Surface;

/** The drawing thread in shell/. A player is one running copy of one scene. */
final class Native {
    static { System.loadLibrary("shell"); }
    static native long open(String library, int color, String crashFile, String keepFile);
    static native void close(long player);
    /** Hands over the window, or takes it away when surface is null. Returns once the old one is no longer in use. */
    static native void window(long player, Surface surface, int width, int height, float density);
    static native void show(long player, boolean visible);
    /** extras: those that are switched on, see Scene.extras. */
    static native void look(long player, int quality, float fps, float[] settings, int extras);
    /** The hour now, and how many hours pass in a second. */
    static native void clock(long player, float hour, float rate);
    /** Acceleration in g along the screen's right and up edges and out of the screen. */
    static native void sense(long player, float right, float up, float out);
    static native void touch(long player, float x, float y, boolean down);
    /** The fingers that move the view: how many are down, 0 to 2, the number and place of each in pixels, and the size of the picture. */
    static native void hand(long player, int down, int a, float ax, float ay, int b, float bx, float by, int width, int height);
    static native void page(long player, float page);
    static native void trim(long player);
    static native long frames(long player);
    static native String problem(long player);
    /** Why the graphics device was lost, or did not start, if that has happened since the last call. */
    static native String loss(long player);
    /** The extras that the scene can do on this phone, or -1 while that is not known yet. */
    static native int extras(long player);
    /** Starts or stops measuring frames for `speed`. */
    static native void watch(long player, boolean on);
    /** Since the last call: frames a second, the longest time between two, then per frame the processor's and the graphics chip's time (all in milliseconds, 0 if not known), and the size of the picture. */
    static native float[] speed(long player);

    /** One scene drawn out of sight, to measure it. All calls for one must come from the same thread, not the main one. They throw IllegalStateException with the reason if they cannot. */
    static native long benchOpen(String library, String crashFile, String keepFile, int width, int height, float density);
    /** Milliseconds a frame, the processor's part, the picture's width and height, and the seconds it took to load if it had to. */
    static native float[] benchMeasure(long bench, int quality, float hour, float[] settings, int extras, float seconds);
    static native String benchChip(long bench);
    static native void benchClose(long bench);
}
