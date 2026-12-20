use glam::Vec2;
use hecs::{Entity, EntityBuilder, World};
use macroquad::math::Rect;
use protocol::packets::spawn_entity::EntityKind;
use serde::{Deserialize, Serialize};

use crate::ecs::{
    components::{
        animation::{AnimController, PlayerAnimState},
        health::Health,
        moveable::{Collideable, CollisionMesh, Moveable},
        score::Score,
        snapshot_sync::SnapshotSync,
        sprite::Sprite,
        transform::Position,
        weapons::CurrentWeapon,
    },
    network_id::NetworkId,
    transform::{RenderPosition, Velocity},
};

#[derive(Serialize, Deserialize)]
pub struct Player;

#[derive(Default, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerColor {
    #[default]
    White = 0,
    Red = 1,
    Blue = 2,
    Yellow = 3,
}

impl TryFrom<u8> for PlayerColor {
    type Error = ();

    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(Self::White),
            1 => Ok(Self::Red),
            2 => Ok(Self::Blue),
            3 => Ok(Self::Yellow),
            _ => Err(()),
        }
    }
}

impl Player {
    pub fn spawn(
        world: &mut World,
        pos: Position,
        network_id: NetworkId,
        color: PlayerColor,
    ) -> Entity {
        let mut builder = EntityBuilder::new();
        builder
            .add(Player)
            .add_bundle((
                SnapshotSync(EntityKind::Player),
                EntityKind::Player,
                network_id,
            ))
            .add(CurrentWeapon::default())
            .add(Health::new(100, 100))
            .add(Score(0))
            .add_bundle((pos, RenderPosition::from(pos), Velocity(Vec2::ZERO)))
            .add_bundle((
                Moveable,
                Collideable,
                CollisionMesh::from_rect(Rect::new(0.5, 0.5, 7.0, 7.0)),
            ))
            .add_bundle((
                Sprite::new(
                    "player",
                    Rect {
                        x: 0.0,
                        y: (color as u8) as f32 * 8.0,
                        w: 8.0,
                        h: 8.0,
                    },
                ),
                AnimController {
                    tick: 0.0,
                    frame: 0,
                    state: Box::new(PlayerAnimState::Idle(color)),
                },
                color,
            ));
        world.spawn(builder.build())
    }
}
