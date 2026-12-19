pub mod render_update;
pub mod snapshot_handler;
pub mod spawn_despawn_handler;

use std::collections::VecDeque;

use anyhow::{Context, bail};
use game::{
    ecs::{
        components::weapons::{CurrentWeapon, WeaponDb, WeaponKind},
        entities::tile::Tile,
        network_id::NetworkId,
        systems::{
            input::{get_input_map, input_system},
            rendering::RenderingState,
        },
        transform::{Position, Velocity},
    },
    game::{
        audio_manager::{AudioHandler, SoundKind},
        state::State,
    },
};
use glam::Vec2;
use hecs::Entity;
use macroquad::{
    input::{MouseButton, is_mouse_button_down, mouse_position},
    rand,
};
use protocol::{
    config_parser::game_version,
    packet::Packet,
    packets::{
        despawn_entity::PacketDespawnEntity,
        input::{InputMap, PacketInput},
        level_data::PacketLevelChunk,
        request::{PacketRequest, RequestKind},
        set_player_id::PacketSetPlayerId,
        set_weapon::PacketSetWeapon,
        shoot::PacketShoot,
        snapshot::PacketSnapshot,
        spawn_entity::PacketSpawnEntity,
        version::PacketVersion,
        wave::PacketWave,
    },
};
use tokio::sync::{
    mpsc::{Receiver, Sender},
    watch,
};

pub struct LocalPlayer;

#[derive(Clone, Copy)]
pub struct PrevPosition(pub Position);

pub struct Client {
    pub state: State,

    pub local_id: Option<NetworkId>,

    pub rendering_state: RenderingState,
    pub audio_handler: AudioHandler,

    pub weapon_db: WeaponDb,

    pub out_recv: Receiver<Packet>,
    pub in_send: Sender<Packet>,

    pub input_send: watch::Sender<Packet>,
    pub input_seq: u32,
    pub last_maps: Vec<(u32, InputMap)>,
    pub last_sent_map: Option<InputMap>,

    pub last_snapshots: VecDeque<PacketSnapshot>,
    pub last_applied_tick: Option<u64>,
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

        let weapon_db = WeaponDb::load("assets/weapons.json");

