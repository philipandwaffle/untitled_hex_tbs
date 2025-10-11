use std::{
    collections::{HashMap, HashSet, VecDeque},
    f32::consts::PI,
    fmt,
    hash::Hash,
    marker::PhantomData,
};

use bevy::{
    ecs::resource::Resource,
    math::{IVec3, Quat, ivec3},
};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{MapAccess, Visitor},
    ser::{SerializeMap, SerializeSeq},
};

use crate::{
    config::config::ConfigTag,
    world::{
        hex::{
            env::r#type::EnvType,
            hex::Hex,
            hex_extension::{CubeHex, ICubeHex},
            prop::r#type::PropType,
        },
        hex_filter::HexFilter,
    },
};

pub const NEIGHBOURS: [IVec3; 6] = [
    IVec3::new(1, -1, 0),
    IVec3::new(1, 0, -1),
    IVec3::new(0, 1, -1),
    IVec3::new(-1, 1, 0),
    IVec3::new(-1, 0, 1),
    IVec3::new(0, -1, 1),
];

pub const DIAGONALS: [IVec3; 6] = [
    IVec3::new(2, -1, -1),
    IVec3::new(1, 1, -2),
    IVec3::new(-1, 2, -1),
    IVec3::new(-2, 1, 1),
    IVec3::new(-1, -1, 2),
    IVec3::new(1, -2, 1),
];

#[derive(Debug, Resource, Clone)]
pub struct HexMap<T> {
    pub inner: HashMap<IVec3, T>,
}
impl<T> HexMap<T> {
    pub fn new() -> Self {
        return Self {
            inner: HashMap::new(),
        };
    }
    pub fn from_hash_map(map: HashMap<IVec3, T>) -> Self {
        return Self { inner: map };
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
impl Serialize for HexMap<Hex> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.inner.len()))?;
        for (k, v) in &self.inner {
            map.serialize_entry(&format!("{},{},{}", k.x, k.y, k.z), v)?;
        }
        map.end()
    }
}
impl<'de> Deserialize<'de> for HexMap<Hex> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(HexMapVisitor::new())
    }
}
impl ConfigTag for HexMap<Hex> {}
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
            return;
        }

        let mut to_add = vec![];
        for n in NEIGHBOURS.iter() {
            let cur_hex = hex + n;

            if let Some(hex) = self.get_hex(&cur_hex) {
                if hex.matches_filter(env_type_filter, prop_filter) {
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
        hex_filter: &HexFilter,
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
                        return !hex_filter.matches(hex);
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

        if flow_field.get(&to).is_none_or(|val| val.is_none()) {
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

struct HexMapVisitor {
    marker: PhantomData<fn() -> HexMap<Hex>>,
}

impl HexMapVisitor {
    fn new() -> Self {
        HexMapVisitor {
            marker: PhantomData,
        }
    }
}
impl<'de> Visitor<'de> for HexMapVisitor {
    type Value = HexMap<Hex>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a very special map")
    }

    fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
    {
        let mut map = HashMap::with_capacity(access.size_hint().unwrap_or(0));

        while let Some((key, value)) = access.next_entry::<String, Hex>()? {
            let key_vec = key
                .split(',')
                .map(|x| str::parse::<i32>(x).unwrap())
                .collect::<Vec<i32>>();
            map.insert(ivec3(key_vec[0], key_vec[1], key_vec[2]), value);
        }

        Ok(HexMap::from_hash_map(map))
    }
}
