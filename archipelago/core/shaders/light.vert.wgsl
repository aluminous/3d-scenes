struct GlobalsB {
    uSq: array<vec4<f32>, 5>,
    uSr: array<vec4<f32>, 5>,
    uSl: array<vec4<f32>, 5>,
    uMa: vec4<f32>,
    uMb: vec4<f32>,
    uLh: array<vec4<f32>, 8>,
    uB: vec4<f32>,
    uK: array<vec4<f32>, 6>,
    uKd: array<vec4<f32>, 6>,
    uCam: vec3<f32>,
    uZ: f32,
    uR: vec3<f32>,
    uN: i32,
    uU: vec3<f32>,
    uS: i32,
    uF: vec3<f32>,
    uT: f32,
    uL: vec3<f32>,
    uCover: f32,
    uSunD: vec3<f32>,
    uDay: f32,
    uSun: vec3<f32>,
    uNight: f32,
    uLit: vec3<f32>,
    uFrame: f32,
    uShade: vec3<f32>,
    uGlow: f32,
    uBase: vec3<f32>,
    uLamp: f32,
    uHaze: vec3<f32>,
    uLate: f32,
    uZen: vec3<f32>,
    uSquall: f32,
    uHor: vec3<f32>,
    uFlash: f32,
    uMoon: vec3<f32>,
    uSid: f32,
    pCam: vec3<f32>,
    uDark: f32,
    pR: vec3<f32>,
    uLy: i32,
    pU: vec3<f32>,
    uReset: f32,
    pF: vec3<f32>,
    uBrush: f32,
    uTan: vec2<f32>,
    uRes: vec2<f32>,
    uW1_: vec2<f32>,
    uW2_: vec2<f32>,
    uShC: vec2<f32>,
    uJit: vec2<f32>,
    uLow: vec2<f32>,
    pTan: vec2<f32>,
    uMove: vec2<f32>,
    uCan: vec2<f32>,
}

struct VertexOutput {
    @location(0) vPC: vec2<f32>,
    @location(1) vC: vec3<f32>,
    @location(2) vA: f32,
    @builtin(position) gl_Position: vec4<f32>,
}

const CB: f32 = 1.25f;
const CT: f32 = 4.75f;
const SHR: f32 = 24f;
const ZN: f32 = 0.2f;
const ZF: f32 = 95f;
const ZA: f32 = 1.0042193f;
const ZB: f32 = -0.40084386f;
const MG: vec3<f32> = vec3<f32>(0.7071f, -0.169f, -0.6866f);
const MC: vec3<f32> = vec3<f32>(-0.5432f, 0.481f, -0.688f);

@group(0) @binding(0)
var<uniform> global: GlobalsB;
@group(1) @binding(0)
var T_tT: texture_2d<f32>;
@group(1) @binding(1)
var S_tT: sampler;
@group(1) @binding(2)
var T_tN: texture_2d<f32>;
@group(1) @binding(3)
var S_tN: sampler;
@group(1) @binding(16)
var T_tC: texture_2d<f32>;
@group(1) @binding(17)
var S_tC: sampler;
@group(1) @binding(20)
var T_tE: texture_2d<f32>;
var<private> PS: f32 = 1f;
var<private> vPC: vec2<f32>;
var<private> aT_1: vec4<f32>;
var<private> vC: vec3<f32>;
var<private> vA: f32;
var<private> gl_Position: vec4<f32>;
var<private> gl_VertexIndex_1: u32;

