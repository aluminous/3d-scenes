//! What stands where: rocks, trees and shrubs.
//!
//! Much is drawn by chance, always the same: the order of the draws decides what the place looks like.

use crate::geometry::{OakShape, OAK};
use crate::land::*;
use crate::math::*;
use crate::rocks::*;
use crate::views::*;

pub struct Tree {
    pub x: f64,
    pub z: f64,
    /// How far its foot stands above the ground.
    pub up: f64,
    pub size: f64,
    pub yaw: f64,
    pub seed: f64,
    pub shape: OakShape,
}

pub struct Bush {
    pub x: f64,
    pub z: f64,
    /// Height of its foot, if it does not stand on the ground.
    pub y: Option<f64>,
    pub size: f64,
    pub kind: usize,
    pub yaw: f64,
    /// Share of its leaves that are blossom.
    pub blossom: f64,
}

pub struct Places {
    pub rocks: Vec<Rock>,
    pub trees: Vec<Tree>,
    pub bushes: Vec<Bush>,
}

// The first three views follow drawings, 1456 pixels wide. Things are named by where they stand on the page and by their width
// there, then dropped onto the hill along that line of sight.
/// The middle of the page, the height of the horizon in each drawing, and the focal length, in pixels.
const MIDDLE: f64 = 728.;
const HORIZON: [f64; 3] = [557., 540., 540.];
const FOCAL: f64 = 957.6;

/// A crag as it is drawn on the page: its outline (convex), the faces it turns to us, and the run of its grain.
struct Crag {
    view: usize,
    /// Where it meets the grass.
    foot: [f64; 2],
    /// Metres farther away than that.
    back: f64,
    outline: &'static [[f64; 2]],
    /// Faces: right, up and toward us, and their distance in mean radii.
    faces: &'static [[f64; 4]],
    /// Slope of the grain on the page in degrees, how far its broad side leans toward us, how far it runs toward us,
    /// and a flake's length, thickness and width in pixels.
    grain: [f64; 6],
    /// How far the sides along the outline lean toward us, from and to.
    edge: [f64; 2],
    pal: f64,
    moss: f64,
    step: f64,
    tilt: f64,
    relief: f64,
}

