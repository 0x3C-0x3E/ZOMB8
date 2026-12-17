use game::ecs::{
    components::snapshot_sync::SnapshotSync,
    network_id::NetworkId,
    transform::{Position, RenderPosition},
};
use protocol::packets::snapshot::PacketSnapshot;

use crate::client::{Client, LocalPlayer, PrevPosition};

impl Client {
    pub fn set_local_prev_pos(&mut self) {
        for (prev, pos) in self
            .state
            .world
            .query_mut::<(&mut PrevPosition, &Position)>()
            .with::<&LocalPlayer>()
        {
            prev.0 = *pos;
        }
    }

    pub fn set_local_render_pos(&mut self, alpha: f32) {
        for (render_pos, prev, pos) in self
            .state
            .world
            .query_mut::<(&mut RenderPosition, &PrevPosition, &Position)>()
            .with::<&LocalPlayer>()
        {
            render_pos.render_pos_lerp(&prev.0, pos, alpha);
        }
    }

    pub fn set_net_render_pos(&mut self, alpha: f32) {
        let mut it = self.last_snapshots.iter().rev();
        let (after, before) = (it.next(), it.next());

        let pair = |id: &NetworkId| -> Option<(Position, Position)> {
            let find = |sn: &PacketSnapshot| {
                sn.entities
                    .iter()
                    .find(|(eid, _)| eid == id)
                    .map(|(_, s)| Position(s.pos))
            };
            Some((find(before?)?, find(after?)?))
        };

        for (render_pos, id, pos) in self
            .state
            .world
            .query_mut::<(&mut RenderPosition, &NetworkId, &Position)>()
            .with::<&SnapshotSync>()
            .without::<&LocalPlayer>()
        {
            match pair(id) {
                Some((b, a)) => render_pos.render_pos_lerp(&b, &a, alpha),
                None => *render_pos = pos.vec2().into(),
            }
        }
    }
}
