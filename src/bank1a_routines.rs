//! Bank `$1A` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank1a.py` runs each routine against the ROM bytes.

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

/// `$1A:$413D`: calls home routines `$00:$05B6`; hands off to `$05B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b1a_413d(h: &mut Home) {
    h.set_de(0x4007);
    h.call_out(0x05B6);
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b1a_413d" => b1a_413d(h),
        _ => return false,
    }
    true
}
