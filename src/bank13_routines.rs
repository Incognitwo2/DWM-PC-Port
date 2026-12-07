//! Bank `$13` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank13.py` runs each routine against the ROM bytes.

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

/// `$13:$4009`: reads `$CAC0`, `$DA35`; writes `$DA31`, `$FFD5`, `$FFD6`, `$FFD7`; calls home routines `$00:$1DE6`, `$00:$223B`; hands off to `$1DE6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_4009(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xCAC0);
    h.set_hl(0xCACA);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.wr(0xDA31, h.a);
    h.set_hl(0x0301);
    h.call_out(0x0010);
    h.a = h.rd(0xDA35);
    h.set_bc(0x0129);
    h.call_out(0x1DE6);
    h.a = h.l;
    h.add(0xE6);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x41);
    h.h = h.a;
    st.push(h.hl());
    h.a = h.rd(0xCAC0);
    h.set_hl(0xCB0C);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.b = h.a;
    let v = h.a;
    h.add(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.b;
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFFD5, h.a);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFFD6, h.a);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFFD7, h.a);
}

/// `$13:$4050`: reads `$CAC0`, `$DA35`; writes `$DA31`; calls home routines `$00:$1DE6`, `$00:$223B`; hands off to `$1DE6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_4050(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4050;
    loop {
        match pc {
            0x4050 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x405C;
            }
            0x405C => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xDA31, h.a);
                h.set_hl(0x0301);
                h.call_out(0x0010);
                h.a = h.rd(0xDA35);
                h.set_bc(0x0129);
                h.call_out(0x1DE6);
                h.a = h.l;
                h.add(0xE6);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x41);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.b;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                st.push(h.de());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0E);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$40AE`: reads `$CAC0`, `$DA3C`, `$DA3D`, `$DA3E`, `$DA3F`, `$DA40`, `$DA41`; writes `$C8CA`, `$C8CB`, `$C8CC`, `$C8CD`, `$C8CE`, `$C8CF`, `$C8D0`, `$DA31`; calls home routines `$00:$223B`; calls `$13:$411E`, `$13:$4163`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_40ae(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x40AE;
    loop {
        match pc {
            0x40AE => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xDA31, h.a);
                h.set_hl(0x0301);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8D0, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                st.push(h.hl());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0D);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    pc = 0x40E1;
                    continue;
                }
                pc = 0x40DC;
            }
            0x40DC => {
                h.a = 0x01;
                h.wr(0xC8D0, h.a);
                pc = 0x40E1;
            }
            0x40E1 => {
                h.a = h.rd(0xDA3C);
                b13_411e(h);
                b13_4163(h);
                h.wr(0xC8CA, h.a);
                h.a = h.rd(0xDA3D);
                b13_411e(h);
                h.wr(0xC8CB, h.a);
                h.a = h.rd(0xDA3E);
                b13_411e(h);
                b13_4163(h);
                h.wr(0xC8CC, h.a);
                h.a = h.rd(0xDA3F);
                b13_411e(h);
                h.wr(0xC8CD, h.a);
                h.a = h.rd(0xDA40);
                b13_411e(h);
                h.wr(0xC8CE, h.a);
                h.a = h.rd(0xDA41);
                b13_411e(h);
                h.wr(0xC8CF, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$411E`: reads `$C8CF`, `$C8D0`, `$CAC0`; writes `$C8CF`; calls home routines `$00:$1DBE`, `$00:$1E0D`, `$00:$223B`; hands off to `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_411e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x411E;
    loop {
        match pc {
            0x411E => {
                h.c = 0x63;
                dispatch_home("mul_a_c", h);
                h.a = h.l;
                h.add(0x06);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x67);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xC8CF, h.a);
                h.a = h.rd(0xC8D0);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x414B;
                    continue;
                }
                pc = 0x4147;
            }
            0x4147 => {
                h.a = h.rd(0xC8CF);
                return;
            }
            0x414B => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.a = h.rd(0xC8CF);
                dispatch_home("mul_a_c", h);
                h.a = 0x64;
                h.call_out(0x1E0D);
                h.a = h.l;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$4163`: reads `$C8CF`, `$C8D0`, `$CAC0`; writes `$C8CF`, `$C8D1`; calls home routines `$00:$223B`; calls `$13:$41A5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_4163(h: &mut Home) {
    let mut pc: u16 = 0x4163;
    loop {
        match pc {
            0x4163 => {
                h.wr(0xC8CF, h.a);
                h.wr(0xC8D1, h.a);
                h.a = h.rd(0xC8D0);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x41A1;
                    continue;
                }
                pc = 0x416F;
            }
            0x416F => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x0E);
                if h.carry {
                    pc = 0x41A1;
                    continue;
                }
                pc = 0x417D;
            }
            0x417D => {
                h.b = 0x01;
                h.c = 0x13;
                h.d = 0x06;
                b13_41a5(h);
                h.b = 0x0A;
                h.c = 0x14;
                h.d = 0x08;
                b13_41a5(h);
                h.b = 0x14;
                h.c = 0x1E;
                h.d = 0x06;
                b13_41a5(h);
                h.b = 0x32;
                h.c = 0x64;
                h.d = 0x05;
                b13_41a5(h);
                pc = 0x41A1;
            }
            0x41A1 => {
                h.a = h.rd(0xC8CF);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$41A5`: reads `$C899`, `$C89A`, `$C8CF`, `$C8D1`, `$CAC0`; writes `$C8CF`; calls home routines `$00:$12D0`, `$00:$1DFB`, `$00:$1E0D`, `$00:$223B`; hands off to `$12D0`, `$1DFB`, `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_41a5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x41A5;
    loop {
        match pc {
            0x41A5 => {
                st.push(h.de());
                st.push(h.bc());
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                st.push(h.bc());
                h.a = h.c;
                h.call_out(0x1E0D);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.add(h.b);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                st.push(h.de());
                st.push(h.bc());
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB23);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if h.carry {
                    return;
                }
                pc = 0x41CC;
            }
            0x41CC => {
                h.a = h.rd(0xC8D1);
                h.b = h.a;
                h.a = h.d;
                h.call_out(0x1DFB);
                h.a = h.b;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x41D9;
                    continue;
                }
                pc = 0x41D8;
            }
            0x41D8 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                pc = 0x41D9;
            }
            0x41D9 => {
                h.b = h.a;
                h.a = h.rd(0xC8CF);
                h.add(h.b);
                if !h.carry {
                    pc = 0x41E2;
                    continue;
                }
                pc = 0x41E0;
            }
            0x41E0 => {
                h.a = 0xFF;
                pc = 0x41E2;
            }
            0x41E2 => {
                h.wr(0xC8CF, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$73EB`: reads `$C906`; dispatches through `rst $00` jump tables of 3 entries; calls `$13:$7420`, `$13:$7486`, `$13:$75D7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_73eb(h: &mut Home) {
    let mut pc: u16 = 0x73EB;
    loop {
        match pc {
            0x73EB => {
                h.a = h.rd(0xC906);
                h.set_hl(0x73EF);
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
            0x7420 => {
                b13_7420(h);
                return;
            }
            0x7486 => {
                b13_7486(h);
                return;
            }
            0x75D7 => {
                b13_75d7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$7420`: reads `$C907`; dispatches through `rst $00` jump tables of 2 entries; calls `$13:$7428`, `$13:$747D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_7420(h: &mut Home) {
    let mut pc: u16 = 0x7420;
    loop {
        match pc {
            0x7420 => {
                h.a = h.rd(0xC907);
                h.set_hl(0x7424);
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
            0x7428 => {
                b13_7428(h);
                return;
            }
            0x747D => {
                b13_747d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$7428`: reads `$C908`; calls `$13:$777F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_7428(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7428;
    loop {
        match pc {
            0x7428 => {
                h.a = h.rd(0xC908);
                h.cp(0x14);
                if !h.zero {
                    pc = 0x7434;
                    continue;
                }
                pc = 0x742F;
            }
            0x742F => {
                h.set_hl(0xC907);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7434 => {
                h.a = h.rd(0xC908);
                h.set_hl(0x0000);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = 0x09;
                pc = 0x7442;
            }
            0x7442 => {
                st.push(h.hl());
                st.push(h.bc());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7442;
                    continue;
                }
                pc = 0x7454;
            }
            0x7454 => {
                h.a = h.rd(0xC908);
                h.b = h.a;
                h.a = 0x13;
                h.sub(h.b);
                h.set_hl(0x0020);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = 0x09;
                pc = 0x7466;
            }
            0x7466 => {
                st.push(h.hl());
                st.push(h.bc());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7466;
                    continue;
                }
                pc = 0x7478;
            }
            0x7478 => {
                h.set_hl(0xC908);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$747D`: calls `$13:$779F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_747d(h: &mut Home) {
    let mut pc: u16 = 0x747D;
    loop {
        match pc {
            0x747D => {
                b13_779f(h);
                if !h.zero {
                    return;
                }
                pc = 0x7481;
            }
            0x7481 => {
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

/// `$13:$7486`: reads `$C907`; dispatches through `rst $00` jump tables of 3 entries; calls `$13:$7492`, `$13:$74EA`, `$13:$75CE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_7486(h: &mut Home) {
    let mut pc: u16 = 0x7486;
    loop {
        match pc {
            0x7486 => {
                h.b = 0x06;
                h.a = h.rd(0xC907);
                h.set_hl(0x748C);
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
            0x7492 => {
                b13_7492(h);
                return;
            }
            0x74EA => {
                b13_74ea(h);
                return;
            }
            0x75CE => {
                b13_75ce(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$7492`: reads `$C907`, `$C908`, `$C909`, `$C90A`; writes `$C908`, `$C909`, `$C90A`; dispatches through `rst $00` jump tables of 3 entries; calls `$13:$74EA`, `$13:$75CE`, `$13:$777F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_7492(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7492;
    loop {
        match pc {
            0x7488 => {
                h.a = h.rd(0xC907);
                h.set_hl(0x748C);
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
            0x7492 => {
                st.push(h.bc());
                h.a = h.rd(0xC908);
                h.cp(0x11);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x749B;
            }
            0x749B => {
                h.cp(0x23);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x74A0;
            }
            0x74A0 => {
                h.cp(0x33);
                if h.carry {
                    pc = 0x7581;
                    continue;
                }
                pc = 0x74A5;
            }
            0x74A5 => {
                h.cp(0x43);
                if h.carry {
                    pc = 0x7598;
                    continue;
                }
                pc = 0x74AA;
            }
            0x74AA => {
                h.cp(0x51);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x74AF;
            }
            0x74AF => {
                h.cp(0x5F);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x74B4;
            }
            0x74B4 => {
                h.cp(0x6B);
                if h.carry {
                    pc = 0x7581;
                    continue;
                }
                pc = 0x74B9;
            }
            0x74B9 => {
                h.cp(0x77);
                if h.carry {
                    pc = 0x7598;
                    continue;
                }
                pc = 0x74BE;
            }
            0x74BE => {
                h.cp(0x81);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x74C2;
            }
            0x74C2 => {
                h.cp(0x8B);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x74C7;
            }
            0x74C7 => {
                h.cp(0x93);
                if h.carry {
                    pc = 0x7581;
                    continue;
                }
                pc = 0x74CC;
            }
            0x74CC => {
                h.cp(0x9B);
                if h.carry {
                    pc = 0x7598;
                    continue;
                }
                pc = 0x74D1;
            }
            0x74D1 => {
                h.cp(0xA1);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x74D5;
            }
            0x74D5 => {
                h.cp(0xA7);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x74DA;
            }
            0x74DA => {
                h.cp(0xAB);
                if h.carry {
                    pc = 0x7581;
                    continue;
                }
                pc = 0x74DF;
            }
            0x74DF => {
                h.cp(0xAF);
                if h.carry {
                    pc = 0x7598;
                    continue;
                }
                pc = 0x74E4;
            }
            0x74E4 => {
                h.cp(0xB1);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x74E8;
            }
            0x74E8 => {
                pc = 0x755C;
                continue;
            }
            0x7537 => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7545;
                    continue;
                }
                pc = 0x753A;
            }
            0x753A => {
                h.set_hl(0x0233);
                h.a = h.l;
                h.wr(0xC909, h.a);
                h.a = h.h;
                h.wr(0xC90A, h.a);
                pc = 0x7545;
            }
            0x7545 => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                st.push(h.hl());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(0x20);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                pc = 0x75AD;
                continue;
            }
            0x755C => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x756A;
                    continue;
                }
                pc = 0x755F;
            }
            0x755F => {
                h.set_hl(0x012A);
                h.a = h.l;
                h.wr(0xC909, h.a);
                h.a = h.h;
                h.wr(0xC90A, h.a);
                pc = 0x756A;
            }
            0x756A => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                st.push(h.hl());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(0x01);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                pc = 0x75AD;
                continue;
            }
            0x7581 => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                st.push(h.hl());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x75AD;
                continue;
            }
            0x7598 => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                st.push(h.hl());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x01);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x75AD;
            }
            0x75AD => {
                h.a = h.l;
                h.wr(0xC909, h.a);
                h.a = h.h;
                h.wr(0xC90A, h.a);
                h.set_hl(0xC908);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC908);
                h.cp(0xB4);
                if !h.zero {
                    pc = 0x75C8;
                    continue;
                }
                pc = 0x75C0;
            }
            0x75C0 => {
                h.set_hl(0xC907);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC908, h.a);
                pc = 0x75C8;
            }
            0x75C8 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7488;
                    continue;
                }
                pc = 0x75CD;
            }
            0x75CD => {
                return;
            }
            0x74EA => {
                b13_74ea(h);
                return;
            }
            0x75CE => {
                b13_75ce(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$74EA`: reads `$C907`, `$C908`, `$C909`, `$C90A`; writes `$C908`, `$C909`, `$C90A`; dispatches through `rst $00` jump tables of 3 entries; calls `$13:$7492`, `$13:$75CE`, `$13:$777F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_74ea(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x74EA;
    loop {
        match pc {
            0x7488 => {
                h.a = h.rd(0xC907);
                h.set_hl(0x748C);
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
            0x74EA => {
                st.push(h.bc());
                h.a = h.rd(0xC908);
                h.cp(0x02);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x74F2;
            }
            0x74F2 => {
                h.cp(0x04);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x74F6;
            }
            0x74F6 => {
                h.cp(0x08);
                if h.carry {
                    pc = 0x7598;
                    continue;
                }
                pc = 0x74FB;
            }
            0x74FB => {
                h.cp(0x0C);
                if h.carry {
                    pc = 0x7581;
                    continue;
                }
                pc = 0x7500;
            }
            0x7500 => {
                h.cp(0x12);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x7504;
            }
            0x7504 => {
                h.cp(0x18);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x7508;
            }
            0x7508 => {
                h.cp(0x20);
                if h.carry {
                    pc = 0x7598;
                    continue;
                }
                pc = 0x750D;
            }
            0x750D => {
                h.cp(0x28);
                if h.carry {
                    pc = 0x7581;
                    continue;
                }
                pc = 0x7511;
            }
            0x7511 => {
                h.cp(0x32);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x7515;
            }
            0x7515 => {
                h.cp(0x3C);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x7519;
            }
            0x7519 => {
                h.cp(0x48);
                if h.carry {
                    pc = 0x7598;
                    continue;
                }
                pc = 0x751D;
            }
            0x751D => {
                h.cp(0x54);
                if h.carry {
                    pc = 0x7581;
                    continue;
                }
                pc = 0x7521;
            }
            0x7521 => {
                h.cp(0x62);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x7525;
            }
            0x7525 => {
                h.cp(0x70);
                if h.carry {
                    pc = 0x7537;
                    continue;
                }
                pc = 0x7529;
            }
            0x7529 => {
                h.cp(0x80);
                if h.carry {
                    pc = 0x7598;
                    continue;
                }
                pc = 0x752D;
            }
            0x752D => {
                h.cp(0x90);
                if h.carry {
                    pc = 0x7581;
                    continue;
                }
                pc = 0x7531;
            }
            0x7531 => {
                h.cp(0xA2);
                if h.carry {
                    pc = 0x755C;
                    continue;
                }
                pc = 0x7535;
            }
            0x7535 => {
                pc = 0x7537;
                continue;
            }
            0x7537 => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7545;
                    continue;
                }
                pc = 0x753A;
            }
            0x753A => {
                h.set_hl(0x0233);
                h.a = h.l;
                h.wr(0xC909, h.a);
                h.a = h.h;
                h.wr(0xC90A, h.a);
                pc = 0x7545;
            }
            0x7545 => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                st.push(h.hl());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(0x20);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                pc = 0x75AD;
                continue;
            }
            0x755C => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x756A;
                    continue;
                }
                pc = 0x755F;
            }
            0x755F => {
                h.set_hl(0x012A);
                h.a = h.l;
                h.wr(0xC909, h.a);
                h.a = h.h;
                h.wr(0xC90A, h.a);
                pc = 0x756A;
            }
            0x756A => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                st.push(h.hl());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(0x01);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                pc = 0x75AD;
                continue;
            }
            0x7581 => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                st.push(h.hl());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x75AD;
                continue;
            }
            0x7598 => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                st.push(h.hl());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x01);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x75AD;
            }
            0x75AD => {
                h.a = h.l;
                h.wr(0xC909, h.a);
                h.a = h.h;
                h.wr(0xC90A, h.a);
                h.set_hl(0xC908);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC908);
                h.cp(0xB4);
                if !h.zero {
                    pc = 0x75C8;
                    continue;
                }
                pc = 0x75C0;
            }
            0x75C0 => {
                h.set_hl(0xC907);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC908, h.a);
                pc = 0x75C8;
            }
            0x75C8 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7488;
                    continue;
                }
                pc = 0x75CD;
            }
            0x75CD => {
                return;
            }
            0x7492 => {
                b13_7492(h);
                return;
            }
            0x75CE => {
                b13_75ce(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$75CE`: calls `$13:$779F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_75ce(h: &mut Home) {
    let mut pc: u16 = 0x75CE;
    loop {
        match pc {
            0x75CE => {
                b13_779f(h);
                if !h.zero {
                    return;
                }
                pc = 0x75D2;
            }
            0x75D2 => {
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

/// `$13:$75D7`: reads `$C907`; dispatches through `rst $00` jump tables of 3 entries; calls `$13:$75E1`, `$13:$76B6`, `$13:$76BB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_75d7(h: &mut Home) {
    let mut pc: u16 = 0x75D7;
    loop {
        match pc {
            0x75D7 => {
                h.a = h.rd(0xC907);
                h.set_hl(0x75DB);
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
            0x75E1 => {
                b13_75e1(h);
                return;
            }
            0x76B6 => {
                b13_76b6(h);
                return;
            }
            0x76BB => {
                b13_76bb(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$75E1`: reads `$C908`, `$C909`, `$C90A`; writes `$C909`, `$C90A`; calls `$13:$76C4`, `$13:$777F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_75e1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x75E1;
    loop {
        match pc {
            0x75E1 => {
                h.a = h.rd(0xC908);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x75F2;
                    continue;
                }
                pc = 0x75E7;
            }
            0x75E7 => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xC909, h.a);
                h.a = h.h;
                h.wr(0xC90A, h.a);
                pc = 0x75F2;
            }
            0x75F2 => {
                h.set_hl(0x772B);
                h.a = h.rd(0xC908);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = h.rd(h.hl());
                h.set_hl(0x773D);
                h.a = h.rd(0xC908);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xC909);
                h.e = h.a;
                h.a = h.rd(0xC90A);
                h.d = h.a;
                b13_76c4(h);
                pc = 0x7617;
            }
            0x7617 => {
                st.push(h.hl());
                st.push(h.bc());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7617;
                    continue;
                }
                pc = 0x7622;
            }
            0x7622 => {
                h.set_hl(0x772B);
                h.a = h.rd(0xC908);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = h.rd(h.hl());
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                pc = 0x7637;
            }
            0x7637 => {
                st.push(h.hl());
                st.push(h.bc());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7637;
                    continue;
                }
                pc = 0x7642;
            }
            0x7642 => {
                st.push(h.hl());
                h.set_hl(0x7734);
                h.a = h.rd(0xC908);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_hl(h.hl().wrapping_sub(1));
                pc = 0x7652;
            }
            0x7652 => {
                st.push(h.hl());
                st.push(h.bc());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7652;
                    continue;
                }
                pc = 0x7664;
            }
            0x7664 => {
                h.set_hl(0x7734);
                h.a = h.rd(0xC908);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = h.rd(h.hl());
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                pc = 0x7679;
            }
            0x7679 => {
                st.push(h.hl());
                st.push(h.bc());
                b13_777f(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7679;
                    continue;
                }
                pc = 0x768B;
            }
            0x768B => {
                h.a = h.rd(0xC909);
                h.l = h.a;
                h.a = h.rd(0xC90A);
                h.h = h.a;
                h.a = h.l;
                h.add(0x21);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC909, h.a);
                h.a = h.h;
                h.wr(0xC90A, h.a);
                h.set_hl(0xC908);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC907);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC908);
                h.cp(0x09);
                if !h.zero {
                    return;
                }
                pc = 0x76B1;
            }
            0x76B1 => {
                h.set_hl(0xC907);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$76B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76b6(h: &mut Home) {
    h.set_hl(0xC907);
    let v = h.rd(h.hl());
    let v = h.dec8(v);
    h.wr(h.hl(), v);
}

/// `$13:$76BB`: calls `$13:$779F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76bb(h: &mut Home) {
    let mut pc: u16 = 0x76BB;
    loop {
        match pc {
            0x76BB => {
                b13_779f(h);
                if !h.zero {
                    return;
                }
                pc = 0x76BF;
            }
            0x76BF => {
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

/// `$13:$76C4`: calls `$13:$76C8`, `$13:$76D3`, `$13:$76DE`, `$13:$76E9`, `$13:$76F4`, `$13:$76FF`, `$13:$770A`, `$13:$7715` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76c4(h: &mut Home) {
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
    match h.hl() {
        0x76C8 => {
            b13_76c8(h);
        }
        0x76D3 => {
            b13_76d3(h);
        }
        0x76DE => {
            b13_76de(h);
        }
        0x76E9 => {
            b13_76e9(h);
        }
        0x76F4 => {
            b13_76f4(h);
        }
        0x76FF => {
            b13_76ff(h);
        }
        0x770A => {
            b13_770a(h);
        }
        0x7715 => {
            b13_7715(h);
        }
        0x7720 => {
            b13_7720(h);
        }
        _ => h.call_out(h.hl()),
    }
}

/// `$13:$76C8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76c8(h: &mut Home) {
    h.a = h.e;
    h.add(0x20);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x02);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$76D3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76d3(h: &mut Home) {
    h.a = h.e;
    h.add(0xE0);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x01);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$76DE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76de(h: &mut Home) {
    h.a = h.e;
    h.add(0xA0);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x01);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$76E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76e9(h: &mut Home) {
    h.a = h.e;
    h.add(0x60);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x01);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$76F4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76f4(h: &mut Home) {
    h.a = h.e;
    h.add(0x20);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x01);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$76FF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_76ff(h: &mut Home) {
    h.a = h.e;
    h.add(0xE0);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x00);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$770A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_770a(h: &mut Home) {
    h.a = h.e;
    h.add(0xA0);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x00);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$7715`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_7715(h: &mut Home) {
    h.a = h.e;
    h.add(0x60);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x00);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$7720`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_7720(h: &mut Home) {
    h.a = h.e;
    h.add(0x20);
    h.e = h.a;
    h.a = h.d;
    h.adc(0x00);
    h.d = h.a;
    h.l = h.e;
    h.h = h.d;
}

/// `$13:$774F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_774f(h: &mut Home) {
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

/// `$13:$775C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_775c(h: &mut Home) {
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

/// `$13:$776B`: reads `$C90B`, `$C90C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_776b(h: &mut Home) {
    h.a = h.rd(0xC90B);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC90C);
    h.adc(h.h);
    h.and(0x03);
    h.h = h.a;
    h.a = h.rd(0xC90C);
    h.and(0xFC);
    h.or(h.h);
    h.h = h.a;
}

/// `$13:$777F`: calls home routines `$00:$1AAD`; calls `$13:$7788`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_777f(h: &mut Home) {
    b13_7788(h);
    h.a = 0xE6;
    dispatch_home("vram_store", h);
}

/// `$13:$7788`: calls `$13:$775C`, `$13:$776B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_7788(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7788;
    loop {
        match pc {
            0x7788 => {
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                b13_776b(h);
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x779D;
                    continue;
                }
                pc = 0x7796;
            }
            0x7796 => {
                h.b = h.a;
                pc = 0x7797;
            }
            0x7797 => {
                b13_775c(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7797;
                    continue;
                }
                pc = 0x779D;
            }
            0x779D => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$13:$779F`: reads `$DDB4`; calls home routines `$00:$1AE1`; hands off to `$1AE1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b13_779f(h: &mut Home) {
    let mut pc: u16 = 0x779F;
    loop {
        match pc {
            0x779F => {
                h.a = h.rd(0xDDB4);
                h.set_hl(0xDDCE);
                let v = h.rd(h.hl());
                h.and(v);
                h.set_hl(0xDDE8);
                let v = h.rd(h.hl());
                h.and(v);
                h.set_hl(0xDE02);
                let v = h.rd(h.hl());
                h.and(v);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x77B6;
                    continue;
                }
                pc = 0x77B2;
            }
            0x77B2 => {
                h.a = 0x01;
                let v = h.a;
                h.or(v);
                return;
            }
            0x77B6 => {
                h.a = 0x02;
                h.call_out(0x1AE1);
                let v = h.a;
                h.xor(v);
                let v = h.a;
                h.or(v);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b13_4009" => b13_4009(h),
        "b13_4050" => b13_4050(h),
        "b13_40ae" => b13_40ae(h),
        "b13_411e" => b13_411e(h),
        "b13_4163" => b13_4163(h),
        "b13_41a5" => b13_41a5(h),
        "b13_73eb" => b13_73eb(h),
        "b13_7420" => b13_7420(h),
        "b13_7428" => b13_7428(h),
        "b13_747d" => b13_747d(h),
        "b13_7486" => b13_7486(h),
        "b13_7492" => b13_7492(h),
        "b13_74ea" => b13_74ea(h),
        "b13_75ce" => b13_75ce(h),
        "b13_75d7" => b13_75d7(h),
        "b13_75e1" => b13_75e1(h),
        "b13_76b6" => b13_76b6(h),
        "b13_76bb" => b13_76bb(h),
        "b13_76c4" => b13_76c4(h),
        "b13_76c8" => b13_76c8(h),
        "b13_76d3" => b13_76d3(h),
        "b13_76de" => b13_76de(h),
        "b13_76e9" => b13_76e9(h),
        "b13_76f4" => b13_76f4(h),
        "b13_76ff" => b13_76ff(h),
        "b13_770a" => b13_770a(h),
        "b13_7715" => b13_7715(h),
        "b13_7720" => b13_7720(h),
        "b13_774f" => b13_774f(h),
        "b13_775c" => b13_775c(h),
        "b13_776b" => b13_776b(h),
        "b13_777f" => b13_777f(h),
        "b13_7788" => b13_7788(h),
        "b13_779f" => b13_779f(h),
        _ => return false,
    }
    true
}
