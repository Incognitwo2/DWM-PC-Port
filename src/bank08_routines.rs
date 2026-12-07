//! Bank `$08` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank08.py` runs each routine against the ROM bytes.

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

/// `$08:$4015`: reads `$C774`, `$C81C`; calls home routines `$00:$1013`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b08_4015(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4015;
    loop {
        match pc {
            0x4015 => {
                h.a = h.rd(0xC81C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x401A;
            }
            0x401A => {
                h.a = h.rd(0xC774);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4026;
                    continue;
                }
                pc = 0x4021;
            }
            0x4021 => {
                h.set_hl(0xC777);
                pc = 0x4033;
                continue;
            }
            0x4026 => {
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.set_de(0x4069);
                let v = h.de();
                h.add_hl(v);
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x4033;
            }
            0x4033 => {
                h.a = h.rd(h.hl());
                h.and(0x07);
                if h.zero {
                    return;
                }
                pc = 0x4037;
            }
            0x4037 => {
                h.b = h.a;
                h.c = 0x00;
                pc = 0x403A;
            }
            0x403A => {
                st.push(h.bc());
                h.a = 0x00;
                h.wr(0xFF00 + u16::from(h.c), h.a);
                h.a = 0x30;
                h.wr(0xFF00 + u16::from(h.c), h.a);
                h.b = 0x10;
                pc = 0x4043;
            }
            0x4043 => {
                h.e = 0x08;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.a;
                pc = 0x4047;
            }
            0x4047 => {
                let v = h.d;
                h.bit(v, 0);
                h.a = 0x10;
                if !h.zero {
                    pc = 0x404F;
                    continue;
                }
                pc = 0x404D;
            }
            0x404D => {
                h.a = 0x20;
                pc = 0x404F;
            }
            0x404F => {
                h.wr(0xFF00 + u16::from(h.c), h.a);
                h.a = 0x30;
                h.wr(0xFF00 + u16::from(h.c), h.a);
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.dec8(v);
                h.e = v;
                if !h.zero {
                    pc = 0x4047;
                    continue;
                }
                pc = 0x4058;
            }
            0x4058 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4043;
                    continue;
                }
                pc = 0x405B;
            }
            0x405B => {
                h.a = 0x20;
                h.wr(0xFF00 + u16::from(h.c), h.a);
                h.a = 0x30;
                h.wr(0xFF00 + u16::from(h.c), h.a);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if h.zero {
                    return;
                }
                pc = 0x4064;
            }
            0x4064 => {
                dispatch_home("delay_short", h);
                pc = 0x403A;
                continue;
            }
            _ => return,
        }
    }
}

/// `$08:$41E3`: reads `$C0A0`, `$C817`, `$C818`, `$C81C`; writes `$C0A0`, `$C774`, `$C777`; calls home routines `$00:$1013`, `$00:$11BC`; calls `$08:$422C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b08_41e3(h: &mut Home) {
    let mut pc: u16 = 0x41E3;
    loop {
        match pc {
            0x41E3 => {
                h.a = h.rd(0xC81C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x41E8;
            }
            0x41E8 => {
                dispatch_home("clear_c777", h);
                h.a = 0x51;
                h.wr(0xC777, h.a);
                h.a = h.rd(0xC817);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.set_de(0x427E);
                let v = h.de();
                h.add_hl(v);
                h.set_de(0xC778);
                h.set_bc(0xC85B);
                h.a = 0x08;
                h.wr(0xC0A0, h.a);
                pc = 0x4208;
            }
            0x4208 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.wr(h.bc(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.rd(0xC0A0);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC0A0, h.a);
                if !h.zero {
                    pc = 0x4208;
                    continue;
                }
                pc = 0x4216;
            }
            0x4216 => {
                h.a = h.rd(0xC818);
                h.or(0x80);
                h.wr(h.de(), h.a);
                b08_422c(h);
                h.a = 0xFF;
                h.wr(0xC774, h.a);
                h.set_hl(0x0800);
                h.call_out(0x0010);
                dispatch_home("delay_short", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$08:$422C`: reads `$C81C`, `$C85B`, `$C85C`, `$C85D`, `$C85E`, `$C85F`, `$C860`, `$C861` ...; calls `$08:$426A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b08_422c(h: &mut Home) {
    let mut pc: u16 = 0x422C;
    loop {
        match pc {
            0x422C => {
                h.a = h.rd(0xC81C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4231;
            }
            0x4231 => {
                h.a = h.rd(0xC85B);
                h.l = h.a;
                h.a = h.rd(0xC85C);
                h.h = h.a;
                h.set_de(0xC7D7);
                b08_426a(h);
                h.set_de(0xC7DF);
                h.a = h.rd(0xC85D);
                h.l = h.a;
                h.a = h.rd(0xC85E);
                h.h = h.a;
                b08_426a(h);
                h.set_de(0xC7E7);
                h.a = h.rd(0xC85F);
                h.l = h.a;
                h.a = h.rd(0xC860);
                h.h = h.a;
                b08_426a(h);
                h.set_de(0xC7EF);
                h.a = h.rd(0xC861);
                h.l = h.a;
                h.a = h.rd(0xC862);
                h.h = h.a;
                b08_426a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$08:$426A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b08_426a(h: &mut Home) {
    let mut pc: u16 = 0x426A;
    loop {
        match pc {
            0x426A => {
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x7E);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x44);
                h.h = h.a;
                h.c = 0x08;
                pc = 0x4277;
            }
            0x4277 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x4277;
                    continue;
                }
                pc = 0x427D;
            }
            0x427D => {
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b08_4015" => b08_4015(h),
        "b08_41e3" => b08_41e3(h),
        "b08_422c" => b08_422c(h),
        "b08_426a" => b08_426a(h),
        _ => return false,
    }
    true
}
