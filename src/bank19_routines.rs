//! Bank `$19` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank19.py` runs each routine against the ROM bytes.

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

/// `$19:$4003`: reads `$C905`; dispatches through `rst $00` jump tables of 5 entries; calls `$19:$4011`, `$19:$4074`, `$19:$4249`, `$19:$4364`, `$19:$4443`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4003(h: &mut Home) {
    let mut pc: u16 = 0x4003;
    loop {
        match pc {
            0x4003 => {
                h.a = h.rd(0xC905);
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
            0x4011 => {
                b19_4011(h);
                return;
            }
            0x4074 => {
                b19_4074(h);
                return;
            }
            0x4249 => {
                b19_4249(h);
                return;
            }
            0x4364 => {
                b19_4364(h);
                return;
            }
            0x4443 => {
                b19_4443(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$19:$4011`: reads `$C969`; calls `$19:$4492`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4011(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4011;
    loop {
        match pc {
            0x4011 => {
                h.b = 0x10;
                h.c = 0x00;
                pc = 0x4015;
            }
            0x4015 => {
                st.push(h.bc());
                h.set_hl(0x4054);
                h.a = h.c;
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
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                h.a = 0xF0;
                if h.zero {
                    pc = 0x4047;
                    continue;
                }
                pc = 0x402C;
            }
            0x402C => {
                h.set_de(0xC950);
                h.a = h.c;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                h.a = 0xF0;
                if h.zero {
                    pc = 0x4047;
                    continue;
                }
                pc = 0x403C;
            }
            0x403C => {
                h.set_de(0xC940);
                h.a = h.c;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                pc = 0x4047;
            }
            0x4047 => {
                b19_4492(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4015;
                    continue;
                }
                pc = 0x404F;
            }
            0x404F => {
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

/// `$19:$4074`: reads `$C0A0`, `$C0A1`, `$C846`, `$C939`, `$C93A`, `$C960`, `$C964`, `$C965` ...; writes `$FFC5`; calls home routines `$00:$20AD`; calls `$19:$4221`, `$19:$4269`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4074(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4074;
    loop {
        match pc {
            0x4074 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x413E;
                    continue;
                }
                pc = 0x407B;
            }
            0x407B => {
                h.set_hl(0xCA51);
                h.b = 0x14;
                pc = 0x4080;
            }
            0x4080 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x26);
                if h.zero {
                    pc = 0x408A;
                    continue;
                }
                pc = 0x4085;
            }
            0x4085 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4080;
                    continue;
                }
                pc = 0x4088;
            }
            0x4088 => {
                pc = 0x40E8;
                continue;
            }
            0x408A => {
                b19_4269(h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x88;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x08;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x03;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC966);
                h.l = h.a;
                h.a = h.rd(0xC967);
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
                h.a = h.rd(0xFFBB);
                h.b = h.a;
                h.a = h.l;
                h.sub(h.b);
                h.add(0x04);
                h.cp(0x20);
                if !h.carry {
                    pc = 0x40E4;
                    continue;
                }
                pc = 0x40C3;
            }
            0x40C3 => {
                h.a = h.rd(0xC964);
                h.l = h.a;
                h.a = h.rd(0xC965);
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
                h.a = h.rd(0xFFB7);
                h.b = h.a;
                h.a = h.l;
                h.sub(h.b);
                h.sub(0x84);
                if h.carry {
                    pc = 0x40E4;
                    continue;
                }
                pc = 0x40DC;
            }
            0x40DC => {
                h.cp(0x20);
                if !h.carry {
                    pc = 0x40E4;
                    continue;
                }
                pc = 0x40E0;
            }
            0x40E0 => {
                h.a = 0x68;
                h.wr(0xFFC5, h.a);
                pc = 0x40E4;
            }
            0x40E4 => {
                h.set_hl(0x0401);
                h.call_out(0x0010);
                pc = 0x40E8;
            }
            0x40E8 => {
                h.set_hl(0xFFC3);
                h.a = 0x4B;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x3C;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xA9;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(0x0401);
                h.call_out(0x0010);
                h.a = h.rd(0xC960);
                h.set_hl(0xC950);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x413E;
                    continue;
                }
                pc = 0x4117;
            }
            0x4117 => {
                h.a = h.rd(0xC964);
                h.e = h.a;
                h.a = h.rd(0xC965);
                h.d = h.a;
                h.a = h.e;
                h.sub(0x10);
                h.e = h.a;
                h.a = h.d;
                h.sbc(0x00);
                h.d = h.a;
                h.a = h.rd(0xC966);
                h.c = h.a;
                h.a = h.rd(0xC967);
                h.b = h.a;
                h.a = h.c;
                h.sub(0x10);
                h.c = h.a;
                h.a = h.b;
                h.sbc(0x00);
                h.b = h.a;
                b19_4221(h);
                h.set_hl(0x0400);
                h.call_out(0x0010);
                pc = 0x413E;
            }
            0x413E => {
                h.set_hl(0xFFC3);
                h.a = 0x08;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x08;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(0x0401);
                h.call_out(0x0010);
                h.set_hl(0xC0A0);
                h.a = h.rd(0xC939);
                h.c = h.a;
                h.b = 0x00;
                h.set_bc(h.bc().wrapping_add(1));
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.a = h.rd(0xC0A0);
                h.cp(0xF0);
                if h.zero {
                    pc = 0x4193;
                    continue;
                }
                pc = 0x4171;
            }
            0x4171 => {
                h.and(0x0F);
                let v = h.a;
                h.add(v);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x28;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x08;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(0x0401);
                h.call_out(0x0010);
                pc = 0x4193;
            }
            0x4193 => {
                h.a = h.rd(0xC0A1);
                h.and(0x0F);
                let v = h.a;
                h.add(v);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x30;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x08;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(0x0401);
                h.call_out(0x0010);
                h.set_hl(0xC0A0);
                h.a = h.rd(0xC93A);
                h.c = h.a;
                h.b = 0x00;
                h.set_bc(h.bc().wrapping_sub(1));
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.a = h.rd(0xC0A0);
                h.cp(0xF0);
                if h.zero {
                    pc = 0x41EE;
                    continue;
                }
                pc = 0x41CC;
            }
            0x41CC => {
                h.and(0x0F);
                let v = h.a;
                h.add(v);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x40;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x08;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(0x0401);
                h.call_out(0x0010);
                pc = 0x41EE;
            }
            0x41EE => {
                h.a = h.rd(0xC0A1);
                h.and(0x0F);
                let v = h.a;
                h.add(v);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xFFC3);
                h.a = 0x48;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x08;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(0x0401);
                h.call_out(0x0010);
                h.a = h.rd(0xC846);
                h.and(0xF7);
                if h.zero {
                    pc = 0x4220;
                    continue;
                }
                pc = 0x421A;
            }
            0x421A => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4220;
                continue;
            }
            0x4220 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$19:$4221`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4221(h: &mut Home) {
    let v = h.d;
    let v = h.srl(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    let v = h.d;
    let v = h.srl(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    let v = h.b;
    let v = h.srl(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.b;
    let v = h.srl(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    h.set_hl(0xFFC3);
    h.a = h.e;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.d;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.c;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.b;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xAC;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$19:$4249`: reads `$FFBF`, `$FFC0`, `$FFC1`, `$FFC2`; writes `$FFB7`, `$FFB8`, `$FFBB`, `$FFBC`; calls `$19:$4426`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4249(h: &mut Home) {
    b19_4426(h);
    h.a = h.rd(0xFFBF);
    h.l = h.a;
    h.a = h.rd(0xFFC0);
    h.h = h.a;
    h.a = h.l;
    h.wr(0xFFB7, h.a);
    h.a = h.h;
    h.wr(0xFFB8, h.a);
    h.a = h.rd(0xFFC1);
    h.l = h.a;
    h.a = h.rd(0xFFC2);
    h.h = h.a;
    h.a = h.l;
    h.wr(0xFFBB, h.a);
    h.a = h.h;
    h.wr(0xFFBC, h.a);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$19:$4269`: reads `$C964`, `$C965`, `$C966`, `$C967`, `$FF92`, `$FF93`, `$FF95`, `$FF96`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4269(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4269;
    loop {
        match pc {
            0x4269 => {
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.and(0xF0);
                h.l = h.a;
                h.a = h.rd(0xC966);
                h.e = h.a;
                h.a = h.rd(0xC967);
                h.d = h.a;
                h.a = h.e;
                h.and(0xF0);
                h.e = h.a;
                h.a = h.l;
                h.sub(h.e);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.d);
                h.h = h.a;
                if !h.carry {
                    pc = 0x4291;
                    continue;
                }
                pc = 0x4287;
            }
            0x4287 => {
                h.a = h.l;
                h.a = !h.a;
                h.add(0x01);
                h.l = h.a;
                h.a = h.h;
                h.a = !h.a;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x4291;
            }
            0x4291 => {
                h.a = h.rd(0xFF92);
                h.e = h.a;
                h.a = h.rd(0xFF93);
                h.d = h.a;
                h.a = h.e;
                h.and(0xF0);
                h.e = h.a;
                h.a = h.rd(0xC964);
                h.c = h.a;
                h.a = h.rd(0xC965);
                h.b = h.a;
                h.a = h.c;
                h.and(0xF0);
                h.c = h.a;
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                if !h.carry {
                    pc = 0x42B9;
                    continue;
                }
                pc = 0x42AF;
            }
            0x42AF => {
                h.a = h.e;
                h.a = !h.a;
                h.add(0x01);
                h.e = h.a;
                h.a = h.d;
                h.a = !h.a;
                h.adc(0x00);
                h.d = h.a;
                pc = 0x42B9;
            }
            0x42B9 => {
                st.push(h.hl());
                st.push(h.de());
                h.a = h.h;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42DE;
                    continue;
                }
                pc = 0x42BF;
            }
            0x42BF => {
                h.a = h.d;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42DE;
                    continue;
                }
                pc = 0x42C3;
            }
            0x42C3 => {
                h.a = h.l;
                h.cp(0x20);
                if !h.zero {
                    pc = 0x42D1;
                    continue;
                }
                pc = 0x42C8;
            }
            0x42C8 => {
                h.a = h.e;
                h.cp(0x50);
                if h.carry {
                    pc = 0x42DE;
                    continue;
                }
                pc = 0x42CD;
            }
            0x42CD => {
                h.b = 0x00;
                pc = 0x42FE;
                continue;
            }
            0x42D1 => {
                h.cp(0x10);
                if !h.zero {
                    pc = 0x42DE;
                    continue;
                }
                pc = 0x42D5;
            }
            0x42D5 => {
                h.a = h.e;
                h.cp(0x30);
                if h.carry {
                    pc = 0x42DE;
                    continue;
                }
                pc = 0x42DA;
            }
            0x42DA => {
                h.b = 0x00;
                pc = 0x42FE;
                continue;
            }
            0x42DE => {
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.rd(0xC966);
                h.e = h.a;
                h.a = h.rd(0xC967);
                h.d = h.a;
                h.a = h.l;
                h.sub(h.e);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.d);
                h.h = h.a;
                h.b = 0x06;
                if h.carry {
                    pc = 0x42FE;
                    continue;
                }
                pc = 0x42F6;
            }
            0x42F6 => {
                h.a = h.h;
                h.or(h.l);
                h.b = 0x03;
                if !h.zero {
                    pc = 0x42FE;
                    continue;
                }
                pc = 0x42FC;
            }
            0x42FC => {
                h.b = 0x00;
                pc = 0x42FE;
            }
            0x42FE => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.h;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4323;
                    continue;
                }
                pc = 0x4304;
            }
            0x4304 => {
                h.a = h.d;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4323;
                    continue;
                }
                pc = 0x4308;
            }
            0x4308 => {
                h.a = h.e;
                h.cp(0x20);
                if !h.zero {
                    pc = 0x4316;
                    continue;
                }
                pc = 0x430D;
            }
            0x430D => {
                h.a = h.l;
                h.cp(0x50);
                if h.carry {
                    pc = 0x4323;
                    continue;
                }
                pc = 0x4312;
            }
            0x4312 => {
                h.a = 0x00;
                pc = 0x4343;
                continue;
            }
            0x4316 => {
                h.cp(0x10);
                if !h.zero {
                    pc = 0x4323;
                    continue;
                }
                pc = 0x431A;
            }
            0x431A => {
                h.a = h.l;
                h.cp(0x30);
                if h.carry {
                    pc = 0x4323;
                    continue;
                }
                pc = 0x431F;
            }
            0x431F => {
                h.a = 0x00;
                pc = 0x4343;
                continue;
            }
            0x4323 => {
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                h.a = h.rd(0xC964);
                h.e = h.a;
                h.a = h.rd(0xC965);
                h.d = h.a;
                h.a = h.l;
                h.sub(h.e);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.d);
                h.h = h.a;
                h.a = 0x02;
                if h.carry {
                    pc = 0x4343;
                    continue;
                }
                pc = 0x433B;
            }
            0x433B => {
                h.a = h.h;
                h.or(h.l);
                h.a = 0x01;
                if !h.zero {
                    pc = 0x4343;
                    continue;
                }
                pc = 0x4341;
            }
            0x4341 => {
                h.a = 0x00;
                pc = 0x4343;
            }
            0x4343 => {
                h.add(h.b);
                h.set_hl(0x434E);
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

/// `$19:$4357`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4357(h: &mut Home) {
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

/// `$19:$4364`: reads `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFB7`, `$FFBB`; writes `$C909`, `$C90A`, `$FFB7`, `$FFB8`, `$FFBB`, `$FFBC`; calls home routines `$00:$12C7`, `$00:$1577`; calls `$19:$4357`, `$19:$4426`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4364(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xFFB7, h.a);
    h.wr(0xFFB8, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xFFBB, h.a);
    h.wr(0xFFBC, h.a);
    h.set_hl(0xFFB7);
    b19_4357(h);
    h.set_hl(0xFFBB);
    b19_4357(h);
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
    h.set_de(0x281C);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_de(0x281F);
    h.set_hl(0x8900);
    h.call_out(0x1577);
    h.set_de(0x281D);
    h.set_hl(0x8A90);
    h.call_out(0x1577);
    h.set_de(0x281E);
    h.set_hl(0x8AC0);
    h.call_out(0x1577);
    h.set_de(0x2E23);
    h.set_hl(0x8B00);
    h.call_out(0x1577);
    h.a = h.rd(0xFF92);
    h.l = h.a;
    h.a = h.rd(0xFF93);
    h.h = h.a;
    h.a = h.l;
    h.sub(0x08);
    h.l = h.a;
    h.a = h.h;
    h.sbc(0x00);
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
    h.a = h.l;
    h.sub(0x50);
    h.l = h.a;
    h.a = h.h;
    h.sbc(0x00);
    h.h = h.a;
    h.a = h.l;
    h.wr(0xFFB7, h.a);
    h.a = h.h;
    h.wr(0xFFB8, h.a);
    h.a = h.rd(0xFF95);
    h.l = h.a;
    h.a = h.rd(0xFF96);
    h.h = h.a;
    h.a = h.l;
    h.sub(0x09);
    h.l = h.a;
    h.a = h.h;
    h.sbc(0x00);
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
    h.a = h.l;
    h.sub(0x40);
    h.l = h.a;
    h.a = h.h;
    h.sbc(0x00);
    h.h = h.a;
    h.a = h.l;
    h.wr(0xFFBB, h.a);
    h.a = h.h;
    h.wr(0xFFBC, h.a);
    b19_4426(h);
    h.set_hl(0x170A);
    h.call_out(0x0010);
    h.set_hl(0xC905);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$19:$4426`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4426(h: &mut Home) {
    let mut pc: u16 = 0x4426;
    loop {
        match pc {
            0x4426 => {
                h.set_hl(0x9800);
                h.b = 0x00;
                pc = 0x442B;
            }
            0x442B => {
                h.a = 0xE0;
                dispatch_home("vram_store_inc", h);
                h.a = 0xE0;
                dispatch_home("vram_store_inc", h);
                h.a = 0xE0;
                dispatch_home("vram_store_inc", h);
                h.a = 0xE0;
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x442B;
                    continue;
                }
                pc = 0x4442;
            }
            0x4442 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$19:$4443`: writes `$C905`, `$FFB6`; calls home routines `$00:$25F1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4443(h: &mut Home) {
    h.a = 0xFF;
    h.wr(0xFFB6, h.a);
    h.set_hl(0x0B02);
    h.call_out(0x0010);
    dispatch_home("draw_panel", h);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 3);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
}

/// `$19:$4458`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4458(h: &mut Home) {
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

/// `$19:$4467`: reads `$C909`, `$C90A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4467(h: &mut Home) {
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

/// `$19:$447B`: calls `$19:$4458`, `$19:$4467`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_447b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x447B;
    loop {
        match pc {
            0x447B => {
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                b19_4467(h);
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x4490;
                    continue;
                }
                pc = 0x4489;
            }
            0x4489 => {
                h.b = h.a;
                pc = 0x448A;
            }
            0x448A => {
                b19_4458(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x448A;
                    continue;
                }
                pc = 0x4490;
            }
            0x4490 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$19:$4492` (also entered at `$19:$44CB`): reads `$C93F`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1DBE`; calls `$19:$447B`, `$19:$44CB`, `$19:$44F5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_4492(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4492;
    loop {
        match pc {
            0x4492 => {
                st.push(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.l = h.a;
                h.h = 0x00;
                h.set_de(0x4500);
                h.a = h.rd(0xC93F);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x44A8;
                    continue;
                }
                pc = 0x44A5;
            }
            0x44A5 => {
                h.set_de(0x4520);
                pc = 0x44A8;
            }
            0x44A8 => {
                let v = h.hl();
                h.add_hl(v);
                let v = h.de();
                h.add_hl(v);
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.and(0x0F);
                h.c = 0x14;
                dispatch_home("mul_a_c", h);
                let v = h.de();
                h.add_hl(v);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                b19_447b(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                b19_44cb(h);
                b19_44cb(h);
                b19_44cb(h);
                b19_44f5(h);
                b19_44f5(h);
                b19_44f5(h);
                b19_44f5(h);
                b19_44f5(h);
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
                return;
            }
            _ => return,
        }
    }
}

/// `$19:$44CB`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$19:$44F5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_44cb(h: &mut Home) {
    b19_44f5(h);
    b19_44f5(h);
    b19_44f5(h);
    b19_44f5(h);
    b19_44f5(h);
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
}

/// `$19:$44F5`: calls home routines `$00:$1AAD`; calls `$19:$4458`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b19_44f5(h: &mut Home) {
    h.a = h.rd(h.de());
    h.or(0x80);
    h.set_de(h.de().wrapping_add(1));
    dispatch_home("vram_store", h);
    b19_4458(h);
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b19_4003" => b19_4003(h),
        "b19_4011" => b19_4011(h),
        "b19_4074" => b19_4074(h),
        "b19_4221" => b19_4221(h),
        "b19_4249" => b19_4249(h),
        "b19_4269" => b19_4269(h),
        "b19_4357" => b19_4357(h),
        "b19_4364" => b19_4364(h),
        "b19_4426" => b19_4426(h),
        "b19_4443" => b19_4443(h),
        "b19_4458" => b19_4458(h),
        "b19_4467" => b19_4467(h),
        "b19_447b" => b19_447b(h),
        "b19_4492" => b19_4492(h),
        "b19_44cb" => b19_44cb(h),
        "b19_44f5" => b19_44f5(h),
        _ => return false,
    }
    true
}
