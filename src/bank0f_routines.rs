//! Bank `$0F` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank0f.py` runs each routine against the ROM bytes.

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

/// `$0F:$4007`: reads `$D8D3`, `$D8D4`, `$D8D5`, `$D8D6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0f_4007(h: &mut Home) {
    h.a = h.rd(0xD8D3);
    h.l = h.a;
    h.h = 0x00;
    let v = h.hl();
    h.add_hl(v);
    h.set_de(0x41BA);
    let v = h.de();
    h.add_hl(v);
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.a = h.rd(0xD8D4);
    h.l = h.a;
    h.h = 0x00;
    let v = h.hl();
    h.add_hl(v);
    let v = h.de();
    h.add_hl(v);
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.a = h.rd(0xD8D5);
    h.l = h.a;
    h.a = h.rd(0xD8D6);
    h.h = h.a;
    let v = h.hl();
    h.add_hl(v);
    let v = h.de();
    h.add_hl(v);
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_sub(1));
}

/// `$0F:$402F` (also entered at `$0F:$4075`): reads `$D8D5`, `$D8D6`, `$D8E7`, `$D8E8`, `$FFB7`, `$FFBB`; writes `$D8D5`, `$D8D6`, `$D8E7`, `$D8E8`; calls home routines `$00:$1AAD`; calls `$0F:$4007`, `$0F:$40DA`, `$0F:$40E7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0f_402f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x402F;
    loop {
        match pc {
            0x402F => {
                h.set_hl(0xFFB7);
                h.a = h.rd(h.hl());
                h.and(0xF8);
                h.wr(h.hl(), h.a);
                h.set_hl(0xFFBB);
                h.a = h.rd(h.hl());
                h.and(0xF8);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFBB);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.rd(0xFFB7);
                h.rrca();
                h.rrca();
                h.rrca();
                h.add(h.l);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x98);
                h.h = h.a;
                h.and(0x03);
                h.or(0x98);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD8E7, h.a);
                h.a = h.h;
                h.wr(0xD8E8, h.a);
                h.a = h.rd(0xD8D5);
                h.add(0x01);
                h.wr(0xD8D5, h.a);
                h.a = h.rd(0xD8D6);
                h.adc(0x00);
                h.wr(0xD8D6, h.a);
                b0f_4007(h);
                st.push(h.bc());
                b0f_40e7(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(h.bc());
                h.l = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.rd(h.bc());
                h.h = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                h.a = h.rd(0xD8E7);
                h.add(h.l);
                h.l = h.a;
                h.a = h.rd(0xD8E8);
                h.adc(h.h);
                h.and(0x03);
                h.h = h.a;
                h.a = h.rd(0xD8E8);
                h.and(0xFC);
                h.or(h.h);
                h.h = h.a;
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x40A0;
                    continue;
                }
                pc = 0x4099;
            }
            0x4099 => {
                h.b = h.a;
                pc = 0x409A;
            }
            0x409A => {
                b0f_40da(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x409A;
                    continue;
                }
                pc = 0x40A0;
            }
            0x40A0 => {
                h.a = h.l;
                h.wr(0xD8E7, h.a);
                h.a = h.h;
                h.wr(0xD8E8, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                pc = 0x40A9;
            }
            0x40A9 => {
                h.a = h.rd(h.bc());
                h.set_bc(h.bc().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x40AE;
            }
            0x40AE => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x40D2;
                    continue;
                }
                pc = 0x40B2;
            }
            0x40B2 => {
                h.a = h.rd(0xD8E7);
                h.l = h.a;
                h.a = h.rd(0xD8E8);
                h.h = h.a;
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.and(0x03);
                h.or(0x98);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD8E7, h.a);
                h.a = h.h;
                h.wr(0xD8E8, h.a);
                pc = 0x40A9;
                continue;
            }
            0x40D2 => {
                dispatch_home("vram_store", h);
                b0f_40da(h);
                pc = 0x40A9;
                continue;
            }
            _ => return,
        }
    }
}

/// `$0F:$4075`: reads `$D8E7`, `$D8E8`; writes `$D8E7`, `$D8E8`; calls home routines `$00:$1AAD`; calls `$0F:$40DA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0f_4075(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4075;
    loop {
        match pc {
            0x4075 => {
                h.a = h.rd(h.bc());
                h.l = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.rd(h.bc());
                h.h = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                h.a = h.rd(0xD8E7);
                h.add(h.l);
                h.l = h.a;
                h.a = h.rd(0xD8E8);
                h.adc(h.h);
                h.and(0x03);
                h.h = h.a;
                h.a = h.rd(0xD8E8);
                h.and(0xFC);
                h.or(h.h);
                h.h = h.a;
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x40A0;
                    continue;
                }
                pc = 0x4099;
            }
            0x4099 => {
                h.b = h.a;
                pc = 0x409A;
            }
            0x409A => {
                b0f_40da(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x409A;
                    continue;
                }
                pc = 0x40A0;
            }
            0x40A0 => {
                h.a = h.l;
                h.wr(0xD8E7, h.a);
                h.a = h.h;
                h.wr(0xD8E8, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                pc = 0x40A9;
            }
            0x40A9 => {
                h.a = h.rd(h.bc());
                h.set_bc(h.bc().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x40AE;
            }
            0x40AE => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x40D2;
                    continue;
                }
                pc = 0x40B2;
            }
            0x40B2 => {
                h.a = h.rd(0xD8E7);
                h.l = h.a;
                h.a = h.rd(0xD8E8);
                h.h = h.a;
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.and(0x03);
                h.or(0x98);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD8E7, h.a);
                h.a = h.h;
                h.wr(0xD8E8, h.a);
                pc = 0x40A9;
                continue;
            }
            0x40D2 => {
                dispatch_home("vram_store", h);
                b0f_40da(h);
                pc = 0x40A9;
                continue;
            }
            _ => return,
        }
    }
}

