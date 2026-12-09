//! The shop's deals (`$09:$45F3`, menu 0) against the cartridge: each case is a press sequence
//! run on the emulator (`tools/rom_menu_screen.py deals`) and on the port; the gold, the bag and
//! the texts printed must agree.
mod common;
use common::*;
use dwm_port::{game::*, input::*};
use std::process::Command;

fn key(bit: u32) -> i32 {
    match bit {
        1 => 27,
        4 => RIGHT,
        5 => LEFT,
        6 => UP,
        7 => DOWN,
        _ => 13,
    }
}

/// The port's text state: the id on show and how much of it was typed, to tell a new text.
#[derive(Default)]
struct Seen {
    id: Option<usize>,
    visible: usize,
}

fn watch(g: &Game, texts: &mut Vec<usize>, seen: &mut Seen) {
    if g.story.pages.is_empty() {
        *seen = Seen::default();
        return;
    }
    let visible = g.story.dialogue_visible();
    if seen.id != Some(g.story.last_text) || visible < seen.visible {
        texts.push(g.story.last_text);
    }
    *seen = Seen {
        id: Some(g.story.last_text),
        visible,
    };
}

/// Lets the port's text run: typed at once, then the shop goes on by itself where the cartridge does.
fn settle(g: &mut Game, texts: &mut Vec<usize>, seen: &mut Seen) {
    for _ in 0..8 {
        g.tick_shop();
        watch(g, texts, seen);
        if g.story.pages.is_empty() {
            return;
        }
        open_text_window(g);
        g.story.set(0xf502, 200);
        g.tick_text_window();
        watch(g, texts, seen);
    }
}

#[test]
#[ignore = "Needs the cartridge and the emulator harness"]
fn shop_deals_match_the_cartridge() {
    // `DWM_ROM_CACHE=<dir>` keeps the slow emulator sweep between runs while iterating.
    let cache =
        std::env::var_os("DWM_ROM_CACHE").map(|d| std::path::PathBuf::from(d).join("deals"));
    let text = match cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(text) => text,
        None => {
            let out = Command::new("python3")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tools/rom_menu_screen.py"
                ))
                .arg("deals")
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
    let list = |s: &str| -> Vec<u32> {
        s.split(',')
            .filter(|v| !v.is_empty())
            .map(|v| v.parse().unwrap())
            .collect()
    };
    assert!(
        text.lines().count() >= 40,
        "the sweep printed too few cases"
    );
    let mut failures = Vec::new();
    for line in text.lines() {
        let (input, rom) = line.split_once(" => ").unwrap();
        let f: Vec<&str> = input.split('|').collect();
        let (gold, bag, screen, room, presses) = (
            f[0].parse::<u32>().unwrap(),
            list(f[1]),
            f[2].parse::<usize>().unwrap(),
            f[3].parse::<usize>().unwrap(),
            list(f[4]),
        );
        let r: Vec<&str> = rom.split('|').collect();
        let (want_gold, want_bag) = (r[0].parse::<u32>().unwrap(), list(r[1]));
        let want_texts: Vec<usize> = r[2]
            .split(' ')
            .filter(|t| !t.is_empty())
            .map(|t| usize::from_str_radix(t, 16).unwrap())
            .collect();

        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.set_gold(gold);
        g.bag = bag.iter().map(|&b| b as usize).collect();
        g.story.screen = screen;
        g.rom_room = (room == 0x50).then_some(0x50);
        g.open_shop(0x680);
        let (mut texts, mut seen) = (Vec::new(), Seen::default());
        for &bit in &presses {
            g.handle_key(key(bit));
            settle(&mut g, &mut texts, &mut seen);
        }
        let mut bag_now: Vec<u32> = g.bag.iter().map(|&b| b as u32).collect();
        let mut want_sorted = want_bag.clone();
        bag_now.sort_unstable();
        want_sorted.sort_unstable();
        if g.gold() != want_gold || bag_now != want_sorted || texts != want_texts {
            failures.push(format!(
                "{input}\n  rom  gold {want_gold} bag {want_bag:?} texts {want_texts:x?}\n  port gold {} bag {:?} texts {texts:x?}",
                g.gold(), g.bag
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
