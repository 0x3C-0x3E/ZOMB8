pub mod snapshot_handler;
pub mod spawn_despawn_handler;

use std::collections::VecDeque;

use game::{
    ecs::{
        components::snapshot_sync::SnapshotSync,
        entities::{
            player::{Player, PlayerShootTimer},
            tile::Tile,
        },
        network_id::NetworkId,
        systems::{
            input::{get_input_map, input_system},
            rendering::RenderingState,
        },
        transform::{Position, RenderPosition, Velocity},
    },
    game::{
        audio_manager::{AudioHandler, SoundKind},
        state::State,
    },
};
use glam::Vec2;
use hecs::Entity;
use macroquad::input::{MouseButton, is_mouse_button_down, mouse_position};
use protocol::{
    config_parser::game_version,
    network_id::ProtocolNetworkId,
    packet::Packet,
    packets::{
        despawn_entity::PacketDespawnEntity,
        input::{InputMap, PacketInput},
        level_data::PacketLevelChunk,
        request::{PacketRequest, RequestKind},
        set_player_id::PacketSetPlayerId,
        shoot::PacketShoot,
        snapshot::{EntityState, PacketSnapshot},
        spawn_entity::{EntityKind, PacketSpawnEntity},
        version::PacketVersion,
        wave::PacketWave,
    },
};
use tokio::sync::{
    mpsc::{Receiver, Sender},
    watch,
};

pub struct ThisPlayer {
    e: Entity,
    id: NetworkId,

    prev_position: Position,
}

impl ThisPlayer {
    pub fn new(e: Entity, id: NetworkId) -> Self {
        Self {
            e,
            id,
            prev_position: Position(Vec2::ZERO),
        }
    }
}

pub struct Client {
    pub state: State,

    pub this_player: Option<ThisPlayer>,

    pub rendering_state: RenderingState,
    pub audio_handler: AudioHandler,

    pub out_recv: Receiver<Packet>,
    pub in_send: Sender<Packet>,

    pub input_send: watch::Sender<Packet>,
    pub input_seq: u32,
    pub last_maps: Vec<(u32, InputMap)>,
    pub last_sent_map: Option<InputMap>,

    pub last_snapshots: VecDeque<PacketSnapshot>,
    pub interp_timer: f32,

    pub verified: bool,
}

impl Client {
    pub async fn new(
        out_recv: Receiver<Packet>,
        in_send: Sender<Packet>,
        input_send: watch::Sender<Packet>,
    ) -> Self {
        let state = State::new();
        let rendering_state = RenderingState::new().await;
        let audio_manager = AudioHandler::load_sounds().await;

        Self {
            state,
            this_player: None,

            rendering_state,
            audio_handler: audio_manager,

            out_recv,
            in_send,

            input_send,
            input_seq: 0,
            last_maps: vec![],
            last_sent_map: None,

            last_snapshots: VecDeque::with_capacity(5),
            interp_timer: 0.0,
            verified: false,
        }
    }

    pub fn set_this_player_id(&mut self, id: NetworkId) {
        let Some(e) = self
            .state
            .world
            .query_mut::<(Entity, &NetworkId)>()
            .into_iter()
            .find(|(_, e_id)| **e_id == id)
            .map(|(e, _)| e)
        else {
            return;
        };

        self.this_player = Some(ThisPlayer::new(e, id));
    }

    pub fn get_player_state(&mut self) -> Option<(&mut Position, &mut Velocity)> {
        let player = self.this_player?.e;

        self.state
            .world
            .query_one_mut::<(&mut Position, &mut Velocity)>(player)
            .ok()
    }

    pub async fn send(&mut self, packet: Packet) {
        let _ = self.in_send.send(packet).await;
    }

    fn is_allowed_to_shoot(&mut self) -> bool {
        if let Some(player) = self.this_player.e {
            let timer = self.state.world.get::<&PlayerShootTimer>(player).unwrap();
            if timer.0 == 0.0 { true } else { false }
        } else {
            false
        }
    }

    pub async fn input_system(&mut self) {
        let input_map = get_input_map();
        let _ = self.check_for_new_input(&input_map);

        input_system(&mut self.state, self.this_player.id, &input_map);

        let is_allowed = self.is_allowed_to_shoot();

        if is_mouse_button_down(MouseButton::Left)
            && let Some((pos, _)) = self.get_player_state()
            && let Some(id) = self.this_player.id
            && is_allowed
        {
            let pos = *pos;
            let render_pos = self.rendering_state.camera.get_render_pos(&pos);
            let mouse_pos = glam::Vec2::new(mouse_position().0, mouse_position().1);

            let direction = mouse_pos - Vec2::from(render_pos);
            let angle = direction.y.atan2(direction.x).to_degrees();

            let payload = PacketShoot::new(id, pos.vec2(), angle);
            if let Ok(packet) = Packet::from_payload(payload) {
                self.send(packet).await;
            }

            self.audio_handler.play_sound_once(SoundKind::Shoot);
            if let Some(player) = self.this_player.e {
                let mut timer = self
                    .state
                    .world
                    .get::<&mut PlayerShootTimer>(player)
                    .unwrap();
                timer.0 = 0.3;
            }
        }
    }

    pub fn set_local_prev_pos(&mut self) {
        if let Some(player) = self.player {
            self.prev_pos = *self
                .state
                .world
                .get::<&Position>(player)
                .expect("player has no position");
        }
    }

