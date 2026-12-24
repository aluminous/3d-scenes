//! The trees themselves.
use super::{Bark, Crown, Fork, Hang, Kind, Leaf, NT, Needles, Profile, Species, Top, pal, wood};

/// What every tree starts from.
const PLAIN: Species = Species {
    id: "",
    kind: Kind::Conifer,
    home: [0.0; 6],
    tier: 0,
    sp: 0.0,
    shade: 0.12,
    wet: 0.0,
    h: 0.0,
    r: 0.0,
    cr: 0.0,
    sweep: 0.0,
    flare: 0.0,
    flare_h: None,
    flute: 0.0,
    stubs: 0,
    sag: 0.0,
    moss: 0,
    start: 0.0,
    top: Top::Whole,
    snag: false,
    profile: Profile::Cone,
    len: 0.0,
    step: 0.0,
    whorl: 0.0,
    gap: 0.0,
    rise: [0.0; 2],
    up: 0.0,
    limb_r: 0.0,
    hangs: 0,
    thin: 1.0,
    needles: Needles::Spray,
    y0: 0.0,
    stems: 1,
    spread: 0.0,
    fork: None,
    kink: 0.0,
    lead: 0.0,
    roots: 0,
    crown: Crown::Oval,
    off: 0.0,
    clumps: 0,
    clump_r: 0.0,
    clump_h: 0.0,
    light: 0,
    pace: 0.0,
    climb: 0.0,
    tuft: false,
    leaves: 0.0,
    hang: None,
    leaf: Leaf::Spruce,
    pal: 0,
    card: 0.0,
    bark: wood(Bark::Wood, "none"),
    limbs: None,
    twigs: None,
    tone: None,
    grain: 0.0,
    far: 0.0,
};

const CONIFER: Species = Species {
    kind: Kind::Conifer,
    sweep: 0.012,
    flare: 0.35,
    sag: 0.18,
    len: 0.0,
    step: 0.52,
    whorl: 6.0,
    gap: 0.05,
    rise: [-0.1, 0.7],
    up: 0.12,
    limb_r: 0.011,
    leaf: Leaf::Spruce,
    card: 1.3,
    grain: 0.75,
    ..PLAIN
};

const BROAD: Species = Species {
    kind: Kind::Broad,
    sweep: 0.05,
    flare: 0.45,
    stubs: 2,
    sag: 0.02,
    kink: 0.1,
    lead: 0.8,
    roots: 5,
    crown: Crown::Oval,
    clumps: 48,
    clump_r: 1.5,
    clump_h: 0.7,
    light: 1700,
    pace: 0.36,
    climb: 0.12,
    leaves: 3000.0,
    card: 0.9,
    grain: 0.8,
    ..PLAIN
};

