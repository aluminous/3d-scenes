//! Wind that moves sand, worked out by the graphics card. One step: how hard the wind presses on the ground, how much sand it
//! carries, where that comes to rest, and what slides down slopes that got too steep. The same as `sim.rs` of `grow` does more
//! exactly and much more slowly on the processor. Lengths are in meters.

use crate::gpu::*;
use std::cell::Cell;
use wgpu::*;

/// What blows, and for how long.
#[derive(Clone, Copy, Debug)]
pub struct Wind {
    /// Where it blows to, in degrees from x toward y.
    pub to: f32,
    pub strength: f32,
    pub dt: f32,
    /// Meters until the wind carries all it can, and meters of sideways creep. Both grow with the dunes that are wanted.
    pub reach: f32,
    pub creep: f32,
    /// On its way sand loses its redness: after so many meters 63 % of it.
    pub fade: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Now {
    row: [i32; 2],
    side: [i32; 2],
    shift: f32,
    way: f32,
    cell: f32,
    dt: f32,
    strength: f32,
    reach: f32,
    creep: f32,
    round: f32,
    wide: f32,
    finer: f32,
    corner: [f32; 2],
    fade: f32,
    none: [f32; 3],
}

/// So many steps go to the graphics card at once, at most.
pub const AT_ONCE: usize = 32;
/// How sand slides after each step, over ever shorter ways. An odd number, so that after a whole step the land is where it was
/// before.
const SLIDES: [Program; 7] = {
    use Program::*;
    [Slide16, Slide8, Slide4, Slide2, Slide, Slide2, Slide]
};
/// The same once more, an even number.
const REST: [Program; 6] = {
    use Program::*;
    [Slide16, Slide8, Slide4, Slide2, Slide, Slide]
};
/// The largest waves of the wind are so many times half as fine as the land.
const SMALLER: u32 = 8;

/// The programs, and what each writes (`TO`).
const ENTRIES: [(&str, usize); 18] = [
    ("cs_roof", 0),
    ("cs_fine", 0),
    ("cs_down", 0),
    ("cs_top", 0),
    ("cs_up", 0),
    ("cs_last", 0),
    ("cs_full", 1),
    ("cs_flux", 0),
    ("cs_move", 1),
    ("cs_slide", 1),
    ("cs_around", 2),
    ("cs_slide_2", 1),
    ("cs_slide_4", 1),
    ("cs_slide_8", 1),
    ("cs_slide_16", 1),
    ("cs_load", 0),
    ("cs_note", 2),
    ("cs_left", 1),
];
/// One number a point, two or four.
const TO: [TextureFormat; 3] = [TextureFormat::R32Float, TextureFormat::Rg32Float, TextureFormat::Rgba32Float];
/// The same by their places in that list.
#[derive(Clone, Copy)]
enum Program {
    Roof,
    Fine,
    Down,
    Top,
    Up,
    Last,
    Full,
    Flux,
    Move,
    Slide,
    Around,
    Slide2,
    Slide4,
    Slide8,
    Slide16,
    Load,
    Note,
    Left,
}

/// The programs, for lands of any size.
pub struct Works {
    params: BindGroupLayout,
    from: BindGroupLayout,
    to: [BindGroupLayout; 3],
    programs: Vec<ComputePipeline>,
    /// How much the graphics card has been given to do: 1 is one step of wind over 1024 x 1024 points.
    given: Cell<f32>,
}

/// How long other things take, against one step of wind: a round of looking for still air, what the air does over a land, and a
/// round of sliding sand.
pub(crate) const ROUND: f32 = 0.2;
pub(crate) const AIR: f32 = 0.5;
pub(crate) const SLIDE: f32 = 0.12;

impl Works {
    /// How much the graphics card has been given to do since the last call, in steps of wind.
    pub fn given(&self) -> f32 {
        self.given.take()
    }

