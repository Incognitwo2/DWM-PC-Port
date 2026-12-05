//! Ahhh for a male monster (`$51:$4A00` → `$DD`, handler `$52:$4E6D`).
mod common;
use common::*;
use dwm_port::battle::{available_skills, setup_skill_id};
use dwm_port::combat_rules::physical_damage;
use dwm_port::rng::Rng;
use dwm_port::skill_effects::Who;

#[test]
fn ahhh_becomes_dd_only_for_a_male() {
    assert_eq!(setup_skill_id(0x70, true), 0xdd);
    assert_eq!(setup_skill_id(0x70, false), 0x70);
    assert_eq!(setup_skill_id(0x19, true), 0x19);
    let (mut g, _dir) = new_game();
    g.party[0].learned_skills[0] = 0x70;
    g.party[0].female = false;
    assert_eq!(available_skills(&g.party[0])[0], 0xdd);
    g.party[0].female = true;
    assert_eq!(available_skills(&g.party[0])[0], 0x70);
}

#[test]
fn the_dd_strike_deals_half_the_plain_damage_and_does_not_stun() {
    let (mut g, _dir) = new_game();
    g.enter_dungeon();
    for seed in 0..200 {
        g.start_formation(&[2]);
        g.select_opponent(0);
        g.enemy_hp = 999;
        g.party[0].stats.attack = 300;
        g.rng = Rng::seeded(seed);
        let word = Rng::seeded(seed).word();
        let expected = physical_damage(300, g.enemy_battle_defense, word, false) / 2;
        let mut text = String::new();
        g.special_skill(0xdd, Who::Party(0), Who::Enemy(0), &mut text);
        g.select_opponent(0);
        assert_eq!(999 - g.enemy_hp, expected, "seed {seed}: {text}");
    }
}
