//! Bank `$01` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank01.py` runs each routine against the ROM bytes.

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

/// `$01:$4074`: reads `$C8A6`, `$C8AB`, `$C968`, `$C969`, `$D7BA`, `$FF8A`, `$FF8F`, `$FF92` ...; writes `$C740`, `$C741`, `$C742`, `$C8A6`, `$C8A8`, `$C8EA`, `$C96A`, `$C96B` ...; calls home routines `$00:$1E31`, `$00:$2518`, `$00:$25F1`; calls `$01:$421C`, `$01:$42E4`, `$01:$4429`, `$01:$46F6`, `$01:$484E`, `$01:$4C10`, `$01:$4C95`; hands off to `$1E31`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4074(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4074;
    loop {
        match pc {
            0x4074 => {
                b01_421c(h);
                b01_42e4(h);
                b01_4429(h);
                h.set_hl(0x1702);
                h.call_out(0x0010);
                h.a = h.rd(0xC8AB);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    b01_4c95(h);
                }
                b01_46f6(h);
                b01_484e(h);
                h.set_hl(0x0B02);
                h.call_out(0x0010);
                h.set_hl(0x0B07);
                h.call_out(0x0010);
                b01_4c10(h);
                h.a = h.rd(0xC8A6);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8A6, h.a);
                h.set_hl(0x0603);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC8A6, h.a);
                h.set_hl(0xD7B6);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD7BA, h.a);
                h.wr(0xD7BB, h.a);
                h.wr(0xD7B6, h.a);
                h.a = h.rd(0xFF8A);
                h.wr(0xD7B7, h.a);
                h.a = h.rd(0xFF8F);
                h.add(0x00);
                h.wr(0xD7B8, h.a);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                h.a = h.rd(0xD7BA);
                h.wr(0xFF8B, h.a);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xC968);
                h.wr(0xC96A, h.a);
                h.a = h.rd(0xC969);
                h.wr(0xC96B, h.a);
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4105;
                    continue;
                }
                pc = 0x40F8;
            }
            0x40F8 => {
                h.a = h.rd(0xC968);
                h.cp(0x5E);
                if !h.zero {
                    pc = 0x4105;
                    continue;
                }
                pc = 0x40FF;
            }
            0x40FF => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                pc = 0x410B;
                continue;
            }
            0x4105 => {
                dispatch_home("party_panel", h);
                dispatch_home("draw_panel", h);
                pc = 0x410B;
            }
            0x410B => {
                h.a = 0x01;
                h.wr(0xC8EA, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8A8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC96C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC740, h.a);
                h.wr(0xC741, h.a);
                h.a = 0xFF;
                h.wr(0xC742, h.a);
                h.a = h.rd(0xFFB7);
                h.wr(0xFFB9, h.a);
                h.a = h.rd(0xFFB8);
                h.wr(0xFFBA, h.a);
                h.a = h.rd(0xFFBB);
                h.wr(0xFFBD, h.a);
                h.a = h.rd(0xFFBC);
                h.wr(0xFFBE, h.a);
                h.set_hl(0x010A);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$421C`: reads `$C899`, `$C8AB`, `$C8EA`, `$C968`, `$C969`; writes `$C8AA`, `$C8EB`, `$C8EC`, `$C8EE`, `$C915`, `$C916`, `$C93E`, `$CA3B` ...; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_421c(h: &mut Home) {
    let mut pc: u16 = 0x421C;
    loop {
        match pc {
            0x421C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8AA, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFD3, h.a);
                h.a = 0x80;
                h.wr(0xFFD4, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                h.a = h.rd(0xC8EA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4233;
            }
            0x4233 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC93E, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xCA3F, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EC, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.wr(0xD8D8, h.a);
                h.a = 0x04;
                h.wr(0xC8EE, h.a);
                h.set_hl(0x0064);
                h.a = h.l;
                h.wr(0xCA3B, h.a);
                h.a = h.h;
                h.wr(0xCA3C, h.a);
                h.set_hl(0x0014);
                h.a = h.l;
                h.wr(0xCA3D, h.a);
                h.a = h.h;
                h.wr(0xCA3E, h.a);
                h.set_hl(0xD92A);
                h.set_bc(0x00C0);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x427D;
                    continue;
                }
                pc = 0x4276;
            }
            0x4276 => {
                h.a = h.rd(0xC968);
                h.cp(0x08);
                if h.zero {
                    pc = 0x4291;
                    continue;
                }
                pc = 0x427D;
            }
            0x427D => {
                h.a = 0xD3;
                h.wr(0xCA42, h.a);
                h.a = 0xD4;
                h.wr(0xCA43, h.a);
                h.a = 0xD5;
                h.wr(0xCA44, h.a);
                h.a = 0xD6;
                h.wr(0xCA45, h.a);
                pc = 0x4291;
            }
            0x4291 => {
                h.a = h.rd(0xC899);
                h.wr(0xCA4A, h.a);
                h.a = h.rd(0xC8AB);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x429C;
            }
            0x429C => {
                h.a = 0x00;
                h.wr(0xCA8D, h.a);
                h.a = 0xFF;
                h.wr(0xCA8E, h.a);
                h.a = 0xFF;
                h.wr(0xCA8F, h.a);
                h.a = 0xFF;
                h.wr(0xCA90, h.a);
                h.a = 0x00;
                h.wr(0xCA4B, h.a);
                h.a = 0x00;
                h.wr(0xCA4C, h.a);
                h.a = 0x00;
                h.wr(0xCA4D, h.a);
                h.set_hl(0xCA51);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xCA65);
                h.set_bc(0x0028);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xCAC1);
                h.b = 0x14;
                h.set_de(0x0095);
                pc = 0x42DD;
            }
            0x42DD => {
                h.wr(h.hl(), 0x00);
                let v = h.de();
                h.add_hl(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x42DD;
                    continue;
                }
                pc = 0x42E3;
            }
            0x42E3 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$42E4`: reads `$C88E`, `$C88F`, `$C8B5`, `$D9E9`; writes `$D988`, `$D9E9`; calls home routines `$00:$14CF`, `$00:$1AE1`; calls `$01:$432D`; hands off to `$1AE1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_42e4(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x42E4;
    loop {
        match pc {
            0x42E4 => {
                h.a = h.rd(0xC88E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42F6;
                    continue;
                }
                pc = 0x42EA;
            }
            0x42EA => {
                h.a = h.rd(0xC88F);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x42F6;
                    continue;
                }
                pc = 0x42F0;
            }
            0x42F0 => {
                h.a = h.rd(0xD9E9);
                h.wr(0xD988, h.a);
                pc = 0x42F6;
            }
            0x42F6 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9E9, h.a);
                h.set_hl(0x0B00);
                h.call_out(0x0010);
                h.a = h.rd(0xC8B5);
                h.b = h.a;
                st.push(h.bc());
                b01_432d(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.cp(h.b);
                if !h.zero {
                    h.call_out(0x1AE1);
                }
                h.a = h.rd(0xC88F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4310;
            }
            0x4310 => {
                h.set_de(0x2E00);
                h.set_hl(0x8D00);
                dispatch_home("lz_ram_guarded", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$431A`: writes `$C817`, `$C818`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_431a(h: &mut Home) {
    h.set_hl(0x2ADD);
    h.a = h.rd(h.hl());
    h.wr(0xC817, h.a);
    h.set_hl(0x2ADE);
    h.a = h.rd(h.hl());
    h.wr(0xC818, h.a);
    h.set_hl(0x0801);
    h.call_out(0x0010);
}

/// `$01:$432D`: reads `$C939`, `$C93A`, `$C93B`, `$C968`, `$C969`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_432d(h: &mut Home) {
    let mut pc: u16 = 0x432D;
    loop {
        match pc {
            0x432D => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4358;
                    continue;
                }
                pc = 0x4333;
            }
            0x4333 => {
                h.a = h.rd(0xC968);
                h.cp(0x50);
                if h.carry {
                    pc = 0x4346;
                    continue;
                }
                pc = 0x433A;
            }
            0x433A => {
                h.cp(0x52);
                if h.zero {
                    pc = 0x4346;
                    continue;
                }
                pc = 0x433E;
            }
            0x433E => {
                h.cp(0x5D);
                if h.carry {
                    pc = 0x4358;
                    continue;
                }
                pc = 0x4342;
            }
            0x4342 => {
                h.cp(0x61);
                if !h.carry {
                    pc = 0x4358;
                    continue;
                }
                pc = 0x4346;
            }
            0x4346 => {
                h.set_hl(0x4373);
                h.a = h.rd(0xC968);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = h.rd(h.hl());
                h.a = h.b;
                h.cp(0x09);
                if !h.zero {
                    return;
                }
                pc = 0x4357;
            }
            0x4357 => {
                return;
            }
            0x4358 => {
                h.a = h.rd(0xC939);
                h.b = h.a;
                h.a = h.rd(0xC93A);
                h.sub(0x02);
                h.cp(h.b);
                h.a = 0x34;
                if !h.zero {
                    return;
                }
                pc = 0x4365;
            }
            0x4365 => {
                h.set_hl(0x4373);
                h.a = h.rd(0xC93B);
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

/// `$01:$43E3`: reads `$C81B`, `$C968`, `$C969`, `$C96C`, `$C96D`, `$C96E`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_43e3(h: &mut Home) {
    let mut pc: u16 = 0x43E3;
    loop {
        match pc {
            0x43E3 => {
                h.a = h.rd(0xC968);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xC969);
                h.wr(0xFFD6, h.a);
                h.a = h.rd(0xC96C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x43FD;
                    continue;
                }
                pc = 0x43F3;
            }
            0x43F3 => {
                h.a = h.rd(0xC96D);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xC96E);
                h.wr(0xFFD6, h.a);
                pc = 0x43FD;
            }
            0x43FD => {
                h.a = h.rd(0xFFD6);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4405;
                    continue;
                }
                pc = 0x4402;
            }
            0x4402 => {
                h.a = 0x00;
                return;
            }
            0x4405 => {
                h.a = h.rd(0xFFD5);
                h.cp(0x5E);
                if h.zero {
                    pc = 0x4425;
                    continue;
                }
                pc = 0x440B;
            }
            0x440B => {
                h.cp(0x5D);
                if !h.zero {
                    pc = 0x4412;
                    continue;
                }
                pc = 0x440F;
            }
            0x440F => {
                h.a = 0x01;
                return;
            }
            0x4412 => {
                h.a = h.rd(0xFFD5);
                h.cp(0x2F);
                if !h.zero {
                    pc = 0x441B;
                    continue;
                }
                pc = 0x4418;
            }
            0x4418 => {
                h.a = 0x02;
                return;
            }
            0x441B => {
                h.a = h.rd(0xFFD5);
                h.cp(0x30);
                h.a = 0x03;
                if h.carry {
                    return;
                }
                pc = 0x4422;
            }
            0x4422 => {
                h.a = 0x00;
                return;
            }
            0x4425 => {
                h.a = h.rd(0xC81B);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4429`: reads `$C8EA`, `$C968`, `$C96C`, `$C96F`, `$C970`, `$C971`, `$C972`, `$FF8B` ...; writes `$CA37`, `$D7BD`, `$FF8E`, `$FF8F`, `$FF90`, `$FF91`, `$FF92`, `$FF93` ...; calls home routines `$00:$1577`, `$00:$1E31`; hands off to `$1577`, `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4429(h: &mut Home) {
    let mut pc: u16 = 0x4429;
    loop {
        match pc {
            0x4429 => {
                h.set_de(0x2F00);
                h.set_hl(0x8000);
                h.call_out(0x1577);
                h.set_de(0x2E1D);
                h.set_hl(0x8180);
                h.call_out(0x1577);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA1, h.a);
                h.wr(0xFFA2, h.a);
                h.wr(0xFFA3, h.a);
                h.wr(0xFFA4, h.a);
                h.wr(0xFF91, h.a);
                h.wr(0xFF94, h.a);
                h.a = h.rd(0xC96C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4464;
                    continue;
                }
                pc = 0x444E;
            }
            0x444E => {
                h.a = h.rd(0xC96F);
                h.wr(0xFF92, h.a);
                h.a = h.rd(0xC970);
                h.wr(0xFF93, h.a);
                h.a = h.rd(0xC971);
                h.wr(0xFF95, h.a);
                h.a = h.rd(0xC972);
                h.wr(0xFF96, h.a);
                pc = 0x4498;
                continue;
            }
            0x4464 => {
                h.a = h.rd(0xC8EA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x44BA;
                    continue;
                }
                pc = 0x446B;
            }
            0x446B => {
                h.set_hl(0xFF8A);
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.wr(0xFF8F, h.a);
                h.wr(0xFF8E, h.a);
                h.wr(0xFF90, h.a);
                h.wr(0xD7BD, h.a);
                h.a = h.rd(0xC968);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x06);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x45);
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
                h.wr(0xFF96, h.a);
                pc = 0x4498;
            }
            0x4498 => {
                h.b = 0x31;
                h.set_hl(0xC973);
                pc = 0x449D;
            }
            0x449D => {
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
                    pc = 0x449D;
                    continue;
                }
                pc = 0x44B6;
            }
            0x44B6 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xCA37, h.a);
                pc = 0x44BA;
            }
            0x44BA => {
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                let v = h.h;
                let v = h.swap(v);
                h.h = v;
                let v = h.l;
                let v = h.swap(v);
                h.l = v;
                h.a = h.h;
                h.and(0xF0);
                h.h = h.a;
                h.a = h.l;
                h.and(0x0F);
                h.or(h.h);
                h.wr(0xFF97, h.a);
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                let v = h.h;
                let v = h.swap(v);
                h.h = v;
                let v = h.l;
                let v = h.swap(v);
                h.l = v;
                h.a = h.h;
                h.and(0xF0);
                h.h = h.a;
                h.a = h.l;
                h.and(0x0F);
                h.or(h.h);
                h.wr(0xFF98, h.a);
                h.a = h.rd(0xFF92);
                h.wr(0xFF99, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFF9A, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFF9B, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFF9C, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4686`: calls `$01:$46A5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4686(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4686;
    loop {
        match pc {
            0x4686 => {
                h.set_hl(0xCAC1);
                h.b = 0x00;
                pc = 0x468B;
            }
            0x468B => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4696;
                    continue;
                }
                pc = 0x468F;
            }
            0x468F => {
                st.push(h.hl());
                st.push(h.bc());
                b01_46a5(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x4696;
            }
            0x4696 => {
                h.a = h.l;
                h.add(0x95);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                h.a = h.b;
                h.cp(0x14);
                if !h.zero {
                    pc = 0x468B;
                    continue;
                }
                pc = 0x46A4;
            }
            0x46A4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$46A5`: calls home routines `$00:$223B`; calls `$01:$46BE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_46a5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x46A5;
    loop {
        match pc {
            0x46A5 => {
                st.push(h.bc());
                h.a = h.b;
                h.set_hl(0xCAEA);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.c = 0x08;
                pc = 0x46B0;
            }
            0x46B0 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                st.push(h.hl());
                st.push(h.bc());
                if !h.zero {
                    b01_46be(h);
                }
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x46B0;
                    continue;
                }
                pc = 0x46BD;
            }
            0x46BD => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$46BE`: calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_46be(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x46BE;
    loop {
        match pc {
            0x46BE => {
                h.d = h.a;
                st.push(h.de());
                h.a = h.b;
                h.set_hl(0xCAF2);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                st.push(h.hl());
                h.c = 0x19;
                pc = 0x46CB;
            }
            0x46CB => {
                h.a = h.rd(h.hl());
                h.cp(h.d);
                if !h.zero {
                    pc = 0x46D1;
                    continue;
                }
                pc = 0x46CF;
            }
            0x46CF => {
                h.wr(h.hl(), 0xFF);
                pc = 0x46D1;
            }
            0x46D1 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x46CB;
                    continue;
                }
                pc = 0x46D5;
            }
            0x46D5 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.set_de(0xC0A0);
                h.b = 0x19;
                pc = 0x46DC;
            }
            0x46DC => {
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.a = 0xFF;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x46DC;
                    continue;
                }
                pc = 0x46E5;
            }
            0x46E5 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_de(0xC0A0);
                h.b = 0x19;
                pc = 0x46EB;
            }
            0x46EB => {
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x46F1;
                    continue;
                }
                pc = 0x46F0;
            }
            0x46F0 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x46F1;
            }
            0x46F1 => {
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x46EB;
                    continue;
                }
                pc = 0x46F5;
            }
            0x46F5 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$46F6`: reads `$CA8E`, `$CA8F`, `$CA90`; writes `$CA8D`, `$CA8E`, `$CA8F`, `$CA90`; calls home routines `$00:$12C7`, `$00:$223B`; calls `$01:$480D`, `$01:$4819`, `$01:$4837`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_46f6(h: &mut Home) {
    let mut pc: u16 = 0x46F6;
    loop {
        match pc {
            0x46F6 => {
                h.a = h.rd(0xCA8E);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x470C;
                    continue;
                }
                pc = 0x46FD;
            }
            0x46FD => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x470C;
                    continue;
                }
                pc = 0x4707;
            }
            0x4707 => {
                h.a = 0xFF;
                h.wr(0xCA8E, h.a);
                pc = 0x470C;
            }
            0x470C => {
                h.a = h.rd(0xCA8F);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4722;
                    continue;
                }
                pc = 0x4713;
            }
            0x4713 => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4722;
                    continue;
                }
                pc = 0x471D;
            }
            0x471D => {
                h.a = 0xFF;
                h.wr(0xCA8F, h.a);
                pc = 0x4722;
            }
            0x4722 => {
                h.a = h.rd(0xCA90);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4738;
                    continue;
                }
                pc = 0x4729;
            }
            0x4729 => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4738;
                    continue;
                }
                pc = 0x4733;
            }
            0x4733 => {
                h.a = 0xFF;
                h.wr(0xCA90, h.a);
                pc = 0x4738;
            }
            0x4738 => {
                h.set_hl(0xCAC1);
                h.b = 0x14;
                pc = 0x473D;
            }
            0x473D => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4743;
                    continue;
                }
                pc = 0x4741;
            }
            0x4741 => {
                h.wr(h.hl(), 0x01);
                pc = 0x4743;
            }
            0x4743 => {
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
                    pc = 0x473D;
                    continue;
                }
                pc = 0x474E;
            }
            0x474E => {
                h.a = h.rd(0xCA8E);
                b01_480d(h);
                h.a = h.rd(0xCA8F);
                b01_480d(h);
                h.a = h.rd(0xCA90);
                b01_480d(h);
                h.a = h.rd(0xCA8E);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4774;
                    continue;
                }
                pc = 0x4767;
            }
            0x4767 => {
                h.set_hl(0xCA8E);
                h.a = h.rd(0xCA8F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA90);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0xFF);
                pc = 0x4774;
            }
            0x4774 => {
                h.a = h.rd(0xCA8E);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4788;
                    continue;
                }
                pc = 0x477B;
            }
            0x477B => {
                h.set_hl(0xCA8E);
                h.a = h.rd(0xCA8F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA90);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0xFF);
                pc = 0x4788;
            }
            0x4788 => {
                h.a = h.rd(0xCA8F);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4798;
                    continue;
                }
                pc = 0x478F;
            }
            0x478F => {
                h.set_hl(0xCA8F);
                h.a = h.rd(0xCA90);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0xFF);
                pc = 0x4798;
            }
            0x4798 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x47AD;
            }
            0x47AD => {
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x47B3;
                    continue;
                }
                pc = 0x47B1;
            }
            0x47B1 => {
                h.wr(h.hl(), h.c);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x47B3;
            }
            0x47B3 => {
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x47AD;
                    continue;
                }
                pc = 0x47BF;
            }
            0x47BF => {
                h.c = 0x14;
                pc = 0x47C1;
            }
            0x47C1 => {
                h.set_hl(0xCAC1);
                h.b = 0x13;
                pc = 0x47C6;
            }
            0x47C6 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    b01_4819(h);
                }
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
                    pc = 0x47C6;
                    continue;
                }
                pc = 0x47D6;
            }
            0x47D6 => {
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x47C1;
                    continue;
                }
                pc = 0x47D9;
            }
            0x47D9 => {
                h.a = h.rd(0xCA8E);
                b01_4837(h);
                h.wr(0xCA8E, h.a);
                h.a = h.rd(0xCA8F);
                b01_4837(h);
                h.wr(0xCA8F, h.a);
                h.a = h.rd(0xCA90);
                b01_4837(h);
                h.wr(0xCA90, h.a);
                h.set_hl(0xCA8E);
                h.b = 0x03;
                h.c = 0x00;
                pc = 0x47FB;
            }
            0x47FB => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4801;
                    continue;
                }
                pc = 0x4800;
            }
            0x4800 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x4801;
            }
            0x4801 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x47FB;
                    continue;
                }
                pc = 0x4804;
            }
            0x4804 => {
                h.a = h.c;
                h.wr(0xCA8D, h.a);
                h.set_hl(0x0106);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$480D`: calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_480d(h: &mut Home) {
    let mut pc: u16 = 0x480D;
    loop {
        match pc {
            0x480D => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4810;
            }
            0x4810 => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x02);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4819`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4819(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4819;
    loop {
        match pc {
            0x4819 => {
                st.push(h.bc());
                st.push(h.hl());
                h.e = h.l;
                h.d = h.h;
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4834;
                    continue;
                }
                pc = 0x4829;
            }
            0x4829 => {
                h.b = 0x95;
                pc = 0x482B;
            }
            0x482B => {
                h.c = h.rd(h.hl());
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x482B;
                    continue;
                }
                pc = 0x4834;
            }
            0x4834 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4837`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4837(h: &mut Home) {
    let mut pc: u16 = 0x4837;
    loop {
        match pc {
            0x4837 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x483A;
            }
            0x483A => {
                h.set_hl(0xC0D8);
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

/// `$01:$4845` (also entered at `$01:$4869`): reads `$C0A0`, `$C0A1`, `$C0A2`, `$CA8D`, `$CA8E`, `$CA8F`, `$CA90`; writes `$CA8E`, `$CA8F`, `$CA90`; calls home routines `$00:$12C7`, `$00:$1AB9`, `$00:$2229`, `$00:$224A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4845(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4845;
    loop {
        match pc {
            0x4845 => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4869;
                    continue;
                }
                pc = 0x484B;
            }
            0x484B => {
                pc = 0x4854;
                continue;
            }
            0x4854 => {
                h.set_hl(0x8DC0);
                h.b = 0x10;
                pc = 0x4859;
            }
            0x4859 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4859;
                    continue;
                }
                pc = 0x4861;
            }
            0x4861 => {
                return;
            }
            0x4869 => {
                h.set_hl(0xC0A0);
                h.set_bc(0x0004);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x487A;
            }
            0x487A => {
                h.set_hl(0xC0A0);
                st.push(h.hl());
                h.a = 0x00;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x488F;
                    continue;
                }
                pc = 0x488B;
            }
            0x488B => {
                h.a = h.rd(0xCA8E);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x488F;
            }
            0x488F => {
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x4896;
            }
            0x4896 => {
                st.push(h.hl());
                h.a = 0x01;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x48A8;
                    continue;
                }
                pc = 0x48A4;
            }
            0x48A4 => {
                h.a = h.rd(0xCA8F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x48A8;
            }
            0x48A8 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x48AF;
            }
            0x48AF => {
                st.push(h.hl());
                h.a = 0x02;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x48BD;
            }
            0x48BD => {
                h.a = h.rd(0xCA90);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x48C1;
            }
            0x48C1 => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x492F;
                    continue;
                }
                pc = 0x48C7;
            }
            0x48C7 => {
                st.push(h.hl());
                h.a = 0x00;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x48E5;
                    continue;
                }
                pc = 0x48D5;
            }
            0x48D5 => {
                h.a = h.rd(0xCA8E);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.hl());
                h.a = 0x00;
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                h.wr(h.hl(), 0x80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x48E5;
            }
            0x48E5 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    pc = 0x492F;
                    continue;
                }
                pc = 0x48EC;
            }
            0x48EC => {
                st.push(h.hl());
                h.a = 0x01;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x490A;
                    continue;
                }
                pc = 0x48FA;
            }
            0x48FA => {
                h.a = h.rd(0xCA8F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.hl());
                h.a = 0x01;
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                h.wr(h.hl(), 0x80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x490A;
            }
            0x490A => {
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x492F;
                    continue;
                }
                pc = 0x4911;
            }
            0x4911 => {
                st.push(h.hl());
                h.a = 0x02;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x492F;
                    continue;
                }
                pc = 0x491F;
            }
            0x491F => {
                h.a = h.rd(0xCA90);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.hl());
                h.a = 0x02;
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                h.wr(h.hl(), 0x80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x492F;
            }
            0x492F => {
                h.a = h.rd(0xC0A0);
                h.wr(0xCA8E, h.a);
                h.a = h.rd(0xC0A1);
                h.wr(0xCA8F, h.a);
                h.a = h.rd(0xC0A2);
                h.wr(0xCA90, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$484E`: reads `$CA8D`; calls home routines `$00:$1AB9`; calls `$01:$4869`, `$01:$4942`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_484e(h: &mut Home) {
    let mut pc: u16 = 0x484E;
    loop {
        match pc {
            0x484E => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4862;
                    continue;
                }
                pc = 0x4854;
            }
            0x4854 => {
                h.set_hl(0x8DC0);
                h.b = 0x10;
                pc = 0x4859;
            }
            0x4859 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4859;
                    continue;
                }
                pc = 0x4861;
            }
            0x4861 => {
                return;
            }
            0x4862 => {
                b01_4869(h);
                b01_4942(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4869`: reads `$C0A0`, `$C0A1`, `$C0A2`, `$CA8D`, `$CA8E`, `$CA8F`, `$CA90`; writes `$CA8E`, `$CA8F`, `$CA90`; calls home routines `$00:$12C7`, `$00:$2229`, `$00:$224A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4869(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4869;
    loop {
        match pc {
            0x4869 => {
                h.set_hl(0xC0A0);
                h.set_bc(0x0004);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x487A;
            }
            0x487A => {
                h.set_hl(0xC0A0);
                st.push(h.hl());
                h.a = 0x00;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x488F;
                    continue;
                }
                pc = 0x488B;
            }
            0x488B => {
                h.a = h.rd(0xCA8E);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x488F;
            }
            0x488F => {
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x4896;
            }
            0x4896 => {
                st.push(h.hl());
                h.a = 0x01;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x48A8;
                    continue;
                }
                pc = 0x48A4;
            }
            0x48A4 => {
                h.a = h.rd(0xCA8F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x48A8;
            }
            0x48A8 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x48AF;
            }
            0x48AF => {
                st.push(h.hl());
                h.a = 0x02;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x48C1;
                    continue;
                }
                pc = 0x48BD;
            }
            0x48BD => {
                h.a = h.rd(0xCA90);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x48C1;
            }
            0x48C1 => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x492F;
                    continue;
                }
                pc = 0x48C7;
            }
            0x48C7 => {
                st.push(h.hl());
                h.a = 0x00;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x48E5;
                    continue;
                }
                pc = 0x48D5;
            }
            0x48D5 => {
                h.a = h.rd(0xCA8E);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.hl());
                h.a = 0x00;
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                h.wr(h.hl(), 0x80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x48E5;
            }
            0x48E5 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    pc = 0x492F;
                    continue;
                }
                pc = 0x48EC;
            }
            0x48EC => {
                st.push(h.hl());
                h.a = 0x01;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x490A;
                    continue;
                }
                pc = 0x48FA;
            }
            0x48FA => {
                h.a = h.rd(0xCA8F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.hl());
                h.a = 0x01;
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                h.wr(h.hl(), 0x80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x490A;
            }
            0x490A => {
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x492F;
                    continue;
                }
                pc = 0x4911;
            }
            0x4911 => {
                st.push(h.hl());
                h.a = 0x02;
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x492F;
                    continue;
                }
                pc = 0x491F;
            }
            0x491F => {
                h.a = h.rd(0xCA90);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.hl());
                h.a = 0x02;
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                h.wr(h.hl(), 0x80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x492F;
            }
            0x492F => {
                h.a = h.rd(0xC0A0);
                h.wr(0xCA8E, h.a);
                h.a = h.rd(0xC0A1);
                h.wr(0xCA8F, h.a);
                h.a = h.rd(0xC0A2);
                h.wr(0xCA90, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4942`: reads `$CA8D`; writes `$CA91`, `$CA92`, `$CA93`, `$CAC0`; calls home routines `$00:$1AB9`; calls `$01:$4986`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4942(h: &mut Home) {
    let mut pc: u16 = 0x4942;
    loop {
        match pc {
            0x4942 => {
                h.set_hl(0x8DA0);
                h.b = 0x18;
                pc = 0x4947;
            }
            0x4947 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4947;
                    continue;
                }
                pc = 0x4953;
            }
            0x4953 => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4958;
            }
            0x4958 => {
                h.a = 0x00;
                h.wr(0xCAC0, h.a);
                b01_4986(h);
                h.wr(0xCA91, h.a);
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x4969;
            }
            0x4969 => {
                h.a = 0x01;
                h.wr(0xCAC0, h.a);
                b01_4986(h);
                h.wr(0xCA92, h.a);
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x497A;
            }
            0x497A => {
                h.a = 0x02;
                h.wr(0xCAC0, h.a);
                b01_4986(h);
                h.wr(0xCA93, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4986`: reads `$CAC0`; calls home routines `$00:$1577`, `$00:$2284`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4986(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4986;
    loop {
        match pc {
            0x4986 => {
                h.set_hl(0xCAC1);
                dispatch_home("active_byte", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x498E;
            }
            0x498E => {
                h.set_hl(0xCB0B);
                dispatch_home("active_byte", h);
                let v = h.a;
                h.bit(v, 7);
                h.a = 0x01;
                if !h.zero {
                    pc = 0x49A2;
                    continue;
                }
                pc = 0x499A;
            }
            0x499A => {
                h.set_hl(0xCACA);
                dispatch_home("active_byte", h);
                h.add(0x10);
                pc = 0x49A2;
            }
            0x49A2 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0xDF);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x49);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.a = h.rd(0xCAC0);
                h.add(0x82);
                h.h = h.a;
                h.l = 0x00;
                h.call_out(0x1577);
                h.set_hl(0xCACB);
                dispatch_home("active_byte", h);
                let v = h.a;
                h.add(v);
                h.set_hl(0x4BAD);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.a = h.rd(0xCAC0);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.add(0xA0);
                h.l = h.a;
                h.h = 0x8D;
                h.call_out(0x1577);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4C10`: reads `$C8EA`, `$C968`, `$C969`, `$D8D7`; writes `$D8D3`, `$D8D4`, `$D9CB`, `$D9CC`, `$D9DF`, `$D9E0`; calls home routines `$00:$12C7`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4c10(h: &mut Home) {
    let mut pc: u16 = 0x4C10;
    loop {
        match pc {
            0x4C10 => {
                h.a = h.rd(0xC8EA);
                h.cp(0x80);
                if h.zero {
                    return;
                }
                pc = 0x4C16;
            }
            0x4C16 => {
                h.set_hl(0xD8E9);
                h.set_bc(0x0040);
                let v = h.a;
                h.xor(v);
                dispatch_home("fill_bc", h);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9CB, h.a);
                h.wr(0xD9CC, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9DF, h.a);
                h.wr(0xD9E0, h.a);
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4C33;
            }
            0x4C33 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4C49;
                    continue;
                }
                pc = 0x4C39;
            }
            0x4C39 => {
                h.a = 0x00;
                h.wr(0xD8D4, h.a);
                h.a = h.rd(0xC968);
                h.wr(0xD8D3, h.a);
                h.set_hl(0x0405);
                h.call_out(0x0010);
                return;
            }
            0x4C49 => {
                h.a = 0x00;
                h.wr(0xD8D4, h.a);
                h.a = 0x70;
                h.wr(0xD8D3, h.a);
                h.set_hl(0x0405);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4C89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4c89(h: &mut Home) {
    let mut pc: u16 = 0x4C89;
    loop {
        match pc {
            0x4C89 => {
                h.a = h.rd(h.de());
                h.c = 0x00;
                h.cp(0xC0);
                if !h.carry {
                    return;
                }
                pc = 0x4C8F;
            }
            0x4C8F => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.cp(0x40);
                if !h.carry {
                    return;
                }
                pc = 0x4C93;
            }
            0x4C93 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4C95`: writes `$C8AB`, `$CA42`, `$CA43`, `$CA44`, `$CA45`, `$CA4B`, `$CA4C`, `$CA4D` ...; calls `$01:$4D02`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4c95(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4C95;
    loop {
        match pc {
            0x4C95 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8AB, h.a);
                h.a = 0x6E;
                h.wr(0xCA42, h.a);
                h.a = 0x86;
                h.wr(0xCA43, h.a);
                h.a = 0x9C;
                h.wr(0xCA44, h.a);
                h.a = 0xF0;
                h.wr(0xCA45, h.a);
                h.a = 0x00;
                h.wr(0xCA8E, h.a);
                h.a = 0x01;
                h.wr(0xCA8F, h.a);
                h.a = 0x02;
                h.wr(0xCA90, h.a);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4CC0;
            }
            0x4CC0 => {
                st.push(h.bc());
                h.a = h.c;
                b01_4d02(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4CC0;
                    continue;
                }
                pc = 0x4CCA;
            }
            0x4CCA => {
                h.a = 0x00;
                h.wr(0xCA4B, h.a);
                h.a = 0x54;
                h.wr(0xCA4C, h.a);
                h.a = 0x01;
                h.wr(0xCA4D, h.a);
                h.a = 0x01;
                h.wr(0xCA51, h.a);
                h.a = 0x02;
                h.wr(0xCA52, h.a);
                h.a = 0x03;
                h.wr(0xCA53, h.a);
                h.a = 0x04;
                h.wr(0xCA54, h.a);
                h.a = 0x05;
                h.wr(0xCA55, h.a);
                h.a = 0x06;
                h.wr(0xCA56, h.a);
                h.a = 0x07;
                h.wr(0xCA57, h.a);
                h.a = 0x08;
                h.wr(0xCA58, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4D02`: reads `$C899`, `$DA33`; writes `$DA12`, `$DA13`, `$DA14`, `$DA31`; calls home routines `$00:$12D0`, `$00:$223B`; calls `$01:$4DA8`, `$01:$4DB8`; hands off to `$12D0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4d02(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.wr(0xDA14, h.a);
    h.call_out(0x12D0);
    h.a = h.rd(0xC899);
    h.and(0x3F);
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.wr(0xDA12, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA13, h.a);
    h.set_hl(0x1402);
    h.call_out(0x0010);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.call_out(0x12D0);
    h.and(0x7F);
    h.wr(0xDA31, h.a);
    h.set_hl(0xCAD6);
    h.c = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    b01_4da8(h);
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.call_out(0x12D0);
    h.and(0x7F);
    h.wr(0xDA31, h.a);
    h.set_hl(0xCAD7);
    h.c = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    b01_4da8(h);
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0xCACB);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.c = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCAC2);
    b01_4db8(h);
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.call_out(0x12D0);
    h.a = h.rd(0xC899);
    h.and(0x07);
    h.c = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCAD8);
    b01_4db8(h);
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.call_out(0x12D0);
    h.a = h.rd(0xC899);
    h.and(0x07);
    h.c = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCAE1);
    b01_4db8(h);
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0xCAD6);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.wr(0xDA31, h.a);
    h.set_hl(0x0301);
    h.call_out(0x0010);
    h.a = h.rd(0xDA33);
    h.c = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCB44);
    b01_4db8(h);
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0xCAD7);
    dispatch_home("record_ptr", h);
    h.a = h.rd(h.hl());
    h.wr(0xDA31, h.a);
    h.set_hl(0x0301);
    h.call_out(0x0010);
    h.a = h.rd(0xDA33);
    h.c = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.set_hl(0xCB4D);
    b01_4db8(h);
}

/// `$01:$4DA8`: calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4da8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    dispatch_home("record_ptr", h);
    h.wr(h.hl(), h.c);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
}

/// `$01:$4DB8`: reads `$C899`; calls home routines `$00:$097A`, `$00:$12D0`, `$00:$223B`; hands off to `$097A`, `$12D0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4db8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    st.push(h.bc());
    dispatch_home("record_ptr", h);
    h.e = h.l;
    h.d = h.h;
    h.call_out(0x12D0);
    h.a = h.rd(0xC899);
    h.and(0x0F);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = h.c;
    let v = h.swap(v);
    h.c = v;
    h.or(h.c);
    h.l = h.a;
    h.h = 0x03;
    h.call_out(0x097A);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
}

/// `$01:$4DD3` (also entered at `$01:$4DDA`): reads `$C817`, `$C818`, `$C81B`, `$C850`, `$C88F`, `$C89B`, `$C89C`, `$C89D` ...; writes `$C774`, `$C777`, `$C778`, `$C842`, `$C843`, `$C846`, `$C847`, `$C848` ...; calls home routines `$00:$1013`, `$00:$122F`, `$00:$1660`, `$00:$1688`, `$00:$1AB9`; calls `$01:$4074`, `$01:$43E3`, `$01:$4DDA`, `$01:$4EAA`, `$01:$4EFA`, `$01:$565E`, `$01:$5F8B`, `$01:$60E7` ...; hands off to `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4dd3(h: &mut Home) {
    let mut pc: u16 = 0x4DD3;
    loop {
        match pc {
            0x4139 => {
                h.a = h.rd(0xC88F);
                h.cp(0x02);
                if h.zero {
                    pc = 0x41DC;
                    continue;
                }
                pc = 0x4141;
            }
            0x4141 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4146;
            }
            0x4146 => {
                b01_43e3(h);
                h.b = h.a;
                h.a = h.rd(0xC81B);
                h.cp(h.b);
                if h.zero {
                    pc = 0x4155;
                    continue;
                }
                pc = 0x4150;
            }
            0x4150 => {
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4155 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFF47, h.a);
                h.wr(0xFF48, h.a);
                h.wr(0xFF49, h.a);
                h.set_hl(0x9800);
                h.b = 0x00;
                pc = 0x4161;
            }
            0x4161 => {
                h.a = 0xE0;
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4161;
                    continue;
                }
                pc = 0x4172;
            }
            0x4172 => {
                b01_4074(h);
                dispatch_home("scroll_to_hardware", h);
                h.a = h.rd(0xC817);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xC85B, h.a);
                h.a = h.h;
                h.wr(0xC85C, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.l;
                h.wr(0xC85D, h.a);
                h.a = h.h;
                h.wr(0xC85E, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.l;
                h.wr(0xC85F, h.a);
                h.a = h.h;
                h.wr(0xC860, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.l;
                h.wr(0xC861, h.a);
                h.a = h.h;
                h.wr(0xC862, h.a);
                h.a = 0xB1;
                h.wr(0xC777, h.a);
                h.a = h.rd(0xC818);
                h.wr(0xC778, h.a);
                h.a = 0xFF;
                h.wr(0xC774, h.a);
                h.set_hl(0x0800);
                h.call_out(0x0010);
                dispatch_home("delay_short", h);
                h.set_hl(0x0802);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xC842, h.a);
                h.wr(0xC843, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC846, h.a);
                h.wr(0xC847, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC848, h.a);
                h.wr(0xC849, h.a);
                b01_4dda(h);
                h.a = 0x02;
                h.wr(0xC88F, h.a);
                return;
            }
            0x41DC => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC842, h.a);
                h.wr(0xC843, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC846, h.a);
                h.wr(0xC847, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC848, h.a);
                h.wr(0xC849, h.a);
                b01_4dda(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC88F, h.a);
                h.set_hl(0xC89B);
                h.a = 0xD2;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xD2;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE2;
                h.wr(h.hl(), h.a);
                h.set_hl(0xC89E);
                h.a = h.rd(0xC89B);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC89C);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC89D);
                h.wr(h.hl(), h.a);
                dispatch_home("fade_save_palettes", h);
                h.a = 0xFD;
                h.call_out(0x1688);
                return;
            }
            0x4DD3 => {
                h.a = h.rd(0xC88F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4139;
                    continue;
                }
                pc = 0x4DDA;
            }
            0x4DDA => {
                pc = 0x4DFC;
                continue;
            }
            0x4DFC => {
                h.a = h.rd(0xC8AA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4E0B;
                    continue;
                }
                pc = 0x4E02;
            }
            0x4E02 => {
                b01_60e7(h);
                b01_4eaa(h);
                b01_4efa(h);
                pc = 0x4E0B;
            }
            0x4E0B => {
                h.set_hl(0x0404);
                h.call_out(0x0010);
                h.set_hl(0x0606);
                h.call_out(0x0010);
                b01_565e(h);
                h.set_hl(0x0601);
                h.call_out(0x0010);
                b01_5f8b(h);
                b01_6611(h);
                h.a = h.rd(0xC8AA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4E29;
                    continue;
                }
                pc = 0x4E26;
            }
            0x4E26 => {
                b01_67f8(h);
                pc = 0x4E29;
            }
            0x4E29 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4DDA`: reads `$C8AA`; calls `$01:$4EAA`, `$01:$4EFA`, `$01:$565E`, `$01:$5F8B`, `$01:$60E7`, `$01:$6611`, `$01:$67F8`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4dda(h: &mut Home) {
    let mut pc: u16 = 0x4DDA;
    loop {
        match pc {
            0x4DDA => {
                pc = 0x4DFC;
                continue;
            }
            0x4DFC => {
                h.a = h.rd(0xC8AA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4E0B;
                    continue;
                }
                pc = 0x4E02;
            }
            0x4E02 => {
                b01_60e7(h);
                b01_4eaa(h);
                b01_4efa(h);
                pc = 0x4E0B;
            }
            0x4E0B => {
                h.set_hl(0x0404);
                h.call_out(0x0010);
                h.set_hl(0x0606);
                h.call_out(0x0010);
                b01_565e(h);
                h.set_hl(0x0601);
                h.call_out(0x0010);
                b01_5f8b(h);
                b01_6611(h);
                h.a = h.rd(0xC8AA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4E29;
                    continue;
                }
                pc = 0x4E26;
            }
            0x4E26 => {
                b01_67f8(h);
                pc = 0x4E29;
            }
            0x4E29 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4EAA`: reads `$C850`, `$C8A6`, `$C8A7`, `$C8A8`, `$C8EB`; writes `$C89B`, `$C8A6`, `$C8A7`, `$C8A8`; calls `$01:$4F70`, `$01:$5277`, `$01:$53CF`, `$01:$5798`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4eaa(h: &mut Home) {
    let mut pc: u16 = 0x4EAA;
    loop {
        match pc {
            0x4EAA => {
                h.a = h.rd(0xC8A6);
                h.add(0x01);
                h.wr(0xC8A6, h.a);
                h.a = h.rd(0xC8A7);
                h.adc(0x00);
                h.wr(0xC8A7, h.a);
                h.a = h.rd(0xC8A8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4ED2;
                    continue;
                }
                pc = 0x4EC0;
            }
            0x4EC0 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8A8, h.a);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4ED2;
                    continue;
                }
                pc = 0x4EC7;
            }
            0x4EC7 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4ED2;
                    continue;
                }
                pc = 0x4ECD;
            }
            0x4ECD => {
                h.a = 0xD2;
                h.wr(0xC89B, h.a);
                pc = 0x4ED2;
            }
            0x4ED2 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x4EF9;
                    continue;
                }
                pc = 0x4ED9;
            }
            0x4ED9 => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4EF9;
                    continue;
                }
                pc = 0x4EDD;
            }
            0x4EDD => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4EF9;
                    continue;
                }
                pc = 0x4EE3;
            }
            0x4EE3 => {
                h.a = h.rd(0xC8A8);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4EF3;
                    continue;
                }
                pc = 0x4EE9;
            }
            0x4EE9 => {
                b01_4f70(h);
                b01_5277(h);
                h.set_hl(0x0602);
                h.call_out(0x0010);
                pc = 0x4EF3;
            }
            0x4EF3 => {
                b01_5798(h);
                b01_53cf(h);
                pc = 0x4EF9;
            }
            0x4EF9 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4EFA`: reads `$C8EB`, `$D8D7`, `$FF92`, `$FF93`, `$FF95`, `$FF96`; writes `$C91D`, `$C91E`, `$C91F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4efa(h: &mut Home) {
    let mut pc: u16 = 0x4EFA;
    loop {
        match pc {
            0x4EFA => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4EFF;
            }
            0x4EFF => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x4F05;
            }
            0x4F05 => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4F08;
            }
            0x4F08 => {
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    return;
                }
                pc = 0x4F0B;
            }
            0x4F0B => {
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    return;
                }
                pc = 0x4F0E;
            }
            0x4F0E => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x4F11;
            }
            0x4F11 => {
                h.set_hl(0xFFB7);
                h.a = h.rd(0xFF92);
                let v = h.rd(h.hl());
                h.sub(v);
                h.e = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF93);
                let v = h.rd(h.hl());
                h.sbc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4F49;
                    continue;
                }
                pc = 0x4F20;
            }
            0x4F20 => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4F50;
                    continue;
                }
                pc = 0x4F23;
            }
            0x4F23 => {
                h.a = h.e;
                h.cp(0x07);
                if h.carry {
                    pc = 0x4F49;
                    continue;
                }
                pc = 0x4F28;
            }
            0x4F28 => {
                h.cp(0x99);
                if !h.carry {
                    pc = 0x4F50;
                    continue;
                }
                pc = 0x4F2C;
            }
            0x4F2C => {
                h.set_hl(0xFFBB);
                h.a = h.rd(0xFF95);
                let v = h.rd(h.hl());
                h.sub(v);
                h.e = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF96);
                let v = h.rd(h.hl());
                h.sbc(v);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4F57;
                    continue;
                }
                pc = 0x4F3B;
            }
            0x4F3B => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4F5E;
                    continue;
                }
                pc = 0x4F3E;
            }
            0x4F3E => {
                h.a = h.e;
                h.cp(0x07);
                if h.carry {
                    pc = 0x4F57;
                    continue;
                }
                pc = 0x4F43;
            }
            0x4F43 => {
                h.cp(0x79);
                if !h.carry {
                    pc = 0x4F5E;
                    continue;
                }
                pc = 0x4F47;
            }
            0x4F47 => {
                pc = 0x4F6F;
                continue;
            }
            0x4F49 => {
                h.a = 0x00;
                h.wr(0xC91D, h.a);
                pc = 0x4F63;
                continue;
            }
            0x4F50 => {
                h.a = 0x01;
                h.wr(0xC91D, h.a);
                pc = 0x4F63;
                continue;
            }
            0x4F57 => {
                h.a = 0x02;
                h.wr(0xC91D, h.a);
                pc = 0x4F63;
                continue;
            }
            0x4F5E => {
                h.a = 0x03;
                h.wr(0xC91D, h.a);
                pc = 0x4F63;
            }
            0x4F63 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 2);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC91E, h.a);
                h.wr(0xC91F, h.a);
                pc = 0x4F6F;
            }
            0x4F6F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$4F70`: reads `$C842`, `$C8EB`, `$D7B6`, `$D7B8`, `$D7BA`, `$D8D7`, `$FF8A`, `$FF8E` ...; writes `$C8A8`, `$D7B4`, `$D7B5`, `$D7B6`, `$D7B7`, `$D7B8`, `$D7BA`, `$D7BB` ...; calls home routines `$00:$1E31`; calls `$01:$5254`, `$01:$546D`, `$01:$5487`, `$01:$54AC`, `$01:$54C6`; hands off to `$1E31`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_4f70(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4F70;
    loop {
        match pc {
            0x4F70 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x4F78;
            }
            0x4F78 => {
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x51FD;
                    continue;
                }
                pc = 0x4F7D;
            }
            0x4F7D => {
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x4F82;
            }
            0x4F82 => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x4F87;
            }
            0x4F87 => {
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x4F8C;
            }
            0x4F8C => {
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x4F91;
            }
            0x4F91 => {
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x4F9D;
            }
            0x4F9D => {
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x51FD;
                    continue;
                }
                pc = 0x4FA4;
            }
            0x4FA4 => {
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x4FA9;
            }
            0x4FA9 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x4FB0;
            }
            0x4FB0 => {
                h.set_hl(0xFFB7);
                h.a = h.rd(0xFF92);
                let v = h.rd(h.hl());
                h.sub(v);
                h.e = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF93);
                let v = h.rd(h.hl());
                h.sbc(v);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x4FBF;
            }
            0x4FBF => {
                h.a = h.e;
                h.cp(0x07);
                if h.carry {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x4FC5;
            }
            0x4FC5 => {
                h.cp(0x99);
                if !h.carry {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x4FCA;
            }
            0x4FCA => {
                h.set_hl(0xFFBB);
                h.a = h.rd(0xFF95);
                let v = h.rd(h.hl());
                h.sub(v);
                h.e = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF96);
                let v = h.rd(h.hl());
                h.sbc(v);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x4FD9;
            }
            0x4FD9 => {
                h.a = h.e;
                h.cp(0x07);
                if h.carry {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x4FDF;
            }
            0x4FDF => {
                h.cp(0x79);
                if !h.carry {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x4FE4;
            }
            0x4FE4 => {
                h.set_hl(0x00C0);
                h.a = h.rd(0xC842);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5056;
                    continue;
                }
                pc = 0x4FEE;
            }
            0x4FEE => {
                h.a = 0x00;
                h.wr(0xFF8D, h.a);
                h.a = 0x01;
                h.wr(0xFF8F, h.a);
                b01_5254(h);
                h.a = h.rd(0xFF8E);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = 0x03;
                h.wr(0xFF8E, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(0x03);
                if h.zero {
                    pc = 0x5012;
                    continue;
                }
                pc = 0x5005;
            }
            0x5005 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA1, h.a);
                h.wr(0xFFA2, h.a);
                h.a = 0x05;
                h.wr(0xC8A8, h.a);
                pc = 0x51B2;
                continue;
            }
            0x5012 => {
                h.a = h.l;
                h.wr(0xFFA1, h.a);
                h.a = h.h;
                h.wr(0xFFA2, h.a);
                h.a = h.rd(0xFF95);
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x5046;
                    continue;
                }
                pc = 0x5020;
            }
            0x5020 => {
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFA9);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x5046;
            }
            0x5046 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA1, h.a);
                h.wr(0xFFA2, h.a);
                b01_5487(h);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                pc = 0x51B2;
                continue;
            }
            0x5056 => {
                h.a = h.rd(0xC842);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x50CF;
                    continue;
                }
                pc = 0x505D;
            }
            0x505D => {
                h.a = h.l;
                h.a = !h.a;
                h.add(0x01);
                h.l = h.a;
                h.a = h.h;
                h.a = !h.a;
                h.adc(0x00);
                h.h = h.a;
                h.a = 0x20;
                h.wr(0xFF8D, h.a);
                h.a = 0x01;
                h.wr(0xFF8F, h.a);
                b01_5254(h);
                h.a = h.rd(0xFF8E);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = 0x01;
                h.wr(0xFF8E, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(0x01);
                if h.zero {
                    pc = 0x508B;
                    continue;
                }
                pc = 0x507E;
            }
            0x507E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA1, h.a);
                h.wr(0xFFA2, h.a);
                h.a = 0x05;
                h.wr(0xC8A8, h.a);
                pc = 0x51B2;
                continue;
            }
            0x508B => {
                h.a = h.l;
                h.wr(0xFFA1, h.a);
                h.a = h.h;
                h.wr(0xFFA2, h.a);
                h.a = h.rd(0xFF95);
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x50BF;
                    continue;
                }
                pc = 0x5099;
            }
            0x5099 => {
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x10);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFA9);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x50BF;
            }
            0x50BF => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA1, h.a);
                h.wr(0xFFA2, h.a);
                b01_546d(h);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                pc = 0x51B2;
                continue;
            }
            0x50CF => {
                h.set_hl(0x00C0);
                h.a = h.rd(0xC842);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5145;
                    continue;
                }
                pc = 0x50DA;
            }
            0x50DA => {
                h.a = 0x00;
                h.wr(0xFF8D, h.a);
                h.a = 0x00;
                h.wr(0xFF8F, h.a);
                b01_5254(h);
                h.a = h.rd(0xFF8E);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = 0x00;
                h.wr(0xFF8E, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(0x00);
                if h.zero {
                    pc = 0x50FE;
                    continue;
                }
                pc = 0x50F1;
            }
            0x50F1 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA3, h.a);
                h.wr(0xFFA4, h.a);
                h.a = 0x05;
                h.wr(0xC8A8, h.a);
                pc = 0x51B2;
                continue;
            }
            0x50FE => {
                h.a = h.l;
                h.wr(0xFFA3, h.a);
                h.a = h.h;
                h.wr(0xFFA4, h.a);
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x08);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.and(0xF0);
                h.l = h.a;
                h.add(0x18);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFA9);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x5136;
            }
            0x5136 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA3, h.a);
                h.wr(0xFFA4, h.a);
                b01_54c6(h);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                pc = 0x51B2;
                continue;
            }
            0x5145 => {
                h.a = h.rd(0xC842);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x51EA;
                    continue;
                }
                pc = 0x514D;
            }
            0x514D => {
                h.a = h.l;
                h.a = !h.a;
                h.add(0x01);
                h.l = h.a;
                h.a = h.h;
                h.a = !h.a;
                h.adc(0x00);
                h.h = h.a;
                h.a = 0x00;
                h.wr(0xFF8D, h.a);
                h.a = 0x02;
                h.wr(0xFF8F, h.a);
                h.a = h.rd(0xFF8E);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = 0x02;
                h.wr(0xFF8E, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(0x02);
                if h.zero {
                    pc = 0x5178;
                    continue;
                }
                pc = 0x516B;
            }
            0x516B => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA3, h.a);
                h.wr(0xFFA4, h.a);
                h.a = 0x05;
                h.wr(0xC8A8, h.a);
                pc = 0x51B2;
                continue;
            }
            0x5178 => {
                h.a = h.l;
                h.wr(0xFFA3, h.a);
                h.a = h.h;
                h.wr(0xFFA4, h.a);
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x10);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFA9);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x51B2;
                    continue;
                }
                pc = 0x51A3;
            }
            0x51A3 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA3, h.a);
                h.wr(0xFFA4, h.a);
                b01_54ac(h);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                pc = 0x51B2;
                continue;
            }
            0x51B2 => {
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x51EA;
                    continue;
                }
                pc = 0x51B8;
            }
            0x51B8 => {
                h.a = h.rd(0xFF8F);
                h.add(0x03);
                h.b = h.a;
                h.a = h.rd(0xD7B8);
                h.cp(h.b);
                if h.zero {
                    pc = 0x51D1;
                    continue;
                }
                pc = 0x51C3;
            }
            0x51C3 => {
                h.a = h.b;
                h.wr(0xD7B8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD7BA, h.a);
                h.wr(0xD7BB, h.a);
                h.wr(0xD7B6, h.a);
                pc = 0x51D1;
            }
            0x51D1 => {
                h.set_hl(0xD7B6);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.a = h.rd(0xFF8A);
                h.wr(0xD7B7, h.a);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                h.a = h.rd(0xD7BA);
                h.wr(0xFF8B, h.a);
                pc = 0x51EA;
            }
            0x51EA => {
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                pc = 0x51FD;
            }
            0x51FD => {
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x5204;
            }
            0x5204 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5212;
                    continue;
                }
                pc = 0x520B;
            }
            0x520B => {
                h.a = h.rd(0xC842);
                h.and(0xF0);
                if !h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x5212;
            }
            0x5212 => {
                h.c = 0x00;
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x521C;
                    continue;
                }
                pc = 0x521A;
            }
            0x521A => {
                h.c = 0x06;
                pc = 0x521C;
            }
            0x521C => {
                h.a = h.rd(0xFF8F);
                h.add(h.c);
                h.b = h.a;
                h.a = h.rd(0xD7B8);
                h.cp(h.b);
                if h.zero {
                    pc = 0x5234;
                    continue;
                }
                pc = 0x5226;
            }
            0x5226 => {
                h.a = h.b;
                h.wr(0xD7B8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD7BA, h.a);
                h.wr(0xD7BB, h.a);
                h.wr(0xD7B6, h.a);
                pc = 0x5234;
            }
            0x5234 => {
                h.set_hl(0xD7B6);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.a = h.rd(0xFF8A);
                h.wr(0xD7B7, h.a);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                h.a = h.rd(0xD7B6);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5253;
                    continue;
                }
                pc = 0x524E;
            }
            0x524E => {
                h.a = h.rd(0xD7BA);
                h.wr(0xFF8B, h.a);
                pc = 0x5253;
            }
            0x5253 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5254`: reads `$C968`, `$C969`, `$FF95`, `$FF96`; writes `$FF8D`, `$FF8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5254(h: &mut Home) {
    let mut pc: u16 = 0x5254;
    loop {
        match pc {
            0x5254 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5259;
            }
            0x5259 => {
                h.a = h.rd(0xC968);
                h.cp(0x18);
                if !h.zero {
                    return;
                }
                pc = 0x525F;
            }
            0x525F => {
                h.a = h.rd(0xFF95);
                h.e = h.a;
                h.a = h.rd(0xFF96);
                h.d = h.a;
                h.a = h.e;
                h.sub(0x90);
                h.e = h.a;
                h.a = h.d;
                h.sbc(0x00);
                h.d = h.a;
                if !h.carry {
                    return;
                }
                pc = 0x526E;
            }
            0x526E => {
                h.a = 0x00;
                h.wr(0xFF8D, h.a);
                h.a = 0x02;
                h.wr(0xFF8F, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5277` (also entered at `$01:$5287`): reads `$C8EB`, `$FF90`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FF97`, `$FF98` ...; writes `$FF91`, `$FF92`, `$FF93`, `$FF94`, `$FF95`, `$FF96`, `$FF97`, `$FF98` ...; calls `$01:$5287`, `$01:$5510`, `$01:$55D7`, `$01:$5629`, `$01:$5A29`, `$01:$5A4D`, `$01:$5A66`, `$01:$5C65` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5277(h: &mut Home) {
    let mut pc: u16 = 0x5277;
    loop {
        match pc {
            0x5277 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5287;
                    continue;
                }
                pc = 0x527E;
            }
            0x527E => {
                b01_5629(h);
                b01_5629(h);
                b01_5287(h);
                pc = 0x5287;
            }
            0x5287 => {
                h.set_hl(0xFFA1);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x52AC;
                    continue;
                }
                pc = 0x528E;
            }
            0x528E => {
                h.b = 0x00;
                h.a = h.rd(0xFFA2);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5297;
                    continue;
                }
                pc = 0x5296;
            }
            0x5296 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                pc = 0x5297;
            }
            0x5297 => {
                h.set_hl(0xFF91);
                h.a = h.rd(0xFFA1);
                let v = h.rd(h.hl());
                h.add(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFA2);
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.b;
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                pc = 0x52CF;
                continue;
            }
            0x52AC => {
                h.set_hl(0xFFA3);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x52CF;
                    continue;
                }
                pc = 0x52B3;
            }
            0x52B3 => {
                h.b = 0x00;
                h.a = h.rd(0xFFA4);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x52BC;
                    continue;
                }
                pc = 0x52BB;
            }
            0x52BB => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                pc = 0x52BC;
            }
            0x52BC => {
                h.set_hl(0xFF94);
                h.a = h.rd(0xFFA3);
                let v = h.rd(h.hl());
                h.add(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFA4);
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.b;
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                pc = 0x52CF;
            }
            0x52CF => {
                h.a = h.rd(0xFF93);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x52E8;
                    continue;
                }
                pc = 0x52D4;
            }
            0x52D4 => {
                h.a = h.rd(0xFF92);
                h.cp(0x08);
                if !h.carry {
                    pc = 0x52E8;
                    continue;
                }
                pc = 0x52DA;
            }
            0x52DA => {
                h.a = 0x00;
                h.wr(0xFF91, h.a);
                h.a = 0x08;
                h.wr(0xFF92, h.a);
                h.a = 0x00;
                h.wr(0xFF93, h.a);
                pc = 0x530A;
                continue;
            }
            0x52E8 => {
                h.a = h.rd(0xFF9D);
                h.l = h.a;
                h.a = h.rd(0xFF9E);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x08);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.rd(0xFF93);
                h.cp(h.h);
                if h.carry {
                    pc = 0x530A;
                    continue;
                }
                pc = 0x52FB;
            }
            0x52FB => {
                h.a = h.rd(0xFF92);
                h.cp(h.l);
                if h.carry {
                    pc = 0x530A;
                    continue;
                }
                pc = 0x5300;
            }
            0x5300 => {
                h.a = 0x00;
                h.wr(0xFF91, h.a);
                h.a = h.l;
                h.wr(0xFF92, h.a);
                h.a = h.h;
                h.wr(0xFF93, h.a);
                pc = 0x530A;
            }
            0x530A => {
                h.a = h.rd(0xFF96);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5323;
                    continue;
                }
                pc = 0x530F;
            }
            0x530F => {
                h.a = h.rd(0xFF95);
                h.cp(0x08);
                if !h.carry {
                    pc = 0x5323;
                    continue;
                }
                pc = 0x5315;
            }
            0x5315 => {
                h.a = 0x00;
                h.wr(0xFF94, h.a);
                h.a = 0x08;
                h.wr(0xFF95, h.a);
                h.a = 0x00;
                h.wr(0xFF96, h.a);
                pc = 0x5345;
                continue;
            }
            0x5323 => {
                h.a = h.rd(0xFF9F);
                h.l = h.a;
                h.a = h.rd(0xFFA0);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x08);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.rd(0xFF96);
                h.cp(h.h);
                if h.carry {
                    pc = 0x5345;
                    continue;
                }
                pc = 0x5336;
            }
            0x5336 => {
                h.a = h.rd(0xFF95);
                h.cp(h.l);
                if h.carry {
                    pc = 0x5345;
                    continue;
                }
                pc = 0x533B;
            }
            0x533B => {
                h.a = 0x00;
                h.wr(0xFF94, h.a);
                h.a = h.l;
                h.wr(0xFF95, h.a);
                h.a = h.h;
                h.wr(0xFF96, h.a);
                pc = 0x5345;
            }
            0x5345 => {
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x53CE;
                    continue;
                }
                pc = 0x534C;
            }
            0x534C => {
                h.a = h.rd(0xFF92);
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x5359;
                    continue;
                }
                pc = 0x5354;
            }
            0x5354 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA1, h.a);
                h.wr(0xFFA2, h.a);
                pc = 0x5359;
            }
            0x5359 => {
                h.a = h.rd(0xFF95);
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x5366;
                    continue;
                }
                pc = 0x5361;
            }
            0x5361 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA3, h.a);
                h.wr(0xFFA4, h.a);
                pc = 0x5366;
            }
            0x5366 => {
                h.set_hl(0xFFA1);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    pc = 0x53CE;
                    continue;
                }
                pc = 0x536D;
            }
            0x536D => {
                h.set_hl(0xFFA3);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    pc = 0x53CE;
                    continue;
                }
                pc = 0x5374;
            }
            0x5374 => {
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                let v = h.h;
                let v = h.swap(v);
                h.h = v;
                let v = h.l;
                let v = h.swap(v);
                h.l = v;
                h.a = h.h;
                h.and(0xF0);
                h.h = h.a;
                h.a = h.l;
                h.and(0x0F);
                h.or(h.h);
                h.b = h.a;
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                let v = h.h;
                let v = h.swap(v);
                h.h = v;
                let v = h.l;
                let v = h.swap(v);
                h.l = v;
                h.a = h.h;
                h.and(0xF0);
                h.h = h.a;
                h.a = h.l;
                h.and(0x0F);
                h.or(h.h);
                h.c = h.a;
                h.a = h.rd(0xFF97);
                h.cp(h.b);
                if !h.zero {
                    pc = 0x53A9;
                    continue;
                }
                pc = 0x53A4;
            }
            0x53A4 => {
                h.a = h.rd(0xFF98);
                h.cp(h.c);
                if h.zero {
                    pc = 0x53CE;
                    continue;
                }
                pc = 0x53A9;
            }
            0x53A9 => {
                h.a = h.b;
                h.wr(0xFF97, h.a);
                h.a = h.c;
                h.wr(0xFF98, h.a);
                b01_5a66(h);
                b01_5a29(h);
                b01_5a4d(h);
                h.set_hl(0x0B06);
                h.call_out(0x0010);
                b01_55d7(h);
                b01_5510(h);
                b01_5c65(h);
                b01_5e19(h);
                b01_5ea9(h);
                b01_5d6d(h);
                pc = 0x53CE;
            }
            0x53CE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5287`: reads `$FF90`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FF97`, `$FF98`, `$FF9D` ...; writes `$FF91`, `$FF92`, `$FF93`, `$FF94`, `$FF95`, `$FF96`, `$FF97`, `$FF98` ...; calls `$01:$5510`, `$01:$55D7`, `$01:$5A29`, `$01:$5A4D`, `$01:$5A66`, `$01:$5C65`, `$01:$5D6D`, `$01:$5E19` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5287(h: &mut Home) {
    let mut pc: u16 = 0x5287;
    loop {
        match pc {
            0x5287 => {
                h.set_hl(0xFFA1);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x52AC;
                    continue;
                }
                pc = 0x528E;
            }
            0x528E => {
                h.b = 0x00;
                h.a = h.rd(0xFFA2);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5297;
                    continue;
                }
                pc = 0x5296;
            }
            0x5296 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                pc = 0x5297;
            }
            0x5297 => {
                h.set_hl(0xFF91);
                h.a = h.rd(0xFFA1);
                let v = h.rd(h.hl());
                h.add(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFA2);
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.b;
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                pc = 0x52CF;
                continue;
            }
            0x52AC => {
                h.set_hl(0xFFA3);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x52CF;
                    continue;
                }
                pc = 0x52B3;
            }
            0x52B3 => {
                h.b = 0x00;
                h.a = h.rd(0xFFA4);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x52BC;
                    continue;
                }
                pc = 0x52BB;
            }
            0x52BB => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                pc = 0x52BC;
            }
            0x52BC => {
                h.set_hl(0xFF94);
                h.a = h.rd(0xFFA3);
                let v = h.rd(h.hl());
                h.add(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFA4);
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.b;
                let v = h.rd(h.hl());
                h.adc(v);
                h.wr(h.hl(), h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                pc = 0x52CF;
            }
            0x52CF => {
                h.a = h.rd(0xFF93);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x52E8;
                    continue;
                }
                pc = 0x52D4;
            }
            0x52D4 => {
                h.a = h.rd(0xFF92);
                h.cp(0x08);
                if !h.carry {
                    pc = 0x52E8;
                    continue;
                }
                pc = 0x52DA;
            }
            0x52DA => {
                h.a = 0x00;
                h.wr(0xFF91, h.a);
                h.a = 0x08;
                h.wr(0xFF92, h.a);
                h.a = 0x00;
                h.wr(0xFF93, h.a);
                pc = 0x530A;
                continue;
            }
            0x52E8 => {
                h.a = h.rd(0xFF9D);
                h.l = h.a;
                h.a = h.rd(0xFF9E);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x08);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.rd(0xFF93);
                h.cp(h.h);
                if h.carry {
                    pc = 0x530A;
                    continue;
                }
                pc = 0x52FB;
            }
            0x52FB => {
                h.a = h.rd(0xFF92);
                h.cp(h.l);
                if h.carry {
                    pc = 0x530A;
                    continue;
                }
                pc = 0x5300;
            }
            0x5300 => {
                h.a = 0x00;
                h.wr(0xFF91, h.a);
                h.a = h.l;
                h.wr(0xFF92, h.a);
                h.a = h.h;
                h.wr(0xFF93, h.a);
                pc = 0x530A;
            }
            0x530A => {
                h.a = h.rd(0xFF96);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5323;
                    continue;
                }
                pc = 0x530F;
            }
            0x530F => {
                h.a = h.rd(0xFF95);
                h.cp(0x08);
                if !h.carry {
                    pc = 0x5323;
                    continue;
                }
                pc = 0x5315;
            }
            0x5315 => {
                h.a = 0x00;
                h.wr(0xFF94, h.a);
                h.a = 0x08;
                h.wr(0xFF95, h.a);
                h.a = 0x00;
                h.wr(0xFF96, h.a);
                pc = 0x5345;
                continue;
            }
            0x5323 => {
                h.a = h.rd(0xFF9F);
                h.l = h.a;
                h.a = h.rd(0xFFA0);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x08);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.rd(0xFF96);
                h.cp(h.h);
                if h.carry {
                    pc = 0x5345;
                    continue;
                }
                pc = 0x5336;
            }
            0x5336 => {
                h.a = h.rd(0xFF95);
                h.cp(h.l);
                if h.carry {
                    pc = 0x5345;
                    continue;
                }
                pc = 0x533B;
            }
            0x533B => {
                h.a = 0x00;
                h.wr(0xFF94, h.a);
                h.a = h.l;
                h.wr(0xFF95, h.a);
                h.a = h.h;
                h.wr(0xFF96, h.a);
                pc = 0x5345;
            }
            0x5345 => {
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x53CE;
                    continue;
                }
                pc = 0x534C;
            }
            0x534C => {
                h.a = h.rd(0xFF92);
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x5359;
                    continue;
                }
                pc = 0x5354;
            }
            0x5354 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA1, h.a);
                h.wr(0xFFA2, h.a);
                pc = 0x5359;
            }
            0x5359 => {
                h.a = h.rd(0xFF95);
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x5366;
                    continue;
                }
                pc = 0x5361;
            }
            0x5361 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA3, h.a);
                h.wr(0xFFA4, h.a);
                pc = 0x5366;
            }
            0x5366 => {
                h.set_hl(0xFFA1);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    pc = 0x53CE;
                    continue;
                }
                pc = 0x536D;
            }
            0x536D => {
                h.set_hl(0xFFA3);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    pc = 0x53CE;
                    continue;
                }
                pc = 0x5374;
            }
            0x5374 => {
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                let v = h.h;
                let v = h.swap(v);
                h.h = v;
                let v = h.l;
                let v = h.swap(v);
                h.l = v;
                h.a = h.h;
                h.and(0xF0);
                h.h = h.a;
                h.a = h.l;
                h.and(0x0F);
                h.or(h.h);
                h.b = h.a;
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                let v = h.h;
                let v = h.swap(v);
                h.h = v;
                let v = h.l;
                let v = h.swap(v);
                h.l = v;
                h.a = h.h;
                h.and(0xF0);
                h.h = h.a;
                h.a = h.l;
                h.and(0x0F);
                h.or(h.h);
                h.c = h.a;
                h.a = h.rd(0xFF97);
                h.cp(h.b);
                if !h.zero {
                    pc = 0x53A9;
                    continue;
                }
                pc = 0x53A4;
            }
            0x53A4 => {
                h.a = h.rd(0xFF98);
                h.cp(h.c);
                if h.zero {
                    pc = 0x53CE;
                    continue;
                }
                pc = 0x53A9;
            }
            0x53A9 => {
                h.a = h.b;
                h.wr(0xFF97, h.a);
                h.a = h.c;
                h.wr(0xFF98, h.a);
                b01_5a66(h);
                b01_5a29(h);
                b01_5a4d(h);
                h.set_hl(0x0B06);
                h.call_out(0x0010);
                b01_55d7(h);
                b01_5510(h);
                b01_5c65(h);
                b01_5e19(h);
                b01_5ea9(h);
                b01_5d6d(h);
                pc = 0x53CE;
            }
            0x53CE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$53CF`: reads `$C850`, `$D7B6`, `$D7B8`, `$D8D7`, `$FF92`, `$FF93`, `$FF95`, `$FF96`; writes `$FF91`, `$FF94`, `$FF99`, `$FF9A`, `$FF9B`, `$FF9C`; calls home routines `$00:$1B2C`; calls `$01:$5440`, `$01:$5629`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_53cf(h: &mut Home) {
    let mut pc: u16 = 0x53CF;
    loop {
        match pc {
            0x53CF => {
                h.set_hl(0xFF99);
                h.a = h.rd(0xFF92);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x53E9;
                    continue;
                }
                pc = 0x53D7;
            }
            0x53D7 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF93);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x53E9;
                    continue;
                }
                pc = 0x53DD;
            }
            0x53DD => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF95);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x53E9;
                    continue;
                }
                pc = 0x53E3;
            }
            0x53E3 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF96);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x53EC;
                    continue;
                }
                pc = 0x53E9;
            }
            0x53E9 => {
                b01_5629(h);
                pc = 0x53EC;
            }
            0x53EC => {
                h.a = h.rd(0xFF92);
                h.wr(0xFF99, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFF9A, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFF9B, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFF9C, h.a);
                b01_5440(h);
                h.a = h.rd(0xD7B8);
                h.cp(0x03);
                if h.zero {
                    pc = 0x540F;
                    continue;
                }
                pc = 0x5406;
            }
            0x5406 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x540F;
                    continue;
                }
                pc = 0x540A;
            }
            0x540A => {
                h.cp(0x05);
                if h.zero {
                    pc = 0x540F;
                    continue;
                }
                pc = 0x540E;
            }
            0x540E => {
                return;
            }
            0x540F => {
                h.set_hl(0xFF90);
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x5425;
                    continue;
                }
                pc = 0x5416;
            }
            0x5416 => {
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    return;
                }
                pc = 0x5419;
            }
            0x5419 => {
                h.set_hl(0xFFA1);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x541F;
            }
            0x541F => {
                h.set_hl(0xFFA3);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5425;
            }
            0x5425 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x542A;
            }
            0x542A => {
                h.a = h.rd(0xD7B6);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x542F;
            }
            0x542F => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5434;
            }
            0x5434 => {
                h.a = 0x54;
                h.call_out(0x1B2C);
                h.a = 0x80;
                h.wr(0xFF91, h.a);
                h.wr(0xFF94, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5440`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5440(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5440;
    loop {
        match pc {
            0x5440 => {
                h.set_hl(0xD7D2);
                pc = 0x5443;
            }
            0x5443 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5447;
            }
            0x5447 => {
                st.push(h.hl());
                h.a = h.l;
                h.add(0x18);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.e = h.l;
                h.d = h.h;
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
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
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x5443;
                continue;
            }
            _ => return,
        }
    }
}

/// `$01:$546D`: reads `$FF92`, `$FF93`; writes `$FF91`, `$FF92`, `$FF93`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_546d(h: &mut Home) {
    let mut pc: u16 = 0x546D;
    loop {
        match pc {
            0x546D => {
                h.a = h.rd(0xFF93);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5471;
            }
            0x5471 => {
                h.a = h.rd(0xFF92);
                h.cp(0x08);
                if !h.zero {
                    return;
                }
                pc = 0x5476;
            }
            0x5476 => {
                h.a = 0x00;
                h.wr(0xFF91, h.a);
                h.a = 0x08;
                h.wr(0xFF92, h.a);
                h.a = 0x00;
                h.wr(0xFF93, h.a);
                h.set_hl(0x0B09);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5487`: reads `$FF92`, `$FF93`, `$FF9D`, `$FF9E`; writes `$FF91`, `$FF92`, `$FF93`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5487(h: &mut Home) {
    let mut pc: u16 = 0x5487;
    loop {
        match pc {
            0x5487 => {
                h.a = h.rd(0xFF9D);
                h.l = h.a;
                h.a = h.rd(0xFF9E);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x08);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.rd(0xFF93);
                h.cp(h.h);
                if h.carry {
                    return;
                }
                pc = 0x5499;
            }
            0x5499 => {
                h.a = h.rd(0xFF92);
                h.cp(h.l);
                if !h.zero {
                    return;
                }
                pc = 0x549D;
            }
            0x549D => {
                h.a = 0x00;
                h.wr(0xFF91, h.a);
                h.a = h.l;
                h.wr(0xFF92, h.a);
                h.a = h.h;
                h.wr(0xFF93, h.a);
                h.set_hl(0x0B09);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$54AC`: reads `$FF95`, `$FF96`; writes `$FF94`, `$FF95`, `$FF96`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_54ac(h: &mut Home) {
    let mut pc: u16 = 0x54AC;
    loop {
        match pc {
            0x54AC => {
                h.a = h.rd(0xFF96);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x54B0;
            }
            0x54B0 => {
                h.a = h.rd(0xFF95);
                h.cp(0x08);
                if !h.zero {
                    return;
                }
                pc = 0x54B5;
            }
            0x54B5 => {
                h.a = 0x00;
                h.wr(0xFF94, h.a);
                h.a = 0x08;
                h.wr(0xFF95, h.a);
                h.a = 0x00;
                h.wr(0xFF96, h.a);
                h.set_hl(0x0B09);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$54C6`: reads `$FF95`, `$FF96`, `$FF9F`, `$FFA0`; writes `$FF94`, `$FF95`, `$FF96`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_54c6(h: &mut Home) {
    let mut pc: u16 = 0x54C6;
    loop {
        match pc {
            0x54C6 => {
                h.a = h.rd(0xFF9F);
                h.l = h.a;
                h.a = h.rd(0xFFA0);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x08);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.rd(0xFF96);
                h.cp(h.h);
                if h.carry {
                    return;
                }
                pc = 0x54D8;
            }
            0x54D8 => {
                h.a = h.rd(0xFF95);
                h.cp(h.l);
                if !h.zero {
                    return;
                }
                pc = 0x54DC;
            }
            0x54DC => {
                h.a = 0x00;
                h.wr(0xFF94, h.a);
                h.a = h.l;
                h.wr(0xFF95, h.a);
                h.a = h.h;
                h.wr(0xFF96, h.a);
                h.set_hl(0x0B09);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$54EB`: reads `$C968`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_54eb(h: &mut Home) {
    let mut pc: u16 = 0x54EB;
    loop {
        match pc {
            0x54EB => {
                h.a = h.rd(0xC968);
                h.cp(0x53);
                if h.zero {
                    return;
                }
                pc = 0x54F1;
            }
            0x54F1 => {
                h.cp(0x61);
                if h.zero {
                    return;
                }
                pc = 0x54F4;
            }
            0x54F4 => {
                h.cp(0x62);
                if h.zero {
                    return;
                }
                pc = 0x54F7;
            }
            0x54F7 => {
                h.cp(0x63);
                if h.zero {
                    return;
                }
                pc = 0x54FA;
            }
            0x54FA => {
                h.cp(0x64);
                if h.zero {
                    return;
                }
                pc = 0x54FD;
            }
            0x54FD => {
                h.cp(0x54);
                if h.zero {
                    return;
                }
                pc = 0x5500;
            }
            0x5500 => {
                h.cp(0x55);
                if h.zero {
                    return;
                }
                pc = 0x5503;
            }
            0x5503 => {
                h.cp(0x56);
                if h.zero {
                    return;
                }
                pc = 0x5506;
            }
            0x5506 => {
                h.cp(0x57);
                if h.zero {
                    return;
                }
                pc = 0x5509;
            }
            0x5509 => {
                h.cp(0x58);
                if h.zero {
                    return;
                }
                pc = 0x550C;
            }
            0x550C => {
                h.cp(0x59);
                if h.zero {
                    return;
                }
                pc = 0x550F;
            }
            0x550F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5510`: reads `$C850`, `$C8EB`, `$C969`, `$CA3B`, `$CA3C`, `$CA3D`, `$CA3E`, `$CA8E` ...; writes `$CA3B`, `$CA3C`, `$CA3D`, `$CA3E`; calls `$01:$54EB`, `$01:$558C`, `$01:$55B1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5510(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5510;
    loop {
        match pc {
            0x5510 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x551A;
                    continue;
                }
                pc = 0x5516;
            }
            0x5516 => {
                b01_54eb(h);
                if !h.zero {
                    return;
                }
                pc = 0x551A;
            }
            0x551A => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x551F;
            }
            0x551F => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x5525;
            }
            0x5525 => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5528;
            }
            0x5528 => {
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x552B;
            }
            0x552B => {
                h.a = h.rd(0xCA3B);
                h.l = h.a;
                h.a = h.rd(0xCA3C);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.l;
                h.wr(0xCA3B, h.a);
                h.a = h.h;
                h.wr(0xCA3C, h.a);
                h.a = h.h;
                h.or(h.l);
                if !h.zero {
                    pc = 0x555D;
                    continue;
                }
                pc = 0x5540;
            }
            0x5540 => {
                h.set_hl(0x0064);
                h.a = h.l;
                h.wr(0xCA3B, h.a);
                h.a = h.h;
                h.wr(0xCA3C, h.a);
                h.a = h.rd(0xCA8E);
                b01_558c(h);
                h.a = h.rd(0xCA8F);
                b01_558c(h);
                h.a = h.rd(0xCA90);
                b01_558c(h);
                pc = 0x555D;
            }
            0x555D => {
                h.a = h.rd(0xCA3D);
                h.l = h.a;
                h.a = h.rd(0xCA3E);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.l;
                h.wr(0xCA3D, h.a);
                h.a = h.h;
                h.wr(0xCA3E, h.a);
                h.a = h.h;
                h.or(h.l);
                if !h.zero {
                    pc = 0x558B;
                    continue;
                }
                pc = 0x5572;
            }
            0x5572 => {
                h.set_hl(0x0014);
                h.a = h.l;
                h.wr(0xCA3D, h.a);
                h.a = h.h;
                h.wr(0xCA3E, h.a);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x5581;
            }
            0x5581 => {
                st.push(h.bc());
                h.a = h.c;
                b01_55b1(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5581;
                    continue;
                }
                pc = 0x558B;
            }
            0x558B => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$558C`: calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_558c(h: &mut Home) {
    let mut pc: u16 = 0x558C;
    loop {
        match pc {
            0x558C => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x558F;
            }
            0x558F => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    return;
                }
                pc = 0x5599;
            }
            0x5599 => {
                h.a = h.l;
                h.add(0x4A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x55A4;
            }
            0x55A4 => {
                h.a = h.l;
                h.add(0x16);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x55AF;
            }
            0x55AF => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$55B1`: calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_55b1(h: &mut Home) {
    let mut pc: u16 = 0x55B1;
    loop {
        match pc {
            0x55B1 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x55B4;
            }
            0x55B4 => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x55BE;
            }
            0x55BE => {
                h.a = h.l;
                h.add(0x4A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x55C9;
            }
            0x55C9 => {
                h.a = h.l;
                h.add(0x16);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x55D5;
            }
            0x55D5 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$55D7`: reads `$C968`, `$D8D7`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFD5`; writes `$C915`, `$C916`, `$C917`, `$C918`, `$D8D3`, `$D8D4`, `$D8D7`, `$FFDB` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_55d7(h: &mut Home) {
    let mut pc: u16 = 0x55D7;
    loop {
        match pc {
            0x55D7 => {
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFDB, h.a);
                h.a = h.h;
                h.wr(0xFFDC, h.a);
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFDD, h.a);
                h.a = h.h;
                h.wr(0xFFDE, h.a);
                h.set_hl(0x0B05);
                h.call_out(0x0010);
                h.a = h.rd(0xFFD5);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x55F8;
            }
            0x55F8 => {
                h.wr(0xD8D4, h.a);
                h.a = h.rd(0xC968);
                h.wr(0xD8D3, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.set_hl(0x0405);
                h.call_out(0x0010);
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x560E;
            }
            0x560E => {
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    return;
                }
                pc = 0x5611;
            }
            0x5611 => {
                h.set_hl(0xFFFF);
                h.a = h.l;
                h.wr(0xC917, h.a);
                h.a = h.h;
                h.wr(0xC918, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5629`: reads `$CA37`, `$FF8B`, `$FF8D`, `$FF92`, `$FF93`, `$FF95`, `$FF96`; writes `$CA37`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5629(h: &mut Home) {
    let mut pc: u16 = 0x5629;
    loop {
        match pc {
            0x5629 => {
                h.a = h.rd(0xCA37);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x73);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC9);
                h.h = h.a;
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
                h.a = h.rd(0xCA37);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xCA37, h.a);
                h.cp(0x31);
                if h.carry {
                    return;
                }
                pc = 0x5659;
            }
            0x5659 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xCA37, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$565E`: reads `$C8EB`, `$C8EC`, `$C8ED`, `$C8EF`, `$C968`, `$C969`, `$CA8D`, `$CA91` ...; writes `$C8ED`, `$FFC7`, `$FFC9`; calls `$01:$572B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_565e(h: &mut Home) {
    let mut pc: u16 = 0x565E;
    loop {
        match pc {
            0x565E => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5690;
                    continue;
                }
                pc = 0x5664;
            }
            0x5664 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x568C;
                    continue;
                }
                pc = 0x566A;
            }
            0x566A => {
                h.a = h.rd(0xC968);
                h.cp(0x06);
                if h.zero {
                    pc = 0x5690;
                    continue;
                }
                pc = 0x5671;
            }
            0x5671 => {
                h.cp(0x5D);
                if h.zero {
                    pc = 0x5690;
                    continue;
                }
                pc = 0x5675;
            }
            0x5675 => {
                h.a = h.rd(0xD92B);
                h.cp(0x07);
                if !h.zero {
                    pc = 0x568C;
                    continue;
                }
                pc = 0x567C;
            }
            0x567C => {
                h.a = h.rd(0xDA09);
                h.cp(0x03);
                if !h.zero {
                    pc = 0x568C;
                    continue;
                }
                pc = 0x5683;
            }
            0x5683 => {
                h.a = h.rd(0xC8ED);
                h.cp(0x0E);
                if !h.zero {
                    pc = 0x568C;
                    continue;
                }
                pc = 0x568A;
            }
            0x568A => {
                pc = 0x5690;
                continue;
            }
            0x568C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8ED, h.a);
                pc = 0x5690;
            }
            0x5690 => {
                h.a = h.rd(0xC8EC);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5695;
            }
            0x5695 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x569B;
            }
            0x569B => {
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    return;
                }
                pc = 0x569E;
            }
            0x569E => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x56A1;
            }
            0x56A1 => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x56AB;
                    continue;
                }
                pc = 0x56A5;
            }
            0x56A5 => {
                h.a = h.rd(0xC8EF);
                h.cp(0x0F);
                if h.zero {
                    return;
                }
                pc = 0x56AB;
            }
            0x56AB => {
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x56B0;
            }
            0x56B0 => {
                h.set_hl(0xFFC3);
                h.a = h.rd(0xFF92);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF93);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF95);
                h.add(0x08);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF96);
                h.adc(0x00);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF8A);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF8B);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF8C);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF8D);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFC8);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x56D4;
            }
            0x56D4 => {
                h.a = h.rd(0xC8ED);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x56DF;
                    continue;
                }
                pc = 0x56DB;
            }
            0x56DB => {
                h.set_hl(0x0402);
                h.call_out(0x0010);
                pc = 0x56DF;
            }
            0x56DF => {
                h.a = h.rd(0xCA8D);
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x56E5;
            }
            0x56E5 => {
                h.a = h.rd(0xCA91);
                h.wr(0xFFC7, h.a);
                h.a = 0x20;
                h.wr(0xFFC9, h.a);
                h.b = 0x10;
                h.a = h.rd(0xC8ED);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    b01_572b(h);
                }
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x56FE;
            }
            0x56FE => {
                h.a = h.rd(0xCA92);
                h.wr(0xFFC7, h.a);
                h.a = 0x30;
                h.wr(0xFFC9, h.a);
                h.b = 0x20;
                h.a = h.rd(0xC8ED);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    b01_572b(h);
                }
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x5717;
            }
            0x5717 => {
                h.a = h.rd(0xCA93);
                h.wr(0xFFC7, h.a);
                h.a = 0x40;
                h.wr(0xFFC9, h.a);
                h.b = 0x30;
                h.a = h.rd(0xC8ED);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    b01_572b(h);
                }
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$572B`: reads `$CA37`; calls `$01:$576F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_572b(h: &mut Home) {
    let mut pc: u16 = 0x572B;
    loop {
        match pc {
            0x572B => {
                h.a = h.rd(0xCA37);
                h.sub(h.b);
                if !h.carry {
                    pc = 0x5733;
                    continue;
                }
                pc = 0x5731;
            }
            0x5731 => {
                h.add(0x31);
                pc = 0x5733;
            }
            0x5733 => {
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x73);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC9);
                h.h = h.a;
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xFFC3);
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.add(0x08);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.adc(0x00);
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                h.and(0xF0);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                b01_576f(h);
                h.set_hl(0x0402);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$576F`: reads `$D7B8`, `$FF8B`, `$FFC8`; writes `$FFC8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_576f(h: &mut Home) {
    let mut pc: u16 = 0x576F;
    loop {
        match pc {
            0x576F => {
                h.a = h.rd(0xD7B8);
                h.cp(0x00);
                if h.zero {
                    pc = 0x578B;
                    continue;
                }
                pc = 0x5776;
            }
            0x5776 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x578B;
                    continue;
                }
                pc = 0x577A;
            }
            0x577A => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x578B;
                    continue;
                }
                pc = 0x577E;
            }
            0x577E => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x578B;
                    continue;
                }
                pc = 0x5782;
            }
            0x5782 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x578B;
                    continue;
                }
                pc = 0x5786;
            }
            0x5786 => {
                h.cp(0x05);
                if h.zero {
                    pc = 0x578B;
                    continue;
                }
                pc = 0x578A;
            }
            0x578A => {
                return;
            }
            0x578B => {
                h.a = h.rd(0xFFC8);
                h.and(0xFE);
                h.b = h.a;
                h.a = h.rd(0xFF8B);
                h.and(0x01);
                h.add(h.b);
                h.wr(0xFFC8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5798`: reads `$D7BC`, `$FF90`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FF99`, `$FF9A` ...; writes `$D7BC`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFA1`, `$FFA2`, `$FFA3` ...; calls home routines `$00:$1E31`; calls `$01:$5935`, `$01:$59C4`; hands off to `$1E31`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5798(h: &mut Home) {
    let mut pc: u16 = 0x5798;
    loop {
        match pc {
            0x5798 => {
                h.set_hl(0x0600);
                h.call_out(0x0010);
                b01_59c4(h);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x57AB;
                    continue;
                }
                pc = 0x57A6;
            }
            0x57A6 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD7BC, h.a);
                return;
            }
            0x57AB => {
                h.a = h.rd(0xD7BC);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xD7BC, h.a);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x5921;
                    continue;
                }
                pc = 0x57B7;
            }
            0x57B7 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD7BC, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA1, h.a);
                h.wr(0xFFA2, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFA3, h.a);
                h.wr(0xFFA4, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                h.a = h.rd(0xFF92);
                h.and(0xF0);
                h.add(0x08);
                h.wr(0xFF92, h.a);
                h.a = h.rd(0xFF95);
                h.and(0xF0);
                h.add(0x08);
                h.wr(0xFF95, h.a);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFA9);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x57FC;
                    continue;
                }
                pc = 0x57F3;
            }
            0x57F3 => {
                h.set_hl(0x0600);
                h.call_out(0x0010);
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    return;
                }
                pc = 0x57FC;
            }
            0x57FC => {
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFA9);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5852;
                    continue;
                }
                pc = 0x5821;
            }
            0x5821 => {
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFF95, h.a);
                h.a = h.h;
                h.wr(0xFF96, h.a);
                h.set_hl(0x0600);
                h.call_out(0x0010);
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    return;
                }
                pc = 0x583E;
            }
            0x583E => {
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x10);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFF95, h.a);
                h.a = h.h;
                h.wr(0xFF96, h.a);
                pc = 0x5852;
            }
            0x5852 => {
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x10);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFA9);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x58A8;
                    continue;
                }
                pc = 0x5877;
            }
            0x5877 => {
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x10);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFF95, h.a);
                h.a = h.h;
                h.wr(0xFF96, h.a);
                h.set_hl(0x0600);
                h.call_out(0x0010);
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    return;
                }
                pc = 0x5894;
            }
            0x5894 => {
                h.a = h.rd(0xFF95);
                h.l = h.a;
                h.a = h.rd(0xFF96);
                h.h = h.a;
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFF95, h.a);
                h.a = h.h;
                h.wr(0xFF96, h.a);
                pc = 0x58A8;
            }
            0x58A8 => {
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x10);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                h.a = h.rd(0xFFA9);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x58FE;
                    continue;
                }
                pc = 0x58CD;
            }
            0x58CD => {
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                h.a = h.l;
                h.sub(0x10);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFF92, h.a);
                h.a = h.h;
                h.wr(0xFF93, h.a);
                h.set_hl(0x0600);
                h.call_out(0x0010);
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    return;
                }
                pc = 0x58EA;
            }
            0x58EA => {
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFF92, h.a);
                h.a = h.h;
                h.wr(0xFF93, h.a);
                pc = 0x58FE;
            }
            0x58FE => {
                h.a = h.rd(0xFF92);
                h.l = h.a;
                h.a = h.rd(0xFF93);
                h.h = h.a;
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFF92, h.a);
                h.a = h.h;
                h.wr(0xFF93, h.a);
                h.set_hl(0x0600);
                h.call_out(0x0010);
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x58FE;
                    continue;
                }
                pc = 0x591C;
            }
            0x591C => {
                return;
            }
            0x5921 => {
                h.a = h.rd(0xFF99);
                h.wr(0xFF92, h.a);
                h.a = h.rd(0xFF9A);
                h.wr(0xFF93, h.a);
                h.a = h.rd(0xFF9B);
                h.wr(0xFF95, h.a);
                h.a = h.rd(0xFF9C);
                h.wr(0xFF96, h.a);
                b01_5935(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5935`: calls `$01:$594A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5935(h: &mut Home) {
    let mut pc: u16 = 0x5935;
    loop {
        match pc {
            0x5935 => {
                h.set_hl(0xD7D2);
                pc = 0x5938;
            }
            0x5938 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x593C;
            }
            0x593C => {
                b01_594a(h);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x5938;
                continue;
            }
            _ => return,
        }
    }
}

/// `$01:$594A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_594a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x594A;
    loop {
        match pc {
            0x594A => {
                st.push(h.hl());
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if h.zero {
                    pc = 0x599C;
                    continue;
                }
                pc = 0x5957;
            }
            0x5957 => {
                h.a = h.l;
                h.add(0x13);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.e = h.l;
                h.d = h.h;
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x599C;
                    continue;
                }
                pc = 0x596C;
            }
            0x596C => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x599C;
                    continue;
                }
                pc = 0x5974;
            }
            0x5974 => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.c = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.b = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.a = h.c;
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x599C;
                    continue;
                }
                pc = 0x5989;
            }
            0x5989 => {
                h.a = h.b;
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x599C;
                    continue;
                }
                pc = 0x5990;
            }
            0x5990 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.a = h.l;
                h.add(0x07);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x20);
                pc = 0x599C;
            }
            0x599C => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$59C4`: reads `$C969`; calls `$01:$59FE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_59c4(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x59C4;
    loop {
        match pc {
            0x59C4 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x59C9;
            }
            0x59C9 => {
                h.set_hl(0xD793);
                pc = 0x59CC;
            }
            0x59CC => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x59D0;
            }
            0x59D0 => {
                st.push(h.hl());
                h.and(0xF8);
                if h.zero {
                    pc = 0x59F3;
                    continue;
                }
                pc = 0x59D5;
            }
            0x59D5 => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x59F3;
                    continue;
                }
                pc = 0x59D9;
            }
            0x59D9 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(0xFF92);
                b01_59fe(h);
                if !h.carry {
                    pc = 0x59F3;
                    continue;
                }
                pc = 0x59E3;
            }
            0x59E3 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(0xFF95);
                b01_59fe(h);
                if !h.carry {
                    pc = 0x59F3;
                    continue;
                }
                pc = 0x59EC;
            }
            0x59EC => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                return;
            }
            0x59F3 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x04);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x59CC;
                continue;
            }
            _ => return,
        }
    }
}

