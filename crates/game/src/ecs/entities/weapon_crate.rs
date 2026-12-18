use glam::Vec2;
use hecs::{Entity, World};
use macroquad::math::Rect;
use protocol::packets::spawn_entity::EntityKind;
use serde::{Deserialize, Serialize};

use crate::ecs::{
    components::{
        moveable::CollisionMesh, snapshot_sync::SnapshotSync, sprite::Sprite, transform::Position,
    },
    network_id::NetworkId,
    transform::Velocity,
};

#[derive(Serialize, Deserialize)]
pub struct WeaponCrate;

impl WeaponCrate {
    pub fn spawn(world: &mut World, pos: Position, network_id: NetworkId) -> Entity {
        world.spawn((
            WeaponCrate,
            pos,
            Velocity(Vec2::ZERO),
            network_id,
            SnapshotSync(EntityKind::WeaponCrate),
            EntityKind::WeaponCrate,
            CollisionMesh::from_rect(Rect::new(0.0, 0.0, 8.0, 8.0)),
            Sprite::new("spritesheet", Rect::new(80.0, 16.0, 8.0, 8.0)),
        ))
    }
}
