//! Menu screens against the cartridge's own rendering.
//!
//! `tools/rom_menu_screen.py` runs a menu's state machine on the emulator and prints the 160x144
//! background as an ink mask (`#` = colour index 2 or 3, which `Canvas::ui_tile` draws in the
//! palette's darkest colour) followed by the tile ids. The port draws pixels, not a tile map, so
//! the comparison is per 8x8 cell: every cell the cartridge fills with a tile (id != 0) must hold
//! the same ink in the port's framebuffer. Cells the cartridge leaves empty show the field map
//! behind the menu and are not compared.
mod common;
use common::*;
use dwm_port::{
    data::ROM_UI_COLORS, effects::palette_index, game::Scene, platform::Platform, render,
};
use std::process::Command;

struct RomScreen {
    ink: Vec<Vec<bool>>,
    tiles: Vec<Vec<u8>>,
}

fn rom_screen(args: &[&str]) -> RomScreen {
    let out = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/rom_menu_screen.py"
        ))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    RomScreen {
        ink: lines[..144]
            .iter()
            .map(|l| l.chars().map(|c| c == '#').collect())
            .collect(),
        tiles: lines[144..162]
            .iter()
            .map(|l| {
                l.split(' ')
                    .map(|h| u8::from_str_radix(h, 16).unwrap())
                    .collect()
            })
            .collect(),
    }
}

#[allow(clippy::needless_range_loop)] // pixel coordinates index both frames
/// Differing ink pixels per compared cell as `(column, row, count)`.
fn compare(
    rom: &RomScreen,
    platform: &mut Platform,
    rows: std::ops::Range<usize>,
    names: &[std::ops::RangeInclusive<u8>],
) -> Vec<(usize, usize, usize)> {
    let c = ROM_UI_COLORS[palette_index(0xd2, 3)];
    let pixels = platform.pixels().unwrap();
    if let Ok(path) = std::env::var("DWM_DUMP_PPM") {
        let mut ppm = b"P6\n640 576\n255\n".to_vec();
        for pixel in pixels.as_chunks::<4>().0 {
            ppm.extend_from_slice(&pixel[..3]);
        }
        std::fs::write(path, ppm).unwrap();
    }
    let mut diffs = Vec::new();
    for row in rows {
        for column in 0..20 {
            // Tile 0 is empty; `$B0`-`$D3` are the text window's runtime letters and `$80`-`$A3`
            // a shop list's item names, which the emulator harness cannot type (the port draws
            // both in the dialogue font).
            let tile = rom.tiles[row][column];
            if tile == 0 || (0xb0..=0xd3).contains(&tile) || names.iter().any(|r| r.contains(&tile))
            {
                continue;
            }
            let mut count = 0;
            for y in row * 8..row * 8 + 8 {
                for x in column * 8..column * 8 + 8 {
                    // The framebuffer is 4x (640x576), R,G,B,A.
                    let at = ((y * 4 + 1) * 640 + x * 4 + 1) * 4;
                    let ink = pixels[at..at + 3] == c;
                    count += usize::from(ink != rom.ink[y][x]);
                }
            }
            if count > 0 {
                if std::env::var("DWM_DUMP_CELL").is_ok_and(|v| v == format!("{column},{row}")) {
                    for y in row * 8..row * 8 + 8 {
                        let line = |ink: &dyn Fn(usize, usize) -> bool| {
                            (column * 8..column * 8 + 8)
                                .map(|x| if ink(x, y) { '#' } else { '.' })
                                .collect::<String>()
                        };
                        let port = line(&|x, y| {
                            let at = ((y * 4 + 1) * 640 + x * 4 + 1) * 4;
                            pixels[at..at + 3] == c
                        });
                        eprintln!("{} {}", line(&|x, y| rom.ink[y][x]), port);
                    }
                }
                diffs.push((column, row, count));
            }
        }
    }
    diffs
}

fn arena_game(cleared: u8, gold: u32) -> (dwm_port::game::Game, TestDir) {
    let (mut g, dir) = new_game();
    g.story.enabled = true;
    g.story.set(0xcab4, cleared);
    g.set_gold(gold);
    g.open_arena();
    g.scene = Scene::Arena;
    (g, dir)
}

#[test]
#[ignore = "Requires SDL video; make check uses SDL_VIDEODRIVER=dummy"]
fn menus_match_the_cartridge_screens() {
    // One SDL platform may be active at a time, so the screens share a test.
    let mut platform = Platform::new().unwrap();
    arena_registration(&mut platform);
    shop_menu(&mut platform);
    shrine_menu(&mut platform);
    hatch_menu(&mut platform);
}

