//! Bank `$44` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank44.py` runs each routine against the ROM bytes.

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

/// `$44:$40CD`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls home routines `$00:$05B6`; hands off to `$05B6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b44_40cd(h: &mut Home) {
    let mut pc: u16 = 0x40CD;
    loop {
        match pc {
            0x40CD => {
                h.a = h.rd(0xC822);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x40DE;
                    continue;
                }
                pc = 0x40D4;
            }
            0x40D4 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.set_hl(0x1B00);
                h.call_out(0x0010);
                return;
            }
            0x40DE => {
                h.a = h.rd(0xC823);
                h.cp(0x62);
                if h.carry {
                    pc = 0x40F4;
                    continue;
                }
                pc = 0x40E5;
            }
            0x40E5 => {
                h.sub(0x62);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.set_hl(0x1B00);
                h.call_out(0x0010);
                return;
            }
            0x40F4 => {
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
        "b44_40cd" => b44_40cd(h),
        _ => return false,
    }
    true
}
