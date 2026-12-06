//! Bank `$09` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank09.py` runs each routine against the ROM bytes.

#![allow(clippy::self_assignment, clippy::almost_swapped, dead_code)]

use crate::home_cpu::Home;
use crate::home_routines::dispatch as home_dispatch;

fn dispatch_home(name: &str, h: &mut Home) {
    home_dispatch(name, h);
}

/// `$09:$4005`: the service-menu dispatcher: `$C8EF` selects one of 16 services (bazaar, vault, arena registration, gate list, naming, ...); reads `$C8EF`; dispatches through `rst $00` jump tables of 16 entries; calls `$09:$4029`, `$09:$402E`, `$09:$4033`, `$09:$45F3`, `$09:$4EF9`, `$09:$5B64`, `$09:$5ECA`, `$09:$6120`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4005(h: &mut Home) {
    let mut pc: u16 = 0x4005;
    loop {
        match pc {
            0x4005 => {
                h.a = h.rd(0xC8EF);
                h.set_hl(0x4009);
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
            0x4029 => {
                b09_4029(h);
                return;
            }
            0x402E => {
                b09_402e(h);
                return;
            }
            0x4033 => {
                b09_4033(h);
                return;
            }
            0x45F3 => {
                b09_45f3(h);
                return;
            }
            0x4EF9 => {
                b09_4ef9(h);
                return;
            }
            0x5B64 => {
                b09_5b64(h);
                return;
            }
            0x5ECA => {
                b09_5eca(h);
                return;
            }
            0x6120 => {
                b09_6120(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4029`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4029(h: &mut Home) {
    h.set_hl(0x0A00);
    h.call_out(0x0010);
}

/// `$09:$402E`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_402e(h: &mut Home) {
    h.set_hl(0x1200);
    h.call_out(0x0010);
}

/// `$09:$4033`: writes `$C905`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4033(h: &mut Home) {
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
}

/// `$09:$403D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_403d(h: &mut Home) {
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

/// `$09:$404A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_404a(h: &mut Home) {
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

/// `$09:$4059`: reads `$C909`, `$C90A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4059(h: &mut Home) {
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

/// `$09:$406D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_406d(h: &mut Home) {
    h.a = h.l;
    h.add(0x00);
    h.l = h.a;
    h.a = h.h;
    h.adc(0xC5);
    h.h = h.a;
}

/// `$09:$4076`: calls `$09:$404A`, `$09:$4059`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4076(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4076;
    loop {
        match pc {
            0x4076 => {
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                b09_4059(h);
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x408B;
                    continue;
                }
                pc = 0x4084;
            }
            0x4084 => {
                h.b = h.a;
                pc = 0x4085;
            }
            0x4085 => {
                b09_404a(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4085;
                    continue;
                }
                pc = 0x408B;
            }
            0x408B => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$40C9`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$09:$406D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_40c9(h: &mut Home) {
    let mut pc: u16 = 0x40C9;
    loop {
        match pc {
            0x40C9 => {
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                b09_406d(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                pc = 0x40D8;
            }
            0x40D8 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x40DD;
            }
            0x40DD => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x40F7;
                    continue;
                }
                pc = 0x40E1;
            }
            0x40E1 => {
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
                pc = 0x40D8;
                continue;
            }
            0x40F7 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x40D8;
                continue;
            }
            _ => return,
        }
    }
}

/// `$09:$40FA`: reads `$C909`, `$C90A`; calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_40fa(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x40FA;
    loop {
        match pc {
            0x40FA => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                h.set_de(0xC500);
                h.c = 0x12;
                pc = 0x4107;
            }
            0x4107 => {
                h.b = 0x20;
                st.push(h.hl());
                pc = 0x410A;
            }
            0x410A => {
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
                    pc = 0x410A;
                    continue;
                }
                pc = 0x411E;
            }
            0x411E => {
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
                    pc = 0x4107;
                    continue;
                }
                pc = 0x412E;
            }
            0x412E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$412F`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_412f(h: &mut Home) {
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

/// `$09:$4168`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$0C80`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4168(h: &mut Home) {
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

/// `$09:$41B6`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_41b6(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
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

/// `$09:$4204`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4204(h: &mut Home) {
    let mut pc: u16 = 0x4204;
    loop {
        match pc {
            0x4204 => {
                h.set_hl(0xC500);
                h.set_de(0xC300);
                h.set_bc(0x0200);
                pc = 0x420D;
            }
            0x420D => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x420D;
                    continue;
                }
                pc = 0x4215;
            }
            0x4215 => {
                h.set_de(0xC1C0);
                h.c = 0x02;
                pc = 0x421A;
            }
            0x421A => {
                h.b = 0x14;
                pc = 0x421C;
            }
            0x421C => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x421C;
                    continue;
                }
                pc = 0x4222;
            }
            0x4222 => {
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
                    pc = 0x421A;
                    continue;
                }
                pc = 0x4235;
            }
            0x4235 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4236`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4236(h: &mut Home) {
    let mut pc: u16 = 0x4236;
    loop {
        match pc {
            0x4236 => {
                h.set_hl(0xC500);
                h.set_bc(0x0240);
                pc = 0x423C;
            }
            0x423C => {
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x423C;
                    continue;
                }
                pc = 0x4244;
            }
            0x4244 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4256` (also entered at `$09:$42F1`): reads `$C825`, `$C846`, `$C847`, `$C8E1`, `$DF0D`; writes `$C8E1`, `$C90C`, `$DF0D`; calls home routines `$00:$1DFB`; calls `$09:$442F`, `$09:$448E`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4256(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4256;
    loop {
        match pc {
            0x4256 => {
                h.a = h.c;
                h.wr(0xC8E1, h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42CF;
                    continue;
                }
                pc = 0x4263;
            }
            0x4263 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x428C;
                    continue;
                }
                pc = 0x426A;
            }
            0x426A => {
                h.a = h.rd(0xDF0D);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x01);
                h.wr(0xDF0D, h.a);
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
                    pc = 0x42B3;
                    continue;
                }
                pc = 0x4288;
            }
            0x4288 => {
                h.a = h.c;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x42B3;
                continue;
            }
            0x428C => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x42CF;
                    continue;
                }
                pc = 0x4293;
            }
            0x4293 => {
                h.a = h.rd(0xDF0D);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x01);
                h.wr(0xDF0D, h.a);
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
                    pc = 0x42B3;
                    continue;
                }
                pc = 0x42B1;
            }
            0x42B1 => {
                h.a = 0x00;
                pc = 0x42B3;
            }
            0x42B3 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                h.cp(h.c);
                if !h.zero {
                    pc = 0x4312;
                    continue;
                }
                pc = 0x42B8;
            }
            0x42B8 => {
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
                    pc = 0x4312;
                    continue;
                }
                pc = 0x42C8;
            }
            0x42C8 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    pc = 0x4312;
                    continue;
                }
                pc = 0x42CC;
            }
            0x42CC => {
                h.wr(h.hl(), h.a);
                pc = 0x4312;
                continue;
            }
            0x42CF => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b09_448e(h);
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
                    pc = 0x42F1;
                    continue;
                }
                pc = 0x42EC;
            }
            0x42EC => {
                h.a = h.rd(0xC8E1);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.b = h.a;
                pc = 0x42F1;
            }
            0x42F1 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4303;
                    continue;
                }
                pc = 0x42FA;
            }
            0x42FA => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x4311;
                    continue;
                }
                pc = 0x42FF;
            }
            0x42FF => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x4311;
                continue;
            }
            0x4303 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x431A;
                    continue;
                }
                pc = 0x430A;
            }
            0x430A => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x4311;
                    continue;
                }
                pc = 0x430F;
            }
            0x430F => {
                h.a = 0x00;
                pc = 0x4311;
            }
            0x4311 => {
                h.wr(h.hl(), h.a);
                pc = 0x4312;
            }
            0x4312 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90C, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x431A;
            }
            0x431A => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4323;
                    continue;
                }
                pc = 0x4321;
            }
            0x4321 => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x4323;
            }
            0x4323 => {
                h.a = h.rd(h.hl());
                b09_442f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$42F1`: reads `$C846`, `$C847`; writes `$C90C`; calls `$09:$442F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_42f1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x42F1;
    loop {
        match pc {
            0x42F1 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4303;
                    continue;
                }
                pc = 0x42FA;
            }
            0x42FA => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x4311;
                    continue;
                }
                pc = 0x42FF;
            }
            0x42FF => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x4311;
                continue;
            }
            0x4303 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x431A;
                    continue;
                }
                pc = 0x430A;
            }
            0x430A => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x4311;
                    continue;
                }
                pc = 0x430F;
            }
            0x430F => {
                h.a = 0x00;
                pc = 0x4311;
            }
            0x4311 => {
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
                pc = 0x431A;
            }
            0x431A => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4323;
                    continue;
                }
                pc = 0x4321;
            }
            0x4321 => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x4323;
            }
            0x4323 => {
                h.a = h.rd(h.hl());
                b09_442f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$434A`: reads `$C846`, `$C847`, `$FFD7`; writes `$C90C`, `$FFD7`; calls `$09:$43B7`, `$09:$43FE`, `$09:$456D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_434a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x434A;
    loop {
        match pc {
            0x434A => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.c;
                h.wr(0xFFD7, h.a);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4360;
                    continue;
                }
                pc = 0x4356;
            }
            0x4356 => {
                h.a = 0x10;
                h.wr(0xC90C, h.a);
                b09_43b7(h);
                pc = 0x4394;
                continue;
            }
            0x4360 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4371;
                    continue;
                }
                pc = 0x4367;
            }
            0x4367 => {
                h.a = 0x10;
                h.wr(0xC90C, h.a);
                b09_43fe(h);
                pc = 0x4394;
                continue;
            }
            0x4371 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x4381;
                    continue;
                }
                pc = 0x4378;
            }
            0x4378 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x438F;
                    continue;
                }
                pc = 0x437D;
            }
            0x437D => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x438F;
                continue;
            }
            0x4381 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x4398;
                    continue;
                }
                pc = 0x4388;
            }
            0x4388 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x438F;
                    continue;
                }
                pc = 0x438D;
            }
            0x438D => {
                h.a = 0x00;
                pc = 0x438F;
            }
            0x438F => {
                h.wr(h.hl(), h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC90C, h.a);
                pc = 0x4394;
            }
            0x4394 => {
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x4398;
            }
            0x4398 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x43A1;
                    continue;
                }
                pc = 0x439F;
            }
            0x439F => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x43A1;
            }
            0x43A1 => {
                h.a = h.rd(0xFFD7);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                h.set_hl(h.hl().wrapping_sub(1));
                if !h.carry {
                    pc = 0x43AA;
                    continue;
                }
                pc = 0x43A8;
            }
            0x43A8 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                pc = 0x43AA;
            }
            0x43AA => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x43B1;
                    continue;
                }
                pc = 0x43AF;
            }
            0x43AF => {
                h.wr(h.hl(), 0x01);
                pc = 0x43B1;
            }
            0x43B1 => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                b09_456d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$43B7`: calls home routines `$00:$20AD`; calls `$09:$43E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_43b7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43B7;
    loop {
        match pc {
            0x43B7 => {
                st.push(h.de());
                h.a = h.rd(h.hl());
                st.push(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0xC0A0);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(h.hl());
                h.set_de(0xC0A0);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.and(0x0F);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(h.de(), h.a);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x43DB;
                    continue;
                }
                pc = 0x43D8;
            }
            0x43D8 => {
                h.a = 0x09;
                h.wr(h.de(), h.a);
                pc = 0x43DB;
            }
            0x43DB => {
                b09_43e9(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x43E1;
            }
            0x43E1 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x43E4;
            }
            0x43E4 => {
                h.a = 0x09;
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$43E9`: reads `$C0A0`, `$C0A1`; calls home routines `$00:$1DBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_43e9(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.a = h.rd(0xC0A0);
    h.and(0x0F);
    h.c = 0x0A;
    dispatch_home("mul_a_c", h);
    h.a = h.rd(0xC0A1);
    h.and(0x0F);
    h.add(h.l);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_sub(1));
}

/// `$09:$43FE`: calls home routines `$00:$20AD`; calls `$09:$43E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_43fe(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43FE;
    loop {
        match pc {
            0x43FE => {
                st.push(h.de());
                h.a = h.rd(h.hl());
                st.push(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0xC0A0);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_de(0xC0A1);
                h.a = h.rd(h.hl());
                h.set_de(0xC0A0);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.and(0x0F);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.de(), h.a);
                h.cp(0x0A);
                if !h.zero {
                    pc = 0x4425;
                    continue;
                }
                pc = 0x4422;
            }
            0x4422 => {
                h.a = 0x00;
                h.wr(h.de(), h.a);
                pc = 0x4425;
            }
            0x4425 => {
                b09_43e9(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$442A`: writes `$C90C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_442a(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC90C, h.a);
}

/// `$09:$442F`: reads `$C90C`, `$FFD5`, `$FFD6`; writes `$C90C`, `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$09:$4076`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_442f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x442F;
    loop {
        match pc {
            0x442F => {
                h.c = h.a;
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4444;
                    continue;
                }
                pc = 0x4434;
            }
            0x4434 => {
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
                pc = 0x4444;
            }
            0x4444 => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x4447;
            }
            0x4447 => {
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
                pc = 0x4451;
            }
            0x4451 => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b09_4076(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x4477;
                    continue;
                }
                pc = 0x4466;
            }
            0x4466 => {
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4477;
                    continue;
                }
                pc = 0x446C;
            }
            0x446C => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x4477;
                    continue;
                }
                pc = 0x4475;
            }
            0x4475 => {
                h.a = 0xE8;
                pc = 0x4477;
            }
            0x4477 => {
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
                pc = 0x4447;
                continue;
            }
            _ => return,
        }
    }
}

/// `$09:$448E`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$09:$44DB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_448e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x448E;
    loop {
        match pc {
            0x448E => {
                h.a = h.b;
                h.cp(h.c);
                if !h.carry {
                    return;
                }
                pc = 0x4491;
            }
            0x4491 => {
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
                pc = 0x449F;
            }
            0x449F => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                h.a = h.c;
                h.and(0x7F);
                h.cp(0x09);
                if h.zero {
                    pc = 0x44B6;
                    continue;
                }
                pc = 0x44AD;
            }
            0x44AD => {
                h.add(0xF1);
                b09_44db(h);
                h.a = 0xEE;
                pc = 0x44BD;
                continue;
            }
            0x44B6 => {
                h.a = 0xF0;
                b09_44db(h);
                h.a = 0xF1;
                pc = 0x44BD;
            }
            0x44BD => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFFD5);
                h.sub(0x01);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xFFD6);
                h.sbc(0x00);
                h.wr(0xFFD6, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                b09_44db(h);
                h.a = h.rd(0xFFD5);
                h.add(0x01);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.wr(0xFFD6, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$44DB`: reads `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$09:$4076`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_44db(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.a = h.rd(0xFFD5);
    h.l = h.a;
    h.a = h.rd(0xFFD6);
    h.h = h.a;
    st.push(h.de());
    st.push(h.bc());
    b09_4076(h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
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
}

/// `$09:$44FF` (also entered at `$09:$4530`): reads `$C90C`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$09:$4076`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_44ff(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x44FF;
    loop {
        match pc {
            0x44FF => {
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
                    pc = 0x4518;
                    continue;
                }
                pc = 0x4516;
            }
            0x4516 => {
                h.a = 0xE7;
                pc = 0x4518;
            }
            0x4518 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.carry {
                    pc = 0x452F;
                    continue;
                }
                pc = 0x451C;
            }
            0x451C => {
                h.a = h.rd(h.bc());
                h.cp(0x09);
                if h.zero {
                    pc = 0x4529;
                    continue;
                }
                pc = 0x4521;
            }
            0x4521 => {
                h.add(0xF1);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = 0xEE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x452F;
                continue;
            }
            0x4529 => {
                h.a = 0xF0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = 0xF1;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x452F;
            }
            0x452F => {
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
                b09_4076(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x455B;
                    continue;
                }
                pc = 0x4550;
            }
            0x4550 => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x455B;
                    continue;
                }
                pc = 0x4559;
            }
            0x4559 => {
                h.a = 0xE8;
                pc = 0x455B;
            }
            0x455B => {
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

/// `$09:$4530`: reads `$C90C`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$09:$4076`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4530(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4530;
    loop {
        match pc {
            0x4530 => {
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
                b09_4076(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x455B;
                    continue;
                }
                pc = 0x4550;
            }
            0x4550 => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x455B;
                    continue;
                }
                pc = 0x4559;
            }
            0x4559 => {
                h.a = 0xE8;
                pc = 0x455B;
            }
            0x455B => {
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

/// `$09:$456D`: reads `$C90C`, `$FFD5`, `$FFD6`; writes `$C90C`, `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`, `$00:$20AD`; calls `$09:$4076`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_456d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x456D;
    loop {
        match pc {
            0x456D => {
                h.c = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.de());
                st.push(h.bc());
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0xC0A0);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4590;
                    continue;
                }
                pc = 0x4580;
            }
            0x4580 => {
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
                pc = 0x4590;
            }
            0x4590 => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x4593;
            }
            0x4593 => {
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
                pc = 0x459D;
            }
            0x459D => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b09_4076(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x45BD;
                    continue;
                }
                pc = 0x45B2;
            }
            0x45B2 => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x45BD;
                    continue;
                }
                pc = 0x45BB;
            }
            0x45BB => {
                h.a = 0xE6;
                pc = 0x45BD;
            }
            0x45BD => {
                h.cp(0xE0);
                if !h.zero {
                    pc = 0x45CE;
                    continue;
                }
                pc = 0x45C1;
            }
            0x45C1 => {
                st.push(h.hl());
                h.a = h.b;
                h.set_hl(0xC0A0);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x45CE;
            }
            0x45CE => {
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
                pc = 0x4593;
                continue;
            }
            _ => return,
        }
    }
}

/// `$09:$45E5`: reads `$C8F0`, `$C8F1`; calls home routines `$00:$0AD9`; hands off to `$0AD9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_45e5(h: &mut Home) {
    h.a = h.rd(0xC8F0);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC8F1);
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x0AD9);
}

