//! What covers the upper body: jackets, shirts, dresses and coats, and the arms in them.

use super::build;
use super::hold::{self, Hold, between, down_the_arm, off_the_arm, shoulder_share};
use super::net::Draft;
use super::paint::{Look, Neck, Paint, Skin, Top, paint};
use super::solid::{Ball, Cone, Girth, Lathe, Solid, bell, bumps, girth, meld, melt, mirror, sine, wave};
use super::who::{Cut, Who};
use super::wrap::{Ring, Wrap, ring};
use crate::gait::skeleton::{ARM, Bone, FOREARM, PALM, Side, UPPER_ARM, joint};
use crate::math::{PI, Vec3, lerp, round, sat, smooth, v3};

/// From the shoulder to the wrist.
const WRIST: f64 = UPPER_ARM + FOREARM;
/// More than any crease or bulge stands out.
const DEEPEST: f64 = 0.02;
/// Where the rays start that spread over the shoulders.
const BREAST: Vec3 = v3(0., 1.335, -0.014);

/// The top with somebody in it, as a solid.
pub struct Garment {
    pub kind: Top,
    pub cut: Cut,
    polo_neck: bool,
    /// Where the left arm starts, and how thick it is there without a sleeve.
    shoulder: Vec3,
    arm: f64,
    core: Lathe,
    bust: Option<Ball>,
    /// From the neck to the shoulder.
    yoke: Cone,
    upper_arm: Cone,
    forearm: Cone,
    /// The very beginning of the arm.
    stub: Cone,
}

impl Garment {
    pub fn new(who: &Who) -> Self {
        let cut = Cut::of(who);
        let Cut { thick, sleeve, .. } = cut;
        let narrow = if who.woman { -0.010 } else { 0. };
        let shoulder = joint::SHOULDER + v3(narrow, 0., 0.);
        let (arm, neck) = if who.woman { (0.0415, 0.036) } else { (0.0465, 0.042) };
        let (arm, neck) = (arm * (who.girth * 0.5 + 0.5), neck + thick * 0.62);
        let (upper, elbow) = (arm + sleeve, arm * 0.83 + sleeve);
        let at = |s| arm_line(shoulder, s);
        let bust = who.woman && !matches!(who.top, Top::Coat | Top::Quilted);
        Self {
            kind: who.top,
            cut,
            polo_neck: who.polo_neck,
            shoulder,
            arm,
            core: Lathe::new(&rows(who, &cut), if who.top == Top::Quilted { 2.05 } else { 2.3 }),
            bust: bust.then(|| {
                let reach = v3(0.060 + thick * 0.4, 0.058 + thick * 0.3, 0.052 + thick * 0.4);
                Ball::new(v3(0.066, 1.262, 0.070 + thick * 0.6), reach)
            }),
            yoke: Cone::new(v3(0.040, 1.462, -0.022), shoulder + v3(-0.010, 0.004, 0.), neck, arm + sleeve * 0.9),
            upper_arm: Cone::new(at(0.), at(UPPER_ARM), upper, elbow),
            forearm: Cone::new(at(UPPER_ARM), at(WRIST + 0.03), elbow, arm * 0.60 + sleeve * 0.85),
            stub: Cone::new(at(-0.004), at(0.045), upper, arm * (1. - 0.17 * 0.045 / UPPER_ARM) + sleeve),
        }
    }

    /// The trunk without the yoke and the arms.
    fn core(&self, p: Vec3, far: f64) -> f64 {
        let core = |far| self.core.at(p, far);
        match &self.bust {
            Some(bust) => melt(0.035, far, core, |far| bust.at(mirror(p), far)),
            None => core(far),
        }
    }

    /// Lays the cloth in folds. `smooth`: how far `p` is outside of it without them.
    fn fold(&self, p: Vec3, smooth: f64, far: f64) -> f64 {
        if smooth >= far + DEEPEST { far } else { smooth - self.creases(p) - self.quilting(p) }
    }

    /// How far creases and folds stand out.
    fn creases(&self, p: Vec3) -> f64 {
        let q = mirror(p);
        if q.x > 0.15 && p.y < 1.40 && off_the_arm(q) < 0.11 { self.sleeve_creases(q) } else { self.trunk_creases(p) }
    }

