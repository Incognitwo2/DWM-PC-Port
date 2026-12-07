pub mod ai_scripts;
pub mod bank01_routines;
pub mod bank02_routines;
pub mod bank03_routines;
pub mod bank06_routines;
pub mod bank07_routines;
pub mod bank09_routines;
pub mod bank0a_routines;
pub mod bank0b_routines;
pub mod bank12_routines;
pub mod bank13_routines;
pub mod bank15_routines;
pub mod bank17_routines;
pub mod bank18_routines;
pub mod bank19_routines;
pub mod bank4c_map;
pub mod bank51_map;
pub mod bank52_routines;
pub mod bank53_routines;
pub mod bank54_routines;
pub mod bank55_routines;
pub mod bank56_routines;
pub mod bank59_routines;
pub mod bank5f_routines;
pub mod combat_rules;
pub mod home_cpu;
pub mod home_routines;
pub mod join_score;
#[allow(dead_code)]
pub mod data {
    include!(concat!(env!("OUT_DIR"), "/game_data.rs"));
}
pub mod battle;
pub mod battle_anim;
pub mod battle_menu;
pub mod farm;
pub mod field;
pub mod game;
pub mod input;
pub mod intro;
pub mod message;
pub mod naming;
pub mod platform;
pub mod render;
pub mod rng;
pub mod save;
pub mod story;
pub mod text_window;
pub mod world;

pub mod npc;

pub mod shop;

pub mod audio;

pub mod effects;

pub mod walking;

pub mod wipe;

pub mod camera;

pub mod gates;

pub mod arena;
pub mod breeding;
pub mod field_items;
pub mod formation;
pub mod recovery;
pub mod skill_effects;

pub mod cinema;
pub mod home_bank;
