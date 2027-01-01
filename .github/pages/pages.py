#!/usr/bin/env python3
"""Builds the scenes' web pages and puts them together as one site. Used by .github/workflows/pages.yml.

pages.py plan SITE [NAMES]     which scenes to build, as lines for $GITHUB_OUTPUT. NAMES: "all", or some scenes, to build them regardless
pages.py build SCENE OUT       builds one scene into OUT/SCENE
pages.py assemble BUILT SITE   replaces the scenes in SITE that BUILT holds, drops those that are gone, writes the list of scenes, copies PAGES

scenes.json has one shell command per scene. It runs in the scene's folder and puts the page into $OUT.
SITE is what is published now. Each scene there has a file .source, with a hash of what it was built from: a scene has changed when
its hash is another one. So a scene whose build failed is still due the next time, whatever that push changes.
"""
import hashlib, html, json, os, re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCENES = json.loads((ROOT / '.github/pages/scenes.json').read_text())
NOT_PAGES = {'wallpaper-app', 'controls', 'metalfx', 'shared'}
# on the start page
ICON = ROOT / 'wallpaper-app/brand/icon.svg'
# pages that are no scenes: where each is in the site, and its file. They go out as they are, and are not in the list of scenes.
PAGES = {'privacy': 'wallpaper-app/privacy.html'} # Google Play has this address
# where a page was before: a copy left there would grow old
GONE = ['everpane']
# what several scenes are built with: a change there is one of theirs, too
SHARED = ['controls', 'metalfx', 'shared/canvas', 'shared/timer', 'shared/web']


def committed(folder):
    """The files of a folder with a hash of each, without its notes."""
    files = subprocess.check_output(['git', 'ls-tree', '-r', '-z', 'HEAD', '--', folder + '/'], cwd=ROOT, text=True).split('\0')
    return [f for f in files if f and not f.endswith('.md')]


def shares(scene, folder):
    """Whether one of the scene's crates or build scripts names the shared folder."""
    found = subprocess.run(['git', 'grep', '-qE', rf'\.\./{folder}\b', 'HEAD', '--', f'{scene}/*Cargo.toml', f'{scene}/*.sh'], cwd=ROOT)
    return found.returncode == 0


def source(scene):
    """A hash of the scene's committed files, of what it shares with others, and of the command that builds it."""
    files = committed(scene)
    if not files:
        sys.exit(f'{scene} is in scenes.json, but has no files')
    for folder in SHARED:
        if shares(scene, folder):
            files += committed(folder)
    return hashlib.sha256('\n'.join([SCENES[scene], *files]).encode()).hexdigest()


def published(site):
    """The scenes in the site, with the hash of what each was built from."""
    return {f.parent.name: f.read_text().strip() for f in Path(site).glob('*/.source')}


def page_changed(site, where):
    there = Path(site) / where / 'index.html'
    return not there.is_file() or there.read_bytes() != (ROOT / PAGES[where]).read_bytes()


def start_changed(site):
    there = Path(site) / 'index.html'
    return not there.is_file() or there.read_text() != start_page(Path(site))


def start_page(site):
    """The page that lists the scenes in the site, by the titles of their own pages."""
    links = []
    for scene in sorted(published(site)):
        title = re.search(r'<title>(.*?)</title>', (site / scene / 'index.html').read_text(), re.S)
        name = html.unescape(title[1]).strip() if title else scene
        links.append(f'<li><a href="{scene}/">{html.escape(name)}</a></li>')
    return f'''<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Everpane: live 3D scenes</title>
<style>
:root {{ color-scheme: light dark; }}
body {{ max-width: 36rem; margin: 12vh auto; padding: 0 1.5rem; font: 1.125rem/1.5 system-ui, sans-serif; }}
svg {{ width: 4rem; height: 4rem; }}
ul {{ padding: 0; list-style: none; }}
a {{ color: inherit; }}
li a {{ display: block; padding: .5rem 0; }}
</style>
</head>
<body>
{ICON.read_text().split("-->")[1].strip()}
<h1>Everpane</h1>
<p>3D scenes, drawn live in your browser. They need WebGPU, which a current Chrome, Edge or Safari usually has.</p>
<ul>
{chr(10).join(links)}
</ul>
<p><a href="https://github.com/aluminous/everpane">How they are made, and the source</a></p>
</body>
</html>
'''


def plan(site, names=''):
    names = names.split()
    if unknown := set(names) - {'all', *SCENES}:
        sys.exit(f'No such scenes: {", ".join(sorted(unknown))}')
    now = published(site)
    build = [s for s in SCENES if 'all' in names or s in names or (not names and now.get(s) != source(s))]
    print('scenes=' + json.dumps(build))
    print('publish=' + json.dumps(bool(build or set(now) - set(SCENES) or any(page_changed(site, p) for p in PAGES) or start_changed(site))))
    folders = {d.name for d in ROOT.iterdir() if d.is_dir() and not d.name.startswith('.')}
    tracked = set(subprocess.check_output(['git', 'ls-tree', '-d', '--name-only', 'HEAD'], cwd=ROOT, text=True).split())
    for new in sorted(folders & tracked - set(SCENES) - NOT_PAGES):
        print(f'::warning::{new} is not in .github/pages/scenes.json, so it is not published', file=sys.stderr)


def build(scene, out):
    out = Path(out).resolve() / scene
    out.mkdir(parents=True, exist_ok=True)
    subprocess.run(['bash', '-euc', SCENES[scene]], cwd=ROOT / scene, env={**os.environ, 'OUT': str(out)}, check=True)
    if not (out / 'index.html').is_file():
        sys.exit(f'{scene}: the build made no index.html')


def assemble(built, site):
    built, site = Path(built), Path(site)
    for old in set(published(site)) - set(SCENES):
        shutil.rmtree(site / old)
    for scene in SCENES:
        if (built / scene / 'index.html').is_file():
            shutil.rmtree(site / scene, ignore_errors=True)
            shutil.copytree(built / scene, site / scene)
            (site / scene / '.source').write_text(source(scene) + '\n')
    for where in GONE:
        shutil.rmtree(site / where, ignore_errors=True)
    for where, file in PAGES.items():
        (site / where).mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / file, site / where / 'index.html')
    (site / 'index.html').write_text(start_page(site))


if __name__ == '__main__':
    commands = {'plan': plan, 'build': build, 'assemble': assemble}
    if len(sys.argv) < 3 or sys.argv[1] not in commands:
        sys.exit(__doc__)
    commands[sys.argv[1]](*sys.argv[2:])
