package app.scenes;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Insets;
import android.graphics.Paint;
import android.graphics.Path;
import android.view.GestureDetector;
import android.view.Gravity;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowInsets;
import android.widget.FrameLayout;

/** Lies over a scene that has the screen to itself: passes on fingers, mouse, keys and game controllers, and shows the thumb stick and the buttons for up and down. What it all means is worked out in controls/. */
final class Hands extends FrameLayout {
    private final Stage stage;
    private final float dp;
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private float[] thumb;
    private View lifts;
    /** A finger has tapped the scene, and the key H was pressed: for the controls, if they want to know. */
    Runnable onTap = () -> {}, onH = () -> {};
    private final GestureDetector taps;

    Hands(Context c, Scene scene, Stage stage) {
        super(c);
        this.stage = stage;
        dp = getResources().getDisplayMetrics().density;
        setWillNotDraw(false);
        taps = new GestureDetector(c, new GestureDetector.SimpleOnGestureListener() { @Override public boolean onSingleTapUp(MotionEvent e) { onTap.run(); return true; } });
        // keys go to the scene until somebody moves on to the settings with Tab
        setFocusable(true);
        setFocusableInTouchMode(true);
        setDefaultFocusHighlightEnabled(false);
        setContentDescription(scene.name);
        if (!scene.fly) return;
        FrameLayout both = new FrameLayout(c);
        int size = Ui.dp(c, 56);
        both.addView(new Lift(c, 1, "Up"), new LayoutParams(size, size, Gravity.TOP));
        both.addView(new Lift(c, -1, "Down"), new LayoutParams(size, size, Gravity.BOTTOM));
        addView(lifts = both, new LayoutParams(size, 2 * size, Gravity.BOTTOM | Gravity.END));
    }

    /** Above the icon that opens the settings, and clear of the edge from which a swipe leads back. */
    @Override public WindowInsets onApplyWindowInsets(WindowInsets in) {
        if (lifts != null) {
            Insets s = Ui.bars(in), g = in.getInsets(WindowInsets.Type.systemGestures());
            LayoutParams at = (LayoutParams) lifts.getLayoutParams();
            at.setMargins(0, 0, Math.max(s.right, g.right) + Ui.dp(getContext(), 4), Math.max(s.bottom, g.bottom) + Ui.dp(getContext(), 72));
            lifts.setLayoutParams(at);
        }
        return in;
    }
    /** The buttons make way for the settings, which are open so far, 0 to 1. */
    void makeWay(double open) {
        if (lifts == null) return;
        lifts.setAlpha((float) Math.max(1 - 3 * open, 0));
        lifts.setVisibility(open < 1 ? VISIBLE : INVISIBLE);
    }
    @Override protected void onSizeChanged(int w, int h, int oldW, int oldH) { super.onSizeChanged(w, h, oldW, oldH); stage.size(w / dp, h / dp); }

    @Override public boolean onTouchEvent(MotionEvent e) {
        int a = e.getActionMasked(), i = e.getActionIndex();
        taps.onTouchEvent(e);
        switch (a) {
            case MotionEvent.ACTION_DOWN: requestFocus(); // and on
            case MotionEvent.ACTION_POINTER_DOWN: finger(e, i, Native.DOWN); break;
            case MotionEvent.ACTION_MOVE: for (int k = 0; k < e.getPointerCount(); k++) finger(e, k, Native.MOVE); break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP: finger(e, i, Native.UP); break;
            case MotionEvent.ACTION_CANCEL: for (int k = 0; k < e.getPointerCount(); k++) finger(e, k, Native.CANCEL); break;
            default: return false;
        }
        float[] now = stage.thumb();
        if (now != null || thumb != null) { thumb = now; invalidate(); }
        return true;
    }
    private void finger(MotionEvent e, int i, int phase) {
        boolean mouse = e.getToolType(i) == MotionEvent.TOOL_TYPE_MOUSE, other = (e.getButtonState() & (MotionEvent.BUTTON_SECONDARY | MotionEvent.BUTTON_TERTIARY)) != 0;
        stage.finger(e.getPointerId(i), other ? Native.OTHER_BUTTON : mouse ? Native.MOUSE : Native.FINGER, phase, e.getX(i) / dp, e.getY(i) / dp, e.getEventTime());
    }

    /** The wheel, and the sticks of a game controller. */
    @Override public boolean onGenericMotionEvent(MotionEvent e) {
        if (e.getActionMasked() == MotionEvent.ACTION_SCROLL) { stage.wheel(-100 * e.getAxisValue(MotionEvent.AXIS_VSCROLL)); return true; }
        if (!e.isFromSource(InputDevice.SOURCE_JOYSTICK) || e.getActionMasked() != MotionEvent.ACTION_MOVE) return super.onGenericMotionEvent(e);
        // the triggers have two names, and which one it is depends on the controller
        float up = Math.max(e.getAxisValue(MotionEvent.AXIS_RTRIGGER), e.getAxisValue(MotionEvent.AXIS_GAS)), down = Math.max(e.getAxisValue(MotionEvent.AXIS_LTRIGGER), e.getAxisValue(MotionEvent.AXIS_BRAKE));
        stage.sticks(e.getAxisValue(MotionEvent.AXIS_X), e.getAxisValue(MotionEvent.AXIS_Y), e.getAxisValue(MotionEvent.AXIS_Z), e.getAxisValue(MotionEvent.AXIS_RZ), up - down);
        return true;
    }

