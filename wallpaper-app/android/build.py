#!/usr/bin/env python3
"""Builds the app, without Gradle. usage: build.py [arm64-v8a|x86_64] [--quick] [--test] [--check] [--trial] [--bundle] [--only=SCENE,...] [--package=NAME] [--version=NUMBER] [--skip-broken]

Needs ANDROID_HOME with an NDK, build-tools and a platform, a JDK, and Rust with the target for the phone.
--quick  leaves out the slow optimizing, for trying things in an emulator
--test   puts the test scene in too (it is always in when there is no other)
--trial  an app of its own, "Everpane trial", that can be installed beside the usual one
--bundle an app bundle (.aab) for Google Play instead of an app. It is not signed. Needs BUNDLETOOL, the path of bundletool-all-*.jar
--package  the app's name to Android, us.alumino.everpane if nothing else is said
--version  the version's number. Google Play takes each only once, and only upwards
--only   only these scenes, by their folders
--skip-broken  makes the app without the scenes that do not compile. Otherwise one of them stops the build: installing an app without a scene takes that wallpaper off the phone
--check  does all that needs no Android tools beyond aapt2: checks every scene's files, makes the sources and compiles the Java.
         Set AAPT2, ANDROID_JAR for the classes and ANDROID_RES for the system's resources."""
import json, os, re, shutil, subprocess, sys, zipfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
from inline import inline
from panel import panel

APP = Path(__file__).resolve().parent.parent
HERE, OUT = APP / "android", APP / "out"
MIN, TARGET = 30, 36
flags = {a for a in sys.argv[1:] if a.startswith("--")}
abi = next((a for a in sys.argv[1:] if not a.startswith("--")), "arm64-v8a")
given = dict(f[2:].split("=", 1) for f in flags if "=" in f)
flags = {f for f in flags if "=" not in f}
only = given["only"].split(",") if "only" in given else None
package, version = given.get("package", "us.alumino.everpane"), given.get("version", "1")
if set(given) - {"only", "package", "version"} or not re.fullmatch(r"[a-z]\w*(\.[a-z]\w*)+", package) or not re.fullmatch(r"[1-9]\d{0,9}", version) or flags - {"--quick", "--test", "--check", "--trial", "--bundle", "--skip-broken"} or flags >= {"--trial", "--bundle"} or abi not in ("arm64-v8a", "x86_64"): sys.exit(__doc__)

def run(*cmd, **kw):
    r = subprocess.run([str(c) for c in cmd], **kw)
    if r.returncode: sys.exit(f"failed: {' '.join(map(str, cmd))[:300]}")
    return r
def need(ok, where, text):
    if not ok: sys.exit(f"{where}: {text}")

# What only the scene's page looks at, see INTERFACE.md. KNOWN: the controls that every scene has.
PAGE = {"id", "wallpaper_only"}
KNOWN = {"hour", "motion", "sound", "performance", "speed", "quality", "resolution", "rate", "rays", "baked", "gsr2", "metalfx", "hdr"}
def sections(s, f):
    t = s.get("theme", {})
    need(set(t) == {"ink", "paper", "accent", "round"} and all(re.fullmatch(r"#[0-9a-fA-F]{6}", t[c]) for c in ("ink", "paper", "accent")), f, "theme: needs ink, paper and accent as #rrggbb, and round")
    groups = {"hour": ["day"], "performance": ["quality", "resolution", "rate", "rays", "baked", "gsr2", "metalfx", "hdr", "speed"]} # a page may change one of these
    listed = [c for part in s["sections"] for c in part["controls"]]
    need(len(set(listed)) == len(listed), f, "sections: a control is in two places")
    need(all("id" in t for t in s["settings"]), f, "sections: every setting needs an id")
    live = {t["id"] for t in s.get("live", [])}
    unknown = set(listed) - KNOWN - live - {t["id"] for t in s["settings"]}
    need(not unknown, f, f"sections: no such controls: {', '.join(sorted(unknown))}")
    lost = (live | {t["id"] for t in s["settings"]}) - set(listed) - {c for g in listed for c in groups.get(g, [])}
    need(not lost, f, f"sections: these controls are in none: {', '.join(sorted(lost))}")
    # what the app has to offer for the scene must have its place, too
    asked = {"performance"} | ({"hour"} if "hour" in s["uses"] else set()) | ({"motion"} if {"tilt", "down"} & set(s["uses"]) else set())
    need(asked <= set(listed), f, f"sections: these are missing, going by uses: {', '.join(sorted(asked - set(listed)))}")
    for t in s["settings"]:
        only = t.get("wallpaper_only")
        need(only in (None, True) or only == t["choices"][-len(only):], f, f"setting {t['name']}: wallpaper_only must be true, or the last of the choices")

