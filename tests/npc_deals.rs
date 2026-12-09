//! An NPC's breeding offer (`$0A:$442D`, menu 5) against the cartridge: each case is a press
//! sequence run on the emulator (`tools/rom_menu_screen.py npcdeals`) and on the port over a
//! roster of (level, gender, in the party); the texts printed and the monsters left (the one
//! the NPC takes is gone) must agree.
mod common;
use common::*;
use dwm_port::{
    breeding::{self, phase},
    game::*,
};
use std::process::Command;

fn monster(eid: usize, plus: i32, egg: bool) -> PartyMonster {
    let mut m = PartyMonster::from_enemy(eid);
    m.level = 12;
    m.plus = plus;
    m.egg = egg;
    m
}

/// The text with names and numbers blanked (the species the pair makes is not compared here).
fn shape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let c = if c.is_ascii_uppercase() || c.is_ascii_digit() || c == '+' {
            '#'
        } else {
            c
        };
        if c != '#' || !out.ends_with('#') {
            out.push(c);
        }
    }
    out
}

#[test]
#[ignore = "Needs the cartridge and the emulator harness"]
fn npc_offer_matches_the_cartridge() {
    let cache =
        std::env::var_os("DWM_ROM_CACHE").map(|d| std::path::PathBuf::from(d).join("npcdeals"));
    let text = match cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(text) => text,
        None => {
            let out = Command::new("python3")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tools/rom_menu_screen.py"
                ))
                .arg("npcdeals")
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let text = String::from_utf8(out.stdout).unwrap();
            if let Some(path) = cache {
                std::fs::write(path, &text).unwrap();
            }
            text
        }
    };
    assert!(
        text.lines().count() >= 20,
        "the sweep printed too few cases"
    );
    let mut failures = Vec::new();
    for line in text.lines() {
        let (input, rom) = line.split_once(" => ").unwrap();
        let f: Vec<&str> = input.split('|').collect();
        let records: Vec<(i32, bool, bool)> = f[0]
            .split(';')
            .map(|r| {
                let v: Vec<&str> = r.split(',').collect();
                (v[0].parse().unwrap(), v[1] == "1", v[2] == "1")
            })
            .collect();
        let presses: Vec<u32> = f[1].split(',').map(|v| v.parse().unwrap()).collect();
        let (left, want_texts) = rom.split_once('|').unwrap();
        let want_left: usize = left.parse().unwrap();
        let want_texts: Vec<String> = want_texts
            .split(' ')
            .filter(|t| !t.is_empty())
            .flat_map(|t| {
                let id = usize::from_str_radix(t, 16).unwrap();
                breeding::rom_line(0x6f0 + id, &["{F}"])
                    .iter()
                    .map(|p| shape(p))
                    .collect::<Vec<_>>()
            })
            .collect();

        let (mut g, _dir) = new_game();
        let all: Vec<PartyMonster> = records
            .iter()
            .enumerate()
            .map(|(i, &(level, female, _))| {
                let mut m = monster(2 + i, 0, false);
                m.level = level;
                m.female = female;
                m
            })
            .collect();
        let n = records.iter().filter(|r| r.2).count();
        g.party = all[..n].to_vec();
        g.reserve = all[n..].to_vec();
        g.open_npc_breeding(101, 0x6f0);
        let mut texts: Vec<String> = Vec::new();
        // A text said again is told from one left standing by clearing what is shown after
        // each look.
        g.breed_pages.clear();
        for &bit in &presses {
            match bit {
                0 => g.breeding_key(true, false, 0),
                1 => g.breeding_key(false, true, 0),
                6 => g.breeding_key(false, false, -1),
                _ => g.breeding_key(false, false, 1),
            }
            // The cartridge waits for no press to read a text; the port's reader does.
            while g.breed_page + 1 < g.breed_pages.len() {
                g.breeding_key(true, false, 0);
            }
            while g.breed_phase == phase::NOTICE {
                if !g.breed_pages.is_empty() {
                    texts.extend(g.breed_pages.iter().map(|p| shape(p)));
                    g.breed_pages.clear();
                    g.breed_page = 0;
                }
                g.breeding_key(true, false, 0);
            }
            if !g.breed_pages.is_empty() {
                texts.extend(g.breed_pages.iter().map(|p| shape(p)));
                g.breed_pages.clear();
                g.breed_page = 0;
            }
        }
        let left = g
            .party
            .iter()
            .chain(g.reserve.iter())
            .filter(|m| !m.egg)
            .count();
        if left != want_left || texts != want_texts {
            failures.push(format!(
                "{input}\n  rom  {want_left} {want_texts:?}\n  port {left} {texts:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} differ\n{}",
        failures.len(),
        text.lines().count(),
        failures.join("\n")
    );
}
