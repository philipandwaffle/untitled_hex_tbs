pub mod hex;
pub mod hex_map;
pub mod hex_space;

#[cfg(test)]
mod test_hex_space {
    use bevy::math::{IVec3, Vec2, ivec3, vec2};

    use crate::world::hex_map::{
        hex::{env::r#type::EnvType, hex::Hex, hex_extension::ICubeHex},
        hex_map::{DIAGONALS, HexMap, NEIGHBOURS},
        hex_space::HexSpace,
    };

    #[test]
    fn sandbox() {
        let hex_space = HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO);

        let one_hex_away = hex_space.ihex_to_pixel(NEIGHBOURS[0]);
        let two_hex_away = hex_space.ihex_to_pixel(DIAGONALS[0]);
        println!("{}", one_hex_away.length());
        println!("{}", two_hex_away.length());
    }

    #[test]
    fn ihex_to_pixel() {
        let hex_space = HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO);
        for hex in NEIGHBOURS {
            let pixel = hex_space.ihex_to_pixel(hex);
            println!("hex {hex} = pixel {pixel}");
            assert_eq!(hex_space.pixel_to_ihex(pixel), hex);
        }
    }

    #[test]
    fn flood_fill_dist() {
        let hm = HexMap::<Hex>::new();

        let r = 5;
        for (h, d) in hm.flood_fill(IVec3::ZERO, r, &vec![], &vec![]) {
            assert_eq!(h.hex_distance(IVec3::ZERO), r - d);
        }
    }

    #[test]
    fn flood_fill_blocked() {
        let mut hm = HexMap::<Hex>::new();
        let r = 5;

        for h in HexMap::<Hex>::fill(IVec3::ZERO, r) {
            hm.add_hex(h, Hex::default().with_env(EnvType::Grass));
        }
        for h in HexMap::<Hex>::ring(IVec3::ZERO, 2) {
            hm.get_mut_hex(&h).unwrap().env_type = EnvType::Water;
        }

        let num_hexes = hm
            .flood_fill(IVec3::ZERO, r, &vec![EnvType::Water], &vec![])
            .len();
        assert_eq!(num_hexes, 7);
    }
}