/// `$01:$59FE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_59fe(h: &mut Home) {
    let mut pc: u16 = 0x59FE;
    loop {
        match pc {
            0x59FE => {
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
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.sub(h.c);
                h.c = h.a;
                h.a = h.rd(h.de());
                h.sbc(h.b);
                h.b = h.a;
                let v = h.b;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5A20;
                    continue;
                }
                pc = 0x5A16;
            }
            0x5A16 => {
                h.a = h.c;
                h.a = !h.a;
                h.add(0x01);
                h.c = h.a;
                h.a = h.b;
                h.a = !h.a;
                h.adc(0x00);
                h.b = h.a;
                pc = 0x5A20;
            }
            0x5A20 => {
                h.a = h.c;
                h.sub(0x10);
                h.c = h.a;
                h.a = h.b;
                h.sbc(0x00);
                h.b = h.a;
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5A29`: reads `$C969`, `$D793`; writes `$C92D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5a29(h: &mut Home) {
    let mut pc: u16 = 0x5A29;
    loop {
        match pc {
            0x5A29 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5A2E;
            }
            0x5A2E => {
                h.a = h.rd(0xD793);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5A34;
            }
            0x5A34 => {
                h.set_hl(0xD793);
                pc = 0x5A37;
            }
            0x5A37 => {
                h.a = h.l;
                h.add(0x04);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x5A43;
            }
            0x5A43 => {
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x5A37;
                    continue;
                }
                pc = 0x5A47;
            }
            0x5A47 => {
                h.a = 0x04;
                h.wr(0xC92D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5A4D`: reads `$C92E`, `$C969`; writes `$C92D`, `$C92E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5a4d(h: &mut Home) {
    let mut pc: u16 = 0x5A4D;
    loop {
        match pc {
            0x5A4D => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5A52;
            }
            0x5A52 => {
                h.a = h.rd(0xC92E);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC92E, h.a);
                h.cp(0xC8);
                if h.carry {
                    return;
                }
                pc = 0x5A5C;
            }
            0x5A5C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC92E, h.a);
                h.a = 0x07;
                h.wr(0xC92D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5A66`: reads `$C850`, `$C899`, `$C939`, `$C93C`, `$C969`, `$CA38`, `$CA4B`, `$CA4C` ...; writes `$C915`, `$C916`, `$C917`, `$C918`, `$C92E`, `$D78F`, `$D791`, `$D792` ...; calls home routines `$00:$097A`, `$00:$09C7`, `$00:$1B2C`, `$00:$1DBE`, `$00:$1DE6`, `$00:$1DFB`, `$00:$1E1E`, `$00:$241A`; hands off to `$097A`, `$1B2C`, `$1DE6`, `$1DFB`, `$1E1E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5a66(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5A66;
    loop {
        match pc {
            0x5A66 => {
                h.a = h.rd(0xFF97);
                h.wr(0xFFDB, h.a);
                h.a = h.rd(0xFF98);
                h.wr(0xFFDD, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD78F, h.a);
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5A77;
            }
            0x5A77 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5A7C;
            }
            0x5A7C => {
                h.set_hl(0xD793);
                pc = 0x5A7F;
            }
            0x5A7F => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5A83;
            }
            0x5A83 => {
                st.push(h.hl());
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5AA0;
                    continue;
                }
                pc = 0x5A88;
            }
            0x5A88 => {
                h.a = h.rd(0xD78F);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5A93;
                    continue;
                }
                pc = 0x5A8E;
            }
            0x5A8E => {
                h.a = h.rd(h.hl());
                h.and(0x78);
                if h.zero {
                    pc = 0x5AA0;
                    continue;
                }
                pc = 0x5A93;
            }
            0x5A93 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFDB);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x5AA0;
                    continue;
                }
                pc = 0x5A9A;
            }
            0x5A9A => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFDD);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x5AAB;
                    continue;
                }
                pc = 0x5AA0;
            }
            0x5AA0 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x04);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x5A7F;
                continue;
            }
            0x5AAB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC92E, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.wr(0xD78F, h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5B57;
                    continue;
                }
                pc = 0x5ABB;
            }
            0x5ABB => {
                h.cp(0x00);
                if !h.zero {
                    pc = 0x5B43;
                    continue;
                }
                pc = 0x5AC0;
            }
            0x5AC0 => {
                st.push(h.hl());
                h.set_hl(0x010D);
                h.call_out(0x0010);
                h.a = h.rd(0xC93C);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x5AE0;
                    continue;
                }
                pc = 0x5ACC;
            }
            0x5ACC => {
                h.a = h.rd(0xC899);
                h.b = h.a;
                h.a = 0x0D;
                h.call_out(0x1DFB);
                h.add(0x07);
                h.wr(0xD791, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD792, h.a);
                pc = 0x5B22;
                continue;
            }
            0x5AE0 => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x5AF8;
                    continue;
                }
                pc = 0x5AE4;
            }
            0x5AE4 => {
                h.a = h.rd(0xC899);
                h.b = h.a;
                h.a = 0x1E;
                h.call_out(0x1DFB);
                h.add(0x28);
                h.wr(0xD791, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD792, h.a);
                pc = 0x5B22;
                continue;
            }
            0x5AF8 => {
                h.a = h.rd(0xCA38);
                h.add(0x0A);
                h.c = h.a;
                h.a = h.rd(0xC939);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                dispatch_home("mul_a_c", h);
                st.push(h.hl());
                h.a = h.rd(0xC899);
                h.b = h.a;
                h.a = 0x32;
                h.call_out(0x1DFB);
                h.add(0x32);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.call_out(0x1DE6);
                h.a = 0x64;
                h.call_out(0x1E1E);
                h.a = h.l;
                h.wr(0xD791, h.a);
                h.a = h.h;
                h.wr(0xD792, h.a);
                pc = 0x5B22;
            }
            0x5B22 => {
                h.set_hl(0xD791);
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
                h.adc(0x00);
                h.c = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.e;
                h.sub(0xA0);
                h.a = h.d;
                h.sbc(0x86);
                h.a = h.c;
                h.sbc(0x01);
                pc = 0x5B57;
                continue;
            }
            0x5B43 => {
                h.set_de(0xCA51);
                h.b = 0x14;
                pc = 0x5B48;
            }
            0x5B48 => {
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5B57;
                    continue;
                }
                pc = 0x5B4C;
            }
            0x5B4C => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5B57;
                    continue;
                }
                pc = 0x5B50;
            }
            0x5B50 => {
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5B48;
                    continue;
                }
                pc = 0x5B54;
            }
            0x5B54 => {
                pc = 0x5BFD;
                continue;
            }
            0x5B57 => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.and(0x78);
                if h.zero {
                    pc = 0x5B68;
                    continue;
                }
                pc = 0x5B5E;
            }
            0x5B5E => {
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x20);
                h.a = 0x53;
                h.call_out(0x1B2C);
                pc = 0x5B68;
            }
            0x5B68 => {
                h.a = h.rd(0xD78F);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x5B87;
                    continue;
                }
                pc = 0x5B6F;
            }
            0x5B6F => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                h.set_hl(0x0217);
                h.a = h.l;
                h.wr(0xC917, h.a);
                h.a = h.h;
                h.wr(0xC918, h.a);
                return;
            }
            0x5B87 => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5BC3;
                    continue;
                }
                pc = 0x5B8A;
            }
            0x5B8A => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                h.a = h.rd(0xD791);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xD792);
                h.wr(0xFFD6, h.a);
                h.a = 0x00;
                h.wr(0xFFD7, h.a);
                h.set_hl(0xC180);
                dispatch_home("decimal_24", h);
                h.set_hl(0x0215);
                h.a = h.l;
                h.wr(0xC917, h.a);
                h.a = h.h;
                h.wr(0xC918, h.a);
                h.a = h.rd(0xD791);
                h.l = h.a;
                h.a = h.rd(0xD792);
                h.h = h.a;
                h.e = 0x00;
                dispatch_home("counter_add_99999", h);
                return;
            }
            0x5BC3 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                h.a = h.rd(0xD78F);
                h.l = h.a;
                h.h = 0x08;
                h.set_de(0xC180);
                h.call_out(0x097A);
                h.set_hl(0x0208);
                h.a = h.l;
                h.wr(0xC917, h.a);
                h.a = h.h;
                h.wr(0xC918, h.a);
                h.set_hl(0xCA51);
                h.b = 0x14;
                pc = 0x5BEB;
            }
            0x5BEB => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5BF3;
                    continue;
                }
                pc = 0x5BEF;
            }
            0x5BEF => {
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x5BF8;
                    continue;
                }
                pc = 0x5BF3;
            }
            0x5BF3 => {
                h.a = h.rd(0xD78F);
                h.wr(h.hl(), h.a);
                return;
            }
            0x5BF8 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5BEB;
                    continue;
                }
                pc = 0x5BFC;
            }
            0x5BFC => {
                return;
            }
            0x5BFD => {
                h.a = h.rd(h.hl());
                h.and(0x78);
                if h.zero {
                    pc = 0x5C09;
                    continue;
                }
                pc = 0x5C02;
            }
            0x5C02 => {
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                h.a = 0x53;
                h.call_out(0x1B2C);
                pc = 0x5C09;
            }
            0x5C09 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                h.a = h.rd(0xD78F);
                h.l = h.a;
                h.h = 0x08;
                h.set_de(0xC180);
                h.call_out(0x097A);
                h.set_hl(0x0211);
                h.a = h.l;
                h.wr(0xC917, h.a);
                h.a = h.h;
                h.wr(0xC918, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5C65`: reads `$C850`, `$C8EB`, `$C969`, `$CA3B`, `$CA3C`; calls home routines `$00:$1E0D`, `$00:$2518`, `$00:$25F1`; calls `$01:$54EB`, `$01:$5CD3`, `$01:$5D33`; hands off to `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5c65(h: &mut Home) {
    let mut pc: u16 = 0x5C65;
    loop {
        match pc {
            0x5C65 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5C6F;
                    continue;
                }
                pc = 0x5C6B;
            }
            0x5C6B => {
                b01_54eb(h);
                if !h.zero {
                    return;
                }
                pc = 0x5C6F;
            }
            0x5C6F => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5C74;
            }
            0x5C74 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 5);
                if !h.zero {
                    return;
                }
                pc = 0x5C7A;
            }
            0x5C7A => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x5C7D;
            }
            0x5C7D => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5C80;
            }
            0x5C80 => {
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x5C83;
            }
            0x5C83 => {
                h.a = h.rd(0xCA3B);
                h.l = h.a;
                h.a = h.rd(0xCA3C);
                h.h = h.a;
                h.a = 0x0A;
                h.call_out(0x1E0D);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x5CAC;
                    continue;
                }
                pc = 0x5C94;
            }
            0x5C94 => {
                h.set_hl(0x0001);
                h.a = 0x00;
                b01_5cd3(h);
                h.a = 0x01;
                b01_5cd3(h);
                h.a = 0x02;
                b01_5cd3(h);
                dispatch_home("party_panel", h);
                dispatch_home("draw_panel", h);
                pc = 0x5CAC;
            }
            0x5CAC => {
                h.a = h.rd(0xCA3B);
                h.l = h.a;
                h.a = h.rd(0xCA3C);
                h.h = h.a;
                h.a = 0x05;
                h.call_out(0x1E0D);
                h.cp(0x04);
                if !h.zero {
                    pc = 0x5CD2;
                    continue;
                }
                pc = 0x5CBD;
            }
            0x5CBD => {
                h.a = 0x00;
                b01_5d33(h);
                h.a = 0x01;
                b01_5d33(h);
                h.a = 0x02;
                b01_5d33(h);
                dispatch_home("party_panel", h);
                dispatch_home("draw_panel", h);
                pc = 0x5CD2;
            }
            0x5CD2 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5CD3`: reads `$CA8D`; calls home routines `$00:$2229`, `$00:$22D2`; hands off to `$22D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5cd3(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5CD3;
    loop {
        match pc {
            0x5CD3 => {
                h.b = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.b);
                if h.zero {
                    return;
                }
                pc = 0x5CD9;
            }
            0x5CD9 => {
                if h.carry {
                    return;
                }
                pc = 0x5CDA;
            }
            0x5CDA => {
                h.a = h.b;
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    return;
                }
                pc = 0x5CE6;
            }
            0x5CE6 => {
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    return;
                }
                pc = 0x5CF1;
            }
            0x5CF1 => {
                h.a = h.b;
                h.set_hl(0x0001);
                h.call_out(0x22D2);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5D33`: reads `$CA8D`, `$FF90`; writes `$C89B`, `$C8A8`; calls home routines `$00:$1B2C`, `$00:$2229`, `$00:$22BE`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5d33(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5D33;
    loop {
        match pc {
            0x5D33 => {
                h.b = h.a;
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x5D39;
            }
            0x5D39 => {
                h.a = h.rd(0xCA8D);
                h.cp(h.b);
                if h.zero {
                    return;
                }
                pc = 0x5D3E;
            }
            0x5D3E => {
                if h.carry {
                    return;
                }
                pc = 0x5D3F;
            }
            0x5D3F => {
                h.a = h.b;
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if h.zero {
                    return;
                }
                pc = 0x5D4B;
            }
            0x5D4B => {
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    return;
                }
                pc = 0x5D56;
            }
            0x5D56 => {
                h.a = h.b;
                h.set_hl(0x0001);
                dispatch_home("record_stat_floor", h);
                h.a = 0x6C;
                h.call_out(0x1B2C);
                h.a = 0x08;
                h.wr(0xC8A8, h.a);
                h.a = 0x2D;
                h.wr(0xC89B, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5D6D` (also entered at `$01:$5D9C`): reads `$C850`, `$C88F`, `$C8EB`, `$C969`, `$FF90`, `$FFAA`; writes `$D8D3`, `$D8D4`, `$D8D7`, `$FFA1`, `$FFA2`, `$FFA3`, `$FFA4`; calls `$01:$54EB`, `$01:$5D9C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5d6d(h: &mut Home) {
    let mut pc: u16 = 0x5D6D;
    loop {
        match pc {
            0x5D6D => {
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x5D72;
            }
            0x5D72 => {
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5D9C;
                    continue;
                }
                pc = 0x5D76;
            }
            0x5D76 => {
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                b01_5d9c(h);
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x5D83;
            }
            0x5D83 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5D89;
            }
            0x5D89 => {
                h.a = 0x01;
                h.wr(0xD8D4, h.a);
                h.a = 0x54;
                h.wr(0xD8D3, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.set_hl(0x0405);
                h.call_out(0x0010);
                return;
            }
            0x5D9C => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5DA1;
            }
            0x5DA1 => {
                h.a = h.rd(0xC850);
                h.a = !h.a;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x5DA9;
            }
            0x5DA9 => {
                h.a = h.rd(0xC88F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5DAE;
            }
            0x5DAE => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x5DB4;
            }
            0x5DB4 => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5DB7;
            }
            0x5DB7 => {
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x5DBA;
            }
            0x5DBA => {
                b01_54eb(h);
                if !h.zero {
                    return;
                }
                pc = 0x5DBE;
            }
            0x5DBE => {
                h.a = h.rd(0xFFAA);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0F);
                if h.zero {
                    pc = 0x5DD5;
                    continue;
                }
                pc = 0x5DC8;
            }
            0x5DC8 => {
                h.cp(0x10);
                if h.zero {
                    pc = 0x5DE6;
                    continue;
                }
                pc = 0x5DCC;
            }
            0x5DCC => {
                h.cp(0x11);
                if h.zero {
                    pc = 0x5DF7;
                    continue;
                }
                pc = 0x5DD0;
            }
            0x5DD0 => {
                h.cp(0x12);
                if h.zero {
                    pc = 0x5E08;
                    continue;
                }
                pc = 0x5DD4;
            }
            0x5DD4 => {
                return;
            }
            0x5DD5 => {
                h.set_hl(0x0100);
                h.a = h.l;
                h.wr(0xFFA1, h.a);
                h.a = h.h;
                h.wr(0xFFA2, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                return;
            }
            0x5DE6 => {
                h.set_hl(0xFF00);
                h.a = h.l;
                h.wr(0xFFA1, h.a);
                h.a = h.h;
                h.wr(0xFFA2, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                return;
            }
            0x5DF7 => {
                h.set_hl(0x0100);
                h.a = h.l;
                h.wr(0xFFA3, h.a);
                h.a = h.h;
                h.wr(0xFFA4, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                return;
            }
            0x5E08 => {
                h.set_hl(0xFF00);
                h.a = h.l;
                h.wr(0xFFA3, h.a);
                h.a = h.h;
                h.wr(0xFFA4, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5D9C`: reads `$C850`, `$C88F`, `$C8EB`, `$C969`, `$FFAA`; writes `$FFA1`, `$FFA2`, `$FFA3`, `$FFA4`; calls `$01:$54EB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5d9c(h: &mut Home) {
    let mut pc: u16 = 0x5D9C;
    loop {
        match pc {
            0x5D9C => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5DA1;
            }
            0x5DA1 => {
                h.a = h.rd(0xC850);
                h.a = !h.a;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x5DA9;
            }
            0x5DA9 => {
                h.a = h.rd(0xC88F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5DAE;
            }
            0x5DAE => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x5DB4;
            }
            0x5DB4 => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5DB7;
            }
            0x5DB7 => {
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x5DBA;
            }
            0x5DBA => {
                b01_54eb(h);
                if !h.zero {
                    return;
                }
                pc = 0x5DBE;
            }
            0x5DBE => {
                h.a = h.rd(0xFFAA);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0F);
                if h.zero {
                    pc = 0x5DD5;
                    continue;
                }
                pc = 0x5DC8;
            }
            0x5DC8 => {
                h.cp(0x10);
                if h.zero {
                    pc = 0x5DE6;
                    continue;
                }
                pc = 0x5DCC;
            }
            0x5DCC => {
                h.cp(0x11);
                if h.zero {
                    pc = 0x5DF7;
                    continue;
                }
                pc = 0x5DD0;
            }
            0x5DD0 => {
                h.cp(0x12);
                if h.zero {
                    pc = 0x5E08;
                    continue;
                }
                pc = 0x5DD4;
            }
            0x5DD4 => {
                return;
            }
            0x5DD5 => {
                h.set_hl(0x0100);
                h.a = h.l;
                h.wr(0xFFA1, h.a);
                h.a = h.h;
                h.wr(0xFFA2, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                return;
            }
            0x5DE6 => {
                h.set_hl(0xFF00);
                h.a = h.l;
                h.wr(0xFFA1, h.a);
                h.a = h.h;
                h.wr(0xFFA2, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                return;
            }
            0x5DF7 => {
                h.set_hl(0x0100);
                h.a = h.l;
                h.wr(0xFFA3, h.a);
                h.a = h.h;
                h.wr(0xFFA4, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                return;
            }
            0x5E08 => {
                h.set_hl(0xFF00);
                h.a = h.l;
                h.wr(0xFFA3, h.a);
                h.a = h.h;
                h.wr(0xFFA4, h.a);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5E19`: reads `$C850`, `$C8EB`, `$C93E`, `$C968`, `$C969`, `$FFAA`; writes `$C89B`, `$C8A8`; calls home routines `$00:$1B2C`, `$00:$2518`, `$00:$25F1`; calls `$01:$54EB`, `$01:$5E8D`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5e19(h: &mut Home) {
    let mut pc: u16 = 0x5E19;
    loop {
        match pc {
            0x5E19 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5E23;
                    continue;
                }
                pc = 0x5E1F;
            }
            0x5E1F => {
                b01_54eb(h);
                if !h.zero {
                    return;
                }
                pc = 0x5E23;
            }
            0x5E23 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5E28;
            }
            0x5E28 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x5E2E;
            }
            0x5E2E => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5E31;
            }
            0x5E31 => {
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x5E34;
            }
            0x5E34 => {
                h.a = h.rd(0xC93E);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x5E3A;
            }
            0x5E3A => {
                h.a = h.rd(0xFFAA);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0E);
                if !h.zero {
                    pc = 0x5E7C;
                    continue;
                }
                pc = 0x5E44;
            }
            0x5E44 => {
                h.a = h.rd(0xC968);
                h.set_hl(0x5E7D);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5E7C;
                    continue;
                }
                pc = 0x5E54;
            }
            0x5E54 => {
                h.c = h.a;
                h.l = h.a;
                h.h = 0x00;
                h.a = 0x00;
                b01_5e8d(h);
                h.a = 0x01;
                b01_5e8d(h);
                h.a = 0x02;
                b01_5e8d(h);
                h.a = 0x6C;
                h.call_out(0x1B2C);
                h.a = 0x08;
                h.wr(0xC8A8, h.a);
                h.a = 0x2D;
                h.wr(0xC89B, h.a);
                dispatch_home("party_panel", h);
                dispatch_home("draw_panel", h);
                pc = 0x5E7C;
            }
            0x5E7C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5E8D`: reads `$CA8D`; calls home routines `$00:$2229`, `$00:$22BE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5e8d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5E8D;
    loop {
        match pc {
            0x5E8D => {
                h.b = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.b);
                if h.zero {
                    return;
                }
                pc = 0x5E93;
            }
            0x5E93 => {
                if h.carry {
                    return;
                }
                pc = 0x5E94;
            }
            0x5E94 => {
                h.a = h.b;
                st.push(h.bc());
                st.push(h.hl());
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    return;
                }
                pc = 0x5EA2;
            }
            0x5EA2 => {
                st.push(h.hl());
                h.a = h.b;
                dispatch_home("record_stat_floor", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5EA9`: reads `$CA8D`; writes `$C915`, `$C916`, `$C917`, `$C918`; calls home routines `$00:$1AE1`, `$00:$2518`, `$00:$25F1`; calls `$01:$484E`, `$01:$5F25`, `$01:$5F76`; hands off to `$1AE1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5ea9(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5EA9;
    loop {
        match pc {
            0x5EA9 => {
                h.c = 0x00;
                h.a = 0x00;
                b01_5f25(h);
                h.a = 0x01;
                b01_5f25(h);
                h.a = 0x02;
                b01_5f25(h);
                h.a = h.c;
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5EBD;
            }
            0x5EBD => {
                st.push(h.bc());
                h.c = 0x00;
                h.a = 0x00;
                b01_5f76(h);
                h.a = 0x01;
                b01_5f76(h);
                h.a = 0x02;
                b01_5f76(h);
                h.a = h.rd(0xCA8D);
                h.cp(h.c);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    pc = 0x5F01;
                    continue;
                }
                pc = 0x5ED6;
            }
            0x5ED6 => {
                b01_484e(h);
                dispatch_home("party_panel", h);
                dispatch_home("draw_panel", h);
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                h.a = 0x4F;
                h.call_out(0x1AE1);
                h.set_hl(0x021A);
                h.a = h.l;
                h.wr(0xC917, h.a);
                h.a = h.h;
                h.wr(0xC918, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                return;
            }
            0x5F01 => {
                h.a = 0x17;
                h.add(h.c);
                h.l = h.a;
                h.h = 0x02;
                h.a = h.l;
                h.wr(0xC917, h.a);
                h.a = h.h;
                h.wr(0xC918, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                b01_484e(h);
                dispatch_home("party_panel", h);
                dispatch_home("draw_panel", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5F25`: reads `$CA8D`; calls home routines `$00:$0C80`, `$00:$2229`, `$00:$224F`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5f25(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5F25;
    loop {
        match pc {
            0x5F25 => {
                h.b = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.b);
                if h.zero {
                    pc = 0x5F74;
                    continue;
                }
                pc = 0x5F2C;
            }
            0x5F2C => {
                if h.carry {
                    pc = 0x5F74;
                    continue;
                }
                pc = 0x5F2E;
            }
            0x5F2E => {
                h.a = h.b;
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    pc = 0x5F74;
                    continue;
                }
                pc = 0x5F3B;
            }
            0x5F3B => {
                h.a = h.b;
                st.push(h.bc());
                h.set_hl(0xCB11);
                dispatch_home("record_word", h);
                h.a = h.b;
                h.or(h.c);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    pc = 0x5F74;
                    continue;
                }
                pc = 0x5F48;
            }
            0x5F48 => {
                h.a = h.b;
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.c;
                st.push(h.bc());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.set_hl(0xC180);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                st.push(h.hl());
                h.set_hl(0xCAC2);
                h.a = h.b;
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x0C80);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.a = 0x01;
                let v = h.a;
                h.or(v);
                return;
            }
            0x5F74 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5F76`: reads `$CA8D`; calls home routines `$00:$2229`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5f76(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5F76;
    loop {
        match pc {
            0x5F76 => {
                h.b = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.b);
                if h.zero {
                    return;
                }
                pc = 0x5F7C;
            }
            0x5F7C => {
                if h.carry {
                    return;
                }
                pc = 0x5F7D;
            }
            0x5F7D => {
                h.a = h.b;
                st.push(h.bc());
                h.set_hl(0xCB0B);
                dispatch_home("monster_record", h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if h.zero {
                    return;
                }
                pc = 0x5F89;
            }
            0x5F89 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$5F8B`: reads `$C8EB`, `$C8EC`, `$C8EF`, `$C969`; calls `$01:$5FC1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5f8b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5F8B;
    loop {
        match pc {
            0x5F8B => {
                h.a = h.rd(0xC8EC);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5F90;
            }
            0x5F90 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x5F96;
            }
            0x5F96 => {
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    return;
                }
                pc = 0x5F99;
            }
            0x5F99 => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x5F9C;
            }
            0x5F9C => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5FA6;
                    continue;
                }
                pc = 0x5FA0;
            }
            0x5FA0 => {
                h.a = h.rd(0xC8EF);
                h.cp(0x0F);
                if h.zero {
                    return;
                }
                pc = 0x5FA6;
            }
            0x5FA6 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5FAB;
            }
            0x5FAB => {
                h.set_de(0xD793);
                pc = 0x5FAE;
            }
            0x5FAE => {
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5FB2;
            }
            0x5FB2 => {
                st.push(h.de());
                b01_5fc1(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x04);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                pc = 0x5FAE;
                continue;
            }
            _ => return,
        }
    }
}

/// `$01:$5FC1`: reads `$C8EB`; writes `$FFC7`, `$FFC8`, `$FFC9`, `$FFCA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_5fc1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5FC1;
    loop {
        match pc {
            0x5FC1 => {
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5FDE;
                    continue;
                }
                pc = 0x5FC5;
            }
            0x5FC5 => {
                h.and(0x78);
                if h.zero {
                    return;
                }
                pc = 0x5FC8;
            }
            0x5FC8 => {
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5FCC;
            }
            0x5FCC => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5FDD;
                    continue;
                }
                pc = 0x5FD3;
            }
            0x5FD3 => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x5FDD;
                    continue;
                }
                pc = 0x5FD7;
            }
            0x5FD7 => {
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(h.de(), h.a);
                h.and(0x01);
                if h.zero {
                    return;
                }
                pc = 0x5FDD;
            }
            0x5FDD => {
                h.set_de(h.de().wrapping_sub(1));
                pc = 0x5FDE;
            }
            0x5FDE => {
                h.a = h.rd(h.de());
                h.and(0x7F);
                h.c = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.b = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.c;
                h.cp(0x08);
                if !h.carry {
                    pc = 0x5FF6;
                    continue;
                }
                pc = 0x5FEB;
            }
            0x5FEB => {
                h.a = h.b;
                h.set_hl(0x60B7);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                pc = 0x5FF6;
            }
            0x5FF6 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0x6037);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xFFC9, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0x6077);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xFFCA, h.a);
                h.set_hl(0xFFC3);
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.c = h.a;
                h.and(0xF0);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.c = h.a;
                h.and(0xF0);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x00;
                h.wr(0xFFC8, h.a);
                h.set_hl(0x0400);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$60E7`: reads `$C850`, `$C88F`, `$C8A6`, `$C8A7`, `$C8EB`, `$C8EF`, `$C968`, `$C969` ...; writes `$C89B`; dispatches through `rst $00` jump tables of 64 entries; calls `$01:$61F9`, `$01:$6200`, `$01:$6204`, `$01:$621F`, `$01:$62B2`, `$01:$62B3`, `$01:$62B7`, `$01:$62B8` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_60e7(h: &mut Home) {
    let mut pc: u16 = 0x60E7;
    loop {
        match pc {
            0x60E7 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x60EC;
            }
            0x60EC => {
                h.a = h.rd(0xC88F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x60F1;
            }
            0x60F1 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x60F6;
            }
            0x60F6 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 5);
                if !h.zero {
                    return;
                }
                pc = 0x60FC;
            }
            0x60FC => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x60FF;
            }
            0x60FF => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x6102;
            }
            0x6102 => {
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x6105;
            }
            0x6105 => {
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    return;
                }
                pc = 0x6108;
            }
            0x6108 => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x610B;
            }
            0x610B => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x6115;
                    continue;
                }
                pc = 0x610F;
            }
            0x610F => {
                h.a = h.rd(0xC8EF);
                h.cp(0x0F);
                if h.zero {
                    return;
                }
                pc = 0x6115;
            }
            0x6115 => {
                h.a = h.rd(0xC968);
                h.set_hl(0x6119);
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
            0x6220 => {
                h.a = h.rd(0xD9CB);
                h.cp(0x02);
                if h.zero {
                    pc = 0x62B1;
                    continue;
                }
                pc = 0x6228;
            }
            0x6228 => {
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6260;
                    continue;
                }
                pc = 0x622B;
            }
            0x622B => {
                h.a = h.rd(0xC8A6);
                h.l = h.a;
                h.a = h.rd(0xC8A7);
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
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                h.a = h.l;
                h.and(0x07);
                h.set_hl(0x6258);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xC89B, h.a);
                return;
            }
            0x6260 => {
                h.a = h.rd(0xC8A6);
                h.l = h.a;
                h.a = h.rd(0xC8A7);
                h.h = h.a;
                h.c = h.l;
                h.b = h.h;
                let v = h.hl();
                h.add_hl(v);
                let v = h.bc();
                h.add_hl(v);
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
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                h.a = h.l;
                h.and(0x1F);
                h.set_hl(0x6291);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xC89B, h.a);
                return;
            }
            0x62B1 => {
                return;
            }
            0x61F9 => {
                b01_61f9(h);
                return;
            }
            0x6200 => {
                b01_6200(h);
                return;
            }
            0x6204 => {
                b01_6204(h);
                return;
            }
            0x621F => {
                b01_621f(h);
                return;
            }
            0x62B2 => {
                b01_62b2(h);
                return;
            }
            0x62B3 => {
                b01_62b3(h);
                return;
            }
            0x62B7 => {
                b01_62b7(h);
                return;
            }
            0x62B8 => {
                b01_62b8(h);
                return;
            }
            0x62B9 => {
                b01_62b9(h);
                return;
            }
            0x62CD => {
                b01_62cd(h);
                return;
            }
            0x62CE => {
                b01_62ce(h);
                return;
            }
            0x62E2 => {
                b01_62e2(h);
                return;
            }
            0x62E3 => {
                b01_62e3(h);
                return;
            }
            0x62E4 => {
                b01_62e4(h);
                return;
            }
            0x62E5 => {
                b01_62e5(h);
                return;
            }
            0x62F9 => {
                b01_62f9(h);
                return;
            }
            0x62FA => {
                b01_62fa(h);
                return;
            }
            0x630E => {
                b01_630e(h);
                return;
            }
            0x630F => {
                b01_630f(h);
                return;
            }
            0x6310 => {
                b01_6310(h);
                return;
            }
            0x6335 => {
                b01_6335(h);
                return;
            }
            0x6336 => {
                b01_6336(h);
                return;
            }
            0x633D => {
                b01_633d(h);
                return;
            }
            0x6362 => {
                b01_6362(h);
                return;
            }
            0x6376 => {
                b01_6376(h);
                return;
            }
            0x6377 => {
                b01_6377(h);
                return;
            }
            0x637E => {
                b01_637e(h);
                return;
            }
            0x639D => {
                b01_639d(h);
                return;
            }
            0x63B1 => {
                b01_63b1(h);
                return;
            }
            0x63B8 => {
                b01_63b8(h);
                return;
            }
            0x63B9 => {
                b01_63b9(h);
                return;
            }
            0x63BA => {
                b01_63ba(h);
                return;
            }
            0x63BB => {
                b01_63bb(h);
                return;
            }
            0x63BC => {
                b01_63bc(h);
                return;
            }
            0x63BD => {
                b01_63bd(h);
                return;
            }
            0x63BE => {
                b01_63be(h);
                return;
            }
            0x63D2 => {
                b01_63d2(h);
                return;
            }
            0x63D3 => {
                b01_63d3(h);
                return;
            }
            0x63D4 => {
                b01_63d4(h);
                return;
            }
            0x63D5 => {
                b01_63d5(h);
                return;
            }
            0x63D6 => {
                b01_63d6(h);
                return;
            }
            0x63DD => {
                b01_63dd(h);
                return;
            }
            0x63E4 => {
                b01_63e4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$61F9`: calls `$01:$65E0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_61f9(h: &mut Home) {
    h.set_hl(0x94D0);
    b01_65e0(h);
}

/// `$01:$6200`: calls `$01:$659F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6200(h: &mut Home) {
    b01_659f(h);
}

