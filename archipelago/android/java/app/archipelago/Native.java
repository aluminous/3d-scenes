package app.archipelago;

import android.view.Surface;

/** The Rust engine. A player is one running copy of the scene with its own drawing thread; see android/src/lib.rs. */
final class Native {
    static { System.loadLibrary("archipelago_android"); }
    static native void init(String crashFile);
    static native long open();
    static native void close(long player);
    static native void surface(long player, Surface surface, int width, int height, float density);
    static native void show(long player, int visible, float hour);
    static native void look(long player, int detail, int fps, int squalls, float cover, int day, int seed, float hour);
    static native void turn(long player, float yaw);
    static native String bench(String pictureFile, int framesAtOnce);
}