# ---- the scenes: every folder in scenes/ is one, with its files next to it or in the scene's own folder at the top of the repository
def read(folder):
    def find(name):
        f = next((d / name for d in (folder / "wallpaper", APP.parent / folder.name / "wallpaper") if (d / name).exists()), None)
        need(f, folder.name, f"no wallpaper/{name}")
        return f
    f, thumb = find("scene.json"), find("thumb.webp")
    s = inline(f)
    need(set(s) - {"benchmark", "live"} == {"id", "name", "about", "color", "uses", "settings", "sections", "theme"}, f, "needs exactly id, name, about, color, uses, settings, sections and theme, and may have benchmark and live")
    need(re.fullmatch(r"[a-z][a-z0-9_]*", s["id"]), f, "id: small letters, digits and _")
    need(re.fullmatch(r"#[0-9a-fA-F]{6}", s["color"]), f, "color: #rrggbb")
    need(set(s["uses"]) <= {"hour", "tilt", "down", "page", "touch", "rays", "baked", "gsr2", "hdr", "look", "zoom", "walk", "fly", "resolution"}, f, "uses: unknown input")
    need(len(s["settings"]) <= 16, f, "at most 16 settings")
    need(len({t["name"] for t in s["settings"]}) == len(s["settings"]), f, "two settings with one name")
    for t in s["settings"]:
        if "choices" in t: need(set(t) - PAGE == {"name", "choices", "default"} and t["default"] in range(len(t["choices"])), f, f"setting {t['name']}: default must be one of the choices, counted from 0")
        else: need(set(t) - PAGE == {"name", "from", "to", "default"} and t["from"] <= t["default"] <= t["to"] and t["from"] < t["to"], f, f"setting {t['name']}: needs from <= default <= to")
    sections(s, f)
    if b := s.get("benchmark"):
        need(set(b) == {"name", "parts", "cases"} and b["cases"] and len(b["parts"]) <= 24, f, "benchmark: needs exactly name, parts and cases, and at most 24 parts")
        for c in b["cases"]: need({"name"} <= set(c) <= {"name", "hour", "with"} and set(c.get("with", [])) <= set(b["parts"]), f, f"benchmark, {c.get('name')}: needs a name, and may have an hour and with, which names some of the parts")
        need("rays" in s["uses"], f, "benchmark: only for a scene that uses rays")
    crate = re.search(r'^name = "(.+)"', (folder / "Cargo.toml").read_text(), re.M)[1]
    need(crate.replace("-", "_") == "scene_" + s["id"], folder / "Cargo.toml", f"the crate must be called scene-{s['id'].replace('_', '-')}")
    return s, thumb, crate
folders = sorted(p.parent for p in (APP / "scenes").glob("*/Cargo.toml"))
if "--test" not in flags and len(folders) > 1: folders = [f for f in folders if f.name != "test"]
if only:
    need(set(only) <= {f.name for f in folders}, "--only", "no such scene")
    folders = [f for f in folders if f.name in only]
scenes = [read(f) for f in folders]
need(len({s["id"] for s, _, _ in scenes}) == len(scenes), "scenes", "two scenes with one id")
print("scenes:", ", ".join(s["name"] for s, _, _ in scenes))

sdk = Path(os.environ.get("ANDROID_HOME", "/none"))
def newest(pattern):
    found = sorted(sdk.glob(pattern), key=lambda p: [int(n) for n in re.findall(r"\d+", p.name)])
    need(found, "ANDROID_HOME", f"no {pattern} in {sdk}")
    return found[-1]
check, bundle = "--check" in flags, "--bundle" in flags
if bundle: need(Path(os.environ.get("BUNDLETOOL", "")).is_file(), "BUNDLETOOL", "set it to the path of bundletool-all-*.jar")