    pub fn new(gpu: &Gpu) -> Self {
        let layout = |label, entries: &[(u32, BindingType)]| {
            let entries: Vec<_> = (entries.iter())
                .map(|(binding, ty)| BindGroupLayoutEntry {
                    binding: *binding,
                    visibility: ShaderStages::COMPUTE,
                    ty: *ty,
                    count: None,
                })
                .collect();
            gpu.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
        };
        let view_dimension = TextureViewDimension::D2;
        let sample_type = TextureSampleType::Float { filterable: false };
        let read = BindingType::Texture { sample_type, view_dimension, multisampled: false };
        let access = StorageTextureAccess::WriteOnly;
        let write = |format| BindingType::StorageTexture { access, format, view_dimension };
        let params = layout(
            "wind",
            &[(
                0,
                BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            )],
        );
        let from = layout("wind, from", &[(0, read), (1, read), (2, read), (3, read)]);
        let to = [0, 1, 2].map(|k| layout("wind, to", &[(k as u32, write(TO[k]))]));
        let module = gpu.module("wind", include_str!("shaders/wind.wgsl"));
        let programs = (ENTRIES.iter())
            .map(|(entry, to_)| {
                gpu.device.create_compute_pipeline(&ComputePipelineDescriptor {
                    label: Some(entry),
                    layout: Some(&gpu.pipeline_layout("wind", &[&params, &from, &to[*to_]])),
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    cache: None,
                })
            })
            .collect();
        Self { params, from, to, programs, given: Cell::new(0.) }
    }
}

/// One program at work: what it reads and writes, for even steps and odd ones, and how many groups of 8 points there are.
struct Run {
    program: Program,
    from: [BindGroup; 2],
    to: [BindGroup; 2],
    groups: [u32; 2],
}

/// A land in the wind.
pub struct Bench {
    pub size: [u32; 2],
    pub cell: f32,
    /// The far edge joins the near one, as on a globe. Otherwise nothing changes along the edges.
    round: bool,
    /// Sand, and rock below it.
    land: [Texture; 2],
    /// What the wider land says about the air here: its roof, and how much harder the wind presses.
    around: Texture,
    roof: [Texture; 2],
    /// How much harder the wind presses, at half the size.
    press: Texture,
    params: Vec<(Buffer, BindGroup)>,
    still: Vec<Run>,
    step: Vec<Run>,
    /// So many of the first of these only find out about the air.
    air: usize,
    slide: Vec<Run>,
    odd: usize,
    /// How much the ground may change, for each point, and how red the old sand is.
    alive: Texture,
    /// How red the sand is, if that is wanted.
    dye: Option<Dye>,
}

/// How red the sand is (`wind.wgsl`).
struct Dye {
    /// How much sand there was, how much of it is loose, how red that is, and how red the surface is.
    bed: [Texture; 2],
    /// How red the sand is that goes by.
    load: [Texture; 2],
    /// Takes note once more, and sums it up.
    end: [Run; 2],
    /// How red the surface is, and how red that is which lies still from here on.
    left: Texture,
}

impl Bench {
    /// `dyed`: whether it is wanted how red the sand is.
    pub fn new(gpu: &Gpu, works: &Works, size: [u32; 2], cell: f32, round: bool, dyed: bool) -> Self {
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING | TextureUsages::COPY_SRC;
        let make = |label, by: u32, format, usage| {
            gpu.texture(label, [size[0] / by, size[1] / by, 1], format, usage | TextureUsages::COPY_DST, 1, 1)
        };
        let one = |label, by| make(label, by, TextureFormat::R32Float, usage);
        let two = |label| make(label, 1, TextureFormat::Rg32Float, usage);
        let land = [two("land"), two("land")];
        let around = if round {
            // is never read
            gpu.texture("around", [1, 1, 1], TextureFormat::Rgba32Float, TextureUsages::TEXTURE_BINDING, 1, 1)
        } else {
            make("around", 1, TextureFormat::Rgba32Float, usage)
        };
        let roof = [one("roof", 1), one("roof", 1)];
        let flux = [one("flux", 1), one("flux", 1)];
        let air = two("air");
        let alive = two("alive");
        let fine = (!round).then(|| one("fine", 1));
        let smaller: Vec<Texture> = (1..=SMALLER).map(|k| one("smaller", 1 << k)).collect();
        let press: Vec<Texture> = (1..=SMALLER).map(|k| one("press", 1 << k)).collect();

        let view = |t: &Texture| t.create_view(&Default::default());
        let run = |program: Program, from: [[&Texture; 4]; 2], to: [&Texture; 2]| Run {
            program,
            from: from.map(|t| {
                let views = t.map(view);
                gpu.bind("wind, from", &works.from, &views.each_ref().map(seen))
            }),
            to: to.map(|t| {
                let k = ENTRIES[program as usize].1;
                gpu.device.create_bind_group(&BindGroupDescriptor {
                    label: Some("wind, to"),
                    layout: &works.to[k],
                    entries: &[BindGroupEntry { binding: k as u32, resource: seen(&view(t)) }],
                })
            }),
            groups: [to[0].width().div_ceil(8), to[0].height().div_ceil(8)],
        };
        // what does not matter for a program is anything
        let same = |program, from: [&Texture; 4], to: &Texture| run(program, [from; 2], [to; 2]);
        let l = &land;
        let roofs = || {
            let from = |k: usize| [&roof[k], &l[0], &around, &around];
            run(Program::Roof, [from(0), from(1)], [&roof[1], &roof[0]])
        };
        let still = vec![roofs()];
        let mut step = vec![roofs()];
        if let Some(fine) = &fine {
            let from = |k: usize| [&roof[1 - k], &around, &around, &around];
            step.push(run(Program::Fine, [from(0), from(1)], [fine; 2]));
        }
        let first = |k: usize| fine.as_ref().unwrap_or(&roof[1 - k]);
        step.push(run(Program::Down, [0, 1].map(|k| [first(k), &around, &around, &around]), [&smaller[0]; 2]));
        for k in 1..SMALLER as usize {
            step.push(same(Program::Down, [&smaller[k - 1], &around, &around, &around], &smaller[k]));
        }
        for k in (0..SMALLER as usize).rev() {
            let wider = press.get(k + 1);
            let program = if wider.is_none() { Program::Top } else { [Program::Last, Program::Up][usize::from(k > 0)] };
            step.push(same(program, [&smaller[k], wider.unwrap_or(&around), &around, &around], &press[k]));
        }
        let air_ = step.len();
        step.push(run(Program::Full, [0, 1].map(|k| [&roof[1 - k], &press[0], &around, &l[0]]), [&air; 2]));
        step.push(run(Program::Flux, [0, 1].map(|k| [&flux[k], &air, &around, &around]), [&flux[1], &flux[0]]));
        step.push(run(Program::Move, [0, 1].map(|k| [&flux[1 - k], &l[0], &alive, &around]), [&l[1]; 2]));
        let slides =
            |(k, program): (usize, &Program)| same(*program, [&around, &l[1 - k % 2], &alive, &around], &l[k % 2]);
        step.extend(SLIDES.iter().enumerate().map(slides));
        let dye = dyed.then(|| {
            let four = |label| make(label, 1, TextureFormat::Rgba32Float, usage);
            let bed = [four("dye"), four("dye")];
            let load = [one("dyed", 1), one("dyed", 1)];
            let left = two("left");
            step.push(run(
                Program::Load,
                [0, 1].map(|k| [&load[k], &flux[1 - k], &bed[k], &alive]),
                [&load[1], &load[0]],
            ));
            let note = || {
                let from = |k: usize| [&load[1 - k], &flux[1 - k], &bed[k], &l[0]];
                run(Program::Note, [from(0), from(1)], [&bed[1], &bed[0]])
            };
            step.push(note());
            // the step that would come next takes note of what has slid since the last one
            let from = |k: usize| [&load[k], &flux[k], &bed[k], &l[0]];
            let again = run(Program::Note, [from(0), from(1)], [&bed[1], &bed[0]]);
            let sum = run(Program::Left, [1, 0].map(|k| [&around, &around, &bed[k], &alive]), [&left; 2]);
            Dye { end: [again, sum], bed, load, left }
        });
        let slide = (1..).zip(&REST).map(slides).collect();

        let params = (0..AT_ONCE)
            .map(|_| {
                let buffer = gpu.buffer("wind", BufferUsages::UNIFORM, std::mem::size_of::<Now>());
                let group = gpu.bind("wind", &works.params, &[buffer.as_entire_binding()]);
                (buffer, group)
            })
            .collect();
        Self {
            size,
            cell,
            round,
            land,
            around,
            roof,
            press: press[0].clone(),
            params,
            still,
            step,
            air: air_,
            slide,
            odd: 0,
            alive,
            dye,
        }
    }

