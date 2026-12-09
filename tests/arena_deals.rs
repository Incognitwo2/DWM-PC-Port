//! The arena's registration (`$09:$5B64`, menu 4) against the cartridge: each case is a press
//! sequence run on the emulator (`tools/rom_menu_screen.py arenadeals`) and on the port; the
//! gold, the class entered, the cursor and the texts printed must agree.
mod common;
use common::*;
use dwm_port::{game::*, input::*};
use std::process::Command;

fn key(bit: u32) -> i32 {
    match bit {
        1 => 27,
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
    if seen.id != Some(g.story.last_text) || (g.story.page == 0 && visible < seen.visible) {
        texts.push(g.story.last_text);
    }
    *seen = Seen {
        id: Some(g.story.last_text),
        visible,
    };
}

/// Lets the port's text run like a player who presses A at each page break and at the end of a
/// text (the emulator harness skips those waits), until the YES/NO question or the cursor.
fn settle(g: &mut Game, texts: &mut Vec<usize>, seen: &mut Seen) {
    for _ in 0..40 {
        g.tick_arena();
        watch(g, texts, seen);
        if g.story.pages.is_empty() {
            return;
        }
        open_text_window(g);
        g.story.set(0xf502, 200);
        g.tick_text_window();
        watch(g, texts, seen);
        if g.story.pages.is_empty() {
            continue;
        }
        if !g.story.dialogue_ready() {
            // A press while a page is still typing prints the rest of it (`$07CA`).
            g.handle_key(13);
            continue;
        }
        if g.story.choice && g.story.page + 1 == g.story.pages.len() {
            return;
        }
        g.handle_key(13);
    }
}

#[test]
#[ignore = "Needs the cartridge and the emulator harness"]
fn arena_registration_matches_the_cartridge() {
    // `DWM_ROM_CACHE=<dir>` keeps the slow emulator sweep between runs while iterating.
    let cache =
        std::env::var_os("DWM_ROM_CACHE").map(|d| std::path::PathBuf::from(d).join("arenadeals"));
    let text = match cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(text) => text,
        None => {
            let out = Command::new("python3")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tools/rom_menu_screen.py"
                ))
                .arg("arenadeals")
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
        text.lines().count() >= 30,
        "the sweep printed too few cases"
    );
    let list = |s: &str| -> Vec<u32> {
        s.split(',')
            .filter(|v| !v.is_empty())
            .map(|v| v.parse().unwrap())
            .collect()
    };
    let mut failures = Vec::new();
    for line in text.lines() {
        let (input, rom) = line.split_once(" => ").unwrap();
        let f: Vec<&str> = input.split('|').collect();
        let (cleared, gold, presses) = (
            f[0].parse::<u8>().unwrap(),
            f[1].parse::<u32>().unwrap(),
            list(f[2]),
        );
        let r: Vec<&str> = rom.split('|').collect();
        let want: Vec<u32> = r[..4].iter().map(|v| v.parse().unwrap()).collect();
        let want_texts: Vec<usize> = r[4]
            .split(' ')
            .filter(|t| !t.is_empty())
            .map(|t| usize::from_str_radix(t, 16).unwrap() + 0x710)
            .collect();

        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.story.set(0xcab4, cleared);
        g.set_gold(gold);
        g.story.set(0xd9cd, 77);
        g.story.set(0xd9ce, 66);
        g.open_arena();
        let (mut texts, mut seen) = (Vec::new(), Seen::default());
        for &bit in &presses {
            g.handle_key(key(bit));
            settle(&mut g, &mut texts, &mut seen);
            if g.story.get(0xd9cd) != 77 || g.story.get(0xd9ce) != 66 {
                break;
            }
        }
        let got = [
            g.gold(),
            u32::from(g.story.get(0xd9ce)),
            u32::from(g.story.get(0xd9cd)),
            u32::from(g.story.get(0xf780)),
        ];
        // The cartridge clears its cursor once the class is entered.
        let mut got = got;
        if got[1] != 66 {
            got[3] = 0;
        }
        let mut want = want;
        if want[1] != 66 {
            want[3] = 0;
        }
        if got.as_slice() != want.as_slice() || texts != want_texts {
            failures.push(format!(
                "{input}\n  rom  {want:?} texts {want_texts:x?}\n  port {got:?} texts {texts:x?}"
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
