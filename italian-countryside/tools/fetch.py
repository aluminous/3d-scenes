"""Downloads the scans that pack.py reads into tools/work/. All of them are CC0; see ../assets/CREDITS.txt.

Files that are already there are kept, so it can be run again after a dropped connection.
"""

import hashlib
import io
import json
import sys
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

WORK = Path(__file__).resolve().parent / "work"

# Poly Haven surfaces at 1K, saved as NAME/{Color,NormalGL,Roughness,Displacement,AmbientOcclusion}.jpg
MAPS = {
    "Diffuse": "Color",
    "nor_gl": "NormalGL",
    "Rough": "Roughness",
    "Displacement": "Displacement",
    "AO": "AmbientOcclusion",
}
SURFACES = """
    stadium_limestone_gravel_floor withered_grass farm_soil rough_wood castle_wall_varriation clay_roof_tiles_02
""".split()

# Poly Haven models at 1K
MODELS = ["rock_face_01", "rock_face_02", "rock_moss_set_01"]

# ambientCG at 1K
AMBIENTCG = """
    Ground062S Ground037 Ground003 Grass004 Rock022 Rock045 Bark012
    Foliage001 Foliage002 Foliage003 Foliage004 Foliage006 Foliage008 FlowerSet001
    LeafSet013 LeafSet014 LeafSet016 LeafSet019 LeafSet020 LeafSet024 LeafSet025 LeafSet026
""".split()


def read(url):
    request = urllib.request.Request(url, headers={"User-Agent": "cc0-scan-fetch"})
    with urllib.request.urlopen(request, timeout=300) as r:
        return r.read()


def save(entry, name):
    """Fetches one file of a Poly Haven listing, which gives an address and a checksum."""
    path = (WORK / name).resolve()
    if not path.is_relative_to(WORK):
        raise ValueError(f"{name} points outside {WORK}")
    if path.exists():
        return
    data = read(entry["url"])
    if hashlib.md5(data).hexdigest() != entry["md5"]:
        raise OSError(f"{name}: checksum differs")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def listing(name):
    return json.loads(read(f"https://api.polyhaven.com/files/{name}"))


def surface(name):
    if all((WORK / name / f"{to}.jpg").exists() for to in MAPS.values()):
        return
    files = listing(name)
    for kind, to in MAPS.items():
        if kind in files:
            save(files[kind]["1k"]["jpg"], f"{name}/{to}.jpg")


def model(name):
    files = listing(name)
    gltf = files["gltf"]["1k"]["gltf"]
    save(gltf, f"{name}/m.gltf")
    for path, entry in gltf["include"].items():
        save(entry, f"{name}/{path}")


def ambientcg(name):
    folder = WORK / name
    if folder.exists():
        return
    pack = zipfile.ZipFile(io.BytesIO(read(f"https://ambientcg.com/get?file={name}_1K-JPG.zip")))
    kinds = ("Color", "NormalGL", "Roughness", "Displacement", "AmbientOcclusion", "Opacity")
    maps = {k: pack.read(f"{name}_1K-JPG_{k}.jpg") for k in kinds if f"{name}_1K-JPG_{k}.jpg" in pack.namelist()}
    folder.mkdir(parents=True)
    for kind, data in maps.items():
        (folder / f"{kind}.jpg").write_bytes(data)


if __name__ == "__main__":
    WORK.mkdir(exist_ok=True)
    failed = 0
    with ThreadPoolExecutor(8) as pool:
        jobs = {(f, n): pool.submit(f, n) for f, names in ((surface, SURFACES), (model, MODELS), (ambientcg, AMBIENTCG)) for n in names}
        for (_, name), job in jobs.items():
            if e := job.exception():
                failed += 1
                print(f"{name}: {e}", file=sys.stderr)
    print(f"{sum(p.stat().st_size for p in WORK.rglob('*') if p.is_file()) / 1e6:.0f} MB in {WORK}")
    sys.exit(failed > 0)
