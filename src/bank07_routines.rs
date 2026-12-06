//! Bank `$07` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank07.py` runs each routine against the ROM bytes.

#![allow(clippy::self_assignment, clippy::almost_swapped, dead_code)]

use crate::home_cpu::Home;
use crate::home_routines::dispatch as home_dispatch;

fn dispatch_home(name: &str, h: &mut Home) {
    home_dispatch(name, h);
}

/// `$07:$4009`: reads `$C90D`; dispatches through `rst $00` jump tables of 5 entries; calls `$07:$4017`, `$07:$43C8`, `$07:$44A8`, `$07:$6AAF`, `$07:$6B04`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4009(h: &mut Home) {
    let mut pc: u16 = 0x4009;
    loop {
        match pc {
            0x4009 => {
                h.a = h.rd(0xC90D);
                h.set_hl(0x400D);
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
            0x4017 => {
                b07_4017(h);
                return;
            }
            0x43C8 => {
                b07_43c8(h);
                return;
            }
            0x44A8 => {
                b07_44a8(h);
                return;
            }
            0x6AAF => {
                b07_6aaf(h);
                return;
            }
            0x6B04 => {
                b07_6b04(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4017`: calls `$07:$402B`, `$07:$405C`, `$07:$690D`, `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4017(h: &mut Home) {
    h.set_hl(0xC90D);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    b07_6a8f(h);
    b07_402b(h);
    b07_690d(h);
    b07_405c(h);
    b07_690d(h);
}

/// `$07:$402B`: reads `$C8DA`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$07:$6880`, `$07:$68DC`, `$07:$6C8F`, `$07:$6D4E`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_402b(h: &mut Home) {
    h.set_de(0x704D);
    b07_68dc(h);
    h.set_de(0x7090);
    b07_68dc(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b07_6880(h);
    h.call_out(0x1FB9);
    b07_6c8f(h);
    h.set_de(0x44B4);
    h.a = h.rd(0xC8DA);
    b07_6d4e(h);
}

/// `$07:$405C`: reads `$CA8D`; calls home routines `$00:$224A`; calls `$07:$4154`, `$07:$4173`, `$07:$4181`, `$07:$41AA`, `$07:$41B7`, `$07:$4226`, `$07:$43AB`, `$07:$4469` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_405c(h: &mut Home) {
    let mut pc: u16 = 0x405C;
    loop {
        match pc {
            0x405C => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x40C4;
                    continue;
                }
                pc = 0x4062;
            }
            0x4062 => {
                h.a = 0x00;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x95C0);
                b07_43ab(h);
                h.a = 0x00;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x8500);
                b07_66b1(h);
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    pc = 0x40C4;
                    continue;
                }
                pc = 0x4085;
            }
            0x4085 => {
                h.a = 0x01;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x8800);
                b07_43ab(h);
                h.a = 0x01;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x8600);
                b07_66b1(h);
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x40C4;
                    continue;
                }
                pc = 0x40A8;
            }
            0x40A8 => {
                h.a = 0x02;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x8A40);
                b07_43ab(h);
                h.a = 0x02;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x8700);
                b07_66b1(h);
                pc = 0x40C4;
            }
            0x40C4 => {
                b07_4469(h);
                b07_4226(h);
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x40CF;
            }
            0x40CF => {
                h.a = 0x5C;
                h.set_hl(0x00E1);
                b07_4154(h);
                h.a = 0x20;
                h.set_hl(0x01C1);
                b07_4173(h);
                h.set_hl(0x00E1);
                h.a = 0x00;
                b07_4181(h);
                h.a = 0x00;
                h.set_hl(0x9590);
                b07_41aa(h);
                h.set_hl(0x01E1);
                h.a = 0x00;
                b07_41b7(h);
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x40FD;
            }
            0x40FD => {
                h.a = 0x80;
                h.set_hl(0x00E7);
                b07_4154(h);
                h.a = 0x24;
                h.set_hl(0x01C7);
                b07_4173(h);
                h.set_hl(0x00E7);
                h.a = 0x01;
                b07_4181(h);
                h.a = 0x01;
                h.set_hl(0x95A0);
                b07_41aa(h);
                h.set_hl(0x01E7);
                h.a = 0x01;
                b07_41b7(h);
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x412B;
            }
            0x412B => {
                h.a = 0xA4;
                h.set_hl(0x00ED);
                b07_4154(h);
                h.a = 0x28;
                h.set_hl(0x01CD);
                b07_4173(h);
                h.set_hl(0x00ED);
                h.a = 0x02;
                b07_4181(h);
                h.a = 0x02;
                h.set_hl(0x95B0);
                b07_41aa(h);
                h.set_hl(0x01ED);
                h.a = 0x02;
                b07_41b7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4154`: reads `$C92F`; calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4154(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4154;
    loop {
        match pc {
            0x4154 => {
                h.c = h.a;
                h.a = h.rd(0xC92F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x415A;
            }
            0x415A => {
                h.a = h.c;
                h.c = 0x06;
                pc = 0x415D;
            }
            0x415D => {
                st.push(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b07_6880(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.b = 0x06;
                pc = 0x4165;
            }
            0x4165 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4165;
                    continue;
                }
                pc = 0x416A;
            }
            0x416A => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_de(0x0020);
                let v = h.de();
                h.add_hl(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x415D;
                    continue;
                }
                pc = 0x4172;
            }
            0x4172 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4173`: calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4173(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    b07_6880(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.wr(h.hl(), h.a);
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
}

/// `$07:$4181`: reads `$C92F`; writes `$C81E`, `$C81F`, `$C820`, `$C821`; calls home routines `$00:$2229`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4181(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4181;
    loop {
        match pc {
            0x4181 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.l;
                h.wr(0xC820, h.a);
                h.a = h.h;
                h.wr(0xC821, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCACA);
                dispatch_home("monster_record", h);
                h.a = h.rd(h.hl());
                h.wr(0xC81E, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.add(0x04);
                h.wr(0xC81F, h.a);
                h.a = h.rd(0xC92F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x41A1;
            }
            0x41A1 => {
                h.set_hl(0x1706);
                h.call_out(0x0010);
                h.set_hl(0x1708);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$41AA`: calls home routines `$00:$2229`; calls `$07:$6A3D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_41aa(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.set_hl(0xCACC);
    dispatch_home("monster_record", h);
    h.a = h.rd(h.hl());
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    b07_6a3d(h);
}

/// `$07:$41B7`: reads `$FFD5`; writes `$FFD5`; calls home routines `$00:$224A`, `$00:$224F`; calls `$07:$6880`, `$07:$6FE2`, `$07:$7007`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_41b7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.wr(0xFFD5, h.a);
    b07_6880(h);
    h.a = 0xDE;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xDF;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xE4;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xFFD5);
    h.add(0x59);
    h.set_hl(h.hl().wrapping_add(1));
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_sub(1));
    h.set_hl(h.hl().wrapping_sub(1));
    st.push(h.hl());
    h.set_hl(0xCB0C);
    h.a = h.rd(0xFFD5);
    dispatch_home("record_byte", h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.c = h.a;
    h.b = 0x00;
    b07_7007(h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.add(0x20);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
    st.push(h.hl());
    b07_6880(h);
    h.a = 0xE0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xE1;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xE4;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    st.push(h.hl());
    h.set_hl(0xCB11);
    h.a = h.rd(0xFFD5);
    dispatch_home("record_word", h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    b07_6fe2(h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.add(0x20);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
    st.push(h.hl());
    b07_6880(h);
    h.a = 0xE0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xE2;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xE4;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    st.push(h.hl());
    h.set_hl(0xCB15);
    h.a = h.rd(0xFFD5);
    dispatch_home("record_word", h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    b07_6fe2(h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$07:$4226`: reads `$C92F`, `$CAB7`, `$CAB8`; writes `$C822`, `$C823`; calls home routines `$00:$2071`, `$00:$20AD`, `$00:$267E`; calls `$07:$42B4`, `$07:$6880`, `$07:$68DC`, `$07:$69B6`, `$07:$69EF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4226(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4226;
    loop {
        match pc {
            0x4226 => {
                h.a = h.rd(0xC92F);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x422B;
            }
            0x422B => {
                h.a = 0x59;
                h.wr(0xC823, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.set_hl(0x95C0);
                h.set_de(0x1401);
                b07_69b6(h);
                h.set_de(0xCA42);
                h.set_hl(0x93C0);
                b07_69ef(h);
                h.set_de(0x7CEE);
                b07_68dc(h);
                h.b = 0x00;
                h.c = 0x00;
                pc = 0x4251;
            }
            0x4251 => {
                st.push(h.bc());
                h.set_hl(0xCA94);
                h.a = h.b;
                dispatch_home("bit_test_a", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if h.zero {
                    pc = 0x425D;
                    continue;
                }
                pc = 0x425C;
            }
            0x425C => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x425D;
            }
            0x425D => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                h.a = h.b;
                h.cp(0xF0);
                if !h.zero {
                    pc = 0x4251;
                    continue;
                }
                pc = 0x4263;
            }
            0x4263 => {
                h.b = 0x00;
                h.set_hl(0x0110);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                h.a = h.rd(0xCAB8);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x00AE);
                b07_6880(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.a = h.rd(0xCAB7);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x00B1);
                b07_6880(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                b07_42b4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4290`: reads `$C92F`, `$CAB7`, `$CAB8`; calls home routines `$00:$20AD`; calls `$07:$6889`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4290(h: &mut Home) {
    let mut pc: u16 = 0x4290;
    loop {
        match pc {
            0x4290 => {
                h.a = h.rd(0xC92F);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4295;
            }
            0x4295 => {
                h.a = h.rd(0xCAB8);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x00AE);
                b07_6889(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.a = h.rd(0xCAB7);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x00B1);
                b07_6889(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$42B4`: calls `$07:$42CD`, `$07:$4301`, `$07:$4331`, `$07:$436E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_42b4(h: &mut Home) {
    h.set_hl(0x014B);
    b07_42cd(h);
    h.set_hl(0x0151);
    b07_4301(h);
    h.set_hl(0x016B);
    b07_4331(h);
    h.set_hl(0x0171);
    b07_436e(h);
}

/// `$07:$42CD`: calls home routines `$00:$2082`; calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_42cd(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x42CD;
    loop {
        match pc {
            0x42CD => {
                b07_6880(h);
                st.push(h.hl());
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x42D8;
            }
            0x42D8 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x42EE;
                    continue;
                }
                pc = 0x42DD;
            }
            0x42DD => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x42EE;
                    continue;
                }
                pc = 0x42E1;
            }
            0x42E1 => {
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
                    pc = 0x42EE;
                    continue;
                }
                pc = 0x42ED;
            }
            0x42ED => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x42EE;
            }
            0x42EE => {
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
                    pc = 0x42D8;
                    continue;
                }
                pc = 0x42FA;
            }
            0x42FA => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.b = 0x00;
                dispatch_home("window_decimal_bc_trim_2082", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4301`: calls home routines `$00:$2082`; calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4301(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4301;
    loop {
        match pc {
            0x4301 => {
                b07_6880(h);
                st.push(h.hl());
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x430C;
            }
            0x430C => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x431E;
                    continue;
                }
                pc = 0x4311;
            }
            0x4311 => {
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
                    pc = 0x431E;
                    continue;
                }
                pc = 0x431D;
            }
            0x431D => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x431E;
            }
            0x431E => {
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
                    pc = 0x430C;
                    continue;
                }
                pc = 0x432A;
            }
            0x432A => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.b = 0x00;
                dispatch_home("window_decimal_bc_trim_2082", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4331`: reads `$CA41`; calls home routines `$00:$2082`, `$00:$20EE`; calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4331(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4331;
    loop {
        match pc {
            0x4331 => {
                b07_6880(h);
                h.c = 0x00;
                h.a = h.rd(0xCA41);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4368;
                    continue;
                }
                pc = 0x433D;
            }
            0x433D => {
                st.push(h.hl());
                h.set_hl(0xB124);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4345;
            }
            0x4345 => {
                st.push(h.hl());
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x435B;
                    continue;
                }
                pc = 0x434C;
            }
            0x434C => {
                h.a = h.l;
                h.add(0x63);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x435B;
                    continue;
                }
                pc = 0x435A;
            }
            0x435A => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x435B;
            }
            0x435B => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x95);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4345;
                    continue;
                }
                pc = 0x4367;
            }
            0x4367 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x4368;
            }
            0x4368 => {
                h.b = 0x00;
                dispatch_home("window_decimal_bc_trim_2082", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$436E`: reads `$CA41`; calls home routines `$00:$2082`, `$00:$20EE`; calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_436e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x436E;
    loop {
        match pc {
            0x436E => {
                b07_6880(h);
                h.c = 0x00;
                h.a = h.rd(0xCA41);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x43A5;
                    continue;
                }
                pc = 0x437A;
            }
            0x437A => {
                st.push(h.hl());
                h.set_hl(0xB124);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4382;
            }
            0x4382 => {
                st.push(h.hl());
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4398;
                    continue;
                }
                pc = 0x4389;
            }
            0x4389 => {
                h.a = h.l;
                h.add(0x63);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4398;
                    continue;
                }
                pc = 0x4397;
            }
            0x4397 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x4398;
            }
            0x4398 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x95);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4382;
                    continue;
                }
                pc = 0x43A4;
            }
            0x43A4 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x43A5;
            }
            0x43A5 => {
                h.b = 0x00;
                dispatch_home("window_decimal_bc_trim_2082", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$43AB`: reads `$C92F`; calls home routines `$00:$1577`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_43ab(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43AB;
    loop {
        match pc {
            0x43AB => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x43AE;
            }
            0x43AE => {
                st.push(h.hl());
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x9F);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x2B);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(0xC92F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x43C4;
            }
            0x43C4 => {
                h.call_out(0x1577);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$43C8`: reads `$C846`, `$C8DA`, `$C92F`; writes `$C8DA`, `$C90E`, `$C914`, `$C92F`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$07:$402B`, `$07:$405C`, `$07:$4290`, `$07:$4469`, `$07:$6779`, `$07:$690D`, `$07:$6A8F`, `$07:$6C94`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_43c8(h: &mut Home) {
    let mut pc: u16 = 0x43C8;
    loop {
        match pc {
            0x43C8 => {
                b07_4290(h);
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC846);
                h.and(0x30);
                if h.zero {
                    pc = 0x43E1;
                    continue;
                }
                pc = 0x43D7;
            }
            0x43D7 => {
                h.a = h.rd(0xC8DA);
                h.xor(0x01);
                h.wr(0xC8DA, h.a);
                pc = 0x43F0;
                continue;
            }
            0x43E1 => {
                h.a = h.rd(0xC846);
                h.and(0xC0);
                if h.zero {
                    pc = 0x43F6;
                    continue;
                }
                pc = 0x43E8;
            }
            0x43E8 => {
                h.a = h.rd(0xC8DA);
                h.xor(0x02);
                h.wr(0xC8DA, h.a);
                pc = 0x43F0;
            }
            0x43F0 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC914, h.a);
                pc = 0x445C;
                continue;
            }
            0x43F6 => {
                h.a = h.rd(0xC846);
                h.and(0x08);
                if h.zero {
                    pc = 0x441B;
                    continue;
                }
                pc = 0x43FD;
            }
            0x43FD => {
                h.a = h.rd(0xC92F);
                h.xor(0x01);
                h.wr(0xC92F, h.a);
                h.set_hl(0xC5A0);
                h.set_bc(0x0100);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                b07_690d(h);
                b07_405c(h);
                b07_690d(h);
                pc = 0x445C;
                continue;
            }
            0x441B => {
                h.a = h.rd(0xC846);
                h.and(0x06);
                if h.zero {
                    pc = 0x442C;
                    continue;
                }
                pc = 0x4422;
            }
            0x4422 => {
                h.set_hl(0xC90D);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90D);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x445C;
                continue;
            }
            0x442C => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x445C;
                    continue;
                }
                pc = 0x4433;
            }
            0x4433 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90D);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b07_6a8f(h);
                b07_402b(h);
                b07_690d(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xC8DB);
                h.set_bc(0x0007);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                b07_4469(h);
                pc = 0x445C;
            }
            0x445C => {
                h.set_de(0x44B4);
                h.a = h.rd(0xC8DA);
                b07_6c94(h);
                b07_6779(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4469`: calls `$07:$4482`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4469(h: &mut Home) {
    h.set_hl(0x9200);
    h.a = 0x01;
    b07_4482(h);
    h.set_hl(0x9240);
    h.a = 0x02;
    b07_4482(h);
    h.set_hl(0x9280);
    h.a = 0x03;
    b07_4482(h);
}

/// `$07:$4482`: reads `$CA8D`; calls home routines `$00:$1AB9`, `$00:$2229`; calls `$07:$69EF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4482(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4482;
    loop {
        match pc {
            0x4482 => {
                h.b = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x4498;
                    continue;
                }
                pc = 0x4489;
            }
            0x4489 => {
                h.b = 0x20;
                pc = 0x448B;
            }
            0x448B => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x448B;
                    continue;
                }
                pc = 0x4497;
            }
            0x4497 => {
                return;
            }
            0x4498 => {
                st.push(h.hl());
                h.a = h.b;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.set_hl(0xCAC2);
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                b07_69ef(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$44A8`: reads `$C8DA`; dispatches through `rst $00` jump tables of 4 entries; calls `$07:$44BE`, `$07:$4A8A`, `$07:$5362`, `$07:$5C94`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_44a8(h: &mut Home) {
    let mut pc: u16 = 0x44A8;
    loop {
        match pc {
            0x44A8 => {
                h.a = h.rd(0xC8DA);
                h.set_hl(0x44AC);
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
            0x44BE => {
                b07_44be(h);
                return;
            }
            0x4A8A => {
                b07_4a8a(h);
                return;
            }
            0x5362 => {
                b07_5362(h);
                return;
            }
            0x5C94 => {
                b07_5c94(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$44BE`: reads `$C90E`; dispatches through `rst $00` jump tables of 15 entries; calls `$07:$44E0`, `$07:$45FB`, `$07:$4655`, `$07:$46AB`, `$07:$46B0`, `$07:$46B9`, `$07:$46CA`, `$07:$47FE` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_44be(h: &mut Home) {
    let mut pc: u16 = 0x44BE;
    loop {
        match pc {
            0x44BE => {
                h.a = h.rd(0xC90E);
                h.set_hl(0x44C2);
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
            0x44E0 => {
                b07_44e0(h);
                return;
            }
            0x45FB => {
                b07_45fb(h);
                return;
            }
            0x4655 => {
                b07_4655(h);
                return;
            }
            0x46AB => {
                b07_46ab(h);
                return;
            }
            0x46B0 => {
                b07_46b0(h);
                return;
            }
            0x46B9 => {
                b07_46b9(h);
                return;
            }
            0x46CA => {
                b07_46ca(h);
                return;
            }
            0x47FE => {
                b07_47fe(h);
                return;
            }
            0x4830 => {
                b07_4830(h);
                return;
            }
            0x48AB => {
                b07_48ab(h);
                return;
            }
            0x48E6 => {
                b07_48e6(h);
                return;
            }
            0x4A12 => {
                b07_4a12(h);
                return;
            }
            0x4A5A => {
                b07_4a5a(h);
                return;
            }
            0x4A66 => {
                b07_4a66(h);
                return;
            }
            0x4A78 => {
                b07_4a78(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$44E0` (also entered at `$07:$44E3`): reads `$C8DB`; writes `$CAC0`; calls `$07:$4469`, `$07:$451E`, `$07:$466D`, `$07:$4689`, `$07:$68DC`, `$07:$690D`, `$07:$6C8F`, `$07:$6D4E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_44e0(h: &mut Home) {
    b07_4469(h);
    h.set_de(0x70AD);
    b07_68dc(h);
    h.set_de(0x70F7);
    b07_68dc(h);
    h.set_de(0x71AF);
    b07_68dc(h);
    h.a = h.rd(0xC8DB);
    h.wr(0xCAC0, h.a);
    b07_466d(h);
    b07_4689(h);
    h.set_de(0x724F);
    b07_68dc(h);
    b07_451e(h);
    b07_6c8f(h);
    h.set_de(0x4632);
    h.a = h.rd(0xC8DB);
    b07_6d4e(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$44E3`: reads `$C8DB`; writes `$CAC0`; calls `$07:$451E`, `$07:$466D`, `$07:$4689`, `$07:$68DC`, `$07:$690D`, `$07:$6C8F`, `$07:$6D4E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_44e3(h: &mut Home) {
    h.set_de(0x70AD);
    b07_68dc(h);
    h.set_de(0x70F7);
    b07_68dc(h);
    h.set_de(0x71AF);
    b07_68dc(h);
    h.a = h.rd(0xC8DB);
    h.wr(0xCAC0, h.a);
    b07_466d(h);
    b07_4689(h);
    h.set_de(0x724F);
    b07_68dc(h);
    b07_451e(h);
    b07_6c8f(h);
    h.set_de(0x4632);
    h.a = h.rd(0xC8DB);
    b07_6d4e(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$451E`: calls home routines `$00:$2082`; calls `$07:$45E2`, `$07:$45EE`, `$07:$6880`, `$07:$69EF`, `$07:$6A3D`, `$07:$6A41`, `$07:$6DA8`, `$07:$6DBA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_451e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x451E;
    loop {
        match pc {
            0x451E => {
                b07_45ee(h);
                h.set_hl(0xCAC2);
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x93C0);
                b07_69ef(h);
                h.set_hl(0xCACC);
                b07_6dba(h);
                h.set_hl(0x9300);
                b07_6a3d(h);
                h.set_hl(0xCB0C);
                b07_6dba(h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0D);
                b07_6da8(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.rd(h.hl());
                h.cp(v);
                h.a = 0x90;
                if h.carry {
                    pc = 0x4550;
                    continue;
                }
                pc = 0x454E;
            }
            0x454E => {
                h.a = 0xAC;
                pc = 0x4550;
            }
            0x4550 => {
                h.set_hl(0x8800);
                b07_6a41(h);
                h.set_hl(0xCB0C);
                b07_6dba(h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x0031);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                h.set_hl(0xCB19);
                h.set_de(0x0070);
                b07_45e2(h);
                h.set_hl(0xCB1B);
                h.set_de(0x00B0);
                b07_45e2(h);
                h.set_hl(0xCB1D);
                h.set_de(0x00F0);
                b07_45e2(h);
                h.set_hl(0xCB1F);
                h.set_de(0x0130);
                b07_45e2(h);
                h.set_hl(0xCB21);
                h.set_de(0x0170);
                b07_45e2(h);
                h.set_hl(0xCB11);
                h.set_de(0x01CC);
                b07_45e2(h);
                h.set_hl(0xCB13);
                h.set_de(0x01D0);
                b07_45e2(h);
                h.set_hl(0xCB15);
                h.set_de(0x020C);
                b07_45e2(h);
                h.set_hl(0xCB17);
                h.set_de(0x0210);
                b07_45e2(h);
                h.set_hl(0xCB0B);
                b07_6dba(h);
                h.b = h.a;
                h.set_hl(0x01F0);
                b07_6880(h);
                let v = h.b;
                h.bit(v, 0);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x45CE;
                    continue;
                }
                pc = 0x45CC;
            }
            0x45CC => {
                h.a = 0xD7;
                pc = 0x45CE;
            }
            0x45CE => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                h.bit(v, 2);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x45D7;
                    continue;
                }
                pc = 0x45D5;
            }
            0x45D5 => {
                h.a = 0xD8;
                pc = 0x45D7;
            }
            0x45D7 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                h.bit(v, 7);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x45E0;
                    continue;
                }
                pc = 0x45DE;
            }
            0x45DE => {
                h.a = 0xD9;
                pc = 0x45E0;
            }
            0x45E0 => {
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$45E2`: calls home routines `$00:$2071`; calls `$07:$6880`, `$07:$6DCD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_45e2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
    b07_6dcd(h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    b07_6880(h);
    dispatch_home("window_decimal_bc_trim_2071", h);
}

/// `$07:$45EE`: reads `$C8DB`, `$C8EB`; writes `$CAC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_45ee(h: &mut Home) {
    let mut pc: u16 = 0x45EE;
    loop {
        match pc {
            0x45EE => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    return;
                }
                pc = 0x45F4;
            }
            0x45F4 => {
                h.a = h.rd(0xC8DB);
                h.wr(0xCAC0, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$45FB`: reads `$C846`; writes `$C90D`; calls home routines `$00:$1B2C`; calls `$07:$451E`, `$07:$45EE`, `$07:$463A`, `$07:$466D`, `$07:$4689`, `$07:$690D`, `$07:$6A8F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_45fb(h: &mut Home) {
    let mut pc: u16 = 0x45FB;
    loop {
        match pc {
            0x45FB => {
                b07_463a(h);
                if h.zero {
                    pc = 0x460F;
                    continue;
                }
                pc = 0x4600;
            }
            0x4600 => {
                b07_45ee(h);
                b07_451e(h);
                b07_690d(h);
                b07_466d(h);
                b07_4689(h);
                pc = 0x460F;
            }
            0x460F => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4620;
                    continue;
                }
                pc = 0x4616;
            }
            0x4616 => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                pc = 0x4631;
                continue;
            }
            0x4620 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4631;
                    continue;
                }
                pc = 0x4628;
            }
            0x4628 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4631;
            }
            0x4631 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$463A`: reads `$CA8D`; calls `$07:$6C3F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_463a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.set_de(0x4632);
    h.set_hl(0xC8DB);
    h.a = h.rd(0xCA8D);
    h.b = h.a;
    h.a = h.rd(h.hl());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    b07_6c3f(h);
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
}

/// `$07:$4655`: writes `$C90F`; calls `$07:$466D`, `$07:$4689`, `$07:$68DC`, `$07:$690D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4655(h: &mut Home) {
    b07_466d(h);
    b07_4689(h);
    h.set_de(0x724F);
    b07_68dc(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC90F, h.a);
}

/// `$07:$466D`: calls home routines `$00:$1577`; calls `$07:$6DBA`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_466d(h: &mut Home) {
    h.set_hl(0xCACA);
    b07_6dba(h);
    h.l = h.a;
    h.h = 0x00;
    let v = h.hl();
    h.add_hl(v);
    h.a = h.l;
    h.add(0x9F);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x2B);
    h.h = h.a;
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.set_hl(0x8B00);
    h.call_out(0x1577);
}

/// `$07:$4689`: writes `$C81E`, `$C81F`, `$C820`, `$C821`; calls `$07:$6DBA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4689(h: &mut Home) {
    h.set_hl(0x0141);
    h.a = h.l;
    h.wr(0xC820, h.a);
    h.a = h.h;
    h.wr(0xC821, h.a);
    h.set_hl(0xCACA);
    b07_6dba(h);
    h.wr(0xC81E, h.a);
    h.a = 0x04;
    h.wr(0xC81F, h.a);
    h.set_hl(0x1706);
    h.call_out(0x0010);
    h.set_hl(0x1708);
    h.call_out(0x0010);
}

/// `$07:$46AB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_46ab(h: &mut Home) {
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$46B0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_46b0(h: &mut Home) {
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$46B9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_46b9(h: &mut Home) {
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.dec8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.dec8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.dec8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.dec8(v);
    h.wr(h.hl(), v);
}

/// `$07:$46CA`: calls `$07:$46D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_46ca(h: &mut Home) {
    b07_46d2(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$46D2`: reads `$CAC0`, `$FFD5`, `$FFD6`, `$FFD7`; writes `$C822`, `$C823`, `$CAC0`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1F90`, `$00:$2082`, `$00:$223B`; calls `$07:$45EE`, `$07:$66B1`, `$07:$6880`, `$07:$68DC`, `$07:$690D`, `$07:$6942`, `$07:$69B6`, `$07:$69EF` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_46d2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x46D2;
    loop {
        match pc {
            0x46D2 => {
                b07_45ee(h);
                h.set_hl(0xCAC2);
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x93C0);
                b07_69ef(h);
                h.set_hl(0xCACC);
                b07_6dba(h);
                h.set_hl(0x9300);
                b07_6a3d(h);
                h.set_hl(0xCB0C);
                b07_6dba(h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0D);
                b07_6da8(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.rd(h.hl());
                h.cp(v);
                h.a = 0x90;
                if h.carry {
                    pc = 0x4704;
                    continue;
                }
                pc = 0x4702;
            }
            0x4702 => {
                h.a = 0xAC;
                pc = 0x4704;
            }
            0x4704 => {
                h.set_hl(0x8800);
                b07_6a41(h);
                b07_6d8b(h);
                h.d = h.a;
                h.set_hl(0x0107);
                h.call_out(0x0010);
                h.a = h.d;
                h.wr(0xC823, h.a);
                h.a = 0x0A;
                h.wr(0xC822, h.a);
                h.set_hl(0x9330);
                h.set_de(0x0901);
                b07_69b6(h);
                h.set_hl(0xCACB);
                b07_6dba(h);
                h.c = h.a;
                st.push(h.bc());
                h.set_hl(0xCB23);
                b07_6dba(h);
                h.set_hl(0x95B0);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                b07_6942(h);
                h.set_hl(0xCACA);
                b07_6dba(h);
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_hl(0x94C0);
                h.set_de(0x0901);
                b07_69b6(h);
                h.set_hl(0xCACD);
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x9550);
                b07_69ef(h);
                h.set_de(0x727B);
                b07_68dc(h);
                h.set_de(0x7333);
                b07_68dc(h);
                h.set_hl(0xCB0C);
                b07_6dba(h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x0031);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                h.set_hl(0xCB0E);
                b07_6da8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFD5, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFD6, h.a);
                h.a = h.rd(h.hl());
                h.wr(0xFFD7, h.a);
                h.set_hl(0x016B);
                b07_6880(h);
                dispatch_home("window_decimal_24", h);
                h.set_hl(0xCB0E);
                b07_6da8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFD5, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFD6, h.a);
                h.a = h.rd(h.hl());
                h.wr(0xFFD7, h.a);
                h.a = h.rd(0xCAC0);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b07_6d8b(h);
                h.wr(0xCAC0, h.a);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x63);
                if h.zero {
                    pc = 0x47CA;
                    continue;
                }
                pc = 0x47B8;
            }
            0x47B8 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0D);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x47CA;
                    continue;
                }
                pc = 0x47C6;
            }
            0x47C6 => {
                h.set_hl(0x1300);
                h.call_out(0x0010);
                pc = 0x47CA;
            }
            0x47CA => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xCAC0, h.a);
                h.set_hl(0xCB0E);
                b07_6da8(h);
                h.a = h.rd(0xFFD5);
                let v = h.rd(h.hl());
                h.sub(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xFFD6);
                let v = h.rd(h.hl());
                h.sbc(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFD6, h.a);
                h.a = h.rd(0xFFD7);
                let v = h.rd(h.hl());
                h.sbc(v);
                h.wr(0xFFD7, h.a);
                h.set_hl(0x020B);
                b07_6880(h);
                dispatch_home("window_decimal_24", h);
                b07_690d(h);
                h.set_hl(0xCACA);
                b07_6dba(h);
                h.set_hl(0x8500);
                b07_66b1(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$47FE`: reads `$C846`; writes `$C90E`; calls home routines `$00:$1B2C`; calls `$07:$44E3`, `$07:$463A`, `$07:$66C8`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_47fe(h: &mut Home) {
    let mut pc: u16 = 0x47FE;
    loop {
        match pc {
            0x47FE => {
                b07_463a(h);
                if h.zero {
                    pc = 0x480A;
                    continue;
                }
                pc = 0x4803;
            }
            0x4803 => {
                h.a = 0x0D;
                h.wr(0xC90E, h.a);
                pc = 0x482F;
                continue;
            }
            0x480A => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x481B;
                    continue;
                }
                pc = 0x4811;
            }
            0x4811 => {
                b07_44e3(h);
                h.a = 0x01;
                h.wr(0xC90E, h.a);
                pc = 0x482F;
                continue;
            }
            0x481B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x482C;
                    continue;
                }
                pc = 0x4823;
            }
            0x4823 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x482C;
            }
            0x482C => {
                b07_66c8(h);
                pc = 0x482F;
            }
            0x482F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4830`: calls home routines `$00:$1577`; calls `$07:$486B`, `$07:$68A0`, `$07:$68DC`, `$07:$690D`, `$07:$6DBA`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4830(h: &mut Home) {
    h.set_de(0x71F7);
    b07_68a0(h);
    b07_486b(h);
    h.set_de(0x737B);
    b07_68dc(h);
    b07_690d(h);
    h.set_hl(0xCACA);
    b07_6dba(h);
    h.l = h.a;
    h.h = 0x00;
    let v = h.hl();
    h.add_hl(v);
    h.a = h.l;
    h.add(0x9F);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x2B);
    h.h = h.a;
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.set_hl(0x8B00);
    h.call_out(0x1577);
    h.set_de(0x724F);
    b07_68dc(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$486B` (also entered at `$07:$488E`): writes `$C822`, `$C823`; calls `$07:$488E`, `$07:$69B6`, `$07:$6DA8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_486b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.set_hl(0xCAEA);
    b07_6da8(h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x9650);
    b07_488e(h);
    b07_488e(h);
    b07_488e(h);
    h.set_hl(0x8830);
    b07_488e(h);
    b07_488e(h);
    b07_488e(h);
    b07_488e(h);
    st.push(h.de());
    st.push(h.hl());
    h.a = h.rd(h.de());
    h.wr(0xC823, h.a);
    h.a = 0x06;
    h.wr(0xC822, h.a);
    h.set_de(0x0901);
    b07_69b6(h);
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
}

/// `$07:$488E`: writes `$C822`, `$C823`; calls `$07:$69B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_488e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
    st.push(h.hl());
    h.a = h.rd(h.de());
    h.wr(0xC823, h.a);
    h.a = 0x06;
    h.wr(0xC822, h.a);
    h.set_de(0x0901);
    b07_69b6(h);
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
}

/// `$07:$48AB` (also entered at `$07:$48BF`): reads `$C846`; calls home routines `$00:$1B2C`; calls `$07:$45EE`, `$07:$463A`, `$07:$466D`, `$07:$4689`, `$07:$486B`, `$07:$690D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_48ab(h: &mut Home) {
    let mut pc: u16 = 0x48AB;
    loop {
        match pc {
            0x48AB => {
                b07_463a(h);
                if h.zero {
                    pc = 0x48BF;
                    continue;
                }
                pc = 0x48B0;
            }
            0x48B0 => {
                b07_45ee(h);
                b07_486b(h);
                b07_690d(h);
                b07_466d(h);
                b07_4689(h);
                pc = 0x48BF;
            }
            0x48BF => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x48D4;
                    continue;
                }
                pc = 0x48C6;
            }
            0x48C6 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x48E5;
                continue;
            }
            0x48D4 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x48E5;
                    continue;
                }
                pc = 0x48DC;
            }
            0x48DC => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x48E5;
            }
            0x48E5 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$48BF`: reads `$C846`; calls home routines `$00:$1B2C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_48bf(h: &mut Home) {
    let mut pc: u16 = 0x48BF;
    loop {
        match pc {
            0x48BF => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x48D4;
                    continue;
                }
                pc = 0x48C6;
            }
            0x48C6 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x48E5;
                continue;
            }
            0x48D4 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x48E5;
                    continue;
                }
                pc = 0x48DC;
            }
            0x48DC => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x48E5;
            }
            0x48E5 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$48E6`: calls `$07:$48F7`, `$07:$68DC`, `$07:$690D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_48e6(h: &mut Home) {
    h.set_de(0x746B);
    b07_68dc(h);
    b07_690d(h);
    b07_48f7(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$48F7`: reads `$DA33`; writes `$C822`, `$C823`, `$DA31`; calls `$07:$66B1`, `$07:$68DC`, `$07:$690D`, `$07:$6942`, `$07:$69A5`, `$07:$69EF`, `$07:$6DA8`, `$07:$6DBA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_48f7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x48F7;
    loop {
        match pc {
            0x48F7 => {
                h.set_hl(0xCB44);
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x88C0);
                b07_69ef(h);
                h.set_hl(0xCAD8);
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x8900);
                b07_69ef(h);
                h.set_hl(0xCAD6);
                b07_6dba(h);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4927;
                    continue;
                }
                pc = 0x491D;
            }
            0x491D => {
                h.wr(0xDA31, h.a);
                h.set_hl(0x0301);
                h.call_out(0x0010);
                h.a = h.rd(0xDA33);
                pc = 0x4927;
            }
            0x4927 => {
                h.c = h.a;
                st.push(h.bc());
                h.set_hl(0xCB4C);
                b07_6dba(h);
                h.set_hl(0x95E0);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                b07_6942(h);
                h.set_hl(0xCAD6);
                b07_6dba(h);
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_hl(0x94C0);
                h.set_de(0x0901);
                b07_69a5(h);
                h.set_hl(0xCB4D);
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x8940);
                b07_69ef(h);
                h.set_hl(0xCAE1);
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x8980);
                b07_69ef(h);
                h.set_hl(0xCAD7);
                b07_6dba(h);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x497D;
                    continue;
                }
                pc = 0x4973;
            }
            0x4973 => {
                h.wr(0xDA31, h.a);
                h.set_hl(0x0301);
                h.call_out(0x0010);
                h.a = h.rd(0xDA33);
                pc = 0x497D;
            }
            0x497D => {
                h.c = h.a;
                st.push(h.bc());
                h.set_hl(0xCB55);
                b07_6dba(h);
                h.set_hl(0x9660);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                b07_6942(h);
                h.set_hl(0xCAD7);
                b07_6dba(h);
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_hl(0x9550);
                h.set_de(0x0901);
                b07_69a5(h);
                h.set_de(0x755B);
                b07_68dc(h);
                h.set_de(0x75DB);
                b07_68dc(h);
                b07_690d(h);
                h.set_hl(0xCAD7);
                b07_6dba(h);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x49C6;
                    continue;
                }
                pc = 0x49BC;
            }
            0x49BC => {
                h.set_de(0x7223);
                b07_68dc(h);
                b07_690d(h);
                return;
            }
            0x49C6 => {
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x9F);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x2B);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.set_de(0x724F);
                b07_68dc(h);
                h.set_de(0x765B);
                b07_68dc(h);
                b07_690d(h);
                h.set_hl(0xCAD6);
                b07_6dba(h);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x9F);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x2B);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.set_hl(0xCAD6);
                b07_6dba(h);
                h.set_hl(0x8600);
                b07_66b1(h);
                h.set_hl(0xCAD7);
                b07_6dba(h);
                h.set_hl(0x8700);
                b07_66b1(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4A12` (also entered at `$07:$4A1E`): reads `$C846`; writes `$C90E`; calls home routines `$00:$1B2C`; calls `$07:$463A`, `$07:$670E`, `$07:$68DC`, `$07:$690D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4a12(h: &mut Home) {
    let mut pc: u16 = 0x4A12;
    loop {
        match pc {
            0x4A12 => {
                b07_463a(h);
                if h.zero {
                    pc = 0x4A1E;
                    continue;
                }
                pc = 0x4A17;
            }
            0x4A17 => {
                h.a = 0x0E;
                h.wr(0xC90E, h.a);
                pc = 0x4A59;
                continue;
            }
            0x4A1E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4A45;
                    continue;
                }
                pc = 0x4A25;
            }
            0x4A25 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_de(0x71F7);
                b07_68dc(h);
                b07_690d(h);
                h.set_de(0x746B);
                b07_68dc(h);
                b07_690d(h);
                pc = 0x4A59;
                continue;
            }
            0x4A45 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4A56;
                    continue;
                }
                pc = 0x4A4D;
            }
            0x4A4D => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4A56;
            }
            0x4A56 => {
                b07_670e(h);
                pc = 0x4A59;
            }
            0x4A59 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4A1E`: reads `$C846`; calls home routines `$00:$1B2C`; calls `$07:$670E`, `$07:$68DC`, `$07:$690D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4a1e(h: &mut Home) {
    let mut pc: u16 = 0x4A1E;
    loop {
        match pc {
            0x4A1E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4A45;
                    continue;
                }
                pc = 0x4A25;
            }
            0x4A25 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_de(0x71F7);
                b07_68dc(h);
                b07_690d(h);
                h.set_de(0x746B);
                b07_68dc(h);
                b07_690d(h);
                pc = 0x4A59;
                continue;
            }
            0x4A45 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4A56;
                    continue;
                }
                pc = 0x4A4D;
            }
            0x4A4D => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4A56;
            }
            0x4A56 => {
                b07_670e(h);
                pc = 0x4A59;
            }
            0x4A59 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4A5A`: writes `$C90D`; calls `$07:$690D`, `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4a5a(h: &mut Home) {
    b07_6a8f(h);
    b07_690d(h);
    h.a = 0x01;
    h.wr(0xC90D, h.a);
}

