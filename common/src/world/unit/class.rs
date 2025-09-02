use crate::world::unit::unit::Unit;

pub enum UnitClass {
    Grenadier,
}
impl Into<Unit> for UnitClass {
    fn into(self) -> Unit {
        todo!()
    }
}
