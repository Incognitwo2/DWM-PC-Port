//! Bank `$48` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank48.py` runs each routine against the ROM bytes.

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

/// `$48:$40E1`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls home routines `$00:$05B6`; hands off to `$05B6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b48_40e1(h: &mut Home) {
    let mut pc: u16 = 0x40E1;
    loop {
        match pc {
            0x40E1 => {
                h.a = h.rd(0xC822);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x40F2;
                    continue;
                }
                pc = 0x40E8;
            }
            0x40E8 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.set_hl(0x1F00);
                h.call_out(0x0010);
                return;
            }
            0x40F2 => {
                h.a = h.rd(0xC823);
                h.cp(0x6C);
                if h.carry {
                    pc = 0x4108;
                    continue;
                }
                pc = 0x40F9;
            }
            0x40F9 => {
                h.sub(0x6C);
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.set_hl(0x1F00);
                h.call_out(0x0010);
                return;
            }
            0x4108 => {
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
        "b48_40e1" => b48_40e1(h),
        _ => return false,
    }
    true
}