#[rustfmt::skip]
const CRAGS: [Crag; 26] = [
    Crag { view: 0, foot: [1240., 486.], back: 0., outline: &[[1228., 318.], [1247., 300.], [1290., 287.], [1360., 292.], [1470., 335.], [1600., 430.], [1600., 580.], [1250., 560.], [1226., 470.], [1218., 372.]],
        faces: &[[-0.62, -0.22, 0.75, 0.62], [-0.25, -0.45, 0.86, 0.6], [0.25, 0.05, 0.95, 0.72]], grain: [-55., 0.45, 0.1, 66., 13., 26.], edge: [0.05, 0.35], pal: 0.12, moss: 0.45, step: 0.2, tilt: 0.72, relief: 0.62 },
    Crag { view: 0, foot: [1240., 486.], back: 3.2, outline: &[[1256., 213.], [1281., 192.], [1302., 190.], [1330., 195.], [1362., 216.], [1415., 262.], [1470., 330.], [1440., 360.], [1330., 330.], [1290., 284.], [1264., 243.]],
        faces: &[[-0.55, -0.35, 0.75, 0.62], [0.15, 0.45, 0.88, 0.66], [0.05, -0.2, 0.97, 0.7]], grain: [-38., 0.75, 0.1, 74., 14., 30.], edge: [0.1, 0.45], pal: 0.1, moss: 0.4, step: 0.2, tilt: 0.72, relief: 0.62 },
    Crag { view: 0, foot: [1240., 486.], back: 6.5, outline: &[[1339., 176.], [1350., 167.], [1386., 158.], [1404., 162.], [1460., 177.], [1560., 215.], [1600., 330.], [1500., 350.], [1390., 250.], [1344., 202.]],
        faces: &[[-0.6, -0.25, 0.75, 0.6], [0.25, 0.4, 0.88, 0.62]], grain: [-36., 0.8, 0.1, 80., 16., 34.], edge: [0.1, 0.45], pal: 0.08, moss: 0.3, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 0, foot: [1240., 486.], back: -0.4, outline: &[[1378., 276.], [1398., 268.], [1440., 288.], [1500., 322.], [1520., 360.], [1470., 366.], [1420., 334.], [1384., 300.]],
        faces: &[[0.1, 0.4, 0.9, 0.55], [-0.5, -0.1, 0.86, 0.62]], grain: [-33., 1.1, 0.1, 52., 12., 26.], edge: [0.1, 0.45], pal: 0.12, moss: 0.5, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 0, foot: [1085., 452.], back: 0., outline: &[[1016., 378.], [1027., 361.], [1062., 351.], [1086., 352.], [1133., 372.], [1172., 411.], [1168., 446.], [1085., 476.], [992., 468.], [1002., 406.]],
        faces: &[[-0.65, -0.05, 0.75, 0.55], [0.1, 0.5, 0.85, 0.58], [0.3, 0.1, 0.95, 0.62]], grain: [-32., 0.7, 0.1, 46., 9., 20.], edge: [0.1, 0.45], pal: 0.22, moss: 0.62, step: 0.2, tilt: 0.72, relief: 0.62 },
    Crag { view: 0, foot: [1085., 452.], back: -1.5, outline: &[[1044., 388.], [1072., 378.], [1104., 384.], [1150., 408.], [1164., 424.], [1130., 440.], [1070., 446.], [1040., 424.]],
        faces: &[[0., 0.35, 0.93, 0.5], [-0.6, -0.1, 0.8, 0.6]], grain: [-26., 0.8, 0.1, 42., 9., 18.], edge: [0.1, 0.45], pal: 0.22, moss: 0.75, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 0, foot: [1196., 446.], back: 0., outline: &[[1178., 420.], [1194., 406.], [1222., 408.], [1240., 416.], [1238., 442.], [1190., 462.], [1160., 458.], [1164., 440.]],
        faces: &[[-0.3, 0.3, 0.9, 0.55], [0.4, 0.5, 0.75, 0.6]], grain: [24., 0.8, 0.1, 34., 8., 16.], edge: [0.1, 0.45], pal: 0.3, moss: 0.5, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 0, foot: [418., 600.], back: 0., outline: &[[383., 462.], [411., 465.], [436., 477.], [458., 490.], [474., 506.], [498., 533.], [486., 600.], [430., 622.], [372., 612.], [360., 545.], [368., 498.]],
        faces: &[[-0.5, 0., 0.86, 0.58], [0.35, 0.3, 0.88, 0.54], [0.1, -0.3, 0.95, 0.62]], grain: [-50., 0.75, 0.1, 44., 10., 18.], edge: [0.1, 0.45], pal: 0.15, moss: 0.55, step: 0.22, tilt: 0.72, relief: 0.62 },
    Crag { view: 0, foot: [418., 600.], back: 0.5, outline: &[[351., 485.], [362., 458.], [372., 470.], [386., 494.], [400., 560.], [392., 616.], [350., 614.], [342., 598.], [344., 525.]],
        faces: &[[-0.75, 0.05, 0.65, 0.5], [0.1, 0.3, 0.95, 0.5]], grain: [-62., 0.7, 0.1, 42., 10., 16.], edge: [0.05, 0.3], pal: 0.15, moss: 0.5, step: 0.2, tilt: 0.72, relief: 0.62 },
    Crag { view: 1, foot: [150., 652.], back: 0., outline: &[[37., 604.], [60., 580.], [86., 564.], [119., 560.], [143., 574.], [170., 596.], [205., 640.], [176., 672.], [80., 668.], [40., 640.]],
        faces: &[[-0.45, -0.08, 0.88, 0.56], [-0.05, 0.3, 0.95, 0.58], [0.45, 0.1, 0.88, 0.62]], grain: [-31., 0.8, 0.1, 38., 10., 19.], edge: [0.1, 0.45], pal: 0.42, moss: 0.32, step: 0.2, tilt: 0.72, relief: 0.62 },
    Crag { view: 1, foot: [150., 652.], back: 0.5, outline: &[[148., 584.], [206., 577.], [226., 590.], [238., 601.], [264., 608.], [284., 636.], [262., 664.], [190., 676.], [146., 650.]],
        faces: &[[-0.35, -0.05, 0.93, 0.55], [0.35, 0.4, 0.85, 0.55]], grain: [-31., 0.8, 0.1, 40., 11., 20.], edge: [0.1, 0.45], pal: 0.25, moss: 0.32, step: 0.18, tilt: 0.72, relief: 0.62 },
    Crag { view: 1, foot: [10., 606.], back: 0., outline: &[[-60., 566.], [-20., 556.], [10., 559.], [31., 575.], [34., 600.], [10., 624.], [-50., 620.]],
        faces: &[[-0.4, 0., 0.9, 0.6], [0.1, 0.4, 0.9, 0.6]], grain: [-28., 0.8, 0.1, 30., 9., 17.], edge: [0.1, 0.45], pal: 0.45, moss: 0.4, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 1, foot: [20., 520.], back: 0., outline: &[[-60., 470.], [-10., 463.], [22., 470.], [45., 484.], [84., 512.], [70., 528.], [-10., 526.], [-60., 510.]],
        faces: &[[-0.3, 0.1, 0.95, 0.5], [0.2, 0.5, 0.85, 0.5]], grain: [-30., 0.8, 0.1, 34., 8., 17.], edge: [0.1, 0.45], pal: 0.35, moss: 0.4, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 1, foot: [52., 358.], back: 0., outline: &[[4., 334.], [22., 316.], [46., 306.], [62., 311.], [82., 334.], [94., 356.], [60., 366.], [8., 360.]],
        faces: &[[-0.5, 0., 0.86, 0.6], [0.2, 0.4, 0.9, 0.58]], grain: [-34., 0.8, 0.1, 28., 8., 15.], edge: [0.1, 0.45], pal: 0.3, moss: 0.4, step: 0.2, tilt: 0.72, relief: 0.62 },
    Crag { view: 1, foot: [148., 398.], back: 0., outline: &[[114., 366.], [138., 356.], [160., 370.], [180., 392.], [176., 404.], [136., 402.], [118., 388.]],
        faces: &[[-0.4, 0.1, 0.9, 0.6], [0.3, 0.4, 0.86, 0.58]], grain: [-34., 0.8, 0.1, 24., 7., 13.], edge: [0.1, 0.45], pal: 0.3, moss: 0.4, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 1, foot: [234., 424.], back: 0., outline: &[[208., 412.], [222., 404.], [240., 403.], [256., 416.], [254., 428.], [216., 428.]],
        faces: &[[-0.3, 0.2, 0.9, 0.6], [0.3, 0.4, 0.86, 0.6]], grain: [-30., 0.8, 0.1, 18., 6., 11.], edge: [0.1, 0.45], pal: 0.3, moss: 0.4, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 2, foot: [1130., 486.], back: 0., outline: &[[1056., 474.], [1084., 440.], [1110., 419.], [1146., 403.], [1196., 401.], [1226., 420.], [1250., 470.], [1200., 510.], [1110., 520.], [1050., 508.]],
        faces: &[[-0.45, -0.05, 0.88, 0.52], [-0.1, 0.55, 0.83, 0.5], [0.25, 0.15, 0.95, 0.62]], grain: [38., 0.6, 0.1, 40., 9., 18.], edge: [0.1, 0.45], pal: 0.97, moss: 0.35, step: 0.1, tilt: 0.5, relief: 0.6 },
    Crag { view: 2, foot: [1130., 486.], back: -0.8, outline: &[[1000., 470.], [1032., 444.], [1062., 436.], [1096., 428.], [1100., 470.], [1060., 512.], [978., 516.], [976., 500.]],
        faces: &[[-0.1, 0.45, 0.88, 0.52], [-0.4, -0.15, 0.9, 0.58]], grain: [36., 0.5, 0.1, 52., 8., 19.], edge: [0.1, 0.45], pal: 0.86, moss: 0.45, step: 0.16, tilt: 0.6, relief: 0.62 },
    Crag { view: 2, foot: [1130., 486.], back: 2.6, outline: &[[1206., 408.], [1228., 392.], [1248., 376.], [1272., 368.], [1298., 372.], [1316., 392.], [1322., 450.], [1270., 480.], [1210., 470.]],
        faces: &[[-0.4, -0.05, 0.9, 0.55], [0.2, 0.35, 0.92, 0.55]], grain: [30., 0.8, 0.1, 32., 10., 18.], edge: [0.1, 0.45], pal: 0.86, moss: 0.5, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 2, foot: [1130., 486.], back: -2.2, outline: &[[1110., 470.], [1132., 460.], [1150., 466.], [1152., 492.], [1130., 512.], [1104., 506.]],
        faces: &[[-0.3, 0.1, 0.95, 0.55], [0.4, 0.4, 0.82, 0.6]], grain: [48., 0.8, 0.1, 22., 9., 13.], edge: [0.1, 0.45], pal: 0.92, moss: 0.4, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 2, foot: [1384., 408.], back: 0., outline: &[[1336., 398.], [1366., 391.], [1402., 401.], [1414., 410.], [1390., 420.], [1340., 420.]],
        faces: &[[-0.2, 0.3, 0.93, 0.55], [0.3, 0.4, 0.86, 0.6]], grain: [14., 0.8, 0.1, 24., 6., 14.], edge: [0.1, 0.45], pal: 0.6, moss: 0.4, step: 0.16, tilt: 0.72, relief: 0.62 },
    Crag { view: 2, foot: [790., 700.], back: 0., outline: &[[664., 690.], [690., 658.], [724., 630.], [770., 612.], [828., 616.], [862., 632.], [880., 668.], [850., 706.], [740., 722.], [670., 716.]],
        faces: &[[-0.35, -0.05, 0.93, 0.5], [0.1, 0.55, 0.83, 0.5], [0.35, 0.05, 0.93, 0.6]], grain: [27., 0.42, 0.12, 96., 9., 30.], edge: [0.1, 0.45], pal: 0.9, moss: 0.38, step: 0.12, tilt: 0.6, relief: 0.7 },
    Crag { view: 2, foot: [900., 690.], back: 0., outline: &[[848., 642.], [880., 622.], [922., 622.], [949., 634.], [940., 660.], [900., 690.], [850., 686.]],
        faces: &[[-0.15, -0.1, 0.98, 0.55], [0.1, 0.6, 0.8, 0.52]], grain: [14., 0.6, 0.1, 70., 11., 34.], edge: [0.1, 0.45], pal: 0.88, moss: 0.4, step: 0.16, tilt: 0.55, relief: 0.62 },
    Crag { view: 2, foot: [1350., 690.], back: 0., outline: &[[1198., 604.], [1214., 580.], [1242., 559.], [1274., 537.], [1340., 511.], [1386., 506.], [1404., 513.], [1432., 541.], [1446., 600.], [1400., 640.], [1300., 640.], [1206., 622.]],
        faces: &[[-0.16, -0.6, 0.78, 0.66], [0.02, 0.55, 0.84, 0.4], [-0.42, 0.3, 0.86, 0.55]], grain: [29., 0.55, 0.12, 112., 13., 40.], edge: [0.1, 0.45], pal: 0.88, moss: 0.4, step: 0.12, tilt: 0.55, relief: 0.6 },
    Crag { view: 2, foot: [1350., 690.], back: -0.6, outline: &[[1384., 596.], [1408., 566.], [1440., 539.], [1490., 526.], [1560., 532.], [1600., 600.], [1590., 700.], [1450., 720.], [1404., 672.], [1382., 632.]],
        faces: &[[-0.3, -0.45, 0.84, 0.58], [-0.05, 0.55, 0.83, 0.46]], grain: [36., 0.55, 0.12, 104., 14., 38.], edge: [0.1, 0.45], pal: 0.88, moss: 0.36, step: 0.12, tilt: 0.55, relief: 0.6 },
    Crag { view: 2, foot: [1350., 690.], back: 0.8, outline: &[[1288., 596.], [1380., 590.], [1430., 610.], [1440., 680.], [1396., 690.], [1330., 676.], [1284., 640.]],
        faces: &[[-0.2, -0.2, 0.95, 0.6]], grain: [24., 0.8, 0.1, 44., 12., 24.], edge: [0.1, 0.45], pal: 0.9, moss: 0.4, step: 0.16, tilt: 0.72, relief: 0.62 },
];

