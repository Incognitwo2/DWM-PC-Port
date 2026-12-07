//! Bank `$43` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank43.py` runs each routine against the ROM bytes.

#![allow(
    clippy::self_assignment,
    clippy::almost_swapped,
    clippy::vec_init_then_push,
    dead_code
)]

use crate::home_cpu::Home;
use crate::home_routines::dispatch as home_dispatch;

fn dispatch_home(name: &str, h: &mut Home) {
    home_dispatch(name, h);
}

/// `$43:$4127`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls home routines `$00:$05B6`; hands off to `$05B6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b43_4127(h: &mut Home) {
    let mut pc: u16 = 0x4127;
    loop {
        match pc {
            0x4127 => {
                h.a = h.rd(0xC822);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x4144;
                    continue;
                }
                pc = 0x412E;
            }
            0x412E => {
                h.a = h.rd(0xC823);
                h.cp(0x70);
                if h.carry {
                    pc = 0x4144;
                    continue;
                }
                pc = 0x4135;
            }
            0x4135 => {
                h.sub(0x70);
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.set_hl(0x1A00);
                h.call_out(0x0010);
                return;
            }
            0x4144 => {
                h.set_de(0x4007);
                h.call_out(0x05B6);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b43_4127" => b43_4127(h),
        _ => return false,
    }
    true
}
