package app.scenes;

import android.app.Activity;
import android.app.WallpaperInfo;
import android.app.WallpaperManager;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.BaseAdapter;
import android.widget.FrameLayout;
import android.widget.GridView;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;
import java.util.List;

/** The picker: a picture of every scene, and the way to the privacy policy, which Google Play wants to be in the app. */
public class Main extends Activity {
    /** wallpaper-app/privacy.html, as the site has it. */
    private static final String PRIVACY = "https://aluminous.github.io/3d-scenes/everpane/privacy/";
    private BaseAdapter cards;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        getWindow().setDecorFitsSystemWindows(false);
        List<Scene> scenes = Scene.all(this);
        Bitmap[] thumbs = new Bitmap[scenes.size()];
        for (int i = 0; i < thumbs.length; i++) thumbs[i] = scenes.get(i).thumb(this);
        int gap = Ui.dp(this, 12);
        GridView grid = new GridView(this);
        grid.setNumColumns(GridView.AUTO_FIT);
        grid.setColumnWidth(Ui.dp(this, 150));
        grid.setStretchMode(GridView.STRETCH_COLUMN_WIDTH);
        grid.setHorizontalSpacing(gap);
        grid.setVerticalSpacing(gap);
        grid.setClipToPadding(false);
        grid.setSelector(android.R.color.transparent);
        cards = new BaseAdapter() {
            @Override public int getCount() { return scenes.size(); }
            @Override public Object getItem(int i) { return scenes.get(i); }
            @Override public long getItemId(int i) { return i; }
            @Override public View getView(int i, View old, ViewGroup parent) {
                Card c = old instanceof Card ? (Card) old : new Card(Main.this);
                Scene s = scenes.get(i);
                c.fill(s, thumbs[i], current(s));
                return c;
            }
        };
        grid.setAdapter(cards);
        grid.setOnItemClickListener((p, v, i, id) -> startActivity(new Intent(this, ScenePage.class).putExtra("scene", scenes.get(i).id)));
        TextView privacy = Ui.text(this, "Privacy policy", 14, Ui.SOFT);
        privacy.setGravity(Gravity.CENTER);
        privacy.setOnClickListener(v -> privacy());
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.addView(grid, new LinearLayout.LayoutParams(-1, 0, 1));
        page.addView(privacy, new LinearLayout.LayoutParams(-1, -2));
        int line = Ui.dp(this, 15);
        page.setOnApplyWindowInsetsListener((v, in) -> {
            Insets s = Ui.bars(in);
            grid.setPadding(gap + s.left, gap + s.top, gap + s.right, gap);
            privacy.setPadding(gap + s.left, line, gap + s.right, line + s.bottom);
            return in;
        });
        setContentView(page);
    }
    /** Opens it in the phone's browser: the app itself has no internet. */
    private void privacy() {
        try { startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(PRIVACY))); }
        catch (ActivityNotFoundException e) { Ui.copy(this, "Privacy policy", PRIVACY); Toast.makeText(this, "No browser found. The address is copied.", Toast.LENGTH_LONG).show(); }
    }
    @Override protected void onResume() { super.onResume(); cards.notifyDataSetChanged(); }

    private boolean current(Scene s) {
        WallpaperInfo i = getSystemService(WallpaperManager.class).getWallpaperInfo();
        return i != null && i.getComponent().equals(s.wallpaper(this));
    }

    private static final class Card extends FrameLayout {
        private final ImageView picture;
        private final TextView name;
        Card(Context c) {
            super(c);
            picture = new ImageView(c);
            picture.setScaleType(ImageView.ScaleType.CENTER_CROP);
            addView(picture, new LayoutParams(-1, -1));
            name = Ui.text(c, "", 15, Color.WHITE);
            name.setBackgroundColor(0x99000000);
            int p = Ui.dp(c, 10);
            name.setPadding(p, p, p, p);
            addView(name, new LayoutParams(-1, -2, Gravity.BOTTOM));
            setClipToOutline(true);
        }
        void fill(Scene s, Bitmap thumb, boolean current) {
            setBackground(Ui.round(getContext(), s.color, 18));
            picture.setImageBitmap(thumb);
            name.setText(current ? s.name + " \u2713" : s.name);
            setContentDescription(current ? s.name + ", your wallpaper now" : s.name);
        }
        @Override protected void onMeasure(int w, int h) { super.onMeasure(w, MeasureSpec.makeMeasureSpec(MeasureSpec.getSize(w) * 16 / 10, MeasureSpec.EXACTLY)); }
    }
}
