//! Trees in pieces. Most of a tall tree close by towers above the picture, and much of one at the edge is beside it, so
//! each tree is cut into compact pieces, and only those in view are drawn.
use super::plants::Plant;
use glam::{Vec3, Vec4, Vec4Swizzles, vec3};
use grow::mesh::{Mesh, Vertex};
use std::ops::Range;

/// A piece has at least so many triangles, unless there are fewer, and less than twice as many.
const TRIANGLES: usize = 700;
/// The ground that trees stand on hardly ever rises more than this, in metres for each metre along.
const STEEPEST: f32 = 1.6;

/// Some triangles of a mesh, all of bark or all of leaves.
#[derive(Clone, Debug)]
pub struct Piece {
    /// Where they are in the list that `cut` gives back.
    pub indices: Range<u32>,
    pub bark: bool,
    /// The box around them, in the coordinates of the mesh: its middle, and from there to its sides.
    middle: Vec3,
    half: Vec3,
    /// How readily the wind moves the loosest corner, see `swayed` in plant.wgsl.
    sway: f32,
    /// How far from the trunk its roots reach. They follow the ground, up or down.
    roots: f32,
}

/// Sorts the triangles of a mesh into pieces, bark before leaves.
pub fn cut(mesh: &Mesh) -> (Vec<u32>, Vec<Piece>) {
    let mut triangles: Vec<[u32; 3]> = bytemuck::cast_slice(&mesh.i).to_vec();
    let is_leaf = |triangle: &[u32; 3]| !mesh.v[triangle[0] as usize].is_bark();
    triangles.sort_by_key(is_leaf);
    let bark = triangles.partition_point(|triangle| !is_leaf(triangle));
    triangles[..bark].iter_mut().for_each(|triangle| turn_outward(mesh, triangle));
    let mut pieces = Vec::new();
    halve(mesh, &mut triangles[..bark], 0, &mut pieces);
    halve(mesh, &mut triangles[bark..], bark, &mut pieces);
    (triangles.into_flattened(), pieces)
}

/// Puts the corners in counter-clockwise order as seen from outside, so that the far side of a trunk can be skipped.
fn turn_outward(mesh: &Mesh, triangle: &mut [u32; 3]) {
    let corners = triangle.map(|i| &mesh.v[i as usize]);
    let [a, b, c] = corners.map(|corner| Vec3::from(corner.pos));
    let normals = corners.map(|corner| Vec3::from_array([0, 1, 2].map(|axis| f32::from(corner.normal[axis]))));
    if (b - a).cross(c - a).dot(normals.iter().sum()) < 0.0 {
        triangle.swap(1, 2);
    }
}

/// Cuts a part of the list, which starts at triangle number `first`, in two and again in two until it is small enough.
fn halve(mesh: &Mesh, triangles: &mut [[u32; 3]], first: usize, pieces: &mut Vec<Piece>) {
    if triangles.is_empty() {
        return;
    }
    if triangles.len() < 2 * TRIANGLES {
        pieces.push(Piece::new(mesh, triangles, first));
        return;
    }
    let middle = |triangle: &[u32; 3]| triangle.map(|i| Vec3::from(mesh.v[i as usize].pos)).iter().sum::<Vec3>() / 3.0;
    let least = triangles.iter().map(middle).fold(Vec3::INFINITY, Vec3::min);
    let most = triangles.iter().map(middle).fold(Vec3::NEG_INFINITY, Vec3::max);
    let longest = (most - least).max_position();
    let along = |triangle: &[u32; 3]| middle(triangle)[longest];
    let mut places: Vec<f32> = triangles.iter().map(along).collect();
    let half_way = places.len() / 2;
    let border = *places.select_nth_unstable_by(half_way, f32::total_cmp).1;
    // Each half keeps its order, so that triangles with common corners stay together
    triangles.sort_by_key(|triangle| along(triangle) >= border);
    let at = match triangles.partition_point(|triangle| along(triangle) < border) {
        0 => half_way, // half of them are in the same place
        at => at,
    };
    let (one, other) = triangles.split_at_mut(at);
    halve(mesh, one, first, pieces);
    halve(mesh, other, first + at, pieces);
}

