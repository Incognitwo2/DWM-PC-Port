//! Bank `$12` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank12.py` runs each routine against the ROM bytes.

#![allow(clippy::self_assignment, clippy::almost_swapped, dead_code)]

use crate::home_cpu::Home;
use crate::home_routines::dispatch as home_dispatch;

fn dispatch_home(name: &str, h: &mut Home) {
    home_dispatch(name, h);
}

/// `$12:$4003`: reads `$C825`, `$C8EF`, `$C905`, `$D9E1`, `$DA14`; writes `$C905`, `$DA12`, `$DA13`, `$DA14`; dispatches through `rst $00` jump tables of 16, 6, 5, 5, 5 entries; calls home routines `$00:$223B`, `$00:$26A0`; calls `$12:$4027`, `$12:$40B4`, `$12:$40E5`, `$12:$41EF`, `$12:$441F`, `$12:$443B`, `$12:$44B4`, `$12:$44E4` ...; hands off to `$26A0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4003(h: &mut Home) {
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
            0x6061 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x6065);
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
            0x6842 => {
                h.a = h.rd(0xC905);
                h.set_hl(0x6846);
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
            0x68C6 => {
                b12_41ef(h);
                h.set_de(0x2E07);
                b12_40b4(h);
                b12_40e5(h);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                return;
            }
            0x6AFE => {
                h.a = h.rd(0xC905);
                h.set_hl(0x6B02);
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
            0x6BEE => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6BF3;
            }
            0x6BF3 => {
                h.set_hl(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x6BFA;
            }
            0x6BFA => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6C0A;
                    continue;
                }
                pc = 0x6BFE;
            }
            0x6BFE => {
                h.a = h.l;
                h.add(0x95);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6BFA;
                    continue;
                }
                pc = 0x6C0A;
            }
            0x6C0A => {
                h.a = h.c;
                h.cp(0x14);
                if !h.carry {
                    pc = 0x6C84;
                    continue;
                }
                pc = 0x6C0F;
            }
            0x6C0F => {
                h.a = h.c;
                h.wr(0xDA14, h.a);
                h.a = h.rd(0xD9E1);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_hl(0x6D2B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.wr(0xDA12, h.a);
                h.a = h.b;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1402);
                h.call_out(0x0010);
                h.a = h.rd(0xDA14);
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x01);
                h.a = h.rd(0xD9E1);
                h.set_bc(0x0050);
                h.cp(0x00);
                if h.zero {
                    pc = 0x6C78;
                    continue;
                }
                pc = 0x6C45;
            }
            0x6C45 => {
                h.set_bc(0x0051);
                h.cp(0x01);
                if h.zero {
                    pc = 0x6C78;
                    continue;
                }
                pc = 0x6C4C;
            }
            0x6C4C => {
                h.set_bc(0x0052);
                h.cp(0x02);
                if h.zero {
                    pc = 0x6C78;
                    continue;
                }
                pc = 0x6C53;
            }
            0x6C53 => {
                h.set_bc(0x0053);
                h.cp(0x03);
                if h.zero {
                    pc = 0x6C78;
                    continue;
                }
                pc = 0x6C5A;
            }
            0x6C5A => {
                h.set_bc(0x0054);
                h.cp(0x04);
                if h.zero {
                    pc = 0x6C78;
                    continue;
                }
                pc = 0x6C61;
            }
            0x6C61 => {
                h.set_bc(0x0055);
                h.cp(0x05);
                if h.zero {
                    pc = 0x6C78;
                    continue;
                }
                pc = 0x6C68;
            }
            0x6C68 => {
                h.set_bc(0x0056);
                h.cp(0x06);
                if h.zero {
                    pc = 0x6C78;
                    continue;
                }
                pc = 0x6C6F;
            }
            0x6C6F => {
                h.set_bc(0x0057);
                h.cp(0x07);
                if h.zero {
                    pc = 0x6C78;
                    continue;
                }
                pc = 0x6C76;
            }
            0x6C76 => {
                pc = 0x6C7B;
                continue;
            }
            0x6C78 => {
                h.call_out(0x26A0);
                pc = 0x6C7B;
            }
            0x6C7B => {
                h.set_hl(0xD9E1);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6C84 => {
                h.set_hl(0x000B);
                b12_441f(h);
                h.a = 0x05;
                h.wr(0xC905, h.a);
                return;
            }
            0x4027 => {
                b12_4027(h);
                return;
            }
            0x443B => {
                b12_443b(h);
                return;
            }
            0x44B4 => {
                b12_44b4(h);
                return;
            }
            0x44E4 => {
                b12_44e4(h);
                return;
            }
            0x4540 => {
                b12_4540(h);
                return;
            }
            0x4550 => {
                b12_4550(h);
                return;
            }
            0x606F => {
                b12_606f(h);
                return;
            }
            0x60CC => {
                b12_60cc(h);
                return;
            }
            0x60D1 => {
                b12_60d1(h);
                return;
            }
            0x60F0 => {
                b12_60f0(h);
                return;
            }
            0x60F3 => {
                b12_60f3(h);
                return;
            }
            0x6850 => {
                b12_6850(h);
                return;
            }
            0x68A0 => {
                b12_68a0(h);
                return;
            }
            0x68A5 => {
                b12_68a5(h);
                return;
            }
            0x68C4 => {
                b12_68c4(h);
                return;
            }
            0x6B0E => {
                b12_6b0e(h);
                return;
            }
            0x6B7C => {
                b12_6b7c(h);
                return;
            }
            0x6C90 => {
                b12_6c90(h);
                return;
            }
            0x6CAA => {
                b12_6caa(h);
                return;
            }
            0x6D1A => {
                b12_6d1a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4027`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4027(_h: &mut Home) {}

/// `$12:$4028`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4028(h: &mut Home) {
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

/// `$12:$4035`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4035(h: &mut Home) {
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

/// `$12:$4044`: reads `$C909`, `$C90A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4044(h: &mut Home) {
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

/// `$12:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4058(h: &mut Home) {
    h.a = h.l;
    h.add(0x00);
    h.l = h.a;
    h.a = h.h;
    h.adc(0xC5);
    h.h = h.a;
}

/// `$12:$4061`: calls `$12:$4035`, `$12:$4044`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4061(h: &mut Home) {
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
                b12_4044(h);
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
                b12_4035(h);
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

/// `$12:$40B4`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$12:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_40b4(h: &mut Home) {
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
                b12_4058(h);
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

/// `$12:$40E5`: reads `$C909`, `$C90A`; calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_40e5(h: &mut Home) {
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

/// `$12:$411A`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_411a(h: &mut Home) {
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

/// `$12:$4153`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$0C80`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4153(h: &mut Home) {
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

/// `$12:$41EF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_41ef(h: &mut Home) {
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

/// `$12:$4221`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4221(h: &mut Home) {
    let mut pc: u16 = 0x4221;
    loop {
        match pc {
            0x4221 => {
                h.set_hl(0xC500);
                h.set_bc(0x0240);
                pc = 0x4227;
            }
            0x4227 => {
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x4227;
                    continue;
                }
                pc = 0x422F;
            }
            0x422F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4241` (also entered at `$12:$42CA`): reads `$C825`, `$C846`, `$C847`, `$C8E1`; writes `$C8E1`, `$C90C`; calls home routines `$00:$1DFB`; calls `$12:$4328`, `$12:$4387`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4241(h: &mut Home) {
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
                b12_4387(h);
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
                b12_4328(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$42CA`: reads `$C846`, `$C847`; writes `$C90C`; calls `$12:$4328`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_42ca(h: &mut Home) {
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
                b12_4328(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4323`: writes `$C90C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4323(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC90C, h.a);
}

/// `$12:$4328`: reads `$C90C`, `$FFD5`, `$FFD6`; writes `$C90C`, `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$12:$4061`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4328(h: &mut Home) {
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
                b12_4061(h);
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

/// `$12:$4387`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$12:$4061`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4387(h: &mut Home) {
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
                b12_4061(h);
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

/// `$12:$43C0` (also entered at `$12:$43E2`): reads `$C90C`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$12:$4061`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_43c0(h: &mut Home) {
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
                b12_4061(h);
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

/// `$12:$43E2`: reads `$C90C`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$12:$4061`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_43e2(h: &mut Home) {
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
                b12_4061(h);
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

/// `$12:$441F`: reads `$C8F0`, `$C8F1`; calls home routines `$00:$0AD9`; hands off to `$0AD9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_441f(h: &mut Home) {
    h.a = h.rd(0xC8F0);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC8F1);
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x0AD9);
}

/// `$12:$443B`: reads `$FFB7`, `$FFBB`; writes `$C822`, `$C823`, `$C909`, `$C90A`, `$FFD4`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$12:$4028`, `$12:$411A`, `$12:$41EF`, `$12:$4323`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_443b(h: &mut Home) {
    h.set_hl(0xFFB7);
    b12_4028(h);
    h.set_hl(0xFFBB);
    b12_4028(h);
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
    b12_41ef(h);
    h.set_de(0x2E10);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x44;
    h.wr(0xC823, h.a);
    h.set_hl(0x9600);
    h.set_de(0x0501);
    b12_411a(h);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x33;
    h.wr(0xC823, h.a);
    h.set_hl(0x8AA0);
    h.set_de(0x0601);
    b12_411a(h);
    b12_4323(h);
    h.a = 0x60;
    h.wr(0xFFD4, h.a);
    h.set_hl(0x0105);
    h.call_out(0x0010);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$44B4`: reads `$C825`; writes `$C8EC`; calls `$12:$40E5`, `$12:$41EF`, `$12:$44CB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_44b4(h: &mut Home) {
    let mut pc: u16 = 0x44B4;
    loop {
        match pc {
            0x44B4 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x44B9;
            }
            0x44B9 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
                b12_41ef(h);
                b12_44cb(h);
                b12_40e5(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$44CB`: reads `$C8DA`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_44cb(h: &mut Home) {
    h.set_de(0x710C);
    b12_40b4(h);
    h.set_de(0x2E07);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x4532);
    h.a = h.rd(0xC8DA);
    b12_43e2(h);
}

/// `$12:$44E4`: reads `$C846`; writes `$C906`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$12:$42CA`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_44e4(h: &mut Home) {
    let mut pc: u16 = 0x44E4;
    loop {
        match pc {
            0x44E4 => {
                h.set_de(0x4532);
                h.set_hl(0xC8DA);
                h.b = 0x06;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                h.and(0x0A);
                if h.zero {
                    pc = 0x4500;
                    continue;
                }
                pc = 0x44F6;
            }
            0x44F6 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4531;
                continue;
            }
            0x4500 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4531;
                    continue;
                }
                pc = 0x4507;
            }
            0x4507 => {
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
                pc = 0x4531;
                continue;
            }
            0x4531 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4540`: reads `$C8DA`; dispatches through `rst $00` jump tables of 6 entries; calls `$12:$4550`, `$12:$4588`, `$12:$4C2B`, `$12:$54AF`, `$12:$59C6`, `$12:$5DEC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4540(h: &mut Home) {
    let mut pc: u16 = 0x4540;
    loop {
        match pc {
            0x4540 => {
                h.a = h.rd(0xC8DA);
                h.set_hl(0x4544);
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
            0x4550 => {
                b12_4550(h);
                return;
            }
            0x4588 => {
                b12_4588(h);
                return;
            }
            0x4C2B => {
                b12_4c2b(h);
                return;
            }
            0x54AF => {
                b12_54af(h);
                return;
            }
            0x59C6 => {
                b12_59c6(h);
                return;
            }
            0x5DEC => {
                b12_5dec(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4550`: writes `$C905`, `$FFD3`; calls home routines `$00:$2518`; calls `$12:$40B4`, `$12:$40E5`, `$12:$41EF`, `$12:$457F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4550(h: &mut Home) {
    b12_41ef(h);
    h.set_de(0x2E07);
    b12_40b4(h);
    b12_40e5(h);
    dispatch_home("party_panel", h);
    h.set_hl(0xC13C);
    h.set_de(0xC1C0);
    b12_457f(h);
    h.set_hl(0xC150);
    h.set_de(0xC1E0);
    b12_457f(h);
    h.a = 0x80;
    h.wr(0xFFD3, h.a);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
}

/// `$12:$457F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_457f(h: &mut Home) {
    let mut pc: u16 = 0x457F;
    loop {
        match pc {
            0x457F => {
                h.b = 0x14;
                pc = 0x4581;
            }
            0x4581 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4581;
                    continue;
                }
                pc = 0x4587;
            }
            0x4587 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4588`: reads `$C8DB`, `$C906`, `$C934`; writes `$C822`, `$C823`, `$C8DB`, `$C8EC`, `$C906`; dispatches through `rst $00` jump tables of 23 entries; calls home routines `$00:$1577`; calls `$12:$40E5`, `$12:$411A`, `$12:$441F`, `$12:$45BA`, `$12:$460B`, `$12:$4621`, `$12:$4643`, `$12:$4682` ...; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4588(h: &mut Home) {
    let mut pc: u16 = 0x4588;
    loop {
        match pc {
            0x4588 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x458C);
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
            0x48AB => {
                h.a = h.rd(0xC8DB);
                h.and(0x80);
                h.b = h.a;
                h.a = h.rd(0xC934);
                h.or(h.b);
                h.wr(0xC8DB, h.a);
                h.set_de(0x2E10);
                h.set_hl(0x8800);
                h.call_out(0x1577);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x44;
                h.wr(0xC823, h.a);
                h.set_hl(0x9600);
                h.set_de(0x0501);
                b12_411a(h);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                b12_4682(h);
                b12_4643(h);
                h.set_hl(0x5605);
                h.call_out(0x0010);
                b12_4621(h);
                b12_47d7(h);
                b12_40e5(h);
                h.set_hl(0x0005);
                b12_441f(h);
                h.a = 0x05;
                h.wr(0xC906, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
                return;
            }
            0x45BA => {
                b12_45ba(h);
                return;
            }
            0x460B => {
                b12_460b(h);
                return;
            }
            0x4748 => {
                b12_4748(h);
                return;
            }
            0x47B7 => {
                b12_47b7(h);
                return;
            }
            0x47C2 => {
                b12_47c2(h);
                return;
            }
            0x47EA => {
                b12_47ea(h);
                return;
            }
            0x4841 => {
                b12_4841(h);
                return;
            }
            0x4864 => {
                b12_4864(h);
                return;
            }
            0x4888 => {
                b12_4888(h);
                return;
            }
            0x490A => {
                b12_490a(h);
                return;
            }
            0x491A => {
                b12_491a(h);
                return;
            }
            0x4942 => {
                b12_4942(h);
                return;
            }
            0x4993 => {
                b12_4993(h);
                return;
            }
            0x49A4 => {
                b12_49a4(h);
                return;
            }
            0x4A19 => {
                b12_4a19(h);
                return;
            }
            0x4A8F => {
                b12_4a8f(h);
                return;
            }
            0x4A9A => {
                b12_4a9a(h);
                return;
            }
            0x4AC2 => {
                b12_4ac2(h);
                return;
            }
            0x4B1E => {
                b12_4b1e(h);
                return;
            }
            0x4B6B => {
                b12_4b6b(h);
                return;
            }
            0x4B8F => {
                b12_4b8f(h);
                return;
            }
            0x4BBA => {
                b12_4bba(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$45BA`: reads `$CA8D`; writes `$C822`, `$C823`, `$C8DD`, `$C905`, `$C906`; calls home routines `$00:$0AD9`; calls `$12:$411A`, `$12:$441F`, `$12:$4CB7`; hands off to `$0AD9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_45ba(h: &mut Home) {
    let mut pc: u16 = 0x45BA;
    loop {
        match pc {
            0x45BA => {
                h.a = h.rd(0xCA8D);
                h.cp(0x00);
                if h.zero {
                    pc = 0x45EC;
                    continue;
                }
                pc = 0x45C1;
            }
            0x45C1 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x45E1;
                    continue;
                }
                pc = 0x45C5;
            }
            0x45C5 => {
                h.set_hl(0x0004);
                b12_441f(h);
                b12_4cb7(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x45D7;
                    continue;
                }
                pc = 0x45D1;
            }
            0x45D1 => {
                h.a = 0x07;
                h.wr(0xC906, h.a);
                return;
            }
            0x45D7 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                h.a = 0x0A;
                h.wr(0xC906, h.a);
                return;
            }
            0x45E1 => {
                h.set_hl(0x0003);
                b12_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x45EC => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x06E1);
                h.call_out(0x0AD9);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$460B`: reads `$C825`; calls `$12:$40E5`, `$12:$4621`, `$12:$4643`, `$12:$4682`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_460b(h: &mut Home) {
    let mut pc: u16 = 0x460B;
    loop {
        match pc {
            0x460B => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4610;
            }
            0x4610 => {
                b12_4682(h);
                b12_4643(h);
                b12_4621(h);
                b12_40e5(h);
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

/// `$12:$4621`: reads `$C8DB`; calls `$12:$40B4`, `$12:$41EF`, `$12:$4323`, `$12:$43E2`, `$12:$44CB`, `$12:$46FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4621(h: &mut Home) {
    b12_41ef(h);
    b12_44cb(h);
    h.set_de(0x71AA);
    b12_40b4(h);
    h.set_de(0x759A);
    b12_40b4(h);
    b12_46fd(h);
    b12_4323(h);
    h.set_de(0x47AF);
    h.a = h.rd(0xC8DB);
    b12_43e2(h);
}

/// `$12:$4643`: calls `$12:$465C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4643(h: &mut Home) {
    h.set_hl(0x8800);
    h.a = 0x01;
    b12_465c(h);
    h.set_hl(0x8840);
    h.a = 0x02;
    b12_465c(h);
    h.set_hl(0x8880);
    h.a = 0x03;
    b12_465c(h);
}

/// `$12:$465C`: reads `$CA8D`; calls home routines `$00:$1AB9`, `$00:$2229`; calls `$12:$4153`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_465c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x465C;
    loop {
        match pc {
            0x465C => {
                h.b = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x4672;
                    continue;
                }
                pc = 0x4663;
            }
            0x4663 => {
                h.b = 0x20;
                pc = 0x4665;
            }
            0x4665 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4665;
                    continue;
                }
                pc = 0x4671;
            }
            0x4671 => {
                return;
            }
            0x4672 => {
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
                b12_4153(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4682` (also entered at `$12:$4691`): reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8DB`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$223B`; calls `$12:$4153`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4682(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xC8DB);
    h.and(0x7F);
    h.set_hl(0xCA8E);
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
    h.set_hl(0x9650);
    b12_4153(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCACC);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.set_hl(0x9690);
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

/// `$12:$4691`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$223B`; calls `$12:$4153`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4691(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0xCAC2);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x9650);
    b12_4153(h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCACC);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.set_hl(0x9690);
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

/// `$12:$46FD` (also entered at `$12:$470C`): reads `$C8DB`; calls home routines `$00:$223B`; calls `$12:$4058`, `$12:$601B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_46fd(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x46FD;
    loop {
        match pc {
            0x46FD => {
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.set_hl(0xCA8E);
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
                h.set_hl(0x016A);
                b12_4058(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                b12_601b(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x473E;
                    continue;
                }
                pc = 0x4734;
            }
            0x4734 => {
                h.set_hl(0x0172);
                b12_4058(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                return;
            }
            0x473E => {
                h.set_hl(0x0172);
                b12_4058(h);
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$470C`: calls home routines `$00:$223B`; calls `$12:$4058`, `$12:$601B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_470c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x470C;
    loop {
        match pc {
            0x470C => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x016A);
                b12_4058(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                b12_601b(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x473E;
                    continue;
                }
                pc = 0x4734;
            }
            0x4734 => {
                h.set_hl(0x0172);
                b12_4058(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                return;
            }
            0x473E => {
                h.set_hl(0x0172);
                b12_4058(h);
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4748`: reads `$C825`, `$C846`, `$CA8D`; writes `$C822`, `$C823`, `$C8DC`, `$C905`; calls home routines `$00:$1B2C`; calls `$12:$40B4`, `$12:$40E5`, `$12:$411A`, `$12:$42CA`, `$12:$441F`, `$12:$4682`, `$12:$46FD`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4748(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4748;
    loop {
        match pc {
            0x4748 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x474D;
            }
            0x474D => {
                h.set_de(0x47AF);
                h.set_hl(0xC8DB);
                h.a = h.rd(0xCA8D);
                h.b = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b12_42ca(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DB);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4772;
                    continue;
                }
                pc = 0x4763;
            }
            0x4763 => {
                b12_4682(h);
                h.set_de(0x759A);
                b12_40b4(h);
                b12_46fd(h);
                b12_40e5(h);
                pc = 0x4772;
            }
            0x4772 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4799;
                    continue;
                }
                pc = 0x4779;
            }
            0x4779 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x47AE;
                continue;
            }
            0x4799 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x47AE;
                    continue;
                }
                pc = 0x47A1;
            }
            0x47A1 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x47AE;
            }
            0x47AE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$47B7`: calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_47b7(h: &mut Home) {
    h.set_hl(0x0005);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$47C2`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$47D7`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_47c2(h: &mut Home) {
    let mut pc: u16 = 0x47C2;
    loop {
        match pc {
            0x47C2 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x47C7;
            }
            0x47C7 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b12_47d7(h);
                b12_40e5(h);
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

/// `$12:$47D7`: reads `$C8DC`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_47d7(h: &mut Home) {
    h.set_de(0x7B42);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x483B);
    h.a = h.rd(0xC8DC);
    b12_43e2(h);
}

/// `$12:$47EA`: reads `$C846`, `$C8DC`; writes `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$42CA`, `$12:$441F`, `$12:$4621`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_47ea(h: &mut Home) {
    let mut pc: u16 = 0x47EA;
    loop {
        match pc {
            0x47EA => {
                h.set_de(0x483B);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4813;
                    continue;
                }
                pc = 0x47FC;
            }
            0x47FC => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                b12_4621(h);
                b12_40e5(h);
                h.set_hl(0x0003);
                b12_441f(h);
                h.a = 0x02;
                h.wr(0xC906, h.a);
                pc = 0x483A;
                continue;
            }
            0x4813 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x483A;
                    continue;
                }
                pc = 0x481B;
            }
            0x481B => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4836;
                    continue;
                }
                pc = 0x4827;
            }
            0x4827 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x08;
                h.wr(0xC906, h.a);
                pc = 0x483A;
                continue;
            }
            0x4836 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x483A;
            }
            0x483A => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4841`: reads `$C8DB`; calls `$12:$441F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4841(h: &mut Home) {
    h.a = h.rd(0xC8DB);
    h.and(0x7F);
    h.set_hl(0xCA8E);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), 0xFF);
    h.set_hl(0x0105);
    h.call_out(0x0010);
    h.set_hl(0x0103);
    h.call_out(0x0010);
    h.set_hl(0x0006);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$4864`: reads `$C825`; writes `$C822`, `$C823`, `$C905`; calls `$12:$411A`, `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4864(h: &mut Home) {
    let mut pc: u16 = 0x4864;
    loop {
        match pc {
            0x4864 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4869;
            }
            0x4869 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4888`: reads `$C8DB`, `$CA8D`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4888(h: &mut Home) {
    h.set_hl(0xCA8E);
    h.a = h.l;
    h.wr(0xC930, h.a);
    h.a = h.h;
    h.wr(0xC931, h.a);
    h.a = h.rd(0xC8DB);
    h.and(0x7F);
    h.wr(0xC932, h.a);
    h.a = h.rd(0xCA8D);
    h.wr(0xC933, h.a);
    h.set_hl(0x0702);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$12:$490A`: reads `$C825`; calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_490a(h: &mut Home) {
    let mut pc: u16 = 0x490A;
    loop {
        match pc {
            0x490A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x490F;
            }
            0x490F => {
                h.set_hl(0x0007);
                b12_441f(h);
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

/// `$12:$491A`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$492F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_491a(h: &mut Home) {
    let mut pc: u16 = 0x491A;
    loop {
        match pc {
            0x491A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x491F;
            }
            0x491F => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b12_492f(h);
                b12_40e5(h);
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

/// `$12:$492F`: reads `$C8DD`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_492f(h: &mut Home) {
    h.set_de(0x6F54);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x498D);
    h.a = h.rd(0xC8DD);
    b12_43e2(h);
}

/// `$12:$4942`: reads `$C846`, `$C8DD`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$1B2C`; calls `$12:$411A`, `$12:$42CA`, `$12:$441F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4942(h: &mut Home) {
    let mut pc: u16 = 0x4942;
    loop {
        match pc {
            0x4942 => {
                h.set_de(0x498D);
                h.set_hl(0xC8DD);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4974;
                    continue;
                }
                pc = 0x4954;
            }
            0x4954 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x498C;
                continue;
            }
            0x4974 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x498C;
                    continue;
                }
                pc = 0x497C;
            }
            0x497C => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DD);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4954;
                    continue;
                }
                pc = 0x4988;
            }
            0x4988 => {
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

/// `$12:$4993`: calls `$12:$441F`, `$12:$4CB7`, `$12:$4CE5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4993(h: &mut Home) {
    b12_4cb7(h);
    b12_4ce5(h);
    h.set_hl(0x0008);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$49A4`: reads `$C825`; calls `$12:$40E5`, `$12:$49BA`, `$12:$49E5`, `$12:$4D5D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_49a4(h: &mut Home) {
    let mut pc: u16 = 0x49A4;
    loop {
        match pc {
            0x49A4 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x49A9;
            }
            0x49A9 => {
                b12_49e5(h);
                b12_4d5d(h);
                b12_49ba(h);
                b12_40e5(h);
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

/// `$12:$49BA`: reads `$C8E9`; calls `$12:$40B4`, `$12:$41EF`, `$12:$4323`, `$12:$43C0`, `$12:$44CB`, `$12:$492F`, `$12:$49FF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_49ba(h: &mut Home) {
    b12_41ef(h);
    b12_44cb(h);
    h.set_de(0x759A);
    b12_40b4(h);
    b12_49ff(h);
    h.set_de(0x71F4);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x4E26);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b12_43c0(h);
    b12_492f(h);
}

/// `$12:$49E5`: reads `$C8E2`, `$C8E3`; calls `$12:$4691`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_49e5(h: &mut Home) {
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
    b12_4691(h);
}

/// `$12:$49FF`: reads `$C8E2`, `$C8E3`; calls `$12:$470C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_49ff(h: &mut Home) {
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
    b12_470c(h);
}

/// `$12:$4A19`: reads `$C825`, `$C846`, `$C8E9`; writes `$C8DC`, `$C906`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$41EF`, `$12:$4241`, `$12:$441F`, `$12:$44CB`, `$12:$492F`, `$12:$49E5`, `$12:$49FF` ...; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4a19(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4A19;
    loop {
        match pc {
            0x4A19 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4A1E;
            }
            0x4A1E => {
                h.set_de(0x4E26);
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
                b12_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E2);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4A42;
                    continue;
                }
                pc = 0x4A39;
            }
            0x4A39 => {
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x4A42;
            }
            0x4A42 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4A55;
                    continue;
                }
                pc = 0x4A49;
            }
            0x4A49 => {
                b12_4d5d(h);
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x4A55;
            }
            0x4A55 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4A79;
                    continue;
                }
                pc = 0x4A5C;
            }
            0x4A5C => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                b12_41ef(h);
                b12_44cb(h);
                b12_492f(h);
                b12_40e5(h);
                h.set_hl(0x0007);
                b12_441f(h);
                h.a = 0x0C;
                h.wr(0xC906, h.a);
                pc = 0x4A8E;
                continue;
            }
            0x4A79 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4A8E;
                    continue;
                }
                pc = 0x4A81;
            }
            0x4A81 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                pc = 0x4A8E;
            }
            0x4A8E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4A8F`: calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4a8f(h: &mut Home) {
    h.set_hl(0x0009);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$4A9A`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$4AAF`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4a9a(h: &mut Home) {
    let mut pc: u16 = 0x4A9A;
    loop {
        match pc {
            0x4A9A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4A9F;
            }
            0x4A9F => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b12_4aaf(h);
                b12_40e5(h);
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

/// `$12:$4AAF`: reads `$C8DC`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4aaf(h: &mut Home) {
    h.set_de(0x7B42);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x4B18);
    h.a = h.rd(0xC8DC);
    b12_43e2(h);
}

/// `$12:$4AC2`: reads `$C846`, `$C8DC`; writes `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$42CA`, `$12:$441F`, `$12:$49BA`, `$12:$49E5`, `$12:$4D5D`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4ac2(h: &mut Home) {
    let mut pc: u16 = 0x4AC2;
    loop {
        match pc {
            0x4AC2 => {
                h.set_de(0x4B18);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4AF1;
                    continue;
                }
                pc = 0x4AD4;
            }
            0x4AD4 => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                b12_49e5(h);
                b12_4d5d(h);
                b12_49ba(h);
                b12_40e5(h);
                h.set_hl(0x0008);
                b12_441f(h);
                h.a = 0x0F;
                h.wr(0xC906, h.a);
                pc = 0x4B17;
                continue;
            }
            0x4AF1 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4B17;
                    continue;
                }
                pc = 0x4AF9;
            }
            0x4AF9 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4B13;
                    continue;
                }
                pc = 0x4B05;
            }
            0x4B05 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x15;
                h.wr(0xC906, h.a);
                pc = 0x4B17;
                continue;
            }
            0x4B13 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4B17;
            }
            0x4B17 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4B1E`: reads `$C8E2`, `$C8E3`, `$CA8E`; writes `$CA8E`; calls home routines `$00:$0C80`, `$00:$223B`; calls `$12:$441F`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4b1e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xCA8E);
    h.set_hl(0xCAC2);
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0xC180);
    h.call_out(0x0C80);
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
    h.set_hl(0xC190);
    h.call_out(0x0C80);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.wr(0xCA8E, h.a);
    h.set_hl(0x0105);
    h.call_out(0x0010);
    h.set_hl(0x0103);
    h.call_out(0x0010);
    h.set_hl(0x000A);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$4B6B`: reads `$C825`; writes `$C822`, `$C823`, `$C905`; calls `$12:$411A`, `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4b6b(h: &mut Home) {
    let mut pc: u16 = 0x4B6B;
    loop {
        match pc {
            0x4B6B => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4B70;
            }
            0x4B70 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4B8F`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4b8f(h: &mut Home) {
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

/// `$12:$4BBA`: reads `$C8E2`, `$C934`; writes `$C822`, `$C823`, `$C8E2`, `$C8E3`, `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$12:$40E5`, `$12:$411A`, `$12:$441F`, `$12:$49BA`, `$12:$49E5`, `$12:$4AAF`, `$12:$4CB7`, `$12:$4CE5` ...; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4bba(h: &mut Home) {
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
    h.set_de(0x2E10);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x44;
    h.wr(0xC823, h.a);
    h.set_hl(0x9600);
    h.set_de(0x0501);
    b12_411a(h);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x33;
    h.wr(0xC823, h.a);
    h.set_hl(0x8AA0);
    h.set_de(0x0601);
    b12_411a(h);
    b12_4cb7(h);
    b12_4ce5(h);
    b12_4d5d(h);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    b12_49e5(h);
    b12_49ba(h);
    b12_4aaf(h);
    b12_40e5(h);
    h.set_hl(0x0009);
    b12_441f(h);
    h.a = 0x12;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$12:$4C2B`: reads `$C906`; dispatches through `rst $00` jump tables of 31 entries; calls `$12:$4C6D`, `$12:$4D1F`, `$12:$4DB1`, `$12:$4E32`, `$12:$4E3D`, `$12:$4E65`, `$12:$4EBC`, `$12:$4F1B` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4c2b(h: &mut Home) {
    let mut pc: u16 = 0x4C2B;
    loop {
        match pc {
            0x4C2B => {
                h.a = h.rd(0xC906);
                h.set_hl(0x4C2F);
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
            0x4C6D => {
                b12_4c6d(h);
                return;
            }
            0x4D1F => {
                b12_4d1f(h);
                return;
            }
            0x4DB1 => {
                b12_4db1(h);
                return;
            }
            0x4E32 => {
                b12_4e32(h);
                return;
            }
            0x4E3D => {
                b12_4e3d(h);
                return;
            }
            0x4E65 => {
                b12_4e65(h);
                return;
            }
            0x4EBC => {
                b12_4ebc(h);
                return;
            }
            0x4F1B => {
                b12_4f1b(h);
                return;
            }
            0x4F3F => {
                b12_4f3f(h);
                return;
            }
            0x4F6A => {
                b12_4f6a(h);
                return;
            }
            0x4FD5 => {
                b12_4fd5(h);
                return;
            }
            0x4FE5 => {
                b12_4fe5(h);
                return;
            }
            0x500D => {
                b12_500d(h);
                return;
            }
            0x505F => {
                b12_505f(h);
                return;
            }
            0x506D => {
                b12_506d(h);
                return;
            }
            0x50AE => {
                b12_50ae(h);
                return;
            }
            0x5120 => {
                b12_5120(h);
                return;
            }
            0x512B => {
                b12_512b(h);
                return;
            }
            0x5153 => {
                b12_5153(h);
                return;
            }
            0x51AB => {
                b12_51ab(h);
                return;
            }
            0x5210 => {
                b12_5210(h);
                return;
            }
            0x5234 => {
                b12_5234(h);
                return;
            }
            0x525F => {
                b12_525f(h);
                return;
            }
            0x52CD => {
                b12_52cd(h);
                return;
            }
            0x52D8 => {
                b12_52d8(h);
                return;
            }
            0x5339 => {
                b12_5339(h);
                return;
            }
            0x53A1 => {
                b12_53a1(h);
                return;
            }
            0x53AC => {
                b12_53ac(h);
                return;
            }
            0x53D4 => {
                b12_53d4(h);
                return;
            }
            0x542D => {
                b12_542d(h);
                return;
            }
            0x5450 => {
                b12_5450(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4C6D`: reads `$CA8D`; writes `$C822`, `$C823`, `$C8DD`, `$C906`; calls `$12:$411A`, `$12:$441F`, `$12:$4CB7`, `$12:$4CE5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4c6d(h: &mut Home) {
    let mut pc: u16 = 0x4C6D;
    loop {
        match pc {
            0x4C6D => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                b12_4cb7(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4C92;
                    continue;
                }
                pc = 0x4C86;
            }
            0x4C86 => {
                h.set_hl(0x000C);
                b12_441f(h);
                h.a = 0x07;
                h.wr(0xC906, h.a);
                return;
            }
            0x4C92 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x03);
                if !h.zero {
                    pc = 0x4CA9;
                    continue;
                }
                pc = 0x4C99;
            }
            0x4C99 => {
                h.set_hl(0x000D);
                b12_441f(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                h.a = 0x0A;
                h.wr(0xC906, h.a);
                return;
            }
            0x4CA9 => {
                b12_4ce5(h);
                h.set_hl(0x000B);
                b12_441f(h);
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

/// `$12:$4CB7`: writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4cb7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4CB7;
    loop {
        match pc {
            0x4CB7 => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4CBE;
            }
            0x4CBE => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4CD4;
                    continue;
                }
                pc = 0x4CC3;
            }
            0x4CC3 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x4CD4;
                    continue;
                }
                pc = 0x4CC7;
            }
            0x4CC7 => {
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
                    pc = 0x4CD4;
                    continue;
                }
                pc = 0x4CD3;
            }
            0x4CD3 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x4CD4;
            }
            0x4CD4 => {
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
                    pc = 0x4CBE;
                    continue;
                }
                pc = 0x4CE0;
            }
            0x4CE0 => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4CE5`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4ce5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4CE5;
    loop {
        match pc {
            0x4CE5 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4CFA;
            }
            0x4CFA => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4D11;
                    continue;
                }
                pc = 0x4CFF;
            }
            0x4CFF => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x4D11;
                    continue;
                }
                pc = 0x4D03;
            }
            0x4D03 => {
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
                    pc = 0x4D11;
                    continue;
                }
                pc = 0x4D0F;
            }
            0x4D0F => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4D11;
            }
            0x4D11 => {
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
                    pc = 0x4CFA;
                    continue;
                }
                pc = 0x4D1E;
            }
            0x4D1E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4D1F`: reads `$C825`; calls `$12:$49E5`, `$12:$4D32`, `$12:$4D5D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4d1f(h: &mut Home) {
    let mut pc: u16 = 0x4D1F;
    loop {
        match pc {
            0x4D1F => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4D24;
            }
            0x4D24 => {
                b12_49e5(h);
                b12_4d5d(h);
                b12_4d32(h);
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

/// `$12:$4D32`: reads `$C8E9`; calls `$12:$40B4`, `$12:$40E5`, `$12:$41EF`, `$12:$4323`, `$12:$43C0`, `$12:$44CB`, `$12:$49FF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4d32(h: &mut Home) {
    b12_41ef(h);
    b12_44cb(h);
    h.set_de(0x759A);
    b12_40b4(h);
    b12_49ff(h);
    h.set_de(0x71F4);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x4E26);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b12_43c0(h);
    b12_40e5(h);
}

/// `$12:$4D5D` (also entered at `$12:$4D77`): reads `$C8E3`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$12:$4153`, `$12:$4D77`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4d5d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D5D;
    loop {
        match pc {
            0x4D5D => {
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
                b12_4d77(h);
                b12_4d77(h);
                b12_4d77(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4D97;
                    continue;
                }
                pc = 0x4D7E;
            }
            0x4D7E => {
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b12_4153(h);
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
            0x4D97 => {
                h.b = 0x20;
                pc = 0x4D99;
            }
            0x4D99 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4D99;
                    continue;
                }
                pc = 0x4DA5;
            }
            0x4DA5 => {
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

/// `$12:$4D77`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$12:$4153`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4d77(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D77;
    loop {
        match pc {
            0x4D77 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4D97;
                    continue;
                }
                pc = 0x4D7E;
            }
            0x4D7E => {
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b12_4153(h);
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
            0x4D97 => {
                h.b = 0x20;
                pc = 0x4D99;
            }
            0x4D99 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4D99;
                    continue;
                }
                pc = 0x4DA5;
            }
            0x4DA5 => {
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

/// `$12:$4DB1`: reads `$C825`, `$C846`, `$C8E9`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$411A`, `$12:$4241`, `$12:$441F`, `$12:$49E5`, `$12:$49FF`, `$12:$4D5D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4db1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4DB1;
    loop {
        match pc {
            0x4DB1 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4DB6;
            }
            0x4DB6 => {
                h.set_de(0x4E26);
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
                b12_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E2);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4DDA;
                    continue;
                }
                pc = 0x4DD1;
            }
            0x4DD1 => {
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x4DDA;
            }
            0x4DDA => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4DED;
                    continue;
                }
                pc = 0x4DE1;
            }
            0x4DE1 => {
                b12_4d5d(h);
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x4DED;
            }
            0x4DED => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4E14;
                    continue;
                }
                pc = 0x4DF4;
            }
            0x4DF4 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x4E25;
                continue;
            }
            0x4E14 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4E25;
                    continue;
                }
                pc = 0x4E1C;
            }
            0x4E1C => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4E25;
            }
            0x4E25 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4E32`: calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4e32(h: &mut Home) {
    h.set_hl(0x000E);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$4E3D`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$4E52`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4e3d(h: &mut Home) {
    let mut pc: u16 = 0x4E3D;
    loop {
        match pc {
            0x4E3D => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4E42;
            }
            0x4E42 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b12_4e52(h);
                b12_40e5(h);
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

/// `$12:$4E52`: reads `$C8DC`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4e52(h: &mut Home) {
    h.set_de(0x7B42);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x4EB6);
    h.a = h.rd(0xC8DC);
    b12_43e2(h);
}

/// `$12:$4E65`: reads `$C846`, `$C8DC`; writes `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$42CA`, `$12:$441F`, `$12:$4D32`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4e65(h: &mut Home) {
    let mut pc: u16 = 0x4E65;
    loop {
        match pc {
            0x4E65 => {
                h.set_de(0x4EB6);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4E8E;
                    continue;
                }
                pc = 0x4E77;
            }
            0x4E77 => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                b12_4d32(h);
                b12_40e5(h);
                h.set_hl(0x000B);
                b12_441f(h);
                h.a = 0x02;
                h.wr(0xC906, h.a);
                pc = 0x4EB5;
                continue;
            }
            0x4E8E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4EB5;
                    continue;
                }
                pc = 0x4E96;
            }
            0x4E96 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4EB1;
                    continue;
                }
                pc = 0x4EA2;
            }
            0x4EA2 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x08;
                h.wr(0xC906, h.a);
                pc = 0x4EB5;
                continue;
            }
            0x4EB1 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4EB5;
            }
            0x4EB5 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4EBC`: reads `$C8E2`, `$C8E3`, `$CA8D`; writes `$CA8D`, `$CA8E`, `$CA8F`, `$CA90`, `$CAC1`; calls home routines `$00:$26A0`; calls `$12:$441F`; hands off to `$26A0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4ebc(h: &mut Home) {
    let mut pc: u16 = 0x4EBC;
    loop {
        match pc {
            0x4EBC => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4EEF;
                    continue;
                }
                pc = 0x4EC2;
            }
            0x4EC2 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xCA8E, h.a);
                h.a = 0x02;
                h.wr(0xCAC1, h.a);
                h.a = 0xFF;
                h.wr(0xCA8F, h.a);
                h.a = 0xFF;
                h.wr(0xCA90, h.a);
                h.a = 0x01;
                h.wr(0xCA8D, h.a);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.set_bc(0x0007);
                h.call_out(0x26A0);
                h.set_hl(0x000F);
                b12_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4EEF => {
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
                h.wr(0xCA90, h.a);
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.set_hl(0x000F);
                b12_441f(h);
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

/// `$12:$4F1B`: reads `$C825`; writes `$C822`, `$C823`, `$C905`; calls `$12:$411A`, `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4f1b(h: &mut Home) {
    let mut pc: u16 = 0x4F1B;
    loop {
        match pc {
            0x4F1B => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4F20;
            }
            0x4F20 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$4F3F`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4f3f(h: &mut Home) {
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

/// `$12:$4F6A`: reads `$C8E2`, `$C934`; writes `$C822`, `$C823`, `$C8E2`, `$C8E3`, `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$12:$40E5`, `$12:$411A`, `$12:$441F`, `$12:$49E5`, `$12:$4D32`, `$12:$4D5D`, `$12:$4E52`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4f6a(h: &mut Home) {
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
    h.set_de(0x2E10);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x44;
    h.wr(0xC823, h.a);
    h.set_hl(0x9600);
    h.set_de(0x0501);
    b12_411a(h);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x33;
    h.wr(0xC823, h.a);
    h.set_hl(0x8AA0);
    h.set_de(0x0601);
    b12_411a(h);
    b12_49e5(h);
    b12_4d5d(h);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    b12_4d32(h);
    b12_4e52(h);
    b12_40e5(h);
    h.set_hl(0x000E);
    b12_441f(h);
    h.a = 0x05;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$12:$4FD5`: reads `$C825`; calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4fd5(h: &mut Home) {
    let mut pc: u16 = 0x4FD5;
    loop {
        match pc {
            0x4FD5 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4FDA;
            }
            0x4FDA => {
                h.set_hl(0x0010);
                b12_441f(h);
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

/// `$12:$4FE5`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$4FFA`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4fe5(h: &mut Home) {
    let mut pc: u16 = 0x4FE5;
    loop {
        match pc {
            0x4FE5 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4FEA;
            }
            0x4FEA => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b12_4ffa(h);
                b12_40e5(h);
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

/// `$12:$4FFA`: reads `$C8DD`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_4ffa(h: &mut Home) {
    h.set_de(0x6F54);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x5059);
    h.a = h.rd(0xC8DD);
    b12_43e2(h);
}

/// `$12:$500D`: reads `$C846`, `$C8DD`; writes `$C822`, `$C823`, `$C905`, `$C906`; calls home routines `$00:$1B2C`; calls `$12:$411A`, `$12:$42CA`, `$12:$441F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_500d(h: &mut Home) {
    let mut pc: u16 = 0x500D;
    loop {
        match pc {
            0x500D => {
                h.set_de(0x5059);
                h.set_hl(0xC8DD);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x503F;
                    continue;
                }
                pc = 0x501F;
            }
            0x501F => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x5058;
                continue;
            }
            0x503F => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5058;
                    continue;
                }
                pc = 0x5047;
            }
            0x5047 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DD);
                h.cp(0x81);
                if h.zero {
                    pc = 0x501F;
                    continue;
                }
                pc = 0x5053;
            }
            0x5053 => {
                h.a = 0x17;
                h.wr(0xC906, h.a);
                pc = 0x5058;
            }
            0x5058 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$505F`: calls `$12:$441F`, `$12:$4CE5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_505f(h: &mut Home) {
    b12_4ce5(h);
    h.set_hl(0x0013);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$506D`: reads `$C825`; calls `$12:$40E5`, `$12:$49E5`, `$12:$4D5D`, `$12:$5083`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_506d(h: &mut Home) {
    let mut pc: u16 = 0x506D;
    loop {
        match pc {
            0x506D => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5072;
            }
            0x5072 => {
                b12_49e5(h);
                b12_4d5d(h);
                b12_5083(h);
                b12_40e5(h);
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

/// `$12:$5083`: reads `$C8E9`; calls `$12:$40B4`, `$12:$41EF`, `$12:$4323`, `$12:$43C0`, `$12:$44CB`, `$12:$49FF`, `$12:$4FFA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5083(h: &mut Home) {
    b12_41ef(h);
    b12_44cb(h);
    h.set_de(0x759A);
    b12_40b4(h);
    b12_49ff(h);
    h.set_de(0x71F4);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x4E26);
    h.b = 0x04;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b12_43c0(h);
    b12_4ffa(h);
}

