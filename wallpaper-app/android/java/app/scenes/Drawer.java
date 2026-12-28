package app.scenes;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Insets;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.drawable.GradientDrawable;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.VelocityTracker;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.WindowInsets;
import android.view.animation.DecelerateInterpolator;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;

/** Stands in for Panel on phones that can't show it. A sheet at the bottom of the screen. Pull its handle down to close it, or its contents once they are at their top. Closed, it leaves a small see-through icon to tap or pull up. Touches beside it go to whatever is behind. */
final class Drawer extends FrameLayout {
    private final LinearLayout sheet;
    private final ScrollView scroll;
    private final View knob;
    private float open = 1; // 0 to 1
    private ValueAnimator moving;
    private final VelocityTracker speed = VelocityTracker.obtain();
    private float startX, startY, from;
    private boolean pulling, moved, to = true; // to: where it was last sent, true for open

    /** Hears how far open it is, 0 to 1. */
    java.util.function.DoubleConsumer onMove = to -> {};

    /** `list` scrolls between `title` and `last`, which stay in sight. `free` gives the height that the screen has between its bars. */
    Drawer(Context c, View title, View list, View last, java.util.function.IntSupplier free) {
        super(c);
        View handle = new View(c) {
            private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
            @Override protected void onDraw(Canvas g) {
                float w = Ui.dp(c, 40), h = Ui.dp(c, 5), x = (getWidth() - w) / 2, y = (getHeight() - h) / 2;
                paint.setColor(0x80FFFFFF);
                g.drawRoundRect(x, y, x + w, y + h, h / 2, h / 2, paint);
            }
        };
        handle.setContentDescription("Close the settings");
        handle.setOnClickListener(v -> slide(false));
        LinearLayout top = new LinearLayout(c);
        top.setOrientation(LinearLayout.VERTICAL);
        top.addView(handle, new LinearLayout.LayoutParams(-1, Ui.dp(c, 32)));
        top.addView(title);
        top.setPadding(0, 0, 0, Ui.dp(c, 6));
        // measured each time, as the phone may turn: the settings scroll once they would cover half the screen, and stay narrow on a wide one
        scroll = new ScrollView(c) {
            @Override protected void onMeasure(int w, int h) { super.onMeasure(w, MeasureSpec.makeMeasureSpec(Math.max(free.getAsInt() * 48 / 100 - top.getMeasuredHeight(), Ui.dp(c, 72)), MeasureSpec.AT_MOST)); }
        };
        scroll.addView(list);
        sheet = new LinearLayout(c) {
            @Override protected void onMeasure(int w, int h) { super.onMeasure(MeasureSpec.makeMeasureSpec(Math.min(MeasureSpec.getSize(w), Ui.dp(c, 480)), MeasureSpec.EXACTLY), h); }
        };
        sheet.setOrientation(LinearLayout.VERTICAL);
        GradientDrawable back = new GradientDrawable();
        back.setColor(0xE614181F);
        float r = Ui.dp(c, 24);
        back.setCornerRadii(new float[] { r, r, r, r, 0, 0, 0, 0 });
        sheet.setBackground(back);
        sheet.setClickable(true);
        sheet.addView(top);
        sheet.addView(scroll);
        LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(-1, Ui.dp(c, 52));
        at.topMargin = Ui.dp(c, 14);
        sheet.addView(last, at);
        addView(sheet, new LayoutParams(-1, -2, Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL));

        knob = new View(c) {
            private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
            private final Path arrow = new Path();
            @Override protected void onDraw(Canvas g) {
                float x = getWidth() / 2f, y = getHeight() / 2f, u = Ui.dp(c, 1);
                paint.setStyle(Paint.Style.FILL);
                paint.setColor(isPressed() ? 0x80000000 : 0x40000000);
                g.drawCircle(x, y, 20 * u, paint);
                paint.setStyle(Paint.Style.STROKE);
                paint.setStrokeWidth(2.5f * u);
                paint.setStrokeCap(Paint.Cap.ROUND);
                paint.setStrokeJoin(Paint.Join.ROUND);
                paint.setColor(0xB3FFFFFF);
                arrow.rewind();
                arrow.moveTo(x - 7 * u, y + 3 * u);
                arrow.lineTo(x, y - 4 * u);
                arrow.lineTo(x + 7 * u, y + 3 * u);
                g.drawPath(arrow, paint);
            }
            @Override protected void drawableStateChanged() { super.drawableStateChanged(); invalidate(); }
        };
        knob.setContentDescription("Open the settings");
        knob.setOnClickListener(v -> slide(true));
        int size = Ui.dp(c, 56);
        addView(knob, new LayoutParams(size, size, Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL));
    }

