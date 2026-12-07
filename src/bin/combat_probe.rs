//! Line protocol shared with the original-byte Python regression suite.
use dwm_port::combat_rules as r;
use std::io::{self, BufRead};
fn probe_game() -> dwm_port::game::Game {
    dwm_port::game::Game {
        save_enabled: false,
        ..Default::default()
    }
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    if mode == "--ai-ported" {
        for list in dwm_port::ai_scripts::GROUP_SCRIPTS {
            let ported: Vec<_> = list
                .iter()
                .filter(|&&at| dwm_port::ai_scripts::ported(at))
                .map(|at| at.to_string())
                .collect();
            println!("{}", ported.join(" "));
        }
        return;
    }
    let mut home_mem = vec![0u8; 0x10000];
    for line in io::stdin().lock().lines() {
        let line = line.expect("stdin");
        if line.trim().is_empty() {
            continue;
        }
        let v: Vec<i32> = line
            .split_whitespace()
            .map(|x| x.parse().expect("integer probe input"))
            .collect();
        match mode.as_str() {
            "--arena-team" => {
                let mut game = probe_game();
                game.story.set(0xd9ce, v[0] as u8);
                game.story.set(0xd9cd, v[1] as u8 + 1);
                game.start_arena_match();
                println!(
                    "{} {} {}",
                    game.opponent(0).id,
                    game.opponent(1).id,
                    game.opponent(2).id
                );
            }
            "--ground-gold" => println!(
                "{}",
                dwm_port::gates::ground_gold(
                    v[0] as usize,
                    v[1] as usize,
                    v[2] as usize,
                    v[3] as u8
                )
            ),
            "--gate-pool" => {
                let mut game = dwm_port::game::Game {
                    dungeon_depth: v[1],
                    ..probe_game()
                };
                game.story.set(0xc935, v[0] as u8);
                println!("{}", game.gate_pool_index());
            }
            "--join-score" => {
                // op score a b c: 0 staff hit (hp, damage, DB09), 1 HP and
                // 2 MP restored (target, gain), 3 Antidote (target, DB02).
                use dwm_port::join_score as js;
                let s = v[1] as u16;
                let out = match v[0] {
                    0 => {
                        let (s, hp) = js::staff_hit(s, v[2] as u16, v[3] as u16, v[4] as u8);
                        format!("{s} {hp}")
                    }
                    1 => js::restored_hp(s, v[2] >= 4, v[3] as u16).to_string(),
                    2 => js::restored_mp(s, v[2] >= 4, v[3] as u16).to_string(),
                    _ => {
                        let status = v[3] as u8;
                        if status & 3 == 0 {
                            format!("{s} {status}")
                        } else {
                            format!("{} {}", js::antidote(s, v[2] >= 4), status & !3)
                        }
                    }
                };
                println!("{out}");
            }
            "--wild-formation" => {
                // seed, gate (C935), C939; `$01:$683E` after `$69E1`.
                let mut game = probe_game();
                game.story.set(0xc935, v[1] as u8);
                game.dungeon_depth = v[2] + 1;
                game.set_rom_rng(dwm_port::rng::RomRng { state: v[0] as u16 });
                game.draw_wild_formation();
                let ram = [0xc899, 0xc89a]
                    .into_iter()
                    .chain(0xda02..=0xda08)
                    .map(|a| match a {
                        0xc899 => game.rom_rng().high().to_string(),
                        0xc89a => (game.rom_rng().state as u8).to_string(),
                        _ => game.story.get(a).to_string(),
                    })
                    .collect::<Vec<_>>();
                println!("{}", ram.join(" "));
            }
            "--coliseum" => {
                // seed, then up to three party levels (0 = empty slot).
                let mut game = probe_game();
                game.party = v[1..4]
                    .iter()
                    .filter(|&&l| l > 0)
                    .map(|&level| dwm_port::game::PartyMonster {
                        level,
                        ..Default::default()
                    })
                    .collect();
                game.set_rom_rng(dwm_port::rng::RomRng { state: v[0] as u16 });
                game.open_coliseum();
                let ram = [0xc899..=0xc89a, 0xd9cd..=0xd9d6, 0xd9d9..=0xd9de]
                    .into_iter()
                    .chain([0xda02..=0xda08, 0xd7ca..=0xd7cf])
                    .flatten()
                    .map(|a| match a {
                        0xc899 => game.rom_rng().high().to_string(),
                        0xc89a => (game.rom_rng().state as u8).to_string(),
                        _ => game.story.get(a).to_string(),
                    })
                    .collect::<Vec<_>>();
                println!("{}", ram.join(" "));
            }
            "--gate-floor" => {
                use dwm_port::{gates::*, rng::RomRng};
                let mut game = probe_game();
                let mut rng = RomRng { state: v[0] as u16 };
                let mut npc = FloorNpcState {
                    performance: v[4] as u8,
                    sub_kind: v[5] as u8,
                    ..FloorNpcState::default()
                };
                let floor =
                    generate_maze_floor(&mut rng, v[1] as u8, v[2] as usize, v[3] as u8, &mut npc);
                game.set_rom_rng(rng);
                game.set_floor_npc_state(npc);
                game.store_maze_floor(&floor);
                let ram = [0xc899..=0xc89a, 0xc926..=0xc92e, 0xc93f..=0xc960]
                    .into_iter()
                    .chain([0xc962..=0xc967, 0xc96f..=0xc972, 0xd793..=0xd793 + 4 * 16])
                    .flatten()
                    .map(|a| match a {
                        0xc899 => game.rom_rng().high().to_string(),
                        0xc89a => (game.rom_rng().state as u8).to_string(),
                        _ => game.story.get(a).to_string(),
                    })
                    .collect::<Vec<_>>();
                println!("{}", ram.join(" "));
            }
            "--gate-npc" => {
                // cell stairs_x stairs_y start_x start_y direction then one C899 per frame.
                use dwm_port::game::{Game, Scene};
                let mut game = Game {
                    scene: Scene::Dungeon,
                    rom_maze_cells: Some([v[0] as u8; 16]),
                    dungeon_map: vec![vec![b'.'; 40]; 32],
                    stairs_x: v[1],
                    stairs_y: v[2],
                    player_x: 15,
                    player_y: 12,
                    ..probe_game()
                };
                for (at, value) in [(0xc926, 5u16), (0xc92b, 0)] {
                    game.story.set(at, value as u8);
                }
                let (x, y) = ((v[3] * 16 + 8) as u16, (v[4] * 16 + 8) as u16);
                for (at, word) in [(0xc927, x), (0xc929, y)] {
                    game.story.set(at, word as u8);
                    game.story.set(at + 1, (word >> 8) as u8);
                }
                game.spawn_gate_npc();
                game.story.set(0xd7d8, v[5] as u8);
                let mut out = vec![];
                for &roll in &v[6..] {
                    game.tick_gate_npc();
                    game.set_rom_rng(dwm_port::rng::RomRng {
                        state: (roll as u16) << 8,
                    });
                    game.tick_gate_npc();
                    for at in [0xd7d7, 0xd7d8, 0xd7d9, 0xd7ea, 0xd7eb, 0xd7ec, 0xd7ed] {
                        out.push(game.story.get(at).to_string());
                    }
                }
                println!("{}", out.join(" "));
            }
            "--special-room" => {
                let mut rng = dwm_port::rng::RomRng { state: v[0] as u16 };
                let r = dwm_port::gates::special_room(&mut rng, v[1] as usize, v[2] as usize);
                let chests = r.chests.unwrap_or([0; 8]).map(|c| c.to_string()).join(" ");
                println!(
                    "{} {} {} {} {} {}",
                    r.kind, r.map, r.x, r.y, chests, rng.state
                );
            }
            "--master-team" => {
                // seed, then party levels (255 = empty slot).
                let mut rng = dwm_port::rng::RomRng { state: v[0] as u16 };
                let levels: Vec<u8> = v[1..4]
                    .iter()
                    .filter(|&&l| l != 255)
                    .map(|&l| l as u8)
                    .collect();
                let team = dwm_port::npc::master_team(&mut rng, &levels);
                println!("{} {} {} {}", team[0], team[1], team[2], rng.state);
            }
            "--medicine" => {
                let stats: [u16; 6] = std::array::from_fn(|i| v[i] as u16);
                println!("{}", dwm_port::npc::medicine_stat(stats));
            }
            "--warp-floor" => {
                println!("{}", dwm_port::npc::warp_floor(v[0] as u8, v[1] as u8));
            }
            "--exploration" => {
                // 16 grid cells, 16 explored flags, prior C92D.
                let mut game = probe_game();
                game.story.set(0xc969, 1);
                for i in 0..16 {
                    game.story.set(0xc940 + i as u16, v[i] as u8);
                    game.story.set(0xc950 + i as u16, v[16 + i] as u8);
                }
                game.story.set(0xc92d, v[32] as u8);
                game.note_floor_exploration();
                println!("{}", game.story.get(0xc92d));
            }
            "--encounter-counter" => {
                let mut rng = dwm_port::rng::RomRng { state: v[0] as u16 };
                let counter = dwm_port::gates::encounter_counter(&mut rng);
                println!("{} {}", counter, rng.state);
            }
            "--gate-terrain" => println!(
                "{}",
                dwm_port::gates::cumulative_index(
                    &dwm_port::data::FLOOR_TYPE_SELECTION1[v[0] as usize],
                    v[1] as u16
                )
            ),
            "--npc-jump" => {
                use dwm_port::{
                    game::{Game, Scene},
                    story::Actor,
                };
                let mut game = Game {
                    scene: Scene::Farm,
                    ..probe_game()
                };
                game.story.enabled = true;
                game.story.actors.push(Actor {
                    x: v[1],
                    y: v[2],
                    ..Actor::default()
                });
                game.story.set(0xf001, v[0] as u8);
                if v.len() > 5 {
                    game.story.set(0xd8e3, v[4] as u8);
                    game.story.set(0xd8e4, v[5] as u8);
                    game.story.set(
                        0xf021,
                        (10u8.wrapping_sub(v[4] as u8))
                            .wrapping_mul(8)
                            .wrapping_add(1),
                    );
                    game.story.set(
                        0xf041,
                        if (1..=3).contains(&v[5]) {
                            (v[5] - 1) as u8
                        } else {
                            3
                        },
                    );
                }
                game.story.moving = true;
                let mut trace = vec![];
                for _ in 0..v[3] {
                    game.tick_story();
                    let a = &game.story.actors[0];
                    trace.push(format!("{} {}", a.x, a.y));
                }
                println!("{}", trace.join(";"));
            }
            // Steps of the intro handler with instant fades: `v[0]` steps,
            // then the steps that press A instead of running the handler.
            "--intro" => {
                use dwm_port::audio::AudioEvent;
                let mut game = probe_game();
                game.boot_front_end();
                let mut trace = vec![];
                for step in 0..v[0] {
                    game.story.set(0xc850, 0);
                    while game.front_end.reloads != 0 {
                        game.tick_story();
                        game.story.set(0xc850, 0);
                    }
                    game.audio_events.clear();
                    if v[1..].contains(&step) {
                        game.handle_key(13);
                        continue;
                    }
                    game.tick_story();
                    let f = &game.front_end;
                    if f.menu {
                        break;
                    }
                    let mut fields = vec![f.screen, f.logo, f.timer];
                    for o in f.objects {
                        fields.extend([u8::from(o.done), o.x, o.y, o.frame, o.step, o.timer]);
                    }
                    for event in &game.audio_events {
                        if let AudioEvent::Sound(id) = event {
                            fields.push(*id);
                        }
                    }
                    trace.push(
                        fields
                            .iter()
                            .map(u8::to_string)
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                }
                println!("{}", trace.join(";"));
            }
            "--staff-roll-trace" => {
                // The staff roll from its first page, one line per VBlank:
                // page, state and whether a fade runs
                // (`tests/test_rom_staff_roll.py`).
                use dwm_port::game::Scene;
                let mut game = probe_game();
                game.story.enabled = true;
                game.scene = Scene::StoryCinema;
                game.story.set(0xf7b0, 3);
                for _ in 0..v[0] {
                    game.tick_story();
                    if game.scene != Scene::StoryCinema {
                        break;
                    }
                    let s = &game.story;
                    println!(
                        "{} {} {}",
                        s.get(0xf7b4),
                        s.get(0xf7b3),
                        u8::from(s.get(0xc850) != 0)
                    );
                }
            }
            "--story-trace" => {
                // A new game's field frames from the script's first word,
                // pressing A once every `period` frames
                // (`tests/test_rom_story_timing.py`).
                use dwm_port::audio::AudioEvent;
                let mut game = probe_game();
                game.start_new_game();
                let period = v.get(1).copied().unwrap_or(2).max(1);
                let mut first = 0;
                for frame in 0..v[0] {
                    if frame != 0 && frame % period == 0 {
                        game.handle_key(13);
                    }
                    game.audio_events.clear();
                    game.tick_story();
                    if frame == 0 {
                        assert!(game.story.active, "opening script did not start");
                        first = game.story.frame;
                    }
                    let s = &game.story;
                    let mut fields = vec![
                        i32::from(s.pc),
                        i32::from(s.get(0xc850)),
                        i32::from(s.get(0xc915)),
                        s.hero.x + 8,
                        s.hero.y + 8,
                        s.hero.facing as i32,
                        // `C8A4` counts the frames whose work completes.
                        (s.frame.wrapping_sub(first) & 0xff) as i32,
                    ];
                    for actor in s.actors.iter().take(3) {
                        fields.extend([actor.x + 8, actor.y + 8]);
                    }
                    for event in &game.audio_events {
                        match event {
                            AudioEvent::Sound(id) => fields.extend([1, i32::from(*id)]),
                            AudioEvent::Music(id) => fields.extend([2, i32::from(*id)]),
                            AudioEvent::Volume(_) => {}
                        }
                    }
                    println!(
                        "{}",
                        fields
                            .iter()
                            .map(i32::to_string)
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                }
            }
            "--music-fade" => {
                use dwm_port::audio::AudioEvent;
                let mut game = probe_game();
                game.start_music_fade(v[0] as u8);
                let mut volume = 0x77;
                let mut trace = vec![];
                for _ in 0..v[1] {
                    game.audio_events.clear();
                    game.tick_music_fade();
                    for event in &game.audio_events {
                        if let AudioEvent::Volume(v) = event {
                            volume = *v;
                        }
                    }
                    trace.push(format!("{volume} {}", game.story.get(0xc894)));
                }
                println!("{}", trace.join(";"));
            }
            "--npc-animation" => {
                use dwm_port::{
                    game::{Game, Scene},
                    story::Actor,
                };
                let mut game = Game {
                    scene: Scene::Farm,
                    ..probe_game()
                };
                game.story.enabled = true;
                let style = v[1] as usize;
                game.story.actors.push(Actor {
                    sprite: v[0] as usize,
                    facing: style % 3,
                    ..Actor::default()
                });
                if style / 3 == 1 {
                    game.story.moves.push((1, 1000, 1000));
                }
                if style / 3 == 2 {
                    game.story.set(0xf001, 1);
                }
                let mut frames = vec![];
                for _ in 0..v[2] {
                    game.tick_actor_animations();
                    frames.push(game.story.get(0xf52c).to_string());
                }
                println!("{}", frames.join(" "));
            }
            "--walking" => {
                use dwm_port::game::{Game, Scene};
                let mut game = Game {
                    scene: Scene::Dungeon,
                    return_scene: Scene::Dungeon,
                    player_x: 4,
                    player_y: 4,
                    dungeon_map: vec![vec![b'.'; 40]; 32],
                    encounter_counter: 1000000,
                    ..probe_game()
                };
                let mut trace = Vec::new();
                for &code in &v {
                    let input = match code {
                        1 => Some((0, 1)),
                        2 => Some((-1, 0)),
                        3 => Some((0, -1)),
                        4 => Some((1, 0)),
                        _ => None,
                    };
                    game.tick_walking(input);
                    let (x, y) = game.field_position();
                    trace.push(format!(
                        "{x} {y} {} {} {} {}",
                        game.story.get(0xf400),
                        game.story.get(0xf401),
                        game.player_x,
                        game.player_y
                    ));
                }
                println!("{}", trace.join(";"));
            }
            "--rider" => println!(
                "{}",
                u8::from(r::physical_rider_lands(v[0] as u8, v[1] as u8, v[2] != 0))
            ),
            "--disobey" => println!(
                "{}",
                u8::from(r::disobeys(
                    v[0] as u8,
                    [v[1] as u8, v[2] as u8, v[3] as u8, v[4] as u8],
                    v[5] as usize,
                    v[6] as u8
                ))
            ),
            "--action-ai" | "--ai-script" => {
                // slot tactic class t*4 skills*8 round sides*2 kind counts*2
                // stale, 8 x (alive hp max_hp mp atk def agl max_mp base_def
                // base_agl state*8 skills*8 ranks*27), then the words.
                const SLOT: usize = 53;
                const WORDS: usize = 22 + 8 * SLOT;
                let b = |i: usize| v[i] as u8;
                let w = |i: usize| v[i] as u16;
                let slots = std::array::from_fn(|n| {
                    let at = 22 + n * SLOT;
                    r::AiSlot {
                        // 0 absent, 1 fainted, 2 alive; +4 a flier,
                        // +8 metal, family in bits 4-7.
                        alive: v[at] & 3 == 2,
                        present: v[at] & 3 != 0,
                        flier: v[at] & 4 != 0,
                        metal: v[at] & 8 != 0,
                        family: (v[at] >> 4) as u8,
                        hp: w(at + 1),
                        max_hp: w(at + 2),
                        mp: w(at + 3),
                        attack: w(at + 4),
                        defense: w(at + 5),
                        agility: w(at + 6),
                        max_mp: w(at + 7),
                        base_defense: w(at + 8),
                        base_agility: w(at + 9),
                        state: std::array::from_fn(|k| b(at + 10 + k)),
                        skills: std::array::from_fn(|k| b(at + 18 + k)),
                        ranks: std::array::from_fn(|k| b(at + 26 + k)),
                    }
                });
                let input = r::AiInput {
                    slot: v[0] as usize,
                    tactic: b(1),
                    class: b(2),
                    tendencies: [b(3), b(4), b(5), b(6)],
                    skills: std::array::from_fn(|k| b(7 + k)),
                    round: b(15),
                    side_flags: [b(16), b(17)],
                    battle_kind: b(18),
                    counts: [b(19), b(20)],
                    stale: b(21),
                    reentry: false,
                    // The oracle sets `$C8DA` = `$81` only for COMMAND.
                    menu: b(1) == 3 && (v[0] as usize) < 4,
                    group_bonus: [0; 3],
                    slots,
                };
                if mode == "--ai-script" {
                    // Group and skill follow the slots.
                    // An optional handler address runs that handler alone.
                    let (bonus, penalty) = match v.get(WORDS + 2) {
                        Some(&at) if at != 0 => {
                            dwm_port::ai_scripts::handler_totals(&input, at as u16, b(WORDS + 1))
                        }
                        _ => dwm_port::ai_scripts::totals(
                            &input,
                            b(WORDS),
                            b(WORDS + 1),
                            &mut Default::default(),
                        ),
                    };
                    println!("{bonus} {penalty}");
                    continue;
                }
                let mut used = 0;
                let mut next = || {
                    used += 1;
                    v.get(WORDS + used - 1).map_or(0, |&x| x as u16)
                };
                let action = r::ai_action(&input, &|_| true, &mut next);
                println!("{} {used}", action.map_or(-1, i32::from));
            }
            "--disobedient-action" => println!(
                "{}",
                r::disobedient_action([v[0] as u8, v[1] as u8, v[2] as u8, v[3] as u8])
            ),
            "--evil-slash" => println!("{}", u8::from(r::evil_slash_lands(v[0] != 0, v[1] as u8))),
            "--physical-skill" => println!(
                "{} {}",
                r::physical_skill_attack(v[0], v[2] as usize),
                r::physical_skill_damage(
                    v[1],
                    v[2] as usize,
                    v[3] as u8,
                    v[4] != 0,
                    v[5] != 0,
                    v.get(6).is_some_and(|&w| w != 0)
                )
            ),
            "--critical" => println!(
                "{} {}",
                u8::from(r::critical_hit(v[0] as u8, v[1] as u8)),
                r::critical_damage(v[2], v[3] as u16, v[4] != 0)
            ),
            "--accuracy" => println!(
                "{}",
                u8::from(r::attack_lands(
                    v[0] as u8,
                    v[1] as u8,
                    v[2] as u8,
                    v[3],
                    v[4] != 0,
                    v[5] != 0,
                    v[6] != 0,
                    v[7] as u16
                ))
            ),
            "--order" => println!(
                "{}",
                r::turn_order_key(v[0] as u16, v[1] as usize, v[2] as u16)
            ),
            // One battle round from the cartridge's own setup. Input: RNG
            // state; the party monster's species, HP, max HP, MP, max MP,
            // ATK, DEF, AGL, INT, WLD and four tendencies; the opponent's
            // enemy id and HP; the party's order (skill id, `$3A` Attack).
            // Output: party HP, opponent HP and the RNG state afterwards.
            "--battle-round" => {
                use dwm_port::{
                    data::Stats,
                    game::{ActionKind, PlannedAction},
                };
                let mut g = probe_game();
                g.start_sandbox_game();
                let m = &mut g.party[0];
                m.species = v[1] as usize;
                m.stats = Stats {
                    hp: v[3],
                    mp: v[5],
                    attack: v[6],
                    defense: v[7],
                    agility: v[8],
                    intelligence: v[9],
                };
                m.hp = v[2];
                m.mp = v[4];
                m.wild = v[10] as u8;
                m.tendencies = [v[11] as u8, v[12] as u8, v[13] as u8, v[14] as u8];
                m.tactic = r::TACTIC_COMMAND as u8;
                m.battle_defense = -1;
                m.battle_agility = -1;
                g.party.truncate(1);
                g.enter_dungeon();
                g.start_formation(&[v[15] as usize]);
                g.select_opponent(0);
                g.enemy_hp = v[16];
                g.first_round = 2;
                g.rng.set_rom(dwm_port::rng::RomRng { state: v[0] as u16 });
                g.planned_actions[0] = PlannedAction {
                    kind: if v[17] == 0x3a {
                        ActionKind::Fight
                    } else {
                        ActionKind::Skill
                    },
                    id: if v[17] == 0x3a { 255 } else { v[17] as usize },
                    target: 0,
                };
                // Optional fields 19-27: a tactic for slot 0 (3 keeps the
                // order) and its eight skills (`$DC65`, `$FF` empty).
                if let Some(&tactic) = v.get(19).filter(|&&t| t != 3) {
                    let m = &mut g.party[0];
                    m.tactic = tactic as u8;
                    m.learned_skills = std::array::from_fn(|k| v[20 + k] as usize);
                    g.planned_actions[0] = PlannedAction {
                        kind: ActionKind::Tactic,
                        id: 0,
                        target: 0,
                    };
                }
                // Optional field 18: the party size, as copies of slot 0
                // with the same order.
                for _ in 1..v.get(18).copied().unwrap_or(1) {
                    let copy = g.party[0].clone();
                    g.party.push(copy);
                    let k = g.party.len() - 1;
                    g.planned_actions[k] = g.planned_actions[0];
                }
                g.resolving_round = false;
                g.resolve_battle_round();
                if std::env::var_os("DWM_ROUND_TEXT").is_some() {
                    eprintln!("{}", g.battle_message);
                }
                g.select_opponent(0);
                let hp: Vec<String> = g.party.iter().map(|m| m.hp.to_string()).collect();
                println!("{} {} {}", hp.join(" "), g.enemy_hp, g.rng.rom().state)
            }
            // Input: tail, then (key, actor) pairs; output the acting order.
            "--round-order" => {
                let keys: Vec<(u16, u8)> = v[1..]
                    .chunks(2)
                    .map(|p| (p[0] as u16, p[1] as u8))
                    .collect();
                let order: Vec<String> = r::round_order(&keys, v[0] as u16)
                    .iter()
                    .map(u8::to_string)
                    .collect();
                println!("{}", order.join(" "))
            }
            "--tendency" => println!(
                "{}",
                r::round_tendency_flags(
                    v[0] as usize,
                    [v[1] as u8, v[2] as u8, v[3] as u8, v[4] as u8],
                    v[5] != 0,
                    v[6] != 0,
                    v[7] as u8,
                    v[8] as u8,
                )
            ),
            // `$57:$6FD2` tactic training: tactic, four tendencies, level →
            // the four trained tendencies (physical status support evasion).
            "--tactic-training" => {
                let out = r::tactic_training(
                    v[0] as u8,
                    [v[1] as u8, v[2] as u8, v[3] as u8, v[4] as u8],
                    v[5],
                );
                println!(
                    "{}",
                    out.iter().map(u8::to_string).collect::<Vec<_>>().join(" ")
                )
            }
            // class, then (alive, HP, DEF) for party slots 0-2, then the
            // `$C899` rolls: prints the target and the rolls used.
            "--enemy-target" => {
                let slot = |k: usize| (v[1 + 3 * k] != 0, v[2 + 3 * k] as u16, v[3 + 3 * k] as u16);
                let rolls = &v[10..];
                let mut used = 0;
                let target = r::enemy_target(v[0] as u8, [slot(0), slot(1), slot(2)], || {
                    used += 1;
                    rolls[used - 1] as u8
                });
                println!("{} {used}", target.map_or(-1, |t| t as i32));
            }
            "--guard" => println!(
                "{}",
                r::guarded_damage(v[0], v[1] as u8, v[2] as u8, v[3] != 0)
            ),
            "--blade-counter" => println!(
                "{}",
                u8::from(r::blade_counter_succeeds(v[0], v[1] as u8, v[2] != 0))
            ),
            "--iron" => println!(
                "{}",
                u8::from(r::iron_blocks(
                    v[0] as u8,
                    v[1] as usize,
                    v[2] as u8,
                    v[3] != 0
                ))
            ),
            // Input: guard, cover, iron, states; output the same after one
            // round's aging (`$50:$6ABC`).
            "--age-round" => {
                let mut w = dwm_port::game::Wards {
                    guard: v[0] as u8,
                    cover: v[1] as u8,
                    iron: v[2] as u8,
                    states: v[3] as u32,
                    ..Default::default()
                };
                w.age_round();
                println!("{} {} {} {}", w.guard, w.cover, w.iron, w.states)
            }
            "--iron-round" => {
                let (left, worn) = r::iron_round(v[0] as u8);
                println!("{left} {}", u8::from(worn))
            }
            "--ailment" => println!(
                "{}",
                u8::from(r::ailment_lands(
                    v[0] != 0,
                    v[1] as u8,
                    v[2] as u8,
                    v[3] as u8
                ))
            ),
            "--resist" => println!("{}", r::resist_scale(v[0], v[1] as u8, v[2] as u8)),
            "--kamikaze" => println!(
                "{}",
                u8::from(r::kamikaze_lands(v[0] as u8, v[1] as u8, v[2] as u8))
            ),
            "--ramming" => println!(
                "{}",
                r::resist_scale(r::ramming_damage(v[0]), v[1] as u8, v[2] as u8)
            ),
            "--rain" => println!("{}", r::rain_slash_damage(v[0], v[1] as u8)),
            "--family" => println!("{}", r::family_bonus(v[0])),
            "--wildhp" => println!("{}", r::jittered_opponent_hp(v[0] as u16, v[1] as u16)),
            "--mega" => println!("{}", r::mega_magic_damage(v[0], v[1], v[2] as u16)),
            "--debuff" => println!(
                "{}",
                u8::from(r::special_debuff_lands(
                    v[0] as usize,
                    v[1] as u8,
                    v[2] as u8,
                    v[3] as u8,
                    v[4] != 0
                ))
            ),
            "--ultra-down" => println!("{}", r::ultra_down_cut(v[0], v[1])),
            "--dodge" => {
                let alive = v[4] as u32;
                let slot = r::dodge_redirect(v[0] as u8, v[1] as u8, v[2] as u8, v[3] != 0, |s| {
                    s < 8 && alive & (1 << s) != 0
                });
                println!("{}", slot.map_or(-1, i32::from))
            }
            "--sacrifice" => println!(
                "{}",
                r::sacrifice_outcome(v[0] as u8, v[1] as u8, v[2] as u8, v[3]).unwrap_or(-1)
            ),
            "--chance" => {
                // v[0] fixed battle, v[1] enemy, v[2..] the rolled bytes in order.
                let pick = v[2..].iter().find_map(|&n| {
                    r::chance_outcome(n as u8, v[0] != 0, v[1] != 0, |i| {
                        dwm_port::data::SKILLS[i].flags9
                    })
                });
                println!("{}", pick.map_or(-1, |n| n as i32))
            }
            "--spell" => {
                // id, enemy caster, power byte, target rank, $DB05
                let s = dwm_port::data::SKILLS[v[0] as usize];
                let (min, range) = if v[1] != 0 {
                    (s.enemy_min, s.enemy_range)
                } else {
                    (s.party_min, s.party_range)
                };
                let power = r::skill_power(min, range, v[2] as u8);
                println!(
                    "{}",
                    r::skill_resist(v[0] as usize, power, v[3] as u8, v[4] as u8)
                )
            }
            "--sleep" => println!(
                "{}",
                r::sleep_turn(v[0] as u8, v[1] as u8).map_or(-1, i32::from)
            ),
            "--snap" => println!(
                "{}",
                u8::from(r::hit_snaps_status(v[0] as u8, v[1] != 0, v[2] as u8))
            ),
            "--poison" => println!("{}", r::poison_damage(v[0], v[1] != 0, v[2] as u16)),
            "--curse" => {
                // byte2 hp max_hp mp max_mp lead_hp -> message hp mp
                let (hp, mp) = (v[1], v[3]);
                let out = match r::curse_turn(0, v[0] as u8, hp, v[2], mp, v[4], v[5]) {
                    r::CurseTurn::Quiet => unreachable!(),
                    r::CurseTurn::Frozen => (0x1a, hp, mp),
                    r::CurseTurn::Hp(None) => (0, hp, mp),
                    r::CurseTurn::Hp(Some(n)) => (0x1b, hp - n, mp),
                    r::CurseTurn::Mp(n) => (if n == 0 { 0 } else { 0x1c }, hp, mp - n),
                    r::CurseTurn::Confused => (0x19, hp, mp),
                };
                println!("{} {} {}", out.0, out.1, out.2)
            }
            "--ailment-check" => println!(
                "{}",
                u8::from(r::ailment_check(
                    v[0] as usize,
                    v[1] as u8,
                    v[2] as u8,
                    v[3] as u8,
                    v[4] != 0
                ))
            ),
            "--confused" => {
                // enemy special byte byte2 [byte byte2 ...]
                let mut rolls = v[2..].chunks(2).map(|c| (c[0] as u8, c[1] as u8));
                println!(
                    "{}",
                    r::confused_action(
                        || rolls.next().expect("out of rolls"),
                        v[0] != 0,
                        v[1] != 0
                    )
                )
            }
            "--confused-strike" => println!(
                "{}",
                u8::from(r::confused_strike_lands(v[0] as usize, v[1] as u8))
            ),
            "--exp-share" => println!(
                "{} {}",
                r::experience_share(v[0] as u32, v[1] as u8),
                r::farm_experience(v[0] as u32)
            ),
            "--party-result" => println!("{}", r::party_result_message(v[0] as u8)),
            "--failure-message" => {
                println!("{}", r::failure_message(v[0] as u8, v[1] as u8, v[2] != 0))
            }
            "--barrier" => println!("{}", r::barrier_damage(v[0], v[1] != 0, v[2] as usize)),
            "--twin" => println!(
                "{}",
                if r::twin_hits_applies(v[1] != 0, v[2] as u8) {
                    r::twin_hits_damage(v[0])
                } else {
                    v[0]
                }
            ),
            "--battle-cry" => println!("{}", r::battle_cry_damage(v[0])),
            "--stat-hit" => println!(
                "{}",
                u8::from(r::stat_debuff_lands(
                    v[0] as u8, v[1] as u8, v[2] as u8, false
                ))
            ),
            "--stat" => println!(
                "{}",
                match v[0] {
                    0 => r::defense_down(v[1], v[2]),
                    1 => r::defense_up(v[1], v[2], v[3] != 0),
                    2 => r::agility_down(v[1], v[2]),
                    _ => r::agility_up(v[1], v[2], v[3] != 0),
                }
            ),
            "--create" => println!("{}", r::created_stat(v[0] as u16, v[1] as u8)),
            // rng op arg gold nbag bag.. nparty (hp mp atk def agi int level)..: one gate NPC event
            // ($04:$69A9-$6BDF); prints the observable state.
            "--gate-event" => {
                let mut g = probe_game();
                g.set_rom_rng(dwm_port::rng::RomRng { state: v[0] as u16 });
                g.set_gold(v[3] as u32);
                let nbag = v[4] as usize;
                g.bag = v[5..5 + nbag].iter().map(|&i| i as usize).collect();
                let mut at = 5 + nbag;
                let nparty = v[at] as usize;
                at += 1;
                for slot in v[at..at + 7 * nparty].chunks(7) {
                    let mut m = dwm_port::game::PartyMonster::from_enemy(1);
                    m.stats.hp = slot[0];
                    m.stats.mp = slot[1];
                    m.stats.attack = slot[2];
                    m.stats.defense = slot[3];
                    m.stats.agility = slot[4];
                    m.stats.intelligence = slot[5];
                    m.level = slot[6];
                    g.party.push(m);
                }
                g.gate_event(v[1] as usize, v[2] as usize);
                let mut out = vec![i32::from(g.rom_rng().state), i32::from(g.story.get(0xd8e1))];
                for a in [0xc180u16, 0xc181, 0xc182, 0xc183, 0xc190, 0xc191] {
                    out.push(i32::from(g.story.get(a)));
                }
                out.push(g.gold() as i32);
                for a in 0xda02u16..=0xda09 {
                    out.push(i32::from(g.story.get(a)));
                }
                out.push(g.bag.len() as i32);
                out.extend(g.bag.iter().map(|&i| i as i32));
                for m in &g.party {
                    let s = &m.stats;
                    out.extend([s.hp, s.mp, s.attack, s.defense, s.agility, s.intelligence]);
                }
                println!(
                    "{}",
                    out.iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
            // px py nx ny: event $53's facing; floor last: event $58's warp.
            "--gate-face" => println!(
                "{}",
                dwm_port::npc::face_toward(v[0], v[1], v[2], v[3]).map_or(-1, i32::from)
            ),
            "--gate-warp" => println!("{}", dwm_port::npc::warp_floor(v[0] as u8, v[1] as u8)),
            // actor field typ flags patrol8 patrol9 x y value: event $0D's byte store into slot `actor`
            // (`$04:$5968`); prints the slot bytes +0, +5, +8, +9, +$18..+$1B afterwards.
            "--script-write" => {
                let mut g = probe_game();
                g.story.actors = vec![dwm_port::story::Actor::default(); 3];
                let id = v[0] as usize;
                if id > 0 {
                    let a = &mut g.story.actors[id - 1];
                    a.typ = v[2] as u8;
                    a.hidden = v[2] & 0x40 != 0;
                    a.x = v[6] - 8;
                    a.y = v[7] - 8;
                    g.story
                        .set(dwm_port::story::ACTOR_FLAGS + id as u16, v[3] as u8);
                    let patrol = 0xf100 + (id as u16 - 1) * 4;
                    g.story.set(patrol, v[4] as u8);
                    g.story.set(patrol + 1, v[5] as u8);
                }
                g.script_write(id, v[1] as u16, v[8] as u16);
                if id == 0 {
                    println!("{}", g.story.get(v[1] as u16));
                } else {
                    let a = &g.story.actors[id - 1];
                    let patrol = 0xf100 + (id as u16 - 1) * 4;
                    let (px, py) = ((a.x + 8) as u16, (a.y + 8) as u16);
                    println!(
                        "{} {} {} {} {} {} {} {}",
                        a.typ,
                        g.story.get(dwm_port::story::ACTOR_FLAGS + id as u16),
                        g.story.get(patrol),
                        g.story.get(patrol + 1),
                        px & 255,
                        px >> 8,
                        py & 255,
                        py >> 8
                    );
                }
            }
            "--feed" => println!("{}", r::fed_join_score(v[0] as u16, v[1] as u16, v[2] != 0)),
            // bank pc (level cap hp max_hp mp max_mp ailments)×n: one event.
            "--event-party" => {
                let mut g = probe_game();
                g.story.enabled = true;
                g.story.active = true;
                g.story.bank = v[0] as usize;
                g.story.pc = v[1] as u16;
                for slot in v[2..].chunks(7) {
                    let mut m = dwm_port::game::PartyMonster::from_enemy(1);
                    m.level = slot[0];
                    m.max_level = slot[1];
                    m.hp = slot[2];
                    m.stats.hp = slot[3];
                    m.mp = slot[4];
                    m.stats.mp = slot[5];
                    m.ailments = dwm_port::game::Ailments(slot[6] as u16);
                    g.party.push(m);
                }
                g.run_story_word().expect("event word");
                println!(
                    "{} {} {}",
                    g.story.pc,
                    g.story.get(0xd8e1),
                    g.story.get(0xc191)
                );
            }
            // species tendency×4: event $2D 0 at map 6 ($0D:$4792).
            "--chatter" => {
                let mut g = probe_game();
                g.story.enabled = true;
                g.story.active = true;
                g.story.bank = 0x0d;
                g.story.pc = 0x4792;
                let mut m = dwm_port::game::PartyMonster::from_enemy(1);
                m.species = v[0] as usize;
                m.tendencies = [v[1] as u8, v[2] as u8, v[3] as u8, v[4] as u8];
                g.party.push(m);
                g.run_story_word().expect("event word");
                println!("{}", g.story.last_text);
            }
            // rng d9cf level×n: event $5C at map 82 ($0F:$5A30).
            "--coliseum-reward" => {
                let mut g = probe_game();
                g.story.enabled = true;
                g.story.active = true;
                g.story.bank = 0x0f;
                g.story.pc = 0x5a30;
                g.set_rom_rng(dwm_port::rng::RomRng { state: v[0] as u16 });
                g.story.set(0xd9cf, v[1] as u8);
                for &level in &v[2..] {
                    let mut m = dwm_port::game::PartyMonster::from_enemy(1);
                    m.level = level;
                    g.party.push(m);
                }
                g.run_story_word().expect("event word");
                let mut out = vec![
                    i32::from(g.rom_rng().state),
                    i32::from(g.story.get(0xd9cf)),
                    i32::from(g.story.get(0xd9d0)),
                    i32::from(g.story.get(0xd9cd)),
                    i32::from(g.story.get(0xda02)),
                ];
                for at in (0xd9d1..0xd9d7).chain(0xd9d9..0xd9df).chain(0xda03..0xda09) {
                    out.push(i32::from(g.story.get(at)));
                }
                let text: Vec<_> = out.iter().map(|x| x.to_string()).collect();
                println!("{}", text.join(" "));
            }
            // bank pc d9df cab4 owned n (species skill×8)×n: one event word.
            "--event" => {
                let mut g = probe_game();
                g.story.enabled = true;
                g.story.active = true;
                g.story.bank = v[0] as usize;
                g.story.pc = v[1] as u16;
                g.story.set(0xd9df, v[2] as u8);
                g.story.set(0xcab4, v[3] as u8);
                for owned in g.caught_species.iter_mut().take(v[4] as usize) {
                    *owned = true;
                }
                for slot in v[6..].chunks(9).take(v[5] as usize) {
                    let mut m = dwm_port::game::PartyMonster::from_enemy(1);
                    m.species = slot[0] as usize;
                    for (k, s) in m.learned_skills.iter_mut().enumerate() {
                        *s = slot[1 + k] as usize;
                    }
                    g.party.push(m);
                }
                g.run_story_word().expect("event word");
                let word = |a: u16| u16::from_le_bytes([g.story.get(a), g.story.get(a + 1)]);
                println!(
                    "{} {} {} {} {} {}",
                    g.story.pc,
                    g.story.get(0xd8e1),
                    g.story.get(0xd9e0),
                    g.story.get(0xc181),
                    word(0xda03),
                    g.party.len()
                );
            }
            // op arg0 arg1 n (species attack)*n: run one event command directly.
            "--event-op" => {
                let mut g = probe_game();
                g.story.enabled = true;
                g.story.active = true;
                g.story.pc = 0x4006;
                for slot in v[4..].chunks(2).take(v[3] as usize) {
                    let mut m = dwm_port::game::PartyMonster::from_enemy(1);
                    m.species = slot[0] as usize;
                    m.stats.attack = slot[1];
                    g.party.push(m);
                }
                g.run_story_command(0x4000, v[0] as usize, [v[1] as u16, v[2] as u16, 0, 0])
                    .expect("event op");
                println!(
                    "{} {} {} {}",
                    g.story.pc,
                    g.story.get(0xd8e1),
                    g.story.get(0xc180),
                    g.story.get(0xc181)
                );
            }
            // n (egg level b0..b7)*n: test $04:$6002 fixed-name match.
            "--event-2b" => {
                let roster: Vec<(bool, i32, [u8; 8])> = v[1..]
                    .chunks(10)
                    .take(v[0] as usize)
                    .map(|c| {
                        let raw: [u8; 8] = std::array::from_fn(|i| c[2 + i] as u8);
                        (c[0] != 0, c[1], raw)
                    })
                    .collect();
                println!("{}", u8::from(dwm_port::story::fixed_name_matches(&roster)));
            }
            "--home-store-digit" => {
                let (hl, a) = (v[0] as u16, v[1] as u8);
                let (next, new_a) = dwm_port::home_bank::store_digit(&mut home_mem, hl, a);
                println!(
                    "{} {} {} {}",
                    home_mem[hl as usize], home_mem[next as usize], next, new_a
                );
            }
            "--home-fill4" => {
                let (hl, a) = (v[0] as u16, v[1] as u8);
                let next = dwm_port::home_bank::fill4(&mut home_mem, hl, a);
                println!(
                    "{} {} {} {} {} {}",
                    home_mem[hl as usize],
                    home_mem[hl.wrapping_add(1) as usize],
                    home_mem[hl.wrapping_add(2) as usize],
                    home_mem[hl.wrapping_add(3) as usize],
                    next,
                    a
                );
            }
            "--home-rot2" => {
                let (d, a, zero, carry) = dwm_port::home_bank::rot2(v[0] as u8);
                println!("{} {} {} {}", d, a, u8::from(zero), u8::from(carry));
            }
            "--home-bump-cd90" => {
                home_mem[0xCD90] = v[0] as u8;
                println!("{}", dwm_port::home_bank::bump_cd90(&mut home_mem));
            }
            "--home-jump-target" => {
                let (hl, lo, hi) = (v[0] as u16, v[1] as u8, v[2] as u8);
                home_mem[hl as usize] = lo;
                home_mem[hl.wrapping_add(1) as usize] = hi;
                println!(
                    "{}",
                    dwm_port::home_bank::indirect_jump_target(&home_mem, hl)
                );
            }
            "--home-vblank" => {
                println!("{}", dwm_port::home_bank::VBLANK_VECTOR_TARGET);
            }
            "--home-slot" => {
                println!("{}", dwm_port::home_bank::far_call_slot(v[0] as u16));
            }
            "--home-save-frame" => {
                let (af, bc, de, hl) = (v[0] as u16, v[1] as u16, v[2] as u16, v[3] as u16);
                let mut stack = vec![0xFFFFu16];
                dwm_port::home_bank::save_frame(&mut stack, af, bc, de, hl);
                println!(
                    "{}",
                    stack
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
            "--home-restore-frame" => {
                let (af, bc, de, hl) = (v[0] as u16, v[1] as u16, v[2] as u16, v[3] as u16);
                let mut stack = vec![0xFFFFu16];
                dwm_port::home_bank::save_frame(&mut stack, af, bc, de, hl);
                let (rh, rd, rc, ra) = dwm_port::home_bank::restore_frame(&mut stack);
                println!("{} {} {} {}", rh, rd, rc, ra);
            }
            "--home-stat-busy" => {
                println!("{}", u8::from(dwm_port::home_bank::stat_busy(v[0] as u8)));
            }
            "--home-lcdc-set-bit6" => {
                println!("{}", dwm_port::home_bank::lcdc_set_bit6(v[0] as u8));
            }
            "--home-lcdc-clear-high" => {
                println!("{}", dwm_port::home_bank::lcdc_clear_high(v[0] as u8));
            }
            "--home-hram-1227" => {
                let (a, init_0f, init_ff) = (v[0] as u8, v[1] as u8, v[2] as u8);
                home_mem[0xFF0F] = init_0f;
                home_mem[0xFFFF] = init_ff;
                dwm_port::home_bank::hram_write_1227(&mut home_mem, a);
                println!("{} {}", home_mem[0xFF0F], home_mem[0xFFFF]);
            }
            "--home-bump-c85a" => {
                home_mem[0xC85A] = v[0] as u8;
                println!("{}", dwm_port::home_bank::bump_c85a(&mut home_mem));
            }
            "--home-hram-11de" => {
                let (init_0f, init_ff) = (v[0] as u8, v[1] as u8);
                home_mem[0xFF0F] = init_0f;
                home_mem[0xFFFF] = init_ff;
                dwm_port::home_bank::hram_mask_11de(&mut home_mem);
                println!("{} {}", home_mem[0xFF0F], home_mem[0xFFFF]);
            }
            "--home-lcdc-stat-127f" => {
                let (a, init_stat, init_lcdc) = (v[0] as u8, v[1] as u8, v[2] as u8);
                home_mem[0xFF02] = init_stat;
                home_mem[0xFF01] = init_lcdc;
                dwm_port::home_bank::lcdc_stat_127f(&mut home_mem, a);
                println!("{} {}", home_mem[0xFF02], home_mem[0xFF01]);
            }
            "--home-fill-bc" => {
                let (hl, a, bc) = (v[0] as u16, v[1] as u8, v[2] as u16);
                let span = 0x100 + bc.max(1) as usize;
                for i in 0..span {
                    home_mem[(hl.wrapping_add(i as u16)) as usize] = 0xA0u8.wrapping_add(i as u8);
                }
                let next = dwm_port::home_bank::fill_bc(&mut home_mem, hl, a, bc);
                println!(
                    "{} {} {}",
                    next,
                    home_mem[hl as usize],
                    home_mem[hl.wrapping_add(bc.max(1)) as usize]
                );
            }
            "--home-div-e" => {
                let (hl, a, e) = (v[0] as u16, v[1] as u8, v[2] as u8);
                home_mem[hl as usize] = 0xCD;
                let (next, remainder) = dwm_port::home_bank::div_e(&mut home_mem, hl, a, e);
                println!("{} {} {}", next, home_mem[hl as usize], remainder);
            }
            "--home-clamp-add-e" => {
                let (hl, init, e, c) = (v[0] as u16, v[1] as u8, v[2] as u8, v[3] as u8);
                home_mem[hl as usize] = init;
                println!(
                    "{} {}",
                    dwm_port::home_bank::clamp_add_e(&mut home_mem, hl, e, c),
                    home_mem[hl as usize]
                );
            }
            "--home-clamp-sub-e" => {
                let (hl, init, e, c) = (v[0] as u16, v[1] as u8, v[2] as u8, v[3] as u8);
                home_mem[hl as usize] = init;
                println!(
                    "{} {}",
                    dwm_port::home_bank::clamp_sub_e(&mut home_mem, hl, e, c),
                    home_mem[hl as usize]
                );
            }
            "--home-shl3-add" => {
                let (hl, a) = (v[0] as u16, v[1] as u8);
                println!("{}", dwm_port::home_bank::shl3_add(hl, a));
            }
            "--home-shl1-load" => {
                let (hl, a, lo, hi) = (v[0] as u16, v[1] as u8, v[2] as u8, v[3] as u8);
                let address = hl.wrapping_add((a as u16 * 2) & 0xFF);
                home_mem[address as usize] = lo;
                home_mem[address.wrapping_add(1) as usize] = hi;
                let (_, word) = dwm_port::home_bank::shl1_load(&home_mem, hl, a);
                println!("{} {}", address, word);
            }
            "--home-de1c-gate" => {
                let (de1c, de1f) = (v[0] as u8, v[1] as u8);
                home_mem[0xDE1C] = de1c;
                home_mem[0xDE1F] = de1f;
                let mut stack = vec![0xFFFFu16, 0xC003];
                let (pc, af) = dwm_port::home_bank::de1c_de1f_gate(&home_mem, &mut stack);
                println!("{} {}", pc, af);
            }
            "--home-rst00-shuffle" => {
                let (b, c, l, a) = (v[0] as u8, v[1] as u8, v[2] as u8, v[3] as u8);
                let (d, e, nl, nb) = dwm_port::home_bank::rst00_shuffle(b, c, l, a);
                println!("{} {} {} {}", d, e, nl, nb);
            }
            "--home-lcdc-wait-c8a1" => {
                let (lcdc, c8a1) = (v[0] as u8, v[1] as u8);
                home_mem[0xC8A1] = c8a1;
                home_mem[0xFF40] = 0;
                let (busy, bgp) = dwm_port::home_bank::lcdc_wait_c8a1(&mut home_mem, lcdc);
                println!("{} {}", u8::from(busy), bgp);
            }
            "--home-vblank-store" => {
                let (hl, a, lcdc) = (v[0] as u16, v[1] as u8, v[2] as u8);
                home_mem[hl as usize] = 0xFF;
                let (busy, stored) = dwm_port::home_bank::vblank_store(&mut home_mem, hl, a, lcdc);
                println!("{} {}", u8::from(busy), stored);
            }
            "--home-vblank-store-inc" => {
                let (hl, a, lcdc) = (v[0] as u16, v[1] as u8, v[2] as u8);
                home_mem[hl as usize] = 0xFF;
                let (busy, next, stored) =
                    dwm_port::home_bank::vblank_store_inc(&mut home_mem, hl, a, lcdc);
                println!("{} {} {}", u8::from(busy), next, stored);
            }
            "--home-store-de26" => {
                let (b, c) = (v[0] as u8, v[1] as u8);
                dwm_port::home_bank::store_de26_de27(&mut home_mem, b, c);
                println!(
                    "{} {} {}",
                    home_mem[0xDE26], home_mem[0xDE27], home_mem[0xDE28]
                );
            }
            "" => println!("{}", r::physical_damage(v[0], v[1], v[2] as u16, v[3] != 0)),
            _ => println!(
                "{}",
                u8::from(r::join_succeeded(
                    v[0] as u8,
                    v[1] as u16,
                    v[2] != 0,
                    v[3] as u16,
                    v[4] as u16
                ))
            ),
        }
    }
}
