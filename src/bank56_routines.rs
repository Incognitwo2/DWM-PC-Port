//! Bank `$56` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank56.py` runs each routine against the ROM bytes.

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

/// `$56:$403F`: writes `$C8A1`; hands off to `$11CB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_403f(h: &mut Home) {
    let mut pc: u16 = 0x403F;
    loop {
        match pc {
            0x403F => {
                let v = h.a;
                h.xor(v);
                h.set_hl(0x9800);
                h.set_de(0x4085);
                pc = 0x4046;
            }
            0x4046 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.h;
                h.cp(0x9B);
                if !h.zero {
                    pc = 0x4046;
                    continue;
                }
                pc = 0x404E;
            }
            0x404E => {
                h.a = h.l;
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4046;
                    continue;
                }
                pc = 0x4053;
            }
            0x4053 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.a = 0x43;
                h.wr(0xC8A1, h.a);
                h.a = 0x63;
                h.wr(0xC8A1, h.a);
                h.a = 0x01;
                h.call_out(0x11CB);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4064`: reads `$C842`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4064(h: &mut Home) {
    let mut pc: u16 = 0x4064;
    loop {
        match pc {
            0x4064 => {
                h.a = h.rd(0xC842);
                h.and(0x01);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x4084;
                    continue;
                }
                pc = 0x406D;
            }
            0x406D => {
                h.set_hl(0xC8AD);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xC88A, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xC88B, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xC88C, h.a);
                h.a = h.rd(h.hl());
                h.wr(0xC88D, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4084;
            }
            0x4084 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4485`: reads `$C827`, `$C828`, `$C829`, `$C82A`, `$FF41`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4485(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4485;
    loop {
        match pc {
            0x4485 => {
                h.set_hl(0xC829);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x448B;
            }
            0x448B => {
                h.a = h.rd(0xC827);
                h.l = h.a;
                h.a = h.rd(0xC828);
                h.h = h.a;
                h.a = h.rd(0xC82A);
                h.c = h.a;
                pc = 0x4497;
            }
            0x4497 => {
                h.a = h.rd(0xC829);
                h.b = h.a;
                pc = 0x449B;
            }
            0x449B => {
                st.push(h.bc());
                h.b = 0x10;
                h.set_de(0x44B7);
                pc = 0x44A1;
            }
            0x44A1 => {
                pc = 0x44A2;
            }
            0x44A2 => {
                h.a = h.rd(0xFF41);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x44A2;
                    continue;
                }
                pc = 0x44A8;
            }
            0x44A8 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x44A1;
                    continue;
                }
                pc = 0x44AF;
            }
            0x44AF => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x449B;
                    continue;
                }
                pc = 0x44B3;
            }
            0x44B3 => {
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x4497;
                    continue;
                }
                pc = 0x44B6;
            }
            0x44B6 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$44C7`: reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C82F`, `$C830`, `$C83E`, `$C83F` ...; writes `$C82B`, `$C82C`, `$C82F`, `$C830`, `$C836`, `$C83A`, `$C840`; dispatches through `rst $00` jump tables of 32 entries; calls home routines `$00:$0954`, `$00:$0CEE`, `$00:$0CFD`, `$00:$0D34`, `$00:$0D78`, `$00:$1AA6`, `$00:$1AAD`, `$00:$1AB9`, `$00:$1B2C`; calls `$56:$450E`, `$56:$4511`, `$56:$451F`, `$56:$45A7`, `$56:$46FE`, `$56:$472B`, `$56:$474F`, `$56:$4758` ...; hands off to `$1AA6`, `$1AAD`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_44c7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x44C7;
    loop {
        match pc {
            0x44C7 => {
                h.a = h.d;
                h.wr(0xC83A, h.a);
                h.sub(0xE0);
                h.set_hl(0x44CE);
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
            0x4554 => {
                dispatch_home("stream_pointer_next", h);
                dispatch_home("read_banked_byte", h);
                h.call_out(0x1B2C);
                return;
            }
            0x455E => {
                h.set_hl(0xC826);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = 0x5B;
                h.wr(0xC840, h.a);
                return;
            }
            0x4569 => {
                h.set_hl(0xC826);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = 0x5A;
                h.wr(0xC840, h.a);
                return;
            }
            0x4574 => {
                h.set_hl(0xC826);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8EE);
                h.cp(0x07);
                if h.zero {
                    pc = 0x4593;
                    continue;
                }
                pc = 0x4580;
            }
            0x4580 => {
                h.set_hl(0x45A0);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xC836, h.a);
                h.set_hl(0xC825);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            0x4593 => {
                h.set_hl(0xC826);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xC825);
                let v = h.rd(h.hl()) | (1 << 2);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                return;
            }
            0x45AD => {
                h.a = h.rd(0xC827);
                h.e = h.a;
                h.a = h.rd(0xC828);
                h.d = h.a;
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
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                h.a = h.rd(0xC83E);
                h.l = h.a;
                h.a = h.rd(0xC83F);
                h.h = h.a;
                st.push(h.bc());
                pc = 0x45D6;
            }
            0x45D6 => {
                h.a = h.e;
                h.call_out(0x1AAD);
                dispatch_home("next_column", h);
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x45D6;
                    continue;
                }
                pc = 0x45E1;
            }
            0x45E1 => {
                h.set_hl(0x0020);
                dispatch_home("bg_cursor_add", h);
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                dispatch_home("blank_columns", h);
                h.a = h.rd(0xC82A);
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
                h.c = h.l;
                h.b = h.h;
                st.push(h.de());
                h.a = h.rd(0xC827);
                h.e = h.a;
                h.a = h.rd(0xC828);
                h.d = h.a;
                let v = h.de();
                h.add_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                pc = 0x4609;
            }
            0x4609 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                h.set_bc(h.bc().wrapping_sub(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x4609;
                    continue;
                }
                pc = 0x4618;
            }
            0x4618 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.set_hl(0x0040);
                dispatch_home("bg_cursor_add", h);
                pc = 0x461F;
            }
            0x461F => {
                h.a = h.e;
                h.call_out(0x1AAD);
                dispatch_home("next_column", h);
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x461F;
                    continue;
                }
                pc = 0x462A;
            }
            0x462A => {
                h.a = h.rd(0xC82F);
                h.l = h.a;
                h.a = h.rd(0xC830);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC82B, h.a);
                h.a = h.h;
                h.wr(0xC82C, h.a);
                h.set_hl(0xC825);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                return;
            }
            0x4640 => {
                h.a = h.rd(0xC82A);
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
                h.a = h.rd(0xC827);
                h.e = h.a;
                h.a = h.rd(0xC828);
                h.d = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.rd(0xC82F);
                h.e = h.a;
                h.a = h.rd(0xC830);
                h.d = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                h.or(h.e);
                if h.zero {
                    pc = 0x4679;
                    continue;
                }
                pc = 0x4665;
            }
            0x4665 => {
                h.a = h.l;
                h.wr(0xC82B, h.a);
                h.a = h.h;
                h.wr(0xC82C, h.a);
                h.a = h.l;
                h.wr(0xC82F, h.a);
                h.a = h.h;
                h.wr(0xC830, h.a);
                dispatch_home("stream_pointer_next", h);
                return;
            }
            0x4679 => {
                h.a = h.rd(0xC83E);
                h.l = h.a;
                h.a = h.rd(0xC83F);
                h.h = h.a;
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                dispatch_home("blank_columns", h);
                h.a = h.rd(0xC827);
                h.e = h.a;
                h.a = h.rd(0xC828);
                h.d = h.a;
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
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                h.set_hl(0x0020);
                dispatch_home("bg_cursor_add", h);
                h.a = h.e;
                h.add(h.b);
                h.e = h.a;
                pc = 0x46B5;
            }
            0x46B5 => {
                h.a = h.e;
                h.call_out(0x1AAD);
                dispatch_home("next_column", h);
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x46B5;
                    continue;
                }
                pc = 0x46C0;
            }
            0x46C0 => {
                h.set_hl(0x0040);
                dispatch_home("bg_cursor_add", h);
                h.a = h.rd(0xC829);
                h.c = h.a;
                h.a = h.rd(0xC82A);
                h.b = h.a;
                dispatch_home("blank_columns", h);
                h.a = h.rd(0xC82A);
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
                h.a = h.rd(0xC827);
                h.e = h.a;
                h.a = h.rd(0xC828);
                h.d = h.a;
                h.c = h.l;
                h.b = h.h;
                let v = h.de();
                h.add_hl(v);
                pc = 0x46E6;
            }
            0x46E6 => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x46E6;
                    continue;
                }
                pc = 0x46F3;
            }
            0x46F3 => {
                h.set_hl(0xC825);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.a = 0x04;
                h.wr(0xC836, h.a);
                return;
            }
            0x450E => {
                b56_450e(h);
                return;
            }
            0x4511 => {
                b56_4511(h);
                return;
            }
            0x451F => {
                b56_451f(h);
                return;
            }
            0x45A7 => {
                b56_45a7(h);
                return;
            }
            0x46FE => {
                b56_46fe(h);
                return;
            }
            0x472B => {
                b56_472b(h);
                return;
            }
            0x474F => {
                b56_474f(h);
                return;
            }
            0x4758 => {
                b56_4758(h);
                return;
            }
            0x4771 => {
                b56_4771(h);
                return;
            }
            0x477C => {
                b56_477c(h);
                return;
            }
            0x4782 => {
                b56_4782(h);
                return;
            }
            0x47B4 => {
                b56_47b4(h);
                return;
            }
            0x47BF => {
                b56_47bf(h);
                return;
            }
            0x47CE => {
                b56_47ce(h);
                return;
            }
            0x481B => {
                b56_481b(h);
                return;
            }
            0x4821 => {
                b56_4821(h);
                return;
            }
            0x4835 => {
                b56_4835(h);
                return;
            }
            0x4849 => {
                b56_4849(h);
                return;
            }
            0x484F => {
                b56_484f(h);
                return;
            }
            0x4855 => {
                b56_4855(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$450E`: calls `$56:$4855`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_450e(h: &mut Home) {
    b56_4855(h);
}

/// `$56:$4511`: writes `$C83A`, `$C83C`; calls `$56:$4855`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4511(h: &mut Home) {
    b56_4855(h);
    h.a = 0x01;
    h.wr(0xC83C, h.a);
    h.a = 0xFF;
    h.wr(0xC83A, h.a);
}

/// `$56:$451F`: reads `$C827`, `$C828`, `$C82A`; writes `$C82B`, `$C82C`, `$C82F`, `$C830`; calls home routines `$00:$0954`, `$00:$0D78`, `$00:$1DBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_451f(h: &mut Home) {
    dispatch_home("stream_pointer_next", h);
    h.d = 0x00;
    dispatch_home("read_banked_byte", h);
    h.e = h.a;
    dispatch_home("stream_pointer_next", h);
    dispatch_home("read_banked_byte", h);
    h.c = h.a;
    h.a = h.rd(0xC82A);
    dispatch_home("mul_a_c", h);
    let v = h.de();
    h.add_hl(v);
    let v = h.hl();
    h.add_hl(v);
    let v = h.hl();
    h.add_hl(v);
    let v = h.hl();
    h.add_hl(v);
    let v = h.hl();
    h.add_hl(v);
    h.a = h.rd(0xC827);
    h.e = h.a;
    h.a = h.rd(0xC828);
    h.d = h.a;
    let v = h.de();
    h.add_hl(v);
    h.a = h.l;
    h.wr(0xC82B, h.a);
    h.a = h.h;
    h.wr(0xC82C, h.a);
    h.a = h.l;
    h.wr(0xC82F, h.a);
    h.a = h.h;
    h.wr(0xC830, h.a);
}

/// `$56:$45A7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_45a7(h: &mut Home) {
    h.set_hl(0xC826);
    let v = h.rd(h.hl()) | (1 << 7);
    h.wr(h.hl(), v);
}

/// `$56:$46FE`: reads `$C825`, `$C831`, `$C832`; writes `$C825`, `$C826`, `$C82D`, `$C82E`; calls home routines `$00:$0864`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_46fe(h: &mut Home) {
    let mut pc: u16 = 0x46FE;
    loop {
        match pc {
            0x46FE => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x4722;
                    continue;
                }
                pc = 0x4706;
            }
            0x4706 => {
                h.a = h.rd(0xC825);
                let v = h.a & !(1 << 4);
                h.a = v;
                h.wr(0xC825, h.a);
                dispatch_home("clear_textbox_once", h);
                h.a = h.rd(0xC831);
                h.l = h.a;
                h.a = h.rd(0xC832);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC82D, h.a);
                h.a = h.h;
                h.wr(0xC82E, h.a);
                return;
            }
            0x4722 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC825, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC826, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$472B`: reads `$C82A`, `$C82F`, `$C830`; writes `$C82B`, `$C82C`, `$C82F`, `$C830`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_472b(h: &mut Home) {
    h.a = h.rd(0xC82A);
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
    h.a = h.rd(0xC82F);
    h.e = h.a;
    h.a = h.rd(0xC830);
    h.d = h.a;
    let v = h.de();
    h.add_hl(v);
    h.a = h.l;
    h.wr(0xC82B, h.a);
    h.a = h.h;
    h.wr(0xC82C, h.a);
    h.a = h.l;
    h.wr(0xC82F, h.a);
    h.a = h.h;
    h.wr(0xC830, h.a);
}

/// `$56:$474F` (also entered at `$56:$4758`): reads `$C827`, `$C828`; writes `$C82B`, `$C82C`, `$C82F`, `$C830`; calls home routines `$00:$0864`; calls `$56:$4485`, `$56:$4771`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_474f(h: &mut Home) {
    dispatch_home("clear_textbox_once", h);
    b56_4771(h);
    b56_4485(h);
    h.a = h.rd(0xC827);
    h.l = h.a;
    h.a = h.rd(0xC828);
    h.h = h.a;
    h.a = h.l;
    h.wr(0xC82B, h.a);
    h.a = h.h;
    h.wr(0xC82C, h.a);
    h.a = h.l;
    h.wr(0xC82F, h.a);
    h.a = h.h;
    h.wr(0xC830, h.a);
}

/// `$56:$4758`: reads `$C827`, `$C828`; writes `$C82B`, `$C82C`, `$C82F`, `$C830`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4758(h: &mut Home) {
    h.a = h.rd(0xC827);
    h.l = h.a;
    h.a = h.rd(0xC828);
    h.h = h.a;
    h.a = h.l;
    h.wr(0xC82B, h.a);
    h.a = h.h;
    h.wr(0xC82C, h.a);
    h.a = h.l;
    h.wr(0xC82F, h.a);
    h.a = h.h;
    h.wr(0xC830, h.a);
}

/// `$56:$4771`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4771(h: &mut Home) {
    h.set_hl(0xC826);
    let v = h.rd(h.hl()) & !(1 << 7);
    h.wr(h.hl(), v);
    h.set_hl(0xC825);
    let v = h.rd(h.hl()) & !(1 << 1);
    h.wr(h.hl(), v);
}

/// `$56:$477C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_477c(h: &mut Home) {
    h.set_hl(0xC825);
    let v = h.rd(h.hl()) | (1 << 1);
    h.wr(h.hl(), v);
}