fn H(p: vec2<f32>, lod: f32) -> f32 {
    var p_1: vec2<f32>;
    var lod_1: f32;
    var h: f32;
    var a: vec4<f32>;
    var b: vec4<f32>;
    var k: f32;

    p_1 = p;
    lod_1 = lod;
    let _e8 = p_1;
    let _e12 = lod_1;
    let _e13 = textureSampleLevel(T_tT, S_tT, (_e8 / vec2(56f)), _e12);
    h = _e13.x;
    let _e16 = h;
    if (_e16 < -0.031f) {
        let _e19 = h;
        return _e19;
    }
    let _e20 = p_1;
    let _e25 = lod_1;
    let _e29 = textureSampleLevel(T_tN, S_tN, (_e20 / vec2(1.9f)), max(0f, (_e25 - 1f)));
    a = _e29;
    let _e31 = p_1;
    let _e36 = lod_1;
    let _e39 = textureSampleLevel(T_tN, S_tN, (_e31.yx / vec2(0.53f)), (_e36 + 0.5f));
    b = _e39;
    let _e43 = h;
    k = smoothstep(-0.03f, -0.001f, _e43);
    let _e46 = h;
    let _e49 = h;
    let _e52 = a;
    h = (_e46 + ((smoothstep(0.03f, 0.22f, _e49) * (0.1f - abs((_e52.w - 0.5f)))) * 0.12f));
    let _e62 = h;
    let _e63 = k;
    let _e64 = a;
    let _e70 = b;
    let _e81 = h;
    let _e83 = a;
    let _e89 = b;
    return ((_e62 + (_e63 * (((_e64.x - 0.5f) * 0.0055f) + ((_e70.x - 0.5f) * 0.0026f)))) + (smoothstep(0.02f, 0.2f, _e81) * (((_e83.z - 0.6f) * 0.05f) + ((_e89.z - 0.6f) * 0.022f))));
}

fn hs(n: f32) -> f32 {
    var n_1: f32;

    n_1 = n;
    let _e2 = n_1;
    return fract((sin((_e2 * 12.9898f)) * 43758.547f));
}

fn awake(id: f32) -> f32 {
    var id_1: f32;

    id_1 = id;
    let _e8 = global.uNight;
    let _e12 = id_1;
    let _e15 = hs((_e12 + 11f));
    let _e21 = id_1;
    let _e24 = hs((_e21 + 4f));
    let _e25 = global.uLate;
    return (smoothstep(0f, 0.1f, ((_e8 - 0.18f) - (0.55f * _e15))) * smoothstep(-0.03f, 0.03f, (_e24 - (_e25 * 0.62f))));
}

