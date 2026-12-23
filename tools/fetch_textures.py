#!/usr/bin/env python3
"""Downloads Gravesleep's photo textures (Poly Haven, CC0) into textures/<name>/{color,normal,arm,height}.jpg.

This repo holds code and text only, so the pictures are fetched, not kept. Run once from the repo's folder:
    python3 tools/fetch_textures.py        (2k)
    python3 tools/fetch_textures.py 1k     (small laptops)
"""
import json, os, sys, urllib.request
from concurrent.futures import ThreadPoolExecutor

RES = sys.argv[1] if len(sys.argv) > 1 else "2k"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "textures")
SLOTS = {
    "stone": "castle_wall_slates", "ashlar": "stone_wall_05", "rubble": "mossy_stone_wall", "thatch": "thatch_roof_angled",
    "slate": "roof_slates_03", "daub": "patterned_clay_plaster", "door": "medieval_wood", "timber": "dark_wooden_planks",
    "planks": "old_planks_02", "bark": "jolcham_oak_bark_01", "flags": "stone_pathway", "sacking": "hessian_230",
    "grass": "sparse_grass", "dry_grass": "withered_grass", "mud": "brown_mud_03", "field": "farm_soil",
    "leaves": "forest_leaves_02", "rock": "rock_face_03", "snow": "snow_02",
}
MAPS = {"color": "Diffuse", "normal": "nor_gl", "arm": "arm", "height": "Displacement"}


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": "gravesleep-fetch/1.0"})
    return urllib.request.urlopen(req, timeout=120).read()


def one(item):
    slot, asset = item
    files = json.loads(get("https://api.polyhaven.com/files/" + asset))
    out = os.path.join(ROOT, slot)
    os.makedirs(out, exist_ok=True)
    for name, key in MAPS.items():
        path = os.path.join(out, name + ".jpg")
        if os.path.exists(path) or key not in files:
            continue
        data = get(files[key][RES]["jpg"]["url"])
        with open(path + ".part", "wb") as f:
            f.write(data)
        os.replace(path + ".part", path)
    return slot


with ThreadPoolExecutor(4) as pool:
    for done in pool.map(one, SLOTS.items()):
        print("have", done)