/// `$56:$4782`: reads `$C82D`, `$C82E`; writes `$C82D`, `$C82E`, `$C831`, `$C832`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4782(h: &mut Home) {
    let mut pc: u16 = 0x4782;
    loop {
        match pc {
            0x4782 => {
                h.set_hl(0xCA42);
                h.set_de(0xC0C8);
                h.b = 0x08;
                pc = 0x478A;
            }
            0x478A => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x478A;
                    continue;
                }
                pc = 0x4790;
            }
            0x4790 => {
                h.a = 0xF0;
                h.wr(h.de(), h.a);
                h.set_hl(0xC825);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC82D);
                h.l = h.a;
                h.a = h.rd(0xC82E);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC831, h.a);
                h.a = h.h;
                h.wr(0xC832, h.a);
                h.set_hl(0xC0C8);
                h.a = h.l;
                h.wr(0xC82D, h.a);
                h.a = h.h;
                h.wr(0xC82E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$47B4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_47b4(h: &mut Home) {
    h.set_hl(0xC825);
    let v = h.rd(h.hl()) | (1 << 2);
    h.wr(h.hl(), v);
    h.set_hl(0xC826);
    let v = h.rd(h.hl()) & !(1 << 7);
    h.wr(h.hl(), v);
}

/// `$56:$47BF`: writes `$C833`; calls home routines `$00:$0954`, `$00:$0D78`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_47bf(h: &mut Home) {
    h.set_hl(0xC825);
    let v = h.rd(h.hl()) | (1 << 3);
    h.wr(h.hl(), v);
    dispatch_home("stream_pointer_next", h);
    dispatch_home("read_banked_byte", h);
    h.wr(0xC833, h.a);
}

