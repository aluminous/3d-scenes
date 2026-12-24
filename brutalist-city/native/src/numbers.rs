//! Numbers of the port, to compare with those of the original: see tools/numbers.mjs.

use brutalist_city::builder::Chunk;
use std::io::Write;

mod city;
mod env;
mod folk;
mod kit;
mod life;
mod plan;
mod things;

/// Collects lists of numbers, each with a name.
pub struct Out {
    set: String,
    data: Vec<u8>,
}

impl Out {
    fn record(&mut self, name: &str, kind: u8, count: usize, data: &[u8]) {
        let name = format!("{}/{name}", self.set);
        self.data.extend((name.len() as u32).to_le_bytes());
        self.data.extend(name.as_bytes());
        self.data.push(kind);
        self.data.extend((count as u32).to_le_bytes());
        self.data.extend(data);
    }

    pub fn floats(&mut self, name: &str, list: impl IntoIterator<Item = f64>) {
        let list: Vec<f32> = list.into_iter().map(|v| v as f32).collect();
        self.record(name, b'f', list.len(), bytemuck::cast_slice(&list));
    }

    pub fn bytes(&mut self, name: &str, list: &[u8]) {
        self.record(name, b'b', list.len(), list);
    }

    /// Everything in a finished stretch of city.
    pub fn chunk(&mut self, name: &str, c: &Chunk) {
        let (mut floats, mut bytes) = (Vec::new(), Vec::new());
        for v in &c.verts {
            floats.extend(v.pos.iter().chain(&v.uv).chain(&v.size).map(|&v| f64::from(v)));
            bytes.extend(v.normal.map(|n| (n as u8).wrapping_add(128)));
            bytes.extend([v.open, v.mat, v.seed, v.run, v.tone, v.hang, v.flags, v.light[0], v.light[1]]);
        }
        let all = |s: &[f32]| s.iter().map(|&v| f64::from(v)).collect::<Vec<_>>();
        self.floats(&format!("{name}/floats"), floats);
        self.bytes(&format!("{name}/bytes"), &bytes);
        let box_ = c.min.iter().chain(&c.max).map(|&v| f64::from(v));
        self.floats(&format!("{name}/box"), std::iter::once(f64::from(c.solid)).chain(box_));
        self.floats(&format!("{name}/lights"), all(bytemuck::cast_slice(&c.lights)));
        self.floats(&format!("{name}/props"), all(bytemuck::cast_slice(&c.props)));
        self.floats(&format!("{name}/folk"), all(bytemuck::cast_slice(&c.folk)));
        self.floats(&format!("{name}/ways"), bytemuck::cast_slice::<_, f64>(&c.ways).iter().copied());
    }
}

/// `args`: the file to write, then the sets, each as NAME or NAME:ARGS.
pub fn write(args: &[String]) {
    let (file, sets) = args.split_first().expect("a file to write");
    let mut out = Out { set: String::new(), data: Vec::new() };
    for set in sets {
        let (name, args) = set.split_once(':').unwrap_or((set, ""));
        out.set = name.into();
        match name {
            "plan" => plan::numbers(&mut out, args),
            "city" => city::numbers(&mut out, args),
            "env" => env::numbers(&mut out),
            "folk" => folk::numbers(&mut out),
            "kit" => kit::numbers(&mut out),
            "life" => life::numbers(&mut out, args),
            "things" => things::numbers(&mut out),
            _ => panic!("there is no set {name}"),
        }
    }
    std::fs::File::create(file).and_then(|mut f| f.write_all(&out.data)).expect("a file that can be written");
}
