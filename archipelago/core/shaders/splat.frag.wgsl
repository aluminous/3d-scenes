struct FragmentOutput {
    @location(0) o: vec4<f32>,
}

var<private> vPC_1: vec2<f32>;
var<private> vW_1: f32;
var<private> o: vec4<f32>;

fn main_1() {
    var q: vec2<f32>;
    var d: f32;

    let _e3 = vPC_1;
    q = ((_e3 * 2f) - vec2(1f));
    let _e10 = q;
    let _e11 = q;
    d = dot(_e10, _e11);
    let _e14 = vW_1;
    let _e16 = d;
    o = vec4<f32>((_e14 * max(0f, (exp((-(_e16) * 4f)) - 0.018f))), 0f, 0f, 1f);
    return;
}

@fragment
fn main(@location(0) vPC: vec2<f32>, @location(1) vW: f32) -> FragmentOutput {
    vPC_1 = vPC;
    vW_1 = vW;
    main_1();
    let _e5 = o;
    return FragmentOutput(_e5);
}