    /// The land: sand and rock.
    pub fn land(&self) -> &Texture {
        &self.land[0]
    }

    /// Lays some rows of a land, from this one on. All of them have to be there before the wind blows. `alive`: only where
    /// this is more than 0 the ground changes, and as much as it can where it is 1. `red`: how red the sand is.
    pub fn lay(&mut self, gpu: &Gpu, first: u32, sand: &[f32], rock: &[f32], alive: &[f32], red: &[f32]) {
        let both: Vec<[f32; 2]> = sand.iter().zip(rock).map(|(s, r)| [*s, *r]).collect();
        let ground: Vec<f32> = sand.iter().zip(rock).map(|(s, r)| s + r).collect();
        gpu.rows(&self.land[0], 0, 0, first, bytemuck::cast_slice(&both));
        for roof in &self.roof {
            gpu.rows(roof, 0, 0, first, bytemuck::cast_slice(&ground));
        }
        let olds = red.iter().copied().chain(std::iter::repeat(1.));
        let both: Vec<[f32; 2]> = alive.iter().copied().zip(olds).map(|(a, r)| [a, r]).collect();
        gpu.rows(&self.alive, 0, 0, first, bytemuck::cast_slice(&both));
        if let Some(dye) = &self.dye {
            let bed: Vec<[f32; 4]> = sand.iter().zip(red).map(|(s, r)| [*s, 0., *r, *r]).collect();
            for t in &dye.bed {
                gpu.rows(t, 0, 0, first, bytemuck::cast_slice(&bed));
            }
            for t in &dye.load {
                gpu.rows(t, 0, 0, first, bytemuck::cast_slice(red));
            }
        }
    }