/// Loose stones on the page: x, y below the horizon, width.
struct Strewn {
    pal: f64,
    moss: f64,
    dip: f64,
    at: &'static [[f64; 3]],
}

#[rustfmt::skip]
const STREWN: [Strewn; 3] = [
    Strewn { pal: 0.2, moss: 0.28, dip: 0.32, at: &[
        [228., 130., 90.], [455., 90., 95.], [265., 75., 40.], [80., 165., 38.], [790., -14., 85.], [1035., -97., 75.],
        [1195., -125., 80.], [885., -75., 52.], [940., -92., 48.], [880., -46., 32.], [715., -22., 30.], [655., 3., 28.], [540., 26., 24.],
        [125., 175., 42.], [560., 170., 30.], [1120., -70., 34.], [690., 120., 26.], [330., 175., 34.],
    ] },
    Strewn { pal: 0.3, moss: 0.28, dip: -0.24, at: &[
        [325., 45., 48.], [488., 68., 66.], [355., 132., 62.], [600., 188., 78.], [35., 220., 58.], [502., 228., 30.], [15., 45., 46.],
        [35., -35., 86.], [105., -128., 54.], [53., -190., 90.], [140., -155., 78.], [230., -122., 74.], [545., -13., 40.],
        [717., 35., 52.], [1012., 105., 66.], [1228., 150., 66.], [370., -80., 24.], [430., -35., 28.], [660., 140., 26.],
        [840., 150., 40.], [960., 170., 46.], [1080., 215., 60.], [1320., 60., 30.], [1290., 48., 34.], [1395., 95., 40.],
        [760., 95., 28.],
    ] },
    Strewn { pal: 0.75, moss: 0.28, dip: 0.28, at: &[
        [695., 72., 48.], [745., 62., 38.], [600., 92., 42.], [340., 109., 34.], [570., -18., 56.], [1250., -63., 46.], [1285., -98., 44.],
        [890., -93., 54.], [860., -13., 32.], [700., -18., 44.], [1070., -128., 28.], [1180., -83., 42.], [820., -60., 24.],
        [930., -20., 30.], [1010., 60., 30.], [540., 150., 26.], [230., 140., 24.],
    ] },
];

/// What has taken root on the ledges of a crag: x, y and width on the page, share of blossom.
struct Ledge {
    view: usize,
    foot: [f64; 2],
    back: f64,
    plants: &'static [[f64; 4]],
}

#[rustfmt::skip]
const LEDGES: [Ledge; 7] = [
    Ledge { view: 0, foot: [1240., 486.], back: -1.2, plants: &[
        [1424., 290., 62., 0.24], [1450., 304., 40., 0.12], [1398., 284., 26., 0.], [1432., 408., 50., 0.], [1410., 416., 30., 0.],
        [1448., 446., 44., 0.2], [1300., 482., 40., 0.], [1356., 478., 30., 0.2],
    ] },
    Ledge { view: 0, foot: [1240., 486.], back: 2.4, plants: &[
        [1300., 206., 22., 0.], [1392., 232., 24., 0.],
    ] },
    Ledge { view: 0, foot: [1085., 452.], back: -1.3, plants: &[
        [1010., 456., 44., 0.], [990., 462., 34., 0.], [1062., 434., 20., 0.], [1118., 438., 24., 0.], [1150., 444., 18., 0.],
    ] },
    Ledge { view: 0, foot: [418., 600.], back: -0.9, plants: &[
        [394., 600., 30., 0.], [442., 604., 24., 0.2], [372., 606., 22., 0.],
    ] },
    Ledge { view: 1, foot: [150., 652.], back: -0.6, plants: &[
        [52., 664., 60., 0.], [230., 668., 44., 0.3], [128., 672., 30., 0.],
    ] },
    Ledge { view: 2, foot: [1130., 486.], back: -0.9, plants: &[
        [1098., 480., 26., 0.], [1176., 478., 40., 0.], [1212., 474., 30., 0.], [1262., 472., 36., 0.], [1066., 500., 30., 0.],
    ] },
    Ledge { view: 2, foot: [1350., 690.], back: -1.4, plants: &[
        [1262., 676., 96., 0.], [1220., 650., 64., 0.], [1300., 700., 50., 0.],
    ] },
];

/// Shrubs in the grass of each drawing: x, y below the horizon, width.
#[rustfmt::skip]
const SHRUBS: [&[[f64; 3]]; 3] = [
    &[
        [925., -104., 66.], [1195., -160., 56.], [985., -104., 36.], [1060., -100., 30.], [1428., -60., 60.], [1130., -140., 30.],
    ],
    &[
        [195., -140., 150.], [590., -2., 86.], [805., 56., 30.], [262., -120., 50.], [560., 2., 30.], [1165., 122., 44.],
        [1395., 118., 66.], [1310., 52., 38.], [1362., 42., 54.], [1405., 34., 32.], [1440., 66., 40.], [1275., 72., 28.],
        [1100., 96., 30.],
    ],
    &[
        [735., -72., 104.], [640., -30., 36.], [668., -36., 34.], [825., -110., 32.], [878., -128., 32.], [908., -142., 38.],
        [955., -150., 40.], [480., 14., 50.], [515., 4., 32.], [45., 246., 96.], [1000., 135., 90.], [1240., 92., 120.], [800., -18., 28.],
        [860., -30., 20.], [1300., -75., 56.], [770., -50., 20.], [945., -5., 18.], [1150., 40., 40.], [290., 85., 24.], [240., 40., 50.],
    ],
];

