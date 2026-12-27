package app.scenes;

import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Insets;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.graphics.drawable.StateListDrawable;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.widget.Button;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.RadioButton;
import android.widget.RadioGroup;
import android.widget.SeekBar;
import android.widget.TextView;

/** The few controls the two screens are made of. */
final class Ui {
    static final int INK = 0xFF14181F, SOFT = 0xFFB9C2CF, ACCENT = 0xFFFFD58A, FAINT = 0x24FFFFFF;
    interface Pick { void at(int index); }
    interface Slide { void to(float value); }

    static int dp(Context c, float v) { return Math.round(v * c.getResources().getDisplayMetrics().density); }
    static GradientDrawable round(Context c, int color, float radius) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(color);
        d.setCornerRadius(dp(c, radius));
        return d;
    }
    static TextView text(Context c, String s, float size, int color) {
        TextView t = new TextView(c);
        t.setText(s);
        t.setTextSize(size);
        t.setTextColor(color);
        return t;
    }
    static Button button(Context c, String s, View.OnClickListener go) { return button(c, s, ACCENT, INK, go); }
    /** For what matters less. */
    static Button quiet(Context c, String s, View.OnClickListener go) { return button(c, s, FAINT, Color.WHITE, go); }
    private static Button button(Context c, String s, int fill, int ink, View.OnClickListener go) {
        Button b = new Button(c);
        b.setText(s);
        b.setAllCaps(false);
        b.setTextSize(16);
        b.setStateListAnimator(null);
        b.setTextColor(ink);
        b.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33000000), round(c, fill, 26), null));
        b.setOnClickListener(go);
        return b;
    }
    /** A label above a row of choices, which scrolls sideways when they would not fit side by side. */
    static View choice(Context c, String label, String[] names, int now, Pick pick) {
        TextView ruler = text(c, "", 14, 0);
        float widest = 0;
        for (String s : names) widest = Math.max(widest, ruler.getPaint().measureText(s));
        int room = Math.min(c.getResources().getDisplayMetrics().widthPixels, dp(c, 480)) - dp(c, 40);
        boolean many = names.length > 5 || (widest + dp(c, 15)) * names.length > room;
        RadioGroup g = new RadioGroup(c);
        g.setOrientation(LinearLayout.HORIZONTAL);
        g.setContentDescription(label);
        for (int i = 0; i < names.length; i++) {
            int index = i;
            RadioButton b = new RadioButton(c);
            b.setId(View.generateViewId());
            b.setText(names[i]);
            b.setTextSize(14);
            b.setSingleLine();
            b.setGravity(Gravity.CENTER);
            int side = dp(c, many ? 14 : 4);
            b.setPadding(side, 0, side, 0);
            b.setButtonDrawable(null);
            StateListDrawable s = new StateListDrawable();
            s.addState(new int[] { android.R.attr.state_checked }, round(c, Color.WHITE, 12));
            s.addState(new int[] {}, round(c, FAINT, 12));
            b.setBackground(s);
            b.setTextColor(new ColorStateList(new int[][] { { android.R.attr.state_checked }, {} }, new int[] { INK, Color.WHITE }));
            RadioGroup.LayoutParams at = many ? new RadioGroup.LayoutParams(-2, dp(c, 44)) : new RadioGroup.LayoutParams(0, dp(c, 44), 1);
            if (i > 0) at.setMarginStart(dp(c, 6));
            g.addView(b, at);
            if (i == now) b.setChecked(true);
            b.setOnClickListener(v -> pick.at(index));
        }
        if (!many) return labeled(c, label, g);
        HorizontalScrollView scroll = new HorizontalScrollView(c);
        scroll.setHorizontalScrollBarEnabled(false);
        scroll.addView(g);
        View chosen = g.getChildAt(Math.min(Math.max(now, 0), names.length - 1));
        scroll.post(() -> scroll.scrollTo(chosen.getLeft() - dp(c, 40), 0)); // start with the chosen one in sight
        return labeled(c, label, scroll);
    }
    /** Greys out a control. */
    static void off(View v) { v.setAlpha(0.4f); disable(v); }
    private static void disable(View v) {
        v.setEnabled(false);
        if (v instanceof ViewGroup) for (int i = 0; i < ((ViewGroup) v).getChildCount(); i++) disable(((ViewGroup) v).getChildAt(i));
    }
    static View slider(Context c, String label, float from, float to, float now, Slide slide) {
        SeekBar bar = new SeekBar(c);
        bar.setMax(1000);
        bar.setProgress(Math.round((now - from) / (to - from) * 1000));
        bar.setContentDescription(label);
        bar.setMinimumHeight(dp(c, 44));
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override public void onProgressChanged(SeekBar s, int v, boolean user) { if (user) slide.to(from + (to - from) * v / 1000f); }
            @Override public void onStartTrackingTouch(SeekBar s) {}
            @Override public void onStopTrackingTouch(SeekBar s) {}
        });
        return labeled(c, label, bar);
    }
    private static View labeled(Context c, String label, View v) {
        LinearLayout l = new LinearLayout(c);
        l.setOrientation(LinearLayout.VERTICAL);
        l.setPadding(0, dp(c, 12), 0, 0);
        TextView t = text(c, label, 14, SOFT);
        t.setPadding(0, 0, 0, dp(c, 6));
        l.addView(t);
        l.addView(v, new LinearLayout.LayoutParams(-1, -2));
        return l;
    }
    static void copy(Context c, String title, String text) { c.getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText(title, text)); }
    /** Keeps a view's content clear of the system bars and the camera cutout. */
    static void inset(View v, int gap) {
        v.setOnApplyWindowInsetsListener((w, in) -> {
            Insets s = bars(in);
            w.setPadding(gap + s.left, gap + s.top, gap + s.right, gap + s.bottom);
            return in;
        });
    }
    static Insets bars(WindowInsets in) { return in.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout()); }
}