/// `$56:$47CE`: reads `$C82D`, `$C82E`, `$C831`, `$C832`, `$C88A`; writes `$C82D`, `$C82E`, `$C831`, `$C832`; calls home routines `$00:$0D78`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_47ce(h: &mut Home) {
    let mut pc: u16 = 0x47CE;
    loop {
        match pc {
            0x47CE => {
                h.set_hl(0xC825);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC82D);
                h.l = h.a;
                h.a = h.rd(0xC82E);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC831, h.a);
                h.a = h.h;
                h.wr(0xC832, h.a);
                h.a = h.rd(0xC831);
                h.add(0x01);
                h.wr(0xC831, h.a);
                h.a = h.rd(0xC832);
                h.adc(0x00);
                h.wr(0xC832, h.a);
                h.a = h.rd(0xC88A);
                h.cp(0x0B);
                if !h.zero {
                    pc = 0x4806;
                    continue;
                }
                pc = 0x47FA;
            }
            0x47FA => {
                h.set_hl(0x0D8A);
                h.a = h.l;
                h.wr(0xC82D, h.a);
                h.a = h.h;
                h.wr(0xC82E, h.a);
                return;
            }
            0x4806 => {
                dispatch_home("read_banked_byte", h);
                h.set_de(0xC180);
                h.add(h.e);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC82D, h.a);
                h.a = h.h;
                h.wr(0xC82E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$481B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_481b(h: &mut Home) {
    h.set_hl(0xC825);
    let v = h.rd(h.hl()) | (1 << 5);
    h.wr(h.hl(), v);
}

/// `$56:$4821`: writes `$C835`; calls home routines `$00:$0954`, `$00:$0D78`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4821(h: &mut Home) {
    h.set_hl(0xC825);
    let v = h.rd(h.hl()) | (1 << 6);
    h.wr(h.hl(), v);
    dispatch_home("stream_pointer_next", h);
    dispatch_home("read_banked_byte", h);
    h.wr(0xC835, h.a);
    h.set_hl(0xC826);
    let v = h.rd(h.hl()) & !(1 << 7);
    h.wr(h.hl(), v);
}

