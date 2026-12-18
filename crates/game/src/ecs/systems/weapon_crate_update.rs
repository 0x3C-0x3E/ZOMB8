use hecs::{Entity, World};
use protocol::packets::spawn_entity::EntityKind;

use crate::ecs::{
    components::{health::Health, moveable::CollisionMesh},
    entities::{player::Player, weapon_crate::WeaponCrate},
    network_id::NetworkId,
    systems::zombie_movement::get_closest_entity,
    transform::Position,
};

pub fn weapon_crate_update_system(world: &mut World) -> Vec<(Entity, NetworkId)> {
    let mut to_remove = Vec::new();
    for (e, pos, mesh, id) in world
        .query::<(Entity, &Position, &CollisionMesh, &NetworkId)>()
        .with::<&WeaponCrate>()
        .iter()
    {
        if mesh.any_of_kind(EntityKind::Player) {
            let Some(player) = get_closest_entity::<&Player>(world, pos) else {
                continue;
            };
            let mut health = world.get::<&mut Health>(player).unwrap();
            health.health = health.health.saturating_add(50).clamp(0, health.max);
            to_remove.push((e, *id));
        }
    }
    to_remove
}