/// `$12:$50AE`: reads `$C825`, `$C846`, `$C8E9`; writes `$C8DC`, `$C906`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$4241`, `$12:$441F`, `$12:$4643`, `$12:$49E5`, `$12:$49FF`, `$12:$4D5D`, `$12:$52EE` ...; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_50ae(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x50AE;
    loop {
        match pc {
            0x50AE => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x50B3;
            }
            0x50B3 => {
                h.set_de(0x4E26);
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
                b12_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E2);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x50D7;
                    continue;
                }
                pc = 0x50CE;
            }
            0x50CE => {
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x50D7;
            }
            0x50D7 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x50EA;
                    continue;
                }
                pc = 0x50DE;
            }
            0x50DE => {
                b12_4d5d(h);
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x50EA;
            }
            0x50EA => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x510A;
                    continue;
                }
                pc = 0x50F1;
            }
            0x50F1 => {
                b12_5313(h);
                b12_4643(h);
                b12_52ee(h);
                h.set_hl(0x0011);
                b12_441f(h);
                b12_40e5(h);
                h.a = 0x19;
                h.wr(0xC906, h.a);
                pc = 0x511F;
                continue;
            }
            0x510A => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x511F;
                    continue;
                }
                pc = 0x5112;
            }
            0x5112 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                pc = 0x511F;
            }
            0x511F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5120`: calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5120(h: &mut Home) {
    h.set_hl(0x0014);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$512B`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$5140`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_512b(h: &mut Home) {
    let mut pc: u16 = 0x512B;
    loop {
        match pc {
            0x512B => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5130;
            }
            0x5130 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b12_5140(h);
                b12_40e5(h);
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

/// `$12:$5140`: reads `$C8DC`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5140(h: &mut Home) {
    h.set_de(0x7B42);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x51A5);
    h.a = h.rd(0xC8DC);
    b12_43e2(h);
}

/// `$12:$5153`: reads `$C846`, `$C8DC`; writes `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$42CA`, `$12:$441F`, `$12:$49E5`, `$12:$4D5D`, `$12:$5083`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5153(h: &mut Home) {
    let mut pc: u16 = 0x5153;
    loop {
        match pc {
            0x5153 => {
                h.set_de(0x51A5);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x517E;
                    continue;
                }
                pc = 0x5165;
            }
            0x5165 => {
                b12_49e5(h);
                b12_4d5d(h);
                b12_5083(h);
                h.set_hl(0x0013);
                b12_441f(h);
                b12_40e5(h);
                h.a = 0x0F;
                h.wr(0xC906, h.a);
                pc = 0x51A4;
                continue;
            }
            0x517E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x51A4;
                    continue;
                }
                pc = 0x5186;
            }
            0x5186 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x51A0;
                    continue;
                }
                pc = 0x5192;
            }
            0x5192 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x15;
                h.wr(0xC906, h.a);
                pc = 0x51A4;
                continue;
            }
            0x51A0 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x51A4;
            }
            0x51A4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$51AB`: reads `$C8DE`, `$C8E2`, `$C8E3`; calls home routines `$00:$0C80`, `$00:$223B`; calls `$12:$441F`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_51ab(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xC8DE);
    h.and(0x7F);
    h.set_hl(0xCA8E);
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
    h.set_hl(0xC190);
    h.call_out(0x0C80);
    h.a = h.rd(0xC8DE);
    h.and(0x7F);
    h.set_hl(0xCA8E);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.wr(h.hl(), h.a);
    h.set_hl(0x0105);
    h.call_out(0x0010);
    h.set_hl(0x0103);
    h.call_out(0x0010);
    h.set_hl(0x0015);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$5210`: reads `$C825`; writes `$C822`, `$C823`, `$C905`; calls `$12:$411A`, `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5210(h: &mut Home) {
    let mut pc: u16 = 0x5210;
    loop {
        match pc {
            0x5210 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5215;
            }
            0x5215 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5234`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5234(h: &mut Home) {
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

/// `$12:$525F`: reads `$C8E2`, `$C934`; writes `$C822`, `$C823`, `$C8E2`, `$C8E3`, `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$12:$40E5`, `$12:$411A`, `$12:$441F`, `$12:$49E5`, `$12:$4CE5`, `$12:$4D5D`, `$12:$5083`, `$12:$5140`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_525f(h: &mut Home) {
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
    h.set_de(0x2E10);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x44;
    h.wr(0xC823, h.a);
    h.set_hl(0x9600);
    h.set_de(0x0501);
    b12_411a(h);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x33;
    h.wr(0xC823, h.a);
    h.set_hl(0x8AA0);
    h.set_de(0x0601);
    b12_411a(h);
    b12_4ce5(h);
    b12_49e5(h);
    b12_4d5d(h);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    b12_5083(h);
    b12_5140(h);
    b12_40e5(h);
    h.set_hl(0x0014);
    b12_441f(h);
    h.a = 0x12;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$12:$52CD`: calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_52cd(h: &mut Home) {
    h.set_hl(0x0011);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$52D8`: reads `$C825`; calls `$12:$40E5`, `$12:$4643`, `$12:$52EE`, `$12:$5313`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_52d8(h: &mut Home) {
    let mut pc: u16 = 0x52D8;
    loop {
        match pc {
            0x52D8 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x52DD;
            }
            0x52DD => {
                b12_5313(h);
                b12_4643(h);
                b12_52ee(h);
                b12_40e5(h);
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

/// `$12:$52EE`: reads `$C8DE`; calls `$12:$40B4`, `$12:$41EF`, `$12:$4323`, `$12:$43E2`, `$12:$44CB`, `$12:$4FFA`, `$12:$5326`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_52ee(h: &mut Home) {
    b12_41ef(h);
    b12_44cb(h);
    h.set_de(0x71AA);
    b12_40b4(h);
    h.set_de(0x759A);
    b12_40b4(h);
    b12_5326(h);
    b12_4323(h);
    h.set_de(0x5399);
    h.a = h.rd(0xC8DE);
    b12_43e2(h);
    b12_4ffa(h);
}

/// `$12:$5313`: reads `$C8DE`; calls `$12:$4691`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5313(h: &mut Home) {
    h.a = h.rd(0xC8DE);
    h.and(0x7F);
    h.set_hl(0xCA8E);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    b12_4691(h);
}

/// `$12:$5326`: reads `$C8DE`; calls `$12:$470C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5326(h: &mut Home) {
    h.a = h.rd(0xC8DE);
    h.and(0x7F);
    h.set_hl(0xCA8E);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    b12_470c(h);
}

/// `$12:$5339`: reads `$C825`, `$C846`, `$CA8D`; writes `$C8DC`, `$C906`; calls home routines `$00:$1B2C`; calls `$12:$40B4`, `$12:$40E5`, `$12:$41EF`, `$12:$42CA`, `$12:$441F`, `$12:$44CB`, `$12:$4FFA`, `$12:$5313` ...; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5339(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5339;
    loop {
        match pc {
            0x5339 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x533E;
            }
            0x533E => {
                h.set_de(0x5399);
                h.set_hl(0xC8DE);
                h.a = h.rd(0xCA8D);
                h.b = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b12_42ca(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DE);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x5363;
                    continue;
                }
                pc = 0x5354;
            }
            0x5354 => {
                b12_5313(h);
                h.set_de(0x759A);
                b12_40b4(h);
                b12_5326(h);
                b12_40e5(h);
                pc = 0x5363;
            }
            0x5363 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5383;
                    continue;
                }
                pc = 0x536A;
            }
            0x536A => {
                b12_41ef(h);
                b12_44cb(h);
                b12_4ffa(h);
                h.set_hl(0x0010);
                b12_441f(h);
                b12_40e5(h);
                h.a = 0x0C;
                h.wr(0xC906, h.a);
                pc = 0x5398;
                continue;
            }
            0x5383 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5398;
                    continue;
                }
                pc = 0x538B;
            }
            0x538B => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                pc = 0x5398;
            }
            0x5398 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$53A1`: calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_53a1(h: &mut Home) {
    h.set_hl(0x0012);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$53AC`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$53C1`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_53ac(h: &mut Home) {
    let mut pc: u16 = 0x53AC;
    loop {
        match pc {
            0x53AC => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x53B1;
            }
            0x53B1 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b12_53c1(h);
                b12_40e5(h);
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

/// `$12:$53C1`: reads `$C8DC`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_53c1(h: &mut Home) {
    h.set_de(0x7B42);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x5427);
    h.a = h.rd(0xC8DC);
    b12_43e2(h);
}

/// `$12:$53D4`: reads `$C846`, `$C8DC`; writes `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$42CA`, `$12:$441F`, `$12:$4643`, `$12:$52EE`, `$12:$5313`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_53d4(h: &mut Home) {
    let mut pc: u16 = 0x53D4;
    loop {
        match pc {
            0x53D4 => {
                h.set_de(0x5427);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x53FF;
                    continue;
                }
                pc = 0x53E6;
            }
            0x53E6 => {
                b12_5313(h);
                b12_4643(h);
                b12_52ee(h);
                h.set_hl(0x0011);
                b12_441f(h);
                b12_40e5(h);
                h.a = 0x19;
                h.wr(0xC906, h.a);
                pc = 0x5426;
                continue;
            }
            0x53FF => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5426;
                    continue;
                }
                pc = 0x5407;
            }
            0x5407 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x5421;
                    continue;
                }
                pc = 0x5413;
            }
            0x5413 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x1D;
                h.wr(0xC906, h.a);
                pc = 0x5426;
                continue;
            }
            0x5421 => {
                h.a = 0x0D;
                h.wr(0xC906, h.a);
                pc = 0x5426;
            }
            0x5426 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$542D`: reads `$C8DE`, `$CA8D`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_542d(h: &mut Home) {
    h.set_hl(0xCA8E);
    h.a = h.l;
    h.wr(0xC930, h.a);
    h.a = h.h;
    h.wr(0xC931, h.a);
    h.a = h.rd(0xC8DE);
    h.and(0x7F);
    h.wr(0xC932, h.a);
    h.a = h.rd(0xCA8D);
    h.wr(0xC933, h.a);
    h.set_hl(0x0702);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
}