    pub fn check_for_new_input(&mut self, current_map: &InputMap) -> anyhow::Result<()> {
        let changed = self.last_sent_map.as_ref() != Some(current_map);
        if changed {
            self.input_seq += 1;
            self.last_maps.push((self.input_seq, current_map.clone()));

            let payload = PacketInput::new(self.player_id, self.input_seq, current_map.clone());
            let packet = Packet::from_payload(payload)?;

            self.input_send.send_replace(packet);
            self.last_sent_map = Some(current_map.clone());
        }

        Ok(())
    }

    pub fn set_local_render_pos(&mut self, alpha: f32) {
        if let Some(player) = self.player
            && let Ok((render_pos, pos)) = self
                .state
                .world
                .query_one::<(&mut RenderPosition, &Position)>(player)
                .get()
        {
            render_pos.render_pos_lerp(&self.prev_pos, &pos, alpha);
        }
    }

    pub fn set_net_render_pos(&mut self, alpha: f32) {
        let mut snapshot_iter = self.last_snapshots.iter().rev();
        let sn_after = snapshot_iter.next();
        let sn_before = snapshot_iter.next();

        for (render_pos, id, pos) in self
            .state
            .world
            .query_mut::<(&mut RenderPosition, &NetworkId, &Position)>()
            .with::<&SnapshotSync>()
        {
            if *id == self.player_id {
                continue;
            }
            let Some(sn_before) = sn_before else {
                *render_pos = pos.vec2().into();
                continue;
            };

            let Some(sn_after) = sn_after else {
                *render_pos = pos.vec2().into();
                continue;
            };

            let Some(pos_before) = sn_before
                .entities
                .iter()
                .find(|(eid, _)| eid == id)
                .map(|(_, state)| state.pos)
            else {
                *render_pos = pos.vec2().into();
                continue;
            };

            let Some(pos_after) = sn_after
                .entities
                .iter()
                .find(|(eid, _)| eid == id)
                .map(|(_, state)| state.pos)
            else {
                *render_pos = pos.vec2().into();
                continue;
            };

            render_pos.render_pos_lerp(&Position(pos_before), &Position(pos_after), alpha);
        }
    }

    pub fn try_recv(&mut self) {
        while let Ok(packet) = self.out_recv.try_recv() {
            let _ = self.handle_packet(packet);
        }
    }

    pub async fn check_for_missing_critical_packets(&mut self) {
        if self.player_id == ProtocolNetworkId(0) {
            let payload = PacketRequest::new(RequestKind::PlayerId);
            if let Ok(packet) = Packet::from_payload(payload) {
                self.send(packet).await;
            }
        }

        if self.state.world.query_mut::<&Tile>().into_iter().len() == 0 {
            let payload = PacketRequest::new(RequestKind::LevelData);
            if let Ok(packet) = Packet::from_payload(payload) {
                self.send(packet).await;
            }
        }

        if self.state.current_wave == 0 {
            let payload = PacketRequest::new(RequestKind::Wave);
            if let Ok(packet) = Packet::from_payload(payload) {
                self.send(packet).await;
            }
        }

        if !self.verified {
            let payload = PacketRequest::new(RequestKind::Version);
            if let Ok(packet) = Packet::from_payload(payload) {
                self.send(packet).await;
            }
        }
    }

    pub fn handle_packet(&mut self, packet: Packet) -> anyhow::Result<()> {
        use protocol::packet::PacketKind;
        match packet.kind {
            PacketKind::Version => {
                let packet_version: PacketVersion = bincode::deserialize(&packet.payload)?;
                if packet_version.version_string == game_version() {
                    self.verified = true;
                } else {
                    panic!(
                        "version strings do not match. server: `{}`, client: `{}`",
                        packet_version.version_string,
                        game_version()
                    );
                }
            }
            PacketKind::SpawnEntity => {
                let packet_spawn_entity: PacketSpawnEntity = bincode::deserialize(&packet.payload)?;
                self.spawn_network_entity(packet_spawn_entity);
            }
            PacketKind::DespawnEntity => {
                let packet_despawn_entity: PacketDespawnEntity =
                    bincode::deserialize(&packet.payload)?;
                self.despawn_network_entity(packet_despawn_entity);
            }
            PacketKind::SetPlayerId => {
                let packet_set_player_id: PacketSetPlayerId =
                    bincode::deserialize(&packet.payload)?;
                self.set_this_player_id(packet_set_player_id.id);
                let player = self
                    .state
                    .world
                    .query_mut::<(Entity, &NetworkId)>()
                    .with::<&Player>()
                    .into_iter()
                    .find(|(_, n)| **n == self.player_id)
                    .map(|(e, _)| e)
                    .expect("client player does not exist");

                self.player = Some(player);
            }
            PacketKind::Snapshot => {
                let packet_snapshot: PacketSnapshot = bincode::deserialize(&packet.payload)?;
                self.last_snapshots.push_back(packet_snapshot.clone());
                if self.last_snapshots.len() > 5 {
                    self.last_snapshots.pop_front();
                }
                self.snapshot_handler(packet_snapshot);
            }
            PacketKind::LevelChunk => {
                let packet_level_data: PacketLevelChunk = bincode::deserialize(&packet.payload)?;
                for (id, pos) in packet_level_data.tiles {
                    self.spawn_network_entity_from_state(
                        EntityState {
                            kind: EntityKind::Tile,
                            pos,
                            vel: Vec2::ZERO,
                        },
                        id,
                    );
                }
            }
            PacketKind::Wave => {
                let packet_wave: PacketWave = bincode::deserialize(&packet.payload)?;
                self.state.current_wave = packet_wave.number;
            }
            _ => panic!("unhandled packet kind '{:?}'", packet.kind),
        }
        Ok(())
    }
}