fn main_1() {
    var b_1: vec2<f32>;
    var kind: f32;
    var hue: f32;
    var id_2: f32;
    var rr: f32;
    var local: f32;
    var local_1: f32;
    var wp: vec3<f32>;
    var d: vec3<f32>;
    var z: f32;
    var t: f32;
    var n_2: vec2<f32>;
    var local_2: f32;
    var local_3: f32;
    var on: f32;
    var u: vec2<f32>;
    var g: f32;
    var vis: f32;
    var k_1: f32;
    var mn: f32;
    var local_4: f32;
    var local_5: f32;
    var R: f32;
    var ps: f32;
    var a_1: f32;
    var bd: vec2<f32>;
    var tc: vec2<f32>;
    var local_6: vec3<f32>;
    var local_7: vec3<f32>;
    var local_8: vec3<f32>;

    let _e25 = aT_1;
    let _e28 = global.uCam;
    let _e30 = aT_1;
    b_1 = (_e25.xy + (56f * floor((((_e28.xz - _e30.xy) / vec2(56f)) + vec2(0.5f)))));
    let _e43 = aT_1;
    kind = floor(_e43.w);
    let _e47 = aT_1;
    hue = fract(_e47.w);
    let _e51 = aT_1;
    let _e55 = aT_1;
    id_2 = ((_e51.x * 91.7f) + (_e55.y * 37.3f));
    let _e61 = id_2;
    let _e64 = hs((_e61 + 7f));
    rr = _e64;
    PS = 1f;
    gl_Position = vec4<f32>(2f, 2f, 0f, 1f);
    vA = 0f;
    vC = vec3(0f);
    let _e76 = b_1;
    let _e78 = b_1;
    let _e80 = H(_e78, 1f);
    let _e83 = kind;
    if (_e83 > 5.5f) {
        local_1 = 0.012f;
    } else {
        let _e87 = kind;
        if (_e87 > 4.5f) {
            local = 0.097f;
        } else {
            local = 0.016f;
        }
        let _e93 = local;
        local_1 = _e93;
    }
    let _e95 = local_1;
    let _e97 = b_1;
    wp = vec3<f32>(_e76.x, (max(_e80, 0f) + _e95), _e97.y);
    let _e101 = wp;
    let _e102 = global.uCam;
    d = (_e101 - _e102);
    let _e105 = d;
    let _e106 = global.uF;
    z = dot(_e105, _e106);
    let _e109 = d;
    t = length(_e109);
    let _e112 = z;
    if (_e112 < 0.3f) {
        return;
    }
    let _e115 = d;
    let _e116 = global.uR;
    let _e118 = d;
    let _e119 = global.uU;
    let _e122 = global.uTan;
    let _e124 = z;
    n_2 = ((vec2<f32>(dot(_e115, _e116), dot(_e118, _e119)) / _e122) / vec2(_e124));
    let _e128 = n_2;
    if any((abs(_e128) > vec2(1.05f))) {
        return;
    }
    let _e134 = kind;
    if (_e134 > 5.5f) {
        let _e139 = global.uNight;
        let _e143 = rr;
        local_3 = smoothstep(0f, 0.12f, ((_e139 - 0.1f) - (0.25f * _e143)));
    } else {
        let _e147 = kind;
        if (_e147 > 4.5f) {
            let _e152 = global.uNight;
            local_2 = smoothstep(0.05f, 0.3f, _e152);
        } else {
            let _e154 = id_2;
            let _e155 = awake(_e154);
            local_2 = _e155;
        }
        let _e157 = local_2;
        local_3 = _e157;
    }
    let _e159 = local_3;
    on = _e159;
    let _e161 = on;
    if (_e161 < 0.01f) {
        return;
    }
    let _e164 = n_2;
    u = ((_e164 * 0.5f) + vec2(0.5f));
    let _e171 = u;
    let _e172 = global.uRes;
    let _e176 = textureLoad(T_tE, vec2<i32>((_e171 * _e172)), 0i);
    g = abs(_e176.w);
    let _e180 = t;
    let _e184 = t;
    let _e187 = t;
    let _e191 = t;
    let _e194 = g;
    let _e197 = u;
    let _e199 = textureSampleLevel(T_tC, S_tC, _e197, 0f);
    vis = (smoothstep(((_e180 - 0.13f) - (0.012f * _e184)), ((_e187 - 0.05f) - (0.006f * _e191)), _e194) * (1f - _e199.w));
    let _e204 = vis;
    if (_e204 < 0.01f) {
        return;
    }
    let _e207 = global.uCan;
    let _e211 = global.uTan;
    let _e214 = z;
    k_1 = (((_e207.y * 0.5f) / _e211.y) / _e214);
    let _e218 = global.uCan;
    mn = max(1f, (_e218.y / 800f));
    let _e224 = kind;
    if (_e224 > 5.5f) {
        local_5 = 0.03f;
    } else {
        let _e228 = kind;
        if (_e228 > 4.5f) {
            local_4 = 0.085f;
        } else {
            local_4 = 0.036f;
        }
        let _e234 = local_4;
        local_5 = _e234;
    }
    let _e236 = local_5;
    let _e239 = rr;
    let _e243 = k_1;
    R = ((_e236 * (0.75f + (0.6f * _e239))) * _e243);
    let _e246 = R;
    let _e250 = mn;
    ps = max((_e246 * 2f), (3.6f * _e250));
    let _e254 = ps;
    PS = min(_e254, 90f);
    let _e257 = on;
    let _e258 = vis;
    let _e261 = R;
    let _e265 = mn;
    let _e272 = t;
    let _e282 = global.uT;
    let _e285 = rr;
    let _e289 = id_2;
    vA = ((((_e257 * _e258) * pow(min(1f, ((_e261 * 2f) / (3.6f * _e265))), 0.8f)) * exp(-(pow((_e272 * 0.021f), 1.5f)))) * (1f + (0.1f * sin(((_e282 * (2f + (4f * _e285))) + _e289)))));
    let _e295 = kind;
    let _e298 = kind;
    if ((_e295 > 4.5f) && (_e298 < 5.5f)) {
        {
            let _e302 = global.uT;
            let _e305 = id_2;
            a_1 = ((_e302 * 0.62f) + _e305);
            let _e308 = a_1;
            let _e310 = a_1;
            bd = vec2<f32>(cos(_e308), sin(_e310));
            let _e314 = d;
            tc = normalize(-(_e314.xz));
            let _e319 = vA;
            let _e322 = bd;
            let _e323 = tc;
            vA = (_e319 * (0.75f + (2.6f * pow(abs(dot(_e322, _e323)), 50f))));
            vC = vec3<f32>(1f, 0.95f, 0.8f);
        }
    } else {
        let _e335 = kind;
        if (_e335 > 5.5f) {
            let _e346 = hue;
            local_8 = mix(vec3<f32>(1f, 0.66f, 0.3f), vec3<f32>(1f, 0.8f, 0.5f), vec3(_e346));
        } else {
            let _e349 = hue;
            if (_e349 < 0.62f) {
                let _e360 = rr;
                local_7 = mix(vec3<f32>(1f, 0.58f, 0.22f), vec3<f32>(1f, 0.72f, 0.36f), vec3(_e360));
            } else {
                let _e363 = hue;
                if (_e363 < 0.9f) {
                    local_6 = vec3<f32>(1f, 0.86f, 0.62f);
                } else {
                    local_6 = vec3<f32>(0.72f, 0.92f, 0.86f);
                }
                let _e375 = local_6;
                local_7 = _e375;
            }
            let _e377 = local_7;
            local_8 = _e377;
        }
        let _e379 = local_8;
        vC = _e379;
    }
    let _e380 = n_2;
    gl_Position = vec4<f32>(_e380.x, _e380.y, 0f, 1f);
    return;
}