/// `$07:$4A66`: writes `$C90E`; calls `$07:$45EE`, `$07:$466D`, `$07:$4689`, `$07:$46D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4a66(h: &mut Home) {
    b07_45ee(h);
    b07_46d2(h);
    b07_466d(h);
    b07_4689(h);
    h.a = 0x07;
    h.wr(0xC90E, h.a);
}

/// `$07:$4A78`: writes `$C90E`; calls `$07:$45EE`, `$07:$466D`, `$07:$4689`, `$07:$48F7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4a78(h: &mut Home) {
    b07_45ee(h);
    b07_48f7(h);
    b07_466d(h);
    b07_4689(h);
    h.a = 0x0B;
    h.wr(0xC90E, h.a);
}

/// `$07:$4A8A`: reads `$C90E`; dispatches through `rst $00` jump tables of 17 entries; calls `$07:$4AB0`, `$07:$4AC8`, `$07:$4BB2`, `$07:$4C61`, `$07:$4CCF`, `$07:$4D51`, `$07:$4EAC`, `$07:$4EFD` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4a8a(h: &mut Home) {
    let mut pc: u16 = 0x4A8A;
    loop {
        match pc {
            0x4A8A => {
                h.a = h.rd(0xC90E);
                h.set_hl(0x4A8E);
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
            0x4AB0 => {
                b07_4ab0(h);
                return;
            }
            0x4AC8 => {
                b07_4ac8(h);
                return;
            }
            0x4BB2 => {
                b07_4bb2(h);
                return;
            }
            0x4C61 => {
                b07_4c61(h);
                return;
            }
            0x4CCF => {
                b07_4ccf(h);
                return;
            }
            0x4D51 => {
                b07_4d51(h);
                return;
            }
            0x4EAC => {
                b07_4eac(h);
                return;
            }
            0x4EFD => {
                b07_4efd(h);
                return;
            }
            0x4F81 => {
                b07_4f81(h);
                return;
            }
            0x4FA7 => {
                b07_4fa7(h);
                return;
            }
            0x5205 => {
                b07_5205(h);
                return;
            }
            0x5213 => {
                b07_5213(h);
                return;
            }
            0x5214 => {
                b07_5214(h);
                return;
            }
            0x5265 => {
                b07_5265(h);
                return;
            }
            0x527A => {
                b07_527a(h);
                return;
            }
            0x52C5 => {
                b07_52c5(h);
                return;
            }
            0x5337 => {
                b07_5337(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4AB0`: reads `$C90F`; writes `$C90E`; calls `$07:$4B21`, `$07:$4B69`, `$07:$4B99`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4ab0(h: &mut Home) {
    let mut pc: u16 = 0x4AB0;
    loop {
        match pc {
            0x4AB0 => {
                b07_4b69(h);
                b07_4b21(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b07_4b99(h);
                h.a = h.rd(0xC90F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4AC2;
            }
            0x4AC2 => {
                h.a = 0x0C;
                h.wr(0xC90E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4AC8`: reads `$C8DA`, `$C90F`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$07:$4B99`, `$07:$6880`, `$07:$68DC`, `$07:$690D`, `$07:$6A8F`, `$07:$6C8F`, `$07:$6D2C`, `$07:$6D4E`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4ac8(h: &mut Home) {
    b07_4b99(h);
    b07_6a8f(h);
    h.set_de(0x704D);
    b07_68dc(h);
    h.set_de(0x7090);
    b07_68dc(h);
    h.set_de(0x7748);
    b07_68dc(h);
    h.set_de(0x77D9);
    b07_68dc(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b07_6880(h);
    h.call_out(0x1FB9);
    b07_6c8f(h);
    h.set_de(0x44B4);
    h.a = h.rd(0xC8DA);
    b07_6d4e(h);
    h.set_de(0x4C53);
    h.b = 0x05;
    h.a = h.rd(0xC90F);
    h.c = h.a;
    h.set_hl(0xC8DB);
    b07_6d2c(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$4B21` (also entered at `$07:$4B46`): reads `$C8DC`; writes `$C822`, `$C823`; calls `$07:$4B46`, `$07:$69B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4b21(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4B21;
    loop {
        match pc {
            0x4B21 => {
                h.set_de(0xCA51);
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x9700);
                b07_4b46(h);
                h.set_hl(0x8800);
                b07_4b46(h);
                b07_4b46(h);
                b07_4b46(h);
                b07_4b46(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4B4F;
                    continue;
                }
                pc = 0x4B4D;
            }
            0x4B4D => {
                h.a = 0x00;
                pc = 0x4B4F;
            }
            0x4B4F => {
                h.wr(0xC823, h.a);
                h.a = 0x08;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                b07_69b6(h);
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

/// `$07:$4B46`: writes `$C822`, `$C823`; calls `$07:$69B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4b46(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4B46;
    loop {
        match pc {
            0x4B46 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4B4F;
                    continue;
                }
                pc = 0x4B4D;
            }
            0x4B4D => {
                h.a = 0x00;
                pc = 0x4B4F;
            }
            0x4B4F => {
                h.wr(0xC823, h.a);
                h.a = 0x08;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                b07_69b6(h);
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

/// `$07:$4B69`: reads `$C8DB`, `$C8DC`; writes `$C822`, `$C823`; calls `$07:$69B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4b69(h: &mut Home) {
    let mut pc: u16 = 0x4B69;
    loop {
        match pc {
            0x4B69 => {
                h.set_hl(0xCA51);
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4B87;
                    continue;
                }
                pc = 0x4B85;
            }
            0x4B85 => {
                h.a = 0x00;
                pc = 0x4B87;
            }
            0x4B87 => {
                h.wr(0xC823, h.a);
                h.a = 0x09;
                h.wr(0xC822, h.a);
                h.set_hl(0x94C0);
                h.set_de(0x1202);
                b07_69b6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4B99`: writes `$C90F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4b99(h: &mut Home) {
    let mut pc: u16 = 0x4B99;
    loop {
        match pc {
            0x4B99 => {
                h.set_hl(0xCA51);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4BA0;
            }
            0x4BA0 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x00);
                if h.zero {
                    pc = 0x4BAD;
                    continue;
                }
                pc = 0x4BA5;
            }
            0x4BA5 => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4BAD;
                    continue;
                }
                pc = 0x4BA9;
            }
            0x4BA9 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4BA0;
                    continue;
                }
                pc = 0x4BAD;
            }
            0x4BAD => {
                h.a = h.c;
                h.wr(0xC90F, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4BB2`: reads `$C846`, `$C90F`; writes `$C8DB`, `$C8DC`, `$C90D`; calls home routines `$00:$1B2C`; calls `$07:$4B21`, `$07:$4B69`, `$07:$4C28`, `$07:$6A8F`, `$07:$6B7F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4bb2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4BB2;
    loop {
        match pc {
            0x4BB2 => {
                h.set_de(0x4C53);
                h.set_hl(0xC8DB);
                h.a = h.rd(0xC90F);
                h.c = h.a;
                h.b = 0x05;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b07_6b7f(h);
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
                    pc = 0x4BD6;
                    continue;
                }
                pc = 0x4BD3;
            }
            0x4BD3 => {
                b07_4b69(h);
                pc = 0x4BD6;
            }
            0x4BD6 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DC);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4BE3;
                    continue;
                }
                pc = 0x4BDD;
            }
            0x4BDD => {
                b07_4b21(h);
                b07_4b69(h);
                pc = 0x4BE3;
            }
            0x4BE3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4BF4;
                    continue;
                }
                pc = 0x4BEA;
            }
            0x4BEA => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                pc = 0x4C27;
                continue;
            }
            0x4BF4 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4C07;
                    continue;
                }
                pc = 0x4BFC;
            }
            0x4BFC => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4C27;
                continue;
            }
            0x4C07 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x4C27;
                    continue;
                }
                pc = 0x4C0F;
            }
            0x4C0F => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                b07_4c28(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DB, h.a);
                h.wr(0xC8DC, h.a);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4C27 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4C28`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4c28(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4C28;
    loop {
        match pc {
            0x4C28 => {
                h.set_hl(0xCA51);
                h.b = 0x14;
                pc = 0x4C2D;
            }
            0x4C2D => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4C33;
                    continue;
                }
                pc = 0x4C31;
            }
            0x4C31 => {
                h.wr(h.hl(), 0xFF);
                pc = 0x4C33;
            }
            0x4C33 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4C2D;
                    continue;
                }
                pc = 0x4C37;
            }
            0x4C37 => {
                h.c = 0x14;
                pc = 0x4C39;
            }
            0x4C39 => {
                h.set_hl(0xCA51);
                h.set_de(0xCA52);
                h.b = 0x13;
                pc = 0x4C41;
            }
            0x4C41 => {
                h.a = h.rd(h.de());
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    pc = 0x4C4A;
                    continue;
                }
                pc = 0x4C45;
            }
            0x4C45 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                pc = 0x4C4A;
            }
            0x4C4A => {
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4C41;
                    continue;
                }
                pc = 0x4C4F;
            }
            0x4C4F => {
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x4C39;
                    continue;
                }
                pc = 0x4C52;
            }
            0x4C52 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4C61`: reads `$C8DA`, `$C8DD`, `$C90F`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1577`, `$00:$1FB9`; calls `$07:$6880`, `$07:$68DC`, `$07:$690D`, `$07:$6A8F`, `$07:$6C8F`, `$07:$6D2C`, `$07:$6D4E`; hands off to `$1577`, `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4c61(h: &mut Home) {
    b07_6a8f(h);
    b07_6c8f(h);
    h.set_de(0x704D);
    b07_68dc(h);
    h.set_de(0x44B4);
    h.a = h.rd(0xC8DA);
    b07_6d4e(h);
    h.set_de(0x7090);
    b07_68dc(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b07_6880(h);
    h.call_out(0x1FB9);
    h.set_de(0x7748);
    b07_68dc(h);
    h.set_de(0x4C53);
    h.b = 0x05;
    h.a = h.rd(0xC90F);
    h.c = h.a;
    h.set_hl(0xC8DB);
    b07_6d2c(h);
    h.set_de(0x77D9);
    b07_68dc(h);
    h.set_de(0x798B);
    b07_68dc(h);
    h.set_de(0x4D4B);
    h.a = h.rd(0xC8DD);
    b07_6d4e(h);
    b07_690d(h);
    h.set_de(0x560B);
    h.set_hl(0x8E50);
    h.call_out(0x1577);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$4CCF`: reads `$C846`, `$C8DB`, `$C8DC`, `$C8DD`; writes `$DA5E`; calls home routines `$00:$1B2C`; calls `$07:$6C08`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4ccf(h: &mut Home) {
    let mut pc: u16 = 0x4CCF;
    loop {
        match pc {
            0x4CCF => {
                h.set_de(0x4D4B);
                h.set_hl(0xC8DD);
                h.b = 0x02;
                b07_6c08(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4CEF;
                    continue;
                }
                pc = 0x4CE1;
            }
            0x4CE1 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x4D4A;
                continue;
            }
            0x4CEF => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4D4A;
                    continue;
                }
                pc = 0x4CF7;
            }
            0x4CF7 => {
                h.set_hl(0xCA51);
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDA5E, h.a);
                h.set_hl(0x0302);
                h.call_out(0x0010);
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DD);
                h.cp(0x80);
                if h.zero {
                    pc = 0x4D4A;
                    continue;
                }
                pc = 0x4D26;
            }
            0x4D26 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4D4A;
            }
            0x4D4A => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4D51`: reads `$C8DE`, `$C90F`, `$DA66`, `$DA67`; calls `$07:$4DA6`, `$07:$68DC`, `$07:$690D`, `$07:$6C8F`, `$07:$6D2C`, `$07:$6D4E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4d51(h: &mut Home) {
    let mut pc: u16 = 0x4D51;
    loop {
        match pc {
            0x4D51 => {
                h.a = h.rd(0xDA66);
                h.cp(0x02);
                if h.zero {
                    pc = 0x4D6B;
                    continue;
                }
                pc = 0x4D58;
            }
            0x4D58 => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x4D6B;
                    continue;
                }
                pc = 0x4D5C;
            }
            0x4D5C => {
                h.a = h.rd(0xDA67);
                h.cp(0x00);
                if h.zero {
                    pc = 0x4D74;
                    continue;
                }
                pc = 0x4D63;
            }
            0x4D63 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x4D74;
                    continue;
                }
                pc = 0x4D67;
            }
            0x4D67 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x4D74;
                    continue;
                }
                pc = 0x4D6B;
            }
            0x4D6B => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4D74 => {
                h.set_de(0x7748);
                b07_68dc(h);
                h.set_de(0x4C53);
                h.b = 0x05;
                h.a = h.rd(0xC90F);
                h.c = h.a;
                h.set_hl(0xC8DB);
                b07_6d2c(h);
                h.set_de(0x79BE);
                b07_68dc(h);
                b07_4da6(h);
                b07_6c8f(h);
                h.set_de(0x4EF5);
                h.a = h.rd(0xC8DE);
                b07_6d4e(h);
                b07_690d(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4DA6`: reads `$C8DB`, `$C8DC`, `$C8DE`; writes `$DA5E`; calls home routines `$00:$2071`, `$00:$224A`, `$00:$224F`; calls `$07:$6880`, `$07:$68DC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4da6(h: &mut Home) {
    let mut pc: u16 = 0x4DA6;
    loop {
        match pc {
            0x4DA6 => {
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xCA51);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDA5E, h.a);
                h.cp(0x05);
                if h.zero {
                    pc = 0x4E56;
                    continue;
                }
                pc = 0x4DC6;
            }
            0x4DC6 => {
                h.cp(0x06);
                if h.zero {
                    pc = 0x4E56;
                    continue;
                }
                pc = 0x4DCB;
            }
            0x4DCB => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x4E56;
                    continue;
                }
                pc = 0x4DD0;
            }
            0x4DD0 => {
                h.cp(0x08);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DD5;
            }
            0x4DD5 => {
                h.cp(0x09);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DDA;
            }
            0x4DDA => {
                h.cp(0x0B);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DDF;
            }
            0x4DDF => {
                h.cp(0x0F);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DE4;
            }
            0x4DE4 => {
                h.cp(0x10);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DE9;
            }
            0x4DE9 => {
                h.cp(0x11);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DEE;
            }
            0x4DEE => {
                h.cp(0x12);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DF3;
            }
            0x4DF3 => {
                h.cp(0x13);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DF8;
            }
            0x4DF8 => {
                h.cp(0x14);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4DFD;
            }
            0x4DFD => {
                h.cp(0x15);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E02;
            }
            0x4E02 => {
                h.cp(0x16);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E07;
            }
            0x4E07 => {
                h.cp(0x17);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E0C;
            }
            0x4E0C => {
                h.cp(0x1F);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E11;
            }
            0x4E11 => {
                h.cp(0x20);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E16;
            }
            0x4E16 => {
                h.cp(0x21);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E1B;
            }
            0x4E1B => {
                h.cp(0x22);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E20;
            }
            0x4E20 => {
                h.cp(0x23);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E25;
            }
            0x4E25 => {
                h.cp(0x24);
                if h.zero {
                    pc = 0x4EAB;
                    continue;
                }
                pc = 0x4E2A;
            }
            0x4E2A => {
                h.set_de(0x7957);
                b07_68dc(h);
                h.set_hl(0xCB11);
                h.a = h.rd(0xC8DE);
                dispatch_home("record_word", h);
                h.set_hl(0x0201);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                h.set_hl(0xCB13);
                h.a = h.rd(0xC8DE);
                dispatch_home("record_word", h);
                h.set_hl(0x0205);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                pc = 0x4E80;
                continue;
            }
            0x4E56 => {
                h.set_de(0x7A08);
                b07_68dc(h);
                h.set_hl(0xCB15);
                h.a = h.rd(0xC8DE);
                dispatch_home("record_word", h);
                h.set_hl(0x0201);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                h.set_hl(0xCB17);
                h.a = h.rd(0xC8DE);
                dispatch_home("record_word", h);
                h.set_hl(0x0205);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                pc = 0x4E80;
            }
            0x4E80 => {
                h.set_hl(0xCB0B);
                h.a = h.rd(0xC8DE);
                dispatch_home("record_byte", h);
                h.b = h.a;
                h.set_hl(0x01C5);
                b07_6880(h);
                let v = h.b;
                h.bit(v, 0);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x4E98;
                    continue;
                }
                pc = 0x4E96;
            }
            0x4E96 => {
                h.a = 0xD7;
                pc = 0x4E98;
            }
            0x4E98 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                h.bit(v, 2);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x4EA1;
                    continue;
                }
                pc = 0x4E9F;
            }
            0x4E9F => {
                h.a = 0xD8;
                pc = 0x4EA1;
            }
            0x4EA1 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                h.bit(v, 7);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x4EAA;
                    continue;
                }
                pc = 0x4EA8;
            }
            0x4EA8 => {
                h.a = 0xD9;
                pc = 0x4EAA;
            }
            0x4EAA => {
                h.wr(h.hl(), h.a);
                pc = 0x4EAB;
            }
            0x4EAB => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4EAC`: reads `$C846`, `$CA8D`; calls home routines `$00:$1B2C`; calls `$07:$4DA6`, `$07:$690D`, `$07:$6C08`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4eac(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4EAC;
    loop {
        match pc {
            0x4EAC => {
                h.set_de(0x4EF5);
                h.set_hl(0xC8DE);
                h.a = h.rd(0xCA8D);
                h.b = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b07_6c08(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DE);
                h.and(0x7F);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0x7F);
                h.cp(h.b);
                if h.zero {
                    pc = 0x4ECE;
                    continue;
                }
                pc = 0x4EC8;
            }
            0x4EC8 => {
                b07_4da6(h);
                b07_690d(h);
                pc = 0x4ECE;
            }
            0x4ECE => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4EE3;
                    continue;
                }
                pc = 0x4ED5;
            }
            0x4ED5 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x4EF4;
                continue;
            }
            0x4EE3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4EF4;
                    continue;
                }
                pc = 0x4EEB;
            }
            0x4EEB => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4EF4;
            }
            0x4EF4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4EFD`: reads `$C8DB`, `$C8DC`, `$C8DE`, `$DA5E`, `$DA66`, `$DA69`; writes `$DA5E`, `$DA60`; calls home routines `$00:$096D`, `$00:$097A`, `$00:$0C80`, `$00:$1B2C`, `$00:$2229`; calls `$07:$68DC`, `$07:$690D`; hands off to `$097A`, `$0C80`, `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4efd(h: &mut Home) {
    let mut pc: u16 = 0x4EFD;
    loop {
        match pc {
            0x4EFD => {
                h.set_de(0xCA42);
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.set_hl(0xCAC2);
                h.a = h.rd(0xC8DE);
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xCA51);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDA5E, h.a);
                h.l = h.a;
                h.h = 0x08;
                h.set_de(0xC1A0);
                h.call_out(0x097A);
                h.a = h.rd(0xDA66);
                h.cp(0x00);
                if h.zero {
                    pc = 0x4F55;
                    continue;
                }
                pc = 0x4F42;
            }
            0x4F42 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x4F55;
                    continue;
                }
                pc = 0x4F46;
            }
            0x4F46 => {
                h.h = 0x0D;
                h.a = 0x01;
                h.l = h.a;
                dispatch_home("far_set_map", h);
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                pc = 0x4F68;
                continue;
            }
            0x4F55 => {
                h.h = 0x0D;
                h.a = h.rd(0xDA69);
                h.l = h.a;
                dispatch_home("far_set_map", h);
                h.a = h.rd(0xC8DE);
                h.wr(0xDA60, h.a);
                h.set_hl(0x0303);
                h.call_out(0x0010);
                pc = 0x4F68;
            }
            0x4F68 => {
                h.set_de(0x2E07);
                b07_68dc(h);
                b07_690d(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDA5E);
                h.cp(0x1D);
                if !h.zero {
                    return;
                }
                pc = 0x4F7B;
            }
            0x4F7B => {
                h.a = 0x57;
                h.call_out(0x1B2C);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4F81`: reads `$C825`, `$DA5E`, `$DA6A`; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4f81(h: &mut Home) {
    let mut pc: u16 = 0x4F81;
    loop {
        match pc {
            0x4F81 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4F86;
            }
            0x4F86 => {
                h.h = 0x0D;
                h.a = h.rd(0xDA6A);
                h.l = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4F96;
                    continue;
                }
                pc = 0x4F8F;
            }
            0x4F8F => {
                h.a = h.rd(0xDA5E);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4FA2;
                    continue;
                }
                pc = 0x4F96;
            }
            0x4F96 => {
                h.a = h.rd(0xDA5E);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4F9F;
                    continue;
                }
                pc = 0x4F9D;
            }
            0x4F9D => {
                h.l = 0x02;
                pc = 0x4F9F;
            }
            0x4F9F => {
                dispatch_home("far_set_map", h);
                pc = 0x4FA2;
            }
            0x4FA2 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$4FA7`: reads `$C825`, `$C8DB`, `$C8DC`, `$C8DE`, `$C8EB`, `$C925`, `$C960`, `$C962` ...; writes `$C8EC`, `$C90D`, `$C925`, `$C96C`, `$C96D`, `$C96E`, `$C96F`, `$C970` ...; calls home routines `$00:$096D`, `$00:$14CF`, `$00:$1688`, `$00:$2518`, `$00:$2652`; calls `$07:$5160`, `$07:$51B1`, `$07:$6A8F`; hands off to `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_4fa7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4FA7;
    loop {
        match pc {
            0x4FA7 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4FAC;
            }
            0x4FAC => {
                h.a = h.rd(0xDA5E);
                h.cp(0x1D);
                if h.zero {
                    pc = 0x5012;
                    continue;
                }
                pc = 0x4FB3;
            }
            0x4FB3 => {
                h.cp(0x27);
                if h.zero {
                    pc = 0x5077;
                    continue;
                }
                pc = 0x4FB8;
            }
            0x4FB8 => {
                h.a = h.rd(0xDA5E);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5002;
                    continue;
                }
                pc = 0x4FBF;
            }
            0x4FBF => {
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.wr(0xDA5F, h.a);
                h.a = h.rd(0xC8DE);
                h.wr(0xDA60, h.a);
                h.set_hl(0x0304);
                h.call_out(0x0010);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                dispatch_home("party_panel", h);
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4FFC;
                    continue;
                }
                pc = 0x4FE7;
            }
            0x4FE7 => {
                h.a = h.rd(0xDA5E);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x5002;
                    continue;
                }
                pc = 0x4FEE;
            }
            0x4FEE => {
                h.a = h.rd(0xDA65);
                h.cp(0x64);
                if h.zero {
                    pc = 0x5002;
                    continue;
                }
                pc = 0x4FF5;
            }
            0x4FF5 => {
                h.h = 0x0D;
                h.l = 0x00;
                dispatch_home("far_set_map", h);
                pc = 0x4FFC;
            }
            0x4FFC => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5011;
                continue;
            }
            0x5002 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x5008;
            }
            0x5008 => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                return;
            }
            0x5011 => {
                return;
            }
            0x5012 => {
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.wr(0xDA5F, h.a);
                h.a = h.rd(0xC8DE);
                h.wr(0xDA60, h.a);
                h.set_hl(0x0304);
                h.call_out(0x0010);
                dispatch_home("party_panel", h);
                h.a = 0x06;
                h.wr(0xD92B, h.a);
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xC96D, h.a);
                h.a = h.h;
                h.wr(0xC96E, h.a);
                h.set_hl(0x00E8);
                h.a = h.l;
                h.wr(0xC96F, h.a);
                h.a = h.h;
                h.wr(0xC970, h.a);
                h.set_hl(0x0058);
                h.a = h.l;
                h.wr(0xC971, h.a);
                h.a = h.h;
                h.wr(0xC972, h.a);
                h.a = 0x01;
                h.wr(0xC96C, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xC8EC, h.a);
                h.a = 0x03;
                h.call_out(0x1688);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                dispatch_home("text_not_plain", h);
                if h.zero {
                    return;
                }
                pc = 0x5072;
            }
            0x5072 => {
                h.set_hl(0x0109);
                h.call_out(0x0010);
                return;
            }
            0x5077 => {
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.wr(0xDA5F, h.a);
                h.a = h.rd(0xC8DE);
                h.wr(0xDA60, h.a);
                h.set_hl(0x0304);
                h.call_out(0x0010);
                dispatch_home("party_panel", h);
                h.a = h.rd(0xFFB7);
                h.l = h.a;
                h.a = h.rd(0xFFB8);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(0xFFBB);
                h.l = h.a;
                h.a = h.rd(0xFFBC);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(0xC960);
                h.wr(0xC925, h.a);
                h.set_hl(0x0B08);
                h.call_out(0x0010);
                h.set_hl(0xC300);
                dispatch_home("lz_ram_guarded", h);
                h.set_de(0xC300);
                h.a = h.rd(0xC962);
                h.l = h.a;
                h.a = h.rd(0xC963);
                h.h = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = 0x3C;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.a = h.l;
                h.add(0x1F);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = 0x3E;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.set_hl(0x1701);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFB7, h.a);
                h.wr(0xFFB8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFBB, h.a);
                h.wr(0xFFBC, h.a);
                pc = 0x50DF;
            }
            0x50DF => {
                b07_5160(h);
                h.a = h.rd(0xC925);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_hl(0x2DA7);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF92, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF93, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF95, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF96, h.a);
                h.set_hl(0xFF92);
                h.a = h.rd(0xFFA5);
                let v = h.rd(h.hl());
                h.add(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFA6);
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(0xFF95);
                h.a = h.rd(0xFFA7);
                let v = h.rd(h.hl());
                h.add(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFA8);
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                b07_51b1(h);
                if h.zero {
                    pc = 0x50DF;
                    continue;
                }
                pc = 0x5117;
            }
            0x5117 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xFFBB, h.a);
                h.a = h.h;
                h.wr(0xFFBC, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xFFB7, h.a);
                h.a = h.h;
                h.wr(0xFFB8, h.a);
                h.b = 0x31;
                h.set_hl(0xC973);
                pc = 0x512A;
            }
            0x512A => {
                h.a = h.rd(0xFF92);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF95);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF93);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.c = h.a;
                h.a = h.rd(0xFF96);
                h.or(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF8B);
                h.c = h.a;
                h.a = h.rd(0xFF8D);
                h.or(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x512A;
                    continue;
                }
                pc = 0x5143;
            }
            0x5143 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xCA37, h.a);
                h.a = 0x01;
                h.wr(0xC8EC, h.a);
                h.set_hl(0xC8EA);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                h.a = 0x03;
                h.call_out(0x1688);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5160`: reads `$C899`, `$FFAA`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; calls home routines `$00:$12D0`, `$00:$1DFB`, `$00:$1E31`; hands off to `$12D0`, `$1DFB`, `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5160(h: &mut Home) {
    let mut pc: u16 = 0x5160;
    loop {
        match pc {
            0x5160 => {
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                h.b = h.a;
                h.a = 0x08;
                h.call_out(0x1DFB);
                h.add(0x01);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                h.b = h.a;
                h.a = 0x06;
                h.call_out(0x1DFB);
                h.add(0x01);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    return;
                }
                pc = 0x51AC;
            }
            0x51AC => {
                h.cp(0x0D);
                if h.zero {
                    return;
                }
                pc = 0x51AF;
            }
            0x51AF => {
                pc = 0x5160;
                continue;
            }
            _ => return,
        }
    }
}

/// `$07:$51B1`: calls `$07:$51CB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_51b1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x51B1;
    loop {
        match pc {
            0x51B1 => {
                h.set_hl(0xD793);
                pc = 0x51B4;
            }
            0x51B4 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x51BB;
                    continue;
                }
                pc = 0x51B9;
            }
            0x51B9 => {
                let v = h.a;
                h.or(v);
                return;
            }
            0x51BB => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x51C5;
                    continue;
                }
                pc = 0x51BF;
            }
            0x51BF => {
                st.push(h.hl());
                b07_51cb(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.zero {
                    return;
                }
                pc = 0x51C5;
            }
            0x51C5 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x51B4;
                continue;
            }
            _ => return,
        }
    }
}

