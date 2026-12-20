use hecs::{Entity, World};
use macroquad::prelude::*;

use crate::ecs::{
    components::{
        animation::{AnimController, PlayerAnimState, ZombieAnimState},
        sprite::Sprite,
        transform::Velocity,
    },
    entities::{
        player::Player,
        zombie::{Zombie, ZombieSpawnTimer},
    },
};

pub fn player_animation_state_system(world: &mut World) {
    for (vel, controller, sprite) in world
        .query_mut::<(&Velocity, &mut AnimController, &mut Sprite)>()
        .with::<&Player>()
    {
        let Some(current) = controller.state.as_any().downcast_ref::<PlayerAnimState>() else {
            continue;
        };

        let color = match current {
            PlayerAnimState::Idle(player_color) => *player_color,
            PlayerAnimState::Run(player_color) => *player_color,
        };

        let new_state = if vel.length() < 0.1 {
            PlayerAnimState::Idle(color)
        } else {
            PlayerAnimState::Run(color)
        };

        if *current != new_state {
            controller.state = Box::new(new_state);
            controller.tick = 0.0;
            sprite.set_y(controller.state.get_y_pos());
        }
    }
}

pub fn zombie_animation_state_system(world: &mut World) {
    for (e, controller, sprite) in world
        .query::<(Entity, &mut AnimController, &mut Sprite)>()
        .with::<&Zombie>()
        .iter()
    {
        let new_state = if world.get::<&ZombieSpawnTimer>(e).is_ok() {
            ZombieAnimState::Spawn
        } else {
            ZombieAnimState::Run
        };

        if let Some(current) = controller.state.as_any().downcast_ref::<ZombieAnimState>()
            && *current != new_state
        {
            controller.state = Box::new(new_state);
            controller.tick = 0.0;
            sprite.set_y(controller.state.get_y_pos());
        }
    }
}

pub fn animation_playback_system(world: &mut World) {
    for (controller, sprite) in world.query_mut::<(&mut AnimController, &mut Sprite)>() {
        controller.tick += 1.0 * get_frame_time().min(1.0 / 30.0);
        if controller.tick >= 0.1 {
            controller.tick = 0.0;
            controller.frame += 1;
            if controller.frame > controller.state.get_max_frame() {
                controller.frame = 0;
            }

            sprite.rect.x = controller.frame as f32 * sprite.rect.w;
        }
    }
}
