use game::{
    ecs::{
        components::weapons::WeaponKind,
        entities::{
            bullet::Bullet,
            health_pack::HealthPack,
            particle::{Particle, ParticleKind},
            player::Player,
            tile::Tile,
            weapon_crate::WeaponCrate,
            zombie::Zombie,
        },
        network_id::NetworkId,
        transform::{Position, Velocity},
    },
    game::audio_manager::SoundKind,
};
use glam::Vec2;
use hecs::Entity;
use protocol::packets::{
    despawn_entity::PacketDespawnEntity,
    spawn_entity::{EntityKind, PacketSpawnEntity, SpawnData},
};

use crate::client::Client;

impl Client {
    pub fn spawn_network_entity(&mut self, packet: PacketSpawnEntity) -> Entity {
        let id = packet.network_id;
        let pos = Position::from(packet.pos);

        match packet.data {
            SpawnData::Tile => Tile::spawn(&mut self.state.world, pos, id),
            SpawnData::Player { color } => {
                println!("{color}");
                Player::spawn(&mut self.state.world, pos, id, color.try_into().unwrap())
            }
            SpawnData::Zombie { max_health } => {
                Zombie::spawn(&mut self.state.world, pos, id, max_health)
            }
            SpawnData::Bullet {
                linked_player,
                weapon_kind,
            } => Bullet::spawn(
                &mut self.state.world,
                pos,
                Velocity(Vec2::ZERO),
                None,
                id,
                linked_player,
                WeaponKind::try_from(weapon_kind).unwrap(),
            ),
            SpawnData::HealthPack => HealthPack::spawn(&mut self.state.world, pos, id),
            SpawnData::WeaponCrate => WeaponCrate::spawn(&mut self.state.world, pos, id),
        }
    }

    pub fn despawn_network_entity(&mut self, packet: PacketDespawnEntity) {
        let found = self
            .state
            .world
            .query::<(Entity, &EntityKind, &NetworkId)>()
            .into_iter()
            .find(|(_, _, id)| **id == packet.network_id)
            .map(|(e, kind, _)| (e, *kind));

        if let Some((e, kind)) = found {
            use protocol::packets::spawn_entity::EntityKind;
            match kind {
                EntityKind::Player => {
                    self.rendering_state.shake_state.set_shake(0.4, 4.0);
                    self.spawn_particles(e, ParticleKind::DeathPlayer);
                    self.audio_handler.play_sound_once(SoundKind::Explosion);
                }
                EntityKind::Zombie => {
                    self.rendering_state.shake_state.set_shake(0.2, 3.0);
                    self.spawn_particles(e, ParticleKind::DeathZombie);
                    self.audio_handler.play_sound_once(SoundKind::Explosion);
                }
                EntityKind::Bullet => {
                    self.rendering_state.shake_state.set_shake(0.1, 2.0);
                    self.spawn_particles(e, ParticleKind::BulletCollision);
                }
                EntityKind::HealthPack => {
                    self.spawn_particles(e, ParticleKind::BulletCollision);
                    self.audio_handler.play_sound_once(SoundKind::HealthPack);
                }
                EntityKind::WeaponCrate => {
                    self.spawn_particles(e, ParticleKind::BulletCollision);
                    self.audio_handler.play_sound_once(SoundKind::HealthPack);
                }
                _ => {}
            }

            if Some(e) == self.player() {
                self.local_id = None;
            }

            let _ = self.state.world.despawn(e);
        }
    }

    pub fn spawn_particles(&mut self, entity: Entity, kind: ParticleKind) {
        let Ok(entity_pos) = self.state.world.get::<&Position>(entity) else {
            panic!("particle system cannot spawn on entity without position");
        };

        let pos = *entity_pos;
        drop(entity_pos);

        let particle_count = match kind {
            ParticleKind::DeathZombie => 5,
            ParticleKind::DeathPlayer => 10,
            ParticleKind::BulletCollision => 3,
            ParticleKind::BulletTrail => 2,
        };

        for _ in 0..particle_count {
            Particle::spawn(&mut self.state.world, pos, &kind);
        }
    }
}