/// `$07:$51CB`: reads `$FF92`, `$FF93`, `$FF95`, `$FF96`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_51cb(h: &mut Home) {
    let mut pc: u16 = 0x51CB;
    loop {
        match pc {
            0x51CB => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.b = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.c = h.a;
                h.a = h.b;
                h.and(0x0F);
                h.b = h.a;
                h.a = h.rd(0xFF92);
                h.e = h.a;
                h.a = h.rd(0xFF93);
                h.d = h.a;
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                h.or(h.e);
                if !h.zero {
                    return;
                }
                pc = 0x51E9;
            }
            0x51E9 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.b = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.c = h.a;
                h.a = h.b;
                h.and(0x0F);
                h.b = h.a;
                h.a = h.rd(0xFF95);
                h.e = h.a;
                h.a = h.rd(0xFF96);
                h.d = h.a;
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                h.or(h.e);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5205`: reads `$C825`; writes `$C90D`; calls `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5205(h: &mut Home) {
    let mut pc: u16 = 0x5205;
    loop {
        match pc {
            0x5205 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x520A;
            }
            0x520A => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5213`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5213(_h: &mut Home) {}

/// `$07:$5214`: reads `$C8DA`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$C822`, `$C823`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$07:$6880`, `$07:$68DC`, `$07:$690D`, `$07:$69B6`, `$07:$6C8F`, `$07:$6D4E`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5214(h: &mut Home) {
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x0D;
    h.wr(0xC823, h.a);
    h.set_hl(0x9700);
    h.set_de(0x0901);
    b07_69b6(h);
    h.set_de(0x704D);
    b07_68dc(h);
    h.set_de(0x7090);
    b07_68dc(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b07_6880(h);
    h.call_out(0x1FB9);
    b07_6c8f(h);
    h.set_de(0x7748);
    b07_68dc(h);
    h.set_de(0x44B4);
    h.a = h.rd(0xC8DA);
    b07_6d4e(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$5265`: reads `$C846`; writes `$C90D`; calls home routines `$00:$1B2C`; calls `$07:$6A8F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5265(h: &mut Home) {
    let mut pc: u16 = 0x5265;
    loop {
        match pc {
            0x5265 => {
                h.a = h.rd(0xC846);
                h.and(0x03);
                if h.zero {
                    pc = 0x5279;
                    continue;
                }
                pc = 0x526C;
            }
            0x526C => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                pc = 0x5279;
            }
            0x5279 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$527A`: reads `$C8DB`, `$C8DC`, `$C8DF`; calls home routines `$00:$096D`, `$00:$097A`, `$00:$1B2C`; calls `$07:$68DC`, `$07:$690D`, `$07:$6C8F`, `$07:$6D4E`; hands off to `$097A`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_527a(h: &mut Home) {
    h.a = h.rd(0xC8DC);
    h.b = h.a;
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.add(h.b);
    h.b = h.a;
    h.a = h.rd(0xC8DB);
    h.and(0x7F);
    h.add(h.b);
    h.set_hl(0xCA51);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.l = h.rd(h.hl());
    h.h = 0x08;
    h.set_de(0xC190);
    h.call_out(0x097A);
    h.set_hl(0x0201);
    dispatch_home("far_set_map", h);
    h.a = 0x5C;
    h.call_out(0x1B2C);
    h.set_de(0x2E07);
    b07_68dc(h);
    h.set_de(0x7A3C);
    b07_68dc(h);
    b07_6c8f(h);
    h.set_de(0x5331);
    h.a = h.rd(0xC8DF);
    b07_6d4e(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$52C5`: reads `$C846`, `$C8DF`; calls home routines `$00:$096D`, `$00:$0C80`, `$00:$1B2C`; calls `$07:$6C08`; hands off to `$0C80`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_52c5(h: &mut Home) {
    let mut pc: u16 = 0x52C5;
    loop {
        match pc {
            0x52C5 => {
                h.set_de(0x5331);
                h.set_hl(0xC8DF);
                h.b = 0x02;
                b07_6c08(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5309;
                    continue;
                }
                pc = 0x52D7;
            }
            0x52D7 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x5330;
                continue;
            }
            0x5309 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5330;
                    continue;
                }
                pc = 0x5311;
            }
            0x5311 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DF);
                h.cp(0x81);
                if h.zero {
                    pc = 0x52D7;
                    continue;
                }
                pc = 0x531D;
            }
            0x531D => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_de(0xCA42);
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.set_hl(0x0202);
                dispatch_home("far_set_map", h);
                pc = 0x5330;
            }
            0x5330 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5337`: reads `$C825`, `$C8DB`, `$C8DC`; writes `$C90D`; calls `$07:$6A8F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5337(h: &mut Home) {
    let mut pc: u16 = 0x5337;
    loop {
        match pc {
            0x5337 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x533C;
            }
            0x533C => {
                h.a = h.rd(0xC8DC);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xCA51);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0xFF);
                h.set_hl(0x0305);
                h.call_out(0x0010);
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5362`: reads `$C90E`; dispatches through `rst $00` jump tables of 16 entries; calls `$07:$5386`, `$07:$5397`, `$07:$53E1`, `$07:$54C3`, `$07:$55DE`, `$07:$58CC`, `$07:$597F`, `$07:$5A2E` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5362(h: &mut Home) {
    let mut pc: u16 = 0x5362;
    loop {
        match pc {
            0x5362 => {
                h.a = h.rd(0xC90E);
                h.set_hl(0x5366);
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
            0x5386 => {
                b07_5386(h);
                return;
            }
            0x5397 => {
                b07_5397(h);
                return;
            }
            0x53E1 => {
                b07_53e1(h);
                return;
            }
            0x54C3 => {
                b07_54c3(h);
                return;
            }
            0x55DE => {
                b07_55de(h);
                return;
            }
            0x58CC => {
                b07_58cc(h);
                return;
            }
            0x597F => {
                b07_597f(h);
                return;
            }
            0x5A2E => {
                b07_5a2e(h);
                return;
            }
            0x5A6E => {
                b07_5a6e(h);
                return;
            }
            0x5B6A => {
                b07_5b6a(h);
                return;
            }
            0x5B78 => {
                b07_5b78(h);
                return;
            }
            0x5B86 => {
                b07_5b86(h);
                return;
            }
            0x5B94 => {
                b07_5b94(h);
                return;
            }
            0x5BE5 => {
                b07_5be5(h);
                return;
            }
            0x5C34 => {
                b07_5c34(h);
                return;
            }
            0x5C83 => {
                b07_5c83(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5386`: reads `$C8DB`; writes `$CAC0`; calls `$07:$5456`, `$07:$5572`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5386(h: &mut Home) {
    h.a = h.rd(0xC8DB);
    h.wr(0xCAC0, h.a);
    b07_5572(h);
    b07_5456(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$5397`: reads `$C8DB`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1FB9`; calls `$07:$5456`, `$07:$6880`, `$07:$68DC`, `$07:$690D`, `$07:$6A8F`, `$07:$6C8F`, `$07:$6D4E`; hands off to `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5397(h: &mut Home) {
    b07_6a8f(h);
    h.set_de(0x704D);
    b07_68dc(h);
    h.set_de(0x7090);
    b07_68dc(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b07_6880(h);
    h.call_out(0x1FB9);
    h.set_de(0x76D1);
    b07_68dc(h);
    h.set_de(0x7687);
    b07_68dc(h);
    b07_6c8f(h);
    h.set_de(0x544E);
    h.a = h.rd(0xC8DB);
    b07_6d4e(h);
    b07_690d(h);
    b07_5456(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$53E1`: reads `$C846`, `$C8DB`, `$C90F`, `$CA8D`; writes `$C8DC`, `$C90D`, `$C90E`, `$CAC0`; calls home routines `$00:$096D`, `$00:$1B2C`, `$00:$2229`; calls `$07:$5456`, `$07:$5572`, `$07:$6A8F`, `$07:$6C08`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_53e1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x53E1;
    loop {
        match pc {
            0x53E1 => {
                h.set_de(0x544E);
                h.set_hl(0xC8DB);
                h.a = h.rd(0xCA8D);
                h.b = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b07_6c08(h);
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
                    pc = 0x5409;
                    continue;
                }
                pc = 0x53FD;
            }
            0x53FD => {
                h.a = h.rd(0xC8DB);
                h.wr(0xCAC0, h.a);
                b07_5572(h);
                b07_5456(h);
                pc = 0x5409;
            }
            0x5409 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x541A;
                    continue;
                }
                pc = 0x5410;
            }
            0x5410 => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                pc = 0x5441;
                continue;
            }
            0x541A => {
                h.a = h.rd(0xC90F);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5441;
                    continue;
                }
                pc = 0x5420;
            }
            0x5420 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5441;
                    continue;
                }
                pc = 0x5427;
            }
            0x5427 => {
                h.set_hl(0xCB0B);
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5442;
                    continue;
                }
                pc = 0x5434;
            }
            0x5434 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5441;
            }
            0x5441 => {
                return;
            }
            0x5442 => {
                h.set_hl(0x0E0B);
                dispatch_home("far_set_map", h);
                h.a = 0x0A;
                h.wr(0xC90E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5456` (also entered at `$07:$5492`, `$07:$549F`): reads `$C8DD`, `$C90F`; writes `$C822`, `$C823`; calls home routines `$00:$1AB9`; calls `$07:$488E`, `$07:$5492`, `$07:$69B6`, `$07:$6DA8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5456(h: &mut Home) {
    let mut pc: u16 = 0x5456;
    loop {
        match pc {
            0x5456 => {
                h.a = h.rd(0xC90F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x549F;
                    continue;
                }
                pc = 0x545C;
            }
            0x545C => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x0D;
                h.wr(0xC823, h.a);
                h.set_hl(0x8800);
                h.set_de(0x0901);
                b07_69b6(h);
                h.set_hl(0x8890);
                h.b = 0x48;
                b07_5492(h);
                h.b = 0x48;
                b07_5492(h);
                h.b = 0x48;
                b07_5492(h);
                h.b = 0x48;
                b07_5492(h);
                h.b = 0x48;
                b07_5492(h);
                h.b = 0x48;
                b07_5492(h);
                h.b = 0x48;
                pc = 0x5492;
            }
            0x5492 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5492;
                    continue;
                }
                pc = 0x549E;
            }
            0x549E => {
                return;
            }
            0x549F => {
                h.a = h.rd(0xC8DD);
                h.cp(0x00);
                if h.zero {
                    pc = 0x54AB;
                    continue;
                }
                pc = 0x54A6;
            }
            0x54A6 => {
                h.set_hl(0xCAEE);
                pc = 0x54AE;
                continue;
            }
            0x54AB => {
                h.set_hl(0xCAEA);
                pc = 0x54AE;
            }
            0x54AE => {
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x8800);
                b07_488e(h);
                b07_488e(h);
                b07_488e(h);
                b07_488e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5492`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5492(h: &mut Home) {
    let mut pc: u16 = 0x5492;
    loop {
        match pc {
            0x5492 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5492;
                    continue;
                }
                pc = 0x549E;
            }
            0x549E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$549F`: reads `$C8DD`; calls `$07:$488E`, `$07:$6DA8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_549f(h: &mut Home) {
    let mut pc: u16 = 0x549F;
    loop {
        match pc {
            0x549F => {
                h.a = h.rd(0xC8DD);
                h.cp(0x00);
                if h.zero {
                    pc = 0x54AB;
                    continue;
                }
                pc = 0x54A6;
            }
            0x54A6 => {
                h.set_hl(0xCAEE);
                pc = 0x54AE;
                continue;
            }
            0x54AB => {
                h.set_hl(0xCAEA);
                pc = 0x54AE;
            }
            0x54AE => {
                b07_6da8(h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x8800);
                b07_488e(h);
                b07_488e(h);
                b07_488e(h);
                b07_488e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$54C3`: reads `$C8DB`, `$C8DC`, `$C90F`; calls home routines `$00:$2071`, `$00:$224F`; calls `$07:$5504`, `$07:$558D`, `$07:$6880`, `$07:$68DC`, `$07:$690D`, `$07:$6C8F`, `$07:$6D2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_54c3(h: &mut Home) {
    b07_5504(h);
    h.set_de(0x7844);
    b07_68dc(h);
    h.set_de(0x78D9);
    b07_68dc(h);
    b07_558d(h);
    h.set_hl(0xCB15);
    h.a = h.rd(0xC8DB);
    dispatch_home("record_word", h);
    h.set_hl(0x0125);
    b07_6880(h);
    dispatch_home("window_decimal_bc_trim_2071", h);
    b07_6c8f(h);
    h.set_de(0x56A4);
    h.a = h.rd(0xC8DC);
    h.b = 0x04;
    h.set_hl(0xC8DC);
    h.a = h.rd(0xC90F);
    h.c = h.a;
    b07_6d2c(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$5504`: reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8DB`, `$C8DC`, `$C8DD`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$2229`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5504(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5504;
    loop {
        match pc {
            0x5504 => {
                h.a = h.rd(0xC8DD);
                h.cp(0x00);
                if h.zero {
                    pc = 0x5510;
                    continue;
                }
                pc = 0x550B;
            }
            0x550B => {
                h.set_hl(0xCAEE);
                pc = 0x5513;
                continue;
            }
            0x5510 => {
                h.set_hl(0xCAEA);
                pc = 0x5513;
            }
            0x5513 => {
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                h.a = h.rd(0xC8DC);
                h.and(0x7F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x552B;
                    continue;
                }
                pc = 0x5529;
            }
            0x5529 => {
                h.a = 0x0F;
                pc = 0x552B;
            }
            0x552B => {
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.set_hl(0x94A0);
                h.set_de(0x1203);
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
                h.set_hl(0x5602);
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
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5572`: reads `$C8DB`; writes `$C90F`; calls home routines `$00:$2229`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5572(h: &mut Home) {
    let mut pc: u16 = 0x5572;
    loop {
        match pc {
            0x5572 => {
                h.set_hl(0xCAEA);
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                h.b = 0x08;
                h.c = 0x00;
                pc = 0x557F;
            }
            0x557F => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5588;
                    continue;
                }
                pc = 0x5584;
            }
            0x5584 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x557F;
                    continue;
                }
                pc = 0x5588;
            }
            0x5588 => {
                h.a = h.c;
                h.wr(0xC90F, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$558D`: reads `$C8DB`, `$C8DC`, `$C8DD`; calls home routines `$00:$2071`, `$00:$2229`, `$00:$224F`; calls `$07:$56E8`, `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_558d(h: &mut Home) {
    let mut pc: u16 = 0x558D;
    loop {
        match pc {
            0x558D => {
                h.a = h.rd(0xC8DD);
                h.cp(0x00);
                if h.zero {
                    pc = 0x5599;
                    continue;
                }
                pc = 0x5594;
            }
            0x5594 => {
                h.set_hl(0xCAEE);
                pc = 0x559C;
                continue;
            }
            0x5599 => {
                h.set_hl(0xCAEA);
                pc = 0x559C;
            }
            0x559C => {
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                h.a = h.rd(0xC8DC);
                h.and(0x7F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.d = 0x00;
                b07_56e8(h);
                h.c = h.e;
                h.b = h.d;
                h.a = h.e;
                h.add(0x19);
                h.e = h.a;
                h.a = h.d;
                h.adc(0xFC);
                h.d = h.a;
                h.or(h.e);
                if h.zero {
                    pc = 0x55CB;
                    continue;
                }
                pc = 0x55C1;
            }
            0x55C1 => {
                h.set_hl(0x0121);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                return;
            }
            0x55CB => {
                h.set_hl(0xCB15);
                h.a = h.rd(0xC8DB);
                dispatch_home("record_word", h);
                h.set_hl(0x0121);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$55DE`: reads `$C846`, `$C8DB`, `$C8DC`, `$C8DD`, `$C90F`; writes `$C8DD`, `$C90E`, `$DA5E`; calls home routines `$00:$096D`, `$00:$1B2C`, `$00:$2229`; calls `$07:$549F`, `$07:$5504`, `$07:$558D`, `$07:$690D`, `$07:$6B7F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_55de(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x55DE;
    loop {
        match pc {
            0x55DE => {
                h.set_de(0x56A4);
                h.set_hl(0xC8DC);
                h.a = h.rd(0xC90F);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b07_6b7f(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DC);
                h.and(0x7F);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0x7F);
                h.cp(h.b);
                if h.zero {
                    pc = 0x5608;
                    continue;
                }
                pc = 0x55FF;
            }
            0x55FF => {
                b07_558d(h);
                b07_690d(h);
                b07_5504(h);
                pc = 0x5608;
            }
            0x5608 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DD);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x561B;
                    continue;
                }
                pc = 0x560F;
            }
            0x560F => {
                b07_549f(h);
                b07_558d(h);
                b07_690d(h);
                b07_5504(h);
                pc = 0x561B;
            }
            0x561B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5635;
                    continue;
                }
                pc = 0x5622;
            }
            0x5622 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                pc = 0x56A3;
                continue;
            }
            0x5635 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x563D;
            }
            0x563D => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xCAEA);
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                h.a = h.rd(0xC8DD);
                h.and(0x7F);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8DC);
                h.and(0x7F);
                h.add(h.b);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDA5E, h.a);
                h.cp(0x2B);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x566B;
            }
            0x566B => {
                h.cp(0x2C);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x566F;
            }
            0x566F => {
                h.cp(0x2D);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x5673;
            }
            0x5673 => {
                h.cp(0x2E);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x5677;
            }
            0x5677 => {
                h.cp(0x2F);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x567B;
            }
            0x567B => {
                h.cp(0x30);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x567F;
            }
            0x567F => {
                h.cp(0x31);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x5683;
            }
            0x5683 => {
                h.cp(0x33);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x5687;
            }
            0x5687 => {
                h.cp(0x36);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x568B;
            }
            0x568B => {
                h.cp(0x37);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x568F;
            }
            0x568F => {
                h.cp(0x38);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x5693;
            }
            0x5693 => {
                h.cp(0x7E);
                if h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x5697;
            }
            0x5697 => {
                h.set_hl(0x0E0A);
                dispatch_home("far_set_map", h);
                h.a = 0x0A;
                h.wr(0xC90E, h.a);
                return;
            }
            0x56A3 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$56E8`: calls `$07:$6DBA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_56e8(h: &mut Home) {
    let mut pc: u16 = 0x56E8;
    loop {
        match pc {
            0x56E8 => {
                h.a = h.e;
                h.cp(0x70);
                if !h.zero {
                    pc = 0x56FD;
                    continue;
                }
                pc = 0x56ED;
            }
            0x56ED => {
                h.set_hl(0xCACC);
                b07_6dba(h);
                h.and(0x01);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x56FD;
                    continue;
                }
                pc = 0x56F9;
            }
            0x56F9 => {
                h.a = h.e;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.e = h.a;
                pc = 0x56FD;
            }
            0x56FD => {
                h.l = h.e;
                h.h = h.d;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x0C);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x57);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$58CC`: reads `$C8DC`, `$C8DD`, `$C90F`, `$DA5E`; calls `$07:$59DE`, `$07:$68DC`, `$07:$690D`, `$07:$6C8F`, `$07:$6D2C`, `$07:$6D4E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_58cc(h: &mut Home) {
    let mut pc: u16 = 0x58CC;
    loop {
        match pc {
            0x58CC => {
                h.a = h.rd(0xDA5E);
                h.cp(0x2B);
                if h.zero {
                    pc = 0x58F4;
                    continue;
                }
                pc = 0x58D3;
            }
            0x58D3 => {
                h.cp(0x2C);
                if h.zero {
                    pc = 0x58F4;
                    continue;
                }
                pc = 0x58D7;
            }
            0x58D7 => {
                h.cp(0x2D);
                if h.zero {
                    pc = 0x58F4;
                    continue;
                }
                pc = 0x58DB;
            }
            0x58DB => {
                h.cp(0x30);
                if h.zero {
                    pc = 0x58F4;
                    continue;
                }
                pc = 0x58DF;
            }
            0x58DF => {
                h.cp(0x31);
                if h.zero {
                    pc = 0x58F4;
                    continue;
                }
                pc = 0x58E3;
            }
            0x58E3 => {
                h.cp(0x33);
                if h.zero {
                    pc = 0x58F4;
                    continue;
                }
                pc = 0x58E7;
            }
            0x58E7 => {
                h.cp(0x36);
                if h.zero {
                    pc = 0x58F4;
                    continue;
                }
                pc = 0x58EB;
            }
            0x58EB => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x58F4 => {
                h.set_de(0x76D1);
                b07_68dc(h);
                h.set_de(0x790D);
                b07_68dc(h);
                h.set_de(0x7957);
                b07_68dc(h);
                b07_59de(h);
                b07_6c8f(h);
                h.set_de(0x544E);
                h.a = h.rd(0xC8DD);
                b07_6d4e(h);
                h.set_de(0x56A4);
                h.a = h.rd(0xC8DC);
                h.b = 0x04;
                h.set_hl(0xC8DC);
                h.a = h.rd(0xC90F);
                h.c = h.a;
                b07_6d2c(h);
                b07_690d(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$597F`: reads `$C846`, `$C8DE`, `$CA8D`; writes `$DA60`; calls home routines `$00:$0C80`, `$00:$1B2C`, `$00:$2229`; calls `$07:$59DE`, `$07:$690D`, `$07:$6C08`; hands off to `$0C80`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_597f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x597F;
    loop {
        match pc {
            0x597F => {
                h.set_de(0x544E);
                h.set_hl(0xC8DE);
                h.a = h.rd(0xCA8D);
                h.b = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b07_6c08(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.and(0x7F);
                h.b = h.a;
                h.set_hl(0xC8DE);
                h.a = h.rd(h.hl());
                h.and(0x7F);
                h.cp(h.b);
                if h.zero {
                    pc = 0x59A1;
                    continue;
                }
                pc = 0x599B;
            }
            0x599B => {
                b07_59de(h);
                b07_690d(h);
                pc = 0x59A1;
            }
            0x59A1 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x59B6;
                    continue;
                }
                pc = 0x59A8;
            }
            0x59A8 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x59DD;
                continue;
            }
            0x59B6 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x59DD;
                    continue;
                }
                pc = 0x59BE;
            }
            0x59BE => {
                h.a = h.rd(0xC8DE);
                h.and(0x7F);
                h.wr(0xDA60, h.a);
                h.set_hl(0xCAC2);
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x59DD;
            }
            0x59DD => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$59DE`: reads `$C8DE`; calls home routines `$00:$2071`, `$00:$224A`, `$00:$224F`; calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_59de(h: &mut Home) {
    let mut pc: u16 = 0x59DE;
    loop {
        match pc {
            0x59DE => {
                h.set_hl(0xCB11);
                h.a = h.rd(0xC8DE);
                dispatch_home("record_word", h);
                h.set_hl(0x0201);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                h.set_hl(0xCB13);
                h.a = h.rd(0xC8DE);
                dispatch_home("record_word", h);
                h.set_hl(0x0205);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2071", h);
                h.set_hl(0xCB0B);
                h.a = h.rd(0xC8DE);
                dispatch_home("record_byte", h);
                h.b = h.a;
                h.set_hl(0x01C5);
                b07_6880(h);
                let v = h.b;
                h.bit(v, 0);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x5A1A;
                    continue;
                }
                pc = 0x5A18;
            }
            0x5A18 => {
                h.a = 0xD7;
                pc = 0x5A1A;
            }
            0x5A1A => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                h.bit(v, 2);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x5A23;
                    continue;
                }
                pc = 0x5A21;
            }
            0x5A21 => {
                h.a = 0xD8;
                pc = 0x5A23;
            }
            0x5A23 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                h.bit(v, 7);
                h.a = 0xE0;
                if h.zero {
                    pc = 0x5A2C;
                    continue;
                }
                pc = 0x5A2A;
            }
            0x5A2A => {
                h.a = 0xD9;
                pc = 0x5A2C;
            }
            0x5A2C => {
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5A2E`: reads `$C8DB`, `$DA5E`; calls home routines `$00:$096D`, `$00:$097A`, `$00:$0C80`, `$00:$1B2C`, `$00:$2229`; calls `$07:$68DC`, `$07:$690D`; hands off to `$097A`, `$0C80`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5a2e(h: &mut Home) {
    let mut pc: u16 = 0x5A2E;
    loop {
        match pc {
            0x5A2E => {
                h.set_hl(0xCAC2);
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.a = h.rd(0xDA5E);
                h.l = h.a;
                h.h = 0x06;
                h.set_de(0xC1A0);
                h.call_out(0x097A);
                h.set_hl(0x0E00);
                h.a = h.rd(0xDA5E);
                h.cp(0x7E);
                if !h.zero {
                    pc = 0x5A58;
                    continue;
                }
                pc = 0x5A55;
            }
            0x5A55 => {
                h.set_hl(0x0E09);
                pc = 0x5A58;
            }
            0x5A58 => {
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b07_68dc(h);
                b07_690d(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x65;
                h.call_out(0x1B2C);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5A6E`: reads `$C825`, `$C8DB`, `$C8DC`, `$C8DD`, `$DA5E`; writes `$C90E`; calls home routines `$00:$096D`, `$00:$2229`; calls `$07:$5B1E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5a6e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5A6E;
    loop {
        match pc {
            0x5A6E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5A73;
            }
            0x5A73 => {
                h.a = h.rd(0xC8DD);
                h.cp(0x00);
                if h.zero {
                    pc = 0x5A7F;
                    continue;
                }
                pc = 0x5A7A;
            }
            0x5A7A => {
                h.set_hl(0xCAEE);
                pc = 0x5A82;
                continue;
            }
            0x5A7F => {
                h.set_hl(0xCAEA);
                pc = 0x5A82;
            }
            0x5A82 => {
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                h.a = h.rd(0xC8DC);
                h.and(0x7F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x0C);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x57);
                h.h = h.a;
                h.c = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                st.push(h.bc());
                h.set_hl(0xCB15);
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.sub(h.c);
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.set_hl(0x0E02);
                if h.carry {
                    pc = 0x5B16;
                    continue;
                }
                pc = 0x5AB7;
            }
            0x5AB7 => {
                h.a = h.rd(0xDA5E);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0x1404);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(0xDA5E);
                h.cp(0xFF);
                h.a = h.b;
                if h.zero {
                    pc = 0x5B0C;
                    continue;
                }
                pc = 0x5AC8;
            }
            0x5AC8 => {
                h.a = h.rd(0xDA5E);
                h.cp(0x2E);
                if h.zero {
                    pc = 0x5B06;
                    continue;
                }
                pc = 0x5ACF;
            }
            0x5ACF => {
                h.cp(0x2F);
                if h.zero {
                    pc = 0x5B06;
                    continue;
                }
                pc = 0x5AD3;
            }
            0x5AD3 => {
                h.cp(0x37);
                if h.zero {
                    pc = 0x5AFE;
                    continue;
                }
                pc = 0x5AD7;
            }
            0x5AD7 => {
                h.cp(0x38);
                if h.zero {
                    pc = 0x5AFE;
                    continue;
                }
                pc = 0x5ADB;
            }
            0x5ADB => {
                h.cp(0x7E);
                if h.zero {
                    pc = 0x5AFE;
                    continue;
                }
                pc = 0x5ADF;
            }
            0x5ADF => {
                h.set_hl(0x0E07);
                h.cp(0x36);
                if h.zero {
                    pc = 0x5AFB;
                    continue;
                }
                pc = 0x5AE6;
            }
            0x5AE6 => {
                h.set_hl(0x0E06);
                h.cp(0x33);
                if h.zero {
                    pc = 0x5AFB;
                    continue;
                }
                pc = 0x5AED;
            }
            0x5AED => {
                h.set_hl(0x0E04);
                h.cp(0x30);
                if h.zero {
                    pc = 0x5AFB;
                    continue;
                }
                pc = 0x5AF4;
            }
            0x5AF4 => {
                h.cp(0x31);
                if h.zero {
                    pc = 0x5AFB;
                    continue;
                }
                pc = 0x5AF8;
            }
            0x5AF8 => {
                h.set_hl(0x0E03);
                pc = 0x5AFB;
            }
            0x5AFB => {
                dispatch_home("far_set_map", h);
                pc = 0x5AFE;
            }
            0x5AFE => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b07_5b1e(h);
                return;
            }
            0x5B06 => {
                h.a = 0x0C;
                h.wr(0xC90E, h.a);
                return;
            }
            0x5B0C => {
                h.set_hl(0x0E08);
                h.cp(0x38);
                if h.zero {
                    pc = 0x5B16;
                    continue;
                }
                pc = 0x5B13;
            }
            0x5B13 => {
                h.set_hl(0x0E01);
                pc = 0x5B16;
            }
            0x5B16 => {
                dispatch_home("far_set_map", h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5B1E`: reads `$C8DB`, `$C8DC`, `$C8DD`; calls home routines `$00:$2229`, `$00:$2518`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5b1e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5B1E;
    loop {
        match pc {
            0x5B1E => {
                h.set_hl(0x1405);
                h.call_out(0x0010);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                dispatch_home("party_panel", h);
                h.a = h.rd(0xC8DD);
                h.cp(0x00);
                if h.zero {
                    pc = 0x5B35;
                    continue;
                }
                pc = 0x5B30;
            }
            0x5B30 => {
                h.set_hl(0xCAEE);
                pc = 0x5B38;
                continue;
            }
            0x5B35 => {
                h.set_hl(0xCAEA);
                pc = 0x5B38;
            }
            0x5B38 => {
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                h.a = h.rd(0xC8DC);
                h.and(0x7F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x0C);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x57);
                h.h = h.a;
                h.c = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                st.push(h.bc());
                h.set_hl(0xCB15);
                h.a = h.rd(0xC8DB);
                dispatch_home("monster_record", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5B6A`: reads `$C825`; writes `$C90D`; calls `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5b6a(h: &mut Home) {
    let mut pc: u16 = 0x5B6A;
    loop {
        match pc {
            0x5B6A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5B6F;
            }
            0x5B6F => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5B78`: calls `$07:$68DC`, `$07:$690D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5b78(h: &mut Home) {
    h.set_de(0x2E07);
    b07_68dc(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$5B86`: reads `$C825`; writes `$C90D`; calls `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5b86(h: &mut Home) {
    let mut pc: u16 = 0x5B86;
    loop {
        match pc {
            0x5B86 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5B8B;
            }
            0x5B8B => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5B94`: reads `$C825`; calls home routines `$00:$096D`, `$00:$0C80`, `$00:$2229`, `$00:$224F`; calls `$07:$68DC`, `$07:$690D`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5b94(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5B94;
    loop {
        match pc {
            0x5B94 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5B99;
            }
            0x5B99 => {
                h.set_hl(0xCB0B);
                h.a = 0x00;
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5BE0;
                    continue;
                }
                pc = 0x5BA5;
            }
            0x5BA5 => {
                h.a = 0x00;
                h.set_hl(0xCB13);
                dispatch_home("record_word", h);
                st.push(h.bc());
                h.a = 0x00;
                h.set_hl(0xCB11);
                dispatch_home("record_word", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x5BE0;
                    continue;
                }
                pc = 0x5BC1;
            }
            0x5BC1 => {
                h.set_hl(0xCAC2);
                h.a = 0x00;
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.set_hl(0x0E03);
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b07_68dc(h);
                b07_690d(h);
                pc = 0x5BE0;
            }
            0x5BE0 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5BE5`: reads `$C825`, `$CA8F`; calls home routines `$00:$096D`, `$00:$0C80`, `$00:$2229`, `$00:$224F`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5be5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5BE5;
    loop {
        match pc {
            0x5BE5 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5BEA;
            }
            0x5BEA => {
                h.a = h.rd(0xCA8F);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5C2F;
                    continue;
                }
                pc = 0x5BF1;
            }
            0x5BF1 => {
                h.set_hl(0xCB0B);
                h.a = 0x01;
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5C2F;
                    continue;
                }
                pc = 0x5BFD;
            }
            0x5BFD => {
                h.a = 0x01;
                h.set_hl(0xCB13);
                dispatch_home("record_word", h);
                st.push(h.bc());
                h.a = 0x01;
                h.set_hl(0xCB11);
                dispatch_home("record_word", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x5C2F;
                    continue;
                }
                pc = 0x5C19;
            }
            0x5C19 => {
                h.set_hl(0xCAC2);
                h.a = 0x01;
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.set_hl(0x0E03);
                dispatch_home("far_set_map", h);
                pc = 0x5C2F;
            }
            0x5C2F => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5C34`: reads `$C825`, `$CA90`; calls home routines `$00:$096D`, `$00:$0C80`, `$00:$2229`, `$00:$224F`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5c34(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5C34;
    loop {
        match pc {
            0x5C34 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5C39;
            }
            0x5C39 => {
                h.a = h.rd(0xCA90);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5C7E;
                    continue;
                }
                pc = 0x5C40;
            }
            0x5C40 => {
                h.set_hl(0xCB0B);
                h.a = 0x02;
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5C7E;
                    continue;
                }
                pc = 0x5C4C;
            }
            0x5C4C => {
                h.a = 0x02;
                h.set_hl(0xCB13);
                dispatch_home("record_word", h);
                st.push(h.bc());
                h.a = 0x02;
                h.set_hl(0xCB11);
                dispatch_home("record_word", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x5C7E;
                    continue;
                }
                pc = 0x5C68;
            }
            0x5C68 => {
                h.set_hl(0xCAC2);
                h.a = 0x02;
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.set_hl(0x0E03);
                dispatch_home("far_set_map", h);
                pc = 0x5C7E;
            }
            0x5C7E => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5C83`: reads `$C825`; writes `$C90D`; calls `$07:$5B1E`, `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5c83(h: &mut Home) {
    let mut pc: u16 = 0x5C83;
    loop {
        match pc {
            0x5C83 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5C88;
            }
            0x5C88 => {
                b07_5b1e(h);
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5C94`: reads `$C90E`; dispatches through `rst $00` jump tables of 12 entries; calls `$07:$5CB0`, `$07:$5CFA`, `$07:$5D4D`, `$07:$5D6D`, `$07:$5DBD`, `$07:$5EDD`, `$07:$605B`, `$07:$62DB` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5c94(h: &mut Home) {
    let mut pc: u16 = 0x5C94;
    loop {
        match pc {
            0x5C94 => {
                h.a = h.rd(0xC90E);
                h.set_hl(0x5C98);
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
            0x5CB0 => {
                b07_5cb0(h);
                return;
            }
            0x5CFA => {
                b07_5cfa(h);
                return;
            }
            0x5D4D => {
                b07_5d4d(h);
                return;
            }
            0x5D6D => {
                b07_5d6d(h);
                return;
            }
            0x5DBD => {
                b07_5dbd(h);
                return;
            }
            0x5EDD => {
                b07_5edd(h);
                return;
            }
            0x605B => {
                b07_605b(h);
                return;
            }
            0x62DB => {
                b07_62db(h);
                return;
            }
            0x6336 => {
                b07_6336(h);
                return;
            }
            0x6341 => {
                b07_6341(h);
                return;
            }
            0x634F => {
                b07_634f(h);
                return;
            }
            0x63C3 => {
                b07_63c3(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5CB0`: reads `$C8DB`, `$CA4B`, `$CA4C`, `$CA4D`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1577`, `$00:$1FB9`; calls `$07:$6880`, `$07:$68DC`, `$07:$690D`, `$07:$6A8F`, `$07:$6C8F`, `$07:$6D4E`; hands off to `$1577`, `$1FB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5cb0(h: &mut Home) {
    h.set_de(0x2E0D);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    b07_6a8f(h);
    h.set_de(0x704D);
    b07_68dc(h);
    h.set_de(0x7090);
    b07_68dc(h);
    h.a = h.rd(0xCA4B);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA4C);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xCA4D);
    h.wr(0xFFD7, h.a);
    h.set_hl(0x002E);
    b07_6880(h);
    h.call_out(0x1FB9);
    h.set_de(0x7A61);
    b07_68dc(h);
    b07_6c8f(h);
    h.set_de(0x5D43);
    h.a = h.rd(0xC8DB);
    b07_6d4e(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$5CFA`: reads `$C846`, `$C8DB`; writes `$C8E0`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$07:$6A8F`, `$07:$6C08`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5cfa(h: &mut Home) {
    let mut pc: u16 = 0x5CFA;
    loop {
        match pc {
            0x5CFA => {
                h.set_de(0x5D43);
                h.set_hl(0xC8DB);
                h.b = 0x04;
                b07_6c08(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5D16;
                    continue;
                }
                pc = 0x5D0C;
            }
            0x5D0C => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                pc = 0x5D42;
                continue;
            }
            0x5D16 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5D42;
                    continue;
                }
                pc = 0x5D1E;
            }
            0x5D1E => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.b = 0x02;
                h.a = h.rd(0xC8DB);
                h.cp(0x80);
                if h.zero {
                    pc = 0x5D3E;
                    continue;
                }
                pc = 0x5D2C;
            }
            0x5D2C => {
                h.b = 0x04;
                h.cp(0x81);
                if h.zero {
                    pc = 0x5D3E;
                    continue;
                }
                pc = 0x5D32;
            }
            0x5D32 => {
                h.b = 0x06;
                h.cp(0x83);
                if h.zero {
                    pc = 0x5D3E;
                    continue;
                }
                pc = 0x5D38;
            }
            0x5D38 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                h.b = 0x0A;
                pc = 0x5D3E;
            }
            0x5D3E => {
                h.a = h.b;
                h.wr(0xC90E, h.a);
                pc = 0x5D42;
            }
            0x5D42 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5D4D`: reads `$C8DC`, `$C8EE`; writes `$C8DC`; calls `$07:$68DC`, `$07:$690D`, `$07:$6C8F`, `$07:$6D4E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5d4d(h: &mut Home) {
    h.set_de(0x7AE7);
    b07_68dc(h);
    b07_6c8f(h);
    h.set_de(0x5DAB);
    h.a = h.rd(0xC8EE);
    h.wr(0xC8DC, h.a);
    h.a = h.rd(0xC8DC);
    b07_6d4e(h);
    b07_690d(h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$5D6D`: reads `$C846`, `$C8DC`; writes `$C8EE`, `$C90D`; calls home routines `$00:$1B2C`; calls `$07:$6A8F`, `$07:$6C6D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5d6d(h: &mut Home) {
    let mut pc: u16 = 0x5D6D;
    loop {
        match pc {
            0x5D6D => {
                h.set_de(0x5DAB);
                h.set_hl(0xC8DC);
                h.b = 0x08;
                b07_6c6d(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5D8D;
                    continue;
                }
                pc = 0x5D7F;
            }
            0x5D7F => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x5DAA;
                continue;
            }
            0x5D8D => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5DAA;
                    continue;
                }
                pc = 0x5D95;
            }
            0x5D95 => {
                h.a = h.rd(0xC8DC);
                h.and(0x7F);
                h.wr(0xC8EE, h.a);
                h.a = 0x59;
                h.call_out(0x1B2C);
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                pc = 0x5DAA;
            }
            0x5DAA => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5DBD`: reads `$C8DD`, `$C90F`, `$CA8D`; writes `$C90F`, `$C913`; calls home routines `$00:$224A`; calls `$07:$4469`, `$07:$5E51`, `$07:$68DC`, `$07:$690D`, `$07:$6C8F`, `$07:$6D4E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5dbd(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5DBD;
    loop {
        match pc {
            0x5DBD => {
                b07_4469(h);
                h.b = 0x00;
                h.a = 0x00;
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5DD1;
                    continue;
                }
                pc = 0x5DD0;
            }
            0x5DD0 => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                pc = 0x5DD1;
            }
            0x5DD1 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5DFD;
                    continue;
                }
                pc = 0x5DD8;
            }
            0x5DD8 => {
                h.a = 0x01;
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5DE7;
                    continue;
                }
                pc = 0x5DE6;
            }
            0x5DE6 => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                pc = 0x5DE7;
            }
            0x5DE7 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x5DFD;
                    continue;
                }
                pc = 0x5DEE;
            }
            0x5DEE => {
                h.a = 0x02;
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5DFD;
                    continue;
                }
                pc = 0x5DFC;
            }
            0x5DFC => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                pc = 0x5DFD;
            }
            0x5DFD => {
                h.a = h.b;
                h.wr(0xC90F, h.a);
                h.set_hl(0xC0A0);
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0xFF;
                h.a = h.rd(0xC90F);
                h.cp(0x02);
                if h.carry {
                    pc = 0x5E12;
                    continue;
                }
                pc = 0x5E10;
            }
            0x5E10 => {
                h.b = 0x01;
                pc = 0x5E12;
            }
            0x5E12 => {
                h.wr(h.hl(), h.b);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0xFF;
                h.a = h.rd(0xC90F);
                h.cp(0x03);
                if h.carry {
                    pc = 0x5E1F;
                    continue;
                }
                pc = 0x5E1D;
            }
            0x5E1D => {
                h.b = 0x02;
                pc = 0x5E1F;
            }
            0x5E1F => {
                h.wr(h.hl(), h.b);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xFF;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xFF;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xFF;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.xor(v);
                h.wr(0xC913, h.a);
                h.set_de(0x7B48);
                b07_68dc(h);
                h.set_de(0x7B89);
                b07_68dc(h);
                b07_5e51(h);
                b07_6c8f(h);
                h.set_de(0x6045);
                h.a = h.rd(0xC8DD);
                b07_6d4e(h);
                b07_690d(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5E51`: reads `$C0A0`, `$C0A1`, `$C0A2`, `$C0A3`, `$C0A4`, `$C0A5`; writes `$C0A0`, `$C0A1`, `$C0A2`; calls `$07:$5EC1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5e51(h: &mut Home) {
    let mut pc: u16 = 0x5E51;
    loop {
        match pc {
            0x5E51 => {
                h.a = h.rd(0xC0A0);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5E61;
                    continue;
                }
                pc = 0x5E58;
            }
            0x5E58 => {
                h.a = h.rd(0xC0A1);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5E67;
                    continue;
                }
                pc = 0x5E5F;
            }
            0x5E5F => {
                pc = 0x5E72;
                continue;
            }
            0x5E61 => {
                h.a = h.rd(0xC0A1);
                h.wr(0xC0A0, h.a);
                pc = 0x5E67;
            }
            0x5E67 => {
                h.a = h.rd(0xC0A2);
                h.wr(0xC0A1, h.a);
                h.a = 0xFF;
                h.wr(0xC0A2, h.a);
                pc = 0x5E72;
            }
            0x5E72 => {
                h.set_hl(0xC685);
                h.a = h.rd(0xC0A0);
                h.add(0xF1);
                h.b = h.a;
                h.a = h.rd(0xC0A0);
                b07_5ec1(h);
                h.set_hl(0xC6C5);
                h.a = h.rd(0xC0A1);
                h.add(0xF1);
                h.b = h.a;
                h.a = h.rd(0xC0A1);
                b07_5ec1(h);
                h.set_hl(0xC705);
                h.a = h.rd(0xC0A2);
                h.add(0xF1);
                h.b = h.a;
                h.a = h.rd(0xC0A2);
                b07_5ec1(h);
                h.set_hl(0xC68D);
                h.b = 0xF1;
                h.a = h.rd(0xC0A3);
                b07_5ec1(h);
                h.set_hl(0xC6CD);
                h.b = 0xF2;
                h.a = h.rd(0xC0A4);
                b07_5ec1(h);
                h.set_hl(0xC70D);
                h.b = 0xF3;
                h.a = h.rd(0xC0A5);
                b07_5ec1(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5EC1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5ec1(h: &mut Home) {
    let mut pc: u16 = 0x5EC1;
    loop {
        match pc {
            0x5EC1 => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5ED4;
                    continue;
                }
                pc = 0x5EC5;
            }
            0x5EC5 => {
                h.wr(h.hl(), h.b);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(0x20);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                return;
            }
            0x5ED4 => {
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5EDD`: reads `$C0A0`, `$C0A1`, `$C0A2`, `$C0A3`, `$C0A4`, `$C0A5`, `$C846`, `$C8DD` ...; writes `$C0A0`, `$C0A1`, `$C0A2`, `$C8DD`, `$C90D`, `$CA8E`, `$CA8F`, `$CA90` ...; calls home routines `$00:$1B2C`, `$00:$2518`; calls `$07:$5E51`, `$07:$5F45`, `$07:$604D`, `$07:$68DC`, `$07:$690D`, `$07:$6A8F`, `$07:$6C08`, `$07:$6CA9`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5edd(h: &mut Home) {
    let mut pc: u16 = 0x5EDD;
    loop {
        match pc {
            0x5EDD => {
                h.a = h.rd(0xC90F);
                h.c = h.a;
                h.a = h.rd(0xC913);
                h.cp(h.c);
                if h.zero {
                    pc = 0x5EF7;
                    continue;
                }
                pc = 0x5EE7;
            }
            0x5EE7 => {
                h.set_de(0x6045);
                h.set_hl(0xC8DD);
                h.a = h.rd(0xC913);
                h.b = h.a;
                h.a = h.c;
                h.sub(h.b);
                h.b = h.a;
                b07_6c08(h);
                pc = 0x5EF7;
            }
            0x5EF7 => {
                h.a = h.rd(0xC8DD);
                h.and(0x7F);
                h.wr(0xC8DD, h.a);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5F64;
                    continue;
                }
                pc = 0x5F06;
            }
            0x5F06 => {
                h.a = h.rd(0xC913);
                h.cp(0x00);
                if h.zero {
                    pc = 0x5F4D;
                    continue;
                }
                pc = 0x5F0D;
            }
            0x5F0D => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.set_hl(0xC0A3);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(h.hl(), 0xFF);
                h.wr(0xC0A2, h.a);
                h.set_hl(0xC0A0);
                b07_5f45(h);
                b07_5f45(h);
                h.set_hl(0xC0A0);
                b07_5f45(h);
                b07_5f45(h);
                h.set_hl(0xC0A0);
                b07_5f45(h);
                b07_5f45(h);
                b07_5e51(h);
                b07_690d(h);
                h.set_hl(0xC913);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x6044;
                continue;
            }
            0x5F4D => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x6044;
                continue;
            }
            0x5F64 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6044;
                    continue;
                }
                pc = 0x5F6C;
            }
            0x5F6C => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC90F);
                h.c = h.a;
                h.a = h.rd(0xC913);
                h.cp(h.c);
                if h.zero {
                    pc = 0x5FC9;
                    continue;
                }
                pc = 0x5F7B;
            }
            0x5F7B => {
                h.set_hl(0xC0A3);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xC8DD);
                h.set_de(0xC0A0);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.a = 0xFF;
                h.wr(h.de(), h.a);
                h.a = h.rd(0xC90F);
                h.c = h.a;
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                h.a = h.rd(0xC913);
                h.cp(h.c);
                if !h.zero {
                    pc = 0x5FA8;
                    continue;
                }
                pc = 0x5FA0;
            }
            0x5FA0 => {
                h.set_de(0x7B48);
                b07_68dc(h);
                pc = 0x5FBC;
                continue;
            }
            0x5FA8 => {
                h.b = h.a;
                h.a = h.c;
                h.sub(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DD);
                h.cp(h.b);
                if h.carry {
                    pc = 0x5FBC;
                    continue;
                }
                pc = 0x5FB2;
            }
            0x5FB2 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DD, h.a);
                h.set_de(0x6045);
                b07_6ca9(h);
                pc = 0x5FBC;
            }
            0x5FBC => {
                b07_5e51(h);
                b07_690d(h);
                h.set_hl(0xC913);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6044;
                continue;
            }
            0x5FC9 => {
                h.a = h.rd(0xC0A3);
                b07_604d(h);
                h.wr(0xC0A0, h.a);
                h.a = h.rd(0xC0A4);
                b07_604d(h);
                h.wr(0xC0A1, h.a);
                h.a = h.rd(0xC0A5);
                b07_604d(h);
                h.wr(0xC0A2, h.a);
                h.a = h.rd(0xC0A0);
                h.wr(0xCA8E, h.a);
                h.a = h.rd(0xC90F);
                h.cp(0x01);
                if h.zero {
                    pc = 0x6004;
                    continue;
                }
                pc = 0x5FF1;
            }
            0x5FF1 => {
                h.a = h.rd(0xC0A1);
                h.wr(0xCA8F, h.a);
                h.a = h.rd(0xC90F);
                h.cp(0x02);
                if h.zero {
                    pc = 0x6004;
                    continue;
                }
                pc = 0x5FFE;
            }
            0x5FFE => {
                h.a = h.rd(0xC0A2);
                h.wr(0xCA90, h.a);
                pc = 0x6004;
            }
            0x6004 => {
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6039;
                    continue;
                }
                pc = 0x600E;
            }
            0x600E => {
                h.a = h.rd(0xC968);
                h.cp(0x06);
                if !h.zero {
                    pc = 0x6039;
                    continue;
                }
                pc = 0x6015;
            }
            0x6015 => {
                h.a = h.rd(0xC925);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6039;
                    continue;
                }
                pc = 0x601B;
            }
            0x601B => {
                h.a = h.rd(0xCA91);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6022;
                    continue;
                }
                pc = 0x6022;
            }
            0x6022 => {
                h.wr(0xD803, h.a);
                h.a = h.rd(0xCA92);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x602C;
                    continue;
                }
                pc = 0x602C;
            }
            0x602C => {
                h.wr(0xD823, h.a);
                h.a = h.rd(0xCA93);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6036;
                    continue;
                }
                pc = 0x6036;
            }
            0x6036 => {
                h.wr(0xD843, h.a);
                pc = 0x6039;
            }
            0x6039 => {
                dispatch_home("party_panel", h);
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                pc = 0x6044;
            }
            0x6044 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$5F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_5f45(h: &mut Home) {
    let mut pc: u16 = 0x5F45;
    loop {
        match pc {
            0x5F45 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.cp(h.b);
                if h.carry {
                    return;
                }
                pc = 0x5F49;
            }
            0x5F49 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.b);
                h.set_hl(h.hl().wrapping_add(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$604D`: the gates whose list flag is set.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_604d(h: &mut Home) {
    let mut pc: u16 = 0x604D;
    loop {
        match pc {
            0x604D => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x6050;
            }
            0x6050 => {
                h.set_hl(0xCA8E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$605B`: reads `$A1C8`, `$A1C9`, `$A1CA`, `$C8DE`, `$C968`, `$C969`; writes `$0100`, `$C822`, `$C823`, `$C90E`; calls home routines `$00:$096D`, `$00:$12C7`, `$00:$1B2C`, `$00:$2082`, `$00:$20AD`, `$00:$20EE`, `$00:$223B`; calls `$07:$61FD`, `$07:$62BF`, `$07:$6880`, `$07:$68DC`, `$07:$690D`, `$07:$69B6`, `$07:$69EF`, `$07:$6C8F` ...; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_605b(h: &mut Home) {
    let mut pc: u16 = 0x605B;
    loop {
        match pc {
            0x605B => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6090;
                    continue;
                }
                pc = 0x6061;
            }
            0x6061 => {
                h.a = h.rd(0xC968);
                h.cp(0x60);
                if h.zero {
                    pc = 0x6090;
                    continue;
                }
                pc = 0x6068;
            }
            0x6068 => {
                h.cp(0x61);
                if h.zero {
                    pc = 0x6090;
                    continue;
                }
                pc = 0x606C;
            }
            0x606C => {
                h.cp(0x62);
                if h.zero {
                    pc = 0x6090;
                    continue;
                }
                pc = 0x6070;
            }
            0x6070 => {
                h.cp(0x63);
                if h.zero {
                    pc = 0x6090;
                    continue;
                }
                pc = 0x6074;
            }
            0x6074 => {
                h.cp(0x64);
                if h.zero {
                    pc = 0x6090;
                    continue;
                }
                pc = 0x6078;
            }
            0x6078 => {
                h.cp(0x30);
                if h.carry {
                    pc = 0x60A5;
                    continue;
                }
                pc = 0x607C;
            }
            0x607C => {
                h.cp(0x5A);
                if h.zero {
                    pc = 0x60A5;
                    continue;
                }
                pc = 0x6080;
            }
            0x6080 => {
                h.cp(0x5B);
                if h.zero {
                    pc = 0x60A5;
                    continue;
                }
                pc = 0x6084;
            }
            0x6084 => {
                h.cp(0x5C);
                if h.zero {
                    pc = 0x60A5;
                    continue;
                }
                pc = 0x6088;
            }
            0x6088 => {
                h.cp(0x50);
                if h.zero {
                    pc = 0x60A5;
                    continue;
                }
                pc = 0x608C;
            }
            0x608C => {
                h.cp(0x51);
                if h.zero {
                    pc = 0x60A5;
                    continue;
                }
                pc = 0x6090;
            }
            0x6090 => {
                h.set_hl(0x0243);
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b07_68dc(h);
                b07_690d(h);
                h.a = 0x09;
                h.wr(0xC90E, h.a);
                return;
            }
            0x60A5 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x7BCA);
                b07_68dc(h);
                h.set_de(0x7C44);
                b07_68dc(h);
                h.set_de(0x2E07);
                b07_68dc(h);
                h.set_hl(0xA002);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6122;
                    continue;
                }
                pc = 0x60C5;
            }
            0x60C5 => {
                h.set_hl(0x0021);
                b07_6880(h);
                h.set_bc(0x0011);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_hl(0x0041);
                b07_6880(h);
                h.set_bc(0x0011);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_hl(0x0061);
                b07_6880(h);
                h.set_bc(0x0011);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_hl(0x0081);
                b07_6880(h);
                h.set_bc(0x0011);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_hl(0x0044);
                b07_6880(h);
                h.b = 0x0A;
                h.a = 0x40;
                pc = 0x6107;
            }
            0x6107 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6107;
                    continue;
                }
                pc = 0x610C;
            }
            0x610C => {
                h.a = 0x31;
                h.wr(0xC823, h.a);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.set_hl(0x9400);
                h.set_de(0x0A01);
                b07_69b6(h);
                pc = 0x61DE;
                continue;
            }
            0x6122 => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_de(0xA17C);
                h.set_hl(0x93C0);
                b07_69ef(h);
                b07_61fd(h);
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x61A8;
                    continue;
                }
                pc = 0x613E;
            }
            0x613E => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_hl(0xA246);
                h.a = h.rd(0xA1C8);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x0084);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                h.cp(0x01);
                if h.zero {
                    pc = 0x61AE;
                    continue;
                }
                pc = 0x6164;
            }
            0x6164 => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_hl(0xA246);
                h.a = h.rd(0xA1C9);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x008A);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                h.cp(0x02);
                if h.zero {
                    pc = 0x61B4;
                    continue;
                }
                pc = 0x618A;
            }
            0x618A => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.set_hl(0xA246);
                h.a = h.rd(0xA1CA);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x0090);
                b07_6880(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                pc = 0x61BA;
                continue;
            }
            0x61A8 => {
                h.set_hl(0x0061);
                b07_62bf(h);
                pc = 0x61AE;
            }
            0x61AE => {
                h.set_hl(0x0067);
                b07_62bf(h);
                pc = 0x61B4;
            }
            0x61B4 => {
                h.set_hl(0x006D);
                b07_62bf(h);
                pc = 0x61BA;
            }
            0x61BA => {
                h.set_hl(0xA1F2);
                dispatch_home("sram_read", h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x002D);
                b07_6880(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.set_hl(0xA1F1);
                dispatch_home("sram_read", h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x0030);
                b07_6880(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                pc = 0x61DE;
            }
            0x61DE => {
                h.a = 0x00;
                h.wr(0x0100, h.a);
                h.set_hl(0x0207);
                dispatch_home("far_set_map", h);
                b07_6c8f(h);
                h.set_de(0x6330);
                h.a = h.rd(0xC8DE);
                b07_6d4e(h);
                b07_690d(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$61FD`: reads `$A1C8`, `$A1C9`, `$A1CA`; writes `$0100`; calls home routines `$00:$223B`; calls `$07:$6254`, `$07:$6264`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_61fd(h: &mut Home) {
    h.set_hl(0x8DA0);
    h.b = 0x18;
    b07_6264(h);
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    h.set_hl(0xA1FC);
    h.a = h.rd(0xA1C8);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x9400);
    h.a = 0x01;
    b07_6254(h);
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    h.set_hl(0xA1FC);
    h.a = h.rd(0xA1C9);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x9440);
    h.a = 0x02;
    b07_6254(h);
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    h.set_hl(0xA1FC);
    h.a = h.rd(0xA1CA);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x9480);
    h.a = 0x03;
    b07_6254(h);
}

/// `$07:$6254` (also entered at `$07:$6264`): reads `$A1C7`; writes `$0100`; calls home routines `$00:$1577`, `$00:$1AB9`, `$00:$223B`; calls `$07:$69EF`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6254(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6254;
    loop {
        match pc {
            0x6254 => {
                h.b = h.a;
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.a = h.rd(0xA1C7);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x6271;
                    continue;
                }
                pc = 0x6262;
            }
            0x6262 => {
                h.b = 0x20;
                pc = 0x6264;
            }
            0x6264 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6264;
                    continue;
                }
                pc = 0x6270;
            }
            0x6270 => {
                return;
            }
            0x6271 => {
                st.push(h.bc());
                b07_69ef(h);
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
                h.set_hl(0x62AB);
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

/// `$07:$6264`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6264(h: &mut Home) {
    let mut pc: u16 = 0x6264;
    loop {
        match pc {
            0x6264 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6264;
                    continue;
                }
                pc = 0x6270;
            }
            0x6270 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$62BF`: calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_62bf(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    b07_6880(h);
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
    b07_6880(h);
    h.a = 0xE0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
}

/// `$07:$62DB`: reads `$C846`, `$C8DE`; calls home routines `$00:$1B2C`, `$00:$2128`; calls `$07:$6C08`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_62db(h: &mut Home) {
    let mut pc: u16 = 0x62DB;
    loop {
        match pc {
            0x62DB => {
                h.set_de(0x6330);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b07_6c08(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x630B;
                    continue;
                }
                pc = 0x62ED;
            }
            0x62ED => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x632F;
                continue;
            }
            0x630B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x632F;
                    continue;
                }
                pc = 0x6313;
            }
            0x6313 => {
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if !h.zero {
                    pc = 0x6321;
                    continue;
                }
                pc = 0x631A;
            }
            0x631A => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                pc = 0x62ED;
                continue;
            }
            0x6321 => {
                dispatch_home("save_game", h);
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x632F;
            }
            0x632F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6336`: calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6336(h: &mut Home) {
    h.set_hl(0x0232);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$6341`: reads `$C825`; writes `$C90D`; calls `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6341(h: &mut Home) {
    let mut pc: u16 = 0x6341;
    loop {
        match pc {
            0x6341 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6346;
            }
            0x6346 => {
                b07_6a8f(h);
                h.a = 0x01;
                h.wr(0xC90D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$634F`: reads `$C8E0`, `$CA8D`; writes `$C90E`; calls home routines `$00:$2229`; calls `$07:$6385`, `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_634f(h: &mut Home) {
    let mut pc: u16 = 0x634F;
    loop {
        match pc {
            0x634F => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x637C;
                    continue;
                }
                pc = 0x6355;
            }
            0x6355 => {
                h.set_hl(0xCB0B);
                pc = 0x6358;
            }
            0x6358 => {
                h.a = h.rd(0xC8E0);
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6374;
                    continue;
                }
                pc = 0x6365;
            }
            0x6365 => {
                h.set_hl(0xC8E0);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E0);
                h.set_hl(0xCA8D);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x6358;
                    continue;
                }
                pc = 0x6372;
            }
            0x6372 => {
                pc = 0x637C;
                continue;
            }
            0x6374 => {
                b07_6385(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x637C => {
                b07_6a8f(h);
                h.a = 0x00;
                h.wr(0xC90E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6385`: reads `$C8DF`, `$C8E0`; writes `$C8DF`; calls home routines `$00:$2229`; calls `$07:$68DC`, `$07:$690D`, `$07:$69EF`, `$07:$6C8F`, `$07:$6D4E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6385(h: &mut Home) {
    h.set_hl(0xCAC2);
    h.a = h.rd(0xC8E0);
    dispatch_home("monster_record", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x93C0);
    b07_69ef(h);
    h.set_de(0x7C69);
    b07_68dc(h);
    h.set_de(0x7CD7);
    b07_68dc(h);
    h.set_hl(0xCACC);
    h.a = h.rd(0xC8E0);
    dispatch_home("monster_record", h);
    h.a = h.rd(h.hl());
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    h.wr(0xC8DF, h.a);
    b07_6c8f(h);
    h.set_de(0x644C);
    h.a = h.rd(0xC8DF);
    b07_6d4e(h);
    b07_690d(h);
}

/// `$07:$63C3`: reads `$C846`, `$C8DF`, `$C8E0`, `$CA8D`; writes `$C90E`; calls home routines `$00:$1B2C`, `$00:$2229`; calls `$07:$6A8F`, `$07:$6C08`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_63c3(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x63C3;
    loop {
        match pc {
            0x63C3 => {
                h.set_de(0x644C);
                h.set_hl(0xC8DF);
                h.b = 0x04;
                b07_6c08(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x63FC;
                    continue;
                }
                pc = 0x63D5;
            }
            0x63D5 => {
                h.a = h.rd(0xC8E0);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x63F2;
                    continue;
                }
                pc = 0x63DB;
            }
            0x63DB => {
                h.set_hl(0xC8E0);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E0);
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x63D5;
                    continue;
                }
                pc = 0x63EC;
            }
            0x63EC => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x644B;
                continue;
            }
            0x63F2 => {
                b07_6a8f(h);
                h.a = 0x00;
                h.wr(0xC90E, h.a);
                pc = 0x644B;
                continue;
            }
            0x63FC => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x644B;
                    continue;
                }
                pc = 0x6403;
            }
            0x6403 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DF);
                h.and(0x03);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.b = h.a;
                st.push(h.bc());
                h.set_hl(0xCACC);
                h.a = h.rd(0xC8E0);
                dispatch_home("monster_record", h);
                h.a = h.rd(h.hl());
                h.and(0xCF);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.or(h.b);
                h.wr(h.hl(), h.a);
                pc = 0x6420;
            }
            0x6420 => {
                h.set_hl(0xC8E0);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xCA8D);
                h.b = h.a;
                h.a = h.rd(0xC8E0);
                h.cp(h.b);
                if h.zero {
                    pc = 0x6441;
                    continue;
                }
                pc = 0x642E;
            }
            0x642E => {
                h.a = h.rd(0xC8E0);
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6420;
                    continue;
                }
                pc = 0x643B;
            }
            0x643B => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x644B;
                continue;
            }
            0x6441 => {
                b07_6a8f(h);
                h.a = 0x00;
                h.wr(0xC90E, h.a);
                pc = 0x644B;
                continue;
            }
            0x644B => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6456` (also entered at `$07:$6468`): reads `$C90E`; writes `$C930`, `$C931`, `$C932`, `$C933`; dispatches through `rst $00` jump tables of 14 entries; calls `$07:$6488`, `$07:$64AD`, `$07:$64C9`, `$07:$64DC`, `$07:$654E`, `$07:$6552`, `$07:$6588`, `$07:$65AC` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6456(h: &mut Home) {
    let mut pc: u16 = 0x6456;
    loop {
        match pc {
            0x6456 => {
                h.set_hl(0xCAC0);
                h.a = h.l;
                h.wr(0xC930, h.a);
                h.a = h.h;
                h.wr(0xC931, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC932, h.a);
                h.wr(0xC933, h.a);
                h.a = h.rd(0xC90E);
                h.set_hl(0x646C);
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
            0x6488 => {
                b07_6488(h);
                return;
            }
            0x64AD => {
                b07_64ad(h);
                return;
            }
            0x64C9 => {
                b07_64c9(h);
                return;
            }
            0x64DC => {
                b07_64dc(h);
                return;
            }
            0x654E => {
                b07_654e(h);
                return;
            }
            0x6552 => {
                b07_6552(h);
                return;
            }
            0x6588 => {
                b07_6588(h);
                return;
            }
            0x65AC => {
                b07_65ac(h);
                return;
            }
            0x65BC => {
                b07_65bc(h);
                return;
            }
            0x65C0 => {
                b07_65c0(h);
                return;
            }
            0x65D0 => {
                b07_65d0(h);
                return;
            }
            0x65D5 => {
                b07_65d5(h);
                return;
            }
            0x65E7 => {
                b07_65e7(h);
                return;
            }
            0x65F9 => {
                b07_65f9(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6468`: reads `$C90E`; dispatches through `rst $00` jump tables of 14 entries; calls `$07:$6488`, `$07:$64AD`, `$07:$64C9`, `$07:$64DC`, `$07:$654E`, `$07:$6552`, `$07:$6588`, `$07:$65AC` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6468(h: &mut Home) {
    let mut pc: u16 = 0x6468;
    loop {
        match pc {
            0x6468 => {
                h.a = h.rd(0xC90E);
                h.set_hl(0x646C);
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
            0x6488 => {
                b07_6488(h);
                return;
            }
            0x64AD => {
                b07_64ad(h);
                return;
            }
            0x64C9 => {
                b07_64c9(h);
                return;
            }
            0x64DC => {
                b07_64dc(h);
                return;
            }
            0x654E => {
                b07_654e(h);
                return;
            }
            0x6552 => {
                b07_6552(h);
                return;
            }
            0x6588 => {
                b07_6588(h);
                return;
            }
            0x65AC => {
                b07_65ac(h);
                return;
            }
            0x65BC => {
                b07_65bc(h);
                return;
            }
            0x65C0 => {
                b07_65c0(h);
                return;
            }
            0x65D0 => {
                b07_65d0(h);
                return;
            }
            0x65D5 => {
                b07_65d5(h);
                return;
            }
            0x65E7 => {
                b07_65e7(h);
                return;
            }
            0x65F9 => {
                b07_65f9(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6488`: reads `$C930`, `$C931`, `$C932`; writes `$C8EC`, `$C934`, `$CAC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6488(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
    h.a = h.rd(0xC932);
    h.wr(0xC934, h.a);
    h.a = h.rd(0xC930);
    h.l = h.a;
    h.a = h.rd(0xC931);
    h.h = h.a;
    h.a = h.rd(0xC932);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xCAC0, h.a);
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$64AD`: reads `$CAC0`; writes `$C90E`; calls home routines `$00:$223B`; calls `$07:$4655`, `$07:$6ABA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_64ad(h: &mut Home) {
    let mut pc: u16 = 0x64AD;
    loop {
        match pc {
            0x64AD => {
                b07_6aba(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x64C0;
            }
            0x64C0 => {
                b07_4655(h);
                h.a = 0x08;
                h.wr(0xC90E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$64C9`: calls `$07:$451E`, `$07:$4655`, `$07:$68DC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_64c9(h: &mut Home) {
    h.set_de(0x70F7);
    b07_68dc(h);
    h.set_de(0x71AF);
    b07_68dc(h);
    b07_451e(h);
    b07_4655(h);
}

/// `$07:$64DC`: reads `$C846`; calls home routines `$00:$1B2C`; calls `$07:$64C9`, `$07:$6504`, `$07:$65F9`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_64dc(h: &mut Home) {
    let mut pc: u16 = 0x64DC;
    loop {
        match pc {
            0x64DC => {
                b07_6504(h);
                if h.zero {
                    pc = 0x64E8;
                    continue;
                }
                pc = 0x64E1;
            }
            0x64E1 => {
                b07_64c9(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x64E8;
            }
            0x64E8 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x64F2;
                    continue;
                }
                pc = 0x64EF;
            }
            0x64EF => {
                b07_65f9(h);
                return;
            }
            0x64F2 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6503;
                    continue;
                }
                pc = 0x64FA;
            }
            0x64FA => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6503;
            }
            0x6503 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6504`: reads `$C847`, `$C930`, `$C931`, `$C933`, `$C934`; writes `$C934`, `$CAC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6504(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6504;
    loop {
        match pc {
            0x6504 => {
                h.a = h.rd(0xC934);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xC933);
                h.b = h.a;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x654B;
                    continue;
                }
                pc = 0x650F;
            }
            0x650F => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x6521;
                    continue;
                }
                pc = 0x6516;
            }
            0x6516 => {
                h.a = h.rd(0xC934);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6531;
                    continue;
                }
                pc = 0x651D;
            }
            0x651D => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x6531;
                continue;
            }
            0x6521 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x654B;
                    continue;
                }
                pc = 0x6528;
            }
            0x6528 => {
                h.a = h.rd(0xC934);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6531;
                    continue;
                }
                pc = 0x652F;
            }
            0x652F => {
                h.a = 0x00;
                pc = 0x6531;
            }
            0x6531 => {
                h.wr(0xC934, h.a);
                h.b = h.a;
                h.a = h.rd(0xC930);
                h.l = h.a;
                h.a = h.rd(0xC931);
                h.h = h.a;
                h.a = h.b;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(h.b);
                return;
            }
            0x654B => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$654E`: calls `$07:$46CA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_654e(h: &mut Home) {
    b07_46ca(h);
}

/// `$07:$6552`: reads `$C846`; writes `$C90E`; calls home routines `$00:$1B2C`; calls `$07:$6504`, `$07:$66C8`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6552(h: &mut Home) {
    let mut pc: u16 = 0x6552;
    loop {
        match pc {
            0x6552 => {
                b07_6504(h);
                if h.zero {
                    pc = 0x655E;
                    continue;
                }
                pc = 0x6557;
            }
            0x6557 => {
                h.a = 0x0C;
                h.wr(0xC90E, h.a);
                pc = 0x6587;
                continue;
            }
            0x655E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6573;
                    continue;
                }
                pc = 0x6565;
            }
            0x6565 => {
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x6587;
                continue;
            }
            0x6573 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6584;
                    continue;
                }
                pc = 0x657B;
            }
            0x657B => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6584;
            }
            0x6584 => {
                b07_66c8(h);
                pc = 0x6587;
            }
            0x6587 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6588` (also entered at `$07:$65F9`): reads `$C88A`, `$CAC0`; writes `$C8EC`; calls home routines `$00:$223B`; calls `$07:$466D`, `$07:$4689`, `$07:$486B`, `$07:$6625`, `$07:$68DC`, `$07:$690D`, `$07:$6A8F`, `$07:$6A9E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6588(h: &mut Home) {
    let mut pc: u16 = 0x6588;
    loop {
        match pc {
            0x6588 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x65F9;
                    continue;
                }
                pc = 0x6595;
            }
            0x6595 => {
                b07_486b(h);
                h.set_de(0x737B);
                b07_68dc(h);
                b07_690d(h);
                b07_466d(h);
                b07_4689(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x65F9 => {
                b07_6a8f(h);
                b07_690d(h);
                b07_6a9e(h);
                h.a = h.rd(0xC88A);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x661B;
                    continue;
                }
                pc = 0x6608;
            }
            0x6608 => {
                h.set_hl(0x0B01);
                h.call_out(0x0010);
                h.set_hl(0x1700);
                h.call_out(0x0010);
                h.set_hl(0x1708);
                h.call_out(0x0010);
                b07_6625(h);
                h.set_hl(0x0604);
                h.call_out(0x0010);
                pc = 0x661B;
            }
            0x661B => {
                h.a = 0x00;
                h.wr(0xC8EC, h.a);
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

/// `$07:$65AC`: calls `$07:$48BF`, `$07:$6504`, `$07:$6588`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_65ac(h: &mut Home) {
    let mut pc: u16 = 0x65AC;
    loop {
        match pc {
            0x65AC => {
                b07_6504(h);
                if h.zero {
                    pc = 0x65B8;
                    continue;
                }
                pc = 0x65B1;
            }
            0x65B1 => {
                b07_6588(h);
                h.set_hl(0xC90E);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x65B8;
            }
            0x65B8 => {
                b07_48bf(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$65BC`: calls `$07:$48E6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_65bc(h: &mut Home) {
    b07_48e6(h);
}

/// `$07:$65C0`: writes `$C90E`; calls `$07:$4A1E`, `$07:$6504`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_65c0(h: &mut Home) {
    let mut pc: u16 = 0x65C0;
    loop {
        match pc {
            0x65C0 => {
                b07_6504(h);
                if h.zero {
                    pc = 0x65CC;
                    continue;
                }
                pc = 0x65C5;
            }
            0x65C5 => {
                h.a = 0x0D;
                h.wr(0xC90E, h.a);
                pc = 0x65CF;
                continue;
            }
            0x65CC => {
                b07_4a1e(h);
                pc = 0x65CF;
            }
            0x65CF => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$65D0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_65d0(h: &mut Home) {
    h.set_hl(0xC90E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$65D5`: writes `$C90E`; calls `$07:$45EE`, `$07:$466D`, `$07:$4689`, `$07:$46D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_65d5(h: &mut Home) {
    b07_45ee(h);
    b07_46d2(h);
    b07_466d(h);
    b07_4689(h);
    h.a = 0x05;
    h.wr(0xC90E, h.a);
}

/// `$07:$65E7`: writes `$C90E`; calls `$07:$45EE`, `$07:$466D`, `$07:$4689`, `$07:$48F7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_65e7(h: &mut Home) {
    b07_45ee(h);
    b07_48f7(h);
    b07_466d(h);
    b07_4689(h);
    h.a = 0x09;
    h.wr(0xC90E, h.a);
}

/// `$07:$65F9`: reads `$C88A`; writes `$C8EC`; calls `$07:$6625`, `$07:$690D`, `$07:$6A8F`, `$07:$6A9E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_65f9(h: &mut Home) {
    let mut pc: u16 = 0x65F9;
    loop {
        match pc {
            0x65F9 => {
                b07_6a8f(h);
                b07_690d(h);
                b07_6a9e(h);
                h.a = h.rd(0xC88A);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x661B;
                    continue;
                }
                pc = 0x6608;
            }
            0x6608 => {
                h.set_hl(0x0B01);
                h.call_out(0x0010);
                h.set_hl(0x1700);
                h.call_out(0x0010);
                h.set_hl(0x1708);
                h.call_out(0x0010);
                b07_6625(h);
                h.set_hl(0x0604);
                h.call_out(0x0010);
                pc = 0x661B;
            }
            0x661B => {
                h.a = 0x00;
                h.wr(0xC8EC, h.a);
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

/// `$07:$6625`: reads `$C81D`, `$FFB7`, `$FFBB`; writes `$FF4F`; calls home routines `$00:$1AA6`, `$00:$1AAD`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6625(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6625;
    loop {
        match pc {
            0x6625 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x662A;
            }
            0x662A => {
                h.call_out(0x1AA6);
                h.a = 0x01;
                h.wr(0xFF4F, h.a);
                h.a = h.rd(0xFFBB);
                h.and(0xF8);
                h.l = h.a;
                let v = h.a;
                h.xor(v);
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                h.h = 0x98;
                h.add(h.h);
                h.h = h.a;
                h.a = h.rd(0xFFB7);
                h.rrca();
                h.rrca();
                h.rrca();
                h.and(0x1F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.set_de(0xC200);
                h.c = 0x10;
                pc = 0x6655;
            }
            0x6655 => {
                h.b = 0x0A;
                st.push(h.hl());
                pc = 0x6658;
            }
            0x6658 => {
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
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
                h.a = h.rd(h.de());
                h.and(0x0F);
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
                    pc = 0x6658;
                    continue;
                }
                pc = 0x6682;
            }
            0x6682 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.e;
                h.add(0x06);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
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
                    pc = 0x6655;
                    continue;
                }
                pc = 0x669A;
            }
            0x669A => {
                h.call_out(0x1AA6);
                h.a = 0x00;
                h.wr(0xFF4F, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$66A4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_66a4(h: &mut Home) {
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

/// `$07:$66B1`: calls home routines `$00:$1577`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_66b1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.add(0x10);
    h.l = h.a;
    h.h = 0x00;
    let v = h.hl();
    h.add_hl(v);
    h.a = h.l;
    h.add(0x14);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x6E);
    h.h = h.a;
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.call_out(0x1577);
}

/// `$07:$66C8`: reads `$C88A`, `$C8A4`; calls `$07:$6DBA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_66c8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x66C8;
    loop {
        match pc {
            0x66C8 => {
                h.a = h.rd(0xC88A);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x66CD;
            }
            0x66CD => {
                h.set_hl(0xCACA);
                b07_6dba(h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x90;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x40;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x00;
                st.push(h.bc());
                st.push(h.hl());
                h.set_hl(0xCB0B);
                b07_6dba(h);
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6701;
                    continue;
                }
                pc = 0x66F8;
            }
            0x66F8 => {
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6701;
                    continue;
                }
                pc = 0x66FF;
            }
            0x66FF => {
                h.b = 0x01;
                pc = 0x6701;
            }
            0x6701 => {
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
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$670E`: reads `$C88A`, `$C8A4`; calls `$07:$6DBA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_670e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x670E;
    loop {
        match pc {
            0x670E => {
                h.a = h.rd(0xC88A);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6713;
            }
            0x6713 => {
                h.set_hl(0xCAD6);
                b07_6dba(h);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x671C;
            }
            0x671C => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x90;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x30;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x00;
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x673B;
                    continue;
                }
                pc = 0x6739;
            }
            0x6739 => {
                h.b = 0x01;
                pc = 0x673B;
            }
            0x673B => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x60;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0403);
                h.call_out(0x0010);
                h.set_hl(0xCAD7);
                b07_6dba(h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x90;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x78;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x00;
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x676C;
                    continue;
                }
                pc = 0x676A;
            }
            0x676A => {
                h.b = 0x01;
                pc = 0x676C;
            }
            0x676C => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x70;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0403);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6779`: reads `$C8A4`, `$C90D`, `$CA8D`; calls home routines `$00:$224A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6779(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6779;
    loop {
        match pc {
            0x6779 => {
                h.a = h.rd(0xC90D);
                h.cp(0x02);
                if !h.zero {
                    return;
                }
                pc = 0x677F;
            }
            0x677F => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6784;
            }
            0x6784 => {
                h.a = 0x00;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x2F;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x78;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x00;
                st.push(h.bc());
                st.push(h.hl());
                h.set_hl(0xCB0B);
                h.a = 0x00;
                dispatch_home("record_byte", h);
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x67BC;
                    continue;
                }
                pc = 0x67B3;
            }
            0x67B3 => {
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x67BC;
                    continue;
                }
                pc = 0x67BA;
            }
            0x67BA => {
                h.b = 0x01;
                pc = 0x67BC;
            }
            0x67BC => {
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
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x67CE;
            }
            0x67CE => {
                h.a = 0x01;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x5F;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x78;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x00;
                st.push(h.bc());
                st.push(h.hl());
                h.set_hl(0xCB0B);
                h.a = 0x01;
                dispatch_home("record_byte", h);
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6806;
                    continue;
                }
                pc = 0x67FD;
            }
            0x67FD => {
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6806;
                    continue;
                }
                pc = 0x6804;
            }
            0x6804 => {
                h.b = 0x01;
                pc = 0x6806;
            }
            0x6806 => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x60;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0403);
                h.call_out(0x0010);
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x6818;
            }
            0x6818 => {
                h.a = 0x02;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x8F;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x78;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x00;
                st.push(h.bc());
                st.push(h.hl());
                h.set_hl(0xCB0B);
                h.a = 0x02;
                dispatch_home("record_byte", h);
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6850;
                    continue;
                }
                pc = 0x6847;
            }
            0x6847 => {
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6850;
                    continue;
                }
                pc = 0x684E;
            }
            0x684E => {
                h.b = 0x01;
                pc = 0x6850;
            }
            0x6850 => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x70;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0403);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$685D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_685d(h: &mut Home) {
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

/// `$07:$686C`: reads `$C911`, `$C912`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_686c(h: &mut Home) {
    h.a = h.rd(0xC911);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC912);
    h.adc(h.h);
    h.and(0x03);
    h.h = h.a;
    h.a = h.rd(0xC912);
    h.and(0xFC);
    h.or(h.h);
    h.h = h.a;
}

/// `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6880(h: &mut Home) {
    h.a = h.l;
    h.add(0x00);
    h.l = h.a;
    h.a = h.h;
    h.adc(0xC5);
    h.h = h.a;
}

/// `$07:$6889`: calls `$07:$685D`, `$07:$686C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6889(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6889;
    loop {
        match pc {
            0x6889 => {
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                b07_686c(h);
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x689E;
                    continue;
                }
                pc = 0x6897;
            }
            0x6897 => {
                h.b = h.a;
                pc = 0x6898;
            }
            0x6898 => {
                b07_685d(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6898;
                    continue;
                }
                pc = 0x689E;
            }
            0x689E => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$68A0`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$07:$685D`, `$07:$6889`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_68a0(h: &mut Home) {
    let mut pc: u16 = 0x68A0;
    loop {
        match pc {
            0x68A0 => {
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                b07_6889(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                pc = 0x68AF;
            }
            0x68AF => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x68B4;
            }
            0x68B4 => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x68D4;
                    continue;
                }
                pc = 0x68B8;
            }
            0x68B8 => {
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
                h.and(0x03);
                h.or(0x98);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                pc = 0x68AF;
                continue;
            }
            0x68D4 => {
                dispatch_home("vram_store", h);
                b07_685d(h);
                pc = 0x68AF;
                continue;
            }
            _ => return,
        }
    }
}

/// `$07:$68DC`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$07:$6880`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_68dc(h: &mut Home) {
    let mut pc: u16 = 0x68DC;
    loop {
        match pc {
            0x68DC => {
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                b07_6880(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                pc = 0x68EB;
            }
            0x68EB => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x68F0;
            }
            0x68F0 => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x690A;
                    continue;
                }
                pc = 0x68F4;
            }
            0x68F4 => {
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
                pc = 0x68EB;
                continue;
            }
            0x690A => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x68EB;
                continue;
            }
            _ => return,
        }
    }
}

/// `$07:$690D`: reads `$C911`, `$C912`; calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_690d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x690D;
    loop {
        match pc {
            0x690D => {
                h.a = h.rd(0xC911);
                h.l = h.a;
                h.a = h.rd(0xC912);
                h.h = h.a;
                h.set_de(0xC500);
                h.c = 0x12;
                pc = 0x691A;
            }
            0x691A => {
                h.b = 0x20;
                st.push(h.hl());
                pc = 0x691D;
            }
            0x691D => {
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
                    pc = 0x691D;
                    continue;
                }
                pc = 0x6931;
            }
            0x6931 => {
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
                    pc = 0x691A;
                    continue;
                }
                pc = 0x6941;
            }
            0x6941 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6942` (also entered at `$07:$69B6`): reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$097A`; calls `$07:$6DE2`; hands off to `$097A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6942(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6942;
    loop {
        match pc {
            0x6942 => {
                h.b = h.a;
                h.set_de(0x0801);
                h.a = h.c;
                h.cp(0xFF);
                if h.zero {
                    pc = 0x69AC;
                    continue;
                }
                pc = 0x694B;
            }
            0x694B => {
                h.a = h.b;
                st.push(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.l = h.c;
                h.h = 0x04;
                h.set_de(0xC180);
                h.call_out(0x097A);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_de(0xC180);
                b07_6de2(h);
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
                h.set_de(0x0801);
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
                return;
            }
            0x69AC => {
                h.a = 0x0A;
                h.wr(0xC823, h.a);
                h.a = 0x04;
                h.wr(0xC822, h.a);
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
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$69A5` (also entered at `$07:$69B6`): reads `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_69a5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x69A5;
    loop {
        match pc {
            0x69A5 => {
                h.a = h.rd(0xC823);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x69B6;
                    continue;
                }
                pc = 0x69AC;
            }
            0x69AC => {
                h.a = 0x0A;
                h.wr(0xC823, h.a);
                h.a = 0x04;
                h.wr(0xC822, h.a);
                pc = 0x69B6;
            }
            0x69B6 => {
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
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$69B6`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_69b6(h: &mut Home) {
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

/// `$07:$69EF`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$0C80`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_69ef(h: &mut Home) {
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

/// `$07:$6A3D` (also entered at `$07:$6A41`): reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6a3d(h: &mut Home) {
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

/// `$07:$6A41`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6a41(h: &mut Home) {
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

/// `$07:$6A8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6a8f(h: &mut Home) {
    let mut pc: u16 = 0x6A8F;
    loop {
        match pc {
            0x6A8F => {
                h.set_hl(0xC500);
                h.set_bc(0x0240);
                pc = 0x6A95;
            }
            0x6A95 => {
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x6A95;
                    continue;
                }
                pc = 0x6A9D;
            }
            0x6A9D => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6A9E`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6a9e(h: &mut Home) {
    let mut pc: u16 = 0x6A9E;
    loop {
        match pc {
            0x6A9E => {
                h.set_hl(0x9800);
                h.set_bc(0x0400);
                pc = 0x6AA4;
            }
            0x6AA4 => {
                h.a = 0xE0;
                dispatch_home("vram_store_inc", h);
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x6AA4;
                    continue;
                }
                pc = 0x6AAE;
            }
            0x6AAE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6AAF` (also entered at `$07:$6ABA`): reads `$FFB7`, `$FFBB`; writes `$C911`, `$C912`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$07:$66A4`, `$07:$690D`, `$07:$6A8F`, `$07:$6A9E`, `$07:$6C8F`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6aaf(h: &mut Home) {
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
    h.set_hl(0xFFB7);
    b07_66a4(h);
    h.set_hl(0xFFBB);
    b07_66a4(h);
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
    h.wr(0xC911, h.a);
    h.a = h.h;
    h.wr(0xC912, h.a);
    b07_6a8f(h);
    b07_690d(h);
    b07_6a9e(h);
    h.set_de(0x2E0D);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    b07_6c8f(h);
    h.set_hl(0x170A);
    h.call_out(0x0010);
    h.set_hl(0xC90D);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$6ABA`: reads `$FFB7`, `$FFBB`; writes `$C911`, `$C912`; calls home routines `$00:$1577`; calls `$07:$66A4`, `$07:$690D`, `$07:$6A8F`, `$07:$6A9E`, `$07:$6C8F`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6aba(h: &mut Home) {
    h.set_hl(0xFFB7);
    b07_66a4(h);
    h.set_hl(0xFFBB);
    b07_66a4(h);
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
    h.wr(0xC911, h.a);
    h.a = h.h;
    h.wr(0xC912, h.a);
    b07_6a8f(h);
    b07_690d(h);
    b07_6a9e(h);
    h.set_de(0x2E0D);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    b07_6c8f(h);
    h.set_hl(0x170A);
    h.call_out(0x0010);
    h.set_hl(0xC90D);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$07:$6B04`: reads `$C969`; writes `$C90D`; calls home routines `$00:$1577`, `$00:$2518`, `$00:$25F1`; calls `$07:$690D`, `$07:$6A8F`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6b04(h: &mut Home) {
    let mut pc: u16 = 0x6B04;
    loop {
        match pc {
            0x6B04 => {
                b07_6a8f(h);
                b07_690d(h);
                h.set_hl(0x170A);
                h.call_out(0x0010);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.set_hl(0x0B01);
                h.call_out(0x0010);
                h.set_hl(0x0B02);
                h.call_out(0x0010);
                h.set_hl(0x1708);
                h.call_out(0x0010);
                dispatch_home("party_panel", h);
                dispatch_home("draw_panel", h);
                h.set_hl(0x0604);
                h.call_out(0x0010);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6B36;
            }
            0x6B36 => {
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
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6B7F` (also entered at `$07:$6C08`): reads `$C825`, `$C846`, `$C847`, `$C8E1`; writes `$C8E1`, `$C914`; calls home routines `$00:$1DFB`; calls `$07:$6C94`, `$07:$6CF3`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6b7f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6B7F;
    loop {
        match pc {
            0x6B7F => {
                h.a = h.c;
                h.wr(0xC8E1, h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6BE6;
                    continue;
                }
                pc = 0x6B8C;
            }
            0x6B8C => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x6BAC;
                    continue;
                }
                pc = 0x6B93;
            }
            0x6B93 => {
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
                    pc = 0x6BCA;
                    continue;
                }
                pc = 0x6BA8;
            }
            0x6BA8 => {
                h.a = h.c;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x6BCA;
                continue;
            }
            0x6BAC => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6BE6;
                    continue;
                }
                pc = 0x6BB3;
            }
            0x6BB3 => {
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
                    pc = 0x6BCA;
                    continue;
                }
                pc = 0x6BC8;
            }
            0x6BC8 => {
                h.a = 0x00;
                pc = 0x6BCA;
            }
            0x6BCA => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                h.cp(h.c);
                if !h.zero {
                    pc = 0x6C29;
                    continue;
                }
                pc = 0x6BCF;
            }
            0x6BCF => {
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
                    pc = 0x6C29;
                    continue;
                }
                pc = 0x6BDF;
            }
            0x6BDF => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    pc = 0x6C29;
                    continue;
                }
                pc = 0x6BE3;
            }
            0x6BE3 => {
                h.wr(h.hl(), h.a);
                pc = 0x6C29;
                continue;
            }
            0x6BE6 => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b07_6cf3(h);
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
                    pc = 0x6C08;
                    continue;
                }
                pc = 0x6C03;
            }
            0x6C03 => {
                h.a = h.rd(0xC8E1);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.b = h.a;
                pc = 0x6C08;
            }
            0x6C08 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x6C1A;
                    continue;
                }
                pc = 0x6C11;
            }
            0x6C11 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6C28;
                    continue;
                }
                pc = 0x6C16;
            }
            0x6C16 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x6C28;
                continue;
            }
            0x6C1A => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6C31;
                    continue;
                }
                pc = 0x6C21;
            }
            0x6C21 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6C28;
                    continue;
                }
                pc = 0x6C26;
            }
            0x6C26 => {
                h.a = 0x00;
                pc = 0x6C28;
            }
            0x6C28 => {
                h.wr(h.hl(), h.a);
                pc = 0x6C29;
            }
            0x6C29 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC914, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x6C31;
            }
            0x6C31 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6C3A;
                    continue;
                }
                pc = 0x6C38;
            }
            0x6C38 => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x6C3A;
            }
            0x6C3A => {
                h.a = h.rd(h.hl());
                b07_6c94(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6C08`: reads `$C846`, `$C847`; writes `$C914`; calls `$07:$6C94`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6c08(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6C08;
    loop {
        match pc {
            0x6C08 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x6C1A;
                    continue;
                }
                pc = 0x6C11;
            }
            0x6C11 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6C28;
                    continue;
                }
                pc = 0x6C16;
            }
            0x6C16 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x6C28;
                continue;
            }
            0x6C1A => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6C31;
                    continue;
                }
                pc = 0x6C21;
            }
            0x6C21 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6C28;
                    continue;
                }
                pc = 0x6C26;
            }
            0x6C26 => {
                h.a = 0x00;
                pc = 0x6C28;
            }
            0x6C28 => {
                h.wr(h.hl(), h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC914, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x6C31;
            }
            0x6C31 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6C3A;
                    continue;
                }
                pc = 0x6C38;
            }
            0x6C38 => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x6C3A;
            }
            0x6C3A => {
                h.a = h.rd(h.hl());
                b07_6c94(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6C3F`: reads `$C847`; writes `$C914`; calls `$07:$6C94`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6c3f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6C3F;
    loop {
        match pc {
            0x6C3F => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x6C51;
                    continue;
                }
                pc = 0x6C48;
            }
            0x6C48 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6C5F;
                    continue;
                }
                pc = 0x6C4D;
            }
            0x6C4D => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x6C5F;
                continue;
            }
            0x6C51 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6C68;
                    continue;
                }
                pc = 0x6C58;
            }
            0x6C58 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6C5F;
                    continue;
                }
                pc = 0x6C5D;
            }
            0x6C5D => {
                h.a = 0x00;
                pc = 0x6C5F;
            }
            0x6C5F => {
                h.wr(h.hl(), h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC914, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x6C68;
            }
            0x6C68 => {
                h.a = h.rd(h.hl());
                b07_6c94(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6C6D`: reads `$C846`, `$C847`; writes `$C914`; calls `$07:$6C94`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6c6d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6C6D;
    loop {
        match pc {
            0x6C28 => {
                h.wr(h.hl(), h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC914, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x6C31;
            }
            0x6C31 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6C3A;
                    continue;
                }
                pc = 0x6C38;
            }
            0x6C38 => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x6C3A;
            }
            0x6C3A => {
                h.a = h.rd(h.hl());
                b07_6c94(h);
                return;
            }
            0x6C6D => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x6C7F;
                    continue;
                }
                pc = 0x6C76;
            }
            0x6C76 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6C28;
                    continue;
                }
                pc = 0x6C7B;
            }
            0x6C7B => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x6C28;
                continue;
            }
            0x6C7F => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6C31;
                    continue;
                }
                pc = 0x6C86;
            }
            0x6C86 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x6C28;
                    continue;
                }
                pc = 0x6C8B;
            }
            0x6C8B => {
                h.a = 0x00;
                pc = 0x6C28;
                continue;
            }
            _ => return,
        }
    }
}

/// `$07:$6C8F`: writes `$C914`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6c8f(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC914, h.a);
}

/// `$07:$6C94` (also entered at `$07:$6CA9`): reads `$C914`, `$FFD5`, `$FFD6`; writes `$C914`, `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$07:$6889`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6c94(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6C94;
    loop {
        match pc {
            0x6C94 => {
                h.c = h.a;
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6CA9;
                    continue;
                }
                pc = 0x6C99;
            }
            0x6C99 => {
                h.a = h.rd(0xC914);
                h.and(0x0F);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xC914);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC914, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.a = h.c;
                if !h.zero {
                    return;
                }
                pc = 0x6CA9;
            }
            0x6CA9 => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x6CAC;
            }
            0x6CAC => {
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
                pc = 0x6CB6;
            }
            0x6CB6 => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b07_6889(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6CDC;
                    continue;
                }
                pc = 0x6CCB;
            }
            0x6CCB => {
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6CDC;
                    continue;
                }
                pc = 0x6CD1;
            }
            0x6CD1 => {
                h.a = h.rd(0xC914);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6CDC;
                    continue;
                }
                pc = 0x6CDA;
            }
            0x6CDA => {
                h.a = 0xE8;
                pc = 0x6CDC;
            }
            0x6CDC => {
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
                pc = 0x6CAC;
                continue;
            }
            _ => return,
        }
    }
}

/// `$07:$6CA9`: reads `$C914`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$07:$6889`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6ca9(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6CA9;
    loop {
        match pc {
            0x6CA9 => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x6CAC;
            }
            0x6CAC => {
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
                pc = 0x6CB6;
            }
            0x6CB6 => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b07_6889(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6CDC;
                    continue;
                }
                pc = 0x6CCB;
            }
            0x6CCB => {
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6CDC;
                    continue;
                }
                pc = 0x6CD1;
            }
            0x6CD1 => {
                h.a = h.rd(0xC914);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6CDC;
                    continue;
                }
                pc = 0x6CDA;
            }
            0x6CDA => {
                h.a = 0xE8;
                pc = 0x6CDC;
            }
            0x6CDC => {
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
                pc = 0x6CAC;
                continue;
            }
            _ => return,
        }
    }
}

