pub mod ai_scripts;
pub mod bank01_routines;
pub mod bank02_routines;
pub mod bank03_routines;
pub mod bank05_routines;
pub mod bank06_routines;
pub mod bank07_routines;
pub mod bank08_routines;
pub mod bank09_routines;
pub mod bank0a_routines;
pub mod bank0b_routines;
pub mod bank0c_routines;
pub mod bank0d_routines;
pub mod bank0e_routines;
pub mod bank0f_routines;
pub mod bank10_routines;
pub mod bank11_routines;
pub mod bank12_routines;
pub mod bank13_routines;
pub mod bank15_routines;
pub mod bank17_routines;
pub mod bank18_routines;
pub mod bank19_routines;
pub mod bank1a_routines;
pub mod bank1b_routines;
pub mod bank1f_routines;
pub mod bank21_routines;
pub mod bank22_routines;
pub mod bank3f_routines;
pub mod bank41_routines;
pub mod bank42_routines;
pub mod bank43_routines;
pub mod bank44_routines;
pub mod bank45_routines;
pub mod bank46_routines;
pub mod bank47_routines;
pub mod bank48_routines;
pub mod bank49_routines;
pub mod bank4a_routines;
pub mod bank4b_routines;
pub mod bank4c_map;
pub mod bank4d_routines;
pub mod bank4e_routines;
pub mod bank4f_routines;
pub mod bank50_routines;
pub mod bank51_map;
pub mod bank52_routines;
pub mod bank53_routines;
pub mod bank54_routines;
pub mod bank55_routines;
pub mod bank56_routines;
pub mod bank59_routines;
pub mod bank5c_routines;
pub mod bank5d_routines;
pub mod bank5e_routines;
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
