// How somebody stands, walks or sits. Every corner of a figure hangs on one or two of its 23 bones, and the texture `poses` knows
// how each of these is turned at 64 moments of every movement. The program puts the numbers of the skeleton in front of this
// file: BONES, PHASES, CLIPS (how many movements there are), RIDE (the one of a cyclist), REST (the joints of the figure at rest),
// and ARM_X and ARM_Y (which way its left arm points).

// The bones that do more than to carry what hangs on them.
const NECK = 3u;
const HEAD = 4u;
const LEFT_HAND = 7u;
const RIGHT_HAND = 10u;
const SKIRT_FRONT = 21u;
const SKIRT_BACK = 22u;

/// How far along somebody is in the two movements they follow: one goes with the distance walked, the other with a clock.
struct Moment {
    stride: f32,
    clock: f32,
}

struct Bone {
    turn: vec4f,    // away from how it lies at rest, as a quaternion
    joint: vec4f,   // where its joint is. For hands then how far the fingers are bent, for the skirt whether somebody sits
}

fn bone_in(clip: f32, u: f32, bone: u32) -> Bone {
    let row = (clip * f32(BONES) + f32(bone)) * 2.0;
    let rows = CLIPS * f32(BONES) * 2.0;
    let x = u + 0.5 / PHASES;
    let turn = textureSampleLevel(poses, around, vec2f(x, (row + 0.5) / rows), 0.0);
    let joint = textureSampleLevel(poses, around, vec2f(x, (row + 1.5) / rows), 0.0);
    return Bone(normalize(turn), joint);
}

/// Somewhere between the two movements. `extra` says which these are, and then what share the second one has.
fn bone_at(c: Corner, bone: u32, at: Moment) -> Bone {
    let share = c.extra.z;
    if share <= 0.001 {
        return bone_in(c.extra.x, at.stride, bone);
    }
    let second = bone_in(c.extra.y, at.clock, bone);
    if share > 0.999 {
        return second;
    }
    let first = bone_in(c.extra.x, at.stride, bone);
    let nearer = select(second.turn, -second.turn, dot(first.turn, second.turn) < 0.0); // both stand for the same turn
    return Bone(normalize(mix(first.turn, nearer, share)), mix(first.joint, second.joint, share));
}

fn turned_by(q: vec4f, v: vec3f) -> vec3f {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

/// Somebody looks aside: the bone turns on by twice this angle.
fn looking_aside(q: vec4f, angle: f32) -> vec4f {
    return cos(angle) * q + sin(angle) * vec4f(q.z, q.w, -q.x, -q.y);
}

fn turn_in_plane(angle: f32) -> mat2x2f {
    let c = cos(angle);
    let s = sin(angle);
    return mat2x2f(c, -s, s, c);
}

/// Fingers close in a spiral from the knuckles, which gets a little shorter the tighter it is. `side` is 1 for the left hand.
fn curled(at: Placed, side: f32, angle: f32) -> Placed {
    let knuckles = vec2f(side * ARM_X, ARM_Y) * 0.084;
    let finger = turn_in_plane(side * angle) * (at.position.xy - knuckles) / (1.0 + 0.13 * angle * angle);
    let normal = turn_in_plane(side * (angle + atan(angle))) * at.normal.xy;
    return Placed(vec3f(knuckles + finger, at.position.z), vec3f(normal, at.normal.z));
}

/// The skirt of somebody who sits lies round both thighs: broad and flat, the more so towards the knees.
fn over_the_lap(at: Placed, c: Corner, sitting: f32) -> Placed {
    let p = at.position;
    let down = clamp(-p.y / 0.43, 0.0, 1.2);
    let lining = dot(at.normal.xz, p.xz) < 0.0;
    let thick = select(0.0, 0.014, c.what.y == TOP && c.what.w != DRESS); // coats lie over whatever is worn below
    let size = (mix(vec2f(0.188, 0.113), vec2f(0.216, 0.081), down) + thick) * select(1.0, 0.94, lining);
    let way = normalize(p.xz / vec2f(0.165, 0.115) + 1e-5);
    let laid = mix(p.xz, sign(way) * pow(abs(way), vec2f(0.6)) * size, sitting);
    let outward = sign(way) * pow(abs(way), vec2f(1.4)) / size * select(1.0, -1.0, lining);
    let normal = mix(at.normal, normalize(vec3f(outward.x, 0.0, outward.y)), 0.8 * sitting);
    return Placed(vec3f(laid.x, p.y, laid.y), normalize(normal));
}

/// Coats and dresses reach over the lap, and so do skirts.
fn has_skirt(c: Corner) -> bool {
    let style = c.what.w;
    return (c.what.y == TOP && (style == COAT || style == DRESS || style == TRENCH)) || (c.what.y == LEGS && style == SKIRT);
}

/// Where one of its bones would take a corner.
fn carried(c: Corner, number: u32, at: Moment) -> Placed {
    let bone = bone_at(c, number, at);
    let look = c.extra.w;
    var turn = bone.turn;
    var part = Placed(c.position - REST[number], c.normal.xyz);
    switch number {
        case NECK: {
            turn = looking_aside(turn, look * 0.22);
        }
        case HEAD: {
            turn = looking_aside(turn, look * 0.5);
            part.position *= mix(1.24, 1.0, ease(0.60, 0.92, c.shape.x)); // the heads of children are larger
        }
        case LEFT_HAND, RIGHT_HAND: {
            if c.what.y == SKIN && c.what.z > 0u {
                part = curled(part, select(-1.0, 1.0, number == LEFT_HAND), bone.joint.w * f32(c.what.z) / 255.0);
            }
        }
        case SKIRT_FRONT, SKIRT_BACK: {
            if bone.joint.w > 0.0 && has_skirt(c) {
                part = over_the_lap(part, c, bone.joint.w);
            }
        }
        default: {}
    }
    return Placed(turned_by(turn, part.position) + bone.joint.xyz, turned_by(turn, part.normal));
}

/// Where a corner is while the figure moves, before that has its place in the city.
fn posed(c: Corner, at: Moment) -> Placed {
    let first = carried(c, c.more.x, at);
    let share = f32(c.more.z) / 255.0;
    if share <= 0.004 {
        return first;
    }
    let second = carried(c, c.more.y, at);
    return Placed(mix(first.position, second.position, share), mix(first.normal, second.normal, share));
}

/// The corner relative to the camera, and the direction it faces.
fn place_folk(c: Corner, at: Moment) -> Placed {
    var figure = posed(c, at);
    var slope = c.light.w;
    if slope != 0.0 && c.extra.x != RIDE {
        // on stairs people stay upright, and the foot ahead stands higher or lower than the one behind
        figure.position.y += slope * figure.position.z * ease(0.90, 0.15, figure.position.y);
        slope = 0.0;
    }
    let placed = sized_and_turned(figure, c, slope);
    return Placed(placed.position + c.place.xyz, placed.normal);
}

/// How fast the clock of somebody goes who stands or sits, in rounds of a movement each second. Nobody's is quite like another's.
fn pace_of_clock(c: Corner) -> f32 {
    return 0.095 + 0.03 * fract(c.shape.y * 7.7);
}

fn moment_now(c: Corner) -> Moment {
    return Moment(c.shape.w, frame.time * pace_of_clock(c) + c.shape.y * 31.0);
}
