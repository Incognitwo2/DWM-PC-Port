//! The shrine's preview of the pair's child (`$0A:$5471`) against the cartridge: for pairs of
//! enemy ids and sets of owned species the emulator (`tools/rom_menu_screen.py previews`) picks
//! `$6F9` (owned), `$70C` (listed in `$0A:$54C7`) or `$6FA` and names the child; the port must
//! say the same text with the same name.
mod common;
use common::*;
use dwm_port::{breeding, game::*};
use std::process::Command;

fn monster(eid: usize, female: bool) -> PartyMonster {
    let mut m = PartyMonster::from_enemy(eid);
    m.level = 12;
    m.female = female;
    m
}

#[test]
#[ignore = "Needs the cartridge and the emulator harness"]
fn breed_preview_matches_the_cartridge() {
    let cache =
        std::env::var_os("DWM_ROM_CACHE").map(|d| std::path::PathBuf::from(d).join("previews"));
    let text = match cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(text) => text,
        None => {
            let out = Command::new("python3")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tools/rom_menu_screen.py"
                ))
                .arg("previews")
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
        let (pair, owned) = input.split_once('|').unwrap();
        let (a, b) = pair.split_once(',').unwrap();
        let (a, b): (usize, usize) = (a.parse().unwrap(), b.parse().unwrap());
        let owned: Vec<usize> = owned.split(',').filter_map(|v| v.parse().ok()).collect();
        let (id, buffers) = rom.split_once('|').unwrap();
        // The buffers are `C180`, `C190` and `C1A0`: the child's name is in the last.
        let name = buffers.rsplit('|').next().unwrap();
        let id = usize::from_str_radix(id, 16).unwrap();
        let mut want = breeding::rom_line(0x6f0 + id, &[name]);
        want.extend(breeding::rom_line(0x6fb, &[]));

        let (mut g, _dir) = new_game();
        g.party = vec![monster(1, false), monster(2, true), monster(3, false)];
        g.reserve = vec![monster(a, false), monster(b, true)];
        g.caught_species = [false; 221];
        for &o in &owned {
            g.caught_species[o] = true;
        }
        g.open_breeding(Scene::Farm);
        let pick = |g: &mut Game, row: usize| {
            for _ in 0..row {
                g.breeding_key(false, false, 1);
            }
            g.breeding_key(true, false, 0);
            g.breeding_key(false, false, 1);
            g.breeding_key(true, false, 0);
        };
        g.breeding_key(true, false, 0); // BREED
        pick(&mut g, 3);
        pick(&mut g, 3);
        if g.breed_pages != want {
            failures.push(format!(
                "{input}\n  rom  {want:?}\n  port {:?}",
                g.breed_pages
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