    /// How red the surface is and how red that is which lies still from here on, both found out now, once all sand has slid.
    pub fn left(&mut self, gpu: &Gpu, works: &Works, wind: &Wind) -> Option<&Texture> {
        let dye = self.dye.as_ref()?;
        gpu.queue.write_buffer(&self.params[0].0, 0, bytemuck::bytes_of(&self.now(&Wind { dt: 0., ..*wind })));
        let mut encoder = gpu.encoder("dye");
        {
            let mut pass = gpu.work(&mut encoder, "dye");
            pass.set_bind_group(0, &self.params[0].1, &[]);
            self.all(works, &mut pass, &dye.end, self.odd);
        }
        gpu.submit(encoder);
        Some(&dye.left)
    }

    fn now(&self, wind: &Wind) -> Now {
        let (s, c) = wind.to.to_radians().sin_cos();
        // rows that the wind crosses one after the other: those of the land, or its columns
        let along = c.abs() > s.abs();
        let (main, across) = if along { (c, s) } else { (s, c) };
        let back = -main.signum() as i32;
        Now {
            row: if along { [back, 0] } else { [0, back] },
            side: if along { [0, 1] } else { [1, 0] },
            shift: -across / main.abs(),
            way: self.cell / main.abs(),
            cell: self.cell,
            dt: wind.dt,
            strength: wind.strength,
            reach: wind.reach,
            creep: wind.creep,
            round: f32::from(self.round),
            wide: self.size[0] as f32,
            finer: 1.,
            corner: [0.; 2],
            fade: wind.fade,
            none: [0.; 3],
        }
    }

    /// Notes that there is so much more to do.
    fn give(&self, works: &Works, much: f32) {
        works.given.set(works.given.get() + much * (self.size[0] * self.size[1]) as f32 / (1024. * 1024.));
    }

    fn all(&self, works: &Works, pass: &mut ComputePass, runs: &[Run], odd: usize) {
        for run in runs {
            pass.set_pipeline(&works.programs[run.program as usize]);
            pass.set_bind_group(1, &run.from[odd], &[]);
            pass.set_bind_group(2, &run.to[odd], &[]);
            pass.dispatch_workgroups(run.groups[0], run.groups[1], 1);
        }
    }

    /// Finds the still air for a new land or another wind: it reaches `8 * rounds` cells far then.
    pub fn calm(&mut self, gpu: &Gpu, works: &Works, wind: &Wind, rounds: usize) {
        self.give(works, rounds as f32 * ROUND);
        gpu.queue.write_buffer(&self.params[0].0, 0, bytemuck::bytes_of(&self.now(wind)));
        let mut encoder = gpu.encoder("still air");
        {
            let mut pass = gpu.work(&mut encoder, "still air");
            pass.set_bind_group(0, &self.params[0].1, &[]);
            for _ in 0..rounds {
                self.all(works, &mut pass, &self.still, self.odd);
                self.odd ^= 1;
            }
        }
        gpu.submit(encoder);
    }

