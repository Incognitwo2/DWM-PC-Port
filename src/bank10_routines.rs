//! Bank `$10` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank10.py` runs each routine against the ROM bytes.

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

/// `$10:$4005`: the service-menu dispatcher: `$C8EF` selects one of 16 services (bazaar, vault, arena registration, gate list, naming, ...); calls home routines `$00:$0D91`; calls `$10:$406E`; hands off to `$0D91`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b10_4005(h: &mut Home) {
    b10_406e(h);
    h.set_de(0x407F);
    h.call_out(0x0D91);
}

/// `$10:$400F`: reads `$FFC3`, `$FFC5`, `$FFC7`, `$FFC8`, `$FFC9`, `$FFCA`, `$FFCB`; writes `$FFCB`; calls `$10:$406E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b10_400f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x400F;
    loop {
        match pc {
            0x400F => {
                b10_406e(h);
                h.set_de(0x407F);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(0xFFCB);
                h.cp(0x28);
                if !h.carry {
                    pc = 0x4069;
                    continue;
                }
                pc = 0x401F;
            }
            0x401F => {
                h.a = h.rd(0xFFC7);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.de();
                h.add_hl(v);
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.a = h.rd(0xFFC8);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.de();
                h.add_hl(v);
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.a = h.rd(0xFFCB);
                let v = h.a;
                let v = h.sla(v);
                h.a = v;
                let v = h.a;
                let v = h.sla(v);
                h.a = v;
                h.l = h.a;
                h.h = 0xC0;
                pc = 0x403C;
            }
            0x403C => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0x80);
                if h.zero {
                    pc = 0x4069;
                    continue;
                }
                pc = 0x4042;
            }
            0x4042 => {
                h.b = h.a;
                h.a = h.rd(0xFFC5);
                h.add(h.b);
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.b = h.a;
                h.a = h.rd(0xFFC3);
                h.add(h.b);
                h.add(0x08);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFC9);
                h.b = h.a;
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.add(h.b);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.b = h.a;
                h.a = h.rd(0xFFCA);
                h.xor(h.b);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFCB);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xFFCB, h.a);
                h.cp(0x28);
                if h.carry {
                    pc = 0x403C;
                    continue;
                }
                pc = 0x4069;
            }
            0x4069 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                return;
            }
            _ => return,
        }
    }
}

/// `$10:$406E`: reads `$FFC7`, `$FFCA`; writes `$FFCA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b10_406e(h: &mut Home) {
    h.a = h.rd(0xFFC7);
    h.set_hl(0x417F);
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
        "b10_4005" => b10_4005(h),
        "b10_400f" => b10_400f(h),
        "b10_406e" => b10_406e(h),
        _ => return false,
    }
    true
}