impl Piece {
    fn new(mesh: &Mesh, triangles: &[[u32; 3]], first: usize) -> Self {
        let corners = || triangles.iter().flatten().map(|&i| &mesh.v[i as usize]);
        let places = || corners().map(|corner| Vec3::from(corner.pos));
        let least = places().fold(Vec3::INFINITY, Vec3::min);
        let most = places().fold(Vec3::NEG_INFINITY, Vec3::max);
        let is_root = |corner: &&Vertex| corner.is_bark() && (corner.wind() < 0.0 || corner.pos[1] < 0.0);
        Piece {
            indices: first as u32 * 3..(first + triangles.len()) as u32 * 3,
            bark: corners().all(Vertex::is_bark),
            middle: (least + most) * 0.5,
            half: (most - least) * 0.5,
            sway: corners().map(Vertex::wind).fold(0.0, f32::max),
            roots: corners().filter(is_root).map(|root| root.pos[0].hypot(root.pos[2])).fold(0.0, f32::max),
        }
    }
}

/// What lies on the inner side of some planes, given as normal and offset, in a certain weather.
#[derive(Clone, Debug)]
pub struct Region {
    pub edges: Vec<Vec4>,
    pub wind: f32,
    pub rain: f32,
}

impl Region {
    /// Whether any of a ball may be inside.
    pub fn reaches(&self, middle: Vec3, r: f32) -> bool {
        self.edges.iter().all(|edge| edge.dot(middle.extend(1.0)) >= -r)
    }

    /// The same from the point of view of a tree: in the coordinates of its mesh.
    pub fn seen_from(&self, tree: &Plant) -> OwnRegion {
        let [x, y, z, scale, turn, own, look, _] = *tree;
        // These two are `stretch` and `lean` in tree.wgsl
        let tall = scale * (1.0 + 0.22 * ((own * 7.31).fract() - 0.5));
        let lean = look.floor() * 0.01;
        let (sin, cos) = turn.sin_cos();
        let mut edges = [Vec4::W; OwnRegion::ROOM];
        for (edge, own) in self.edges.iter().zip(&mut edges) {
            let n = edge.xyz();
            let (across, along) = (n.x * cos - n.z * sin, n.x * sin + n.z * cos);
            let normal = vec3(across * scale, (across * lean + n.y) * tall, along * scale);
            *own = normal.extend(n.dot(vec3(x, y, z)) + edge.w);
        }
        OwnRegion { edges, count: self.edges.len(), scale, tall, wind: self.wind, rain: self.rain }
    }
}

/// A region from the point of view of a tree.
pub struct OwnRegion {
    edges: [Vec4; Self::ROOM],
    count: usize,
    /// Size of the tree across and upwards.
    scale: f32,
    tall: f32,
    wind: f32,
    rain: f32,
}

impl OwnRegion {
    /// Enough for the edges of a view together with those of a shadow map.
    const ROOM: usize = 10;

    /// Whether any of the piece may be inside, wherever the wind moves it.
    pub fn touches(&self, piece: &Piece) -> bool {
        let slack = self.slack(piece);
        self.edges[..self.count].iter().all(|edge| {
            let n = edge.xyz();
            n.dot(piece.middle) + n.abs().dot(piece.half) + edge.w + slack >= 0.0
        })
    }

