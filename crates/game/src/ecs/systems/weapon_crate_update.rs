use hecs::{Entity, World};
use protocol::packets::spawn_entity::EntityKind;

use crate::ecs::{
    components::{moveable::CollisionMesh, weapons::WeaponKind},
    entities::{player::Player, weapon_crate::WeaponCrate},
    network_id::NetworkId,
    systems::zombie_movement::get_closest_entity,
    transform::Position,
};

pub fn weapon_crate_update_system(
    world: &mut World,
) -> (Vec<(Entity, NetworkId)>, Vec<(NetworkId, WeaponKind)>) {
    let mut to_remove = Vec::new();
    let mut to_set = Vec::new();
    for (e, pos, mesh, id) in world
        .query::<(Entity, &Position, &CollisionMesh, &NetworkId)>()
        .with::<&WeaponCrate>()
        .iter()
    {
        if mesh.any_of_kind(EntityKind::Player) {
            let Some(player) = get_closest_entity::<&Player>(world, pos) else {
                continue;
            };

            let Ok(pid) = world.query_one::<&NetworkId>(player).get().cloned() else {
                continue;
            };

            to_set.push((pid, WeaponKind::get_random_from_crate()));
            to_remove.push((e, *id));
        }
    }
    (to_remove, to_set)
}
