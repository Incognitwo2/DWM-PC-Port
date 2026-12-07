//! Bank `$59` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank59.py` runs each routine against the ROM bytes.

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

/// `$59:$4013`: writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`, `$C892`, `$C8A1` ...; calls home routines `$00:$098F`, `$00:$122F`, `$00:$125D`, `$00:$1264`, `$00:$12C7`, `$00:$14CF`, `$00:$1688`; calls `$59:$42C0`, `$59:$42EC`, `$59:$432D`, `$59:$52E4`, `$59:$5CD2`; hands off to `$11CB`, `$125D`, `$1264`, `$14CF`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4013(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xFFC3);
    h.set_bc(0x0012);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xDD62);
    h.set_bc(0x0006);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC500);
    h.set_bc(0x0240);
    dispatch_home("fill_bc", h);
    h.call_out(0x1264);
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD60, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
    h.set_hl(0x9700);
    h.set_de(0x0901);
    dispatch_home("far_store_window", h);
    b59_42c0(h);
    h.set_hl(0x8800);
    h.set_de(0x0601);
    dispatch_home("far_store_window", h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0x9700);
    h.set_de(0x0901);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.set_de(0x2E00);
    h.set_hl(0x8D00);
    h.call_out(0x14CF);
    h.set_hl(0x9800);
    h.a = h.l;
    h.wr(0xD9F8, h.a);
    h.a = h.h;
    h.wr(0xD9F9, h.a);
    h.set_hl(0xC500);
    h.set_de(0x4511);
    b59_5cd2(h);
    h.set_hl(0xC500);
    h.set_de(0x4546);
    b59_5cd2(h);
    b59_42ec(h);
    b59_432d(h);
    h.a = 0xFC;
    h.call_out(0x1688);
    h.a = 0x07;
    h.wr(0xFFB5, h.a);
    h.a = 0xFF;
    h.wr(0xFFB6, h.a);
    h.a = 0x00;
    h.wr(0xFFBB, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    dispatch_home("scroll_to_hardware", h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    h.call_out(0x125D);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$59:$40EF`: reads `$C0D8`, `$C842`, `$C843`, `$C850`; writes `$C76C`, `$C76D`; dispatches through `rst $00` jump tables of 6 entries; calls `$59:$4117`, `$59:$415D`, `$59:$4165`, `$59:$416E`, `$59:$420A`, `$59:$4260`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_40ef(h: &mut Home) {
    let mut pc: u16 = 0x40EF;
    loop {
        match pc {
            0x40EF => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x40F4;
            }
            0x40F4 => {
                h.a = h.rd(0xC843);
                h.xor(0xFF);
                h.b = h.a;
                h.a = h.rd(0xC842);
                h.wr(0xC76C, h.a);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4104;
                    continue;
                }
                pc = 0x4103;
            }
            0x4103 => {
                h.and(h.b);
                pc = 0x4104;
            }
            0x4104 => {
                h.wr(0xC76D, h.a);
                h.a = h.rd(0xC0D8);
                h.set_hl(0x410B);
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
            0x4117 => {
                b59_4117(h);
                return;
            }
            0x415D => {
                b59_415d(h);
                return;
            }
            0x4165 => {
                b59_4165(h);
                return;
            }
            0x416E => {
                b59_416e(h);
                return;
            }
            0x420A => {
                b59_420a(h);
                return;
            }
            0x4260 => {
                b59_4260(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4117`: reads `$C76D`, `$C8DA`; writes `$C0D8`, `$C8DA`; calls home routines `$00:$1688`; calls `$59:$4276`, `$59:$432D`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4117(h: &mut Home) {
    let mut pc: u16 = 0x4117;
    loop {
        match pc {
            0x4117 => {
                b59_4276(h);
                h.a = h.rd(0xC76D);
                h.and(0x01);
                if !h.zero {
                    pc = 0x413C;
                    continue;
                }
                pc = 0x4121;
            }
            0x4121 => {
                h.a = h.rd(0xC76D);
                h.and(0x02);
                if !h.zero {
                    pc = 0x4152;
                    continue;
                }
                pc = 0x4128;
            }
            0x4128 => {
                h.a = h.rd(0xC76D);
                h.and(0xC0);
                if !h.zero {
                    pc = 0x4130;
                    continue;
                }
                pc = 0x412F;
            }
            0x412F => {
                return;
            }
            0x4130 => {
                h.a = h.rd(0xC8DA);
                h.xor(0x01);
                h.wr(0xC8DA, h.a);
                b59_432d(h);
                return;
            }
            0x413C => {
                h.a = h.rd(0xC8DA);
                let v = h.a | (1 << 7);
                h.a = v;
                h.wr(0xC8DA, h.a);
                b59_432d(h);
                h.a = h.rd(0xC8DA);
                h.and(0x01);
                h.add(0x03);
                h.wr(0xC0D8, h.a);
                return;
            }
            0x4152 => {
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = 0x05;
                h.wr(0xC0D8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$415D`: calls `$59:$42C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_415d(h: &mut Home) {
    h.set_hl(0xC0D8);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    b59_42c0(h);
}

/// `$59:$4165`: writes `$C0D8`; calls `$59:$42EC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4165(h: &mut Home) {
    h.a = 0x04;
    h.wr(0xC0D8, h.a);
    b59_42ec(h);
}

/// `$59:$416E`: reads `$C0E1`, `$C76D`, `$C842`, `$C8DA`, `$DD64`; writes `$C0D8`, `$C0E1`, `$C8DA`, `$D7B4`, `$D7B5`, `$DD64`, `$DD65`, `$FFCA`; calls `$59:$4276`, `$59:$432D`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_416e(h: &mut Home) {
    let mut pc: u16 = 0x416E;
    loop {
        match pc {
            0x416E => {
                b59_4276(h);
                h.a = h.rd(0xC842);
                h.and(0x40);
                if !h.zero {
                    pc = 0x419C;
                    continue;
                }
                pc = 0x4178;
            }
            0x4178 => {
                h.a = h.rd(0xC842);
                h.and(0x80);
                if !h.zero {
                    pc = 0x41A7;
                    continue;
                }
                pc = 0x417F;
            }
            0x417F => {
                h.a = h.rd(0xC842);
                h.and(0x20);
                if !h.zero {
                    pc = 0x41B2;
                    continue;
                }
                pc = 0x4186;
            }
            0x4186 => {
                h.a = h.rd(0xC842);
                h.and(0x10);
                if !h.zero {
                    pc = 0x41BD;
                    continue;
                }
                pc = 0x418D;
            }
            0x418D => {
                h.a = h.rd(0xC76D);
                h.and(0x01);
                if !h.zero {
                    pc = 0x41C8;
                    continue;
                }
                pc = 0x4194;
            }
            0x4194 => {
                h.a = h.rd(0xC76D);
                h.and(0x02);
                if !h.zero {
                    pc = 0x41FA;
                    continue;
                }
                pc = 0x419B;
            }
            0x419B => {
                return;
            }
            0x419C => {
                h.a = 0x02;
                h.wr(0xDD64, h.a);
                h.a = 0x00;
                h.wr(0xFFCA, h.a);
                pc = 0x41DB;
                continue;
            }
            0x41A7 => {
                h.a = 0x00;
                h.wr(0xDD64, h.a);
                h.a = 0x00;
                h.wr(0xFFCA, h.a);
                pc = 0x41DB;
                continue;
            }
            0x41B2 => {
                h.a = 0x01;
                h.wr(0xDD64, h.a);
                h.a = 0x20;
                h.wr(0xFFCA, h.a);
                pc = 0x41DB;
                continue;
            }
            0x41BD => {
                h.a = 0x01;
                h.wr(0xDD64, h.a);
                h.a = 0x00;
                h.wr(0xFFCA, h.a);
                pc = 0x41DB;
                continue;
            }
            0x41C8 => {
                h.a = h.rd(0xC0E1);
                h.b = h.a;
                h.a = h.rd(0xDD64);
                h.sub(h.b);
                h.wr(0xDD64, h.a);
                h.a = h.rd(0xC0E1);
                h.xor(0x03);
                h.wr(0xC0E1, h.a);
                pc = 0x41DB;
            }
            0x41DB => {
                h.a = h.rd(0xC0E1);
                h.b = h.a;
                h.a = h.rd(0xDD64);
                h.add(h.b);
                h.wr(0xDD64, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDD65, h.a);
                h.set_hl(0xDD63);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(0x0205);
                h.call_out(0x0010);
                return;
            }
            0x41FA => {
                h.a = h.rd(0xC8DA);
                let v = h.a & !(1 << 7);
                h.a = v;
                h.wr(0xC8DA, h.a);
                b59_432d(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$420A`: reads `$C76D`, `$C842`, `$C8DA`, `$C8DC`; writes `$C0D8`, `$C8DA`, `$C8DC`; calls `$59:$4276`, `$59:$42EC`, `$59:$432D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_420a(h: &mut Home) {
    let mut pc: u16 = 0x420A;
    loop {
        match pc {
            0x420A => {
                h.a = h.rd(0xC76D);
                h.and(0x01);
                if !h.zero {
                    pc = 0x424A;
                    continue;
                }
                pc = 0x4211;
            }
            0x4211 => {
                b59_4276(h);
                h.a = h.rd(0xC76D);
                h.and(0x02);
                if !h.zero {
                    pc = 0x4250;
                    continue;
                }
                pc = 0x421B;
            }
            0x421B => {
                h.a = h.rd(0xC842);
                h.and(0x20);
                if !h.zero {
                    pc = 0x422A;
                    continue;
                }
                pc = 0x4222;
            }
            0x4222 => {
                h.a = h.rd(0xC842);
                h.and(0x10);
                if !h.zero {
                    pc = 0x423A;
                    continue;
                }
                pc = 0x4229;
            }
            0x4229 => {
                return;
            }
            0x422A => {
                h.a = h.rd(0xC8DC);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4232;
                    continue;
                }
                pc = 0x4230;
            }
            0x4230 => {
                h.a = 0xD7;
                pc = 0x4232;
            }
            0x4232 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DC, h.a);
                b59_42ec(h);
                return;
            }
            0x423A => {
                h.a = h.rd(0xC8DC);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(0xD7);
                if h.carry {
                    pc = 0x4243;
                    continue;
                }
                pc = 0x4242;
            }
            0x4242 => {
                let v = h.a;
                h.xor(v);
                pc = 0x4243;
            }
            0x4243 => {
                h.wr(0xC8DC, h.a);
                b59_42ec(h);
                return;
            }
            0x424A => {
                h.a = 0x01;
                h.wr(0xC0D8, h.a);
                return;
            }
            0x4250 => {
                h.a = h.rd(0xC8DA);
                let v = h.a & !(1 << 7);
                h.a = v;
                h.wr(0xC8DA, h.a);
                b59_432d(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4260`: writes `$C88A`, `$C88B`, `$C88C`, `$C88D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4260(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC88A, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC88B, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC88C, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC88D, h.a);
    h.set_hl(0xC88E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$4276`: reads `$C0E0`, `$DD62`, `$FFC8`; writes `$D7B4`, `$D7B5`, `$DD65`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4276(h: &mut Home) {
    let mut pc: u16 = 0x4276;
    loop {
        match pc {
            0x4276 => {
                h.set_hl(0xFFC3);
                h.a = 0x50;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x48;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC0E0);
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0xDD63);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(0x0205);
                h.call_out(0x0010);
                h.a = h.rd(0xFFC8);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x42A3;
            }
            0x42A3 => {
                h.set_hl(0x0402);
                h.call_out(0x0010);
                h.set_hl(0xDD62);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                h.a = h.rd(0xDD62);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x42BB;
            }
            0x42BB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD65, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$42C0`: reads `$C8DC`; writes `$C0E0`, `$C822`, `$C823`; calls home routines `$00:$1577`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_42c0(h: &mut Home) {
    h.a = h.rd(0xC8DC);
    h.l = h.a;
    h.wr(0xC0E0, h.a);
    h.h = 0x00;
    let v = h.hl();
    h.add_hl(v);
    h.a = h.l;
    h.add(0x63);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x43);
    h.h = h.a;
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.h = 0x80;
    h.l = 0x00;
    h.call_out(0x1577);
    h.a = h.rd(0xC8DC);
    h.wr(0xC823, h.a);
    h.a = 0x05;
    h.wr(0xC822, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
}

/// `$59:$42EC`: reads `$C0E0`, `$C0E8`, `$C0E9`, `$C0EA`, `$C8DC`; calls `$59:$5BA7`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_42ec(h: &mut Home) {
    h.a = h.rd(0xC0E0);
    h.l = h.a;
    h.h = 0x00;
    b59_5ba7(h);
    h.set_hl(0xC521);
    h.a = h.rd(0xC0E8);
    h.add(0xF0);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC0E9);
    h.add(0xF0);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC0EA);
    h.add(0xF0);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC8DC);
    h.l = h.a;
    h.h = 0x00;
    b59_5ba7(h);
    h.set_hl(0xC708);
    h.a = h.rd(0xC0E8);
    h.add(0xF0);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC0E9);
    h.add(0xF0);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC0EA);
    h.add(0xF0);
    h.wr(h.hl(), h.a);
    h.set_hl(0x5005);
    h.call_out(0x0010);
}

/// `$59:$432D`: reads `$C8DA`; calls `$59:$5CD2`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_432d(h: &mut Home) {
    let mut pc: u16 = 0x432D;
    loop {
        match pc {
            0x432D => {
                h.set_hl(0xC500);
                h.set_de(0x457F);
                b59_5cd2(h);
                h.a = h.rd(0xC8DA);
                h.set_hl(0x458B);
                h.and(0x01);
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
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.rd(0xC8DA);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x435B;
                    continue;
                }
                pc = 0x4357;
            }
            0x4357 => {
                h.a = 0xE8;
                pc = 0x435D;
                continue;
            }
            0x435B => {
                h.a = 0xE9;
                pc = 0x435D;
            }
            0x435D => {
                h.wr(h.hl(), h.a);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$458F`: writes `$C822`, `$C823`, `$C83E`, `$C83F`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5` ...; calls home routines `$00:$098F`, `$00:$122F`, `$00:$125D`, `$00:$1264`, `$00:$12C7`, `$00:$14CF`, `$00:$1688`; calls `$59:$52F2`, `$59:$5CD2`, `$59:$5D0F`, `$59:$5D27`; hands off to `$11CB`, `$125D`, `$1264`, `$14CF`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_458f(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC827);
    h.set_bc(0x0012);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.set_hl(0x99C1);
    h.a = h.l;
    h.wr(0xC83E, h.a);
    h.a = h.h;
    h.wr(0xC83F, h.a);
    h.call_out(0x1264);
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD60, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
    b59_5d0f(h);
    h.set_de(0x2E00);
    h.set_hl(0x8D00);
    h.call_out(0x14CF);
    h.set_hl(0x9700);
    h.set_de(0x0401);
    dispatch_home("far_store_window", h);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.a = 0x01;
    h.wr(0xC822, h.a);
    b59_52f2(h);
    h.set_hl(0x96C0);
    h.set_de(0x0401);
    dispatch_home("far_store_window", h);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    h.set_hl(0x4C02);
    h.call_out(0x0010);
    h.set_hl(0x97C0);
    h.set_de(0x0401);
    dispatch_home("far_store_window", h);
    h.a = 0x01;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    h.set_hl(0x4C02);
    h.call_out(0x0010);
    h.set_hl(0x8800);
    h.set_de(0x0401);
    dispatch_home("far_store_window", h);
    h.a = 0x05;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    h.set_hl(0x4C02);
    h.call_out(0x0010);
    h.set_hl(0x8B00);
    h.set_de(0x1202);
    dispatch_home("far_store_window", h);
    b59_5d27(h);
    h.set_de(0x5E2F);
    h.set_hl(0xC500);
    b59_5cd2(h);
    h.a = 0xFC;
    h.call_out(0x1688);
    h.set_hl(0x9800);
    h.a = h.l;
    h.wr(0xD9F8, h.a);
    h.a = h.h;
    h.wr(0xD9F9, h.a);
    h.set_hl(0x5005);
    h.call_out(0x0010);
    h.a = 0x07;
    h.wr(0xFFB5, h.a);
    h.a = 0xFF;
    h.wr(0xFFB6, h.a);
    h.a = 0xD8;
    h.wr(0xFFBB, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    dispatch_home("scroll_to_hardware", h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    h.call_out(0x125D);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$59:$4680`: reads `$C0D9`; dispatches through `rst $00` jump tables of 44 entries; calls `$59:$46DC`, `$59:$46E5`, `$59:$46FB`, `$59:$4705`, `$59:$470F`, `$59:$4725`, `$59:$473B`, `$59:$474D` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4680(h: &mut Home) {
    let mut pc: u16 = 0x4680;
    loop {
        match pc {
            0x4680 => {
                h.a = h.rd(0xC0D9);
                h.set_hl(0x4684);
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
            0x46DC => {
                b59_46dc(h);
                return;
            }
            0x46E5 => {
                b59_46e5(h);
                return;
            }
            0x46FB => {
                b59_46fb(h);
                return;
            }
            0x4705 => {
                b59_4705(h);
                return;
            }
            0x470F => {
                b59_470f(h);
                return;
            }
            0x4725 => {
                b59_4725(h);
                return;
            }
            0x473B => {
                b59_473b(h);
                return;
            }
            0x474D => {
                b59_474d(h);
                return;
            }
            0x4785 => {
                b59_4785(h);
                return;
            }
            0x4796 => {
                b59_4796(h);
                return;
            }
            0x47A7 => {
                b59_47a7(h);
                return;
            }
            0x47B8 => {
                b59_47b8(h);
                return;
            }
            0x47C9 => {
                b59_47c9(h);
                return;
            }
            0x47DA => {
                b59_47da(h);
                return;
            }
            0x47EB => {
                b59_47eb(h);
                return;
            }
            0x47FC => {
                b59_47fc(h);
                return;
            }
            0x4806 => {
                b59_4806(h);
                return;
            }
            0x5BFC => {
                b59_5bfc(h);
                return;
            }
            0x5C25 => {
                b59_5c25(h);
                return;
            }
            0x5C4E => {
                b59_5c4e(h);
                return;
            }
            0x5C77 => {
                b59_5c77(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$46DC`: calls `$59:$5CF7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_46dc(h: &mut Home) {
    let mut pc: u16 = 0x46DC;
    loop {
        match pc {
            0x46DC => {
                b59_5cf7(h);
                if !h.zero {
                    return;
                }
                pc = 0x46E0;
            }
            0x46E0 => {
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$46E5`: writes `$C822`, `$C823`; calls `$59:$52F2`, `$59:$5D03`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_46e5(h: &mut Home) {
    let mut pc: u16 = 0x46E5;
    loop {
        match pc {
            0x46E5 => {
                b59_5d03(h);
                if !h.zero {
                    return;
                }
                pc = 0x46E9;
            }
            0x46E9 => {
                h.a = 0x01;
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                b59_52f2(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$46FB`: reads `$C825`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_46fb(h: &mut Home) {
    let mut pc: u16 = 0x46FB;
    loop {
        match pc {
            0x46FB => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4700;
            }
            0x4700 => {
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4705`: reads `$C850`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4705(h: &mut Home) {
    let mut pc: u16 = 0x4705;
    loop {
        match pc {
            0x4705 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x470A;
            }
            0x470A => {
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$470F`: reads `$C0DA`; writes `$C0DA`; calls `$59:$5CA0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_470f(h: &mut Home) {
    let mut pc: u16 = 0x470F;
    loop {
        match pc {
            0x470F => {
                b59_5ca0(h);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0DA);
                h.cp(0x0F);
                if !h.zero {
                    return;
                }
                pc = 0x471C;
            }
            0x471C => {
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0DA, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4725`: reads `$C0DA`; writes `$C0DA`; calls `$59:$5CA0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4725(h: &mut Home) {
    let mut pc: u16 = 0x4725;
    loop {
        match pc {
            0x4725 => {
                b59_5ca0(h);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0DA);
                h.cp(0x28);
                if !h.zero {
                    return;
                }
                pc = 0x4732;
            }
            0x4732 => {
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0DA, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$473B`: writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_473b(h: &mut Home) {
    h.a = 0x02;
    h.wr(0xC823, h.a);
    h.a = 0x01;
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$474D`: reads `$C825`; writes `$C0DB`, `$C822`, `$C823`, `$DB56`, `$DB57`; calls `$59:$52F2`, `$59:$5CD2`, `$59:$5D27`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_474d(h: &mut Home) {
    let mut pc: u16 = 0x474D;
    loop {
        match pc {
            0x474D => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4752;
            }
            0x4752 => {
                h.a = 0x01;
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                b59_52f2(h);
                b59_5d27(h);
                h.set_de(0x5E9A);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.set_hl(0xC621);
                h.wr(h.hl(), 0xE8);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0DB, h.a);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4785`: writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4785(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$4796`: writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4796(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$47A7`: writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_47a7(h: &mut Home) {
    h.a = 0x02;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$47B8`: writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_47b8(h: &mut Home) {
    h.a = 0x03;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$47C9`: writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_47c9(h: &mut Home) {
    h.a = 0x04;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$47DA`: writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_47da(h: &mut Home) {
    h.a = 0x05;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$47EB`: writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_47eb(h: &mut Home) {
    h.a = 0x06;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$47FC`: calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_47fc(h: &mut Home) {
    h.a = 0x04;
    h.call_out(0x1688);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$4806`: reads `$C850`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4806(h: &mut Home) {
    let mut pc: u16 = 0x4806;
    loop {
        match pc {
            0x4806 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x480B;
            }
            0x480B => {
                h.a = 0x00;
                h.wr(0xC88A, h.a);
                h.a = 0x00;
                h.wr(0xC88B, h.a);
                h.a = 0x00;
                h.wr(0xC88C, h.a);
                h.a = 0x00;
                h.wr(0xC88D, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4824`: writes `$C83E`, `$C83F`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$C8EC`, `$D9EA` ...; calls home routines `$00:$122F`, `$00:$125D`, `$00:$1264`, `$00:$12C7`, `$00:$14CF`, `$00:$1688`; calls `$59:$4EC6`, `$59:$5087`, `$59:$513C`, `$59:$5D0F`; hands off to `$11CB`, `$125D`, `$1264`, `$14CF`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4824(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC827);
    h.set_bc(0x0012);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xD9F4);
    h.set_bc(0x0008);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC8E2);
    h.set_bc(0x0008);
    dispatch_home("fill_bc", h);
    h.set_hl(0x99C1);
    h.a = h.l;
    h.wr(0xC83E, h.a);
    h.a = h.h;
    h.wr(0xC83F, h.a);
    h.set_hl(0x9800);
    h.a = h.l;
    h.wr(0xD9F8, h.a);
    h.a = h.h;
    h.wr(0xD9F9, h.a);
    h.a = h.l;
    h.wr(0xD9EA, h.a);
    h.a = h.h;
    h.wr(0xD9EB, h.a);
    h.call_out(0x1264);
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD60, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EC, h.a);
    b59_5d0f(h);
    b59_513c(h);
    h.set_de(0x2E00);
    h.set_hl(0x8D00);
    h.call_out(0x14CF);
    b59_4ec6(h);
    b59_5087(h);
    h.a = 0xFC;
    h.call_out(0x1688);
    h.a = 0x07;
    h.wr(0xFFB5, h.a);
    h.a = 0xFF;
    h.wr(0xFFB6, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    h.a = 0x00;
    h.wr(0xFFBB, h.a);
    dispatch_home("scroll_to_hardware", h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    h.call_out(0x125D);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$59:$48D0`: reads `$C0D8`, `$C842`, `$C843`, `$C850`; writes `$C76C`, `$C76D`; dispatches through `rst $00` jump tables of 9 entries; calls `$59:$48FE`, `$59:$49BE`, `$59:$4A6A`, `$59:$4B69`, `$59:$4BCF`, `$59:$4CD2`, `$59:$4D73`, `$59:$4E40` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_48d0(h: &mut Home) {
    let mut pc: u16 = 0x48D0;
    loop {
        match pc {
            0x48D0 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x48D5;
            }
            0x48D5 => {
                h.a = h.rd(0xC843);
                h.xor(0xFF);
                h.b = h.a;
                h.a = h.rd(0xC842);
                h.wr(0xC76C, h.a);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x48E5;
                    continue;
                }
                pc = 0x48E4;
            }
            0x48E4 => {
                h.and(h.b);
                pc = 0x48E5;
            }
            0x48E5 => {
                h.wr(0xC76D, h.a);
                h.a = h.rd(0xC0D8);
                h.set_hl(0x48EC);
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
            0x48FE => {
                b59_48fe(h);
                return;
            }
            0x49BE => {
                b59_49be(h);
                return;
            }
            0x4A6A => {
                b59_4a6a(h);
                return;
            }
            0x4B69 => {
                b59_4b69(h);
                return;
            }
            0x4BCF => {
                b59_4bcf(h);
                return;
            }
            0x4CD2 => {
                b59_4cd2(h);
                return;
            }
            0x4D73 => {
                b59_4d73(h);
                return;
            }
            0x4E40 => {
                b59_4e40(h);
                return;
            }
            0x4E7F => {
                b59_4e7f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$48FE`: reads `$C76C`, `$C76D`, `$C8DA`, `$C8DF`; writes `$C0D8`, `$C0D9`, `$C8DA`, `$C8DF`, `$C8E0`, `$C8E1`, `$D9F4`, `$D9F6`; calls `$59:$4EC6`, `$59:$5279`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_48fe(h: &mut Home) {
    let mut pc: u16 = 0x48FE;
    loop {
        match pc {
            0x48FE => {
                h.a = h.rd(0xC8DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4912;
                    continue;
                }
                pc = 0x4904;
            }
            0x4904 => {
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DF);
                h.cp(0x08);
                if h.carry {
                    return;
                }
                pc = 0x490E;
            }
            0x490E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                pc = 0x4912;
            }
            0x4912 => {
                b59_5279(h);
                h.a = h.rd(0xC76D);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4933;
                    continue;
                }
                pc = 0x491C;
            }
            0x491C => {
                h.a = h.rd(0xC76C);
                h.and(0xC0);
                if !h.zero {
                    pc = 0x495A;
                    continue;
                }
                pc = 0x4923;
            }
            0x4923 => {
                h.a = h.rd(0xC76C);
                h.and(0x30);
                if !h.zero {
                    pc = 0x497B;
                    continue;
                }
                pc = 0x492A;
            }
            0x492A => {
                h.a = h.rd(0xC76D);
                h.and(0x02);
                if !h.zero {
                    pc = 0x499C;
                    continue;
                }
                pc = 0x4932;
            }
            0x4932 => {
                return;
            }
            0x4933 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                h.a = 0x01;
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DA);
                let v = h.a | (1 << 7);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = 0x02;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                h.a = 0x01;
                h.wr(0xC0D8, h.a);
                return;
            }
            0x495A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DA);
                h.xor(0x01);
                h.wr(0xC8DA, h.a);
                h.a = 0x02;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x497B => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DA);
                h.xor(0x02);
                h.wr(0xC8DA, h.a);
                h.a = 0x02;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x499C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x02;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                h.a = 0x04;
                h.wr(0xC0D8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$49BE`: reads `$C0D9`; dispatches through `rst $00` jump tables of 3 entries; calls `$59:$49C8`, `$59:$49DD`, `$59:$49F2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_49be(h: &mut Home) {
    let mut pc: u16 = 0x49BE;
    loop {
        match pc {
            0x49BE => {
                h.a = h.rd(0xC0D9);
                h.set_hl(0x49C2);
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
            0x49C8 => {
                b59_49c8(h);
                return;
            }
            0x49DD => {
                b59_49dd(h);
                return;
            }
            0x49F2 => {
                b59_49f2(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$49C8`: writes `$D9F4`, `$D9F5`, `$D9F6`; calls `$59:$4EC6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_49c8(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xD9F6, h.a);
    h.a = 0x01;
    h.wr(0xD9F5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9F4, h.a);
    b59_4ec6(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$49DD`: reads `$C8DA`; writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_49dd(h: &mut Home) {
    h.a = h.rd(0xC8DA);
    h.and(0x03);
    h.wr(0xC823, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$49F2`: reads `$C825`, `$C8DA`, `$CA8D`; writes `$C0D8`, `$C0D9`, `$C8DA`, `$C8E1`, `$D9F4`, `$D9F5`, `$D9F6`; calls `$59:$4EC6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_49f2(h: &mut Home) {
    let mut pc: u16 = 0x49F2;
    loop {
        match pc {
            0x49F2 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x49F7;
            }
            0x49F7 => {
                h.a = h.rd(0xC8DA);
                let v = h.a & !(1 << 7);
                h.a = v;
                h.cp(0x01);
                if h.zero {
                    pc = 0x4A1E;
                    continue;
                }
                pc = 0x4A00;
            }
            0x4A00 => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x4A59;
                    continue;
                }
                pc = 0x4A04;
            }
            0x4A04 => {
                h.wr(0xC8DA, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                h.wr(0xC0D9, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4A1E => {
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if !h.carry {
                    pc = 0x4A3F;
                    continue;
                }
                pc = 0x4A25;
            }
            0x4A25 => {
                h.a = 0x02;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F6, h.a);
                h.a = 0x02;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4A3F => {
                h.a = 0x05;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F6, h.a);
                h.a = 0x04;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4A59 => {
                h.wr(0xC8DA, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.a = 0x04;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4A6A`: reads `$C76C`, `$C76D`, `$C8DA`, `$C8DB`, `$C8DF`, `$C8E3`, `$CA8D`; writes `$C0D8`, `$C0D9`, `$C8DA`, `$C8DB`, `$C8DF`, `$C8E0`, `$C8E1`, `$C8E3` ...; calls `$59:$4EC6`, `$59:$5279`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4a6a(h: &mut Home) {
    let mut pc: u16 = 0x4A6A;
    loop {
        match pc {
            0x4A6A => {
                h.a = h.rd(0xC8DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A7E;
                    continue;
                }
                pc = 0x4A70;
            }
            0x4A70 => {
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DF);
                h.cp(0x08);
                if h.carry {
                    return;
                }
                pc = 0x4A7A;
            }
            0x4A7A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                pc = 0x4A7E;
            }
            0x4A7E => {
                b59_5279(h);
                h.a = h.rd(0xC76D);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA0;
                    continue;
                }
                pc = 0x4A88;
            }
            0x4A88 => {
                h.a = h.rd(0xC76C);
                h.and(0x40);
                if !h.zero {
                    pc = 0x4AC7;
                    continue;
                }
                pc = 0x4A8F;
            }
            0x4A8F => {
                h.a = h.rd(0xC76C);
                h.and(0x80);
                if !h.zero {
                    pc = 0x4AEE;
                    continue;
                }
                pc = 0x4A97;
            }
            0x4A97 => {
                h.a = h.rd(0xC76D);
                h.and(0x02);
                if !h.zero {
                    pc = 0x4B15;
                    continue;
                }
                pc = 0x4A9F;
            }
            0x4A9F => {
                return;
            }
            0x4AA0 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                h.a = 0x01;
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DB);
                let v = h.a | (1 << 7);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.a = 0x02;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                h.a = 0x03;
                h.wr(0xC0D8, h.a);
                return;
            }
            0x4AC7 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4ADC;
                    continue;
                }
                pc = 0x4AD9;
            }
            0x4AD9 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x4ADE;
                continue;
            }
            0x4ADC => {
                h.a = 0x03;
                pc = 0x4ADE;
            }
            0x4ADE => {
                h.wr(0xC8DB, h.a);
                h.a = 0x02;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4AEE => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DB);
                h.cp(0x03);
                if h.zero {
                    pc = 0x4B04;
                    continue;
                }
                pc = 0x4B01;
            }
            0x4B01 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                pc = 0x4B05;
                continue;
            }
            0x4B04 => {
                let v = h.a;
                h.xor(v);
                pc = 0x4B05;
            }
            0x4B05 => {
                h.wr(0xC8DB, h.a);
                h.a = 0x02;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4B15 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.carry {
                    pc = 0x4B4A;
                    continue;
                }
                pc = 0x4B28;
            }
            0x4B28 => {
                h.a = h.rd(0xC8E3);
                let v = h.a & !(1 << 7);
                h.a = v;
                h.wr(0xC8E3, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F6, h.a);
                h.a = 0x04;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                h.a = 0x05;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                return;
            }
            0x4B4A => {
                h.a = h.rd(0xC8DA);
                let v = h.a & !(1 << 7);
                h.a = v;
                h.wr(0xC8DA, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                h.wr(0xC0D9, h.a);
                h.wr(0xC8DB, h.a);
                h.wr(0xD9F6, h.a);
                h.wr(0xD9F5, h.a);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4B69`: reads `$C0D9`; dispatches through `rst $00` jump tables of 1 entries; calls `$59:$49C8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4b69(h: &mut Home) {
    let mut pc: u16 = 0x4B69;
    loop {
        match pc {
            0x4B69 => {
                h.a = h.rd(0xC0D9);
                h.set_hl(0x4B6D);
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
            0x49C8 => {
                b59_49c8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4B73`: reads `$C8DB`; writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4b73(h: &mut Home) {
    h.a = h.rd(0xC8DB);
    h.and(0x03);
    h.add(0x04);
    h.wr(0xC823, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$4B8A`: reads `$C825`, `$C8DB`; writes `$C0D8`, `$C0D9`, `$C8DB`, `$D9F4`, `$D9F5`, `$D9F6`; calls `$59:$4EC6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4b8a(h: &mut Home) {
    let mut pc: u16 = 0x4B8A;
    loop {
        match pc {
            0x4B8A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4B8F;
            }
            0x4B8F => {
                h.a = h.rd(0xC8DB);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x4BB6;
                    continue;
                }
                pc = 0x4B98;
            }
            0x4B98 => {
                let v = h.a & !(1 << 7);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.a = 0x02;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                h.wr(0xD9F6, h.a);
                h.a = 0x02;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4BB6 => {
                h.a = 0x06;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                h.wr(0xD9F6, h.a);
                h.a = 0x05;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4BCF`: reads `$C0D9`; dispatches through `rst $00` jump tables of 4 entries; calls `$59:$4BDB`, `$59:$4C01`, `$59:$4CA3`, `$59:$4CB4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4bcf(h: &mut Home) {
    let mut pc: u16 = 0x4BCF;
    loop {
        match pc {
            0x4BCF => {
                h.a = h.rd(0xC0D9);
                h.set_hl(0x4BD3);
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
            0x4BDB => {
                b59_4bdb(h);
                return;
            }
            0x4C01 => {
                b59_4c01(h);
                return;
            }
            0x4CA3 => {
                b59_4ca3(h);
                return;
            }
            0x4CB4 => {
                b59_4cb4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4BDB`: writes `$C822`, `$C823`, `$C8E2`, `$D9F4`, `$D9F5`, `$D9F6`; calls `$59:$4EC6`, `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4bdb(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC8E2, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9F6, h.a);
    h.a = 0x03;
    h.wr(0xD9F5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9F4, h.a);
    b59_4ec6(h);
    h.a = 0x08;
    h.wr(0xC823, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$4C01`: reads `$C76C`, `$C76D`, `$C8DF`, `$C8E2`; writes `$C0D8`, `$C0D9`, `$C8DF`, `$C8E0`, `$C8E1`, `$C8E2`, `$D9F4`, `$D9F5` ...; calls `$59:$4EC6`, `$59:$5279`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4c01(h: &mut Home) {
    let mut pc: u16 = 0x4C01;
    loop {
        match pc {
            0x4C01 => {
                h.a = h.rd(0xC8DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4C15;
                    continue;
                }
                pc = 0x4C07;
            }
            0x4C07 => {
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DF);
                h.cp(0x08);
                if h.carry {
                    return;
                }
                pc = 0x4C11;
            }
            0x4C11 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                pc = 0x4C15;
            }
            0x4C15 => {
                b59_5279(h);
                h.a = h.rd(0xC76D);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4C2E;
                    continue;
                }
                pc = 0x4C1F;
            }
            0x4C1F => {
                h.a = h.rd(0xC76C);
                h.and(0xC0);
                if !h.zero {
                    pc = 0x4C59;
                    continue;
                }
                pc = 0x4C26;
            }
            0x4C26 => {
                h.a = h.rd(0xC76D);
                h.and(0x02);
                if !h.zero {
                    pc = 0x4C7F;
                    continue;
                }
                pc = 0x4C2D;
            }
            0x4C2D => {
                return;
            }
            0x4C2E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                h.a = 0x01;
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E2);
                let v = h.a | (1 << 7);
                h.a = v;
                h.wr(0xC8E2, h.a);
                h.a = 0x01;
                h.wr(0xD9F6, h.a);
                h.a = 0x03;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4C59 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E2);
                h.xor(0x01);
                h.wr(0xC8E2, h.a);
                h.a = 0x01;
                h.wr(0xD9F6, h.a);
                h.a = 0x03;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4C7F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4CA3`: reads `$C8E2`; writes `$C0D8`, `$C0D9`, `$C8E0`, `$C8E1`, `$D9F4`, `$D9F5`, `$D9F6`; calls home routines `$00:$1688`; calls `$59:$4EC6`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4ca3(h: &mut Home) {
    let mut pc: u16 = 0x4CA3;
    loop {
        match pc {
            0x4C7F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                return;
            }
            0x4CA3 => {
                h.a = h.rd(0xC8E2);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4C7F;
                    continue;
                }
                pc = 0x4CAA;
            }
            0x4CAA => {
                h.a = 0x04;
                h.call_out(0x1688);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4CB4`: reads `$C850`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4cb4(h: &mut Home) {
    let mut pc: u16 = 0x4CB4;
    loop {
        match pc {
            0x4CB4 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4CB9;
            }
            0x4CB9 => {
                h.a = 0x00;
                h.wr(0xC88A, h.a);
                h.a = 0x00;
                h.wr(0xC88B, h.a);
                h.a = 0x00;
                h.wr(0xC88C, h.a);
                h.a = 0x00;
                h.wr(0xC88D, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4CD2`: reads `$C76C`, `$C76D`, `$C8DA`, `$C8DF`, `$C8E3`; writes `$C0D8`, `$C0D9`, `$C8DA`, `$C8DF`, `$C8E0`, `$C8E1`, `$C8E3`, `$D9F4` ...; calls `$59:$4EC6`, `$59:$5279`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4cd2(h: &mut Home) {
    let mut pc: u16 = 0x4CD2;
    loop {
        match pc {
            0x4CD2 => {
                h.a = h.rd(0xC8DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4CE6;
                    continue;
                }
                pc = 0x4CD8;
            }
            0x4CD8 => {
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DF);
                h.cp(0x08);
                if h.carry {
                    return;
                }
                pc = 0x4CE2;
            }
            0x4CE2 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                pc = 0x4CE6;
            }
            0x4CE6 => {
                b59_5279(h);
                h.a = h.rd(0xC76D);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4CFF;
                    continue;
                }
                pc = 0x4CF0;
            }
            0x4CF0 => {
                h.a = h.rd(0xC76C);
                h.and(0xC0);
                if !h.zero {
                    pc = 0x4D26;
                    continue;
                }
                pc = 0x4CF7;
            }
            0x4CF7 => {
                h.a = h.rd(0xC76D);
                h.and(0x02);
                if !h.zero {
                    pc = 0x4D47;
                    continue;
                }
                pc = 0x4CFE;
            }
            0x4CFE => {
                return;
            }
            0x4CFF => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                h.a = 0x01;
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E3);
                let v = h.a | (1 << 7);
                h.a = v;
                h.wr(0xC8E3, h.a);
                h.a = 0x01;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                h.a = 0x07;
                h.wr(0xC0D8, h.a);
                return;
            }
            0x4D26 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E3);
                h.xor(0x01);
                h.wr(0xC8E3, h.a);
                h.a = 0x01;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4D47 => {
                h.a = h.rd(0xC8DA);
                let v = h.a & !(1 << 7);
                h.a = v;
                h.wr(0xC8DA, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4D73`: reads `$C76C`, `$C76D`, `$C8DF`, `$C8E4`; writes `$C0D8`, `$C0D9`, `$C8DF`, `$C8E0`, `$C8E1`, `$C8E4`, `$D9F4`, `$D9F5` ...; calls `$59:$4EC6`, `$59:$5279`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4d73(h: &mut Home) {
    let mut pc: u16 = 0x4D73;
    loop {
        match pc {
            0x4D73 => {
                h.a = h.rd(0xC8DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4D87;
                    continue;
                }
                pc = 0x4D79;
            }
            0x4D79 => {
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8DF);
                h.cp(0x08);
                if h.carry {
                    return;
                }
                pc = 0x4D83;
            }
            0x4D83 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                pc = 0x4D87;
            }
            0x4D87 => {
                b59_5279(h);
                h.a = h.rd(0xC76D);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4DA7;
                    continue;
                }
                pc = 0x4D91;
            }
            0x4D91 => {
                h.a = h.rd(0xC76C);
                h.and(0x40);
                if !h.zero {
                    pc = 0x4DCE;
                    continue;
                }
                pc = 0x4D98;
            }
            0x4D98 => {
                h.a = h.rd(0xC76C);
                h.and(0x80);
                if !h.zero {
                    pc = 0x4DF5;
                    continue;
                }
                pc = 0x4D9F;
            }
            0x4D9F => {
                h.a = h.rd(0xC76D);
                h.and(0x02);
                if !h.zero {
                    pc = 0x4E1A;
                    continue;
                }
                pc = 0x4DA6;
            }
            0x4DA6 => {
                return;
            }
            0x4DA7 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                h.a = 0x01;
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E4);
                let v = h.a | (1 << 7);
                h.a = v;
                h.wr(0xC8E4, h.a);
                h.a = 0x01;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                h.a = 0x08;
                h.wr(0xC0D8, h.a);
                return;
            }
            0x4DCE => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E4);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4DE3;
                    continue;
                }
                pc = 0x4DE0;
            }
            0x4DE0 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x4DE5;
                continue;
            }
            0x4DE3 => {
                h.a = 0x02;
                pc = 0x4DE5;
            }
            0x4DE5 => {
                h.wr(0xC8E4, h.a);
                h.a = 0x01;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4DF5 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E4);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(0x03);
                if h.carry {
                    pc = 0x4E0A;
                    continue;
                }
                pc = 0x4E09;
            }
            0x4E09 => {
                let v = h.a;
                h.xor(v);
                pc = 0x4E0A;
            }
            0x4E0A => {
                h.wr(0xC8E4, h.a);
                h.a = 0x01;
                h.wr(0xD9F6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            0x4E1A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                h.set_hl(0xC8DF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F6, h.a);
                h.a = 0x02;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                h.a = 0x02;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4E40`: reads `$C0D9`; dispatches through `rst $00` jump tables of 1 entries; calls `$59:$49C8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4e40(h: &mut Home) {
    let mut pc: u16 = 0x4E40;
    loop {
        match pc {
            0x4E40 => {
                h.a = h.rd(0xC0D9);
                h.set_hl(0x4E44);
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
            0x49C8 => {
                b59_49c8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4E4A`: reads `$C8E3`; writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4e4a(h: &mut Home) {
    h.a = h.rd(0xC8E3);
    h.and(0x03);
    h.add(0x09);
    h.wr(0xC823, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$4E61`: reads `$C825`; writes `$C0D8`, `$C0D9`, `$D9F4`, `$D9F5`, `$D9F6`; calls `$59:$4EC6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4e61(h: &mut Home) {
    let mut pc: u16 = 0x4E61;
    loop {
        match pc {
            0x4E61 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4E66;
            }
            0x4E66 => {
                h.a = 0x02;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                h.wr(0xD9F6, h.a);
                h.a = 0x02;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4E7F`: reads `$C0D9`; dispatches through `rst $00` jump tables of 1 entries; calls `$59:$49C8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4e7f(h: &mut Home) {
    let mut pc: u16 = 0x4E7F;
    loop {
        match pc {
            0x4E7F => {
                h.a = h.rd(0xC0D9);
                h.set_hl(0x4E83);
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
            0x49C8 => {
                b59_49c8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4E89`: reads `$C8E4`; writes `$C822`, `$C823`; calls `$59:$52E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4e89(h: &mut Home) {
    h.a = h.rd(0xC8E4);
    h.and(0x03);
    h.add(0x0B);
    h.wr(0xC823, h.a);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    b59_52e4(h);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$59:$4EA0`: reads `$C825`, `$C8E4`; writes `$C0D8`, `$C0D9`, `$C8E4`, `$D9F4`, `$D9F5`, `$D9F6`; calls `$59:$4EC6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4ea0(h: &mut Home) {
    let mut pc: u16 = 0x4EA0;
    loop {
        match pc {
            0x4EA0 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4EA5;
            }
            0x4EA5 => {
                h.a = h.rd(0xC8E4);
                let v = h.a & !(1 << 7);
                h.a = v;
                h.wr(0xC8E4, h.a);
                h.a = 0x06;
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D9, h.a);
                h.wr(0xD9F6, h.a);
                h.a = 0x05;
                h.wr(0xD9F5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F4, h.a);
                b59_4ec6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4EC6`: reads `$D9F4`, `$D9F5`; dispatches through `rst $00` jump tables of 6 entries; calls `$59:$4EDB`, `$59:$4F20`, `$59:$4F32`, `$59:$4F77`, `$59:$4FC9`, `$59:$500C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4ec6(h: &mut Home) {
    let mut pc: u16 = 0x4EC6;
    loop {
        match pc {
            0x4EC6 => {
                h.a = h.rd(0xD9F4);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4ECB;
            }
            0x4ECB => {
                h.a = h.rd(0xD9F5);
                h.set_hl(0x4ECF);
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
            0x4EDB => {
                b59_4edb(h);
                return;
            }
            0x4F20 => {
                b59_4f20(h);
                return;
            }
            0x4F32 => {
                b59_4f32(h);
                return;
            }
            0x4F77 => {
                b59_4f77(h);
                return;
            }
            0x4FC9 => {
                b59_4fc9(h);
                return;
            }
            0x500C => {
                b59_500c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4EDB`: reads `$D9F6`; dispatches through `rst $00` jump tables of 3 entries; calls `$59:$4EE5`, `$59:$4EEB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4edb(h: &mut Home) {
    let mut pc: u16 = 0x4EDB;
    loop {
        match pc {
            0x4EDB => {
                h.a = h.rd(0xD9F6);
                h.set_hl(0x4EDF);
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
            0x4EE5 => {
                b59_4ee5(h);
                return;
            }
            0x4EEB => {
                b59_4eeb(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4EE5` (also entered at `$59:$4EEB`): reads `$C8DA`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5060`, `$59:$5BF1`, `$59:$5CD2`, `$59:$5D4F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4ee5(h: &mut Home) {
    let mut pc: u16 = 0x4EE5;
    loop {
        match pc {
            0x4EE5 => {
                b59_5d4f(h);
                b59_5060(h);
                h.set_de(0x608F);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8DA);
                h.and(0x0F);
                h.set_hl(0x52D0);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8DA);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4F1B;
                    continue;
                }
                pc = 0x4F16;
            }
            0x4F16 => {
                h.wr(h.hl(), 0xE9);
                pc = 0x504D;
                continue;
            }
            0x4F1B => {
                h.wr(h.hl(), 0xE8);
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4EEB`: reads `$C8DA`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5BF1`, `$59:$5CD2`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4eeb(h: &mut Home) {
    let mut pc: u16 = 0x4EEB;
    loop {
        match pc {
            0x4EEB => {
                h.set_de(0x608F);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8DA);
                h.and(0x0F);
                h.set_hl(0x52D0);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8DA);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4F1B;
                    continue;
                }
                pc = 0x4F16;
            }
            0x4F16 => {
                h.wr(h.hl(), 0xE9);
                pc = 0x504D;
                continue;
            }
            0x4F1B => {
                h.wr(h.hl(), 0xE8);
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4F20`: writes `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5060`, `$59:$5CD2`, `$59:$5D4F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4f20(h: &mut Home) {
    let mut pc: u16 = 0x4F20;
    loop {
        match pc {
            0x4F20 => {
                b59_5d4f(h);
                b59_5060(h);
                h.set_de(0x5DC4);
                h.set_hl(0xC500);
                b59_5cd2(h);
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4F32`: reads `$D9F6`; dispatches through `rst $00` jump tables of 3 entries; calls `$59:$4F3C`, `$59:$4F42`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4f32(h: &mut Home) {
    let mut pc: u16 = 0x4F32;
    loop {
        match pc {
            0x4F32 => {
                h.a = h.rd(0xD9F6);
                h.set_hl(0x4F36);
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
            0x4F3C => {
                b59_4f3c(h);
                return;
            }
            0x4F42 => {
                b59_4f42(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4F3C` (also entered at `$59:$4F42`): reads `$C8DB`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5060`, `$59:$5BF1`, `$59:$5CD2`, `$59:$5D4F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4f3c(h: &mut Home) {
    let mut pc: u16 = 0x4F3C;
    loop {
        match pc {
            0x4F3C => {
                b59_5d4f(h);
                b59_5060(h);
                h.set_de(0x611D);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8DB);
                h.and(0x0F);
                h.set_hl(0x52D8);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4F72;
                    continue;
                }
                pc = 0x4F6D;
            }
            0x4F6D => {
                h.wr(h.hl(), 0xE9);
                pc = 0x504D;
                continue;
            }
            0x4F72 => {
                h.wr(h.hl(), 0xE8);
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4F42`: reads `$C8DB`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5BF1`, `$59:$5CD2`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4f42(h: &mut Home) {
    let mut pc: u16 = 0x4F42;
    loop {
        match pc {
            0x4F42 => {
                h.set_de(0x611D);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8DB);
                h.and(0x0F);
                h.set_hl(0x52D8);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4F72;
                    continue;
                }
                pc = 0x4F6D;
            }
            0x4F6D => {
                h.wr(h.hl(), 0xE9);
                pc = 0x504D;
                continue;
            }
            0x4F72 => {
                h.wr(h.hl(), 0xE8);
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4F77`: reads `$D9F6`; dispatches through `rst $00` jump tables of 2 entries; calls `$59:$4F7F`, `$59:$4F8E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4f77(h: &mut Home) {
    let mut pc: u16 = 0x4F77;
    loop {
        match pc {
            0x4F77 => {
                h.a = h.rd(0xD9F6);
                h.set_hl(0x4F7B);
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
            0x4F7F => {
                b59_4f7f(h);
                return;
            }
            0x4F8E => {
                b59_4f8e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4F7F` (also entered at `$59:$4F8E`): reads `$C8E2`, `$D9F6`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5060`, `$59:$5BF1`, `$59:$5CD2`, `$59:$5D4F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4f7f(h: &mut Home) {
    let mut pc: u16 = 0x4F7F;
    loop {
        match pc {
            0x4F7F => {
                b59_5d4f(h);
                b59_5060(h);
                h.set_de(0x5DC4);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.set_de(0x5F1C);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8E2);
                h.and(0x0F);
                h.set_hl(0x52E0);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8E2);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4FBD;
                    continue;
                }
                pc = 0x4FB9;
            }
            0x4FB9 => {
                h.wr(h.hl(), 0xE9);
                pc = 0x4FBF;
                continue;
            }
            0x4FBD => {
                h.wr(h.hl(), 0xE8);
                pc = 0x4FBF;
            }
            0x4FBF => {
                h.a = h.rd(0xD9F6);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5056;
                    continue;
                }
                pc = 0x4FC6;
            }
            0x4FC6 => {
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                pc = 0x5056;
            }
            0x5056 => {
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4F8E`: reads `$C8E2`, `$D9F6`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5BF1`, `$59:$5CD2`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4f8e(h: &mut Home) {
    let mut pc: u16 = 0x4F8E;
    loop {
        match pc {
            0x4F8E => {
                h.set_de(0x5F1C);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8E2);
                h.and(0x0F);
                h.set_hl(0x52E0);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8E2);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4FBD;
                    continue;
                }
                pc = 0x4FB9;
            }
            0x4FB9 => {
                h.wr(h.hl(), 0xE9);
                pc = 0x4FBF;
                continue;
            }
            0x4FBD => {
                h.wr(h.hl(), 0xE8);
                pc = 0x4FBF;
            }
            0x4FBF => {
                h.a = h.rd(0xD9F6);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5056;
                    continue;
                }
                pc = 0x4FC6;
            }
            0x4FC6 => {
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                pc = 0x5056;
            }
            0x5056 => {
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4FC9`: reads `$D9F6`; dispatches through `rst $00` jump tables of 2 entries; calls `$59:$4FD1`, `$59:$4FD7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4fc9(h: &mut Home) {
    let mut pc: u16 = 0x4FC9;
    loop {
        match pc {
            0x4FC9 => {
                h.a = h.rd(0xD9F6);
                h.set_hl(0x4FCD);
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
            0x4FD1 => {
                b59_4fd1(h);
                return;
            }
            0x4FD7 => {
                b59_4fd7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4FD1` (also entered at `$59:$4FD7`): reads `$C8E3`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5060`, `$59:$5BF1`, `$59:$5CD2`, `$59:$5D4F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4fd1(h: &mut Home) {
    let mut pc: u16 = 0x4FD1;
    loop {
        match pc {
            0x4FD1 => {
                b59_5d4f(h);
                b59_5060(h);
                h.set_de(0x60D7);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8E3);
                h.and(0x0F);
                h.add(0x02);
                h.set_hl(0x52D8);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5008;
                    continue;
                }
                pc = 0x5004;
            }
            0x5004 => {
                h.wr(h.hl(), 0xE9);
                pc = 0x504D;
                continue;
            }
            0x5008 => {
                h.wr(h.hl(), 0xE8);
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$4FD7`: reads `$C8E3`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5BF1`, `$59:$5CD2`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_4fd7(h: &mut Home) {
    let mut pc: u16 = 0x4FD7;
    loop {
        match pc {
            0x4FD7 => {
                h.set_de(0x60D7);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8E3);
                h.and(0x0F);
                h.add(0x02);
                h.set_hl(0x52D8);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5008;
                    continue;
                }
                pc = 0x5004;
            }
            0x5004 => {
                h.wr(h.hl(), 0xE9);
                pc = 0x504D;
                continue;
            }
            0x5008 => {
                h.wr(h.hl(), 0xE8);
                pc = 0x504D;
                continue;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$500C`: reads `$D9F6`; dispatches through `rst $00` jump tables of 2 entries; calls `$59:$5014`, `$59:$501A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_500c(h: &mut Home) {
    let mut pc: u16 = 0x500C;
    loop {
        match pc {
            0x500C => {
                h.a = h.rd(0xD9F6);
                h.set_hl(0x5010);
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
            0x5014 => {
                b59_5014(h);
                return;
            }
            0x501A => {
                b59_501a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$5014` (also entered at `$59:$501A`): reads `$C8E4`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5060`, `$59:$5BF1`, `$59:$5CD2`, `$59:$5D4F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5014(h: &mut Home) {
    let mut pc: u16 = 0x5014;
    loop {
        match pc {
            0x5014 => {
                b59_5d4f(h);
                b59_5060(h);
                h.set_de(0x5F41);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8E4);
                h.and(0x0F);
                h.add(0x01);
                h.set_hl(0x52D8);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8E4);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x504B;
                    continue;
                }
                pc = 0x5047;
            }
            0x5047 => {
                h.wr(h.hl(), 0xE9);
                pc = 0x504D;
                continue;
            }
            0x504B => {
                h.wr(h.hl(), 0xE8);
                pc = 0x504D;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$501A`: reads `$C8E4`; writes `$C8DD`, `$C8DE`, `$D9F4`; calls home routines `$00:$098F`; calls `$59:$5BF1`, `$59:$5CD2`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_501a(h: &mut Home) {
    let mut pc: u16 = 0x501A;
    loop {
        match pc {
            0x501A => {
                h.set_de(0x5F41);
                h.set_hl(0xC500);
                b59_5cd2(h);
                h.a = h.rd(0xC8E4);
                h.and(0x0F);
                h.add(0x01);
                h.set_hl(0x52D8);
                b59_5bf1(h);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC8DD, h.a);
                h.a = h.h;
                h.wr(0xC8DE, h.a);
                h.a = h.rd(0xC8E4);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x504B;
                    continue;
                }
                pc = 0x5047;
            }
            0x5047 => {
                h.wr(h.hl(), 0xE9);
                pc = 0x504D;
                continue;
            }
            0x504B => {
                h.wr(h.hl(), 0xE8);
                pc = 0x504D;
            }
            0x504D => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9F4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$5060`: reads `$CA8D`; calls `$59:$51A8`, `$59:$5240`, `$59:$5BF1`, `$59:$5CD2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5060(h: &mut Home) {
    let mut pc: u16 = 0x5060;
    loop {
        match pc {
            0x5060 => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x507D;
                    continue;
                }
                pc = 0x5066;
            }
            0x5066 => {
                h.set_hl(0x52C2);
                h.a = h.rd(0xCA8D);
                b59_5bf1(h);
                h.d = h.h;
                h.e = h.l;
                h.set_hl(0xC500);
                b59_5cd2(h);
                b59_51a8(h);
                b59_5240(h);
                pc = 0x507D;
            }
            0x507D => {
                h.set_de(0x5D98);
                h.set_hl(0xC500);
                b59_5cd2(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$5087`: writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5087(h: &mut Home) {
    h.set_hl(0x96C0);
    h.set_de(0x0401);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    h.set_hl(0x4C02);
    h.call_out(0x0010);
    h.set_hl(0x97C0);
    h.set_de(0x0401);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x01;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    h.set_hl(0x4C02);
    h.call_out(0x0010);
    h.set_hl(0x8850);
    h.set_de(0x1401);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x03;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    h.set_hl(0x4C02);
    h.call_out(0x0010);
    h.set_hl(0x8990);
    h.set_de(0x0501);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x04;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    h.set_hl(0x4C02);
    h.call_out(0x0010);
    h.set_hl(0x8800);
    h.set_de(0x0501);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = 0x05;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    h.set_hl(0x4C02);
    h.call_out(0x0010);
}

/// `$59:$513C`: reads `$C0EB`, `$C827`, `$C828`, `$CA8D`; writes `$C0EB`, `$C827`, `$C828`, `$C829`, `$C82A`; calls `$59:$521E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_513c(h: &mut Home) {
    let mut pc: u16 = 0x513C;
    loop {
        match pc {
            0x513C => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5141;
            }
            0x5141 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0EB, h.a);
                h.set_hl(0x9700);
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.set_de(0x0401);
                h.a = h.e;
                h.wr(0xC829, h.a);
                h.a = h.d;
                h.wr(0xC82A, h.a);
                pc = 0x515B;
            }
            0x515B => {
                h.a = h.rd(0xC0EB);
                h.set_hl(0xCA8E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                b59_521e(h);
                h.set_hl(0xC0EB);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC827);
                h.l = h.a;
                h.a = h.rd(0xC828);
                h.h = h.a;
                h.a = h.l;
                h.add(0x40);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.a = h.rd(0xC0EB);
                h.d = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.d);
                if !h.zero {
                    pc = 0x515B;
                    continue;
                }
                pc = 0x5191;
            }
            0x5191 => {
                h.set_hl(0x8B00);
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.set_de(0x1202);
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

/// `$59:$51A8`: reads `$C0EB`, `$CA8D`; writes `$C0EB`; calls `$59:$51CB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_51a8(h: &mut Home) {
    let mut pc: u16 = 0x51A8;
    loop {
        match pc {
            0x51A8 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0EB, h.a);
                pc = 0x51AC;
            }
            0x51AC => {
                h.a = h.rd(0xC0EB);
                h.set_hl(0xCA8E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                b59_51cb(h);
                h.set_hl(0xC0EB);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0EB);
                h.d = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.d);
                if !h.zero {
                    pc = 0x51AC;
                    continue;
                }
                pc = 0x51CA;
            }
            0x51CA => {
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$51CB`: reads `$C0EB`; calls `$59:$51FF`, `$59:$5BA7`, `$59:$5BEC`, `$59:$5BF1`, `$59:$5D5B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_51cb(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.c = 0x95;
    h.b = 0x00;
    b59_5d5b(h);
    st.push(h.bc());
    h.set_hl(0xCB11);
    b59_5bec(h);
    b59_5ba7(h);
    h.a = h.rd(0xC0EB);
    h.set_hl(0x52B0);
    b59_5bf1(h);
    b59_51ff(h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    h.set_hl(0xCB15);
    b59_5bec(h);
    b59_5ba7(h);
    h.a = h.rd(0xC0EB);
    h.set_hl(0x52B6);
    b59_5bf1(h);
    b59_51ff(h);
}

/// `$59:$51FF`: reads `$C0E8`, `$C0E9`, `$C0EA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_51ff(h: &mut Home) {
    let mut pc: u16 = 0x51FF;
    loop {
        match pc {
            0x51FF => {
                h.a = h.rd(0xC0E8);
                h.e = h.a;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5209;
                    continue;
                }
                pc = 0x5206;
            }
            0x5206 => {
                h.add(0xF0);
                h.wr(h.hl(), h.a);
                pc = 0x5209;
            }
            0x5209 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC0E9);
                h.or(h.e);
                if h.zero {
                    pc = 0x5216;
                    continue;
                }
                pc = 0x5210;
            }
            0x5210 => {
                h.a = h.rd(0xC0E9);
                h.add(0xF0);
                h.wr(h.hl(), h.a);
                pc = 0x5216;
            }
            0x5216 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC0EA);
                h.add(0xF0);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$521E`: writes `$C822`, `$C823`; calls home routines `$00:$0C80`; calls `$59:$5D5B`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_521e(h: &mut Home) {
    h.c = 0x95;
    h.b = 0x00;
    b59_5d5b(h);
    h.set_hl(0xCAC2);
    let v = h.bc();
    h.add_hl(v);
    h.d = h.h;
    h.e = h.l;
    h.set_hl(0xC180);
    h.call_out(0x0C80);
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x00;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
}

/// `$59:$5240`: writes `$C0EB`; calls `$59:$5248`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5240(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC0EB, h.a);
    b59_5248(h);
}

/// `$59:$5248`: reads `$C0EB`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls `$59:$5BF1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5248(h: &mut Home) {
    h.set_hl(0xC180);
    h.a = 0xF0;
    h.wr(h.hl(), h.a);
    h.a = h.rd(0xC0EB);
    h.set_hl(0x52CA);
    b59_5bf1(h);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_de(0x0301);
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
}

/// `$59:$5279`: reads `$C8DD`, `$C8DE`, `$C8E0`, `$C8E1`; writes `$C8E0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5279(h: &mut Home) {
    let mut pc: u16 = 0x5279;
    loop {
        match pc {
            0x5279 => {
                h.a = h.rd(0xC8E1);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x527E;
            }
            0x527E => {
                h.set_hl(0xC8E0);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8E0);
                h.cp(0x0A);
                if h.zero {
                    pc = 0x528E;
                    continue;
                }
                pc = 0x5289;
            }
            0x5289 => {
                h.cp(0x14);
                if h.zero {
                    pc = 0x529D;
                    continue;
                }
                pc = 0x528D;
            }
            0x528D => {
                return;
            }
            0x528E => {
                h.a = h.rd(0xC8DD);
                h.l = h.a;
                h.a = h.rd(0xC8DE);
                h.h = h.a;
                h.wr(h.hl(), 0xE0);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                return;
            }
            0x529D => {
                h.a = h.rd(0xC8DD);
                h.l = h.a;
                h.a = h.rd(0xC8DE);
                h.h = h.a;
                h.wr(h.hl(), 0xE8);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$52E4`: calls home routines `$00:$05B6`; hands off to `$05B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_52e4(h: &mut Home) {
    h.set_de(0x52F9);
    h.call_out(0x05B6);
}

/// `$59:$52F2`: calls home routines `$00:$0609`; calls `$59:$52E4`; hands off to `$0609`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_52f2(h: &mut Home) {
    b59_52e4(h);
    h.call_out(0x0609);
}

/// `$59:$5BA7`: reads `$C0E8`, `$C0E9`; writes `$C0E8`, `$C0E9`, `$C0EA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5ba7(h: &mut Home) {
    let mut pc: u16 = 0x5BA7;
    loop {
        match pc {
            0x5BA7 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0E8, h.a);
                h.wr(0xC0E9, h.a);
                h.wr(0xC0EA, h.a);
                pc = 0x5BB1;
            }
            0x5BB1 => {
                h.a = h.rd(0xC0E8);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC0E8, h.a);
                h.set_bc(0xFF9C);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.h;
                let v = h.a;
                let v = h.rlc(v);
                h.a = v;
                if !h.carry {
                    pc = 0x5BB1;
                    continue;
                }
                pc = 0x5BC1;
            }
            0x5BC1 => {
                h.set_bc(0x0064);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(0xC0E8);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC0E8, h.a);
                pc = 0x5BCC;
            }
            0x5BCC => {
                h.a = h.rd(0xC0E9);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC0E9, h.a);
                h.set_bc(0xFFF6);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.h;
                let v = h.a;
                let v = h.rlc(v);
                h.a = v;
                if !h.carry {
                    pc = 0x5BCC;
                    continue;
                }
                pc = 0x5BDC;
            }
            0x5BDC => {
                h.set_bc(0x000A);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(0xC0E9);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC0E9, h.a);
                h.a = h.l;
                h.wr(0xC0EA, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$5BEC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5bec(h: &mut Home) {
    let v = h.bc();
    h.add_hl(v);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
}

/// `$59:$5BF1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5bf1(h: &mut Home) {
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
}

/// `$59:$5BFC`: writes `$C0DB`, `$DB56`, `$DB57`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5bfc(h: &mut Home) {
    h.set_hl(0xC621);
    h.wr(h.hl(), 0xE8);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    h.set_hl(0xC661);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC627);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC667);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0x5005);
    h.call_out(0x0010);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC0DB, h.a);
}

/// `$59:$5C25`: writes `$C0DB`, `$DB56`, `$DB57`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5c25(h: &mut Home) {
    h.set_hl(0xC621);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC661);
    h.wr(h.hl(), 0xE8);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    h.set_hl(0xC627);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC667);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0x5005);
    h.call_out(0x0010);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC0DB, h.a);
}

/// `$59:$5C4E`: writes `$C0DB`, `$DB56`, `$DB57`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5c4e(h: &mut Home) {
    h.set_hl(0xC621);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC661);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC627);
    h.wr(h.hl(), 0xE8);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    h.set_hl(0xC667);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0x5005);
    h.call_out(0x0010);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC0DB, h.a);
}

/// `$59:$5C77`: writes `$C0DB`, `$DB56`, `$DB57`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5c77(h: &mut Home) {
    h.set_hl(0xC621);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC661);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC627);
    h.wr(h.hl(), 0xE0);
    h.set_hl(0xC667);
    h.wr(h.hl(), 0xE8);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    h.set_hl(0x5005);
    h.call_out(0x0010);
    h.set_hl(0xC0D9);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC0DB, h.a);
}

/// `$59:$5CA0`: reads `$C0DB`, `$DB56`, `$DB57`; writes `$C0DB`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5ca0(h: &mut Home) {
    let mut pc: u16 = 0x5CA0;
    loop {
        match pc {
            0x5CA0 => {
                h.set_hl(0xC0DB);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0DB);
                h.cp(0x0A);
                if h.zero {
                    pc = 0x5CB0;
                    continue;
                }
                pc = 0x5CAB;
            }
            0x5CAB => {
                h.cp(0x14);
                if h.zero {
                    pc = 0x5CBF;
                    continue;
                }
                pc = 0x5CAF;
            }
            0x5CAF => {
                return;
            }
            0x5CB0 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.wr(h.hl(), 0xE0);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                return;
            }
            0x5CBF => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.wr(h.hl(), 0xE8);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0DB, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$5CD2`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5cd2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5CD2;
    loop {
        match pc {
            0x5CD2 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.c = h.a;
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.b = h.a;
                let v = h.bc();
                h.add_hl(v);
                pc = 0x5CD9;
            }
            0x5CD9 => {
                st.push(h.hl());
                pc = 0x5CDA;
            }
            0x5CDA => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD8);
                if h.zero {
                    pc = 0x5CEA;
                    continue;
                }
                pc = 0x5CE0;
            }
            0x5CE0 => {
                h.cp(0xD9);
                if h.zero {
                    pc = 0x5CF5;
                    continue;
                }
                pc = 0x5CE4;
            }
            0x5CE4 => {
                dispatch_home("vram_store", h);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5CDA;
                continue;
            }
            0x5CEA => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x5CD9;
                continue;
            }
            0x5CF5 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$59:$5CF7`: reads `$FFBB`; calls home routines `$00:$122F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5cf7(h: &mut Home) {
    h.set_hl(0xFFBB);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    dispatch_home("scroll_to_hardware", h);
    h.a = h.rd(0xFFBB);
    h.cp(0x00);
}

/// `$59:$5D03`: reads `$FFBB`; calls home routines `$00:$122F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5d03(h: &mut Home) {
    h.set_hl(0xFFBB);
    let v = h.rd(h.hl());
    let v = h.dec8(v);
    h.wr(h.hl(), v);
    dispatch_home("scroll_to_hardware", h);
    h.a = h.rd(0xFFBB);
    h.cp(0xD8);
}

/// `$59:$5D0F`: calls home routines `$00:$1577`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5d0f(h: &mut Home) {
    h.a = 0xAA;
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
    h.set_hl(0x9000);
    h.call_out(0x1577);
}

/// `$59:$5D27`: calls `$59:$5CD2`, `$59:$5D4F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5d27(h: &mut Home) {
    b59_5d4f(h);
    h.set_de(0x5EE2);
    h.set_hl(0x9B60);
    b59_5cd2(h);
    h.set_de(0x5F11);
    h.set_hl(0xC500);
    b59_5cd2(h);
    h.set_de(0x5D6C);
    h.set_hl(0xC500);
    b59_5cd2(h);
    h.set_de(0x5DC4);
    h.set_hl(0xC500);
    b59_5cd2(h);
}

/// `$59:$5D4F`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5d4f(h: &mut Home) {
    h.a = 0xE0;
    h.set_hl(0xC500);
    h.set_bc(0x0240);
    dispatch_home("fill_bc", h);
}

/// `$59:$5D5B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b59_5d5b(h: &mut Home) {
    let mut pc: u16 = 0x5D5B;
    loop {
        match pc {
            0x5D5B => {
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5D68;
                    continue;
                }
                pc = 0x5D5E;
            }
            0x5D5E => {
                h.set_hl(0x0000);
                pc = 0x5D61;
            }
            0x5D61 => {
                let v = h.bc();
                h.add_hl(v);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                if !h.zero {
                    pc = 0x5D61;
                    continue;
                }
                pc = 0x5D65;
            }
            0x5D65 => {
                h.b = h.h;
                h.c = h.l;
                return;
            }
            0x5D68 => {
                h.set_bc(0x0000);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b59_4013" => b59_4013(h),
        "b59_40ef" => b59_40ef(h),
        "b59_4117" => b59_4117(h),
        "b59_415d" => b59_415d(h),
        "b59_4165" => b59_4165(h),
        "b59_416e" => b59_416e(h),
        "b59_420a" => b59_420a(h),
        "b59_4260" => b59_4260(h),
        "b59_4276" => b59_4276(h),
        "b59_42c0" => b59_42c0(h),
        "b59_42ec" => b59_42ec(h),
        "b59_432d" => b59_432d(h),
        "b59_458f" => b59_458f(h),
        "b59_4680" => b59_4680(h),
        "b59_46dc" => b59_46dc(h),
        "b59_46e5" => b59_46e5(h),
        "b59_46fb" => b59_46fb(h),
        "b59_4705" => b59_4705(h),
        "b59_470f" => b59_470f(h),
        "b59_4725" => b59_4725(h),
        "b59_473b" => b59_473b(h),
        "b59_474d" => b59_474d(h),
        "b59_4785" => b59_4785(h),
        "b59_4796" => b59_4796(h),
        "b59_47a7" => b59_47a7(h),
        "b59_47b8" => b59_47b8(h),
        "b59_47c9" => b59_47c9(h),
        "b59_47da" => b59_47da(h),
        "b59_47eb" => b59_47eb(h),
        "b59_47fc" => b59_47fc(h),
        "b59_4806" => b59_4806(h),
        "b59_4824" => b59_4824(h),
        "b59_48d0" => b59_48d0(h),
        "b59_48fe" => b59_48fe(h),
        "b59_49be" => b59_49be(h),
        "b59_49c8" => b59_49c8(h),
        "b59_49dd" => b59_49dd(h),
        "b59_49f2" => b59_49f2(h),
        "b59_4a6a" => b59_4a6a(h),
        "b59_4b69" => b59_4b69(h),
        "b59_4b73" => b59_4b73(h),
        "b59_4b8a" => b59_4b8a(h),
        "b59_4bcf" => b59_4bcf(h),
        "b59_4bdb" => b59_4bdb(h),
        "b59_4c01" => b59_4c01(h),
        "b59_4ca3" => b59_4ca3(h),
        "b59_4cb4" => b59_4cb4(h),
        "b59_4cd2" => b59_4cd2(h),
        "b59_4d73" => b59_4d73(h),
        "b59_4e40" => b59_4e40(h),
        "b59_4e4a" => b59_4e4a(h),
        "b59_4e61" => b59_4e61(h),
        "b59_4e7f" => b59_4e7f(h),
        "b59_4e89" => b59_4e89(h),
        "b59_4ea0" => b59_4ea0(h),
        "b59_4ec6" => b59_4ec6(h),
        "b59_4edb" => b59_4edb(h),
        "b59_4ee5" => b59_4ee5(h),
        "b59_4eeb" => b59_4eeb(h),
        "b59_4f20" => b59_4f20(h),
        "b59_4f32" => b59_4f32(h),
        "b59_4f3c" => b59_4f3c(h),
        "b59_4f42" => b59_4f42(h),
        "b59_4f77" => b59_4f77(h),
        "b59_4f7f" => b59_4f7f(h),
        "b59_4f8e" => b59_4f8e(h),
        "b59_4fc9" => b59_4fc9(h),
        "b59_4fd1" => b59_4fd1(h),
        "b59_4fd7" => b59_4fd7(h),
        "b59_500c" => b59_500c(h),
        "b59_5014" => b59_5014(h),
        "b59_501a" => b59_501a(h),
        "b59_5060" => b59_5060(h),
        "b59_5087" => b59_5087(h),
        "b59_513c" => b59_513c(h),
        "b59_51a8" => b59_51a8(h),
        "b59_51cb" => b59_51cb(h),
        "b59_51ff" => b59_51ff(h),
        "b59_521e" => b59_521e(h),
        "b59_5240" => b59_5240(h),
        "b59_5248" => b59_5248(h),
        "b59_5279" => b59_5279(h),
        "b59_52e4" => b59_52e4(h),
        "b59_52f2" => b59_52f2(h),
        "b59_5ba7" => b59_5ba7(h),
        "b59_5bec" => b59_5bec(h),
        "b59_5bf1" => b59_5bf1(h),
        "b59_5bfc" => b59_5bfc(h),
        "b59_5c25" => b59_5c25(h),
        "b59_5c4e" => b59_5c4e(h),
        "b59_5c77" => b59_5c77(h),
        "b59_5ca0" => b59_5ca0(h),
        "b59_5cd2" => b59_5cd2(h),
        "b59_5cf7" => b59_5cf7(h),
        "b59_5d03" => b59_5d03(h),
        "b59_5d0f" => b59_5d0f(h),
        "b59_5d27" => b59_5d27(h),
        "b59_5d4f" => b59_5d4f(h),
        "b59_5d5b" => b59_5d5b(h),
        _ => return false,
    }
    true
}
