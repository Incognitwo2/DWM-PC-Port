//! The shrine's HATCH EGG (`$0A:$590B`, menu 6) against the cartridge: each case is a press
//! sequence run on the emulator (`tools/rom_menu_screen.py hatchdeals`) and on the port; the
//! gold left and the texts printed must agree. Choosing an egg asks INFO or OK (`$79BE`); OK
//! pays (plus + 1) x 10 G or says "not enough money"; B goes back to the egg list.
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

/// The text with its fee blanked (the fee is checked through the gold left).
fn shape(text: &str) -> String {
    let mut out = String::new();
    for c in text.replace("{F}", "#").chars() {
        let c = if c.is_ascii_digit() { '#' } else { c };
        if c != '#' || !out.ends_with('#') {
            out.push(c);
        }
    }
    out
}

#[test]
#[ignore = "Needs the cartridge and the emulator harness"]
fn hatch_egg_matches_the_cartridge() {
    let cache =
        std::env::var_os("DWM_ROM_CACHE").map(|d| std::path::PathBuf::from(d).join("hatchdeals"));
    let text = match cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(text) => text,
        None => {
            let out = Command::new("python3")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tools/rom_menu_screen.py"
                ))
                .arg("hatchdeals")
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
        text.lines().count() >= 15,
        "the sweep printed too few cases"
    );
    let mut failures = Vec::new();
    for line in text.lines() {
        let (input, rom) = line.split_once(" => ").unwrap();
        let f: Vec<&str> = input.split('|').collect();
        let gold: u32 = f[0].parse().unwrap();
        let pluses: Vec<i32> = f[2].split(',').map(|v| v.parse().unwrap()).collect();
        let presses: Vec<u32> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let (want_gold, want_texts) = rom.split_once('|').unwrap();
        let want_gold: u32 = want_gold.parse().unwrap();
        let want_texts: Vec<String> = want_texts
            .split(' ')
            .filter(|t| !t.is_empty())
            .map(|t| {
                let id = usize::from_str_radix(t, 16).unwrap();
                shape(&breeding::rom_line(0x6f0 + id, &["{F}"])[0])
            })
            .collect();

        let (mut g, _dir) = new_game();
        let filler = g.party[0].clone();
        g.party = vec![monster(2, 0, false), monster(12, 0, false), filler];
        g.party[1].female = true;
        g.reserve = vec![monster(3, 0, false)];
        for &plus in &pluses {
            g.reserve.push(monster(4, plus, true));
        }
        g.set_gold(gold);
        g.open_breeding(Scene::Farm);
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
            // The cartridge waits for no press after a notice; the port's reader does.
            while g.breed_phase == phase::NOTICE {
                if !g.breed_pages.is_empty() {
                    texts.push(shape(&g.breed_pages[0]));
                    g.breed_pages.clear();
                    g.breed_page = 0;
                }
                g.breeding_key(true, false, 0);
            }
            if !g.breed_pages.is_empty() {
                texts.push(shape(&g.breed_pages[0]));
                g.breed_pages.clear();
                g.breed_page = 0;
            }
        }
        if g.gold() != want_gold || texts != want_texts {
            failures.push(format!(
                "{input}\n  rom  {want_gold} {want_texts:?}\n  port {} {texts:?}",
                g.gold()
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