/// `$09:$45F3`: bazaar service 0 (the GreatTree shop), `src/shop.rs`; reads `$C905`; dispatches through `rst $00` jump tables of 5 entries; calls `$09:$4601`, `$09:$464C`, `$09:$4691`, `$09:$46E7`, `$09:$46F1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_45f3(h: &mut Home) {
    let mut pc: u16 = 0x45F3;
    loop {
        match pc {
            0x45F3 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x45F7);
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
            0x4601 => {
                b09_4601(h);
                return;
            }
            0x464C => {
                b09_464c(h);
                return;
            }
            0x4691 => {
                b09_4691(h);
                return;
            }
            0x46E7 => {
                b09_46e7(h);
                return;
            }
            0x46F1 => {
                b09_46f1(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4601`: reads `$FFB7`, `$FFBB`; writes `$C909`, `$C90A`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$09:$403D`, `$09:$4204`, `$09:$442A`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4601(h: &mut Home) {
    h.set_hl(0xFFB7);
    b09_403d(h);
    h.set_hl(0xFFBB);
    b09_403d(h);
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
    b09_4204(h);
    h.set_de(0x2E0E);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b09_442a(h);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$464C`: calls `$09:$40FA`, `$09:$4204`, `$09:$465A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_464c(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    b09_4204(h);
    b09_465a(h);
    b09_40fa(h);
}

/// `$09:$465A`: reads `$C8DA`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`, `$09:$40C9`, `$09:$442A`, `$09:$4530`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_465a(h: &mut Home) {
    h.set_de(0x6F3C);
    b09_40c9(h);
    h.set_de(0x6F1F);
    b09_40c9(h);
    h.set_de(0x2E07);
    b09_40c9(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b09_406d(h);
    h.call_out(0x1FB9);
    b09_442a(h);
    h.set_de(0x46DF);
    h.a = h.rd(0xC8DA);
    b09_4530(h);
}

/// `$09:$4691`: reads `$C846`; writes `$C906`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$09:$42F1`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4691(h: &mut Home) {
    let mut pc: u16 = 0x4691;
    loop {
        match pc {
            0x4691 => {
                h.set_de(0x46DF);
                h.set_hl(0xC8DA);
                h.b = 0x03;
                b09_42f1(h);
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x46AD;
                    continue;
                }
                pc = 0x46A3;
            }
            0x46A3 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x46DE;
                continue;
            }
            0x46AD => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x46DE;
                    continue;
                }
                pc = 0x46B4;
            }
            0x46B4 => {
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
                pc = 0x46DE;
                continue;
            }
            0x46DE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$46E7`: reads `$C8DA`; dispatches through `rst $00` jump tables of 3 entries; calls `$09:$46F1`, `$09:$4707`, `$09:$4AEB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_46e7(h: &mut Home) {
    let mut pc: u16 = 0x46E7;
    loop {
        match pc {
            0x46E7 => {
                h.a = h.rd(0xC8DA);
                h.set_hl(0x46EB);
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
            0x46F1 => {
                b09_46f1(h);
                return;
            }
            0x4707 => {
                b09_4707(h);
                return;
            }
            0x4AEB => {
                b09_4aeb(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$46F1`: writes `$C905`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_46f1(h: &mut Home) {
    b09_4204(h);
    h.set_de(0x2E07);
    b09_40c9(h);
    b09_40fa(h);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
}

/// `$09:$4707`: reads `$C906`; dispatches through `rst $00` jump tables of 11 entries; calls `$09:$4721`, `$09:$4795`, `$09:$4890`, `$09:$48F8`, `$09:$4908`, `$09:$494C`, `$09:$4993`, `$09:$49FA` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4707(h: &mut Home) {
    let mut pc: u16 = 0x4707;
    loop {
        match pc {
            0x4707 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x470B);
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
            0x4721 => {
                b09_4721(h);
                return;
            }
            0x4795 => {
                b09_4795(h);
                return;
            }
            0x4890 => {
                b09_4890(h);
                return;
            }
            0x48F8 => {
                b09_48f8(h);
                return;
            }
            0x4908 => {
                b09_4908(h);
                return;
            }
            0x494C => {
                b09_494c(h);
                return;
            }
            0x4993 => {
                b09_4993(h);
                return;
            }
            0x49FA => {
                b09_49fa(h);
                return;
            }
            0x4A1E => {
                b09_4a1e(h);
                return;
            }
            0x4A6A => {
                b09_4a6a(h);
                return;
            }
            0x4ACA => {
                b09_4aca(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4721`: reads `$C925`, `$C968`; calls home routines `$00:$12C7`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4721(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4721;
    loop {
        match pc {
            0x4721 => {
                h.set_hl(0x0003);
                b09_45e5(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC968);
                h.set_hl(0x478C);
                h.cp(0x50);
                if h.zero {
                    pc = 0x4754;
                    continue;
                }
                pc = 0x4735;
            }
            0x4735 => {
                h.a = h.rd(0xC925);
                h.set_hl(0x476B);
                h.cp(0x00);
                if h.zero {
                    pc = 0x4754;
                    continue;
                }
                pc = 0x473F;
            }
            0x473F => {
                h.set_hl(0x4774);
                h.cp(0x02);
                if h.zero {
                    pc = 0x4754;
                    continue;
                }
                pc = 0x4746;
            }
            0x4746 => {
                h.set_hl(0x477D);
                h.cp(0x04);
                if h.zero {
                    pc = 0x4754;
                    continue;
                }
                pc = 0x474D;
            }
            0x474D => {
                h.set_hl(0x4784);
                h.cp(0x05);
                if h.zero {
                    pc = 0x4754;
                    continue;
                }
                pc = 0x4754;
            }
            0x4754 => {
                st.push(h.hl());
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                let v = h.a;
                h.xor(v);
                dispatch_home("fill_bc", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_de(0xC0D8);
                pc = 0x4763;
            }
            0x4763 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4769;
            }
            0x4769 => {
                pc = 0x4763;
                continue;
            }
            _ => return,
        }
    }
}

/// `$09:$4795`: reads `$C825`; calls `$09:$47A8`, `$09:$47CD`, `$09:$4875`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4795(h: &mut Home) {
    let mut pc: u16 = 0x4795;
    loop {
        match pc {
            0x4795 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x479A;
            }
            0x479A => {
                b09_4875(h);
                b09_47cd(h);
                b09_47a8(h);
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

/// `$09:$47A8`: reads `$C8E9`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$465A`, `$09:$480A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_47a8(h: &mut Home) {
    b09_4204(h);
    b09_465a(h);
    h.set_de(0x6F7D);
    b09_40c9(h);
    b09_480a(h);
    b09_442a(h);
    h.set_de(0x48EC);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    b09_40fa(h);
}

/// `$09:$47CD` (also entered at `$09:$47E7`): reads `$C8E3`; writes `$C822`, `$C823`; calls `$09:$412F`, `$09:$47E7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_47cd(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x47CD;
    loop {
        match pc {
            0x47CD => {
                h.set_de(0xC0D8);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x8800);
                b09_47e7(h);
                b09_47e7(h);
                b09_47e7(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x47F0;
                    continue;
                }
                pc = 0x47EE;
            }
            0x47EE => {
                h.a = 0x00;
                pc = 0x47F0;
            }
            0x47F0 => {
                h.wr(0xC823, h.a);
                h.a = 0x08;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                b09_412f(h);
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

/// `$09:$47E7`: writes `$C822`, `$C823`; calls `$09:$412F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_47e7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x47E7;
    loop {
        match pc {
            0x47E7 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x47F0;
                    continue;
                }
                pc = 0x47EE;
            }
            0x47EE => {
                h.a = 0x00;
                pc = 0x47F0;
            }
            0x47F0 => {
                h.wr(0xC823, h.a);
                h.a = 0x08;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                b09_412f(h);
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

/// `$09:$480A` (also entered at `$09:$4824`): reads `$C8E3`, `$DA63`, `$DA64`; writes `$DA5E`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`, `$09:$4824`; hands off to `$1FB9`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_480a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x480A;
    loop {
        match pc {
            0x480A => {
                h.set_de(0xC0D8);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x00AD);
                b09_4824(h);
                b09_4824(h);
                b09_4824(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0x00);
                if h.zero {
                    pc = 0x482F;
                    continue;
                }
                pc = 0x482B;
            }
            0x482B => {
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x483C;
                    continue;
                }
                pc = 0x482F;
            }
            0x482F => {
                b09_406d(h);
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
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4869;
                continue;
            }
            0x483C => {
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.wr(0xDA5E, h.a);
                h.set_hl(0x0302);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b09_406d(h);
                h.a = h.rd(0xDA63);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xDA64);
                h.wr(0xFFD6, h.a);
                h.a = 0x00;
                h.wr(0xFFD7, h.a);
                h.call_out(0x1FB9);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                b09_406d(h);
                h.wr(h.hl(), 0xDD);
                pc = 0x4869;
            }
            0x4869 => {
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

/// `$09:$4824`: reads `$DA63`, `$DA64`; writes `$DA5E`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`; hands off to `$1FB9`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4824(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4824;
    loop {
        match pc {
            0x4824 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0x00);
                if h.zero {
                    pc = 0x482F;
                    continue;
                }
                pc = 0x482B;
            }
            0x482B => {
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x483C;
                    continue;
                }
                pc = 0x482F;
            }
            0x482F => {
                b09_406d(h);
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
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4869;
                continue;
            }
            0x483C => {
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.wr(0xDA5E, h.a);
                h.set_hl(0x0302);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b09_406d(h);
                h.a = h.rd(0xDA63);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xDA64);
                h.wr(0xFFD6, h.a);
                h.a = 0x00;
                h.wr(0xFFD7, h.a);
                h.call_out(0x1FB9);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                b09_406d(h);
                h.wr(h.hl(), 0xDD);
                pc = 0x4869;
            }
            0x4869 => {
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

/// `$09:$4875`: writes `$C8E9`; calls `$09:$4880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4875(h: &mut Home) {
    h.set_hl(0xC0D8);
    b09_4880(h);
    h.a = h.c;
    h.wr(0xC8E9, h.a);
}

/// `$09:$4880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4880(h: &mut Home) {
    let mut pc: u16 = 0x4880;
    loop {
        match pc {
            0x4880 => {
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4884;
            }
            0x4884 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x4888;
            }
            0x4888 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x488B;
            }
            0x488B => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4884;
                    continue;
                }
                pc = 0x488F;
            }
            0x488F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4890`: reads `$C846`, `$C8E9`; writes `$C8DD`, `$C905`; calls home routines `$00:$1B2C`; calls `$09:$40FA`, `$09:$4256`, `$09:$45E5`, `$09:$47CD`, `$09:$480A`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4890(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4890;
    loop {
        match pc {
            0x4890 => {
                h.set_de(0x48EC);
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
                b09_4256(h);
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
                    pc = 0x48B1;
                    continue;
                }
                pc = 0x48B1;
            }
            0x48B1 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x48B8;
            }
            0x48B8 => {
                b09_47cd(h);
                b09_480a(h);
                b09_40fa(h);
                pc = 0x48C1;
            }
            0x48C1 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x48D5;
                    continue;
                }
                pc = 0x48C8;
            }
            0x48C8 => {
                h.set_hl(0x0001);
                b09_45e5(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x48EB;
                continue;
            }
            0x48D5 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x48EB;
                    continue;
                }
                pc = 0x48DD;
            }
            0x48DD => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xC8DD, h.a);
                pc = 0x48EB;
            }
            0x48EB => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$48F8`: writes `$C8DC`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_48f8(h: &mut Home) {
    h.set_hl(0x0005);
    b09_45e5(h);
    h.a = 0x01;
    h.wr(0xC8DC, h.a);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$4908`: reads `$C825`; calls `$09:$4915`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4908(h: &mut Home) {
    let mut pc: u16 = 0x4908;
    loop {
        match pc {
            0x4908 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x490D;
            }
            0x490D => {
                b09_4915(h);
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

/// `$09:$4915`: reads `$C8E9`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$456D`, `$09:$465A`, `$09:$480A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4915(h: &mut Home) {
    b09_4204(h);
    b09_465a(h);
    h.set_de(0x6F7D);
    b09_40c9(h);
    b09_480a(h);
    h.set_de(0x48EC);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    h.set_de(0x7033);
    b09_40c9(h);
    b09_442a(h);
    h.set_de(0x498D);
    h.set_hl(0xC8DC);
    h.b = 0x02;
    h.a = h.rd(h.hl());
    b09_456d(h);
    b09_40fa(h);
}

/// `$09:$494C`: reads `$C846`; calls home routines `$00:$1B2C`; calls `$09:$434A`, `$09:$45E5`, `$09:$47A8`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_494c(h: &mut Home) {
    let mut pc: u16 = 0x494C;
    loop {
        match pc {
            0x494C => {
                h.set_de(0x498D);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                h.c = 0x14;
                b09_434a(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x497B;
                    continue;
                }
                pc = 0x4960;
            }
            0x4960 => {
                b09_47a8(h);
                h.set_hl(0x0004);
                b09_45e5(h);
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
                pc = 0x498C;
                continue;
            }
            0x497B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x498C;
                    continue;
                }
                pc = 0x4983;
            }
            0x4983 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x498C;
            }
            0x498C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4993`: reads `$C8DD`, `$C8E2`, `$C8E3`, `$DA63`, `$DA64`; writes `$C8DE`, `$C8E4`, `$C8E5`, `$C8E6`, `$DA5E`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$097A`, `$00:$09A4`, `$00:$09C7`, `$00:$1DE6`; calls `$09:$45E5`; hands off to `$097A`, `$1DE6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4993(h: &mut Home) {
    h.set_hl(0xC0D8);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xDA5E, h.a);
    h.l = h.a;
    h.h = 0x08;
    h.set_de(0xC180);
    h.call_out(0x097A);
    h.a = h.rd(0xC8DD);
    h.set_hl(0xC190);
    dispatch_home("decimal_byte", h);
    h.set_hl(0x0302);
    h.call_out(0x0010);
    h.a = h.rd(0xDA63);
    h.c = h.a;
    h.a = h.rd(0xDA64);
    h.b = h.a;
    h.a = h.rd(0xC8DD);
    h.call_out(0x1DE6);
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
    h.set_hl(0xC1A0);
    dispatch_home("decimal_24", h);
    h.set_hl(0x0006);
    b09_45e5(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8DE, h.a);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$49FA`: reads `$C825`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$09:$40C9`, `$09:$40FA`, `$09:$442A`, `$09:$4530`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_49fa(h: &mut Home) {
    let mut pc: u16 = 0x49FA;
    loop {
        match pc {
            0x49FA => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x49FF;
            }
            0x49FF => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x6EFA);
                b09_40c9(h);
                b09_442a(h);
                h.set_de(0x4A64);
                h.a = h.rd(0xC8DE);
                b09_4530(h);
                b09_40fa(h);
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

/// `$09:$4A1E`: reads `$C846`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$09:$42F1`, `$09:$45E5`, `$09:$4915`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4a1e(h: &mut Home) {
    let mut pc: u16 = 0x4A1E;
    loop {
        match pc {
            0x4A1E => {
                h.set_de(0x4A64);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b09_42f1(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4A4B;
                    continue;
                }
                pc = 0x4A30;
            }
            0x4A30 => {
                b09_4915(h);
                h.set_hl(0x0005);
                b09_45e5(h);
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
                pc = 0x4A63;
                continue;
            }
            0x4A4B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4A63;
                    continue;
                }
                pc = 0x4A53;
            }
            0x4A53 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4A30;
                    continue;
                }
                pc = 0x4A5F;
            }
            0x4A5F => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4A63;
            }
            0x4A63 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4A6A`: reads `$C8DD`, `$C8E4`, `$C8E5`, `$C8E6`, `$CA4B`, `$CA4C`, `$CA4D`, `$DA5E`; calls home routines `$00:$2424`; calls `$09:$45E5`, `$09:$4880`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4a6a(h: &mut Home) {
    let mut pc: u16 = 0x4A6A;
    loop {
        match pc {
            0x4A6A => {
                h.set_hl(0x0305);
                h.call_out(0x0010);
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
                h.set_hl(0x0007);
                if h.carry {
                    pc = 0x4AC2;
                    continue;
                }
                pc = 0x4A84;
            }
            0x4A84 => {
                h.set_hl(0xCA51);
                b09_4880(h);
                h.a = h.rd(0xC8DD);
                h.add(h.c);
                h.cp(0x15);
                h.set_hl(0x0008);
                if !h.carry {
                    pc = 0x4AC2;
                    continue;
                }
                pc = 0x4A95;
            }
            0x4A95 => {
                h.a = h.rd(0xC8E4);
                h.l = h.a;
                h.a = h.rd(0xC8E5);
                h.h = h.a;
                h.a = h.rd(0xC8E6);
                h.e = h.a;
                dispatch_home("counter_sub_ca4b", h);
                h.set_hl(0xCA51);
                b09_4880(h);
                h.a = h.c;
                h.set_hl(0xCA51);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xC8DD);
                h.b = h.a;
                h.a = h.rd(0xDA5E);
                pc = 0x4ABB;
            }
            0x4ABB => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4ABB;
                    continue;
                }
                pc = 0x4ABF;
            }
            0x4ABF => {
                h.set_hl(0x0009);
                pc = 0x4AC2;
            }
            0x4AC2 => {
                b09_45e5(h);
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

/// `$09:$4ACA`: reads `$C825`; writes `$C906`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4aca(h: &mut Home) {
    let mut pc: u16 = 0x4ACA;
    loop {
        match pc {
            0x4ACA => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4ACF;
            }
            0x4ACF => {
                h.set_hl(0xC8DB);
                h.set_bc(0x0007);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.a = 0x00;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4AEB`: reads `$C906`; dispatches through `rst $00` jump tables of 13 entries; calls `$09:$4B09`, `$09:$4B27`, `$09:$4C81`, `$09:$4CE9`, `$09:$4CF9`, `$09:$4D6B`, `$09:$4DBB`, `$09:$4E05` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4aeb(h: &mut Home) {
    let mut pc: u16 = 0x4AEB;
    loop {
        match pc {
            0x4AEB => {
                h.a = h.rd(0xC906);
                h.set_hl(0x4AEF);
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
            0x4B09 => {
                b09_4b09(h);
                return;
            }
            0x4B27 => {
                b09_4b27(h);
                return;
            }
            0x4C81 => {
                b09_4c81(h);
                return;
            }
            0x4CE9 => {
                b09_4ce9(h);
                return;
            }
            0x4CF9 => {
                b09_4cf9(h);
                return;
            }
            0x4D6B => {
                b09_4d6b(h);
                return;
            }
            0x4DBB => {
                b09_4dbb(h);
                return;
            }
            0x4E05 => {
                b09_4e05(h);
                return;
            }
            0x4E29 => {
                b09_4e29(h);
                return;
            }
            0x4E73 => {
                b09_4e73(h);
                return;
            }
            0x4EBC => {
                b09_4ebc(h);
                return;
            }
            0x4EDD => {
                b09_4edd(h);
                return;
            }
            0x4EE8 => {
                b09_4ee8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4B09`: writes `$C906`; calls `$09:$45E5`, `$09:$4880`, `$09:$4C24`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4b09(h: &mut Home) {
    let mut pc: u16 = 0x4B09;
    loop {
        match pc {
            0x4B09 => {
                b09_4c24(h);
                h.set_hl(0xC0D8);
                b09_4880(h);
                h.a = h.c;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B1C;
                    continue;
                }
                pc = 0x4B16;
            }
            0x4B16 => {
                h.a = 0x0B;
                h.wr(0xC906, h.a);
                return;
            }
            0x4B1C => {
                h.set_hl(0x000A);
                b09_45e5(h);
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

/// `$09:$4B27`: reads `$C825`; calls `$09:$47CD`, `$09:$4875`, `$09:$4B3D`, `$09:$4C24`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4b27(h: &mut Home) {
    let mut pc: u16 = 0x4B27;
    loop {
        match pc {
            0x4B27 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4B2C;
            }
            0x4B2C => {
                b09_4c24(h);
                b09_4875(h);
                b09_47cd(h);
                b09_4b3d(h);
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

/// `$09:$4B3D`: reads `$C8E9`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$465A`, `$09:$4B62`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4b3d(h: &mut Home) {
    b09_4204(h);
    b09_465a(h);
    h.set_de(0x6F7D);
    b09_40c9(h);
    b09_4b62(h);
    b09_442a(h);
    h.set_de(0x4CDD);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    b09_40fa(h);
}

/// `$09:$4B62` (also entered at `$09:$4B7C`): reads `$C8E3`; writes `$DA5E`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`, `$09:$4B7C`, `$09:$4BC8`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4b62(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4B62;
    loop {
        match pc {
            0x4B62 => {
                h.set_de(0xC0D8);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x00AD);
                b09_4b7c(h);
                b09_4b7c(h);
                b09_4b7c(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0x00);
                if h.zero {
                    pc = 0x4B87;
                    continue;
                }
                pc = 0x4B83;
            }
            0x4B83 => {
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4B94;
                    continue;
                }
                pc = 0x4B87;
            }
            0x4B87 => {
                b09_406d(h);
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
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4BBC;
                continue;
            }
            0x4B94 => {
                st.push(h.hl());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.wr(0xDA5E, h.a);
                b09_4bc8(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                h.a = 0x00;
                h.wr(0xFFD7, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                b09_406d(h);
                h.call_out(0x1FB9);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                b09_406d(h);
                h.wr(h.hl(), 0xDD);
                pc = 0x4BBC;
            }
            0x4BBC => {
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

/// `$09:$4B7C`: writes `$DA5E`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`, `$09:$4BC8`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4b7c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4B7C;
    loop {
        match pc {
            0x4B7C => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0x00);
                if h.zero {
                    pc = 0x4B87;
                    continue;
                }
                pc = 0x4B83;
            }
            0x4B83 => {
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4B94;
                    continue;
                }
                pc = 0x4B87;
            }
            0x4B87 => {
                b09_406d(h);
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
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4BBC;
                continue;
            }
            0x4B94 => {
                st.push(h.hl());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.wr(0xDA5E, h.a);
                b09_4bc8(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                h.a = 0x00;
                h.wr(0xFFD7, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                b09_406d(h);
                h.call_out(0x1FB9);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                b09_406d(h);
                h.wr(h.hl(), 0xDD);
                pc = 0x4BBC;
            }
            0x4BBC => {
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

/// `$09:$4BC8`: the sell transaction: pays `price - floor(price / 4)`; reads `$C968`, `$DA5E`, `$DA63`, `$DA64`; calls home routines `$00:$1E0D`; hands off to `$1E0D`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4bc8(h: &mut Home) {
    let mut pc: u16 = 0x4BC8;
    loop {
        match pc {
            0x4BC8 => {
                h.set_hl(0x0302);
                h.call_out(0x0010);
                h.a = h.rd(0xDA63);
                h.l = h.a;
                h.a = h.rd(0xDA64);
                h.h = h.a;
                h.a = h.rd(0xC968);
                h.cp(0x50);
                if h.zero {
                    return;
                }
                pc = 0x4BDA;
            }
            0x4BDA => {
                h.a = h.rd(0xDA5E);
                h.cp(0x18);
                if h.zero {
                    pc = 0x4BFB;
                    continue;
                }
                pc = 0x4BE1;
            }
            0x4BE1 => {
                h.cp(0x19);
                if h.zero {
                    pc = 0x4BFB;
                    continue;
                }
                pc = 0x4BE5;
            }
            0x4BE5 => {
                h.cp(0x1A);
                if h.zero {
                    pc = 0x4BFB;
                    continue;
                }
                pc = 0x4BE9;
            }
            0x4BE9 => {
                h.cp(0x1B);
                if h.zero {
                    pc = 0x4BFB;
                    continue;
                }
                pc = 0x4BED;
            }
            0x4BED => {
                h.cp(0x1C);
                if h.zero {
                    pc = 0x4BFB;
                    continue;
                }
                pc = 0x4BF1;
            }
            0x4BF1 => {
                h.cp(0x25);
                if h.zero {
                    pc = 0x4BFB;
                    continue;
                }
                pc = 0x4BF5;
            }
            0x4BF5 => {
                h.cp(0x27);
                if h.zero {
                    pc = 0x4BFB;
                    continue;
                }
                pc = 0x4BF9;
            }
            0x4BF9 => {
                pc = 0x4C09;
                continue;
            }
            0x4BFB => {
                h.a = h.rd(0xDA63);
                h.l = h.a;
                h.a = h.rd(0xDA64);
                h.h = h.a;
                h.a = 0x0A;
                h.call_out(0x1E0D);
                return;
            }
            0x4C09 => {
                h.a = h.rd(0xDA63);
                h.l = h.a;
                h.a = h.rd(0xDA64);
                h.h = h.a;
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                h.a = h.rd(0xDA63);
                h.sub(h.l);
                h.l = h.a;
                h.a = h.rd(0xDA64);
                h.sbc(h.h);
                h.h = h.a;
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4C24`: reads `$DA6D`; writes `$DA5E`; calls home routines `$00:$12C7`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4c24(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4C24;
    loop {
        match pc {
            0x4C24 => {
                h.set_hl(0x0305);
                h.call_out(0x0010);
                h.set_hl(0xD665);
                h.set_bc(0x0030);
                let v = h.a;
                h.xor(v);
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                let v = h.a;
                h.xor(v);
                dispatch_home("fill_bc", h);
                h.set_de(0xCA51);
                h.b = 0x14;
                pc = 0x4C41;
            }
            0x4C41 => {
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4C6B;
                    continue;
                }
                pc = 0x4C45;
            }
            0x4C45 => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4C6B;
                    continue;
                }
                pc = 0x4C49;
            }
            0x4C49 => {
                h.wr(0xDA5E, h.a);
                h.set_hl(0xD665);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                st.push(h.hl());
                st.push(h.de());
                st.push(h.bc());
                h.set_hl(0x0302);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(0xDA6D);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4C68;
                    continue;
                }
                pc = 0x4C67;
            }
            0x4C67 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4C68;
            }
            0x4C68 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4C41;
                    continue;
                }
                pc = 0x4C6B;
            }
            0x4C6B => {
                h.set_hl(0xD666);
                h.set_de(0xC0D8);
                h.b = 0x2F;
                h.c = 0x01;
                pc = 0x4C75;
            }
            0x4C75 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4C7C;
                    continue;
                }
                pc = 0x4C79;
            }
            0x4C79 => {
                h.a = h.c;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                pc = 0x4C7C;
            }
            0x4C7C => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4C75;
                    continue;
                }
                pc = 0x4C80;
            }
            0x4C80 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4C81`: reads `$C846`, `$C8E9`; writes `$C8DD`, `$C905`; calls home routines `$00:$1B2C`; calls `$09:$40FA`, `$09:$4256`, `$09:$45E5`, `$09:$47CD`, `$09:$4B62`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4c81(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4C81;
    loop {
        match pc {
            0x4C81 => {
                h.set_de(0x4CDD);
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
                b09_4256(h);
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
                    pc = 0x4CA2;
                    continue;
                }
                pc = 0x4CA2;
            }
            0x4CA2 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4CB2;
                    continue;
                }
                pc = 0x4CA9;
            }
            0x4CA9 => {
                b09_47cd(h);
                b09_4b62(h);
                b09_40fa(h);
                pc = 0x4CB2;
            }
            0x4CB2 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4CC6;
                    continue;
                }
                pc = 0x4CB9;
            }
            0x4CB9 => {
                h.set_hl(0x0001);
                b09_45e5(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x4CDC;
                continue;
            }
            0x4CC6 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4CDC;
                    continue;
                }
                pc = 0x4CCE;
            }
            0x4CCE => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xC8DD, h.a);
                pc = 0x4CDC;
            }
            0x4CDC => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4CE9`: writes `$C8DC`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4ce9(h: &mut Home) {
    h.set_hl(0x000C);
    b09_45e5(h);
    h.a = 0x01;
    h.wr(0xC8DC, h.a);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$4CF9`: reads `$C825`; calls `$09:$4D06`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4cf9(h: &mut Home) {
    let mut pc: u16 = 0x4CF9;
    loop {
        match pc {
            0x4CF9 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4CFE;
            }
            0x4CFE => {
                b09_4d06(h);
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

/// `$09:$4D06`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$DA5E`; calls home routines `$00:$2082`; calls `$09:$406D`, `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$456D`, `$09:$465A` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4d06(h: &mut Home) {
    b09_4204(h);
    b09_465a(h);
    h.set_de(0x6F7D);
    b09_40c9(h);
    b09_4b62(h);
    h.set_de(0x4CDD);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    h.set_de(0x7044);
    b09_40c9(h);
    h.set_hl(0xC0D8);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xDA5E, h.a);
    h.set_hl(0xD665);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.c = h.rd(h.hl());
    h.b = 0x00;
    h.set_hl(0x0164);
    b09_406d(h);
    dispatch_home("window_decimal_bc_trim_2082", h);
    b09_442a(h);
    h.set_de(0x4DB5);
    h.set_hl(0xC8DC);
    h.b = 0x02;
    h.a = h.rd(h.hl());
    b09_456d(h);
    b09_40fa(h);
}

/// `$09:$4D6B`: reads `$C846`, `$DA5E`; calls home routines `$00:$1B2C`; calls `$09:$434A`, `$09:$4B3D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4d6b(h: &mut Home) {
    let mut pc: u16 = 0x4D6B;
    loop {
        match pc {
            0x4D6B => {
                h.set_de(0x4DB5);
                h.set_hl(0xD665);
                h.a = h.rd(0xDA5E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.c = h.rd(h.hl());
                h.b = 0x02;
                h.set_hl(0xC8DC);
                b09_434a(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4DA3;
                    continue;
                }
                pc = 0x4D8A;
            }
            0x4D8A => {
                b09_4b3d(h);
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
                pc = 0x4DB4;
                continue;
            }
            0x4DA3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4DB4;
                    continue;
                }
                pc = 0x4DAB;
            }
            0x4DAB => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4DB4;
            }
            0x4DB4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4DBB`: reads `$C8DD`, `$DA5E`; writes `$C8DE`, `$C8E4`, `$C8E5`, `$C8E6`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$097A`, `$00:$09A4`, `$00:$09C7`, `$00:$1DE6`; calls `$09:$45E5`, `$09:$4BC8`; hands off to `$097A`, `$1DE6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4dbb(h: &mut Home) {
    h.a = h.rd(0xDA5E);
    h.l = h.a;
    h.h = 0x08;
    h.set_de(0xC180);
    h.call_out(0x097A);
    h.a = h.rd(0xC8DD);
    h.set_hl(0xC190);
    dispatch_home("decimal_byte", h);
    b09_4bc8(h);
    h.c = h.l;
    h.b = h.h;
    h.a = h.rd(0xC8DD);
    h.call_out(0x1DE6);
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
    h.set_hl(0xC1A0);
    dispatch_home("decimal_24", h);
    h.set_hl(0x000D);
    b09_45e5(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8DE, h.a);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$4E05`: reads `$C825`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$09:$40C9`, `$09:$40FA`, `$09:$442A`, `$09:$4530`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4e05(h: &mut Home) {
    let mut pc: u16 = 0x4E05;
    loop {
        match pc {
            0x4E05 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4E0A;
            }
            0x4E0A => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x6EFA);
                b09_40c9(h);
                b09_442a(h);
                h.set_de(0x4E6D);
                h.a = h.rd(0xC8DE);
                b09_4530(h);
                b09_40fa(h);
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

/// `$09:$4E29`: reads `$C846`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$09:$42F1`, `$09:$4D06`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4e29(h: &mut Home) {
    let mut pc: u16 = 0x4E29;
    loop {
        match pc {
            0x4E29 => {
                h.set_de(0x4E6D);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b09_42f1(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4E54;
                    continue;
                }
                pc = 0x4E3B;
            }
            0x4E3B => {
                b09_4d06(h);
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
                pc = 0x4E6C;
                continue;
            }
            0x4E54 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4E6C;
                    continue;
                }
                pc = 0x4E5C;
            }
            0x4E5C => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4E3B;
                    continue;
                }
                pc = 0x4E68;
            }
            0x4E68 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4E6C;
            }
            0x4E6C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4E73`: reads `$C8DD`, `$C8E4`, `$C8E5`, `$C8E6`, `$CA4B`, `$CA4C`, `$CA4D`; calls home routines `$00:$241A`; calls `$09:$45E5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4e73(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4E73;
    loop {
        match pc {
            0x4E73 => {
                h.set_hl(0xC8E4);
                h.a = h.rd(0xCA4B);
                let v = h.rd(h.hl());
                h.add(v);
                h.e = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4C);
                let v = h.rd(h.hl());
                h.adc(v);
                h.d = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4D);
                let v = h.rd(h.hl());
                h.adc(v);
                h.c = h.a;
                h.a = h.e;
                h.sub(0xA0);
                h.a = h.d;
                h.sbc(0x86);
                h.a = h.c;
                h.sbc(0x01);
                h.set_hl(0x000E);
                if !h.carry {
                    pc = 0x4EB4;
                    continue;
                }
                pc = 0x4E95;
            }
            0x4E95 => {
                h.a = h.rd(0xC8E4);
                h.l = h.a;
                h.a = h.rd(0xC8E5);
                h.h = h.a;
                h.a = h.rd(0xC8E6);
                h.e = h.a;
                dispatch_home("counter_add_99999", h);
                h.a = h.rd(0xC8DD);
                h.b = h.a;
                pc = 0x4EA8;
            }
            0x4EA8 => {
                st.push(h.bc());
                h.set_hl(0x0307);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4EA8;
                    continue;
                }
                pc = 0x4EB1;
            }
            0x4EB1 => {
                h.set_hl(0x000F);
                pc = 0x4EB4;
            }
            0x4EB4 => {
                b09_45e5(h);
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

/// `$09:$4EBC`: reads `$C825`; writes `$C906`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4ebc(h: &mut Home) {
    let mut pc: u16 = 0x4EBC;
    loop {
        match pc {
            0x4EBC => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4EC1;
            }
            0x4EC1 => {
                h.set_hl(0xC8DB);
                h.set_bc(0x0007);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.a = 0x00;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4EDD`: calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4edd(h: &mut Home) {
    h.set_hl(0x000B);
    b09_45e5(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$4EE8`: reads `$C825`; writes `$C905`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4ee8(h: &mut Home) {
    let mut pc: u16 = 0x4EE8;
    loop {
        match pc {
            0x4EE8 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4EED;
            }
            0x4EED => {
                h.set_hl(0x0001);
                b09_45e5(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4EF9`: the Vault service (`src/story.rs`); reads `$C905`; dispatches through `rst $00` jump tables of 7 entries; calls `$09:$4F0B`, `$09:$4F56`, `$09:$4FB3`, `$09:$5023`, `$09:$5080`, `$09:$50E8`, `$09:$5104`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4ef9(h: &mut Home) {
    let mut pc: u16 = 0x4EF9;
    loop {
        match pc {
            0x4EF9 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x4EFD);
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
            0x4F0B => {
                b09_4f0b(h);
                return;
            }
            0x4F56 => {
                b09_4f56(h);
                return;
            }
            0x4FB3 => {
                b09_4fb3(h);
                return;
            }
            0x5023 => {
                b09_5023(h);
                return;
            }
            0x5080 => {
                b09_5080(h);
                return;
            }
            0x50E8 => {
                b09_50e8(h);
                return;
            }
            0x5104 => {
                b09_5104(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4F0B`: reads `$FFB7`, `$FFBB`; writes `$C909`, `$C90A`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$09:$403D`, `$09:$4204`, `$09:$442A`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4f0b(h: &mut Home) {
    h.set_hl(0xFFB7);
    b09_403d(h);
    h.set_hl(0xFFBB);
    b09_403d(h);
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
    b09_4204(h);
    h.set_de(0x2E0F);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b09_442a(h);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$4F56`: reads `$C825`; calls `$09:$40FA`, `$09:$4204`, `$09:$4F69`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4f56(h: &mut Home) {
    let mut pc: u16 = 0x4F56;
    loop {
        match pc {
            0x4F56 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4F5B;
            }
            0x4F5B => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b09_4204(h);
                b09_4f69(h);
                b09_40fa(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$4F69`: reads `$C8DA`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$C822`, `$C823`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`, `$09:$40C9`, `$09:$412F`, `$09:$442A`, `$09:$4530`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4f69(h: &mut Home) {
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x0B;
    h.wr(0xC823, h.a);
    h.set_hl(0x8A40);
    h.set_de(0x0C01);
    b09_412f(h);
    h.set_de(0x7838);
    b09_40c9(h);
    h.set_de(0x6F1F);
    b09_40c9(h);
    h.set_de(0x2E07);
    b09_40c9(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b09_406d(h);
    h.call_out(0x1FB9);
    b09_442a(h);
    h.set_de(0x501B);
    h.a = h.rd(0xC8DA);
    b09_4530(h);
}

/// `$09:$4FB3` (also entered at `$09:$5104`): reads `$C825`, `$C846`, `$C8DA`; writes `$C905`, `$C906`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$42F1`, `$09:$45E5`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_4fb3(h: &mut Home) {
    let mut pc: u16 = 0x4FB3;
    loop {
        match pc {
            0x4FB3 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4FB8;
            }
            0x4FB8 => {
                h.set_de(0x501B);
                h.set_hl(0xC8DA);
                h.b = 0x03;
                b09_42f1(h);
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x4FDC;
                    continue;
                }
                pc = 0x4FCA;
            }
            0x4FCA => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x501A;
                continue;
            }
            0x4FDC => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x501A;
                    continue;
                }
                pc = 0x4FE3;
            }
            0x4FE3 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DA);
                h.cp(0x82);
                if h.zero {
                    pc = 0x5104;
                    continue;
                }
                pc = 0x4FF0;
            }
            0x4FF0 => {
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
                h.set_hl(0x0003);
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                if h.zero {
                    pc = 0x5015;
                    continue;
                }
                pc = 0x5012;
            }
            0x5012 => {
                h.set_hl(0x000E);
                pc = 0x5015;
            }
            0x5015 => {
                b09_45e5(h);
                pc = 0x501A;
                continue;
            }
            0x501A => {
                return;
            }
            0x5104 => {
                b09_4204(h);
                h.set_de(0x2E07);
                b09_40c9(h);
                b09_40fa(h);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5023`: reads `$C825`; writes `$C822`, `$C823`; calls `$09:$40FA`, `$09:$412F`, `$09:$4204`, `$09:$5049`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5023(h: &mut Home) {
    let mut pc: u16 = 0x5023;
    loop {
        match pc {
            0x5023 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5028;
            }
            0x5028 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b09_4204(h);
                b09_5049(h);
                b09_40fa(h);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x0C;
                h.wr(0xC823, h.a);
                h.set_hl(0x8A40);
                h.set_de(0x0C01);
                b09_412f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5049`: reads `$C8DB`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`, `$09:$40C9`, `$09:$442A`, `$09:$4530`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5049(h: &mut Home) {
    h.set_de(0x7838);
    b09_40c9(h);
    h.set_de(0x6F1F);
    b09_40c9(h);
    h.set_de(0x2E07);
    b09_40c9(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b09_406d(h);
    h.call_out(0x1FB9);
    b09_442a(h);
    h.set_de(0x50B0);
    h.a = h.rd(0xC8DB);
    b09_4530(h);
}

/// `$09:$5080`: reads `$C825`, `$C846`; writes `$C906`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$09:$40FA`, `$09:$4204`, `$09:$42F1`, `$09:$45E5`, `$09:$4F69`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5080(h: &mut Home) {
    let mut pc: u16 = 0x5080;
    loop {
        match pc {
            0x5080 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5085;
            }
            0x5085 => {
                h.set_de(0x50B0);
                h.set_hl(0xC8DB);
                h.b = 0x03;
                b09_42f1(h);
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x50B8;
                    continue;
                }
                pc = 0x5097;
            }
            0x5097 => {
                b09_4204(h);
                b09_4f69(h);
                b09_40fa(h);
                h.set_hl(0x0001);
                b09_45e5(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x50E7;
                continue;
            }
            0x50B8 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x50E7;
                    continue;
                }
                pc = 0x50BF;
            }
            0x50BF => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                h.set_hl(0xC8DB);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xC8DC);
                h.set_bc(0x0006);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                pc = 0x50E7;
            }
            0x50E7 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$50E8`: reads `$C8DA`; dispatches through `rst $00` jump tables of 2 entries; calls `$09:$50F0`, `$09:$50FA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_50e8(h: &mut Home) {
    let mut pc: u16 = 0x50E8;
    loop {
        match pc {
            0x50E8 => {
                h.a = h.rd(0xC8DA);
                h.set_hl(0x50EC);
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
            0x50F0 => {
                b09_50f0(h);
                return;
            }
            0x50FA => {
                b09_50fa(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$50F0`: reads `$C8DB`; dispatches through `rst $00` jump tables of 3 entries; calls `$09:$5104`, `$09:$511A`, `$09:$53AF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_50f0(h: &mut Home) {
    let mut pc: u16 = 0x50F0;
    loop {
        match pc {
            0x50F0 => {
                h.a = h.rd(0xC8DB);
                h.set_hl(0x50F4);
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
            0x5104 => {
                b09_5104(h);
                return;
            }
            0x511A => {
                b09_511a(h);
                return;
            }
            0x53AF => {
                b09_53af(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$50FA`: reads `$C8DB`; dispatches through `rst $00` jump tables of 3 entries; calls `$09:$5104`, `$09:$5519`, `$09:$578D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_50fa(h: &mut Home) {
    let mut pc: u16 = 0x50FA;
    loop {
        match pc {
            0x50FA => {
                h.a = h.rd(0xC8DB);
                h.set_hl(0x50FE);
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
            0x5104 => {
                b09_5104(h);
                return;
            }
            0x5519 => {
                b09_5519(h);
                return;
            }
            0x578D => {
                b09_578d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5104`: writes `$C905`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5104(h: &mut Home) {
    b09_4204(h);
    h.set_de(0x2E07);
    b09_40c9(h);
    b09_40fa(h);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
}

/// `$09:$511A`: reads `$C906`; dispatches through `rst $00` jump tables of 9 entries; calls `$09:$5130`, `$09:$5161`, `$09:$5200`, `$09:$527E`, `$09:$528E`, `$09:$52FD`, `$09:$534F`, `$09:$537D` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_511a(h: &mut Home) {
    let mut pc: u16 = 0x511A;
    loop {
        match pc {
            0x511A => {
                h.a = h.rd(0xC906);
                h.set_hl(0x511E);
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
            0x5130 => {
                b09_5130(h);
                return;
            }
            0x5161 => {
                b09_5161(h);
                return;
            }
            0x5200 => {
                b09_5200(h);
                return;
            }
            0x527E => {
                b09_527e(h);
                return;
            }
            0x528E => {
                b09_528e(h);
                return;
            }
            0x52FD => {
                b09_52fd(h);
                return;
            }
            0x534F => {
                b09_534f(h);
                return;
            }
            0x537D => {
                b09_537d(h);
                return;
            }
            0x539E => {
                b09_539e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5130`: writes `$C906`; calls `$09:$45E5`, `$09:$51F0`, `$09:$51F2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5130(h: &mut Home) {
    let mut pc: u16 = 0x5130;
    loop {
        match pc {
            0x5130 => {
                h.set_hl(0xCA51);
                b09_51f0(h);
                h.a = h.c;
                let v = h.a;
                h.or(v);
                h.set_hl(0x0005);
                if h.zero {
                    pc = 0x5158;
                    continue;
                }
                pc = 0x513D;
            }
            0x513D => {
                h.set_hl(0xCA65);
                h.b = 0x28;
                b09_51f2(h);
                h.a = h.c;
                h.cp(0x28);
                h.set_hl(0x0006);
                if !h.carry {
                    pc = 0x5158;
                    continue;
                }
                pc = 0x514D;
            }
            0x514D => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0x0004);
                b09_45e5(h);
                return;
            }
            0x5158 => {
                b09_45e5(h);
                h.a = 0x08;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5161`: reads `$C825`; calls `$09:$47CD`, `$09:$5177`, `$09:$5199`, `$09:$51E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5161(h: &mut Home) {
    let mut pc: u16 = 0x5161;
    loop {
        match pc {
            0x5161 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5166;
            }
            0x5166 => {
                b09_5199(h);
                b09_51e5(h);
                b09_47cd(h);
                b09_5177(h);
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

/// `$09:$5177`: reads `$C8E9`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$5049`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5177(h: &mut Home) {
    b09_4204(h);
    b09_5049(h);
    h.set_de(0x7153);
    b09_40c9(h);
    b09_442a(h);
    h.set_de(0x5272);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    b09_40fa(h);
}

/// `$09:$5199`: writes `$DA5E`; calls home routines `$00:$12C7`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5199(h: &mut Home) {
    let mut pc: u16 = 0x5199;
    loop {
        match pc {
            0x5199 => {
                h.set_hl(0x0305);
                h.call_out(0x0010);
                h.set_hl(0xD665);
                h.set_bc(0x0030);
                let v = h.a;
                h.xor(v);
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_bc(0x0028);
                let v = h.a;
                h.xor(v);
                dispatch_home("fill_bc", h);
                h.set_de(0xCA51);
                h.b = 0x14;
                pc = 0x51B6;
            }
            0x51B6 => {
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x51CF;
                    continue;
                }
                pc = 0x51BA;
            }
            0x51BA => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x51CF;
                    continue;
                }
                pc = 0x51BE;
            }
            0x51BE => {
                h.wr(0xDA5E, h.a);
                h.set_hl(0xD665);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x51B6;
                    continue;
                }
                pc = 0x51CF;
            }
            0x51CF => {
                h.set_hl(0xD666);
                h.set_de(0xC0D8);
                h.b = 0x2F;
                h.c = 0x01;
                pc = 0x51D9;
            }
            0x51D9 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x51E0;
                    continue;
                }
                pc = 0x51DD;
            }
            0x51DD => {
                h.a = h.c;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                pc = 0x51E0;
            }
            0x51E0 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x51D9;
                    continue;
                }
                pc = 0x51E4;
            }
            0x51E4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$51E5`: writes `$C8E9`; calls `$09:$51F0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_51e5(h: &mut Home) {
    h.set_hl(0xC0D8);
    b09_51f0(h);
    h.a = h.c;
    h.wr(0xC8E9, h.a);
}

/// `$09:$51F0` (also entered at `$09:$51F2`).
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_51f0(h: &mut Home) {
    let mut pc: u16 = 0x51F0;
    loop {
        match pc {
            0x51F0 => {
                h.b = 0x28;
                h.c = 0x00;
                pc = 0x51F4;
            }
            0x51F4 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x51F8;
            }
            0x51F8 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x51FB;
            }
            0x51FB => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x51F4;
                    continue;
                }
                pc = 0x51FF;
            }
            0x51FF => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$51F2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_51f2(h: &mut Home) {
    let mut pc: u16 = 0x51F2;
    loop {
        match pc {
            0x51F2 => {
                h.c = 0x00;
                pc = 0x51F4;
            }
            0x51F4 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x51F8;
            }
            0x51F8 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x51FB;
            }
            0x51FB => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x51F4;
                    continue;
                }
                pc = 0x51FF;
            }
            0x51FF => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5200`: reads `$C846`, `$C8E9`; writes `$C822`, `$C823`, `$C8DE`, `$C905`; calls home routines `$00:$1B2C`; calls `$09:$40FA`, `$09:$412F`, `$09:$4204`, `$09:$4256`, `$09:$45E5`, `$09:$47CD`, `$09:$5049`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5200(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5200;
    loop {
        match pc {
            0x5200 => {
                h.set_de(0x5272);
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
                b09_4256(h);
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
                    pc = 0x5221;
                    continue;
                }
                pc = 0x5221;
            }
            0x5221 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x522B;
                    continue;
                }
                pc = 0x5228;
            }
            0x5228 => {
                b09_47cd(h);
                pc = 0x522B;
            }
            0x522B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x525B;
                    continue;
                }
                pc = 0x5232;
            }
            0x5232 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x0C;
                h.wr(0xC823, h.a);
                h.set_hl(0x8A40);
                h.set_de(0x0C01);
                b09_412f(h);
                b09_4204(h);
                b09_5049(h);
                b09_40fa(h);
                h.set_hl(0x0003);
                b09_45e5(h);
                h.a = 0x04;
                h.wr(0xC905, h.a);
                pc = 0x5271;
                continue;
            }
            0x525B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5271;
                    continue;
                }
                pc = 0x5263;
            }
            0x5263 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xC8DE, h.a);
                pc = 0x5271;
            }
            0x5271 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$527E`: writes `$C8DD`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_527e(h: &mut Home) {
    h.set_hl(0x0007);
    b09_45e5(h);
    h.a = 0x01;
    h.wr(0xC8DD, h.a);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$528E`: reads `$C825`; calls `$09:$529B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_528e(h: &mut Home) {
    let mut pc: u16 = 0x528E;
    loop {
        match pc {
            0x528E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5293;
            }
            0x5293 => {
                b09_529b(h);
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

/// `$09:$529B`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$DA5E`; calls home routines `$00:$2082`; calls `$09:$406D`, `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$456D`, `$09:$5049`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_529b(h: &mut Home) {
    b09_4204(h);
    b09_5049(h);
    h.set_de(0x7153);
    b09_40c9(h);
    h.set_de(0x5272);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    h.set_de(0x7044);
    b09_40c9(h);
    h.set_hl(0xC0D8);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xDA5E, h.a);
    h.set_hl(0xD665);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.c = h.rd(h.hl());
    h.b = 0x00;
    h.set_hl(0x0164);
    b09_406d(h);
    dispatch_home("window_decimal_bc_trim_2082", h);
    b09_442a(h);
    h.set_de(0x5349);
    h.set_hl(0xC8DD);
    h.b = 0x02;
    h.a = h.rd(h.hl());
    b09_456d(h);
    b09_40fa(h);
}

/// `$09:$52FD`: reads `$C846`, `$DA5E`; calls home routines `$00:$1B2C`; calls `$09:$434A`, `$09:$45E5`, `$09:$5177`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_52fd(h: &mut Home) {
    let mut pc: u16 = 0x52FD;
    loop {
        match pc {
            0x52FD => {
                h.set_de(0x5349);
                h.set_hl(0xD665);
                h.a = h.rd(0xDA5E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.c = h.rd(h.hl());
                h.b = 0x02;
                h.set_hl(0xC8DD);
                b09_434a(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5337;
                    continue;
                }
                pc = 0x531C;
            }
            0x531C => {
                b09_5177(h);
                h.set_hl(0x0004);
                b09_45e5(h);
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
                pc = 0x5348;
                continue;
            }
            0x5337 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5348;
                    continue;
                }
                pc = 0x533F;
            }
            0x533F => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5348;
            }
            0x5348 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$534F`: reads `$C8DE`; calls `$09:$45E5`, `$09:$51F2`, `$09:$5B1A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_534f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x534F;
    loop {
        match pc {
            0x534F => {
                h.set_hl(0xCA65);
                h.b = 0x28;
                b09_51f2(h);
                h.a = h.rd(0xC8DE);
                h.add(h.c);
                h.cp(0x29);
                h.set_hl(0x0008);
                if !h.carry {
                    pc = 0x5375;
                    continue;
                }
                pc = 0x5362;
            }
            0x5362 => {
                h.a = h.rd(0xC8DE);
                h.b = h.a;
                pc = 0x5366;
            }
            0x5366 => {
                st.push(h.bc());
                h.set_hl(0x0307);
                h.call_out(0x0010);
                b09_5b1a(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5366;
                    continue;
                }
                pc = 0x5372;
            }
            0x5372 => {
                h.set_hl(0x0009);
                pc = 0x5375;
            }
            0x5375 => {
                b09_45e5(h);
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

/// `$09:$537D`: reads `$C825`; writes `$C906`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_537d(h: &mut Home) {
    let mut pc: u16 = 0x537D;
    loop {
        match pc {
            0x537D => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5382;
            }
            0x5382 => {
                h.set_hl(0xC8DC);
                h.set_bc(0x0006);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.a = 0x00;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$539E`: reads `$C825`; writes `$C905`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_539e(h: &mut Home) {
    let mut pc: u16 = 0x539E;
    loop {
        match pc {
            0x539E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x53A3;
            }
            0x53A3 => {
                h.set_hl(0x0001);
                b09_45e5(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$53AF`: reads `$C906`; dispatches through `rst $00` jump tables of 5 entries; calls `$09:$53BD`, `$09:$53DC`, `$09:$5439`, `$09:$549B`, `$09:$54FF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_53af(h: &mut Home) {
    let mut pc: u16 = 0x53AF;
    loop {
        match pc {
            0x53AF => {
                h.a = h.rd(0xC906);
                h.set_hl(0x53B3);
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
            0x53BD => {
                b09_53bd(h);
                return;
            }
            0x53DC => {
                b09_53dc(h);
                return;
            }
            0x5439 => {
                b09_5439(h);
                return;
            }
            0x549B => {
                b09_549b(h);
                return;
            }
            0x54FF => {
                b09_54ff(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$53BD`: writes `$C8DC`, `$C8DF`, `$C8E0`, `$C8E1`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_53bd(h: &mut Home) {
    h.set_hl(0x000A);
    b09_45e5(h);
    h.a = 0x02;
    h.wr(0xC8DC, h.a);
    h.a = 0x00;
    h.wr(0xC8DF, h.a);
    h.a = 0x00;
    h.wr(0xC8E0, h.a);
    h.a = 0x00;
    h.wr(0xC8E1, h.a);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$53DC`: reads `$C825`; calls `$09:$53E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_53dc(h: &mut Home) {
    let mut pc: u16 = 0x53DC;
    loop {
        match pc {
            0x53DC => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x53E1;
            }
            0x53E1 => {
                b09_53e9(h);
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

/// `$09:$53E9`: reads `$CA4E`, `$CA4F`, `$CA50`; writes `$C822`, `$C823`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FA5`; calls `$09:$406D`, `$09:$40C9`, `$09:$40FA`, `$09:$412F`, `$09:$4204`, `$09:$442A`, `$09:$5049`, `$09:$5A67`; hands off to `$1FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_53e9(h: &mut Home) {
    b09_4204(h);
    b09_5049(h);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x55;
    h.wr(0xC823, h.a);
    h.set_hl(0x8A00);
    h.set_de(0x0401);
    b09_412f(h);
    h.set_de(0x71CA);
    b09_40c9(h);
    h.set_de(0x71E7);
    b09_40c9(h);
    h.a = h.rd(0xCA4E);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4F);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA50);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x016D);
    b09_406d(h);
    h.call_out(0x1FA5);
    b09_442a(h);
    h.set_de(0x548F);
    h.set_hl(0xC8DC);
    h.b = 0x02;
    h.a = h.rd(h.hl());
    b09_5a67(h);
    b09_40fa(h);
}

/// `$09:$5439`: reads `$C846`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$1B2C`; calls `$09:$40FA`, `$09:$412F`, `$09:$4204`, `$09:$45E5`, `$09:$5049`, `$09:$590C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5439(h: &mut Home) {
    let mut pc: u16 = 0x5439;
    loop {
        match pc {
            0x5439 => {
                h.set_de(0x548F);
                h.set_hl(0xC8DC);
                h.b = 0x03;
                b09_590c(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5474;
                    continue;
                }
                pc = 0x544B;
            }
            0x544B => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x0C;
                h.wr(0xC823, h.a);
                h.set_hl(0x8A40);
                h.set_de(0x0C01);
                b09_412f(h);
                b09_4204(h);
                b09_5049(h);
                b09_40fa(h);
                h.set_hl(0x0003);
                b09_45e5(h);
                h.a = 0x04;
                h.wr(0xC905, h.a);
                pc = 0x548E;
                continue;
            }
            0x5474 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x548E;
                    continue;
                }
                pc = 0x547C;
            }
            0x547C => {
                h.set_hl(0xC8DF);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x548E;
                    continue;
                }
                pc = 0x5485;
            }
            0x5485 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x548E;
            }
            0x548E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$549B`: reads `$C8DF`, `$C8E0`, `$C8E1`, `$CA4B`, `$CA4C`, `$CA4D`, `$CA4E`, `$CA4F` ...; calls home routines `$00:$2424`, `$00:$242E`; calls `$09:$45E5`, `$09:$53E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_549b(h: &mut Home) {
    let mut pc: u16 = 0x549B;
    loop {
        match pc {
            0x549B => {
                h.set_hl(0xC8DF);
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
                h.set_hl(0x000B);
                if h.carry {
                    pc = 0x54F7;
                    continue;
                }
                pc = 0x54B1;
            }
            0x54B1 => {
                h.set_hl(0xC8DF);
                h.a = h.rd(0xCA4E);
                let v = h.rd(h.hl());
                h.add(v);
                h.e = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4F);
                let v = h.rd(h.hl());
                h.adc(v);
                h.d = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA50);
                let v = h.rd(h.hl());
                h.adc(v);
                h.c = h.a;
                h.a = h.e;
                h.sub(0x40);
                h.a = h.d;
                h.sbc(0x42);
                h.a = h.c;
                h.sbc(0x0F);
                h.set_hl(0x000C);
                if !h.carry {
                    pc = 0x54F7;
                    continue;
                }
                pc = 0x54D3;
            }
            0x54D3 => {
                h.a = h.rd(0xC8DF);
                h.l = h.a;
                h.a = h.rd(0xC8E0);
                h.h = h.a;
                h.a = h.rd(0xC8E1);
                h.e = h.a;
                dispatch_home("counter_sub_ca4b", h);
                h.a = h.rd(0xC8DF);
                h.l = h.a;
                h.a = h.rd(0xC8E0);
                h.h = h.a;
                h.a = h.rd(0xC8E1);
                h.e = h.a;
                dispatch_home("counter_add_999999", h);
                b09_53e9(h);
                h.set_hl(0x000D);
                pc = 0x54F7;
            }
            0x54F7 => {
                b09_45e5(h);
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

/// `$09:$54FF`: reads `$C825`; writes `$C905`; calls `$09:$40FA`, `$09:$4204`, `$09:$45E5`, `$09:$4F69`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_54ff(h: &mut Home) {
    let mut pc: u16 = 0x54FF;
    loop {
        match pc {
            0x54FF => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5504;
            }
            0x5504 => {
                b09_4204(h);
                b09_4f69(h);
                b09_40fa(h);
                h.set_hl(0x0001);
                b09_45e5(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5519`: reads `$C906`; dispatches through `rst $00` jump tables of 9 entries; calls `$09:$552F`, `$09:$5560`, `$09:$55E0`, `$09:$565E`, `$09:$566E`, `$09:$56DD`, `$09:$572F`, `$09:$575B` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5519(h: &mut Home) {
    let mut pc: u16 = 0x5519;
    loop {
        match pc {
            0x5519 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x551D);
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
            0x552F => {
                b09_552f(h);
                return;
            }
            0x5560 => {
                b09_5560(h);
                return;
            }
            0x55E0 => {
                b09_55e0(h);
                return;
            }
            0x565E => {
                b09_565e(h);
                return;
            }
            0x566E => {
                b09_566e(h);
                return;
            }
            0x56DD => {
                b09_56dd(h);
                return;
            }
            0x572F => {
                b09_572f(h);
                return;
            }
            0x575B => {
                b09_575b(h);
                return;
            }
            0x577C => {
                b09_577c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$552F`: writes `$C906`; calls `$09:$45E5`, `$09:$51F0`, `$09:$51F2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_552f(h: &mut Home) {
    let mut pc: u16 = 0x552F;
    loop {
        match pc {
            0x552F => {
                h.set_hl(0xCA65);
                h.b = 0x28;
                b09_51f2(h);
                h.a = h.c;
                let v = h.a;
                h.or(v);
                h.set_hl(0x0011);
                if h.zero {
                    pc = 0x5557;
                    continue;
                }
                pc = 0x553E;
            }
            0x553E => {
                h.set_hl(0xCA51);
                b09_51f0(h);
                h.a = h.c;
                h.cp(0x14);
                h.set_hl(0x0012);
                if !h.carry {
                    pc = 0x5557;
                    continue;
                }
                pc = 0x554C;
            }
            0x554C => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0x0010);
                b09_45e5(h);
                return;
            }
            0x5557 => {
                b09_45e5(h);
                h.a = 0x08;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5560`: reads `$C825`; calls `$09:$47CD`, `$09:$51E5`, `$09:$5576`, `$09:$5598`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5560(h: &mut Home) {
    let mut pc: u16 = 0x5560;
    loop {
        match pc {
            0x5560 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5565;
            }
            0x5565 => {
                b09_5598(h);
                b09_51e5(h);
                b09_47cd(h);
                b09_5576(h);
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

/// `$09:$5576`: reads `$C8E9`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$5049`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5576(h: &mut Home) {
    b09_4204(h);
    b09_5049(h);
    h.set_de(0x7153);
    b09_40c9(h);
    b09_442a(h);
    h.set_de(0x5652);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    b09_40fa(h);
}

/// `$09:$5598`: calls home routines `$00:$12C7`; calls `$09:$5AEA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5598(h: &mut Home) {
    let mut pc: u16 = 0x5598;
    loop {
        match pc {
            0x5598 => {
                b09_5aea(h);
                h.set_hl(0xD665);
                h.set_bc(0x0030);
                let v = h.a;
                h.xor(v);
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_bc(0x0028);
                let v = h.a;
                h.xor(v);
                dispatch_home("fill_bc", h);
                h.set_de(0xCA65);
                h.b = 0x28;
                pc = 0x55B4;
            }
            0x55B4 => {
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x55CA;
                    continue;
                }
                pc = 0x55B8;
            }
            0x55B8 => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x55CA;
                    continue;
                }
                pc = 0x55BC;
            }
            0x55BC => {
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(0xD665);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x55B4;
                    continue;
                }
                pc = 0x55CA;
            }
            0x55CA => {
                h.set_hl(0xD666);
                h.set_de(0xC0D8);
                h.b = 0x2F;
                h.c = 0x01;
                pc = 0x55D4;
            }
            0x55D4 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x55DB;
                    continue;
                }
                pc = 0x55D8;
            }
            0x55D8 => {
                h.a = h.c;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                pc = 0x55DB;
            }
            0x55DB => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x55D4;
                    continue;
                }
                pc = 0x55DF;
            }
            0x55DF => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$55E0`: reads `$C846`, `$C8E9`; writes `$C822`, `$C823`, `$C8DE`, `$C905`; calls home routines `$00:$1B2C`; calls `$09:$40FA`, `$09:$412F`, `$09:$4204`, `$09:$4256`, `$09:$45E5`, `$09:$47CD`, `$09:$5049`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_55e0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x55E0;
    loop {
        match pc {
            0x55E0 => {
                h.set_de(0x5652);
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
                b09_4256(h);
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
                    pc = 0x5601;
                    continue;
                }
                pc = 0x5601;
            }
            0x5601 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x560B;
                    continue;
                }
                pc = 0x5608;
            }
            0x5608 => {
                b09_47cd(h);
                pc = 0x560B;
            }
            0x560B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x563B;
                    continue;
                }
                pc = 0x5612;
            }
            0x5612 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x0C;
                h.wr(0xC823, h.a);
                h.set_hl(0x8A40);
                h.set_de(0x0C01);
                b09_412f(h);
                b09_4204(h);
                b09_5049(h);
                b09_40fa(h);
                h.set_hl(0x000E);
                b09_45e5(h);
                h.a = 0x04;
                h.wr(0xC905, h.a);
                pc = 0x5651;
                continue;
            }
            0x563B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5651;
                    continue;
                }
                pc = 0x5643;
            }
            0x5643 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xC8DE, h.a);
                pc = 0x5651;
            }
            0x5651 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$565E`: writes `$C8DD`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_565e(h: &mut Home) {
    h.set_hl(0x0013);
    b09_45e5(h);
    h.a = 0x01;
    h.wr(0xC8DD, h.a);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$566E`: reads `$C825`; calls `$09:$567B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_566e(h: &mut Home) {
    let mut pc: u16 = 0x566E;
    loop {
        match pc {
            0x566E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5673;
            }
            0x5673 => {
                b09_567b(h);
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

/// `$09:$567B`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$DA5E`; calls home routines `$00:$2082`; calls `$09:$406D`, `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$456D`, `$09:$5049`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_567b(h: &mut Home) {
    b09_4204(h);
    b09_5049(h);
    h.set_de(0x7153);
    b09_40c9(h);
    h.set_de(0x5652);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    h.set_de(0x7044);
    b09_40c9(h);
    h.set_hl(0xC0D8);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.b = h.a;
    h.a = h.rd(0xC8E2);
    h.and(0x7F);
    h.add(h.b);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xDA5E, h.a);
    h.set_hl(0xD665);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.c = h.rd(h.hl());
    h.b = 0x00;
    h.set_hl(0x0164);
    b09_406d(h);
    dispatch_home("window_decimal_bc_trim_2082", h);
    b09_442a(h);
    h.set_de(0x5729);
    h.set_hl(0xC8DD);
    h.b = 0x02;
    h.a = h.rd(h.hl());
    b09_456d(h);
    b09_40fa(h);
}

/// `$09:$56DD`: reads `$C846`, `$DA5E`; calls home routines `$00:$1B2C`; calls `$09:$434A`, `$09:$45E5`, `$09:$5576`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_56dd(h: &mut Home) {
    let mut pc: u16 = 0x56DD;
    loop {
        match pc {
            0x56DD => {
                h.set_de(0x5729);
                h.set_hl(0xD665);
                h.a = h.rd(0xDA5E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.c = h.rd(h.hl());
                h.b = 0x02;
                h.set_hl(0xC8DD);
                b09_434a(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5717;
                    continue;
                }
                pc = 0x56FC;
            }
            0x56FC => {
                b09_5576(h);
                h.set_hl(0x0010);
                b09_45e5(h);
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
                pc = 0x5728;
                continue;
            }
            0x5717 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5728;
                    continue;
                }
                pc = 0x571F;
            }
            0x571F => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5728;
            }
            0x5728 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$572F`: reads `$C8DE`; calls `$09:$45E5`, `$09:$51F0`, `$09:$5B40`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_572f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x572F;
    loop {
        match pc {
            0x572F => {
                h.set_hl(0xCA51);
                b09_51f0(h);
                h.a = h.rd(0xC8DE);
                h.add(h.c);
                h.cp(0x15);
                h.set_hl(0x0014);
                if !h.carry {
                    pc = 0x5753;
                    continue;
                }
                pc = 0x5740;
            }
            0x5740 => {
                h.a = h.rd(0xC8DE);
                h.b = h.a;
                pc = 0x5744;
            }
            0x5744 => {
                st.push(h.bc());
                b09_5b40(h);
                h.set_hl(0x0306);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5744;
                    continue;
                }
                pc = 0x5750;
            }
            0x5750 => {
                h.set_hl(0x0015);
                pc = 0x5753;
            }
            0x5753 => {
                b09_45e5(h);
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

/// `$09:$575B`: reads `$C825`; writes `$C906`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_575b(h: &mut Home) {
    let mut pc: u16 = 0x575B;
    loop {
        match pc {
            0x575B => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5760;
            }
            0x5760 => {
                h.set_hl(0xC8DC);
                h.set_bc(0x0006);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.a = 0x00;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$577C`: reads `$C825`; writes `$C905`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_577c(h: &mut Home) {
    let mut pc: u16 = 0x577C;
    loop {
        match pc {
            0x577C => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5781;
            }
            0x5781 => {
                h.set_hl(0x0001);
                b09_45e5(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$578D`: reads `$C906`; dispatches through `rst $00` jump tables of 5 entries; calls `$09:$579B`, `$09:$57CF`, `$09:$582C`, `$09:$588E`, `$09:$58F2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_578d(h: &mut Home) {
    let mut pc: u16 = 0x578D;
    loop {
        match pc {
            0x578D => {
                h.a = h.rd(0xC906);
                h.set_hl(0x5791);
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
            0x579B => {
                b09_579b(h);
                return;
            }
            0x57CF => {
                b09_57cf(h);
                return;
            }
            0x582C => {
                b09_582c(h);
                return;
            }
            0x588E => {
                b09_588e(h);
                return;
            }
            0x58F2 => {
                b09_58f2(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$579B`: writes `$C8DC`, `$C8DF`, `$C8E0`, `$C8E1`, `$C906`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_579b(h: &mut Home) {
    let mut pc: u16 = 0x579B;
    loop {
        match pc {
            0x579B => {
                h.set_hl(0xCA4E);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    pc = 0x57B0;
                    continue;
                }
                pc = 0x57A4;
            }
            0x57A4 => {
                h.set_hl(0x000F);
                b09_45e5(h);
                h.a = 0x04;
                h.wr(0xC906, h.a);
                return;
            }
            0x57B0 => {
                h.set_hl(0x0016);
                b09_45e5(h);
                h.a = 0x02;
                h.wr(0xC8DC, h.a);
                h.a = 0x00;
                h.wr(0xC8DF, h.a);
                h.a = 0x00;
                h.wr(0xC8E0, h.a);
                h.a = 0x00;
                h.wr(0xC8E1, h.a);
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

/// `$09:$57CF`: reads `$C825`; calls `$09:$57DC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_57cf(h: &mut Home) {
    let mut pc: u16 = 0x57CF;
    loop {
        match pc {
            0x57CF => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x57D4;
            }
            0x57D4 => {
                b09_57dc(h);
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

/// `$09:$57DC`: reads `$CA4E`, `$CA4F`, `$CA50`; writes `$C822`, `$C823`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FA5`; calls `$09:$406D`, `$09:$40C9`, `$09:$40FA`, `$09:$412F`, `$09:$4204`, `$09:$442A`, `$09:$5049`, `$09:$5A67`; hands off to `$1FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_57dc(h: &mut Home) {
    b09_4204(h);
    b09_5049(h);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x55;
    h.wr(0xC823, h.a);
    h.set_hl(0x8A00);
    h.set_de(0x0401);
    b09_412f(h);
    h.set_de(0x71CA);
    b09_40c9(h);
    h.set_de(0x71E7);
    b09_40c9(h);
    h.a = h.rd(0xCA4E);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4F);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA50);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x016D);
    b09_406d(h);
    h.call_out(0x1FA5);
    b09_442a(h);
    h.set_de(0x5882);
    h.set_hl(0xC8DC);
    h.b = 0x02;
    h.a = h.rd(h.hl());
    b09_5a67(h);
    b09_40fa(h);
}

/// `$09:$582C`: reads `$C846`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$1B2C`; calls `$09:$40FA`, `$09:$412F`, `$09:$4204`, `$09:$45E5`, `$09:$5049`, `$09:$590C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_582c(h: &mut Home) {
    let mut pc: u16 = 0x582C;
    loop {
        match pc {
            0x582C => {
                h.set_de(0x5882);
                h.set_hl(0xC8DC);
                h.b = 0x03;
                b09_590c(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5867;
                    continue;
                }
                pc = 0x583E;
            }
            0x583E => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x0C;
                h.wr(0xC823, h.a);
                h.set_hl(0x8A40);
                h.set_de(0x0C01);
                b09_412f(h);
                b09_4204(h);
                b09_5049(h);
                b09_40fa(h);
                h.set_hl(0x000E);
                b09_45e5(h);
                h.a = 0x04;
                h.wr(0xC905, h.a);
                pc = 0x5881;
                continue;
            }
            0x5867 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5881;
                    continue;
                }
                pc = 0x586F;
            }
            0x586F => {
                h.set_hl(0xC8DF);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x5881;
                    continue;
                }
                pc = 0x5878;
            }
            0x5878 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5881;
            }
            0x5881 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$588E`: reads `$C8DF`, `$C8E0`, `$C8E1`, `$CA4B`, `$CA4C`, `$CA4D`, `$CA4E`, `$CA4F` ...; calls home routines `$00:$241A`, `$00:$2438`; calls `$09:$45E5`, `$09:$57DC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_588e(h: &mut Home) {
    let mut pc: u16 = 0x588E;
    loop {
        match pc {
            0x588E => {
                h.set_hl(0xC8DF);
                h.a = h.rd(0xCA4E);
                let v = h.rd(h.hl());
                h.sub(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4F);
                let v = h.rd(h.hl());
                h.sbc(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA50);
                let v = h.rd(h.hl());
                h.sbc(v);
                h.set_hl(0x0017);
                if h.carry {
                    pc = 0x58EA;
                    continue;
                }
                pc = 0x58A4;
            }
            0x58A4 => {
                h.set_hl(0xC8DF);
                h.a = h.rd(0xCA4B);
                let v = h.rd(h.hl());
                h.add(v);
                h.e = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4C);
                let v = h.rd(h.hl());
                h.adc(v);
                h.d = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4D);
                let v = h.rd(h.hl());
                h.adc(v);
                h.c = h.a;
                h.a = h.e;
                h.sub(0xA0);
                h.a = h.d;
                h.sbc(0x86);
                h.a = h.c;
                h.sbc(0x01);
                h.set_hl(0x0018);
                if !h.carry {
                    pc = 0x58EA;
                    continue;
                }
                pc = 0x58C6;
            }
            0x58C6 => {
                h.a = h.rd(0xC8DF);
                h.l = h.a;
                h.a = h.rd(0xC8E0);
                h.h = h.a;
                h.a = h.rd(0xC8E1);
                h.e = h.a;
                dispatch_home("counter_sub_ca4e", h);
                h.a = h.rd(0xC8DF);
                h.l = h.a;
                h.a = h.rd(0xC8E0);
                h.h = h.a;
                h.a = h.rd(0xC8E1);
                h.e = h.a;
                dispatch_home("counter_add_99999", h);
                b09_57dc(h);
                h.set_hl(0x0019);
                pc = 0x58EA;
            }
            0x58EA => {
                b09_45e5(h);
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

/// `$09:$58F2`: reads `$C825`; writes `$C905`; calls `$09:$40FA`, `$09:$4204`, `$09:$45E5`, `$09:$4F69`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_58f2(h: &mut Home) {
    let mut pc: u16 = 0x58F2;
    loop {
        match pc {
            0x58F2 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x58F7;
            }
            0x58F7 => {
                b09_4204(h);
                b09_4f69(h);
                b09_40fa(h);
                h.set_hl(0x0001);
                b09_45e5(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$590C`: reads `$C847`; writes `$C90C`; calls `$09:$5965`, `$09:$5A30`, `$09:$5A67`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_590c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x590C;
    loop {
        match pc {
            0x590C => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                st.push(h.de());
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5920;
                    continue;
                }
                pc = 0x5916;
            }
            0x5916 => {
                h.a = 0x10;
                h.wr(0xC90C, h.a);
                b09_5965(h);
                pc = 0x5954;
                continue;
            }
            0x5920 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x5931;
                    continue;
                }
                pc = 0x5927;
            }
            0x5927 => {
                h.a = 0x10;
                h.wr(0xC90C, h.a);
                b09_5a30(h);
                pc = 0x5954;
                continue;
            }
            0x5931 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5941;
                    continue;
                }
                pc = 0x5938;
            }
            0x5938 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x594F;
                    continue;
                }
                pc = 0x593D;
            }
            0x593D => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x594F;
                continue;
            }
            0x5941 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5956;
                    continue;
                }
                pc = 0x5948;
            }
            0x5948 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x594F;
                    continue;
                }
                pc = 0x594D;
            }
            0x594D => {
                h.a = 0x00;
                pc = 0x594F;
            }
            0x594F => {
                h.wr(h.hl(), h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC90C, h.a);
                pc = 0x5954;
            }
            0x5954 => {
                st.push(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x5956;
            }
            0x5956 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x595F;
                    continue;
                }
                pc = 0x595D;
            }
            0x595D => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x595F;
            }
            0x595F => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.rd(h.hl());
                b09_5a67(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5965`: reads `$C8DF`, `$C8E0`, `$C8E1`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FF8`; calls `$09:$5999`; hands off to `$1FF8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5965(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5965;
    loop {
        match pc {
            0x5965 => {
                st.push(h.de());
                h.a = h.rd(h.hl());
                st.push(h.hl());
                h.a = h.rd(0xC8DF);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xC8E0);
                h.wr(0xFFD6, h.a);
                h.a = h.rd(0xC8E1);
                h.wr(0xFFD7, h.a);
                h.set_hl(0xC0A0);
                h.call_out(0x1FF8);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(h.hl());
                h.set_de(0xC0A0);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.and(0x0F);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(h.de(), h.a);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x5994;
                    continue;
                }
                pc = 0x5991;
            }
            0x5991 => {
                h.a = 0x09;
                h.wr(h.de(), h.a);
                pc = 0x5994;
            }
            0x5994 => {
                b09_5999(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5999`: reads `$C0A0`, `$C0A1`, `$C0A2`, `$C0A3`, `$C0A4`, `$C8DF`, `$C8E0`, `$C8E1`; writes `$C8DF`, `$C8E0`, `$C8E1`; calls home routines `$00:$1DE6`; hands off to `$1DE6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5999(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.set_bc(0x2710);
    h.a = h.rd(0xC0A0);
    h.and(0x0F);
    h.call_out(0x1DE6);
    h.a = h.l;
    h.wr(0xC8DF, h.a);
    h.a = h.h;
    h.wr(0xC8E0, h.a);
    h.a = h.e;
    h.wr(0xC8E1, h.a);
    h.set_bc(0x03E8);
    h.a = h.rd(0xC0A1);
    h.and(0x0F);
    h.call_out(0x1DE6);
    h.a = h.rd(0xC8DF);
    h.add(h.l);
    h.wr(0xC8DF, h.a);
    h.a = h.rd(0xC8E0);
    h.adc(h.h);
    h.wr(0xC8E0, h.a);
    h.a = h.rd(0xC8E1);
    h.adc(h.e);
    h.wr(0xC8E1, h.a);
    h.set_bc(0x0064);
    h.a = h.rd(0xC0A2);
    h.and(0x0F);
    h.call_out(0x1DE6);
    h.a = h.rd(0xC8DF);
    h.add(h.l);
    h.wr(0xC8DF, h.a);
    h.a = h.rd(0xC8E0);
    h.adc(h.h);
    h.wr(0xC8E0, h.a);
    h.a = h.rd(0xC8E1);
    h.adc(h.e);
    h.wr(0xC8E1, h.a);
    h.set_bc(0x000A);
    h.a = h.rd(0xC0A3);
    h.and(0x0F);
    h.call_out(0x1DE6);
    h.a = h.rd(0xC8DF);
    h.add(h.l);
    h.wr(0xC8DF, h.a);
    h.a = h.rd(0xC8E0);
    h.adc(h.h);
    h.wr(0xC8E0, h.a);
    h.a = h.rd(0xC8E1);
    h.adc(h.e);
    h.wr(0xC8E1, h.a);
    h.a = h.rd(0xC0A4);
    h.and(0x0F);
    h.l = h.a;
    h.a = h.rd(0xC8DF);
    h.add(h.l);
    h.wr(0xC8DF, h.a);
    h.a = h.rd(0xC8E0);
    h.adc(0x00);
    h.wr(0xC8E0, h.a);
    h.a = h.rd(0xC8E1);
    h.adc(0x00);
    h.wr(0xC8E1, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$09:$5A30`: reads `$C8DF`, `$C8E0`, `$C8E1`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FF8`; calls `$09:$5999`; hands off to `$1FF8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5a30(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5A30;
    loop {
        match pc {
            0x5A30 => {
                st.push(h.de());
                h.a = h.rd(h.hl());
                st.push(h.hl());
                h.a = h.rd(0xC8DF);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xC8E0);
                h.wr(0xFFD6, h.a);
                h.a = h.rd(0xC8E1);
                h.wr(0xFFD7, h.a);
                h.set_hl(0xC0A0);
                h.call_out(0x1FF8);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_de(0xC0A1);
                h.a = h.rd(h.hl());
                h.set_de(0xC0A0);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.and(0x0F);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.de(), h.a);
                h.cp(0x0A);
                if !h.zero {
                    pc = 0x5A62;
                    continue;
                }
                pc = 0x5A5F;
            }
            0x5A5F => {
                h.a = 0x00;
                h.wr(h.de(), h.a);
                pc = 0x5A62;
            }
            0x5A62 => {
                b09_5999(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5A67`: reads `$C8DF`, `$C8E0`, `$C8E1`, `$C90C`, `$FFD5`, `$FFD6`; writes `$C90C`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1AAD`, `$00:$1FF8`; calls `$09:$4076`; hands off to `$1FF8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5a67(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5A67;
    loop {
        match pc {
            0x5A67 => {
                h.c = h.a;
                st.push(h.de());
                st.push(h.bc());
                h.a = h.rd(0xC8DF);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xC8E0);
                h.wr(0xFFD6, h.a);
                h.a = h.rd(0xC8E1);
                h.wr(0xFFD7, h.a);
                h.set_hl(0xC0A0);
                h.call_out(0x1FF8);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5A95;
                    continue;
                }
                pc = 0x5A85;
            }
            0x5A85 => {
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
                pc = 0x5A95;
            }
            0x5A95 => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x5A98;
            }
            0x5A98 => {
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
                pc = 0x5AA2;
            }
            0x5AA2 => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b09_4076(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x5AC2;
                    continue;
                }
                pc = 0x5AB7;
            }
            0x5AB7 => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x5AC2;
                    continue;
                }
                pc = 0x5AC0;
            }
            0x5AC0 => {
                h.a = 0xE6;
                pc = 0x5AC2;
            }
            0x5AC2 => {
                h.cp(0xE0);
                if !h.zero {
                    pc = 0x5AD3;
                    continue;
                }
                pc = 0x5AC6;
            }
            0x5AC6 => {
                st.push(h.hl());
                h.a = h.b;
                h.set_hl(0xC0A0);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x5AD3;
            }
            0x5AD3 => {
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
                pc = 0x5A98;
                continue;
            }
            _ => return,
        }
    }
}

/// `$09:$5AEA`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5aea(h: &mut Home) {
    let mut pc: u16 = 0x5AEA;
    loop {
        match pc {
            0x5AEA => {
                h.set_hl(0xD665);
                h.set_de(0xCA65);
                h.b = 0x28;
                pc = 0x5AF2;
            }
            0x5AF2 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5AF2;
                    continue;
                }
                pc = 0x5AF8;
            }
            0x5AF8 => {
                h.set_hl(0xCA65);
                h.set_bc(0x0028);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xD665);
                h.set_de(0xCA65);
                h.b = 0x28;
                pc = 0x5B0B;
            }
            0x5B0B => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5B16;
                    continue;
                }
                pc = 0x5B10;
            }
            0x5B10 => {
                h.cp(0x00);
                if h.zero {
                    pc = 0x5B16;
                    continue;
                }
                pc = 0x5B14;
            }
            0x5B14 => {
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                pc = 0x5B16;
            }
            0x5B16 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5B0B;
                    continue;
                }
                pc = 0x5B19;
            }
            0x5B19 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5B1A`: reads `$DA5E`; writes `$DA5E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5b1a(h: &mut Home) {
    let mut pc: u16 = 0x5B1A;
    loop {
        match pc {
            0x5B1A => {
                h.a = h.rd(0xDA5E);
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x5B20;
            }
            0x5B20 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5B23;
            }
            0x5B23 => {
                h.set_hl(0xCA65);
                h.b = 0x28;
                pc = 0x5B28;
            }
            0x5B28 => {
                h.a = h.rd(h.hl());
                h.cp(0x00);
                if h.zero {
                    pc = 0x5B3B;
                    continue;
                }
                pc = 0x5B2D;
            }
            0x5B2D => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5B3B;
                    continue;
                }
                pc = 0x5B31;
            }
            0x5B31 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5B28;
                    continue;
                }
                pc = 0x5B35;
            }
            0x5B35 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            0x5B3B => {
                h.a = h.rd(0xDA5E);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5B40`: reads `$DA5E`; writes `$DA5E`; calls `$09:$5AEA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5b40(h: &mut Home) {
    let mut pc: u16 = 0x5B40;
    loop {
        match pc {
            0x5B40 => {
                h.a = h.rd(0xDA5E);
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x5B46;
            }
            0x5B46 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5B49;
            }
            0x5B49 => {
                h.set_hl(0xCA65);
                h.b = 0x28;
                pc = 0x5B4E;
            }
            0x5B4E => {
                h.a = h.rd(0xDA5E);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x5B5E;
                    continue;
                }
                pc = 0x5B54;
            }
            0x5B54 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5B4E;
                    continue;
                }
                pc = 0x5B58;
            }
            0x5B58 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            0x5B5E => {
                h.wr(h.hl(), 0xFF);
                b09_5aea(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5B64`: arena registration (service 4, `src/arena.rs`), states in `$C905`; reads `$C905`; dispatches through `rst $00` jump tables of 5 entries; calls `$09:$5B72`, `$09:$5BBA`, `$09:$5BBF`, `$09:$5BF1`, `$09:$5BF4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5b64(h: &mut Home) {
    let mut pc: u16 = 0x5B64;
    loop {
        match pc {
            0x5B64 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x5B68);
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
            0x5B72 => {
                b09_5b72(h);
                return;
            }
            0x5BBA => {
                b09_5bba(h);
                return;
            }
            0x5BBF => {
                b09_5bbf(h);
                return;
            }
            0x5BF1 => {
                b09_5bf1(h);
                return;
            }
            0x5BF4 => {
                b09_5bf4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5B72`: reads `$FFB7`, `$FFBB`; writes `$C909`, `$C90A`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$09:$403D`, `$09:$4204`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5b72(h: &mut Home) {
    h.set_hl(0xFFB7);
    b09_403d(h);
    h.set_hl(0xFFBB);
    b09_403d(h);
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
    b09_4204(h);
    h.set_de(0x2E11);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$5BBA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5bba(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$5BBF`: reads `$CAB4`; writes `$C8E2`, `$C8E3`, `$C906`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5bbf(h: &mut Home) {
    let mut pc: u16 = 0x5BBF;
    loop {
        match pc {
            0x5BBF => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                h.set_hl(0xC8DA);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xCAB4);
                h.and(0x03);
                h.wr(0xC8E2, h.a);
                h.a = h.rd(0xCAB4);
                h.cp(0x04);
                if h.carry {
                    return;
                }
                pc = 0x5BEB;
            }
            0x5BEB => {
                h.a = 0x01;
                h.wr(0xC8E3, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5BF1`: reads `$C906`; dispatches through `rst $00` jump tables of 9 entries; calls `$09:$5C20`, `$09:$5C43`, `$09:$5D33`, `$09:$5DAE`, `$09:$5E0A`, `$09:$5E2E`, `$09:$5EA7`, `$09:$5EAC` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5bf1(h: &mut Home) {
    let mut pc: u16 = 0x5BF1;
    loop {
        match pc {
            0x5BF1 => {
                pc = 0x5C0A;
                continue;
            }
            0x5C0A => {
                h.a = h.rd(0xC906);
                h.set_hl(0x5C0E);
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
            0x5C20 => {
                b09_5c20(h);
                return;
            }
            0x5C43 => {
                b09_5c43(h);
                return;
            }
            0x5D33 => {
                b09_5d33(h);
                return;
            }
            0x5DAE => {
                b09_5dae(h);
                return;
            }
            0x5E0A => {
                b09_5e0a(h);
                return;
            }
            0x5E2E => {
                b09_5e2e(h);
                return;
            }
            0x5EA7 => {
                b09_5ea7(h);
                return;
            }
            0x5EAC => {
                b09_5eac(h);
                return;
            }
            0x5EB6 => {
                b09_5eb6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5BF4`: writes `$C905`; calls `$09:$40C9`, `$09:$40FA`, `$09:$4204`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5bf4(h: &mut Home) {
    b09_4204(h);
    h.set_de(0x2E07);
    b09_40c9(h);
    b09_40fa(h);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
}

/// `$09:$5C20`: calls `$09:$5C28`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5c20(h: &mut Home) {
    b09_5c28(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$5C28`: reads `$CAB4`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5c28(h: &mut Home) {
    let mut pc: u16 = 0x5C28;
    loop {
        match pc {
            0x5C28 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0008);
                h.a = 0x90;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xCAB4);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5C38;
            }
            0x5C38 => {
                h.b = h.a;
                h.set_hl(0xC0D8);
                pc = 0x5C3C;
            }
            0x5C3C => {
                h.wr(h.hl(), 0xAC);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5C3C;
                    continue;
                }
                pc = 0x5C42;
            }
            0x5C42 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5C43`: reads `$C825`; calls `$09:$5C53`, `$09:$5C97`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5c43(h: &mut Home) {
    let mut pc: u16 = 0x5C43;
    loop {
        match pc {
            0x5C43 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5C48;
            }
            0x5C48 => {
                b09_5c97(h);
                b09_5c53(h);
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

/// `$09:$5C53`: reads `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`, `$09:$40C9`, `$09:$40FA`, `$09:$4204`, `$09:$442A`, `$09:$44FF`, `$09:$5CE0`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5c53(h: &mut Home) {
    b09_4204(h);
    h.set_de(0x2E07);
    b09_40c9(h);
    h.set_de(0x74A0);
    b09_40c9(h);
    h.set_de(0x6F1F);
    b09_40c9(h);
    b09_5ce0(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b09_406d(h);
    h.call_out(0x1FB9);
    b09_442a(h);
    h.set_de(0x5DA2);
    h.b = 0x04;
    h.c = 0x04;
    h.set_hl(0xC8E2);
    b09_44ff(h);
    b09_40fa(h);
}

/// `$09:$5C97` (also entered at `$09:$5CCE`): reads `$C8E3`; calls `$09:$41B6`, `$09:$5CCE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5c97(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.set_de(0x5D1B);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.set_hl(0x8800);
    b09_5cce(h);
    b09_5cce(h);
    b09_5cce(h);
    b09_5cce(h);
    h.set_de(0xC0D8);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.set_hl(0x8840);
    b09_5cce(h);
    b09_5cce(h);
    b09_5cce(h);
    st.push(h.de());
    st.push(h.hl());
    h.a = h.rd(h.de());
    b09_41b6(h);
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
}

/// `$09:$5CCE`: calls `$09:$41B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5cce(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
    st.push(h.hl());
    h.a = h.rd(h.de());
    b09_41b6(h);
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
}

/// `$09:$5CE0` (also entered at `$09:$5CFB`): reads `$C8E3`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`, `$09:$5CFB`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5ce0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.set_de(0x5D23);
    h.a = h.rd(0xC8E3);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.set_hl(0x00AB);
    b09_5cfb(h);
    b09_5cfb(h);
    b09_5cfb(h);
    st.push(h.de());
    st.push(h.hl());
    h.a = h.rd(h.de());
    h.wr(0xFFD5, h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.de());
    h.wr(0xFFD6, h.a);
    h.a = 0x00;
    h.wr(0xFFD7, h.a);
    b09_406d(h);
    h.call_out(0x1FB9);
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
    h.set_de(h.de().wrapping_add(1));
}

/// `$09:$5CFB`: writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$09:$406D`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5cfb(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
    st.push(h.hl());
    h.a = h.rd(h.de());
    h.wr(0xFFD5, h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.de());
    h.wr(0xFFD6, h.a);
    h.a = 0x00;
    h.wr(0xFFD7, h.a);
    b09_406d(h);
    h.call_out(0x1FB9);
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
    h.set_de(h.de().wrapping_add(1));
}

/// `$09:$5D33`: reads `$C846`, `$C8E2`, `$C8E3`; writes `$C8DE`, `$C906`, `$D9CD`; calls home routines `$00:$1B2C`; calls `$09:$40FA`, `$09:$42F1`, `$09:$45E5`, `$09:$5C97`, `$09:$5CE0`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5d33(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5D33;
    loop {
        match pc {
            0x5D33 => {
                h.set_de(0x5DA4);
                h.set_hl(0xC8E2);
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b09_42f1(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x5D51;
                    continue;
                }
                pc = 0x5D48;
            }
            0x5D48 => {
                b09_5c97(h);
                b09_5ce0(h);
                b09_40fa(h);
                pc = 0x5D51;
            }
            0x5D51 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5D90;
                    continue;
                }
                pc = 0x5D59;
            }
            0x5D59 => {
                h.set_hl(0xC0D8);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0x90);
                if h.zero {
                    pc = 0x5D81;
                    continue;
                }
                pc = 0x5D74;
            }
            0x5D74 => {
                h.set_hl(0x0006);
                b09_45e5(h);
                h.a = 0x08;
                h.wr(0xC906, h.a);
                pc = 0x5DA1;
                continue;
            }
            0x5D81 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DE, h.a);
                pc = 0x5DA1;
                continue;
            }
            0x5D90 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5DA1;
                    continue;
                }
                pc = 0x5D98;
            }
            0x5D98 => {
                h.a = 0xFF;
                h.wr(0xD9CD, h.a);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5DA1;
            }
            0x5DA1 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5DAE`: reads `$C8E2`, `$C8E3`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$C180`, `$C181`, `$C906`; calls `$09:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5dae(h: &mut Home) {
    let mut pc: u16 = 0x5DAE;
    loop {
        match pc {
            0x5DAE => {
                h.set_hl(0x5D23);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xCA4B);
                let v = h.rd(h.hl());
                h.sub(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4C);
                let v = h.rd(h.hl());
                h.sbc(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA4D);
                h.sbc(0x00);
                if !h.carry {
                    pc = 0x5DE1;
                    continue;
                }
                pc = 0x5DD5;
            }
            0x5DD5 => {
                h.set_hl(0x0005);
                b09_45e5(h);
                h.a = 0x08;
                h.wr(0xC906, h.a);
                return;
            }
            0x5DE1 => {
                h.set_de(0x5D1B);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.wr(0xC180, h.a);
                h.a = 0xF0;
                h.wr(0xC181, h.a);
                h.set_hl(0x0004);
                b09_45e5(h);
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

/// `$09:$5E0A`: reads `$C825`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$09:$40C9`, `$09:$40FA`, `$09:$442A`, `$09:$4530`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5e0a(h: &mut Home) {
    let mut pc: u16 = 0x5E0A;
    loop {
        match pc {
            0x5E0A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5E0F;
            }
            0x5E0F => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x6ED5);
                b09_40c9(h);
                b09_442a(h);
                h.set_de(0x5EA1);
                h.a = h.rd(0xC8DE);
                b09_4530(h);
                b09_40fa(h);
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

/// `$09:$5E2E`: reads `$C846`, `$C8DE`, `$C8E2`, `$C8E3`; writes `$D9CE`; calls home routines `$00:$1B2C`, `$00:$2424`; calls `$09:$42F1`, `$09:$45E5`, `$09:$5C53`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5e2e(h: &mut Home) {
    let mut pc: u16 = 0x5E2E;
    loop {
        match pc {
            0x5E2E => {
                h.set_de(0x5EA1);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b09_42f1(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5E5B;
                    continue;
                }
                pc = 0x5E40;
            }
            0x5E40 => {
                b09_5c53(h);
                h.set_hl(0x0001);
                b09_45e5(h);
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
                pc = 0x5EA0;
                continue;
            }
            0x5E5B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5EA0;
                    continue;
                }
                pc = 0x5E63;
            }
            0x5E63 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x5E40;
                    continue;
                }
                pc = 0x5E6F;
            }
            0x5E6F => {
                h.set_hl(0x5D23);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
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
                h.wr(0xD9CE, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5EA0;
            }
            0x5EA0 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5EA7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5ea7(h: &mut Home) {
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$5EAC`: reads `$C825`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5eac(h: &mut Home) {
    let mut pc: u16 = 0x5EAC;
    loop {
        match pc {
            0x5EAC => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5EB1;
            }
            0x5EB1 => {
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

/// `$09:$5EB6`: reads `$C825`; writes `$C906`; calls `$09:$45E5`, `$09:$5C53`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5eb6(h: &mut Home) {
    let mut pc: u16 = 0x5EB6;
    loop {
        match pc {
            0x5EB6 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5EBB;
            }
            0x5EBB => {
                b09_5c53(h);
                h.set_hl(0x0001);
                b09_45e5(h);
                h.a = 0x01;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5ECA`: the Travelers' Gates list (service 13); reads `$C905`; dispatches through `rst $00` jump tables of 4 entries; calls `$09:$5ED6`, `$09:$5F24`, `$09:$60AE`, `$09:$60FA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5eca(h: &mut Home) {
    let mut pc: u16 = 0x5ECA;
    loop {
        match pc {
            0x5ECA => {
                h.a = h.rd(0xC905);
                h.set_hl(0x5ECE);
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
            0x5ED6 => {
                b09_5ed6(h);
                return;
            }
            0x5F24 => {
                b09_5f24(h);
                return;
            }
            0x60AE => {
                b09_60ae(h);
                return;
            }
            0x60FA => {
                b09_60fa(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5ED6`: reads `$FFB7`, `$FFBB`; writes `$C8EC`, `$C909`, `$C90A`, `$DF0D`; calls home routines `$00:$12C7`; calls `$09:$403D`, `$09:$40FA`, `$09:$4236`, `$09:$442A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5ed6(h: &mut Home) {
    h.set_hl(0xFFB7);
    b09_403d(h);
    h.set_hl(0xFFBB);
    b09_403d(h);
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
    b09_4236(h);
    b09_40fa(h);
    b09_442a(h);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDF0D, h.a);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$5F24`: one page of the Travelers' Gates list; calls `$09:$40FA`, `$09:$4236`, `$09:$5F38`, `$09:$5F4D`, `$09:$604D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5f24(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    b09_4236(h);
    b09_604d(h);
    b09_5f4d(h);
    b09_5f38(h);
    b09_40fa(h);
}

/// `$09:$5F38`: reads `$C8E9`; calls `$09:$406D`, `$09:$40C9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5f38(h: &mut Home) {
    let mut pc: u16 = 0x5F38;
    loop {
        match pc {
            0x5F38 => {
                h.set_de(0x6CDE);
                b09_40c9(h);
                h.a = h.rd(0xC8E9);
                h.cp(0x09);
                if h.carry {
                    return;
                }
                pc = 0x5F44;
            }
            0x5F44 => {
                h.set_hl(0x0212);
                b09_406d(h);
                h.wr(h.hl(), 0xE7);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$5F4D`: reads `$C8DB`; calls `$09:$5FA2`, `$09:$6004`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5f4d(h: &mut Home) {
    h.set_de(0xC0D8);
    h.a = h.rd(0xC8DB);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.set_hl(0x9380);
    b09_5fa2(h);
    b09_5fa2(h);
    b09_5fa2(h);
    b09_5fa2(h);
    b09_5fa2(h);
    b09_5fa2(h);
    b09_5fa2(h);
    b09_5fa2(h);
    h.set_de(0xC0D8);
    h.a = h.rd(0xC8DB);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.set_hl(0x8880);
    b09_6004(h);
    b09_6004(h);
    b09_6004(h);
    b09_6004(h);
    b09_6004(h);
    b09_6004(h);
    b09_6004(h);
    b09_6004(h);
}

/// `$09:$5FA2`: writes `$C822`, `$C823`; calls home routines `$00:$1577`; calls `$09:$412F`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_5fa2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5FA2;
    loop {
        match pc {
            0x5FA2 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x5FC5;
                    continue;
                }
                pc = 0x5FA9;
            }
            0x5FA9 => {
                h.a = 0x6F;
                h.wr(0xC823, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                b09_412f(h);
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
            0x5FC5 => {
                st.push(h.hl());
                h.set_hl(0x5FE4);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.a = h.rd(h.hl());
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x1577);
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

/// `$09:$6004`: writes `$C822`, `$C823`; calls home routines `$00:$26AE`; calls `$09:$412F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_6004(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6004;
    loop {
        match pc {
            0x6004 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x6033;
                    continue;
                }
                pc = 0x600D;
            }
            0x600D => {
                h.a = h.rd(h.de());
                st.push(h.de());
                h.set_de(0x607E);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                st.push(h.bc());
                h.a = h.rd(h.de());
                h.c = h.a;
                h.b = 0x00;
                st.push(h.hl());
                dispatch_home("bit_test_bc", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x6033;
                    continue;
                }
                pc = 0x6028;
            }
            0x6028 => {
                h.a = h.rd(h.de());
                h.set_de(0x608E);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                pc = 0x6033;
            }
            0x6033 => {
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                b09_412f(h);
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

/// `$09:$604D`: the gates whose list flag is set; writes `$C8E9`; calls home routines `$00:$12C7`, `$00:$26AE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_604d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x604D;
    loop {
        match pc {
            0x604D => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0010);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0x609E);
                h.b = 0x00;
                pc = 0x6060;
            }
            0x6060 => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.c = h.a;
                h.b = 0x00;
                dispatch_home("bit_test_bc", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if h.zero {
                    pc = 0x6072;
                    continue;
                }
                pc = 0x606F;
            }
            0x606F => {
                h.wr(h.hl(), h.b);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x6072;
            }
            0x6072 => {
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                h.a = h.b;
                h.cp(0x10);
                if !h.zero {
                    pc = 0x6060;
                    continue;
                }
                pc = 0x6079;
            }
            0x6079 => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$60AE`: reads `$C846`, `$C8DB`, `$C8E9`; calls home routines `$00:$1B2C`; calls `$09:$4256`, `$09:$5F4D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_60ae(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x60AE;
    loop {
        match pc {
            0x60AE => {
                h.set_de(0x60F2);
                h.set_hl(0xC8DA);
                h.c = 0x01;
                h.a = h.rd(0xC8E9);
                h.cp(0x09);
                if h.carry {
                    pc = 0x60BF;
                    continue;
                }
                pc = 0x60BD;
            }
            0x60BD => {
                h.c = 0x02;
                pc = 0x60BF;
            }
            0x60BF => {
                h.b = 0x01;
                h.a = h.rd(0xC8DB);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b09_4256(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DB);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x60D2;
                    continue;
                }
                pc = 0x60CF;
            }
            0x60CF => {
                b09_5f4d(h);
                pc = 0x60D2;
            }
            0x60D2 => {
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x60DF;
                    continue;
                }
                pc = 0x60D9;
            }
            0x60D9 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x60F1;
                continue;
            }
            0x60DF => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x60F1;
                    continue;
                }
                pc = 0x60E6;
            }
            0x60E6 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x60F1;
                continue;
            }
            0x60F1 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$60FA`: writes `$C8EC`, `$C905`; calls home routines `$00:$2518`, `$00:$25F1`; calls `$09:$40FA`, `$09:$4236`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_60fa(h: &mut Home) {
    b09_4236(h);
    b09_40fa(h);
    h.set_hl(0x0B01);
    h.call_out(0x0010);
    h.set_hl(0x0B02);
    h.call_out(0x0010);
    dispatch_home("party_panel", h);
    dispatch_home("draw_panel", h);
    h.set_hl(0x0604);
    h.call_out(0x0010);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
}

/// `$09:$6120`: the naming screen (service 15, `src/naming.rs`), states in `$C905`; reads `$C8A4`, `$C8F4`, `$C905`; dispatches through `rst $00` jump tables of 11 entries; calls `$09:$616F`, `$09:$6174`, `$09:$617D`, `$09:$626A`, `$09:$62FC`, `$09:$66B3`, `$09:$66ED`, `$09:$6702` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_6120(h: &mut Home) {
    let mut pc: u16 = 0x6120;
    loop {
        match pc {
            0x6120 => {
                h.a = h.rd(0xC905);
                h.cp(0x09);
                if !h.carry {
                    pc = 0x6155;
                    continue;
                }
                pc = 0x6127;
            }
            0x6127 => {
                h.cp(0x02);
                if h.carry {
                    pc = 0x6155;
                    continue;
                }
                pc = 0x612B;
            }
            0x612B => {
                h.set_hl(0xFFC3);
                h.a = 0x19;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x21;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC8F4);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x00;
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6149;
                    continue;
                }
                pc = 0x6147;
            }
            0x6147 => {
                h.b = 0x01;
                pc = 0x6149;
            }
            0x6149 => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x50;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0403);
                h.call_out(0x0010);
                pc = 0x6155;
            }
            0x6155 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x6159);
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
            0x616F => {
                b09_616f(h);
                return;
            }
            0x6174 => {
                b09_6174(h);
                return;
            }
            0x617D => {
                b09_617d(h);
                return;
            }
            0x626A => {
                b09_626a(h);
                return;
            }
            0x62FC => {
                b09_62fc(h);
                return;
            }
            0x66B3 => {
                b09_66b3(h);
                return;
            }
            0x66ED => {
                b09_66ed(h);
                return;
            }
            0x6702 => {
                b09_6702(h);
                return;
            }
            0x676B => {
                b09_676b(h);
                return;
            }
            0x678F => {
                b09_678f(h);
                return;
            }
            0x67DD => {
                b09_67dd(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$616F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_616f(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$6174` (also entered at `$09:$617D`): reads `$C850`, `$C8F4`, `$FFB7`, `$FFBB`; writes `$C83E`, `$C83F`, `$C909`, `$C90A`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$09:$403D`, `$09:$404A`, `$09:$4059`, `$09:$40FA`, `$09:$4236`, `$09:$442A`, `$09:$621F`, `$09:$625D`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_6174(h: &mut Home) {
    let mut pc: u16 = 0x6174;
    loop {
        match pc {
            0x6174 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x617D;
            }
            0x617D => {
                h.set_hl(0xFFB7);
                b09_403d(h);
                h.set_hl(0xFFBB);
                b09_403d(h);
                h.set_hl(0xC0C8);
                h.set_bc(0x0010);
                h.a = 0x9F;
                dispatch_home("fill_bc", h);
                b09_621f(h);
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
                h.set_hl(0x01C0);
                b09_4059(h);
                b09_404a(h);
                h.a = h.l;
                h.wr(0xC83E, h.a);
                h.a = h.h;
                h.wr(0xC83F, h.a);
                b09_4236(h);
                b09_40fa(h);
                h.set_de(0x2E1E);
                h.set_hl(0x9000);
                h.call_out(0x1577);
                h.set_de(0x2E1F);
                h.set_hl(0x8800);
                h.call_out(0x1577);
                h.set_de(0x2E20);
                h.set_hl(0x8A00);
                h.call_out(0x1577);
                h.a = h.rd(0xC8F4);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x6B);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.set_hl(0x8500);
                h.call_out(0x1577);
                b09_442a(h);
                b09_625d(h);
                h.set_hl(0x1702);
                h.call_out(0x0010);
                h.set_hl(0x1708);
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

/// `$09:$617D`: reads `$C8F4`, `$FFB7`, `$FFBB`; writes `$C83E`, `$C83F`, `$C909`, `$C90A`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$09:$403D`, `$09:$404A`, `$09:$4059`, `$09:$40FA`, `$09:$4236`, `$09:$442A`, `$09:$621F`, `$09:$625D`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_617d(h: &mut Home) {
    h.set_hl(0xFFB7);
    b09_403d(h);
    h.set_hl(0xFFBB);
    b09_403d(h);
    h.set_hl(0xC0C8);
    h.set_bc(0x0010);
    h.a = 0x9F;
    dispatch_home("fill_bc", h);
    b09_621f(h);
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
    h.set_hl(0x01C0);
    b09_4059(h);
    b09_404a(h);
    h.a = h.l;
    h.wr(0xC83E, h.a);
    h.a = h.h;
    h.wr(0xC83F, h.a);
    b09_4236(h);
    b09_40fa(h);
    h.set_de(0x2E1E);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    h.set_de(0x2E1F);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_de(0x2E20);
    h.set_hl(0x8A00);
    h.call_out(0x1577);
    h.a = h.rd(0xC8F4);
    h.l = h.a;
    h.h = 0x00;
    let v = h.hl();
    h.add_hl(v);
    h.a = h.l;
    h.add(0x10);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x6B);
    h.h = h.a;
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.set_hl(0x8500);
    h.call_out(0x1577);
    b09_442a(h);
    b09_625d(h);
    h.set_hl(0x1702);
    h.call_out(0x0010);
    h.set_hl(0x1708);
    h.call_out(0x0010);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$09:$621F` (also entered at `$09:$624D`): reads `$C0C8`, `$C8F2`, `$C8F3`, `$C8F4`, `$C8F5`; calls home routines `$00:$097A`; calls `$09:$624D`; hands off to `$097A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_621f(h: &mut Home) {
    let mut pc: u16 = 0x621F;
    loop {
        match pc {
            0x621F => {
                h.b = 0x08;
                h.a = h.rd(0xC8F2);
                h.l = h.a;
                h.a = h.rd(0xC8F3);
                h.h = h.a;
                h.set_de(0xC0C8);
                b09_624d(h);
                h.a = h.rd(0xC8F4);
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x6235;
            }
            0x6235 => {
                h.a = h.rd(0xC0C8);
                h.cp(0x9F);
                if !h.zero {
                    return;
                }
                pc = 0x623B;
            }
            0x623B => {
                h.a = h.rd(0xC8F5);
                h.l = h.a;
                h.h = 0x07;
                h.set_de(0xC180);
                h.call_out(0x097A);
                h.set_hl(0xC180);
                h.set_de(0xC0C8);
                pc = 0x624D;
            }
            0x624D => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x6251;
            }
            0x6251 => {
                h.cp(0xF0);
                if h.zero {
                    return;
                }
                pc = 0x6254;
            }
            0x6254 => {
                h.cp(0x9F);
                if h.zero {
                    return;
                }
                pc = 0x6257;
            }
            0x6257 => {
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x624D;
                    continue;
                }
                pc = 0x625C;
            }
            0x625C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$624D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_624d(h: &mut Home) {
    let mut pc: u16 = 0x624D;
    loop {
        match pc {
            0x624D => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x6251;
            }
            0x6251 => {
                h.cp(0xF0);
                if h.zero {
                    return;
                }
                pc = 0x6254;
            }
            0x6254 => {
                h.cp(0x9F);
                if h.zero {
                    return;
                }
                pc = 0x6257;
            }
            0x6257 => {
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x624D;
                    continue;
                }
                pc = 0x625C;
            }
            0x625C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$625D`: calls `$09:$4168`, `$09:$6AC8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_625d(h: &mut Home) {
    h.set_de(0xC0C8);
    h.set_hl(0x9000);
    b09_4168(h);
    b09_6ac8(h);
}

/// `$09:$626A`: calls `$09:$40FA`, `$09:$4236`, `$09:$627B`, `$09:$6AC8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_626a(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    b09_4236(h);
    b09_627b(h);
    b09_6ac8(h);
    b09_40fa(h);
}

/// `$09:$627B`: reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8DC`, `$C8F4`, `$C8F6`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls `$09:$406D`, `$09:$40C9`, `$09:$442A`, `$09:$69F6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_627b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x627B;
    loop {
        match pc {
            0x627B => {
                h.a = h.rd(0xC8F4);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x62E0;
                    continue;
                }
                pc = 0x6281;
            }
            0x6281 => {
                h.a = h.rd(0xC8F6);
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
                h.set_hl(0x8AF0);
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
                h.set_hl(0x0064);
                b09_406d(h);
                h.wr(h.hl(), 0xAF);
                pc = 0x62E0;
            }
            0x62E0 => {
                h.set_de(0x7CA5);
                b09_40c9(h);
                h.set_de(0x7CCB);
                h.a = h.rd(0xC8DC);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x62F2;
                    continue;
                }
                pc = 0x62EF;
            }
            0x62EF => {
                h.set_de(0x7DC9);
                pc = 0x62F2;
            }
            0x62F2 => {
                b09_40c9(h);
                b09_442a(h);
                b09_69f6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$62FC`: reads `$C846`, `$C847`, `$C8DA`, `$C8DB`, `$C8F4`, `$DF0E`; writes `$C0C8`, `$C0C9`, `$C0CA`, `$C0CB`, `$C8DA`, `$C8DB`, `$C90C`, `$DF0E`; calls home routines `$00:$1B2C`, `$00:$1DBE`, `$00:$1DFB`; calls `$09:$625D`, `$09:$69F6`, `$09:$6AAD`; hands off to `$1B2C`, `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_62fc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x62FC;
    loop {
        match pc {
            0x62FC => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x6332;
                    continue;
                }
                pc = 0x6303;
            }
            0x6303 => {
                h.a = h.rd(0xC8DB);
                h.cp(0x03);
                if h.carry {
                    pc = 0x631E;
                    continue;
                }
                pc = 0x630A;
            }
            0x630A => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.cp(0x11);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x6316;
            }
            0x6316 => {
                h.a = 0x0D;
                h.wr(0xC8DA, h.a);
                pc = 0x63F5;
                continue;
            }
            0x631E => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.cp(0x11);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x632A;
            }
            0x632A => {
                h.a = 0x10;
                h.wr(0xC8DA, h.a);
                pc = 0x63F5;
                continue;
            }
            0x6332 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x634D;
                    continue;
                }
                pc = 0x6339;
            }
            0x6339 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.cp(0x11);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x6345;
            }
            0x6345 => {
                h.a = 0x00;
                h.wr(0xC8DA, h.a);
                pc = 0x63F5;
                continue;
            }
            0x634D => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x639D;
                    continue;
                }
                pc = 0x6354;
            }
            0x6354 => {
                h.a = h.rd(0xC8DA);
                h.cp(0x06);
                if h.carry {
                    pc = 0x638B;
                    continue;
                }
                pc = 0x635B;
            }
            0x635B => {
                h.cp(0x0D);
                if !h.carry {
                    pc = 0x6374;
                    continue;
                }
                pc = 0x6360;
            }
            0x6360 => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.cp(0x05);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x636C;
            }
            0x636C => {
                h.a = 0x03;
                h.wr(0xC8DB, h.a);
                pc = 0x63F5;
                continue;
            }
            0x6374 => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.cp(0x05);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x637F;
            }
            0x637F => {
                h.a = 0x04;
                h.wr(0xC8DB, h.a);
                h.a = 0x0D;
                h.wr(0xC8DA, h.a);
                pc = 0x63F5;
                continue;
            }
            0x638B => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.cp(0x05);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x6396;
            }
            0x6396 => {
                h.a = 0x04;
                h.wr(0xC8DB, h.a);
                pc = 0x63F5;
                continue;
            }
            0x639D => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6460;
                    continue;
                }
                pc = 0x63A5;
            }
            0x63A5 => {
                h.a = h.rd(0xC8DA);
                h.cp(0x06);
                if h.carry {
                    pc = 0x63E3;
                    continue;
                }
                pc = 0x63AC;
            }
            0x63AC => {
                h.cp(0x0D);
                if !h.carry {
                    pc = 0x63C2;
                    continue;
                }
                pc = 0x63B0;
            }
            0x63B0 => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.cp(0x04);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x63BB;
            }
            0x63BB => {
                h.a = 0x00;
                h.wr(0xC8DB, h.a);
                pc = 0x63F5;
                continue;
            }
            0x63C2 => {
                h.a = h.rd(0xC8DB);
                h.cp(0x02);
                if h.carry {
                    pc = 0x63E3;
                    continue;
                }
                pc = 0x63C9;
            }
            0x63C9 => {
                h.a = h.rd(0xC8DA);
                h.a = 0x0D;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.cp(0x05);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x63DC;
            }
            0x63DC => {
                h.a = 0x00;
                h.wr(0xC8DB, h.a);
                pc = 0x63F5;
                continue;
            }
            0x63E3 => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.cp(0x05);
                if h.carry {
                    pc = 0x63F5;
                    continue;
                }
                pc = 0x63EE;
            }
            0x63EE => {
                h.a = 0x00;
                h.wr(0xC8DB, h.a);
                pc = 0x63F5;
                continue;
            }
            0x63F5 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90C, h.a);
                h.a = h.rd(0xC8DB);
                h.c = 0x11;
                dispatch_home("mul_a_c", h);
                h.a = h.rd(0xC8DA);
                h.add(h.l);
                h.cp(0x4A);
                if !h.zero {
                    pc = 0x641C;
                    continue;
                }
                pc = 0x6409;
            }
            0x6409 => {
                h.a = 0x06;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6460;
                    continue;
                }
                pc = 0x6415;
            }
            0x6415 => {
                h.a = 0x0D;
                h.wr(0xC8DA, h.a);
                pc = 0x6460;
                continue;
            }
            0x641C => {
                h.cp(0x50);
                if !h.zero {
                    pc = 0x6433;
                    continue;
                }
                pc = 0x6420;
            }
            0x6420 => {
                h.a = 0x0D;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x6460;
                    continue;
                }
                pc = 0x642C;
            }
            0x642C => {
                h.a = 0x05;
                h.wr(0xC8DA, h.a);
                pc = 0x6460;
                continue;
            }
            0x6433 => {
                h.cp(0x41);
                if h.zero {
                    pc = 0x644D;
                    continue;
                }
                pc = 0x6437;
            }
            0x6437 => {
                h.cp(0x42);
                if h.zero {
                    pc = 0x644D;
                    continue;
                }
                pc = 0x643B;
            }
            0x643B => {
                h.cp(0x43);
                if h.zero {
                    pc = 0x644D;
                    continue;
                }
                pc = 0x643F;
            }
            0x643F => {
                h.cp(0x52);
                if h.zero {
                    pc = 0x644D;
                    continue;
                }
                pc = 0x6443;
            }
            0x6443 => {
                h.cp(0x53);
                if h.zero {
                    pc = 0x644D;
                    continue;
                }
                pc = 0x6447;
            }
            0x6447 => {
                h.cp(0x54);
                if h.zero {
                    pc = 0x644D;
                    continue;
                }
                pc = 0x644B;
            }
            0x644B => {
                pc = 0x6460;
                continue;
            }
            0x644D => {
                h.a = 0x0A;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6460;
                    continue;
                }
                pc = 0x6459;
            }
            0x6459 => {
                h.a = 0x00;
                h.wr(0xC8DA, h.a);
                pc = 0x6460;
                continue;
            }
            0x6460 => {
                b09_69f6(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x64A9;
                    continue;
                }
                pc = 0x646A;
            }
            0x646A => {
                h.set_de(0xC0C8);
                h.a = h.rd(h.de());
                h.cp(0x9F);
                if h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x6473;
            }
            0x6473 => {
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.cp(0x9F);
                if !h.zero {
                    pc = 0x6473;
                    continue;
                }
                pc = 0x6479;
            }
            0x6479 => {
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.rd(0xDF0E);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x64A0;
                    continue;
                }
                pc = 0x6482;
            }
            0x6482 => {
                h.a = h.rd(0xC8F4);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x64A0;
                    continue;
                }
                pc = 0x648A;
            }
            0x648A => {
                h.a = 0x01;
                h.wr(0xDF0E, h.a);
                h.a = 0x9F;
                h.wr(0xC0C8, h.a);
                h.wr(0xC0C9, h.a);
                h.wr(0xC0CA, h.a);
                h.wr(0xC0CB, h.a);
                pc = 0x64A3;
                continue;
            }
            0x64A0 => {
                h.a = 0x9F;
                h.wr(h.de(), h.a);
                pc = 0x64A3;
            }
            0x64A3 => {
                b09_625d(h);
                pc = 0x6606;
                continue;
            }
            0x64A9 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x65F3;
                    continue;
                }
                pc = 0x64B1;
            }
            0x64B1 => {
                h.a = h.rd(0xC8DB);
                h.c = 0x11;
                dispatch_home("mul_a_c", h);
                h.a = h.rd(0xC8DA);
                h.add(h.l);
                h.cp(0x51);
                if !h.zero {
                    pc = 0x64C8;
                    continue;
                }
                pc = 0x64C1;
            }
            0x64C1 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6606;
                continue;
            }
            0x64C8 => {
                h.cp(0x40);
                if h.zero {
                    pc = 0x646A;
                    continue;
                }
                pc = 0x64CD;
            }
            0x64CD => {
                h.cp(0x1E);
                if !h.zero {
                    pc = 0x64D6;
                    continue;
                }
                pc = 0x64D1;
            }
            0x64D1 => {
                h.a = 0x0D;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x64D6 => {
                h.cp(0x1F);
                if !h.zero {
                    pc = 0x64DF;
                    continue;
                }
                pc = 0x64DA;
            }
            0x64DA => {
                h.a = 0x0E;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x64DF => {
                h.cp(0x20);
                if !h.zero {
                    pc = 0x64E8;
                    continue;
                }
                pc = 0x64E3;
            }
            0x64E3 => {
                h.a = 0x0F;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x64E8 => {
                h.cp(0x21);
                if !h.zero {
                    pc = 0x64F1;
                    continue;
                }
                pc = 0x64EC;
            }
            0x64EC => {
                h.a = 0x10;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x64F1 => {
                h.cp(0x2F);
                if !h.zero {
                    pc = 0x64FA;
                    continue;
                }
                pc = 0x64F5;
            }
            0x64F5 => {
                h.a = 0x1E;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x64FA => {
                h.cp(0x30);
                if !h.zero {
                    pc = 0x6503;
                    continue;
                }
                pc = 0x64FE;
            }
            0x64FE => {
                h.a = 0x1F;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x6503 => {
                h.cp(0x0D);
                if !h.zero {
                    pc = 0x650C;
                    continue;
                }
                pc = 0x6507;
            }
            0x6507 => {
                h.a = 0x20;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x650C => {
                h.cp(0x0E);
                if !h.zero {
                    pc = 0x6515;
                    continue;
                }
                pc = 0x6510;
            }
            0x6510 => {
                h.a = 0x21;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x6515 => {
                h.cp(0x0F);
                if !h.zero {
                    pc = 0x651E;
                    continue;
                }
                pc = 0x6519;
            }
            0x6519 => {
                h.a = 0x2F;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
                continue;
            }
            0x651E => {
                h.cp(0x10);
                if !h.zero {
                    pc = 0x6525;
                    continue;
                }
                pc = 0x6522;
            }
            0x6522 => {
                h.a = 0x30;
                h.wr(h.hl(), h.a);
                pc = 0x6525;
            }
            0x6525 => {
                h.set_hl(0x6607);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.add(0xE0);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC4);
                h.h = h.a;
                st.push(h.hl());
                b09_6aad(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.cp(0x04);
                if !h.zero {
                    pc = 0x655A;
                    continue;
                }
                pc = 0x6544;
            }
            0x6544 => {
                h.a = 0x0D;
                h.wr(0xC8DA, h.a);
                h.a = 0x04;
                h.wr(0xC8DB, h.a);
                h.a = h.rd(h.hl());
                h.cp(0x8D);
                if h.zero {
                    pc = 0x6568;
                    continue;
                }
                pc = 0x6553;
            }
            0x6553 => {
                h.cp(0x8E);
                if h.zero {
                    pc = 0x6568;
                    continue;
                }
                pc = 0x6557;
            }
            0x6557 => {
                pc = 0x6606;
                continue;
            }
            0x655A => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6568;
                    continue;
                }
                pc = 0x655D;
            }
            0x655D => {
                h.a = h.rd(h.hl());
                h.cp(0x8D);
                if h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x6563;
            }
            0x6563 => {
                h.cp(0x8E);
                if h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x6568;
            }
            0x6568 => {
                h.set_de(0xC0C8);
                pc = 0x656B;
            }
            0x656B => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0x9F);
                if !h.zero {
                    pc = 0x656B;
                    continue;
                }
                pc = 0x6571;
            }
            0x6571 => {
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.cp(0x8D);
                if h.zero {
                    pc = 0x657B;
                    continue;
                }
                pc = 0x6577;
            }
            0x6577 => {
                h.cp(0x8E);
                if !h.zero {
                    pc = 0x65B2;
                    continue;
                }
                pc = 0x657B;
            }
            0x657B => {
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0x8D);
                if h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x6583;
            }
            0x6583 => {
                h.cp(0x8E);
                if h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x6587;
            }
            0x6587 => {
                st.push(h.hl());
                h.a = h.c;
                h.set_hl(0xC0D2);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.b;
                h.cp(0x01);
                if h.zero {
                    pc = 0x65B2;
                    continue;
                }
                pc = 0x6599;
            }
            0x6599 => {
                h.a = h.rd(h.hl());
                h.cp(0x8E);
                if h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x659E;
            }
            0x659E => {
                h.a = h.b;
                h.cp(0x03);
                if h.zero {
                    pc = 0x65B2;
                    continue;
                }
                pc = 0x65A3;
            }
            0x65A3 => {
                h.cp(0x06);
                if h.zero {
                    pc = 0x65B2;
                    continue;
                }
                pc = 0x65A7;
            }
            0x65A7 => {
                h.cp(0x09);
                if h.zero {
                    pc = 0x65B2;
                    continue;
                }
                pc = 0x65AB;
            }
            0x65AB => {
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0x5A);
                if !h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x65B2;
            }
            0x65B2 => {
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                b09_625d(h);
                h.a = 0x59;
                h.call_out(0x1B2C);
                b09_6aad(h);
                h.a = h.c;
                h.set_hl(0xC0D2);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(0xC8DB);
                h.c = 0x11;
                dispatch_home("mul_a_c", h);
                h.a = h.rd(0xC8DA);
                h.add(h.l);
                h.b = h.a;
                h.a = 0x05;
                h.call_out(0x1DFB);
                h.a = h.b;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.wr(h.hl(), h.a);
                b09_6aad(h);
                h.a = h.c;
                h.cp(0x04);
                if !h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x65E7;
            }
            0x65E7 => {
                h.a = 0x0D;
                h.wr(0xC8DA, h.a);
                h.a = 0x04;
                h.wr(0xC8DB, h.a);
                pc = 0x6606;
                continue;
            }
            0x65F3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x6606;
                    continue;
                }
                pc = 0x65FA;
            }
            0x65FA => {
                h.a = 0x0D;
                h.wr(0xC8DA, h.a);
                h.a = 0x04;
                h.wr(0xC8DB, h.a);
                pc = 0x6606;
                continue;
            }
            0x6606 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$66B3`: reads `$C0C8`; writes `$C90C`; calls home routines `$00:$096D`; calls `$09:$40C9`, `$09:$40FA`, `$09:$625D`, `$09:$688E`, `$09:$68D9`, `$09:$68EF`, `$09:$69F6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_66b3(h: &mut Home) {
    let mut pc: u16 = 0x66B3;
    loop {
        match pc {
            0x66B3 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90C, h.a);
                b09_69f6(h);
                h.a = h.rd(0xC0C8);
                h.cp(0x9F);
                if !h.zero {
                    pc = 0x66CA;
                    continue;
                }
                pc = 0x66C1;
            }
            0x66C1 => {
                b09_688e(h);
                b09_68d9(h);
                b09_625d(h);
                pc = 0x66CA;
            }
            0x66CA => {
                b09_68ef(h);
                if h.carry {
                    pc = 0x66D9;
                    continue;
                }
                pc = 0x66CF;
            }
            0x66CF => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x66EC;
                continue;
            }
            0x66D9 => {
                h.set_hl(0x020A);
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b09_40c9(h);
                b09_40fa(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x66EC;
            }
            0x66EC => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$66ED`: reads `$C825`; calls `$09:$625D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_66ed(h: &mut Home) {
    let mut pc: u16 = 0x66ED;
    loop {
        match pc {
            0x66ED => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x66F2;
            }
            0x66F2 => {
                b09_625d(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$6702`: reads `$C8F4`, `$C8F5`, `$C8F6`; writes `$C8DE`, `$DF0E`; calls home routines `$00:$096D`, `$00:$097A`; calls `$09:$40C9`, `$09:$40FA`, `$09:$692A`; hands off to `$097A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_6702(h: &mut Home) {
    let mut pc: u16 = 0x6702;
    loop {
        match pc {
            0x6702 => {
                h.a = h.rd(0xC8F4);
                h.cp(0x00);
                if h.zero {
                    pc = 0x6728;
                    continue;
                }
                pc = 0x6709;
            }
            0x6709 => {
                h.a = h.rd(0xC8F5);
                h.l = h.a;
                h.h = 0x05;
                h.set_de(0xC190);
                h.call_out(0x097A);
                h.set_hl(0xC190);
                pc = 0x6718;
            }
            0x6718 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xF0);
                if !h.zero {
                    pc = 0x6718;
                    continue;
                }
                pc = 0x671D;
            }
            0x671D => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(0xC8F6);
                h.and(0x01);
                h.add(0xA7);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0xF0);
                pc = 0x6728;
            }
            0x6728 => {
                h.set_hl(0xC180);
                h.set_de(0xC0C8);
                h.b = 0x08;
                pc = 0x6730;
            }
            0x6730 => {
                h.a = h.rd(h.de());
                h.cp(0x9F);
                if h.zero {
                    pc = 0x673A;
                    continue;
                }
                pc = 0x6735;
            }
            0x6735 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6730;
                    continue;
                }
                pc = 0x673A;
            }
            0x673A => {
                h.a = 0x00;
                h.wr(0xDF0E, h.a);
                h.wr(h.hl(), 0xF0);
                h.set_hl(0x0209);
                h.a = h.rd(0xC8F4);
                h.cp(0x00);
                if h.zero {
                    pc = 0x6756;
                    continue;
                }
                pc = 0x674B;
            }
            0x674B => {
                b09_692a(h);
                h.set_hl(0x0245);
                if h.carry {
                    pc = 0x6756;
                    continue;
                }
                pc = 0x6753;
            }
            0x6753 => {
                h.set_hl(0x020F);
                pc = 0x6756;
            }
            0x6756 => {
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b09_40c9(h);
                b09_40fa(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$676B`: reads `$C825`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$09:$40C9`, `$09:$40FA`, `$09:$442A`, `$09:$4530`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_676b(h: &mut Home) {
    let mut pc: u16 = 0x676B;
    loop {
        match pc {
            0x676B => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6770;
            }
            0x6770 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x6EB0);
                b09_40c9(h);
                b09_442a(h);
                h.set_de(0x67D7);
                h.a = h.rd(0xC8DE);
                b09_4530(h);
                b09_40fa(h);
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

/// `$09:$678F`: reads `$C846`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$09:$42F1`, `$09:$625D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_678f(h: &mut Home) {
    let mut pc: u16 = 0x678F;
    loop {
        match pc {
            0x678F => {
                h.set_de(0x67D7);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b09_42f1(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x67BE;
                    continue;
                }
                pc = 0x67A1;
            }
            0x67A1 => {
                b09_625d(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x67D6;
                continue;
            }
            0x67BE => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x67D6;
                    continue;
                }
                pc = 0x67C6;
            }
            0x67C6 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x67A1;
                    continue;
                }
                pc = 0x67D2;
            }
            0x67D2 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x67D6;
            }
            0x67D6 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$67DD`: reads `$C8EF`, `$C8F2`, `$C8F3`, `$C969`; writes `$C905`; calls home routines `$00:$12C7`, `$00:$1577`, `$00:$2518`, `$00:$25F1`; calls `$09:$40FA`, `$09:$4236`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_67dd(h: &mut Home) {
    let mut pc: u16 = 0x67DD;
    loop {
        match pc {
            0x67DD => {
                h.a = h.rd(0xC8F2);
                h.l = h.a;
                h.a = h.rd(0xC8F3);
                h.h = h.a;
                h.set_bc(0x0008);
                h.a = 0xF0;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xC8F2);
                h.l = h.a;
                h.a = h.rd(0xC8F3);
                h.h = h.a;
                h.set_de(0xC0C8);
                h.b = 0x08;
                pc = 0x67FA;
            }
            0x67FA => {
                h.a = h.rd(h.de());
                h.cp(0x9F);
                if h.zero {
                    pc = 0x6804;
                    continue;
                }
                pc = 0x67FF;
            }
            0x67FF => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x67FA;
                    continue;
                }
                pc = 0x6804;
            }
            0x6804 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6812;
                    continue;
                }
                pc = 0x680B;
            }
            0x680B => {
                h.a = h.rd(0xC8EF);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x687A;
                    continue;
                }
                pc = 0x6812;
            }
            0x6812 => {
                b09_4236(h);
                b09_40fa(h);
                h.set_hl(0x0B01);
                h.call_out(0x0010);
                h.set_hl(0x0B02);
                h.call_out(0x0010);
                dispatch_home("party_panel", h);
                dispatch_home("draw_panel", h);
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6832;
                    continue;
                }
                pc = 0x682C;
            }
            0x682C => {
                h.set_hl(0x0604);
                h.call_out(0x0010);
                pc = 0x687A;
                continue;
            }
            0x6832 => {
                h.set_de(0x2E15);
                h.set_hl(0x8500);
                h.call_out(0x1577);
                h.set_de(0x2E16);
                h.set_hl(0x8540);
                h.call_out(0x1577);
                h.set_de(0x2E17);
                h.set_hl(0x8580);
                h.call_out(0x1577);
                h.set_de(0x2E18);
                h.set_hl(0x85C0);
                h.call_out(0x1577);
                h.set_de(0x2E19);
                h.set_hl(0x8600);
                h.call_out(0x1577);
                h.set_de(0x2E1A);
                h.set_hl(0x8640);
                h.call_out(0x1577);
                h.set_de(0x2E1B);
                h.set_hl(0x8680);
                h.call_out(0x1577);
                h.set_de(0x2E1C);
                h.set_hl(0x86C0);
                h.call_out(0x1577);
                pc = 0x687A;
            }
            0x687A => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6888;
                    continue;
                }
                pc = 0x6881;
            }
            0x6881 => {
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                return;
            }
            0x6888 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$688E`: reads `$C899`, `$C8F4`, `$C8F6`, `$DA33`; writes `$C0C8`, `$C0C9`, `$C0CA`, `$C0CB`, `$DA31`; calls home routines `$00:$097A`, `$00:$12D0`; hands off to `$097A`, `$12D0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_688e(h: &mut Home) {
    let mut pc: u16 = 0x688E;
    loop {
        match pc {
            0x688E => {
                h.a = h.rd(0xC8F4);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x68AA;
                    continue;
                }
                pc = 0x6895;
            }
            0x6895 => {
                h.a = 0xD3;
                h.wr(0xC0C8, h.a);
                h.a = 0xD4;
                h.wr(0xC0C9, h.a);
                h.a = 0xD5;
                h.wr(0xC0CA, h.a);
                h.a = 0xD6;
                h.wr(0xC0CB, h.a);
                return;
            }
            0x68AA => {
                h.call_out(0x12D0);
                h.a = h.rd(0xC8F4);
                h.sub(0x10);
                h.wr(0xDA31, h.a);
                h.set_hl(0x0301);
                h.call_out(0x0010);
                h.a = h.rd(0xDA33);
                h.c = h.a;
                h.a = h.rd(0xC899);
                h.and(0x07);
                let v = h.c;
                let v = h.swap(v);
                h.c = v;
                h.or(h.c);
                h.c = h.a;
                h.a = h.rd(0xC8F6);
                h.and(0x01);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.c);
                h.l = h.a;
                h.h = 0x03;
                h.set_de(0xC0C8);
                h.call_out(0x097A);
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$68D9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_68d9(h: &mut Home) {
    let mut pc: u16 = 0x68D9;
    loop {
        match pc {
            0x68D9 => {
                h.set_hl(0xC0C8);
                h.b = 0x10;
                pc = 0x68DE;
            }
            0x68DE => {
                h.a = h.rd(h.hl());
                h.cp(0xF0);
                if h.zero {
                    pc = 0x68E8;
                    continue;
                }
                pc = 0x68E3;
            }
            0x68E3 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x68DE;
                    continue;
                }
                pc = 0x68E7;
            }
            0x68E7 => {
                return;
            }
            0x68E8 => {
                h.a = 0x9F;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x68E8;
                    continue;
                }
                pc = 0x68EE;
            }
            0x68EE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$68EF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_68ef(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x68EF;
    loop {
        match pc {
            0x68EF => {
                h.set_hl(0xC0C8);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x6904;
                    continue;
                }
                pc = 0x68F6;
            }
            0x68F6 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x6904;
                    continue;
                }
                pc = 0x68FA;
            }
            0x68FA => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x6904;
                    continue;
                }
                pc = 0x68FE;
            }
            0x68FE => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(0x9F);
                if h.zero {
                    pc = 0x6917;
                    continue;
                }
                pc = 0x6904;
            }
            0x6904 => {
                h.set_hl(0x6985);
                pc = 0x6907;
            }
            0x6907 => {
                h.set_de(0xC0C8);
                h.b = 0x08;
                st.push(h.hl());
                pc = 0x690D;
            }
            0x690D => {
                h.a = h.rd(h.de());
                let v = h.rd(h.hl());
                h.cp(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                if !h.zero {
                    pc = 0x6919;
                    continue;
                }
                pc = 0x6913;
            }
            0x6913 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x690D;
                    continue;
                }
                pc = 0x6916;
            }
            0x6916 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x6917;
            }
            0x6917 => {
                h.carry = true;
                return;
            }
            0x6919 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x08);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x6907;
                    continue;
                }
                pc = 0x6927;
            }
            0x6927 => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$692A`: reads `$C8F2`, `$C8F3`; calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_692a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x692A;
    loop {
        match pc {
            0x692A => {
                h.c = 0x00;
                pc = 0x692C;
            }
            0x692C => {
                h.a = h.c;
                st.push(h.bc());
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6982;
                    continue;
                }
                pc = 0x6939;
            }
            0x6939 => {
                h.a = h.l;
                h.add(0x01);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(0xC8F2);
                h.e = h.a;
                h.a = h.rd(0xC8F3);
                h.d = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                h.or(h.e);
                if h.zero {
                    pc = 0x697C;
                    continue;
                }
                pc = 0x6953;
            }
            0x6953 => {
                h.set_de(0xC0C8);
                h.b = 0x08;
                pc = 0x6958;
            }
            0x6958 => {
                h.a = h.rd(h.de());
                h.cp(0x9F);
                if h.zero {
                    pc = 0x696F;
                    continue;
                }
                pc = 0x695D;
            }
            0x695D => {
                h.cp(0xF0);
                if h.zero {
                    pc = 0x696F;
                    continue;
                }
                pc = 0x6961;
            }
            0x6961 => {
                h.cp(0x00);
                if h.zero {
                    pc = 0x696F;
                    continue;
                }
                pc = 0x6965;
            }
            0x6965 => {
                let v = h.rd(h.hl());
                h.cp(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                if !h.zero {
                    pc = 0x697C;
                    continue;
                }
                pc = 0x696A;
            }
            0x696A => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6958;
                    continue;
                }
                pc = 0x696D;
            }
            0x696D => {
                h.carry = true;
                return;
            }
            0x696F => {
                h.a = h.rd(h.hl());
                h.cp(0x9F);
                if h.zero {
                    pc = 0x696D;
                    continue;
                }
                pc = 0x6974;
            }
            0x6974 => {
                h.cp(0xF0);
                if h.zero {
                    pc = 0x696D;
                    continue;
                }
                pc = 0x6978;
            }
            0x6978 => {
                h.cp(0x00);
                if h.zero {
                    pc = 0x696D;
                    continue;
                }
                pc = 0x697C;
            }
            0x697C => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.a = h.c;
                h.cp(0x14);
                if !h.zero {
                    pc = 0x692C;
                    continue;
                }
                pc = 0x6982;
            }
            0x6982 => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$09:$69F6`: reads `$C8DA`, `$C8DB`, `$C90C`; writes `$C90C`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1DBE`; calls `$09:$4076`, `$09:$6A83`, `$09:$6A96`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_69f6(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x69F6;
    loop {
        match pc {
            0x69F6 => {
                h.a = h.rd(0xC8DB);
                h.c = 0x11;
                dispatch_home("mul_a_c", h);
                h.a = h.rd(0xC8DA);
                h.add(h.l);
                h.set_de(0x6607);
                h.c = h.a;
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6A1A;
                    continue;
                }
                pc = 0x6A0A;
            }
            0x6A0A => {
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
                pc = 0x6A1A;
            }
            0x6A1A => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x6A1D;
            }
            0x6A1D => {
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
                pc = 0x6A27;
            }
            0x6A27 => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b09_4076(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6A4D;
                    continue;
                }
                pc = 0x6A3C;
            }
            0x6A3C => {
                h.a = 0xA0;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6A4D;
                    continue;
                }
                pc = 0x6A42;
            }
            0x6A42 => {
                h.a = h.rd(0xC90C);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6A4D;
                    continue;
                }
                pc = 0x6A4B;
            }
            0x6A4B => {
                h.a = 0xA0;
                pc = 0x6A4D;
            }
            0x6A4D => {
                h.wr(0xFFD7, h.a);
                h.a = h.b;
                h.cp(0x41);
                if h.zero {
                    pc = 0x6A7F;
                    continue;
                }
                pc = 0x6A54;
            }
            0x6A54 => {
                h.cp(0x42);
                if h.zero {
                    pc = 0x6A7F;
                    continue;
                }
                pc = 0x6A58;
            }
            0x6A58 => {
                h.cp(0x43);
                if h.zero {
                    pc = 0x6A7F;
                    continue;
                }
                pc = 0x6A5C;
            }
            0x6A5C => {
                h.cp(0x52);
                if h.zero {
                    pc = 0x6A7F;
                    continue;
                }
                pc = 0x6A60;
            }
            0x6A60 => {
                h.cp(0x53);
                if h.zero {
                    pc = 0x6A7F;
                    continue;
                }
                pc = 0x6A64;
            }
            0x6A64 => {
                h.cp(0x54);
                if h.zero {
                    pc = 0x6A7F;
                    continue;
                }
                pc = 0x6A68;
            }
            0x6A68 => {
                b09_6a96(h);
                h.a = h.b;
                h.cp(0x40);
                if h.zero {
                    pc = 0x6A76;
                    continue;
                }
                pc = 0x6A70;
            }
            0x6A70 => {
                h.cp(0x51);
                if h.zero {
                    pc = 0x6A79;
                    continue;
                }
                pc = 0x6A74;
            }
            0x6A74 => {
                pc = 0x6A7F;
                continue;
            }
            0x6A76 => {
                b09_6a83(h);
                pc = 0x6A79;
            }
            0x6A79 => {
                b09_6a83(h);
                b09_6a83(h);
                pc = 0x6A7F;
            }
            0x6A7F => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                pc = 0x6A1D;
                continue;
            }
            _ => return,
        }
    }
}

/// `$09:$6A83` (also entered at `$09:$6A96`): reads `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1AAD`; calls `$09:$4076`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_6a83(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0xFFD5);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.a = h.rd(0xFFD5);
    h.l = h.a;
    h.a = h.rd(0xFFD6);
    h.h = h.a;
    st.push(h.de());
    st.push(h.bc());
    b09_4076(h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.a = h.rd(0xFFD7);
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
}

/// `$09:$6A96`: reads `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_6a96(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xFFD7);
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
}

/// `$09:$6AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_6aad(h: &mut Home) {
    let mut pc: u16 = 0x6AAD;
    loop {
        match pc {
            0x6AAD => {
                h.set_hl(0xC0C8);
                h.b = 0x08;
                h.c = 0x00;
                pc = 0x6AB4;
            }
            0x6AB4 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if h.zero {
                    return;
                }
                pc = 0x6AB7;
            }
            0x6AB7 => {
                h.set_de(h.de().wrapping_add(1));
                h.cp(0x8D);
                if h.zero {
                    pc = 0x6AB4;
                    continue;
                }
                pc = 0x6ABC;
            }
            0x6ABC => {
                h.cp(0x8E);
                if h.zero {
                    pc = 0x6AB4;
                    continue;
                }
                pc = 0x6AC0;
            }
            0x6AC0 => {
                h.cp(0x9F);
                if h.zero {
                    pc = 0x6AB4;
                    continue;
                }
                pc = 0x6AC4;
            }
            0x6AC4 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x6AB4;
                continue;
            }
            _ => return,
        }
    }
}

/// `$09:$6AC8`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$09:$4076`, `$09:$6AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b09_6ac8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6AC8;
    loop {
        match pc {
            0x6AC8 => {
                b09_6aad(h);
                h.set_de(0x6B06);
                h.b = 0x00;
                pc = 0x6AD0;
            }
            0x6AD0 => {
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
                pc = 0x6ADA;
            }
            0x6ADA => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b09_4076(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6AEF;
                    continue;
                }
                pc = 0x6AED;
            }
            0x6AED => {
                h.a = 0xA0;
                pc = 0x6AEF;
            }
            0x6AEF => {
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
                pc = 0x6AD0;
                continue;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b09_4005" => b09_4005(h),
        "b09_4029" => b09_4029(h),
        "b09_402e" => b09_402e(h),
        "b09_4033" => b09_4033(h),
        "b09_403d" => b09_403d(h),
        "b09_404a" => b09_404a(h),
        "b09_4059" => b09_4059(h),
        "b09_406d" => b09_406d(h),
        "b09_4076" => b09_4076(h),
        "b09_40c9" => b09_40c9(h),
        "b09_40fa" => b09_40fa(h),
        "b09_412f" => b09_412f(h),
        "b09_4168" => b09_4168(h),
        "b09_41b6" => b09_41b6(h),
        "b09_4204" => b09_4204(h),
        "b09_4236" => b09_4236(h),
        "b09_4256" => b09_4256(h),
        "b09_42f1" => b09_42f1(h),
        "b09_434a" => b09_434a(h),
        "b09_43b7" => b09_43b7(h),
        "b09_43e9" => b09_43e9(h),
        "b09_43fe" => b09_43fe(h),
        "b09_442a" => b09_442a(h),
        "b09_442f" => b09_442f(h),
        "b09_448e" => b09_448e(h),
        "b09_44db" => b09_44db(h),
        "b09_44ff" => b09_44ff(h),
        "b09_4530" => b09_4530(h),
        "b09_456d" => b09_456d(h),
        "b09_45e5" => b09_45e5(h),
        "b09_45f3" => b09_45f3(h),
        "b09_4601" => b09_4601(h),
        "b09_464c" => b09_464c(h),
        "b09_465a" => b09_465a(h),
        "b09_4691" => b09_4691(h),
        "b09_46e7" => b09_46e7(h),
        "b09_46f1" => b09_46f1(h),
        "b09_4707" => b09_4707(h),
        "b09_4721" => b09_4721(h),
        "b09_4795" => b09_4795(h),
        "b09_47a8" => b09_47a8(h),
        "b09_47cd" => b09_47cd(h),
        "b09_47e7" => b09_47e7(h),
        "b09_480a" => b09_480a(h),
        "b09_4824" => b09_4824(h),
        "b09_4875" => b09_4875(h),
        "b09_4880" => b09_4880(h),
        "b09_4890" => b09_4890(h),
        "b09_48f8" => b09_48f8(h),
        "b09_4908" => b09_4908(h),
        "b09_4915" => b09_4915(h),
        "b09_494c" => b09_494c(h),
        "b09_4993" => b09_4993(h),
        "b09_49fa" => b09_49fa(h),
        "b09_4a1e" => b09_4a1e(h),
        "b09_4a6a" => b09_4a6a(h),
        "b09_4aca" => b09_4aca(h),
        "b09_4aeb" => b09_4aeb(h),
        "b09_4b09" => b09_4b09(h),
        "b09_4b27" => b09_4b27(h),
        "b09_4b3d" => b09_4b3d(h),
        "b09_4b62" => b09_4b62(h),
        "b09_4b7c" => b09_4b7c(h),
        "b09_4bc8" => b09_4bc8(h),
        "b09_4c24" => b09_4c24(h),
        "b09_4c81" => b09_4c81(h),
        "b09_4ce9" => b09_4ce9(h),
        "b09_4cf9" => b09_4cf9(h),
        "b09_4d06" => b09_4d06(h),
        "b09_4d6b" => b09_4d6b(h),
        "b09_4dbb" => b09_4dbb(h),
        "b09_4e05" => b09_4e05(h),
        "b09_4e29" => b09_4e29(h),
        "b09_4e73" => b09_4e73(h),
        "b09_4ebc" => b09_4ebc(h),
        "b09_4edd" => b09_4edd(h),
        "b09_4ee8" => b09_4ee8(h),
        "b09_4ef9" => b09_4ef9(h),
        "b09_4f0b" => b09_4f0b(h),
        "b09_4f56" => b09_4f56(h),
        "b09_4f69" => b09_4f69(h),
        "b09_4fb3" => b09_4fb3(h),
        "b09_5023" => b09_5023(h),
        "b09_5049" => b09_5049(h),
        "b09_5080" => b09_5080(h),
        "b09_50e8" => b09_50e8(h),
        "b09_50f0" => b09_50f0(h),
        "b09_50fa" => b09_50fa(h),
        "b09_5104" => b09_5104(h),
        "b09_511a" => b09_511a(h),
        "b09_5130" => b09_5130(h),
        "b09_5161" => b09_5161(h),
        "b09_5177" => b09_5177(h),
        "b09_5199" => b09_5199(h),
        "b09_51e5" => b09_51e5(h),
        "b09_51f0" => b09_51f0(h),
        "b09_51f2" => b09_51f2(h),
        "b09_5200" => b09_5200(h),
        "b09_527e" => b09_527e(h),
        "b09_528e" => b09_528e(h),
        "b09_529b" => b09_529b(h),
        "b09_52fd" => b09_52fd(h),
        "b09_534f" => b09_534f(h),
        "b09_537d" => b09_537d(h),
        "b09_539e" => b09_539e(h),
        "b09_53af" => b09_53af(h),
        "b09_53bd" => b09_53bd(h),
        "b09_53dc" => b09_53dc(h),
        "b09_53e9" => b09_53e9(h),
        "b09_5439" => b09_5439(h),
        "b09_549b" => b09_549b(h),
        "b09_54ff" => b09_54ff(h),
        "b09_5519" => b09_5519(h),
        "b09_552f" => b09_552f(h),
        "b09_5560" => b09_5560(h),
        "b09_5576" => b09_5576(h),
        "b09_5598" => b09_5598(h),
        "b09_55e0" => b09_55e0(h),
        "b09_565e" => b09_565e(h),
        "b09_566e" => b09_566e(h),
        "b09_567b" => b09_567b(h),
        "b09_56dd" => b09_56dd(h),
        "b09_572f" => b09_572f(h),
        "b09_575b" => b09_575b(h),
        "b09_577c" => b09_577c(h),
        "b09_578d" => b09_578d(h),
        "b09_579b" => b09_579b(h),
        "b09_57cf" => b09_57cf(h),
        "b09_57dc" => b09_57dc(h),
        "b09_582c" => b09_582c(h),
        "b09_588e" => b09_588e(h),
        "b09_58f2" => b09_58f2(h),
        "b09_590c" => b09_590c(h),
        "b09_5965" => b09_5965(h),
        "b09_5999" => b09_5999(h),
        "b09_5a30" => b09_5a30(h),
        "b09_5a67" => b09_5a67(h),
        "b09_5aea" => b09_5aea(h),
        "b09_5b1a" => b09_5b1a(h),
        "b09_5b40" => b09_5b40(h),
        "b09_5b64" => b09_5b64(h),
        "b09_5b72" => b09_5b72(h),
        "b09_5bba" => b09_5bba(h),
        "b09_5bbf" => b09_5bbf(h),
        "b09_5bf1" => b09_5bf1(h),
        "b09_5bf4" => b09_5bf4(h),
        "b09_5c20" => b09_5c20(h),
        "b09_5c28" => b09_5c28(h),
        "b09_5c43" => b09_5c43(h),
        "b09_5c53" => b09_5c53(h),
        "b09_5c97" => b09_5c97(h),
        "b09_5cce" => b09_5cce(h),
        "b09_5ce0" => b09_5ce0(h),
        "b09_5cfb" => b09_5cfb(h),
        "b09_5d33" => b09_5d33(h),
        "b09_5dae" => b09_5dae(h),
        "b09_5e0a" => b09_5e0a(h),
        "b09_5e2e" => b09_5e2e(h),
        "b09_5ea7" => b09_5ea7(h),
        "b09_5eac" => b09_5eac(h),
        "b09_5eb6" => b09_5eb6(h),
        "b09_5eca" => b09_5eca(h),
        "b09_5ed6" => b09_5ed6(h),
        "b09_5f24" => b09_5f24(h),
        "b09_5f38" => b09_5f38(h),
        "b09_5f4d" => b09_5f4d(h),
        "b09_5fa2" => b09_5fa2(h),
        "b09_6004" => b09_6004(h),
        "b09_604d" => b09_604d(h),
        "b09_60ae" => b09_60ae(h),
        "b09_60fa" => b09_60fa(h),
        "b09_6120" => b09_6120(h),
        "b09_616f" => b09_616f(h),
        "b09_6174" => b09_6174(h),
        "b09_617d" => b09_617d(h),
        "b09_621f" => b09_621f(h),
        "b09_624d" => b09_624d(h),
        "b09_625d" => b09_625d(h),
        "b09_626a" => b09_626a(h),
        "b09_627b" => b09_627b(h),
        "b09_62fc" => b09_62fc(h),
        "b09_66b3" => b09_66b3(h),
        "b09_66ed" => b09_66ed(h),
        "b09_6702" => b09_6702(h),
        "b09_676b" => b09_676b(h),
        "b09_678f" => b09_678f(h),
        "b09_67dd" => b09_67dd(h),
        "b09_688e" => b09_688e(h),
        "b09_68d9" => b09_68d9(h),
        "b09_68ef" => b09_68ef(h),
        "b09_692a" => b09_692a(h),
        "b09_69f6" => b09_69f6(h),
        "b09_6a83" => b09_6a83(h),
        "b09_6a96" => b09_6a96(h),
        "b09_6aad" => b09_6aad(h),
        "b09_6ac8" => b09_6ac8(h),
        _ => return false,
    }
    true
}
