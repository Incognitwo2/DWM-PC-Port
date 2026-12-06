//! Bank `$0A` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank0a.py` runs each routine against the ROM bytes.

#![allow(clippy::self_assignment, clippy::almost_swapped, dead_code)]

use crate::home_cpu::Home;
use crate::home_routines::dispatch as home_dispatch;

fn dispatch_home(name: &str, h: &mut Home) {
    home_dispatch(name, h);
}

/// `$0A:$4003`: reads `$C8EF`, `$C905`; dispatches through `rst $00` jump tables of 16, 5, 5, 5 entries; calls `$0A:$4027`, `$0A:$443B`, `$0A:$448A`, `$0A:$44B6`, `$0A:$450E`, `$0A:$4516`, `$0A:$4BD1`, `$0A:$4C3C` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4003(h: &mut Home) {
    let mut pc: u16 = 0x4003;
    loop {
        match pc {
            0x4003 => {
                h.a = h.rd(0xC8EF);
                h.set_hl(0x4007);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x442D => {
                h.a = h.rd(0xC905);
                h.set_hl(0x4431);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x4BC3 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x4BC7);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x6095 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x6099);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x4027 => {
                b0a_4027(h);
                return;
            }
            0x443B => {
                b0a_443b(h);
                return;
            }
            0x448A => {
                b0a_448a(h);
                return;
            }
            0x44B6 => {
                b0a_44b6(h);
                return;
            }
            0x450E => {
                b0a_450e(h);
                return;
            }
            0x4516 => {
                b0a_4516(h);
                return;
            }
            0x4BD1 => {
                b0a_4bd1(h);
                return;
            }
            0x4C3C => {
                b0a_4c3c(h);
                return;
            }
            0x4C81 => {
                b0a_4c81(h);
                return;
            }
            0x4CD3 => {
                b0a_4cd3(h);
                return;
            }
            0x4CE2 => {
                b0a_4ce2(h);
                return;
            }
            0x60A3 => {
                b0a_60a3(h);
                return;
            }
            0x60EE => {
                b0a_60ee(h);
                return;
            }
            0x6138 => {
                b0a_6138(h);
                return;
            }
            0x618E => {
                b0a_618e(h);
                return;
            }
            0x6198 => {
                b0a_6198(h);
                return;
            }
            0x6966 => {
                b0a_6966(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4027`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4027(_h: &mut Home) {}

/// `$0A:$4028`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4028(h: &mut Home) {
    h.a = h.rd(h.hl());
    h.add(0x04);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.adc(0x00);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_sub(1));
    h.a = h.rd(h.hl());
    h.and(0xF8);
    h.wr(h.hl(), h.a);
}

/// `$0A:$4035`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4035(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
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
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
}

/// `$0A:$4044`: reads `$C909`, `$C90A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4044(h: &mut Home) {
    h.a = h.rd(0xC909);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC90A);
    h.adc(h.h);
    h.and(0x03);
    h.h = h.a;
    h.a = h.rd(0xC90A);
    h.and(0xFC);
    h.or(h.h);
    h.h = h.a;
}

/// `$0A:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4058(h: &mut Home) {
    h.a = h.l;
    h.add(0x00);
    h.l = h.a;
    h.a = h.h;
    h.adc(0xC5);
    h.h = h.a;
}

/// `$0A:$4061`: calls `$0A:$4035`, `$0A:$4044`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4061(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4061;
    loop {
        match pc {
            0x4061 => {
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                b0a_4044(h);
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x4076;
                    continue;
                }
                pc = 0x406F;
            }
            0x406F => {
                h.b = h.a;
                pc = 0x4070;
            }
            0x4070 => {
                b0a_4035(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4070;
                    continue;
                }
                pc = 0x4076;
            }
            0x4076 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$40B4`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$0A:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_40b4(h: &mut Home) {
    let mut pc: u16 = 0x40B4;
    loop {
        match pc {
            0x40B4 => {
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                b0a_4058(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                pc = 0x40C3;
            }
            0x40C3 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x40C8;
            }
            0x40C8 => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x40E2;
                    continue;
                }
                pc = 0x40CC;
            }
            0x40CC => {
                h.a = h.rd(0xFFD5);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.h = h.a;
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                pc = 0x40C3;
                continue;
            }
            0x40E2 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x40C3;
                continue;
            }
            _ => return,
        }
    }
}

/// `$0A:$40E5`: reads `$C909`, `$C90A`; calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_40e5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x40E5;
    loop {
        match pc {
            0x40E5 => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                h.set_de(0xC500);
                h.c = 0x12;
                pc = 0x40F2;
            }
            0x40F2 => {
                h.b = 0x20;
                st.push(h.hl());
                pc = 0x40F5;
            }
            0x40F5 => {
                h.a = h.rd(h.de());
                dispatch_home("vram_store", h);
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
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x40F5;
                    continue;
                }
                pc = 0x4109;
            }
            0x4109 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.bc());
                h.set_bc(0x0020);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.h;
                h.and(0x03);
                h.or(0x98);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x40F2;
                    continue;
                }
                pc = 0x4119;
            }
            0x4119 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$411A`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_411a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xC827);
    h.c = h.a;
    h.a = h.rd(0xC828);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.rd(0xC829);
    h.c = h.a;
    h.a = h.rd(0xC82A);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
}

/// `$0A:$4153`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$0C80`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4153(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.set_hl(0xC180);
    h.call_out(0x0C80);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.rd(0xC827);
    h.c = h.a;
    h.a = h.rd(0xC828);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.rd(0xC829);
    h.c = h.a;
    h.a = h.rd(0xC82A);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_de(0x0401);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
}

/// `$0A:$41EF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_41ef(h: &mut Home) {
    let mut pc: u16 = 0x41EF;
    loop {
        match pc {
            0x41EF => {
                h.set_hl(0xC500);
                h.set_de(0xC300);
                h.set_bc(0x0200);
                pc = 0x41F8;
            }
            0x41F8 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x41F8;
                    continue;
                }
                pc = 0x4200;
            }
            0x4200 => {
                h.set_de(0xC1C0);
                h.c = 0x02;
                pc = 0x4205;
            }
            0x4205 => {
                h.b = 0x14;
                pc = 0x4207;
            }
            0x4207 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4207;
                    continue;
                }
                pc = 0x420D;
            }
            0x420D => {
                h.a = h.e;
                h.add(0x0C);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.l;
                h.add(0x0C);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x4205;
                    continue;
                }
                pc = 0x4220;
            }
            0x4220 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4241` (also entered at `$0A:$42CA`): reads `$C825`, `$C846`, `$C847`, `$C8E1`; writes `$C8E1`, `$C90C`; calls home routines `$00:$1DFB`; calls `$0A:$4328`, `$0A:$4387`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4241(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4241;
    loop {
        match pc {
            0x4241 => {
                h.a = h.c;
                h.wr(0xC8E1, h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42A8;
                    continue;
                }
                pc = 0x424E;
            }
            0x424E => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x426E;
                    continue;
                }
                pc = 0x4255;
            }
            0x4255 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.de());
                st.push(h.bc());
                h.a = h.b;
                h.b = h.c;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.call_out(0x1DFB);
                h.a = h.b;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.c = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(h.c);
                if h.carry {
                    pc = 0x428C;
                    continue;
                }
                pc = 0x426A;
            }
            0x426A => {
                h.a = h.c;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x428C;
                continue;
            }
            0x426E => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x42A8;
                    continue;
                }
                pc = 0x4275;
            }
            0x4275 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.de());
                st.push(h.bc());
                h.a = h.b;
                h.b = h.c;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.call_out(0x1DFB);
                h.a = h.b;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.c = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(h.c);
                if h.carry {
                    pc = 0x428C;
                    continue;
                }
                pc = 0x428A;
            }
            0x428A => {
                h.a = 0x00;
                pc = 0x428C;
            }
            0x428C => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                h.cp(h.c);
                if !h.zero {
                    pc = 0x42EB;
                    continue;
                }
                pc = 0x4291;
            }
            0x4291 => {
                h.a = h.rd(0xC8E1);
                h.c = h.a;
                st.push(h.de());
                st.push(h.bc());
                h.a = h.b;
                h.b = h.c;
                h.call_out(0x1DFB);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x42EB;
                    continue;
                }
                pc = 0x42A1;
            }
            0x42A1 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    pc = 0x42EB;
                    continue;
                }
                pc = 0x42A5;
            }
            0x42A5 => {
                h.wr(h.hl(), h.a);
                pc = 0x42EB;
                continue;
            }
            0x42A8 => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b0a_4387(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                st.push(h.de());
                st.push(h.bc());
                h.a = h.b;
                h.b = h.c;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.call_out(0x1DFB);
                h.wr(0xC8E1, h.a);
                h.a = h.b;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.c = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.cp(h.c);
                if !h.zero {
                    pc = 0x42CA;
                    continue;
                }
                pc = 0x42C5;
            }
            0x42C5 => {
                h.a = h.rd(0xC8E1);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.b = h.a;
                pc = 0x42CA;
            }
            0x42CA => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x42DC;
                    continue;
                }
                pc = 0x42D3;
            }
            0x42D3 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x42EA;
                    continue;
                }
                pc = 0x42D8;
            }
            0x42D8 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x42EA;
                continue;
            }
            0x42DC => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x42F3;
                    continue;
                }
                pc = 0x42E3;
            }
            0x42E3 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x42EA;
                    continue;
                }
                pc = 0x42E8;
            }
            0x42E8 => {
                h.a = 0x00;
                pc = 0x42EA;
            }
            0x42EA => {
                h.wr(h.hl(), h.a);
                pc = 0x42EB;
            }
            0x42EB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90C, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x42F3;
            }
            0x42F3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x42FC;
                    continue;
                }
                pc = 0x42FA;
            }
            0x42FA => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x42FC;
            }
            0x42FC => {
                h.a = h.rd(h.hl());
                b0a_4328(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$42CA`: reads `$C846`, `$C847`; writes `$C90C`; calls `$0A:$4328`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_42ca(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x42CA;
    loop {
        match pc {
            0x42CA => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x42DC;
                    continue;
                }
                pc = 0x42D3;
            }
            0x42D3 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x42EA;
                    continue;
                }
                pc = 0x42D8;
            }
            0x42D8 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x42EA;
                continue;
            }
            0x42DC => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x42F3;
                    continue;
                }
                pc = 0x42E3;
            }
            0x42E3 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x42EA;
                    continue;
                }
                pc = 0x42E8;
            }
            0x42E8 => {
                h.a = 0x00;
                pc = 0x42EA;
            }
            0x42EA => {
                h.wr(h.hl(), h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC90C, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x42F3;
            }
            0x42F3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x42FC;
                    continue;
                }
                pc = 0x42FA;
            }
            0x42FA => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x42FC;
            }
            0x42FC => {
                h.a = h.rd(h.hl());
                b0a_4328(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4323`: writes `$C90C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4323(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC90C, h.a);
}

/// `$0A:$4328`: reads `$C90C`, `$FFD5`, `$FFD6`; writes `$C90C`, `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$0A:$4061`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4328(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4328;
    loop {
        match pc {
            0x4328 => {
                h.c = h.a;
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x433D;
                    continue;
                }
                pc = 0x432D;
            }
            0x432D => {
                h.a = h.rd(0xC90C);
                h.and(0x0F);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xC90C);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC90C, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.a = h.c;
                if !h.zero {
                    return;
                }
                pc = 0x433D;
            }
            0x433D => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x4340;
            }
            0x4340 => {
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.and(h.l);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x434A;
            }
            0x434A => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b0a_4061(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x4370;
                    continue;
                }
                pc = 0x435F;
            }
            0x435F => {
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4370;
                    continue;
                }
                pc = 0x4365;
            }
            0x4365 => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x4370;
                    continue;
                }
                pc = 0x436E;
            }
            0x436E => {
                h.a = 0xE8;
                pc = 0x4370;
            }
            0x4370 => {
                dispatch_home("vram_store", h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFFD5);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.h = h.a;
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                pc = 0x4340;
                continue;
            }
            _ => return,
        }
    }
}

/// `$0A:$4387`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$0A:$4061`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4387(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4387;
    loop {
        match pc {
            0x4387 => {
                h.a = h.b;
                h.cp(h.c);
                if !h.carry {
                    return;
                }
                pc = 0x438A;
            }
            0x438A => {
                h.set_hl(h.hl().wrapping_add(1));
                h.c = h.rd(h.hl());
                h.set_de(h.de().wrapping_sub(1));
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.and(h.l);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4398;
            }
            0x4398 => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b0a_4061(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.add(0xF1);
                dispatch_home("vram_store", h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFFD5);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.h = h.a;
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$43C0` (also entered at `$0A:$43E2`): reads `$C90C`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$0A:$4061`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_43c0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43C0;
    loop {
        match pc {
            0x43C0 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.h = h.a;
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.b;
                h.cp(h.c);
                h.a = 0xEE;
                if !h.carry {
                    pc = 0x43D9;
                    continue;
                }
                pc = 0x43D7;
            }
            0x43D7 => {
                h.a = 0xE7;
                pc = 0x43D9;
            }
            0x43D9 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.carry {
                    pc = 0x43E1;
                    continue;
                }
                pc = 0x43DD;
            }
            0x43DD => {
                h.a = h.rd(h.bc());
                h.add(0xF1);
                h.wr(h.hl(), h.a);
                pc = 0x43E1;
            }
            0x43E1 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.c = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b0a_4061(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x440D;
                    continue;
                }
                pc = 0x4402;
            }
            0x4402 => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x440D;
                    continue;
                }
                pc = 0x440B;
            }
            0x440B => {
                h.a = 0xE8;
                pc = 0x440D;
            }
            0x440D => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFFD5);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.h = h.a;
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$43E2`: reads `$C90C`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$0A:$4061`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_43e2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43E2;
    loop {
        match pc {
            0x43E2 => {
                h.c = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b0a_4061(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x440D;
                    continue;
                }
                pc = 0x4402;
            }
            0x4402 => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x440D;
                    continue;
                }
                pc = 0x440B;
            }
            0x440B => {
                h.a = 0xE8;
                pc = 0x440D;
            }
            0x440D => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFFD5);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.h = h.a;
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$441F`: reads `$C8F0`, `$C8F1`; calls home routines `$00:$0AD9`; hands off to `$0AD9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_441f(h: &mut Home) {
    h.a = h.rd(0xC8F0);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC8F1);
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x0AD9);
}

/// `$0A:$443B`: reads `$FFB7`, `$FFBB`; writes `$C909`, `$C90A`, `$FFD4`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$0A:$4028`, `$0A:$41EF`, `$0A:$4323`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_443b(h: &mut Home) {
    h.set_hl(0xFFB7);
    b0a_4028(h);
    h.set_hl(0xFFBB);
    b0a_4028(h);
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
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
    h.wr(0xC909, h.a);
    h.a = h.h;
    h.wr(0xC90A, h.a);
    b0a_41ef(h);
    h.set_de(0x2E11);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b0a_4323(h);
    h.a = 0x78;
    h.wr(0xFFD4, h.a);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$448A`: calls home routines `$00:$1B2C`; calls `$0A:$40E5`, `$0A:$41EF`, `$0A:$449D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_448a(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.a = 0x5C;
    h.call_out(0x1B2C);
    b0a_41ef(h);
    b0a_449d(h);
    b0a_40e5(h);
}

/// `$0A:$449D`: reads `$C8DA`; calls `$0A:$40B4`, `$0A:$4323`, `$0A:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_449d(h: &mut Home) {
    h.set_de(0x6F3C);
    b0a_40b4(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x4508);
    h.a = h.rd(0xC8DA);
    b0a_43e2(h);
}