/// Where a line of sight meets the hill.
struct Hit {
    x: f64,
    z: f64,
    d: f64,
    k: f64,
}

impl Hit {
    /// How wide so many pixels of the page are there.
    fn metres(&self, px: f64) -> f64 {
        px / FOCAL * self.d * self.k
    }
}

struct Builder<'a> {
    land: &'a Land,
    paths: &'a Paths,
    out: Places,
}

pub fn places(land: &Land, paths: &Paths) -> Places {
    let mut b = Builder { land, paths, out: Places { rocks: vec![], trees: vec![], bushes: vec![] } };
    b.drawn();
    b.scattered();
    b.trees_and_shrubs();
    b.clear();
    let mut rng = Rng::new(303);
    b.cliff(&mut rng);
    b.south_cliff();
    b.point_and_stacks(&mut rng);
    b.stones(&mut rng);
    b.tarn(&mut rng);
    b.out
}

/// Is this in one of the drawings, between the eye and what it looks at?
fn framed(x: f64, z: f64, reach: f64) -> bool {
    VIEWS[..3].iter().any(|v| {
        let (dx, dz) = (x - v.x, z - v.z);
        hypot(dx, dz) < reach && ((dx.atan2(-dz) - v.yaw + 3. * PI) % TAU - PI).abs() < 0.80
    })
}

fn near_a_drawn_view(x: f64, z: f64, reach: f64) -> bool {
    VIEWS[..3].iter().any(|v| hypot(x - v.x, z - v.z) < reach)
}

/// The cliff's edge at one place: which way it faces, and how much longer it is there than its run from north to south.
struct Face {
    x: f64,
    z: f64,
    nx: f64,
    nz: f64,
    q: f64,
}

impl Face {
    fn at(z: f64) -> Self {
        let k = (cliff_edge(z + 3.) - cliff_edge(z - 3.)) / 6.;
        let q = (1. + k * k).sqrt();
        Self { x: cliff_edge(z), z, nx: 1. / q, nz: -k / q, q }
    }

    /// `out` metres seaward and `along` metres along the edge.
    fn point(&self, out: f64, y: f64, along: f64) -> V3 {
        [self.x + self.nx * out + self.nz * along, y, self.z + self.nz * out - self.nx * along]
    }

    fn yaw(&self) -> f64 {
        self.nx.atan2(self.nz)
    }
}

/// A block of rock to be set in the world. Its sides and grain are given in its own frame.
struct Block {
    at: V3,
    yaw: f64,
    sides: Vec<[f64; 4]>,
    grain: Grain,
    tone: f64,
    moss: f64,
    seed: i64,
    /// From where it will be seen, if that is far away: it is carved as finely as that needs.
    from: Option<[f64; 2]>,
}

