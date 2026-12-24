#!/usr/bin/env python3
"""Generates core/shaders/*.wgsl and core/src/programs.rs from the shaders in the web page.

The page stays the single source of the shaders. Each program is respelled as Vulkan-style GLSL and translated
by naga (wgpu's own translator).  usage: shaders.py page.html path/to/naga path/to/halve
"""
import re, subprocess, os, sys, tempfile
page, NAGA, HALVE = sys.argv[1:4]
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'core')
s = open(page).read(); src = dict(re.findall(r'<script type="x-shader" id="([^"]+)">(.*?)</script>', s, re.S))
HEAD = '#version 450 core\n' + ''.join(f'#define {k} {v}.\n' for k, v in dict(TP=56, WP=38, N3=128, SHN=768, PN=1280).items())
TEX = ['tT', 'tN', 'tW', 'tW0', 'tS', 'tX', 'tL', 'tR', 'tC', 'tD', 'tE', 'tG', 'tH', 'tSh', 't3']
C = 's-com'; NC = 'uniform vec2 uCan;\n'
P = [  # name, fragment parts, vertex, defines, drawn straight to the screen?
 ('bake3', ['s-noise', 's-bake3'], 's-vs', '', 0), ('bake2', ['s-noise', 's-bake2'], 's-vs', '', 0), ('bakeW', ['s-noise', 's-bakeW'], 's-vs', '', 0),
 ('bakeT', ['s-noise', 's-bakeT'], 's-vs', '', 0), ('max', [C, 's-max'], 's-vs', '', 0), ('enc', [C, 's-enc'], 's-vs', '', 0), ('carve', [C, 's-carve'], 's-vs', '', 0),
 ('plant', [C, 's-noise', 's-terr', 's-plant'], 's-vs', '', 0), ('splat', ['s-splatf'], 's-splatv', '', 0), ('shadow', [C, 's-shadow'], 's-vs', '', 0), ('wx', [C, 's-wx'], 's-vs', '', 0),
 *[(f'cloud{n}', [C, 's-cloud'], 's-vs', f'#define STEPS {n}\n', 0) for n in (52, 64, 80, 110)],
 ('ground', [C, 's-terr', 's-ground'], 's-vs', '', 0), ('tree', [C, 's-terr', 's-treef'], 's-treev', '#define SHP false\n', 0), ('treeshade', [C, 's-terr', 's-treef'], 's-treev', '#define SHP true\n', 0),
 ('resolve', [C, 's-resolve'], 's-vs', '', 0),
 ('paint', [C, 's-paint'], 's-vs', NC, 1), ('light', [C, 's-lightf'], 's-lightv', '', 1), ('beam', [C, 's-beamf'], 's-beamv', '', 1), ('bolt', [C, 's-boltf'], 's-boltv', '', 1), ('bird', [C, 's-birdf'], 's-birdv', NC, 1)]

# What the heaviest shaders may keep in half precision, on chips that can: colours, shades, densities and weights. Never places, distances or times.
# function: its variables, by the name in the WGSL or without the number that naga adds. `*`: variables of the whole shader.
CLOUD = ['*:gT,gH,gR,gP,gW', 'fieldW:w,h,hh,d,n,am,cr,m', 'cloudOD:b,e', 'cloudSh:e',
         'main_1:ph,mu,T,d_1,c_1,a_1,a_2,cr,here,h,den,f1_,f2_,fu,od,s_2,s_3,up,L,lt,sd,bl,q_3,q_4,thin,fog,fx,fine,sheet,reach,hem,mb,mist,al,sh,core,w_2,rb,f']