    /// How far a corner can be from its place in the mesh, in metres. This has to allow for all that `swayed` does in
    /// plant.wgsl, and `rooted` in flora.wgsl.
    fn slack(&self, piece: &Piece) -> f32 {
        let strength = self.wind * (0.62 + 0.62 * self.wind);
        let top = ((piece.middle.y + piece.half.y) * self.tall).max(0.0);
        let bend = top * top * 0.0013 / (1.0 + top * 0.03) + piece.sway * 0.36;
        let shiver = piece.sway * 0.17;
        let roots = if piece.roots > 0.0 { piece.roots * self.scale * STEEPEST + 0.3 } else { 0.0 };
        strength * (bend + shiver) + self.rain * piece.sway * 0.06 + roots
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grow::{noise::Rng, trees::grow_tree};

    #[test]
    fn every_triangle_ends_up_in_one_piece() {
        for mesh in grow_tree(6) {
            let (indices, pieces) = cut(&mesh);
            let sorted = |list: &[u32]| {
                let mut triangles: Vec<[u32; 3]> = bytemuck::cast_slice(list).to_vec();
                triangles.iter_mut().for_each(|triangle| triangle.sort_unstable());
                triangles.sort_unstable();
                triangles
            };
            assert_eq!(sorted(&indices), sorted(&mesh.i));
            let mut next = 0;
            for piece in &pieces {
                assert_eq!(piece.indices.start, next);
                next = piece.indices.end;
                assert!(
                    indices[piece.indices.start as usize..next as usize]
                        .iter()
                        .all(|&i| mesh.v[i as usize].is_bark() == piece.bark)
                );
            }
            assert_eq!(next as usize, indices.len());
        }
    }

    /// Trees in random places and winds, against a view: whatever is left out has all its corners outside.
    #[test]
    fn nothing_in_view_is_left_out() {
        let mut rng = Rng::new(3);
        let mut next = |from: f32, to: f32| from + rng.next() as f32 * (to - from);
        let edges =
            vec![Vec4::new(0.8, 0.0, -0.6, 0.0), Vec4::new(-0.8, 0.0, -0.6, 0.0), Vec4::new(0.0, -0.9, -0.43, 0.0)];
        let (mut kept, mut left_out) = (0, 0);
        for i in 0..60 {
            let mesh = &grow_tree(i % 46)[1];
            let (indices, pieces) = cut(mesh);
            let tree = [
                next(-30.0, 30.0),
                next(-20.0, 5.0),
                next(-40.0, 5.0),
                next(0.6, 1.5),
                next(0.0, 6.0),
                next(0.0, 1.0),
                next(-9.0, 9.0),
                0.0,
            ];
            let region = Region { edges: edges.clone(), wind: next(0.0, 1.5), rain: next(0.0, 1.0) };
            let own = region.seen_from(&tree);
            let (gust, time) = (next(0.0, 1.0), next(0.0, 100.0));
            for piece in &pieces {
                if own.touches(piece) {
                    kept += 1;
                    continue;
                }
                left_out += 1;
                let corners = &indices[piece.indices.start as usize..piece.indices.end as usize];
                let places = || corners.iter().map(|&i| place(&mesh.v[i as usize], &tree, &region, gust, time));
                assert!(edges.iter().any(|edge| places().all(|p| edge.dot(p.extend(1.0)) < 0.0)));
            }
        }
        assert!(kept > 20 && left_out > 20, "{kept} and {left_out} pieces do not test much");
    }

    /// `stand` in flora.wgsl, on ground that rises towards one side.
    fn place(corner: &Vertex, tree: &Plant, region: &Region, gust: f32, time: f32) -> Vec3 {
        let [x, y, z, scale, turn, own, look, _] = *tree;
        let [px, py, pz] = corner.pos;
        let py = py * (1.0 + 0.22 * ((own * 7.31).fract() - 0.5));
        let px = px + look.floor() * 0.01 * py.max(0.0);
        let (sin, cos) = turn.sin_cos();
        let turned = |v: Vec3| vec3(cos * v.x + sin * v.z, v.y, cos * v.z - sin * v.x);
        let mut p = turned(vec3(px, py, pz) * scale);
        let normal = turned(Vec3::from_array([0, 1, 2].map(|axis| f32::from(corner.normal[axis]) / 127.0)));

        let strength = region.wind * (0.62 + 0.62 * region.wind);
        let w = corner.wind().max(0.0);
        let h = p.y.max(0.0);
        let sway = (time.sin() * 0.35 + 0.65 * gust) * strength;
        let bend = sway * (h * h * 0.0013 / (1.0 + h * 0.03) + w * 0.17 * h.min(6.0) * 0.35);
        p += vec3(0.8, 0.0, 0.6) * bend;
        p.y -= w * region.rain * 0.06 * (time * 9.0).sin();
        p += vec3((time * 2.1).sin(), (time * 2.7).sin() * 0.8, (time * 1.9).cos())
            * (w * strength * 0.055 * (0.4 + gust));
        p += normal * (w * strength * 0.03 * (time * 7.0).sin() * (0.3 + gust));

        let mut p = p + vec3(x, y, z);
        let ground = y + (p.x - x) * 1.1;
        if corner.is_bark() && corner.wind() < 0.0 {
            p.y += (y - ground) * corner.wind();
        } else if corner.is_bark() && corner.pos[1] < -0.05 {
            p.y = p.y.min(ground - 0.25);
        }
        p
    }
}