/// `$56:$4835`: writes `$C836`; calls home routines `$00:$0954`, `$00:$0D78`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4835(h: &mut Home) {
    h.set_hl(0xC825);
    let v = h.rd(h.hl()) | (1 << 7);
    h.wr(h.hl(), v);
    dispatch_home("stream_pointer_next", h);
    dispatch_home("read_banked_byte", h);
    h.wr(0xC836, h.a);
    h.set_hl(0xC826);
    let v = h.rd(h.hl()) & !(1 << 7);
    h.wr(h.hl(), v);
}

/// `$56:$4849`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4849(h: &mut Home) {
    h.set_hl(0xC826);
    let v = h.rd(h.hl()) | (1 << 0);
    h.wr(h.hl(), v);
}

/// `$56:$484F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_484f(h: &mut Home) {
    h.set_hl(0xC826);
    let v = h.rd(h.hl()) & !(1 << 0);
    h.wr(h.hl(), v);
}

/// `$56:$4855`: writes `$C83C`; calls home routines `$00:$0D11`, `$00:$1AA6`, `$00:$1B2C`; calls `$56:$48A1`; hands off to `$1AA6`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4855(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4855;
    loop {
        match pc {
            0x4855 => {
                h.set_hl(0xC826);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = 0x5C;
                h.call_out(0x1B2C);
                h.set_hl(0x0000);
                dispatch_home("bg_map_address", h);
                h.set_de(0xC500);
                h.c = 0x12;
                pc = 0x486A;
            }
            0x486A => {
                h.b = 0x20;
                st.push(h.hl());
                pc = 0x486D;
            }
            0x486D => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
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
                    pc = 0x486D;
                    continue;
                }
                pc = 0x4884;
            }
            0x4884 => {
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
                    pc = 0x486A;
                    continue;
                }
                pc = 0x4894;
            }
            0x4894 => {
                b56_48a1(h);
                h.set_hl(0xC825);
                let v = h.rd(h.hl()) | (1 << 2);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC83C, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$48A1`: calls home routines `$00:$0CE7`, `$00:$0CEE`, `$00:$0D11`, `$00:$1577`, `$00:$1AAD`; hands off to `$1577`, `$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_48a1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x48A1;
    loop {
        match pc {
            0x48A1 => {
                h.set_de(0x560A);
                h.set_hl(0x8E50);
                h.call_out(0x1577);
                h.set_hl(0x0100);
                dispatch_home("bg_map_address", h);
                h.b = 0x0E;
                dispatch_home("next_columns", h);
                h.set_de(0x48DE);
                pc = 0x48B8;
            }
            0x48B8 => {
                st.push(h.hl());
                pc = 0x48B9;
            }
            0x48B9 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    pc = 0x48DC;
                    continue;
                }
                pc = 0x48BF;
            }
            0x48BF => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x48D4;
                    continue;
                }
                pc = 0x48C3;
            }
            0x48C3 => {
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
                pc = 0x48B8;
                continue;
            }
            0x48D4 => {
                h.call_out(0x1AAD);
                dispatch_home("next_column", h);
                pc = 0x48B9;
                continue;
            }
            0x48DC => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4901`: calls home routines `$00:$05B6`; hands off to `$05B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4901(h: &mut Home) {
    h.set_de(0x664B);
    h.call_out(0x05B6);
}

/// `$56:$490F`: calls home routines `$00:$0609`; calls `$56:$4901`; hands off to `$0609`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_490f(h: &mut Home) {
    b56_4901(h);
    h.call_out(0x0609);
}