impl Builder<'_> {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.land.height(x, z)
    }

    fn eye(&self, view: usize) -> f64 {
        let v = &VIEWS[view];
        self.ground(v.x, v.z) + v.eye
    }

    /// The place on the hill that is seen at `px`, and `dy` pixels below the horizon.
    fn hit(&self, view: usize, px: f64, dy: f64) -> Hit {
        let v = &VIEWS[view];
        let slope = (px - MIDDLE) / FOCAL;
        let (s, c) = (v.yaw + slope.atan()).sin_cos();
        let k = (1. + slope * slope).sqrt();
        let t = -dy / FOCAL / k;
        let eye = self.eye(view);
        let (mut best, mut hit) = (-9., Hit { x: v.x, z: v.z, d: 0., k });
        let mut d = 3.;
        while d < 330. {
            let (x, z) = (v.x + s * d, v.z - c * d);
            if x.abs() > 394. || z.abs() > 394. {
                break;
            }
            let steep = (self.ground(x, z) - eye) / d;
            if steep > best {
                best = steep;
                hit = Hit { x, z, d, k };
            }
            if steep >= t {
                break;
            }
            d *= 1.02;
        }
        hit
    }

    fn crag(&mut self, c: &Crag) {
        /// Our grass stands taller than the drawn one: crowns go up, feet go down.
        const LIFT: f64 = 0.30;
        let (v, horizon) = (&VIEWS[c.view], HORIZON[c.view]);
        let hit = self.hit(c.view, c.foot[0], c.foot[1] - horizon);
        let far = hit.d + c.back;
        let eye = self.eye(c.view);
        let slope = (c.foot[0] - MIDDLE) / FOCAL;
        let bearing = v.yaw + slope.atan();
        let (right, near) = ([bearing.cos(), 0., bearing.sin()], [-bearing.sin(), 0., bearing.cos()]);
        let world = |a: f64, b: f64, c: f64| [right[0] * a + near[0] * c, b, right[2] * a + near[2] * c];
        let mut rng = Rng::new(self.out.rocks.len() as i64 * 71 + 3);

        // the outline, in metres on an upright plane at the crag's distance
        let mut p: Vec<[f64; 2]> = c
            .outline
            .iter()
            .map(|&[x, y]| {
                let slope = (x - MIDDLE) / FOCAL;
                let a = v.yaw + slope.atan() - bearing;
                [far * a.tan(), eye - (y - horizon) / FOCAL / (1. + slope * slope).sqrt() * far / a.cos()]
            })
            .collect();
        let n = p.len();
        let (mut area, mut cx, mut cy) = (0., 0., 0.);
        for i in 0..n {
            let (p, q) = (p[i], p[(i + 1) % n]);
            let k = p[0] * q[1] - q[0] * p[1];
            area += k;
            cx += (p[0] + q[0]) * k;
            cy += (p[1] + q[1]) * k;
        }
        cx /= 3. * area;
        cy /= 3. * area;
        let mean = (area.abs() / 2. / PI).sqrt();
        for p in &mut p {
            p[1] += LIFT * clamp((p[1] - cy) / mean * 2. + 0.4, -1.6, 1.);
        }

        let mut sides = Vec::with_capacity(SIDES);
        let mut put = |n: V3, h: f64| {
            let n = world(n[0], n[1], n[2]);
            sides.push([n[0], n[1], n[2], h]);
            sides.len()
        };
        for f in c.faces {
            put(norm([f[0], f[1], f[2]]), f[3] * mean);
        }
        for i in 0..n {
            let (p, q) = (p[i], p[(i + 1) % n]);
            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
            let l = hypot(dx, dy) * area.signum();
            let (a, b) = (dy / l, -dx / l);
            let h = (p[0] - cx) * a + (p[1] - cy) * b;
            let t = c.edge[0] + (c.edge[1] - c.edge[0]) * rng.next();
            let u = 0.2 + rng.next() * 0.5;
            if put([a * t.cos(), b * t.cos(), t.sin()], h * t.cos()) < SIDES - 2 {
                put([a * u.cos(), b * u.cos(), -u.sin()], h * u.cos());
            }
        }
        put([0., 0.1, -1.], mean * 0.95);

        let (s, k) = (c.grain[0] * PI / 180.).sin_cos();
        let pixel = far / FOCAL * (1. + slope * slope).sqrt();
        let grain = Grain {
            along: world(k, s, c.grain[2]),
            across: world(-s, k, c.grain[1]),
            flake: [c.grain[3] * pixel, c.grain[4] * pixel, c.grain[5] * pixel],
            relief: c.relief,
            tilt: c.tilt,
            step: c.step,
            ..GRAIN
        };
        let at = [hit.x - near[0] * c.back + right[0] * cx, cy, hit.z - near[2] * c.back + right[2] * cx];
        let stone = Stone::new(&sides, &grain, self.out.rocks.len() as i64 + 3);
        self.out.rocks.push(Rock::new(self.land, at, stone, c.pal, c.moss, None, false));
    }

    /// The rocks of the first three views.
    fn drawn(&mut self) {
        let mut rng = Rng::new(11);
        for view in 0..3 {
            for c in CRAGS.iter().filter(|c| c.view == view) {
                self.crag(c);
            }
            let l = &STREWN[view];
            for &[px, dy, wide] in l.at {
                let g = self.hit(view, px, dy);
                let whole = g.metres(wide) * 0.42;
                let west = view == 0;
                // a large one has two smaller ones beside it
                for i in 0..if wide > 44. { 3 } else { 1 } {
                    let (mut s, mut x, mut z) = (whole, g.x, g.z);
                    if i > 0 {
                        s *= 0.35 + rng.next() * 0.3;
                        x += rng.around(1.) * whole * 2.6;
                        z += rng.around(1.) * whole * 2.;
                    }
                    self.out.rocks.push(Rock {
                        at: [x, self.ground(x, z) + s * 0.14, z],
                        kind: Kind::Loose {
                            size: [
                                s * (1. + rng.next() * 0.3),
                                s * (0.7 + rng.next() * 0.5),
                                s * (0.85 + rng.next() * 0.4),
                            ],
                            yaw: if west { PI } else { 0. } + rng.around(0.6),
                            dip: l.dip + rng.around(0.2),
                            roll: if west { -0.2 } else { 0.2 } + rng.around(0.2),
                            model: rng.below(LOOSE as u32) as usize,
                        },
                        tone: clamp(l.pal + rng.around(0.4), 0., 1.),
                        moss: l.moss,
                        radius: s * 0.95,
                        height: s * 1.1,
                    });
                }
            }
        }
    }

    /// Loose families of stones all over the hill. Each shares one bedding and follows the slope. They keep out of the drawings.
    fn scattered(&mut self) {
        let mut rng = Rng::new(23);
        for _ in 0..78 {
            let a = rng.angle();
            let r = 60. + rng.next().sqrt() * 300.;
            let (cx, cz) = (a.cos() * r * 0.85, a.sin() * r);
            let n = 2 + rng.below(7);
            let size = 0.25 + rng.next() * rng.next() * 2.2;
            let west = if cx < 0. { 0. } else { PI };
            let yaw = rng.around(0.8);
            let dip = 0.12 + rng.next() * 0.36;
            let tone = sstep(-40., 90., cz) * 0.7 + rng.next() * 0.3;
            for i in 0..n {
                let x = cx + rng.around(1.) * size * 9.;
                let z = cz + rng.around(1.) * size * 7.;
                let s = size * if i > 0 { 0.2 + rng.next() * 0.6 } else { 1. };
                if x.abs() > 392. || z.abs() > 392. || framed(x, z, 45.) || near_a_drawn_view(x, z, 8. + s * 3.) {
                    continue;
                }
                let on_the_path = |p: &V3| hypot(x - p[0], z - p[1]) < 1.6 + s * 1.3;
                if self.paths.main().iter().step_by(4).any(on_the_path) {
                    continue;
                }
                self.out.rocks.push(Rock {
                    at: [x, self.ground(x, z) + s * 0.12, z],
                    kind: Kind::Loose {
                        size: [
                            s * (1. + rng.next() * 0.45),
                            s * (0.75 + rng.next() * 0.6),
                            s * (0.9 + rng.next() * 0.4),
                        ],
                        yaw: west + yaw + rng.around(0.5),
                        dip: dip + rng.around(0.2),
                        roll: rng.around(0.3),
                        model: rng.below(LOOSE as u32) as usize,
                    },
                    tone,
                    moss: 0.2 + rng.next() * 0.6,
                    radius: s * 0.95,
                    height: s * 1.1,
                });
            }
        }
    }

    fn trees_and_shrubs(&mut self) {
        let mut rng = Rng::new(37);
        // the old oak, and one below it
        for (px, dy, size, seed, yaw, up, shape) in [
            (1238., -68., 1.02, 23., 2.5, 0.35, OakShape { lean: -0.35, ..OAK }),
            (
                1326.,
                -84.,
                0.68,
                41.,
                2.1,
                -0.5,
                OakShape { fork: 1.9, width: 3.9, clumps: 22, low: -0.65, lean: 0.2, ..OAK },
            ),
        ] {
            let g = self.hit(2, px, dy);
            self.out.trees.push(Tree { x: g.x, z: g.z, size: size * g.d / 45., seed, yaw, up: up * g.d / 45., shape });
        }
        for l in &LEDGES {
            let v = &VIEWS[l.view];
            let horizon = HORIZON[l.view];
            let d = self.hit(l.view, l.foot[0], l.foot[1] - horizon).d + l.back;
            let bearing = v.yaw + ((l.foot[0] - MIDDLE) / FOCAL).atan();
            for &[px, py, wide, blossom] in l.plants {
                let slope = (px - MIDDLE) / FOCAL;
                let a = v.yaw + slope.atan();
                let d = d / (a - bearing).cos();
                self.out.bushes.push(Bush {
                    x: v.x + a.sin() * d,
                    z: v.z - a.cos() * d,
                    y: Some(self.eye(l.view) - (py - horizon) / FOCAL / (1. + slope * slope).sqrt() * d + 0.18),
                    size: wide / FOCAL * d / 2.3,
                    kind: rng.below(3) as usize,
                    yaw: rng.angle(),
                    blossom,
                });
            }
        }
        for (view, l) in SHRUBS.iter().enumerate() {
            for &[px, dy, wide] in *l {
                let g = self.hit(view, px, dy);
                let w = g.metres(wide);
                let n = if wide > 70. {
                    3
                } else if wide > 32. {
                    2
                } else {
                    1
                };
                for i in 0..n {
                    let size = w / 2.3
                        * if i > 0 {
                            0.62 + rng.next() * 0.2
                        } else if n > 1 {
                            0.8
                        } else {
                            1.
                        };
                    self.out.bushes.push(Bush {
                        x: if i > 0 { g.x + f64::from(i * 2 - 3) * w * 0.27 } else { g.x },
                        z: g.z + rng.around(1.) * size,
                        y: None,
                        size,
                        kind: rng.below(3) as usize,
                        yaw: rng.angle(),
                        blossom: 0.,
                    });
                }
            }
        }
        let mut rng = Rng::new(41);
        for _ in 0..58 {
            let a = rng.angle();
            let r = 110. + rng.next() * 270.;
            let (cx, cz) = (a.cos() * r, a.sin() * r);
            for _ in 0..1 + rng.below(4) {
                let (x, z) = (cx + rng.around(16.), cz + rng.around(16.));
                if framed(x, z, 120.)
                    || near_a_drawn_view(x, z, 26.)
                    || self.paths.main().iter().step_by(6).any(|p| hypot(x - p[0], z - p[1]) < 4.)
                {
                    continue;
                }
                let size = 0.9 + rng.next() * 2.2;
                let kind = rng.below(3) as usize;
                self.out.bushes.push(Bush { x, z, y: None, size, kind, yaw: rng.angle(), blossom: 0. });
            }
        }
    }

    /// Chance has put a few things where there is water, air or a path, or where someone will stand.
    fn clear(&mut self) {
        let tracks: Vec<V3> = self.paths.tracks().iter().step_by(5).copied().collect();
        let stays = |x: f64, z: f64, size: f64| {
            tarn(x, z) >= 3. + size
                && past_cliff(x, z) <= -5. - size
                && !tracks.iter().any(|p| hypot(x - p[0], z - p[1]) < 1.7 + size * 1.2)
                && hypot(x - RING.x, z - RING.z) >= 19.
                && !VIEWS[3..].iter().any(|v| !v.fly && hypot(x - v.x, z - v.z) < 9. + size * 2.)
        };
        self.out.rocks.retain(|r| r.hero().is_some() || stays(r.at[0], r.at[2], r.radius));
        self.out.bushes.retain(|b| b.y.is_some() || stays(b.x, b.z, b.size));
    }

    fn set(&mut self, b: Block) {
        let (s, c) = b.yaw.sin_cos();
        let turn = |v: V3| [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c];
        let sides: Vec<_> = b
            .sides
            .iter()
            .map(|p| {
                let n = turn([p[0], p[1], p[2]]);
                [n[0], n[1], n[2], p[3]]
            })
            .collect();
        let grain = Grain { along: turn(b.grain.along), across: turn(b.grain.across), ..b.grain };
        let stone = Stone::new(&sides, &grain, b.seed);
        let detail = b.from.map_or(6., |v| {
            let near = hypot(b.at[0] - v[0], b.at[2] - v[1]) - stone.mean * 0.6;
            clamp(round((stone.mean * 264. / near.max(6.)).log2()), 4., 6.)
        });
        self.out.rocks.push(Rock::new(self.land, b.at, stone, b.tone, b.moss, Some(detail as u32), b.from.is_some()));
    }

    /// Buttresses shoulder to shoulder along the edge, blocks fallen at their feet. Beds of slate, some thin, some massive,
    /// all dipping the same way.
    fn cliff(&mut self, rng: &mut Rng) {
        let from = Some([VIEWS[CLIFF].x, VIEWS[CLIFF].z]);
        let (mut z, mut n) = (82., 0);
        while z > -470. {
            let near = z > -150.;
            let w = if near { 6.5 } else { 10. } + rng.next() * rng.next() * if near { 7. } else { 9. };
            let e = Face::at(z);
            let edge = self.ground(e.x - e.nx * 7., e.z - e.nz * 7.);
            let top = edge + if rng.next() < 0.25 { 1.5 + rng.next() * 2.5 } else { -0.5 - rng.next() * 4. };
            let b = (top - SEA + 7.) / 2.;
            let c = 6. + rng.next() * 5.;
            let out = c - 7. + rng.around(5.);
            let yaw = e.yaw() + rng.around(0.5);
            let bed = [1.05, 1.5, 2.3, 1.35, 2.9][n * 3 % 5] * (0.9 + rng.next() * 0.25);
            let hew = Hew { taper: 0.10 + rng.next() * 0.05, cut: 0.78, top: 0.26, bow: 0.34 };
            let seed = n as i64;
            let sides = hewn(rng, [w, b, c], hew);
            self.set(buttress(rng, e.point(out, top - b, 0.), yaw, sides, bed, 900 + seed, from));
            // a lower shoulder in front of some, with a ledge on it
            if rng.next() < 0.55 {
                let h = 9. + rng.next() * 24.;
                let a = w * (0.5 + rng.next() * 0.4);
                let o = out + c * 0.75 + rng.next() * 2.;
                let k = rng.around(w);
                let yaw = yaw + rng.around(0.5);
                let depth = 4. + rng.next() * 3.;
                let sides = hewn(rng, [a, h / 2. + 3., depth], Hew { taper: 0.14, cut: 0.76, top: 0.3, ..HEW });
                self.set(Block {
                    at: e.point(o, SEA + h / 2. - 3., k),
                    yaw,
                    sides,
                    grain: Grain {
                        along: [1., -0.32 + rng.around(0.12), 0.05],
                        across: [0.32, 1., 0.3],
                        flake: [4. + bed * 2., bed * 0.85, 3. + bed * 0.7],
                        step: 0.14,
                        ..GRAIN
                    },
                    tone: 0.28 + rng.around(0.3),
                    moss: 0.4,
                    seed: 930 + seed,
                    from,
                });
            }
            if rng.next() < 0.8 {
                let d = out + c + 1. + rng.next() * 6.;
                let h = 2.5 + rng.next() * rng.next() * 11.;
                let a = 3. + rng.next() * 4.;
                let k = rng.around(16.);
                self.set(fallen(rng, e.point(d, SEA + h * 0.5 - 2., k), yaw, h, a, 960 + seed, from));
            }
            z -= w * 1.6 / e.q;
            n += 1;
        }
    }

    /// The same south of the point, for those who look back or come by air.
    fn south_cliff(&mut self) {
        let mut rng = Rng::new(404);
        let rng = &mut rng;
        let (mut z, mut n) = (338., 0);
        while z > 84. {
            let point = z < 140.;
            let w = 9. + rng.next() * rng.next() * 8.;
            let e = Face::at(z);
            let edge = self.ground(e.x - e.nx * 7., e.z - e.nz * 7.);
            let top = edge
                - if point {
                    1.9 + rng.next() * 1.5 + if n == 16 { 1.7 } else { 0. }
                } else if rng.next() < 0.3 {
                    -1.5
                } else {
                    0.5 + rng.next() * 4.
                };
            let b = (top - SEA + 7.) / 2.;
            let c = 6. + rng.next() * 5.;
            let out = c - 7. + rng.around(4.);
            let yaw = e.yaw() + rng.around(0.5);
            let bed = [1.5, 2.6, 1.2, 1.9][n % 4] * (0.9 + rng.next() * 0.25);
            let from = Some([e.x + 70., z]);
            let hew = Hew { taper: 0.10 + rng.next() * 0.05, cut: 0.78, top: 0.26, bow: 0.34 };
            let seed = n as i64;
            let sides = hewn(rng, [w, b, c], hew);
            self.set(buttress(rng, e.point(out, top - b, 0.), yaw, sides, bed, 1000 + seed, from));
            if rng.next() < 0.7 {
                let d = out + c + rng.next() * 5.;
                let h = 3. + rng.next() * rng.next() * 12.;
                let a = 3. + rng.next() * 4.;
                let k = rng.around(14.);
                self.set(fallen(rng, e.point(d, SEA + h * 0.5 - 2., k), yaw, h, a, 1030 + seed, from));
            }
            z -= w * 1.6 / e.q;
            n += 1;
        }
    }

    fn point_and_stacks(&mut self, rng: &mut Rng) {
        // under the turf of the point itself the rock comes out in slabs: z, how far out, half its size, seed
        for [z, out, a, h, c, seed] in [
            [93., -1.6, 3.4, 2.4, 2.6, 861.],
            [101., -1.2, 3.0, 3.0, 2.4, 862.],
            [109., -0.8, 2.6, 2.2, 2.2, 863.],
            [117., -0.6, 3.6, 2.6, 2.4, 864.],
            [128., -0.8, 3.2, 2.2, 2.4, 865.],
        ] {
            let e = Face::at(z);
            let y = self.ground(e.x - e.nx * 4., e.z - e.nz * 4.) - h + 0.15 + rng.next() * 0.5;
            let yaw = e.yaw() + rng.around(0.5);
            let sides = hewn(rng, [a, h, c], Hew { taper: 0.06, cut: 0.78, top: 0.2, ..HEW });
            self.set(Block {
                at: e.point(out, y, 0.),
                yaw,
                sides,
                grain: Grain {
                    along: [1., -0.32, 0.05],
                    across: [0.32, 1., 0.2],
                    flake: [2.6, 0.62, 1.5],
                    relief: 0.46,
                    tilt: 0.55,
                    crack: 0.02,
                    step: 0.05,
                },
                tone: 0.45 + rng.around(0.3),
                moss: 0.5,
                seed: seed as i64,
                from: None,
            });
        }
        // stacks out in the water: x, z, height, half width, half depth, turn, thickness of the beds
        for (i, [x, z, h, a, c, yaw, bed]) in [
            [404., -46., 60., 9.5, 8., 0.7, 2.3],
            [418., -34., 27., 7., 6.5, 0.4, 1.6],
            [391., -60., 19., 6., 6., 1.2, 1.6],
            [487., -128., 40., 10., 9., 0.6, 1.6],
            [508., -120., 18., 8., 7., 0.9, 1.6],
            [452., 20., 14., 7., 5.5, 0.5, 1.6],
            [440., 34., 8., 5., 4., 0.2, 1.6],
        ]
        .into_iter()
        .enumerate()
        {
            self.set(Block {
                at: [x, SEA + h / 2. - 5., z],
                yaw,
                sides: hewn(rng, [a, h / 2. + 5., c], Hew { taper: 0.09, cut: 0.80, top: 0.3, ..HEW }),
                grain: Grain {
                    along: [1., -0.34, 0.05],
                    across: [0.34, 1., 0.3],
                    flake: [7.4, bed, 4.],
                    relief: 0.75,
                    tilt: 0.62,
                    crack: 0.035,
                    step: 0.16,
                },
                tone: 0.32,
                moss: 0.4,
                seed: 980 + i as i64,
                from: Some([VIEWS[CLIFF].x, VIEWS[CLIFF].z]),
            });
        }
    }

    /// The ring on the summit: tall slabs of gneiss, split along their length, each leaning its own way. One has come down.
    fn stones(&mut self, rng: &mut Rng) {
        // bearing, how far outside the ring, height, half width, half thickness, turn, leans to its left and away from its face,
        // which way its crown slants (0: by chance)
        #[rustfmt::skip]
        let standing = [
            [12., 0.3, 3.3, 0.74, 0.30, 0.10, 0.05, -0.03, 0.], [47., -0.2, 2.7, 0.86, 0.28, -0.12, -0.07, 0.04, 0.],
            [86., 0.2, 3.7, 0.80, 0.34, 0.2, 0.10, 0.02, 0.], [122., 0.2, 2.5, 0.70, 0.30, -0.2, -0.05, 0.08, 0.],
            [232., 0.4, 4.4, 0.84, 0.36, 0.35, 0.045, -0.05, 1.], [268., -0.3, 3.1, 0.80, 0.30, -0.1, -0.05, 0.03, 0.],
            [302., 0.2, 2.9, 0.95, 0.28, 0.1, 0.16, -0.02, 0.], [336., 0., 3.9, 0.66, 0.32, -0.15, -0.03, -0.05, 0.],
        ];
        for (i, [bearing, out, h, a, c, turn, left, back, slant]) in standing.into_iter().enumerate() {
            let (a, c) = (a * 1.22, c * 1.2);
            let b = h * 1.34 / 2. + 0.7;
            let (s, k) = (bearing * PI / 180.).sin_cos();
            let (x, z) = (RING.x + s * (RING.r + out), RING.z - k * (RING.r + out));
            let mut sides = Vec::with_capacity(17);
            let mut put = |n: V3, d: f64| {
                let n = tip(norm(n), left, back);
                sides.push([n[0], n[1], n[2], d]);
            };
            // broad faces, narrow sides that draw in toward the top, a slanting crown
            for s in [-1., 1.] {
                put([rng.around(0.10), 0.05 + rng.around(0.05), s], c * (0.92 + rng.next() * 0.16));
                put([0.34 * s + rng.around(0.1), 0.06, s], c * 1.10 + a * 0.25);
                put([-0.34 * s + rng.around(0.1), 0.04, s], c * 1.12 + a * 0.24);
                put([s, 0.07 + rng.next() * 0.07, rng.around(0.16)], a * (0.88 + rng.next() * 0.2));
                put([s, 0.42 + rng.around(0.2), rng.around(0.3)], a * 0.80 + b * 0.30 + rng.around(0.1));
            }
            let slant = if slant != 0. {
                slant
            } else if rng.next() < 0.5 {
                -1.
            } else {
                1.
            };
            let crown = slant * (0.35 + rng.next() * 0.5);
            put([crown, 1., rng.around(0.3)], b * 0.96);
            put([-crown * 1.6, 1., rng.around(0.4)], b * 0.86 + crown.abs() * a * 0.8);
            put([crown * 0.4, 1., 0.8], b * 0.84);
            put([crown * 0.3, 1., -0.8], b * 0.86);
            put([0.6, 1., 0.5 + rng.around(0.4)], b * 0.80 + a * 0.36);
            put([-0.5, 1., -0.5 + rng.around(0.4)], b * 0.82 + a * 0.34);
            put([0., -1., 0.], b);
            self.set(Block {
                at: [x, self.ground(x, z) + b - 1.4, z],
                yaw: (-s).atan2(k) + turn,
                sides,
                grain: Grain {
                    along: tip([0.04, 1., 0.02], left, back),
                    across: tip([0.18, 0.03, 1.], left, back),
                    flake: [1.5, 0.30, 0.62],
                    relief: 0.66,
                    tilt: 0.55,
                    crack: 0.03,
                    step: 0.07,
                },
                tone: 0.62 + rng.around(0.3),
                moss: 0.5 + rng.around(0.2),
                seed: 701 + i as i64,
                from: None,
            });
        }
        // the fallen one, half sunk in the turf
        let lie = |v: V3| tip(tip(v, 1.45, 0.), 0., -1.38);
        #[rustfmt::skip]
        let sides = [
            [0., 0., 1., 0.30], [0., 0., -1., 0.32], [1., 0.05, 0.1, 0.78], [-1., 0.04, 0.05, 0.74], [0.3, 1., 0.1, 2.1], [-0.5, 1., -0.2, 1.9],
            [0., -1., 0.1, 1.9], [0.7, 0.7, 0.2, 1.5], [-0.8, 0.5, 0.1, 1.2], [0.8, -0.5, 0.1, 1.3], [0.4, 0.2, 1., 0.55], [-0.4, -0.1, 1., 0.52],
        ];
        let (x, z) = (38.6, 20.4);
        self.set(Block {
            at: [x, self.ground(x, z) + 0.20, z],
            yaw: 0.55,
            sides: sides
                .map(|p| {
                    let n = lie(norm([p[0], p[1], p[2]]));
                    [n[0], n[1], n[2], p[3]]
                })
                .to_vec(),
            grain: Grain {
                along: lie([0.04, 1., 0.]),
                across: lie([0.15, 0.03, 1.]),
                flake: [1.3, 0.24, 0.6],
                relief: 0.6,
                tilt: 0.5,
                crack: 0.03,
                step: 0.06,
            },
            tone: 0.6,
            moss: 0.75,
            seed: 712,
            from: None,
        });
        // packing stones at their feet
        for _ in 0..34 {
            let a = rng.angle();
            let k = RING.r + rng.around(2.6);
            let (x, z) = (RING.x + a.sin() * k, RING.z - a.cos() * k);
            let s = 0.12 + rng.next() * rng.next() * 0.34;
            let paths = self.paths;
            let on_a_track = |(j, p): (usize, &V3)| (paths.in_loop + j) % 4 == 0 && hypot(p[0] - x, p[1] - z) < 1.3 + s;
            if paths.tracks().iter().enumerate().any(on_a_track) {
                continue;
            }
            self.out.rocks.push(Rock {
                at: [x, self.ground(x, z) + s * 0.1, z],
                kind: Kind::Loose {
                    size: [s * (1. + rng.next() * 0.6), s * (0.6 + rng.next() * 0.4), s * (0.8 + rng.next() * 0.4)],
                    yaw: rng.angle(),
                    dip: rng.around(0.5),
                    roll: rng.around(0.4),
                    model: rng.below(LOOSE as u32) as usize,
                },
                tone: 0.55 + rng.around(0.4),
                moss: 0.4 + rng.next() * 0.3,
                radius: s * 0.95,
                height: s,
            });
        }
    }

    fn tarn(&mut self, rng: &mut Rng) {
        // the great oak with the swing, high over the tarn: its long bough reaches south, across the view
        let great = OakShape {
            fork: 2.7,
            width: 4.7,
            height: 8.8,
            clumps: 34,
            low: -0.40,
            lean: -0.10,
            leaves: 215.,
            leaf_size: 0.185,
            arm: 4.6,
            puff: 0.70,
        };
        // an old tree that leans out over the water, and a smaller one
        let old = OakShape { fork: 1.9, width: 4.3, clumps: 23, low: -0.75, lean: 0.95, height: 7.6, ..OAK };
        let young = OakShape { fork: 2.2, width: 3.3, height: 7.4, low: -0.5, ..OAK };
        self.out.trees.extend([
            Tree { x: -160.5, z: 202.6, size: 1.28, seed: 88., yaw: PI / 2. + 0.08, up: 0.05, shape: great },
            Tree { x: -282.5, z: 201.6, size: 1.12, seed: 57., yaw: -2.3, up: 0.1, shape: old },
            Tree { x: -333., z: 196., size: 0.8, seed: 64., yaw: 0.4, up: 0.1, shape: young },
        ]);
        for (x, z, size, kind) in [
            (-277., 205., 1.6, 0),
            (-287.5, 197.5, 1.3, 1),
            (-322., 196.5, 1.5, 2),
            (-328., 203., 2.0, 0),
            (-337., 202., 1.7, 1),
            (-305., 192., 1.1, 2),
            (-262., 222., 1.8, 1),
            (-322., 235., 1.5, 0),
        ] {
            self.out.bushes.push(Bush { x, z, y: None, size, kind, yaw: rng.angle(), blossom: 0. });
        }
        // boulders at the water's edge: bearing, metres outside the bank, size
        #[rustfmt::skip]
        let boulders = [
            [-1.2, 0.2, 0.8], [-1.32, -0.5, 0.45], [-1.05, -0.3, 0.55], [2.75, 0.1, 0.9], [2.9, -0.6, 0.5],
            [-2.2, 0.3, 0.7], [2.05, 0.2, 0.6], [1.93, -0.4, 0.35], [0.95, 0.3, 0.75], [-0.25, 0.1, 0.9],
        ];
        for [a, t, s] in boulders {
            let [x, z] = on_shore(a, t);
            self.out.rocks.push(Rock {
                at: [x, self.ground(x, z).max(TARN.y - 0.25) + s * 0.10, z],
                kind: Kind::Loose {
                    size: [s * 1.3, s * 0.8, s],
                    yaw: rng.angle(),
                    dip: rng.around(0.4),
                    roll: rng.around(0.4),
                    model: rng.below(LOOSE as u32) as usize,
                },
                tone: 0.5 + rng.around(0.4),
                moss: 0.6,
                radius: s * 0.95,
                height: s * 1.1,
            });
        }
    }
}

