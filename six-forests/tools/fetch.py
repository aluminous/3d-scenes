"""Downloads the scans that the other tools read into tools/work/. All of them are CC0; see ../assets/CREDITS.txt.

Files that are already there are kept, so it can be run again after a dropped connection.
"""

import hashlib
import io
import json
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

WORK = Path(__file__).resolve().parent / "work"

# Poly Haven surfaces at 1K, saved as NAME_d (colour), _n (normal), _r (roughness), _h (height), _a (occlusion)
MAPS = {"Diffuse": "d", "nor_gl": "n", "Rough": "r", "Displacement": "h", "AO": "a"}
SURFACES = """
    metasequoia_bark pine_bark sakura_bark bark_willow_02 tree_bark_03 bark_brown_01 chinese_hackberry_bark
    japanese_sycamore rough_wood
    leaves_forest_ground leafy_grass forest_leaves_02 rock_face_03 rocky_trail forest_leaves_04
""".split()

# Poly Haven models. The rocks share one sheet of texture and use a third of it each, so that one is fetched at 4K.
MODELS = {
    "rock_moss_set_01": "4k",
    "namaqualand_boulder_05": "1k",
    "tree_stump_01": "1k",
    "dead_tree_trunk": "1k",
    "fern_02": "1k",
    "fir_sapling": "1k",
}

# ambientCG, 1K
AMBIENTCG = ["Bark004"] + [
    f"LeafSet{n:03}" for n in (1, 2, 4, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 18, 19, 21, 23, 24, 28, 30)
]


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
    files = listing(name)
    for kind, letter in MAPS.items():
        save(files[kind]["1k"]["jpg"], f"{name}_{letter}.jpg")


def model(name):
    files = listing(name)
    gltf = files["gltf"][MODELS[name]]["gltf"]
    save(gltf, f"{name}/m.gltf")
    for path, entry in gltf["include"].items():
        save(entry, f"{name}/{path}")
    if name == "fern_02":  # the glTF leaves out its cut-out
        save(files["Alpha"]["1k"]["png"], f"{name}/alpha.png")


def ambientcg(name):
    folder = WORK / name
    if folder.exists():
        return
    pack = zipfile.ZipFile(io.BytesIO(read(f"https://ambientcg.com/get?file={name}_1K-JPG.zip")))
    maps = {k: pack.read(f"{name}_1K-JPG_{k}.jpg") for k in kinds(name)}
    folder.mkdir(parents=True)
    for kind, data in maps.items():
        (folder / f"{kind}.jpg").write_bytes(data)


def kinds(name):
    return ("Color", "NormalGL", "Opacity") if name.startswith("Leaf") else ("Color", "NormalGL", "Roughness", "Displacement")


if __name__ == "__main__":
    WORK.mkdir(exist_ok=True)
    with ThreadPoolExecutor(8) as pool:
        jobs = [pool.submit(f, n) for f, names in ((surface, SURFACES), (model, MODELS), (ambientcg, AMBIENTCG)) for n in names]
        for job in jobs:
            job.result()
    print(f"{sum(p.stat().st_size for p in WORK.rglob('*') if p.is_file()) / 1e6:.0f} MB in {WORK}")