    /// Lets these winds blow, one step each.
    pub fn blow(&mut self, gpu: &Gpu, works: &Works, winds: &[Wind]) {
        self.give(works, winds.len() as f32);
        for winds in winds.chunks(AT_ONCE) {
            for (wind, (buffer, _)) in winds.iter().zip(&self.params) {
                gpu.queue.write_buffer(buffer, 0, bytemuck::bytes_of(&self.now(wind)));
            }
            let mut encoder = gpu.encoder("wind");
            {
                let mut pass = gpu.work(&mut encoder, "wind");
                for (_, group) in &self.params[..winds.len()] {
                    pass.set_bind_group(0, group, &[]);
                    self.all(works, &mut pass, &self.step, self.odd);
                    self.odd ^= 1;
                }
            }
            gpu.submit(encoder);
        }
    }

    /// Lets sand slide until it lies still, in so many rounds.
    pub fn slide(&mut self, gpu: &Gpu, works: &Works, wind: &Wind, rounds: usize) {
        self.give(works, rounds as f32 * SLIDE);
        gpu.queue.write_buffer(&self.params[0].0, 0, bytemuck::bytes_of(&self.now(wind)));
        let mut encoder = gpu.encoder("slides");
        {
            let mut pass = gpu.work(&mut encoder, "slides");
            pass.set_bind_group(0, &self.params[0].1, &[]);
            for _ in 0..rounds {
                self.all(works, &mut pass, &self.slide, 0);
            }
        }
        gpu.submit(encoder);
    }

    /// Finds out about the air over a land that itself stays as it is.
    pub fn air(&mut self, gpu: &Gpu, works: &Works, wind: &Wind) {
        self.give(works, AIR);
        gpu.queue.write_buffer(&self.params[0].0, 0, bytemuck::bytes_of(&self.now(wind)));
        let mut encoder = gpu.encoder("air");
        {
            let mut pass = gpu.work(&mut encoder, "air");
            pass.set_bind_group(0, &self.params[0].1, &[]);
            self.all(works, &mut pass, &self.step[..self.air], self.odd);
        }
        self.odd ^= 1;
        gpu.submit(encoder);
    }

    /// Lets it know what the air does over the wider land, as that found out last. `corner`: where its first point lies there,
    /// in meters.
    pub fn listen(&self, gpu: &Gpu, works: &Works, wide: &Bench, corner: [f32; 2]) {
        let calm = Wind { to: 0., strength: 0., dt: 0., reach: 1., creep: 0., fade: 1. };
        let now = Now { corner: corner.map(|v| v / wide.cell), finer: wide.cell / self.cell, ..wide.now(&calm) };
        let params = gpu.filled("wider land", BufferUsages::UNIFORM, &[now]);
        let params = gpu.bind("wind", &works.params, &[params.as_entire_binding()]);
        let view = |t: &Texture| t.create_view(&Default::default());
        let from = [&wide.roof[wide.odd], &wide.press, &wide.around, &wide.around].map(view);
        let from = gpu.bind("wind, from", &works.from, &from.each_ref().map(seen));
        let to = gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some("wind, to"),
            layout: &works.to[2],
            entries: &[BindGroupEntry { binding: 2, resource: seen(&view(&self.around)) }],
        });
        let mut encoder = gpu.encoder("wider land");
        {
            let mut pass = gpu.work(&mut encoder, "wider land");
            pass.set_pipeline(&works.programs[Program::Around as usize]);
            for (k, group) in [&params, &from, &to].into_iter().enumerate() {
                pass.set_bind_group(k as u32, group, &[]);
            }
            pass.dispatch_workgroups(self.size[0].div_ceil(8), self.size[1].div_ceil(8), 1);
        }
        gpu.submit(encoder);
    }
}

#[cfg(test)]
mod tests {
    use crate::numbers::{layout, ours};

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn what_the_wind_needs_is_the_same_for_the_shader() {
        let ours = ours! { super::Now:
            row, side, shift, way, cell, dt, strength, reach, creep, round_ = round + 0, wide, finer, corner, fade,
        };
        assert_eq!(layout(include_str!("shaders/wind.wgsl"), "Now").0, ours.0);
    }
}