    /// Creases across the crook of the elbow and above a cuff.
    fn sleeve_creases(&self, q: Vec3) -> f64 {
        /// How far down from the elbow, how wide and how deep.
        const ELBOW: [[f64; 3]; 5] =
            [[0., 0.011, -1.1], [0.026, 0.012, 1.], [-0.026, 0.012, 1.], [0.055, 0.014, 0.55], [-0.056, 0.014, 0.5]];
        let s = down_the_arm(q);
        let elbow = if (s - UPPER_ARM).abs() < 0.13 {
            let crook = smooth(-0.05, 0.03, q.z - joint::SHOULDER.z) * 0.75 + 0.25;
            crook * ELBOW.iter().map(|&[at, wide, deep]| deep * bell((s - UPPER_ARM - at) / wide)).sum::<f64>()
        } else {
            0.
        };
        let cuff = if self.has_long_sleeves() { smooth(WRIST - 0.09, WRIST - 0.02, s) } else { 0. };
        self.cut.soft * (0.0060 * elbow + wave(0.0042 * cuff, || s * 120. + q.z * 40.))
    }

    /// Slack in the trunk, folds above a hem that is pulled tight, and the long falls of a skirt.
    fn trunk_creases(&self, p: Vec3) -> f64 {
        let Cut { soft, hem, .. } = self.cut;
        let slack = 0.0036 * soft * smooth(1.40, 1.25, p.y);
        let mut out = if slack > 0. { slack * bumps(p * v3(0.8, 1.6, 0.8)) } else { 0. };
        if matches!(self.kind, Top::Hood | Top::Knit | Top::Tee | Top::Shirt) {
            let pulled = 0.0050 * soft * bell((p.y - hem - 0.055) / 0.035);
            out += wave(pulled, || p.y * 95. + p.x * 22. + p.z * 14.);
        }
        if self.cut.is_long() {
            let (deep, folds) = if self.kind == Top::Dress { (0.0095, 11.) } else { (0.0060, 7.) };
            out += wave(deep * smooth(0.98, 0.62, p.y), || p.z.atan2(p.x) * folds + 1.2 + p.y * 3.);
        }
        out
    }

    /// The bulges of a quilted jacket, which run round the arms and round the trunk.
    fn quilting(&self, p: Vec3) -> f64 {
        if self.kind != Top::Quilted {
            return 0.;
        }
        let q = mirror(p);
        let along = if q.x > 0.17 && p.y < 1.40 { down_the_arm(q) } else { 1.44 - p.y };
        0.0105 * sine(along / 0.062 * PI).abs().sqrt() - 0.006
    }

    fn has_long_sleeves(&self) -> bool {
        self.cut.cuff > 0.5
    }

    /// Which bones carry the trunk above the waist, and the part of the sleeves that lies against it. Whichever skin is
    /// nearer has the point, that of the trunk or that of the arm.
    pub fn hold(&self, p: Vec3) -> Hold {
        let q = mirror(p);
        if q.y > 1.10 && q.x > 0.09 {
            let s = down_the_arm(q);
            let u = smooth(0.07, 0.20, s);
            let nearer = self.core(p, f64::INFINITY) - off_the_arm(q) + self.arm + self.cut.sleeve;
            let share = shoulder_share(s) * smooth(-0.050 + 0.035 * u, 0.034 - 0.029 * u, nearer);
            if share > 0.004 {
                return between(Bone::Chest, Side::of(p.x).limbs().upper_arm, share);
            }
        }
        hold::trunk(p)
    }

    fn trunk_hold(&self, p: Vec3) -> Hold {
        if p.y >= 0.99 {
            self.hold(p)
        } else if self.cut.is_long() {
            hold::skirt(p)
        } else {
            hold::seat(p)
        }
    }

    /// A sleeve follows the trunk's own rule as far as the armpit, or the two nets would part when the arm swings.
    fn sleeve_hold(&self, p: Vec3) -> Hold {
        if down_the_arm(mirror(p)) >= 0.235 { hold::arm(p) } else { self.hold(p) }
    }

    /// How far a point is past the seam of the armhole, from 0 to 1, for the painter. 0.5 is on the seam.
    fn past_seam(&self, p: Vec3, sleeve: bool) -> f64 {
        let past = p.x.abs() - (self.shoulder.x - joint::SHOULDER.x) - 0.157 + 0.9 * (p.y - 1.375).powi(2);
        // the trunk has a sleeve side only above the armpit
        let past = if sleeve { past } else { past.min(p.y - 1.315) };
        sat(0.5 + past / 0.1)
    }

    /// Where the middle of the arm is, `s` meters down from the shoulder.
    pub fn arm_at(&self, side: Side, s: f64) -> Vec3 {
        side.place(arm_line(self.shoulder, s))
    }

