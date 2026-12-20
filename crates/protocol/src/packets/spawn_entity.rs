use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::{
    network_id::ProtocolNetworkId,
    packet::{PacketKind, PacketPayload},
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum EntityKind {
    Tile,
    Player,
    Zombie,
    Bullet,
    HealthPack,
    WeaponCrate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpawnData {
    Tile,
    Player {
        color: u8,
    },
    Zombie {
        max_health: u32,
    },
    Bullet {
        linked_player: ProtocolNetworkId,
        weapon_kind: u8, // WeaponKind
    },
    HealthPack,
    WeaponCrate,
}

impl SpawnData {
    pub fn kind(&self) -> EntityKind {
        match self {
            SpawnData::Tile => EntityKind::Tile,
            SpawnData::Player { .. } => EntityKind::Player,
            SpawnData::Zombie { .. } => EntityKind::Zombie,
            SpawnData::Bullet { .. } => EntityKind::Bullet,
            SpawnData::HealthPack => EntityKind::HealthPack,
            SpawnData::WeaponCrate => EntityKind::WeaponCrate,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct PacketSpawnEntity {
    pub network_id: ProtocolNetworkId,
    pub data: SpawnData,
    pub pos: Vec2,
}

impl PacketPayload for PacketSpawnEntity {
    const KIND: PacketKind = PacketKind::SpawnEntity;
}

impl PacketSpawnEntity {
    pub fn new(network_id: ProtocolNetworkId, data: SpawnData, pos: Vec2) -> Self {
        Self {
            network_id,
            data,
            pos,
        }
    }
}
