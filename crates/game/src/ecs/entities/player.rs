use glam::Vec2;
use hecs::{Entity, World};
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
    },
    network_id::NetworkId,
    transform::{RenderPosition, Velocity},
};

#[derive(Serialize, Deserialize)]
pub struct Player;

impl Player {
    pub fn spawn(world: &mut World, pos: Position, network_id: NetworkId) -> Entity {
        world.spawn((
            Player,
            CurrentWeapon::set_weapon(),
            Health::new(100, 100),
            Score(0),
            pos,
            RenderPosition::from(pos),
            Velocity(Vec2::ZERO),
            SnapshotSync(EntityKind::Player),
            EntityKind::Player,
            network_id,
            Moveable,
            Collideable,
            CollisionMesh::from_rect(Rect::new(0.5, 0.5, 7.0, 7.0)),
            Sprite::new(
                "player",
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 8.0,
                    h: 8.0,
                },
            ),
            AnimController {
                tick: 0.0,
                frame: 0,
                state: Box::new(PlayerAnimState::default()),
            },
        ))
    }
}

pub struct CurrentWeapon {
    shoot_timer: f32,
    max_shoot_timer: f32,
    bullets: u32,
    max_bullets: u32,
    pub kind: WeaponKind,
}

pub enum WeaponKind {
    Pistol,
}

impl CurrentWeapon {
    pub fn set_weapon() -> Self {
        Self {
            shoot_timer: 0.0,
            max_shoot_timer: 0.3,
            bullets: 15,
            max_bullets: 15,
            kind: WeaponKind::Pistol,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.shoot_timer -= dt;
        if self.shoot_timer < 0.0 {
            self.shoot_timer = 0.0;
        }
    }

    pub fn allowed_to_shoot(&self) -> bool {
        self.shoot_timer == 0.0 && self.bullets > 0
    }

    pub fn reload(&mut self) {
        self.bullets = self.max_bullets;
    }

    pub fn reset_timer(&mut self) {
        self.shoot_timer = self.max_shoot_timer;
    }
}
