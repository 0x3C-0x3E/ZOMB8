use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::{
    network_id::ProtocolNetworkId,
    packet::{PacketKind, PacketPayload},
};

#[derive(Debug, Serialize, Deserialize)]
pub struct PacketLevelChunk {
    pub total_chunks: u32,
    pub chunk_id: u32,
    pub tiles: Vec<(ProtocolNetworkId, Vec2)>,
}

impl PacketPayload for PacketLevelChunk {
    const KIND: PacketKind = PacketKind::LevelChunk;
}

impl PacketLevelChunk {
    pub fn new(total_chunks: u32, chunk_id: u32, tiles: Vec<(ProtocolNetworkId, Vec2)>) -> Self {
        Self {
            total_chunks,
            chunk_id,
            tiles,
        }
    }
}
