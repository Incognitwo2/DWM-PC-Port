//! Bank `$17` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank17.py` runs each routine against the ROM bytes.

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

/// `$17:$401D`: reads `$C81D`, `$C925`, `$C93F`, `$C968`, `$C969`; calls `$17:$4102`, `$17:$46A1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_401d(h: &mut Home) {
    let mut pc: u16 = 0x401D;
    loop {
        match pc {
            0x401D => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4022;
            }
            0x4022 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4064;
                    continue;
                }
                pc = 0x4029;
            }
            0x4029 => {
                h.set_hl(0x476F);
                h.a = h.rd(0xC968);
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
                h.a = h.rd(0xC925);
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
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.c = 0x00;
                h.b = 0x04;
                b17_46a1(h);
                b17_4102(h);
                return;
            }
            0x4064 => {
                h.set_de(0x5215);
                h.a = h.rd(0xC93F);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x4071;
                    continue;
                }
                pc = 0x406E;
            }
            0x406E => {
                h.set_de(0x5415);
                pc = 0x4071;
            }
            0x4071 => {
                h.a = h.rd(0xC925);
                h.set_hl(0xC940);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.de();
                h.add_hl(v);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.set_hl(0x51F5);
                h.a = h.rd(0xC968);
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
                h.c = 0x00;
                h.b = 0x04;
                b17_46a1(h);
                b17_4102(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$409E`: reads `$C925`, `$C93F`, `$C968`, `$C969`; calls home routines `$00:$14CF`; hands off to `$14CF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_409e(h: &mut Home) {
    let mut pc: u16 = 0x409E;
    loop {
        match pc {
            0x409E => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x40DA;
                    continue;
                }
                pc = 0x40A5;
            }
            0x40A5 => {
                h.set_hl(0x476F);
                h.a = h.rd(0xC968);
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
                h.a = h.rd(0xC925);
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
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(0xC200);
                h.call_out(0x14CF);
                return;
            }
            0x40DA => {
                h.set_de(0x5215);
                h.a = h.rd(0xC93F);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x40E7;
                    continue;
                }
                pc = 0x40E4;
            }
            0x40E4 => {
                h.set_de(0x5415);
                pc = 0x40E7;
            }
            0x40E7 => {
                h.a = h.rd(0xC925);
                h.set_hl(0xC940);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.de();
                h.add_hl(v);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.set_hl(0xC200);
                h.call_out(0x14CF);
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$4102`: reads `$C7D1`, `$C7D2`, `$C7D5`, `$C7D6`, `$C81D`; writes `$C799`, `$C79A`, `$C79D`, `$C79E`, `$C7A1`, `$C7A2`, `$C7A5`, `$C7A6` ...; calls `$17:$46A1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4102(h: &mut Home) {
    let mut pc: u16 = 0x4102;
    loop {
        match pc {
            0x4102 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4107;
            }
            0x4107 => {
                h.set_hl(0x5655);
                h.c = 0x07;
                h.b = 0x01;
                b17_46a1(h);
                h.a = h.rd(0xC7D1);
                h.l = h.a;
                h.a = h.rd(0xC7D2);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC799, h.a);
                h.a = h.h;
                h.wr(0xC79A, h.a);
                h.a = h.l;
                h.wr(0xC7A1, h.a);
                h.a = h.h;
                h.wr(0xC7A2, h.a);
                h.a = h.l;
                h.wr(0xC7A9, h.a);
                h.a = h.h;
                h.wr(0xC7AA, h.a);
                h.a = h.l;
                h.wr(0xC7B1, h.a);
                h.a = h.h;
                h.wr(0xC7B2, h.a);
                h.a = h.l;
                h.wr(0xC7B9, h.a);
                h.a = h.h;
                h.wr(0xC7BA, h.a);
                h.a = h.l;
                h.wr(0xC7C1, h.a);
                h.a = h.h;
                h.wr(0xC7C2, h.a);
                h.a = h.l;
                h.wr(0xC7C9, h.a);
                h.a = h.h;
                h.wr(0xC7CA, h.a);
                h.a = h.rd(0xC7D5);
                h.l = h.a;
                h.a = h.rd(0xC7D6);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC79D, h.a);
                h.a = h.h;
                h.wr(0xC79E, h.a);
                h.a = h.l;
                h.wr(0xC7A5, h.a);
                h.a = h.h;
                h.wr(0xC7A6, h.a);
                h.a = h.l;
                h.wr(0xC7AD, h.a);
                h.a = h.h;
                h.wr(0xC7AE, h.a);
                h.a = h.l;
                h.wr(0xC7B5, h.a);
                h.a = h.h;
                h.wr(0xC7B6, h.a);
                h.a = h.l;
                h.wr(0xC7BD, h.a);
                h.a = h.h;
                h.wr(0xC7BE, h.a);
                h.a = h.l;
                h.wr(0xC7C5, h.a);
                h.a = h.h;
                h.wr(0xC7C6, h.a);
                h.a = h.l;
                h.wr(0xC7CD, h.a);
                h.a = h.h;
                h.wr(0xC7CE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$41C0`: reads `$C81D`; calls `$17:$46BF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_41c0(h: &mut Home) {
    let mut pc: u16 = 0x41C0;
    loop {
        match pc {
            0x41C0 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x41C5;
            }
            0x41C5 => {
                h.set_hl(0x5615);
                h.c = 0x00;
                h.b = 0x08;
                b17_46bf(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$41D0`: reads `$C81D`, `$C81E`, `$C81F`, `$C820`, `$C821`, `$FFB7`, `$FFBB`; writes `$FF4F`; calls home routines `$00:$1AA6`, `$00:$1AAD`; calls `$17:$4102`, `$17:$4265`, `$17:$46A1`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_41d0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x41D0;
    loop {
        match pc {
            0x41D0 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x41D5;
            }
            0x41D5 => {
                h.a = h.rd(0xC81E);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0xFD);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x62);
                h.h = h.a;
                h.a = h.rd(0xC81F);
                h.c = h.a;
                h.b = 0x01;
                b17_46a1(h);
                b17_4102(h);
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x41F7;
            }
            0x41F7 => {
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
                h.a = h.rd(0xC820);
                h.c = h.a;
                h.a = h.rd(0xC821);
                h.b = h.a;
                h.a = h.c;
                h.and(0xE0);
                h.c = h.a;
                let v = h.bc();
                h.add_hl(v);
                let v = h.h & !(1 << 2);
                h.h = v;
                h.a = h.rd(0xC820);
                h.and(0x1F);
                h.b = h.a;
                pc = 0x4229;
            }
            0x4229 => {
                b17_4265(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4229;
                    continue;
                }
                pc = 0x422F;
            }
            0x422F => {
                h.call_out(0x1AA6);
                h.a = 0x01;
                h.wr(0xFF4F, h.a);
                h.c = 0x06;
                pc = 0x423A;
            }
            0x423A => {
                h.b = 0x06;
                st.push(h.hl());
                pc = 0x423D;
            }
            0x423D => {
                h.a = h.rd(0xC81F);
                dispatch_home("vram_store", h);
                b17_4265(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x423D;
                    continue;
                }
                pc = 0x4249;
            }
            0x4249 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.and(0x03);
                h.or(0x98);
                h.h = h.a;
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x423A;
                    continue;
                }
                pc = 0x425B;
            }
            0x425B => {
                h.call_out(0x1AA6);
                h.a = 0x00;
                h.wr(0xFF4F, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$4265`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4265(h: &mut Home) {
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

/// `$17:$4272`: reads `$C81D`, `$C89B`, `$C89C`; writes `$C89E`, `$C89F`, `$FF68`, `$FF6A`; calls home routines `$00:$1AA6`; calls `$17:$42AC`, `$17:$4376`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4272(h: &mut Home) {
    let mut pc: u16 = 0x4272;
    loop {
        match pc {
            0x4272 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4277;
            }
            0x4277 => {
                h.set_hl(0xC89E);
                h.a = h.rd(0xC89B);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4341;
                    continue;
                }
                pc = 0x4281;
            }
            0x4281 => {
                h.call_out(0x1AA6);
                h.a = 0x80;
                h.wr(0xFF68, h.a);
                h.set_hl(0xC797);
                b17_42ac(h);
                b17_42ac(h);
                b17_42ac(h);
                b17_42ac(h);
                b17_42ac(h);
                b17_42ac(h);
                b17_42ac(h);
                b17_42ac(h);
                h.a = h.rd(0xC89B);
                h.wr(0xC89E, h.a);
                pc = 0x4341;
                continue;
            }
            0x4341 => {
                h.set_hl(0xC89F);
                h.a = h.rd(0xC89C);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x440B;
                    continue;
                }
                pc = 0x434B;
            }
            0x434B => {
                h.call_out(0x1AA6);
                h.a = 0x80;
                h.wr(0xFF6A, h.a);
                h.set_hl(0xC7D7);
                b17_4376(h);
                b17_4376(h);
                b17_4376(h);
                b17_4376(h);
                b17_4376(h);
                b17_4376(h);
                b17_4376(h);
                b17_4376(h);
                h.a = h.rd(0xC89C);
                h.wr(0xC89F, h.a);
                pc = 0x440B;
                continue;
            }
            0x440B => {
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$42AC`: reads `$C89B`; writes `$FF69`; calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_42ac(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.a = h.rd(0xC89B);
    h.and(0x03);
    h.set_de(0x440C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x1AA6);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFF69, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xFF69, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    st.push(h.hl());
    h.a = h.rd(0xC89B);
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.and(0x03);
    h.set_de(0x440C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x1AA6);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFF69, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xFF69, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    st.push(h.hl());
    h.a = h.rd(0xC89B);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    h.set_de(0x440C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x1AA6);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFF69, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xFF69, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    st.push(h.hl());
    h.a = h.rd(0xC89B);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.and(0x03);
    h.set_de(0x440C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x1AA6);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFF69, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xFF69, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.add(0x08);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
}

/// `$17:$4376`: reads `$C89C`; writes `$FF6B`; calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4376(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.a = h.rd(0xC89C);
    h.and(0x03);
    h.set_de(0x440C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x1AA6);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFF6B, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xFF6B, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    st.push(h.hl());
    h.a = h.rd(0xC89C);
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.and(0x03);
    h.set_de(0x440C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x1AA6);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFF6B, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xFF6B, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    st.push(h.hl());
    h.a = h.rd(0xC89C);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    h.set_de(0x440C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x1AA6);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFF6B, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xFF6B, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    st.push(h.hl());
    h.a = h.rd(0xC89C);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.and(0x03);
    h.set_de(0x440C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.call_out(0x1AA6);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xFF6B, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xFF6B, h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.l;
    h.add(0x08);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
}

/// `$17:$44D8`: writes `$FF68`, `$FF6A`; calls home routines `$00:$1AA6`; calls `$17:$4521`, `$17:$4552`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_44d8(h: &mut Home) {
    h.call_out(0x1AA6);
    h.a = 0x80;
    h.wr(0xFF68, h.a);
    h.set_hl(0xC797);
    b17_4552(h);
    b17_4552(h);
    b17_4552(h);
    b17_4552(h);
    b17_4552(h);
    b17_4552(h);
    b17_4552(h);
    b17_4552(h);
    h.call_out(0x1AA6);
    h.a = 0x80;
    h.wr(0xFF6A, h.a);
    h.set_hl(0xC7D7);
    b17_4521(h);
    b17_4521(h);
    b17_4521(h);
    b17_4521(h);
    b17_4521(h);
    b17_4521(h);
    b17_4521(h);
    b17_4521(h);
}

/// `$17:$4521` (also entered at `$17:$452A`): reads `$C856`; writes `$FF6B`; calls home routines `$00:$1AA6`; calls `$17:$452A`, `$17:$457F`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4521(h: &mut Home) {
    b17_452a(h);
    b17_452a(h);
    b17_452a(h);
    h.a = h.rd(0xC856);
    h.d = h.a;
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(0x0000);
    b17_457f(h);
    b17_457f(h);
    b17_457f(h);
    let v = h.b;
    let v = h.rr(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.d;
    let v = h.rr(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    h.call_out(0x1AA6);
    h.a = h.e;
    h.wr(0xFF6B, h.a);
    h.a = h.d;
    h.wr(0xFF6B, h.a);
}

/// `$17:$452A`: reads `$C856`; writes `$FF6B`; calls home routines `$00:$1AA6`; calls `$17:$457F`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_452a(h: &mut Home) {
    h.a = h.rd(0xC856);
    h.d = h.a;
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(0x0000);
    b17_457f(h);
    b17_457f(h);
    b17_457f(h);
    let v = h.b;
    let v = h.rr(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.d;
    let v = h.rr(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    h.call_out(0x1AA6);
    h.a = h.e;
    h.wr(0xFF6B, h.a);
    h.a = h.d;
    h.wr(0xFF6B, h.a);
}

/// `$17:$4552` (also entered at `$17:$455B`): writes `$FF69`; calls home routines `$00:$1AA6`; calls `$17:$455B`, `$17:$457F`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4552(h: &mut Home) {
    b17_455b(h);
    b17_455b(h);
    b17_455b(h);
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(0x0000);
    b17_457f(h);
    b17_457f(h);
    b17_457f(h);
    let v = h.b;
    let v = h.rr(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.d;
    let v = h.rr(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    h.call_out(0x1AA6);
    h.a = h.e;
    h.wr(0xFF69, h.a);
    h.a = h.d;
    h.wr(0xFF69, h.a);
}

/// `$17:$455B`: writes `$FF69`; calls home routines `$00:$1AA6`; calls `$17:$457F`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_455b(h: &mut Home) {
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(0x0000);
    b17_457f(h);
    b17_457f(h);
    b17_457f(h);
    let v = h.b;
    let v = h.rr(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.d;
    let v = h.rr(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    h.call_out(0x1AA6);
    h.a = h.e;
    h.wr(0xFF69, h.a);
    h.a = h.d;
    h.wr(0xFF69, h.a);
}

/// `$17:$457F`: reads `$C856`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_457f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x457F;
    loop {
        match pc {
            0x457F => {
                st.push(h.de());
                h.a = h.c;
                h.and(0x1F);
                h.d = h.a;
                h.a = h.rd(0xC856);
                h.cp(h.d);
                if !h.carry {
                    pc = 0x458B;
                    continue;
                }
                pc = 0x458A;
            }
            0x458A => {
                h.a = h.d;
                pc = 0x458B;
            }
            0x458B => {
                h.e = h.a;
                h.a = h.c;
                h.and(0xE0);
                h.or(h.e);
                h.c = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$45BB`: writes `$FF68`, `$FF6A`; calls home routines `$00:$1AA6`; calls `$17:$4604`, `$17:$4635`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_45bb(h: &mut Home) {
    h.call_out(0x1AA6);
    h.a = 0x80;
    h.wr(0xFF68, h.a);
    h.set_hl(0xC797);
    b17_4635(h);
    b17_4635(h);
    b17_4635(h);
    b17_4635(h);
    b17_4635(h);
    b17_4635(h);
    b17_4635(h);
    b17_4635(h);
    h.call_out(0x1AA6);
    h.a = 0x80;
    h.wr(0xFF6A, h.a);
    h.set_hl(0xC7D7);
    b17_4604(h);
    b17_4604(h);
    b17_4604(h);
    b17_4604(h);
    b17_4604(h);
    b17_4604(h);
    b17_4604(h);
    b17_4604(h);
}

/// `$17:$4604` (also entered at `$17:$460D`): reads `$C856`; writes `$FF6B`; calls home routines `$00:$1AA6`; calls `$17:$460D`, `$17:$4662`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4604(h: &mut Home) {
    b17_460d(h);
    b17_460d(h);
    b17_460d(h);
    h.a = h.rd(0xC856);
    h.d = h.a;
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(0x0000);
    b17_4662(h);
    b17_4662(h);
    b17_4662(h);
    let v = h.b;
    let v = h.rr(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.d;
    let v = h.rr(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    h.call_out(0x1AA6);
    h.a = h.e;
    h.wr(0xFF6B, h.a);
    h.a = h.d;
    h.wr(0xFF6B, h.a);
}

/// `$17:$460D`: reads `$C856`; writes `$FF6B`; calls home routines `$00:$1AA6`; calls `$17:$4662`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_460d(h: &mut Home) {
    h.a = h.rd(0xC856);
    h.d = h.a;
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(0x0000);
    b17_4662(h);
    b17_4662(h);
    b17_4662(h);
    let v = h.b;
    let v = h.rr(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.d;
    let v = h.rr(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    h.call_out(0x1AA6);
    h.a = h.e;
    h.wr(0xFF6B, h.a);
    h.a = h.d;
    h.wr(0xFF6B, h.a);
}

/// `$17:$4635` (also entered at `$17:$463E`): writes `$FF69`; calls home routines `$00:$1AA6`; calls `$17:$463E`, `$17:$4662`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4635(h: &mut Home) {
    b17_463e(h);
    b17_463e(h);
    b17_463e(h);
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(0x0000);
    b17_4662(h);
    b17_4662(h);
    b17_4662(h);
    let v = h.b;
    let v = h.rr(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.d;
    let v = h.rr(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    h.call_out(0x1AA6);
    h.a = h.e;
    h.wr(0xFF69, h.a);
    h.a = h.d;
    h.wr(0xFF69, h.a);
}

/// `$17:$463E`: writes `$FF69`; calls home routines `$00:$1AA6`; calls `$17:$4662`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_463e(h: &mut Home) {
    h.c = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(0x0000);
    b17_4662(h);
    b17_4662(h);
    b17_4662(h);
    let v = h.b;
    let v = h.rr(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.d;
    let v = h.rr(v);
    h.d = v;
    let v = h.e;
    let v = h.rr(v);
    h.e = v;
    h.call_out(0x1AA6);
    h.a = h.e;
    h.wr(0xFF69, h.a);
    h.a = h.d;
    h.wr(0xFF69, h.a);
}

/// `$17:$4662`: reads `$C856`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4662(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4662;
    loop {
        match pc {
            0x4662 => {
                st.push(h.de());
                h.a = h.c;
                h.and(0x1F);
                h.d = h.a;
                h.a = h.rd(0xC856);
                h.add(h.d);
                h.cp(0x1F);
                if h.carry {
                    pc = 0x4671;
                    continue;
                }
                pc = 0x466F;
            }
            0x466F => {
                h.a = 0x1F;
                pc = 0x4671;
            }
            0x4671 => {
                h.e = h.a;
                h.a = h.c;
                h.and(0xE0);
                h.or(h.e);
                h.c = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                let v = h.b;
                let v = h.rr(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.d;
                let v = h.rr(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$46A1`: reads `$C81D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_46a1(h: &mut Home) {
    let mut pc: u16 = 0x46A1;
    loop {
        match pc {
            0x46A1 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x46A6;
            }
            0x46A6 => {
                h.a = h.b;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.c;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_de(0xC797);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                pc = 0x46B8;
            }
            0x46B8 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x46B8;
                    continue;
                }
                pc = 0x46BE;
            }
            0x46BE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$46BF`: reads `$C81D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_46bf(h: &mut Home) {
    let mut pc: u16 = 0x46BF;
    loop {
        match pc {
            0x46BF => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x46C4;
            }
            0x46C4 => {
                h.a = h.b;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.c;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.set_de(0xC7D7);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                pc = 0x46D6;
            }
            0x46D6 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x46D6;
                    continue;
                }
                pc = 0x46DC;
            }
            0x46DC => {
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$46DD`: reads `$C81D`; writes `$FF68`, `$FF69`, `$FF6A`, `$FF6B`; calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_46dd(h: &mut Home) {
    let mut pc: u16 = 0x46DD;
    loop {
        match pc {
            0x46DD => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x46E2;
            }
            0x46E2 => {
                h.call_out(0x1AA6);
                h.a = 0x80;
                h.wr(0xFF68, h.a);
                h.set_hl(0xC797);
                h.b = 0x40;
                pc = 0x46F0;
            }
            0x46F0 => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF69, h.a);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x46F0;
                    continue;
                }
                pc = 0x46FB;
            }
            0x46FB => {
                h.call_out(0x1AA6);
                h.a = 0x80;
                h.wr(0xFF6A, h.a);
                h.b = 0x40;
                pc = 0x4706;
            }
            0x4706 => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF6B, h.a);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4706;
                    continue;
                }
                pc = 0x4711;
            }
            0x4711 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$4712`: reads `$C81D`, `$C81E`; calls `$17:$46A1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4712(h: &mut Home) {
    let mut pc: u16 = 0x4712;
    loop {
        match pc {
            0x4712 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4717;
            }
            0x4717 => {
                h.a = h.rd(0xC81E);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0xBD);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x69);
                h.h = h.a;
                h.c = 0x00;
                h.b = 0x08;
                b17_46a1(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$4733`: reads `$C81D`, `$C81E`; calls `$17:$46BF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4733(h: &mut Home) {
    let mut pc: u16 = 0x4733;
    loop {
        match pc {
            0x4733 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4738;
            }
            0x4738 => {
                h.a = h.rd(0xC81E);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0xFD);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x6A);
                h.h = h.a;
                h.c = 0x00;
                h.b = 0x01;
                b17_46bf(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$17:$4751`: reads `$C81D`, `$C81E`; calls `$17:$46BF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b17_4751(h: &mut Home) {
    let mut pc: u16 = 0x4751;
    loop {
        match pc {
            0x4751 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4756;
            }
            0x4756 => {
                h.a = h.rd(0xC81E);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x0D);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x6B);
                h.h = h.a;
                h.c = 0x00;
                h.b = 0x01;
                b17_46bf(h);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b17_401d" => b17_401d(h),
        "b17_409e" => b17_409e(h),
        "b17_4102" => b17_4102(h),
        "b17_41c0" => b17_41c0(h),
        "b17_41d0" => b17_41d0(h),
        "b17_4265" => b17_4265(h),
        "b17_4272" => b17_4272(h),
        "b17_42ac" => b17_42ac(h),
        "b17_4376" => b17_4376(h),
        "b17_44d8" => b17_44d8(h),
        "b17_4521" => b17_4521(h),
        "b17_452a" => b17_452a(h),
        "b17_4552" => b17_4552(h),
        "b17_455b" => b17_455b(h),
        "b17_457f" => b17_457f(h),
        "b17_45bb" => b17_45bb(h),
        "b17_4604" => b17_4604(h),
        "b17_460d" => b17_460d(h),
        "b17_4635" => b17_4635(h),
        "b17_463e" => b17_463e(h),
        "b17_4662" => b17_4662(h),
        "b17_46a1" => b17_46a1(h),
        "b17_46bf" => b17_46bf(h),
        "b17_46dd" => b17_46dd(h),
        "b17_4712" => b17_4712(h),
        "b17_4733" => b17_4733(h),
        "b17_4751" => b17_4751(h),
        _ => return false,
    }
    true
}