/// `$0F:$40DA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0f_40da(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.l;
    h.and(0xE0);
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.a = h.l;
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.and(0x1F);
    h.l = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.or(h.l);
    h.l = h.a;
}

/// `$0F:$40E7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0f_40e7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x40E7;
    loop {
        match pc {
            0x40E7 => {
                h.a = h.rd(h.bc());
                h.l = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.rd(h.bc());
                h.h = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC3);
                h.h = h.a;
                pc = 0x40F5;
            }
            0x40F5 => {
                st.push(h.hl());
                pc = 0x40F6;
            }
            0x40F6 => {
                h.a = h.rd(h.bc());
                h.set_bc(h.bc().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    pc = 0x410E;
                    continue;
                }
                pc = 0x40FC;
            }
            0x40FC => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x410B;
                    continue;
                }
                pc = 0x4100;
            }
            0x4100 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x40F5;
                continue;
            }
            0x410B => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x40F6;
                continue;
            }
            0x410E => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0F:$4110`: reads `$C81D`, `$D8D5`, `$D8D6`, `$FFB7`, `$FFBB`; writes `$D8D5`, `$D8D6`, `$D8E7`, `$D8E8`, `$FF4F`; calls home routines `$00:$1AA6`; calls `$0F:$4007`, `$0F:$4075`, `$0F:$4171`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0f_4110(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4110;
    loop {
        match pc {
            0x4110 => {
                h.set_hl(0xFFB7);
                h.a = h.rd(h.hl());
                h.and(0xF8);
                h.wr(h.hl(), h.a);
                h.set_hl(0xFFBB);
                h.a = h.rd(h.hl());
                h.and(0xF8);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFBB);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.rd(0xFFB7);
                h.rrca();
                h.rrca();
                h.rrca();
                h.add(h.l);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x98);
                h.h = h.a;
                h.and(0x03);
                h.or(0x98);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD8E7, h.a);
                h.a = h.h;
                h.wr(0xD8E8, h.a);
                h.a = h.rd(0xD8D5);
                h.add(0x01);
                h.wr(0xD8D5, h.a);
                h.a = h.rd(0xD8D6);
                h.adc(0x00);
                h.wr(0xD8D6, h.a);
                b0f_4007(h);
                st.push(h.bc());
                b0f_4171(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x415B;
            }
            0x415B => {
                h.call_out(0x1AA6);
                h.a = 0x01;
                h.wr(0xFF4F, h.a);
                b0f_4075(h);
                h.call_out(0x1AA6);
                h.a = 0x00;
                h.wr(0xFF4F, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0F:$4171`: calls `$0F:$4195`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0f_4171(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4171;
    loop {
        match pc {
            0x4171 => {
                h.a = h.rd(h.bc());
                h.l = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.rd(h.bc());
                h.h = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                pc = 0x4177;
            }
            0x4177 => {
                st.push(h.hl());
                pc = 0x4178;
            }
            0x4178 => {
                h.a = h.rd(h.bc());
                h.set_bc(h.bc().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    pc = 0x4193;
                    continue;
                }
                pc = 0x417E;
            }
            0x417E => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x418D;
                    continue;
                }
                pc = 0x4182;
            }
            0x4182 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x4177;
                continue;
            }
            0x418D => {
                b0f_4195(h);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4178;
                continue;
            }
            0x4193 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0F:$4195`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0f_4195(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4195;
    loop {
        match pc {
            0x4195 => {
                st.push(h.hl());
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC2);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                if h.carry {
                    pc = 0x41B0;
                    continue;
                }
                pc = 0x41A6;
            }
            0x41A6 => {
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0xF0);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                pc = 0x41B6;
                continue;
            }
            0x41B0 => {
                h.and(0x0F);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                pc = 0x41B6;
            }
            0x41B6 => {
                h.or(h.d);
                h.wr(h.hl(), h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b0f_4007" => b0f_4007(h),
        "b0f_402f" => b0f_402f(h),
        "b0f_4075" => b0f_4075(h),
        "b0f_40da" => b0f_40da(h),
        "b0f_40e7" => b0f_40e7(h),
        "b0f_4110" => b0f_4110(h),
        "b0f_4171" => b0f_4171(h),
        "b0f_4195" => b0f_4195(h),
        _ => return false,
    }
    true
}
