<img src="brand/icon.svg" alt="" width="96">

# Everpane as live wallpapers

The scenes of [Everpane](../README.md) as wallpapers. On Android it is one app that holds them all: pick a scene, change its settings while it plays, and set it. The Mac has an early version in `macos/`, from the same parts.

- `INTERFACE.md` what a scene must offer. `SCENES.md` what is particular about each scene, and what phone graphics drivers get wrong.
- `scenes/` one small library per scene: its core from the scene's own folder, plus a few lines that map its calls. `scenes/test` is a pretend scene that shows every input.
- `adapter/` turns a core into a library the app can load. Compiled into each scene library, with that scene's own wgpu. `driver.rs` sits between wgpu and the graphics driver: it keeps compiled shaders for the next start, asks again without optimizing when a driver refuses a shader, does without what that shader draws if it refuses again, and collects what went wrong.
- `shell/` the drawing thread, pace, how much there is to draw, how a wallpaper comes to life, time of day, motion and the benchmark. Knows no graphics.
- `android/` the screens and the wallpaper services, in Java without other libraries, and `build.py`.
- `macos/` a trial of the same on a Mac, on Metal. See its README.
- `tools/panel.py` puts the page with the controls together, for the app, for a Mac and for the test of the controls.
- `tools/pictures.py` draws a scene library on a computer, through the same calls the app makes.
- `brand/` the icon, the banner, which Google Play and the repository's README show, and `social.png`, made from it for links to the repository. The app's own icon is `android/res/drawable/icon.xml`: change both.
- `privacy.html` Everpane's privacy policy. `.github/pages/pages.py` publishes it at https://aluminous.github.io/3d-scenes/everpane/privacy/, the address Google Play has and the line under the app's pictures (`Main.java`) opens. Whoever changes what the app stores, reads or sends changes it too.

## Build

`ANDROID_HOME=/path/to/sdk android/build.py` makes `out/scenes-arm64-v8a.apk`, for a phone. For an emulator: `android/build.py x86_64 --quick --test`.

A scene's page in the app has the common controls of `../controls`, in a web page that lies over the picture (`Panel.java`, `panel.html`). Where that does not come up, as on a phone with an old WebView, a plain drawer with the same settings takes over.

`android/build.py --trial` makes an app of its own, "Everpane trial", that can be installed beside the usual one. `--only=rolling-dunes` puts in only that scene; several go with commas. A scene that does not compile stops the build. `--skip-broken` makes the app without it instead, and installing that takes the wallpaper off the phone.
It needs an NDK, build-tools and platform 36 (or 36.1) in the SDK, a JDK (11 or later), Python 3, and `rustup target add aarch64-linux-android x86_64-linux-android`.
The app is signed with a test key, `android/test.keystore`, made on the first build. A phone takes an update only from the same key. It is not for giving the app to others; for that, see "Sign".

