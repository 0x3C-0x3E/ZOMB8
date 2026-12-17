use anyhow::anyhow;
use num_enum::TryFromPrimitive;
use serde::Serialize;

pub const MAX_DATAGRAM_SIZE: usize = 64 * 256;
const HEADER_LEN: usize = 7; // 2 len + 1 kind + 4 checksum

#[repr(u8)]
#[derive(Debug, Clone, Copy, TryFromPrimitive)]
pub enum PacketKind {
    Ping,
    Version,
    Request,

    SetPlayerId,
    LevelData,
    Wave,

    SpawnEntity,
    DespawnEntity,

    Snapshot,
    Input,
    Shoot,
}

impl From<PacketKind> for u8 {
    fn from(value: PacketKind) -> Self {
        value as u8
    }
}

pub trait PacketPayload: Serialize {
    const KIND: PacketKind;
}

#[derive(Debug, Clone)]
pub struct Packet {
    pub len: u16,
    pub kind: PacketKind,
    pub checksum: u32,
    pub payload: Vec<u8>,
}

impl Packet {
    pub fn from_payload<T: PacketPayload>(payload: T) -> Result<Self, bincode::Error> {
        let payload = bincode::serialize(&payload)?;
        let checksum = crc32fast::hash(&payload);
        let len = u16::try_from(HEADER_LEN + payload.len())
            .map_err(|_| bincode::ErrorKind::Custom("payload too large".into()))?;
        Ok(Self {
            len,
            kind: T::KIND,
            checksum,
            payload,
        })
    }
}

impl From<&Packet> for Vec<u8> {
    fn from(packet: &Packet) -> Self {
        let mut bytes = Vec::with_capacity(HEADER_LEN + packet.payload.len());
        bytes.extend_from_slice(&packet.len.to_le_bytes());
        bytes.push(packet.kind.into());
        bytes.extend_from_slice(&packet.checksum.to_le_bytes());
        bytes.extend_from_slice(&packet.payload);

        bytes
    }
}

impl TryFrom<&[u8]> for Packet {
    type Error = ();

    fn try_from(buffer: &[u8]) -> Result<Self, Self::Error> {
        if buffer.len() < HEADER_LEN {
            return Err(());
        }

        let len = u16::from_le_bytes([buffer[0], buffer[1]]);
        if len as usize != buffer.len() {
            println!("slice len did not match reported len");
            return Err(());
        }

        let kind = PacketKind::try_from(buffer[2]).map_err(|_| ())?;
        let checksum = u32::from_le_bytes([buffer[3], buffer[4], buffer[5], buffer[6]]);

        let payload = buffer[HEADER_LEN..buffer.len()].to_vec();
        if checksum != crc32fast::hash(&payload) {
            println!("packet did not match its checksum");
            return Err(());
        }

        Ok(Self {
            len,
            kind,
            checksum,
            payload,
        })
    }
}