# ---- the Rust side: one library for the shell and one per scene, each built alone so that no scene's choices leak into another
if not check:
    target = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}[abi]
    ndk = next(newest("ndk/[0-9]*[0-9]").glob("toolchains/llvm/prebuilt/*/bin"))
    clang = ndk / f"{target}{MIN}-clang"
    T = target.upper().replace("-", "_")
    # 16 KB pages for new phones; and a function missing from the system libraries stops the build here, not the app on the phone
    env = {**os.environ, f"CARGO_TARGET_{T}_LINKER": str(clang), f"CC_{target.replace('-', '_')}": str(clang), f"AR_{target.replace('-', '_')}": str(ndk / "llvm-ar"),
           f"CARGO_TARGET_{T}_RUSTFLAGS": "-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,defs -C link-arg=-Wl,--build-id"}
    profile = "quick" if "--quick" in flags else "release"
    libs = []
    built = Path(os.environ.get("CARGO_TARGET_DIR", "target")) # a relative one counts from where cargo runs
    for crate in ["shell"] + [c for _, _, c in scenes]:
        if subprocess.run(["cargo", "build", "--target", target, "--profile", profile, "-p", crate, "--lib"], cwd=APP, env=env).returncode:
            need(crate != "shell", crate, "does not build")
            need("--skip-broken" in flags, crate, "does not build. --skip-broken makes the app without it")
            print(f"\n*** {crate} does not build at the moment, so this app comes WITHOUT it ***\n", file=sys.stderr)
            scenes = [x for x in scenes if x[2] != crate]
            continue
        libs.append(APP / built / f"{target}/{profile}/lib{crate.replace('-', '_')}.so")
    need(scenes, "scenes", "none of them builds")

# ---- what is made from them
work = OUT / abi
gen = work / "gen"
shutil.rmtree(work, ignore_errors=True)
for d in ("java/app/scenes", "res/xml", "res/values", "res/drawable-nodpi", "assets/thumb"): (gen / d).mkdir(parents=True)
xml = lambda s: s.replace("&", "&amp;").replace("<", "&lt;").replace('"', "&quot;")
quoted = lambda s: xml(s).replace("\\", "\\\\").replace("'", "\\'")
trial = "--trial" in flags
(gen / "assets/scenes.json").write_text(json.dumps([s for s, _, _ in scenes], ensure_ascii=False))
(gen / "assets/panel.html").write_text(panel(), encoding="utf-8") # the controls
# GSR 2 has a license that the app has to show
if any("gsr2" in s["uses"] for s, _, _ in scenes):
    license = next((f for d in folders for f in (APP.parent / d.name).glob("core/**/gsr2-license.txt")), None)
    need(license, "scenes", "no gsr2-license.txt in the core of a scene that uses it")
    shutil.copy(license, gen / "assets/gsr2-license.txt")
parts, words = [], []
for s, thumb, _ in scenes:
    i = s["id"]
    shutil.copy(thumb, gen / f"assets/thumb/{i}.webp")
    shutil.copy(thumb, gen / f"res/drawable-nodpi/thumb_{i}.webp")
    (gen / f"java/app/scenes/Wallpaper_{i}.java").write_text(f"package app.scenes;\n\npublic class Wallpaper_{i} extends SceneWallpaper {{}}\n")
    (gen / f"res/xml/wallpaper_{i}.xml").write_text(f'<wallpaper xmlns:android="http://schemas.android.com/apk/res/android" android:thumbnail="@drawable/thumb_{i}" android:description="@string/about_{i}" android:settingsActivity="app.scenes.Settings_{i}"/>\n')
    words.append(f'    <string name="name_{i}">{quoted(s["name"])}</string>\n    <string name="about_{i}">{quoted(s["about"])}</string>\n')
    parts.append(f'''        <activity-alias android:name=".Settings_{i}" android:targetActivity="app.scenes.ScenePage" android:exported="true" android:label="@string/name_{i}"/>
        <service android:name=".Wallpaper_{i}" android:exported="true" android:label="@string/name_{i}" android:permission="android.permission.BIND_WALLPAPER">
            <intent-filter><action android:name="android.service.wallpaper.WallpaperService"/></intent-filter>
            <meta-data android:name="android.service.wallpaper" android:resource="@xml/wallpaper_{i}"/>
        </service>
''')
(gen / "res/values/scenes.xml").write_text("<resources>\n" + "".join(words) + "</resources>\n")
(gen / "AndroidManifest.xml").write_text((HERE / "AndroidManifest.xml").read_text().replace("@string/app", "Everpane trial" if trial else "@string/app").replace("        <!-- scenes -->\n", "".join(parts)))

