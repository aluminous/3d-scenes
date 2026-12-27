//! What sits between the test scene and the graphics driver: compiled shaders are kept, and a driver that refuses one is dealt with.
//! Software drivers hand out a cache with nothing in it, so this checks the file, and adapter/driver.rs itself that the cache gets used.
use shell::{abi::MAX_SETTINGS, bench::*, player::Files};
use std::{ffi::CString, fs, path::Path};

fn play(file: &Path, keep: &Path) -> Result<Found, String> {
    let mut b = Bench::open(file.to_str().unwrap(), Files { keep: CString::new(keep.to_str().unwrap()).unwrap(), ..Default::default() }, 90, 160, 1.0)?;
    b.measure(&Case { quality: 0, hour: 12.0, settings: [0.0; MAX_SETTINGS], extras: 0 }, 0.1)
}
const NAME: &str = "fs"; // the shader that the pretend driver refuses
// one test, as the pretend driver listens to a variable of the whole process
#[test]
fn shaders_are_kept_and_refusals_told() {
    // somewhere above the test itself: how far depends on the version of cargo
    let test = std::env::current_exe().unwrap();
    let Some(file) = test.ancestors().map(|d| d.join("libscene_test.so")).find(|f| f.exists()) else { eprintln!("skipped: build scene-test first"); return };
    let folder = std::env::temp_dir().join(format!("scenes-test-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let (keep, aside) = (folder.join("shaders.bin"), folder.join("shaders.trying"));

    play(&file, &keep).unwrap();
    let first = fs::read(&keep).unwrap();
    assert!(first.len() >= 52 && first.starts_with(b"shaders1") && !aside.exists());
    play(&file, &keep).unwrap();
    assert!(!aside.exists(), "put back after use");
    assert!(fs::read(&keep).unwrap().len() >= first.len());

    // a file that is damaged, cut short, or not one at all does no harm, and is replaced
    let mut damaged = first.clone();
    *damaged.last_mut().unwrap() ^= 1;
    for bad in [&damaged[..], &first[..30], b"", b"nonsense"] {
        fs::write(&keep, bad).unwrap();
        play(&file, &keep).unwrap();
        assert!(fs::read(&keep).unwrap().len() >= first.len(), "after a file of {} bytes", bad.len());
    }

    // a driver that will not optimize a shader gets it as it is, and one that will not take it at all is quoted
    std::env::set_var("REFUSE", NAME);
    play(&file, &keep).unwrap();
    std::env::set_var("REFUSE", format!("{NAME}!"));
    let missing = play(&file, &keep).unwrap_err();
    assert!(missing.contains("refused the shader") && missing.contains(NAME) && !missing.contains("lost"), "it runs without: {missing}");
    std::env::set_var("REFUSE", format!("{NAME}!!"));
    let why = play(&file, &keep).unwrap_err();
    println!("{why}");
    assert!(why.contains("refused the shader") && why.contains(NAME) && why.contains("ERROR_UNKNOWN"), "{why}");
    assert!(!keep.exists(), "what was in use when it went wrong is not used again");
    std::env::remove_var("REFUSE");
    play(&file, &keep).unwrap();
    assert!(keep.exists());

    fs::remove_dir_all(&folder).unwrap();
}
