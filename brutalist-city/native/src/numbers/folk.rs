//! How people move, and the nets of everybody and of everything they carry, at every level of detail.

use super::Out;
use brutalist_city::body::{self, Net, Vertex};
use brutalist_city::clips::Clip;
use brutalist_city::gait::{self, bicycle};

pub fn numbers(out: &mut Out) {
    let poses = gait::bake();
    let size = [f64::from(poses.width), f64::from(poses.height)];
    out.floats("poses", size.into_iter().chain(poses.texels.iter().flatten().map(|&v| f64::from(v))));
    out.floats("rest", gait::REST.iter().chain([&gait::ARM]).flat_map(|p| p.to_array()));
    let [pedals, saddle, grip] = [bicycle::PEDALS, bicycle::SADDLE, bicycle::GRIP].map(|p| p.to_array());
    out.floats("bicycle", pedals.into_iter().chain([bicycle::CRANK]).chain(saddle).chain(grip));
    let clips = Clip::ALL.iter().flat_map(|clip| [clip.stride().0, clip.stride().1, clip.seconds()]);
    out.floats("clips", clips);
    for (i, levels) in body::crowd().iter().enumerate() {
        for (level, net) in levels.iter().enumerate() {
            write_net(out, &format!("{i}/{level}"), net);
        }
    }
}

fn write_net(out: &mut Out, name: &str, net: &Net) {
    let floats = net.verts.iter().flat_map(|v| v.pos.into_iter().chain(v.uv).chain([v.tag, v.one]));
    out.floats(&format!("{name}/floats"), floats.map(f64::from));
    let bytes = |v: &Vertex| {
        let [x, y, z] = v.normal.map(|n| (n as u8).wrapping_add(128));
        [x, y, z, v.open, v.mat, v.part, v.bend, v.style, v.bones[0], v.bones[1], v.share, v.unused]
    };
    out.bytes(&format!("{name}/bytes"), &net.verts.iter().flat_map(bytes).collect::<Vec<_>>());
    out.floats(&format!("{name}/index"), net.index.iter().map(|&i| f64::from(i)));
}