    @Override public boolean onKeyDown(int code, KeyEvent e) {
        if (e.isCtrlPressed() || e.isMetaPressed() || e.isAltPressed()) return super.onKeyDown(code, e);
        if (code == KeyEvent.KEYCODE_SPACE || code == KeyEvent.KEYCODE_BUTTON_START) { if (e.getRepeatCount() == 0) stage.pause(); return true; }
        if (code == KeyEvent.KEYCODE_H && e.getRepeatCount() == 0) { onH.run(); return true; }
        String name = name(code);
        return name != null && stage.key(name, true) || super.onKeyDown(code, e);
    }
    @Override public boolean onKeyUp(int code, KeyEvent e) {
        String name = name(code);
        return name != null && stage.key(name, false) || super.onKeyUp(code, e);
    }
    @Override protected void onFocusChanged(boolean on, int direction, android.graphics.Rect from) { super.onFocusChanged(on, direction, from); if (!on) stage.letGo(); }
    @Override public void onWindowFocusChanged(boolean on) { super.onWindowFocusChanged(on); if (!on) { stage.letGo(); thumb = null; invalidate(); } }
    /** As browsers name them: by where they lie on the keyboard. The shoulder buttons of a game controller are up and down, too. */
    private static String name(int code) {
        switch (code) {
            case KeyEvent.KEYCODE_W: return "KeyW";
            case KeyEvent.KEYCODE_A: return "KeyA";
            case KeyEvent.KEYCODE_S: return "KeyS";
            case KeyEvent.KEYCODE_D: return "KeyD";
            case KeyEvent.KEYCODE_E: case KeyEvent.KEYCODE_BUTTON_R1: return "KeyE";
            case KeyEvent.KEYCODE_Q: case KeyEvent.KEYCODE_BUTTON_L1: return "KeyQ";
            case KeyEvent.KEYCODE_DPAD_UP: return "ArrowUp";
            case KeyEvent.KEYCODE_DPAD_DOWN: return "ArrowDown";
            case KeyEvent.KEYCODE_DPAD_LEFT: return "ArrowLeft";
            case KeyEvent.KEYCODE_DPAD_RIGHT: return "ArrowRight";
            case KeyEvent.KEYCODE_SHIFT_LEFT: return "ShiftLeft";
            case KeyEvent.KEYCODE_SHIFT_RIGHT: return "ShiftRight";
            default: return null;
        }
    }

    @Override protected void onDraw(Canvas g) {
        if (thumb == null) return;
        float x = thumb[0] * dp, y = thumb[1] * dp, reach = 52 * dp;
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(1.5f * dp);
        paint.setColor(0x66FFFFFF);
        g.drawCircle(x, y, 58 * dp, paint);
        paint.setStyle(Paint.Style.FILL);
        paint.setColor(0x8CFFFFFF);
        g.drawCircle(x + thumb[2] * reach, y + thumb[3] * reach, 23 * dp, paint);
    }

    /** Goes up or down for as long as it is held. */
    private final class Lift extends View {
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Path arrow = new Path();
        private final int by;
        private final Runnable enough = () -> stage.lift(0);
        Lift(Context c, int by, String name) { super(c); this.by = by; setContentDescription(name); setFocusable(true); setClickable(true); }
        @Override public boolean onTouchEvent(MotionEvent e) {
            int a = e.getActionMasked();
            if (a == MotionEvent.ACTION_DOWN) { removeCallbacks(enough); setPressed(true); stage.lift(by); }
            else if (a == MotionEvent.ACTION_UP || a == MotionEvent.ACTION_CANCEL) { setPressed(false); stage.lift(0); }
            return true;
        }
        /** From a keyboard or a screen reader, which can't hold it. */
        @Override public boolean performClick() { super.performClick(); removeCallbacks(enough); stage.lift(by); postDelayed(enough, 500); return true; }
        @Override protected void drawableStateChanged() { super.drawableStateChanged(); invalidate(); }
        @Override protected void onDraw(Canvas g) {
            float x = getWidth() / 2f, y = getHeight() / 2f, up = by * dp;
            paint.setStyle(Paint.Style.FILL);
            paint.setColor(isPressed() || isFocused() ? 0x80000000 : 0x40000000);
            g.drawCircle(x, y, 22 * dp, paint);
            paint.setStyle(Paint.Style.STROKE);
            paint.setStrokeWidth(2.5f * dp);
            paint.setStrokeCap(Paint.Cap.ROUND);
            paint.setStrokeJoin(Paint.Join.ROUND);
            paint.setColor(0xB3FFFFFF);
            arrow.rewind();
            arrow.moveTo(x, y + 8 * up);
            arrow.lineTo(x, y - 7 * up);
            arrow.moveTo(x - 6 * dp, y - up);
            arrow.lineTo(x, y - 7 * up);
            arrow.lineTo(x + 6 * dp, y - up);
            g.drawPath(arrow, paint);
        }
    }
}
