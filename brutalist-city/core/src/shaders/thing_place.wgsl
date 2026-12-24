// Where a corner of a thing ends up: wheels turn and steer, bodies dip and lean, doors slide, and leaves sway in the wind.

// How a part moves by itself, `more.x` of a corner. Anything else is a body on its springs.
const FRONT_WHEEL = 1u;
const REAR_WHEEL = 2u;
const PEDALS = 4u;
const BUS_DOOR = 5u;

/// Goes round with the way that the thing has rolled, about the hub. Front wheels then turn into the bend.
fn rolling(at: Placed, c: Corner) -> Placed {
    let hub = vec3f(f32(c.more.y) * 0.01 - 1.28, f32(c.more.z) * 0.005, f32(c.more.w) * 0.05 - 6.4);
    var angle = c.shape.w * 1.282283; // pedals go round once in 4.9 meters
    if c.more.x != PEDALS {
        angle = c.shape.w / hub.y; // and a wheel, which stands on the road, as fast as its size asks for
    }
    let roll = pitch(-angle);
    var p = roll * (at.position - hub);
    var n = roll * at.normal;
    if c.more.x == FRONT_WHEEL {
        let steering = yaw(c.extra.x);
        p = steering * p;
        n = steering * n;
    }
    return Placed(p + hub, n);
}

/// A leaf of the door of a bus is drawn in first and then slides aside, one half to the front and one to the back.
fn sliding(p: vec3f, c: Corner) -> vec3f {
    let way = ease(0.0, 1.0, fract(c.extra.w) / 0.98) * 0.34;
    let aside = select(-way, way, f32(c.more.z) * 0.005 > 0.4);
    return p + vec3f(min(way, 0.17) * 2.0, 0.0, aside);
}

/// Braking makes the nose dip and a bend makes the body lean: a small turn about a point .35 m above the road.
fn leaning(at: Placed, c: Corner) -> Placed {
    let turn = vec3f(c.extra.y, 0.0, -c.extra.z);
    let middle = vec3f(0.0, 0.35, 0.0);
    let p = at.position - middle;
    return Placed(p + cross(turn, p) + middle, at.normal + cross(turn, at.normal));
}

/// How far the wind pushes a leaf: slowly to and fro with the whole plant, and a quick flutter of its own.
fn push_of_wind(p: vec3f, c: Corner, softness: f32) -> vec2f {
    let time = frame.time;
    let own = c.shape.y * 40.0;
    let sway = vec2f(0.8, 0.45) * (0.35 + 0.65 * sin(time * 0.7 + own));
    let flutter = vec2f(sin(time * 2.1 + p.y * 0.7 + own + p.x), cos(time * 1.7 + p.y * 0.6 + own + p.z)) * 0.45;
    let farthest = min(0.30, 0.045 * c.shape.x * (1.0 + length(c.position) * 0.6));
    return (sway + flutter) * softness * frame.wind * farthest;
}

/// The corner relative to the camera, and the direction it faces.
fn place_thing(c: Corner) -> Placed {
    var at = Placed(c.position, c.normal.xyz);
    switch c.more.x {
        case FRONT_WHEEL, REAR_WHEEL, PEDALS: {
            at = rolling(at, c);
        }
        case BUS_DOOR: {
            at.position = sliding(at.position, c);
        }
        default: {
            if c.extra.y != 0.0 || c.extra.z != 0.0 {
                at = leaning(at, c);
            }
        }
    }
    at = sized_and_turned(at, c, c.light.w);
    let softness = f32(c.what.z) / 255.0;
    if softness > 0.0 && c.light.x < 0.0 { // no wind indoors
        let push = push_of_wind(at.position, c, softness);
        at.position += vec3f(push.x, 0.0, push.y);
    }
    at.position += c.place.xyz;
    return at;
}