    /** Clear of the bars and the camera cutout: beside them, and with the sheet's color below. The icon also stays above the edge where a swipe up leaves the app. */
    @Override public WindowInsets onApplyWindowInsets(WindowInsets in) {
        Insets s = Ui.bars(in), g = in.getInsets(WindowInsets.Type.mandatorySystemGestures());
        LayoutParams at = (LayoutParams) sheet.getLayoutParams();
        at.setMargins(s.left, 0, s.right, 0);
        sheet.setLayoutParams(at);
        int side = Ui.dp(getContext(), 20);
        sheet.setPadding(side, 0, side, Ui.dp(getContext(), 14) + s.bottom);
        LayoutParams k = (LayoutParams) knob.getLayoutParams();
        k.setMargins(s.left, 0, s.right, Math.max(s.bottom, g.bottom));
        knob.setLayoutParams(k);
        return in;
    }
    @Override protected void onLayout(boolean changed, int l, int t, int r, int b) {
        super.onLayout(changed, l, t, r, b);
        place(open);
    }

    private void place(float to) {
        open = Math.min(Math.max(to, 0), 1);
        int h = sheet.getHeight();
        sheet.setTranslationY((1 - open) * h);
        sheet.setVisibility(open > 0 ? VISIBLE : INVISIBLE);
        knob.setTranslationY(-open * h);
        knob.setAlpha(Math.max(1 - 3 * open, 0));
        knob.setVisibility(open < 1 ? VISIBLE : GONE);
        onMove.accept(open);
    }
    private void slide(boolean up) {
        to = up;
        float end = up ? 1 : 0;
        if (moving != null) moving.cancel();
        moving = ValueAnimator.ofFloat(open, end);
        moving.setDuration(100 + Math.round(160 * Math.abs(end - open)));
        moving.setInterpolator(new DecelerateInterpolator());
        moving.addUpdateListener(a -> place((float) a.getAnimatedValue()));
        moving.start();
    }

    private static boolean in(View v, float x, float y) {
        return v.getVisibility() == VISIBLE && x >= v.getLeft() && x < v.getRight() && y >= v.getTop() + v.getTranslationY() && y < v.getBottom() + v.getTranslationY();
    }
    /** `y`: where the finger was when the sheet began to follow it. */
    private boolean pull(float y) {
        if (moving != null) moving.cancel();
        pulling = true;
        startY = y;
        from = open;
        return true;
    }
    /** The controls get every touch first. One that turns into a pull is taken over here, and so is one that comes while the sheet moves: a second tap must not hit what has just slid under the finger. */
    @Override public boolean onInterceptTouchEvent(MotionEvent e) {
        float x = e.getX(), y = e.getY();
        if (e.getActionMasked() == MotionEvent.ACTION_DOWN) {
            startX = x;
            startY = y;
            pulling = moved = false;
            speed.clear();
            speed.addMovement(e);
            return moving != null && moving.isRunning() && (in(sheet, x, y) || in(knob, x, y)) && pull(y);
        }
        if (e.getActionMasked() != MotionEvent.ACTION_MOVE || pulling) return pulling;
        speed.addMovement(e);
        float dy = y - startY, slop = ViewConfiguration.get(getContext()).getScaledTouchSlop();
        if (Math.abs(dy) <= slop || Math.abs(dy) <= Math.abs(x - startX)) return false;
        boolean list = in(sheet, startX, startY) && startY >= sheet.getTop() + sheet.getTranslationY() + scroll.getTop();
        if (list && (dy < 0 || scroll.canScrollVertically(-1))) return false;
        moved = true;
        return pull(startY + Math.copySign(slop, dy));
    }
    @Override public boolean onTouchEvent(MotionEvent e) {
        if (!pulling) return false;
        if (e.getActionMasked() != MotionEvent.ACTION_DOWN) speed.addMovement(e);
        int a = e.getActionMasked();
        moved |= Math.abs(e.getY() - startY) > ViewConfiguration.get(getContext()).getScaledTouchSlop();
        if (moved && a != MotionEvent.ACTION_CANCEL) place(from - (e.getY() - startY) / Math.max(sheet.getHeight(), 1));
        if (a == MotionEvent.ACTION_UP || a == MotionEvent.ACTION_CANCEL) {
            speed.computeCurrentVelocity(1000);
            float v = speed.getYVelocity(), fast = Ui.dp(getContext(), 400);
            pulling = false;
            slide(!moved ? to : Math.abs(v) > fast && a == MotionEvent.ACTION_UP ? v < 0 : open > 0.5f);
        }
        return true;
    }
}
