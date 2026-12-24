enable f16;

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
    uKeep: f32,
    uTan: vec2<f32>,
    uRes: vec2<f32>,
    uW1_: vec2<f32>,
    uW2_: vec2<f32>,
    uShC: vec2<f32>,
    uJit: vec2<f32>,
    uLow: vec2<f32>,
    pTan: vec2<f32>,
    uJitC: vec2<f32>,
    uMove: vec2<f32>,
    uCan: vec2<f32>,
    uBrush: f32,
    _e0_: f32,
}

struct FragmentOutput {
    @location(0) o: vec4<f32>,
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
@group(1) @binding(2)
var T_tN: texture_2d<f32>;
@group(1) @binding(3)
var S_tN: sampler;
@group(1) @binding(22)
var T_tG: texture_2d<f32>;
@group(1) @binding(23)
var S_tG: sampler;
var<private> gl_FragCoord_1_: vec4<f32>;
var<private> o: vec4<f32>;

fn FC() -> vec4<f32> {
    let _e3_ = gl_FragCoord_1_;
    let _e5_ = global.uCan;
    let _e7_ = gl_FragCoord_1_;
    let _e10_ = gl_FragCoord_1_;
    let _e11_ = _e10_.zw;
    return vec4<f32>(_e3_.x, (_e5_.y - _e7_.y), _e11_.x, _e11_.y);
}

fn sat(x: f32) -> f32 {
    var x_1_: f32;

    x_1_ = x;
    let _e2_ = x_1_;
    return clamp(_e2_, 0f, 1f);
}

fn ray(uv: vec2<f32>) -> vec3<f32> {
    var uv_1_: vec2<f32>;
    var n: vec2<f32>;

    uv_1_ = uv;
    let _e10_1 = uv_1_;
    let _e16_ = global.uTan;
    n = (((_e10_1 * 2f) - vec2(1f)) * _e16_);
    let _e19_ = global.uF;
    let _e20_ = n;
    let _e22_ = global.uR;
    let _e25_ = n;
    let _e27_ = global.uU;
    return normalize(((_e19_ + (_e20_.x * _e22_)) + (_e25_.y * _e27_)));
}

fn ign(p: vec2<f32>) -> f32 {
    var p_1_: vec2<f32>;

    p_1_ = p;
    let _e3_1 = p_1_;
    return fract((52.982918f * fract(dot(_e3_1, vec2<f32>(0.06711056f, 0.00583715f)))));
}

fn rotS(v: vec3<f32>) -> vec3<f32> {
    var v_1_: vec3<f32>;
    var P: vec3<f32> = vec3<f32>(0f, 0.2425f, 0.9701f);
    var c: f32;
    var s: f32;

    v_1_ = v;
    let _e9_ = global.uSid;
    c = cos(_e9_);
    let _e12_ = global.uSid;
    s = sin(_e12_);
    let _e15_ = v_1_;
    let _e16_1 = c;
    let _e18_ = P;
    let _e19_1 = v_1_;
    let _e21_ = s;
    let _e24_ = P;
    let _e25_1 = P;
    let _e26_ = v_1_;
    let _e30_ = c;
    return (((_e15_ * _e16_1) - (cross(_e18_, _e19_1) * _e21_)) + ((_e24_ * dot(_e25_1, _e26_)) * (1f - _e30_)));
}

fn galaxy(d: vec3<f32>) -> vec3<f32> {
    var d_1_: vec3<f32>;
    var G: vec3<f32> = vec3<f32>(0.7071102f, -0.16900244f, -0.68661f);
    var C: vec3<f32>;
    var E: vec3<f32>;
    var b: f32;
    var l: f32;
    var heart: f32;
    var q: vec2<f32>;
    var n1_: f32;
    var n2_: f32;
    var n3_: f32;
    var bb: f32;
    var w: f32;
    var band: f32;
    var glow: f32;
    var lane: f32;
    var dust: f32;

    d_1_ = d;
    let _e10_2 = G;
    let _e11_1 = G;
    C = normalize((MC - (_e10_2 * dot(MC, _e11_1))));
    let _e17_ = G;
    let _e18_1 = C;
    E = cross(_e17_, _e18_1);
    let _e21_1 = d_1_;
    let _e22_1 = G;
    b = asin(clamp(dot(_e21_1, _e22_1), -1f, 1f));
    let _e29_ = d_1_;
    let _e30_1 = E;
    let _e32_ = d_1_;
    let _e33_ = C;
    l = atan2(dot(_e29_, _e30_1), dot(_e32_, _e33_));
    let _e37_ = l;
    let _e39_ = l;
    heart = exp(((-(_e37_) * _e39_) * 1.3f));
    let _e45_ = l;
    let _e48_ = b;
    q = vec2<f32>((_e45_ / 6.28318f), (_e48_ * 0.32f));
    let _e53_ = q;
    let _e57_ = textureSampleLevel(T_tN, S_tN, (_e53_ * 2f), 0f);
    n1_ = _e57_.x;
    let _e60_ = q;
    let _e69_ = textureSampleLevel(T_tN, S_tN, ((_e60_ * vec2<f32>(5f, 5f)) + vec2(0.3f)), 0f);
    n2_ = _e69_.x;
    let _e72_ = q;
    let _e81_ = textureSampleLevel(T_tN, S_tN, ((_e72_ * vec2<f32>(9f, 9f)) + vec2(0.6f)), 0f);
    n3_ = _e81_.w;
    let _e84_ = b;
    let _e85_ = n1_;
    bb = (_e84_ + ((_e85_ - 0.5f) * 0.16f));
    let _e94_ = heart;
    w = mix(0.105f, 0.2f, _e94_);
    let _e97_ = bb;
    let _e99_ = bb;
    let _e101_ = w;
    let _e102_ = w;
    band = exp(((-(_e97_) * _e99_) / (_e101_ * _e102_)));
    let _e107_ = band;
    let _e110_ = heart;
    let _e116_ = n2_;
    let _e120_ = n3_;
    glow = ((_e107_ * (0.5f + (1.15f * _e110_))) * ((0.25f + (1.25f * _e116_)) + (0.7f * (_e120_ - 0.5f))));
    let _e127_ = bb;
    let _e130_ = n2_;
    let _e136_ = n3_;
    lane = abs((((_e127_ + 0.012f) + ((_e130_ - 0.5f) * 0.17f)) + ((_e136_ - 0.5f) * 0.05f)));
    let _e147_ = lane;
    let _e152_ = n1_;
    let _e156_ = q;
    let _e163_ = textureSampleLevel(T_tN, S_tN, ((_e156_ * 3f) + vec2(0.8f)), 0f);
    let _e168_ = heart;
    let _e176_ = n2_;
    let _e179_ = band;
    dust = (((0.85f * smoothstep(0.065f, 0f, _e147_)) * smoothstep(0.43f, 0.6f, (((_e152_ * 0.5f) + (0.5f * _e163_.x)) + (0.1f * _e168_)))) + ((0.55f * smoothstep(0.56f, 0.7f, _e176_)) * _e179_));
    let _e183_ = glow;
    let _e186_ = dust;
    let _e192 = sat(_e186_);
    let _e191_ = heart;
    let _e192_ = band;
    let _e194_ = band;
    return vec3<f32>((_e183_ * (1f - (0.82f * _e192))), (_e191_ * _e192_), _e194_);
}

fn h4_(p_2_: vec3<f32>) -> vec4<f32> {
    var p_3_: vec3<f32>;
    var q_1_: vec4<f32>;

    p_3_ = p_2_;
    let _e2_1 = p_3_;
    q_1_ = fract((vec4<f32>(_e2_1.xyzx) * vec4<f32>(0.1031f, 0.103f, 0.0973f, 0.1099f)));
    let _e13_ = q_1_;
    let _e14_ = q_1_;
    let _e15_1 = q_1_;
    q_1_ = (_e13_ + vec4(dot(_e14_, (_e15_1.wzxy + vec4(33.33f)))));
    let _e23_ = q_1_;
    let _e25_2 = q_1_;
    let _e28_ = q_1_;
    return fract(((_e23_.xxyz + _e25_2.yzzw) * _e28_.zywx));
}

fn heavens(c_1_: vec3<f32>, rd: vec3<f32>, vis: f32) -> vec3<f32> {
    var c_2_: vec3<f32>;
    var rd_1_: vec3<f32>;
    var vis_1_: f32;
    var px: f32;
    var mn: f32;
    var mv: f32;
    var M: vec3<f32>;
    var mx: vec3<f32>;
    var my: vec3<f32>;
    var MR: f32 = 0.04f;
    var m: vec2<f32>;
    var r: f32;
    var front: f32;
    var disc: f32;
    var d_2_: vec3<f32>;
    var sx: vec3<f32>;
    var sy: vec3<f32>;
    var a: vec3<f32>;
    var f: f32;
    var band_1_: f32;
    var u: vec2<f32>;
    var local: f32;
    var local_1_: f32;
    var local_2_: f32;
    var dens: f32;
    var ext: f32;
    var wash: f32;
    var st: vec3<f32> = vec3(0f);
    var k: i32 = 0i;
    var local_3_: f32;
    var local_4_: f32;
    var N: f32;
    var i: vec2<f32>;
    var h: vec4<f32>;
    var g: vec4<f32>;
    var local_5_: f32;
    var local_6_: f32;
    var pr: f32;
    var v_2_: vec2<f32>;
    var local_7_: vec3<f32>;
    var local_8_: vec3<f32>;
    var local_9_: vec3<f32>;
    var local_10_: vec3<f32>;
    var local_11_: vec3<f32>;
    var e: vec3<f32>;
    var w_1_: vec2<f32>;
    var local_12_: f32;
    var mag: f32;
    var local_13_: f32;
    var local_14_: f32;
    var b_1_: f32;
    var local_15_: f32;
    var local_16_: f32;
    var sz: f32;
    var r2_: f32;
    var local_17_: f32;
    var tw: f32;
    var s_1_: f32;
    var local_18_: vec3<f32>;
    var local_19_: vec3<f32>;
    var tc: vec3<f32>;
    var when: f32;
    var e_1_: vec3<f32>;
    var w_2_: vec3<f32>;
    var q_2_: f32;
    var dd: f32;
    var z: f32;
    var nn: vec3<f32>;
    var s_2_: vec2<f32>;
    var a1_: f32;
    var a2_: f32;
    var sea: f32;
    var cr: f32 = 0f;
    var k_1_: i32 = 0i;
    var h_1_: vec4<f32>;
    var e_2_: vec2<f32>;
    var lt: f32;
    var mc: vec3<f32>;
    var local_1: bool;

    c_2_ = c_1_;
    rd_1_ = rd;
    vis_1_ = vis;
    let _e28_1 = global.uTan;
    let _e32_1 = global.uCan;
    px = ((_e28_1.y * 2f) / _e32_1.y);
    let _e37_1 = global.uCan;
    mn = max(1f, (_e37_1.y / 850f));
    let _e43_ = global.uNight;
    let _e46_ = global.uMoon;
    mv = (_e43_ * smoothstep(-0.03f, 0.02f, _e46_.y));
    let _e51_ = global.uMoon;
    M = _e51_;
    let _e57_1 = M;
    mx = normalize(cross(vec3<f32>(0f, 1f, 0f), _e57_1));
    let _e61_ = M;
    let _e62_ = mx;
    my = cross(_e61_, _e62_);
    let _e67_ = rd_1_;
    let _e68_ = mx;
    let _e70_ = rd_1_;
    let _e71_ = my;
    let _e74_ = MR;
    m = (vec2<f32>(dot(_e67_, _e68_), dot(_e70_, _e71_)) / vec2(_e74_));
    let _e78_ = m;
    r = length(_e78_);
    let _e82_ = rd_1_;
    let _e83_ = M;
    front = step(0f, dot(_e82_, _e83_));
    let _e87_ = front;
    let _e89_ = px;
    let _e90_ = MR;
    let _e94_1 = px;
    let _e95_ = MR;
    let _e98_ = r;
    let _e103_ = mv;
    disc = ((_e87_ * smoothstep((1f + (_e89_ / _e90_)), (1f - (_e94_1 / _e95_)), _e98_)) * smoothstep(0f, 0.35f, _e103_));
    let _e107_1 = global.uDark;
    if (_e107_1 > 0.01f) {
        {
            let _e110_1 = rd_1_;
            let _e172 = rotS(_e110_1);
            d_2_ = _e172;
            let _e113_ = global.uR;
            let _e176 = rotS(_e113_);
            sx = _e176;
            let _e116_1 = global.uU;
            let _e180 = rotS(_e116_1);
            sy = _e180;
            let _e119_ = d_2_;
            a = abs(_e119_);
            let _e123_ = d_2_;
            let _e184 = galaxy(_e123_);
            band_1_ = _e184.x;
            let _e128_ = a;
            let _e130_1 = a;
            let _e133_ = a;
            let _e135_ = a;
            if (_e128_.x > _e130_1.y) {
                local_1 = (_e133_.x > _e135_.z);
            } else {
                local_1 = false;
            }
            let _e199 = local_1;
            if _e199 {
                {
                    let _e139_ = d_2_;
                    if (_e139_.x > 0f) {
                        local = 0f;
                    } else {
                        local = 1f;
                    }
                    let _e146_ = local;
                    f = _e146_;
                    let _e147_1 = d_2_;
                    let _e149_ = a;
                    u = (_e147_1.yz / vec2(_e149_.x));
                }
            } else {
                let _e153_ = a;
                let _e155_ = a;
                if (_e153_.y > _e155_.z) {
                    {
                        let _e158_ = d_2_;
                        if (_e158_.y > 0f) {
                            local_1_ = 2f;
                        } else {
                            local_1_ = 3f;
                        }
                        let _e165_ = local_1_;
                        f = _e165_;
                        let _e166_ = d_2_;
                        let _e168_1 = a;
                        u = (_e166_.xz / vec2(_e168_1.y));
                    }
                } else {
                    {
                        let _e172_ = d_2_;
                        if (_e172_.z > 0f) {
                            local_2_ = 4f;
                        } else {
                            local_2_ = 5f;
                        }
                        let _e179_1 = local_2_;
                        f = _e179_1;
                        let _e180_ = d_2_;
                        let _e182_ = a;
                        u = (_e180_.xy / vec2(_e182_.z));
                    }
                }
            }
            let _e187_ = u;
            let _e188_ = u;
            dens = pow((1f + dot(_e187_, _e188_)), -1.5f);
            let _e196_ = rd_1_;
            ext = smoothstep(0f, 0.3f, _e196_.y);
            let _e202_ = mv;
            let _e204_ = rd_1_;
            let _e205_ = M;
            wash = (1f - ((0.7f * _e202_) * exp((-(acos(clamp(dot(_e204_, _e205_), -1f, 1f))) * 3f))));
            loop {
                let _e223_ = k;
                if !((_e223_ < 3i)) {
                    break;
                }
                {
                    let _e230_ = k;
                    if (_e230_ == 0i) {
                        local_4_ = 10f;
                    } else {
                        let _e234_ = k;
                        if (_e234_ == 1i) {
                            local_3_ = 34f;
                        } else {
                            local_3_ = 92f;
                        }
                        let _e240_ = local_3_;
                        local_4_ = _e240_;
                    }
                    let _e242_ = local_4_;
                    N = _e242_;
                    let _e244_ = u;
                    let _e245_ = N;
                    i = floor((_e244_ * _e245_));
                    let _e249_ = i;
                    let _e252_ = (_e249_ + vec2(200f));
                    let _e253_ = f;
                    let _e256_ = k;
                    let _e307 = h4_(vec3<f32>(_e252_.x, _e252_.y, ((_e253_ * 7f) + (f32(_e256_) * 31f))));
                    h = _e307;
                    let _e266_ = i;
                    let _e270_ = (_e266_.yx + vec2(300f));
                    let _e271_ = f;
                    let _e274_ = k;
                    let _e326 = h4_(vec3<f32>(_e270_.x, _e270_.y, (((_e271_ * 11f) + (f32(_e274_) * 17f)) + 3f)));
                    g = _e326;
                    let _e286_ = k;
                    if (_e286_ == 0i) {
                        local_6_ = 0.55f;
                    } else {
                        let _e290_ = k;
                        if (_e290_ == 1i) {
                            let _e295_ = band_1_;
                            local_5_ = (0.6f + (0.5f * _e295_));
                        } else {
                            let _e300_ = band_1_;
                            local_5_ = (0.34f + (1.6f * _e300_));
                        }
                        let _e304_ = local_5_;
                        local_6_ = _e304_;
                    }
                    let _e306_ = local_6_;
                    let _e307_ = dens;
                    pr = ((_e306_ * _e307_) * 1.7f);
                    let _e312_ = h;
                    let _e314_ = pr;
                    if (_e312_.z > _e314_) {
                        continue;
                    }
                    let _e316_ = i;
                    let _e321_ = h;
                    let _e325_ = N;
                    v_2_ = (((_e316_ + vec2(0.22f)) + (0.56f * _e321_.xy)) / vec2(_e325_));
                    let _e329_ = f;
                    if (_e329_ < 1f) {
                        let _e332_ = v_2_;
                        local_11_ = vec3<f32>(1f, _e332_.x, _e332_.y);
                    } else {
                        let _e337_ = f;
                        if (_e337_ < 2f) {
                            let _e340_ = v_2_;
                            local_10_ = vec3<f32>(-1f, _e340_.x, _e340_.y);
                        } else {
                            let _e345_ = f;
                            if (_e345_ < 3f) {
                                let _e348_ = v_2_;
                                let _e350_ = v_2_;
                                local_9_ = vec3<f32>(_e348_.x, 1f, _e350_.y);
                            } else {
                                let _e354_ = f;
                                if (_e354_ < 4f) {
                                    let _e357_ = v_2_;
                                    let _e359_ = v_2_;
                                    local_8_ = vec3<f32>(_e357_.x, -1f, _e359_.y);
                                } else {
                                    let _e363_ = f;
                                    if (_e363_ < 5f) {
                                        let _e366_ = v_2_;
                                        local_7_ = vec3<f32>(_e366_.x, _e366_.y, 1f);
                                    } else {
                                        let _e371_ = v_2_;
                                        local_7_ = vec3<f32>(_e371_.x, _e371_.y, -1f);
                                    }
                                    let _e377_ = local_7_;
                                    local_8_ = _e377_;
                                }
                                let _e379_ = local_8_;
                                local_9_ = _e379_;
                            }
                            let _e381_ = local_9_;
                            local_10_ = _e381_;
                        }
                        let _e383_ = local_10_;
                        local_11_ = _e383_;
                    }
                    let _e385_ = local_11_;
                    e = _e385_;
                    let _e387_ = e;
                    let _e389_ = d_2_;
                    e = (normalize(_e387_) - _e389_);
                    let _e391_ = e;
                    let _e392_ = sx;
                    let _e394_ = e;
                    let _e395_ = sy;
                    let _e398_ = px;
                    let _e401_ = mn;
                    w_1_ = ((vec2<f32>(dot(_e391_, _e392_), dot(_e394_, _e395_)) / vec2(_e398_)) / vec2(_e401_));
                    let _e405_ = h;
                    let _e407_ = k;
                    if (_e407_ == 0i) {
                        local_12_ = 4f;
                    } else {
                        local_12_ = 2.4f;
                    }
                    let _e413_ = local_12_;
                    mag = pow(_e405_.w, _e413_);
                    let _e416_ = k;
                    if (_e416_ == 0i) {
                        let _e421_ = mag;
                        local_14_ = (0.38f + (1.1f * _e421_));
                    } else {
                        let _e424_ = k;
                        if (_e424_ == 1i) {
                            let _e429_ = mag;
                            local_13_ = (0.2f + (0.62f * _e429_));
                        } else {
                            let _e434_ = mag;
                            local_13_ = (0.1f + (0.34f * _e434_));
                        }
                        let _e438_ = local_13_;
                        local_14_ = _e438_;
                    }
                    let _e440_ = local_14_;
                    b_1_ = _e440_;
                    let _e442_ = k;
                    if (_e442_ == 0i) {
                        let _e447_ = mag;
                        local_16_ = (0.72f + (0.85f * _e447_));
                    } else {
                        let _e450_ = k;
                        if (_e450_ == 1i) {
                            let _e455_ = mag;
                            local_15_ = (0.62f + (0.28f * _e455_));
                        } else {
                            local_15_ = 0.56f;
                        }
                        let _e460_ = local_15_;
                        local_16_ = _e460_;
                    }
                    let _e462_ = local_16_;
                    sz = _e462_;
                    let _e464_ = w_1_;
                    let _e465_ = w_1_;
                    r2_ = dot(_e464_, _e465_);
                    let _e473_ = rd_1_;
                    let _e477_ = k;
                    if (_e477_ == 2i) {
                        local_17_ = 0.5f;
                    } else {
                        local_17_ = 1f;
                    }
                    let _e483_ = local_17_;
                    let _e486_ = global.uT;
                    let _e489_ = g;
                    let _e494_ = g;
                    let _e502_ = global.uT;
                    let _e505_ = g;
                    let _e510_ = g;
                    tw = (1f + ((mix(0.75f, 0.28f, smoothstep(0.1f, 0.8f, _e473_.y)) * _e483_) * ((0.6f * sin(((_e486_ * (2.3f + (5f * _e489_.x))) + (_e494_.y * 40f)))) + (0.4f * sin(((_e502_ * (6.1f + (7f * _e505_.y))) + (_e510_.x * 40f)))))));
                    let _e521_ = r2_;
                    let _e523_ = sz;
                    let _e524_ = sz;
                    s_1_ = exp((-(_e521_) / (_e523_ * _e524_)));
                    let _e529_ = k;
                    if (_e529_ == 0i) {
                        let _e532_ = s_1_;
                        let _e533_ = mag;
                        let _e535_ = r2_;
                        let _e543_ = w_1_;
                        let _e549_ = w_1_;
                        let _e556_ = w_1_;
                        let _e562_ = w_1_;
                        let _e573_ = mag;
                        s_1_ = (_e532_ + (_e533_ * ((0.16f * exp((-(sqrt(_e535_)) * 0.42f))) + ((0.38f * (exp(((-(abs(_e543_.x)) * 2.2f) - (abs(_e549_.y) * 0.3f))) + exp(((-(abs(_e556_.y)) * 2.2f) - (abs(_e562_.x) * 0.3f))))) * smoothstep(0.35f, 1f, _e573_)))));
                    }
                    let _e579_ = g;
                    if (_e579_.z < 0.55f) {
                        let _e591_ = g;
                        local_19_ = mix(vec3<f32>(0.66f, 0.79f, 1f), vec3<f32>(0.93f, 0.96f, 1f), vec3(_e591_.w));
                    } else {
                        let _e595_ = g;
                        if (_e595_.z < 0.85f) {
                            local_18_ = vec3<f32>(1f, 0.95f, 0.84f);
                        } else {
                            let _e611_ = g;
                            local_18_ = mix(vec3<f32>(1f, 0.8f, 0.56f), vec3<f32>(1f, 0.66f, 0.5f), vec3(_e611_.w));
                        }
                        let _e616_ = local_18_;
                        local_19_ = _e616_;
                    }
                    let _e618_ = local_19_;
                    tc = _e618_;
                    let _e620_ = k;
                    let _e626_ = mag;
                    when = ((f32(_e620_) * 0.26f) + (0.22f * (1f - _e626_)));
                    let _e631_ = st;
                    let _e632_ = tc;
                    let _e633_ = s_1_;
                    let _e635_ = b_1_;
                    let _e637_ = tw;
                    let _e641_ = when;
                    let _e642_ = when;
                    let _e645_ = global.uDark;
                    st = (_e631_ + ((((_e632_ * _e633_) * _e635_) * max(_e637_, 0.12f)) * smoothstep(_e641_, (_e642_ + 0.24f), _e645_)));
                }
                continuing {
                    let _e227_ = k;
                    k = (_e227_ + 1i);
                }
            }
            let _e649_ = c_2_;
            let _e651_ = c_2_;
            let _e654_ = st;
            let _e657_ = ext;
            let _e659_ = wash;
            let _e662_ = disc;
            let _e665_ = vis_1_;
            c_2_ = (_e649_ + ((vec3(1f) - _e651_) * min((((((_e654_ * 1.3f) * _e657_) * _e659_) * (1f - _e662_)) * _e665_), vec3(1f))));
            let _e672_ = global.uMa;
            if (_e672_.w > 0.01f) {
                {
                    let _e676_ = global.uMb;
                    let _e678_ = global.uMa;
                    e_1_ = (_e676_.xyz - _e678_.xyz);
                    let _e682_ = rd_1_;
                    let _e683_ = global.uMa;
                    w_2_ = (_e682_ - _e683_.xyz);
                    let _e687_ = w_2_;
                    let _e688_ = e_1_;
                    let _e690_ = e_1_;
                    let _e691_ = e_1_;
                    q_2_ = clamp((dot(_e687_, _e688_) / dot(_e690_, _e691_)), 0f, 1f);
                    let _e698_ = w_2_;
                    let _e699_ = e_1_;
                    let _e700_ = q_2_;
                    let _e704_ = px;
                    let _e706_ = mn;
                    dd = ((length((_e698_ - (_e699_ * _e700_))) / _e704_) / _e706_);
                    let _e709_ = c_2_;
                    let _e711_ = c_2_;
                    let _e719_ = global.uMa;
                    let _e722_ = vis_1_;
                    let _e725_ = q_2_;
                    let _e730_ = dd;
                    let _e732_ = dd;
                    let _e736_ = q_2_;
                    c_2_ = (_e709_ + ((((((vec3(1f) - _e711_) * vec3<f32>(1.1f, 1.15f, 1.2f)) * _e719_.w) * _e722_) * pow((1f - _e725_), 1.4f)) * exp(((-(_e730_) * _e732_) / (2.2f - (1.6f * _e736_))))));
                }
            }
        }
    }
    let _e743_ = disc;
    if (_e743_ > 0f) {
        {
            let _e748_ = r;
            let _e749_ = r;
            z = sqrt(max(0f, (1f - (_e748_ * _e749_))));
            let _e755_ = m;
            let _e756_ = z;
            nn = vec3<f32>(_e755_.x, _e755_.y, _e756_);
            let _e761_ = m;
            let _e763_ = z;
            s_2_ = (_e761_ / vec2((1f + (_e763_ * 0.55f))));
            let _e770_ = s_2_;
            let _e778_ = textureSampleLevel(T_tN, S_tN, ((_e770_ * 0.115f) + vec2<f32>(0.31f, 0.62f)), 1f);
            a1_ = _e778_.x;
            let _e781_ = s_2_;
            let _e788_ = textureSampleLevel(T_tN, S_tN, ((_e781_ * 0.42f) + vec2(0.2f)), 1f);
            a2_ = _e788_.w;
            let _e793_ = a1_;
            let _e794_ = a2_;
            let _e801_ = s_2_;
            sea = smoothstep(0.47f, 0.57f, ((_e793_ + ((_e794_ - 0.5f) * 0.22f)) + (0.05f * _e801_.x)));
            loop {
                let _e811_ = k_1_;
                if !((_e811_ < 4i)) {
                    break;
                }
                {
                    let _e818_ = k_1_;
                    let _e845 = h4_(vec3<f32>((f32(_e818_) + 3f), 7f, 1f));
                    h_1_ = _e845;
                    let _e827_ = s_2_;
                    let _e828_ = h_1_;
                    e_2_ = (_e827_ - ((_e828_.xy - vec2(0.5f)) * 1.15f));
                    let _e837_ = cr;
                    let _e840_ = e_2_;
                    let _e845_ = h_1_;
                    cr = (_e837_ + (smoothstep(0.16f, 0.02f, length(_e840_)) * (0.4f + (0.6f * _e845_.z))));
                }
                continuing {
                    let _e815_ = k_1_;
                    k_1_ = (_e815_ + 1i);
                }
            }
            let _e853_ = nn;
            lt = smoothstep(-0.12f, 0.42f, dot(_e853_, vec3<f32>(-0.6787417f, 0.3284234f, 0.6568468f)));
            let _e869_ = sea;
            let _e874_ = cr;
            mc = (mix(vec3<f32>(1f, 0.985f, 0.93f), vec3<f32>(0.7f, 0.75f, 0.86f), vec3((_e869_ * 0.62f))) + vec3((_e874_ * 0.1f)));
            let _e880_ = mc;
            let _e883_ = z;
            let _e888_ = lt;
            mc = (_e880_ * ((0.9f + (0.1f * _e883_)) * mix(0.3f, 1f, _e888_)));
            let _e892_ = mc;
            let _e893_ = mc;
            let _e901_ = M;
            mc = mix(_e892_, (_e893_ * vec3<f32>(1f, 0.8f, 0.56f)), vec3(smoothstep(0.22f, 0f, _e901_.y)));
            let _e906_ = c_2_;
            let _e907_ = mc;
            let _e911_ = disc;
            let _e912_ = vis_1_;
            let _e916_ = rd_1_;
            c_2_ = mix(_e906_, min(_e907_, vec3(1f)), vec3(((_e911_ * _e912_) * smoothstep(0f, 0.05f, _e916_.y))));
        }
    }
    let _e922_ = c_2_;
    return _e922_;
}

fn spoke(k_2_: i32, uv_2_: vec2<f32>, mid: vec3<f32>) -> mat2x3<f32> {
    var k_3_: i32;
    var uv_3_: vec2<f32>;
    var mid_1_: vec3<f16>;
    var a_1_: f32;
    var d_3_: vec2<f32>;
    var s_3_: mat2x3<f16> = mat2x3<f16>(vec3<f16>(0h, 0h, 0h), vec3<f16>(0h, 0h, 0h));
    var i_1_: i32 = 1i;
    var w_3_: f16;
    var c_3_: vec3<f16>;

    k_3_ = k_2_;
    uv_3_ = uv_2_;
    mid_1_ = vec3<f16>(mid);
    let _e35 = k_3_;
    a_1_ = ((f32(_e35) + 0.35f) * 0.3927f);
    let _e39 = a_1_;
    let _e40 = a_1_;
    let _e42 = global.uBrush;
    let _e44 = global.uRes;
    d_3_ = ((vec2<f32>(cos(_e39), sin(_e40)) * 1.15f) * (vec2(_e42) / _e44));
    loop {
        let _e52 = i_1_;
        if !((_e52 < 4i)) {
            break;
        }
        {
            let _e55 = i_1_;
            w_3_ = (1.25h - (0.19995117h * f16(_e55)));
            let _e59 = uv_3_;
            let _e60 = d_3_;
            let _e61 = i_1_;
            let _e65 = textureSampleLevel(T_tG, S_tG, (_e59 + (_e60 * f32(_e61))), 0f);
            let _e67 = mid_1_;
            c_3_ = (vec4<f16>(_e65).xyz - _e67);
            let _e70 = s_3_;
            let _e71 = c_3_;
            let _e72 = w_3_;
            let _e73 = (_e71 * _e72);
            let _e74 = c_3_;
            let _e75 = c_3_;
            let _e76 = w_3_;
            let _e78 = ((_e74 * _e75) * _e76);
            s_3_ = (_e70 + mat2x3<f16>(vec3<f16>(_e73.x, _e73.y, _e73.z), vec3<f16>(_e78.x, _e78.y, _e78.z)));
        }
        continuing {
            let _e89 = i_1_;
            i_1_ = (_e89 + 1i);
        }
    }
    let _e91 = s_3_;
    return mat2x3<f32>(_e91);
}

fn main_1_() {
    var uv_4_: vec2<f32>;
    var best: vec3<f32> = vec3(0f);
    var av: vec3<f16> = vec3(0h);
    var mid_2_: vec3<f16>;
    var tw_1_: f32 = 0f;
    var last: mat2x3<f16>;
    var a_2_: mat2x3<f16>;
    var k_4_: i32 = 0i;
    var b_2_: mat2x3<f16>;
    var c_4_: mat2x3<f16>;
    var n_1_: f16;
    var m_1_: vec3<f16>;
    var s_4_: vec3<f16>;
    var v_3_: f32;
    var w_4_: f32;
    var c_5_: vec3<f16>;
    var vis_2_: f32;
    var rd_2_: vec3<f32>;
    var q_3_: vec2<f32>;
    var local_2: bool;

    let _e23 = FC();
    let _e71 = global.uCan;
    uv_4_ = (_e23.xy / _e71);
    let _e74 = uv_4_;
    let _e75 = textureSampleLevel(T_tG, S_tG, _e74, 0f);
    mid_2_ = vec4<f16>(_e75).xyz;
    let _e78 = uv_4_;
    let _e79 = mid_2_;
    let _e29 = spoke(15i, _e78, vec3<f32>(_e79));
    last = mat2x3<f16>(_e29);
    let _e82 = last;
    a_2_ = _e82;
    loop {
        let _e83 = k_4_;
        if !((_e83 < 8i)) {
            break;
        }
        {
            let _e86 = k_4_;
            let _e87 = uv_4_;
            let _e88 = mid_2_;
            let _e32 = spoke((2i * _e86), _e87, vec3<f32>(_e88));
            b_2_ = mat2x3<f16>(_e32);
            let _e92 = last;
            c_4_ = _e92;
            let _e93 = k_4_;
            if (_e93 < 7i) {
                let _e95 = k_4_;
                let _e96 = uv_4_;
                let _e97 = mid_2_;
                let _e36 = spoke(((2i * _e95) + 1i), _e96, vec3<f32>(_e97));
                c_4_ = mat2x3<f16>(_e36);
            }
            n_1_ = 8.8515625h;
            let _e103 = a_2_[0];
            let _e105 = b_2_[0];
            let _e107 = c_4_[0];
            let _e108 = n_1_;
            m_1_ = (((_e103 + _e105) + _e107) / vec3(_e108));
            let _e114 = a_2_[1];
            let _e116 = b_2_[1];
            let _e118 = c_4_[1];
            let _e119 = n_1_;
            let _e120 = m_1_;
            let _e121 = m_1_;
            s_4_ = abs(((((_e114 + _e116) + _e118) / vec3(_e119)) - (_e120 * _e121)));
            let _e129 = c_4_;
            a_2_ = _e129;
            let _e130 = av;
            let _e131 = m_1_;
            av = (_e130 + _e131);
            let _e133 = s_4_;
            let _e134 = s_4_;
            let _e135 = s_4_;
            v_3_ = f32(((_e133.x + _e134.y) + _e135.z));
            let _e142 = v_3_;
            w_4_ = (1f / (0.00001f + pow((_e142 * 300f), 3f)));
            let _e147 = best;
            let _e148 = m_1_;
            let _e149 = w_4_;
            best = (_e147 + (vec3<f32>(_e148) * _e149));
            let _e153 = tw_1_;
            let _e154 = w_4_;
            tw_1_ = (_e153 + _e154);
        }
        continuing {
            let _e156 = k_4_;
            k_4_ = (_e156 + 1i);
        }
    }
    let _e158 = mid_2_;
    let _e159 = best;
    let _e160 = tw_1_;
    let _e161 = av;
    c_5_ = vec3<f16>(((vec3<f32>(_e158) + ((_e159 / vec3(_e160)) * 0.62f)) + vec3<f32>(clamp((_e161 * -0.118774414h), vec3(-0.15002441h), vec3(0.15002441h)))));
    let _e174 = uv_4_;
    let _e175 = textureSampleLevel(T_tG, S_tG, _e174, 0f);
    vis_2_ = _e175.w;
    let _e177 = vis_2_;
    let _e179 = global.uNight;
    if (_e177 > 0.004f) {
        local_2 = (_e179 > 0.01f);
    } else {
        local_2 = false;
    }
    let _e182 = local_2;
    if _e182 {
        {
            let _e183 = uv_4_;
            let _e56 = ray(_e183);
            rd_2_ = _e56;
            let _e184 = rd_2_;
            if (_e184.y > 0f) {
                let _e187 = c_5_;
                let _e188 = rd_2_;
                let _e189 = vis_2_;
                let _e58 = heavens(vec3<f32>(_e187), _e188, _e189);
                c_5_ = vec3<f16>(_e58);
            }
        }
    }
    let _e192 = uv_4_;
    q_3_ = (_e192 - vec2(0.5f));
    let _e195 = c_5_;
    let _e196 = q_3_;
    let _e197 = q_3_;
    c_5_ = vec3<f16>((vec3<f32>(_e195) * (1f - (dot(_e196, _e197) * 0.28f))));
    let _e204 = c_5_;
    let _e62 = FC();
    let _e63 = ign(_e62.xy);
    let _e210 = (vec3<f32>(_e204) + vec3(((_e63 - 0.5f) / 200f)));
    o = vec4<f32>(_e210.x, _e210.y, _e210.z, 1f);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1_ = gl_FragCoord;
    main_1_();
    let _e3_2 = o;
    return FragmentOutput(_e3_2);
}
