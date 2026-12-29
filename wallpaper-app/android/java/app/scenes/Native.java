package app.scenes;

import android.view.Surface;

/** The drawing thread in shell/. A player is one running copy of one scene. */
final class Native {
    static { System.loadLibrary("shell"); }
    static native long open(String library, int color, String crashFile, String keepFile);
    static native void close(long player);
    /** Hands over the window, or takes it away when surface is null. Returns once the old one is no longer in use. */
    static native void window(long player, Surface surface, int width, int height, float density);
    /** atOnce: at full speed from the first frame. Otherwise it is a still picture at first, which comes to life by and by. */
    static native void show(long player, boolean visible, boolean atOnce);
    /** Comes into sight as if it had never been out of it. */
    static native void goOn(long player);
    /** It shows only through something blurred, such as the app drawer: fewer and smaller pictures will do. */
    static native void cover(long player, boolean covered);
    /** Where to keep the last picture, to show while the scene loads the next time: the beginning of a file's name, or empty for no more of that. */
    static native void still(long player, String base);
    /** extras: those that are switched on, see Scene.extras. resolution: the share of the window's, or 0 for as much as the chip can do in time, but no more than `most` of what the scene has by itself. */
    static native void look(long player, int quality, float fps, float[] settings, int extras, float resolution, float most);
    /** How many times brighter than a white page the scene can be just now, if HDR is on. */
    static native void headroom(long player, float times);
    /** The hour now, and how many hours pass in a second. */
    static native void clock(long player, float hour, float rate);
    /** Acceleration in g along the screen's right and up edges and out of the screen. */
    static native void sense(long player, float right, float up, float out);
    static native void touch(long player, float x, float y, boolean down);
    /** How many pictures a second the display shows just now. */
    static native void screen(long player, float rate);
    /** From now on the scene can be controlled by hand, with a thumb stick in the lower left if one can walk in it. Until then, the calls below do nothing. All places and sizes are in dp. */
    static native void control(long player, boolean thumb);
    static final int FINGER = 0, MOUSE = 1, OTHER_BUTTON = 2, DOWN = 0, MOVE = 1, UP = 2, CANCEL = 3;
    static native void finger(long player, int id, int by, int phase, float x, float y, long ms);
    static native void size(long player, float width, float height);
    /** A key by its name in browsers, such as KeyW. Returns whether it means anything. */
    static native boolean key(long player, String code, boolean down);
    static native void wheel(long player, float down);
    /** Buttons on the screen: 1 up, -1 down, 0 let go. */
    static native void lift(long player, float by);
    /** A game controller: the left stick and the right one, to the right and down, and 1 for up or -1 for down. */
    static native void sticks(long player, float x, float y, float across, float down, float rise);
    /** Lets the scene stand still, or move again. */
    static native void pause(long player);
    static native void letGo(long player);
    /** The middle of the thumb stick, and how far it is pushed to the right and down, up to 1. Null while there is none. */
    static native float[] thumb(long player);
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
    /** What the scene had to say while it was measured, mostly nothing. */
    static native String benchNote(long bench);
    static native void benchClose(long bench);
}