fn arena_registration(platform: &mut Platform) {
    let mut failures = Vec::new();
    use dwm_port::input::DOWN;
    // Classes cleared, gold, and Down presses (joypad bit 7) before the screen is read.
    for (cleared, gold, downs) in [
        (0u8, 100u32, 0),
        (2, 10000, 0),
        (2, 10000, 2),
        (4, 99999, 0),
        (4, 99999, 1),
        (7, 5, 0),
    ] {
        let mut args = vec!["arena".to_string(), cleared.to_string(), gold.to_string()];
        args.extend(std::iter::repeat_n("7".to_string(), downs));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = arena_game(cleared, gold);
        for _ in 0..downs {
            g.arena_input(DOWN);
        }
        render::draw(&mut g, platform);
        let diffs = compare(&rom, platform, 0..18, &[]);
        if !diffs.is_empty() {
            failures.push(format!(
                "cleared {cleared} gold {gold} downs {downs}: {diffs:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn shop_menu(platform: &mut Platform) {
    use dwm_port::input::{DOWN, UP};
    let mut failures = Vec::new();
    // Gold, and joypad presses before the screen is read (7 = Down, 6 = Up).
    for (gold, keys) in [
        (0u32, vec![]),
        (1234, vec![]),
        (1234, vec![7]),
        (99999, vec![7, 7]),
        (99999, vec![7, 7, 7]),
        (500, vec![6]),
        (500, vec![6, 6]),
        // BUY (A, bit 0), then the list. The cartridge drops the first Up or Down after the
        // greeting (see `shop_menu`), Right turns the page.
        (5000, vec![0]),
        (5000, vec![0, 7]),
        (5000, vec![0, 7, 7]),
        (5000, vec![0, 7, 7, 7]),
        (5000, vec![0, 4]),
        (5000, vec![0, 4, 7]),
        (5000, vec![0, 4, 7, 7]),
        (5000, vec![0, 6, 7]),
        // Choosing an item opens the quantity box; the press after each A is dropped.
        (5000, vec![0, 0, 0]),
        (5000, vec![0, 0, 0, 7]),
        (5000, vec![0, 0, 0, 6, 6]),
        (5000, vec![0, 0, 0, 4, 6, 6]),
        (5000, vec![0, 0, 0, 6, 7, 7]),
        (5000, vec![0, 0, 0, 6, 4, 6]),
        (5000, vec![0, 0, 0, 6, 4, 6, 6, 4, 7]),
        // SELL (Down, A) with the scenario's bag: the sell list and its prices.
        (5000, vec![7]),
        (5000, vec![7, 0]),
        (5000, vec![7, 0, 7, 7]),
        (5000, vec![7, 0, 4]),
        (5000, vec![7, 0, 0]),
        (5000, vec![7, 0, 0, 6, 6]),
        (5000, vec![7, 0, 7, 0, 6, 4, 6]),
    ] {
        let sell = keys.first() == Some(&7) && keys.get(1) == Some(&0);
        let mut args = vec![
            if sell { "shopsell" } else { "shop" }.to_string(),
            gold.to_string(),
        ];
        args.extend(keys.iter().map(|k| k.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.set_gold(gold);
        if sell {
            g.bag = vec![1, 2, 2, 7, 0x28, 0x28, 0x28];
        }
        g.open_shop(0x680);
        g.story.set(0xc8f0, 0x80);
        g.story.set(0xc8f1, 0x06);
        // The greeting opens with BUY; the emulator ignores the first Up/Down after it, so
        // the port skips it too.
        let mut fresh = false;
        let mut box_fresh = false;
        for key in &keys {
            if !g.story.pages.is_empty() {
                g.story.pages.clear();
                g.story.page = 0;
            }
            if fresh && matches!(key, 0 | 6 | 7) {
                fresh = false;
                box_fresh = false;
                continue;
            }
            if box_fresh {
                // The "how many" text takes the next press, whichever it is.
                box_fresh = false;
                fresh = false;
                continue;
            }
            fresh = *key == 0 && !sell;
            let phase = g.shop_phase();
            box_fresh = *key == 0 && phase == 1;
            g.handle_key(match key {
                7 => DOWN,
                6 => UP,
                4 => dwm_port::input::RIGHT,
                _ => 13,
            });
        }
        // The edited digit's underline blinks; the emulator's frame is the one that shows it.
        g.story.frame |= 16;
        render::draw(&mut g, platform);
        // The text window (rows 13-17) belongs to the message system; the shop opens it with the
        // greeting, which the port prints later.
        #[allow(clippy::single_range_in_vec_init)]
        let shop_names = [0x80..=0xa3];
        let mut diffs = compare(&rom, platform, 0..13, &shop_names);
        // The emulator's list rewrites the first row's price from a scratch byte once the
        // quantity box is open (it shows 15 for a Herb); skip it there.
        if keys.len() >= 3 {
            diffs.retain(|d| d.1 != 5 || d.0 < 14);
        }
        // The sell box's count of the chosen item is read through the same scratch byte.
        if sell && keys.len() >= 3 {
            diffs.retain(|d| !(d.1 == 11 && (4..=5).contains(&d.0)));
        }
        if !diffs.is_empty() {
            failures.push(format!("gold {gold} keys {keys:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn hatch_menu(platform: &mut Platform) {
    use dwm_port::game::PartyMonster;
    let mut failures = Vec::new();
    // Eggs, and joypad presses: HATCH (Down, A), then Down within the egg list.
    for (eggs, keys) in [
        (2usize, vec![7u8, 0]),
        (2, vec![7, 0, 7]),
        (1, vec![7, 0]),
        (5, vec![7, 0]),
        (5, vec![7, 0, 7, 7, 7, 7]),
    ] {
        let count = 2 + eggs;
        let mut args = vec![
            "hatch".to_string(),
            "3000".into(),
            count.to_string(),
            eggs.to_string(),
        ];
        args.extend(keys.iter().map(|k| k.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.party = (1..=2).map(PartyMonster::from_enemy).collect();
        g.reserve = (3..=count)
            .map(|id| {
                let mut m = PartyMonster::from_enemy(id);
                m.egg = true;
                m
            })
            .collect();
        g.set_gold(3000);
        g.open_breeding(Scene::Farm);
        for key in &keys {
            g.breed_pages.clear();
            g.breed_page = 0;
            g.handle_key(match key {
                7 => dwm_port::input::DOWN,
                _ => 13,
            });
        }
        render::draw(&mut g, platform);
        let diffs = compare(
            &rom,
            platform,
            0..13,
            &[0x65..=0x88, 0xa0..=0xa3, 0x40..=0x43, 0x8a..=0x99],
        );
        if !diffs.is_empty() {
            failures.push(format!("hatch {eggs} eggs keys {keys:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn shrine_menu(platform: &mut Platform) {
    use dwm_port::game::PartyMonster;
    let mut failures = Vec::new();
    // Monsters, gold, and joypad presses (0 = A, 7 = Down, 6 = Up).
    for (count, gold, keys) in [
        (3usize, 3000u32, vec![]),
        (3, 3000, vec![7]),
        (3, 3000, vec![0]),
        (4, 3000, vec![0, 0]),
        (4, 3000, vec![0, 0, 7]),
        (4, 99999, vec![0, 0, 7, 7]),
        (4, 3000, vec![0, 0, 7, 0]),
        (4, 3000, vec![0, 0, 0]),
        // Five monsters: the list pages. The first Down after it opens is dropped, Up/Down wrap
        // within the page and Right/Left (4/5) turn it.
        (5, 3000, vec![0]),
        (5, 3000, vec![0, 7, 7, 7]),
        (5, 3000, vec![0, 7, 7, 7, 7]),
        (5, 3000, vec![0, 7, 7, 7, 7, 7]),
        (5, 3000, vec![0, 4]),
        (5, 3000, vec![0, 4, 4]),
        (5, 3000, vec![0, 7, 7, 4]),
    ] {
        let mut args = vec![
            "shrine".to_string(),
            "6".into(),
            gold.to_string(),
            count.to_string(),
        ];
        args.extend(keys.iter().map(|k| k.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.party = (1..=count.min(4)).map(PartyMonster::from_enemy).collect();
        g.reserve = (5..=count).map(PartyMonster::from_enemy).collect();
        // The emulator's fresh records show level 1 and zero stats; match them.
        for m in g.party.iter_mut().chain(g.reserve.iter_mut()) {
            m.level = 1;
            m.hp = 0;
            m.mp = 0;
            m.plus = 0;
            m.stats = dwm_port::data::Stats {
                hp: 0,
                mp: 0,
                attack: 0,
                defense: 0,
                agility: 0,
                intelligence: 0,
            };
        }
        g.set_gold(gold);
        g.open_breeding(Scene::Farm);
        // The emulator drops the first Up/Down after a list opens.
        let mut fresh = false;
        for key in &keys {
            if !g.story.pages.is_empty() || !g.breed_pages.is_empty() {
                g.breed_pages.clear();
                g.breed_page = 0;
            }
            if fresh && matches!(key, 6 | 7) {
                fresh = false;
                continue;
            }
            fresh = *key == 0 && g.breed_phase == dwm_port::breeding::phase::MENU;
            g.handle_key(match key {
                7 => dwm_port::input::DOWN,
                6 => dwm_port::input::UP,
                4 => dwm_port::input::RIGHT,
                _ => 13,
            });
        }
        render::draw(&mut g, platform);
        let mut diffs = compare(
            &rom,
            platform,
            0..13,
            &[
                0x61..=0x7a,
                0x40..=0x43,
                0x8a..=0x99,
                0x30..=0x3f,
                0x80..=0x84,
            ],
        );
        // The emulator's info window shows level 0 and the level's tile column blank once
        // INFO/OK was opened (a stale buffer), which the port does not reproduce.
        if keys.len() >= 2 {
            diffs.retain(|d| (d.0, d.1) != (11, 9) && (d.0, d.1) != (10, 9));
        }
        // The harness's records have zero stats and level on the INFO page; the port shows the
        // species' values, so its digit columns are skipped.
        if keys == [0, 0, 0] {
            diffs.retain(|d| d.0 < 17);
        }
        if !diffs.is_empty() {
            failures.push(format!(
                "shrine {count} monsters gold {gold} keys {keys:?}: {diffs:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