/// `bed`: thickness of its beds.
fn buttress(
    rng: &mut Rng,
    at: V3,
    yaw: f64,
    sides: Vec<[f64; 4]>,
    bed: f64,
    seed: i64,
    from: Option<[f64; 2]>,
) -> Block {
    let along = [1., -0.32 + rng.around(0.10), 0.05];
    let across = [0.32, 1., 0.30 + rng.around(0.3)];
    let tone = 0.26 + rng.around(0.34);
    let moss = 0.36 + rng.around(0.3);
    let step = 0.12 + rng.next() * 0.06;
    let flake = [5.2 + bed * 2.4, bed, 3.4 + bed * 0.9];
    let grain = Grain { along, across, flake, relief: 0.72, tilt: 0.62, crack: 0.03, step };
    Block { at, yaw, sides, grain, tone, moss, seed, from }
}

/// A block at the foot of the cliff. `h`: its height above the water, `a`: half its width.
fn fallen(rng: &mut Rng, at: V3, yaw: f64, h: f64, a: f64, seed: i64, from: Option<[f64; 2]>) -> Block {
    let yaw = yaw + rng.around(1.2);
    let sides = hewn(rng, [a, h * 0.5 + 2., a * 0.9], Hew { taper: 0.2, cut: 0.76, ..HEW });
    let grain = Grain {
        along: [1., -0.4 + rng.around(0.4), 0.05],
        across: [0.4, 1., 0.3],
        flake: [4.6, 1.1, 2.8],
        step: 0.12,
        ..GRAIN
    };
    Block { at, yaw, sides, grain, tone: 0.35 + rng.around(0.3), moss: 0.15, seed, from }
}

/// The ring of stones: its middle and its radius.
struct Ring {
    x: f64,
    z: f64,
    r: f64,
}

const RING: Ring = Ring { x: 45., z: 10., r: 9. };

/// Leans a direction to its left, and back from its face.
fn tip(v: V3, left: f64, back: f64) -> V3 {
    let ((sa, ca), (sb, cb)) = (left.sin_cos(), back.sin_cos());
    let (x, y) = (v[0] * ca - v[1] * sa, v[0] * sa + v[1] * ca);
    [x, y * cb - v[2] * sb, y * sb + v[2] * cb]
}
