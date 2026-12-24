//! Every small thing at every level of detail, how far each level reaches, and the tables of vehicles.

use super::Out;
use brutalist_city::builder::Vertex;
use brutalist_city::fleet::{BIKE, FLEET, PARKED, Vehicle, bus};
use brutalist_city::gait::bicycle::{CRANK, GRIP, PEDALS, SADDLE};
use brutalist_city::kinds::Kind;
use brutalist_city::props;

pub fn numbers(out: &mut Out) {
    for (i, (kind, levels)) in Kind::ALL.into_iter().zip(props::build()).enumerate() {
        let name = format!("{kind:?}").to_lowercase();
        let info = props::info(kind);
        out.floats(
            &format!("{name}/info"),
            [i as f64, f64::from(info.shade)].into_iter().chain(info.reach.iter().copied()),
        );
        for (level, model) in levels.iter().enumerate() {
            let at = format!("{name}/{level}");
            out.chunk(&at, &model.mesh);
            out.floats(&format!("{at}/clear and radius"), [f64::from(model.clear), model.radius]);
            out.floats(&format!("{at}/codes"), model.mesh.verts.iter().flat_map(codes));
        }
    }
    out.floats("fleet", FLEET.iter().flat_map(vehicle));
    out.floats("bikes", vehicle(&BIKE));
    out.floats("parked", PARKED.map(|kind| f64::from(kind as u8)));
    out.floats("bus seats", bus::seats().into_iter().flatten());
    out.floats("bus door", [bus::DOOR]);
    out.floats("bicycle", [PEDALS.y, PEDALS.z, CRANK, SADDLE.y, SADDLE.z, GRIP.x, GRIP.y, GRIP.z]);
}

/// What a face is made of and what moves it. A list of bytes may be off by one here and there; these may not.
fn codes(v: &Vertex) -> [f64; 6] {
    [v.mat, v.seed, v.hang, v.flags, v.light[0], v.light[1]].map(f64::from)
}

fn vehicle(v: &Vehicle) -> [f64; 12] {
    let Vehicle { kind, share, length, width, wheelbase, speed, acc, dip, seat: [x, y, z], company } = *v;
    let company = f64::from(u8::from(company));
    [f64::from(kind as u8), share, length, width, wheelbase, speed, acc, dip, x, y, z, company]
}
