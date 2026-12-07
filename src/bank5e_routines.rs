//! Bank `$5E` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank5e.py` runs each routine against the ROM bytes.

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

/// `$5E:$4005`: the service-menu dispatcher: `$C8EF` selects one of 16 services (bazaar, vault, arena registration, gate list, naming, ...); reads `$DAA4`, `$DD60`, `$DD62`, `$DD66`, `$DD68`, `$FFC3`; writes `$DD60`, `$DD65`, `$DD68`, `$FFC8`; calls `$5E:$413A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5e_4005(h: &mut Home) {
    let mut pc: u16 = 0x4005;
    loop {
        match pc {
            0x4005 => {
                h.a = h.rd(0xDD60);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x400A;
            }
            0x400A => {
                h.set_de(0x4071);
                b5e_413a(h);
                h.a = h.rd(0xDD68);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4021;
                    continue;
                }
                pc = 0x4016;
            }
            0x4016 => {
                h.a = h.rd(0xDAA4);
                h.cp(0x03);
                if h.zero {
                    pc = 0x4021;
                    continue;
                }
                pc = 0x401D;
            }
            0x401D => {
                h.cp(0x04);
                if !h.zero {
                    pc = 0x4031;
                    continue;
                }
                pc = 0x4021;
            }
            0x4021 => {
                h.set_hl(0xFFC3);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xFFC3);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xFFC3);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xFFC3);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4031;
            }
            0x4031 => {
                h.a = h.rd(0xDD66);
                h.wr(0xFFC8, h.a);
                h.a = h.rd(0xDD62);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4041;
                    continue;
                }
                pc = 0x403C;
            }
            0x403C => {
                h.a = 0x00;
                h.wr(0xDD60, h.a);
                pc = 0x4041;
            }
            0x4041 => {
                h.a = h.rd(0xDD68);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4046;
            }
            0x4046 => {
                h.a = h.rd(0xDAA4);
                h.cp(0x03);
                if h.zero {
                    pc = 0x4051;
                    continue;
                }
                pc = 0x404D;
            }
            0x404D => {
                h.cp(0x04);
                if !h.zero {
                    pc = 0x4061;
                    continue;
                }
                pc = 0x4051;
            }
            0x4051 => {
                h.a = h.rd(0xFFC3);
                h.cp(0xD0);
                if h.carry {
                    return;
                }
                pc = 0x4056;
            }
            0x4056 => {
                h.a = 0x04;
                h.wr(0xDD65, h.a);
                h.a = 0x01;
                h.wr(0xDD68, h.a);
                return;
            }
            0x4061 => {
                h.a = h.rd(0xFFC3);
                h.cp(0xC0);
                if h.carry {
                    return;
                }
                pc = 0x4066;
            }
            0x4066 => {
                h.a = 0x00;
                h.wr(0xDD60, h.a);
                h.a = 0x01;
                h.wr(0xDD68, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5E:$40CB`: reads `$DAA4`, `$DB54`, `$DD68`; writes `$D7B4`, `$D7B5`, `$DD60`, `$DD62`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5e_40cb(h: &mut Home) {
    let mut pc: u16 = 0x40CB;
    loop {
        match pc {
            0x40CB => {
                h.a = 0x01;
                h.wr(0xDD62, h.a);
                h.a = h.rd(0xDD68);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x40E8;
                    continue;
                }
                pc = 0x40D6;
            }
            0x40D6 => {
                h.a = h.rd(0xDB54);
                h.cp(0x07);
                if !h.carry {
                    pc = 0x4123;
                    continue;
                }
                pc = 0x40DD;
            }
            0x40DD => {
                let v = h.a;
                h.add(v);
                h.set_hl(0x412C);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                pc = 0x40E8;
            }
            0x40E8 => {
                h.set_hl(0xFFC3);
                h.a = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x60;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xDAA4);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x01;
                h.wr(0xDD60, h.a);
                h.set_hl(0xDD63);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(0x0205);
                h.call_out(0x0010);
                h.set_hl(0xDD62);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                return;
            }
            0x4123 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD60, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDD62, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5E:$413A`: reads `$FFC3`, `$FFC5`, `$FFC7`, `$FFC8`, `$FFC9`, `$FFCA`, `$FFCB`; writes `$FFCB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5e_413a(h: &mut Home) {
    let mut pc: u16 = 0x413A;
    loop {
        match pc {
            0x413A => {
                h.a = h.rd(0xFFCB);
                h.cp(0x28);
                if !h.carry {
                    pc = 0x418A;
                    continue;
                }
                pc = 0x4140;
            }
            0x4140 => {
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
                pc = 0x415D;
            }
            0x415D => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0x80);
                if h.zero {
                    pc = 0x418A;
                    continue;
                }
                pc = 0x4163;
            }
            0x4163 => {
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
                    pc = 0x415D;
                    continue;
                }
                pc = 0x418A;
            }
            0x418A => {
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b5e_4005" => b5e_4005(h),
        "b5e_40cb" => b5e_40cb(h),
        "b5e_413a" => b5e_413a(h),
        _ => return false,
    }
    true
}