# ---- the Android side
tools = None if check else newest("build-tools/[0-9]*[0-9]")
# a later edition of the same platform, such as 36.1, does as well
jar = Path(os.environ["ANDROID_JAR"]) if check else newest(f"platforms/android-{TARGET}*") / "android.jar"
need(jar.exists(), "ANDROID_HOME", f"no {jar}")
aapt2 = os.environ["AAPT2"] if check else tools / "aapt2"
run(aapt2, "compile", "--dir", HERE / "res", "-o", work / "res1.zip")
run(aapt2, "compile", "--dir", gen / "res", "-o", work / "res2.zip")
bare = work / "bare.apk"
run(aapt2, "link", "-I", os.environ["ANDROID_RES"] if check else jar, "--manifest", gen / "AndroidManifest.xml", "-A", gen / "assets", "--min-sdk-version", MIN, "--target-sdk-version", TARGET,
    *(["--proto-format"] if bundle else []), "--rename-manifest-package", package + (".trial" if trial else ""), "--version-code", version, "--version-name", f"0.1.{version}", "-o", bare, work / "res1.zip", work / "res2.zip")
classes = work / "classes"
run("javac", "-Xlint:-options", "-source", "11", "-target", "11", "-classpath", jar, "-d", classes, *HERE.glob("java/app/scenes/*.java"), *gen.glob("java/app/scenes/*.java"))
if check: print("checked"); sys.exit()
run(tools / "d8", "--release", "--min-api", MIN, "--lib", jar, "--output", work, *classes.rglob("*.class"))

# ---- for Google Play: the same files in other places. Play makes an app of it for each phone, and signs that
if bundle:
    module = work / "base.zip"
    with zipfile.ZipFile(bare) as a, zipfile.ZipFile(module, "w", zipfile.ZIP_DEFLATED) as z:
        for n in a.namelist(): z.writestr("manifest/" + n if n == "AndroidManifest.xml" else n, a.read(n))
        z.write(work / "classes.dex", "dex/classes.dex")
        for l in libs: z.write(l, f"lib/{abi}/{l.name}")
    # libraries stay uncompressed in the app, in pages of 16 KB
    (work / "bundle.json").write_text(json.dumps({"optimizations": {"uncompressNativeLibraries": {"enabled": True, "alignment": "PAGE_ALIGNMENT_16K"}}}))
    aab = OUT / f"scenes-{abi}{'-quick' if profile == 'quick' else ''}.aab"
    run("java", "-jar", os.environ["BUNDLETOOL"], "build-bundle", f"--modules={module}", f"--config={work / 'bundle.json'}", f"--output={aab}", "--overwrite")
    for f in libs + [aab]: print(f"{f.stat().st_size / 1e6:6.1f} MB  {f.name}")
    print(aab); sys.exit()

# ---- all in one file; libraries go in uncompressed, so Android runs them in place
with zipfile.ZipFile(bare, "a", zipfile.ZIP_DEFLATED) as z:
    z.write(work / "classes.dex", "classes.dex")
    for l in libs: z.write(l, f"lib/{abi}/{l.name}", zipfile.ZIP_STORED)
run(tools / "zipalign", "-f", "-P", "16", "4", bare, work / "aligned.apk")
key = HERE / "test.keystore"
if not key.exists():
    run("keytool", "-genkeypair", "-keystore", key, "-storepass", "android", "-keypass", "android", "-alias", "test", "-keyalg", "RSA", "-keysize", "2048", "-validity", "10000", "-dname", "CN=Test")
apk = OUT / f"scenes-{'trial-' if trial else ''}{abi}{'-quick' if profile == 'quick' else ''}.apk"
run(tools / "apksigner", "sign", "--ks", key, "--ks-pass", "pass:android", "--out", apk, work / "aligned.apk")
for f in libs + [apk]: print(f"{f.stat().st_size / 1e6:6.1f} MB  {f.name}")
print(apk)