/// `$56:$4916`: writes `$C83B`, `$C83D`, `$C8A1`, `$C8DA`, `$DF03`, `$DF04`, `$DF05`, `$DF06` ...; calls home routines `$00:$098F`, `$00:$12C7`, `$00:$1AE1`; calls `$56:$4996`, `$56:$4A0A`; hands off to `$11CB`, `$1AE1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4916(h: &mut Home) {
    h.set_hl(0x9000);
    h.set_de(0x1207);
    dispatch_home("far_store_window", h);
    h.set_hl(0xC0A0);
    h.set_bc(0x0010);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
    h.set_hl(0x9C00);
    h.set_bc(0x0400);
    h.a = 0x1F;
    dispatch_home("fill_bc", h);
    h.set_hl(0x9C00);
    h.set_bc(0x1204);
    h.a = 0x80;
    b56_4a0a(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8DA, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xFF4F, h.a);
    b56_4996(h);
    h.a = 0x00;
    h.call_out(0x1AE1);
    h.a = 0x0A;
    h.wr(0xDF08, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDF03, h.a);
    h.a = 0x98;
    h.wr(0xDF04, h.a);
    h.a = 0x8E;
    h.wr(0xDF05, h.a);
    h.a = 0x64;
    h.wr(0xFFB6, h.a);
    h.a = 0x07;
    h.wr(0xFFB5, h.a);
    h.h = 0x98;
    h.l = 0x8E;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xDF06, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xDF07, h.a);
    h.a = 0x1F;
    h.wr(0xC83B, h.a);
    h.a = 0x7F;
    h.wr(0xC83D, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDF0B, h.a);
    h.wr(0xDF0C, h.a);
    h.a = 0x43;
    h.wr(0xC8A1, h.a);
    h.a = 0x63;
    h.wr(0xC8A1, h.a);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$56:$4996`: reads `$C88B`; writes `$C822`, `$C823`; calls `$56:$49E2`, `$56:$4A0A`, `$56:$4A23`, `$56:$4A2F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4996(h: &mut Home) {
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    h.set_hl(0x9100);
    h.a = 0x00;
    h.wr(0xC822, h.a);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.set_de(0x1002);
    b56_49e2(h);
    h.set_hl(0x9300);
    h.a = h.rd(0xC88B);
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.wr(0xC823, h.a);
    h.set_de(0x1004);
    b56_49e2(h);
    b56_4a23(h);
    h.set_hl(0x9823);
    h.set_bc(0x1002);
    h.a = 0x10;
    b56_4a0a(h);
    h.set_hl(0x9883);
    h.set_bc(0x1004);
    h.a = 0x30;
    b56_4a0a(h);
    b56_4a2f(h);
}

/// `$56:$49E2`: writes `$C827`, `$C828`, `$C829`, `$C82A`; calls `$56:$490F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_49e2(h: &mut Home) {
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    b56_490f(h);
}

/// `$56:$49F6`: writes `$C827`, `$C828`, `$C829`, `$C82A`; calls `$56:$4901`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_49f6(h: &mut Home) {
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    b56_4901(h);
}

