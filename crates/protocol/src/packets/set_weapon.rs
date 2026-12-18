use serde::{Deserialize, Serialize};

use crate::{
    network_id::ProtocolNetworkId,
    packet::{PacketKind, PacketPayload},
};

#[derive(Serialize, Deserialize)]
pub struct PacketSetWeapon {
    pub id: ProtocolNetworkId,
    pub weapon_kind: u8, // WeaponKind
}

impl PacketPayload for PacketSetWeapon {
    const KIND: PacketKind = PacketKind::SetWeapon;
}

impl PacketSetWeapon {
    pub fn new(id: ProtocolNetworkId, weapon_kind: u8) -> Self {
        Self { id, weapon_kind }
    }
}
