//! Bank `$05` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank05.py` runs each routine against the ROM bytes.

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

/// `$05:$4005`: the service-menu dispatcher: `$C8EF` selects one of 16 services (bazaar, vault, arena registration, gate list, naming, ...); calls home routines `$00:$0D91`; calls `$05:$406E`; hands off to `$0D91`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b05_4005(h: &mut Home) {
    b05_406e(h);
    h.set_de(0x407F);
    h.call_out(0x0D91);
}

/// `$05:$406E`: reads `$FFC7`, `$FFCA`; writes `$FFCA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b05_406e(h: &mut Home) {
    h.a = h.rd(0xFFC7);
    h.set_hl(0x4152);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(0xFFCA);
    let v = h.rd(h.hl());
    h.or(v);
    h.wr(0xFFCA, h.a);
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b05_4005" => b05_4005(h),
        "b05_406e" => b05_406e(h),
        _ => return false,
    }
    true
}