/// `$07:$6CF3`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$07:$6889`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6cf3(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6CF3;
    loop {
        match pc {
            0x6CF3 => {
                h.a = h.b;
                h.cp(h.c);
                if !h.carry {
                    return;
                }
                pc = 0x6CF6;
            }
            0x6CF6 => {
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
                pc = 0x6D04;
            }
            0x6D04 => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b07_6889(h);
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

/// `$07:$6D2C` (also entered at `$07:$6D4E`): reads `$C914`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$07:$6889`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6d2c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6D2C;
    loop {
        match pc {
            0x6D2C => {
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
                    pc = 0x6D45;
                    continue;
                }
                pc = 0x6D43;
            }
            0x6D43 => {
                h.a = 0xE7;
                pc = 0x6D45;
            }
            0x6D45 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.carry {
                    pc = 0x6D4D;
                    continue;
                }
                pc = 0x6D49;
            }
            0x6D49 => {
                h.a = h.rd(h.bc());
                h.add(0xF1);
                h.wr(h.hl(), h.a);
                pc = 0x6D4D;
            }
            0x6D4D => {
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
                b07_6889(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6D79;
                    continue;
                }
                pc = 0x6D6E;
            }
            0x6D6E => {
                h.a = h.rd(0xC914);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6D79;
                    continue;
                }
                pc = 0x6D77;
            }
            0x6D77 => {
                h.a = 0xE8;
                pc = 0x6D79;
            }
            0x6D79 => {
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

/// `$07:$6D4E`: reads `$C914`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$07:$6889`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6d4e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6D4E;
    loop {
        match pc {
            0x6D4E => {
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
                b07_6889(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6D79;
                    continue;
                }
                pc = 0x6D6E;
            }
            0x6D6E => {
                h.a = h.rd(0xC914);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6D79;
                    continue;
                }
                pc = 0x6D77;
            }
            0x6D77 => {
                h.a = 0xE8;
                pc = 0x6D79;
            }
            0x6D79 => {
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

/// `$07:$6D8B`: reads `$C8EB`, `$CAC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6d8b(h: &mut Home) {
    let mut pc: u16 = 0x6D8B;
    loop {
        match pc {
            0x6D8B => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6DA2;
                    continue;
                }
                pc = 0x6D92;
            }
            0x6D92 => {
                h.a = h.rd(0xCAC0);
                h.and(0x7F);
                h.set_hl(0xCA8E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                return;
            }
            0x6DA2 => {
                h.a = h.rd(0xCAC0);
                h.and(0x7F);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6DA8`: reads `$C8EB`, `$CAC0`; calls home routines `$00:$223B`, `$00:$2266`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6da8(h: &mut Home) {
    let mut pc: u16 = 0x6DA8;
    loop {
        match pc {
            0x6DA8 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6DB3;
                    continue;
                }
                pc = 0x6DAF;
            }
            0x6DAF => {
                dispatch_home("active_record", h);
                return;
            }
            0x6DB3 => {
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6DBA`: reads `$C8EB`, `$CAC0`; calls home routines `$00:$223B`, `$00:$2284`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6dba(h: &mut Home) {
    let mut pc: u16 = 0x6DBA;
    loop {
        match pc {
            0x6DBA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6DC5;
                    continue;
                }
                pc = 0x6DC1;
            }
            0x6DC1 => {
                dispatch_home("active_byte", h);
                return;
            }
            0x6DC5 => {
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6DCD`: reads `$C8EB`, `$CAC0`; calls home routines `$00:$223B`, `$00:$2289`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6dcd(h: &mut Home) {
    let mut pc: u16 = 0x6DCD;
    loop {
        match pc {
            0x6DCD => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6DD8;
                    continue;
                }
                pc = 0x6DD4;
            }
            0x6DD4 => {
                dispatch_home("active_word", h);
                return;
            }
            0x6DD8 => {
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$6DE2`: calls home routines `$00:$09A4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6de2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6DE2;
    loop {
        match pc {
            0x6DE2 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                pc = 0x6DE3;
            }
            0x6DE3 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xF0);
                if !h.zero {
                    pc = 0x6DE3;
                    continue;
                }
                pc = 0x6DE9;
            }
            0x6DE9 => {
                h.set_de(h.de().wrapping_sub(1));
                h.a = 0xA2;
                h.wr(h.de(), h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6DF8;
                    continue;
                }
                pc = 0x6DF1;
            }
            0x6DF1 => {
                h.set_de(h.de().wrapping_add(1));
                h.l = h.e;
                h.h = h.d;
                dispatch_home("decimal_byte", h);
                return;
            }
            0x6DF8 => {
                h.a = 0x43;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = 0x3E;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = 0x4A;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = 0x46;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = 0x49;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = 0x56;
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

/// `$07:$6FE2` (also entered at `$07:$7007`): calls `$07:$7023`, `$07:$7038`, `$07:$703E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_6fe2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6FE2;
    loop {
        match pc {
            0x6FE2 => {
                h.set_de(0x0064);
                st.push(h.bc());
                b07_7023(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x7007;
                    continue;
                }
                pc = 0x6FED;
            }
            0x6FED => {
                h.set_de(0x0064);
                b07_7023(h);
                b07_7038(h);
                b07_703e(h);
                h.set_de(0x000A);
                b07_7023(h);
                b07_7038(h);
                b07_703e(h);
                pc = 0x701E;
                continue;
            }
            0x7007 => {
                h.set_de(0x000A);
                st.push(h.bc());
                b07_7023(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x701E;
                    continue;
                }
                pc = 0x7012;
            }
            0x7012 => {
                h.set_de(0x000A);
                b07_7023(h);
                b07_7038(h);
                b07_703e(h);
                pc = 0x701E;
            }
            0x701E => {
                h.a = h.c;
                b07_7038(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$7007`: calls `$07:$7023`, `$07:$7038`, `$07:$703E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_7007(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7007;
    loop {
        match pc {
            0x7007 => {
                h.set_de(0x000A);
                st.push(h.bc());
                b07_7023(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x701E;
                    continue;
                }
                pc = 0x7012;
            }
            0x7012 => {
                h.set_de(0x000A);
                b07_7023(h);
                b07_7038(h);
                b07_703e(h);
                pc = 0x701E;
            }
            0x701E => {
                h.a = h.c;
                b07_7038(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$07:$7023`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_7023(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7023;
    loop {
        match pc {
            0x7023 => {
                st.push(h.hl());
                h.h = 0xFF;
                pc = 0x7026;
            }
            0x7026 => {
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
                    pc = 0x7026;
                    continue;
                }
                pc = 0x702F;
            }
            0x702F => {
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

/// `$07:$7038`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_7038(h: &mut Home) {
    h.add(0xF0);
    dispatch_home("vram_store", h);
}

/// `$07:$703E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b07_703e(h: &mut Home) {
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

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b07_4009" => b07_4009(h),
        "b07_4017" => b07_4017(h),
        "b07_402b" => b07_402b(h),
        "b07_405c" => b07_405c(h),
        "b07_4154" => b07_4154(h),
        "b07_4173" => b07_4173(h),
        "b07_4181" => b07_4181(h),
        "b07_41aa" => b07_41aa(h),
        "b07_41b7" => b07_41b7(h),
        "b07_4226" => b07_4226(h),
        "b07_4290" => b07_4290(h),
        "b07_42b4" => b07_42b4(h),
        "b07_42cd" => b07_42cd(h),
        "b07_4301" => b07_4301(h),
        "b07_4331" => b07_4331(h),
        "b07_436e" => b07_436e(h),
        "b07_43ab" => b07_43ab(h),
        "b07_43c8" => b07_43c8(h),
        "b07_4469" => b07_4469(h),
        "b07_4482" => b07_4482(h),
        "b07_44a8" => b07_44a8(h),
        "b07_44be" => b07_44be(h),
        "b07_44e0" => b07_44e0(h),
        "b07_44e3" => b07_44e3(h),
        "b07_451e" => b07_451e(h),
        "b07_45e2" => b07_45e2(h),
        "b07_45ee" => b07_45ee(h),
        "b07_45fb" => b07_45fb(h),
        "b07_463a" => b07_463a(h),
        "b07_4655" => b07_4655(h),
        "b07_466d" => b07_466d(h),
        "b07_4689" => b07_4689(h),
        "b07_46ab" => b07_46ab(h),
        "b07_46b0" => b07_46b0(h),
        "b07_46b9" => b07_46b9(h),
        "b07_46ca" => b07_46ca(h),
        "b07_46d2" => b07_46d2(h),
        "b07_47fe" => b07_47fe(h),
        "b07_4830" => b07_4830(h),
        "b07_486b" => b07_486b(h),
        "b07_488e" => b07_488e(h),
        "b07_48ab" => b07_48ab(h),
        "b07_48bf" => b07_48bf(h),
        "b07_48e6" => b07_48e6(h),
        "b07_48f7" => b07_48f7(h),
        "b07_4a12" => b07_4a12(h),
        "b07_4a1e" => b07_4a1e(h),
        "b07_4a5a" => b07_4a5a(h),
        "b07_4a66" => b07_4a66(h),
        "b07_4a78" => b07_4a78(h),
        "b07_4a8a" => b07_4a8a(h),
        "b07_4ab0" => b07_4ab0(h),
        "b07_4ac8" => b07_4ac8(h),
        "b07_4b21" => b07_4b21(h),
        "b07_4b46" => b07_4b46(h),
        "b07_4b69" => b07_4b69(h),
        "b07_4b99" => b07_4b99(h),
        "b07_4bb2" => b07_4bb2(h),
        "b07_4c28" => b07_4c28(h),
        "b07_4c61" => b07_4c61(h),
        "b07_4ccf" => b07_4ccf(h),
        "b07_4d51" => b07_4d51(h),
        "b07_4da6" => b07_4da6(h),
        "b07_4eac" => b07_4eac(h),
        "b07_4efd" => b07_4efd(h),
        "b07_4f81" => b07_4f81(h),
        "b07_4fa7" => b07_4fa7(h),
        "b07_5160" => b07_5160(h),
        "b07_51b1" => b07_51b1(h),
        "b07_51cb" => b07_51cb(h),
        "b07_5205" => b07_5205(h),
        "b07_5213" => b07_5213(h),
        "b07_5214" => b07_5214(h),
        "b07_5265" => b07_5265(h),
        "b07_527a" => b07_527a(h),
        "b07_52c5" => b07_52c5(h),
        "b07_5337" => b07_5337(h),
        "b07_5362" => b07_5362(h),
        "b07_5386" => b07_5386(h),
        "b07_5397" => b07_5397(h),
        "b07_53e1" => b07_53e1(h),
        "b07_5456" => b07_5456(h),
        "b07_5492" => b07_5492(h),
        "b07_549f" => b07_549f(h),
        "b07_54c3" => b07_54c3(h),
        "b07_5504" => b07_5504(h),
        "b07_5572" => b07_5572(h),
        "b07_558d" => b07_558d(h),
        "b07_55de" => b07_55de(h),
        "b07_56e8" => b07_56e8(h),
        "b07_58cc" => b07_58cc(h),
        "b07_597f" => b07_597f(h),
        "b07_59de" => b07_59de(h),
        "b07_5a2e" => b07_5a2e(h),
        "b07_5a6e" => b07_5a6e(h),
        "b07_5b1e" => b07_5b1e(h),
        "b07_5b6a" => b07_5b6a(h),
        "b07_5b78" => b07_5b78(h),
        "b07_5b86" => b07_5b86(h),
        "b07_5b94" => b07_5b94(h),
        "b07_5be5" => b07_5be5(h),
        "b07_5c34" => b07_5c34(h),
        "b07_5c83" => b07_5c83(h),
        "b07_5c94" => b07_5c94(h),
        "b07_5cb0" => b07_5cb0(h),
        "b07_5cfa" => b07_5cfa(h),
        "b07_5d4d" => b07_5d4d(h),
        "b07_5d6d" => b07_5d6d(h),
        "b07_5dbd" => b07_5dbd(h),
        "b07_5e51" => b07_5e51(h),
        "b07_5ec1" => b07_5ec1(h),
        "b07_5edd" => b07_5edd(h),
        "b07_5f45" => b07_5f45(h),
        "b07_604d" => b07_604d(h),
        "b07_605b" => b07_605b(h),
        "b07_61fd" => b07_61fd(h),
        "b07_6254" => b07_6254(h),
        "b07_6264" => b07_6264(h),
        "b07_62bf" => b07_62bf(h),
        "b07_62db" => b07_62db(h),
        "b07_6336" => b07_6336(h),
        "b07_6341" => b07_6341(h),
        "b07_634f" => b07_634f(h),
        "b07_6385" => b07_6385(h),
        "b07_63c3" => b07_63c3(h),
        "b07_6456" => b07_6456(h),
        "b07_6468" => b07_6468(h),
        "b07_6488" => b07_6488(h),
        "b07_64ad" => b07_64ad(h),
        "b07_64c9" => b07_64c9(h),
        "b07_64dc" => b07_64dc(h),
        "b07_6504" => b07_6504(h),
        "b07_654e" => b07_654e(h),
        "b07_6552" => b07_6552(h),
        "b07_6588" => b07_6588(h),
        "b07_65ac" => b07_65ac(h),
        "b07_65bc" => b07_65bc(h),
        "b07_65c0" => b07_65c0(h),
        "b07_65d0" => b07_65d0(h),
        "b07_65d5" => b07_65d5(h),
        "b07_65e7" => b07_65e7(h),
        "b07_65f9" => b07_65f9(h),
        "b07_6625" => b07_6625(h),
        "b07_66a4" => b07_66a4(h),
        "b07_66b1" => b07_66b1(h),
        "b07_66c8" => b07_66c8(h),
        "b07_670e" => b07_670e(h),
        "b07_6779" => b07_6779(h),
        "b07_685d" => b07_685d(h),
        "b07_686c" => b07_686c(h),
        "b07_6880" => b07_6880(h),
        "b07_6889" => b07_6889(h),
        "b07_68a0" => b07_68a0(h),
        "b07_68dc" => b07_68dc(h),
        "b07_690d" => b07_690d(h),
        "b07_6942" => b07_6942(h),
        "b07_69a5" => b07_69a5(h),
        "b07_69b6" => b07_69b6(h),
        "b07_69ef" => b07_69ef(h),
        "b07_6a3d" => b07_6a3d(h),
        "b07_6a41" => b07_6a41(h),
        "b07_6a8f" => b07_6a8f(h),
        "b07_6a9e" => b07_6a9e(h),
        "b07_6aaf" => b07_6aaf(h),
        "b07_6aba" => b07_6aba(h),
        "b07_6b04" => b07_6b04(h),
        "b07_6b7f" => b07_6b7f(h),
        "b07_6c08" => b07_6c08(h),
        "b07_6c3f" => b07_6c3f(h),
        "b07_6c6d" => b07_6c6d(h),
        "b07_6c8f" => b07_6c8f(h),
        "b07_6c94" => b07_6c94(h),
        "b07_6ca9" => b07_6ca9(h),
        "b07_6cf3" => b07_6cf3(h),
        "b07_6d2c" => b07_6d2c(h),
        "b07_6d4e" => b07_6d4e(h),
        "b07_6d8b" => b07_6d8b(h),
        "b07_6da8" => b07_6da8(h),
        "b07_6dba" => b07_6dba(h),
        "b07_6dcd" => b07_6dcd(h),
        "b07_6de2" => b07_6de2(h),
        "b07_6fe2" => b07_6fe2(h),
        "b07_7007" => b07_7007(h),
        "b07_7023" => b07_7023(h),
        "b07_7038" => b07_7038(h),
        "b07_703e" => b07_703e(h),
        _ => return false,
    }
    true
}
