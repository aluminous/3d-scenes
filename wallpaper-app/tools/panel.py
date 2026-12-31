#!/usr/bin/env python3
"""Puts the page with the controls together: android/panel.html with controls/web in it, all in one file, as the app loads nothing else.
usage: panel.py [--script=FILE] [--style=FILE] > panel.html    What a window adds of its own: a script before the page's, a style after it.
The one place where this is done: for android/build.py, for macos/build.sh and for controls/tests/app.test.mjs."""
import re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

def panel(script="", style=""):
    web = lambda name: (ROOT / "controls/web" / name).read_text(encoding="utf-8")
    # one script instead of modules, which a page without an address can't load
    plain = lambda name: re.sub(r"^(import .*|export )", "", web(name), flags=re.M)
    page = (ROOT / "wallpaper-app/android/panel.html").read_text(encoding="utf-8")
    for mark, parts in (("/*panel.css*/", [web("panel.css"), style]), ("/*panel.js*/", [script, plain("hands.js"), plain("panel.js")])):
        if page.count(mark) != 1: sys.exit(f"panel.html: {mark} must be in it once")
        page = page.replace(mark, "\n".join(p for p in parts if p))
    return page

if __name__ == "__main__":
    own = {}
    for a in sys.argv[1:]:
        kind, _, file = a.partition("=")
        if kind not in ("--script", "--style") or not file: sys.exit(__doc__)
        own[kind[2:]] = Path(file).read_text(encoding="utf-8")
    sys.stdout.write(panel(**own))
