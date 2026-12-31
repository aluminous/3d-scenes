#!/usr/bin/env python3
"""Generates core/shaders/*.wgsl and core/src/programs.rs from core/glsl, the source of the shaders.

They are written for WebGL 2. Each program is respelled as Vulkan-style GLSL and translated by naga (wgpu's own translator).
usage: shaders.py path/to/naga
"""
import re, shutil, subprocess, os, sys, tempfile
NAGA = sys.argv[1]
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'core')
ORDER = 'full.vert noise bake3 bake2 bakeW wx bakeT common terrain max enc carve plant tree.vert tree.frag shadow ground cloud resolve paint splat.vert splat.frag light.vert light.frag beam.vert beam.frag bolt.vert bolt.frag bird.vert bird.frag windows'  # decides the order of the uniforms
src = {n: open(os.path.join(ROOT, 'glsl', n + '.glsl')).read() for n in ORDER.split()}
HEAD = '#version 450 core\n' + ''.join(f'#define {k} {v}.\n' for k, v in dict(TP=56, WP=38, N3=128, SHN=768, PN=1280).items())
TEX = ['tT', 'tN', 'tW', 'tW0', 'tS', 'tX', 'tL', 'tR', 'tC', 'tD', 'tE', 'tG', 'tH', 'tSh', 't3']
C = 'common'; NC = 'uniform vec2 uCan;\n'
P = [  # name, fragment parts, vertex, defines, drawn straight to the screen?
 ('bake3', ['noise', 'bake3'], 'full.vert', '', 0), ('bake2', ['noise', 'bake2'], 'full.vert', '', 0), ('bakeW', ['noise', 'bakeW'], 'full.vert', '', 0),
 ('bakeT', ['noise', 'bakeT'], 'full.vert', '', 0), ('max', [C, 'max'], 'full.vert', '', 0), ('enc', [C, 'enc'], 'full.vert', '', 0), ('carve', [C, 'carve'], 'full.vert', '', 0),
 ('plant', [C, 'noise', 'terrain', 'plant'], 'full.vert', '', 0), ('splat', ['splat.frag'], 'splat.vert', '', 0), ('shadow', [C, 'shadow'], 'full.vert', '', 0), ('wx', [C, 'wx'], 'full.vert', '', 0),
 *[(f'cloud{n}', [C, 'cloud'], 'full.vert', f'#define STEPS {n}\n', 0) for n in (52, 64, 80, 110)],
 ('ground', [C, 'terrain', 'ground'], 'full.vert', '', 0), ('tree', [C, 'terrain', 'tree.frag'], 'tree.vert', '#define SHP false\n', 0), ('treeshade', [C, 'terrain', 'tree.frag'], 'tree.vert', '#define SHP true\n', 0),
 ('resolve', [C, 'resolve'], 'full.vert', '', 0),
 ('paint', [C, 'paint'], 'full.vert', NC, 1), ('light', [C, 'light.frag'], 'light.vert', '', 1), ('beam', [C, 'beam.frag'], 'beam.vert', '', 1), ('bolt', [C, 'bolt.frag'], 'bolt.vert', '', 1), ('bird', [C, 'bird.frag'], 'bird.vert', NC, 1)]

# ---- uniform blocks (std140), shared by every program
PER_DRAW = ['uOff', 'uRng', 'uCnt', 'uSeg']; ISLANDS = ['uI', 'uJ']; U = {}
for b in src.values():
    for m in re.finditer(r'\buniform\s+(?:highp\s+)?(\w+)\s+([^;]+);', b):
        if m[1].startswith('sampler'): continue
        for n in m[2].split(','):
            z = re.match(r'\s*(\w+)(?:\[(\d+)\])?', n); U[z[1]] = (m[1], int(z[2] or 0))