        Self {
            state,
            local_id: None,

            rendering_state,
            audio_handler: audio_manager,
            weapon_db,

            out_recv,
            in_send,

            input_send,
            input_seq: 0,
            last_maps: vec![],
            last_sent_map: None,

            last_snapshots: VecDeque::with_capacity(5),
            last_applied_tick: None,
            interp_timer: 0.0,
            verified: false,
        }
    }

    pub async fn send(&mut self, packet: Packet) {
        let _ = self.in_send.send(packet).await;
    }

    pub fn set_local_id(&mut self, id: NetworkId) {
        self.local_id = Some(id);
        self.tag_local_player(id);
    }

    pub fn tag_local_player(&mut self, id: NetworkId) {
        let found = self
            .state
            .world
            .query_mut::<(Entity, &NetworkId, &Position)>()
            .into_iter()
            .find_map(|(e, nid, pos)| (*nid == id).then_some((e, *pos)));

        if let Some((e, pos)) = found {
            let _ = self.state.world.insert(e, (LocalPlayer, PrevPosition(pos)));
            if let Ok(mut w) = self.state.world.get::<&mut CurrentWeapon>(e) {
                w.set(WeaponKind::Pistol, self.weapon_db.get(WeaponKind::Pistol));
            }
        }
    }

    pub fn player(&self) -> Option<Entity> {
        let mut q = self.state.world.query::<Entity>().with::<&LocalPlayer>();
        q.iter().next()
    }

    pub fn get_player_state(&mut self) -> Option<(&mut Position, &mut Velocity)> {
        let e = self.player()?;
        self.state
            .world
            .query_one_mut::<(&mut Position, &mut Velocity)>(e)
            .ok()
    }

    fn is_allowed_to_shoot(&self, player: Entity) -> bool {
        self.state
            .world
            .get::<&CurrentWeapon>(player)
            .is_ok_and(|t| t.allowed_to_shoot())
    }

    pub async fn input_system(&mut self) {
        let (Some(player), Some(id)) = (self.player(), self.local_id) else {
            return;
        };

        let input_map = get_input_map();
        let _ = self.check_for_new_input(&input_map);

        input_system(&mut self.state, id, &input_map);

        if !is_mouse_button_down(MouseButton::Left) || !self.is_allowed_to_shoot(player) {
            return;
        }

        let Ok(pos) = self.state.world.get::<&Position>(player).map(|p| *p) else {
            return;
        };

        let render_pos = self.rendering_state.camera.get_render_pos(&pos);
        let mouse_pos = glam::Vec2::new(mouse_position().0, mouse_position().1);

        let direction = mouse_pos - Vec2::from(render_pos);
        let angle = direction.y.atan2(direction.x).to_degrees();

        let weapon_kind = {
            let Ok(weapon) = self.state.world.get::<&CurrentWeapon>(player) else {
                return;
            };
            weapon.kind
        };

        let payload = PacketShoot::new(id, pos.vec2(), angle, weapon_kind as u8);
        if let Ok(packet) = Packet::from_payload(payload) {
            self.send(packet).await;
        }

        if weapon_kind == WeaponKind::Shotgun {
            for _ in 0..3 {
                let payload = PacketShoot::new(
                    id,
                    pos.vec2(),
                    angle + rand::gen_range(-30.0, 30.0),
                    weapon_kind as u8,
                );
                if let Ok(packet) = Packet::from_payload(payload) {
                    self.send(packet).await;
                }
            }
        }

        self.audio_handler.play_sound_once(SoundKind::Shoot);

        if let Ok(mut w) = self.state.world.get::<&mut CurrentWeapon>(player) {
            w.reset_timer();
            w.shoot();
            if w.bullets == 0 {
                w.reload();
            }
        }
    }

    pub fn check_for_new_input(&mut self, current_map: &InputMap) -> anyhow::Result<()> {
        let Some(id) = self.local_id else {
            return Ok(());
        };

        if self.last_sent_map.as_ref() == Some(current_map) {
            return Ok(());
        }

        self.input_seq += 1;
        self.last_maps.push((self.input_seq, current_map.clone()));

        let packet =
            Packet::from_payload(PacketInput::new(id, self.input_seq, current_map.clone()))?;

        self.input_send.send_replace(packet);
        self.last_sent_map = Some(current_map.clone());

        Ok(())
    }

    pub async fn try_recv(&mut self) {
        while let Ok(packet) = self.out_recv.try_recv() {
            let _ = self.handle_packet(packet).await;
        }
    }

    pub async fn check_for_missing_critical_packets(&mut self) {
        if self.local_id.is_none() {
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

    pub async fn handle_packet(&mut self, packet: Packet) -> anyhow::Result<()> {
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
                self.set_local_id(packet_set_player_id.id);
            }
            PacketKind::SetWeapon => {
                let packet_set_weapon: PacketSetWeapon = bincode::deserialize(&packet.payload)?;
                if Some(packet_set_weapon.id) == self.local_id {
                    let player = self.player().context("no player")?;

                    let Ok(kind) = WeaponKind::try_from(packet_set_weapon.weapon_kind) else {
                        bail!("invalid weapon kind");
                    };

                    let mut weapon = self.state.world.get::<&mut CurrentWeapon>(player)?;
                    weapon.set(kind, self.weapon_db.get(kind));
                }
            }
            PacketKind::Snapshot => {
                let snapshot: PacketSnapshot = bincode::deserialize(&packet.payload)?;
                if let Some(last) = self.last_applied_tick {
                    if snapshot.tick <= last {
                        return Ok(());
                    }
                }

                self.last_snapshots.push_back(snapshot.clone());
                if self.last_snapshots.len() > 5 {
                    self.last_snapshots.pop_front();
                }

                self.last_applied_tick = Some(snapshot.tick);

                self.snapshot_handler(snapshot).await;
            }
            PacketKind::LevelChunk => {
                let packet_level_data: PacketLevelChunk = bincode::deserialize(&packet.payload)?;
                for (id, pos) in packet_level_data.tiles {
                    Tile::spawn(&mut self.state.world, Position::from(pos), id);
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
