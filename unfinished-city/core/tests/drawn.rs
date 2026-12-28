//! What needs a graphics card, or a driver that stands in for one. Without either there is nothing to test with, and these pass.
#[path = "../examples/easel/mod.rs"]
mod easel;
mod walls;
use controls::Moves;
use easel::Easel;
use unfinished_city_core::{city::Site, grove::Table, math::*, plan::*, stage::*, wallpaper::*};
use walls::*;

fn easel() -> Option<Easel> {
    let easel = Easel::new();
    println!("drawn by {}", easel.as_ref().map_or("nobody", |e| &e.name));
    easel
}
fn usual() -> Input<'static> {
    Input { dt: 1.0 / 30.0, hour: 12.0, settings: &[], page: 0.5, tilt: [0.0; 2], moves: Moves::default() }
}

/// How much of the page is this dark.
fn share(page: &[u8], dark: impl Fn(&[u8]) -> bool) -> f64 {
    page.chunks_exact(4).filter(|p| dark(p)).count() as f64 * 4.0 / page.len() as f64
}

#[test]
fn it_draws_whatever_comes() {
    let Some(mut easel) = easel() else { return };
    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -7.0, 1e30, 0.0];
    let input = |x| Input { dt: x, hour: x, page: x, tilt: [x, -x], ..usual() };
    let mut city = Wallpaper::new(easel.device.clone(), easel.queue.clone(), Easel::FORMAT, 7, &input(f32::NAN));
    let sizes = [[0, 0], [1, 1], [3, 5000], [5000, 3], [70000, 60000], [300, 200]];
    for (i, [w, h]) in sizes.into_iter().enumerate() {
        let size = city.resize(w, h, odd[i], i as u32);
        let page = easel.page(size.into());
        for x in odd {
            city.frame(&page, &Input { settings: &[x; 9][..i + 1], ..input(x) });
            easel.wait();
        }
    }
    // and after all that it draws as if nothing had been
    let page = easel.page(city.resize(300, 400, 1.0, 1).into());
    city.stage.begin(1);
    for _ in 0..12 * 30 {
        city.stage.step(1.0 / 30.0, &Stick::default());
    }
    for _ in 0..4 {
        city.frame(&page, &usual());
        easel.wait();
    }
    let ink = share(&easel.read(), |p| p[0] < 128);
    assert!((0.03..0.5).contains(&ink), "{:.1} % of the page is ink", ink * 100.0);
}

/// Another share of the resolution is another size, and the same page: nothing on it moves or begins anew.
#[test]
fn a_share_changes_only_the_size() {
    let Some(mut easel) = easel() else { return };
    let mut city = Wallpaper::new(easel.device.clone(), easel.queue.clone(), Easel::FORMAT, 1, &usual());
    let whole = city.resize(300, 600, 1.0, 1);
    assert_eq!(whole, (300, 600));
    for _ in 0..14 * 30 {
        city.stage.step(1.0 / 30.0, &Stick::default());
    }
    city.stage.look(0.1, 0.05);
    let mut mean = |city: &mut Wallpaper, size: (u32, u32)| {
        let page = easel.page(size.into());
        for _ in 0..3 {
            city.frame(&page, &Input { dt: 1e-6, ..usual() });
            easel.wait();
        }
        let page = easel.read();
        page.chunks_exact(4).map(|p| p[0] as f64).sum::<f64>() * 4.0 / page.len() as f64
    };
    let usually = mean(&mut city, whole);
    let was = format!("{:?}", city.stage.state());
    // a drawer that opens and closes
    for _ in 0..50 {
        assert_eq!((city.scale(0.4, false), city.scale(1.0, false)), ((120, 240), whole));
    }
    assert_eq!(city.scale(0.4, false), (120, 240));
    assert_eq!(was, format!("{:?}", city.stage.state()));
    // the share outlives a turned phone
    assert_eq!((city.resize(600, 300, 1.0, 1), city.resize(300, 600, 1.0, 1)), ((240, 120), (120, 240)));
    let less = mean(&mut city, (120, 240));
    assert!((less - usually).abs() < 4.0, "the page is {less:.1} bright and not {usually:.1}");
}