    /// Level rings first, then a fan of rays over the shoulders, then the neckline.
    pub fn draw_trunk(&self, draft: &mut Draft, shade: &dyn Solid) {
        let level = |y: f64| ring(v3(0., y, -0.010), 0.4);
        let fan = |lift: f64, front: f64| ring(BREAST, 0.30).lift(lift).front(front);
        let (hem, [neck, dip], fine) = (self.cut.hem, self.cut.neckline, draft.detail.is_fine());

        let mut rings = Vec::new();
        if fine {
            rings.extend([level(hem + 0.016).inset(0.012), level(hem + 0.001).inset(0.006)]);
        }
        rings.extend(draft.detail.some(&self.levels()).into_iter().map(level));
        let lifts: &[f64] =
            draft.detail.pick([&[0.10, 0.24, 0.38, 0.54, 0.74, 0.95], &[0.24, 0.38, 0.54, 0.95], &[0.24, 0.54, 0.95]]);
        let low = if self.kind == Top::Dress { -0.24 } else { 0. };
        rings.extend(lifts.iter().map(|&lift| fan(lift, if lift > 0.7 { low } else { 0. })));
        rings.push(fan(neck, dip));
        if fine {
            rings.push(fan(neck + 0.012, dip).inset(0.006));
        }

        let paint = Paint { look: Look::Top(self.kind), tag: u8::from(self.polo_neck) };
        let around = draft.detail.pick([36, 20, 10]);
        Wrap {
            shade: Some(shade),
            bend: Some(&|p| self.past_seam(p, false)),
            ..Wrap::new(around, paint, &|p| self.trunk_hold(p))
        }
        .draw(draft, &Trunk(self), &rings);
    }

    /// The heights of the level rings.
    fn levels(&self) -> Vec<f64> {
        const LONG: [f64; 4] = [0.56, 0.62, 0.68, 0.74];
        const UP: [f64; 14] = [0.80, 0.84, 0.88, 0.92, 0.96, 1.0, 1.04, 1.08, 1.12, 1.16, 1.20, 1.24, 1.28, 1.32];
        let hem = self.cut.hem;
        let mut levels = vec![hem, hem + 0.018];
        if self.cut.is_long() {
            levels.extend(LONG.iter().filter(|&&y| y > hem + 0.03));
        }
        levels.extend(UP.iter().filter(|&&y| y > hem + 0.025));
        levels
    }

    /// A sleeve, and what comes out of it: the bare arm or the cuff of a shirt.
    pub fn draw_arm(&self, draft: &mut Draft, side: Side, shade: &dyn Solid) {
        self.draw_sleeve(draft, side, shade);
        if !self.has_long_sleeves() {
            self.draw_bare_arm(draft, side, shade);
        } else if self.kind == Top::Jacket && draft.detail.is_fine() {
            self.draw_cuff(draft, side, shade);
        }
    }

    fn draw_sleeve(&self, draft: &mut Draft, side: Side, shade: &dyn Solid) {
        let cuff = self.cut.cuff;
        let mut rings = vec![ring(self.arm_at(side, -0.030), 0.105).inset(0.016)];
        rings.extend(self.arm_rings(side, -0.012, cuff, draft.detail.pick([0.022, 0.055, 0.13]), 0.105));
        if draft.detail.is_fine() {
            rings.push(ring(self.arm_at(side, cuff + 0.001), 0.1).inset(0.004));
            rings.push(ring(self.arm_at(side, cuff - 0.012), 0.1).inset(0.010));
        }
        let paint = paint(Look::Top(self.kind));
        Wrap {
            bend: Some(&|p| self.past_seam(p, true)),
            sink: Some(&under_the_trunk),
            ..self.round_the_arm(draft.detail.pick([16, 9, 6]), paint, side, shade, &|p| self.sleeve_hold(p))
        }
        .draw(draft, self, &rings);
    }

    fn draw_bare_arm(&self, draft: &mut Draft, side: Side, shade: &dyn Solid) {
        let upper =
            Cone::new(arm_line(self.shoulder, 0.), arm_line(self.shoulder, UPPER_ARM), self.arm, self.arm * 0.82);
        let skin = |p: Vec3| {
            let q = mirror(p);
            meld(0.02, upper.distance(q), self.bare_forearm(q))
        };
        let step = draft.detail.pick([0.03, 0.07, 0.16]);
        let mut rings: Vec<Ring> = self.arm_rings(side, self.cut.cuff - 0.02, WRIST - 0.004, step, 0.07).collect();
        rings.push(ring(self.arm_at(side, WRIST + 0.008), 0.07).inset(0.0035));
        rings.push(ring(self.arm_at(side, WRIST + 0.016), 0.07).inset(0.012));
        let around = draft.detail.pick([10, 7, 5]);
        self.round_the_arm(around, paint(Look::Skin(Skin::Plain)), side, shade, &hold::arm).draw(draft, &skin, &rings);
    }