SIZE = dict(float=4, int=4, vec2=8, vec3=12, vec4=16); RS = dict(float='f32', int='i32', vec2='[f32; 2]', vec3='[f32; 3]', vec4='[f32; 4]')
def block(names):
    v3 = [n for n in names if U[n][0] == 'vec3']; f = [n for n in names if U[n][0] in ('float', 'int')]; order = []
    order += [n for n in names if U[n][0] == 'vec4']
    for n in v3: order.append(n); order += [f.pop(0)] if f else []
    order += [n for n in names if U[n][0] == 'vec2'] + f; off = 0; gl = ''; rs = ''; pad = 0
    for n in order:
        t, c = U[n]; al = 16 if t in ('vec3', 'vec4') or c else SIZE[t]; o = (off + al - 1) // al * al
        if o > off: rs += f'    pub _p{pad}: [f32; {(o - off) // 4}],\n'; pad += 1
        gl += f'{t} {n}{f"[{c}]" if c else ""}; '; rs += f'    pub {n}: {f"[{RS[t]}; {c}]" if c else RS[t]},\n'; off = o + SIZE[t] * max(c, 1)
    e = (off + 15) // 16 * 16
    if e > off: rs += f'    pub _p{pad}: [f32; {(e - off) // 4}],\n'; gl += ''.join(f'float _e{k}; ' for k in range((e - off) // 4))  # WebGL wants whole 16-byte rows
    return gl, rs, e
BL = [('Globals', *block([n for n in U if n not in PER_DRAW + ISLANDS])), ('PerDraw', *block(PER_DRAW)), ('Islands', *block(ISLANDS))]
UBO = ''.join(f'layout(set=0,binding={i}) uniform {n}B {{ {gl}}};\n' for i, (n, gl, _, _) in enumerate(BL))

def spell(t):
    def arr(m):  # 'T a[N]=..., b=...;' -> 'T[N] a=...; T b=...;'
        parts, d, cur = [], 0, ''
        for ch in m[2]:
            d += (ch in '([') - (ch in ')]')
            if ch == ',' and d == 0: parts.append(cur); cur = ''
            else: cur += ch
        out = ''
        for q in parts + [cur]:
            z = re.match(r'\s*(\w+)\[(\w+)\](.*)', q, re.S); out += f'{m[1]}[{z[2]}] {z[1]}{z[3]}; ' if z else f'{m[1]} {q.strip()}; '
        return out
    t = re.sub(r'(?<![\w(,])(float|int|vec[234])\s+((?:\w+(?:=[^;,]+)?,\s*)*\w+\[\w+\][^;]*);', arr, t)
    t = re.sub(r'\+2048\)%2048', '+2048)%ivec2(2048)', t)
    return t.replace('gl_VertexID', 'int(gl_VertexIndex)').replace('gl_InstanceID', 'int(gl_InstanceIndex)')

def conv(name, t, stage, loc, screen, points):
    t = re.sub(r'\buniform\s+[^;]+;', '', t); t = re.sub(r'precision [^;]+;', '', t); extra = ''
    if points:  # wgpu has no sized points: each becomes a small square, a strip of four corners per instance
        if stage == 'vert': t = t.replace('gl_PointSize', 'PS'); extra = 'float PS=1.; out vec2 vPC;\n'
        else: t = t.replace('gl_PointCoord', 'vPC'); extra = 'in vec2 vPC;\n'
    if stage == 'vert':
        t = re.sub(r'void main\(\)', 'void main_()', t) + '\nvoid main(){ main_();\n'
        if points: t += ('  int c=int(gl_VertexIndex); vec2 q=vec2(c&1,c>>1)*2.-1.; vPC=q*.5+.5; if(any(greaterThan(abs(gl_Position.xy),vec2(gl_Position.w)))) q=vec2(0);\n'
            f'  gl_Position.xy+=q*max(PS,1.)/{"uCan" if screen else "vec2(2048)"}*gl_Position.w;\n')
        t += ('' if screen else '  gl_Position.y=-gl_Position.y;  // keep rows in the order the shaders expect\n') + '  gl_Position.z=(gl_Position.z+gl_Position.w)*.5; }\n'
        if points: t = t.replace('gl_VertexID', 'gl_VertexIndex')
    elif screen: t = t.replace('gl_FragCoord', 'FC()'); extra += 'vec4 FC(){ return vec4(gl_FragCoord.x,uCan.y-gl_FragCoord.y,gl_FragCoord.zw); }\n'
    t = spell(extra + t)
    def io(m):
        q, flat, d, ty = m[1], m[2] or '', m[3], m[4]; out = ''
        for n in (n.strip() for n in m[5].split(',')):
            if stage == 'vert' and d == 'in': l = 0
            elif stage == 'frag' and d == 'out': l = int(q) if q else 0
            else: l = loc.setdefault(n, len(loc))
            out += f'layout(location={l}) {flat}{d} {ty} {n};'
        return out
    t = re.sub(r'(?:layout\(location\s*=\s*(\d+)\)\s*)?(?<![\w(,] )(?<![(,\w])(flat\s+)?\b(in|out)\s+(?:highp\s+)?(\w+)\s+([\w, ]+);', io, t)
    tex = ''.join(f'layout(set=1,binding={2*i}) uniform texture{"3D" if n == "t3" else "2D"} T_{n}; layout(set=1,binding={2*i+1}) uniform sampler S_{n};\n#define {n} sampler{"3D" if n == "t3" else "2D"}(T_{n},S_{n})\n' for i, n in enumerate(TEX))
    return HEAD, UBO + tex + t

tmp = tempfile.mkdtemp(); out = os.path.join(tmp, 'shaders'); os.mkdir(out); rows = ''  # the old ones stay until all the new ones are there
for name, fs, v, df, screen in P:
    loc = {}; used = {}; points = v in ('splat.vert', 'light.vert')
    vs = ('' if v == 'full.vert' else src[C] + '\n' + (src['terrain'] if v in ('tree.vert', 'light.vert', 'beam.vert') else '') + (src['windows'] if v in ('tree.vert', 'light.vert') else '')) + src[v]
    for k, (stage, body) in enumerate((('vert', vs), ('frag', '\n'.join(src[x] for x in fs)))):
        defs = '' if df == NC else df; h, t = conv(name, body, stage, loc, screen, points)
        f = f'{tmp}/{name}.{stage}'; w = f'{out}/{name}.{stage}.wgsl'; open(f, 'w').write(h + defs + t)
        r = subprocess.run([NAGA, '--compact', '--input-kind', 'glsl', '--shader-stage', stage, f, w], capture_output=True, text=True)
        if r.returncode: sys.exit(f'{name}.{stage}:\n' + r.stderr[:1500])
        wg = open(w).read()
        for g, b in {(int(a), int(c)) for a, c in re.findall(r'@group\((\d+)\) @binding\((\d+)\)', wg)}:
            if g == 1: used[b // 2] = used.get(b // 2, 0) | 1 << k
    rows += f'    Program {{ name: "{name}", vs: include_str!("../shaders/{name}.vert.wgsl"), fs: include_str!("../shaders/{name}.frag.wgsl"), tex: &{sorted(used.items())} }},\n'
rs = '// Generated by tools/shaders.py from core/glsl. Do not edit.\n#![allow(non_snake_case, non_upper_case_globals)]\n\n'
for n, _, r, e in BL: rs += f'#[repr(C)]\n#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]\npub struct {n} {{\n{r}}} // {e} bytes\nconst _: () = assert!(core::mem::size_of::<{n}>() == {e});\n\n'
def fnv(data):
    h = 0xcbf29ce484222325
    for b in data: h = (h ^ b) * 0x100000001b3 % 2 ** 64
    return h
made_from = [os.path.abspath(__file__)] + sorted(os.path.join(ROOT, 'glsl', f) for f in os.listdir(os.path.join(ROOT, 'glsl')))
rs += f'/// Tells whether the sources have changed since: see the test in lib.rs.\n#[cfg(test)]\npub const MADE_FROM: u64 = {fnv(b"".join(open(f, "rb").read().replace(bytes([13]), b"") for f in made_from)):#018x};\n\n'
rs += '/// Texture slots, in binding order.\n' + ''.join(f'pub const {n}: usize = {i};\n' for i, n in enumerate(TEX)) + f'pub const TEXTURES: usize = {len(TEX)};\n\n'
rs += '/// tex: the slots it reads, and from which stages (1 vertex, 2 fragment, 3 both).\npub struct Program {\n    pub name: &\'static str,\n    pub vs: &\'static str,\n    pub fs: &\'static str,\n    pub tex: &\'static [(usize, u8)],\n}\n\npub const PROGRAMS: &[Program] = &[\n' + rows + '];\n'
shaders = os.path.join(ROOT, 'shaders')
for f in os.listdir(shaders): os.remove(os.path.join(shaders, f))
for f in os.listdir(out): shutil.copy(os.path.join(out, f), shaders)
open(os.path.join(ROOT, 'src', 'programs.rs'), 'w').write(rs); shutil.rmtree(tmp)
print(len(P), 'programs;', ', '.join(f'{n} {e} B' for n, _, _, e in BL))