/// A sheet's clock goes round, and nobody sees it.
#[test]
fn it_runs_for_days() {
    let Some(mut easel) = easel() else { return };
    let kept = Input { settings: &[3.0, 1.0], ..usual() };
    let mut city = Wallpaper::new(easel.device.clone(), easel.queue.clone(), Easel::FORMAT, 0, &kept);
    let page = easel.page(city.resize(60, 90, 0.3, 0).into());
    city.frame(&page, &kept);
    let mut longest: f64 = 0.0;
    for _ in 0..3 * 24 * 3600 * 10 {
        city.stage.step(0.1, &Stick::default());
        longest = longest.max(city.stage.state().time);
    }
    assert!(longest < 4500.0 && city.stage.sheet() == 3, "the clock went to {longest:.0} s");
}

/// Things hidden behind others are left out. While the eye moves they have to be back in time.
#[test]
fn nothing_pops_up_while_swiping() {
    let Some(mut easel) = easel() else { return };
    let size = [400, 860];
    for sheet in [1, 3, 5] {
        let settings = [sheet as f32, 1.0];
        let mut run = |sees_all| -> Vec<Vec<u8>> {
            let mut now = Input { settings: &settings, page: 0.0, ..usual() };
            let mut city = Wallpaper::new(easel.device.clone(), easel.queue.clone(), Easel::FORMAT, 1, &now);
            city.stage.engine.sees_all = sees_all;
            let page = easel.page(city.resize(size[0], size[1], 1.0, 1).into());
            for _ in 0..22 * 30 {
                city.stage.step(1.0 / 30.0, &Stick::default());
            }
            let mut pages = vec![];
            for i in 0..40 {
                // there within a quarter of a second, a short look, and back while the phone is tipped
                now.page = [ease(4.0, 12.0, i as f64), 1.0 - ease(22.0, 28.0, i as f64)][(i > 16) as usize] as f32;
                now.tilt = [ease(18.0, 26.0, i as f64) as f32, -ease(24.0, 34.0, i as f64) as f32];
                city.frame(&page, &now);
                easel.wait();
                pages.push(easel.read());
            }
            pages
        };
        let (quick, all) = (run(false), run(true));
        let missing = |i: usize| {
            let off = quick[i].chunks_exact(4).zip(all[i].chunks_exact(4)).filter(|(a, b)| a[0].abs_diff(b[0]) > 64).count();
            off as f64 / (size[0] * size[1]) as f64
        };
        let worst = (3..quick.len()).map(|i| (missing(i), i)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        println!("sheet {sheet}: at most {:.3} % of the page is off, in frame {}", worst.0 * 100.0, worst.1);
        assert!(worst.0 < 0.001, "sheet {sheet}, frame {}: {:.2} % of the page is off", worst.1, worst.0 * 100.0);
    }
}

/// What is done by hand stays, and nothing pulls a reader away who is busy or has flown off.
#[test]
fn the_reader_is_in_control() {
    let Some(mut easel) = easel() else { return };
    let with = |settings, moves| Input { settings, moves: Moves { on: 1, ..moves }, ..usual() };
    let idle = Moves::default();
    let mut city = Wallpaper::new(easel.device.clone(), easel.queue.clone(), Easel::FORMAT, 0, &with(&[], idle));
    let page = easel.page(city.resize(60, 90, 0.3, 0).into());
    let run = |city: &mut Wallpaper, seconds: f64, input: Input| {
        for _ in 0..(seconds * 30.0) as usize {
            city.frame(&page, &input);
            easel.wait();
        }
    };

    // a look and a closer look, and the sheet turns only after a good while
    run(&mut city, 8.0, with(&[], idle));
    city.stage.show(1, 100.0, 9.0);
    run(&mut city, 0.1, with(&[], Moves { held: 1, look: [0.05, 0.0], zoom: 1.1, ..idle }));
    let s = city.stage.state();
    assert!(s.yaw < 0.0 && s.zoom < 1.0 && s.free.is_none(), "{s:?}");
    run(&mut city, 20.0, with(&[], idle));
    city.frame(&page, &Input { dt: 0.0, ..with(&[], idle) });
    assert_eq!((city.stage.sheet(), city.stage.turning_to()), (1, 1));
    run(&mut city, 8.0, with(&[], idle));
    assert_eq!(city.stage.turning_to(), 2);

    // time stands still, the reader does not
    run(&mut city, 10.0, with(&[], idle));
    let before = city.stage.state().time;
    run(&mut city, 2.0, with(&[], Moves { rise: 1.0, pause: 1, ..idle }));
    let s = city.stage.state();
    let up = s.free.expect("in free flight").p[1];
    assert_eq!(s.time, before);
    run(&mut city, 1.0, with(&[], Moves { rise: 1.0, ..idle }));
    assert!(city.stage.state().free.unwrap().p[1] > up + 5.0);

    // nobody calls back whoever flies: no patience that runs out, no return from out of sight, no sheet that is to stay
    run(&mut city, 90.0, with(&[], idle));
    city.frame(&page, &Input { dt: 0.0, ..with(&[], idle) });
    run(&mut city, 2.0, with(&[1.0, 1.0], idle));
    assert!(city.stage.roams());
    // but choosing a sheet does, and so does being a mere wallpaper
    run(&mut city, 2.0, with(&[4.0, 1.0], idle));
    assert!(!city.stage.roams() && city.stage.sheet() == 4);
    run(&mut city, 1.0, with(&[4.0, 1.0], Moves { walk: [0.0, 1.0], ..idle }));
    assert!(city.stage.roams());
    run(&mut city, 2.0, Input { settings: &[4.0, 1.0], ..usual() });
    assert!(!city.stage.roams() && city.stage.sheet() == 4);
}

/// Whoever flies at a wall is slowed down, and stops short of it.
#[test]
fn flight_stops_short_of_walls() {
    let Some(mut easel) = easel() else { return };
    let site = Site::new(7);
    let walls = Walls::new(&Table::new(&site.b.plots, &site.b.r));
    let mut stage = Stage::new(easel.device.clone(), easel.queue.clone(), Easel::FORMAT, 2, true);
    let size = [210, 150];
    stage.resize(Fit { size, px: 0.5, grain: 0.5, margin: [0.0; 4], spare: 2.0 });
    let page = easel.page(size);
    // metres along the canyon, share of its width, height, turned from the canyon's own direction by, up, fast
    let flights = [
        ("at the right wall", 2900.0, 0.0, 420.0, -1.5, 0.0, false),
        ("at the left wall, fast", 2900.0, 0.0, 420.0, 1.5, 0.0, true),
        ("down at the river", 3000.0, 0.0, 300.0, 0.0, -1.0, false),
        ("down at the river, fast", 3000.0, 0.0, 400.0, 0.0, -1.2, true),
        ("along the canyon", 800.0, 0.0, 360.0, 0.0, 0.0, false),
        ("at a tower from above", 1240.0, 0.2, 1400.0, 0.4, -0.5, true),
    ];
    for (name, z, across, y, yaw, pitch, fast) in flights {
        let along = (gx(z + 260.0) - gx(z)).atan2(260.0);
        stage.loosen();
        stage.place([gx(z) + across * gw(z), y, z], along + yaw, pitch);
        let mut nearest_ever = f64::INFINITY;
        for i in 0..260 {
            stage.step(if i < 3 { 0.0 } else { 0.05 }, &Stick { ahead: 1.0, fast, ..Default::default() });
            stage.draw(&page);
            easel.wait();
            let eye = stage.state().free.unwrap().p;
            nearest_ever = nearest(&walls.around(eye, 20.0), [0.0; 3]).min(nearest_ever);
        }
        println!("{name}: never nearer than {nearest_ever:.1} m");
        assert!(nearest_ever > 1.0, "{name}: {nearest_ever:.2} m");
    }
}