#[rustfmt::skip]
pub static TREES: [Species; NT] = with_shade([
    // ---- redwood grove
    Species {
        id: "redwood veteran", home: [0.95, 0.0, 0.0, 0.0, 0.0, 0.0], tier: 0, sp: 4.6, h: 60.0, r: 1.95, cr: 6.0,
        sweep: 0.004, flare: 0.95, flute: 1.0, top: Top::Broken, start: 0.4, profile: Profile::Old, len: 7.4,
        step: 1.0, whorl: 5.0, gap: 0.18, rise: [-0.18, 0.5], up: 0.2, limb_r: 0.02, sag: 0.3, leaf: Leaf::Redwood,
        pal: pal("redwood"), card: 2.3, bark: wood(Bark::Redwood, "none"), limbs: Some(wood(Bark::Spruce, "none")),
        grain: 1.9, ..CONIFER
    },
    Species {
        id: "redwood", home: [1.7, 0.0, 0.0, 0.0, 0.0, 0.0], tier: 0, sp: 3.4, h: 47.0, r: 1.2, cr: 5.0, sweep: 0.004,
        flare: 0.8, flute: 0.9, start: 0.33, profile: Profile::Tall, len: 5.8, step: 0.78, whorl: 5.0, gap: 0.14,
        rise: [-0.12, 0.6], up: 0.15, limb_r: 0.015, sag: 0.3, leaf: Leaf::Redwood, pal: pal("redwood"), card: 2.1,
        bark: wood(Bark::Redwood, "none"), limbs: Some(wood(Bark::Spruce, "none")), grain: 1.7, ..CONIFER
    },
    Species {
        id: "slender redwood", home: [1.3, 0.0, 0.0, 0.0, 0.0, 0.0], tier: 0, sp: 2.7, h: 38.0, r: 0.82, cr: 4.3,
        sweep: 0.005, flare: 0.7, flute: 0.8, stubs: 8, start: 0.2, profile: Profile::Tall, len: 5.0, step: 0.68,
        whorl: 5.0, gap: 0.12, rise: [-0.15, 0.6], limb_r: 0.013, sag: 0.26, leaf: Leaf::Redwood, pal: pal("redwood"),
        card: 1.9, bark: wood(Bark::Redwood, "none"), limbs: Some(wood(Bark::Spruce, "none")), grain: 1.5, ..CONIFER
    },
    Species {
        id: "young redwood", home: [0.55, 0.0, 0.0, 0.0, 0.0, 0.0], tier: 1, sp: 1.9, shade: 0.8, h: 15.0, r: 0.22,
        cr: 2.6, start: 0.05, len: 3.0, step: 0.5, whorl: 5.0, sag: 0.22, leaf: Leaf::Redwood, pal: pal("redwood"),
        bark: wood(Bark::Redwood, "none"), limbs: Some(wood(Bark::Spruce, "none")), grain: 0.9, ..CONIFER
    },
    Species {
        id: "Douglas fir", home: [0.7, 0.0, 0.0, 0.1, 0.0, 0.0], tier: 0, sp: 2.8, h: 43.0, r: 0.68, cr: 4.6,
        sweep: 0.006, flare: 0.5, stubs: 16, start: 0.42, profile: Profile::Crown, len: 5.3, step: 0.7, whorl: 5.0,
        gap: 0.2, rise: [-0.2, 0.7], up: 0.22, limb_r: 0.014, sag: 0.2, pal: pal("fir"), card: 1.7,
        bark: wood(Bark::Maple, "douglas"), grain: 1.3, ..CONIFER
    },
    Species {
        id: "hemlock", home: [0.9, 0.35, 0.0, 0.0, 0.0, 0.0], tier: 1, sp: 2.2, shade: 0.9, h: 20.0, r: 0.24, cr: 3.2,
        top: Top::Nod, stubs: 5, start: 0.08, len: 3.7, step: 0.42, gap: 0.08, rise: [-0.12, 0.5], up: 0.08,
        sag: 0.34, pal: pal("hemlock"), card: 1.25, bark: wood(Bark::Spruce, "none"), ..CONIFER
    },
    Species {
        id: "bigleaf maple", home: [0.65, 0.0, 0.0, 0.0, 0.0, 0.0], tier: 1, sp: 2.6, shade: 0.7, wet: 0.4, h: 13.5,
        r: 0.24, cr: 5.2, stems: 3, spread: 0.42, kink: 0.2, crown: Crown::Round, y0: 0.34, clumps: 40, clump_r: 1.6,
        light: 1300, leaves: 2600.0, sag: 0.03, moss: 18, leaf: Leaf::Maple, pal: pal("lime"), card: 0.95,
        bark: wood(Bark::Maple, "none"), ..BROAD
    },
    Species {
        id: "burnt snag", home: [0.16, 0.0, 0.0, 0.0, 0.0, 0.0], tier: 0, sp: 3.2, h: 16.0, r: 0.95, cr: 1.5,
        sweep: 0.02, flare: 0.8, flute: 1.0, top: Top::Snapped, snag: true, stubs: 4, start: 0.5, len: 1.6, step: 1.6,
        whorl: 2.0, limb_r: 0.03, bark: wood(Bark::Redwood, "burnt"), grain: 1.6, ..CONIFER
    },
    // ---- autumn hardwoods
    Species {
        id: "sugar maple", home: [0.0, 1.5, 0.0, 0.0, 0.0, 0.0], tier: 0, sp: 2.9, h: 18.0, r: 0.34, cr: 5.2,
        fork: Some(Fork { at: 0.38, limbs: 3, split: 0.34 }), y0: 0.33, clumps: 58, clump_r: 1.55, light: 2200,
        leaves: 3700.0, leaf: Leaf::Maple, pal: pal("sugar"), card: 0.86, bark: wood(Bark::Maple, "none"), ..BROAD
    },
    Species {
        id: "round maple", home: [0.0, 1.2, 0.0, 0.0, 0.0, 0.0], tier: 0, sp: 2.8, h: 13.5, r: 0.27, cr: 5.0,
        fork: Some(Fork { at: 0.25, limbs: 3, split: 0.5 }), crown: Crown::Round, y0: 0.29, clumps: 50, light: 2000,
        leaves: 3300.0, leaf: Leaf::Maple, pal: pal("round"), card: 0.82, bark: wood(Bark::Maple, "none"), ..BROAD
    },
    Species {
        id: "red maple", home: [0.0, 1.1, 0.05, 0.0, 0.35, 0.0], tier: 1, sp: 2.1, wet: 0.5, h: 12.5, r: 0.16,
        cr: 3.6, stems: 2, spread: 0.2, kink: 0.15, y0: 0.32, clumps: 30, clump_r: 1.25, light: 1100, leaves: 2000.0,
        leaf: Leaf::Maple, pal: pal("scarlet"), card: 0.72, bark: wood(Bark::Beech, "grey"), ..BROAD
    },
    Species {
        id: "red oak", home: [0.0, 0.8, 0.0, 0.0, 0.0, 0.0], tier: 0, sp: 3.4, wet: -0.3, h: 16.5, r: 0.46, cr: 7.0,
        fork: Some(Fork { at: 0.29, limbs: 3, split: 0.62 }), sweep: 0.08, kink: 0.35, flare: 0.6, roots: 7, stubs: 5,
        crown: Crown::Dome, y0: 0.27, clumps: 60, clump_r: 1.7, light: 2400, leaves: 4400.0, pace: 0.4,
        leaf: Leaf::Oak, pal: pal("oak"), bark: wood(Bark::Oak, "none"), grain: 1.0, ..BROAD
    },
    Species {
        id: "beech", home: [0.03, 0.75, 0.0, 0.0, 0.0, 0.0], tier: 0, sp: 2.8, shade: 0.7, h: 17.0, r: 0.34, cr: 5.0,
        lead: 0.88, flare: 0.75, roots: 7, stubs: 1, y0: 0.24, clumps: 64, clump_r: 1.35, clump_h: 0.45, light: 2400,
        leaves: 4400.0, climb: 0.02, leaf: Leaf::Beech, pal: pal("beech"), card: 0.74,
        bark: wood(Bark::Beech, "none"), grain: 1.0, ..BROAD
    },
    Species {
        id: "white pine", home: [0.0, 0.4, 0.12, 0.0, 0.0, 0.0], tier: 0, sp: 2.8, h: 25.0, r: 0.36, cr: 4.2,
        stubs: 10, start: 0.3, profile: Profile::Crown, len: 4.4, step: 0.95, gap: 0.12, rise: [0.0, 0.75], up: 0.22,
        needles: Needles::Plate, sag: 0.0, leaf: Leaf::Pine, pal: pal("whitepine"), card: 1.0,
        bark: wood(Bark::Pine, "grey"), grain: 0.9, ..CONIFER
    },
    Species {
        id: "young maple", home: [0.06, 1.2, 0.0, 0.0, 0.0, 0.0], tier: 2, sp: 1.1, shade: 0.8, h: 5.6, r: 0.04,
        cr: 1.5, lead: 0.92, flare: 0.15, roots: 0, stubs: 0, y0: 0.18, clumps: 20, clump_r: 0.75, light: 330,
        leaves: 620.0, pace: 0.26, leaf: Leaf::Maple, pal: pal("gold"), card: 0.55, bark: wood(Bark::Beech, "twig"),
        grain: 0.35, ..BROAD
    },
    // ---- pine and birch
    Species {
        id: "Scots pine", home: [0.0, 0.0, 1.5, 0.22, 0.0, 0.0], tier: 0, sp: 2.3, wet: -0.5, h: 23.0, r: 0.2,
        cr: 3.7, sweep: 0.03, kink: 0.14, lead: 0.93, flare: 0.3, stubs: 12, crown: Crown::Crown, y0: 0.6, clumps: 16,
        clump_r: 1.35, clump_h: 0.25, light: 1150, leaves: 1800.0, climb: 0.1, tuft: true, leaf: Leaf::Pine,
        pal: pal("scots"), card: 0.7, bark: wood(Bark::Pine, "scots"), tone: Some([0.3, 0.5]), grain: 1.0, ..BROAD
    },
    Species {
        id: "leaning Scots pine", home: [0.0, 0.0, 1.1, 0.12, 0.0, 0.0], tier: 0, sp: 2.3, wet: -0.5, h: 19.5,
        r: 0.19, cr: 4.2, sweep: 0.06, kink: 0.25, lead: 0.9, flare: 0.3, stubs: 9, crown: Crown::Flat, y0: 0.52,
        off: 1.4, clumps: 14, clump_h: 0.23, light: 1100, leaves: 1700.0, climb: 0.08, tuft: true, leaf: Leaf::Pine,
        pal: pal("scots"), card: 0.7, bark: wood(Bark::Pine, "scots"), tone: Some([0.25, 0.45]), grain: 1.0, ..BROAD
    },
    Species {
        id: "old Scots pine", home: [0.0, 0.0, 0.45, 0.05, 0.0, 0.0], tier: 0, sp: 3.1, wet: -0.4, h: 15.0, r: 0.31,
        cr: 5.4, fork: Some(Fork { at: 0.36, limbs: 2, split: 0.6 }), sweep: 0.08, kink: 0.45, roots: 6, stubs: 8,
        crown: Crown::Flat, y0: 0.36, clumps: 19, clump_r: 1.6, clump_h: 0.25, light: 1450, leaves: 2350.0,
        climb: 0.06, tuft: true, leaf: Leaf::Pine, pal: pal("scots"), card: 0.74, bark: wood(Bark::Pine, "scots"),
        tone: Some([0.28, 0.55]), grain: 1.1, ..BROAD
    },
    Species {
        id: "pole pine", home: [0.0, 0.0, 0.7, 0.1, 0.0, 0.0], tier: 1, sp: 1.6, wet: -0.4, h: 11.5, r: 0.11, cr: 1.9,
        sweep: 0.03, stubs: 9, start: 0.42, profile: Profile::Crown, len: 1.9, step: 0.5, whorl: 5.0, gap: 0.1,
        rise: [0.15, 0.95], up: 0.2, needles: Needles::Tuft, sag: -0.05, leaf: Leaf::Pine, pal: pal("scots"),
        card: 0.72, bark: wood(Bark::Pine, "scots"), tone: Some([0.38, 0.72]), grain: 0.6, ..CONIFER
    },
    Species {
        id: "young pine", home: [0.0, 0.0, 1.1, 0.1, 0.0, 0.0], tier: 2, sp: 1.1, wet: -0.4, h: 4.6, r: 0.055,
        cr: 1.1, flare: 0.1, start: 0.05, len: 1.25, step: 0.42, whorl: 5.0, rise: [0.35, 1.1], up: 0.25,
        needles: Needles::Tuft, sag: -0.12, leaf: Leaf::Pine, pal: pal("scots"), card: 0.6,
        bark: wood(Bark::Pine, "twig"), grain: 0.4, ..CONIFER
    },
    Species {
        id: "silver birch", home: [0.03, 0.45, 1.25, 0.05, 0.0, 0.0], tier: 0, sp: 1.9, h: 17.0, r: 0.13, cr: 2.7,
        kink: 0.12, lead: 0.95, flare: 0.35, roots: 3, y0: 0.26, clumps: 46, clump_r: 1.0, light: 1500,
        leaves: 2500.0, climb: 0.2, hang: Some(Hang { shoots: 90, len: 1.3, leaf: None }), leaf: Leaf::Birch,
        pal: pal("birch"), card: 0.66, bark: wood(Bark::Birch, "birch"), tone: Some([0.02, 0.1]),
        twigs: Some(wood(Bark::Cherry, "twig")), ..BROAD
    },
    Species {
        id: "birch clump", home: [0.0, 0.2, 0.8, 0.04, 0.1, 0.0], tier: 0, sp: 2.3, h: 13.0, r: 0.095, cr: 3.2,
        stems: 4, spread: 0.2, sweep: 0.06, lead: 0.92, flare: 0.3, roots: 2, crown: Crown::Round, y0: 0.24,
        clump_r: 1.05, light: 1600, leaves: 2700.0, climb: 0.16,
        hang: Some(Hang { shoots: 80, len: 1.2, leaf: None }), leaf: Leaf::Birch, pal: pal("birchgreen"), card: 0.64,
        bark: wood(Bark::Birch, "birch"), tone: Some([0.03, 0.12]), twigs: Some(wood(Bark::Cherry, "twig")),
        grain: 0.6, ..BROAD
    },
    Species {
        id: "young birch", home: [0.0, 0.25, 1.0, 0.12, 0.0, 0.0], tier: 2, sp: 1.0, h: 5.4, r: 0.03, cr: 1.0,
        lead: 0.95, flare: 0.1, roots: 0, stubs: 0, y0: 0.16, clumps: 18, clump_r: 0.6, light: 300, leaves: 560.0,
        pace: 0.25, climb: 0.3, leaf: Leaf::Birch, pal: pal("birch"), card: 0.48, bark: wood(Bark::Cherry, "twig"),
        grain: 0.35, ..BROAD
    },
    Species {
        id: "aspen", home: [0.0, 0.15, 0.75, 0.12, 0.0, 0.0], tier: 0, sp: 1.7, wet: 0.2, h: 16.0, r: 0.13, cr: 2.3,
        lead: 0.94, flare: 0.3, stubs: 7, crown: Crown::Column, y0: 0.44, clumps: 34, clump_r: 1.0, light: 1200,
        leaves: 2200.0, climb: 0.14, leaf: Leaf::Round, pal: pal("gold"), card: 0.62,
        bark: wood(Bark::Birch, "aspen"), tone: Some([0.05, 0.4]), twigs: Some(wood(Bark::Beech, "twig")), ..BROAD
    },
    Species {
        id: "rowan", home: [0.04, 0.1, 0.45, 0.05, 0.0, 0.0], tier: 1, sp: 1.4, shade: 0.4, h: 6.2, r: 0.055, cr: 2.0,
        stems: 3, spread: 0.26, flare: 0.1, roots: 0, stubs: 0, crown: Crown::Vase, y0: 0.24, clumps: 25,
        clump_r: 0.8, light: 520, leaves: 1100.0, pace: 0.28, leaf: Leaf::Sprig, pal: pal("rowan"), card: 0.6,
        bark: wood(Bark::Cherry, "twig"), grain: 0.45, ..BROAD
    },
    Species {
        id: "juniper", home: [0.0, 0.0, 0.5, 0.12, 0.0, 0.0], tier: 2, sp: 1.0, wet: -0.5, h: 2.7, r: 0.05, cr: 0.8,
        flare: 0.1, start: 0.03, profile: Profile::Flame, len: 0.95, step: 0.17, whorl: 5.0, rise: [0.7, 1.25],
        up: 0.2, sag: 0.0, pal: pal("juniper"), card: 0.55, bark: wood(Bark::Spruce, "none"), grain: 0.3, ..CONIFER
    },
    // ---- boreal
    Species {
        id: "Norway spruce", home: [0.0, 0.0, 0.18, 1.5, 0.0, 0.0], tier: 0, sp: 2.1, h: 25.0, r: 0.28, cr: 2.9,
        start: 0.05, len: 3.5, step: 0.47, gap: 0.08, rise: [-0.32, 0.62], up: 0.34, hangs: 3, sag: 0.12,
        pal: pal("spruce"), card: 1.35, bark: wood(Bark::Spruce, "none"), ..CONIFER
    },
    Species {
        id: "ragged spruce", home: [0.0, 0.0, 0.06, 1.2, 0.0, 0.0], tier: 0, sp: 1.8, h: 19.0, r: 0.22, cr: 2.0,
        stubs: 10, start: 0.07, profile: Profile::Spire, len: 2.5, step: 0.42, whorl: 5.0, gap: 0.24,
        rise: [-0.45, 0.4], up: 0.32, hangs: 2, sag: 0.12, pal: pal("spruce"), card: 1.1,
        bark: wood(Bark::Spruce, "none"), ..CONIFER
    },
    Species {
        id: "half-grown spruce", home: [0.0, 0.03, 0.2, 1.2, 0.0, 0.0], tier: 1, sp: 1.6, shade: 0.8, h: 11.0,
        r: 0.12, cr: 1.9, start: 0.03, len: 2.35, step: 0.36, rise: [-0.22, 0.7], up: 0.26, hangs: 1, sag: 0.1,
        pal: pal("spruce"), card: 1.0, bark: wood(Bark::Spruce, "none"), grain: 0.6, ..CONIFER
    },
    Species {
        id: "young spruce", home: [0.0, 0.03, 0.25, 1.4, 0.0, 0.0], tier: 2, sp: 1.0, shade: 0.8, h: 3.6, r: 0.04,
        cr: 1.0, flare: 0.1, start: 0.02, len: 1.25, step: 0.26, whorl: 5.0, rise: [-0.05, 0.8], up: 0.16, sag: 0.05,
        pal: pal("spruce"), card: 0.62, bark: wood(Bark::Spruce, "none"), grain: 0.35, ..CONIFER
    },
    Species {
        id: "spire fir", home: [0.0, 0.0, 0.0, 1.1, 0.0, 0.0], tier: 0, sp: 1.5, h: 16.0, r: 0.16, cr: 1.4,
        start: 0.04, profile: Profile::Spire, len: 1.75, step: 0.31, rise: [-0.5, 0.35], up: 0.2, sag: 0.05,
        pal: pal("fir"), card: 0.85, bark: wood(Bark::Beech, "grey"), grain: 0.8, ..CONIFER
    },
    Species {
        id: "larch", home: [0.0, 0.0, 0.1, 0.55, 0.0, 0.0], tier: 0, sp: 2.0, h: 18.5, r: 0.2, cr: 2.4, start: 0.12,
        len: 3.0, step: 0.5, whorl: 5.0, gap: 0.14, rise: [-0.1, 0.5], up: 0.3, thin: 0.62, sag: 0.16,
        pal: pal("larch"), card: 1.0, bark: wood(Bark::Spruce, "larch"), ..CONIFER
    },
    Species {
        id: "silver snag", home: [0.0, 0.0, 0.1, 0.22, 0.0, 0.0], tier: 1, sp: 1.5, h: 12.5, r: 0.17, cr: 0.8,
        top: Top::Snapped, snag: true, stubs: 6, start: 0.25, len: 1.5, step: 0.55, whorl: 3.0, gap: 0.3,
        rise: [-0.3, 0.3], up: 0.1, limb_r: 0.022, sag: 0.1, bark: wood(Bark::Wood, "silver"), grain: 0.9, ..CONIFER
    },
    // ---- cypress swamp
    Species {
        id: "old cypress", home: [0.0, 0.0, 0.0, 0.0, 1.1, 0.0], tier: 0, sp: 2.9, wet: 1.0, h: 21.0, r: 0.42,
        cr: 5.0, kink: 0.2, lead: 0.9, flare: 2.3, flare_h: Some(1.5), roots: 8, stubs: 8, crown: Crown::Flat,
        y0: 0.58, clumps: 38, clump_r: 1.4, clump_h: 0.5, light: 1500, leaves: 2400.0, climb: 0.0, moss: 46,
        leaf: Leaf::Cypress, pal: pal("cypress"), card: 1.05, bark: wood(Bark::Cypress, "none"), grain: 1.1, ..BROAD
    },
    Species {
        id: "cypress", home: [0.0, 0.0, 0.0, 0.0, 1.4, 0.0], tier: 0, sp: 2.2, wet: 1.0, h: 18.0, r: 0.3, cr: 2.9,
        flare: 1.9, flare_h: Some(1.2), flute: 1.1, stubs: 8, start: 0.34, profile: Profile::Crown, len: 3.3,
        step: 0.36, gap: 0.12, rise: [-0.05, 0.6], up: 0.16, sag: 0.16, moss: 22, leaf: Leaf::Cypress,
        pal: pal("cypress"), card: 1.5, bark: wood(Bark::Cypress, "none"), grain: 1.0, ..CONIFER
    },
    Species {
        id: "young cypress", home: [0.0, 0.0, 0.0, 0.0, 1.0, 0.0], tier: 1, sp: 1.3, wet: 1.0, h: 8.0, r: 0.1,
        cr: 1.5, flare: 0.9, flare_h: Some(0.7), start: 0.12, len: 1.9, step: 0.3, whorl: 5.0, gap: 0.1,
        rise: [0.05, 0.7], up: 0.1, sag: 0.14, leaf: Leaf::Cypress, pal: pal("cypress"), card: 1.05,
        bark: wood(Bark::Cypress, "none"), grain: 0.6, ..CONIFER
    },
    Species {
        id: "water tupelo", home: [0.0, 0.0, 0.0, 0.0, 0.8, 0.0], tier: 0, sp: 2.1, wet: 1.0, h: 15.5, r: 0.25,
        cr: 3.0, lead: 0.9, flare: 2.0, flare_h: Some(1.1), roots: 4, stubs: 5, y0: 0.52, clumps: 36, clump_r: 1.2,
        light: 1300, leaves: 2200.0, moss: 12, leaf: Leaf::Beech, pal: pal("tupelo"), card: 0.74,
        bark: wood(Bark::Oak, "grey"), ..BROAD
    },
    Species {
        id: "willow", home: [0.0, 0.05, 0.08, 0.0, 0.5, 0.12], tier: 1, sp: 2.7, wet: 0.9, h: 9.0, r: 0.33, cr: 4.2,
        fork: Some(Fork { at: 0.22, limbs: 4, split: 0.7 }), kink: 0.4, flare: 0.6, crown: Crown::Dome, y0: 0.36,
        clumps: 32, clump_r: 1.3, light: 800, leaves: 900.0, climb: 0.1,
        hang: Some(Hang { shoots: 620, len: 3.1, leaf: Some(Leaf::Willow) }), leaf: Leaf::Beech, pal: pal("willow"),
        card: 0.6, bark: wood(Bark::Oak, "none"), ..BROAD
    },
    Species {
        id: "swamp alder", home: [0.0, 0.06, 0.1, 0.0, 0.9, 0.0], tier: 2, sp: 1.3, shade: 0.5, wet: 0.8, h: 4.6,
        r: 0.04, cr: 1.8, stems: 5, spread: 0.42, flare: 0.1, roots: 0, stubs: 0, crown: Crown::Vase, y0: 0.18,
        clumps: 22, clump_r: 0.75, light: 420, leaves: 900.0, pace: 0.28, leaf: Leaf::Round, pal: pal("alder"),
        card: 0.52, bark: wood(Bark::Cherry, "twig"), grain: 0.4, ..BROAD
    },
    // ---- blossom orchard
    Species {
        id: "spreading cherry", home: [0.0, 0.0, 0.0, 0.0, 0.0, 1.2], tier: 0, sp: 3.3, h: 8.0, r: 0.25, cr: 5.0,
        fork: Some(Fork { at: 0.2, limbs: 4, split: 1.0 }), sweep: 0.09, kink: 0.5, roots: 6, crown: Crown::Dome,
        y0: 0.26, clumps: 50, clump_r: 1.25, clump_h: 0.6, light: 2100, leaves: 3800.0, pace: 0.32, climb: 0.06,
        leaf: Leaf::Blossom, pal: pal("sakura"), card: 0.7, bark: wood(Bark::Cherry, "none"), ..BROAD
    },
    Species {
        id: "cherry", home: [0.0, 0.02, 0.0, 0.0, 0.0, 1.3], tier: 0, sp: 2.6, h: 6.6, r: 0.17, cr: 3.6,
        fork: Some(Fork { at: 0.24, limbs: 3, split: 0.62 }), sweep: 0.07, kink: 0.4, crown: Crown::Vase, y0: 0.24,
        clumps: 38, clump_r: 1.05, light: 1500, leaves: 2700.0, pace: 0.3, leaf: Leaf::Blossom, pal: pal("pale"),
        card: 0.64, bark: wood(Bark::Cherry, "none"), ..BROAD
    },
    Species {
        id: "weeping cherry", home: [0.0, 0.0, 0.0, 0.0, 0.0, 0.26], tier: 0, sp: 3.0, h: 7.0, r: 0.22, cr: 3.7,
        fork: Some(Fork { at: 0.34, limbs: 4, split: 0.85 }), kink: 0.4, crown: Crown::Dome, y0: 0.42, clumps: 30,
        clump_r: 1.1, clump_h: 0.6, light: 800, leaves: 900.0, pace: 0.32,
        hang: Some(Hang { shoots: 620, len: 2.7, leaf: Some(Leaf::Blossom) }), leaf: Leaf::Blossom,
        pal: pal("sakura"), card: 0.62, bark: wood(Bark::Cherry, "none"), ..BROAD
    },
    Species {
        id: "deep pink cherry", home: [0.0, 0.0, 0.0, 0.0, 0.0, 0.65], tier: 1, sp: 2.3, h: 5.4, r: 0.13, cr: 2.7,
        fork: Some(Fork { at: 0.26, limbs: 4, split: 0.5 }), kink: 0.25, crown: Crown::Vase, y0: 0.27, clumps: 28,
        clump_r: 0.9, clump_h: 0.8, light: 1100, leaves: 2000.0, pace: 0.28, climb: 0.2, leaf: Leaf::Blossom,
        pal: pal("kanzan"), card: 0.6, bark: wood(Bark::Cherry, "none"), ..BROAD
    },
    Species {
        id: "Japanese maple", home: [0.0, 0.1, 0.0, 0.0, 0.0, 0.6], tier: 1, sp: 2.0, shade: 0.5, h: 4.5, r: 0.085,
        cr: 2.6, stems: 2, spread: 0.5, sweep: 0.12, kink: 0.4, flare: 0.2, roots: 3, crown: Crown::Dome, y0: 0.24,
        clumps: 24, clump_r: 0.85, clump_h: 0.38, light: 1100, leaves: 1550.0, pace: 0.26, climb: 0.02,
        leaf: Leaf::Maple, pal: pal("momiji"), card: 0.5, bark: wood(Bark::Beech, "momiji"), grain: 0.5, ..BROAD
    },
    Species {
        id: "black pine", home: [0.0, 0.0, 0.0, 0.0, 0.0, 0.45], tier: 0, sp: 2.5, wet: -0.2, h: 7.4, r: 0.21,
        cr: 3.5, sweep: 0.24, kink: 0.9, lead: 0.9, flare: 0.35, stubs: 3, crown: Crown::Flat, y0: 0.3, off: 1.0,
        clumps: 10, clump_r: 1.2, clump_h: 0.2, light: 800, leaves: 1500.0, pace: 0.32, climb: 0.02, tuft: true,
        leaf: Leaf::Pine, pal: pal("blackpine"), card: 0.58, bark: wood(Bark::Pine, "black"), ..BROAD
    },
    Species {
        id: "keyaki", home: [0.0, 0.06, 0.0, 0.0, 0.0, 0.3], tier: 0, sp: 3.4, h: 14.5, r: 0.36, cr: 5.4,
        fork: Some(Fork { at: 0.19, limbs: 5, split: 0.42 }), flare: 0.5, roots: 7, crown: Crown::Vase, y0: 0.24,
        clumps: 60, clump_r: 1.35, light: 2300, leaves: 4000.0, climb: 0.14, leaf: Leaf::Beech, pal: pal("fresh"),
        card: 0.74, bark: wood(Bark::Beech, "keyaki"), ..BROAD
    },
]);

/// Works out [`Species::far`] from what each tree wears.
const fn with_shade(mut trees: [Species; NT]) -> [Species; NT] {
    let mut i = 0;
    while i < NT {
        let bare_below = trees[i].start > 0.3 || trees[i].sag > 0.3;
        trees[i].far = match trees[i].leaf {
            Leaf::Redwood => 0.68,
            Leaf::Spruce if bare_below => 0.66,
            Leaf::Spruce => 0.8,
            Leaf::Pine => 0.81,
            Leaf::Cypress => 0.9,
            Leaf::Blossom => 1.0,
            _ => 0.92,
        };
        i += 1;
    }
    trees
}
