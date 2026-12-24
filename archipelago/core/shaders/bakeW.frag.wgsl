struct FragmentOutput {
    @location(0) o: vec4<f32>,
}

var<private> o_1: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn pcg(v: vec3<u32>) -> vec3<u32> {
    var v_1: vec3<u32>;

    v_1 = v;
    let _e2 = v_1;
    v_1 = ((_e2 * 1664525u) + vec3(1013904223u));
    let _e9 = v_1;
    let _e11 = v_1;
    let _e13 = v_1;
    v_1.x = (_e9.x + (_e11.y * _e13.z));
    let _e18 = v_1;
    let _e20 = v_1;
    let _e22 = v_1;
    v_1.y = (_e18.y + (_e20.z * _e22.x));
    let _e27 = v_1;
    let _e29 = v_1;
    let _e31 = v_1;
    v_1.z = (_e27.z + (_e29.x * _e31.y));
    let _e35 = v_1;
    let _e36 = v_1;
    v_1 = (_e35 ^ (_e36 >> vec3(16u)));
    let _e42 = v_1;
    let _e44 = v_1;
    let _e46 = v_1;
    v_1.x = (_e42.x + (_e44.y * _e46.z));
    let _e51 = v_1;
    let _e53 = v_1;
    let _e55 = v_1;
    v_1.y = (_e51.y + (_e53.z * _e55.x));
    let _e60 = v_1;
    let _e62 = v_1;
    let _e64 = v_1;
    v_1.z = (_e60.z + (_e62.x * _e64.y));
    let _e68 = v_1;
    return _e68;
}

fn h3_(p: vec3<i32>) -> vec3<f32> {
    var p_1: vec3<i32>;

    p_1 = p;
    let _e2 = p_1;
    let _e7 = pcg(vec3<u32>((_e2 + vec3(4096i))));
    return (vec3<f32>(_e7) / vec3(4294967300f));
}

fn md(a: i32, n: i32) -> i32 {
    var a_1: i32;
    var n_1: i32;

    a_1 = a;
    n_1 = n;
    let _e4 = a_1;
    let _e5 = n_1;
    let _e7 = n_1;
    let _e9 = n_1;
    return (((_e4 % _e5) + _e7) % _e9);
}

fn perlin(p_2: vec2<f32>, per: i32, s: i32) -> f32 {
    var p_3: vec2<f32>;
    var per_1: i32;
    var s_1: i32;
    var i: vec2<i32>;
    var f: vec2<f32>;
    var u: vec2<f32>;
    var v_2: array<f32, 4>;
    var k: i32 = 0i;
    var o: vec2<i32>;
    var a_2: f32;

    p_3 = p_2;
    per_1 = per;
    s_1 = s;
    let _e6 = p_3;
    i = vec2<i32>(floor(_e6));
    let _e10 = p_3;
    f = fract(_e10);
    let _e13 = f;
    let _e14 = f;
    let _e16 = f;
    let _e18 = f;
    let _e19 = f;
    u = (((_e13 * _e14) * _e16) * ((_e18 * ((_e19 * 6f) - vec2(15f))) + vec2(10f)));
    loop {
        let _e34 = k;
        if !((_e34 < 4i)) {
            break;
        }
        {
            let _e41 = k;
            let _e44 = k;
            o = vec2<i32>((_e41 & 1i), (_e44 >> 1u));
            let _e49 = i;
            let _e51 = o;
            let _e54 = per_1;
            let _e55 = md((_e49.x + _e51.x), _e54);
            let _e56 = i;
            let _e58 = o;
            let _e61 = per_1;
            let _e62 = md((_e56.y + _e58.y), _e61);
            let _e63 = s_1;
            let _e65 = h3_(vec3<i32>(_e55, _e62, _e63));
            a_2 = (_e65.x * 6.2832f);
            let _e70 = k;
            let _e72 = a_2;
            let _e74 = a_2;
            let _e77 = f;
            let _e78 = o;
            v_2[_e70] = dot(vec2<f32>(cos(_e72), sin(_e74)), (_e77 - vec2<f32>(_e78)));
        }
        continuing {
            let _e38 = k;
            k = (_e38 + 1i);
        }
    }
    let _e83 = v_2[0];
    let _e85 = v_2[1];
    let _e86 = u;
    let _e90 = v_2[2];
    let _e92 = v_2[3];
    let _e93 = u;
    let _e96 = u;
    return (mix(mix(_e83, _e85, _e86.x), mix(_e90, _e92, _e93.x), _e96.y) * 1.5f);
}

