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
    data::ROM_UI_COLORS,
    effects::palette_index,
    game::{Scene, species},
    platform::Platform,
    render,
};
use std::process::Command;

struct RomScreen {
    ink: Vec<Vec<bool>>,
    tiles: Vec<Vec<u8>>,
    /// Text ids the ROM printed on the way (`$0AD9`), as the tool's last line lists them.
    texts: Vec<usize>,
    /// The substitution buffers (`C180`, `C190`, `C1A0`) as strings at each of those texts.
    buffers: Vec<[String; 3]>,
}

fn rom_screen(args: &[&str]) -> RomScreen {
    // `DWM_ROM_CACHE=<dir>` keeps the slow emulator captures between runs while iterating.
    let cache = std::env::var_os("DWM_ROM_CACHE")
        .map(|dir| std::path::PathBuf::from(dir).join(args.join("_")));
    if let Some(text) = cache.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
        return parse_screen(&text);
    }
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
    if let Some(path) = cache {
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let _ = std::fs::write(path, &text);
    }
    parse_screen(&text)
}

fn parse_screen(text: &str) -> RomScreen {
    let lines: Vec<&str> = text.lines().collect();
    let texts = lines
        .get(162)
        .and_then(|l| l.strip_prefix("texts "))
        .map(|l| {
            l.split(' ')
                .map(|t| usize::from_str_radix(t, 16).unwrap())
                .collect()
        })
        .unwrap_or_default();
    let buffers = lines
        .get(163)
        .and_then(|l| l.strip_prefix("buffers "))
        .map(|l| {
            l.split(' ')
                .map(|b| {
                    let mut it = b.split('|').map(str::to_string);
                    [(); 3].map(|_| it.next().unwrap_or_default())
                })
                .collect()
        })
        .unwrap_or_default();
    RomScreen {
        texts,
        buffers,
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
    // `DWM_ONLY=<name>` runs one screen while iterating.
    let only = std::env::var("DWM_ONLY").ok();
    let run = |name: &str| only.as_deref().is_none_or(|o| o == name);
    if run("arena") {
        arena_registration(&mut platform);
    }
    if run("shop") {
        shop_menu(&mut platform);
    }
    if run("shrine") {
        shrine_menu(&mut platform);
    }
    if run("record") {
        record_prompt(&mut platform);
    }
    if run("npc") {
        npc_breeding(&mut platform);
    }
    if run("takealong") {
        take_along_menu(&mut platform);
    }
    if run("hatch") {
        hatch_menu(&mut platform);
    }
    if run("vaultgold") {
        vault_gold_screen(&mut platform);
    }
    if run("eggint") {
        egg_info_page(&mut platform);
    }
    if run("quantity") {
        quantity_editor();
    }
    if run("namer") {
        namer_party_list(&mut platform);
    }
    if run("gates") {
        gate_list(&mut platform);
    }
    if run("library") {
        library_lists(&mut platform);
    }
    if run("librarypage") {
        library_pages(&mut platform);
    }
    if run("vault") {
        vault_screens(&mut platform);
    }
    if run("eggsvc") {
        egg_service_screens(&mut platform);
    }
    if run("names") {
        shop_names(&mut platform);
    }
}

fn arena_registration(platform: &mut Platform) {
    let mut failures = Vec::new();
    use dwm_port::input::{DOWN, UP};
    // Classes cleared, gold, and presses (joypad bits: 0 A, 6 Up, 7 Down) before the screen is
    // read. The ROM harness runs the menu with text base 0, so only its text ids (offsets from
    // the script's `$710`) are compared, not the words.
    let cases: [(u8, u32, &[usize]); 13] = [
        (0, 100, &[]),
        (2, 10000, &[]),
        (2, 10000, &[7, 7]),
        (4, 99999, &[]),
        (4, 99999, &[7]),
        (7, 5, &[]),
        // A on an uncleared class: the question (+4) with its YES/NO window.
        (2, 10000, &[0]),
        (4, 99999, &[7, 0]),
        // Not enough gold (+5); Up/Down under the notice wait for it to close.
        (2, 5, &[0]),
        (2, 5, &[0, 7]),
        // A on a cleared class (+6), then Down.
        (2, 10000, &[6, 6, 0]),
        (2, 10000, &[7, 7, 7, 0, 0]),
        // The notice closes, then text +1 (`$5EB6`).
        (2, 10000, &[6, 6, 0, 0, 0]),
    ];
    for (cleared, gold, presses) in cases {
        let mut args = vec!["arena".to_string(), cleared.to_string(), gold.to_string()];
        args.extend(presses.iter().map(|b| b.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = arena_game(cleared, gold);
        for &bit in presses {
            for _ in 0..300 {
                g.tick_story();
            }
            g.handle_key(match bit {
                0 => 13,
                6 => UP,
                _ => DOWN,
            });
        }
        for _ in 0..300 {
            g.tick_story();
        }
        // The text arrow blinks; the emulator's frame is the one that hides it.
        g.story.frame |= 16;
        render::draw(&mut g, platform);
        let diffs = compare(&rom, platform, 0..18, &[]);
        if !diffs.is_empty() {
            failures.push(format!(
                "cleared {cleared} gold {gold} presses {presses:?}: {diffs:?}"
            ));
        }
        // The text the ROM printed last is the text the port says (offset from the base).
        if let (Some(&id), false) = (rom.texts.last(), g.story.pages.is_empty()) {
            let (mut want, _d) = new_game();
            want.story.enabled = true;
            let got = g.story.pages.clone();
            // The question's class letter is the port's own (`C180`); the ROM harness has none.
            let letter = ["G", "F", "E", "D", "C", "B", "A", "S"]
                .into_iter()
                .find(|l| got.iter().any(|p| p.contains(&format!("in {l} class"))))
                .unwrap_or("x");
            want.set_subject_text(0xc180, letter);
            want.story_say(0x710 + id);
            let want_pages = want.story.pages.clone();
            if got != want_pages {
                failures.push(format!(
                    "presses {presses:?}: text +{id} {want_pages:?}, port {got:?}"
                ));
            }
        } else if let Some(&id) = rom.texts.last() {
            failures.push(format!(
                "presses {presses:?}: ROM text +{id}, port printed none"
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
        // A on an item opens the quantity box: Right/Left pick a digit, Up/Down roll it. A
        // again asks YES/NO.
        (5000, vec![0, 0]),
        (5000, vec![0, 0, 7]),
        (5000, vec![0, 0, 6, 6]),
        (5000, vec![0, 0, 4, 6, 6]),
        (5000, vec![0, 0, 6, 7, 7]),
        (5000, vec![0, 0, 4, 6]),
        (5000, vec![0, 0, 4, 6, 6, 4, 7]),
        (5000, vec![0, 0, 0]),
        (5000, vec![0, 7, 0, 0]),
        (5000, vec![0, 7, 0, 6, 0]),
        (5000, vec![0, 7, 0, 4, 6, 0]),
        // 9 + 1 gives a zero total, which `$43AA` turns into 1.
        (5000, vec![0, 7, 0, 7, 6]),
        (5000, vec![0, 7, 0, 7, 6, 0]),
        // SELL (Down, A) with the scenario's bag: the sell list and its prices.
        (5000, vec![7]),
        (5000, vec![7, 0]),
        (5000, vec![7, 0, 7, 7]),
        (5000, vec![7, 0, 4]),
        (5000, vec![7, 0, 0]),
        (5000, vec![7, 0, 0, 0]),
        (5000, vec![7, 0, 7, 0, 0]),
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
        for key in &keys {
            if !g.story.pages.is_empty() {
                g.story.pages.clear();
                g.story.page = 0;
            }
            g.handle_key(match key {
                7 => DOWN,
                6 => UP,
                4 => dwm_port::input::RIGHT,
                _ => 13,
            });
        }
        // The text the port printed last is the one the ROM printed last (the loop above clears
        // earlier pages, so only a press that said something is checked).
        // (Quotes carry the item and the price, which the bare expected game lacks.)
        let plain = |id: usize| {
            dwm_port::data::ROM_TEXTS
                .iter()
                .any(|t| t.id == id && t.subjects.is_empty())
        };
        if let (Some(&id), false) = (rom.texts.last(), g.story.pages.is_empty()) {
            let (mut want, _d) = new_game();
            want.story.enabled = true;
            if matches!(id, 0x686 | 0x68d) {
                // The quote's three buffers: the ROM's strings against the port's own.
                let at = rom.texts.len() - 1;
                let port: Vec<String> = [0xc180u16, 0xc190, 0xc1a0]
                    .iter()
                    .map(|&a| {
                        (1..15)
                            .map(|i| g.story.get(a + i))
                            .take_while(|&b| b != 0)
                            .map(char::from)
                            .collect()
                    })
                    .collect();
                // The harness overwrites the list's first byte (`$C0D8`, see ROM_RESEARCH), so
                // row 0 of the first page names the wrong item there.
                if g.shop_cursor() != 0 && port != rom.buffers[at] {
                    failures.push(format!(
                        "shop keys {keys:?}: quote buffers {:?}, port {port:?}",
                        rom.buffers[at]
                    ));
                }
                for (i, a) in [0xc180u16, 0xc190, 0xc1a0].into_iter().enumerate() {
                    want.set_subject_text(a, &port[i]);
                }
            }
            want.story_say(id);
            if (matches!(id, 0x686 | 0x68d) || plain(id)) && g.story.pages != want.story.pages {
                failures.push(format!(
                    "shop keys {keys:?}: text {id:#x} {:?}, port {:?}",
                    want.story.pages, g.story.pages
                ));
            }
        }
        // A quote waits for YES/NO once typed.
        for _ in 0..800 {
            if g.story.pages.is_empty() || g.story.dialogue_ready() {
                break;
            }
            g.tick_story();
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
        if keys.len() >= 2 && !sell || keys.len() >= 3 {
            diffs.retain(|d| d.1 != 5 || d.0 < 14);
        }
        // The sell box's count of the chosen item is read through the same scratch byte.
        if sell && keys.len() >= 3 {
            diffs.retain(|d| !(d.1 == 11 && (2..=5).contains(&d.0)));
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
        // A on an egg: the fee's INFO/OK window (`$79BE`).
        (2, vec![7, 0, 0]),
        (5, vec![7, 0, 7, 0]),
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
        // The egg list's names are the species' (string group 5, nine tiles), not "Egg".
        if eggs == 2 && keys == [7, 0] {
            let ids: Vec<String> = g.reserve.iter().map(|m| m.species.to_string()).collect();
            let mut args = vec!["names", "5", "9"];
            args.extend(ids.iter().map(String::as_str));
            let typed = rom_screen(&args);
            let rows: Vec<_> = (0..ids.len()).map(|r| (5 + 2 * r, 9, 9, r)).collect();
            let shown = typed_names(&typed, &rows);
            let diffs = compare(&shown, platform, 4..13, &[]);
            if !diffs.is_empty() {
                failures.push(format!("hatch names {diffs:?}"));
            }
        }
    }
    // INFO on an egg: its pedigree page (`$07:$6468`). The typed names (`$4C`-`$6D`, `$8C`-`$9B`)
    // are in the dialogue font here; the portrait (`$B0`-`$D3`) is compared pixel by pixel.
    for (eggs, keys, egg) in [
        (2usize, vec![7u8, 0, 0, 0], 0usize),
        (2, vec![7, 0, 7, 0, 0], 1),
        (5, vec![7, 0, 7, 7, 0, 0], 2),
    ] {
        let count = 2 + eggs;
        let mut args = vec![
            "hatchinfo".to_string(),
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
        assert!(g.breed_info, "the port is not on the page for {keys:?}");
        render::draw(&mut g, platform);
        let diffs = compare(
            &rom,
            platform,
            0..18,
            &[0x4c..=0x6d, 0x8c..=0x9b, 0xb0..=0xd3],
        );
        if !diffs.is_empty() {
            failures.push(format!("hatch info egg {egg}: {diffs:?}"));
        }
        let species = g.reserve[egg].species;
        let colors = dwm_port::data::PORTRAIT_SPECIES
            .iter()
            .position(|&s| s == species)
            .map(|i| dwm_port::data::MONSTER_PORTRAIT_COLORS[i]);
        match colors {
            None => failures.push(format!("hatch info egg {egg}: no portrait for {species}")),
            Some(colors) => {
                let pixels = platform.pixels().unwrap();
                let wrong = (80..128)
                    .flat_map(|y| (8..56).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        let at = ((y * 4 + 1) * 640 + x * 4 + 1) * 4;
                        let dark = (2..4).any(|shade| {
                            colors[dwm_port::effects::palette_index(0xd2, shade)]
                                == pixels[at..at + 3]
                        });
                        dark != rom.ink[y][x]
                    })
                    .count();
                if wrong > 0 {
                    failures.push(format!("hatch info egg {egg}: {wrong} portrait pixels"));
                }
            }
        }
    }
    // A or B on the page: back to INFO/OK over the list, the cursor on INFO.
    for last in [0u8, 1] {
        let keys = [7u8, 0, 0, 0, last];
        let mut args = vec![
            "hatchinfo".to_string(),
            "3000".into(),
            "4".into(),
            "2".into(),
        ];
        args.extend(keys.iter().map(|k| k.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.party = (1..=2).map(PartyMonster::from_enemy).collect();
        g.reserve = (3..=4)
            .map(|id| {
                let mut m = PartyMonster::from_enemy(id);
                m.egg = true;
                m
            })
            .collect();
        g.set_gold(3000);
        g.open_breeding(Scene::Farm);
        for key in keys {
            g.breed_pages.clear();
            g.breed_page = 0;
            g.handle_key(match key {
                7 => dwm_port::input::DOWN,
                1 => 27,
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
            failures.push(format!("hatch info exit with {last}: {diffs:?}"));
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
        (4, 9999, vec![0, 0, 7, 7]),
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
        for m in g.party.iter_mut().chain(g.reserve.iter_mut()) {
            m.level = 12;
        }
        g.set_gold(gold);
        name_roster(&mut g);
        g.open_breeding(Scene::Farm);
        for key in &keys {
            if !g.story.pages.is_empty() || !g.breed_pages.is_empty() {
                g.breed_pages.clear();
                g.breed_page = 0;
            }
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
                // The harness' typer leaves stale or zero names in the list and info window after
                // these press sequences (as for the INFO page's stats); the others compare names.
                if matches!(keys.as_slice(), [0, 0, 7, 0] | [0, 7, 7, 7, 7] | [0, 4, 4]) {
                    0x61..=0x7a
                } else {
                    0x00..=0x00
                },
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
        // After the first list the ROM reads the selected row's level from a scratch byte that
        // other windows overwrite (it shows 0), so that digit cell is not compared.
        if keys.len() >= 2 {
            diffs.retain(|d| *d != (12, 9, d.2));
        }
        if !diffs.is_empty() {
            failures.push(format!(
                "shrine {count} monsters gold {gold} keys {keys:?}: {diffs:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The shrine's "record these parents?" prompt for a male and a female parent.
fn record_prompt(platform: &mut Platform) {
    use dwm_port::game::PartyMonster;
    let mut failures = Vec::new();
    for keys in [vec![], vec![7]] {
        let mut args = vec!["record".to_string(), "3000".into(), "4".into()];
        args.extend(keys.iter().map(|k| k.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.party = [1, 101, 11, 102].map(PartyMonster::from_enemy).to_vec();
        for (i, m) in g.party.iter_mut().enumerate() {
            m.level = 12;
            m.female = i % 2 == 1;
        }
        g.set_gold(3000);
        g.open_breeding(Scene::Farm);
        let press = |g: &mut dwm_port::game::Game, key: i32| {
            g.breed_pages.clear();
            g.breed_page = 0;
            g.story.pages.clear();
            g.story.page = 0;
            g.handle_key(key);
        };
        // First parent: row 1 (the female), INFO/OK -> OK; second: the male at row 2.
        for key in [
            13,
            dwm_port::input::DOWN,
            13,
            dwm_port::input::DOWN,
            13,
            dwm_port::input::DOWN,
            13,
            dwm_port::input::DOWN,
            13,
        ] {
            press(&mut g, key);
            eprintln!("phase {} after {key}", g.breed_phase);
        }
        for key in &keys {
            press(&mut g, if *key == 7 { dwm_port::input::DOWN } else { 13 });
        }
        // The prompt shows once the pages have been read.
        g.breed_page = g.breed_pages.len().saturating_sub(1);
        // The last text the ROM printed ("Can I record this joyful event?") is the last page.
        // (A cursor press clears the pages the test reads, so only the bare walk is checked.)
        if let (Some(&id), true) = (rom.texts.last(), keys.is_empty()) {
            let expected = dwm_port::breeding::rom_line(0x6f0 + id, &[]);
            assert_eq!(
                g.breed_pages.last(),
                expected.last(),
                "record keys {keys:?}"
            );
        }
        render::draw(&mut g, platform);
        let diffs = compare(
            &rom,
            platform,
            0..13,
            &[0x61..=0x7a, 0xa4..=0xad, 0x65..=0x7a],
        );
        if !diffs.is_empty() {
            failures.push(format!("record keys {keys:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Menu 5: an NPC's offer (YES/NO), then the WHO list.
/// The roster's names as the harness gives them (`NAMES` in `tools/rom_menu_screen.py`).
fn name_roster(g: &mut dwm_port::game::Game) {
    const NAMES: [&str; 7] = ["Bolt", "Tile", "Pill", "Wolf", "Mage", "Fawn", "Sill"];
    let party = g.party.len();
    for (i, m) in g.party.iter_mut().chain(g.reserve.iter_mut()).enumerate() {
        m.nickname = NAMES[i % NAMES.len()].to_string();
        m.female = i % 2 == 1;
        let _ = party;
    }
}

fn npc_breeding(platform: &mut Platform) {
    use dwm_port::game::PartyMonster;
    let mut failures = Vec::new();
    for keys in [
        vec![],
        vec![7],
        vec![0],
        vec![0, 7],
        vec![0, 7, 7],
        vec![0, 0],
        vec![0, 0, 7],
        vec![0, 0, 0],
        vec![0, 7, 0, 7, 0],
        vec![0, 7, 0, 7, 0, 0],
        vec![0, 7, 0, 7, 0, 0, 0],
    ] {
        let mut args = vec!["npc".to_string(), "3000".into(), "4".into()];
        args.extend(keys.iter().map(|k| k.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.party = [1, 101, 11, 102].map(PartyMonster::from_enemy).to_vec();
        for (i, m) in g.party.iter_mut().enumerate() {
            m.level = 12;
            m.female = i % 2 == 1;
        }
        g.reserve.clear();
        g.set_gold(3000);
        name_roster(&mut g);
        g.open_npc_breeding(0x134, 0x600);
        for key in &keys {
            g.breed_pages.clear();
            g.breed_page = 0;
            g.handle_key(match key {
                7 => dwm_port::input::DOWN,
                _ => 13,
            });
        }
        // The text the last press printed is the one the ROM printed last.
        if let (Some(&id), false) = (rom.texts.last(), g.breed_pages.is_empty()) {
            let name = g
                .breed_partner
                .as_ref()
                .map_or("", |m| species(m.species).name);
            let expected = dwm_port::breeding::rom_line(0x600 + id, &[name]);
            if g.breed_pages != expected {
                failures.push(format!(
                    "npc keys {keys:?}: text {id:#x} {expected:?}, port {:?}",
                    g.breed_pages
                ));
            }
        }
        g.breed_page = g.breed_pages.len().saturating_sub(1);
        render::draw(&mut g, platform);
        let mut diffs = compare(
            &rom,
            platform,
            0..13,
            &[
                // The partner's name in the info row (`$78`-`$7C`) comes from the NPC's own
                // record, which the harness does not set up: skipped where it shows.
                if matches!(keys.as_slice(), [0, 0] | [0, 0, 7]) {
                    0x78..=0x7c
                } else {
                    0x00..=0x00
                },
                0x30..=0x3f,
                0xa4..=0xad,
            ],
        );
        // The harness's records show zero stats on the INFO page (as for the shrine).
        if keys == [0, 0, 0] {
            diffs.retain(|d| d.0 < 17);
        }
        if !diffs.is_empty() {
            failures.push(format!("npc keys {keys:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The shop list's item names against the cartridge's own text typer (`$09:$412F`, called as
/// `$47E7` does for string group 8): the list's name tiles hold exactly what the typer writes,
/// whatever the harness' shop screens show (they corrupt the stock, see ROM_RESEARCH).
fn shop_names(platform: &mut Platform) {
    let mut failures = Vec::new();
    // `story.screen` picks the stock (`$4730`); room `$50` picks the fifth.
    for (screen, room) in [
        (0usize, None),
        (2, None),
        (4, None),
        (5, None),
        (0, Some(0x50usize)),
    ] {
        let stock_of = |g: &mut dwm_port::game::Game| {
            g.story.enabled = true;
            g.story.screen = screen;
            g.rom_room = room;
            g.open_shop(0x680);
            g.story.set(0xc8f0, 0x80);
            g.story.set(0xc8f1, 0x06);
            g.shop_stock()
        };
        let (mut probe, _d) = new_game();
        let stock = stock_of(&mut probe);
        for page in 0..stock.len().div_ceil(4) {
            let (mut g, _dir) = new_game();
            stock_of(&mut g);
            let ids: Vec<usize> = stock.iter().copied().skip(page * 4).take(4).collect();
            let mut args = vec!["names".to_string(), "8".into(), "9".into()];
            args.extend(ids.iter().map(|i| i.to_string()));
            let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
            // The list: A on BUY, the text out of the way, then Right for the page.
            g.story.pages.clear();
            g.handle_key(13);
            g.story.pages.clear();
            g.story.set(0xc8e3, 0);
            if page > 0 {
                g.handle_key(dwm_port::input::RIGHT);
            }
            for _ in 0..300 {
                g.tick_story();
            }
            render::draw(&mut g, platform);
            // Rebuild the ROM screen: name `i` sits in row 5 + 2i from column 3.
            let mut shown = RomScreen {
                ink: vec![vec![false; 160]; 144],
                tiles: vec![vec![0; 20]; 18],
                texts: vec![],
                buffers: vec![],
            };
            for (i, _) in ids.iter().enumerate() {
                for y in 0..8 {
                    for x in 0..72 {
                        shown.ink[(5 + 2 * i) * 8 + y][24 + x] = rom.ink[i * 8 + y][x];
                    }
                }
                shown.tiles[5 + 2 * i][3..12].fill(1);
            }
            let diffs = compare(&shown, platform, 5..13, &[]);
            if !diffs.is_empty() {
                failures.push(format!("stock {screen}/{room:?} page {page}: {diffs:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The Travelers' Gates list (`$04` menu 13, `$09:$5F24`): the window, the gate name pictures and
/// the `$E7` marker against the emulator; the bosses' names (which the harness types wrongly, see
/// `shop_names`) against the typer's own output.
fn gate_list(platform: &mut Platform) {
    use dwm_port::input::RIGHT;
    let mut failures = Vec::new();
    let all: Vec<usize> = std::iter::once(0).chain(0x30..=0x37).collect();
    // (flags that list gates, flags that show bosses, Right presses)
    let cases: [(Vec<usize>, Vec<usize>, usize); 5] = [
        (vec![0x30], vec![], 0),
        (all.clone(), vec![], 0),
        (all.clone(), vec![0x10, 0x11, 0x12, 0x13], 0),
        (all.clone(), vec![0x10, 0x11], 1),
        (all.clone(), vec![], 1),
    ];
    for (n, (list, bosses, rights)) in cases.iter().enumerate() {
        let presses = vec![4; *rights];
        let mut args = vec!["gates".to_string(), (list.len() + bosses.len()).to_string()];
        args.extend(list.iter().chain(bosses).map(|f| f.to_string()));
        args.extend(presses.iter().map(|b| b.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        for &f in list.iter().chain(bosses) {
            g.story.set_flag(f as u16, true);
        }
        g.story.set(dwm_port::story::GATE_LIST_PAGE, 1);
        for _ in &presses {
            g.handle_key(RIGHT);
        }
        render::draw(&mut g, platform);
        // Boss name tiles in the ROM harness are skipped here and checked below.
        let diffs = compare(&rom, platform, 0..18, &[0x88..=0x9f, 0xa0..=0xcf]);
        if !diffs.is_empty() {
            failures.push(format!("gates case {n}: {diffs:?}"));
        }
        // The shown bosses' names (`$6004`: string group 5, id = the species) against the typer.
        let page = g.gate_list().into_iter().skip(rights * 8).take(8);
        let bosses: Vec<(usize, usize)> = page
            .enumerate()
            .filter_map(|(row, (_, boss))| boss.map(|id| (row, id)))
            .collect();
        if bosses.is_empty() {
            continue;
        }
        let mut args = vec!["names".to_string(), "5".into(), "9".into()];
        args.extend(bosses.iter().map(|(_, id)| id.to_string()));
        let typed = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let mut shown = RomScreen {
            ink: vec![vec![false; 160]; 144],
            tiles: vec![vec![0; 20]; 18],
            texts: vec![],
            buffers: vec![],
        };
        for (i, (row, _)) in bosses.iter().enumerate() {
            for y in 0..8 {
                shown.ink[(1 + 2 * row) * 8 + y][80..152]
                    .copy_from_slice(&typed.ink[i * 8 + y][..72]);
            }
            shown.tiles[1 + 2 * row][10..19].fill(1);
        }
        let diffs = compare(&shown, platform, 1..16, &[]);
        if !diffs.is_empty() {
            failures.push(format!("gates case {n} bosses: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A screen holding the typer's names where the lists put them: `rows` are (tile row, first
/// column, tiles, typed ink block index) into `typed`.
fn typed_names(typed: &RomScreen, rows: &[(usize, usize, usize, usize)]) -> RomScreen {
    let mut shown = RomScreen {
        ink: vec![vec![false; 160]; 144],
        tiles: vec![vec![0; 20]; 18],
        texts: vec![],
        buffers: vec![],
    };
    for &(row, column, tiles, block) in rows {
        for y in 0..8 {
            shown.ink[row * 8 + y][column * 8..(column + tiles) * 8]
                .copy_from_slice(&typed.ink[block * 8 + y][..tiles * 8]);
        }
        shown.tiles[row][column..column + tiles].fill(1);
    }
    shown
}

/// The quantity editor (`$09:$434A`) against the emulator for every place, value, cap and
/// direction: the port's picker must end on the same place and value.
fn quantity_editor() {
    use dwm_port::story::{
        PICKER, PICKER_DIGIT, PICKER_MAX as MAX, PICKER_VALUE as VALUE, VAULT_ACTIVE, picker,
    };
    let out = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/rom_menu_screen.py"
        ))
        .arg("qty")
        .output()
        .unwrap();
    assert!(out.status.success());
    let mut failures = Vec::new();
    for line in String::from_utf8(out.stdout).unwrap().lines() {
        let n: Vec<u32> = line
            .split(' ')
            .map(|v| v.parse().unwrap())
            .collect::<Vec<_>>();
        let (place, value, cap, key, to_place, to_value) = (n[0], n[1], n[2], n[3], n[4], n[5]);
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.story.set(VAULT_ACTIVE, 1);
        g.story.set(PICKER, picker::NUMBER);
        g.story.set(MAX, cap as u8);
        g.story.set(VALUE, value as u8);
        // The ROM's place 1 is the units, the port's digit 0.
        g.story.set(PICKER_DIGIT, 1 - place as u8);
        let code = [(7, 115), (6, 119), (5, 97), (4, 100)]
            .iter()
            .find(|k| k.0 == key)
            .unwrap()
            .1;
        g.story_input(code);
        let (got_value, _, got_digit) = g.picker_number();
        if got_value != to_value || u32::from(1 - got_digit) != to_place {
            failures.push(format!("{line}: port {} {got_value}", 1 - got_digit));
        }
    }
    assert!(
        failures.is_empty(),
        "{}",
        failures[..failures.len().min(10)].join("\n")
    );
}

/// The Monster Namer's party list (`$12:$724E`) against the emulator.
fn namer_party_list(platform: &mut Platform) {
    use dwm_port::{
        game::PartyMonster,
        input::{DOWN, UP},
        story::{PICKER, PICKER_CURSOR, PICKER_PROMPT, picker},
    };
    let mut failures = Vec::new();
    for (count, presses) in [
        (3usize, vec![]),
        (3, vec![7]),
        (3, vec![7, 7]),
        (2, vec![]),
        (3, vec![6]),
    ] {
        let mut args = vec!["namer".to_string(), count.to_string()];
        args.extend(presses.iter().map(|k| k.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.party = [1, 101, 11][..count]
            .iter()
            .map(|&i| PartyMonster::from_enemy(i))
            .collect();
        name_roster(&mut g);
        g.story.set(PICKER, picker::PARTY);
        g.story.set(PICKER_PROMPT, 0x86);
        g.story.set(PICKER_PROMPT + 1, 0x06);
        g.story.set(PICKER_CURSOR, 0);
        for &k in &presses {
            g.handle_key(if k == 7 { DOWN } else { UP });
        }
        g.story.frame |= 16;
        render::draw(&mut g, platform);
        // Rows 13-17 hold the text window, compared by its own tests.
        // The third slot's name (`$88`-`$8B`) is skipped: with two monsters the ROM still types
        // the empty slot's record, and with three the harness' typer shows "Plil" for the
        // stored bytes "Pill" (the first two names match).
        let diffs = compare(&rom, platform, 0..12, &[0x40..=0x43, 0x88..=0x8b]);
        if !diffs.is_empty() {
            failures.push(format!("namer {count} {presses:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The Library's family and species lists (`$12:$6061`) against the emulator: the windows, the
/// cursor, the page digit and `$E7`; the names (which the harness types wrongly) against the
/// typer's own output.
fn library_lists(platform: &mut Platform) {
    use dwm_port::{
        input::{DOWN, LEFT, RIGHT, UP},
        story::{PICKER, PICKER_ARG, PICKER_CURSOR, picker},
    };
    let mut failures = Vec::new();
    // (owned species, presses: joypad bits 7 Down, 6 Up, 4 Right, 5 Left)
    let cases: [(&[usize], &[usize]); 13] = [
        (&[1, 2], &[]),
        (&[1, 2], &[7]),
        (&[1, 2], &[6]),
        (&[1, 2], &[4]),
        (&[1, 2], &[4, 7]),
        (&[1, 2, 21], &[7, 7]),
        (&[1, 2, 3, 4, 5, 6, 7], &[]),
        (&[], &[]),
        // A on a family opens its species (state injected; the flow is in tests/story_events.rs).
        (&[1, 2], &[0]),
        (&[1, 2], &[0, 7]),
        (&[1, 2, 3, 4, 5, 6, 7], &[0]),
        (&[1, 2, 3, 4, 5, 6, 7], &[0, 6]),
        (&[1, 2, 3, 4, 5, 6, 7], &[0, 4]),
    ];
    for (owned, presses) in cases {
        let mut args = vec!["library".to_string(), owned.len().to_string()];
        args.extend(owned.iter().map(|o| o.to_string()));
        args.extend(presses.iter().map(|b| b.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.caught_species = [false; 221];
        for &o in owned {
            g.caught_species[o] = true;
        }
        g.story.set(PICKER, picker::FAMILIES);
        g.story.set(PICKER_CURSOR, 0);
        for &bit in presses {
            if bit == 0 {
                let family = g.story.get(PICKER_CURSOR);
                g.story.set(PICKER, picker::FAMILY_SPECIES);
                g.story.set(PICKER_ARG, family);
                g.story.set(PICKER_CURSOR, 0);
                continue;
            }
            g.handle_key(match bit {
                7 => DOWN,
                6 => UP,
                4 => RIGHT,
                _ => LEFT,
            });
        }
        g.story.frame |= 16;
        render::draw(&mut g, platform);
        let diffs = compare(&rom, platform, 0..18, &[0x67..=0x7f, 0x80..=0xac]);
        if !diffs.is_empty() {
            failures.push(format!("library {owned:?} {presses:?}: {diffs:?}"));
        }
        // Names: the page's families (group 4), then the cursor family's species (group 5).
        let in_species = g.story.get(PICKER) == picker::FAMILY_SPECIES;
        let family = if in_species {
            usize::from(g.story.get(PICKER_ARG))
        } else {
            usize::from(g.story.get(PICKER_CURSOR))
        };
        let cursor = family;
        let page = cursor / 5;
        let mut args = vec!["names".to_string(), "4".into(), "5".into()];
        args.extend((0..5).map(|r| (page * 5 + r).to_string()));
        let families = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let mut shown = typed_names(
            &families,
            &(0..5).map(|r| (1 + 2 * r, 2, 1, r)).collect::<Vec<_>>(),
        );
        let slots = g.library_slots(cursor as u8);
        let spage = if in_species {
            usize::from(g.story.get(PICKER_CURSOR)) / 5
        } else {
            0
        };
        let slots: Vec<_> = slots.into_iter().skip(spage * 5).collect();
        let listed: Vec<usize> = slots.iter().take(5).flatten().copied().collect();
        if !listed.is_empty() {
            let mut args = vec!["names".to_string(), "5".into(), "9".into()];
            args.extend(listed.iter().map(|s| s.to_string()));
            let species = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
            let mut next = 0;
            let mut rows = Vec::new();
            for (r, slot) in slots.iter().take(5).enumerate() {
                if slot.is_some() {
                    rows.push((1 + 2 * r, 10, 9, next));
                    next += 1;
                }
            }
            let more = typed_names(&species, &rows);
            for r in 0..144 {
                for c in 0..160 {
                    shown.ink[r][c] |= more.ink[r][c];
                }
            }
            for r in 0..18 {
                for c in 0..20 {
                    shown.tiles[r][c] |= more.tiles[r][c];
                }
            }
        }
        let diffs = compare(&shown, platform, 0..11, &[]);
        if !diffs.is_empty() {
            failures.push(format!("library names {owned:?} {presses:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The Library's species pages (`$12:$63D0`) against the emulator, whole screen: frame,
/// portrait, name, parents, skills and description.
fn library_pages(platform: &mut Platform) {
    use dwm_port::story::LIBRARY_PAGE;
    let mut failures = Vec::new();
    // (owned, presses, species shown)
    let cases: [(&[usize], &[usize], usize); 4] = [
        (&[1, 2], &[0, 7, 0], 1),
        (&[20, 21, 22], &[7, 0, 7, 7, 0], 22),
        (&[20, 21, 22], &[7, 0, 7, 0], 21),
        (&[110, 111, 112], &[], 0),
    ];
    for (owned, presses, shown) in cases {
        if presses.is_empty() {
            continue;
        }
        let mut args = vec!["library".to_string(), owned.len().to_string()];
        args.extend(owned.iter().map(|o| o.to_string()));
        args.extend(presses.iter().map(|b| b.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.caught_species = [false; 221];
        for &o in owned {
            g.caught_species[o] = true;
        }
        g.story.set(LIBRARY_PAGE, shown as u8 + 1);
        g.story.frame |= 16;
        render::draw(&mut g, platform);
        let diffs = compare(&rom, platform, 0..18, &[0x14..=0x7f, 0x80..=0xac]);
        if !diffs.is_empty() {
            failures.push(format!("library page {shown}: {diffs:?}"));
        }
        // The portrait (36 tiles at `$80`, columns 1-6 of rows 1-6), at each of the ROM's colour
        // numbers (at least 1, 2, 3) against the port's pixels in the species' matching colours
        // (colour numbers pass through the page's BGP `$D2`).
        if let Some(index) = dwm_port::data::PORTRAIT_SPECIES
            .iter()
            .position(|&species| species == shown)
        {
            let colors = dwm_port::data::MONSTER_PORTRAIT_COLORS[index];
            let pixels = platform.pixels().unwrap();
            let mut wrong = 0;
            for minimum in 1..=3u8 {
                let mut args = vec![format!("libpic{minimum}"), owned.len().to_string()];
                if minimum == 2 {
                    args[0] = "library".into();
                }
                args.extend(owned.iter().map(|o| o.to_string()));
                args.extend(presses.iter().map(|b| b.to_string()));
                let levels = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
                wrong += (8..56)
                    .flat_map(|y| (8..56).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        let at = ((y * 4 + 1) * 640 + x * 4 + 1) * 4;
                        let dark = (minimum..4).any(|shade| {
                            colors[dwm_port::effects::palette_index(0xd2, shade)]
                                == pixels[at..at + 3]
                        });
                        dark != levels.ink[y][x]
                    })
                    .count();
            }
            if wrong > 0 {
                failures.push(format!("library portrait {shown}: {wrong} pixels differ"));
            }
        } else {
            failures.push(format!("library portrait {shown}: no portrait in the port"));
        }
        // The typed text, which the harness garbles after the lists: the name (group 5) and the
        // skills (group 6, DA39) from a fresh typer each.
        let name = rom_screen(&["names", "5", "9", &shown.to_string()]);
        let mut typed = typed_names(&name, &[(1, 9, 9, 0)]);
        let skills: Vec<String> = dwm_port::game::species(shown)
            .skills
            .iter()
            .take(3)
            .map(|s| s.to_string())
            .collect();
        if !skills.is_empty() {
            let mut args = vec!["names", "6", "9"];
            args.extend(skills.iter().map(String::as_str));
            let typed_skills = rom_screen(&args);
            let rows: Vec<_> = (0..skills.len()).map(|r| (8 + r, 10, 9, r)).collect();
            let more = typed_names(&typed_skills, &rows);
            for r in 0..144 {
                for c in 0..160 {
                    typed.ink[r][c] |= more.ink[r][c];
                }
            }
            for r in 0..18 {
                for c in 0..20 {
                    typed.tiles[r][c] |= more.tiles[r][c];
                }
            }
        }
        // The parents (group 0, rows 4 and 6, with the family icon) and the three description
        // lines (group 1, rows 12, 14 and 16) from the ROM's own `$12:$6456`, run on a fresh
        // machine.
        let id = shown.to_string();
        let text = rom_screen(&["libtext", &id, "1"]);
        let more = typed_names(
            &text,
            &[
                (4, 10, 9, 0),
                (6, 10, 9, 1),
                (12, 1, 18, 2),
                (14, 1, 18, 3),
                (16, 1, 18, 4),
            ],
        );
        for r in 0..144 {
            for c in 0..160 {
                typed.ink[r][c] |= more.ink[r][c];
            }
        }
        for r in 0..18 {
            for c in 0..20 {
                typed.tiles[r][c] |= more.tiles[r][c];
            }
        }
        let diffs = compare(&typed, platform, 0..17, &[]);
        if !diffs.is_empty() {
            failures.push(format!("library page text {shown}: {diffs:?}"));
        }
    }
    // The parents and description alone (the page itself is compared above), over species with
    // contractions, long lines and every family.
    for shown in [2usize, 37, 64, 90, 133, 160, 187, 214] {
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.caught_species = [false; 221];
        g.caught_species[shown] = true;
        g.story.set(LIBRARY_PAGE, shown as u8 + 1);
        g.story.frame |= 16;
        render::draw(&mut g, platform);
        let text = rom_screen(&["libtext", &shown.to_string(), "1"]);
        let typed = typed_names(
            &text,
            &[
                (4, 10, 9, 0),
                (6, 10, 9, 1),
                (12, 1, 18, 2),
                (14, 1, 18, 3),
                (16, 1, 18, 4),
            ],
        );
        let diffs = compare(&typed, platform, 0..17, &[]);
        if !diffs.is_empty() {
            failures.push(format!("library text {shown}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The Vault's pickers (`$09:$4EF9`) against the emulator: windows, gold, cursors, page digit and
/// quantity box (the typed labels and names are compared separately from a fresh typer).
fn vault_screens(platform: &mut Platform) {
    use dwm_port::story::{
        MENU_STATE, PICKER, PICKER_ARG, PICKER_CURSOR, PICKER_MAX as PICKER_MAX_BYTE,
        PICKER_VALUE as PICKER_VALUE_BYTE, VAULT_ACTIVE, VAULT_ITEM, VAULT_MODE, picker,
    };
    let bag = [1usize, 2, 2, 3, 4, 5, 6, 7];
    // (ROM presses, port state, picker kind, cursor, quantity)
    let cases: [(&[usize], u8, u8, u8, u32); 8] = [
        (&[], 2, picker::CHOICES, 0, 0),
        (&[7], 2, picker::CHOICES, 1, 0),
        (&[0, 0], 4, picker::CHOICES, 0, 0),
        (&[0, 0, 0, 0, 0, 0], 6, picker::BAG_ITEMS, 0, 0),
        (&[0, 0, 0, 0, 0, 0, 7], 6, picker::BAG_ITEMS, 1, 0),
        (&[0, 0, 0, 0, 0, 0, 4], 6, picker::BAG_ITEMS, 4, 0),
        // The quantity box: the place's digit is `$E6` in one blink phase (the 3-wait run) and
        // the digit in the other (the 4-wait run); the harness holds none of the item (`0`).
        (&[0, 0, 0, 0, 0, 0, 0, 8, 8, 8], 7, picker::NUMBER, 0, 1),
        (&[0, 0, 0, 0, 0, 0, 0, 8, 8, 8, 8], 7, picker::NUMBER, 0, 1),
    ];
    let mut failures = Vec::new();
    for (presses, state, kind, cursor, quantity) in cases {
        let scenario = if state == 7 { "vaultqty" } else { "vault" };
        let mut args = vec![scenario.to_string(), bag.len().to_string()];
        args.extend(bag.iter().map(|b| b.to_string()));
        args.extend(presses.iter().map(|b| b.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.bag = bag.to_vec();
        g.set_gold(1234);
        g.story.set(VAULT_ACTIVE, 1);
        g.story.set(VAULT_MODE, 0);
        g.story.set(MENU_STATE, state);
        g.story.set(PICKER, kind);
        g.story.set(PICKER_ARG, if state == 2 { 0 } else { 1 });
        g.story.set(PICKER_CURSOR, cursor);
        if state == 7 {
            g.story.set(VAULT_ITEM, 1);
            g.story.set(PICKER_MAX_BYTE, 0);
            g.story.set(PICKER_VALUE_BYTE, quantity as u8);
        }
        if presses.len() == 11 {
            g.story.frame &= !16;
        } else {
            g.story.frame |= 16;
        }
        render::draw(&mut g, platform);
        let diffs = compare(&rom, platform, 0..13, &[0x80..=0x9f, 0xa0..=0xaf]);
        if !diffs.is_empty() {
            failures.push(format!("vault {presses:?}: {diffs:?}"));
        }
        // The labels, typed from a fresh typer (string group 2, ids `$0B` / `$0C`).
        let id = if state == 2 { "11" } else { "12" };
        let typed = rom_screen(&["names", "2", "12", id]);
        let rows: Vec<_> = (0..3).map(|r| (1 + 2 * r, 2, 4, 0)).collect();
        let mut labels = typed_names(&typed, &[]);
        for (r, &(row, column, tiles, _)) in rows.iter().enumerate() {
            for y in 0..8 {
                labels.ink[row * 8 + y][column * 8..(column + tiles) * 8]
                    .copy_from_slice(&typed.ink[y][r * 32..r * 32 + tiles * 8]);
            }
            labels.tiles[row][column..column + tiles].fill(1);
        }
        let diffs = compare(&labels, platform, 0..7, &[]);
        if !diffs.is_empty() {
            failures.push(format!("vault labels {presses:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The Vault's gold amount (`$09:$5439`) against the emulator: the amount window with its
/// place cursor and the stored gold, for keys that change digits and places.
fn vault_gold_screen(platform: &mut Platform) {
    use dwm_port::{
        input::{DOWN, LEFT, RIGHT, UP},
        story::{MENU_STATE, PICKER, PICKER_PROMPT, VAULT_ACTIVE, VAULT_MODE, picker},
    };
    // (ROM presses, the cursor blinks on a marker: the last key moved the place)
    let cases: [(&[usize], bool); 6] = [
        (&[], false),
        (&[6, 6, 4], true),
        (&[6, 6, 5], true),
        (&[7], false),
        (&[6, 6, 6, 4, 6, 6, 5, 5, 7], false),
        (&[4, 4, 4], true),
    ];
    let mut failures = Vec::new();
    for (presses, marker) in cases {
        let mut args = vec!["vaultgold".to_string(), "123".into()];
        args.extend(presses.iter().map(|b| b.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.set_gold(1234);
        g.story.set(dwm_port::story::VAULT_GOLD, 123);
        g.story.set(VAULT_ACTIVE, 1);
        g.story.set(VAULT_MODE, 0);
        g.story.set(MENU_STATE, 12);
        g.story.set(PICKER, picker::GOLD);
        g.story.set(PICKER_PROMPT, 0x86);
        g.story.set(PICKER_PROMPT + 1, 0x06);
        g.story.set(dwm_port::story::PICKER_DIGIT, 2);
        for &k in presses {
            g.handle_key(match k {
                6 => UP,
                7 => DOWN,
                4 => RIGHT,
                _ => LEFT,
            });
        }
        g.story.frame = if marker { 16 } else { 0 };
        render::draw(&mut g, platform);
        // Rows 13-17 hold the question's window; the label (`$A0`-`$A3`) is "ITEM".
        let diffs = compare(&rom, platform, 0..13, &[0x40..=0x43, 0xa4..=0xaf]);
        if !diffs.is_empty() {
            failures.push(format!("vault gold {presses:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The egg service's INFO page (`$0A:$6653`) for the first egg against the emulator.
fn egg_info_page(platform: &mut Platform) {
    use dwm_port::{
        game::PartyMonster,
        story::{EGG_ACTIVE, EGG_INFO, VAULT_ITEM},
    };
    let rom = rom_screen(&["eggint", "500"]);
    let (mut g, _dir) = new_game();
    g.story.enabled = true;
    g.party = vec![PartyMonster::from_enemy(1)];
    g.reserve = (2..=3)
        .map(|id| {
            let mut m = PartyMonster::from_enemy(id);
            m.egg = true;
            m
        })
        .collect();
    for m in g.party.iter_mut().chain(g.reserve.iter_mut()) {
        m.level = 12;
    }
    name_roster(&mut g);
    g.story.set(EGG_ACTIVE, 1);
    g.story.set(EGG_INFO, 1);
    // The ROM's page shows the first record whatever egg was chosen (its list buffer `C0D8` is
    // stale in the harness).
    g.story.set(VAULT_ITEM, 0);
    render::draw(&mut g, platform);
    // The harness records have no stats: the digit tiles (`$F0`-`$FF`) are skipped.
    let mut diffs = compare(
        &rom,
        platform,
        0..18,
        &[0xf0..=0xff, 0xb0..=0xd3, 0x30..=0x3f],
    );
    // The port's species values are wider than the harness' zeros (the tens digit of the stats
    // and of the level).
    diffs.retain(|d| d.0 < 16 && d.1 > 1 || d.0 == 16);
    assert!(diffs.is_empty(), "egg info: {diffs:?}");
}

/// The egg service's main window, gold box and egg list (`$0A:$6095`) against the emulator;
/// the species names are compared with the typer (group 5, nine tiles) separately.
fn egg_service_screens(platform: &mut Platform) {
    use dwm_port::game::PartyMonster;
    use dwm_port::story::{EGG_ACTIVE, MENU_STATE, PICKER, PICKER_ARG, PICKER_CURSOR, picker};
    // (ROM presses, port state, kind, cursor)
    let cases: [(&[usize], u8, u8, u8); 4] = [
        (&[], 2, picker::CHOICES, 0),
        (&[8, 7], 2, picker::CHOICES, 1),
        (&[0, 0], 3, picker::EGGS, 0),
        (&[0, 0, 8, 7], 3, picker::EGGS, 1),
    ];
    let mut failures = Vec::new();
    for (presses, state, kind, cursor) in cases {
        let mut args = vec!["eggsvc".to_string(), "500".into(), "3".into(), "2".into()];
        args.extend(presses.iter().map(|b| b.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.story.enabled = true;
        g.party = (1..=3).map(PartyMonster::from_enemy).collect();
        for m in g.party.iter_mut().skip(1) {
            m.egg = true;
        }
        g.set_gold(500);
        g.story.set(EGG_ACTIVE, 1);
        g.story.set(MENU_STATE, state);
        g.story.set(PICKER, kind);
        g.story.set(PICKER_ARG, 2);
        g.story.set(PICKER_CURSOR, cursor);
        g.story.frame |= 16;
        render::draw(&mut g, platform);
        // Tiles `$70`-`$9E` are the list's typed names and its `P` markers.
        let diffs = compare(&rom, platform, 0..13, &[0x70..=0x7f, 0x80..=0x9e]);
        if !diffs.is_empty() {
            failures.push(format!("egg service {presses:?}: {diffs:?}"));
        }
        if state == 3 {
            let ids: Vec<String> = g
                .party
                .iter()
                .skip(1)
                .map(|m| m.species.to_string())
                .collect();
            let mut args = vec!["names", "5", "9"];
            args.extend(ids.iter().map(String::as_str));
            let typed = rom_screen(&args);
            let rows: Vec<_> = (0..2).map(|r| (5 + 2 * r, 9, 9, r)).collect();
            let shown = typed_names(&typed, &rows);
            let diffs = compare(&shown, platform, 4..13, &[]);
            if !diffs.is_empty() {
                failures.push(format!("egg names {presses:?}: {diffs:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Menu 11 (`$0A:$6966`): YES/NO, then with a full party the list of the party and the newborn
/// (`$75F3`, `$76E5`), and INFO/OK over it.
fn take_along_menu(platform: &mut Platform) {
    use dwm_port::game::PartyMonster;
    let mut failures = Vec::new();
    for (party, keys) in [
        (3usize, vec![]),
        (2, vec![]),
        (3, vec![0u8]),
        (3, vec![0, 7]),
        (3, vec![0, 0]),
        (3, vec![0, 7, 7, 7, 0]),
    ] {
        let mut args = vec!["takealong".to_string(), party.to_string()];
        args.extend(keys.iter().map(|k| k.to_string()));
        let rom = rom_screen(&args.iter().map(String::as_str).collect::<Vec<_>>());
        let (mut g, _dir) = new_game();
        g.party = (1..=party).map(PartyMonster::from_enemy).collect();
        g.reserve = vec![PartyMonster::from_enemy(party + 1)];
        for m in g.party.iter_mut().chain(g.reserve.iter_mut()) {
            m.level = 12;
        }
        g.story.enabled = true;
        g.rom_room = Some(0);
        g.story.set(dwm_port::breeding::BREED_EGG_SLOT, 1);
        g.open_take_along();
        for key in &keys {
            g.breed_pages.clear();
            g.breed_page = 0;
            g.handle_key(match key {
                7 => dwm_port::input::DOWN,
                _ => 13,
            });
        }
        render::draw(&mut g, platform);
        let diffs = compare(&rom, platform, 0..18, &[0x61..=0x75, 0xb0..=0xd3]);
        if !diffs.is_empty() {
            failures.push(format!("take along {party} keys {keys:?}: {diffs:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
