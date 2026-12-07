//! Bank `$50` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank50.py` runs each routine against the ROM bytes.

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

/// `$50:$6766`: reads `$DA18`; writes `$DA12`, `$DA13`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b50_6766(h: &mut Home) {
    h.a = h.l;
    h.wr(0xDA12, h.a);
    h.a = h.h;
    h.wr(0xDA13, h.a);
    h.set_hl(0x1401);
    h.call_out(0x0010);
    h.a = h.rd(0xDA18);
    h.add(0x10);
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b50_6766" => b50_6766(h),
        _ => return false,
    }
    true
}
