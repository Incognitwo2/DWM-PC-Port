//! Menu 11, taking the newborn along (`$0A:$6966`), against the cartridge: each case is a press
//! sequence run on the emulator (`tools/rom_menu_screen.py takedeals`) and on the port; the
//! party order, the newborn's place, the answer left for the script (`C83C`: 1 sent to the farm)
//! and the texts printed must agree.
mod common;
use common::*;
use dwm_port::{
    breeding::{self, BREED_EGG_SLOT, phase},
    game::*,
};
use std::process::Command;

#[test]
#[ignore = "Needs the cartridge and the emulator harness"]
fn taking_the_newborn_matches_the_cartridge() {
    let cache =
        std::env::var_os("DWM_ROM_CACHE").map(|d| std::path::PathBuf::from(d).join("takedeals"));
    let text = match cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(text) => text,
        None => {
            let out = Command::new("python3")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tools/rom_menu_screen.py"
                ))
                .arg("takedeals")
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
        let (party, presses) = input.split_once('|').unwrap();
        let party: usize = party.parse().unwrap();
        let presses: Vec<u32> = presses.split(',').map(|v| v.parse().unwrap()).collect();
        let f: Vec<&str> = rom.split('|').collect();
        let want_order: Vec<usize> = f[0].split(',').map(|v| v.parse().unwrap()).collect();
        let want_farm = f[1] == "1";
        let want_closed: i32 = f[2].parse().unwrap();
        // The texts with every monster's name blanked.
        let want_texts: Vec<String> = f[3]
            .split(' ')
            .filter(|t| !t.is_empty())
            .map(|t| {
                let id = usize::from_str_radix(t, 16).unwrap();
                breeding::rom_line(0x6f0 + id, &["#"]).join(" / ")
            })
            .collect();

        let (mut g, _dir) = new_game();
        // Distinct nicknames tell the records apart.
        let named = |i: usize| {
            let mut m = PartyMonster::from_enemy(i + 1);
            m.nickname = ["AAAA", "BBBB", "CCCC", "DDDD"][i].to_string();
            m
        };
        g.party = (0..party).map(named).collect();
        g.reserve = vec![named(party)];
        g.story.enabled = true;
        g.rom_room = Some(0);
        g.story.set(BREED_EGG_SLOT, 1);
        g.open_take_along();
        let names: Vec<String> = ["AAAA", "BBBB", "CCCC", "DDDD"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let blank = |text: &str| {
            let mut out = text.replace('\n', " ");
            for n in &names {
                out = out.replace(n.as_str(), "#");
            }
            out
        };
        let mut texts: Vec<String> = Vec::new();
        // A text said again is told from one left standing by clearing what is shown after
        // each look.
        g.breed_pages.clear();
        let mut closed = -1;
        for &bit in &presses {
            match bit {
                0 => g.breeding_key(true, false, 0),
                1 => g.breeding_key(false, true, 0),
                6 => g.breeding_key(false, false, -1),
                _ => g.breeding_key(false, false, 1),
            }
            while g.breed_phase == phase::NOTICE {
                if !g.breed_pages.is_empty() {
                    texts.push(blank(&g.breed_pages.join(" / ")));
                    g.breed_pages.clear();
                    g.breed_page = 0;
                }
                g.breeding_key(true, false, 0);
            }
            if !g.breed_pages.is_empty() {
                texts.push(blank(&g.breed_pages.join(" / ")));
                g.breed_pages.clear();
                g.breed_page = 0;
            }
            if g.scene != Scene::Breeding {
                closed = i32::from(g.story.get(0xc83c));
                break;
            }
        }
        let order: Vec<usize> = g
            .party
            .iter()
            .map(|m| names.iter().position(|n| *n == m.nickname).unwrap())
            .collect();
        let farm = g.reserve.iter().any(|m| m.nickname == names[party]);
        let want_texts: Vec<String> = want_texts.iter().map(|t| blank(t)).collect();
        if order != want_order || farm != want_farm || closed != want_closed || texts != want_texts
        {
            failures.push(format!(
                "{input}\n  rom  {want_order:?} farm {want_farm} closed {want_closed} {want_texts:?}\n  port {order:?} farm {farm} closed {closed} {texts:?}"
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
