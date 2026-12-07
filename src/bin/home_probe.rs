//! Runs one bank $00 home routine on a seeded `Home` and prints the result.
//!
//! Usage: `home-probe <routine> [rom-path [bank]]`, then one case per stdin line:
//! `a b c d e h l zero carry nseeds (addr val)*`. The ROM's first 32 KiB is
//! loaded when a path is given. Output per case: `a b c d e h l zero carry`,
//! the RAM diff (`n (addr val)*` over `$8000..`) and the event log
//! (`n (kind args)*`) with kind 0 = ROM write, 1 = outside call.
use dwm_port::home_cpu::{Event, Home};
use dwm_port::home_routines::dispatch;
use std::io::{BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let name = args.get(1).expect("routine name").clone();
    let rom = args.get(2).map(|p| std::fs::read(p).expect("rom"));
    // Switchable bank mapped at $4000-$7FFF (bank 1 unless given).
    let bank: usize = args.get(3).map_or(1, |b| b.parse().expect("bank"));
    let stdin = std::io::stdin();
    let out = std::io::stdout();
    let mut out = out.lock();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let v: Vec<u32> = line
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        if v.is_empty() {
            continue;
        }
        let mut h = Home::new();
        if let Some(rom) = &rom {
            h.mem[..0x4000].copy_from_slice(&rom[..0x4000]);
            h.mem[0x4000..0x8000].copy_from_slice(&rom[bank * 0x4000..(bank + 1) * 0x4000]);
        }
        h.a = v[0] as u8;
        h.b = v[1] as u8;
        h.c = v[2] as u8;
        h.d = v[3] as u8;
        h.e = v[4] as u8;
        h.h = v[5] as u8;
        h.l = v[6] as u8;
        h.zero = v[7] != 0;
        h.carry = v[8] != 0;
        let n = v[9] as usize;
        let mut base = Vec::new();
        for i in 0..n {
            let addr = v[10 + 2 * i] as usize;
            h.mem[addr] = v[11 + 2 * i] as u8;
        }
        base.extend_from_slice(&h.mem[0x8000..]);
        assert!(
            dispatch(&name, &mut h)
                || dwm_port::bank09_routines::dispatch(&name, &mut h)
                || dwm_port::bank07_routines::dispatch(&name, &mut h)
                || dwm_port::bank0a_routines::dispatch(&name, &mut h)
                || dwm_port::bank12_routines::dispatch(&name, &mut h)
                || dwm_port::bank02_routines::dispatch(&name, &mut h)
                || dwm_port::bank52_routines::dispatch(&name, &mut h)
                || dwm_port::bank53_routines::dispatch(&name, &mut h)
                || dwm_port::bank01_routines::dispatch(&name, &mut h)
                || dwm_port::bank03_routines::dispatch(&name, &mut h)
                || dwm_port::bank06_routines::dispatch(&name, &mut h)
                || dwm_port::bank15_routines::dispatch(&name, &mut h)
                || dwm_port::bank55_routines::dispatch(&name, &mut h)
                || dwm_port::bank5f_routines::dispatch(&name, &mut h)
                || dwm_port::bank59_routines::dispatch(&name, &mut h)
                || dwm_port::bank18_routines::dispatch(&name, &mut h)
                || dwm_port::bank56_routines::dispatch(&name, &mut h)
                || dwm_port::bank54_routines::dispatch(&name, &mut h)
                || dwm_port::bank0b_routines::dispatch(&name, &mut h)
                || dwm_port::bank17_routines::dispatch(&name, &mut h)
                || dwm_port::bank13_routines::dispatch(&name, &mut h)
                || dwm_port::bank19_routines::dispatch(&name, &mut h)
                || dwm_port::bank05_routines::dispatch(&name, &mut h)
                || dwm_port::bank08_routines::dispatch(&name, &mut h)
                || dwm_port::bank0c_routines::dispatch(&name, &mut h)
                || dwm_port::bank0d_routines::dispatch(&name, &mut h)
                || dwm_port::bank0e_routines::dispatch(&name, &mut h)
                || dwm_port::bank0f_routines::dispatch(&name, &mut h)
                || dwm_port::bank10_routines::dispatch(&name, &mut h)
                || dwm_port::bank11_routines::dispatch(&name, &mut h)
                || dwm_port::bank1a_routines::dispatch(&name, &mut h)
                || dwm_port::bank1b_routines::dispatch(&name, &mut h)
                || dwm_port::bank1f_routines::dispatch(&name, &mut h)
                || dwm_port::bank21_routines::dispatch(&name, &mut h)
                || dwm_port::bank22_routines::dispatch(&name, &mut h)
                || dwm_port::bank3f_routines::dispatch(&name, &mut h)
                || dwm_port::bank41_routines::dispatch(&name, &mut h)
                || dwm_port::bank42_routines::dispatch(&name, &mut h)
                || dwm_port::bank43_routines::dispatch(&name, &mut h)
                || dwm_port::bank44_routines::dispatch(&name, &mut h)
                || dwm_port::bank45_routines::dispatch(&name, &mut h)
                || dwm_port::bank46_routines::dispatch(&name, &mut h)
                || dwm_port::bank47_routines::dispatch(&name, &mut h)
                || dwm_port::bank48_routines::dispatch(&name, &mut h)
                || dwm_port::bank49_routines::dispatch(&name, &mut h)
                || dwm_port::bank4a_routines::dispatch(&name, &mut h)
                || dwm_port::bank4b_routines::dispatch(&name, &mut h)
                || dwm_port::bank4d_routines::dispatch(&name, &mut h)
                || dwm_port::bank4e_routines::dispatch(&name, &mut h)
                || dwm_port::bank4f_routines::dispatch(&name, &mut h)
                || dwm_port::bank50_routines::dispatch(&name, &mut h)
                || dwm_port::bank5c_routines::dispatch(&name, &mut h)
                || dwm_port::bank5d_routines::dispatch(&name, &mut h)
                || dwm_port::bank5e_routines::dispatch(&name, &mut h),
            "unknown routine {name}"
        );
        let mut s = format!(
            "{} {} {} {} {} {} {} {} {}",
            h.a,
            h.b,
            h.c,
            h.d,
            h.e,
            h.h,
            h.l,
            u8::from(h.zero),
            u8::from(h.carry)
        );
        let diff: Vec<usize> = (0..base.len())
            .filter(|&i| base[i] != h.mem[0x8000 + i])
            .collect();
        s += &format!(" {}", diff.len());
        for i in diff {
            s += &format!(" {} {}", 0x8000 + i, h.mem[0x8000 + i]);
        }
        s += &format!(" {}", h.log.len());
        for e in &h.log {
            match e {
                Event::RomWrite(a, b) => s += &format!(" 0 {a} {b}"),
                Event::Call(t, r) => {
                    s += &format!(" 1 {t}");
                    for x in r {
                        s += &format!(" {x}");
                    }
                }
            }
        }
        writeln!(out, "{s}").unwrap();
    }
}