/// `$56:$4A0A`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4a0a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4A0A;
    loop {
        match pc {
            0x4A0A => {
                st.push(h.hl());
                h.d = h.b;
                pc = 0x4A0C;
            }
            0x4A0C => {
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4A0C;
                    continue;
                }
                pc = 0x4A13;
            }
            0x4A13 => {
                h.b = h.d;
                h.e = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.e;
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x4A0A;
                    continue;
                }
                pc = 0x4A22;
            }
            0x4A22 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4A23`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4a23(h: &mut Home) {
    h.set_hl(0x9800);
    h.set_bc(0x0400);
    h.a = 0x1F;
    dispatch_home("fill_bc", h);
}

/// `$56:$4A2F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4a2f(h: &mut Home) {
    let mut pc: u16 = 0x4A2F;
    loop {
        match pc {
            0x4A2F => {
                h.b = 0x04;
                h.set_hl(0x988E);
                h.c = 0x6F;
                pc = 0x4A36;
            }
            0x4A36 => {
                h.a = 0x70;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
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
                    pc = 0x4A36;
                    continue;
                }
                pc = 0x4A45;
            }
            0x4A45 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4A46`: calls `$56:$4A50`, `$56:$4D7A`, `$56:$4DBA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4a46(h: &mut Home) {
    b56_4a50(h);
    b56_4d7a(h);
    b56_4dba(h);
}

/// `$56:$4A50`: reads `$C842`, `$C846`, `$C88B`, `$DF00`, `$DF01`, `$DF02`, `$DF03`, `$DF04` ...; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`, `$C88A`, `$C88B` ...; dispatches through `rst $00` jump tables of 16 entries; calls home routines `$00:$1AA6`, `$00:$1AAD`, `$00:$1AB9`, `$00:$1B2C`, `$00:$1DBE`; calls `$56:$49F6`, `$56:$4C2E`, `$56:$4C33`, `$56:$4C52`, `$56:$4C71`, `$56:$4C90`, `$56:$4C95`, `$56:$4CB4` ...; hands off to `$1AA6`, `$1AAD`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4a50(h: &mut Home) {
    let mut pc: u16 = 0x4A50;
    loop {
        match pc {
            0x4A50 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4AA6;
                    continue;
                }
                pc = 0x4A57;
            }
            0x4A57 => {
                h.a = h.rd(0xDF04);
                h.h = h.a;
                h.a = h.rd(0xDF05);
                h.l = h.a;
                h.a = h.rd(0xDF06);
                dispatch_home("vram_store_inc", h);
                h.a = h.rd(0xDF07);
                h.call_out(0x1AAD);
                h.a = h.rd(0xDF03);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4A75;
                    continue;
                }
                pc = 0x4A73;
            }
            0x4A73 => {
                h.a = 0x03;
                pc = 0x4A75;
            }
            0x4A75 => {
                h.wr(0xDF03, h.a);
                h.c = h.a;
                h.a = h.rd(0xDF02);
                h.add(h.c);
                h.wr(0xDF00, h.a);
                h.a = h.rd(0xDF03);
                h.c = 0x20;
                dispatch_home("mul_a_c", h);
                h.a = h.l;
                h.add(0x8E);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x98);
                h.h = h.a;
                h.wr(0xDF04, h.a);
                h.a = h.l;
                h.wr(0xDF05, h.a);
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDF06, h.a);
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.wr(0xDF07, h.a);
                pc = 0x4AA6;
            }
            0x4AA6 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4AFB;
                    continue;
                }
                pc = 0x4AAD;
            }
            0x4AAD => {
                h.a = h.rd(0xDF04);
                h.h = h.a;
                h.a = h.rd(0xDF05);
                h.l = h.a;
                h.a = h.rd(0xDF06);
                dispatch_home("vram_store_inc", h);
                h.a = h.rd(0xDF07);
                h.call_out(0x1AAD);
                h.a = h.rd(0xDF03);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(0x04);
                if !h.zero {
                    pc = 0x4ACA;
                    continue;
                }
                pc = 0x4AC9;
            }
            0x4AC9 => {
                let v = h.a;
                h.xor(v);
                pc = 0x4ACA;
            }
            0x4ACA => {
                h.wr(0xDF03, h.a);
                h.c = h.a;
                h.a = h.rd(0xDF02);
                h.add(h.c);
                h.wr(0xDF00, h.a);
                h.a = h.rd(0xDF03);
                h.c = 0x20;
                dispatch_home("mul_a_c", h);
                h.a = h.l;
                h.add(0x8E);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x98);
                h.h = h.a;
                h.wr(0xDF04, h.a);
                h.a = h.l;
                h.wr(0xDF05, h.a);
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDF06, h.a);
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.wr(0xDF07, h.a);
                pc = 0x4AFB;
            }
            0x4AFB => {
                h.a = h.rd(0xC842);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x4B36;
                    continue;
                }
                pc = 0x4B03;
            }
            0x4B03 => {
                h.a = h.rd(0xDF0B);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x07);
                h.wr(0xDF0B, h.a);
                if h.zero {
                    pc = 0x4B0F;
                    continue;
                }
                pc = 0x4B0E;
            }
            0x4B0E => {
                return;
            }
            0x4B0F => {
                h.a = h.rd(0xDF07);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(0x80);
                if !h.zero {
                    pc = 0x4B2B;
                    continue;
                }
                pc = 0x4B17;
            }
            0x4B17 => {
                h.a = 0x70;
                h.wr(0xDF07, h.a);
                h.a = h.rd(0xDF06);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(0x80);
                if !h.zero {
                    pc = 0x4B26;
                    continue;
                }
                pc = 0x4B24;
            }
            0x4B24 => {
                h.a = 0x70;
                pc = 0x4B26;
            }
            0x4B26 => {
                h.wr(0xDF06, h.a);
                pc = 0x4B2E;
                continue;
            }
            0x4B2B => {
                h.wr(0xDF07, h.a);
                pc = 0x4B2E;
            }
            0x4B2E => {
                h.a = h.rd(0xDF01);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDF01, h.a);
                return;
            }
            0x4B36 => {
                h.a = h.rd(0xC842);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x4B71;
                    continue;
                }
                pc = 0x4B3E;
            }
            0x4B3E => {
                h.a = h.rd(0xDF0C);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x07);
                h.wr(0xDF0C, h.a);
                if h.zero {
                    pc = 0x4B4A;
                    continue;
                }
                pc = 0x4B49;
            }
            0x4B49 => {
                return;
            }
            0x4B4A => {
                h.a = h.rd(0xDF07);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(0x6F);
                if !h.zero {
                    pc = 0x4B66;
                    continue;
                }
                pc = 0x4B52;
            }
            0x4B52 => {
                h.a = 0x7F;
                h.wr(0xDF07, h.a);
                h.a = h.rd(0xDF06);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(0x6F);
                if !h.zero {
                    pc = 0x4B61;
                    continue;
                }
                pc = 0x4B5F;
            }
            0x4B5F => {
                h.a = 0x7F;
                pc = 0x4B61;
            }
            0x4B61 => {
                h.wr(0xDF06, h.a);
                pc = 0x4B69;
                continue;
            }
            0x4B66 => {
                h.wr(0xDF07, h.a);
                pc = 0x4B69;
            }
            0x4B69 => {
                h.a = h.rd(0xDF01);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDF01, h.a);
                return;
            }
            0x4B71 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x4B9E;
                    continue;
                }
                pc = 0x4B78;
            }
            0x4B78 => {
                h.a = h.rd(0xC88B);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(0x0A);
                if !h.zero {
                    pc = 0x4B82;
                    continue;
                }
                pc = 0x4B80;
            }
            0x4B80 => {
                h.a = 0x00;
                pc = 0x4B82;
            }
            0x4B82 => {
                h.wr(0xC88B, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC88B);
                h.c = 0x04;
                dispatch_home("mul_a_c", h);
                h.a = h.l;
                h.wr(0xDF02, h.a);
                h.wr(0xDF00, h.a);
                h.a = 0x0C;
                h.call_out(0x1B2C);
                return;
            }
            0x4B9E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4D63;
                    continue;
                }
                pc = 0x4BA6;
            }
            0x4BA6 => {
                h.a = h.rd(0xDF01);
                h.b = h.a;
                h.a = h.rd(0xDF00);
                h.set_hl(0x4E24);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.sub(h.b);
                if !h.carry {
                    pc = 0x4BCE;
                    continue;
                }
                pc = 0x4BBA;
            }
            0x4BBA => {
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.a = 0x0B;
                h.wr(0xC823, h.a);
                h.set_de(0x1204);
                h.set_hl(0x8800);
                b56_49f6(h);
                return;
            }
            0x4BCE => {
                h.a = h.rd(0xDF01);
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDF00);
                h.set_hl(0x4DD4);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xC822, h.a);
                h.set_hl(0x4DFC);
                h.a = h.rd(0xDF00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDF0A, h.a);
                h.set_de(0x1204);
                h.set_hl(0x8800);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.a = h.rd(0xDF0A);
                h.set_hl(0x4C0E);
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
            0x4D63 => {
                h.a = h.rd(0xC842);
                h.and(0x08);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4D79;
                    continue;
                }
                pc = 0x4D6C;
            }
            0x4D6C => {
                h.a = 0x07;
                h.wr(0xC88A, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC88B, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4D79;
            }
            0x4D79 => {
                return;
            }
            0x4C2E => {
                b56_4c2e(h);
                return;
            }
            0x4C33 => {
                b56_4c33(h);
                return;
            }
            0x4C52 => {
                b56_4c52(h);
                return;
            }
            0x4C71 => {
                b56_4c71(h);
                return;
            }
            0x4C90 => {
                b56_4c90(h);
                return;
            }
            0x4C95 => {
                b56_4c95(h);
                return;
            }
            0x4CB4 => {
                b56_4cb4(h);
                return;
            }
            0x4CD3 => {
                b56_4cd3(h);
                return;
            }
            0x4CF2 => {
                b56_4cf2(h);
                return;
            }
            0x4D0C => {
                b56_4d0c(h);
                return;
            }
            0x4D2B => {
                b56_4d2b(h);
                return;
            }
            0x4D4A => {
                b56_4d4a(h);
                return;
            }
            0x4D4F => {
                b56_4d4f(h);
                return;
            }
            0x4D54 => {
                b56_4d54(h);
                return;
            }
            0x4D59 => {
                b56_4d59(h);
                return;
            }
            0x4D5E => {
                b56_4d5e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4C2E`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4c2e(h: &mut Home) {
    h.set_hl(0x4100);
    h.call_out(0x0010);
}

/// `$56:$4C33`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls `$56:$4C52`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4c33(h: &mut Home) {
    let mut pc: u16 = 0x4C33;
    loop {
        match pc {
            0x4C33 => {
                h.a = h.rd(0xC822);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x4C4D;
                    continue;
                }
                pc = 0x4C3A;
            }
            0x4C3A => {
                h.a = h.rd(0xC823);
                h.cp(0xE2);
                if h.carry {
                    pc = 0x4C4D;
                    continue;
                }
                pc = 0x4C41;
            }
            0x4C41 => {
                h.sub(0xE2);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4c52(h);
                return;
            }
            0x4C4D => {
                h.set_hl(0x4200);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4C52`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls `$56:$4C71`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4c52(h: &mut Home) {
    let mut pc: u16 = 0x4C52;
    loop {
        match pc {
            0x4C52 => {
                h.a = h.rd(0xC822);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x4C6C;
                    continue;
                }
                pc = 0x4C59;
            }
            0x4C59 => {
                h.a = h.rd(0xC823);
                h.cp(0x98);
                if h.carry {
                    pc = 0x4C6C;
                    continue;
                }
                pc = 0x4C60;
            }
            0x4C60 => {
                h.sub(0x98);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4c71(h);
                return;
            }
            0x4C6C => {
                h.set_hl(0x4300);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4C71`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls `$56:$4C90`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4c71(h: &mut Home) {
    let mut pc: u16 = 0x4C71;
    loop {
        match pc {
            0x4C71 => {
                h.a = h.rd(0xC822);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x4C8B;
                    continue;
                }
                pc = 0x4C78;
            }
            0x4C78 => {
                h.a = h.rd(0xC823);
                h.cp(0x44);
                if h.carry {
                    pc = 0x4C8B;
                    continue;
                }
                pc = 0x4C7F;
            }
            0x4C7F => {
                h.sub(0x44);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4c90(h);
                return;
            }
            0x4C8B => {
                h.set_hl(0x4400);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4C90`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4c90(h: &mut Home) {
    h.set_hl(0x4500);
    h.call_out(0x0010);
}

/// `$56:$4C95`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls `$56:$4CB4`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4c95(h: &mut Home) {
    let mut pc: u16 = 0x4C95;
    loop {
        match pc {
            0x4C95 => {
                h.a = h.rd(0xC822);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x4CAF;
                    continue;
                }
                pc = 0x4C9C;
            }
            0x4C9C => {
                h.a = h.rd(0xC823);
                h.cp(0xC8);
                if h.carry {
                    pc = 0x4CAF;
                    continue;
                }
                pc = 0x4CA3;
            }
            0x4CA3 => {
                h.sub(0xC8);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4cb4(h);
                return;
            }
            0x4CAF => {
                h.set_hl(0x4600);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4CB4`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls `$56:$4CD3`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4cb4(h: &mut Home) {
    let mut pc: u16 = 0x4CB4;
    loop {
        match pc {
            0x4CB4 => {
                h.a = h.rd(0xC822);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x4CCE;
                    continue;
                }
                pc = 0x4CBB;
            }
            0x4CBB => {
                h.a = h.rd(0xC823);
                h.cp(0x74);
                if h.carry {
                    pc = 0x4CCE;
                    continue;
                }
                pc = 0x4CC2;
            }
            0x4CC2 => {
                h.sub(0x74);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4cd3(h);
                return;
            }
            0x4CCE => {
                h.set_hl(0x4700);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4CD3`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls `$56:$4CF2`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4cd3(h: &mut Home) {
    let mut pc: u16 = 0x4CD3;
    loop {
        match pc {
            0x4CD3 => {
                h.a = h.rd(0xC822);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x4CED;
                    continue;
                }
                pc = 0x4CDA;
            }
            0x4CDA => {
                h.a = h.rd(0xC823);
                h.cp(0x12);
                if h.carry {
                    pc = 0x4CED;
                    continue;
                }
                pc = 0x4CE1;
            }
            0x4CE1 => {
                h.sub(0x12);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4cf2(h);
                return;
            }
            0x4CED => {
                h.set_hl(0x4800);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4CF2`: reads `$C823`; writes `$C822`, `$C823`; calls `$56:$4D0C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4cf2(h: &mut Home) {
    let mut pc: u16 = 0x4CF2;
    loop {
        match pc {
            0x4CF2 => {
                h.a = h.rd(0xC823);
                h.add(0x12);
                h.cp(0xE0);
                if h.carry {
                    pc = 0x4D07;
                    continue;
                }
                pc = 0x4CFB;
            }
            0x4CFB => {
                h.sub(0xE0);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4d0c(h);
                return;
            }
            0x4D07 => {
                h.set_hl(0x4900);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4D0C`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls `$56:$4D2B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4d0c(h: &mut Home) {
    let mut pc: u16 = 0x4D0C;
    loop {
        match pc {
            0x4D0C => {
                h.a = h.rd(0xC822);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x4D26;
                    continue;
                }
                pc = 0x4D13;
            }
            0x4D13 => {
                h.a = h.rd(0xC823);
                h.cp(0xC0);
                if h.carry {
                    pc = 0x4D26;
                    continue;
                }
                pc = 0x4D1A;
            }
            0x4D1A => {
                h.sub(0xC0);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4d2b(h);
                return;
            }
            0x4D26 => {
                h.set_hl(0x4A00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4D2B`: reads `$C822`, `$C823`; writes `$C822`, `$C823`; calls `$56:$4D54`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4d2b(h: &mut Home) {
    let mut pc: u16 = 0x4D2B;
    loop {
        match pc {
            0x4D2B => {
                h.a = h.rd(0xC822);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x4D45;
                    continue;
                }
                pc = 0x4D32;
            }
            0x4D32 => {
                h.a = h.rd(0xC823);
                h.cp(0x68);
                if h.carry {
                    pc = 0x4D45;
                    continue;
                }
                pc = 0x4D39;
            }
            0x4D39 => {
                h.sub(0x68);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b56_4d54(h);
                return;
            }
            0x4D45 => {
                h.set_hl(0x4B00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4D4A`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4d4a(h: &mut Home) {
    h.set_hl(0x4C00);
    h.call_out(0x0010);
}

/// `$56:$4D4F`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4d4f(h: &mut Home) {
    h.set_hl(0x4D00);
    h.call_out(0x0010);
}

/// `$56:$4D54`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4d54(h: &mut Home) {
    h.set_hl(0x4E00);
    h.call_out(0x0010);
}

/// `$56:$4D59`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4d59(h: &mut Home) {
    h.set_hl(0x5906);
    h.call_out(0x0010);
}

/// `$56:$4D5E`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4d5e(h: &mut Home) {
    h.set_hl(0x5600);
    h.call_out(0x0010);
}

/// `$56:$4D7A`: reads `$DF04`, `$DF05`, `$DF06`, `$DF07`, `$DF08`, `$DF09`; writes `$DF08`, `$DF09`; calls home routines `$00:$1AAD`, `$00:$1AB9`; hands off to `$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4d7a(h: &mut Home) {
    let mut pc: u16 = 0x4D7A;
    loop {
        match pc {
            0x4D7A => {
                h.a = h.rd(0xDF08);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x4DB5;
                    continue;
                }
                pc = 0x4D81;
            }
            0x4D81 => {
                h.a = 0x0A;
                h.wr(0xDF08, h.a);
                h.a = h.rd(0xDF04);
                h.h = h.a;
                h.a = h.rd(0xDF05);
                h.l = h.a;
                h.a = h.rd(0xDF09);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x4DA3;
                    continue;
                }
                pc = 0x4D95;
            }
            0x4D95 => {
                h.a = 0x1F;
                dispatch_home("vram_store_inc", h);
                h.call_out(0x1AAD);
                h.a = 0x01;
                h.wr(0xDF09, h.a);
                return;
            }
            0x4DA3 => {
                h.a = h.rd(0xDF06);
                dispatch_home("vram_store_inc", h);
                h.a = h.rd(0xDF07);
                h.call_out(0x1AAD);
                h.a = 0x00;
                h.wr(0xDF09, h.a);
                return;
            }
            0x4DB5 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDF08, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$56:$4DBA`: reads `$DF01`, `$DF06`, `$DF07`; writes `$DF01`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b56_4dba(h: &mut Home) {
    h.a = h.rd(0xDF06);
    h.sub(0x70);
    h.rlca();
    h.rlca();
    h.rlca();
    h.rlca();
    h.wr(0xDF01, h.a);
    h.a = h.rd(0xDF07);
    h.sub(0x70);
    h.c = h.a;
    h.a = h.rd(0xDF01);
    h.add(h.c);
    h.wr(0xDF01, h.a);
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b56_403f" => b56_403f(h),
        "b56_4064" => b56_4064(h),
        "b56_4485" => b56_4485(h),
        "b56_44c7" => b56_44c7(h),
        "b56_450e" => b56_450e(h),
        "b56_4511" => b56_4511(h),
        "b56_451f" => b56_451f(h),
        "b56_45a7" => b56_45a7(h),
        "b56_46fe" => b56_46fe(h),
        "b56_472b" => b56_472b(h),
        "b56_474f" => b56_474f(h),
        "b56_4758" => b56_4758(h),
        "b56_4771" => b56_4771(h),
        "b56_477c" => b56_477c(h),
        "b56_4782" => b56_4782(h),
        "b56_47b4" => b56_47b4(h),
        "b56_47bf" => b56_47bf(h),
        "b56_47ce" => b56_47ce(h),
        "b56_481b" => b56_481b(h),
        "b56_4821" => b56_4821(h),
        "b56_4835" => b56_4835(h),
        "b56_4849" => b56_4849(h),
        "b56_484f" => b56_484f(h),
        "b56_4855" => b56_4855(h),
        "b56_48a1" => b56_48a1(h),
        "b56_4901" => b56_4901(h),
        "b56_490f" => b56_490f(h),
        "b56_4916" => b56_4916(h),
        "b56_4996" => b56_4996(h),
        "b56_49e2" => b56_49e2(h),
        "b56_49f6" => b56_49f6(h),
        "b56_4a0a" => b56_4a0a(h),
        "b56_4a23" => b56_4a23(h),
        "b56_4a2f" => b56_4a2f(h),
        "b56_4a46" => b56_4a46(h),
        "b56_4a50" => b56_4a50(h),
        "b56_4c2e" => b56_4c2e(h),
        "b56_4c33" => b56_4c33(h),
        "b56_4c52" => b56_4c52(h),
        "b56_4c71" => b56_4c71(h),
        "b56_4c90" => b56_4c90(h),
        "b56_4c95" => b56_4c95(h),
        "b56_4cb4" => b56_4cb4(h),
        "b56_4cd3" => b56_4cd3(h),
        "b56_4cf2" => b56_4cf2(h),
        "b56_4d0c" => b56_4d0c(h),
        "b56_4d2b" => b56_4d2b(h),
        "b56_4d4a" => b56_4d4a(h),
        "b56_4d4f" => b56_4d4f(h),
        "b56_4d54" => b56_4d54(h),
        "b56_4d59" => b56_4d59(h),
        "b56_4d5e" => b56_4d5e(h),
        "b56_4d7a" => b56_4d7a(h),
        "b56_4dba" => b56_4dba(h),
        _ => return false,
    }
    true
}
