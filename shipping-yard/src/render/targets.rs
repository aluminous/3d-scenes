//! Textures that come and go with the window and the quality tier, and the bind
//! groups over them.
use super::gpu::{Gpu, Tex};
use super::pipes::Layouts;
use super::{DEPTH, GFMT, HDR, SHADOW, Stock};
use metalfx::{Seen, Temporal};
use std::ops::Deref;
use std::rc::Rc;
use wgpu::*;

const BLOOM: usize = 6;

/// A texture that gives its memory back as soon as it is replaced; a browser
/// would wait for the garbage collector.
pub struct Own(Tex);
impl Deref for Own {
    type Target = Tex;
    fn deref(&self) -> &Tex {
        &self.0
    }
}
impl Drop for Own {
    fn drop(&mut self) {
        self.0.t.destroy();
    }
}

/// The three sun shadow maps.
pub struct Maps {
    all: Own,
    pub layers: Vec<TextureView>,
}
impl Maps {
    pub fn new(gpu: &Gpu, n: u32) -> Self {
        let t = gpu.tex(
            "sun shadow",
            [n, n, 3],
            1,
            TextureDimension::D2,
            SHADOW,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        );
        let view = |dimension, base_array_layer, n| {
            t.create_view(&TextureViewDescriptor {
                dimension: Some(dimension),
                base_array_layer,
                array_layer_count: Some(n),
                ..Default::default()
            })
        };
        let layers = (0..3).map(|i| view(TextureViewDimension::D2, i, 1)).collect();
        let v = view(TextureViewDimension::D2Array, 0, 3);
        Self { all: Own(Tex { t, v }), layers }
    }
}

/// Fog: scattered light of this frame and the last, and what adds up along the view.
pub struct Fog {
    scatter: [Own; 2],
    sum: Own,
}
impl Fog {
    pub fn new(gpu: &Gpu, size: [u32; 3]) -> Self {
        let new = |label| Own(gpu.volume(label, size));
        Self { scatter: [new("scatter a"), new("scatter b")], sum: new("fog") }
    }
}

/// Pictures at the size of the finished one.
pub struct Full {
    /// The same one twice where MetalFX writes it, which keeps the earlier frames itself.
    pub hist: [Rc<Own>; 2],
    /// Half as large as the canvas, and ever smaller. If they shrank with the picture, the glow would reach farther, and
    /// the eye would take the night for brighter.
    pub bloom: Vec<Own>,
}
impl Full {
    pub fn new(gpu: &Gpu, (w, h): (u32, u32), canvas: (u32, u32), metalfx: bool) -> Self {
        let hist = if metalfx {
            let one = gpu.tex("history", [w, h, 1], 1, TextureDimension::D2, HDR, metalfx::OUTPUT);
            let one = Rc::new(Own(Tex { v: one.create_view(&Default::default()), t: one }));
            [one.clone(), one]
        } else {
            ["history a", "history b"].map(|label| Rc::new(Own(gpu.target(label, w, h, HDR))))
        };
        let size = |i: usize| ((canvas.0 >> (i + 1)).max(1), (canvas.1 >> (i + 1)).max(1));
        // at least one, however small the canvas
        let bloom = (0..BLOOM)
            .map(size)
            .enumerate()
            .take_while(|(i, s)| *i == 0 || (s.0 > 3 && s.1 > 3))
            .map(|(_, (w, h))| Own(gpu.target("bloom", w, h, HDR)))
            .collect();
        Self { hist, bloom }
    }
}

/// Pictures at the internal resolution.
pub struct Inner {
    pub g: [Own; 4],
    pub depth: Own,
    pub lit: Own,
    pub ao: Own,
    pub ao_soft: Own,
    /// For MetalFX, if that puts the frames together.
    pub ways: Option<Own>,
}
impl Inner {
    pub fn new(gpu: &Gpu, (w, h): (u32, u32), metalfx: bool) -> Self {
        let new = |label, w, h, format| Own(gpu.target(label, w, h, format));
        let half = |label| new(label, w.div_ceil(2), h.div_ceil(2), TextureFormat::Rg16Float);
        Self {
            g: [0, 1, 2, 3].map(|k| new(["albedo", "normal", "material", "velocity"][k], w, h, GFMT[k])),
            depth: new("depth", w, h, DEPTH),
            lit: new("lit", w, h, HDR),
            ao: half("ao"),
            ao_soft: half("ao soft"),
            ways: metalfx.then(|| new("ways", w, h, GFMT[3])),
        }
    }
}

