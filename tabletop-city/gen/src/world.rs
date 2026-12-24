//! A finished place with its streets, traffic and people.

use indexmap::IndexMap;

use crate::actors::*;
use crate::land::*;
use crate::leaves::Leaves;
use crate::people::People;
use crate::prelude::*;
use crate::roads::*;
use crate::street::*;
use crate::traffic::Traffic;
use crate::vehicles::Cars;
use crate::walks::*;

/// How much there is of everything: 1 is what a large screen shows.
#[derive(Clone, Copy, Debug)]
pub struct Amount {
    pub trees: f64,
    pub cars: f64,
    pub people: f64,
    /// how much thicker the sheets of card are
    pub card: f64,
}
impl Default for Amount {
    fn default() -> Self {
        Self { trees: 1.0, cars: 1.0, people: 1.0, card: 1.0 }
    }
}

pub struct World {
    pub city: City,
    pub cx: Ctx,
    pub roofs: Roofs,
    pub net: RoadNet,
    pub ways: Ways,
    pub kit: Kit,
    /// views at eye level, found among the finished streets
    pub scenes: IndexMap<String, View>,
    pub lamps: LampMap,
    pub heights: HeightMap,
    pub groves: Vec<Grove>,
    pub leaves: Leaves,
    pub traffic: Traffic,
    pub cars: Cars,
    pub people: People,
    pub furniture: Furniture,
    pub water: Buf,
    pub land: Option<LandMeshes>,
    pub horizon: Option<Buf>,
    pub actors: Actors,
}

impl World {
    pub fn build(id: PlaceId, seed: f64, much: Amount) -> Self {
        let (city, cx) = lay(id, seed);
        Self::finish(city, cx, much)
    }
    /// Everything that follows from the streets and houses.
    pub fn finish(mut city: City, mut cx: Ctx, much: Amount) -> Self {
        let seed = city.seed;
        let mut roofs = roof_index(&city, &cx);
        let mut net = road_net(&city);
        prune_trees(&mut city, &cx, &net, &roofs);
        roofs.trees.clone_from(&city.trees);
        road_marks(&mut city, &net);
        let ways = walk_net(&city, &mut net, &roofs);
        bed_roads(&mut city, &mut cx, &net, &ways, much.card);
        roofs.trees.clone_from(&city.trees);
        let kit = furnish(&mut city, &cx, &mut net, &ways, &roofs, seed);
        roofs.trees.clone_from(&city.trees);
        let scenes = scenes(&city, &cx, &net, &roofs, &kit);
        let lamps = lamp_map(&kit, &net);
        let heights = height_map(&city, &cx);
        let groves = groves(&city.trees, much.trees);
        let leaves = Leaves::new(&city.trees, much.trees);
        let traffic = Traffic::new(&net, much.cars, seed);
        let cars = Cars::new(&traffic, seed);
        let people = People::new(&city, &cx, &ways, &kit, much.people, seed);
        let furniture = Furniture::new(&kit);
        let water = water(&city, &cx);
        let (land, hills) = if cx.land.is_some() {
            (Some(land_meshes(&city, &cx, much.card)), None)
        } else {
            (None, Some(horizon(&city, &cx)))
        };
        let actors = Actors::new(&city, &cx);
        Self {
            city,
            cx,
            roofs,
            net,
            ways,
            kit,
            scenes,
            lamps,
            heights,
            groves,
            leaves,
            traffic,
            cars,
            people,
            furniture,
            water,
            land,
            horizon: hills,
            actors,
        }
    }
}
/// Streets, houses and landmarks of a place.
pub fn lay(id: PlaceId, seed: f64) -> (City, Ctx) {
    match id {
        PlaceId::River => crate::river::build_city(seed),
        _ => crate::lay::build_place(id, seed),
    }
}