/// `$12:$5450`: reads `$C8DE`, `$C934`; writes `$C822`, `$C823`, `$C8DE`, `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$12:$40E5`, `$12:$411A`, `$12:$441F`, `$12:$4643`, `$12:$52EE`, `$12:$5313`, `$12:$53C1`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5450(h: &mut Home) {
    h.a = h.rd(0xC8DE);
    h.and(0x80);
    h.b = h.a;
    h.a = h.rd(0xC934);
    h.or(h.b);
    h.wr(0xC8DE, h.a);
    h.set_de(0x2E10);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x44;
    h.wr(0xC823, h.a);
    h.set_hl(0x9600);
    h.set_de(0x0501);
    b12_411a(h);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x33;
    h.wr(0xC823, h.a);
    h.set_hl(0x8AA0);
    h.set_de(0x0601);
    b12_411a(h);
    b12_5313(h);
    b12_4643(h);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    b12_52ee(h);
    b12_53c1(h);
    b12_40e5(h);
    h.set_hl(0x0012);
    b12_441f(h);
    h.a = 0x1C;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$12:$54AF`: reads `$C906`; dispatches through `rst $00` jump tables of 9 entries; calls `$12:$54C5`, `$12:$54D8`, `$12:$55FB`, `$12:$5650`, `$12:$56EA`, `$12:$5880`, `$12:$592B`, `$12:$5951` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_54af(h: &mut Home) {
    let mut pc: u16 = 0x54AF;
    loop {
        match pc {
            0x54AF => {
                h.a = h.rd(0xC906);
                h.set_hl(0x54B3);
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
            0x54C5 => {
                b12_54c5(h);
                return;
            }
            0x54D8 => {
                b12_54d8(h);
                return;
            }
            0x55FB => {
                b12_55fb(h);
                return;
            }
            0x5650 => {
                b12_5650(h);
                return;
            }
            0x56EA => {
                b12_56ea(h);
                return;
            }
            0x5880 => {
                b12_5880(h);
                return;
            }
            0x592B => {
                b12_592b(h);
                return;
            }
            0x5951 => {
                b12_5951(h);
                return;
            }
            0x59A2 => {
                b12_59a2(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$54C5`: reads `$CA8D`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$0AD9`; calls `$12:$411A`, `$12:$441F`; hands off to `$0AD9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_54c5(h: &mut Home) {
    let mut pc: u16 = 0x54C5;
    loop {
        match pc {
            0x45EC => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x06E1);
                h.call_out(0x0AD9);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            0x54C5 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x00);
                if h.zero {
                    pc = 0x45EC;
                    continue;
                }
                pc = 0x54CD;
            }
            0x54CD => {
                h.set_hl(0x0016);
                b12_441f(h);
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

/// `$12:$54D8`: reads `$C825`; calls `$12:$54E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_54d8(h: &mut Home) {
    let mut pc: u16 = 0x54D8;
    loop {
        match pc {
            0x54D8 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x54DD;
            }
            0x54DD => {
                b12_54e5(h);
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

/// `$12:$54E5`: reads `$C8DB`; calls `$12:$40B4`, `$12:$40E5`, `$12:$41EF`, `$12:$4323`, `$12:$43E2`, `$12:$44CB`, `$12:$5504`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_54e5(h: &mut Home) {
    b12_41ef(h);
    b12_44cb(h);
    h.set_de(0x7768);
    b12_40b4(h);
    b12_5504(h);
    b12_4323(h);
    h.set_de(0x564A);
    h.a = h.rd(0xC8DB);
    b12_43e2(h);
    b12_40e5(h);
}

/// `$12:$5504`: calls `$12:$551D`, `$12:$5551`, `$12:$5581`, `$12:$55BE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5504(h: &mut Home) {
    h.set_hl(0x00A6);
    b12_551d(h);
    h.set_hl(0x00E6);
    b12_5551(h);
    h.set_hl(0x0126);
    b12_5581(h);
    h.set_hl(0x0166);
    b12_55be(h);
}

/// `$12:$551D`: calls home routines `$00:$2082`; calls `$12:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_551d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x551D;
    loop {
        match pc {
            0x551D => {
                b12_4058(h);
                st.push(h.hl());
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x5528;
            }
            0x5528 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x553E;
                    continue;
                }
                pc = 0x552D;
            }
            0x552D => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x553E;
                    continue;
                }
                pc = 0x5531;
            }
            0x5531 => {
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
                    pc = 0x553E;
                    continue;
                }
                pc = 0x553D;
            }
            0x553D => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x553E;
            }
            0x553E => {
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
                    pc = 0x5528;
                    continue;
                }
                pc = 0x554A;
            }
            0x554A => {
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

/// `$12:$5551`: calls home routines `$00:$2082`; calls `$12:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5551(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5551;
    loop {
        match pc {
            0x5551 => {
                b12_4058(h);
                st.push(h.hl());
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x555C;
            }
            0x555C => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x556E;
                    continue;
                }
                pc = 0x5561;
            }
            0x5561 => {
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
                    pc = 0x556E;
                    continue;
                }
                pc = 0x556D;
            }
            0x556D => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x556E;
            }
            0x556E => {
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
                    pc = 0x555C;
                    continue;
                }
                pc = 0x557A;
            }
            0x557A => {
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

/// `$12:$5581`: reads `$CA41`; calls home routines `$00:$2082`, `$00:$20EE`; calls `$12:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5581(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5581;
    loop {
        match pc {
            0x5581 => {
                b12_4058(h);
                h.c = 0x00;
                h.a = h.rd(0xCA41);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x55B8;
                    continue;
                }
                pc = 0x558D;
            }
            0x558D => {
                st.push(h.hl());
                h.set_hl(0xB124);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x5595;
            }
            0x5595 => {
                st.push(h.hl());
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x55AB;
                    continue;
                }
                pc = 0x559C;
            }
            0x559C => {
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
                    pc = 0x55AB;
                    continue;
                }
                pc = 0x55AA;
            }
            0x55AA => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x55AB;
            }
            0x55AB => {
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
                    pc = 0x5595;
                    continue;
                }
                pc = 0x55B7;
            }
            0x55B7 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x55B8;
            }
            0x55B8 => {
                h.b = 0x00;
                dispatch_home("window_decimal_bc_trim_2082", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$55BE`: reads `$CA41`; calls home routines `$00:$2082`, `$00:$20EE`; calls `$12:$4058`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_55be(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x55BE;
    loop {
        match pc {
            0x55BE => {
                b12_4058(h);
                h.c = 0x00;
                h.a = h.rd(0xCA41);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x55F5;
                    continue;
                }
                pc = 0x55CA;
            }
            0x55CA => {
                st.push(h.hl());
                h.set_hl(0xB124);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x55D2;
            }
            0x55D2 => {
                st.push(h.hl());
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x55E8;
                    continue;
                }
                pc = 0x55D9;
            }
            0x55D9 => {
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
                    pc = 0x55E8;
                    continue;
                }
                pc = 0x55E7;
            }
            0x55E7 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x55E8;
            }
            0x55E8 => {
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
                    pc = 0x55D2;
                    continue;
                }
                pc = 0x55F4;
            }
            0x55F4 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x55F5;
            }
            0x55F5 => {
                h.b = 0x00;
                dispatch_home("window_decimal_bc_trim_2082", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$55FB`: reads `$C846`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$12:$411A`, `$12:$42CA`, `$12:$441F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_55fb(h: &mut Home) {
    let mut pc: u16 = 0x55FB;
    loop {
        match pc {
            0x55FB => {
                h.set_de(0x564A);
                h.set_hl(0xC8DB);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x562D;
                    continue;
                }
                pc = 0x560D;
            }
            0x560D => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x5649;
                continue;
            }
            0x562D => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5649;
                    continue;
                }
                pc = 0x5635;
            }
            0x5635 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5649;
            }
            0x5649 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5650`: writes `$C906`; calls `$12:$441F`, `$12:$5670`, `$12:$56A6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5650(h: &mut Home) {
    let mut pc: u16 = 0x5650;
    loop {
        match pc {
            0x5650 => {
                b12_5670(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5662;
                    continue;
                }
                pc = 0x5656;
            }
            0x5656 => {
                h.set_hl(0x0017);
                b12_441f(h);
                h.a = 0x08;
                h.wr(0xC906, h.a);
                return;
            }
            0x5662 => {
                b12_56a6(h);
                h.set_hl(0x0018);
                b12_441f(h);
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

/// `$12:$5670`: reads `$C8DB`; writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5670(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5670;
    loop {
        match pc {
            0x5670 => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x5677;
            }
            0x5677 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5695;
                    continue;
                }
                pc = 0x567C;
            }
            0x567C => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                h.l = h.a;
                h.a = h.rd(h.de());
                h.h = h.a;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.or(h.h);
                h.and(0x01);
                h.xor(h.l);
                if !h.zero {
                    pc = 0x5695;
                    continue;
                }
                pc = 0x5694;
            }
            0x5694 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x5695;
            }
            0x5695 => {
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
                    pc = 0x5677;
                    continue;
                }
                pc = 0x56A1;
            }
            0x56A1 => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$56A6`: reads `$C8DB`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_56a6(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x56A6;
    loop {
        match pc {
            0x56A6 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x56BB;
            }
            0x56BB => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x56DC;
                    continue;
                }
                pc = 0x56C0;
            }
            0x56C0 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                st.push(h.hl());
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                h.l = h.a;
                h.a = h.rd(h.de());
                h.h = h.a;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.or(h.h);
                h.and(0x01);
                h.xor(h.l);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.zero {
                    pc = 0x56DC;
                    continue;
                }
                pc = 0x56DA;
            }
            0x56DA => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x56DC;
            }
            0x56DC => {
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
                    pc = 0x56BB;
                    continue;
                }
                pc = 0x56E9;
            }
            0x56E9 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$56EA`: reads `$C825`; calls `$12:$49E5`, `$12:$56FD`, `$12:$5751`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_56ea(h: &mut Home) {
    let mut pc: u16 = 0x56EA;
    loop {
        match pc {
            0x56EA => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x56EF;
            }
            0x56EF => {
                b12_49e5(h);
                b12_5751(h);
                b12_56fd(h);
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

/// `$12:$56FD`: reads `$C8DB`, `$C8E9`; calls `$12:$40B4`, `$12:$40E5`, `$12:$41EF`, `$12:$4323`, `$12:$43C0`, `$12:$43E2`, `$12:$44CB`, `$12:$49FF` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_56fd(h: &mut Home) {
    let mut pc: u16 = 0x56FD;
    loop {
        match pc {
            0x56FD => {
                b12_41ef(h);
                b12_44cb(h);
                h.set_de(0x7768);
                b12_40b4(h);
                b12_5504(h);
                b12_4323(h);
                h.set_de(0x564A);
                h.a = h.rd(0xC8DB);
                b12_43e2(h);
                h.set_de(0x77CD);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if !h.zero {
                    pc = 0x572E;
                    continue;
                }
                pc = 0x5722;
            }
            0x5722 => {
                h.set_de(0x759A);
                b12_40b4(h);
                b12_49ff(h);
                h.set_de(0x71F4);
                pc = 0x572E;
            }
            0x572E => {
                b12_40b4(h);
                b12_4323(h);
                h.set_de(0x5913);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if h.zero {
                    pc = 0x5741;
                    continue;
                }
                pc = 0x573E;
            }
            0x573E => {
                h.set_de(0x591F);
                pc = 0x5741;
            }
            0x5741 => {
                h.b = 0x04;
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.set_hl(0xC8E2);
                b12_43c0(h);
                b12_40e5(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5751`: reads `$C8DB`, `$C8E3`; calls `$12:$4D77`, `$12:$578C`, `$12:$57D0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5751(h: &mut Home) {
    let mut pc: u16 = 0x5751;
    loop {
        match pc {
            0x5751 => {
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
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if !h.zero {
                    pc = 0x5776;
                    continue;
                }
                pc = 0x5766;
            }
            0x5766 => {
                h.set_hl(0x8800);
                b12_4d77(h);
                b12_4d77(h);
                b12_4d77(h);
                b12_4d77(h);
                return;
            }
            0x5776 => {
                h.set_hl(0x9650);
                b12_578c(h);
                b12_578c(h);
                b12_578c(h);
                h.set_hl(0x8800);
                b12_578c(h);
                b12_57d0(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$578C`: writes `$C822`, `$C823`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$12:$411A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_578c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x578C;
    loop {
        match pc {
            0x578C => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x57B6;
                    continue;
                }
                pc = 0x5793;
            }
            0x5793 => {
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
                b12_411a(h);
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
            0x57B6 => {
                h.b = 0x48;
                pc = 0x57B8;
            }
            0x57B8 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x57B8;
                    continue;
                }
                pc = 0x57C4;
            }
            0x57C4 => {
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

/// `$12:$57D0` (also entered at `$12:$57EA`): reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8E3`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$12:$57EA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_57d0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x57D0;
    loop {
        match pc {
            0x57D0 => {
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
                h.set_hl(0x88C0);
                b12_57ea(h);
                b12_57ea(h);
                b12_57ea(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5866;
                    continue;
                }
                pc = 0x57F1;
            }
            0x57F1 => {
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                h.a = 0x98;
                if !h.zero {
                    pc = 0x580B;
                    continue;
                }
                pc = 0x57FE;
            }
            0x57FE => {
                h.a = h.l;
                h.add(0xA8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.add(0xA7);
                pc = 0x580B;
            }
            0x580B => {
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
            0x5866 => {
                h.b = 0x08;
                pc = 0x5868;
            }
            0x5868 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5868;
                    continue;
                }
                pc = 0x5874;
            }
            0x5874 => {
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

/// `$12:$57EA`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$1AB9`, `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_57ea(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x57EA;
    loop {
        match pc {
            0x57EA => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5866;
                    continue;
                }
                pc = 0x57F1;
            }
            0x57F1 => {
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                h.a = 0x98;
                if !h.zero {
                    pc = 0x580B;
                    continue;
                }
                pc = 0x57FE;
            }
            0x57FE => {
                h.a = h.l;
                h.add(0xA8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.add(0xA7);
                pc = 0x580B;
            }
            0x580B => {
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
            0x5866 => {
                h.b = 0x08;
                pc = 0x5868;
            }
            0x5868 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5868;
                    continue;
                }
                pc = 0x5874;
            }
            0x5874 => {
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

/// `$12:$5880`: reads `$C825`, `$C846`, `$C8DB`, `$C8E9`; writes `$C8EC`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$4241`, `$12:$441F`, `$12:$49E5`, `$12:$49FF`, `$12:$54E5`, `$12:$5751`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5880(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5880;
    loop {
        match pc {
            0x5880 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5885;
            }
            0x5885 => {
                h.set_de(0x5913);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if h.zero {
                    pc = 0x5892;
                    continue;
                }
                pc = 0x588F;
            }
            0x588F => {
                h.set_de(0x591F);
                pc = 0x5892;
            }
            0x5892 => {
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
                b12_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E2);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x58BA;
                    continue;
                }
                pc = 0x58AA;
            }
            0x58AA => {
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if !h.zero {
                    pc = 0x58BA;
                    continue;
                }
                pc = 0x58B1;
            }
            0x58B1 => {
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x58BA;
            }
            0x58BA => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x58D4;
                    continue;
                }
                pc = 0x58C1;
            }
            0x58C1 => {
                b12_5751(h);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if !h.zero {
                    pc = 0x58D4;
                    continue;
                }
                pc = 0x58CB;
            }
            0x58CB => {
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x58D4;
            }
            0x58D4 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x58FA;
                    continue;
                }
                pc = 0x58DB;
            }
            0x58DB => {
                b12_54e5(h);
                h.set_hl(0x0016);
                b12_441f(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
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
                pc = 0x5912;
                continue;
            }
            0x58FA => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5912;
                    continue;
                }
                pc = 0x5902;
            }
            0x5902 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5912;
            }
            0x5912 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$592B`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_592b(h: &mut Home) {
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
}

/// `$12:$5951`: reads `$C8E2`, `$C934`; writes `$C822`, `$C823`, `$C8E2`, `$C8E3`, `$C906`; calls home routines `$00:$0609`, `$00:$1577`; calls `$12:$411A`, `$12:$441F`, `$12:$49E5`, `$12:$56FD`, `$12:$5751`; hands off to `$0609`, `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5951(h: &mut Home) {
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
    h.set_de(0x2E10);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x44;
    h.wr(0xC823, h.a);
    h.set_hl(0x9600);
    h.set_de(0x0501);
    b12_411a(h);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    b12_49e5(h);
    b12_5751(h);
    b12_56fd(h);
    h.set_hl(0x0018);
    b12_441f(h);
    h.call_out(0x0609);
    h.a = 0x05;
    h.wr(0xC906, h.a);
}

/// `$12:$59A2`: reads `$C825`; writes `$C822`, `$C823`, `$C905`; calls `$12:$411A`, `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_59a2(h: &mut Home) {
    let mut pc: u16 = 0x59A2;
    loop {
        match pc {
            0x59A2 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x59A7;
            }
            0x59A7 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$59C6`: reads `$C906`; dispatches through `rst $00` jump tables of 13 entries; calls `$12:$59E4`, `$12:$59F7`, `$12:$5A23`, `$12:$5A94`, `$12:$5B36`, `$12:$5B9D`, `$12:$5C48`, `$12:$5C53` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_59c6(h: &mut Home) {
    let mut pc: u16 = 0x59C6;
    loop {
        match pc {
            0x59C6 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x59CA);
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
            0x59E4 => {
                b12_59e4(h);
                return;
            }
            0x59F7 => {
                b12_59f7(h);
                return;
            }
            0x5A23 => {
                b12_5a23(h);
                return;
            }
            0x5A94 => {
                b12_5a94(h);
                return;
            }
            0x5B36 => {
                b12_5b36(h);
                return;
            }
            0x5B9D => {
                b12_5b9d(h);
                return;
            }
            0x5C48 => {
                b12_5c48(h);
                return;
            }
            0x5C53 => {
                b12_5c53(h);
                return;
            }
            0x5C85 => {
                b12_5c85(h);
                return;
            }
            0x5CDF => {
                b12_5cdf(h);
                return;
            }
            0x5D3F => {
                b12_5d3f(h);
                return;
            }
            0x5D63 => {
                b12_5d63(h);
                return;
            }
            0x5D8E => {
                b12_5d8e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$59E4`: reads `$CA8D`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$0AD9`; calls `$12:$411A`, `$12:$441F`; hands off to `$0AD9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_59e4(h: &mut Home) {
    let mut pc: u16 = 0x59E4;
    loop {
        match pc {
            0x45EC => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x06E1);
                h.call_out(0x0AD9);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            0x59E4 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x00);
                if h.zero {
                    pc = 0x45EC;
                    continue;
                }
                pc = 0x59EC;
            }
            0x59EC => {
                h.set_hl(0x001A);
                b12_441f(h);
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

/// `$12:$59F7`: reads `$C825`; calls `$12:$40E5`, `$12:$5A07`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_59f7(h: &mut Home) {
    let mut pc: u16 = 0x59F7;
    loop {
        match pc {
            0x59F7 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x59FC;
            }
            0x59FC => {
                b12_5a07(h);
                b12_40e5(h);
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

/// `$12:$5A07`: reads `$C8DB`; calls `$12:$40B4`, `$12:$41EF`, `$12:$4323`, `$12:$43E2`, `$12:$44CB`, `$12:$5504`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5a07(h: &mut Home) {
    b12_41ef(h);
    b12_44cb(h);
    h.set_de(0x7768);
    b12_40b4(h);
    b12_5504(h);
    b12_4323(h);
    h.set_de(0x5A8E);
    h.a = h.rd(0xC8DB);
    b12_43e2(h);
}

/// `$12:$5A23`: reads `$C846`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$12:$411A`, `$12:$42CA`, `$12:$441F`, `$12:$5A75`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5a23(h: &mut Home) {
    let mut pc: u16 = 0x5A23;
    loop {
        match pc {
            0x5A23 => {
                h.set_de(0x5A8E);
                h.set_hl(0xC8DB);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5A55;
                    continue;
                }
                pc = 0x5A35;
            }
            0x5A35 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x5A74;
                continue;
            }
            0x5A55 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5A74;
                    continue;
                }
                pc = 0x5A5D;
            }
            0x5A5D => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                b12_5a75(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5A74;
            }
            0x5A74 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5A75`: reads `$C8DB`; writes `$C822`, `$C823`; calls `$12:$411A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5a75(h: &mut Home) {
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = h.rd(0xC8DB);
    h.and(0x01);
    h.add(0x33);
    h.wr(0xC823, h.a);
    h.set_hl(0x8AA0);
    h.set_de(0x0601);
    b12_411a(h);
}

/// `$12:$5A94`: writes `$C906`; calls `$12:$441F`, `$12:$5AB4`, `$12:$5AEE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5a94(h: &mut Home) {
    let mut pc: u16 = 0x5A94;
    loop {
        match pc {
            0x5A94 => {
                b12_5ab4(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5AA6;
                    continue;
                }
                pc = 0x5A9A;
            }
            0x5A9A => {
                h.set_hl(0x001B);
                b12_441f(h);
                h.a = 0x0A;
                h.wr(0xC906, h.a);
                return;
            }
            0x5AA6 => {
                b12_5aee(h);
                h.set_hl(0x001C);
                b12_441f(h);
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

/// `$12:$5AB4`: reads `$C8DB`; writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5ab4(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5AB4;
    loop {
        match pc {
            0x5AB4 => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x5ABB;
            }
            0x5ABB => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5ADD;
                    continue;
                }
                pc = 0x5AC0;
            }
            0x5AC0 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x5ADD;
                    continue;
                }
                pc = 0x5AC4;
            }
            0x5AC4 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                h.l = h.a;
                h.a = h.rd(h.de());
                h.h = h.a;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.or(h.h);
                h.and(0x01);
                h.xor(h.l);
                if !h.zero {
                    pc = 0x5ADD;
                    continue;
                }
                pc = 0x5ADC;
            }
            0x5ADC => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x5ADD;
            }
            0x5ADD => {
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
                    pc = 0x5ABB;
                    continue;
                }
                pc = 0x5AE9;
            }
            0x5AE9 => {
                h.a = h.c;
                h.wr(0xC8E9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5AEE`: reads `$C8DB`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5aee(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5AEE;
    loop {
        match pc {
            0x5AEE => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x5B03;
            }
            0x5B03 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5B28;
                    continue;
                }
                pc = 0x5B08;
            }
            0x5B08 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x5B28;
                    continue;
                }
                pc = 0x5B0C;
            }
            0x5B0C => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                st.push(h.hl());
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                h.l = h.a;
                h.a = h.rd(h.de());
                h.h = h.a;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.or(h.h);
                h.and(0x01);
                h.xor(h.l);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.zero {
                    pc = 0x5B28;
                    continue;
                }
                pc = 0x5B26;
            }
            0x5B26 => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5B28;
            }
            0x5B28 => {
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
                    pc = 0x5B03;
                    continue;
                }
                pc = 0x5B35;
            }
            0x5B35 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5B36`: reads `$C825`; calls `$12:$40E5`, `$12:$41EF`, `$12:$49E5`, `$12:$5751`, `$12:$5B4F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5b36(h: &mut Home) {
    let mut pc: u16 = 0x5B36;
    loop {
        match pc {
            0x5B36 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5B3B;
            }
            0x5B3B => {
                b12_49e5(h);
                b12_5751(h);
                b12_41ef(h);
                b12_5b4f(h);
                b12_40e5(h);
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

/// `$12:$5B4F`: reads `$C8DB`, `$C8E9`; calls `$12:$40B4`, `$12:$4323`, `$12:$43C0`, `$12:$43E2`, `$12:$44CB`, `$12:$49FF`, `$12:$5504`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5b4f(h: &mut Home) {
    let mut pc: u16 = 0x5B4F;
    loop {
        match pc {
            0x5B4F => {
                b12_44cb(h);
                h.set_de(0x7768);
                b12_40b4(h);
                b12_5504(h);
                b12_4323(h);
                h.set_de(0x5A8E);
                h.a = h.rd(0xC8DB);
                b12_43e2(h);
                h.set_de(0x77CD);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if !h.zero {
                    pc = 0x5B7D;
                    continue;
                }
                pc = 0x5B71;
            }
            0x5B71 => {
                h.set_de(0x759A);
                b12_40b4(h);
                b12_49ff(h);
                h.set_de(0x71F4);
                pc = 0x5B7D;
            }
            0x5B7D => {
                b12_40b4(h);
                b12_4323(h);
                h.set_de(0x5C30);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if h.zero {
                    pc = 0x5B90;
                    continue;
                }
                pc = 0x5B8D;
            }
            0x5B8D => {
                h.set_de(0x5C3C);
                pc = 0x5B90;
            }
            0x5B90 => {
                h.b = 0x04;
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.set_hl(0xC8E2);
                b12_43c0(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5B9D`: reads `$C825`, `$C846`, `$C8DB`, `$C8E9`; writes `$C8DE`, `$C8EC`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$4241`, `$12:$441F`, `$12:$49E5`, `$12:$49FF`, `$12:$5751`, `$12:$5A07`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5b9d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5B9D;
    loop {
        match pc {
            0x5B9D => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5BA2;
            }
            0x5BA2 => {
                h.set_de(0x5C30);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if h.zero {
                    pc = 0x5BAF;
                    continue;
                }
                pc = 0x5BAC;
            }
            0x5BAC => {
                h.set_de(0x5C3C);
                pc = 0x5BAF;
            }
            0x5BAF => {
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
                b12_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E2);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x5BD7;
                    continue;
                }
                pc = 0x5BC7;
            }
            0x5BC7 => {
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if !h.zero {
                    pc = 0x5BD7;
                    continue;
                }
                pc = 0x5BCE;
            }
            0x5BCE => {
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x5BD7;
            }
            0x5BD7 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x5BF1;
                    continue;
                }
                pc = 0x5BDE;
            }
            0x5BDE => {
                b12_5751(h);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if !h.zero {
                    pc = 0x5BF1;
                    continue;
                }
                pc = 0x5BE8;
            }
            0x5BE8 => {
                b12_49e5(h);
                b12_49ff(h);
                b12_40e5(h);
                pc = 0x5BF1;
            }
            0x5BF1 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5C1A;
                    continue;
                }
                pc = 0x5BF8;
            }
            0x5BF8 => {
                b12_5a07(h);
                b12_40e5(h);
                h.set_hl(0x001A);
                b12_441f(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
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
                pc = 0x5C2F;
                continue;
            }
            0x5C1A => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5C2F;
                    continue;
                }
                pc = 0x5C22;
            }
            0x5C22 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DE, h.a);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5C2F;
            }
            0x5C2F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5C48`: calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5c48(h: &mut Home) {
    h.set_hl(0x001D);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$5C53`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$5C68`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5c53(h: &mut Home) {
    let mut pc: u16 = 0x5C53;
    loop {
        match pc {
            0x5C53 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5C58;
            }
            0x5C58 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b12_5c68(h);
                b12_40e5(h);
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

/// `$12:$5C68`: reads `$C8DB`, `$C8DE`; calls `$12:$40B4`, `$12:$4323`, `$12:$43E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5c68(h: &mut Home) {
    let mut pc: u16 = 0x5C68;
    loop {
        match pc {
            0x5C68 => {
                h.set_de(0x7B42);
                h.a = h.rd(0xC8DB);
                h.and(0x01);
                if h.zero {
                    pc = 0x5C75;
                    continue;
                }
                pc = 0x5C72;
            }
            0x5C72 => {
                h.set_de(0x7B6C);
                pc = 0x5C75;
            }
            0x5C75 => {
                b12_40b4(h);
                b12_4323(h);
                h.set_de(0x5CD9);
                h.a = h.rd(0xC8DE);
                b12_43e2(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5C85`: reads `$C846`, `$C8DE`; writes `$C8EC`, `$C906`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$41EF`, `$12:$42CA`, `$12:$441F`, `$12:$5B4F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5c85(h: &mut Home) {
    let mut pc: u16 = 0x5C85;
    loop {
        match pc {
            0x5C85 => {
                h.set_de(0x5CD9);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5CB1;
                    continue;
                }
                pc = 0x5C97;
            }
            0x5C97 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
                b12_41ef(h);
                b12_5b4f(h);
                h.set_hl(0x001C);
                b12_441f(h);
                b12_40e5(h);
                h.a = 0x05;
                h.wr(0xC906, h.a);
                pc = 0x5CD8;
                continue;
            }
            0x5CB1 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5CD8;
                    continue;
                }
                pc = 0x5CB9;
            }
            0x5CB9 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x5CD4;
                    continue;
                }
                pc = 0x5CC5;
            }
            0x5CC5 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.a = 0x0B;
                h.wr(0xC906, h.a);
                pc = 0x5CD8;
                continue;
            }
            0x5CD4 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5CD8;
            }
            0x5CD8 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5CDF`: reads `$C8E2`, `$C8E3`; calls home routines `$00:$096D`, `$00:$0C80`, `$00:$223B`; calls `$12:$441F`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5cdf(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5CDF;
    loop {
        match pc {
            0x5CDF => {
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
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x00);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5D2C;
                    continue;
                }
                pc = 0x5D19;
            }
            0x5D19 => {
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.set_hl(0x0B1D);
                dispatch_home("far_set_map", h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5D2C => {
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.set_hl(0x001E);
                b12_441f(h);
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

/// `$12:$5D3F`: reads `$C825`; writes `$C822`, `$C823`, `$C905`; calls `$12:$411A`, `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5d3f(h: &mut Home) {
    let mut pc: u16 = 0x5D3F;
    loop {
        match pc {
            0x5D3F => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5D44;
            }
            0x5D44 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5D63`: reads `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8EC`, `$C930`, `$C931`, `$C932`, `$C933`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5d63(h: &mut Home) {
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

/// `$12:$5D8E`: reads `$C8E2`, `$C934`; writes `$C822`, `$C823`, `$C8E2`, `$C8E3`, `$C8EC`, `$C906`; calls home routines `$00:$1577`; calls `$12:$40E5`, `$12:$411A`, `$12:$41EF`, `$12:$441F`, `$12:$49E5`, `$12:$5751`, `$12:$5A75`, `$12:$5B4F` ...; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5d8e(h: &mut Home) {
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
    h.set_de(0x2E10);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x44;
    h.wr(0xC823, h.a);
    h.set_hl(0x9600);
    h.set_de(0x0501);
    b12_411a(h);
    b12_5a75(h);
    b12_49e5(h);
    b12_5751(h);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    b12_41ef(h);
    b12_5b4f(h);
    b12_5c68(h);
    b12_40e5(h);
    h.set_hl(0x001D);
    b12_441f(h);
    h.a = 0x08;
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
}

/// `$12:$5DEC`: reads `$C825`, `$C8EB`, `$C8EC`, `$C905`, `$C906`, `$D8D7`; writes `$C822`, `$C823`, `$C8EB`, `$C8EC`, `$C905`, `$D8D7`; dispatches through `rst $00` jump tables of 7 entries; calls home routines `$00:$2128`, `$00:$223B`; calls `$12:$411A`, `$12:$441F`, `$12:$5DFE`, `$12:$5E58`, `$12:$5E81`, `$12:$5ED2`, `$12:$5F29`, `$12:$5FB3` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5dec(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5DEC;
    loop {
        match pc {
            0x5DEC => {
                h.a = h.rd(0xC906);
                h.set_hl(0x5DF0);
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
            0x5F3D => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5F42;
            }
            0x5F42 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_bc(0x0000);
                pc = 0x5F58;
            }
            0x5F58 => {
                h.a = h.b;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if h.zero {
                    pc = 0x5F68;
                    continue;
                }
                pc = 0x5F64;
            }
            0x5F64 => {
                b12_5fb3(h);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x5F68;
            }
            0x5F68 => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                h.a = h.b;
                h.cp(0x14);
                if !h.zero {
                    pc = 0x5F58;
                    continue;
                }
                pc = 0x5F6E;
            }
            0x5F6E => {
                h.set_hl(0x0105);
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
                dispatch_home("save_game", h);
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
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            0x5DFE => {
                b12_5dfe(h);
                return;
            }
            0x5E58 => {
                b12_5e58(h);
                return;
            }
            0x5E81 => {
                b12_5e81(h);
                return;
            }
            0x5ED2 => {
                b12_5ed2(h);
                return;
            }
            0x5F29 => {
                b12_5f29(h);
                return;
            }
            0x5FF7 => {
                b12_5ff7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5DFE`: reads `$CA41`, `$CA8D`; writes `$C822`, `$C823`, `$C905`, `$C906`; calls home routines `$00:$0AD9`, `$00:$20EE`; calls `$12:$411A`, `$12:$441F`; hands off to `$0AD9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5dfe(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5DFE;
    loop {
        match pc {
            0x45EC => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x06E1);
                h.call_out(0x0AD9);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            0x5DFE => {
                h.a = h.rd(0xCA8D);
                h.cp(0x00);
                if h.zero {
                    pc = 0x45EC;
                    continue;
                }
                pc = 0x5E06;
            }
            0x5E06 => {
                h.set_hl(0xCAC1);
                h.b = 0x14;
                pc = 0x5E0B;
            }
            0x5E0B => {
                h.a = h.rd(h.hl());
                h.cp(0x01);
                if h.zero {
                    pc = 0x5E4D;
                    continue;
                }
                pc = 0x5E10;
            }
            0x5E10 => {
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
                    pc = 0x5E0B;
                    continue;
                }
                pc = 0x5E1B;
            }
            0x5E1B => {
                h.a = h.rd(0xCA41);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5E3C;
                    continue;
                }
                pc = 0x5E22;
            }
            0x5E22 => {
                h.set_hl(0xB124);
                h.b = 0x14;
                pc = 0x5E27;
            }
            0x5E27 => {
                st.push(h.hl());
                st.push(h.bc());
                dispatch_home("sram_read", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5E48;
                    continue;
                }
                pc = 0x5E31;
            }
            0x5E31 => {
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
                    pc = 0x5E27;
                    continue;
                }
                pc = 0x5E3C;
            }
            0x5E3C => {
                h.set_hl(0x06CC);
                h.call_out(0x0AD9);
                h.a = 0x06;
                h.wr(0xC906, h.a);
                return;
            }
            0x5E48 => {
                h.set_hl(0x0025);
                pc = 0x5E50;
                continue;
            }
            0x5E4D => {
                h.set_hl(0x0022);
                pc = 0x5E50;
            }
            0x5E50 => {
                b12_441f(h);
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

/// `$12:$5E58`: reads `$C825`; calls `$12:$5E65`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5e58(h: &mut Home) {
    let mut pc: u16 = 0x5E58;
    loop {
        match pc {
            0x5E58 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5E5D;
            }
            0x5E5D => {
                b12_5e65(h);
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

/// `$12:$5E65`: reads `$C8DC`; calls `$12:$40B4`, `$12:$40E5`, `$12:$41EF`, `$12:$4323`, `$12:$43E2`, `$12:$44CB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5e65(h: &mut Home) {
    b12_41ef(h);
    b12_44cb(h);
    h.set_de(0x78AB);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x5ECC);
    h.a = h.rd(0xC8DC);
    b12_43e2(h);
    b12_40e5(h);
}

/// `$12:$5E81`: reads `$C846`, `$C8E2`; writes `$C822`, `$C823`, `$C905`; calls home routines `$00:$1B2C`; calls `$12:$411A`, `$12:$42CA`, `$12:$441F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5e81(h: &mut Home) {
    let mut pc: u16 = 0x5E81;
    loop {
        match pc {
            0x5E81 => {
                h.set_de(0x5ECC);
                h.set_hl(0xC8E2);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5EB3;
                    continue;
                }
                pc = 0x5E93;
            }
            0x5E93 => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                pc = 0x5ECB;
                continue;
            }
            0x5EB3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5ECB;
                    continue;
                }
                pc = 0x5EBB;
            }
            0x5EBB => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8E2);
                h.cp(0x81);
                if h.zero {
                    pc = 0x5E93;
                    continue;
                }
                pc = 0x5EC7;
            }
            0x5EC7 => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5ECB;
            }
            0x5ECB => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5ED2`: reads `$C825`, `$CA41`; calls home routines `$00:$20EE`; calls `$12:$441F`, `$12:$5FDE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5ed2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5ED2;
    loop {
        match pc {
            0x5ED2 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5ED7;
            }
            0x5ED7 => {
                b12_5fde(h);
                h.set_hl(0xCAC1);
                h.b = 0x14;
                pc = 0x5EDF;
            }
            0x5EDF => {
                h.a = h.rd(h.hl());
                h.cp(0x01);
                if h.zero {
                    pc = 0x5EF4;
                    continue;
                }
                pc = 0x5EE4;
            }
            0x5EE4 => {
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
                    pc = 0x5EDF;
                    continue;
                }
                pc = 0x5EEF;
            }
            0x5EEF => {
                h.set_hl(0x0026);
                pc = 0x5F1D;
                continue;
            }
            0x5EF4 => {
                h.a = h.rd(0xCA41);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5F15;
                    continue;
                }
                pc = 0x5EFB;
            }
            0x5EFB => {
                h.set_hl(0xB124);
                h.b = 0x14;
                pc = 0x5F00;
            }
            0x5F00 => {
                st.push(h.hl());
                st.push(h.bc());
                dispatch_home("sram_read", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5F1A;
                    continue;
                }
                pc = 0x5F0A;
            }
            0x5F0A => {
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
                    pc = 0x5F00;
                    continue;
                }
                pc = 0x5F15;
            }
            0x5F15 => {
                h.set_hl(0x0023);
                pc = 0x5F1D;
                continue;
            }
            0x5F1A => {
                h.set_hl(0x0024);
                pc = 0x5F1D;
            }
            0x5F1D => {
                b12_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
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

/// `$12:$5F29`: reads `$C825`; calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5f29(h: &mut Home) {
    let mut pc: u16 = 0x5F29;
    loop {
        match pc {
            0x5F29 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5F2E;
            }
            0x5F2E => {
                h.set_hl(0x0022);
                b12_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5FB3`: calls home routines `$00:$1DBE`, `$00:$20EE`, `$00:$20FE`, `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5fb3(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5FB3;
    loop {
        match pc {
            0x5FB3 => {
                st.push(h.bc());
                h.a = h.b;
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                st.push(h.hl());
                h.a = h.c;
                h.c = 0x95;
                dispatch_home("mul_a_c", h);
                h.a = h.l;
                h.add(0x24);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xB1);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.b = 0x95;
                pc = 0x5FCD;
            }
            0x5FCD => {
                h.a = h.rd(h.de());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                dispatch_home("sram_read", h);
                h.wr(h.de(), h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                dispatch_home("sram_write", h);
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5FCD;
                    continue;
                }
                pc = 0x5FDC;
            }
            0x5FDC => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5FDE`: calls home routines `$00:$20FE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5fde(h: &mut Home) {
    let mut pc: u16 = 0x5FDE;
    loop {
        match pc {
            0x5FDE => {
                h.set_hl(0xCA41);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x5FE4;
            }
            0x5FE4 => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xB124);
                h.set_bc(0x0BA4);
                pc = 0x5FEC;
            }
            0x5FEC => {
                let v = h.a;
                h.xor(v);
                dispatch_home("sram_write", h);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x5FEC;
                    continue;
                }
                pc = 0x5FF6;
            }
            0x5FF6 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$5FF7`: reads `$C825`; writes `$C822`, `$C823`, `$C905`; calls `$12:$411A`, `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_5ff7(h: &mut Home) {
    let mut pc: u16 = 0x5FF7;
    loop {
        match pc {
            0x5FF7 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5FFC;
            }
            0x5FFC => {
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x33;
                h.wr(0xC823, h.a);
                h.set_hl(0x8AA0);
                h.set_de(0x0601);
                b12_411a(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$601B`: calls `$12:$6037`, `$12:$604C`, `$12:$6052`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_601b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x601B;
    loop {
        match pc {
            0x601B => {
                h.set_de(0x000A);
                st.push(h.bc());
                b12_6037(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6032;
                    continue;
                }
                pc = 0x6026;
            }
            0x6026 => {
                h.set_de(0x000A);
                b12_6037(h);
                b12_604c(h);
                b12_6052(h);
                pc = 0x6032;
            }
            0x6032 => {
                h.a = h.c;
                b12_604c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$6037`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6037(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6037;
    loop {
        match pc {
            0x6037 => {
                st.push(h.hl());
                h.h = 0xFF;
                pc = 0x603A;
            }
            0x603A => {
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
                    pc = 0x603A;
                    continue;
                }
                pc = 0x6043;
            }
            0x6043 => {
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

/// `$12:$604C`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_604c(h: &mut Home) {
    h.add(0xF0);
    dispatch_home("vram_store", h);
}

/// `$12:$6052`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6052(h: &mut Home) {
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

/// `$12:$606F`: reads `$FFB7`, `$FFBB`; writes `$C8EC`, `$C909`, `$C90A`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$12:$4028`, `$12:$40B4`, `$12:$40E5`, `$12:$4221`, `$12:$4323`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_606f(h: &mut Home) {
    h.set_hl(0xFFB7);
    b12_4028(h);
    h.set_hl(0xFFBB);
    b12_4028(h);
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
    h.set_hl(0x170A);
    h.call_out(0x0010);
    b12_4221(h);
    h.set_de(0x2E07);
    b12_40b4(h);
    b12_40e5(h);
    h.set_de(0x2E14);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    b12_4323(h);
    h.a = 0x01;
    h.wr(0xC8EC, h.a);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$60CC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_60cc(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$60D1`: writes `$C906`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_60d1(h: &mut Home) {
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
}

/// `$12:$60F0`: reads `$C825`, `$C846`, `$C8DC`, `$C8E9`, `$C906`; writes `$C8DC`, `$C906`; dispatches through `rst $00` jump tables of 11 entries; calls home routines `$00:$1B2C`; calls `$12:$40E5`, `$12:$4221`, `$12:$441F`, `$12:$6133`, `$12:$6138`, `$12:$616E`, `$12:$61B8`, `$12:$6234` ...; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_60f0(h: &mut Home) {
    let mut pc: u16 = 0x60F0;
    loop {
        match pc {
            0x60F0 => {
                pc = 0x6119;
                continue;
            }
            0x6119 => {
                h.a = h.rd(0xC906);
                h.set_hl(0x611D);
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
            0x64C9 => {
                h.a = h.rd(0xC8E9);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6526;
                    continue;
                }
                pc = 0x64CF;
            }
            0x64CF => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x6526;
                    continue;
                }
                pc = 0x64D3;
            }
            0x64D3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x64FD;
                    continue;
                }
                pc = 0x64DA;
            }
            0x64DA => {
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.cp(0x01);
                if h.zero {
                    pc = 0x64FD;
                    continue;
                }
                pc = 0x64E2;
            }
            0x64E2 => {
                h.a = h.rd(0xC8DC);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DC, h.a);
                h.cp(h.c);
                if h.carry {
                    pc = 0x64F1;
                    continue;
                }
                pc = 0x64EC;
            }
            0x64EC => {
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                h.a = h.c;
                h.wr(0xC8DC, h.a);
                pc = 0x64F1;
            }
            0x64F1 => {
                b12_6544(h);
                if h.zero {
                    pc = 0x64DA;
                    continue;
                }
                pc = 0x64F6;
            }
            0x64F6 => {
                h.a = 0x0A;
                h.wr(0xC906, h.a);
                pc = 0x6543;
                continue;
            }
            0x64FD => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6526;
                    continue;
                }
                pc = 0x6504;
            }
            0x6504 => {
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.cp(0x01);
                if h.zero {
                    pc = 0x6526;
                    continue;
                }
                pc = 0x650C;
            }
            0x650C => {
                h.a = h.rd(0xC8DC);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DC, h.a);
                h.cp(h.c);
                if h.carry {
                    pc = 0x651A;
                    continue;
                }
                pc = 0x6516;
            }
            0x6516 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                pc = 0x651A;
            }
            0x651A => {
                b12_6544(h);
                if h.zero {
                    pc = 0x6504;
                    continue;
                }
                pc = 0x651F;
            }
            0x651F => {
                h.a = 0x0A;
                h.wr(0xC906, h.a);
                pc = 0x6543;
                continue;
            }
            0x6526 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x6535;
                    continue;
                }
                pc = 0x652D;
            }
            0x652D => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6540;
                    continue;
                }
                pc = 0x6535;
            }
            0x6535 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6543;
                continue;
            }
            0x6540 => {
                b12_67c0(h);
                pc = 0x6543;
            }
            0x6543 => {
                return;
            }
            0x6554 => {
                b12_4221(h);
                b12_40e5(h);
                b12_616e(h);
                b12_62ce(h);
                b12_62af(h);
                h.a = 0x05;
                h.wr(0xC906, h.a);
                return;
            }
            0x6569 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x656E;
            }
            0x656E => {
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC906, h.a);
                return;
            }
            0x6133 => {
                b12_6133(h);
                return;
            }
            0x6138 => {
                b12_6138(h);
                return;
            }
            0x61B8 => {
                b12_61b8(h);
                return;
            }
            0x6234 => {
                b12_6234(h);
                return;
            }
            0x629F => {
                b12_629f(h);
                return;
            }
            0x632A => {
                b12_632a(h);
                return;
            }
            0x63AC => {
                b12_63ac(h);
                return;
            }
            0x657A => {
                b12_657a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$60F3`: writes `$C8EC`, `$C905`; calls home routines `$00:$2518`, `$00:$25F1`; calls `$12:$40E5`, `$12:$4221`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_60f3(h: &mut Home) {
    b12_4221(h);
    b12_40e5(h);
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

/// `$12:$6133`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6133(h: &mut Home) {
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$6138`: reads `$C825`; calls `$12:$40E5`, `$12:$614E`, `$12:$616E`, `$12:$61A0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6138(h: &mut Home) {
    let mut pc: u16 = 0x6138;
    loop {
        match pc {
            0x6138 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x613D;
            }
            0x613D => {
                b12_616e(h);
                b12_614e(h);
                b12_61a0(h);
                b12_40e5(h);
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

/// `$12:$614E`: calls `$12:$40B4`, `$12:$4221`, `$12:$4323`, `$12:$43C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_614e(h: &mut Home) {
    b12_4221(h);
    h.set_de(0x2E07);
    b12_40b4(h);
    h.set_de(0x78D0);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x6226);
    h.b = 0x05;
    h.c = 0x0A;
    h.set_hl(0xC8DA);
    b12_43c0(h);
}

/// `$12:$616E` (also entered at `$12:$6184`): reads `$C8DB`; writes `$C822`, `$C823`; calls `$12:$411A`, `$12:$6184`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_616e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xC8DB);
    h.b = h.a;
    let v = h.a;
    h.add(v);
    let v = h.a;
    h.add(v);
    h.add(h.b);
    h.set_hl(0x9670);
    b12_6184(h);
    b12_6184(h);
    b12_6184(h);
    b12_6184(h);
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    st.push(h.hl());
    h.wr(0xC823, h.a);
    h.a = 0x04;
    h.wr(0xC822, h.a);
    h.set_de(0x0501);
    b12_411a(h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.add(0x50);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
}

/// `$12:$6184`: writes `$C822`, `$C823`; calls `$12:$411A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6184(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    st.push(h.hl());
    h.wr(0xC823, h.a);
    h.a = 0x04;
    h.wr(0xC822, h.a);
    h.set_de(0x0501);
    b12_411a(h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.add(0x50);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
}

/// `$12:$61A0`: calls home routines `$00:$12C7`; calls `$12:$40B4`, `$12:$6242`, `$12:$62CE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_61a0(h: &mut Home) {
    h.set_hl(0xC8E2);
    h.set_bc(0x0008);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
    b12_6242(h);
    b12_62ce(h);
    h.set_de(0x7935);
    b12_40b4(h);
}

/// `$12:$61B8`: reads `$C846`, `$C8E8`; writes `$C906`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$12:$40E5`, `$12:$4241`, `$12:$441F`, `$12:$616E`, `$12:$61A0`, `$12:$6242`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_61b8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x61B8;
    loop {
        match pc {
            0x61B8 => {
                h.set_de(0x6226);
                h.set_hl(0xC8DA);
                h.c = 0x0A;
                h.b = 0x05;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b12_4241(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DB);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x61D9;
                    continue;
                }
                pc = 0x61D0;
            }
            0x61D0 => {
                b12_616e(h);
                b12_61a0(h);
                b12_40e5(h);
                pc = 0x61D9;
            }
            0x61D9 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x61E6;
                    continue;
                }
                pc = 0x61E0;
            }
            0x61E0 => {
                b12_61a0(h);
                b12_40e5(h);
                pc = 0x61E6;
            }
            0x61E6 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6219;
                    continue;
                }
                pc = 0x61EE;
            }
            0x61EE => {
                b12_6242(h);
                h.a = h.rd(0xC8E8);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6205;
                    continue;
                }
                pc = 0x61F7;
            }
            0x61F7 => {
                h.set_hl(0x0004);
                b12_441f(h);
                h.a = 0x09;
                h.wr(0xC906, h.a);
                pc = 0x6225;
                continue;
            }
            0x6205 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC8E2);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6219;
            }
            0x6219 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6225;
                    continue;
                }
                pc = 0x6221;
            }
            0x6221 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6225;
            }
            0x6225 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$6234`: calls `$12:$441F`, `$12:$6242`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6234(h: &mut Home) {
    b12_6242(h);
    h.set_hl(0x0003);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$6242`: reads `$C8DA`, `$C8DB`; writes `$C8E8`, `$C8E9`, `$CAC0`; calls home routines `$00:$12C7`, `$00:$267E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6242(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6242;
    loop {
        match pc {
            0x6242 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0020);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xC8DB);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                h.add(h.b);
                h.wr(0xCAC0, h.a);
                h.set_hl(0x6294);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.c = h.rd(h.hl());
                h.b = h.a;
                h.d = 0x00;
                h.e = 0x00;
                h.set_hl(0xC0D8);
                pc = 0x6271;
            }
            0x6271 => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                h.set_hl(0xCA94);
                h.a = h.b;
                dispatch_home("bit_test_a", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.wr(h.hl(), 0xE0);
                if h.zero {
                    pc = 0x6284;
                    continue;
                }
                pc = 0x6282;
            }
            0x6282 => {
                h.wr(h.hl(), h.b);
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                pc = 0x6284;
            }
            0x6284 => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                h.a = h.b;
                h.cp(h.c);
                if !h.zero {
                    pc = 0x6271;
                    continue;
                }
                pc = 0x628B;
            }
            0x628B => {
                h.a = h.d;
                h.wr(0xC8E9, h.a);
                h.a = h.e;
                h.wr(0xC8E8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$629F`: reads `$C825`; calls `$12:$62AF`, `$12:$62CE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_629f(h: &mut Home) {
    let mut pc: u16 = 0x629F;
    loop {
        match pc {
            0x629F => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x62A4;
            }
            0x62A4 => {
                b12_62ce(h);
                b12_62af(h);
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

/// `$12:$62AF`: reads `$C8E9`; calls `$12:$40B4`, `$12:$40E5`, `$12:$4323`, `$12:$43C0`, `$12:$614E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_62af(h: &mut Home) {
    b12_614e(h);
    h.set_de(0x7935);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x639E);
    h.b = 0x05;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b12_43c0(h);
    b12_40e5(h);
}

/// `$12:$62CE` (also entered at `$12:$62ED`): reads `$C8E3`; writes `$C822`, `$C823`; calls home routines `$00:$1AB9`; calls `$12:$411A`, `$12:$62ED`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_62ce(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x62CE;
    loop {
        match pc {
            0x62CE => {
                h.a = h.rd(0xC8E3);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.set_de(0xC0D8);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.set_hl(0x8800);
                b12_62ed(h);
                b12_62ed(h);
                b12_62ed(h);
                b12_62ed(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6310;
                    continue;
                }
                pc = 0x62F4;
            }
            0x62F4 => {
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b12_411a(h);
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
            0x6310 => {
                h.b = 0x48;
                pc = 0x6312;
            }
            0x6312 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6312;
                    continue;
                }
                pc = 0x631E;
            }
            0x631E => {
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

/// `$12:$62ED`: writes `$C822`, `$C823`; calls home routines `$00:$1AB9`; calls `$12:$411A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_62ed(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x62ED;
    loop {
        match pc {
            0x62ED => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6310;
                    continue;
                }
                pc = 0x62F4;
            }
            0x62F4 => {
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b12_411a(h);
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
            0x6310 => {
                h.b = 0x48;
                pc = 0x6312;
            }
            0x6312 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6312;
                    continue;
                }
                pc = 0x631E;
            }
            0x631E => {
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

/// `$12:$632A`: reads `$C846`, `$C8E2`, `$C8E3`, `$C8E9`; writes `$C8DC`, `$C906`, `$CAC0`; calls home routines `$00:$1B2C`; calls `$12:$40B4`, `$12:$40E5`, `$12:$4241`, `$12:$441F`, `$12:$614E`, `$12:$62CE`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_632a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x632A;
    loop {
        match pc {
            0x632A => {
                h.set_de(0x639E);
                h.set_hl(0xC8E2);
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.b = 0x05;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b12_4241(h);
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
                    pc = 0x6349;
                    continue;
                }
                pc = 0x6346;
            }
            0x6346 => {
                b12_62ce(h);
                pc = 0x6349;
            }
            0x6349 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6369;
                    continue;
                }
                pc = 0x6350;
            }
            0x6350 => {
                b12_614e(h);
                h.set_de(0x7935);
                b12_40b4(h);
                b12_40e5(h);
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC906, h.a);
                pc = 0x639D;
                continue;
            }
            0x6369 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x639D;
                    continue;
                }
                pc = 0x6371;
            }
            0x6371 => {
                h.a = h.rd(0xC8E3);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.wr(0xC8DC, h.a);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xCAC0, h.a);
                h.cp(0xE0);
                if h.zero {
                    pc = 0x639D;
                    continue;
                }
                pc = 0x6394;
            }
            0x6394 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x639D;
            }
            0x639D => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$63AC`: calls `$12:$40E5`, `$12:$4221`, `$12:$63BD`, `$12:$63D0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_63ac(h: &mut Home) {
    b12_4221(h);
    b12_40e5(h);
    b12_63d0(h);
    b12_63bd(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$63BD`: calls home routines `$00:$1577`; calls `$12:$40B4`, `$12:$40E5`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_63bd(h: &mut Home) {
    h.set_de(0x2E26);
    h.set_hl(0x8A50);
    h.call_out(0x1577);
    h.set_de(0x79C6);
    b12_40b4(h);
    b12_40e5(h);
}

/// `$12:$63D0`: reads `$CAC0`; writes `$C81E`, `$C81F`, `$C820`, `$C821`, `$C822`, `$C823`; calls home routines `$00:$1577`, `$00:$267E`; calls `$12:$411A`, `$12:$6456`, `$12:$648F`, `$12:$65A8`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_63d0(h: &mut Home) {
    let mut pc: u16 = 0x63D0;
    loop {
        match pc {
            0x63D0 => {
                h.a = h.rd(0xCAC0);
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_hl(0x9140);
                h.set_de(0x0901);
                b12_411a(h);
                h.set_hl(0xCA94);
                h.a = h.rd(0xCAC0);
                dispatch_home("bit_test_a", h);
                h.a = 0xFF;
                if h.zero {
                    pc = 0x63F4;
                    continue;
                }
                pc = 0x63F1;
            }
            0x63F1 => {
                h.a = h.rd(0xCAC0);
                pc = 0x63F4;
            }
            0x63F4 => {
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.set_hl(0x91D0);
                h.set_de(0x1201);
                b12_6456(h);
                h.a = h.rd(0xCAC0);
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.set_hl(0x94A0);
                h.set_de(0x1203);
                b12_6456(h);
                b12_648f(h);
                h.a = h.rd(0xCAC0);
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
                h.set_hl(0x8800);
                h.call_out(0x1577);
                h.set_hl(0x0021);
                h.a = h.l;
                h.wr(0xC820, h.a);
                h.a = h.h;
                h.wr(0xC821, h.a);
                h.a = h.rd(0xCAC0);
                h.wr(0xC81E, h.a);
                h.a = 0x04;
                h.wr(0xC81F, h.a);
                h.set_hl(0x1706);
                h.call_out(0x0010);
                h.set_hl(0x1708);
                h.call_out(0x0010);
                b12_65a8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$6456`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6456(h: &mut Home) {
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
    h.set_hl(0x4D02);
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

/// `$12:$648F` (also entered at `$12:$64A5`): reads `$CAC0`; writes `$C822`, `$C823`, `$DA31`; calls home routines `$00:$1AB9`; calls `$12:$411A`, `$12:$64A5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_648f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x648F;
    loop {
        match pc {
            0x6310 => {
                h.b = 0x48;
                pc = 0x6312;
            }
            0x6312 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6312;
                    continue;
                }
                pc = 0x631E;
            }
            0x631E => {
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
            0x648F => {
                h.a = h.rd(0xCAC0);
                h.wr(0xDA31, h.a);
                h.set_hl(0x0301);
                h.call_out(0x0010);
                h.set_de(0xDA39);
                h.set_hl(0x92F0);
                b12_64a5(h);
                b12_64a5(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6310;
                    continue;
                }
                pc = 0x64AD;
            }
            0x64AD => {
                h.wr(0xC823, h.a);
                h.a = 0x06;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b12_411a(h);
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

/// `$12:$64A5`: writes `$C822`, `$C823`; calls home routines `$00:$1AB9`; calls `$12:$411A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_64a5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x64A5;
    loop {
        match pc {
            0x6310 => {
                h.b = 0x48;
                pc = 0x6312;
            }
            0x6312 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6312;
                    continue;
                }
                pc = 0x631E;
            }
            0x631E => {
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
            0x64A5 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6310;
                    continue;
                }
                pc = 0x64AD;
            }
            0x64AD => {
                h.wr(0xC823, h.a);
                h.a = 0x06;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b12_411a(h);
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

/// `$12:$6544`: reads `$C8DC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6544(h: &mut Home) {
    h.a = h.rd(0xC8DC);
    h.set_hl(0xC0D8);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.cp(0xE0);
}

/// `$12:$657A`: reads `$C8DC`; writes `$C8E2`, `$C8E3`, `$C906`, `$CAC0`; calls home routines `$00:$1DFB`; calls `$12:$63BD`, `$12:$63D0`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_657a(h: &mut Home) {
    h.a = h.rd(0xC8DC);
    h.set_hl(0xC0D8);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xCAC0, h.a);
    b12_63d0(h);
    b12_63bd(h);
    h.a = 0x07;
    h.wr(0xC906, h.a);
    h.a = h.rd(0xC8DC);
    h.b = h.a;
    h.a = 0x05;
    h.call_out(0x1DFB);
    h.or(0x80);
    h.wr(0xC8E2, h.a);
    h.a = h.b;
    h.wr(0xC8E3, h.a);
}

/// `$12:$65A8`: reads `$CAC0`, `$DA71`, `$DA72`; writes `$DA6F`, `$DA71`, `$DA72`; calls `$12:$65CB`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_65a8(h: &mut Home) {
    h.a = h.rd(0xCAC0);
    h.wr(0xDA6F, h.a);
    h.set_hl(0x1601);
    h.call_out(0x0010);
    h.a = h.rd(0xDA71);
    h.set_hl(0x8600);
    b12_65cb(h);
    h.wr(0xDA71, h.a);
    h.a = h.rd(0xDA72);
    h.set_hl(0x8700);
    b12_65cb(h);
    h.wr(0xDA72, h.a);
}

/// `$12:$65CB`: calls home routines `$00:$1577`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_65cb(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x65CB;
    loop {
        match pc {
            0x65CB => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x65CE;
            }
            0x65CE => {
                h.cp(0xFA);
                if h.zero {
                    pc = 0x65EF;
                    continue;
                }
                pc = 0x65D2;
            }
            0x65D2 => {
                h.cp(0xF0);
                if !h.carry {
                    pc = 0x65EF;
                    continue;
                }
                pc = 0x65D6;
            }
            0x65D6 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.add(0x10);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0xF2);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x65);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x1577);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                return;
            }
            0x65EF => {
                h.a = 0xFF;
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$67C0`: reads `$C8A4`, `$CAC0`, `$DA71`, `$DA72`; calls home routines `$00:$267E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_67c0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x67C0;
    loop {
        match pc {
            0x67C0 => {
                h.set_hl(0xCA94);
                h.a = h.rd(0xCAC0);
                dispatch_home("bit_test_a", h);
                if h.zero {
                    return;
                }
                pc = 0x67CA;
            }
            0x67CA => {
                h.a = h.rd(0xDA71);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x67D4;
                    continue;
                }
                pc = 0x67D1;
            }
            0x67D1 => {
                h.cp(0xF0);
                if !h.carry {
                    return;
                }
                pc = 0x67D4;
            }
            0x67D4 => {
                h.a = h.rd(0xDA72);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x67DE;
                    continue;
                }
                pc = 0x67DB;
            }
            0x67DB => {
                h.cp(0xF0);
                if !h.carry {
                    return;
                }
                pc = 0x67DE;
            }
            0x67DE => {
                h.a = h.rd(0xDA71);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6810;
                    continue;
                }
                pc = 0x67E5;
            }
            0x67E5 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x48;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x28;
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
                    pc = 0x6804;
                    continue;
                }
                pc = 0x6802;
            }
            0x6802 => {
                h.b = 0x01;
                pc = 0x6804;
            }
            0x6804 => {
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
                pc = 0x6810;
            }
            0x6810 => {
                h.a = h.rd(0xDA72);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x6816;
            }
            0x6816 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x48;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x38;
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
                    pc = 0x6835;
                    continue;
                }
                pc = 0x6833;
            }
            0x6833 => {
                h.b = 0x01;
                pc = 0x6835;
            }
            0x6835 => {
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

/// `$12:$6850`: reads `$FFB7`, `$FFBB`; writes `$C8F4`, `$C909`, `$C90A`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$12:$4028`, `$12:$41EF`, `$12:$4323`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6850(h: &mut Home) {
    h.set_hl(0xFFB7);
    b12_4028(h);
    h.set_hl(0xFFBB);
    b12_4028(h);
    h.a = 0xFF;
    h.wr(0xC8F4, h.a);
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
    b12_41ef(h);
    h.set_de(0x2E11);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    b12_4323(h);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$68A0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_68a0(h: &mut Home) {
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$68A5`: writes `$C906`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_68a5(h: &mut Home) {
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
}

/// `$12:$68C4`: reads `$C8E2`, `$C8E3`, `$C906`, `$CAC0`; writes `$C8DE`, `$C8F2`, `$C8F3`, `$C8F4`, `$C8F5`, `$C8F6`, `$CAC0`; dispatches through `rst $00` jump tables of 9 entries; calls home routines `$00:$223B`; calls `$12:$441F`, `$12:$68F2`, `$12:$6928`, `$12:$69AF`, `$12:$6A06`, `$12:$6A2A`, `$12:$6AE3`, `$12:$6AED`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_68c4(h: &mut Home) {
    let mut pc: u16 = 0x68C4;
    loop {
        match pc {
            0x68C4 => {
                pc = 0x68DC;
                continue;
            }
            0x68DC => {
                h.a = h.rd(0xC906);
                h.set_hl(0x68E0);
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
            0x69F7 => {
                h.set_hl(0x0005);
                b12_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DE, h.a);
                return;
            }
            0x6A68 => {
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
                h.set_hl(0xCACD);
                dispatch_home("record_ptr", h);
                h.set_de(0xCA42);
                h.b = 0x09;
                pc = 0x6A8C;
            }
            0x6A8C => {
                h.a = h.rd(h.de());
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x6A9F;
                    continue;
                }
                pc = 0x6A90;
            }
            0x6A90 => {
                h.set_hl(0x0004);
                b12_441f(h);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6A9F => {
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6A8C;
                    continue;
                }
                pc = 0x6AA4;
            }
            0x6AA4 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.add(0x10);
                h.wr(0xC8F4, h.a);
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
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x68F2 => {
                b12_68f2(h);
                return;
            }
            0x6928 => {
                b12_6928(h);
                return;
            }
            0x69AF => {
                b12_69af(h);
                return;
            }
            0x6A06 => {
                b12_6a06(h);
                return;
            }
            0x6A2A => {
                b12_6a2a(h);
                return;
            }
            0x6AE3 => {
                b12_6ae3(h);
                return;
            }
            0x6AED => {
                b12_6aed(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$68F2`: calls `$12:$441F`, `$12:$6903`, `$12:$690A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_68f2(h: &mut Home) {
    b12_6903(h);
    b12_690a(h);
    h.set_hl(0x0003);
    b12_441f(h);
    h.set_hl(0xC906);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$12:$6903`: reads `$CA8D`; writes `$C8E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6903(h: &mut Home) {
    h.a = h.rd(0xCA8D);
    h.wr(0xC8E9, h.a);
}

/// `$12:$690A`: reads `$CA8E`, `$CA8F`, `$CA90`; writes `$C0D8`, `$C0D9`, `$C0DA`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_690a(h: &mut Home) {
    h.set_hl(0xC0D8);
    h.set_bc(0x0014);
    h.a = 0xFF;
    dispatch_home("fill_bc", h);
    h.a = h.rd(0xCA8E);
    h.wr(0xC0D8, h.a);
    h.a = h.rd(0xCA8F);
    h.wr(0xC0D9, h.a);
    h.a = h.rd(0xCA90);
    h.wr(0xC0DA, h.a);
}

/// `$12:$6928`: reads `$C825`; calls `$12:$6938`, `$12:$695D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6928(h: &mut Home) {
    let mut pc: u16 = 0x6928;
    loop {
        match pc {
            0x6928 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x692D;
            }
            0x692D => {
                b12_695d(h);
                b12_6938(h);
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

/// `$12:$6938`: reads `$C8E9`; calls `$12:$40B4`, `$12:$40E5`, `$12:$41EF`, `$12:$4323`, `$12:$43C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6938(h: &mut Home) {
    b12_41ef(h);
    h.set_de(0x2E07);
    b12_40b4(h);
    h.set_de(0x724E);
    b12_40b4(h);
    b12_4323(h);
    h.set_de(0x69ED);
    h.b = 0x03;
    h.a = h.rd(0xC8E9);
    h.c = h.a;
    h.set_hl(0xC8E2);
    b12_43c0(h);
    b12_40e5(h);
}

/// `$12:$695D` (also entered at `$12:$6974`): reads `$C8E3`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$12:$4153`, `$12:$6974`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_695d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x695D;
    loop {
        match pc {
            0x695D => {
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
                b12_6974(h);
                b12_6974(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6995;
                    continue;
                }
                pc = 0x697B;
            }
            0x697B => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b12_4153(h);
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
            0x6995 => {
                h.b = 0x20;
                pc = 0x6997;
            }
            0x6997 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6997;
                    continue;
                }
                pc = 0x69A3;
            }
            0x69A3 => {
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

/// `$12:$6974`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$12:$4153`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6974(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6974;
    loop {
        match pc {
            0x6974 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6995;
                    continue;
                }
                pc = 0x697B;
            }
            0x697B => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b12_4153(h);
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
            0x6995 => {
                h.b = 0x20;
                pc = 0x6997;
            }
            0x6997 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6997;
                    continue;
                }
                pc = 0x69A3;
            }
            0x69A3 => {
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

/// `$12:$69AF`: reads `$C846`, `$C8E9`; calls home routines `$00:$1B2C`; calls `$12:$4241`, `$12:$695D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_69af(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x69AF;
    loop {
        match pc {
            0x69AF => {
                h.set_de(0x69ED);
                h.set_hl(0xC8E2);
                h.a = h.rd(0xC8E9);
                h.c = h.a;
                h.b = 0x03;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b12_4241(h);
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
                    pc = 0x69CE;
                    continue;
                }
                pc = 0x69CB;
            }
            0x69CB => {
                b12_695d(h);
                pc = 0x69CE;
            }
            0x69CE => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x69DB;
                    continue;
                }
                pc = 0x69D5;
            }
            0x69D5 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x69EC;
                continue;
            }
            0x69DB => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x69EC;
                    continue;
                }
                pc = 0x69E3;
            }
            0x69E3 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x69EC;
            }
            0x69EC => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$6A06`: reads `$C825`, `$C8DE`; calls home routines `$00:$1B2C`; calls `$12:$40B4`, `$12:$40E5`, `$12:$4323`, `$12:$43E2`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6a06(h: &mut Home) {
    let mut pc: u16 = 0x6A06;
    loop {
        match pc {
            0x6A06 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6A0B;
            }
            0x6A0B => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_de(0x6DCB);
                b12_40b4(h);
                b12_4323(h);
                h.set_de(0x6A62);
                h.a = h.rd(0xC8DE);
                b12_43e2(h);
                b12_40e5(h);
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

/// `$12:$6A2A`: reads `$C846`, `$C8DE`; writes `$C906`; calls home routines `$00:$1B2C`; calls `$12:$42CA`, `$12:$441F`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6a2a(h: &mut Home) {
    let mut pc: u16 = 0x6A2A;
    loop {
        match pc {
            0x6A2A => {
                h.set_de(0x6A62);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b12_42ca(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6A49;
                    continue;
                }
                pc = 0x6A3C;
            }
            0x6A3C => {
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC906, h.a);
                pc = 0x6A61;
                continue;
            }
            0x6A49 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6A61;
                    continue;
                }
                pc = 0x6A51;
            }
            0x6A51 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x6A3C;
                    continue;
                }
                pc = 0x6A5D;
            }
            0x6A5D => {
                h.set_hl(0xC906);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6A61;
            }
            0x6A61 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$6AE3`: reads `$C825`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6ae3(h: &mut Home) {
    let mut pc: u16 = 0x6AE3;
    loop {
        match pc {
            0x6AE3 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6AE8;
            }
            0x6AE8 => {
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

/// `$12:$6AED`: reads `$C825`; writes `$C906`; calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6aed(h: &mut Home) {
    let mut pc: u16 = 0x6AED;
    loop {
        match pc {
            0x6AED => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6AF2;
            }
            0x6AF2 => {
                h.set_hl(0x0001);
                b12_441f(h);
                h.a = 0x01;
                h.wr(0xC906, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$6B0E`: reads `$C903`, `$C904`, `$C907`, `$D9E1`; writes `$C903`, `$C904`, `$C907`; calls `$12:$441F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6b0e(h: &mut Home) {
    let mut pc: u16 = 0x6B0E;
    loop {
        match pc {
            0x6B0E => {
                h.set_hl(0xCA51);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x6B15;
            }
            0x6B15 => {
                h.a = h.rd(h.hl());
                h.cp(0x1E);
                if !h.zero {
                    pc = 0x6B1D;
                    continue;
                }
                pc = 0x6B1A;
            }
            0x6B1A => {
                h.wr(h.hl(), 0xFF);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x6B1D;
            }
            0x6B1D => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6B15;
                    continue;
                }
                pc = 0x6B21;
            }
            0x6B21 => {
                h.a = h.c;
                h.wr(0xC907, h.a);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6B77;
                    continue;
                }
                pc = 0x6B28;
            }
            0x6B28 => {
                h.a = h.rd(0xC903);
                h.l = h.a;
                h.a = h.rd(0xC904);
                h.h = h.a;
                h.a = h.rd(0xC907);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC903, h.a);
                h.a = h.h;
                h.wr(0xC904, h.a);
                h.a = h.l;
                h.sub(0xE7);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x03);
                h.h = h.a;
                if h.carry {
                    pc = 0x6B56;
                    continue;
                }
                pc = 0x6B4B;
            }
            0x6B4B => {
                h.set_hl(0x03E7);
                h.a = h.l;
                h.wr(0xC903, h.a);
                h.a = h.h;
                h.wr(0xC904, h.a);
                pc = 0x6B56;
            }
            0x6B56 => {
                h.set_hl(0x0305);
                h.call_out(0x0010);
                h.a = h.rd(0xD9E1);
                h.cp(0x04);
                if h.zero {
                    pc = 0x6B6C;
                    continue;
                }
                pc = 0x6B61;
            }
            0x6B61 => {
                h.set_hl(0x0001);
                b12_441f(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6B6C => {
                h.set_hl(0x000F);
                b12_441f(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6B77 => {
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

/// `$12:$6B7C`: reads `$C825`, `$C903`, `$C904`, `$C907`, `$D9E1`; writes `$C905`; calls home routines `$00:$0A7C`; calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6b7c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6B7C;
    loop {
        match pc {
            0x6B7C => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6B81;
            }
            0x6B81 => {
                h.a = h.rd(0xC903);
                h.c = h.a;
                h.a = h.rd(0xC904);
                h.b = h.a;
                h.set_hl(0xC180);
                dispatch_home("decimal_bc_trim", h);
                h.a = h.rd(0xD9E1);
                h.cp(0x04);
                if h.zero {
                    pc = 0x6BD0;
                    continue;
                }
                pc = 0x6B96;
            }
            0x6B96 => {
                h.a = h.rd(0xD9E1);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_hl(0x6D29);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                st.push(h.bc());
                h.set_hl(0xC190);
                dispatch_home("decimal_bc_trim", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(0xC903);
                h.l = h.a;
                h.a = h.rd(0xC904);
                h.h = h.a;
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                if h.carry {
                    pc = 0x6BCA;
                    continue;
                }
                pc = 0x6BBF;
            }
            0x6BBF => {
                h.set_hl(0x0002);
                b12_441f(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6BCA => {
                h.a = 0x04;
                h.wr(0xC905, h.a);
                return;
            }
            0x6BD0 => {
                h.a = h.rd(0xC907);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6BCA;
                    continue;
                }
                pc = 0x6BD6;
            }
            0x6BD6 => {
                h.a = h.rd(0xC907);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0xC180);
                dispatch_home("decimal_bc_trim", h);
                h.set_hl(0x0010);
                b12_441f(h);
                h.a = 0x04;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$6C90`: reads `$C825`, `$D9E1`; writes `$C905`; calls `$12:$441F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6c90(h: &mut Home) {
    let mut pc: u16 = 0x6C90;
    loop {
        match pc {
            0x6C90 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6C95;
            }
            0x6C95 => {
                h.a = h.rd(0xD9E1);
                h.set_hl(0x0002);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                b12_441f(h);
                h.a = 0x05;
                h.wr(0xC905, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$12:$6CAA`: reads `$C825`, `$C903`, `$C904`, `$D9E1`, `$DA18`; writes `$DA12`, `$DA13`; calls home routines `$00:$097A`, `$00:$0A7C`; calls `$12:$441F`; hands off to `$097A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6caa(h: &mut Home) {
    let mut pc: u16 = 0x6CAA;
    loop {
        match pc {
            0x6CAA => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6CAF;
            }
            0x6CAF => {
                h.a = h.rd(0xC903);
                h.c = h.a;
                h.a = h.rd(0xC904);
                h.b = h.a;
                h.set_hl(0xC180);
                dispatch_home("decimal_bc_trim", h);
                h.a = h.rd(0xD9E1);
                h.cp(0x04);
                if h.zero {
                    pc = 0x6D0F;
                    continue;
                }
                pc = 0x6CC4;
            }
            0x6CC4 => {
                h.a = h.rd(0xD9E1);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_hl(0x6D29);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.set_hl(0xC190);
                dispatch_home("decimal_bc_trim", h);
                h.a = h.rd(0xD9E1);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_hl(0x6D2B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.wr(0xDA12, h.a);
                h.a = h.b;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1400);
                h.call_out(0x0010);
                h.a = h.rd(0xDA18);
                h.l = h.a;
                h.h = 0x05;
                h.set_de(0xC1A0);
                h.call_out(0x097A);
                h.set_hl(0x000C);
                b12_441f(h);
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6D0F => {
                h.set_hl(0x0011);
                b12_441f(h);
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

/// `$12:$6D1A`: reads `$C825`; writes `$C905`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b12_6d1a(h: &mut Home) {
    let mut pc: u16 = 0x6D1A;
    loop {
        match pc {
            0x6D1A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6D1F;
            }
            0x6D1F => {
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

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b12_4003" => b12_4003(h),
        "b12_4027" => b12_4027(h),
        "b12_4028" => b12_4028(h),
        "b12_4035" => b12_4035(h),
        "b12_4044" => b12_4044(h),
        "b12_4058" => b12_4058(h),
        "b12_4061" => b12_4061(h),
        "b12_40b4" => b12_40b4(h),
        "b12_40e5" => b12_40e5(h),
        "b12_411a" => b12_411a(h),
        "b12_4153" => b12_4153(h),
        "b12_41ef" => b12_41ef(h),
        "b12_4221" => b12_4221(h),
        "b12_4241" => b12_4241(h),
        "b12_42ca" => b12_42ca(h),
        "b12_4323" => b12_4323(h),
        "b12_4328" => b12_4328(h),
        "b12_4387" => b12_4387(h),
        "b12_43c0" => b12_43c0(h),
        "b12_43e2" => b12_43e2(h),
        "b12_441f" => b12_441f(h),
        "b12_443b" => b12_443b(h),
        "b12_44b4" => b12_44b4(h),
        "b12_44cb" => b12_44cb(h),
        "b12_44e4" => b12_44e4(h),
        "b12_4540" => b12_4540(h),
        "b12_4550" => b12_4550(h),
        "b12_457f" => b12_457f(h),
        "b12_4588" => b12_4588(h),
        "b12_45ba" => b12_45ba(h),
        "b12_460b" => b12_460b(h),
        "b12_4621" => b12_4621(h),
        "b12_4643" => b12_4643(h),
        "b12_465c" => b12_465c(h),
        "b12_4682" => b12_4682(h),
        "b12_4691" => b12_4691(h),
        "b12_46fd" => b12_46fd(h),
        "b12_470c" => b12_470c(h),
        "b12_4748" => b12_4748(h),
        "b12_47b7" => b12_47b7(h),
        "b12_47c2" => b12_47c2(h),
        "b12_47d7" => b12_47d7(h),
        "b12_47ea" => b12_47ea(h),
        "b12_4841" => b12_4841(h),
        "b12_4864" => b12_4864(h),
        "b12_4888" => b12_4888(h),
        "b12_490a" => b12_490a(h),
        "b12_491a" => b12_491a(h),
        "b12_492f" => b12_492f(h),
        "b12_4942" => b12_4942(h),
        "b12_4993" => b12_4993(h),
        "b12_49a4" => b12_49a4(h),
        "b12_49ba" => b12_49ba(h),
        "b12_49e5" => b12_49e5(h),
        "b12_49ff" => b12_49ff(h),
        "b12_4a19" => b12_4a19(h),
        "b12_4a8f" => b12_4a8f(h),
        "b12_4a9a" => b12_4a9a(h),
        "b12_4aaf" => b12_4aaf(h),
        "b12_4ac2" => b12_4ac2(h),
        "b12_4b1e" => b12_4b1e(h),
        "b12_4b6b" => b12_4b6b(h),
        "b12_4b8f" => b12_4b8f(h),
        "b12_4bba" => b12_4bba(h),
        "b12_4c2b" => b12_4c2b(h),
        "b12_4c6d" => b12_4c6d(h),
        "b12_4cb7" => b12_4cb7(h),
        "b12_4ce5" => b12_4ce5(h),
        "b12_4d1f" => b12_4d1f(h),
        "b12_4d32" => b12_4d32(h),
        "b12_4d5d" => b12_4d5d(h),
        "b12_4d77" => b12_4d77(h),
        "b12_4db1" => b12_4db1(h),
        "b12_4e32" => b12_4e32(h),
        "b12_4e3d" => b12_4e3d(h),
        "b12_4e52" => b12_4e52(h),
        "b12_4e65" => b12_4e65(h),
        "b12_4ebc" => b12_4ebc(h),
        "b12_4f1b" => b12_4f1b(h),
        "b12_4f3f" => b12_4f3f(h),
        "b12_4f6a" => b12_4f6a(h),
        "b12_4fd5" => b12_4fd5(h),
        "b12_4fe5" => b12_4fe5(h),
        "b12_4ffa" => b12_4ffa(h),
        "b12_500d" => b12_500d(h),
        "b12_505f" => b12_505f(h),
        "b12_506d" => b12_506d(h),
        "b12_5083" => b12_5083(h),
        "b12_50ae" => b12_50ae(h),
        "b12_5120" => b12_5120(h),
        "b12_512b" => b12_512b(h),
        "b12_5140" => b12_5140(h),
        "b12_5153" => b12_5153(h),
        "b12_51ab" => b12_51ab(h),
        "b12_5210" => b12_5210(h),
        "b12_5234" => b12_5234(h),
        "b12_525f" => b12_525f(h),
        "b12_52cd" => b12_52cd(h),
        "b12_52d8" => b12_52d8(h),
        "b12_52ee" => b12_52ee(h),
        "b12_5313" => b12_5313(h),
        "b12_5326" => b12_5326(h),
        "b12_5339" => b12_5339(h),
        "b12_53a1" => b12_53a1(h),
        "b12_53ac" => b12_53ac(h),
        "b12_53c1" => b12_53c1(h),
        "b12_53d4" => b12_53d4(h),
        "b12_542d" => b12_542d(h),
        "b12_5450" => b12_5450(h),
        "b12_54af" => b12_54af(h),
        "b12_54c5" => b12_54c5(h),
        "b12_54d8" => b12_54d8(h),
        "b12_54e5" => b12_54e5(h),
        "b12_5504" => b12_5504(h),
        "b12_551d" => b12_551d(h),
        "b12_5551" => b12_5551(h),
        "b12_5581" => b12_5581(h),
        "b12_55be" => b12_55be(h),
        "b12_55fb" => b12_55fb(h),
        "b12_5650" => b12_5650(h),
        "b12_5670" => b12_5670(h),
        "b12_56a6" => b12_56a6(h),
        "b12_56ea" => b12_56ea(h),
        "b12_56fd" => b12_56fd(h),
        "b12_5751" => b12_5751(h),
        "b12_578c" => b12_578c(h),
        "b12_57d0" => b12_57d0(h),
        "b12_57ea" => b12_57ea(h),
        "b12_5880" => b12_5880(h),
        "b12_592b" => b12_592b(h),
        "b12_5951" => b12_5951(h),
        "b12_59a2" => b12_59a2(h),
        "b12_59c6" => b12_59c6(h),
        "b12_59e4" => b12_59e4(h),
        "b12_59f7" => b12_59f7(h),
        "b12_5a07" => b12_5a07(h),
        "b12_5a23" => b12_5a23(h),
        "b12_5a75" => b12_5a75(h),
        "b12_5a94" => b12_5a94(h),
        "b12_5ab4" => b12_5ab4(h),
        "b12_5aee" => b12_5aee(h),
        "b12_5b36" => b12_5b36(h),
        "b12_5b4f" => b12_5b4f(h),
        "b12_5b9d" => b12_5b9d(h),
        "b12_5c48" => b12_5c48(h),
        "b12_5c53" => b12_5c53(h),
        "b12_5c68" => b12_5c68(h),
        "b12_5c85" => b12_5c85(h),
        "b12_5cdf" => b12_5cdf(h),
        "b12_5d3f" => b12_5d3f(h),
        "b12_5d63" => b12_5d63(h),
        "b12_5d8e" => b12_5d8e(h),
        "b12_5dec" => b12_5dec(h),
        "b12_5dfe" => b12_5dfe(h),
        "b12_5e58" => b12_5e58(h),
        "b12_5e65" => b12_5e65(h),
        "b12_5e81" => b12_5e81(h),
        "b12_5ed2" => b12_5ed2(h),
        "b12_5f29" => b12_5f29(h),
        "b12_5fb3" => b12_5fb3(h),
        "b12_5fde" => b12_5fde(h),
        "b12_5ff7" => b12_5ff7(h),
        "b12_601b" => b12_601b(h),
        "b12_6037" => b12_6037(h),
        "b12_604c" => b12_604c(h),
        "b12_6052" => b12_6052(h),
        "b12_606f" => b12_606f(h),
        "b12_60cc" => b12_60cc(h),
        "b12_60d1" => b12_60d1(h),
        "b12_60f0" => b12_60f0(h),
        "b12_60f3" => b12_60f3(h),
        "b12_6133" => b12_6133(h),
        "b12_6138" => b12_6138(h),
        "b12_614e" => b12_614e(h),
        "b12_616e" => b12_616e(h),
        "b12_6184" => b12_6184(h),
        "b12_61a0" => b12_61a0(h),
        "b12_61b8" => b12_61b8(h),
        "b12_6234" => b12_6234(h),
        "b12_6242" => b12_6242(h),
        "b12_629f" => b12_629f(h),
        "b12_62af" => b12_62af(h),
        "b12_62ce" => b12_62ce(h),
        "b12_62ed" => b12_62ed(h),
        "b12_632a" => b12_632a(h),
        "b12_63ac" => b12_63ac(h),
        "b12_63bd" => b12_63bd(h),
        "b12_63d0" => b12_63d0(h),
        "b12_6456" => b12_6456(h),
        "b12_648f" => b12_648f(h),
        "b12_64a5" => b12_64a5(h),
        "b12_6544" => b12_6544(h),
        "b12_657a" => b12_657a(h),
        "b12_65a8" => b12_65a8(h),
        "b12_65cb" => b12_65cb(h),
        "b12_67c0" => b12_67c0(h),
        "b12_6850" => b12_6850(h),
        "b12_68a0" => b12_68a0(h),
        "b12_68a5" => b12_68a5(h),
        "b12_68c4" => b12_68c4(h),
        "b12_68f2" => b12_68f2(h),
        "b12_6903" => b12_6903(h),
        "b12_690a" => b12_690a(h),
        "b12_6928" => b12_6928(h),
        "b12_6938" => b12_6938(h),
        "b12_695d" => b12_695d(h),
        "b12_6974" => b12_6974(h),
        "b12_69af" => b12_69af(h),
        "b12_6a06" => b12_6a06(h),
        "b12_6a2a" => b12_6a2a(h),
        "b12_6ae3" => b12_6ae3(h),
        "b12_6aed" => b12_6aed(h),
        "b12_6b0e" => b12_6b0e(h),
        "b12_6b7c" => b12_6b7c(h),
        "b12_6c90" => b12_6c90(h),
        "b12_6caa" => b12_6caa(h),
        "b12_6d1a" => b12_6d1a(h),
        _ => return false,
    }
    true
}
