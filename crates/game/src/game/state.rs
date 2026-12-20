use hecs::World;

use crate::ecs::components::weapons::WeaponDb;

pub struct State {
    pub world: World,
    pub current_wave: u32,
    pub weapon_db: WeaponDb,
}

impl State {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            current_wave: 0,
            weapon_db: WeaponDb::load("assets/weapons.json"),
        }
    }
}
