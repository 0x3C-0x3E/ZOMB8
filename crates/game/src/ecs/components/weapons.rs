use std::{collections::HashMap, fs::read_to_string};

use macroquad::rand::ChooseRandom;
use serde::Deserialize;

#[derive(Default, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum WeaponKind {
    #[default]
    Pistol = 0,
    Shotgun = 1,
    Laser = 2,
    Minigun = 3,
}

impl WeaponKind {
    pub const FROM_CRATE: [WeaponKind; 3] = [WeaponKind::Shotgun, WeaponKind::Laser, WeaponKind::Minigun];

    pub fn get_random_from_crate() -> Self {
        *Self::FROM_CRATE.choose().unwrap()
    }
}

impl TryFrom<u8> for WeaponKind {
    type Error = ();

    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(Self::Pistol),
            1 => Ok(Self::Shotgun),
            2 => Ok(Self::Laser),
            3 => Ok(Self::Minigun),
            _ => Err(()),
        }
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct WeaponDef {
    pub max_shoot_timer: f32,
    pub max_bullets: u32,
    pub max_reload_timer: f32,
    pub damage: u32,
}

pub struct WeaponDb(HashMap<WeaponKind, WeaponDef>);

impl WeaponDb {
    pub fn load(path: &str) -> Self {
        let text = read_to_string(path).expect("could not read weapons.json");
        Self(serde_json::from_str(&text).expect("invalid weapons.json"))
    }
    pub fn get(&self, kind: WeaponKind) -> &WeaponDef {
        &self.0[&kind]
    }
}

#[derive(Default)]
pub struct CurrentWeapon {
    pub shoot_timer: f32,
    pub max_shoot_timer: f32,

    pub reload_timer: f32,
    pub max_reload_timer: f32,

    pub bullets: u32,
    pub max_bullets: u32,
    pub kind: WeaponKind,
}

impl CurrentWeapon {
    pub fn new(kind: WeaponKind, db: &WeaponDb) -> Self {
        let def = db.get(kind);
        Self {
            shoot_timer: 0.0,
            max_shoot_timer: def.max_shoot_timer,

            reload_timer: 0.0,
            max_reload_timer: def.max_reload_timer,

            bullets: def.max_bullets,
            max_bullets: def.max_bullets,
            kind,
        }
    }

    pub fn set(&mut self, kind: WeaponKind, def: &WeaponDef) {
        self.kind = kind;
        self.shoot_timer = 0.0;
        self.max_shoot_timer = def.max_shoot_timer;

        self.reload_timer = 0.0;
        self.max_reload_timer = def.max_reload_timer;

        self.bullets = def.max_bullets;
        self.max_bullets = def.max_bullets;
    }

    pub fn update(&mut self, dt: f32) {
        if self.reload_timer > 0.0 {
            self.reload_timer -= dt;
            if self.reload_timer < 0.0 {
                self.bullets = self.max_bullets;
                self.reload_timer = 0.0;
            }
        } else {
            self.shoot_timer -= dt;
            if self.shoot_timer < 0.0 {
                self.shoot_timer = 0.0;
            }
        }
    }

    pub fn allowed_to_shoot(&self) -> bool {
        self.shoot_timer == 0.0 && self.bullets > 0
    }

    pub fn reload(&mut self) {
        if self.reload_timer == 0.0 {
            self.reload_timer = self.max_reload_timer;
        }
    }

    pub fn shoot(&mut self) {
        self.bullets = self.bullets.saturating_sub(1);
    }

    pub fn reset_timer(&mut self) {
        self.shoot_timer = self.max_shoot_timer;
    }
}
