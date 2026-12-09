//! The Library menu's walk (`$04` menu 8, `$12:$6061`) against the cartridge: each case is a
//! press sequence run on the emulator (`tools/rom_menu_screen.py libflow`) and on the port from
//! the map 18 script; after every press the screen (families, species, a page, or gone), the
//! family and species cursors, the species on show and the texts printed must agree.
mod common;
use common::*;
use dwm_port::{
    game::*,
    story::{PICKER, PICKER_ARG, PICKER_CURSOR},
};
use std::process::Command;

fn key(bit: u32) -> i32 {
    match bit {
        0 => 13,
        1 => 27,
        4 => 100,
        5 => 97,
        6 => 119,
        _ => 115,
    }
}

/// What the screen is, as the emulator reports it: mode, family, species cursor, page, texts.
fn observe(g: &Game, texts: &[usize]) -> String {
    let mode = if g.library_page().is_some() {
        'P'
    } else if g.story.get(PICKER) == dwm_port::story::picker::FAMILY_SPECIES {
        'S'
    } else if g.story.get(PICKER) == dwm_port::story::picker::FAMILIES {
        'F'
    } else {
        'E'
    };
    let family = match mode {
        'F' => usize::from(g.story.get(PICKER_CURSOR)),
        'E' => 0,
        _ => usize::from(g.story.get(PICKER_ARG)),
    };
    let species = match mode {
        'S' => usize::from(g.story.get(PICKER_CURSOR)),
        'P' => {
            let page = g.library_page().unwrap();
            g.library_slots(family as u8)
                .iter()
                .position(|&s| s == Some(page))
                .unwrap_or(0)
        }
        _ => 0,
    };
    let page = if mode == 'P' {
        g.library_page().unwrap()
    } else {
        0
    };
    let texts: Vec<String> = texts.iter().map(|t| format!("{t:X}")).collect();
    format!("{mode} {family} {species} {page} {}", texts.join(","))
}

/// The ROM's line with what its screen does not show in this mode blanked.
fn normalize(step: &str) -> String {
    let f: Vec<&str> = step.splitn(5, ' ').collect();
    let (mode, family, species, page, texts) = (f[0], f[1], f[2], f[3], f.get(4).unwrap_or(&""));
    // The exit's farewell (`$742`) is the script's, after the menu.
    let texts = if mode == "E" { &"" } else { texts };
    let species = if matches!(mode, "S" | "P") {
        species
    } else {
        "0"
    };
    let page = if mode == "P" { page } else { "0" };
    let family = if mode == "E" { "0" } else { family };
    format!("{mode} {family} {species} {page} {texts}")
}

fn settle(g: &mut Game, texts: &mut Vec<usize>) {
    for _ in 0..2000 {
        assert!(g.story.error.is_none(), "{:?}", g.story.error);
        if !g.story.pages.is_empty() {
            if texts.last() != Some(&g.story.last_text) || g.story.page == 0 {
                texts.push(g.story.last_text);
            }
            open_text_window(&mut *g);
            g.story.set(0xf502, 200);
            g.story_input(13);
        } else if g.story.get(PICKER) != 0 || g.library_page().is_some() || !g.story.active {
            return;
        } else {
            g.run_story_word().unwrap();
        }
    }
    panic!("the script did not settle: {texts:X?}");
}

#[test]
#[ignore = "Needs the cartridge and the emulator harness"]
fn library_walk_matches_the_cartridge() {
    let cache =
        std::env::var_os("DWM_ROM_CACHE").map(|d| std::path::PathBuf::from(d).join("libflow"));
    let text = match cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(text) => text,
        None => {
            let out = Command::new("python3")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tools/rom_menu_screen.py"
                ))
                .arg("libflow")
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
        let (owned, presses) = input.split_once('|').unwrap();
        let owned: Vec<usize> = owned.split(',').filter_map(|v| v.parse().ok()).collect();
        let presses: Vec<u32> = presses.split(',').map(|v| v.parse().unwrap()).collect();
        let want: Vec<String> = rom.split(';').map(normalize).collect();

        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.caught_species = [false; 221];
        for &o in &owned {
            g.caught_species[o] = true;
        }
        g.scene = Scene::Farm;
        g.story.active = true;
        g.story.bank = 0x0d;
        g.story.pc = 0x6718;
        let mut ignored = Vec::new();
        settle(&mut g, &mut ignored); // the script's own text, up to the families
        let mut got = Vec::new();
        for &bit in presses.iter().take(want.len()) {
            let mut texts = Vec::new();
            g.story_input(key(bit));
            settle(&mut g, &mut texts);
            let seen = observe(&g, &texts);
            got.push(if seen.starts_with('E') {
                normalize(&seen)
            } else {
                seen
            });
        }
        if got != want {
            failures.push(format!("{input}\n  rom  {want:?}\n  port {got:?}"));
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
