//! Runs the generator stage by stage and lists all numbers it makes, for `tools/numbers.mjs` to compare with those of
//! the original. A stage can also start from what the original made of the stages before it. The names of all lists are
//! those of `tools/harness.js`.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::actors;
use crate::draw::*;
use crate::land;
use crate::leaves::Leaves;
use crate::people::{Folk, People};
use crate::prelude::*;
use crate::probe;
use crate::river::{River, RiverGrid};
use crate::roads::*;
use crate::street::*;
use crate::traffic::{Traffic, Trail, Vehicle};
use crate::vehicles::{self, Cars};
use crate::walks::*;
use crate::world::Amount;

/// Numbers and records by name, in a file that both sides read and write.
#[derive(Default)]
pub struct Dump {
    pub json: Map<String, Value>,
    arrays: Vec<(String, &'static str, usize, Vec<u8>)>,
    at: HashMap<String, usize>,
}
/// A kind of number that a list can hold.
pub trait Num: bytemuck::Pod {
    const NAME: &'static str;
}
macro_rules! nums {
    ($($t:ident)*) => { $(impl Num for $t { const NAME: &'static str = stringify!($t); })* };
}
nums!(f32 f64 i32 u32 u16 u8 i8);
const KINDS: [&str; 7] = ["f32", "f64", "i32", "u32", "u16", "u8", "i8"];

impl Dump {
    pub fn read(file: &str) -> Self {
        let b = std::fs::read(file).unwrap();
        let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        let mut head: Value = serde_json::from_slice(&b[8..8 + n]).unwrap();
        let start = 8 + n.next_multiple_of(8);
        let mut d = Self { json: serde_json::from_value(head["json"].take()).unwrap(), ..Self::default() };
        for a in head["arrays"].as_array().unwrap() {
            let (name, kind) = (a[0].as_str().unwrap(), a[1].as_str().unwrap());
            let (len, off) = (a[2].as_u64().unwrap() as usize, a[3].as_u64().unwrap() as usize);
            let kind = KINDS.into_iter().find(|k| *k == kind).unwrap();
            let size = kind[1..].parse::<usize>().unwrap() / 8;
            d.add(name.into(), kind, len, b[start + off..start + off + len * size].to_vec());
        }
        d
    }
    fn add(&mut self, name: String, kind: &'static str, len: usize, data: Vec<u8>) {
        self.at.insert(name.clone(), self.arrays.len());
        self.arrays.push((name, kind, len, data));
    }
    /// Writes the lists, and what `more` adds to the header.
    pub fn write(&self, file: &str, mut more: Map<String, Value>) {
        let (mut list, mut data) = (Vec::new(), Vec::new());
        for (name, kind, len, bytes) in &self.arrays {
            list.push(json!([name, kind, len, data.len()]));
            data.extend(bytes);
            data.resize(data.len().next_multiple_of(8), 0);
        }
        more.insert("arrays".into(), list.into());
        more.insert("json".into(), self.json.clone().into());
        let head = serde_json::to_vec(&more).unwrap();
        let mut out = vec![0; 8];
        out[..4].copy_from_slice(&(head.len() as u32).to_le_bytes());
        out.extend(&head);
        out.resize(8 + head.len().next_multiple_of(8), 0);
        out.extend(data);
        std::fs::write(file, out).unwrap();
    }
    pub fn put<T: Num>(&mut self, name: impl Into<String>, v: &[T]) {
        self.add(name.into(), T::NAME, v.len(), bytemuck::cast_slice(v).to_vec());
    }
    pub fn say(&mut self, name: impl Into<String>, v: impl Serialize) {
        self.json.insert(name.into(), serde_json::to_value(v).unwrap());
    }
    pub fn has(&self, name: &str) -> bool {
        self.at.contains_key(name)
    }
    /// A list, empty if there is none of this name.
    pub fn get<T: Num>(&self, name: &str) -> Vec<T> {
        let Some(&i) = self.at.get(name) else { return Vec::new() };
        let (_, kind, len, data) = &self.arrays[i];
        assert_eq!(*kind, T::NAME, "{name}");
        let mut v = vec![T::zeroed(); *len];
        bytemuck::cast_slice_mut(&mut v).copy_from_slice(data);
        v
    }
    pub fn record<T: DeserializeOwned>(&self, name: &str) -> T {
        let v = self.json.get(name).cloned().unwrap_or(Value::Null);
        serde_json::from_value(v).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    /// A shape, or what was added to one after the first `from` corners and indices.
    pub fn buf(&mut self, name: &str, b: &Buf, from: (usize, usize)) {
        let v = &b.v[from.0..];
        if v.is_empty() {
            return;
        }
        self.put(format!("{name}/pos"), &v.iter().flat_map(|v| v.pos).collect::<Vec<_>>());
        self.put(format!("{name}/nor"), &v.iter().flat_map(|v| v.nor).collect::<Vec<_>>());
        self.put(format!("{name}/uv"), &v.iter().flat_map(|v| v.uv).collect::<Vec<_>>());
        self.put(format!("{name}/mat"), &v.iter().flat_map(|v| v.mat).collect::<Vec<_>>());
        self.put(format!("{name}/col"), &v.iter().flat_map(|v| v.col).collect::<Vec<_>>());
        self.put(format!("{name}/idx"), &b.idx[from.1..]);
    }
    pub fn builder(&mut self, name: &str, b: &Builder, from: &Sizes) {
        for (k, c) in &b.chunks {
            let f = from.get(k).copied().unwrap_or_default();
            self.buf(&format!("{name}/{},{}", k[0], k[1]), c, f);
        }
    }
    fn read_builder(&self, name: &str, size: f64) -> Builder {
        let mut b = Builder::new(size);
        for key in self.at.keys() {
            let Some(k) = key.strip_prefix(name).and_then(|k| k.strip_prefix('/')?.strip_suffix("/pos")) else {
                continue;
            };
            let (x, z) = k.split_once(',').unwrap();
            let k: [f64; 2] = [x, z].map(|v| v.parse().unwrap());
            let list = |what: &str| format!("{name}/{x},{z}/{what}");
            let (pos, nor, uv) = (self.get::<f32>(key), self.get::<i8>(&list("nor")), self.get::<f32>(&list("uv")));
            let (mat, col) = (self.get::<u8>(&list("mat")), self.get::<u8>(&list("col")));
            let buf = b.at((k[0] + 0.5) * size, (k[1] + 0.5) * size).buf();
            buf.v = (0..pos.len() / 3)
                .map(|i| Vertex {
                    pos: std::array::from_fn(|c| pos[i * 3 + c]),
                    nor: std::array::from_fn(|c| nor[i * 4 + c]),
                    uv: std::array::from_fn(|c| uv[i * 2 + c]),
                    mat: std::array::from_fn(|c| mat[i * 4 + c]),
                    col: std::array::from_fn(|c| col[i * 4 + c]),
                })
                .collect();
            buf.idx = self.get(&list("idx"));
        }
        b
    }
    pub fn trees(&mut self, name: &str, trees: &[Tree]) {
        let row = |t: &Tree| [t.x, t.z, t.s, t.kind as f64, t.r, t.y.unwrap_or(f64::NAN), f64::from(t.gone)];
        let rows: Vec<f64> = trees.iter().flat_map(row).collect();
        self.put(name, &rows);
    }
    fn read_trees(&self, name: &str) -> Vec<Tree> {
        let tree = |t: &[f64]| {
            let y = (!t[5].is_nan()).then_some(t[5]);
            Tree { x: t[0], z: t[1], s: t[2], kind: t[3] as u8, r: t[4], y, gone: t[6] > 0.0 }
        };
        self.get::<f64>(name).chunks(7).map(tree).collect()
    }
    fn field(&mut self, name: &str, f: &Field) {
        if !f.a.is_empty() {
            self.put(name, &f.a);
            self.say(name, (f.x0, f.z0, f.cell, f.nx, f.nz));
        }
    }
    fn read_field(&self, name: &str) -> Field {
        let (x0, z0, cell, nx, nz) = self.record(name);
        Field { x0, z0, cell, nx, nz, a: self.get(name) }
    }

    pub fn mesh(&mut self, name: &str, m: &Mesh<TreeVertex>) {
        self.put(format!("{name}/pos"), &m.v.iter().flat_map(|v| v.pos).collect::<Vec<_>>());
        self.put(format!("{name}/nor"), &m.v.iter().flat_map(|v| v.nor).collect::<Vec<_>>());
        self.put(format!("{name}/uv"), &m.v.iter().flat_map(|v| v.uv).collect::<Vec<_>>());
        self.put(format!("{name}/idx"), &m.idx);
    }
    pub fn leaf(&mut self, name: &str, m: &Mesh<LeafVertex>) {
        self.put(format!("{name}/pos"), &m.v.iter().flat_map(|v| v.pos).collect::<Vec<_>>());
        self.put(format!("{name}/off"), &m.v.iter().flat_map(|v| v.off).collect::<Vec<_>>());
        self.put(format!("{name}/nor"), &m.v.iter().flat_map(|v| v.nor).collect::<Vec<_>>());
        self.put(format!("{name}/uv"), &m.v.iter().flat_map(|v| v.uv).collect::<Vec<_>>());
        self.put(format!("{name}/idx"), &m.idx);
    }
    fn things(&mut self, name: &str, list: &[Thing]) {
        if !list.is_empty() {
            self.put(format!("{name}/iA"), &list.iter().flat_map(|t| t.a).collect::<Vec<_>>());
            self.put(format!("{name}/iB"), &list.iter().flat_map(|t| t.b).collect::<Vec<_>>());
            self.put(format!("{name}/iCol"), &list.iter().flat_map(|t| t.col).collect::<Vec<_>>());
        }
    }
    fn figures(&mut self, name: &str, list: &[Figure]) {
        if !list.is_empty() {
            self.put(format!("{name}/iA"), &list.iter().flat_map(|t| t.a).collect::<Vec<_>>());
            self.put(format!("{name}/iB"), &list.iter().flat_map(|t| t.b).collect::<Vec<_>>());
            self.put(format!("{name}/iC"), &list.iter().flat_map(|t| t.c).collect::<Vec<_>>());
            self.put(format!("{name}/iD"), &list.iter().flat_map(|t| t.d).collect::<Vec<_>>());
        }
    }
    fn placed(&mut self, name: &str, list: &[Placed], own: bool) {
        self.put(format!("{name}/m"), &list.iter().flat_map(|t| t.m.into_iter().flatten()).collect::<Vec<_>>());
        if own {
            self.put(format!("{name}/own"), &list.iter().flat_map(|t| t.own).collect::<Vec<_>>());
        }
    }

    pub fn city(&mut self, name: &str, c: &City) {
        let highways: Vec<_> = c
            .highways
            .iter()
            .map(|h| json!({ "path": line_data(&h.path), "lanes": h.lanes, "w": h.w, "n": h.n }))
            .collect();
        let cruises: Vec<_> = c
            .cruises
            .iter()
            .map(|l| json!({ "kind": l.kind, "path": line_data(&l.path), "v": l.v, "s0": l.s0, "scale": l.scale }))
            .collect();
        let v = json!({
            "sea": c.sea, "trains": c.trains, "stations": c.stations, "circles": c.circles, "tops": c.tops,
            "ponds": c.ponds, "lakes": c.lakes, "streets": c.streets, "walks": c.walks, "lots": c.parked_cars,
            "views": c.views, "highways": highways, "bores": c.bores, "lanes": cruises,
            "moored": c.moored, "wheel": c.wheel, "turbines": c.turbines, "mills": c.mills,
        });
        self.json.insert(format!("{name}/city"), v);
        self.trees(&format!("{name}/trees"), &c.trees);
        self.builder(&format!("{name}/B"), &c.b, &Sizes::new());
        self.builder(&format!("{name}/G"), &c.g, &Sizes::new());
    }
    fn context(&mut self, name: &str, cx: &Ctx) {
        let [track, road] = [&cx.track, &cx.road].map(|l| l.as_deref().map(line_data));
        let Some(land) = &cx.land else {
            self.say(format!("{name}/context"), json!({ "track": track, "road": road }));
            return;
        };
        let f = &cx.facts;
        let facts = json!({
            "sink": f.sink, "steep": f.steep, "palms": f.palms, "treeStep": f.tree_step, "treeSize": f.tree_size,
            "maxTrees": f.max_trees, "streetTrees": f.street_trees, "woodTone": f.wood_tone, "pineTone": f.pine_tone,
            "card": f.card, "cardFar": f.card_far, "snow": f.snow, "crags": f.crags, "balloons": f.balloons,
            "reach": f.reach, "suns": f.suns.map(|[day, golden]| json!({ "day": day, "golden": golden })), "air": f.air,
            "arches": f.arches, "homes": f.homes, "view": (f.view.target, f.view.az, f.view.el, f.view.dist),
        });
        let flats: Vec<_> = cx.flats.iter().map(|f| json!({ "x": f.x, "z": f.z, "r": f.r, "h": f.h })).collect();
        let keep: Vec<_> = cx.keep.borrow().iter().map(|k| [k.x, k.z, k.r]).collect();
        self.say(
            format!("{name}/context"),
            json!({
                "facts": facts, "track": track, "road": road, "flats": flats, "keep": keep, "gates": &*cx.gates.borrow(),
                "paved": cx.paved,
            }),
        );
        self.field(&format!("{name}/d"), &cx.d);
        self.field(&format!("{name}/t"), &cx.t);
        self.field(&format!("{name}/built"), &cx.built);
        self.field(&format!("{name}/ground"), &land.ground);
        self.put(format!("{name}/drop"), &land.drop);
        self.put(format!("{name}/mend"), &land.mend);
        for (i, g) in cx.grids.iter().enumerate() {
            self.put(format!("{name}/grid{i}/p"), &g.p.iter().flatten().copied().collect::<Vec<f64>>());
            self.put(format!("{name}/grid{i}/h"), &g.h);
            self.put(format!("{name}/grid{i}/st"), &g.state.iter().map(|v| *v as i32).collect::<Vec<_>>());
            self.put(format!("{name}/grid{i}/reg"), &g.region);
        }
    }

    /// The city as the original built it, and a context that remembers what it answered.
    fn read_city(&self, id: PlaceId, seed: f64) -> (City, Ctx) {
        let v = &self.json["lay/city"];
        let line = |v: &Value| -> Option<Path> {
            let p: Vec<P3> = serde_json::from_value(v.get("p")?.clone()).unwrap();
            let path = if v["closed"] == json!(true) { Path::closed(p) } else { Path::new(p) };
            Some(Path { len: v["s"].as_array()?.last()?.as_f64()?, s: of(v, "s"), ..path })
        };
        fn of<T: DeserializeOwned>(v: &Value, k: &str) -> T {
            serde_json::from_value(v[k].clone()).unwrap_or_else(|e| panic!("{k}: {e}"))
        }
        let mut c = City::new(id, seed, Rng::new(seed));
        c.sea = of(v, "sea");
        c.trains = of(v, "trains");
        c.stations = of(v, "stations");
        c.circles = of(v, "circles");
        c.tops = of(v, "tops");
        c.ponds = of(v, "ponds");
        c.lakes = of(v, "lakes");
        c.streets = of(v, "streets");
        c.walks = of(v, "walks");
        c.parked_cars = of(v, "lots");
        c.views = of(v, "views");
        c.bores = of(v, "bores");
        c.moored = of(v, "moored");
        c.wheel = of(v, "wheel");
        c.turbines = of(v, "turbines");
        c.mills = of(v, "mills");
        let list = |k: &str| v[k].as_array().unwrap().clone();
        c.highways = list("highways")
            .iter()
            .map(|h| Highway { path: line(&h["path"]).unwrap(), lanes: of(h, "lanes"), w: of(h, "w"), n: of(h, "n") })
            .collect();
        c.cruises = list("lanes")
            .iter()
            .map(|l| Cruise {
                kind: of(l, "kind"),
                path: line(&l["path"]).unwrap(),
                v: of(l, "v"),
                s0: of(l, "s0"),
                scale: l["scale"].as_f64().unwrap_or(1.0),
            })
            .collect();
        c.trees = self.read_trees("lay/trees");
        c.b = self.read_builder("lay/B", 640.0);
        c.g = self.read_builder("lay/G", 1280.0);

        let x = &self.json["lay/context"];
        let mut facts = Facts { sea: c.sea, ..Facts::default() };
        let f = &x["facts"];
        let set = |to: &mut f64, k: &str| {
            if let Some(v) = f[k].as_f64() {
                *to = v;
            }
        };
        set(&mut facts.sink, "sink");
        set(&mut facts.steep, "steep");
        set(&mut facts.palms, "palms");
        set(&mut facts.wood_tone, "woodTone");
        set(&mut facts.pine_tone, "pineTone");
        set(&mut facts.card, "card");
        set(&mut facts.card_far, "cardFar");
        set(&mut facts.snow, "snow");
        set(&mut facts.crags, "crags");
        facts.arches = f["arches"].as_bool().unwrap_or_default() || f["arches"] == json!(1);
        facts.balloons = serde_json::from_value(f["balloons"].clone()).unwrap_or_default();
        facts.suns = serde_json::from_value(json!([f["suns"]["day"], f["suns"]["golden"]])).ok();
        let dens: Vec<[f64; 3]> = self.record("dens");
        let country = |k: &str| {
            let k = format!("heard/{k}");
            self.has(&k).then(|| Heard::new(self.get::<f64>(&k).chunks(4).map(|r| ([r[0], r[1], r[2]], r[3]))))
        };
        let mut cx = Ctx::new(Rc::new(Recorded {
            facts,
            dens: Heard::new(dens.iter().map(|h| ([h[0], h[1], 0.0], h[2]))),
            hill: country("hill"),
            wood: country("wood"),
            field: country("field"),
        }));
        cx.track = line(&x["track"]).map(Rc::new);
        cx.road = line(&x["road"]).map(Rc::new);
        if id == PlaceId::River {
            let river = River::draw(&mut Rng::new(seed), seed == DEFAULT_SEED);
            cx.river = Some(Rc::new(RiverGrid::of(river)));
        } else {
            cx.d = self.read_field("lay/d");
            cx.t = self.read_field("lay/t");
            cx.built = self.read_field("lay/built");
            cx.paved = of(x, "paved");
            let flat = |f: &Value| Flat { x: of(f, "x"), z: of(f, "z"), r: of(f, "r"), h: of(f, "h") };
            cx.flats = x["flats"].as_array().unwrap().iter().map(flat).collect();
            let ground = self.read_field("lay/ground");
            cx.land = Some(Land { ground, drop: self.get("lay/drop"), mend: self.get("lay/mend"), bed: None });
        }
        (c, cx)
    }

    fn net(&mut self, n: &RoadNet) {
        self.say("net/n", (n.tracks.len(), n.cells));
        let point = |q: &Point| [q.p[0], q.p[1], q.p[2], q.d[0], 0.0, q.d[1]];
        self.put("net/pts", &n.points.iter().flat_map(point).collect::<Vec<_>>());
        self.put("net/outs", &column(&n.outs, |t| *t as i32));
        self.put("net/cf_t", &column(&n.conflicts, |c| c.way as i32));
        self.put("net/cf_b", &column(&n.conflicts, |c| c.until));
        for (k, name) in WHOLE.into_iter().enumerate() {
            self.put(format!("net/{name}"), &column(&n.tracks, |t| whole(t)[k]));
        }
        for (k, name) in FLOAT.into_iter().enumerate() {
            self.put(format!("net/{name}"), &column(&n.tracks, |t| float(t)[k]));
        }
        self.say("net/arms", &n.arms);
        self.say("net/junctions", &n.junctions);
        self.say("net/zebras", &n.zebras);
        self.say("net/edges", &n.edges);
    }
    fn read_net(&self) -> RoadNet {
        let (n, cells) = self.record::<(usize, usize)>("net/n");
        let whole = WHOLE.map(|name| self.get::<i32>(&format!("net/{name}")));
        let float = FLOAT.map(|name| self.get::<f32>(&format!("net/{name}")));
        let conflicts = self.get::<i32>("net/cf_t").into_iter().zip(self.get("net/cf_b"));
        RoadNet {
            tracks: (0..n).map(|t| track(whole.each_ref().map(|l| l[t]), float.each_ref().map(|l| l[t]))).collect(),
            points: self.get("net/pts").chunks(6).map(|q| Point { p: [q[0], q[1], q[2]], d: [q[3], q[5]] }).collect(),
            outs: column(&self.get::<i32>("net/outs"), |t| *t as u32),
            conflicts: conflicts.map(|(way, until)| Conflict { way: way as u32, until }).collect(),
            cells,
            arms: self.record("net/arms"),
            junctions: self.record("net/junctions"),
            zebras: self.record("net/zebras"),
            edges: self.record("net/edges"),
        }
    }
    fn ways(&mut self, net: &RoadNet, ways: &Ways) {
        self.say("ways/lost", &ways.lost);
        self.say("ways/open", net.zebras.iter().map(|z| z.open).collect::<Vec<_>>());
        self.say("ways/w", &ways.w);
    }
    fn read_ways(&self, city: &City, net: &mut RoadNet) -> Ways {
        for (z, open) in net.zebras.iter_mut().zip(self.record::<Vec<bool>>("ways/open")) {
            z.open = open;
        }
        Ways::of(self.record("ways/w"), self.record("ways/lost"), &city.streets)
    }
    fn kit(&mut self, kit: &Kit, net: &RoadNet) {
        self.say("kit/kinds", kit.list.keys().collect::<Vec<_>>());
        for (kind, list) in &kit.list {
            let row = |o: &Prop| {
                let col = o.col.unwrap_or([-1.0; 3]);
                let m = o.more.map_or([-1.0; 5], |m| [m.j as f64, m.g as f64, m.from, m.go, m.end]);
                [&o.p[..], &o.h[..], &[o.size][..], &col[..], &m[..]].concat()
            };
            self.put(format!("kit/{kind}"), &list.iter().flat_map(row).collect::<Vec<f64>>());
        }
        let folk = |f: &Folk| [f.p[0], f.p[1], f.p[2], f.h[0], f.h[1], f.gait, f.look as f64, f.size];
        self.put("kit/folk", &kit.folk.iter().flat_map(folk).collect::<Vec<f64>>());
        self.put("kit/halts", &column(&net.tracks, |t| t.stop));
    }
    fn read_kit(&self, net: &mut RoadNet) -> Kit {
        net.tracks.iter_mut().zip(self.get("kit/halts")).for_each(|(t, s)| t.stop = s);
        let mut kit = Kit::default();
        for kind in self.record::<Vec<String>>("kit/kinds") {
            let prop = |r: &[f64]| Prop {
                p: [r[0], r[1], r[2]],
                h: [r[3], r[4], r[5]],
                size: r[6],
                col: (r[7] >= 0.0).then_some([r[7], r[8], r[9]]),
                more: (r[10] >= 0.0).then_some(Signal {
                    j: r[10] as usize,
                    g: r[11] as usize,
                    from: r[12],
                    go: r[13],
                    end: r[14],
                }),
            };
            let list = self.get::<f64>(&format!("kit/{kind}")).chunks(15).map(prop).collect();
            kit.list.insert(kind.leak(), list);
        }
        let folk =
            |f: &[f64]| Folk { p: [f[0], f[1], f[2]], h: [f[3], f[4]], gait: f[5], look: f[6] as usize, size: f[7] };
        kit.folk = self.get::<f64>("kit/folk").chunks(8).map(folk).collect();
        kit
    }
    fn traffic(&mut self, n: usize, t: &Traffic) {
        let name = |k: &str| format!("traffic/{n}/{k}");
        self.put(name("kind"), &column(&t.vehicles, |c| c.kind));
        self.put(name("l"), &column(&t.vehicles, |c| c.length() as f32));
        self.put(name("v"), &column(&t.vehicles, |c| c.v));
        self.put(name("tr"), &column(&t.vehicles, |c| c.track as i32));
        self.put(name("s"), &column(&t.vehicles, |c| c.s));
        self.put(name("brake"), &column(&t.vehicles, |c| u8::from(c.brake)));
        self.put(name("blink"), &column(&t.vehicles, |c| c.blink));
        self.put(name("wait"), &column(&t.vehicles, |c| c.wait));
        self.put(name("cell_car"), &t.cell_car);
        self.put(name("cell_ped"), &t.cell_ped);
        self.put(name("want"), &t.want);
        self.put(name("held"), &t.held);
        self.put(name("sig"), &t.sig);
        self.put(name("v0"), &column(&t.trail, |q| q.v0));
        self.put(name("ds"), &column(&t.trail, |q| q.ds));
        self.put(name("was0"), &column(&t.trail, |q| number(q.was[0])));
        self.put(name("was1"), &column(&t.trail, |q| number(q.was[1])));
        self.put(name("lat"), &column(&t.trail, |q| q.lat));
        self.put(name("lat_t"), &column(&t.trail, |q| q.lat_t));
        self.say(name("time"), [t.time, t.f]);
    }
    /// Traffic that stands still, for the parts that only look at it.
    fn read_traffic(&self) -> Traffic {
        let name = |k: &str| format!("traffic/0/{k}");
        let [v, s, wait, v0, ds, lat, lat_t] =
            ["v", "s", "wait", "v0", "ds", "lat", "lat_t"].map(|k| self.get::<f32>(&name(k)));
        let [track, was0, was1] = ["tr", "was0", "was1"].map(|k| self.get::<i32>(&name(k)));
        let (kind, brake, blink) = (self.get(&name("kind")), self.get::<u8>(&name("brake")), self.get(&name("blink")));
        let vehicle = |c: usize| Vehicle {
            track: track[c] as u32,
            s: s[c],
            v: v[c],
            wait: wait[c],
            kind: kind[c],
            brake: brake[c] > 0,
            blink: blink[c],
            granted: 0,
        };
        let trail =
            |c: usize| Trail { v0: v0[c], ds: ds[c], was: [id(was0[c]), id(was1[c])], lat: lat[c], lat_t: lat_t[c] };
        let mut t = Traffic::default();
        t.vehicles = (0..s.len()).map(vehicle).collect();
        t.trail = (0..s.len()).map(trail).collect();
        t.cell_car = self.get(&name("cell_car"));
        t.cell_ped = self.get(&name("cell_ped"));
        t.want = self.get(&name("want"));
        t.held = self.get(&name("held"));
        t.sig = self.get(&name("sig"));
        [t.time, t.f] = self.record(&name("time"));
        t
    }
}

/// One number of everything in a list.
fn column<T, N>(list: &[T], f: impl Fn(&T) -> N) -> Vec<N> {
    list.iter().map(f).collect()
}
// The original has a list for each property of the tracks. There -1 stands for none, and cells of a zebra crossing are
// the first one times 64 plus the number of further ones.
const WHOLE: [&str; 23] = [
    "p0", "m", "out0", "out_n", "cf0", "cf_n", "next", "from", "to", "jun", "left", "right", "zi", "zo", "lane",
    "gate", "fast", "port", "dead", "grp", "turn", "stage", "big",
];
const FLOAT: [&str; 7] = ["len", "v", "prio", "zr", "div", "want", "apart"];
fn number(i: Id) -> i32 {
    i.get().map_or(-1, |i| i as i32)
}
fn id(i: i32) -> Id {
    usize::try_from(i).ok().into()
}
fn whole(t: &Track) -> [i32; 23] {
    let [p0, out0, out_n, cf0, cf_n] =
        [t.points.first, t.outs.first, t.outs.n, t.conflicts.first, t.conflicts.n].map(|v| v as i32);
    let [next, from, to, jun, left, right] = [t.next, t.from, t.to, t.junction, t.left, t.right].map(number);
    let [zi, zo] = [t.enter, t.exit].map(|c| if c.is_empty() { -1 } else { (c.first * 64 + c.n - 1) as i32 });
    let [lane, gate, fast, port, dead] = [t.lane, t.gate, t.expressway, t.trucks, t.dead].map(i32::from);
    let (grp, turn, stage, big) = (t.phase.map_or(-1, i32::from), t.turn.into(), t.stage.into(), t.width as i32);
    [
        p0,
        t.points.n as i32 - 1,
        out0,
        out_n,
        cf0,
        cf_n,
        next,
        from,
        to,
        jun,
        left,
        right,
        zi,
        zo,
        lane,
        gate,
        fast,
        port,
        dead,
        grp,
        turn,
        stage,
        big,
    ]
}
fn float(t: &Track) -> [f32; 7] {
    // the ways have a distance as well there, but nobody asks for it
    [t.len, t.v, t.prio, t.entered, t.fork, t.density, if t.lane { t.apart } else { 3.3 }]
}
fn track(whole: [i32; 23], float: [f32; 7]) -> Track {
    let [p0, m, out0, out_n, cf0, cf_n, next, from, to, jun, left, right, zi, zo, lane, gate, fast, port, dead, grp, turn, stage, big] =
        whole;
    let [len, v, prio, entered, fork, density, apart] = float;
    let span = |first: i32, n: i32| Span::new(first as usize, n as usize);
    let cells = |code: i32| if code < 0 { Span::default() } else { span(code / 64, code % 64 + 1) };
    Track {
        points: span(p0, m + 1),
        len,
        v,
        lane: lane > 0,
        next: id(next),
        outs: span(out0, out_n),
        left: id(left),
        right: id(right),
        apart,
        density,
        width: [Width::Narrow, Width::Usual, Width::Wide][big as usize],
        expressway: fast > 0,
        trucks: port > 0,
        dead: dead > 0,
        stop: 0.0,
        junction: id(jun),
        from: id(from),
        to: id(to),
        turn: turn as i8,
        stage: stage as u8,
        gate: gate > 0,
        phase: u8::try_from(grp).ok(),
        prio,
        conflicts: span(cf0, cf_n),
        fork,
        enter: cells(zi),
        exit: cells(zo),
        entered,
    }
}

/// How many corners and indices each square of a builder has.
type Sizes = HashMap<[i32; 2], (usize, usize)>;
fn sizes(b: &Builder) -> Sizes {
    b.chunks.iter().map(|(k, c)| (*k, (c.v.len(), c.idx.len()))).collect()
}

/// What the original answered at spots of the plan: x, z and the slope there, where the answer depends on it.
struct Heard(HashMap<[i64; 3], f64>);
impl Heard {
    fn key([x, z, slope]: P3) -> [i64; 3] {
        [x * 1e3, z * 1e3, slope * 1e6].map(|v| round(v) as i64)
    }
    fn new(rows: impl Iterator<Item = (P3, f64)>) -> Self {
        Self(rows.map(|(at, v)| (Self::key(at), v)).collect())
    }
    /// The answer at a spot; the last digits of the question may differ.
    fn at(&self, what: &str, x: f64, z: f64, slope: f64) -> f64 {
        let k = Self::key([x, z, slope]);
        for i in 0..27 {
            let near = [i / 9, i / 3 % 3, i % 3].map(|d| [0, -1, 1][d]);
            if let Some(v) = self.0.get(&[k[0] + near[0], k[1] + near[1], k[2] + near[2]]) {
                return *v;
            }
        }
        eprintln!("the original did not ask for the {what} at {x}, {z}");
        0.0
    }
}
/// A place that only repeats what the original answered. Not every place has hills, woods and fields.
struct Recorded {
    facts: Facts,
    dens: Heard,
    hill: Option<Heard>,
    wood: Option<Heard>,
    field: Option<Heard>,
}
impl Place for Recorded {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn dens(&self, x: f64, z: f64) -> f64 {
        self.dens.at("density", x, z, 0.0)
    }
    fn hill(&self, x: f64, z: f64, _: f64) -> f64 {
        self.hill.as_ref().map_or(0.0, |h| h.at("height", x, z, 0.0))
    }
    fn wood(&self, x: f64, z: f64, _: f64, slope: f64, _: f64) -> f64 {
        self.wood.as_ref().map_or(0.0, |h| h.at("woods", x, z, slope))
    }
    fn field(&self, x: f64, z: f64, _: f64, slope: f64, _: f64) -> f64 {
        self.field.as_ref().map_or(0.0, |h| h.at("fields", x, z, slope))
    }
}
/// Level ground far from the sea, for the small cases.
struct Plain(Facts);
impl Place for Plain {
    fn facts(&self) -> &Facts {
        &self.0
    }
    fn dens(&self, _: f64, _: f64) -> f64 {
        0.6
    }
}

/// The cameras that the original looked from.
fn eyes(given: &Dump) -> Vec<Eye> {
    let list: Vec<Value> = given.record("eyes");
    let of = |v: &Value| Eye {
        p: serde_json::from_value(v["p"].clone()).unwrap(),
        dir: serde_json::from_value(v["dir"].clone()).unwrap(),
        fov: v["fov"].as_f64().unwrap(),
        aspect: v["aspect"].as_f64().unwrap(),
        planes: serde_json::from_value(v["planes"].clone()).unwrap(),
    };
    list.iter().map(of).collect()
}

/// Runs one of the small cases.
pub fn case(name: &str, seed: f64, out: &mut Dump) -> bool {
    let Some((_, run)) = crate::cases::all().into_iter().find(|c| c.0 == name) else { return false };
    let mut city = City::new(PlaceId::River, seed, Rng::new(seed + 100.0));
    let mut cx = Ctx::new(Rc::new(Plain(Facts::default())));
    let far = Frame { x0: -4352.0, z0: -4752.0, cell: 2176.0, nx: 5, nz: 5 };
    cx.d = Field::new(far, 300.0);
    cx.t = Field::new(far, 0.0);
    run(&mut city, &mut cx, out);
    out.city("case", &city);
    true
}

pub struct Job<'a> {
    pub place: PlaceId,
    pub seed: f64,
    pub run: HashSet<String>,
    pub skip: Vec<String>,
    pub much: Amount,
    pub given: &'a Dump,
}

/// Runs the stages asked for, each on top of what the original made of the others.
pub fn stages(job: &Job, out: &mut Dump) -> Map<String, Value> {
    let (given, much, seed) = (job.given, job.much, job.seed);
    let runs = |s: &str| job.run.contains(s);
    let (mut trace, mut time) = (Map::new(), Map::new());
    let mut clock = Instant::now();
    let mut start = || {
        probe::start(&job.skip);
        clock = Instant::now();
        clock
    };
    let mut stop = |s: &str, t: Instant| {
        time.insert(s.into(), json!(t.elapsed().as_secs_f64() * 1e3));
        trace.insert(
            s.into(),
            probe::take().iter().map(|e| json!([e.name, e.draws, e.corners])).collect::<Vec<_>>().into(),
        );
    };
    /// Runs a stage and keeps its time and its steps.
    macro_rules! timed {
        ($name:literal, $what:expr) => {{
            let t = start();
            let r = $what;
            stop($name, t);
            r
        }};
    }

    if runs("shapes") {
        timed!("shapes", shapes(out));
    }
    let laid = given.json.contains_key("lay/city");
    if !laid && !runs("lay") {
        return header(trace, time);
    }
    let (mut city, mut cx) = if runs("lay") {
        let r = timed!("lay", crate::world::lay(job.place, seed));
        out.city("lay", &r.0);
        out.context("lay", &r.1);
        r
    } else {
        given.read_city(job.place, seed)
    };
    let mut roofs = timed!("roofs", roof_index(&city, &cx));
    if runs("roofs") {
        look(out, &cx, &roofs);
    }
    if runs("heights") {
        let h = timed!("heights", actors::height_map(&city, &cx));
        let mut r = Rng::new(98.0);
        let at: Vec<f64> = (0..20000)
            .map(|_| (r.range(-3000.0, 3000.0), r.range(-3500.0, 2600.0)))
            .map(|(x, z)| h.at(&cx, x, z))
            .collect();
        out.put("heights/at", &at);
        out.put("heights/half", &h.half);
        out.say("heights/frame", [h.x0, h.z0, 1.0 / h.side, 1.0 / h.side]);
    }
    if runs("water") {
        let b = timed!("water", actors::water(&city, &cx));
        out.buf("water", &b, (0, 0));
    }
    if runs("shore") {
        let m = timed!("shore", land::shore_map(&cx));
        out.put("shore/half", &m.data);
        out.say("shore/size", [m.nx, m.nz]);
    }
    if runs("horizon") {
        let b = timed!("horizon", actors::horizon(&city, &cx));
        out.buf("horizon", &b, (0, 0));
    }
    if runs("actors") {
        let mut a = timed!("actors", actors::Actors::new(&city, &cx));
        for t in [0.0, 10.0, 137.5] {
            a.update(&city, &cx, t);
            for (i, s) in a.sets.iter().enumerate() {
                out.placed(&format!("actors/{t}/{i}"), &s.list, false);
            }
            out.put(format!("actors/{t}/boats"), a.boats.as_flattened());
        }
        for (i, s) in a.sets.iter().enumerate() {
            out.buf(&format!("actors/shape{i}"), &s.mesh, (0, 0));
        }
    }

    if !given.has("net/pts") && !runs("net") {
        return header(trace, time);
    }
    let mut net = if runs("net") {
        let n = timed!("net", road_net(&city));
        out.net(&n);
        n
    } else {
        given.read_net()
    };
    if runs("prune") {
        timed!("prune", prune_trees(&mut city, &cx, &net, &roofs));
        out.trees("prune/trees", &city.trees);
    } else if given.has("prune/trees") {
        city.trees = given.read_trees("prune/trees");
    }
    roofs.trees.clone_from(&city.trees);
    if runs("marks") {
        let from = sizes(&city.g);
        timed!("marks", road_marks(&mut city, &net));
        out.builder("marks/G", &city.g, &from);
    }
    if !given.json.contains_key("ways/w") && !runs("ways") {
        return header(trace, time);
    }
    let ways = if runs("ways") {
        let w = timed!("ways", walk_net(&city, &mut net, &roofs));
        out.ways(&net, &w);
        w
    } else {
        given.read_ways(&city, &mut net)
    };
    if runs("bed") {
        timed!("bed", land::bed_roads(&mut city, &mut cx, &net, &ways, much.card));
        if let Some([soft, card]) = cx.land.as_ref().and_then(|l| l.bed.as_ref()) {
            out.put("bed/soft", soft);
            out.put("bed/card", card);
        }
        out.trees("bed/trees", &city.trees);
    } else if given.has("bed/trees") {
        city.trees = given.read_trees("bed/trees");
        if let Some(land) = cx.land.as_mut().filter(|_| given.has("bed/soft")) {
            land.bed = Some([given.get("bed/soft"), given.get("bed/card")]);
        }
    }
    roofs.trees.clone_from(&city.trees);
    if runs("land") {
        let m = timed!("land", land::land_meshes(&city, &cx, much.card));
        out.buf("land/soft", &m.soft, (0, 0));
        out.builder("land/cards", &m.cards, &Sizes::new());
    }
    if !given.json.contains_key("kit/kinds") && !runs("kit") {
        return header(trace, time);
    }
    let kit = if runs("kit") {
        let from = (sizes(&city.b), sizes(&city.g));
        let k = timed!("kit", furnish(&mut city, &cx, &mut net, &ways, &roofs, seed));
        out.kit(&k, &net);
        out.trees("kit/trees", &city.trees);
        out.builder("kit/B", &city.b, &from.0);
        out.builder("kit/G", &city.g, &from.1);
        k
    } else {
        city.trees = given.read_trees("kit/trees");
        given.read_kit(&mut net)
    };
    roofs.trees.clone_from(&city.trees);
    if runs("scenes") {
        let s = timed!("scenes", scenes(&city, &cx, &net, &roofs, &kit));
        out.say("scenes/list", &s);
    }
    if runs("lamps") {
        let l = timed!("lamps", lamp_map(&kit, &net));
        out.put("lamps/data", &l.data);
        out.say("lamps/size", l.size);
    }
    if runs("groves") {
        let list = timed!("groves", actors::groves(&city.trees, much.trees));
        out.say("groves/n", list.iter().map(|g| g.list.len()).sum::<usize>());
        out.say("groves/list", list.iter().map(|g| json!({ "kind": g.kind, "n": g.list.len() })).collect::<Vec<_>>());
        for (i, g) in list.iter().enumerate() {
            out.placed(&format!("groves/{i}"), &g.list, true);
        }
    }
    let eyes = if given.json.contains_key("eyes") { eyes(given) } else { Vec::new() };
    if runs("leaves") {
        let mut l = timed!("leaves", Leaves::new(&city.trees, much.trees));
        for (i, eye) in eyes.iter().enumerate() {
            l.update(eye);
            for (k, s) in l.sets.iter().enumerate() {
                let Some(s) = s else { continue };
                out.say(format!("leaves/{i}/{k}/n"), s.list.len());
                if !s.list.is_empty() {
                    out.placed(&format!("leaves/{i}/{k}"), &s.list, true);
                }
            }
        }
    }
    if !given.json.contains_key("traffic/0/time") && !runs("traffic") {
        return header(trace, time);
    }
    let mut traffic = if runs("traffic") {
        let mut t = timed!("traffic", Traffic::new(&net, much.cars, seed));
        out.traffic(0, &t);
        for i in 1..=3 {
            for _ in 0..600 {
                t.step(&net, 1.0 / 30.0);
            }
            out.traffic(i, &t);
        }
        let mut spots = Vec::new();
        for (c, v) in t.vehicles.iter().enumerate() {
            for back in [0.6, v.length() * 0.8] {
                spots.extend(t.at(&net, c, back));
            }
        }
        out.put("traffic/at", &spots);
        t
    } else {
        given.read_traffic()
    };
    if runs("cars") {
        let mut c = timed!("cars", Cars::new(&traffic, seed));
        for (i, eye) in eyes.iter().enumerate() {
            c.update(&net, &traffic, eye);
            for (k, s) in c.sets.iter().enumerate() {
                if let Some(s) = s {
                    out.things(&format!("cars/{i}/{k}"), &s.list);
                }
            }
        }
    }
    if runs("people") {
        let mut p = timed!("people", People::new(&city, &cx, &ways, &kit, much.people, seed));
        out.say("people/n", [p.n, p.figures]);
        for (i, eye) in eyes.iter().enumerate() {
            for k in 0..90 {
                if runs("traffic") {
                    traffic.step(&net, 1.0 / 30.0);
                }
                p.update(&net, &ways, &mut traffic, eye, 1.0 / 30.0);
                if k == 0 || k == 89 {
                    out.figures(&format!("people/{i}/{k}/fine"), &p.sets.fine.list);
                    out.figures(&format!("people/{i}/{k}/plain"), &p.sets.plain.list);
                    out.figures(&format!("people/{i}/{k}/dog"), &p.sets.dog.list);
                }
            }
        }
    }
    if runs("street") {
        let mut f = timed!("street", Furniture::new(&kit));
        out.say("street/parked", f.parked);
        for (i, eye) in eyes.iter().enumerate() {
            // each view twice: as it is, and with other lights while the camera stands still
            for name in [format!("{i}"), format!("{i}still")] {
                f.update(&net, &traffic, eye);
                for s in &f.sets {
                    out.things(&format!("street/{name}/{}/0", s.kind), &s.near.list);
                    if let Some(far) = &s.far {
                        out.things(&format!("street/{name}/{}/1", s.kind), &far.list);
                    }
                }
                traffic.sig.iter_mut().for_each(|v| *v = (*v + 1) % 3);
                net.junctions.iter_mut().for_each(|j| j.off += 17.0);
            }
        }
    }
    header(trace, time)
}
fn header(trace: Map<String, Value>, time: Map<String, Value>) -> Map<String, Value> {
    [("trace", trace), ("time", time)].into_iter().map(|(name, v)| (name.into(), v.into())).collect()
}

/// A line and the distances along it, which stay as they were first measured when its heights change.
fn line_data(p: &Path) -> Value {
    json!({ "p": &p.p[..p.p.len() - usize::from(p.closed)], "closed": p.closed, "s": p.s })
}

/// Asks for roofs and lines of sight at many spots.
fn look(out: &mut Dump, cx: &Ctx, roofs: &Roofs) {
    let mut r = Rng::new(99.0);
    let mut lists: [Vec<f64>; 4] = Default::default();
    for _ in 0..20000 {
        let (x, z) = (r.range(-1800.0, 1800.0), r.range(-2000.0, 1500.0));
        lists[0].push(roofs.roof_at(cx, x, z));
        lists[1].push(roofs.tall_at(cx, x, z));
        lists[2].push(roofs.crown_at(x, z));
        let y = r.range(-1.0, 3.0);
        lists[3].push(f64::from(roofs.wet_at(x, y, z)));
    }
    for (name, list) in ["roof", "tall", "crown", "wet"].iter().zip(&lists) {
        out.put(format!("roofs/{name}"), list);
    }
    let mut rows = Vec::new();
    for _ in 0..60 {
        let (x, z) = (r.range(-1300.0, 1300.0), r.range(-1500.0, 1100.0));
        let p = [x, roofs.roof_at(cx, x, z) + 1.0, z];
        let (az, el, d) = (r.range(-3.0, 3.0), r.range(0.15, 0.8), r.range(60.0, 500.0));
        let hidden = roofs.hidden(cx, p, az, el, d);
        let how = Facing { top: 0.4, now: Some(az + 0.3), n: 13, leafy: 0.0, calm: 0.05 };
        rows.push([
            roofs.sight(cx, p, az, el, d, false),
            roofs.sight(cx, p, az, el, d, true),
            hidden[0],
            hidden[1],
            roofs.facing(cx, p, az, el, d, Facing::usual()),
            roofs.facing(cx, p, az, el, d, Facing { leafy: 0.3, ..Facing::usual() }),
            roofs.facing(cx, p, az, el, d, how),
        ]);
    }
    out.say("roofs/sight", rows);
}

/// Every shape that is drawn many times.
fn shapes(out: &mut Dump) {
    const FINE: [(bool, &str); 2] = [(true, "fine"), (false, "plain")];
    for k in 0..vehicles::KINDS {
        for (fine, word) in FINE {
            out.buf(&format!("shapes/vehicle{k}{word}"), &vehicles::vehicle(k, fine), (0, 0));
        }
    }
    for (fine, word) in FINE {
        out.buf(&format!("shapes/person{word}"), &crate::people::person(fine), (0, 0));
    }
    out.buf("shapes/dog", &crate::people::dog(), (0, 0));
    for k in 0..3 {
        out.leaf(&format!("shapes/leaf{k}"), &crate::leaves::leaves_of(k, 5.0 + k as f64));
        for d in [2, 1] {
            out.mesh(&format!("shapes/tree{k}detail{d}"), &actors::tree(d, k, 5.0 + k as f64));
        }
    }
    for k in 0..crate::ships::VESSELS {
        out.buf(&format!("shapes/vessel{k}"), &crate::ships::vessel(k), (0, 0));
    }
    for k in PROPS {
        for (fine, word) in FINE {
            out.buf(&format!("shapes/{k}{word}"), &prop(k, fine), (0, 0));
        }
    }
}
