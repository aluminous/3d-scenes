#!/usr/bin/env python3
"""Draws a scene library built for this computer, through the same calls the app makes. Needs a Vulkan driver (Mesa's software one will do).
usage: pictures.py libscene_x.so out.png [name=value ...]   e.g. hour=21 tilt=0.4,0 down=0.5,-0.8,0 touch=0.5,0.5,1 settings=1,0 quality=2 size=540x960 frames=30 extras=1 (1: rays, 2: GSR 2, 3: both, see adapter/abi.rs)"""
import ctypes as C, sys
from PIL import Image

class Hand(C.Structure):  # adapter/abi.rs
    _fields_ = [("fingers", C.c_uint32), ("look", C.c_float * 2), ("pull", C.c_float * 2), ("spread", C.c_float), ("at", C.c_float * 2), ("back", C.c_float)]
class Input(C.Structure):
    _fields_ = [("dt", C.c_float), ("hour", C.c_float), ("page", C.c_float), ("tilt", C.c_float * 2), ("down", C.c_float * 3), ("touch", C.c_float * 3), ("hand", Hand), ("settings", C.c_float * 16), ("extras", C.c_uint32)]
P, U, F, IN = C.c_void_p, C.c_uint32, C.c_float, C.POINTER(Input)
class Api(C.Structure):
    _fields_ = [("abi", U), ("open", C.CFUNCTYPE(P, C.c_char_p, C.c_char_p, U)), ("cover", C.CFUNCTYPE(None, P, P, U, U, C.POINTER(F))), ("load", C.CFUNCTYPE(C.c_bool, P, U, IN)),
        ("attach", C.CFUNCTYPE(C.c_bool, P, P, U, U, F, U)), ("detach", C.CFUNCTYPE(None, P)), ("frame", C.CFUNCTYPE(U, P, IN)),
        ("picture", C.CFUNCTYPE(C.c_bool, P, IN, U, U, C.POINTER(C.c_uint8))), ("close", C.CFUNCTYPE(None, P))]

lib, out, *rest = sys.argv[1:]
o = dict(a.split("=", 1) for a in rest)
w, h = map(int, o.pop("size", "540x960").split("x"))
quality, frames, extras = int(o.pop("quality", 2)), int(o.pop("frames", 30)), int(o.pop("extras", 0))
i = Input(dt=1 / 30, hour=12, page=0.5, down=(0, -1, 0), hand=Hand(spread=1), extras=extras)
for k, v in o.items():
    v = [float(x) for x in v.split(",")]
    if k in ("dt", "hour", "page"): setattr(i, k, v[0])
    else: getattr(i, k)[:len(v)] = v
so = C.CDLL(lib); so.scene_api.restype = C.POINTER(Api); api = so.scene_api().contents
assert api.abi == 4, api.abi
s = api.open(None, None, extras); assert s, "no graphics device"
assert api.load(s, quality, i) and api.attach(s, None, w, h, w / 411, quality)
assert all(api.frame(s, i) == 0 for _ in range(frames))
px = (C.c_uint8 * (w * h * 4))()
assert api.picture(s, i, w, h, px)
api.detach(s); api.close(s)
Image.frombytes("RGBA", (w, h), bytes(px)).convert("RGB").save(out)