    /// It gets thinner and flatter toward the wrist.
    fn bare_forearm(&self, q: Vec3) -> f64 {
        let s = down_the_arm(q);
        let middle = arm_line(self.shoulder, s.clamp(UPPER_ARM, WRIST + 0.03));
        let toward_wrist = smooth(UPPER_ARM + 0.05, WRIST - 0.01, s);
        let flat = lerp(1., 0.70, toward_wrist);
        let muscle = 0.003 * smooth(UPPER_ARM, UPPER_ARM + 0.06, s) * smooth(UPPER_ARM + 0.17, UPPER_ARM + 0.07, s);
        let radius = lerp(self.arm * 0.86, 0.0282, toward_wrist) + muscle;
        let across = (q - middle).dot(PALM) / flat;
        let deep = q.z - middle.z;
        ((deep * deep + across * across).sqrt() - radius) * flat
    }

    fn draw_cuff(&self, draft: &mut Draft, side: Side, shade: &dyn Solid) {
        let at = |s| arm_line(self.shoulder, s);
        let (near, far) = (self.arm * 0.60 + 0.007, self.arm * 0.58 + 0.007);
        let cuff = Cone::new(at(WRIST - 0.02), at(WRIST + 0.02), near, far);
        let rings = [-0.01, 0.016].map(|s| ring(self.arm_at(side, WRIST + s), 0.05));
        self.round_the_arm(10, paint(Look::Shirt(Neck::Collar)), side, shade, &hold::arm).draw(
            draft,
            &|p: Vec3| cuff.distance(mirror(p)),
            &rings,
        );
    }

    fn arm_rings(&self, side: Side, from: f64, to: f64, step: f64, reach: f64) -> impl Iterator<Item = Ring> {
        let count = round((to - from) / step).max(1.) as usize;
        let at = move |i: usize| ring(self.arm_at(side, lerp(from, to, i as f64 / count as f64)), reach);
        (0..=count).map(at)
    }

    fn round_the_arm<'a>(
        &self,
        around: usize,
        paint: Paint,
        side: Side,
        shade: &'a dyn Solid,
        hold: &'a dyn Fn(Vec3) -> Hold,
    ) -> Wrap<'a> {
        Wrap { x: side.place(PALM), shade: Some(shade), ..Wrap::new(around, paint, hold) }
    }
}

impl Solid for Garment {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        let q = mirror(p);
        let arm = |far| melt(0.02, far, |far| self.upper_arm.at(q, far), |far| self.forearm.at(q, far));
        let trunk = |far| melt(0.05, far, |far| self.yoke.at(q, far), |far| self.core(p, far));
        self.fold(p, melt(0.034, far + DEEPEST, arm, trunk), far)
    }
}

/// The same without the arms.
pub struct Trunk<'a>(pub &'a Garment);

impl Solid for Trunk<'_> {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        let (top, q) = (self.0, mirror(p));
        let trunk = |far| melt(0.05, far, |far| top.core(p, far), |far| top.yoke.at(q, far));
        top.fold(p, melt(0.034, far + DEEPEST, trunk, |far| top.stub.at(q, far)), far)
    }
}

/// The line through the middle of the left arm, `s` meters down from the shoulder.
fn arm_line(shoulder: Vec3, s: f64) -> Vec3 {
    shoulder + ARM * s + v3(0., 0., 0.004 * smooth(UPPER_ARM, WRIST, s))
}

/// The girth of the trunk with the top on.
fn rows(who: &Who, cut: &Cut) -> Vec<Girth> {
    let dress = who.top == Top::Dress;
    let thick = |y: f64| {
        let wider = if dress {
            0.050 * smooth(0.95, 0.55, y) - 0.010 * smooth(1.0, 1.06, y) * smooth(1.2, 1.1, y)
        } else if cut.is_long() {
            0.046 * smooth(1.0, 0.5, y)
        } else if who.top == Top::Jacket {
            0.010 * smooth(0.98, 0.80, y)
        } else {
            0.
        };
        cut.thick + cut.loose * bell((y - 1.11) / 0.13) + wider
    };
    let mut rows = build::trunk(who, thick);
    if cut.is_long() {
        // it goes on below the seat, and gets wider
        let Girth { side, front, back, .. } = rows.remove(0);
        let flare = if dress { 0.034 } else { 0.026 };
        let bottom = girth(cut.hem - 0.05, side + flare, front + 0.044, back + 0.034, 0.);
        rows.splice(0..0, [bottom, girth(0.68, side + 0.010, front + 0.020, back + 0.014, -0.002)]);
    }
    rows
}

/// A sleeve dives under the net of the trunk where the arm has little say.
fn under_the_trunk(hold: &Hold) -> f64 {
    let share = match hold.bones {
        [_, Bone::LeftUpperArm | Bone::RightUpperArm] => hold.share,
        [Bone::Chest | Bone::Spine | Bone::Pelvis, _] => 0.,
        _ => 1.,
    };
    0.024 * smooth(0.50, 0.22, share)
}