/// `$01:$6204`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6204(_h: &mut Home) {}

/// `$01:$621F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_621f(_h: &mut Home) {}

/// `$01:$62B2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62b2(_h: &mut Home) {}

/// `$01:$62B3`: calls `$01:$659F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62b3(h: &mut Home) {
    b01_659f(h);
}

/// `$01:$62B7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62b7(_h: &mut Home) {}

/// `$01:$62B8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62b8(_h: &mut Home) {}

/// `$01:$62B9`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62b9(h: &mut Home) {
    let mut pc: u16 = 0x62B9;
    loop {
        match pc {
            0x62B9 => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x62C1;
            }
            0x62C1 => {
                h.set_hl(0x9320);
                h.set_de(0x93D0);
                h.b = 0x20;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$62CD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62cd(_h: &mut Home) {}

/// `$01:$62CE`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62ce(h: &mut Home) {
    let mut pc: u16 = 0x62CE;
    loop {
        match pc {
            0x62CE => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x62D6;
            }
            0x62D6 => {
                h.set_hl(0x9240);
                h.set_de(0x92C0);
                h.b = 0x20;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$62E2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62e2(_h: &mut Home) {}

/// `$01:$62E3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62e3(_h: &mut Home) {}

/// `$01:$62E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62e4(_h: &mut Home) {}

/// `$01:$62E5`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62e5(h: &mut Home) {
    let mut pc: u16 = 0x62E5;
    loop {
        match pc {
            0x62E5 => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x62ED;
            }
            0x62ED => {
                h.set_hl(0x9320);
                h.set_de(0x9380);
                h.b = 0x20;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$62F9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62f9(_h: &mut Home) {}

/// `$01:$62FA`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_62fa(h: &mut Home) {
    let mut pc: u16 = 0x62FA;
    loop {
        match pc {
            0x62FA => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x6302;
            }
            0x6302 => {
                h.set_hl(0x9130);
                h.set_de(0x9190);
                h.b = 0x40;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$630E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_630e(_h: &mut Home) {}

/// `$01:$630F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_630f(_h: &mut Home) {}

/// `$01:$6310`: reads `$C8A6`; calls `$01:$65E0`, `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6310(h: &mut Home) {
    let mut pc: u16 = 0x6310;
    loop {
        match pc {
            0x6310 => {
                h.set_hl(0x9240);
                b01_65e0(h);
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x631E;
            }
            0x631E => {
                h.set_hl(0x9060);
                h.set_de(0x9200);
                h.b = 0x20;
                b01_6602(h);
                h.set_hl(0x9160);
                h.set_de(0x9220);
                h.b = 0x20;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6335`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6335(_h: &mut Home) {}

/// `$01:$6336`: calls `$01:$65E0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6336(h: &mut Home) {
    h.set_hl(0x9250);
    b01_65e0(h);
}

/// `$01:$633D`: reads `$C8A6`; calls `$01:$65E0`, `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_633d(h: &mut Home) {
    let mut pc: u16 = 0x633D;
    loop {
        match pc {
            0x633D => {
                h.set_hl(0x90A0);
                b01_65e0(h);
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x634B;
            }
            0x634B => {
                h.set_hl(0x9060);
                h.set_de(0x90C0);
                h.b = 0x20;
                b01_6602(h);
                h.set_hl(0x9160);
                h.set_de(0x90E0);
                h.b = 0x20;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6362`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6362(h: &mut Home) {
    let mut pc: u16 = 0x6362;
    loop {
        match pc {
            0x6362 => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x636A;
            }
            0x636A => {
                h.set_hl(0x9060);
                h.set_de(0x91A0);
                h.b = 0x40;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6376`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6376(_h: &mut Home) {}

/// `$01:$6377`: calls `$01:$65E0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6377(h: &mut Home) {
    h.set_hl(0x9180);
    b01_65e0(h);
}

/// `$01:$637E`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_637e(h: &mut Home) {
    let mut pc: u16 = 0x637E;
    loop {
        match pc {
            0x637E => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x6386;
            }
            0x6386 => {
                h.set_hl(0x9060);
                h.set_de(0x9200);
                h.b = 0x20;
                b01_6602(h);
                h.set_hl(0x9160);
                h.set_de(0x9220);
                h.b = 0x20;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$639D`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_639d(h: &mut Home) {
    let mut pc: u16 = 0x639D;
    loop {
        match pc {
            0x639D => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x63A5;
            }
            0x63A5 => {
                h.set_hl(0x94E0);
                h.set_de(0x94F0);
                h.b = 0x10;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$63B1`: calls `$01:$65E0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63b1(h: &mut Home) {
    h.set_hl(0x91E0);
    b01_65e0(h);
}

/// `$01:$63B8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63b8(_h: &mut Home) {}

/// `$01:$63B9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63b9(_h: &mut Home) {}

/// `$01:$63BA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63ba(_h: &mut Home) {}

/// `$01:$63BB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63bb(_h: &mut Home) {}

/// `$01:$63BC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63bc(_h: &mut Home) {}

/// `$01:$63BD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63bd(_h: &mut Home) {}

/// `$01:$63BE`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63be(h: &mut Home) {
    let mut pc: u16 = 0x63BE;
    loop {
        match pc {
            0x63BE => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x63C6;
            }
            0x63C6 => {
                h.set_hl(0x9230);
                h.set_de(0x9240);
                h.b = 0x10;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$63D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63d2(_h: &mut Home) {}

/// `$01:$63D3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63d3(_h: &mut Home) {}

/// `$01:$63D4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63d4(_h: &mut Home) {}

/// `$01:$63D5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63d5(_h: &mut Home) {}

/// `$01:$63D6`: calls `$01:$65E0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63d6(h: &mut Home) {
    h.set_hl(0x9560);
    b01_65e0(h);
}

/// `$01:$63DD`: calls `$01:$65E0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63dd(h: &mut Home) {
    h.set_hl(0x90A0);
    b01_65e0(h);
}

/// `$01:$63E4`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63e4(h: &mut Home) {
    let mut pc: u16 = 0x63E4;
    loop {
        match pc {
            0x63E4 => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x63EC;
            }
            0x63EC => {
                h.set_hl(0x9380);
                h.set_de(0x93C0);
                h.b = 0x40;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$63F8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63f8(_h: &mut Home) {}

/// `$01:$63F9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63f9(_h: &mut Home) {}

/// `$01:$63FA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63fa(_h: &mut Home) {}

/// `$01:$63FB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63fb(_h: &mut Home) {}

/// `$01:$63FC`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_63fc(h: &mut Home) {
    let mut pc: u16 = 0x63FC;
    loop {
        match pc {
            0x63FC => {
                h.a = h.rd(0xC8A6);
                h.and(0x3F);
                h.cp(0x03);
                h.set_hl(0x90E0);
                h.set_de(0x90F0);
                h.b = 0x10;
                if h.zero {
                    b01_6602(h);
                }
                h.a = h.rd(0xC8A6);
                h.and(0x3F);
                h.cp(0x23);
                if !h.zero {
                    return;
                }
                pc = 0x6416;
            }
            0x6416 => {
                h.set_hl(0x91E0);
                h.set_de(0x91F0);
                h.b = 0x10;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6422`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6422(_h: &mut Home) {}

/// `$01:$6423`: calls `$01:$65E0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6423(h: &mut Home) {
    h.set_hl(0x9460);
    b01_65e0(h);
}

/// `$01:$642A`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_642a(h: &mut Home) {
    let mut pc: u16 = 0x642A;
    loop {
        match pc {
            0x642A => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x6432;
            }
            0x6432 => {
                h.set_hl(0x94C0);
                h.set_de(0x95A0);
                h.b = 0x10;
                b01_6602(h);
                h.set_hl(0x94E0);
                h.set_de(0x95B0);
                h.b = 0x10;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6449`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6449(h: &mut Home) {
    let mut pc: u16 = 0x6449;
    loop {
        match pc {
            0x6449 => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x6451;
            }
            0x6451 => {
                h.set_hl(0x9190);
                h.set_de(0x91A0);
                h.b = 0x10;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$645D`: reads `$C8A6`; calls `$01:$65E0`, `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_645d(h: &mut Home) {
    let mut pc: u16 = 0x645D;
    loop {
        match pc {
            0x645D => {
                h.set_hl(0x9310);
                b01_65e0(h);
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x646B;
            }
            0x646B => {
                h.set_hl(0x92A0);
                h.set_de(0x92C0);
                h.b = 0x20;
                b01_6602(h);
                h.set_hl(0x93A0);
                h.set_de(0x93C0);
                h.b = 0x20;
                b01_6602(h);
                h.set_hl(0x9400);
                h.set_de(0x9420);
                h.b = 0x20;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$648D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_648d(_h: &mut Home) {}

/// `$01:$64B4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_64b4(_h: &mut Home) {}

/// `$01:$64DA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_64da(_h: &mut Home) {}

/// `$01:$64DB`: reads `$C8A6`; calls `$01:$6602`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_64db(h: &mut Home) {
    let mut pc: u16 = 0x64DB;
    loop {
        match pc {
            0x64DB => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x64E3;
            }
            0x64E3 => {
                h.set_hl(0x95C0);
                h.set_de(0x95E0);
                h.b = 0x20;
                b01_6602(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$64EF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_64ef(_h: &mut Home) {}

/// `$01:$64F0`: reads `$C8A6`, `$C8A7`; calls home routines `$00:$1E0D`; calls `$01:$6602`; hands off to `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_64f0(h: &mut Home) {
    let mut pc: u16 = 0x64F0;
    loop {
        match pc {
            0x64F0 => {
                h.a = h.rd(0xC8A6);
                h.l = h.a;
                h.a = h.rd(0xC8A7);
                h.h = h.a;
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = 0x20;
                h.call_out(0x1E0D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x651E;
                    continue;
                }
                pc = 0x6508;
            }
            0x6508 => {
                h.set_hl(0x91B0);
                h.set_de(0x90D0);
                h.b = 0x10;
                b01_6602(h);
                h.set_hl(0x91C0);
                h.set_de(0x91D0);
                h.b = 0x10;
                b01_6602(h);
                pc = 0x651E;
            }
            0x651E => {
                h.a = h.rd(0xC8A6);
                h.l = h.a;
                h.a = h.rd(0xC8A7);
                h.h = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = 0x19;
                h.call_out(0x1E0D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6541;
                    continue;
                }
                pc = 0x6536;
            }
            0x6536 => {
                h.set_hl(0x9200);
                h.set_de(0x9220);
                h.b = 0x20;
                b01_6602(h);
                pc = 0x6541;
            }
            0x6541 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6542`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6542(_h: &mut Home) {}

/// `$01:$6543`: reads `$C8A6`; calls home routines `$00:$1DFB`; calls `$01:$6602`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6543(h: &mut Home) {
    let mut pc: u16 = 0x6543;
    loop {
        match pc {
            0x6543 => {
                h.a = h.rd(0xC8A6);
                h.and(0x07);
                if !h.zero {
                    return;
                }
                pc = 0x6549;
            }
            0x6549 => {
                h.a = h.rd(0xC8A6);
                h.b = h.a;
                h.a = 0x38;
                h.call_out(0x1DFB);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6560;
                    continue;
                }
                pc = 0x6555;
            }
            0x6555 => {
                h.set_hl(0x93C0);
                h.set_de(0x9440);
                h.b = 0x20;
                b01_6602(h);
                pc = 0x6560;
            }
            0x6560 => {
                h.a = h.rd(0xC8A6);
                h.add(0x08);
                h.b = h.a;
                h.a = 0x20;
                h.call_out(0x1DFB);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6584;
                    continue;
                }
                pc = 0x656E;
            }
            0x656E => {
                h.set_hl(0x93E0);
                h.set_de(0x9460);
                h.b = 0x20;
                b01_6602(h);
                h.set_hl(0x9520);
                h.set_de(0x94A0);
                h.b = 0x20;
                b01_6602(h);
                pc = 0x6584;
            }
            0x6584 => {
                h.a = h.rd(0xC8A6);
                h.add(0x10);
                h.b = h.a;
                h.a = 0x18;
                h.call_out(0x1DFB);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x659D;
                    continue;
                }
                pc = 0x6592;
            }
            0x6592 => {
                h.set_hl(0x9500);
                h.set_de(0x9480);
                h.b = 0x20;
                b01_6602(h);
                pc = 0x659D;
            }
            0x659D => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$659E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_659e(_h: &mut Home) {}

/// `$01:$659F` (also entered at `$01:$65BC`, `$01:$65D4`): reads `$C8A6`, `$C8A7`; calls `$01:$65BC`, `$01:$65D4`, `$01:$6636`, `$01:$668F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_659f(h: &mut Home) {
    let mut pc: u16 = 0x659F;
    loop {
        match pc {
            0x659F => {
                h.a = h.rd(0xC8A6);
                h.and(0x1F);
                h.cp(0x05);
                if h.zero {
                    pc = 0x65A9;
                    continue;
                }
                pc = 0x65A8;
            }
            0x65A8 => {
                return;
            }
            0x65A9 => {
                h.a = h.rd(0xC8A7);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x65C8;
                    continue;
                }
                pc = 0x65B0;
            }
            0x65B0 => {
                h.set_hl(0x9400);
                b01_65d4(h);
                b01_65bc(h);
                b01_65d4(h);
                b01_668f(h);
                b01_668f(h);
                b01_668f(h);
                b01_668f(h);
                return;
            }
            0x65C8 => {
                h.set_hl(0x9400);
                b01_65bc(h);
                b01_65d4(h);
                b01_65bc(h);
                b01_6636(h);
                b01_6636(h);
                b01_6636(h);
                b01_6636(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$65BC`: calls `$01:$668F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_65bc(h: &mut Home) {
    b01_668f(h);
    b01_668f(h);
    b01_668f(h);
    b01_668f(h);
}

/// `$01:$65D4`: calls `$01:$6636`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_65d4(h: &mut Home) {
    b01_6636(h);
    b01_6636(h);
    b01_6636(h);
    b01_6636(h);
}

/// `$01:$65E0`: reads `$C8A6`; calls `$01:$6636`, `$01:$668F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_65e0(h: &mut Home) {
    let mut pc: u16 = 0x65E0;
    loop {
        match pc {
            0x65E0 => {
                h.a = h.rd(0xC8A6);
                h.and(0x7F);
                h.cp(0x07);
                if h.zero {
                    pc = 0x65F6;
                    continue;
                }
                pc = 0x65E9;
            }
            0x65E9 => {
                h.cp(0x27);
                if h.zero {
                    pc = 0x65F6;
                    continue;
                }
                pc = 0x65ED;
            }
            0x65ED => {
                h.cp(0x47);
                if h.zero {
                    pc = 0x65F6;
                    continue;
                }
                pc = 0x65F1;
            }
            0x65F1 => {
                h.cp(0x67);
                if h.zero {
                    pc = 0x65FC;
                    continue;
                }
                pc = 0x65F5;
            }
            0x65F5 => {
                return;
            }
            0x65F6 => {
                b01_6636(h);
                b01_6636(h);
                return;
            }
            0x65FC => {
                b01_668f(h);
                b01_668f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6602`: calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6602(h: &mut Home) {
    let mut pc: u16 = 0x6602;
    loop {
        match pc {
            0x6602 => {
                h.call_out(0x1AA6);
                h.c = h.rd(h.hl());
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6602;
                    continue;
                }
                pc = 0x6610;
            }
            0x6610 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6611`: reads `$C850`, `$C88F`, `$C968`, `$C969`, `$D8D7`, `$D951`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6611(h: &mut Home) {
    let mut pc: u16 = 0x6611;
    loop {
        match pc {
            0x6611 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6616;
            }
            0x6616 => {
                h.a = h.rd(0xC88F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x661B;
            }
            0x661B => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6620;
            }
            0x6620 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6625;
            }
            0x6625 => {
                h.a = h.rd(0xC968);
                h.cp(0x08);
                if !h.zero {
                    return;
                }
                pc = 0x662B;
            }
            0x662B => {
                h.a = h.rd(0xD951);
                h.cp(0x07);
                if !h.zero {
                    return;
                }
                pc = 0x6631;
            }
            0x6631 => {
                h.set_hl(0x0203);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$6636`: calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_6636(h: &mut Home) {
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rrc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$01:$668F`: calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_668f(h: &mut Home) {
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
    h.call_out(0x1AA6);
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    let v = h.l;
    let v = h.inc8(v);
    h.l = v;
    let v = h.rd(h.hl());
    let v = h.rlc(v);
    h.wr(h.hl(), v);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$01:$67F8`: reads `$CAB5`, `$CAB6`, `$CAB7`, `$CAB8`; writes `$CAB5`, `$CAB6`, `$CAB7`, `$CAB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_67f8(h: &mut Home) {
    let mut pc: u16 = 0x67F8;
    loop {
        match pc {
            0x67F8 => {
                h.a = h.rd(0xCAB5);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xCAB5, h.a);
                h.cp(0x3C);
                if !h.zero {
                    return;
                }
                pc = 0x6802;
            }
            0x6802 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xCAB5, h.a);
                h.a = h.rd(0xCAB6);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xCAB6, h.a);
                h.cp(0x3C);
                if !h.zero {
                    return;
                }
                pc = 0x6810;
            }
            0x6810 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xCAB6, h.a);
                h.a = h.rd(0xCAB7);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xCAB7, h.a);
                h.cp(0x3C);
                if !h.zero {
                    return;
                }
                pc = 0x681E;
            }
            0x681E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xCAB7, h.a);
                h.a = h.rd(0xCAB8);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xCAB8, h.a);
                h.cp(0x64);
                if !h.zero {
                    return;
                }
                pc = 0x682C;
            }
            0x682C => {
                h.a = 0x63;
                h.wr(0xCAB8, h.a);
                h.a = 0x3B;
                h.wr(0xCAB7, h.a);
                h.wr(0xCAB6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xCAB5, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$01:$696C`: reads `$CA38`; calls home routines `$00:$1DE6`; hands off to `$1DE6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_696c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    st.push(h.bc());
    h.a = h.rd(0xCA38);
    h.set_bc(0x001A);
    h.call_out(0x1DE6);
    h.a = h.l;
    h.add(0xC2);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x6A);
    h.h = h.a;
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
}

/// `$01:$69C8`: reads `$CA38`; writes `$C93D`; calls home routines `$00:$1DE6`; calls `$01:$69E1`; hands off to `$1DE6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_69c8(h: &mut Home) {
    b01_69e1(h);
    h.a = h.rd(0xCA38);
    h.set_bc(0x001A);
    h.call_out(0x1DE6);
    h.a = h.l;
    h.add(0xC7);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x6A);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xC93D, h.a);
}

/// `$01:$69E1`: reads `$C935`, `$C939`; writes `$C8A9`, `$CA38`; calls home routines `$00:$1DE6`; hands off to `$1DE6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b01_69e1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x69E1;
    loop {
        match pc {
            0x69E1 => {
                h.a = h.rd(0xC935);
                h.set_hl(0x6A22);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xC935);
                let v = h.a;
                h.add(v);
                h.set_hl(0x6A42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.c = 0xFF;
                pc = 0x6A01;
            }
            0x6A01 => {
                h.a = h.rd(0xC939);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.rd(h.hl());
                h.cp(v);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.set_hl(h.hl().wrapping_add(1));
                if !h.carry {
                    pc = 0x6A01;
                    continue;
                }
                pc = 0x6A0A;
            }
            0x6A0A => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.add(h.c);
                h.wr(0xCA38, h.a);
                h.set_bc(0x001A);
                h.call_out(0x1DE6);
                h.a = h.l;
                h.add(0xAE);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x6A);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xC8A9, h.a);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b01_4074" => b01_4074(h),
        "b01_421c" => b01_421c(h),
        "b01_42e4" => b01_42e4(h),
        "b01_431a" => b01_431a(h),
        "b01_432d" => b01_432d(h),
        "b01_43e3" => b01_43e3(h),
        "b01_4429" => b01_4429(h),
        "b01_4686" => b01_4686(h),
        "b01_46a5" => b01_46a5(h),
        "b01_46be" => b01_46be(h),
        "b01_46f6" => b01_46f6(h),
        "b01_480d" => b01_480d(h),
        "b01_4819" => b01_4819(h),
        "b01_4837" => b01_4837(h),
        "b01_4845" => b01_4845(h),
        "b01_484e" => b01_484e(h),
        "b01_4869" => b01_4869(h),
        "b01_4942" => b01_4942(h),
        "b01_4986" => b01_4986(h),
        "b01_4c10" => b01_4c10(h),
        "b01_4c89" => b01_4c89(h),
        "b01_4c95" => b01_4c95(h),
        "b01_4d02" => b01_4d02(h),
        "b01_4da8" => b01_4da8(h),
        "b01_4db8" => b01_4db8(h),
        "b01_4dd3" => b01_4dd3(h),
        "b01_4dda" => b01_4dda(h),
        "b01_4eaa" => b01_4eaa(h),
        "b01_4efa" => b01_4efa(h),
        "b01_4f70" => b01_4f70(h),
        "b01_5254" => b01_5254(h),
        "b01_5277" => b01_5277(h),
        "b01_5287" => b01_5287(h),
        "b01_53cf" => b01_53cf(h),
        "b01_5440" => b01_5440(h),
        "b01_546d" => b01_546d(h),
        "b01_5487" => b01_5487(h),
        "b01_54ac" => b01_54ac(h),
        "b01_54c6" => b01_54c6(h),
        "b01_54eb" => b01_54eb(h),
        "b01_5510" => b01_5510(h),
        "b01_558c" => b01_558c(h),
        "b01_55b1" => b01_55b1(h),
        "b01_55d7" => b01_55d7(h),
        "b01_5629" => b01_5629(h),
        "b01_565e" => b01_565e(h),
        "b01_572b" => b01_572b(h),
        "b01_576f" => b01_576f(h),
        "b01_5798" => b01_5798(h),
        "b01_5935" => b01_5935(h),
        "b01_594a" => b01_594a(h),
        "b01_59c4" => b01_59c4(h),
        "b01_59fe" => b01_59fe(h),
        "b01_5a29" => b01_5a29(h),
        "b01_5a4d" => b01_5a4d(h),
        "b01_5a66" => b01_5a66(h),
        "b01_5c65" => b01_5c65(h),
        "b01_5cd3" => b01_5cd3(h),
        "b01_5d33" => b01_5d33(h),
        "b01_5d6d" => b01_5d6d(h),
        "b01_5d9c" => b01_5d9c(h),
        "b01_5e19" => b01_5e19(h),
        "b01_5e8d" => b01_5e8d(h),
        "b01_5ea9" => b01_5ea9(h),
        "b01_5f25" => b01_5f25(h),
        "b01_5f76" => b01_5f76(h),
        "b01_5f8b" => b01_5f8b(h),
        "b01_5fc1" => b01_5fc1(h),
        "b01_60e7" => b01_60e7(h),
        "b01_61f9" => b01_61f9(h),
        "b01_6200" => b01_6200(h),
        "b01_6204" => b01_6204(h),
        "b01_621f" => b01_621f(h),
        "b01_62b2" => b01_62b2(h),
        "b01_62b3" => b01_62b3(h),
        "b01_62b7" => b01_62b7(h),
        "b01_62b8" => b01_62b8(h),
        "b01_62b9" => b01_62b9(h),
        "b01_62cd" => b01_62cd(h),
        "b01_62ce" => b01_62ce(h),
        "b01_62e2" => b01_62e2(h),
        "b01_62e3" => b01_62e3(h),
        "b01_62e4" => b01_62e4(h),
        "b01_62e5" => b01_62e5(h),
        "b01_62f9" => b01_62f9(h),
        "b01_62fa" => b01_62fa(h),
        "b01_630e" => b01_630e(h),
        "b01_630f" => b01_630f(h),
        "b01_6310" => b01_6310(h),
        "b01_6335" => b01_6335(h),
        "b01_6336" => b01_6336(h),
        "b01_633d" => b01_633d(h),
        "b01_6362" => b01_6362(h),
        "b01_6376" => b01_6376(h),
        "b01_6377" => b01_6377(h),
        "b01_637e" => b01_637e(h),
        "b01_639d" => b01_639d(h),
        "b01_63b1" => b01_63b1(h),
        "b01_63b8" => b01_63b8(h),
        "b01_63b9" => b01_63b9(h),
        "b01_63ba" => b01_63ba(h),
        "b01_63bb" => b01_63bb(h),
        "b01_63bc" => b01_63bc(h),
        "b01_63bd" => b01_63bd(h),
        "b01_63be" => b01_63be(h),
        "b01_63d2" => b01_63d2(h),
        "b01_63d3" => b01_63d3(h),
        "b01_63d4" => b01_63d4(h),
        "b01_63d5" => b01_63d5(h),
        "b01_63d6" => b01_63d6(h),
        "b01_63dd" => b01_63dd(h),
        "b01_63e4" => b01_63e4(h),
        "b01_63f8" => b01_63f8(h),
        "b01_63f9" => b01_63f9(h),
        "b01_63fa" => b01_63fa(h),
        "b01_63fb" => b01_63fb(h),
        "b01_63fc" => b01_63fc(h),
        "b01_6422" => b01_6422(h),
        "b01_6423" => b01_6423(h),
        "b01_642a" => b01_642a(h),
        "b01_6449" => b01_6449(h),
        "b01_645d" => b01_645d(h),
        "b01_648d" => b01_648d(h),
        "b01_64b4" => b01_64b4(h),
        "b01_64da" => b01_64da(h),
        "b01_64db" => b01_64db(h),
        "b01_64ef" => b01_64ef(h),
        "b01_64f0" => b01_64f0(h),
        "b01_6542" => b01_6542(h),
        "b01_6543" => b01_6543(h),
        "b01_659e" => b01_659e(h),
        "b01_659f" => b01_659f(h),
        "b01_65bc" => b01_65bc(h),
        "b01_65d4" => b01_65d4(h),
        "b01_65e0" => b01_65e0(h),
        "b01_6602" => b01_6602(h),
        "b01_6611" => b01_6611(h),
        "b01_6636" => b01_6636(h),
        "b01_668f" => b01_668f(h),
        "b01_67f8" => b01_67f8(h),
        "b01_696c" => b01_696c(h),
        "b01_69c8" => b01_69c8(h),
        "b01_69e1" => b01_69e1(h),
        _ => return false,
    }
    true
}