BLEND = 'w0_,w1_,w2_,w3_,w,g,old,cur,ws,d'
HALF = {**{f'cloud{n}': CLOUD for n in (52, 64, 80, 110)}, 'paint': ['spoke:mid,c,s,w', 'main_1:mid,a,b,c,last,m,s,av,n'], 'resolve': ['clouds:' + BLEND, 'ground:' + BLEND.replace('_', '_1'), 'main_1:x'],
 'ground': ['lin:c', 'leafAmb:a', 'aerial:c,f', 'landUse:m,sl,a,b,T,v,dry,flat,farm,ham,f,pn,path', 'H:a,b', 'sky:c,cc,ci,g', 'cirrus:life,f,st,body,hd,f1_,f2_,f3_,A,B,L,R,S', 'cloudSh:e',
  'main_1:col,a_8,a_9,n1_1,n2_1,n3_1,amb,sh,cs,is,wet,m_3,m_4,sl,tree,cav,lush,U,rv,crop,hedge,plot,tf,th,step_,fl,sand,nl,riv,rap,run,rc,gust,lane,ruf,up,c1_,c2_,see,bs,coral,halo,grass,bv,cv,e_5,'
  'local_2,local_3,local_4,local_5,local_6,local_7,local_8,local_9,off,g0_,g1_,toSun,sgn,sw,a0_1,b0_,hw,hx,rel,calm,far,crest,surf,swash,f_3,seg,fw,en,lace,roll,net,fr,cl_1,rs,cov,wide,lit,mg,s1_,s2_,wdt,cap,foam,br,g_5,ex']}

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

out = os.path.join(ROOT, 'shaders'); [os.remove(os.path.join(out, f)) for f in os.listdir(out)]; rows = ''
tmp = tempfile.mkdtemp()
for name, fs, v, df, screen in P:
    loc = {}; used = {}; points = v in ('s-splatv', 's-lightv')
    vs = ('' if v == 's-vs' else src[C] + '\n' + (src['s-terr'] if re.search(r's-(tree|light|beam)v', v) else '')) + src[v]
    for k, (stage, body) in enumerate((('vert', vs), ('frag', '\n'.join(src[x] for x in fs)))):
        defs = '' if df == NC else df; h, t = conv(name, body, stage, loc, screen, points)
        f = f'{tmp}/{name}.{stage}'; w = f'{out}/{name}.{stage}.wgsl'; open(f, 'w').write(h + defs + t)
        r = subprocess.run([NAGA, '--compact', '--input-kind', 'glsl', '--shader-stage', stage, f, w], capture_output=True, text=True)
        if r.returncode: sys.exit(f'{name}.{stage}:\n' + r.stderr[:1500])
        wg = open(w).read()
        for g, b in {(int(a), int(c)) for a, c in re.findall(r'@group\((\d+)\) @binding\((\d+)\)', wg)}:
            if g == 1: used[b // 2] = used.get(b // 2, 0) | 1 << k
    half = 'None'
    if name in HALF:
        r = subprocess.run([HALVE, f'{out}/{name}.frag.wgsl', f'{out}/{name}.half.wgsl', *HALF[name]], capture_output=True, text=True); print(r.stderr.strip().replace(out + '/', '')); half = f'Some(include_str!("../shaders/{name}.half.wgsl"))'
        if r.returncode: sys.exit(1)
    rows += f'    Program {{ name: "{name}", vs: include_str!("../shaders/{name}.vert.wgsl"), fs: include_str!("../shaders/{name}.frag.wgsl"), #[cfg(feature = "half")] half: {half}, tex: &{sorted(used.items())} }},\n'
rs = '// Generated by tools/shaders.py from the web page. Do not edit.\n#![allow(non_snake_case, non_upper_case_globals)]\n\n'
for n, _, r, e in BL: rs += f'#[repr(C)]\n#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]\npub struct {n} {{\n{r}}} // {e} bytes\nconst _: () = assert!(core::mem::size_of::<{n}>() == {e});\n\n'
rs += '/// Texture slots, in binding order.\n' + ''.join(f'pub const {n}: usize = {i};\n' for i, n in enumerate(TEX)) + f'pub const TEXTURES: usize = {len(TEX)};\n\n'
rs += '/// half: the fragment shader for chips with half-precision numbers. tex: the slots it reads, and from which stages (1 vertex, 2 fragment, 3 both).\npub struct Program {\n    pub name: &\'static str,\n    pub vs: &\'static str,\n    pub fs: &\'static str,\n    #[cfg(feature = "half")]\n    pub half: Option<&\'static str>,\n    pub tex: &\'static [(usize, u8)],\n}\n\npub const PROGRAMS: &[Program] = &[\n' + rows + '];\n'
open(os.path.join(ROOT, 'src', 'programs.rs'), 'w').write(rs)
print(len(P), 'programs;', ', '.join(f'{n} {e} B' for n, _, _, e in BL))