/// `$0A:$44B6`: reads `$C846`; writes `$C906`, `$C907`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$0A:$42CA`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_44b6(h: &mut Home) {
    let mut pc: u16 = 0x44B6;
    loop {
        match pc {
            0x44B6 => {
                h.set_de(0x4508);
                h.set_hl(0xC8DA);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x44D2;
                    continue;
                }
                pc = 0x44C8;
            }
            0x44C8 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4507;
                continue;
            }
            0x44D2 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4507;
                    continue;
                }
                pc = 0x44D9;
            }
            0x44D9 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.wr(0xC907, h.a);
                h.set_hl(0xC8DB);
                h.set_bc(0x0007);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                pc = 0x4507;
                continue;
            }
            0x4507 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$450E`: reads `$C907`; dispatches through `rst $00` jump tables of 2 entries; calls `$0A:$4516`, `$0A:$4538`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_450e(h: &mut Home) {
    let mut pc: u16 = 0x450E;
    loop {
        match pc {
            0x450E => {
                h.a = h.rd(0xC907);
                h.set_hl(0x4512);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x4516 => {
                b0a_4516(h);
                return;
            }
            0x4538 => {
                b0a_4538(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4516`: writes `$C8EC`, `$C905`, `$FFD3`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4516(h: &mut Home) {
    b0a_41ef(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_40e5(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
    h.a = 0x80;
    h.wr(0xFFD3, h.a);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
    h.set_hl(0x0103);
    h.call_out(0x0010);
}

/// `$0A:$4538`: reads `$C825`, `$C8EB`, `$C8EC`, `$C8F7`, `$C8F8`, `$C905`, `$C906`, `$CAC0` ...; writes `$C8EB`, `$C8EC`, `$C905`, `$C96C`, `$C96D`, `$C96E`, `$C96F`, `$C970` ...; dispatches through `rst $00` jump tables of 17 entries; calls home routines `$00:$1688`, `$00:$2128`, `$00:$223B`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$441F`, `$0A:$455E`, `$0A:$45D2`, `$0A:$479D`, `$0A:$482B`, `$0A:$4836` ...; hands off to `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4538(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4538;
    loop {
        match pc {
            0x4538 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x453C);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x4A10 => {
                h.set_de(0x2E07);
                b0a_40b4(h);
                b0a_40e5(h);
                h.set_hl(0x0008);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.add(0x10);
                h.wr(0xD7CA, h.a);
                h.a = 0x01;
                h.wr(0xD7CB, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.set_de(0xD665);
                b0a_57b0(h);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x00);
                h.a = h.rd(0xC8F7);
                h.c = h.a;
                h.a = h.rd(0xC8F8);
                h.b = h.a;
                h.a = h.c;
                h.wr(0xDA12, h.a);
                h.a = h.b;
                h.wr(0xDA13, h.a);
                h.a = 0x15;
                h.wr(0xDA14, h.a);
                h.set_hl(0x1402);
                h.call_out(0x0010);
                h.a = h.rd(0xD670);
                h.xor(0x01);
                h.wr(0xD705, h.a);
                h.a = 0x15;
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.add(0x10);
                h.wr(0xD7CC, h.a);
                h.a = 0x01;
                h.wr(0xD7CD, h.a);
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0x0104);
                h.call_out(0x0010);
                h.set_hl(0x1600);
                h.call_out(0x0010);
                h.a = h.rd(0xC8EB);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                h.a = h.rd(0xC905);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.a = h.rd(0xD8D7);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.a = h.rd(0xC8EC);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
                h.a = h.rd(0xD951);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xD951, h.a);
                dispatch_home("save_game", h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xD951, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC8EC, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xD8D7, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC905, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC8EB, h.a);
                return;
            }
            0x4AD3 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4AD8;
            }
            0x4AD8 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.a = 0x08;
                h.wr(0xC96D, h.a);
                h.a = 0x00;
                h.wr(0xC96E, h.a);
                h.set_hl(0x0048);
                h.a = h.l;
                h.wr(0xC96F, h.a);
                h.a = h.h;
                h.wr(0xC970, h.a);
                h.set_hl(0x0048);
                h.a = h.l;
                h.wr(0xC971, h.a);
                h.a = h.h;
                h.wr(0xC972, h.a);
                h.a = 0x01;
                h.wr(0xC96C, h.a);
                h.a = 0x04;
                h.wr(0xD951, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.a = 0x03;
                h.call_out(0x1688);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x455E => {
                b0a_455e(h);
                return;
            }
            0x45D2 => {
                b0a_45d2(h);
                return;
            }
            0x479D => {
                b0a_479d(h);
                return;
            }
            0x482B => {
                b0a_482b(h);
                return;
            }
            0x4836 => {
                b0a_4836(h);
                return;
            }
            0x487D => {
                b0a_487d(h);
                return;
            }
            0x491A => {
                b0a_491a(h);
                return;
            }
            0x4925 => {
                b0a_4925(h);
                return;
            }
            0x4949 => {
                b0a_4949(h);
                return;
            }
            0x498E => {
                b0a_498e(h);
                return;
            }
            0x49AB => {
                b0a_49ab(h);
                return;
            }
            0x49CF => {
                b0a_49cf(h);
                return;
            }
            0x4B1B => {
                b0a_4b1b(h);
                return;
            }
            0x4B46 => {
                b0a_4b46(h);
                return;
            }
            0x4B81 => {
                b0a_4b81(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$455E`: calls `$0A:$441F`, `$0A:$4572`, `$0A:$459C`, `$0A:$4BA2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_455e(h: &mut Home) {
    b0a_4572(h);
    b0a_459c(h);
    b0a_4ba2(h);
    h.set_hl(0x0002);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$4572`: writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4572(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4572;
    loop {
        match pc {
            0x4572 => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4579;
            }
            0x4579 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x458B;
                    continue;
                }
                pc = 0x457E;
            }
            0x457E => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x458B;
                    continue;
                }
                pc = 0x458A;
            }
            0x458A => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x458B;
            }
            0x458B => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4579;
                    continue;
                }
                pc = 0x4597;
            }
            0x4597 => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$459C`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_459c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x459C;
    loop {
        match pc {
            0x459C => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x45B1;
            }
            0x45B1 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x45C4;
                    continue;
                }
                pc = 0x45B6;
            }
            0x45B6 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x45C4;
                    continue;
                }
                pc = 0x45C2;
            }
            0x45C2 => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x45C4;
            }
            0x45C4 => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x45B1;
                    continue;
                }
                pc = 0x45D1;
            }
            0x45D1 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$45D2`: reads `$C825`; calls `$0A:$45E5`, `$0A:$4610`, `$0A:$46C9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_45d2(h: &mut Home) {
    let mut pc: u16 = 0x45D2;
    loop {
        match pc {
            0x45D2 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x45D7;
            }
            0x45D7 => {
                b0a_46c9(h);
                b0a_4610(h);
                b0a_45e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$45E5`: reads `$C8E9`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$449D`, `$0A:$474B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_45e5(h: &mut Home) {
    b0a_41ef(h);
    b0a_449d(h);
    h.set_de(0x7731);
    b0a_40b4(h);
    b0a_474b(h);
    h.set_de(0x7409);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x481F);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b0a_43c0(h);
    b0a_40e5(h);
}

/// `$0A:$4610` (also entered at `$0A:$462A`): reads `$C8E3`; writes `$C822`, `$C823`; calls home routines `$00:$1577`, `$00:$1AB9`, `$00:$223B`; calls `$0A:$411A`, `$0A:$4153`, `$0A:$462A`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4610(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4610;
    loop {
        match pc {
            0x4610 => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x8800);
                b0a_462a(h);
                b0a_462a(h);
                b0a_462a(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4657;
                    continue;
                }
                pc = 0x4631;
            }
            0x4631 => {
                st.push(h.de());
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4671;
                    continue;
                }
                pc = 0x463D;
            }
            0x463D => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_4153(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x4657 => {
                h.b = 0x20;
                pc = 0x4659;
            }
            0x4659 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4659;
                    continue;
                }
                pc = 0x4665;
            }
            0x4665 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x4671 => {
                h.a = 0x0E;
                h.wr(0xC823, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.set_de(0x0401);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_411a(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x30);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.set_hl(0xCACB);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.add(v);
                h.set_hl(0x46B5);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.call_out(0x1577);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$462A`: writes `$C822`, `$C823`; calls home routines `$00:$1577`, `$00:$1AB9`, `$00:$223B`; calls `$0A:$411A`, `$0A:$4153`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_462a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x462A;
    loop {
        match pc {
            0x462A => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4657;
                    continue;
                }
                pc = 0x4631;
            }
            0x4631 => {
                st.push(h.de());
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4671;
                    continue;
                }
                pc = 0x463D;
            }
            0x463D => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_4153(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x4657 => {
                h.b = 0x20;
                pc = 0x4659;
            }
            0x4659 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4659;
                    continue;
                }
                pc = 0x4665;
            }
            0x4665 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x4671 => {
                h.a = 0x0E;
                h.wr(0xC823, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.set_de(0x0401);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_411a(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x30);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.set_hl(0xCACB);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.add(v);
                h.set_hl(0x46B5);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.call_out(0x1577);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$46C9`: reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8E2`, `$C8E3`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$223B`; calls `$0A:$4153`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_46c9(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.set_hl(0xC0D8);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0xCAC2);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x9780);
    b0a_4153(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCACC);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.set_hl(0x97C0);
    h.and(0x01);
    h.add(0xA7);
    h.wr(0xC180, h.a);
    h.a = 0xF0;
    h.wr(0xC181, h.a);
    h.a = h.rd(0xC827);
    h.c = h.a;
    h.a = h.rd(0xC828);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.rd(0xC829);
    h.c = h.a;
    h.a = h.rd(0xC82A);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_de(0x0101);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
}

/// `$0A:$474B`: reads `$C8E2`, `$C8E3`; calls home routines `$00:$223B`; calls `$0A:$4058`, `$0A:$6027`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_474b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x474B;
    loop {
        match pc {
            0x474B => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x0161);
                b0a_4058(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                b0a_6027(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x4793;
                    continue;
                }
                pc = 0x4789;
            }
            0x4789 => {
                h.set_hl(0x0169);
                b0a_4058(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                return;
            }
            0x4793 => {
                h.set_hl(0x0169);
                b0a_4058(h);
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$479D`: reads `$C825`, `$C846`, `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8DC`, `$C905`, `$CAC0`; calls home routines `$00:$1B2C`; calls `$0A:$40E5`, `$0A:$4241`, `$0A:$441F`, `$0A:$45E5`, `$0A:$4610`, `$0A:$46C9`, `$0A:$474B`, `$0A:$4BA2`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_479d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x479D;
    loop {
        match pc {
            0x479D => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x47A2;
            }
            0x47A2 => {
                h.set_de(0x481F);
                h.set_hl(0xC8E2);
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b0a_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E2);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x47C6;
                    continue;
                }
                pc = 0x47BD;
            }
            0x47BD => {
                b0a_46c9(h);
                b0a_474b(h);
                b0a_40e5(h);
                pc = 0x47C6;
            }
            0x47C6 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x47D9;
                    continue;
                }
                pc = 0x47CD;
            }
            0x47CD => {
                b0a_46c9(h);
                b0a_4610(h);
                b0a_474b(h);
                b0a_45e5(h);
                pc = 0x47D9;
            }
            0x47D9 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x47F0;
                    continue;
                }
                pc = 0x47E0;
            }
            0x47E0 => {
                b0a_4ba2(h);
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x481E;
                continue;
            }
            0x47F0 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x481E;
                    continue;
                }
                pc = 0x47F8;
            }
            0x47F8 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x481E;
            }
            0x481E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$482B`: calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_482b(h: &mut Home) {
    h.set_hl(0x0005);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$4836`: reads `$C825`; calls `$0A:$4843`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4836(h: &mut Home) {
    let mut pc: u16 = 0x4836;
    loop {
        match pc {
            0x4836 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x483B;
            }
            0x483B => {
                b0a_4843(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4843`: reads `$C8DC`, `$C8E9`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$43E2`, `$0A:$449D`, `$0A:$474B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4843(h: &mut Home) {
    b0a_41ef(h);
    b0a_449d(h);
    h.set_de(0x7731);
    b0a_40b4(h);
    b0a_474b(h);
    h.set_de(0x7409);
    b0a_40b4(h);
    h.set_de(0x481F);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b0a_43c0(h);
    h.set_de(0x7463);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x4914);
    h.a = h.rd(0xC8DC);
    b0a_43e2(h);
    b0a_40e5(h);
}

/// `$0A:$487D`: reads `$C846`, `$C8DC`, `$CA8D`, `$CA8E`, `$CAC0`; writes `$C8DD`, `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`, `$00:$223B`; calls `$0A:$42CA`, `$0A:$441F`, `$0A:$45E5`, `$0A:$4BA2`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_487d(h: &mut Home) {
    let mut pc: u16 = 0x487D;
    loop {
        match pc {
            0x487D => {
                h.set_de(0x4914);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x48AD;
                    continue;
                }
                pc = 0x488F;
            }
            0x488F => {
                b0a_45e5(h);
                b0a_4ba2(h);
                h.set_hl(0x0002);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x4913;
                continue;
            }
            0x48AD => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4913;
                    continue;
                }
                pc = 0x48B5;
            }
            0x48B5 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x48CF;
                    continue;
                }
                pc = 0x48C1;
            }
            0x48C1 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x0E;
                h.wr(0xC906, h.a);
                pc = 0x4913;
                continue;
            }
            0x48CF => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x0A);
                if !h.carry {
                    pc = 0x48EA;
                    continue;
                }
                pc = 0x48DD;
            }
            0x48DD => {
                h.set_hl(0x0003);
                b0a_441f(h);
                h.a = 0x10;
                h.wr(0xC906, h.a);
                pc = 0x4913;
                continue;
            }
            0x48EA => {
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x490B;
                    continue;
                }
                pc = 0x48F1;
            }
            0x48F1 => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x490B;
                    continue;
                }
                pc = 0x48F5;
            }
            0x48F5 => {
                h.a = h.rd(0xCA8E);
                h.set_hl(0xCAC0);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x490B;
                    continue;
                }
                pc = 0x48FE;
            }
            0x48FE => {
                h.set_hl(0x0004);
                b0a_441f(h);
                h.a = 0x10;
                h.wr(0xC906, h.a);
                pc = 0x4913;
                continue;
            }
            0x490B => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                pc = 0x4913;
            }
            0x4913 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$491A`: calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_491a(h: &mut Home) {
    h.set_hl(0x0006);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$4925`: reads `$C825`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$4323`, `$0A:$43E2`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4925(h: &mut Home) {
    let mut pc: u16 = 0x4925;
    loop {
        match pc {
            0x4925 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x492A;
            }
            0x492A => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x6F3C);
                b0a_40b4(h);
                b0a_4323(h);
                h.set_de(0x4988);
                h.a = h.rd(0xC8DE);
                b0a_43e2(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4949`: reads `$C846`, `$C8DE`; writes `$C8DF`, `$C905`; calls home routines `$00:$1B2C`; calls `$0A:$42CA`, `$0A:$441F`, `$0A:$4BA2`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4949(h: &mut Home) {
    let mut pc: u16 = 0x4949;
    loop {
        match pc {
            0x4949 => {
                h.set_de(0x4988);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x496B;
                    continue;
                }
                pc = 0x495B;
            }
            0x495B => {
                b0a_4ba2(h);
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x4987;
                continue;
            }
            0x496B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4987;
                    continue;
                }
                pc = 0x4973;
            }
            0x4973 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x495B;
                    continue;
                }
                pc = 0x497F;
            }
            0x497F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4987;
            }
            0x4987 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$498E`: calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$441F`, `$0A:$4B9E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_498e(h: &mut Home) {
    h.set_de(0x748D);
    b0a_40b4(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_4b9e(h);
    b0a_40e5(h);
    h.set_hl(0x0007);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$49AB`: reads `$C825`, `$C8DF`; calls home routines `$00:$1B2C`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$4323`, `$0A:$43E2`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_49ab(h: &mut Home) {
    let mut pc: u16 = 0x49AB;
    loop {
        match pc {
            0x49AB => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x49B0;
            }
            0x49B0 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x6F3C);
                b0a_40b4(h);
                b0a_4323(h);
                h.set_de(0x4A0A);
                h.a = h.rd(0xC8DF);
                b0a_43e2(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$49CF`: reads `$C846`, `$C8DF`; writes `$C905`; calls home routines `$00:$1B2C`; calls `$0A:$42CA`, `$0A:$441F`, `$0A:$4BA2`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_49cf(h: &mut Home) {
    let mut pc: u16 = 0x49CF;
    loop {
        match pc {
            0x49CF => {
                h.set_de(0x4A0A);
                h.set_hl(0xC8DF);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x49F1;
                    continue;
                }
                pc = 0x49E1;
            }
            0x49E1 => {
                b0a_4ba2(h);
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x4A09;
                continue;
            }
            0x49F1 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4A09;
                    continue;
                }
                pc = 0x49F9;
            }
            0x49F9 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DF);
                h.cp(0x81);
                if h.zero {
                    pc = 0x49E1;
                    continue;
                }
                pc = 0x4A05;
            }
            0x4A05 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4A09;
            }
            0x4A09 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4B1B`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4b1b(h: &mut Home) {
    h.set_hl(0xC0D8);
    h.a = h.l;
    h.wr(0xC930, h.a);
    h.a = h.h;
    h.wr(0xC931, h.a);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.a = h.a;
    h.wr(0xC932, h.a);
    h.a = h.rd(0xC8E9);
    h.wr(0xC933, h.a);
    h.set_hl(0x0702);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$0A:$4B46`: reads `$C8E2`, `$C934`; writes `$C8E2`, `$C8E3`, `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$0A:$441F`, `$0A:$4610`, `$0A:$46C9`, `$0A:$4843`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4b46(h: &mut Home) {
    h.a = h.rd(0xC8E2);
    h.and(0x80);
    h.b = h.a;
    h.a = h.rd(0xC934);
    h.and(0x03);
    h.or(h.b);
    h.wr(0xC8E2, h.a);
    h.a = h.rd(0xC934);
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.wr(0xC8E3, h.a);
    h.set_de(0x2E11);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b0a_46c9(h);
    b0a_4610(h);
    h.set_hl(0x0005);
    b0a_441f(h);
    b0a_4843(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
    h.a = 0x05;
    h.wr(0xC906, h.a);
}

/// `$0A:$4B81`: reads `$C825`; writes `$C906`; calls `$0A:$441F`, `$0A:$4572`, `$0A:$459C`, `$0A:$45E5`, `$0A:$4BA2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4b81(h: &mut Home) {
    let mut pc: u16 = 0x4B81;
    loop {
        match pc {
            0x4B81 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4B86;
            }
            0x4B86 => {
                b0a_4572(h);
                b0a_459c(h);
                b0a_4ba2(h);
                h.set_hl(0x0002);
                b0a_441f(h);
                b0a_45e5(h);
                h.a = 0x01;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4B9E`: calls `$0A:$5E1E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4b9e(h: &mut Home) {
    b0a_5e1e(h);
}

/// `$0A:$4BA2`: reads `$C8F7`, `$C8F8`, `$DA18`; writes `$DA12`, `$DA13`; calls home routines `$00:$097A`; hands off to `$097A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4ba2(h: &mut Home) {
    h.a = h.rd(0xC8F7);
    h.c = h.a;
    h.a = h.rd(0xC8F8);
    h.b = h.a;
    h.a = h.c;
    h.wr(0xDA12, h.a);
    h.a = h.b;
    h.wr(0xDA13, h.a);
    h.set_hl(0x1400);
    h.call_out(0x0010);
    h.a = h.rd(0xDA18);
    h.l = h.a;
    h.h = 0x05;
    h.set_de(0xC180);
    h.call_out(0x097A);
}

/// `$0A:$4BD1`: reads `$FFB7`, `$FFBB`; writes `$C822`, `$C823`, `$C909`, `$C90A`, `$FFD4`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$0A:$4028`, `$0A:$40B4`, `$0A:$40E5`, `$0A:$411A`, `$0A:$41EF`, `$0A:$4323`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4bd1(h: &mut Home) {
    h.set_hl(0xFFB7);
    b0a_4028(h);
    h.set_hl(0xFFBB);
    b0a_4028(h);
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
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
    h.wr(0xC909, h.a);
    h.a = h.h;
    h.wr(0xC90A, h.a);
    b0a_41ef(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_40e5(h);
    h.set_de(0x2E12);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x10;
    h.wr(0xC823, h.a);
    h.set_hl(0x9400);
    h.set_de(0x0801);
    b0a_411a(h);
    b0a_4323(h);
    h.a = 0x40;
    h.wr(0xFFD4, h.a);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$4C3C`: calls `$0A:$40E5`, `$0A:$41EF`, `$0A:$4C4A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4c3c(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    b0a_41ef(h);
    b0a_4c4a(h);
    b0a_40e5(h);
}

/// `$0A:$4C4A`: reads `$C8DA`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$0A:$4058`, `$0A:$40B4`, `$0A:$4323`, `$0A:$43E2`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4c4a(h: &mut Home) {
    h.set_de(0x6F86);
    b0a_40b4(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b0a_4058(h);
    h.call_out(0x1FB9);
    h.set_de(0x75AB);
    b0a_40b4(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x4CCB);
    h.a = h.rd(0xC8DA);
    b0a_43e2(h);
}

/// `$0A:$4C81`: reads `$C846`; writes `$C906`, `$C907`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$0A:$42CA`, `$0A:$4CDD`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4c81(h: &mut Home) {
    let mut pc: u16 = 0x4C81;
    loop {
        match pc {
            0x4C81 => {
                h.set_de(0x4CCB);
                h.set_hl(0xC8DA);
                h.b = 0x03;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x4C95;
                    continue;
                }
                pc = 0x4C93;
            }
            0x4C93 => {
                b0a_4cdd(h);
                return;
            }
            0x4C95 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4CCA;
                    continue;
                }
                pc = 0x4C9C;
            }
            0x4C9C => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.wr(0xC907, h.a);
                h.set_hl(0xC8DB);
                h.set_bc(0x0007);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                pc = 0x4CCA;
                continue;
            }
            0x4CCA => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4CD3`: reads `$C907`; dispatches through `rst $00` jump tables of 3 entries; calls `$0A:$4CDD`, `$0A:$4D04`, `$0A:$5907`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4cd3(h: &mut Home) {
    let mut pc: u16 = 0x4CD3;
    loop {
        match pc {
            0x4CD3 => {
                h.a = h.rd(0xC907);
                h.set_hl(0x4CD7);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x4CDD => {
                b0a_4cdd(h);
                return;
            }
            0x4D04 => {
                b0a_4d04(h);
                return;
            }
            0x5907 => {
                b0a_5907(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4CDD` (also entered at `$0A:$4CE2`): reads `$C825`; writes `$C8EC`, `$C905`, `$FFD3`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4cdd(h: &mut Home) {
    let mut pc: u16 = 0x4CDD;
    loop {
        match pc {
            0x4CDD => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4CE2;
            }
            0x4CE2 => {
                b0a_41ef(h);
                h.set_de(0x2E07);
                b0a_40b4(h);
                b0a_40e5(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
                h.a = 0x80;
                h.wr(0xFFD3, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4CE2`: writes `$C8EC`, `$C905`, `$FFD3`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4ce2(h: &mut Home) {
    b0a_41ef(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_40e5(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
    h.a = 0x80;
    h.wr(0xFFD3, h.a);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
    h.set_hl(0x0103);
    h.call_out(0x0010);
}

/// `$0A:$4D04`: reads `$C825`, `$C846`, `$C8DC`, `$C8DD`, `$C8E8`, `$C8EB`, `$C8EC`, `$C905` ...; writes `$C8DD`, `$C8EB`, `$C8EC`, `$C905`, `$C906`, `$C90D`, `$C90E`, `$C96C` ...; dispatches through `rst $00` jump tables of 26 entries; calls home routines `$00:$097A`, `$00:$0A7C`, `$00:$0C80`, `$00:$1688`, `$00:$1B2C`, `$00:$1DBE`, `$00:$2128`, `$00:$223B`, `$00:$267E`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$42CA`, `$0A:$441F`, `$0A:$4D3C`, `$0A:$4DAD`, `$0A:$4DC0`, `$0A:$4F14` ...; hands off to `$097A`, `$0C80`, `$1688`, `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4d04(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D04;
    loop {
        match pc {
            0x4D04 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x4D08);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x5006 => {
                h.set_de(0x509A);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5033;
                    continue;
                }
                pc = 0x5018;
            }
            0x5018 => {
                b0a_4dc0(h);
                h.set_hl(0x0003);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x5099;
                continue;
            }
            0x5033 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5099;
                    continue;
                }
                pc = 0x503B;
            }
            0x503B => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x5055;
                    continue;
                }
                pc = 0x5047;
            }
            0x5047 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x14;
                h.wr(0xC906, h.a);
                pc = 0x5099;
                continue;
            }
            0x5055 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x0A);
                if !h.carry {
                    pc = 0x5070;
                    continue;
                }
                pc = 0x5063;
            }
            0x5063 => {
                h.set_hl(0x0007);
                b0a_441f(h);
                h.a = 0x16;
                h.wr(0xC906, h.a);
                pc = 0x5099;
                continue;
            }
            0x5070 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x5091;
                    continue;
                }
                pc = 0x5077;
            }
            0x5077 => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x5091;
                    continue;
                }
                pc = 0x507B;
            }
            0x507B => {
                h.a = h.rd(0xCA8E);
                h.set_hl(0xCAC0);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x5091;
                    continue;
                }
                pc = 0x5084;
            }
            0x5084 => {
                h.set_hl(0x0006);
                b0a_441f(h);
                h.a = 0x16;
                h.wr(0xC906, h.a);
                pc = 0x5099;
                continue;
            }
            0x5091 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                pc = 0x5099;
            }
            0x5099 => {
                return;
            }
            0x533B => {
                h.set_de(0x541F);
                h.set_hl(0xC8DD);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5369;
                    continue;
                }
                pc = 0x534D;
            }
            0x534D => {
                b0a_5133(h);
                h.set_hl(0x0004);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x541E;
                continue;
            }
            0x5369 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x541E;
                    continue;
                }
                pc = 0x5371;
            }
            0x5371 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DD);
                h.cp(0x81);
                if h.zero {
                    pc = 0x538C;
                    continue;
                }
                pc = 0x537D;
            }
            0x537D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x17;
                h.wr(0xC906, h.a);
                pc = 0x541E;
                continue;
            }
            0x538C => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x0A);
                if !h.carry {
                    pc = 0x53A7;
                    continue;
                }
                pc = 0x539A;
            }
            0x539A => {
                h.set_hl(0x0007);
                b0a_441f(h);
                h.a = 0x19;
                h.wr(0xC906, h.a);
                pc = 0x541E;
                continue;
            }
            0x53A7 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x03);
                if h.zero {
                    pc = 0x53EF;
                    continue;
                }
                pc = 0x53AE;
            }
            0x53AE => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x53D0;
                    continue;
                }
                pc = 0x53B2;
            }
            0x53B2 => {
                h.a = h.rd(0xC8E8);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x53EF;
                    continue;
                }
                pc = 0x53C0;
            }
            0x53C0 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x53EF;
                    continue;
                }
                pc = 0x53CE;
            }
            0x53CE => {
                pc = 0x53E2;
                continue;
            }
            0x53D0 => {
                h.a = h.rd(0xCA8E);
                h.set_hl(0xC8E8);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x53E2;
                    continue;
                }
                pc = 0x53D9;
            }
            0x53D9 => {
                h.a = h.rd(0xCA8E);
                h.set_hl(0xCAC0);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x53EF;
                    continue;
                }
                pc = 0x53E2;
            }
            0x53E2 => {
                h.set_hl(0x0006);
                b0a_441f(h);
                h.a = 0x19;
                h.wr(0xC906, h.a);
                pc = 0x541E;
                continue;
            }
            0x53EF => {
                h.a = h.rd(0xC8E8);
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.and(0x01);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.cp(h.b);
                if !h.zero {
                    pc = 0x541A;
                    continue;
                }
                pc = 0x540D;
            }
            0x540D => {
                h.set_hl(0x0008);
                b0a_441f(h);
                h.a = 0x19;
                h.wr(0xC906, h.a);
                pc = 0x541E;
                continue;
            }
            0x541A => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x541E;
            }
            0x541E => {
                return;
            }
            0x5425 => {
                h.a = h.rd(0xC8E8);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.a = h.rd(0xC8E8);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xDA6F, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xDA70, h.a);
                h.a = h.rd(0xC8E8);
                h.and(0x7F);
                h.wr(0xDA75, h.a);
                h.a = h.rd(0xCAC0);
                h.and(0x7F);
                h.wr(0xDA76, h.a);
                h.set_hl(0x1603);
                h.call_out(0x0010);
                h.a = h.rd(0xDA71);
                h.set_hl(0xCA94);
                dispatch_home("bit_test_a", h);
                if !h.zero {
                    pc = 0x5490;
                    continue;
                }
                pc = 0x5480;
            }
            0x5480 => {
                h.a = h.rd(0xDA71);
                h.set_hl(0x54C7);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x54B5;
                    continue;
                }
                pc = 0x5490;
            }
            0x5490 => {
                h.a = h.rd(0xDA71);
                h.l = h.a;
                h.h = 0x05;
                h.set_de(0xC1A0);
                h.call_out(0x097A);
                h.a = h.rd(0xDA77);
                h.set_de(0xC1A0);
                b0a_606d(h);
                h.a = h.rd(0xDA71);
                h.set_hl(0xCA94);
                dispatch_home("bit_test_a", h);
                if h.zero {
                    pc = 0x54BA;
                    continue;
                }
                pc = 0x54B0;
            }
            0x54B0 => {
                h.set_hl(0x0009);
                pc = 0x54BF;
                continue;
            }
            0x54B5 => {
                h.set_hl(0x000A);
                pc = 0x54BF;
                continue;
            }
            0x54BA => {
                h.set_hl(0x001C);
                pc = 0x54BF;
                continue;
            }
            0x54BF => {
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x565F => {
                h.set_de(0x2E07);
                b0a_40b4(h);
                b0a_40e5(h);
                h.set_hl(0x000C);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E8);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.a = h.rd(0xC8E8);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.add(0x10);
                h.wr(0xD7CA, h.a);
                h.a = 0x01;
                h.wr(0xD7CB, h.a);
                h.a = h.rd(0xC8E8);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.set_de(0xD665);
                b0a_57b0(h);
                h.a = h.rd(0xC8E8);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x00);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.add(0x10);
                h.wr(0xD7CC, h.a);
                h.a = 0x01;
                h.wr(0xD7CD, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.set_de(0xD6FA);
                b0a_57b0(h);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0x0104);
                h.call_out(0x0010);
                h.set_hl(0x1600);
                h.call_out(0x0010);
                h.a = h.rd(0xC8EB);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                h.a = h.rd(0xC905);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.a = h.rd(0xD8D7);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.a = h.rd(0xC8EC);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
                h.a = h.rd(0xD951);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xD951, h.a);
                dispatch_home("save_game", h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xD951, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC8EC, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xD8D7, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC905, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC8EB, h.a);
                return;
            }
            0x573E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5743;
            }
            0x5743 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.a = 0x08;
                h.wr(0xC96D, h.a);
                h.a = 0x00;
                h.wr(0xC96E, h.a);
                h.set_hl(0x0048);
                h.a = h.l;
                h.wr(0xC96F, h.a);
                h.a = h.h;
                h.wr(0xC970, h.a);
                h.set_hl(0x0048);
                h.a = h.l;
                h.wr(0xC971, h.a);
                h.a = h.h;
                h.wr(0xC972, h.a);
                h.a = 0x01;
                h.wr(0xC96C, h.a);
                h.a = 0x00;
                h.wr(0xD951, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.l = h.rd(h.hl());
                h.h = 0x05;
                h.set_de(0xC1A0);
                h.call_out(0x097A);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB23);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.c = 0x0A;
                dispatch_home("mul_a_c", h);
                h.c = h.l;
                h.b = h.h;
                h.set_hl(0xC1B0);
                dispatch_home("decimal_bc_trim", h);
                h.a = 0x03;
                h.call_out(0x1688);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4D3C => {
                b0a_4d3c(h);
                return;
            }
            0x4DAD => {
                b0a_4dad(h);
                return;
            }
            0x4F14 => {
                b0a_4f14(h);
                return;
            }
            0x4FB4 => {
                b0a_4fb4(h);
                return;
            }
            0x4FBF => {
                b0a_4fbf(h);
                return;
            }
            0x50A0 => {
                b0a_50a0(h);
                return;
            }
            0x5120 => {
                b0a_5120(h);
                return;
            }
            0x5231 => {
                b0a_5231(h);
                return;
            }
            0x52E9 => {
                b0a_52e9(h);
                return;
            }
            0x52F4 => {
                b0a_52f4(h);
                return;
            }
            0x55C7 => {
                b0a_55c7(h);
                return;
            }
            0x55D1 => {
                b0a_55d1(h);
                return;
            }
            0x55E0 => {
                b0a_55e0(h);
                return;
            }
            0x55FD => {
                b0a_55fd(h);
                return;
            }
            0x5621 => {
                b0a_5621(h);
                return;
            }
            0x57B9 => {
                b0a_57b9(h);
                return;
            }
            0x57E4 => {
                b0a_57e4(h);
                return;
            }
            0x584E => {
                b0a_584e(h);
                return;
            }
            0x5868 => {
                b0a_5868(h);
                return;
            }
            0x5893 => {
                b0a_5893(h);
                return;
            }
            0x58ED => {
                b0a_58ed(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4D3C`: calls `$0A:$441F`, `$0A:$4D4D`, `$0A:$4D77`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4d3c(h: &mut Home) {
    b0a_4d4d(h);
    b0a_4d77(h);
    h.set_hl(0x0003);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$4D4D`: writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4d4d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D4D;
    loop {
        match pc {
            0x4D4D => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4D54;
            }
            0x4D54 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4D66;
                    continue;
                }
                pc = 0x4D59;
            }
            0x4D59 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4D66;
                    continue;
                }
                pc = 0x4D65;
            }
            0x4D65 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x4D66;
            }
            0x4D66 => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4D54;
                    continue;
                }
                pc = 0x4D72;
            }
            0x4D72 => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4D77`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4d77(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D77;
    loop {
        match pc {
            0x4D77 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4D8C;
            }
            0x4D8C => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4D9F;
                    continue;
                }
                pc = 0x4D91;
            }
            0x4D91 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4D9F;
                    continue;
                }
                pc = 0x4D9D;
            }
            0x4D9D => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4D9F;
            }
            0x4D9F => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4D8C;
                    continue;
                }
                pc = 0x4DAC;
            }
            0x4DAC => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4DAD`: reads `$C825`; calls `$0A:$4DC0`, `$0A:$4DEB`, `$0A:$4E40`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4dad(h: &mut Home) {
    let mut pc: u16 = 0x4DAD;
    loop {
        match pc {
            0x4DAD => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4DB2;
            }
            0x4DB2 => {
                b0a_4e40(h);
                b0a_4deb(h);
                b0a_4dc0(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4DC0`: reads `$C8E9`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$4C4A`, `$0A:$4ED3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4dc0(h: &mut Home) {
    b0a_41ef(h);
    b0a_4c4a(h);
    h.set_de(0x75F3);
    b0a_40b4(h);
    h.set_de(0x76A7);
    b0a_40b4(h);
    b0a_4ed3(h);
    b0a_4323(h);
    h.set_de(0x4FA8);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b0a_43c0(h);
    b0a_40e5(h);
}

/// `$0A:$4DEB` (also entered at `$0A:$4E05`): reads `$C8E3`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$4153`, `$0A:$4E05`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4deb(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4DEB;
    loop {
        match pc {
            0x4DEB => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x9610);
                b0a_4e05(h);
                b0a_4e05(h);
                b0a_4e05(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4E26;
                    continue;
                }
                pc = 0x4E0C;
            }
            0x4E0C => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_4153(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x4E26 => {
                h.b = 0x20;
                pc = 0x4E28;
            }
            0x4E28 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4E28;
                    continue;
                }
                pc = 0x4E34;
            }
            0x4E34 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4E05`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$4153`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4e05(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4E05;
    loop {
        match pc {
            0x4E05 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4E26;
                    continue;
                }
                pc = 0x4E0C;
            }
            0x4E0C => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_4153(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x4E26 => {
                h.b = 0x20;
                pc = 0x4E28;
            }
            0x4E28 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4E28;
                    continue;
                }
                pc = 0x4E34;
            }
            0x4E34 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4E40`: calls home routines `$00:$1AB9`; calls `$0A:$4E55`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4e40(h: &mut Home) {
    let mut pc: u16 = 0x4E40;
    loop {
        match pc {
            0x4E40 => {
                b0a_4e55(h);
                h.set_hl(0x9760);
                h.b = 0x28;
                pc = 0x4E48;
            }
            0x4E48 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4E48;
                    continue;
                }
                pc = 0x4E54;
            }
            0x4E54 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4E55`: reads `$C8E2`, `$C8E3`; calls home routines `$00:$223B`; calls `$0A:$4E05`, `$0A:$4E81`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4e55(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.set_de(0xC0D8);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0x9710);
    b0a_4e05(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCACC);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.set_hl(0x9750);
    b0a_4e81(h);
}

/// `$0A:$4E81`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4e81(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.and(0x01);
    h.add(0xA7);
    h.wr(0xC180, h.a);
    h.a = 0xF0;
    h.wr(0xC181, h.a);
    h.a = h.rd(0xC827);
    h.c = h.a;
    h.a = h.rd(0xC828);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.rd(0xC829);
    h.c = h.a;
    h.a = h.rd(0xC82A);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_de(0x0101);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
}

/// `$0A:$4ED3`: reads `$C8E2`, `$C8E3`; calls home routines `$00:$223B`; calls `$0A:$4058`, `$0A:$6027`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4ed3(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4ED3;
    loop {
        match pc {
            0x4ED3 => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x012A);
                b0a_4058(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                b0a_6027(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    return;
                }
                pc = 0x4F0A;
            }
            0x4F0A => {
                h.set_hl(0x0132);
                b0a_4058(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4F14`: reads `$C825`, `$C846`, `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8DC`, `$C8E8`, `$C905`, `$CAC0`; calls home routines `$00:$1B2C`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$4241`, `$0A:$441F`, `$0A:$4DEB`, `$0A:$4E40`, `$0A:$4ED3`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4f14(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4F14;
    loop {
        match pc {
            0x4F14 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4F19;
            }
            0x4F19 => {
                h.set_de(0x4FA8);
                h.set_hl(0xC8E2);
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b0a_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E2);
                h.and(0x7F);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0x7F);
                h.cp(h.b);
                if h.zero {
                    pc = 0x4F49;
                    continue;
                }
                pc = 0x4F3A;
            }
            0x4F3A => {
                b0a_4e40(h);
                h.set_de(0x76A7);
                b0a_40b4(h);
                b0a_4ed3(h);
                b0a_40e5(h);
                pc = 0x4F49;
            }
            0x4F49 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4F62;
                    continue;
                }
                pc = 0x4F50;
            }
            0x4F50 => {
                b0a_4e40(h);
                b0a_4deb(h);
                h.set_de(0x76A7);
                b0a_40b4(h);
                b0a_4ed3(h);
                b0a_40e5(h);
                pc = 0x4F62;
            }
            0x4F62 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4F76;
                    continue;
                }
                pc = 0x4F69;
            }
            0x4F69 => {
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x4FA7;
                continue;
            }
            0x4F76 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4FA7;
                    continue;
                }
                pc = 0x4F7E;
            }
            0x4F7E => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                h.wr(0xC8E8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4FA7;
            }
            0x4FA7 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4FB4`: calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4fb4(h: &mut Home) {
    h.set_hl(0x0005);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$4FBF`: reads `$C825`; calls `$0A:$4FCC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4fbf(h: &mut Home) {
    let mut pc: u16 = 0x4FBF;
    loop {
        match pc {
            0x4FBF => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4FC4;
            }
            0x4FC4 => {
                b0a_4fcc(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$4FCC`: reads `$C8DC`, `$C8E9`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$43E2`, `$0A:$4C4A`, `$0A:$4ED3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_4fcc(h: &mut Home) {
    b0a_41ef(h);
    b0a_4c4a(h);
    h.set_de(0x75F3);
    b0a_40b4(h);
    h.set_de(0x76A7);
    b0a_40b4(h);
    b0a_4ed3(h);
    h.set_de(0x4FA8);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b0a_43c0(h);
    h.set_de(0x7463);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x509A);
    h.a = h.rd(0xC8DC);
    b0a_43e2(h);
    b0a_40e5(h);
}

/// `$0A:$50A0`: calls `$0A:$441F`, `$0A:$50B1`, `$0A:$50E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_50a0(h: &mut Home) {
    b0a_50b1(h);
    b0a_50e4(h);
    h.set_hl(0x0004);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$50B1`: reads `$C8E8`; writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_50b1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x50B1;
    loop {
        match pc {
            0x50B1 => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                h.h = 0x00;
                pc = 0x50BA;
            }
            0x50BA => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x50D2;
                    continue;
                }
                pc = 0x50BF;
            }
            0x50BF => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x50D2;
                    continue;
                }
                pc = 0x50CB;
            }
            0x50CB => {
                h.a = h.rd(0xC8E8);
                h.cp(h.h);
                if h.zero {
                    pc = 0x50D2;
                    continue;
                }
                pc = 0x50D1;
            }
            0x50D1 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x50D2;
            }
            0x50D2 => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.h;
                let v = h.inc8(v);
                h.h = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x50BA;
                    continue;
                }
                pc = 0x50DF;
            }
            0x50DF => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$50E4`: reads `$C8E8`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_50e4(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x50E4;
    loop {
        match pc {
            0x50E4 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x50F9;
            }
            0x50F9 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5112;
                    continue;
                }
                pc = 0x50FE;
            }
            0x50FE => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5112;
                    continue;
                }
                pc = 0x510A;
            }
            0x510A => {
                h.a = h.rd(0xC8E8);
                h.cp(h.c);
                if h.zero {
                    pc = 0x5112;
                    continue;
                }
                pc = 0x5110;
            }
            0x5110 => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5112;
            }
            0x5112 => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x50F9;
                    continue;
                }
                pc = 0x511F;
            }
            0x511F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5120`: reads `$C825`; calls `$0A:$5133`, `$0A:$515E`, `$0A:$517C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5120(h: &mut Home) {
    let mut pc: u16 = 0x5120;
    loop {
        match pc {
            0x5120 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5125;
            }
            0x5125 => {
                b0a_517c(h);
                b0a_515e(h);
                b0a_5133(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5133`: reads `$C8E9`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$4C4A`, `$0A:$51C1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5133(h: &mut Home) {
    b0a_41ef(h);
    b0a_4c4a(h);
    h.set_de(0x764D);
    b0a_40b4(h);
    h.set_de(0x76A7);
    b0a_40b4(h);
    b0a_51c1(h);
    b0a_4323(h);
    h.set_de(0x52DD);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E4);
    b0a_43c0(h);
    b0a_40e5(h);
}

/// `$0A:$515E`: reads `$C8E5`; calls `$0A:$4E05`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_515e(h: &mut Home) {
    h.a = h.rd(0xC8E5);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.set_de(0xC0D8);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.set_hl(0x9610);
    b0a_4e05(h);
    b0a_4e05(h);
    b0a_4e05(h);
    b0a_4e05(h);
}

/// `$0A:$517C` (also entered at `$0A:$5195`): reads `$C8E4`, `$C8E5`; calls home routines `$00:$223B`; calls `$0A:$4E05`, `$0A:$4E81`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_517c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.set_de(0xC8E8);
    h.a = h.rd(h.de());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0x9710);
    b0a_4e05(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCACC);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.set_hl(0x9750);
    b0a_4e81(h);
    h.a = h.rd(0xC8E5);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E4);
    h.and(0x7F);
    h.add(h.b);
    h.set_de(0xC0D8);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0x9760);
    b0a_4e05(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCACC);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.set_hl(0x97A0);
    b0a_4e81(h);
}

/// `$0A:$5195`: reads `$C8E4`, `$C8E5`; calls home routines `$00:$223B`; calls `$0A:$4E05`, `$0A:$4E81`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5195(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xC8E5);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E4);
    h.and(0x7F);
    h.add(h.b);
    h.set_de(0xC0D8);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0x9760);
    b0a_4e05(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCACC);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.set_hl(0x97A0);
    b0a_4e81(h);
}

/// `$0A:$51C1`: reads `$C8E4`, `$C8E5`; calls home routines `$00:$223B`; calls `$0A:$4058`, `$0A:$6027`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_51c1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x51C1;
    loop {
        match pc {
            0x51C1 => {
                h.set_de(0xC8E8);
                h.a = h.rd(h.de());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x012A);
                b0a_4058(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                b0a_6027(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x51F0;
                    continue;
                }
                pc = 0x51E7;
            }
            0x51E7 => {
                h.set_hl(0x0132);
                b0a_4058(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                pc = 0x51F0;
            }
            0x51F0 => {
                h.a = h.rd(0xC8E5);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E4);
                h.and(0x7F);
                h.add(h.b);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x016A);
                b0a_4058(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                b0a_6027(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    return;
                }
                pc = 0x5227;
            }
            0x5227 => {
                h.set_hl(0x0172);
                b0a_4058(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5231`: reads `$C825`, `$C846`, `$C8E4`, `$C8E5`, `$C8E9`; writes `$C8DD`, `$CAC0`; calls home routines `$00:$1B2C`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$4241`, `$0A:$441F`, `$0A:$515E`, `$0A:$5195`, `$0A:$51C1`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5231(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5231;
    loop {
        match pc {
            0x4FA7 => {
                return;
            }
            0x5231 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5236;
            }
            0x5236 => {
                h.set_de(0x52DD);
                h.set_hl(0xC8E4);
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b0a_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E4);
                h.and(0x7F);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0x7F);
                h.cp(h.b);
                if h.zero {
                    pc = 0x5266;
                    continue;
                }
                pc = 0x5257;
            }
            0x5257 => {
                b0a_5195(h);
                h.set_de(0x76A7);
                b0a_40b4(h);
                b0a_51c1(h);
                b0a_40e5(h);
                pc = 0x5266;
            }
            0x5266 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E5);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x527F;
                    continue;
                }
                pc = 0x526D;
            }
            0x526D => {
                b0a_5195(h);
                b0a_515e(h);
                h.set_de(0x76A7);
                b0a_40b4(h);
                b0a_51c1(h);
                b0a_40e5(h);
                pc = 0x527F;
            }
            0x527F => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x52AE;
                    continue;
                }
                pc = 0x5286;
            }
            0x5286 => {
                h.set_hl(0x0003);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x52DC;
                continue;
            }
            0x52AE => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4FA7;
                    continue;
                }
                pc = 0x52B6;
            }
            0x52B6 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8E5);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E4);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x52DC;
            }
            0x52DC => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$52E9`: calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_52e9(h: &mut Home) {
    h.set_hl(0x0005);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$52F4`: reads `$C825`; calls `$0A:$5301`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_52f4(h: &mut Home) {
    let mut pc: u16 = 0x52F4;
    loop {
        match pc {
            0x52F4 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x52F9;
            }
            0x52F9 => {
                b0a_5301(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5301`: reads `$C8DD`, `$C8E9`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$43E2`, `$0A:$4C4A`, `$0A:$51C1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5301(h: &mut Home) {
    b0a_41ef(h);
    b0a_4c4a(h);
    h.set_de(0x764D);
    b0a_40b4(h);
    h.set_de(0x76A7);
    b0a_40b4(h);
    b0a_51c1(h);
    h.set_de(0x52DD);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E4);
    b0a_43c0(h);
    h.set_de(0x7463);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x541F);
    h.a = h.rd(0xC8DD);
    b0a_43e2(h);
    b0a_40e5(h);
}

/// `$0A:$55C7`: reads `$C825`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_55c7(h: &mut Home) {
    let mut pc: u16 = 0x55C7;
    loop {
        match pc {
            0x55C7 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x55CC;
            }
            0x55CC => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$55D1`: writes `$C8DF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_55d1(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC8DF, h.a);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$55E0`: calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$441F`, `$0A:$5E1E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_55e0(h: &mut Home) {
    h.set_de(0x748D);
    b0a_40b4(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_5e1e(h);
    b0a_40e5(h);
    h.set_hl(0x000B);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$55FD`: reads `$C825`, `$C8DF`; calls home routines `$00:$1B2C`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$4323`, `$0A:$43E2`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_55fd(h: &mut Home) {
    let mut pc: u16 = 0x55FD;
    loop {
        match pc {
            0x55FD => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5602;
            }
            0x5602 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x70C5);
                b0a_40b4(h);
                b0a_4323(h);
                h.set_de(0x5659);
                h.a = h.rd(0xC8DF);
                b0a_43e2(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5621`: reads `$C846`, `$C8DF`; writes `$C905`; calls home routines `$00:$1B2C`; calls `$0A:$42CA`, `$0A:$441F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5621(h: &mut Home) {
    let mut pc: u16 = 0x5621;
    loop {
        match pc {
            0x5621 => {
                h.set_de(0x5659);
                h.set_hl(0xC8DF);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5640;
                    continue;
                }
                pc = 0x5633;
            }
            0x5633 => {
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x5658;
                continue;
            }
            0x5640 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5658;
                    continue;
                }
                pc = 0x5648;
            }
            0x5648 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DF);
                h.cp(0x81);
                if h.zero {
                    pc = 0x5633;
                    continue;
                }
                pc = 0x5654;
            }
            0x5654 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5658;
            }
            0x5658 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$57B0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_57b0(h: &mut Home) {
    let mut pc: u16 = 0x57B0;
    loop {
        match pc {
            0x57B0 => {
                h.b = 0x95;
                pc = 0x57B2;
            }
            0x57B2 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x57B2;
                    continue;
                }
                pc = 0x57B8;
            }
            0x57B8 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$57B9`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_57b9(h: &mut Home) {
    h.set_hl(0xC0D8);
    h.a = h.l;
    h.wr(0xC930, h.a);
    h.a = h.h;
    h.wr(0xC931, h.a);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.a = h.a;
    h.wr(0xC932, h.a);
    h.a = h.rd(0xC8E9);
    h.wr(0xC933, h.a);
    h.set_hl(0x0702);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$0A:$57E4`: reads `$C8E2`, `$C934`; writes `$C822`, `$C823`, `$C8E2`, `$C8E3`, `$C8E8`, `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$411A`, `$0A:$441F`, `$0A:$4DEB`, `$0A:$4E40`, `$0A:$4ED3`, `$0A:$4FCC`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_57e4(h: &mut Home) {
    h.a = h.rd(0xC8E2);
    h.and(0x80);
    h.b = h.a;
    h.a = h.rd(0xC934);
    h.and(0x03);
    h.or(h.b);
    h.wr(0xC8E2, h.a);
    h.a = h.rd(0xC934);
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.wr(0xC8E3, h.a);
    h.a = h.rd(0xC934);
    h.set_hl(0xC0D8);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xC8E8, h.a);
    h.set_de(0x2E12);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x10;
    h.wr(0xC823, h.a);
    h.set_hl(0x9400);
    h.set_de(0x0801);
    b0a_411a(h);
    b0a_4e40(h);
    b0a_4deb(h);
    h.set_de(0x76A7);
    b0a_40b4(h);
    b0a_4ed3(h);
    b0a_40e5(h);
    h.set_hl(0x0005);
    b0a_441f(h);
    b0a_4fcc(h);
    h.a = 0x05;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$0A:$584E`: reads `$C825`; writes `$C906`; calls `$0A:$441F`, `$0A:$4D4D`, `$0A:$4D77`, `$0A:$4DC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_584e(h: &mut Home) {
    let mut pc: u16 = 0x584E;
    loop {
        match pc {
            0x584E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5853;
            }
            0x5853 => {
                b0a_4d4d(h);
                b0a_4d77(h);
                h.set_hl(0x0003);
                b0a_441f(h);
                b0a_4dc0(h);
                h.a = 0x01;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5868`: reads `$C8E4`, `$C8E5`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5868(h: &mut Home) {
    h.set_hl(0xC0D8);
    h.a = h.l;
    h.wr(0xC930, h.a);
    h.a = h.h;
    h.wr(0xC931, h.a);
    h.a = h.rd(0xC8E5);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E4);
    h.and(0x7F);
    h.add(h.b);
    h.a = h.a;
    h.wr(0xC932, h.a);
    h.a = h.rd(0xC8E9);
    h.wr(0xC933, h.a);
    h.set_hl(0x0702);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$0A:$5893`: reads `$C8E4`, `$C934`; writes `$C822`, `$C823`, `$C8E4`, `$C8E5`, `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$411A`, `$0A:$441F`, `$0A:$515E`, `$0A:$517C`, `$0A:$51C1`, `$0A:$5301`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5893(h: &mut Home) {
    h.a = h.rd(0xC8E4);
    h.and(0x80);
    h.b = h.a;
    h.a = h.rd(0xC934);
    h.and(0x03);
    h.or(h.b);
    h.wr(0xC8E4, h.a);
    h.a = h.rd(0xC934);
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.wr(0xC8E5, h.a);
    h.set_de(0x2E12);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x10;
    h.wr(0xC823, h.a);
    h.set_hl(0x9400);
    h.set_de(0x0801);
    b0a_411a(h);
    b0a_517c(h);
    b0a_515e(h);
    h.set_de(0x76A7);
    b0a_40b4(h);
    b0a_51c1(h);
    b0a_40e5(h);
    h.set_hl(0x0005);
    b0a_441f(h);
    b0a_5301(h);
    h.a = 0x0B;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$0A:$58ED`: reads `$C825`; writes `$C906`; calls `$0A:$441F`, `$0A:$50B1`, `$0A:$50E4`, `$0A:$5133`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_58ed(h: &mut Home) {
    let mut pc: u16 = 0x58ED;
    loop {
        match pc {
            0x58ED => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x58F2;
            }
            0x58F2 => {
                b0a_50b1(h);
                b0a_50e4(h);
                h.set_hl(0x0004);
                b0a_441f(h);
                b0a_5133(h);
                h.a = 0x07;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5907`: reads `$C825`, `$C8E2`, `$C8E3`, `$C906`, `$C908`, `$CAC0`; writes `$C8F2`, `$C8F3`, `$C8F4`, `$C8F5`, `$C8F6`, `$C905`, `$C908`, `$C96C` ...; dispatches through `rst $00` jump tables of 14 entries; calls home routines `$00:$097A`, `$00:$1688`, `$00:$223B`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$441F`, `$0A:$5927`, `$0A:$59A7`, `$0A:$5AF1`, `$0A:$5B46`, `$0A:$5B7C` ...; hands off to `$097A`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5907(h: &mut Home) {
    let mut pc: u16 = 0x5907;
    loop {
        match pc {
            0x5907 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x590B);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x5C5B => {
                h.set_de(0x2E07);
                b0a_40b4(h);
                b0a_40e5(h);
                h.set_hl(0x0015);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                h.wr(0xC908, h.a);
                h.wr(0xCA40, h.a);
                h.set_hl(0x1604);
                h.call_out(0x0010);
                return;
            }
            0x5C92 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5C97;
            }
            0x5C97 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.a = h.rd(0xC908);
                h.wr(0xCAC0, h.a);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.l = h.rd(h.hl());
                h.h = 0x05;
                h.set_de(0xC190);
                h.call_out(0x097A);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB23);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.set_de(0xC190);
                b0a_606d(h);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.set_de(0xC190);
                b0a_6082(h);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.add(0x10);
                h.wr(0xC8F4, h.a);
                h.wr(0xD7CA, h.a);
                h.a = 0x01;
                h.wr(0xD7CB, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.a = h.l;
                h.wr(0xC8F2, h.a);
                h.a = h.h;
                h.wr(0xC8F3, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xC8F6, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xC8F5, h.a);
                h.a = 0x08;
                h.wr(0xC96D, h.a);
                h.a = 0x00;
                h.wr(0xC96E, h.a);
                h.set_hl(0x0048);
                h.a = h.l;
                h.wr(0xC96F, h.a);
                h.a = h.h;
                h.wr(0xC970, h.a);
                h.set_hl(0x0048);
                h.a = h.l;
                h.wr(0xC971, h.a);
                h.a = h.h;
                h.wr(0xC972, h.a);
                h.a = 0x01;
                h.wr(0xC96C, h.a);
                h.a = 0x02;
                h.wr(0xD951, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.a = 0x03;
                h.call_out(0x1688);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5927 => {
                b0a_5927(h);
                return;
            }
            0x59A7 => {
                b0a_59a7(h);
                return;
            }
            0x5AF1 => {
                b0a_5af1(h);
                return;
            }
            0x5B46 => {
                b0a_5b46(h);
                return;
            }
            0x5B7C => {
                b0a_5b7c(h);
                return;
            }
            0x5B9B => {
                b0a_5b9b(h);
                return;
            }
            0x5C4C => {
                b0a_5c4c(h);
                return;
            }
            0x5C51 => {
                b0a_5c51(h);
                return;
            }
            0x5C56 => {
                b0a_5c56(h);
                return;
            }
            0x5D51 => {
                b0a_5d51(h);
                return;
            }
            0x5D62 => {
                b0a_5d62(h);
                return;
            }
            0x5D8D => {
                b0a_5d8d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5927`: writes `$C906`; calls `$0A:$441F`, `$0A:$5947`, `$0A:$5971`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5927(h: &mut Home) {
    let mut pc: u16 = 0x5927;
    loop {
        match pc {
            0x5927 => {
                b0a_5947(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5939;
                    continue;
                }
                pc = 0x592D;
            }
            0x592D => {
                h.set_hl(0x0013);
                b0a_441f(h);
                h.a = 0x0B;
                h.wr(0xC906, h.a);
                return;
            }
            0x5939 => {
                b0a_5971(h);
                h.set_hl(0x0012);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5947`: writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5947(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5947;
    loop {
        match pc {
            0x5947 => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x594E;
            }
            0x594E => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5960;
                    continue;
                }
                pc = 0x5953;
            }
            0x5953 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5960;
                    continue;
                }
                pc = 0x595F;
            }
            0x595F => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x5960;
            }
            0x5960 => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x594E;
                    continue;
                }
                pc = 0x596C;
            }
            0x596C => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5971`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5971(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5971;
    loop {
        match pc {
            0x5971 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x5986;
            }
            0x5986 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5999;
                    continue;
                }
                pc = 0x598B;
            }
            0x598B => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5999;
                    continue;
                }
                pc = 0x5997;
            }
            0x5997 => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5999;
            }
            0x5999 => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5986;
                    continue;
                }
                pc = 0x59A6;
            }
            0x59A6 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$59A7`: reads `$C825`; calls `$0A:$40E5`, `$0A:$59BA`, `$0A:$59D9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_59a7(h: &mut Home) {
    let mut pc: u16 = 0x59A7;
    loop {
        match pc {
            0x59A7 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x59AC;
            }
            0x59AC => {
                b0a_59d9(h);
                b0a_59ba(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$59BA`: reads `$C8E9`; calls `$0A:$40B4`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$4C4A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_59ba(h: &mut Home) {
    b0a_41ef(h);
    b0a_4c4a(h);
    h.set_de(0x7757);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x5B3A);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b0a_43c0(h);
}

/// `$0A:$59D9`: reads `$C8E3`; calls `$0A:$59FD`, `$0A:$5A41`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_59d9(h: &mut Home) {
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.set_de(0xC0D8);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.set_hl(0x9650);
    b0a_59fd(h);
    b0a_59fd(h);
    b0a_59fd(h);
    h.set_hl(0x8800);
    b0a_59fd(h);
    b0a_5a41(h);
}

/// `$0A:$59FD`: writes `$C822`, `$C823`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$411A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_59fd(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x59FD;
    loop {
        match pc {
            0x59FD => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5A27;
                    continue;
                }
                pc = 0x5A04;
            }
            0x5A04 => {
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_411a(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x90);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x5A27 => {
                h.b = 0x48;
                pc = 0x5A29;
            }
            0x5A29 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5A29;
                    continue;
                }
                pc = 0x5A35;
            }
            0x5A35 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x90);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5A41` (also entered at `$0A:$5A5B`): reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8E3`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$5A5B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5a41(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5A41;
    loop {
        match pc {
            0x5A41 => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x8A00);
                b0a_5a5b(h);
                b0a_5a5b(h);
                b0a_5a5b(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5AD7;
                    continue;
                }
                pc = 0x5A62;
            }
            0x5A62 => {
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                h.a = 0x98;
                if !h.zero {
                    pc = 0x5A7C;
                    continue;
                }
                pc = 0x5A6F;
            }
            0x5A6F => {
                h.a = h.l;
                h.add(0xA8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.add(0xA7);
                pc = 0x5A7C;
            }
            0x5A7C => {
                h.wr(0xC180, h.a);
                h.a = 0xF0;
                h.wr(0xC181, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.a = h.rd(0xC827);
                h.c = h.a;
                h.a = h.rd(0xC828);
                h.b = h.a;
                st.push(h.bc());
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                st.push(h.bc());
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.set_de(0x0101);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x00;
                h.wr(0xC823, h.a);
                h.set_hl(0x4102);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x5AD7 => {
                h.b = 0x08;
                pc = 0x5AD9;
            }
            0x5AD9 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5AD9;
                    continue;
                }
                pc = 0x5AE5;
            }
            0x5AE5 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5A5B`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$1AB9`, `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5a5b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5A5B;
    loop {
        match pc {
            0x5A5B => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5AD7;
                    continue;
                }
                pc = 0x5A62;
            }
            0x5A62 => {
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                h.a = 0x98;
                if !h.zero {
                    pc = 0x5A7C;
                    continue;
                }
                pc = 0x5A6F;
            }
            0x5A6F => {
                h.a = h.l;
                h.add(0xA8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.add(0xA7);
                pc = 0x5A7C;
            }
            0x5A7C => {
                h.wr(0xC180, h.a);
                h.a = 0xF0;
                h.wr(0xC181, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.a = h.rd(0xC827);
                h.c = h.a;
                h.a = h.rd(0xC828);
                h.b = h.a;
                st.push(h.bc());
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                st.push(h.bc());
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.set_de(0x0101);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x00;
                h.wr(0xC823, h.a);
                h.set_hl(0x4102);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x5AD7 => {
                h.b = 0x08;
                pc = 0x5AD9;
            }
            0x5AD9 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5AD9;
                    continue;
                }
                pc = 0x5AE5;
            }
            0x5AE5 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5AF1`: reads `$C846`, `$C8E9`; writes `$C8DE`, `$C905`; calls home routines `$00:$1B2C`; calls `$0A:$4241`, `$0A:$441F`, `$0A:$59D9`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5af1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5AF1;
    loop {
        match pc {
            0x5AF1 => {
                h.set_de(0x5B3A);
                h.set_hl(0xC8E2);
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b0a_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x5B10;
                    continue;
                }
                pc = 0x5B0D;
            }
            0x5B0D => {
                b0a_59d9(h);
                pc = 0x5B10;
            }
            0x5B10 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5B24;
                    continue;
                }
                pc = 0x5B17;
            }
            0x5B17 => {
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x5B39;
                continue;
            }
            0x5B24 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5B39;
                    continue;
                }
                pc = 0x5B2C;
            }
            0x5B2C => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DE, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5B39;
            }
            0x5B39 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5B46`: reads `$C8E2`, `$C8E3`; calls home routines `$00:$0A7C`, `$00:$1DBE`, `$00:$223B`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5b46(h: &mut Home) {
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.set_hl(0xC0D8);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(0xCB23);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.c = 0x0A;
    dispatch_home("mul_a_c", h);
    h.c = h.l;
    h.b = h.h;
    h.set_hl(0xC1B0);
    dispatch_home("decimal_bc_trim", h);
    h.set_hl(0x0014);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$5B7C`: reads `$C825`, `$C8DE`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$4323`, `$0A:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5b7c(h: &mut Home) {
    let mut pc: u16 = 0x5B7C;
    loop {
        match pc {
            0x5B7C => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5B81;
            }
            0x5B81 => {
                h.set_de(0x79BE);
                b0a_40b4(h);
                b0a_4323(h);
                h.set_de(0x5C46);
                h.a = h.rd(0xC8DE);
                b0a_43e2(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5B9B`: reads `$C846`, `$C8DE`, `$C8E2`, `$C8E3`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$C8DF`, `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`, `$00:$1DBE`, `$00:$223B`, `$00:$2424`; calls `$0A:$40E5`, `$0A:$42CA`, `$0A:$441F`, `$0A:$59BA`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5b9b(h: &mut Home) {
    let mut pc: u16 = 0x5B9B;
    loop {
        match pc {
            0x5B9B => {
                h.set_de(0x5C46);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5BCB;
                    continue;
                }
                pc = 0x5BAD;
            }
            0x5BAD => {
                h.set_hl(0x0012);
                b0a_441f(h);
                b0a_59ba(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x5C45;
                continue;
            }
            0x5BCB => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5C45;
                    continue;
                }
                pc = 0x5BD3;
            }
            0x5BD3 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x5BED;
                    continue;
                }
                pc = 0x5BDF;
            }
            0x5BDF => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x0C;
                h.wr(0xC906, h.a);
                pc = 0x5C45;
                continue;
            }
            0x5BED => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0xCB23);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.c = 0x0A;
                dispatch_home("mul_a_c", h);
                h.a = h.rd(0xCA4B);
                h.sub(h.l);
                h.a = h.rd(0xCA4C);
                h.sbc(h.h);
                h.a = h.rd(0xCA4D);
                h.sbc(0x00);
                if !h.carry {
                    pc = 0x5C2C;
                    continue;
                }
                pc = 0x5C1F;
            }
            0x5C1F => {
                h.set_hl(0x001E);
                b0a_441f(h);
                h.a = 0x0B;
                h.wr(0xC906, h.a);
                pc = 0x5C45;
                continue;
            }
            0x5C2C => {
                h.e = 0x00;
                dispatch_home("counter_sub_ca4b", h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5C45;
            }
            0x5C45 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5C4C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5c4c(h: &mut Home) {
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$5C51`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5c51(h: &mut Home) {
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$5C56`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5c56(h: &mut Home) {
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$5D51`: reads `$C825`; writes `$C905`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5d51(h: &mut Home) {
    let mut pc: u16 = 0x5D51;
    loop {
        match pc {
            0x5D51 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5D56;
            }
            0x5D56 => {
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5D62`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5d62(h: &mut Home) {
    h.set_hl(0xC0D8);
    h.a = h.l;
    h.wr(0xC930, h.a);
    h.a = h.h;
    h.wr(0xC931, h.a);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.a = h.a;
    h.wr(0xC932, h.a);
    h.a = h.rd(0xC8E9);
    h.wr(0xC933, h.a);
    h.set_hl(0x0702);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$0A:$5D8D`: reads `$C8DE`, `$C8E2`, `$C8E3`, `$C934`; writes `$C822`, `$C823`, `$C8E2`, `$C8E3`, `$C8EC`, `$C906`; calls home routines `$00:$0A7C`, `$00:$1577`, `$00:$1DBE`, `$00:$223B`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$411A`, `$0A:$4323`, `$0A:$43E2`, `$0A:$441F`, `$0A:$5947`, `$0A:$5971` ...; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5d8d(h: &mut Home) {
    h.a = h.rd(0xC8E2);
    h.and(0x80);
    h.b = h.a;
    h.a = h.rd(0xC934);
    h.and(0x03);
    h.or(h.b);
    h.wr(0xC8E2, h.a);
    h.a = h.rd(0xC934);
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.wr(0xC8E3, h.a);
    h.set_de(0x2E12);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x10;
    h.wr(0xC823, h.a);
    h.set_hl(0x9400);
    h.set_de(0x0801);
    b0a_411a(h);
    b0a_5947(h);
    b0a_5971(h);
    b0a_59d9(h);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.set_hl(0xC0D8);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(0xCB23);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.c = 0x0A;
    dispatch_home("mul_a_c", h);
    h.c = h.l;
    h.b = h.h;
    h.set_hl(0xC1B0);
    dispatch_home("decimal_bc_trim", h);
    h.set_hl(0x0014);
    b0a_441f(h);
    b0a_59ba(h);
    h.set_de(0x79BE);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x5C46);
    h.a = h.rd(0xC8DE);
    b0a_43e2(h);
    b0a_40e5(h);
    h.a = 0x04;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$0A:$5E1E`: reads `$A1C8`, `$A1C9`, `$A1CA`; writes `$0100`, `$C822`, `$C823`; calls home routines `$00:$12C7`, `$00:$2082`, `$00:$20AD`, `$00:$20EE`, `$00:$223B`; calls `$0A:$4058`, `$0A:$411A`, `$0A:$4153`, `$0A:$5F49`, `$0A:$5F65`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5e1e(h: &mut Home) {
    let mut pc: u16 = 0x5E1E;
    loop {
        match pc {
            0x5E1E => {
                h.set_hl(0xA002);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5E84;
                    continue;
                }
                pc = 0x5E27;
            }
            0x5E27 => {
                h.set_hl(0x0021);
                b0a_4058(h);
                h.set_bc(0x0011);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_hl(0x0041);
                b0a_4058(h);
                h.set_bc(0x0011);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_hl(0x0061);
                b0a_4058(h);
                h.set_bc(0x0011);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_hl(0x0081);
                b0a_4058(h);
                h.set_bc(0x0011);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_hl(0x0044);
                b0a_4058(h);
                h.b = 0x0A;
                h.a = 0xA4;
                pc = 0x5E69;
            }
            0x5E69 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5E69;
                    continue;
                }
                pc = 0x5E6E;
            }
            0x5E6E => {
                h.a = 0x31;
                h.wr(0xC823, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.set_hl(0x8A40);
                h.set_de(0x0A01);
                b0a_411a(h);
                pc = 0x5F2B;
                continue;
            }
            0x5E84 => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_de(0xA17C);
                h.set_hl(0x8A00);
                b0a_4153(h);
                b0a_5f65(h);
                h.set_hl(0xA1F2);
                dispatch_home("sram_read", h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x002D);
                b0a_4058(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.set_hl(0xA1F1);
                dispatch_home("sram_read", h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x0030);
                b0a_4058(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5F31;
                    continue;
                }
                pc = 0x5EC3;
            }
            0x5EC3 => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_hl(0xA246);
                h.a = h.rd(0xA1C8);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x0084);
                b0a_4058(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5F37;
                    continue;
                }
                pc = 0x5EE9;
            }
            0x5EE9 => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_hl(0xA246);
                h.a = h.rd(0xA1C9);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x008A);
                b0a_4058(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                h.cp(0x02);
                if h.zero {
                    pc = 0x5F3D;
                    continue;
                }
                pc = 0x5F0F;
            }
            0x5F0F => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_hl(0xA246);
                h.a = h.rd(0xA1CA);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x0090);
                b0a_4058(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                pc = 0x5F2B;
            }
            0x5F2B => {
                h.a = 0x00;
                h.wr(0x0100, h.a);
                return;
            }
            0x5F31 => {
                h.set_hl(0x0061);
                b0a_5f49(h);
                pc = 0x5F37;
            }
            0x5F37 => {
                h.set_hl(0x0067);
                b0a_5f49(h);
                pc = 0x5F3D;
            }
            0x5F3D => {
                h.set_hl(0x006D);
                b0a_5f49(h);
                h.a = 0x00;
                h.wr(0x0100, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5F49`: calls `$0A:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5f49(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    b0a_4058(h);
    h.a = 0xE0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.add(0x21);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
    b0a_4058(h);
    h.a = 0xE0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
}

/// `$0A:$5F65`: reads `$A1C8`, `$A1C9`, `$A1CA`; writes `$0100`; calls home routines `$00:$223B`; calls `$0A:$5FBC`, `$0A:$5FCC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5f65(h: &mut Home) {
    h.set_hl(0x8DA0);
    h.b = 0x18;
    b0a_5fcc(h);
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    h.set_hl(0xA1FC);
    h.a = h.rd(0xA1C8);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x8A40);
    h.a = 0x01;
    b0a_5fbc(h);
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    h.set_hl(0xA1FC);
    h.a = h.rd(0xA1C9);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x8A80);
    h.a = 0x02;
    b0a_5fbc(h);
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    h.set_hl(0xA1FC);
    h.a = h.rd(0xA1CA);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x8AC0);
    h.a = 0x03;
    b0a_5fbc(h);
}

/// `$0A:$5FBC` (also entered at `$0A:$5FCC`): reads `$A1C7`; writes `$0100`; calls home routines `$00:$1577`, `$00:$1AB9`, `$00:$223B`; calls `$0A:$4153`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5fbc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5FBC;
    loop {
        match pc {
            0x5FBC => {
                h.b = h.a;
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.a = h.rd(0xA1C7);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x5FD9;
                    continue;
                }
                pc = 0x5FCA;
            }
            0x5FCA => {
                h.b = 0x20;
                pc = 0x5FCC;
            }
            0x5FCC => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5FCC;
                    continue;
                }
                pc = 0x5FD8;
            }
            0x5FD8 => {
                return;
            }
            0x5FD9 => {
                st.push(h.bc());
                b0a_4153(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                st.push(h.bc());
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_hl(0xA1C8);
                h.a = h.b;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0xA205);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.add(v);
                h.set_hl(0x6013);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.b;
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.add(0xA0);
                h.l = h.a;
                h.h = 0x8D;
                h.call_out(0x1577);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$5FCC`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_5fcc(h: &mut Home) {
    let mut pc: u16 = 0x5FCC;
    loop {
        match pc {
            0x5FCC => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5FCC;
                    continue;
                }
                pc = 0x5FD8;
            }
            0x5FD8 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6027`: calls `$0A:$6043`, `$0A:$6058`, `$0A:$605E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6027(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6027;
    loop {
        match pc {
            0x6027 => {
                h.set_de(0x000A);
                st.push(h.bc());
                b0a_6043(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x603E;
                    continue;
                }
                pc = 0x6032;
            }
            0x6032 => {
                h.set_de(0x000A);
                b0a_6043(h);
                b0a_6058(h);
                b0a_605e(h);
                pc = 0x603E;
            }
            0x603E => {
                h.a = h.c;
                b0a_6058(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6043`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6043(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6043;
    loop {
        match pc {
            0x6043 => {
                st.push(h.hl());
                h.h = 0xFF;
                pc = 0x6046;
            }
            0x6046 => {
                let v = h.h;
                let v = h.inc8(v);
                h.h = v;
                h.a = h.c;
                h.sub(h.e);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.b = h.a;
                if !h.carry {
                    pc = 0x6046;
                    continue;
                }
                pc = 0x604F;
            }
            0x604F => {
                h.a = h.c;
                h.add(h.e);
                h.c = h.a;
                h.a = h.b;
                h.adc(h.d);
                h.b = h.a;
                h.a = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6058`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6058(h: &mut Home) {
    h.add(0xF0);
    dispatch_home("vram_store", h);
}

/// `$0A:$605E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_605e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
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
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
}

/// `$0A:$606D`: calls home routines `$00:$09A4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_606d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x606D;
    loop {
        match pc {
            0x606D => {
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x606F;
            }
            0x606F => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                pc = 0x6070;
            }
            0x6070 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xF0);
                if !h.zero {
                    pc = 0x6070;
                    continue;
                }
                pc = 0x6076;
            }
            0x6076 => {
                h.set_de(h.de().wrapping_sub(1));
                h.a = 0xA2;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.l = h.e;
                h.h = h.d;
                dispatch_home("decimal_byte", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6082`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6082(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6082;
    loop {
        match pc {
            0x6082 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                pc = 0x6083;
            }
            0x6083 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xF0);
                if !h.zero {
                    pc = 0x6083;
                    continue;
                }
                pc = 0x6089;
            }
            0x6089 => {
                h.set_de(h.de().wrapping_sub(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.and(0x01);
                h.add(0xA7);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = 0xF0;
                h.wr(h.de(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$60A3`: reads `$FFB7`, `$FFBB`; writes `$C909`, `$C90A`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$0A:$4028`, `$0A:$41EF`, `$0A:$4323`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_60a3(h: &mut Home) {
    h.set_hl(0xFFB7);
    b0a_4028(h);
    h.set_hl(0xFFBB);
    b0a_4028(h);
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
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
    h.wr(0xC909, h.a);
    h.a = h.h;
    h.wr(0xC90A, h.a);
    b0a_41ef(h);
    h.set_de(0x2E13);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b0a_4323(h);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$60EE`: reads `$C825`; calls `$0A:$40E5`, `$0A:$41EF`, `$0A:$6101`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_60ee(h: &mut Home) {
    let mut pc: u16 = 0x60EE;
    loop {
        match pc {
            0x60EE => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x60F3;
            }
            0x60F3 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b0a_41ef(h);
                b0a_6101(h);
                b0a_40e5(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6101`: reads `$C8DA`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$0A:$4058`, `$0A:$40B4`, `$0A:$4323`, `$0A:$43E2`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6101(h: &mut Home) {
    h.set_de(0x77D7);
    b0a_40b4(h);
    h.set_de(0x6F86);
    b0a_40b4(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b0a_4058(h);
    h.call_out(0x1FB9);
    b0a_4323(h);
    h.set_de(0x6186);
    h.a = h.rd(0xC8DA);
    b0a_43e2(h);
}

/// `$0A:$6138`: reads `$C846`; writes `$C906`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$0A:$42CA`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6138(h: &mut Home) {
    let mut pc: u16 = 0x6138;
    loop {
        match pc {
            0x6138 => {
                h.set_de(0x6186);
                h.set_hl(0xC8DA);
                h.b = 0x03;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x6154;
                    continue;
                }
                pc = 0x614A;
            }
            0x614A => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6185;
                continue;
            }
            0x6154 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6185;
                    continue;
                }
                pc = 0x615B;
            }
            0x615B => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xC8DB);
                h.set_bc(0x0007);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                pc = 0x6185;
                continue;
            }
            0x6185 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$618E`: reads `$C8DA`; dispatches through `rst $00` jump tables of 3 entries; calls `$0A:$6198`, `$0A:$61AE`, `$0A:$66F5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_618e(h: &mut Home) {
    let mut pc: u16 = 0x618E;
    loop {
        match pc {
            0x618E => {
                h.a = h.rd(0xC8DA);
                h.set_hl(0x6192);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x6198 => {
                b0a_6198(h);
                return;
            }
            0x61AE => {
                b0a_61ae(h);
                return;
            }
            0x66F5 => {
                b0a_66f5(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6198`: writes `$C905`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6198(h: &mut Home) {
    b0a_41ef(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_40e5(h);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
}

/// `$0A:$61AE`: reads `$C906`; dispatches through `rst $00` jump tables of 16 entries; calls `$0A:$61D2`, `$0A:$6252`, `$0A:$6398`, `$0A:$63F7`, `$0A:$645F`, `$0A:$6518`, `$0A:$6551`, `$0A:$6585` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_61ae(h: &mut Home) {
    let mut pc: u16 = 0x61AE;
    loop {
        match pc {
            0x61AE => {
                h.a = h.rd(0xC906);
                h.set_hl(0x61B2);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x61D2 => {
                b0a_61d2(h);
                return;
            }
            0x6252 => {
                b0a_6252(h);
                return;
            }
            0x6398 => {
                b0a_6398(h);
                return;
            }
            0x63F7 => {
                b0a_63f7(h);
                return;
            }
            0x645F => {
                b0a_645f(h);
                return;
            }
            0x6518 => {
                b0a_6518(h);
                return;
            }
            0x6551 => {
                b0a_6551(h);
                return;
            }
            0x6585 => {
                b0a_6585(h);
                return;
            }
            0x65A6 => {
                b0a_65a6(h);
                return;
            }
            0x65C1 => {
                b0a_65c1(h);
                return;
            }
            0x65D2 => {
                b0a_65d2(h);
                return;
            }
            0x65DD => {
                b0a_65dd(h);
                return;
            }
            0x6603 => {
                b0a_6603(h);
                return;
            }
            0x6659 => {
                b0a_6659(h);
                return;
            }
            0x667C => {
                b0a_667c(h);
                return;
            }
            0x66AA => {
                b0a_66aa(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$61D2`: writes `$C905`; calls `$0A:$441F`, `$0A:$61F2`, `$0A:$621C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_61d2(h: &mut Home) {
    let mut pc: u16 = 0x61D2;
    loop {
        match pc {
            0x61D2 => {
                b0a_61f2(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x61E4;
                    continue;
                }
                pc = 0x61D8;
            }
            0x61D8 => {
                h.set_hl(0x0004);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            0x61E4 => {
                b0a_621c(h);
                h.set_hl(0x0003);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$61F2`: writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_61f2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x61F2;
    loop {
        match pc {
            0x61F2 => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x61F9;
            }
            0x61F9 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x620B;
                    continue;
                }
                pc = 0x61FE;
            }
            0x61FE => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x620B;
                    continue;
                }
                pc = 0x620A;
            }
            0x620A => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x620B;
            }
            0x620B => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x61F9;
                    continue;
                }
                pc = 0x6217;
            }
            0x6217 => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$621C`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_621c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x621C;
    loop {
        match pc {
            0x621C => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x6231;
            }
            0x6231 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6244;
                    continue;
                }
                pc = 0x6236;
            }
            0x6236 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6244;
                    continue;
                }
                pc = 0x6242;
            }
            0x6242 => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x6244;
            }
            0x6244 => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6231;
                    continue;
                }
                pc = 0x6251;
            }
            0x6251 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6252`: reads `$C825`; calls `$0A:$40E5`, `$0A:$6268`, `$0A:$6287`, `$0A:$62E8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6252(h: &mut Home) {
    let mut pc: u16 = 0x6252;
    loop {
        match pc {
            0x6252 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6257;
            }
            0x6257 => {
                b0a_6287(h);
                b0a_62e8(h);
                b0a_6268(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6268`: reads `$C8E9`; calls `$0A:$40B4`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$6101`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6268(h: &mut Home) {
    b0a_41ef(h);
    b0a_6101(h);
    h.set_de(0x781F);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x63EB);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b0a_43c0(h);
}

/// `$0A:$6287` (also entered at `$0A:$62A4`): reads `$C8E3`; writes `$C822`, `$C823`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$411A`, `$0A:$62A4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6287(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6287;
    loop {
        match pc {
            0x6287 => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x9700);
                b0a_62a4(h);
                h.set_hl(0x8800);
                b0a_62a4(h);
                b0a_62a4(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x62CE;
                    continue;
                }
                pc = 0x62AB;
            }
            0x62AB => {
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_411a(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x90);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x62CE => {
                h.b = 0x48;
                pc = 0x62D0;
            }
            0x62D0 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x62D0;
                    continue;
                }
                pc = 0x62DC;
            }
            0x62DC => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x90);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$62A4`: writes `$C822`, `$C823`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$411A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_62a4(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x62A4;
    loop {
        match pc {
            0x62A4 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x62CE;
                    continue;
                }
                pc = 0x62AB;
            }
            0x62AB => {
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_411a(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x90);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x62CE => {
                h.b = 0x48;
                pc = 0x62D0;
            }
            0x62D0 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x62D0;
                    continue;
                }
                pc = 0x62DC;
            }
            0x62DC => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x90);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$62E8` (also entered at `$0A:$6302`): reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8E3`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$6302`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_62e8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x62E8;
    loop {
        match pc {
            0x62E8 => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x89B0);
                b0a_6302(h);
                b0a_6302(h);
                b0a_6302(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x637E;
                    continue;
                }
                pc = 0x6309;
            }
            0x6309 => {
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                h.a = 0x98;
                if !h.zero {
                    pc = 0x6323;
                    continue;
                }
                pc = 0x6316;
            }
            0x6316 => {
                h.a = h.l;
                h.add(0xA8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.add(0xA7);
                pc = 0x6323;
            }
            0x6323 => {
                h.wr(0xC180, h.a);
                h.a = 0xF0;
                h.wr(0xC181, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.a = h.rd(0xC827);
                h.c = h.a;
                h.a = h.rd(0xC828);
                h.b = h.a;
                st.push(h.bc());
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                st.push(h.bc());
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.set_de(0x0101);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x00;
                h.wr(0xC823, h.a);
                h.set_hl(0x4102);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x637E => {
                h.b = 0x08;
                pc = 0x6380;
            }
            0x6380 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6380;
                    continue;
                }
                pc = 0x638C;
            }
            0x638C => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6302`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$1AB9`, `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6302(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6302;
    loop {
        match pc {
            0x6302 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x637E;
                    continue;
                }
                pc = 0x6309;
            }
            0x6309 => {
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                h.a = 0x98;
                if !h.zero {
                    pc = 0x6323;
                    continue;
                }
                pc = 0x6316;
            }
            0x6316 => {
                h.a = h.l;
                h.add(0xA8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.add(0xA7);
                pc = 0x6323;
            }
            0x6323 => {
                h.wr(0xC180, h.a);
                h.a = 0xF0;
                h.wr(0xC181, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.a = h.rd(0xC827);
                h.c = h.a;
                h.a = h.rd(0xC828);
                h.b = h.a;
                st.push(h.bc());
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                st.push(h.bc());
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.set_de(0x0101);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x00;
                h.wr(0xC823, h.a);
                h.set_hl(0x4102);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x637E => {
                h.b = 0x08;
                pc = 0x6380;
            }
            0x6380 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6380;
                    continue;
                }
                pc = 0x638C;
            }
            0x638C => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6398`: reads `$C846`, `$C8E9`; writes `$C8DC`, `$C8DD`, `$C905`, `$C906`; calls home routines `$00:$1B2C`; calls `$0A:$4241`, `$0A:$441F`, `$0A:$6287`, `$0A:$62E8`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6398(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6398;
    loop {
        match pc {
            0x6398 => {
                h.set_de(0x63EB);
                h.set_hl(0xC8E2);
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b0a_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x63BA;
                    continue;
                }
                pc = 0x63B4;
            }
            0x63B4 => {
                b0a_6287(h);
                b0a_62e8(h);
                pc = 0x63BA;
            }
            0x63BA => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x63CE;
                    continue;
                }
                pc = 0x63C1;
            }
            0x63C1 => {
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x63EA;
                continue;
            }
            0x63CE => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x63EA;
                    continue;
                }
                pc = 0x63D6;
            }
            0x63D6 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = 0x0A;
                h.wr(0xC906, h.a);
                h.a = 0x00;
                h.wr(0xC8DC, h.a);
                h.a = 0x01;
                h.wr(0xC8DD, h.a);
                pc = 0x63EA;
            }
            0x63EA => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$63F7`: reads `$C8E2`, `$C8E3`, `$CA4B`, `$CA4C`, `$CA4D`, `$CAC0`; writes `$C906`, `$CAC0`; calls home routines `$00:$097A`, `$00:$223B`, `$00:$2424`; calls `$0A:$441F`, `$0A:$606D`; hands off to `$097A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_63f7(h: &mut Home) {
    let mut pc: u16 = 0x63F7;
    loop {
        match pc {
            0x63F7 => {
                h.a = h.rd(0xCA4B);
                h.sub(0x14);
                h.a = h.rd(0xCA4C);
                h.sbc(0x00);
                h.a = h.rd(0xCA4D);
                h.sbc(0x00);
                if h.carry {
                    pc = 0x6453;
                    continue;
                }
                pc = 0x6408;
            }
            0x6408 => {
                h.set_hl(0x0014);
                h.e = 0x00;
                dispatch_home("counter_sub_ca4b", h);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.l = h.rd(h.hl());
                h.h = 0x05;
                h.set_de(0xC180);
                h.call_out(0x097A);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB23);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.set_de(0xC180);
                b0a_606d(h);
                h.set_hl(0x0006);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6453 => {
                h.set_hl(0x001C);
                b0a_441f(h);
                h.a = 0x09;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$645F`: reads `$C825`, `$CAC0`; calls home routines `$00:$223B`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_645f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x645F;
    loop {
        match pc {
            0x645F => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6464;
            }
            0x6464 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB11);
                dispatch_home("record_ptr", h);
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.a = h.d;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x64E3;
                    continue;
                }
                pc = 0x6475;
            }
            0x6475 => {
                st.push(h.de());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB15);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                let v = h.rd(h.hl());
                h.add(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.a = h.d;
                let v = h.rd(h.hl());
                h.adc(v);
                h.d = h.a;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x64E3;
                    continue;
                }
                pc = 0x648C;
            }
            0x648C => {
                st.push(h.de());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB19);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                let v = h.rd(h.hl());
                h.add(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.a = h.d;
                let v = h.rd(h.hl());
                h.adc(v);
                h.d = h.a;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x64E3;
                    continue;
                }
                pc = 0x64A3;
            }
            0x64A3 => {
                st.push(h.de());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB1B);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                let v = h.rd(h.hl());
                h.add(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.a = h.d;
                let v = h.rd(h.hl());
                h.adc(v);
                h.d = h.a;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x64E3;
                    continue;
                }
                pc = 0x64BA;
            }
            0x64BA => {
                st.push(h.de());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB1D);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                let v = h.rd(h.hl());
                h.add(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.a = h.d;
                let v = h.rd(h.hl());
                h.adc(v);
                h.d = h.a;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x64E3;
                    continue;
                }
                pc = 0x64D1;
            }
            0x64D1 => {
                st.push(h.de());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB1F);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                let v = h.rd(h.hl());
                h.add(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.a = h.d;
                let v = h.rd(h.hl());
                h.adc(v);
                h.d = h.a;
                pc = 0x64E3;
            }
            0x64E3 => {
                st.push(h.de());
                h.a = h.e;
                h.sub(0x78);
                h.e = h.a;
                h.a = h.d;
                h.sbc(0x00);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                if h.carry {
                    pc = 0x6513;
                    continue;
                }
                pc = 0x64EF;
            }
            0x64EF => {
                h.set_hl(0x0007);
                st.push(h.de());
                h.a = h.e;
                h.sub(0x2C);
                h.e = h.a;
                h.a = h.d;
                h.sbc(0x01);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                if h.carry {
                    pc = 0x6510;
                    continue;
                }
                pc = 0x64FE;
            }
            0x64FE => {
                h.set_hl(0x0008);
                st.push(h.de());
                h.a = h.e;
                h.sub(0x58);
                h.e = h.a;
                h.a = h.d;
                h.sbc(0x02);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                if h.carry {
                    pc = 0x6510;
                    continue;
                }
                pc = 0x650D;
            }
            0x650D => {
                h.set_hl(0x0009);
                pc = 0x6510;
            }
            0x6510 => {
                b0a_441f(h);
                pc = 0x6513;
            }
            0x6513 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6518`: reads `$C825`, `$CAC0`; calls home routines `$00:$223B`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6518(h: &mut Home) {
    let mut pc: u16 = 0x6518;
    loop {
        match pc {
            0x6518 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x651D;
            }
            0x651D => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAF2);
                dispatch_home("record_ptr", h);
                h.b = 0x19;
                h.c = 0x00;
                pc = 0x652A;
            }
            0x652A => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6530;
                    continue;
                }
                pc = 0x652F;
            }
            0x652F => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x6530;
            }
            0x6530 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x652A;
                    continue;
                }
                pc = 0x6533;
            }
            0x6533 => {
                h.a = h.c;
                h.cp(0x0A);
                if h.carry {
                    pc = 0x654C;
                    continue;
                }
                pc = 0x6538;
            }
            0x6538 => {
                h.set_hl(0x000A);
                h.cp(0x0F);
                if h.carry {
                    pc = 0x6549;
                    continue;
                }
                pc = 0x653F;
            }
            0x653F => {
                h.set_hl(0x000B);
                h.cp(0x14);
                if h.carry {
                    pc = 0x6549;
                    continue;
                }
                pc = 0x6546;
            }
            0x6546 => {
                h.set_hl(0x000C);
                pc = 0x6549;
            }
            0x6549 => {
                b0a_441f(h);
                pc = 0x654C;
            }
            0x654C => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6551`: reads `$C825`, `$CAC0`; writes `$C906`; calls home routines `$00:$223B`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6551(h: &mut Home) {
    let mut pc: u16 = 0x6551;
    loop {
        match pc {
            0x6551 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6556;
            }
            0x6556 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0D);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.set_hl(0x000D);
                h.cp(0x1E);
                if h.carry {
                    pc = 0x657C;
                    continue;
                }
                pc = 0x6567;
            }
            0x6567 => {
                h.set_hl(0x000E);
                h.cp(0x28);
                if h.carry {
                    pc = 0x657C;
                    continue;
                }
                pc = 0x656E;
            }
            0x656E => {
                h.cp(0x32);
                if h.carry {
                    pc = 0x657F;
                    continue;
                }
                pc = 0x6572;
            }
            0x6572 => {
                h.set_hl(0x000F);
                h.cp(0x50);
                if h.carry {
                    pc = 0x657C;
                    continue;
                }
                pc = 0x6579;
            }
            0x6579 => {
                h.set_hl(0x0010);
                pc = 0x657C;
            }
            0x657C => {
                b0a_441f(h);
                pc = 0x657F;
            }
            0x657F => {
                h.a = 0x0F;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6585`: reads `$C825`, `$CAC0`; calls home routines `$00:$223B`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6585(h: &mut Home) {
    let mut pc: u16 = 0x6585;
    loop {
        match pc {
            0x6585 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x658A;
            }
            0x658A => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.set_hl(0x0013);
                h.and(0x01);
                if h.zero {
                    pc = 0x659E;
                    continue;
                }
                pc = 0x659B;
            }
            0x659B => {
                h.set_hl(0x0014);
                pc = 0x659E;
            }
            0x659E => {
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$65A6`: reads `$C825`, `$CAC0`; calls home routines `$00:$223B`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_65a6(h: &mut Home) {
    let mut pc: u16 = 0x65A6;
    loop {
        match pc {
            0x65A6 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x65AB;
            }
            0x65AB => {
                h.set_hl(0x0015);
                b0a_441f(h);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x02);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$65C1`: reads `$C825`; writes `$C905`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_65c1(h: &mut Home) {
    let mut pc: u16 = 0x65C1;
    loop {
        match pc {
            0x65C1 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x65C6;
            }
            0x65C6 => {
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$65D2`: calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_65d2(h: &mut Home) {
    h.set_hl(0x0005);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$65DD`: reads `$C825`; calls `$0A:$40E5`, `$0A:$6268`, `$0A:$65F0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_65dd(h: &mut Home) {
    let mut pc: u16 = 0x65DD;
    loop {
        match pc {
            0x65DD => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x65E2;
            }
            0x65E2 => {
                b0a_6268(h);
                b0a_65f0(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$65F0`: reads `$C8DC`; calls `$0A:$40B4`, `$0A:$4323`, `$0A:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_65f0(h: &mut Home) {
    h.set_de(0x79ED);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x6653);
    h.a = h.rd(0xC8DC);
    b0a_43e2(h);
}

/// `$0A:$6603`: reads `$C846`, `$C8DC`; writes `$C8DD`, `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$0A:$40E5`, `$0A:$42CA`, `$0A:$441F`, `$0A:$6268`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6603(h: &mut Home) {
    let mut pc: u16 = 0x6603;
    loop {
        match pc {
            0x6603 => {
                h.set_de(0x6653);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6628;
                    continue;
                }
                pc = 0x6615;
            }
            0x6615 => {
                b0a_6268(h);
                b0a_40e5(h);
                h.set_hl(0x0003);
                b0a_441f(h);
                h.a = 0x02;
                h.wr(0xC906, h.a);
                pc = 0x6652;
                continue;
            }
            0x6628 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6652;
                    continue;
                }
                pc = 0x6630;
            }
            0x6630 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x6649;
                    continue;
                }
                pc = 0x663C;
            }
            0x663C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6652;
                continue;
            }
            0x6649 => {
                h.a = 0x03;
                h.wr(0xC906, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                pc = 0x6652;
            }
            0x6652 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6659`: reads `$C8E2`, `$C8E3`; writes `$C8EC`, `$CAC0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6659(h: &mut Home) {
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.set_hl(0xC0D8);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xCAC0, h.a);
    h.set_hl(0x0701);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$0A:$667C`: writes `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$0A:$40E5`, `$0A:$441F`, `$0A:$61F2`, `$0A:$621C`, `$0A:$6268`, `$0A:$6287`, `$0A:$62E8`, `$0A:$65F0`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_667c(h: &mut Home) {
    h.set_de(0x2E13);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b0a_61f2(h);
    b0a_621c(h);
    b0a_6287(h);
    b0a_62e8(h);
    h.set_hl(0x0005);
    b0a_441f(h);
    b0a_6268(h);
    b0a_65f0(h);
    b0a_40e5(h);
    h.a = 0x0B;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$0A:$66AA`: reads `$C825`, `$CAC0`; writes `$C906`, `$DA31`; calls home routines `$00:$223B`; calls `$0A:$441F`, `$0A:$66ED`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_66aa(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x66AA;
    loop {
        match pc {
            0x66AA => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x66AF;
            }
            0x66AF => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xDA31, h.a);
                h.wr(0xDA31, h.a);
                h.set_hl(0x0301);
                h.call_out(0x0010);
                h.set_hl(0xDA42);
                let v = h.a;
                h.xor(v);
                b0a_66ed(h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB29);
                dispatch_home("record_ptr", h);
                let v = h.a;
                h.xor(v);
                b0a_66ed(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.cp(h.b);
                if h.zero {
                    pc = 0x66E7;
                    continue;
                }
                pc = 0x66DC;
            }
            0x66DC => {
                h.set_hl(0x0011);
                if h.carry {
                    pc = 0x66E4;
                    continue;
                }
                pc = 0x66E1;
            }
            0x66E1 => {
                h.set_hl(0x0012);
                pc = 0x66E4;
            }
            0x66E4 => {
                b0a_441f(h);
                pc = 0x66E7;
            }
            0x66E7 => {
                h.a = 0x07;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$66ED`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_66ed(h: &mut Home) {
    let mut pc: u16 = 0x66ED;
    loop {
        match pc {
            0x66ED => {
                h.b = 0x1B;
                pc = 0x66EF;
            }
            0x66EF => {
                let v = h.rd(h.hl());
                h.add(v);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x66EF;
                    continue;
                }
                pc = 0x66F4;
            }
            0x66F4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$66F5`: reads `$C906`; dispatches through `rst $00` jump tables of 11 entries; calls `$0A:$670F`, `$0A:$672F`, `$0A:$6764`, `$0A:$67BD`, `$0A:$6829`, `$0A:$6851`, `$0A:$68AE`, `$0A:$68F8` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_66f5(h: &mut Home) {
    let mut pc: u16 = 0x66F5;
    loop {
        match pc {
            0x66F5 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x66F9);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x670F => {
                b0a_670f(h);
                return;
            }
            0x672F => {
                b0a_672f(h);
                return;
            }
            0x6764 => {
                b0a_6764(h);
                return;
            }
            0x67BD => {
                b0a_67bd(h);
                return;
            }
            0x6829 => {
                b0a_6829(h);
                return;
            }
            0x6851 => {
                b0a_6851(h);
                return;
            }
            0x68AE => {
                b0a_68ae(h);
                return;
            }
            0x68F8 => {
                b0a_68f8(h);
                return;
            }
            0x6908 => {
                b0a_6908(h);
                return;
            }
            0x6919 => {
                b0a_6919(h);
                return;
            }
            0x6923 => {
                b0a_6923(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$670F`: writes `$C905`; calls `$0A:$441F`, `$0A:$61F2`, `$0A:$621C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_670f(h: &mut Home) {
    let mut pc: u16 = 0x670F;
    loop {
        match pc {
            0x670F => {
                b0a_61f2(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6721;
                    continue;
                }
                pc = 0x6715;
            }
            0x6715 => {
                h.set_hl(0x0017);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            0x6721 => {
                b0a_621c(h);
                h.set_hl(0x0016);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$672F`: reads `$C825`; calls `$0A:$40E5`, `$0A:$6287`, `$0A:$62E8`, `$0A:$6745`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_672f(h: &mut Home) {
    let mut pc: u16 = 0x672F;
    loop {
        match pc {
            0x672F => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6734;
            }
            0x6734 => {
                b0a_6287(h);
                b0a_62e8(h);
                b0a_6745(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6745`: reads `$C8E9`; calls `$0A:$40B4`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43C0`, `$0A:$6101`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6745(h: &mut Home) {
    b0a_41ef(h);
    b0a_6101(h);
    h.set_de(0x781F);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x67B1);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b0a_43c0(h);
}

/// `$0A:$6764`: reads `$C846`, `$C8E9`; writes `$C8DD`, `$C905`; calls home routines `$00:$1B2C`; calls `$0A:$4241`, `$0A:$441F`, `$0A:$6287`, `$0A:$62E8`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6764(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6764;
    loop {
        match pc {
            0x6764 => {
                h.set_de(0x67B1);
                h.set_hl(0xC8E2);
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b0a_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x6786;
                    continue;
                }
                pc = 0x6780;
            }
            0x6780 => {
                b0a_6287(h);
                b0a_62e8(h);
                pc = 0x6786;
            }
            0x6786 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x679A;
                    continue;
                }
                pc = 0x678D;
            }
            0x678D => {
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x67B0;
                continue;
            }
            0x679A => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x67B0;
                    continue;
                }
                pc = 0x67A2;
            }
            0x67A2 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xC8DD, h.a);
                pc = 0x67B0;
            }
            0x67B0 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$67BD`: reads `$C8E2`, `$C8E3`, `$CAC0`; writes `$C8DE`, `$C8E4`, `$C8E5`, `$C8E6`, `$CAC0`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$09C7`, `$00:$1DBE`, `$00:$223B`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_67bd(h: &mut Home) {
    let mut pc: u16 = 0x67BD;
    loop {
        match pc {
            0x67BD => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB23);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.a = 0x32;
                dispatch_home("mul_a_c", h);
                h.a = h.l;
                h.add(0x64);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.e = 0x00;
                h.a = h.l;
                h.sub(0x9F);
                h.a = h.h;
                h.sbc(0x86);
                h.a = h.e;
                h.sbc(0x01);
                if h.carry {
                    pc = 0x67FF;
                    continue;
                }
                pc = 0x67FA;
            }
            0x67FA => {
                h.set_hl(0x869F);
                h.e = 0x01;
                pc = 0x67FF;
            }
            0x67FF => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                h.a = h.e;
                h.wr(0xFFD7, h.a);
                h.a = h.l;
                h.wr(0xC8E4, h.a);
                h.a = h.h;
                h.wr(0xC8E5, h.a);
                h.a = h.e;
                h.wr(0xC8E6, h.a);
                h.set_hl(0xC180);
                dispatch_home("decimal_24", h);
                h.set_hl(0x0018);
                b0a_441f(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DE, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6829`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$0A:$40E5`, `$0A:$683E`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6829(h: &mut Home) {
    let mut pc: u16 = 0x6829;
    loop {
        match pc {
            0x6829 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x682E;
            }
            0x682E => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b0a_683e(h);
                b0a_40e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$683E`: reads `$C8DE`; calls `$0A:$40B4`, `$0A:$4323`, `$0A:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_683e(h: &mut Home) {
    h.set_de(0x79ED);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x68A8);
    h.a = h.rd(0xC8DE);
    b0a_43e2(h);
}

/// `$0A:$6851`: reads `$C846`, `$C8DE`; writes `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$0A:$40E5`, `$0A:$42CA`, `$0A:$441F`, `$0A:$6745`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6851(h: &mut Home) {
    let mut pc: u16 = 0x6851;
    loop {
        match pc {
            0x6851 => {
                h.set_de(0x68A8);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6881;
                    continue;
                }
                pc = 0x6863;
            }
            0x6863 => {
                b0a_6745(h);
                b0a_40e5(h);
                h.set_hl(0x0016);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x68A7;
                continue;
            }
            0x6881 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x68A7;
                    continue;
                }
                pc = 0x6889;
            }
            0x6889 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x68A3;
                    continue;
                }
                pc = 0x6895;
            }
            0x6895 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x09;
                h.wr(0xC906, h.a);
                pc = 0x68A7;
                continue;
            }
            0x68A3 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x68A7;
            }
            0x68A7 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$68AE`: reads `$C8E4`, `$C8E5`, `$C8E6`, `$CA4B`, `$CA4C`, `$CA4D`, `$CAC0`; calls home routines `$00:$223B`, `$00:$2424`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_68ae(h: &mut Home) {
    let mut pc: u16 = 0x68AE;
    loop {
        match pc {
            0x68AE => {
                h.set_hl(0xC8E4);
                h.a = h.rd(0xCA4B);
                let v = h.rd(h.hl());
                h.sub(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4C);
                let v = h.rd(h.hl());
                h.sbc(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4D);
                let v = h.rd(h.hl());
                h.sbc(v);
                if !h.carry {
                    pc = 0x68D1;
                    continue;
                }
                pc = 0x68C1;
            }
            0x68C1 => {
                h.set_hl(0x001C);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x68F7;
                continue;
            }
            0x68D1 => {
                h.a = h.rd(0xC8E4);
                h.l = h.a;
                h.a = h.rd(0xC8E5);
                h.h = h.a;
                h.a = h.rd(0xC8E6);
                h.e = h.a;
                dispatch_home("counter_sub_ca4b", h);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.xor(0x01);
                h.wr(h.hl(), h.a);
                h.set_hl(0x001A);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x68F7;
            }
            0x68F7 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$68F8`: reads `$C825`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_68f8(h: &mut Home) {
    let mut pc: u16 = 0x68F8;
    loop {
        match pc {
            0x68F8 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x68FD;
            }
            0x68FD => {
                h.set_hl(0x001B);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6908`: reads `$C825`; writes `$C905`; calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6908(h: &mut Home) {
    let mut pc: u16 = 0x6908;
    loop {
        match pc {
            0x6908 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x690D;
            }
            0x690D => {
                h.set_hl(0x0001);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6919`: writes `$C8EC`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6919(h: &mut Home) {
    h.set_hl(0x0701);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$0A:$6923`: reads `$C8E4`, `$C8E5`, `$C8E6`; writes `$C8EC`, `$C906`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$09C7`, `$00:$1577`; calls `$0A:$40E5`, `$0A:$441F`, `$0A:$61F2`, `$0A:$621C`, `$0A:$6287`, `$0A:$62E8`, `$0A:$6745`, `$0A:$683E`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6923(h: &mut Home) {
    h.set_de(0x2E13);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b0a_61f2(h);
    b0a_621c(h);
    b0a_6287(h);
    b0a_62e8(h);
    h.a = h.rd(0xC8E4);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xC8E5);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xC8E6);
    h.wr(0xFFD7, h.a);
    h.set_hl(0xC180);
    dispatch_home("decimal_24", h);
    h.set_hl(0x0018);
    b0a_441f(h);
    b0a_6745(h);
    b0a_683e(h);
    b0a_40e5(h);
    h.a = 0x05;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$0A:$6966`: reads `$C905`; dispatches through `rst $00` jump tables of 5 entries; calls `$0A:$6974`, `$0A:$69D1`, `$0A:$69F8`, `$0A:$6A48`, `$0A:$6A5A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6966(h: &mut Home) {
    let mut pc: u16 = 0x6966;
    loop {
        match pc {
            0x6966 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x696A);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x6974 => {
                b0a_6974(h);
                return;
            }
            0x69D1 => {
                b0a_69d1(h);
                return;
            }
            0x69F8 => {
                b0a_69f8(h);
                return;
            }
            0x6A48 => {
                b0a_6a48(h);
                return;
            }
            0x6A5A => {
                b0a_6a5a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6974`: reads `$FFB7`, `$FFBB`; writes `$C83C`, `$C909`, `$C90A`, `$FFD4`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$0A:$4028`, `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6974(h: &mut Home) {
    h.set_hl(0xFFB7);
    b0a_4028(h);
    h.set_hl(0xFFBB);
    b0a_4028(h);
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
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
    h.wr(0xC909, h.a);
    h.a = h.h;
    h.wr(0xC90A, h.a);
    b0a_41ef(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_40e5(h);
    h.set_de(0x2E12);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b0a_4323(h);
    h.a = 0x40;
    h.wr(0xFFD4, h.a);
    h.a = 0x00;
    h.wr(0xC83C, h.a);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$69D1`: calls `$0A:$40E5`, `$0A:$41EF`, `$0A:$69DF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_69d1(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    b0a_41ef(h);
    b0a_69df(h);
    b0a_40e5(h);
}

/// `$0A:$69DF`: reads `$C8DA`; calls `$0A:$40B4`, `$0A:$4323`, `$0A:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_69df(h: &mut Home) {
    h.set_de(0x6F3C);
    b0a_40b4(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x6A42);
    h.a = h.rd(0xC8DA);
    b0a_43e2(h);
}

/// `$0A:$69F8`: reads `$C846`; writes `$C906`, `$C907`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$0A:$42CA`, `$0A:$6A50`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_69f8(h: &mut Home) {
    let mut pc: u16 = 0x69F8;
    loop {
        match pc {
            0x69F8 => {
                h.set_de(0x6A42);
                h.set_hl(0xC8DA);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x6A0C;
                    continue;
                }
                pc = 0x6A0A;
            }
            0x6A0A => {
                b0a_6a50(h);
                return;
            }
            0x6A0C => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6A41;
                    continue;
                }
                pc = 0x6A13;
            }
            0x6A13 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.wr(0xC907, h.a);
                h.set_hl(0xC8DB);
                h.set_bc(0x0007);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                pc = 0x6A41;
                continue;
            }
            0x6A41 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6A48`: reads `$C907`; dispatches through `rst $00` jump tables of 2 entries; calls `$0A:$6A50`, `$0A:$6A7E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6a48(h: &mut Home) {
    let mut pc: u16 = 0x6A48;
    loop {
        match pc {
            0x6A48 => {
                h.a = h.rd(0xC907);
                h.set_hl(0x6A4C);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x6A50 => {
                b0a_6a50(h);
                return;
            }
            0x6A7E => {
                b0a_6a7e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6A50` (also entered at `$0A:$6A5A`): reads `$C825`; writes `$C83C`, `$C8EC`, `$C905`, `$FFD3`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6a50(h: &mut Home) {
    let mut pc: u16 = 0x6A50;
    loop {
        match pc {
            0x6A50 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6A55;
            }
            0x6A55 => {
                h.a = 0x01;
                h.wr(0xC83C, h.a);
                b0a_41ef(h);
                h.set_de(0x2E07);
                b0a_40b4(h);
                b0a_40e5(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
                h.a = 0x80;
                h.wr(0xFFD3, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6A5A`: writes `$C8EC`, `$C905`, `$FFD3`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6a5a(h: &mut Home) {
    b0a_41ef(h);
    h.set_de(0x2E07);
    b0a_40b4(h);
    b0a_40e5(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
    h.a = 0x80;
    h.wr(0xFFD3, h.a);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.rd(h.hl()) | (1 << 0);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
    h.set_hl(0x0103);
    h.call_out(0x0010);
}

/// `$0A:$6A7E`: reads `$C906`; dispatches through `rst $00` jump tables of 11 entries; calls `$0A:$6A98`, `$0A:$6B00`, `$0A:$6C6E`, `$0A:$6CF9`, `$0A:$6D04`, `$0A:$6D48`, `$0A:$6DA6`, `$0A:$6DCF` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6a7e(h: &mut Home) {
    let mut pc: u16 = 0x6A7E;
    loop {
        match pc {
            0x6A7E => {
                h.a = h.rd(0xC906);
                h.set_hl(0x6A82);
                h.add(h.a);
                h.add(h.l);
                h.l = h.a;
                h.a = 0;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = h.hl();
                continue;
            }
            0x6A98 => {
                b0a_6a98(h);
                return;
            }
            0x6B00 => {
                b0a_6b00(h);
                return;
            }
            0x6C6E => {
                b0a_6c6e(h);
                return;
            }
            0x6CF9 => {
                b0a_6cf9(h);
                return;
            }
            0x6D04 => {
                b0a_6d04(h);
                return;
            }
            0x6D48 => {
                b0a_6d48(h);
                return;
            }
            0x6DA6 => {
                b0a_6da6(h);
                return;
            }
            0x6DCF => {
                b0a_6dcf(h);
                return;
            }
            0x6E53 => {
                b0a_6e53(h);
                return;
            }
            0x6E77 => {
                b0a_6e77(h);
                return;
            }
            0x6E9A => {
                b0a_6e9a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6A98`: reads `$CA40`, `$CA8D`; writes `$C906`, `$CA8D`; calls `$0A:$441F`, `$0A:$6ACD`, `$0A:$6AD5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6a98(h: &mut Home) {
    let mut pc: u16 = 0x6A98;
    loop {
        match pc {
            0x6A98 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x03);
                if h.zero {
                    pc = 0x6ABC;
                    continue;
                }
                pc = 0x6A9F;
            }
            0x6A9F => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xCA8D, h.a);
                h.set_hl(0xCA8D);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xCA40);
                h.wr(h.hl(), h.a);
                h.set_hl(0x001F);
                b0a_441f(h);
                h.a = 0x0A;
                h.wr(0xC906, h.a);
                return;
            }
            0x6ABC => {
                b0a_6acd(h);
                b0a_6ad5(h);
                h.set_hl(0x0019);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6ACD`: reads `$CA8D`; writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6acd(h: &mut Home) {
    h.a = h.rd(0xCA8D);
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.wr(0xC8E9, h.a);
}

/// `$0A:$6AD5`: reads `$CA40`, `$CA8E`, `$CA8F`, `$CA90`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6ad5(h: &mut Home) {
    let mut pc: u16 = 0x6AD5;
    loop {
        match pc {
            0x6AD5 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.a = h.rd(0xCA8E);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6AFB;
                    continue;
                }
                pc = 0x6AEA;
            }
            0x6AEA => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA8F);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6AFB;
                    continue;
                }
                pc = 0x6AF2;
            }
            0x6AF2 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA90);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6AFB;
                    continue;
                }
                pc = 0x6AFA;
            }
            0x6AFA => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x6AFB;
            }
            0x6AFB => {
                h.a = h.rd(0xCA40);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6B00`: reads `$C825`; calls `$0A:$6B13`, `$0A:$6B38`, `$0A:$6BBC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6b00(h: &mut Home) {
    let mut pc: u16 = 0x6B00;
    loop {
        match pc {
            0x6B00 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6B05;
            }
            0x6B05 => {
                b0a_6bbc(h);
                b0a_6b38(h);
                b0a_6b13(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6B13`: reads `$C8DB`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43E2`, `$0A:$69DF`, `$0A:$6B82`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6b13(h: &mut Home) {
    b0a_41ef(h);
    b0a_69df(h);
    h.set_de(0x75F3);
    b0a_40b4(h);
    h.set_de(0x76E5);
    b0a_40b4(h);
    b0a_6b82(h);
    b0a_4323(h);
    h.set_de(0x6CEF);
    h.a = h.rd(0xC8DB);
    b0a_43e2(h);
    b0a_40e5(h);
}

/// `$0A:$6B38` (also entered at `$0A:$6B47`): calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$4153`, `$0A:$6B47`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6b38(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6B38;
    loop {
        match pc {
            0x6B38 => {
                h.set_de(0xC0D8);
                h.set_hl(0x9610);
                b0a_6b47(h);
                b0a_6b47(h);
                b0a_6b47(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6B68;
                    continue;
                }
                pc = 0x6B4E;
            }
            0x6B4E => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_4153(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x6B68 => {
                h.b = 0x20;
                pc = 0x6B6A;
            }
            0x6B6A => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6B6A;
                    continue;
                }
                pc = 0x6B76;
            }
            0x6B76 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6B47`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$4153`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6b47(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6B47;
    loop {
        match pc {
            0x6B47 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6B68;
                    continue;
                }
                pc = 0x6B4E;
            }
            0x6B4E => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_4153(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x6B68 => {
                h.b = 0x20;
                pc = 0x6B6A;
            }
            0x6B6A => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6B6A;
                    continue;
                }
                pc = 0x6B76;
            }
            0x6B76 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6B82`: reads `$C8DB`; calls home routines `$00:$223B`; calls `$0A:$4058`, `$0A:$6027`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6b82(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6B82;
    loop {
        match pc {
            0x6B82 => {
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x00CA);
                b0a_4058(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                b0a_6027(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    return;
                }
                pc = 0x6BB2;
            }
            0x6BB2 => {
                h.set_hl(0x00D2);
                b0a_4058(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6BBC`: reads `$C8DB`; calls home routines `$00:$223B`; calls `$0A:$6BE1`, `$0A:$6C33`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6bbc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xC8DB);
    h.and(0x7F);
    h.set_de(0xC0D8);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0x9710);
    b0a_6c33(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCACC);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.set_hl(0x9750);
    b0a_6be1(h);
}

/// `$0A:$6BE1`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6be1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.and(0x01);
    h.add(0xA7);
    h.wr(0xC180, h.a);
    h.a = 0xF0;
    h.wr(0xC181, h.a);
    h.a = h.rd(0xC827);
    h.c = h.a;
    h.a = h.rd(0xC828);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.rd(0xC829);
    h.c = h.a;
    h.a = h.rd(0xC82A);
    h.b = h.a;
    st.push(h.bc());
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_de(0x0101);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
}

/// `$0A:$6C33`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$0A:$4153`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6c33(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6C33;
    loop {
        match pc {
            0x6C33 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6C54;
                    continue;
                }
                pc = 0x6C3A;
            }
            0x6C3A => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b0a_4153(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x6C54 => {
                h.b = 0x20;
                pc = 0x6C56;
            }
            0x6C56 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6C56;
                    continue;
                }
                pc = 0x6C62;
            }
            0x6C62 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6C6E`: reads `$C0DB`, `$C825`, `$C846`, `$C8DB`, `$C8E9`; writes `$C8DC`, `$C8E8`, `$C905`, `$CAC0`; calls home routines `$00:$0C80`, `$00:$1B2C`, `$00:$223B`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$42CA`, `$0A:$441F`, `$0A:$6B82`, `$0A:$6BBC`; hands off to `$0C80`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6c6e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6C6E;
    loop {
        match pc {
            0x6C6E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6C73;
            }
            0x6C73 => {
                h.set_de(0x6CEF);
                h.set_hl(0xC8DB);
                h.a = h.rd(0xC8E9);
                h.b = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b0a_42ca(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DB);
                h.and(0x7F);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0x7F);
                h.cp(h.b);
                if h.zero {
                    pc = 0x6C9E;
                    continue;
                }
                pc = 0x6C8F;
            }
            0x6C8F => {
                b0a_6bbc(h);
                h.set_de(0x76E5);
                b0a_40b4(h);
                b0a_6b82(h);
                b0a_40e5(h);
                pc = 0x6C9E;
            }
            0x6C9E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6CC4;
                    continue;
                }
                pc = 0x6CA6;
            }
            0x6CA6 => {
                h.a = h.rd(0xC0DB);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.set_hl(0x0018);
                b0a_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x6CEE;
                continue;
            }
            0x6CC4 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6CEE;
                    continue;
                }
                pc = 0x6CCC;
            }
            0x6CCC => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                h.wr(0xC8E8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6CEE;
            }
            0x6CEE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6CF9`: calls `$0A:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6cf9(h: &mut Home) {
    h.set_hl(0x001A);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$6D04`: reads `$C825`; calls `$0A:$6D11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6d04(h: &mut Home) {
    let mut pc: u16 = 0x6D04;
    loop {
        match pc {
            0x6D04 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6D09;
            }
            0x6D09 => {
                b0a_6d11(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6D11`: reads `$C8DB`, `$C8DC`; calls `$0A:$40B4`, `$0A:$40E5`, `$0A:$41EF`, `$0A:$4323`, `$0A:$43E2`, `$0A:$69DF`, `$0A:$6B82`, `$0A:$6BBC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6d11(h: &mut Home) {
    b0a_6bbc(h);
    b0a_41ef(h);
    b0a_69df(h);
    h.set_de(0x75F3);
    b0a_40b4(h);
    h.set_de(0x76E5);
    b0a_40b4(h);
    b0a_6b82(h);
    h.set_de(0x6CEF);
    h.a = h.rd(0xC8DB);
    b0a_43e2(h);
    h.set_de(0x7463);
    b0a_40b4(h);
    b0a_4323(h);
    h.set_de(0x6DA0);
    h.a = h.rd(0xC8DC);
    b0a_43e2(h);
    b0a_40e5(h);
}

/// `$0A:$6D48`: reads `$C846`, `$C8DC`; writes `$C8DD`, `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$0A:$42CA`, `$0A:$441F`, `$0A:$6B13`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6d48(h: &mut Home) {
    let mut pc: u16 = 0x6D48;
    loop {
        match pc {
            0x6D48 => {
                h.set_de(0x6DA0);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b0a_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6D75;
                    continue;
                }
                pc = 0x6D5A;
            }
            0x6D5A => {
                b0a_6b13(h);
                h.set_hl(0x0019);
                b0a_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x6D9F;
                continue;
            }
            0x6D75 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6D9F;
                    continue;
                }
                pc = 0x6D7D;
            }
            0x6D7D => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x6D97;
                    continue;
                }
                pc = 0x6D89;
            }
            0x6D89 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x08;
                h.wr(0xC906, h.a);
                pc = 0x6D9F;
                continue;
            }
            0x6D97 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                pc = 0x6D9F;
            }
            0x6D9F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6DA6`: reads `$C8DB`; calls home routines `$00:$0C80`, `$00:$223B`; calls `$0A:$441F`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6da6(h: &mut Home) {
    h.set_hl(0xC0D8);
    h.a = h.rd(0xC8DB);
    h.and(0x7F);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(0xCAC2);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0xC180);
    h.call_out(0x0C80);
    h.set_hl(0x001B);
    b0a_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$0A:$6DCF`: reads `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C825`, `$C8DB`; calls home routines `$00:$223B`; calls `$0A:$6E3F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6dcf(h: &mut Home) {
    let mut pc: u16 = 0x6DCF;
    loop {
        match pc {
            0x6DCF => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6DD4;
            }
            0x6DD4 => {
                h.a = h.rd(0xC0D8);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x02);
                h.a = h.rd(0xC0D9);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x02);
                h.a = h.rd(0xC0DA);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x02);
                h.a = h.rd(0xC0DB);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x02);
                h.set_hl(0xC0D8);
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x01);
                h.set_de(0xCA8E);
                h.a = h.rd(0xC0D8);
                b0a_6e3f(h);
                h.a = h.rd(0xC0D9);
                b0a_6e3f(h);
                h.a = h.rd(0xC0DA);
                b0a_6e3f(h);
                h.a = h.rd(0xC0DB);
                b0a_6e3f(h);
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6E3F`: calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6e3f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6E3F;
    loop {
        match pc {
            0x6E3F => {
                h.b = h.a;
                st.push(h.bc());
                st.push(h.de());
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x6E52;
                    continue;
                }
                pc = 0x6E4F;
            }
            0x6E4F => {
                h.a = h.b;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                pc = 0x6E52;
            }
            0x6E52 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0A:$6E53`: reads `$C8DB`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6e53(h: &mut Home) {
    h.set_hl(0xC0D8);
    h.a = h.l;
    h.wr(0xC930, h.a);
    h.a = h.h;
    h.wr(0xC931, h.a);
    h.a = h.rd(0xC8DB);
    h.and(0x7F);
    h.a = h.a;
    h.wr(0xC932, h.a);
    h.a = h.rd(0xC8E9);
    h.wr(0xC933, h.a);
    h.set_hl(0x0701);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$0A:$6E77`: writes `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$0A:$441F`, `$0A:$6B38`, `$0A:$6D11`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6e77(h: &mut Home) {
    h.set_de(0x2E12);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    b0a_6b38(h);
    b0a_6d11(h);
    h.set_hl(0x001A);
    b0a_441f(h);
    h.a = 0x05;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$0A:$6E9A`: reads `$C825`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0a_6e9a(h: &mut Home) {
    let mut pc: u16 = 0x6E9A;
    loop {
        match pc {
            0x6E9A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6E9F;
            }
            0x6E9F => {
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b0a_4003" => b0a_4003(h),
        "b0a_4027" => b0a_4027(h),
        "b0a_4028" => b0a_4028(h),
        "b0a_4035" => b0a_4035(h),
        "b0a_4044" => b0a_4044(h),
        "b0a_4058" => b0a_4058(h),
        "b0a_4061" => b0a_4061(h),
        "b0a_40b4" => b0a_40b4(h),
        "b0a_40e5" => b0a_40e5(h),
        "b0a_411a" => b0a_411a(h),
        "b0a_4153" => b0a_4153(h),
        "b0a_41ef" => b0a_41ef(h),
        "b0a_4241" => b0a_4241(h),
        "b0a_42ca" => b0a_42ca(h),
        "b0a_4323" => b0a_4323(h),
        "b0a_4328" => b0a_4328(h),
        "b0a_4387" => b0a_4387(h),
        "b0a_43c0" => b0a_43c0(h),
        "b0a_43e2" => b0a_43e2(h),
        "b0a_441f" => b0a_441f(h),
        "b0a_443b" => b0a_443b(h),
        "b0a_448a" => b0a_448a(h),
        "b0a_449d" => b0a_449d(h),
        "b0a_44b6" => b0a_44b6(h),
        "b0a_450e" => b0a_450e(h),
        "b0a_4516" => b0a_4516(h),
        "b0a_4538" => b0a_4538(h),
        "b0a_455e" => b0a_455e(h),
        "b0a_4572" => b0a_4572(h),
        "b0a_459c" => b0a_459c(h),
        "b0a_45d2" => b0a_45d2(h),
        "b0a_45e5" => b0a_45e5(h),
        "b0a_4610" => b0a_4610(h),
        "b0a_462a" => b0a_462a(h),
        "b0a_46c9" => b0a_46c9(h),
        "b0a_474b" => b0a_474b(h),
        "b0a_479d" => b0a_479d(h),
        "b0a_482b" => b0a_482b(h),
        "b0a_4836" => b0a_4836(h),
        "b0a_4843" => b0a_4843(h),
        "b0a_487d" => b0a_487d(h),
        "b0a_491a" => b0a_491a(h),
        "b0a_4925" => b0a_4925(h),
        "b0a_4949" => b0a_4949(h),
        "b0a_498e" => b0a_498e(h),
        "b0a_49ab" => b0a_49ab(h),
        "b0a_49cf" => b0a_49cf(h),
        "b0a_4b1b" => b0a_4b1b(h),
        "b0a_4b46" => b0a_4b46(h),
        "b0a_4b81" => b0a_4b81(h),
        "b0a_4b9e" => b0a_4b9e(h),
        "b0a_4ba2" => b0a_4ba2(h),
        "b0a_4bd1" => b0a_4bd1(h),
        "b0a_4c3c" => b0a_4c3c(h),
        "b0a_4c4a" => b0a_4c4a(h),
        "b0a_4c81" => b0a_4c81(h),
        "b0a_4cd3" => b0a_4cd3(h),
        "b0a_4cdd" => b0a_4cdd(h),
        "b0a_4ce2" => b0a_4ce2(h),
        "b0a_4d04" => b0a_4d04(h),
        "b0a_4d3c" => b0a_4d3c(h),
        "b0a_4d4d" => b0a_4d4d(h),
        "b0a_4d77" => b0a_4d77(h),
        "b0a_4dad" => b0a_4dad(h),
        "b0a_4dc0" => b0a_4dc0(h),
        "b0a_4deb" => b0a_4deb(h),
        "b0a_4e05" => b0a_4e05(h),
        "b0a_4e40" => b0a_4e40(h),
        "b0a_4e55" => b0a_4e55(h),
        "b0a_4e81" => b0a_4e81(h),
        "b0a_4ed3" => b0a_4ed3(h),
        "b0a_4f14" => b0a_4f14(h),
        "b0a_4fb4" => b0a_4fb4(h),
        "b0a_4fbf" => b0a_4fbf(h),
        "b0a_4fcc" => b0a_4fcc(h),
        "b0a_50a0" => b0a_50a0(h),
        "b0a_50b1" => b0a_50b1(h),
        "b0a_50e4" => b0a_50e4(h),
        "b0a_5120" => b0a_5120(h),
        "b0a_5133" => b0a_5133(h),
        "b0a_515e" => b0a_515e(h),
        "b0a_517c" => b0a_517c(h),
        "b0a_5195" => b0a_5195(h),
        "b0a_51c1" => b0a_51c1(h),
        "b0a_5231" => b0a_5231(h),
        "b0a_52e9" => b0a_52e9(h),
        "b0a_52f4" => b0a_52f4(h),
        "b0a_5301" => b0a_5301(h),
        "b0a_55c7" => b0a_55c7(h),
        "b0a_55d1" => b0a_55d1(h),
        "b0a_55e0" => b0a_55e0(h),
        "b0a_55fd" => b0a_55fd(h),
        "b0a_5621" => b0a_5621(h),
        "b0a_57b0" => b0a_57b0(h),
        "b0a_57b9" => b0a_57b9(h),
        "b0a_57e4" => b0a_57e4(h),
        "b0a_584e" => b0a_584e(h),
        "b0a_5868" => b0a_5868(h),
        "b0a_5893" => b0a_5893(h),
        "b0a_58ed" => b0a_58ed(h),
        "b0a_5907" => b0a_5907(h),
        "b0a_5927" => b0a_5927(h),
        "b0a_5947" => b0a_5947(h),
        "b0a_5971" => b0a_5971(h),
        "b0a_59a7" => b0a_59a7(h),
        "b0a_59ba" => b0a_59ba(h),
        "b0a_59d9" => b0a_59d9(h),
        "b0a_59fd" => b0a_59fd(h),
        "b0a_5a41" => b0a_5a41(h),
        "b0a_5a5b" => b0a_5a5b(h),
        "b0a_5af1" => b0a_5af1(h),
        "b0a_5b46" => b0a_5b46(h),
        "b0a_5b7c" => b0a_5b7c(h),
        "b0a_5b9b" => b0a_5b9b(h),
        "b0a_5c4c" => b0a_5c4c(h),
        "b0a_5c51" => b0a_5c51(h),
        "b0a_5c56" => b0a_5c56(h),
        "b0a_5d51" => b0a_5d51(h),
        "b0a_5d62" => b0a_5d62(h),
        "b0a_5d8d" => b0a_5d8d(h),
        "b0a_5e1e" => b0a_5e1e(h),
        "b0a_5f49" => b0a_5f49(h),
        "b0a_5f65" => b0a_5f65(h),
        "b0a_5fbc" => b0a_5fbc(h),
        "b0a_5fcc" => b0a_5fcc(h),
        "b0a_6027" => b0a_6027(h),
        "b0a_6043" => b0a_6043(h),
        "b0a_6058" => b0a_6058(h),
        "b0a_605e" => b0a_605e(h),
        "b0a_606d" => b0a_606d(h),
        "b0a_6082" => b0a_6082(h),
        "b0a_60a3" => b0a_60a3(h),
        "b0a_60ee" => b0a_60ee(h),
        "b0a_6101" => b0a_6101(h),
        "b0a_6138" => b0a_6138(h),
        "b0a_618e" => b0a_618e(h),
        "b0a_6198" => b0a_6198(h),
        "b0a_61ae" => b0a_61ae(h),
        "b0a_61d2" => b0a_61d2(h),
        "b0a_61f2" => b0a_61f2(h),
        "b0a_621c" => b0a_621c(h),
        "b0a_6252" => b0a_6252(h),
        "b0a_6268" => b0a_6268(h),
        "b0a_6287" => b0a_6287(h),
        "b0a_62a4" => b0a_62a4(h),
        "b0a_62e8" => b0a_62e8(h),
        "b0a_6302" => b0a_6302(h),
        "b0a_6398" => b0a_6398(h),
        "b0a_63f7" => b0a_63f7(h),
        "b0a_645f" => b0a_645f(h),
        "b0a_6518" => b0a_6518(h),
        "b0a_6551" => b0a_6551(h),
        "b0a_6585" => b0a_6585(h),
        "b0a_65a6" => b0a_65a6(h),
        "b0a_65c1" => b0a_65c1(h),
        "b0a_65d2" => b0a_65d2(h),
        "b0a_65dd" => b0a_65dd(h),
        "b0a_65f0" => b0a_65f0(h),
        "b0a_6603" => b0a_6603(h),
        "b0a_6659" => b0a_6659(h),
        "b0a_667c" => b0a_667c(h),
        "b0a_66aa" => b0a_66aa(h),
        "b0a_66ed" => b0a_66ed(h),
        "b0a_66f5" => b0a_66f5(h),
        "b0a_670f" => b0a_670f(h),
        "b0a_672f" => b0a_672f(h),
        "b0a_6745" => b0a_6745(h),
        "b0a_6764" => b0a_6764(h),
        "b0a_67bd" => b0a_67bd(h),
        "b0a_6829" => b0a_6829(h),
        "b0a_683e" => b0a_683e(h),
        "b0a_6851" => b0a_6851(h),
        "b0a_68ae" => b0a_68ae(h),
        "b0a_68f8" => b0a_68f8(h),
        "b0a_6908" => b0a_6908(h),
        "b0a_6919" => b0a_6919(h),
        "b0a_6923" => b0a_6923(h),
        "b0a_6966" => b0a_6966(h),
        "b0a_6974" => b0a_6974(h),
        "b0a_69d1" => b0a_69d1(h),
        "b0a_69df" => b0a_69df(h),
        "b0a_69f8" => b0a_69f8(h),
        "b0a_6a48" => b0a_6a48(h),
        "b0a_6a50" => b0a_6a50(h),
        "b0a_6a5a" => b0a_6a5a(h),
        "b0a_6a7e" => b0a_6a7e(h),
        "b0a_6a98" => b0a_6a98(h),
        "b0a_6acd" => b0a_6acd(h),
        "b0a_6ad5" => b0a_6ad5(h),
        "b0a_6b00" => b0a_6b00(h),
        "b0a_6b13" => b0a_6b13(h),
        "b0a_6b38" => b0a_6b38(h),
        "b0a_6b47" => b0a_6b47(h),
        "b0a_6b82" => b0a_6b82(h),
        "b0a_6bbc" => b0a_6bbc(h),
        "b0a_6be1" => b0a_6be1(h),
        "b0a_6c33" => b0a_6c33(h),
        "b0a_6c6e" => b0a_6c6e(h),
        "b0a_6cf9" => b0a_6cf9(h),
        "b0a_6d04" => b0a_6d04(h),
        "b0a_6d11" => b0a_6d11(h),
        "b0a_6d48" => b0a_6d48(h),
        "b0a_6da6" => b0a_6da6(h),
        "b0a_6dcf" => b0a_6dcf(h),
        "b0a_6e3f" => b0a_6e3f(h),
        "b0a_6e53" => b0a_6e53(h),
        "b0a_6e77" => b0a_6e77(h),
        "b0a_6e9a" => b0a_6e9a(h),
        _ => return false,
    }
    true
}
