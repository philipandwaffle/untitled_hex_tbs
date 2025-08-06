use std::{
    collections::{HashMap, HashSet, VecDeque},
    f32::consts::PI,
};

use bevy::{
    ecs::resource::Resource,
    math::{IVec3, Quat, Vec3, VectorSpace},
    platform::sync,
    tasks::{ParallelSlice, futures_lite::stream::UnzipFuture},
};

use crate::world::hex_map::hex::{CubeHex, EnvType, Hex, ICubeHex, PropType, Traversable};

const NEIGHBOURS: [IVec3; 6] = [
    IVec3::new(1, -1, 0),
    IVec3::new(1, 0, -1),
    IVec3::new(0, 1, -1),
    IVec3::new(-1, 1, 0),
    IVec3::new(-1, 0, 1),
    IVec3::new(0, -1, 1),
];

const DIAGONALS: [IVec3; 6] = [
    IVec3::new(2, -1, -1),
    IVec3::new(1, 1, -2),
    IVec3::new(-1, 2, -1),
    IVec3::new(-2, 1, 1),
    IVec3::new(-1, -1, 2),
    IVec3::new(1, -2, 1),
];

#[derive(Resource)]
pub struct HexMap<T> {
    pub inner: HashMap<IVec3, T>,
}
impl<T> HexMap<T> {
    pub fn new() -> Self {
        return Self {
            inner: HashMap::new(),
        };
    }

    pub fn has_hex(&self, pos: &IVec3) -> bool {
        return self.inner.contains_key(pos);
    }

    pub fn add_hex(&mut self, pos: IVec3, val: T) {
        self.inner.insert(pos, val);
    }

    pub fn get_hex(&self, pos: &IVec3) -> Option<&T> {
        return self.inner.get(pos);
    }

    pub fn get_mut_hex(&mut self, pos: &IVec3) -> Option<&mut T> {
        return self.inner.get_mut(pos);
    }
}
impl HexMap<Hex> {
    pub fn ring(centre: IVec3, r: u32) -> Vec<IVec3> {
        let mut ring = vec![];
        let mut cur_hex = centre + (NEIGHBOURS[4] * r as i32);
        for i in 0..6 {
            for _ in 0..r {
                ring.push(cur_hex);
                cur_hex += NEIGHBOURS[i];
            }
        }

        return ring;
    }

    pub fn fill(centre: IVec3, r: u32) -> Vec<IVec3> {
        let mut fill = vec![centre];
        for i in 0..r {
            fill.append(&mut Self::ring(centre, i));
        }
        return fill;
    }

    pub fn flood_fill(
        &self,
        hex: IVec3,
        r: u32,
        env_type_filter: &Vec<EnvType>,
        prop_filter: &Vec<PropType>,
    ) -> HashMap<IVec3, u32> {
        let mut res = HashMap::new();
        if let Some(h) = self.get_hex(&hex) {
            if h.matches_filter(env_type_filter, prop_filter) {
                return res;
            }
        }
        res.insert(hex, r);

        let r = r as i32;
        self.flood_fill_r(&hex, r - 1, &mut res, env_type_filter, prop_filter);
        return res;
    }

    fn flood_fill_r(
        &self,
        hex: &IVec3,
        cur_depth: i32,
        visited: &mut HashMap<IVec3, u32>,
        env_type_filter: &Vec<EnvType>,
        prop_filter: &Vec<PropType>,
    ) {
        if cur_depth < 0 {
            // println!("skipping: {hex}, depth: {cur_depth}");
            return;
        }

        let mut to_add = vec![];
        for n in NEIGHBOURS.iter() {
            let cur_hex = hex + n;

            if let Some(hex) = self.get_hex(&cur_hex) {
                if hex.matches_filter(env_type_filter, prop_filter) {
                    // println!("skipping: {cur_hex}");
                    continue;
                }
            }
            to_add.push(cur_hex);

            {
                let cur_depth = cur_depth as u32;
                if visited.contains_key(&cur_hex) {
                    if visited[&cur_hex] <= cur_depth {
                        visited.insert(cur_hex, cur_depth);
                    }
                } else {
                    visited.insert(cur_hex, cur_depth);
                }
            }

            self.flood_fill_r(
                &cur_hex,
                cur_depth - 1,
                visited,
                env_type_filter,
                prop_filter,
            );
        }
    }

    pub fn line(source: IVec3, dest: IVec3, thickness: f32) -> Vec<IVec3> {
        let n = source.hex_distance(dest);
        let source = source.as_vec3();
        let dest = dest.as_vec3();

        let offset_dir = (dest - source).normalize();
        let offset = Quat::from_rotation_z(PI * 0.5).mul_vec3(offset_dir) * thickness;

        let mut hexes = HashSet::new();
        for i in 0..=n {
            for offset in [offset, -offset] {
                let t = i as f32 / n as f32;
                hexes.insert((source + offset).lerp(dest + offset, t).hex_round());
            }
        }

        return hexes.into_iter().collect();
    }

    pub fn los_fill(
        &self,
        centre: IVec3,
        r: u32,
        los_thickness: f32,
        env_type_filter: &Vec<EnvType>,
        prop_filter: &Vec<PropType>,
    ) -> Vec<IVec3> {
        let mut hexes = vec![];

        for potential_hex in HexMap::fill(centre, r) {
            if HexMap::line(centre, potential_hex, los_thickness)
                .iter()
                .all(|hex_pos| {
                    if hexes.contains(&potential_hex) {
                        return true;
                    }
                    if let Some(hex) = self.get_hex(hex_pos) {
                        return !hex.matches_filter(env_type_filter, prop_filter);
                    }
                    return true;
                })
            {
                hexes.push(potential_hex);
            }
        }
        return hexes;
    }

    fn generate_flow_field(
        &self,
        from: IVec3,
        to: IVec3,
        env_type_filter: &Vec<EnvType>,
        prop_filter: &Vec<PropType>,
    ) -> HashMap<IVec3, Option<IVec3>> {
        let mut flow_field = HashMap::new();
        flow_field.insert(from, None);

        let mut frontier = VecDeque::new();
        frontier.push_back(from);

        while !frontier.is_empty() {
            let cur = frontier.pop_front().unwrap();

            if cur == to {
                break;
            }

            let cur_hex = self.get_hex(&cur);
            if cur_hex.is_none_or(|h| h.matches_filter(env_type_filter, prop_filter)) {
                continue;
            }

            for n in NEIGHBOURS {
                let next = cur + n;
                let next_hex = self.get_hex(&next);
                if flow_field.contains_key(&next)
                    || self
                        .get_hex(&next)
                        .is_none_or(|h| h.matches_filter(env_type_filter, prop_filter))
                {
                    continue;
                }

                frontier.push_back(next);
                flow_field.insert(next, Some(cur));
            }
        }

        return flow_field;
    }

    pub fn a_star(
        &self,
        from: IVec3,
        to: IVec3,
        env_type_filter: &Vec<EnvType>,
        prop_filter: &Vec<PropType>,
    ) -> Vec<IVec3> {
        let mut path = vec![];
        let flow_field = self.generate_flow_field(from, to, env_type_filter, prop_filter);
        println!("flow field:{flow_field:?}");
        if flow_field.get(&to).is_none_or(|val| val.is_none()) {
            println!("from {from:?}, to {to:?}");
            return path;
        }

        let mut cur = to;
        while cur != from {
            path.push(cur);
            cur = flow_field[&cur].unwrap();
        }

        path.push(from);
        path.reverse();
        return path;
    }
}
