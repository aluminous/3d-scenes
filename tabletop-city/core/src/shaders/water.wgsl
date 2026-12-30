// The sea, the river, ponds. Alpha tells the lens how strongly the water mirrors what stands behind it.

// White water along a boat and behind it, and which way its bow waves tilt the surface.
fn wake(p: vec2f, boat: Wake) -> vec3f {
    let r = p - boat.middle;
    let side = vec2f(-boat.ahead.y, boat.ahead.x);
    let long = boat.half.x;
    let wide = boat.half.y;
    // how far behind the bow, and how far from the line that the boat follows
    let x = long - dot(r, boat.ahead);
    let y = abs(dot(r, side));
    let reach = 60. + long * 1.2;
    if boat.force <= 0. || x < 0. || x > reach * 2.6 || y > wide + x * .3 + 6. {
        return vec3f(0.);
    }
    let tail = boat.force * exp(-x / reach) * rise(reach * 2.6, reach * 1.8, x);
    // the bow waves part at the stem, run along the hull as it gets wider, and leave it in a straight line
    let q = 1. - saturate(x / (long * .8));
    let off = (y - wide * sqrt(1. - q * q) - x * .2) / (.5 + min(wide * .12, 1.1) + x * .022);
    let arm = exp(-off * off) * rise(0., wide, x);
    // what the screw stirs up behind the stern
    let after = x - 2. * long;
    let across = y / (wide * .9 + max(after, 0.) * .035);
    let churn = exp(-across * across) * rise(-wide, wide, after) * .8;
    return vec3f((arm * .75 + churn) * tail, side * sign(dot(r, side)) * arm * tail * .25);
}

@fragment
fn fs(p: Point) -> @location(0) vec4f {
    begin_pixel(p.clip);
    let at = p.spot;
    let look = look_at(at);
    var eye = frame.eye - at;
    let dist = length(eye);
    eye /= dist;
    let near = rise(2600., 300., dist);
    let size = fwidth(at.xz) * frame.fine;
    var n = waves(at.xz, frame.time, 1.35, max(size.x, size.y));
    var foam = 0.;
    for (var i = 0; i < 8; i++) {
        let w = wake(at.xz, frame.wakes[i]);
        foam += w.x;
        n += vec3f(w.y, 0., w.z);
    }
    let pond = frame.has_shore == 0u || at.y > frame.sea + .2;
    var shore = vec2f(0.);
    if !pond {
        shore = shore_at(at.xz);
    }
    let bank = select(max(-shore.x, 0.), p.uv.x, pond);
    let wild = shore.y;
    if bank < 3.6 && at.y >= frame.sea + .1 {
        // ponds lap at their banks
        foam += .55 * rise(0., 1., 1. - bank / (2.2 + 1.4 * noise(vec3f(at.xz / 22., frame.time * .03)).g));
    }
    if wild > .02 && bank < 200. {
        // surf
        let swell = noise(vec3f(at.xz / 70., .3 + frame.time * .006)).g;
        let b = bank + (swell - .5) * 22.;
        let line = rise(.80, .97, sin(b * .30 + frame.time * .5497787)) * exp(-b / 20.) * rise(.30, .55, swell);
        foam += wild * (rise(5., 0., b) * .8 + line * .9);
    }
    if foam > 0. {
        foam = saturate(foam * (.55 + .9 * noise(vec3f(at.xz / 9., frame.time * .05)).g));
    }
    n = normalize(n);
    if frame.map > 0u {
        switch frame.map {
            case 1u: { return vec4f(mix(vec3f(.05, .50, .84), vec3f(.12, .30, .38), look), 0.); }
            case 2u: { return vec4f(n.xzy * .5 + .5, 0.); }
            default: { return vec4f(.92, .98, 1., 0.); }
        }
    }

    let sun = sunlight(at, vec3f(0., 1., 0.), false) * cloud_shadow(at);
    let direct = max(dot(n, frame.sun), 0.);
    let mirror = .02 + .98 * fifth(1. - max(dot(n, eye), 0.));
    var r = reflect(-eye, n);
    r.y = abs(r.y);
    let e = mirrored(r, .12);
    let sparkle = gleam(max(dot(n, normalize(eye + frame.sun)), 0.), .16) * .25;
    let shoal = mix(exp(-bank / 13.), exp(-bank / 46.) * 1.05, wild);
    var col = vec3f(0.);
    if look < .999 {
        let light = frame.sun_light[0].rgb;
        let sky = frame.sky_light[0].rgb;
        var c = mix(vec3f(0., .235, .61), vec3f(.004, .36, .74), rise(-.10, .22, n.x + n.z * .5) * .8);
        c = mix(c, mix(vec3f(.05, .52, .82), vec3f(.16, .66, .86), wild), shoal * mix(.5, .85, wild));
        c *= light * (direct * .55 * mix(.45, 1., sun) + .28) + sky * .62;
        c = mix(c, .9 * (light * direct * sun + sky), foam * .85);
        c += e * mirror * .30 + light * min(sparkle, 3.) * .05 * near * sun;
        col += c * (1. - look);
    }
    if look > .001 {
        let light = frame.sun_light[1].rgb;
        let sky = frame.sky_light[1].rgb;
        let clear = mix(vec3f(.03, .115, .115), vec3f(.045, .24, .225), wild);
        let murky = .22 * rise(.35, .7, noise(vec3f(at.xz / 260., .4)).r);
        var c = mix(vec3f(.006, .043, .062), clear, shoal * .8 + murky);
        c = mix(c, vec3f(.30, .30, .20), wild * rise(12., 0., bank) * .7);
        c *= (light * direct * mix(.4, 1., sun) + sky * 1.3) * 1.5;
        c = mix(c, .75 * (light * direct * sun + sky), foam * .7);
        c += e * mirror * (1. - foam) + light * min(sparkle, 8.) * mirror * 3. * near * sun;
        col += c * look;
    }
    col += rim * vec3f(.6, .8, 1.);
    let mirrors = mirror * mix(.5, 1., look) * (1. - foam);
    return water_mirrors(haze(col, at, eye, look), look, saturate(mirrors * 1.3 + .04));
}