fn main_2() {
    var c: i32;
    var local_9: f32;
    var local_10: f32;
    var q: vec2<f32>;

    main_1();
    let _e6 = gl_VertexIndex_1;
    c = i32(_e6);
    let _e9 = c;
    let _e12 = c;
    let _e16 = c;
    if (((_e9 == 1i) || (_e12 == 2i)) || (_e16 == 4i)) {
        local_9 = 1f;
    } else {
        local_9 = -1f;
    }
    let _e23 = local_9;
    let _e24 = c;
    let _e27 = c;
    let _e31 = c;
    if (((_e24 == 2i) || (_e27 == 4i)) || (_e31 == 5i)) {
        local_10 = 1f;
    } else {
        local_10 = -1f;
    }
    let _e38 = local_10;
    q = vec2<f32>(_e23, _e38);
    let _e41 = q;
    vPC = ((_e41 * 0.5f) + vec2(0.5f));
    let _e47 = gl_Position;
    let _e50 = gl_Position;
    if any((abs(_e47.xy) > vec2(_e50.w))) {
        q = vec2(0f);
    }
    let _e57 = gl_Position;
    let _e59 = q;
    let _e60 = PS;
    let _e64 = global.uCan;
    let _e66 = gl_Position;
    let _e69 = (_e57.xy + (((_e59 * max(_e60, 1f)) / _e64) * _e66.w));
    gl_Position.x = _e69.x;
    gl_Position.y = _e69.y;
    let _e75 = gl_Position;
    let _e77 = gl_Position;
    gl_Position.z = ((_e75.z + _e77.w) * 0.5f);
    return;
}

@vertex
fn main(@location(0) aT: vec4<f32>, @builtin(vertex_index) gl_VertexIndex: u32) -> VertexOutput {
    aT_1 = aT;
    gl_VertexIndex_1 = gl_VertexIndex;
    main_2();
    let _e5 = vPC;
    let _e7 = vC;
    let _e9 = vA;
    let _e11 = gl_Position;
    return VertexOutput(_e5, _e7, _e9, _e11);
}
