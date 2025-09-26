use bevy::math::{IVec3, Vec3, ivec3};

pub trait ICubeHex {
    fn hex_distance(&self, rhs: Self) -> u32;
    fn hex_rotate(&mut self, num_rots: u32);
    fn hex_rotate_left(&mut self);
    fn hex_rotate_right(&mut self);
}
impl ICubeHex for IVec3 {
    fn hex_distance(&self, rhs: Self) -> u32 {
        let dir = rhs - self;
        return (dir.x.abs() + dir.y.abs() + dir.z.abs()) as u32 / 2;
    }
    fn hex_rotate(&mut self, num_rots: u32) {
        for _ in 0..num_rots {
            self.hex_rotate_right();
        }
    }
    fn hex_rotate_left(&mut self) {
        *self = ivec3(-self.y, -self.z, -self.x);
    }
    fn hex_rotate_right(&mut self) {
        *self = ivec3(-self.z, -self.x, -self.y);
    }
}

pub trait CubeHex {
    fn hex_distance(&self, rhs: Self) -> f32;
    fn hex_round(&self) -> IVec3;
}
impl CubeHex for Vec3 {
    fn hex_distance(&self, rhs: Self) -> f32 {
        let dir = rhs - self;
        return (dir.x.abs() + dir.y.abs() + dir.z.abs()) / 2.0;
    }
    fn hex_round(&self) -> IVec3 {
        let mut x_round = self.x.round();
        let mut y_round = self.y.round();
        let mut z_round = self.z.round();

        let x_diff = (x_round - self.x).abs();
        let y_diff = (y_round - self.y).abs();
        let z_diff = (z_round - self.z).abs();

        if x_diff > y_diff && x_diff > z_diff {
            x_round = -y_round - z_round;
        } else if y_diff > z_diff {
            y_round = -x_round - z_round;
        } else {
            z_round = -x_round - y_round;
        }

        return ivec3(x_round as i32, y_round as i32, z_round as i32);
    }
}
