use std::collections::HashMap;

use crate::client::Client;
use game::{
    ecs::{
        components::{health::Health, score::Score, snapshot_sync::SnapshotSync},
        entities::zombie::{Zombie, ZombieSpawnTimer},
        network_id::NetworkId,
        systems::{input::input_system_for_player, physics::physics_system_for_player},
        transform::{Position, Velocity},
    },
    game::audio_manager::SoundKind,
};
use hecs::Entity;
use protocol::{
    config_parser::tps,
    packet::Packet,
    packets::{
        request::{PacketRequest, RequestKind},
        snapshot::{EntityState, PacketSnapshot, TimerKind},
    },
};

impl Client {
    pub async fn snapshot_handler(&mut self, snapshot: PacketSnapshot) {
        self.interp_timer = 0.0;

        let PacketSnapshot {
            entities,
            entity_health,
            player_scores,
            timers,
            last_ack_seq,
            ..
        } = snapshot;

        self.apply_entity_states(entities, last_ack_seq).await;

        let index = self.network_index();
        self.apply_health(&index, entity_health);
        self.apply_scores(&index, player_scores);
        self.apply_zombie_timers(&timers);
    }

    fn network_index(&self) -> HashMap<NetworkId, Entity> {
        self.state
            .world
            .query::<(Entity, &NetworkId)>()
            .with::<&SnapshotSync>()
            .iter()
            .map(|(e, id)| (*id, e))
            .collect()
    }

    async fn apply_entity_states(
        &mut self,
        entities: Vec<(NetworkId, EntityState)>,
        last_ack_seq: u32,
    ) {
        let index = self.network_index();
        let mut to_spawn = Vec::new();
        let mut to_retain = Vec::new();

        for (id, new_state) in entities {
            to_retain.push(id);
            let Some(&e) = index.get(&id) else {
                to_spawn.push((id, new_state));
                continue;
            };

            if let Ok((pos, vel)) = self
                .state
                .world
                .query_one_mut::<(&mut Position, &mut Velocity)>(e)
            {
                *pos = new_state.pos.into();
                *vel = new_state.vel.into();
            }

            if Some(id) == self.local_id {
                self.reconcile_local_player(e, last_ack_seq);
            }
        }

        for (id, _state) in to_spawn {
            let payload = PacketRequest::new(RequestKind::MissingEntity { id });
            if let Ok(packet) = Packet::from_payload(payload) {
                self.send(packet).await;
            }
        }

        for (id, e) in index {
            if !to_retain.contains(&id) {
                let _ = self.state.world.despawn(e);
            }
        }
    }

    fn reconcile_local_player(&mut self, player: Entity, last_ack_seq: u32) {
        let dt = 1.0 / tps() as f32;
        self.last_maps.retain(|(seq, _)| *seq > last_ack_seq);

        for (_, map) in &self.last_maps {
            if let Ok(mut vel) = self.state.world.get::<&mut Velocity>(player) {
                input_system_for_player(&mut vel, map);
            }
            physics_system_for_player(&self.state.world, player, dt);
        }
    }

    fn apply_health(
        &mut self,
        index: &HashMap<NetworkId, Entity>,
        updates: Vec<(NetworkId, (u32, u32))>,
    ) {
        for (id, (new_health, new_max)) in updates {
            let Some(&e) = index.get(&id) else {
                continue;
            };
            let Ok(health) = self.state.world.query_one_mut::<&mut Health>(e) else {
                continue;
            };

            let took_damage = health.health > new_health;
            health.health = new_health;
            health.max = new_max;

            if took_damage && Some(id) == self.local_id {
                self.rendering_state.shader_state.set_blood_material();
                self.audio_handler.try_play_sound(SoundKind::Hit);
            }
        }
    }

    fn apply_scores(&mut self, index: &HashMap<NetworkId, Entity>, updates: Vec<(NetworkId, u32)>) {
        for (id, new_score) in updates {
            let Some(&e) = index.get(&id) else {
                continue;
            };
            if let Ok(score) = self.state.world.query_one_mut::<&mut Score>(e) {
                score.0 = new_score;
            }
        }
    }

    fn apply_zombie_timers(&mut self, timers: &[(NetworkId, TimerKind, f32)]) {
        let zombie_timers: HashMap<NetworkId, f32> = timers
            .iter()
            .filter_map(|(id, kind, t)| match kind {
                TimerKind::ZombieSpawnTimer => Some((*id, *t)),
            })
            .collect();

        let mut expired = Vec::new();
        for (e, id, timer) in self
            .state
            .world
            .query_mut::<(Entity, &NetworkId, &mut ZombieSpawnTimer)>()
            .with::<&Zombie>()
        {
            match zombie_timers.get(id) {
                Some(&t) if t > 0.0 => timer.0 = t,
                _ => expired.push(e),
            }
        }

        for e in expired {
            let _ = self.state.world.remove_one::<ZombieSpawnTimer>(e);
        }
    }
}
