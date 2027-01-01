#!/usr/bin/env python3
"""Draws a scene library built for this computer, through the same calls the app makes. Needs a Vulkan driver (Mesa's software one will do).
usage: pictures.py libscene_x.so out.png [name=value ...]   e.g. hour=21 tilt=0.4,0 down=0.5,-0.8,0 touch=0.5,0.5,1 settings=1,0 quality=2 share=0.5 native=1 size=540x960 frames=30 extras=1 (1: rays, 2: GSR 2, 3: both, 16: baked light, 8: HDR, with headroom=2 or as much brighter as the screen can be, see adapter/abi.rs)
By hand: look=0.02,0.01 zoom=1.01 walk=0,1 in each of the frames. hold=10: then so many more in which all stands still. then=1: before these, the scene is made again with other extras, and has to look as if nothing had happened."""
import ctypes as C, sys
from PIL import Image

class Moves(C.Structure):  # controls/src/hands.rs
    _fields_ = [("on", C.c_uint32), ("held", C.c_uint32), ("run", C.c_uint32), ("pause", C.c_uint32), ("walk", C.c_float * 2), ("rise", C.c_float), ("look", C.c_float * 2), ("flick", C.c_float * 2), ("pan", C.c_float * 2), ("zoom", C.c_float), ("at", C.c_float * 2), ("tap", C.c_float * 3), ("fingers", C.c_float * 6)]
class Input(C.Structure):  # adapter/abi.rs
    _fields_ = [("dt", C.c_float), ("hour", C.c_float), ("page", C.c_float), ("tilt", C.c_float * 2), ("down", C.c_float * 3), ("touch", C.c_float * 3), ("settings", C.c_float * 16), ("extras", C.c_uint32), ("share", C.c_float), ("native", C.c_bool), ("headroom", C.c_float), ("moves", Moves)]
P, U, F, IN = C.c_void_p, C.c_uint32, C.c_float, C.POINTER(Input)
class Api(C.Structure):
    _fields_ = [("abi", U), ("open", C.CFUNCTYPE(P, C.c_char_p, C.c_char_p, U)), ("cover", C.CFUNCTYPE(None, P, P, U, U, C.POINTER(F), C.POINTER(C.c_uint8), U, U)), ("load", C.CFUNCTYPE(C.c_bool, P, U, IN)),
        ("attach", C.CFUNCTYPE(C.c_bool, P, P, U, U, F, U)), ("detach", C.CFUNCTYPE(None, P)), ("frame", C.CFUNCTYPE(U, P, IN)),
        ("picture", C.CFUNCTYPE(C.c_bool, P, IN, U, U, C.POINTER(C.c_uint8))), ("leave", C.CFUNCTYPE(None, P)), ("close", C.CFUNCTYPE(None, P))]

lib, out, *rest = sys.argv[1:]
o = dict(a.split("=", 1) for a in rest)
w, h = map(int, o.pop("size", "540x960").split("x"))
quality, frames, extras = int(o.pop("quality", 2)), int(o.pop("frames", 30)), int(o.pop("extras", 0))
hold, then = int(o.pop("hold", 0)), o.pop("then", None)
i = Input(dt=1 / 30, hour=12, page=0.5, down=(0, -1, 0), extras=extras, share=1, headroom=1, moves=Moves(zoom=1, at=(0.5, 0.5)))
i.native = o.pop("native", "0") == "1"
for k, v in o.items():
    v = [float(x) for x in v.split(",")]
    if k in ("dt", "hour", "page", "share", "headroom"): setattr(i, k, v[0])
    elif k in ("look", "zoom", "walk"): i.moves.on = 1; setattr(i.moves, k, v[0] if k == "zoom" else tuple(v))
    else: getattr(i, k)[:len(v)] = v
so = C.CDLL(lib); so.scene_api.restype = C.POINTER(Api); api = so.scene_api().contents
assert api.abi == 9, api.abi
def begin():
    s = api.open(None, None, i.extras); assert s, "no graphics device"
    assert api.load(s, quality, i) and api.attach(s, None, w, h, w / 411, quality)
    return s
s = begin()
assert all(api.frame(s, i) == 0 for _ in range(frames))
if hold or then: i.moves = Moves(on=i.moves.on, pause=1, zoom=1, at=(0.5, 0.5))
if then:
    i.extras = int(then); assert api.frame(s, i) == 3, "it is not made again"
    api.detach(s); api.leave(s); api.close(s)
    dt, i.dt = i.dt, 0
    s = begin(); assert api.frame(s, i) == 0
    i.dt = dt
assert all(api.frame(s, i) == 0 for _ in range(hold))
px = (C.c_uint8 * (w * h * 4))()
assert api.picture(s, i, w, h, px)
api.detach(s); api.close(s)
Image.frombytes("RGBA", (w, h), bytes(px)).convert("RGB").save(out)