`android/build.py --bundle` makes `out/scenes-arm64-v8a.aab` instead, the form in which Google Play wants new apps. It is not signed, and needs `BUNDLETOOL`, the path of [bundletool](https://github.com/google/bundletool/releases)'s jar. `--version=NUMBER` sets the version, which Play takes only upwards, and `--package=NAME` the app's name to Android. On Play that name can never be changed again.

On GitHub the workflow "Android" (`.github/workflows/android.yml`) builds the trial app, the app and the bundle after each change on `main`, and on another branch when it is started there by hand. The app and the bundle have the same version. On `main` it then signs these two; a run's page has them for 30 days as `signed`. The trial app is there for 14 days, and what was not signed yet for 7. Each run signs the trial app with a key of its own, so remove the last one from the phone before installing the next. The repository variable `ANDROID_PACKAGE` sets the name; without it, it is `us.alumino.everpane`.

Tests: `cargo build -p scene-test && cargo test -p shell -p scene-test -p scene-archipelago` (some need a Vulkan driver; Mesa's software one will do).

## Sign

Everpane has two keys of its own, both in `android/keys/everpane.p12`; the password is in `android/keys/signing.env`. `everpane-signing` is the key of the app itself, which phones know it by: Google Play signs with it, too, so an app built here goes over the one from Play. `everpane-upload` signs only what is sent to Play. The repository has both files encrypted, with [git-secret](https://git-secret.io), for the GPG keys that `git secret whoknows` lists.

Once per clone, with `git-secret`, `gawk` and GnuPG 2.4 or later installed (without `gawk`, git-secret 0.5.0 fails in ways that are easily missed, and the plain keys can end up in a commit):

```sh
git secret reveal
```

Then, for an app to install over the one from Play, whose version must be at least as high:

```sh
android/build.py --version=$(($(date +%s) / 60))
android/sign.sh out/scenes-arm64-v8a.apk
adb install -r out/scenes-arm64-v8a-signed.apk
```

`android/sign.sh` takes an `.aab` as well, and then signs it for sending to Play. It writes `...-signed` beside each file and checks it.

- **Never commit the plain files.** `.gitignore` has them. After a change to one, `git secret hide` encrypts it again. A key that was ever pushed plain is lost, even if the commit is removed.
- **Another person:** import their public GPG key, then `git secret reveal`, `git secret tell THEIR@ADDRESS`, `git secret hide`, and commit `.gitsecret` and the `.secret` files. Their name and address become public that way.
- **GitHub** has a GPG key of its own, `aluminous CI`, as the secret `CI_GPG_PRIVATE_KEY` of the environment `release`, which only `main` can use. Only the job `sign` sees it.
- **Another app:** a personal account has no secrets for all of its repositories, so each needs its own copy of CI's key. In the other repository, make an environment `release` for `main` only and run `git secret tell ci@aluminous.invalid`. Then, where CI's private key is in the keyring:

```sh
gpg --armor --export-secret-key ci@aluminous.invalid | gh secret set CI_GPG_PRIVATE_KEY --env release --repo aluminous/OTHER-REPOSITORY
```

If the apps move into a GitHub organization, this can become one secret of the organization.

## Google Play

**What is merged into `main` goes to the internal testers**: after each build there the job `publish` rolls the signed bundle out on Google Play, with the text of `android/release-notes.txt` as what is new (at most 500 characters; change it along with what testers should know). Nothing goes to production this way.

Google takes only drafts from outside for an app that it still counts as a draft itself. Should it do so here, `publish` leaves one, in the place of the one before, and it is rolled out by hand in Play Console, under Internal testing. The run's page says which it was.

`android/play.py` does the upload. GitHub has no key for it: Google lets in the environment `play` of this repository, which only `main` can use, as a service account. That account may only release Everpane to testing tracks. The environment's variables `PLAY_IDENTITY_PROVIDER` and `PLAY_SERVICE_ACCOUNT` say where to sign in and as whom; neither is a secret. To stop it, take the service account out of Play Console's users.

## By hand

A scene's page is there to look around in, too: drag, pinch, a thumb stick in the lower left where one can walk, and arrows at the right where one can fly. A keyboard, a mouse and a game controller work as well. It is the same in every scene, on the web and on a Mac, and worked out in [`controls`](../controls/README.md); `Hands.java` only passes on what happens. Which of it a scene can do, its `scene.json` says. The wallpaper itself only plays, as fingers on the home screen are for the icons.

## As a wallpaper

All of this is the app's doing; a scene knows nothing of it.

- **Lock screen**: it moves from the first frame, as a look at it may be short. If the home screen has the same scene with the same settings, for example because both were set in one go, unlocking does not interrupt it: one animation goes on from one screen to the other.
- **Home screen**, coming back from an app: a still picture for a second, then it speeds up over two and a half. A swipe to another page or a touch makes that quicker (`shell/src/tempo.rs`). After that it keeps going.
- **Behind the app drawer or the notifications**, which blur it: it keeps moving as fast as ever, but with 20 frames a second and at most 0.4 of its resolution along an edge. Android tells by way of `onZoomChanged`. Not every launcher does, and then nothing changes.
- **Warm phone**: 24 frames a second, or 30 for those who chose more, from shortly before Android calls it hot; 20, and at most 0.7 of the resolution, when it is hot or on battery saver.
- Frames come at an even share of what the display shows: 45 a second and not 60 on one with 90.
- **While it loads**, the last picture from the same screen is shown, if the settings are the same and it was made at about the same time of day (`shell/src/still.rs`). It is kept when the wallpaper goes out of sight, at most every 15 minutes.

**Home and lock screen can have different scenes, or one scene with different settings** (Android 14 or later): choose the settings, set the wallpaper for one screen, then choose others and set it for the other. Each screen keeps what was chosen when it was set; to change it, set it again. On Android 16 the system says which screen was picked (`onApplyWallpaper`). Where it does not, the app goes by which copy of the wallpaper appears right after the preview. Detail, resolution, frame rate, ray tracing and GSR 2 are one choice for both and count at once.

One scene on both screens is in memory once: the two take turns with it (`SceneWallpaper.java`). If they show different places, the other one has to be made at each change of screens, and its last picture stands still for that long. Two different scenes are in memory both, until Android runs short of it.

## Resolution and frame rate

Every scene can draw 30 or 60 frames a second, or as many as the display shows if that is more. Each also has a choice of resolution: dynamic, which draws as many pixels as the phone can in time for that frame rate, up to what the scene finds best for its detail, or a fixed share of the display's.

The app measures the frames and tells the scene how much to draw (`shell/src/share.rs`), as only the app knows whether a frame was late or left out on purpose. How to draw less is up to the scene: see "How much to draw" in `INTERFACE.md`.

## HDR

Nine of the scenes can let the sun and lamps be brighter than white; the windy hill and the unfinished city are ink on paper. The switch **HDR** is off at first. It is there on Android 15 or later, on a screen that says how much brighter than white it can be (`isHdrSdrRatioAvailable`).

- **Only in the app.** Android gives a live wallpaper no way to ask for it, up to Android 17: `setDesiredHdrHeadroom` is there for views, for the windows of apps and for a `SurfaceControl`, and a wallpaper has none of these. A layer of its own over the wallpaper was tried (`ASurfaceControl_createFromWindow`), but Android makes a wallpaper's window without the handle that this needs. Brighter values by themselves are cut off at white, or white no longer matches that of other apps.
- A scene goes up to 4 times as bright as white. How much the screen has to give changes with its brightness, and the picture follows (`adapter/finish.rs`). A warm phone and battery saver keep it at white.
- White has to stay as bright as in every other app. Android does that only for a window with *linear* extended sRGB that asks for more itself, so that is what the adapter hands over.
- If a phone can't do it after all, the switch goes off again and the scene's page says why, as with the other extras.
- **Show the speed** also tells how many times brighter than white it can be at that moment. Screenshots don't show HDR.

## Ray tracing, baked light and GSR 2

Three switches in the settings of the scenes that can do it, all off at first: the brutalist city and the tabletop city can do all three, the rolling dunes GSR 2. Each scene keeps its own, for its page, the preview and the wallpaper alike, and is made again when one is switched. It then goes on where it was, with the same view, time, weather, traffic and people, and the last picture stays until the new one is there: so one can compare them.

- **Ray tracing** finds out what is mirrored and where light comes from, with Vulkan's ray queries. Few phones have them; on the others the switch is greyed out and says why. wgpu still calls its support an experiment.
- **Baked light** brings most of what makes ray tracing look better, soft shade in streets and between towers, for hardly more work than without it: rays look for the light from all sides once, a little in every frame, and again only when the sun has moved on. What they find is kept and only looked up. It needs the same phones as ray tracing. Nothing is mirrored truly with it, and what moves is lit as without rays. Ray tracing and baked light take each other's place: switching one on switches the other off.
- **GSR 2** is Qualcomm's Snapdragon Game Super Resolution 2: the scene draws fewer pixels than it shows and fills in the others. It runs on any graphics chip. Its license is shown with the switch.

A driver that fails at one of them can take the whole app with it, the wallpaper as well, and again at every start. So a file says that a scene is new to its extras, until it has drawn 300 frames with them. If it is still there when the app starts, the extra is switched off, and the scene's page says so (`Scene.trial`).

Or the driver gives up on the scene and the app lives on. Then the extra is switched off at once, and the scene goes on without it (`Stage.prove`). GSR 2 has passed after those 300 frames; rays never quite do, as a chip may hang only once the scene comes to some other place.

`INTERFACE.md` calls them extras; a scene that can do one says so in its `scene.json`.

## Measure speed

Both are in every scene's settings, and need nothing from the scene itself.

- **Show the speed** puts frames a second, the longest gap between two, the time that the graphics chip and the processor spend on a frame, and the size of the finished picture over the scene. With GSR 2, and in the brutalist city always, fewer pixels than that are drawn. A chip with time to spare slows down to save power, so its time here can be longer than in the benchmark. The wallpaper itself never shows or measures anything.
- **Benchmark** draws out of sight, as fast as the phone can, and compares the detail levels, times of day, the choices of one setting, ray tracing, baked light and GSR 2, or every scene. The brutalist city also compares the parts of ray tracing, each by itself. Each choice gets two turns, the second round in reverse order, so that a phone that slows down is fair to all; one that takes over 200 ms a frame gets only the first. The time given is from one finished frame to the next, without the wait at the end (`shell/src/bench.rs`). A turn is over before all light is baked, so baked light is measured with the work of looking for it; what it costs after that, "Show the speed" tells after a few minutes.

## When a scene does not start, or lacks something

A shader that the driver refuses leaves a hole in the picture, not the whole scene out. Its page says so, and the benchmark gives no time for such a scene. A scene may also find out while it plays that the driver gets something wrong: it notes a line that begins with "The graphics driver" as an error (`log::error!`), and its page shows that, too.

If nothing comes at all, the page shows the reason after a few seconds: which shader the driver refused and with what error, then what the driver itself has written to the phone's log. **Copy** takes all of it. The benchmark shows the first part.

Compiled shaders are in the app's code cache, one file per scene, which Android empties when the app or the system is updated. A file that another driver wrote, or that is damaged, is not used, and one that was in use when something went wrong is thrown away.

## Add a scene

1. Copy `scenes/test/Cargo.toml` and `scenes/test/src` to `scenes/<folder>`, where `<folder>` is the scene's folder at the top of the repository. Name the crate `scene-<id>`, with the `id` from its `scene.json`, and point it at the scene's core.
2. Map the calls in `src/lib.rs`.
3. Look at it with `tools/pictures.py`, then build. The build checks `wallpaper/scene.json` and picks everything up from there.