/// MetalFX for these pictures. None if it does not enlarge by as much as this.
pub fn scaler(gpu: &Gpu, full: &Full, inner: &Inner) -> Option<Temporal> {
    let ways = &inner.ways.as_ref()?.t;
    let seen = Seen { color: &inner.lit.t, depth: &inner.depth.t, near_is_large: true, ways };
    Temporal::new(&gpu.dev, &gpu.q, seen, &full.hist[0].t)
}

/// Pairs are for even and odd frames: history `a` is written while `1 - a` is read.
pub struct Groups {
    pub trace: BindGroup,
    pub scatter: [BindGroup; 2],
    pub integrate: [BindGroup; 2],
    pub ao: BindGroup,
    pub blur: BindGroup,
    pub light: [BindGroup; 2],
    pub fx: BindGroup,
    pub taa: [BindGroup; 2],
    pub first: [BindGroup; 2],
    pub bloom: Vec<BindGroup>,
    pub expose: BindGroup,
    pub last: [BindGroup; 2],
}

fn tv(t: &Tex) -> BindingResource<'_> {
    BindingResource::TextureView(&t.v)
}

impl Groups {
    pub fn new(gpu: &Gpu, l: &Layouts, s: &Stock, maps: &Maps, fog: &Fog, full: &Full, inner: &Inner) -> Self {
        let [p0, p1, p2] = &s.probe_tex;
        let one = |t| gpu.group("one", &l.one, &[(0, tv(t))]);
        Self {
            trace: gpu.group(
                "trace",
                &l.trace,
                &[
                    (0, s.probes.as_entire_binding()),
                    (1, s.boxes.0.as_entire_binding()),
                    (2, s.blobs.as_entire_binding()),
                    (3, s.probe_info.as_entire_binding()),
                    (4, tv(&maps.all)),
                    (5, BindingResource::TextureView(&s.pano)),
                    (6, tv(p0)),
                    (7, tv(p1)),
                    (8, tv(p2)),
                ],
            ),
            scatter: [0, 1].map(|a: usize| {
                gpu.group(
                    "scatter",
                    &l.scatter,
                    &[
                        (0, tv(&maps.all)),
                        (1, tv(p0)),
                        (2, tv(p1)),
                        (3, tv(p2)),
                        (4, tv(&fog.scatter[1 - a])),
                        (5, tv(&fog.scatter[a])),
                        (6, s.lamps.as_entire_binding()),
                    ],
                )
            }),
            integrate: [0, 1]
                .map(|a: usize| gpu.group("integrate", &l.integrate, &[(0, tv(&fog.scatter[a])), (1, tv(&fog.sum))])),
            ao: gpu.group("ao", &l.ao, &[(0, tv(&inner.depth)), (1, tv(&inner.g[1]))]),
            blur: gpu.group("ao blur", &l.blur, &[(2, tv(&inner.ao))]),
            light: [0, 1].map(|a: usize| {
                gpu.group(
                    "light",
                    &l.light,
                    &[
                        (0, tv(&inner.g[0])),
                        (1, tv(&inner.g[1])),
                        (2, tv(&inner.g[2])),
                        (3, tv(&inner.depth)),
                        (4, tv(&maps.all)),
                        (5, tv(p0)),
                        (6, tv(p1)),
                        (7, tv(p2)),
                        (8, tv(&inner.ao_soft)),
                        (9, BindingResource::TextureView(&s.pano)),
                        (10, tv(&fog.sum)),
                        (11, tv(&full.hist[1 - a])),
                        (12, s.lamps.as_entire_binding()),
                    ],
                )
            }),
            fx: gpu.group(
                "fx",
                &l.fx,
                &[(0, tv(&maps.all)), (1, tv(p0)), (2, tv(p1)), (3, tv(p2)), (4, tv(&inner.depth))],
            ),
            taa: [0, 1].map(|a: usize| {
                gpu.group(
                    "taa",
                    &l.taa,
                    &[(0, tv(&inner.lit)), (1, tv(&inner.g[3])), (2, tv(&inner.depth)), (3, tv(&full.hist[1 - a]))],
                )
            }),
            first: [0, 1].map(|a: usize| one(&full.hist[a])),
            bloom: full.bloom.iter().map(|t| one(t)).collect(),
            expose: gpu.group(
                "expose",
                &l.expose,
                &[(0, tv(&full.bloom[3.min(full.bloom.len() - 1)])), (1, s.eye.as_entire_binding())],
            ),
            last: [0, 1].map(|a: usize| {
                gpu.group(
                    "last",
                    &l.last,
                    &[
                        (0, tv(&full.hist[a])),
                        (2, tv(&full.bloom[0])),
                        (3, s.eye.as_entire_binding()),
                        (4, s.grade.as_entire_binding()),
                    ],
                )
            }),
        }
    }
}
