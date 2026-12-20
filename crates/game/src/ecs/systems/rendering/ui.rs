use crate::{
    ecs::{
        components::{
            health::Health,
            score::Score,
            sprite::Sprite,
            weapons::{CurrentWeapon, WeaponKind},
        },
        systems::rendering::RenderingState,
    },
    game::state::State,
};

use hecs::Entity;
use macroquad::{miniquad::window::show_mouse, prelude::*};

pub fn draw_ui(state: &mut State, rd_state: &RenderingState, player: Option<Entity>) {
    let Some(player) = player else {
        return;
    };

    let score = state.world.get::<&Score>(player).unwrap();
    draw_fancy_text(rd_state, &format!("Score: {0}", score.0), 10.0, 50.0);

    let health = state.world.get::<&Health>(player).unwrap();
    draw_fancy_text(rd_state, &format!("Health: {0}", health.get()), 10.0, 70.0);

    let text = format!("Wave {0}", state.current_wave);
    let dimm = measure_text(text, Some(&rd_state.font), 40, 1.0);
    draw_fancy_text(
        rd_state,
        &format!("Wave {0}", state.current_wave),
        screen_width() / 2.0 - dimm.width / 2.0,
        50.0,
    );

    let weapon = state.world.get::<&mut CurrentWeapon>(player).unwrap();
    draw_current_weapon(rd_state, weapon.kind, weapon.max_bullets, weapon.bullets);
}

fn draw_current_weapon(
    rd_state: &RenderingState,
    kind: WeaponKind,
    max_bullets: u32,
    bullets: u32,
) {
    let camera = &rd_state.camera;
    let rect = match kind {
        WeaponKind::Pistol => Rect::new(0.0, 0.0, 8.0, 8.0),
        WeaponKind::Shotgun => Rect::new(0.0, 8.0, 8.0, 8.0),
        WeaponKind::Laser => Rect::new(0.0, 24.0, 8.0, 8.0),
        WeaponKind::Minigun => Rect::new(0.0, 32.0, 8.0, 8.0),
    };

    let sprite = Sprite {
        id: "spritesheet".to_string(),
        rect,
    };

    let params = DrawTextureParams {
        dest_size: Some(Vec2 {
            x: sprite.rect.w * camera.scale,
            y: sprite.rect.h * camera.scale,
        }),
        source: Some(sprite.rect),
        ..Default::default()
    };

    let pos = (
        screen_width() - (sprite.rect.w * camera.scale) * 0.5 - 50.0,
        50.0,
    );

    draw_texture_ex(
        rd_state
            .texture_manager
            .get_texture(&sprite.id)
            .expect("invalid texture"),
        pos.0,
        pos.1,
        WHITE,
        params,
    );

    let pos = (10.0, 80.0);

    let left = Sprite {
        id: "spritesheet".to_string(),
        rect: if bullets > 0 {
            Rect::new(40.0, 8.0, 6.0, 8.0)
        } else {
            Rect::new(48.0, 8.0, 6.0, 8.0)
        },
    };

    let right = Sprite {
        id: "spritesheet".to_string(),
        rect: if bullets == max_bullets {
            Rect::new(40.0, 24.0, 6.0, 8.0)
        } else {
            Rect::new(48.0, 24.0, 6.0, 8.0)
        },
    };

    draw_magazine_part(left, pos, 0.0, rd_state);

    let mut middle = Sprite {
        id: "spritesheet".to_string(),
        rect: Rect::new(40.0, 16.0, 3.0, 8.0),
    };

    let mut x_shift = 6.0;
    for i in 1..max_bullets - 1 {
        middle.rect.x = if bullets > i { 40.0 } else { 48.0 };
        draw_magazine_part(middle.clone(), pos, x_shift, rd_state);
        x_shift += 3.0;
    }

    draw_magazine_part(right, pos, x_shift, rd_state);
}

fn draw_magazine_part(part: Sprite, pos: (f32, f32), x_shift: f32, rd_state: &RenderingState) {
    let camera = &rd_state.camera;
    let params = DrawTextureParams {
        dest_size: Some(Vec2 {
            x: part.rect.w * camera.scale,
            y: part.rect.h * camera.scale,
        }),
        source: Some(part.rect),
        ..Default::default()
    };

    draw_texture_ex(
        rd_state
            .texture_manager
            .get_texture(&part.id)
            .expect("invalid texture"),
        pos.0 + x_shift * camera.scale,
        pos.1,
        WHITE,
        params,
    );
}

fn draw_fancy_text(rd_state: &RenderingState, text: &str, x: f32, y: f32) {
    let params = TextParams {
        font: Some(&rd_state.font),
        font_size: 40,
        color: BLACK,
        ..Default::default()
    };
    draw_text_ex(
        text,
        x + rd_state.camera.scale,
        y + rd_state.camera.scale,
        params.clone(),
    );

    let mut params = params;
    params.color = WHITE;

    draw_text_ex(text, x, y, params.clone());
}

pub fn draw_mouse_cursor(rd_state: &RenderingState) {
    let camera = &rd_state.camera;

    show_mouse(false);

    let sprite = Sprite {
        id: "spritesheet".to_string(),
        rect: Rect::new(64.0, 24.0, 8.0, 8.0),
    };

    let params = DrawTextureParams {
        dest_size: Some(Vec2 {
            x: sprite.rect.w * camera.scale,
            y: sprite.rect.h * camera.scale,
        }),
        source: Some(sprite.rect),
        ..Default::default()
    };
    draw_texture_ex(
        rd_state
            .texture_manager
            .get_texture(&sprite.id)
            .expect("invalid texture"),
        mouse_position().0,
        mouse_position().1,
        WHITE,
        params,
    );
}