fn pfbm(p_4: vec2<f32>, per_2: i32, oct: i32, s_2: i32) -> f32 {
    var p_5: vec2<f32>;
    var per_3: i32;
    var oct_1: i32;
    var s_3: i32;
    var a_3: f32 = 0.5f;
    var r: f32 = 0f;
    var i_1: i32 = 0i;

    p_5 = p_4;
    per_3 = per_2;
    oct_1 = oct;
    s_3 = s_2;
    loop {
        let _e14 = i_1;
        let _e15 = oct_1;
        if !((_e14 < _e15)) {
            break;
        }
        {
            let _e21 = r;
            let _e22 = a_3;
            let _e23 = p_5;
            let _e24 = per_3;
            let _e27 = per_3;
            let _e28 = s_3;
            let _e29 = i_1;
            let _e31 = perlin((_e23 * f32(_e24)), _e27, (_e28 + _e29));
            r = (_e21 + (_e22 * _e31));
            let _e34 = per_3;
            per_3 = (_e34 * 2i);
            let _e37 = a_3;
            a_3 = (_e37 * 0.5f);
        }
        continuing {
            let _e18 = i_1;
            i_1 = (_e18 + 1i);
        }
    }
    let _e40 = r;
    return _e40;
}

fn puff2_(p_6: vec2<f32>, per_4: i32, s_4: i32) -> f32 {
    var p_7: vec2<f32>;
    var per_5: i32;
    var s_5: i32;
    var i_2: vec2<i32>;
    var f_1: vec2<f32>;
    var m: f32 = 9f;
    var y: i32 = -1i;
    var x: i32;
    var h: vec3<f32>;
    var d: vec2<f32>;

    p_7 = p_6;
    per_5 = per_4;
    s_5 = s_4;
    let _e6 = p_7;
    let _e7 = per_5;
    p_7 = (_e6 * f32(_e7));
    let _e10 = p_7;
    i_2 = vec2<i32>(floor(_e10));
    let _e14 = p_7;
    f_1 = fract(_e14);
    loop {
        let _e21 = y;
        if !((_e21 < 2i)) {
            break;
        }
        x = -1i;
        loop {
            let _e30 = x;
            if !((_e30 < 2i)) {
                break;
            }
            {
                let _e37 = i_2;
                let _e39 = x;
                let _e41 = per_5;
                let _e42 = md((_e37.x + _e39), _e41);
                let _e43 = i_2;
                let _e45 = y;
                let _e47 = per_5;
                let _e48 = md((_e43.y + _e45), _e47);
                let _e49 = s_5;
                let _e51 = h3_(vec3<i32>(_e42, _e48, _e49));
                h = _e51;
                let _e53 = x;
                let _e54 = y;
                let _e58 = h;
                let _e61 = f_1;
                d = ((vec2<f32>(f32(_e53), f32(_e54)) + _e58.xy) - _e61);
                let _e64 = m;
                let _e65 = d;
                let _e66 = d;
                m = min(_e64, dot(_e65, _e66));
            }
            continuing {
                let _e34 = x;
                x = (_e34 + 1i);
            }
        }
        continuing {
            let _e25 = y;
            y = (_e25 + 1i);
        }
    }
    let _e70 = m;
    return (1f - min(_e70, 1f));
}

fn main_1() {
    var p_8: vec2<f32>;
    var q: vec2<f32>;

    let _e2 = gl_FragCoord_1;
    p_8 = (_e2.xy / vec2(1024f));
    let _e8 = p_8;
    let _e9 = p_8;
    let _e13 = pfbm(_e9, 6i, 3i, 70i);
    let _e14 = p_8;
    let _e18 = pfbm(_e14, 6i, 3i, 80i);
    q = (_e8 + (vec2<f32>(_e13, _e18) * 0.05f));
    let _e24 = q;
    let _e28 = pfbm(_e24, 4i, 4i, 50i);
    let _e29 = q;
    let _e32 = puff2_(_e29, 8i, 60i);
    let _e33 = q;
    let _e36 = puff2_(_e33, 19i, 61i);
    let _e37 = p_8;
    let _e41 = pfbm(_e37, 7i, 3i, 90i);
    o_1 = vec4<f32>(_e28, _e32, _e36, _e41);
    return;
}

@fragment
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e3 = o_1;
    return FragmentOutput(_e3);
}
