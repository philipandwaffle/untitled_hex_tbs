use common::world::unit::{group::Groups, unit::Unit};

pub struct GameInitialiser {
    groups: Groups<Unit>,
    num_groups: usize,
}
impl GameInitialiser {
    pub fn new(num_groups: usize) -> Self {
        let mut groups = vec![];
        for _ in 0..num_groups {
            groups.push(vec![]);
        }
        return Self {
            groups: Groups::new(groups),
            num_groups,
        };
    }

    pub fn push_unit(&mut self, group_i: usize, unit: Unit) -> Option<usize> {
        if let Some(group) = self.groups.inner.get_mut(group_i) {
            group.push(unit);
            return Some(group.len() - 1);
        } else {
            None
        }
    }
}
