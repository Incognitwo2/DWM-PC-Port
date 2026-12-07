//! Bank `$53` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank53.py` runs each routine against the ROM bytes.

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

/// `$53:$43C5` (also entered at `$53:$43C9`): reads `$C86C`, `$DB50`; writes `$DB4D`; calls home routines `$00:$0C80`, `$00:$2229`; calls `$53:$43C9`, `$53:$4416`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_43c5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43C5;
    loop {
        match pc {
            0x43C5 => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x43E3;
                    continue;
                }
                pc = 0x43C9;
            }
            0x43C9 => {
                st.push(h.hl());
                h.set_hl(0xCAC2);
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.call_out(0x0C80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x43D8;
            }
            0x43D8 => {
                h.a = h.rd(h.hl());
                h.cp(0xF0);
                if h.zero {
                    return;
                }
                pc = 0x43DC;
            }
            0x43DC => {
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x43D8;
                continue;
            }
            0x43DF => {
                h.a = h.b;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                b53_43c9(h);
                return;
            }
            0x43E3 => {
                st.push(h.bc());
                h.b = h.a;
                h.and(0x03);
                h.cp(0x03);
                h.a = h.b;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if h.zero {
                    pc = 0x440C;
                    continue;
                }
                pc = 0x43ED;
            }
            0x43ED => {
                st.push(h.bc());
                h.b = h.a;
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x43DF;
                    continue;
                }
                pc = 0x43F5;
            }
            0x43F5 => {
                st.push(h.hl());
                h.a = h.b;
                h.and(0x03);
                h.set_hl(0xC1CA);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4409;
                    continue;
                }
                pc = 0x4408;
            }
            0x4408 => {
                h.a = h.b;
                pc = 0x4409;
            }
            0x4409 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    pc = 0x4434;
                    continue;
                }
                pc = 0x440C;
            }
            0x440C => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b53_4416(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0x5104);
                h.call_out(0x0010);
                return;
            }
            0x4434 => {
                b53_43c9(h);
                h.a = 0x2F;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x46;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x48;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x42;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0xF0);
                st.push(h.hl());
                h.set_hl(0xC1CA);
                h.a = h.rd(0xDB50);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x4460;
                    continue;
                }
                pc = 0x4452;
            }
            0x4452 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x446A;
                    continue;
                }
                pc = 0x4456;
            }
            0x4456 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4486;
                    continue;
                }
                pc = 0x445A;
            }
            0x445A => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4486;
                    continue;
                }
                pc = 0x445E;
            }
            0x445E => {
                pc = 0x4495;
                continue;
            }
            0x4460 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x448B;
                    continue;
                }
                pc = 0x4464;
            }
            0x4464 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4486;
                    continue;
                }
                pc = 0x4468;
            }
            0x4468 => {
                pc = 0x4495;
                continue;
            }
            0x446A => {
                h.d = 0x00;
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x4474;
                    continue;
                }
                pc = 0x4473;
            }
            0x4473 => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                pc = 0x4474;
            }
            0x4474 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x4479;
                    continue;
                }
                pc = 0x4478;
            }
            0x4478 => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                pc = 0x4479;
            }
            0x4479 => {
                h.a = h.d;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4495;
                    continue;
                }
                pc = 0x447D;
            }
            0x447D => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x448B;
                    continue;
                }
                pc = 0x4481;
            }
            0x4481 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = 0x03;
                pc = 0x448E;
                continue;
            }
            0x4486 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = 0x01;
                pc = 0x448E;
                continue;
            }
            0x448B => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = 0x02;
                pc = 0x448E;
            }
            0x448E => {
                h.wr(0xDB4D, h.a);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0xF0);
                return;
            }
            0x4495 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.a;
                h.xor(v);
                h.wr(0xDB4D, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$43C9`: calls home routines `$00:$0C80`, `$00:$2229`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_43c9(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43C9;
    loop {
        match pc {
            0x43C9 => {
                st.push(h.hl());
                h.set_hl(0xCAC2);
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.call_out(0x0C80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x43D8;
            }
            0x43D8 => {
                h.a = h.rd(h.hl());
                h.cp(0xF0);
                if h.zero {
                    return;
                }
                pc = 0x43DC;
            }
            0x43DC => {
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x43D8;
                continue;
            }
            _ => return,
        }
    }
}

/// `$53:$4416`: writes `$DB5E`, `$DB5F`, `$DB60`; calls home routines `$00:$097A`; hands off to `$097A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4416(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.wr(0xDB60, h.a);
    st.push(h.hl());
    h.set_hl(0xDC3C);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.l = h.a;
    h.h = 0x05;
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    h.a = h.e;
    h.wr(0xDB5E, h.a);
    h.a = h.d;
    h.wr(0xDB5F, h.a);
    h.call_out(0x097A);
}

/// `$53:$44A0`: reads `$DB89`; writes `$DB4E`, `$DB4F`, `$DB50`; calls `$53:$43C5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_44a0(h: &mut Home) {
    h.set_hl(0xC180);
    h.a = h.l;
    h.wr(0xDB4E, h.a);
    h.a = h.h;
    h.wr(0xDB4F, h.a);
    h.a = h.rd(0xDB89);
    h.wr(0xDB50, h.a);
    b53_43c5(h);
}

/// `$53:$44B5`: reads `$DB88`; writes `$DB4E`, `$DB4F`, `$DB50`; calls `$53:$43C5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_44b5(h: &mut Home) {
    h.set_hl(0xC180);
    h.a = h.l;
    h.wr(0xDB4E, h.a);
    h.a = h.h;
    h.wr(0xDB4F, h.a);
    h.a = h.rd(0xDB88);
    h.wr(0xDB50, h.a);
    b53_43c5(h);
}

/// `$53:$44CA` (also entered at `$53:$4657`, `$53:$4799`): reads `$C86C`, `$C88B`, `$C899`, `$D9ED`, `$D9EE`, `$D9EF`, `$DB4C`, `$DB61` ...; writes `$C1D5`, `$C822`, `$C823`, `$D9EC`, `$D9ED`, `$D9EE`, `$D9EF`, `$D9F0` ...; dispatches through `rst $00` jump tables of 9 entries; calls home routines `$00:$2F45`, `$00:$2F6C`, `$00:$2FA5`, `$00:$2FEF`; calls `$53:$44B5`, `$53:$4799`, `$53:$490A`, `$53:$493D`, `$53:$4963`, `$53:$49DC`, `$53:$49E8`, `$53:$4A04` ...; hands off to `$2F45`, `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_44ca(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x44CA;
    loop {
        match pc {
            0x44CA => {
                h.a = h.rd(0xD9EE);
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
            0x44E0 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD72, h.a);
                h.a = h.rd(0xD9ED);
                h.cp(0x12);
                if !h.zero {
                    pc = 0x4500;
                    continue;
                }
                pc = 0x44EB;
            }
            0x44EB => {
                h.wr(0xDD72, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD13);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x02);
                pc = 0x4500;
            }
            0x4500 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD69, h.a);
                h.wr(0xD9EF, h.a);
                h.wr(0xD9F0, h.a);
                h.wr(0xDD6D, h.a);
                h.wr(0xDD6E, h.a);
                h.wr(0xDD62, h.a);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x451E;
                    continue;
                }
                pc = 0x4519;
            }
            0x4519 => {
                h.a = 0x00;
                h.wr(0xC1D5, h.a);
                pc = 0x451E;
            }
            0x451E => {
                h.a = 0x01;
                h.wr(0xDA82, h.a);
                h.a = 0xFF;
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x454F;
                    continue;
                }
                pc = 0x452E;
            }
            0x452E => {
                h.a = h.rd(0xDB82);
                h.cp(0x09);
                if h.zero {
                    pc = 0x4640;
                    continue;
                }
                pc = 0x4536;
            }
            0x4536 => {
                h.set_hl(0xDB79);
                b53_4be3(h);
                h.cp(0x10);
                if !h.zero {
                    pc = 0x4546;
                    continue;
                }
                pc = 0x4540;
            }
            0x4540 => {
                h.a = 0x09;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x4546 => {
                h.wr(0xDB88, h.a);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x463B;
                    continue;
                }
                pc = 0x454F;
            }
            0x454F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD13);
                b53_4be3(h);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x463B;
                    continue;
                }
                pc = 0x455D;
            }
            0x455D => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0xC0);
                if h.zero {
                    pc = 0x4570;
                    continue;
                }
                pc = 0x456B;
            }
            0x456B => {
                h.a = 0x11;
                pc = 0x462C;
                continue;
            }
            0x4570 => {
                h.a = h.l;
                h.sub(0x05);
                h.l = h.a;
                h.wr(0xDB61, h.a);
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.wr(0xDB62, h.a);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4587;
                    continue;
                }
                pc = 0x4582;
            }
            0x4582 => {
                h.a = 0x13;
                pc = 0x462C;
                continue;
            }
            0x4587 => {
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4591;
                    continue;
                }
                pc = 0x458B;
            }
            0x458B => {
                b53_4aeb(h);
                pc = 0x462C;
                continue;
            }
            0x4591 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x45CA;
                    continue;
                }
                pc = 0x4598;
            }
            0x4598 => {
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x45A1;
                    continue;
                }
                pc = 0x459C;
            }
            0x459C => {
                h.a = 0x16;
                pc = 0x462C;
                continue;
            }
            0x45A1 => {
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x45AA;
                    continue;
                }
                pc = 0x45A5;
            }
            0x45A5 => {
                h.a = 0x12;
                pc = 0x462C;
                continue;
            }
            0x45AA => {
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x45B2;
                    continue;
                }
                pc = 0x45AE;
            }
            0x45AE => {
                h.a = 0x14;
                pc = 0x462C;
                continue;
            }
            0x45B2 => {
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x45BA;
                    continue;
                }
                pc = 0x45B6;
            }
            0x45B6 => {
                h.a = 0x15;
                pc = 0x462C;
                continue;
            }
            0x45BA => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x45C2;
                    continue;
                }
                pc = 0x45BE;
            }
            0x45BE => {
                h.a = 0x17;
                pc = 0x462C;
                continue;
            }
            0x45C2 => {
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x45CA;
                    continue;
                }
                pc = 0x45C6;
            }
            0x45C6 => {
                h.a = 0x18;
                pc = 0x462C;
                continue;
            }
            0x45CA => {
                b53_4e33(h);
                h.a = h.rd(0xDB61);
                h.l = h.a;
                h.a = h.rd(0xDB62);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if h.zero {
                    pc = 0x45F9;
                    continue;
                }
                pc = 0x45D9;
            }
            0x45D9 => {
                h.a = h.rd(0xC899);
                h.cp(0x40);
                if !h.carry {
                    pc = 0x45F9;
                    continue;
                }
                pc = 0x45E0;
            }
            0x45E0 => {
                b53_4c50(h);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBA3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x45F3;
            }
            0x45F3 => {
                h.a = 0x05;
                h.wr(0xD9EE, h.a);
                return;
            }
            0x45F9 => {
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x4621;
                    continue;
                }
                pc = 0x45FD;
            }
            0x45FD => {
                b53_44b5(h);
                h.a = 0x10;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x11;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                return;
            }
            0x4621 => {
                b53_4e63(h);
                if h.carry {
                    pc = 0x464C;
                    continue;
                }
                pc = 0x4626;
            }
            0x4626 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x467C;
                continue;
            }
            0x462C => {
                h.wr(0xDB4C, h.a);
                h.set_hl(0x5007);
                h.call_out(0x0010);
                b53_4b39(h);
                h.a = 0x07;
                h.wr(0xD9EE, h.a);
                pc = 0x463B;
            }
            0x463B => {
                h.set_hl(0xDB82);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4640 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9ED, h.a);
                h.wr(0xD9EE, h.a);
                h.set_hl(0xD9EC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x464C => {
                b53_49dc(h);
                if !h.zero {
                    pc = 0x4657;
                    continue;
                }
                pc = 0x4651;
            }
            0x4651 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x467C;
                continue;
            }
            0x4657 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCEC);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x3A);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                b53_4799(h);
                h.a = 0x01;
                h.wr(0xC1D5, h.a);
                pc = 0x467C;
            }
            0x467C => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCEC);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB8A, h.a);
                h.set_hl(0x5402);
                h.call_out(0x0010);
                return;
            }
            0x4692 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xD9EF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x46A8;
                    continue;
                }
                pc = 0x469C;
            }
            0x469C => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x47D5;
                    continue;
                }
                pc = 0x46A1;
            }
            0x46A1 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x47D5;
                continue;
            }
            0x46A8 => {
                h.a = h.rd(0xDD72);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x46AF;
            }
            0x46AF => {
                h.a = h.rd(0xC88B);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x46B6;
            }
            0x46B6 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD0B);
                b53_4be3(h);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x46C3;
            }
            0x46C3 => {
                b53_4e01(h);
                if h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x46C8;
            }
            0x46C8 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x46D8;
            }
            0x46D8 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCEC);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB8A, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x55);
                if h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x46F0;
            }
            0x46F0 => {
                h.set_hl(0x5402);
                h.call_out(0x0010);
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x46FB;
            }
            0x46FB => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x4708;
            }
            0x4708 => {
                h.set_bc(0x0004);
                let v = h.bc();
                h.add_hl(v);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x4710;
            }
            0x4710 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x4715;
            }
            0x4715 => {
                h.a = h.rd(0xDB82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x471B;
            }
            0x471B => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0x18;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD13);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x01);
                return;
            }
            0x4733 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCEC);
                let v = h.a;
                h.add(v);
                b53_4be3(h);
                h.wr(0xDB8A, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                h.set_hl(0x5402);
                h.call_out(0x0010);
                h.a = h.rd(0xDB8A);
                h.cp(0x14);
                if !h.zero {
                    pc = 0x475E;
                    continue;
                }
                pc = 0x4750;
            }
            0x4750 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4799;
                    continue;
                }
                pc = 0x475D;
            }
            0x475D => {
                return;
            }
            0x475E => {
                h.cp(0x32);
                if h.zero {
                    return;
                }
                pc = 0x4761;
            }
            0x4761 => {
                h.cp(0x96);
                if h.zero {
                    return;
                }
                pc = 0x4764;
            }
            0x4764 => {
                h.cp(0x95);
                if h.zero {
                    return;
                }
                pc = 0x4767;
            }
            0x4767 => {
                h.cp(0xAD);
                if h.zero {
                    return;
                }
                pc = 0x476A;
            }
            0x476A => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x47B2;
                    continue;
                }
                pc = 0x4772;
            }
            0x4772 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD0B);
                b53_4be3(h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x477D;
            }
            0x477D => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    return;
                }
                pc = 0x4789;
            }
            0x4789 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD03);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x4799;
            }
            0x4799 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0xFF);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0x19;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x47B2 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x51);
                if h.zero {
                    pc = 0x47D1;
                    continue;
                }
                pc = 0x47B9;
            }
            0x47B9 => {
                h.cp(0x52);
                if h.zero {
                    pc = 0x47D1;
                    continue;
                }
                pc = 0x47BD;
            }
            0x47BD => {
                h.cp(0x53);
                if h.zero {
                    pc = 0x47D1;
                    continue;
                }
                pc = 0x47C1;
            }
            0x47C1 => {
                h.a = h.rd(0xDCFC);
                h.and(0x01);
                if h.zero {
                    pc = 0x47E8;
                    continue;
                }
                pc = 0x47C8;
            }
            0x47C8 => {
                b53_49dc(h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x47CD;
            }
            0x47CD => {
                b53_4e01(h);
                if h.zero {
                    return;
                }
                pc = 0x47D1;
            }
            0x47D1 => {
                h.set_hl(0x5808);
                h.call_out(0x0010);
                pc = 0x47D5;
            }
            0x47D5 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EF, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                pc = 0x4809;
                continue;
            }
            0x47E8 => {
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.c = h.a;
                h.b = 0x03;
                pc = 0x47F0;
            }
            0x47F0 => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x47FB;
                    continue;
                }
                pc = 0x47F6;
            }
            0x47F6 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x47F0;
                    continue;
                }
                pc = 0x47FA;
            }
            0x47FA => {
                return;
            }
            0x47FB => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), h.c);
                pc = 0x4809;
            }
            0x4809 => {
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                return;
            }
            0x480E => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0x5402);
                h.call_out(0x0010);
                h.a = h.rd(0xDB8A);
                h.wr(0xDB4C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDB4D, h.a);
                h.a = 0x04;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5400);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.c = h.a;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4871;
                    continue;
                }
                pc = 0x4831;
            }
            0x4831 => {
                h.b = 0x00;
                h.a = h.rd(0xDB88);
                dispatch_home("word_table_front:3", h);
                h.call_out(0x2F45);
                if h.zero {
                    pc = 0x4871;
                    continue;
                }
                pc = 0x483E;
            }
            0x483E => {
                h.a = h.l;
                h.sub(h.c);
                h.a = h.h;
                h.sbc(h.b);
                if !h.carry {
                    pc = 0x4871;
                    continue;
                }
                pc = 0x4844;
            }
            0x4844 => {
                b53_493d(h);
                if h.carry {
                    pc = 0x4871;
                    continue;
                }
                pc = 0x4849;
            }
            0x4849 => {
                b53_49dc(h);
                if h.zero {
                    h.ret_addr = 0x484F;
                    b53_490a(h);
                    if h.unwind {
                        h.unwind = false;
                        return;
                    }
                }
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x485B;
                    continue;
                }
                pc = 0x4856;
            }
            0x4856 => {
                h.a = 0xF7;
                pc = 0x48E5;
                continue;
            }
            0x485B => {
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x4864;
                    continue;
                }
                pc = 0x485F;
            }
            0x485F => {
                h.a = 0xF9;
                pc = 0x48E5;
                continue;
            }
            0x4864 => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x486D;
                    continue;
                }
                pc = 0x4868;
            }
            0x4868 => {
                h.a = 0xF8;
                pc = 0x48E5;
                continue;
            }
            0x486D => {
                b53_4963(h);
                return;
            }
            0x4871 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x48AF;
                    continue;
                }
                pc = 0x4878;
            }
            0x4878 => {
                h.a = h.rd(0xDB88);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.set_hl(0xDB00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if h.zero {
                    pc = 0x4899;
                    continue;
                }
                pc = 0x488C;
            }
            0x488C => {
                b53_49dc(h);
                if h.zero {
                    h.ret_addr = 0x4892;
                    b53_490a(h);
                    if h.unwind {
                        h.unwind = false;
                        return;
                    }
                }
                b53_4b4f(h);
                h.a = 0x1F;
                pc = 0x48E0;
                continue;
            }
            0x4899 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    return;
                }
                pc = 0x48A5;
            }
            0x48A5 => {
                b53_49dc(h);
                if h.zero {
                    h.ret_addr = 0x48AB;
                    b53_490a(h);
                    if h.unwind {
                        h.unwind = false;
                        return;
                    }
                }
                h.a = 0x1E;
                pc = 0x48E0;
                continue;
            }
            0x48AF => {
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x48C9;
                    continue;
                }
                pc = 0x48B3;
            }
            0x48B3 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    return;
                }
                pc = 0x48BF;
            }
            0x48BF => {
                b53_49dc(h);
                if h.zero {
                    h.ret_addr = 0x48C5;
                    b53_490a(h);
                    if h.unwind {
                        h.unwind = false;
                        return;
                    }
                }
                h.a = 0x21;
                pc = 0x48E0;
                continue;
            }
            0x48C9 => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    return;
                }
                pc = 0x48CC;
            }
            0x48CC => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x48D8;
            }
            0x48D8 => {
                b53_49dc(h);
                if h.zero {
                    h.ret_addr = 0x48DE;
                    b53_490a(h);
                    if h.unwind {
                        h.unwind = false;
                        return;
                    }
                }
                h.a = 0x20;
                pc = 0x48E0;
            }
            0x48E0 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b53_4a04(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                pc = 0x48E5;
            }
            0x48E5 => {
                h.wr(0xDB4C, h.a);
                h.set_hl(0x5007);
                h.call_out(0x0010);
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x48FB;
                    continue;
                }
                pc = 0x48F2;
            }
            0x48F2 => {
                h.set_hl(0xDB82);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x48FB => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0x20;
                h.wr(0xDD6C, h.a);
                return;
            }
            0x4A55 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBA3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x4A6C;
                    continue;
                }
                pc = 0x4A66;
            }
            0x4A66 => {
                h.a = 0x01;
                h.wr(0xD9EE, h.a);
                return;
            }
            0x4A6C => {
                b53_44b5(h);
                h.a = h.rd(0xDB88);
                h.b = h.a;
                h.and(0x03);
                h.cp(0x03);
                if !h.zero {
                    pc = 0x4A99;
                    continue;
                }
                pc = 0x4A79;
            }
            0x4A79 => {
                h.a = h.b;
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.set_hl(0xDB00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 2);
                h.wr(h.hl(), v);
                h.a = h.b;
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0xFF);
                h.a = 0xE6;
                pc = 0x4AB0;
                continue;
            }
            0x4A99 => {
                h.a = h.b;
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x01);
                b53_6c59(h);
                if h.carry {
                    pc = 0x4AAE;
                    continue;
                }
                pc = 0x4AAA;
            }
            0x4AAA => {
                h.a = 0xE7;
                pc = 0x4AB0;
                continue;
            }
            0x4AAE => {
                h.a = 0xE3;
                pc = 0x4AB0;
            }
            0x4AB0 => {
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x06;
                h.wr(0xD9EE, h.a);
                return;
            }
            0x4AC1 => {
                h.set_hl(0x5202);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.set_hl(0x5201);
                h.call_out(0x0010);
                h.a = h.rd(0xDD6B);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4AD7;
            }
            0x4AD7 => {
                let v = h.a;
                h.xor(v);
                h.set_hl(0xD9ED);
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
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDB4E, h.a);
                h.a = 0x0A;
                h.wr(0xD9EC, h.a);
                return;
            }
            0x49E8 => {
                b53_49e8(h);
                return;
            }
            0x4A4C => {
                b53_4a4c(h);
                return;
            }
            0x4F32 => {
                b53_4f32(h);
                return;
            }
            0x4F3F => {
                b53_4f3f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4657`: reads `$DB88`; writes `$C1D5`, `$DB8A`; calls `$53:$4799`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4657(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDCEC);
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), 0x3A);
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB42);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), 0x00);
    b53_4799(h);
    h.a = 0x01;
    h.wr(0xC1D5, h.a);
    h.a = h.rd(0xDB88);
    h.set_hl(0xDCEC);
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xDB8A, h.a);
    h.set_hl(0x5402);
    h.call_out(0x0010);
}

/// `$53:$4799`: reads `$DB88`; writes `$D9ED`, `$D9EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4799(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDCED);
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), 0xFF);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    h.a = 0x19;
    h.wr(0xD9ED, h.a);
}

/// `$53:$490A`: reads `$DB88`, `$DD6C`, `$DD72`; writes `$D9ED`, `$D9EE`; calls home routines `$00:$2F6C`; calls `$53:$4E01`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_490a(h: &mut Home) {
    let my_ret = h.ret_addr;
    let mut pc: u16 = 0x490A;
    loop {
        match pc {
            0x490A => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x490F;
            }
            0x490F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    return;
                }
                pc = 0x491B;
            }
            0x491B => {
                h.a = h.rd(0xDD72);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4920;
            }
            0x4920 => {
                b53_4e01(h);
                if h.zero {
                    return;
                }
                pc = 0x4924;
            }
            0x4924 => {
                h.a = 0x16;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD13);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x01);
                h.a = (my_ret >> 8) as u8;
                h.zero = my_ret & 0x80 != 0;
                h.carry = my_ret & 0x10 != 0;
                h.unwind = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$493D`: reads `$DB88`, `$DB8A`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_493d(h: &mut Home) {
    let mut pc: u16 = 0x493D;
    loop {
        match pc {
            0x493D => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x4951;
                    continue;
                }
                pc = 0x494A;
            }
            0x494A => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x495A;
                    continue;
                }
                pc = 0x494F;
            }
            0x494F => {
                let v = h.a;
                h.xor(v);
                return;
            }
            0x4951 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x42);
                if !h.zero {
                    pc = 0x494F;
                    continue;
                }
                pc = 0x4958;
            }
            0x4958 => {
                pc = 0x4961;
                continue;
            }
            0x495A => {
                h.a = h.rd(0xDB8A);
                h.cp(0x95);
                if !h.zero {
                    pc = 0x494F;
                    continue;
                }
                pc = 0x4961;
            }
            0x4961 => {
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4963`: reads `$DB88`, `$DB89`, `$DB8A`, `$DD6C`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DB4C`, `$DB4E`, `$DB4F`, `$DB50` ...; calls `$53:$43C5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4963(h: &mut Home) {
    let mut pc: u16 = 0x4963;
    loop {
        match pc {
            0x48E5 => {
                h.wr(0xDB4C, h.a);
                h.set_hl(0x5007);
                h.call_out(0x0010);
                pc = 0x48EC;
            }
            0x48EC => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x48FB;
                    continue;
                }
                pc = 0x48F2;
            }
            0x48F2 => {
                h.set_hl(0xDB82);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x48FB => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0x20;
                h.wr(0xDD6C, h.a);
                return;
            }
            0x4963 => {
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB88);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.set_hl(0xC190);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = h.rd(0xDB8A);
                h.cp(0x42);
                if h.zero {
                    pc = 0x49B3;
                    continue;
                }
                pc = 0x4992;
            }
            0x4992 => {
                h.cp(0x52);
                if h.zero {
                    pc = 0x49B7;
                    continue;
                }
                pc = 0x4996;
            }
            0x4996 => {
                h.cp(0x53);
                if h.zero {
                    pc = 0x49B7;
                    continue;
                }
                pc = 0x499A;
            }
            0x499A => {
                h.cp(0x56);
                if h.zero {
                    pc = 0x49BB;
                    continue;
                }
                pc = 0x499E;
            }
            0x499E => {
                h.cp(0x6F);
                if h.zero {
                    pc = 0x49BF;
                    continue;
                }
                pc = 0x49A2;
            }
            0x49A2 => {
                h.cp(0x8F);
                if h.zero {
                    pc = 0x49C3;
                    continue;
                }
                pc = 0x49A6;
            }
            0x49A6 => {
                h.cp(0x92);
                if h.zero {
                    pc = 0x49C7;
                    continue;
                }
                pc = 0x49AA;
            }
            0x49AA => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x49CB;
                    continue;
                }
                pc = 0x49AE;
            }
            0x49AE => {
                h.a = 0x1D;
                pc = 0x48E5;
                continue;
            }
            0x49B3 => {
                h.a = 0x0C;
                pc = 0x49CD;
                continue;
            }
            0x49B7 => {
                h.a = 0x0D;
                pc = 0x49CD;
                continue;
            }
            0x49BB => {
                h.a = 0x0E;
                pc = 0x49CD;
                continue;
            }
            0x49BF => {
                h.a = 0x0F;
                pc = 0x49CD;
                continue;
            }
            0x49C3 => {
                h.a = 0x10;
                pc = 0x49CD;
                continue;
            }
            0x49C7 => {
                h.a = 0x11;
                pc = 0x49CD;
                continue;
            }
            0x49CB => {
                h.a = 0x12;
                pc = 0x49CD;
            }
            0x49CD => {
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                pc = 0x48EC;
                continue;
            }
            _ => return,
        }
    }
}

/// `$53:$49DC`: reads `$DB88`; calls `$53:$4BE3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_49dc(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDD0B);
    b53_4be3(h);
    h.cp(0x02);
}

/// `$53:$49E8` (also entered at `$53:$4A04`): reads `$C1D5`, `$DB4C`, `$DB88`, `$DB8A`; writes `$D9EE`, `$DB4C`, `$DB4D`, `$DB4E`; calls `$53:$4657`, `$53:$49DC`, `$53:$4B92`, `$53:$4E63`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_49e8(h: &mut Home) {
    let mut pc: u16 = 0x49E8;
    loop {
        match pc {
            0x49E8 => {
                b53_49dc(h);
                if !h.zero {
                    pc = 0x49FC;
                    continue;
                }
                pc = 0x49ED;
            }
            0x49ED => {
                b53_4e63(h);
                if !h.carry {
                    pc = 0x49FC;
                    continue;
                }
                pc = 0x49F2;
            }
            0x49F2 => {
                h.a = h.rd(0xC1D5);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x49FC;
                    continue;
                }
                pc = 0x49F8;
            }
            0x49F8 => {
                b53_4657(h);
                return;
            }
            0x49FC => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    return;
                }
                pc = 0x4A13;
            }
            0x4A13 => {
                h.a = h.rd(0xDB8A);
                h.wr(0xDB4C, h.a);
                b53_4b92(h);
                if h.carry {
                    return;
                }
                pc = 0x4A1D;
            }
            0x4A1D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB4D, h.a);
                h.a = 0x04;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5400);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.c = h.a;
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBC3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(0x00);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x32);
                if !h.zero {
                    return;
                }
                pc = 0x4A48;
            }
            0x4A48 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4A04`: reads `$DB4C`, `$DB88`, `$DB8A`; writes `$DB4C`, `$DB4D`, `$DB4E`; calls `$53:$4B92`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4a04(h: &mut Home) {
    let mut pc: u16 = 0x4A04;
    loop {
        match pc {
            0x4A04 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    return;
                }
                pc = 0x4A13;
            }
            0x4A13 => {
                h.a = h.rd(0xDB8A);
                h.wr(0xDB4C, h.a);
                b53_4b92(h);
                if h.carry {
                    return;
                }
                pc = 0x4A1D;
            }
            0x4A1D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB4D, h.a);
                h.a = 0x04;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5400);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.c = h.a;
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBC3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(0x00);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x32);
                if !h.zero {
                    return;
                }
                pc = 0x4A48;
            }
            0x4A48 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4A4C`: writes `$D9EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4a4c(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    h.set_hl(0xDB82);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$53:$4AEB`: reads `$C899`, `$DB88`; writes `$DB89`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4aeb(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4AEB;
    loop {
        match pc {
            0x4AEB => {
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if h.zero {
                    pc = 0x4B04;
                    continue;
                }
                pc = 0x4AF0;
            }
            0x4AF0 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x4B00;
                    continue;
                }
                pc = 0x4AF4;
            }
            0x4AF4 => {
                h.cp(0x08);
                if h.zero {
                    pc = 0x4AFC;
                    continue;
                }
                pc = 0x4AF8;
            }
            0x4AF8 => {
                h.b = 0x60;
                pc = 0x4B06;
                continue;
            }
            0x4AFC => {
                h.b = 0xA0;
                pc = 0x4B06;
                continue;
            }
            0x4B00 => {
                h.b = 0xE0;
                pc = 0x4B06;
                continue;
            }
            0x4B04 => {
                h.b = 0xFF;
                pc = 0x4B06;
            }
            0x4B06 => {
                h.a = h.rd(0xC899);
                h.cp(h.b);
                if h.zero {
                    pc = 0x4B28;
                    continue;
                }
                pc = 0x4B0C;
            }
            0x4B0C => {
                if h.carry {
                    pc = 0x4B28;
                    continue;
                }
                pc = 0x4B0E;
            }
            0x4B0E => {
                h.a = h.rd(h.hl());
                h.and(0xF3);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0C);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                st.push(h.bc());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                h.bit(v, 5);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    pc = 0x4B22;
                    continue;
                }
                pc = 0x4B1E;
            }
            0x4B1E => {
                h.and(0x0C);
                pc = 0x4B23;
                continue;
            }
            0x4B22 => {
                let v = h.a;
                h.xor(v);
                pc = 0x4B23;
            }
            0x4B23 => {
                h.or(h.b);
                h.wr(h.hl(), h.a);
                h.a = 0x0F;
                return;
            }
            0x4B28 => {
                h.a = h.rd(h.hl());
                h.and(0x73);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.a = 0xDB;
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4B39`: reads `$DB88`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4b39(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    st.push(h.bc());
    st.push(h.de());
    st.push(h.hl());
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB05);
    h.call_out(0x2F6C);
    h.a = h.rd(h.hl());
    h.and(0xC0);
    h.wr(h.hl(), h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
}

/// `$53:$4B4F`: reads `$DB4C`, `$DB88`, `$DB8A`; writes `$DB4C`, `$DB4D`, `$DB4E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4b4f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4B4F;
    loop {
        match pc {
            0x4B4F => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(0xDB8A);
                h.wr(0xDB4C, h.a);
                h.a = 0x00;
                h.wr(0xDB4D, h.a);
                h.a = 0x04;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5400);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.c = h.a;
                h.b = 0x00;
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBC3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                if !h.carry {
                    pc = 0x4B87;
                    continue;
                }
                pc = 0x4B84;
            }
            0x4B84 => {
                h.set_hl(0x0000);
                pc = 0x4B87;
            }
            0x4B87 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.l;
                h.wr(h.bc(), h.a);
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.h;
                h.wr(h.bc(), h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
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

/// `$53:$4B92`: reads `$DB88`, `$DCFD`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4b92(h: &mut Home) {
    let mut pc: u16 = 0x4B92;
    loop {
        match pc {
            0x4B92 => {
                h.cp(0x32);
                if h.zero {
                    pc = 0x4BD1;
                    continue;
                }
                pc = 0x4B96;
            }
            0x4B96 => {
                h.cp(0x42);
                if h.zero {
                    pc = 0x4BC3;
                    continue;
                }
                pc = 0x4B9A;
            }
            0x4B9A => {
                h.cp(0x66);
                if h.zero {
                    pc = 0x4BD1;
                    continue;
                }
                pc = 0x4B9E;
            }
            0x4B9E => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x4BD3;
                    continue;
                }
                pc = 0x4BA2;
            }
            0x4BA2 => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x4BD1;
                    continue;
                }
                pc = 0x4BA6;
            }
            0x4BA6 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4BD1;
                    continue;
                }
                pc = 0x4BAD;
            }
            0x4BAD => {
                h.a = h.rd(0xDB88);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.set_hl(0xDB00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x4BE1;
                    continue;
                }
                pc = 0x4BC1;
            }
            0x4BC1 => {
                pc = 0x4BD1;
                continue;
            }
            0x4BC3 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if !h.zero {
                    pc = 0x4BE1;
                    continue;
                }
                pc = 0x4BD1;
            }
            0x4BD1 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            0x4BD3 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x30);
                if h.zero {
                    pc = 0x4BD1;
                    continue;
                }
                pc = 0x4BE1;
            }
            0x4BE1 => {
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4BE3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4be3(h: &mut Home) {
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
}

/// `$53:$4C50`: reads `$C89A`, `$DB56`, `$DB57`, `$DB88`, `$DB89`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DB89`; calls home routines `$00:$2F6C`; calls `$53:$44A0`, `$53:$4CE5`, `$53:$4CEC`, `$53:$4D1D`, `$53:$4FFD`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4c50(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4C50;
    loop {
        match pc {
            0x4C50 => {
                h.a = h.rd(0xDB89);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                b53_44a0(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xC89A);
                h.cp(0x40);
                if h.carry {
                    pc = 0x4C87;
                    continue;
                }
                pc = 0x4C68;
            }
            0x4C68 => {
                h.cp(0x80);
                if h.carry {
                    pc = 0x4C97;
                    continue;
                }
                pc = 0x4C6C;
            }
            0x4C6C => {
                h.cp(0xC0);
                if h.carry {
                    pc = 0x4CB9;
                    continue;
                }
                pc = 0x4C70;
            }
            0x4C70 => {
                h.a = 0x11;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                h.a = 0x19;
                h.wr(0xC823, h.a);
                pc = 0x4CDC;
                continue;
            }
            0x4C87 => {
                h.a = 0x04;
                h.wr(0xD9EE, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9ED, h.a);
                h.a = 0x1A;
                h.wr(0xC823, h.a);
                pc = 0x4CDC;
                continue;
            }
            0x4C97 => {
                h.a = 0x05;
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDB88);
                h.set_de(0xDBA3);
                b53_4ce5(h);
                if h.zero {
                    return;
                }
                pc = 0x4CA6;
            }
            0x4CA6 => {
                h.a = h.rd(0xDB88);
                b53_4cec(h);
                if !h.carry {
                    pc = 0x4CB2;
                    continue;
                }
                pc = 0x4CAE;
            }
            0x4CAE => {
                let v = h.a;
                h.xor(v);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_sub(1));
                h.wr(h.de(), h.a);
                pc = 0x4CB2;
            }
            0x4CB2 => {
                h.a = 0x1B;
                h.wr(0xC823, h.a);
                pc = 0x4CDC;
                continue;
            }
            0x4CB9 => {
                h.a = 0x05;
                h.wr(0xD9EE, h.a);
                b53_4d1d(h);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.a = h.l;
                h.or(h.h);
                if h.zero {
                    return;
                }
                pc = 0x4CCC;
            }
            0x4CCC => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b53_4ffd(h);
                h.a = 0x1C;
                h.wr(0xC823, h.a);
                pc = 0x4CDC;
            }
            0x4CDC => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4CE5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4ce5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.h = h.d;
    h.l = h.e;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    let v = h.rd(h.hl());
    h.or(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$53:$4CEC`: writes `$DB56`, `$DB57`; calls home routines `$00:$1E0D`; calls `$53:$4FFD`; hands off to `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4cec(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let v = h.a;
    h.add(v);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    st.push(h.de());
    h.a = 0x10;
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
    h.a = 0x06;
    h.call_out(0x1E0D);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    st.push(h.hl());
    b53_4ffd(h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    h.a = h.rd(h.de());
    h.sub(h.l);
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.de());
    h.sbc(0x00);
    h.wr(h.de(), h.a);
}

/// `$53:$4D1D`: reads `$DB56`, `$DB57`, `$DB5A`, `$DB5B`, `$DB88`; writes `$DB56`, `$DB57`, `$DB58`, `$DB59`, `$DB5A`, `$DB5B`; calls home routines `$00:$1E0D`, `$00:$2FE1`; hands off to `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4d1d(h: &mut Home) {
    let mut pc: u16 = 0x4D1D;
    loop {
        match pc {
            0x4D1D => {
                h.a = h.rd(0xDB88);
                dispatch_home("word_table_front:1", h);
                h.or(h.h);
                if h.zero {
                    pc = 0x4D75;
                    continue;
                }
                pc = 0x4D26;
            }
            0x4D26 => {
                h.a = 0x06;
                h.call_out(0x1E0D);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBC3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDB58, h.a);
                h.a = h.h;
                h.wr(0xDB59, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    pc = 0x4D50;
                    continue;
                }
                pc = 0x4D4C;
            }
            0x4D4C => {
                h.h = h.rd(h.hl());
                h.l = h.a;
                pc = 0x4D75;
                continue;
            }
            0x4D50 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.c = h.rd(h.hl());
                h.b = h.a;
                h.a = h.c;
                h.wr(0xDB5A, h.a);
                h.a = h.b;
                h.wr(0xDB5B, h.a);
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                if !h.carry {
                    return;
                }
                pc = 0x4D6A;
            }
            0x4D6A => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB5A);
                h.l = h.a;
                h.a = h.rd(0xDB5B);
                h.h = h.a;
                pc = 0x4D75;
            }
            0x4D75 => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4E01`: reads `$C1D5`, `$C1D6`, `$C86C`, `$C8DA`, `$DB88`, `$DD72`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4e01(h: &mut Home) {
    let mut pc: u16 = 0x4E01;
    loop {
        match pc {
            0x4E01 => {
                h.a = h.rd(0xDD72);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4E06;
            }
            0x4E06 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD03);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x4E16;
            }
            0x4E16 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4E21;
                    continue;
                }
                pc = 0x4E1C;
            }
            0x4E1C => {
                h.a = h.rd(0xC8DA);
                pc = 0x4E30;
                continue;
            }
            0x4E21 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x4E2D;
                    continue;
                }
                pc = 0x4E28;
            }
            0x4E28 => {
                h.a = h.rd(0xC1D5);
                pc = 0x4E30;
                continue;
            }
            0x4E2D => {
                h.a = h.rd(0xC1D6);
                pc = 0x4E30;
            }
            0x4E30 => {
                h.cp(0x81);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4E33`: reads `$C1ED`, `$C1EE`, `$C86C`, `$C899`, `$C89A`; writes `$C1ED`, `$C1EE`, `$C899`, `$C89A`; calls home routines `$00:$12D0`; hands off to `$12D0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4e33(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4E33;
    loop {
        match pc {
            0x4E33 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4E3D;
                    continue;
                }
                pc = 0x4E39;
            }
            0x4E39 => {
                h.call_out(0x12D0);
                return;
            }
            0x4E3D => {
                st.push(h.hl());
                h.a = h.rd(0xC1ED);
                h.l = h.a;
                h.a = h.rd(0xC1EE);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC899, h.a);
                h.a = h.h;
                h.wr(0xC89A, h.a);
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC1ED, h.a);
                h.a = h.h;
                h.wr(0xC1EE, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4E63`: reads `$C86C`, `$DB82`, `$DB88`; calls `$53:$4EB1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4e63(h: &mut Home) {
    let mut pc: u16 = 0x4E63;
    loop {
        match pc {
            0x4E63 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4EAE;
                    continue;
                }
                pc = 0x4E69;
            }
            0x4E69 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x4EAE;
                    continue;
                }
                pc = 0x4E70;
            }
            0x4E70 => {
                h.cp(0x07);
                if h.zero {
                    pc = 0x4EAE;
                    continue;
                }
                pc = 0x4E74;
            }
            0x4E74 => {
                h.sub(0x04);
                h.set_hl(0xDA03);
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
                h.add(0xDF);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x41);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4EAE;
                    continue;
                }
                pc = 0x4E8F;
            }
            0x4E8F => {
                h.a = h.rd(0xDB82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4EAE;
                    continue;
                }
                pc = 0x4E95;
            }
            0x4E95 => {
                h.b = h.a;
                h.set_hl(0xDB79);
                pc = 0x4E99;
            }
            0x4E99 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4EAE;
                    continue;
                }
                pc = 0x4E9E;
            }
            0x4E9E => {
                h.cp(0x04);
                if !h.carry {
                    pc = 0x4EA7;
                    continue;
                }
                pc = 0x4EA2;
            }
            0x4EA2 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4E99;
                    continue;
                }
                pc = 0x4EA5;
            }
            0x4EA5 => {
                pc = 0x4EAE;
                continue;
            }
            0x4EA7 => {
                b53_4eb1(h);
                if !h.zero {
                    pc = 0x4E99;
                    continue;
                }
                pc = 0x4EAC;
            }
            0x4EAC => {
                h.carry = true;
                return;
            }
            0x4EAE => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4EB1`: reads `$DB88`; calls `$53:$4ED6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4eb1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4EB1;
    loop {
        match pc {
            0x4EB1 => {
                st.push(h.hl());
                st.push(h.bc());
                h.set_hl(0xDCEC);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.c = h.a;
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCEC);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(h.c);
                if !h.zero {
                    pc = 0x4ED3;
                    continue;
                }
                pc = 0x4ED0;
            }
            0x4ED0 => {
                b53_4ed6(h);
                pc = 0x4ED3;
            }
            0x4ED3 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4ED6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4ed6(h: &mut Home) {
    let mut pc: u16 = 0x4ED6;
    loop {
        match pc {
            0x4ED6 => {
                h.set_hl(0x4EE4);
                pc = 0x4ED9;
            }
            0x4ED9 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4EE2;
                    continue;
                }
                pc = 0x4EDE;
            }
            0x4EDE => {
                h.cp(h.c);
                if h.zero {
                    return;
                }
                pc = 0x4EE0;
            }
            0x4EE0 => {
                pc = 0x4ED9;
                continue;
            }
            0x4EE2 => {
                let v = h.a;
                h.or(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4F32`: reads `$C8EE`; writes `$DB4C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4f32(h: &mut Home) {
    h.a = h.rd(0xC8EE);
    h.add(0x03);
    h.wr(0xDB4C, h.a);
    h.set_hl(0xD9EE);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$53:$4F3F`: reads `$DB4C`; writes `$D9EE`, `$DB4C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4f3f(h: &mut Home) {
    let mut pc: u16 = 0x4F3F;
    loop {
        match pc {
            0x4F3F => {
                h.a = h.rd(0xDB4C);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDB4C, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x4F47;
            }
            0x4F47 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4F4C`: reads `$D9EE`; dispatches through `rst $00` jump tables of 4 entries; calls `$53:$4F58`, `$53:$4FD2`, `$53:$4FD6`, `$53:$4FDA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4f4c(h: &mut Home) {
    let mut pc: u16 = 0x4F4C;
    loop {
        match pc {
            0x4F4C => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x4F50);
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
            0x4F58 => {
                b53_4f58(h);
                return;
            }
            0x4FD2 => {
                b53_4fd2(h);
                return;
            }
            0x4FD6 => {
                b53_4fd6(h);
                return;
            }
            0x4FDA => {
                b53_4fda(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4F58`: reads `$DB88`, `$DB89`, `$DB8A`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$53:$4FD6`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4f58(h: &mut Home) {
    let mut pc: u16 = 0x4F58;
    loop {
        match pc {
            0x4F58 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x4F6B;
                    continue;
                }
                pc = 0x4F64;
            }
            0x4F64 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b53_4fd6(h);
                return;
            }
            0x4F6B => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                if h.carry {
                    pc = 0x4F77;
                    continue;
                }
                pc = 0x4F72;
            }
            0x4F72 => {
                h.set_hl(0xDB01);
                pc = 0x4F7A;
                continue;
            }
            0x4F77 => {
                h.set_hl(0xDB00);
                pc = 0x4F7A;
            }
            0x4F7A => {
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x4F64;
                    continue;
                }
                pc = 0x4F7E;
            }
            0x4F7E => {
                h.a = h.rd(0xDB8A);
                h.cp(0x89);
                if !h.zero {
                    pc = 0x4FA2;
                    continue;
                }
                pc = 0x4F85;
            }
            0x4F85 => {
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                h.a = 0x4A;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xDB88);
                h.and(0x03);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                let v = h.rd(h.hl());
                h.or(v);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.c = h.a;
                h.b = 0x03;
                pc = 0x4FA8;
                continue;
            }
            0x4FA2 => {
                h.a = h.rd(0xDB89);
                h.c = h.a;
                h.b = 0x01;
                pc = 0x4FA8;
            }
            0x4FA8 => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x4FCD;
                    continue;
                }
                pc = 0x4FAE;
            }
            0x4FAE => {
                h.a = h.c;
                h.set_hl(0xDB88);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4FCD;
                    continue;
                }
                pc = 0x4FB5;
            }
            0x4FB5 => {
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x4FCD;
                    continue;
                }
                pc = 0x4FBF;
            }
            0x4FBF => {
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xDB88);
                h.and(0x0F);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.or(h.d);
                h.wr(h.hl(), h.a);
                pc = 0x4FCD;
            }
            0x4FCD => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4FA8;
                    continue;
                }
                pc = 0x4FD1;
            }
            0x4FD1 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$4FD2` (also entered at `$53:$4FD6`, `$53:$4FDA`): writes `$D9EE`, `$DD72`, `$DD73`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4fd2(h: &mut Home) {
    h.set_hl(0xD9EE);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9EE);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD72, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD73, h.a);
}

/// `$53:$4FD6` (also entered at `$53:$4FDA`): writes `$D9EE`, `$DD72`, `$DD73`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4fd6(h: &mut Home) {
    h.set_hl(0xD9EE);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD72, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD73, h.a);
}

/// `$53:$4FDA`: writes `$D9EE`, `$DD72`, `$DD73`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4fda(h: &mut Home) {
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD72, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD73, h.a);
}

/// `$53:$4FF3`: calls `$53:$44A0`, `$53:$4FFD`, `$53:$500C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4ff3(h: &mut Home) {
    b53_44a0(h);
    b53_4ffd(h);
    b53_500c(h);
}

/// `$53:$4FFD`: reads `$DB56`, `$DB57`; calls home routines `$00:$0A7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_4ffd(h: &mut Home) {
    h.set_hl(0xC190);
    h.a = h.rd(0xDB56);
    h.c = h.a;
    h.a = h.rd(0xDB57);
    h.b = h.a;
    dispatch_home("decimal_bc_trim", h);
}

/// `$53:$500C`: reads `$DB88`; writes `$DB4E`, `$DB4F`, `$DB50`; calls `$53:$43C5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_500c(h: &mut Home) {
    h.set_hl(0xC1A0);
    h.a = h.l;
    h.wr(0xDB4E, h.a);
    h.a = h.h;
    h.wr(0xDB4F, h.a);
    h.a = h.rd(0xDB88);
    h.wr(0xDB50, h.a);
    b53_43c5(h);
}

/// `$53:$5091`: reads `$C823`, `$C899`, `$C89A`, `$DB4C`, `$DB88`, `$DB89`, `$DD72`; writes `$C822`, `$C823`, `$DB4C`, `$DB61`, `$DB89`; calls home routines `$00:$2F76`, `$00:$2FA5`; calls `$53:$43C5`, `$53:$4E33`, `$53:$5192`; hands off to `$2F76`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5091(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5091;
    loop {
        match pc {
            0x5021 => {
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.b = h.a;
                h.a = h.c;
                h.and(0x04);
                h.cp(h.b);
                if !h.zero {
                    pc = 0x5030;
                    continue;
                }
                pc = 0x502D;
            }
            0x502D => {
                h.xor(0x04);
                h.c = h.a;
                pc = 0x5030;
            }
            0x5030 => {
                h.a = h.c;
                h.and(0x04);
                h.xor(0x04);
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x503C;
            }
            0x503C => {
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                h.a = h.e;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x5044;
            }
            0x5044 => {
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                pc = 0x5140;
                continue;
            }
            0x5048 => {
                h.a = h.c;
                h.and(0x04);
                h.xor(0x04);
                h.d = h.a;
                h.a = h.rd(0xC89A);
                h.and(0x02);
                h.c = h.a;
                h.or(h.d);
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x505C;
            }
            0x505C => {
                h.a = h.e;
                h.xor(0x02);
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x5066;
            }
            0x5066 => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                h.e = h.d;
                pc = 0x5140;
                continue;
            }
            0x506B => {
                h.a = h.rd(0xC89A);
                h.and(0x01);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.d = h.a;
                h.a = h.c;
                h.and(0x04);
                h.xor(0x04);
                h.c = h.a;
                h.add(h.d);
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x5080;
            }
            0x5080 => {
                h.a = h.d;
                h.xor(0x03);
                h.d = h.a;
                h.a = h.c;
                h.sub(h.d);
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x508D;
            }
            0x508D => {
                h.e = h.c;
                pc = 0x5140;
                continue;
            }
            0x5091 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB61, h.a);
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    return;
                }
                pc = 0x509C;
            }
            0x509C => {
                h.a = h.rd(0xDB89);
                h.c = h.a;
                b53_4e33(h);
                h.a = h.rd(0xC899);
                h.cp(0x33);
                if h.carry {
                    pc = 0x5112;
                    continue;
                }
                pc = 0x50AA;
            }
            0x50AA => {
                h.cp(0x66);
                if h.carry {
                    pc = 0x5021;
                    continue;
                }
                pc = 0x50AF;
            }
            0x50AF => {
                h.cp(0x99);
                if h.carry {
                    pc = 0x5048;
                    continue;
                }
                pc = 0x50B3;
            }
            0x50B3 => {
                h.cp(0xCC);
                if h.carry {
                    pc = 0x506B;
                    continue;
                }
                pc = 0x50B7;
            }
            0x50B7 => {
                h.a = h.c;
                h.and(0x04);
                h.b = h.a;
                h.a = h.rd(0xC89A);
                h.and(0x01);
                h.d = h.a;
                h.a = h.c;
                h.and(0x03);
                h.cp(0x00);
                if h.zero {
                    pc = 0x50E8;
                    continue;
                }
                pc = 0x50C8;
            }
            0x50C8 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x50EC;
                    continue;
                }
                pc = 0x50CC;
            }
            0x50CC => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                h.sub(h.d);
                pc = 0x50CE;
            }
            0x50CE => {
                h.or(h.b);
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x50D5;
            }
            0x50D5 => {
                h.a = h.d;
                h.xor(0x03);
                h.cp(0x03);
                if !h.zero {
                    pc = 0x50DE;
                    continue;
                }
                pc = 0x50DC;
            }
            0x50DC => {
                h.a = 0x01;
                pc = 0x50DE;
            }
            0x50DE => {
                h.or(h.b);
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x50E5;
            }
            0x50E5 => {
                h.e = h.c;
                pc = 0x5130;
                continue;
            }
            0x50E8 => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                h.a = h.d;
                pc = 0x50CE;
                continue;
            }
            0x50EC => {
                h.a = h.d;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5102;
                    continue;
                }
                pc = 0x50F0;
            }
            0x50F0 => {
                h.a = h.c;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x50F8;
            }
            0x50F8 => {
                h.a = h.c;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x5100;
            }
            0x5100 => {
                pc = 0x5130;
                continue;
            }
            0x5102 => {
                h.a = h.c;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x510A;
            }
            0x510A => {
                h.a = h.c;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.e = h.a;
                b53_5192(h);
                if !h.carry {
                    pc = 0x5140;
                    continue;
                }
                pc = 0x5112;
            }
            0x5112 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x5021;
                    continue;
                }
                pc = 0x5123;
            }
            0x5123 => {
                h.a = 0x7F;
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xDB4C, h.a);
                pc = 0x516E;
                continue;
            }
            0x5130 => {
                h.a = h.rd(0xC899);
                h.cp(0x55);
                if h.carry {
                    pc = 0x5021;
                    continue;
                }
                pc = 0x5138;
            }
            0x5138 => {
                h.cp(0xAA);
                if h.carry {
                    pc = 0x5048;
                    continue;
                }
                pc = 0x513D;
            }
            0x513D => {
                pc = 0x506B;
                continue;
            }
            0x5140 => {
                h.a = h.e;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x5112;
                    continue;
                }
                pc = 0x5146;
            }
            0x5146 => {
                h.a = h.rd(0xDB89);
                h.wr(0xDB4C, h.a);
                h.cp(h.e);
                if h.zero {
                    pc = 0x5091;
                    continue;
                }
                pc = 0x5150;
            }
            0x5150 => {
                h.a = h.e;
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), h.e);
                h.a = 0x7E;
                h.wr(0xC823, h.a);
                pc = 0x516E;
                continue;
            }
            0x516E => {
                h.set_hl(0xC1A0);
                h.a = h.rd(0xC823);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xDB4C);
                b53_43c5(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDD72);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5184;
            }
            0x5184 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xDB61, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5192`: calls home routines `$00:$2F6C`, `$00:$2FA5`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5192(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5192;
    loop {
        match pc {
            0x5192 => {
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x51A8;
                    continue;
                }
                pc = 0x5197;
            }
            0x5197 => {
                h.a = h.e;
                st.push(h.hl());
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.zero {
                    pc = 0x51A8;
                    continue;
                }
                pc = 0x51A5;
            }
            0x51A5 => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            0x51A8 => {
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$520C` (also entered at `$53:$527A`, `$53:$5504`, `$53:$583A`, `$53:$5A6F`, `$53:$5AED`, `$53:$5B07`): reads `$C822`, `$C823`, `$C863`, `$C899`, `$C89A`, `$DA80`, `$DA82`, `$DB56` ...; writes `$C1C8`, `$C1C9`, `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DA33`, `$DB50` ...; calls home routines `$00:$1B2C`, `$00:$1E0D`, `$00:$2F45`, `$00:$2F6C`, `$00:$2F76`, `$00:$2FA5`, `$00:$2FCC`; calls `$53:$43C5`, `$53:$44A0`, `$53:$44B5`, `$53:$4E33`, `$53:$4FF3`, `$53:$5091`, `$53:$5504`, `$53:$57F7` ...; hands off to `$1B2C`, `$1E0D`, `$2F45`, `$2F6C`, `$2F76`, `$2FA5`, `$2FCC`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_520c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x520C;
    loop {
        match pc {
            0x520C => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xDD69);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5214;
            }
            0x5214 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD6E, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x5233;
                    continue;
                }
                pc = 0x522D;
            }
            0x522D => {
                h.set_hl(0x5808);
                h.call_out(0x0010);
                pc = 0x5214;
                continue;
            }
            0x5233 => {
                h.a = h.rd(0xDD69);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5242;
                    continue;
                }
                pc = 0x523A;
            }
            0x523A => {
                h.a = 0x07;
                h.wr(0xD9EE, h.a);
                pc = 0x5411;
                continue;
            }
            0x5242 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x54);
                if h.zero {
                    pc = 0x527A;
                    continue;
                }
                pc = 0x5257;
            }
            0x5257 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b53_44b5(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x526C;
                    continue;
                }
                pc = 0x5260;
            }
            0x5260 => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x5268;
                    continue;
                }
                pc = 0x5264;
            }
            0x5264 => {
                h.a = 0x6B;
                pc = 0x526E;
                continue;
            }
            0x5268 => {
                h.a = 0x69;
                pc = 0x526E;
                continue;
            }
            0x526C => {
                h.a = 0x6D;
                pc = 0x526E;
            }
            0x526E => {
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            0x527A => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5289;
                    continue;
                }
                pc = 0x5284;
            }
            0x5284 => {
                h.cp(0x08);
                if h.zero {
                    pc = 0x5289;
                    continue;
                }
                pc = 0x5288;
            }
            0x5288 => {
                return;
            }
            0x5289 => {
                h.set_hl(0x5806);
                h.call_out(0x0010);
                h.set_hl(0x5007);
                h.call_out(0x0010);
                h.set_hl(0x5500);
                h.call_out(0x0010);
                h.a = 0x18;
                h.wr(0xDA33, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x14);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52A1;
            }
            0x52A1 => {
                h.cp(0x24);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52A5;
            }
            0x52A5 => {
                h.cp(0x26);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52A9;
            }
            0x52A9 => {
                h.cp(0x2A);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52AD;
            }
            0x52AD => {
                h.cp(0x89);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52B1;
            }
            0x52B1 => {
                h.cp(0x80);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52B5;
            }
            0x52B5 => {
                h.cp(0x8A);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52B9;
            }
            0x52B9 => {
                h.cp(0x8B);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52BD;
            }
            0x52BD => {
                h.cp(0x8F);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52C1;
            }
            0x52C1 => {
                h.cp(0x83);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52C5;
            }
            0x52C5 => {
                h.cp(0xA5);
                if !h.zero {
                    return;
                }
                pc = 0x52C8;
            }
            0x52C8 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    return;
                }
                pc = 0x52CF;
            }
            0x52CF => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x52E2;
            }
            0x52E2 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                pc = 0x52C8;
                continue;
            }
            0x5411 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x541D;
            }
            0x541D => {
                h.set_hl(0x5402);
                h.call_out(0x0010);
                b53_4e33(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if h.zero {
                    pc = 0x5458;
                    continue;
                }
                pc = 0x5432;
            }
            0x5432 => {
                h.a = h.rd(0xDCFF);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5458;
                    continue;
                }
                pc = 0x5439;
            }
            0x5439 => {
                h.a = 0x05;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                b53_44a0(h);
                h.a = 0xC1;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                return;
            }
            0x5458 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x5460;
            }
            0x5460 => {
                h.a = h.rd(0xDB89);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.b = h.a;
                h.set_hl(0xDB00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x5476;
            }
            0x5476 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x547D;
            }
            0x547D => {
                h.a = h.rd(0xDB8A);
                h.cp(0x8F);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5485;
            }
            0x5485 => {
                h.a = h.b;
                h.set_hl(0xDB4A);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.rrca();
                h.rrca();
                h.and(0x03);
                h.c = h.a;
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.or(h.c);
                h.c = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x54A2;
            }
            0x54A2 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(h.hl(), h.c);
                h.b = h.a;
                h.a = h.c;
                h.sub(h.b);
                h.b = h.a;
                h.a = h.rd(0xDD69);
                h.add(h.b);
                h.wr(0xDD69, h.a);
                h.a = h.c;
                h.wr(0xDB89, h.a);
                h.b = 0x02;
                b53_5ece(h);
                b53_44a0(h);
                h.a = 0x81;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            0x54D6 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54DD;
            }
            0x54DD => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54E3;
            }
            0x54E3 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54F0;
            }
            0x54F0 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5544;
                    continue;
                }
                pc = 0x5504;
            }
            0x5504 => {
                h.a = h.b;
                h.set_hl(0xC180);
                st.push(h.bc());
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = h.rd(0xDB89);
                h.wr(0xC1C8, h.a);
                h.set_hl(0xC190);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.b;
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), h.b);
                h.a = 0x80;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x04;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5544 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                pc = 0x554D;
            }
            0x554D => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5554;
            }
            0x5554 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5594;
                    continue;
                }
                pc = 0x555B;
            }
            0x555B => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5564;
            }
            0x5564 => {
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 5);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.zero {
                    pc = 0x557A;
                    continue;
                }
                pc = 0x5576;
            }
            0x5576 => {
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5594;
                    continue;
                }
                pc = 0x557A;
            }
            0x557A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD72, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xC1C8, h.a);
                b53_5091(h);
                h.a = h.rd(0xDB61);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x558E;
            }
            0x558E => {
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5594 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x55CA;
                    continue;
                }
                pc = 0x559C;
            }
            0x559C => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55A3;
            }
            0x55A3 => {
                b53_5ca1(h);
                if h.zero {
                    pc = 0x55CA;
                    continue;
                }
                pc = 0x55A8;
            }
            0x55A8 => {
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                b53_44a0(h);
                h.a = 0x01;
                b53_5e38(h);
                h.a = 0x02;
                h.wr(0xDD6D, h.a);
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                h.a = 0x7D;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            0x55CA => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55D2;
            }
            0x55D2 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55D9;
            }
            0x55D9 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x22);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55E8;
            }
            0x55E8 => {
                h.a = 0x00;
                h.wr(0xDD6D, h.a);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x55F8;
                    continue;
                }
                pc = 0x55F1;
            }
            0x55F1 => {
                let v = h.rd(h.hl()) & !(1 << 5);
                h.wr(h.hl(), v);
                h.a = 0x07;
                h.wr(0xDD6D, h.a);
                pc = 0x55F8;
            }
            0x55F8 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if h.zero {
                    pc = 0x5605;
                    continue;
                }
                pc = 0x5602;
            }
            0x5602 => {
                h.a = h.rd(0xDB88);
                pc = 0x5605;
            }
            0x5605 => {
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.add(0x7B);
                h.a = h.a;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x04;
                b53_5e38(h);
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5622 => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x5628;
            }
            0x5628 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x5636;
                    continue;
                }
                pc = 0x562C;
            }
            0x562C => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x5630;
            }
            0x5630 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x5636;
                    continue;
                }
                pc = 0x5634;
            }
            0x5634 => {
                pc = 0x5678;
                continue;
            }
            0x5636 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x56A8;
                continue;
            }
            0x563C => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x5648;
            }
            0x5648 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x564F;
            }
            0x564F => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x565F;
            }
            0x565F => {
                b53_44a0(h);
                h.a = 0x6E;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b53_583a(h);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                return;
            }
            0x5678 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x567F;
            }
            0x567F => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x568C;
            }
            0x568C => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x56A0;
            }
            0x56A0 => {
                b53_5504(h);
                h.set_hl(0xDD6E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x56A8 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x30);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56AF;
            }
            0x56AF => {
                h.cp(0x31);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56B3;
            }
            0x56B3 => {
                h.cp(0x32);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56B7;
            }
            0x56B7 => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56BB;
            }
            0x56BB => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56BF;
            }
            0x56BF => {
                h.cp(0xAD);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56C3;
            }
            0x56C3 => {
                h.cp(0x8F);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56C7;
            }
            0x56C7 => {
                h.cp(0x89);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56CB;
            }
            0x56CB => {
                h.cp(0x8B);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56CF;
            }
            0x56CF => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56D7;
            }
            0x56D7 => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x56E1 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0xC0);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56F3;
            }
            0x56F3 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56FA;
            }
            0x56FA => {
                b53_5844(h);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56FF;
            }
            0x56FF => {
                h.a = h.rd(0xDB8A);
                h.cp(0x52);
                if h.zero {
                    pc = 0x5715;
                    continue;
                }
                pc = 0x5706;
            }
            0x5706 => {
                h.cp(0x53);
                if h.zero {
                    pc = 0x5715;
                    continue;
                }
                pc = 0x570A;
            }
            0x570A => {
                h.cp(0x14);
                if h.zero {
                    pc = 0x5746;
                    continue;
                }
                pc = 0x570E;
            }
            0x570E => {
                b53_583a(h);
                h.a = 0xBA;
                pc = 0x5731;
                continue;
            }
            0x5715 => {
                h.a = h.rd(0xDD69);
                h.cp(0x02);
                if !h.carry {
                    pc = 0x570E;
                    continue;
                }
                pc = 0x571C;
            }
            0x571C => {
                h.a = 0x00;
                h.wr(0xC1C9, h.a);
                h.a = 0x10;
                h.wr(0xDD69, h.a);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0xC2;
                pc = 0x5731;
            }
            0x5731 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b53_44a0(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                pc = 0x5746;
            }
            0x5746 => {
                return;
            }
            0x5747 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5763;
                    continue;
                }
                pc = 0x574E;
            }
            0x574E => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5763;
                    continue;
                }
                pc = 0x575B;
            }
            0x575B => {
                b53_44a0(h);
                h.a = 0xC1;
                pc = 0x582A;
                continue;
            }
            0x5763 => {
                b53_4e33(h);
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x576D;
            }
            0x576D => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5785;
                    continue;
                }
                pc = 0x577A;
            }
            0x577A => {
                h.a = h.rd(0xC899);
                h.cp(0xA0);
                if !h.carry {
                    pc = 0x5785;
                    continue;
                }
                pc = 0x5781;
            }
            0x5781 => {
                b53_5810(h);
                return;
            }
            0x5785 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if h.zero {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x5793;
            }
            0x5793 => {
                h.a = h.rd(0xC89A);
                h.cp(0x60);
                if !h.carry {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x579A;
            }
            0x579A => {
                b53_5810(h);
                return;
            }
            0x579E => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57A5;
            }
            0x57A5 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57AD;
            }
            0x57AD => {
                b53_5857(h);
                if h.zero {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57B2;
            }
            0x57B2 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if h.zero {
                    pc = 0x57C8;
                    continue;
                }
                pc = 0x57C0;
            }
            0x57C0 => {
                h.a = h.rd(0xC899);
                h.and(0x01);
                if h.zero {
                    pc = 0x57F1;
                    continue;
                }
                pc = 0x57C8;
            }
            0x57C8 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC03);
                b53_5d68(h);
                h.set_bc(0x01C0);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x57E5;
                    continue;
                }
                pc = 0x57D9;
            }
            0x57D9 => {
                h.set_bc(0x0020);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x57E9;
                    continue;
                }
                pc = 0x57E1;
            }
            0x57E1 => {
                h.b = 0x02;
                pc = 0x57EB;
                continue;
            }
            0x57E5 => {
                h.b = 0x2B;
                pc = 0x57EB;
                continue;
            }
            0x57E9 => {
                h.b = 0x08;
                pc = 0x57EB;
            }
            0x57EB => {
                h.a = h.rd(0xC899);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57F1;
            }
            0x57F1 => {
                b53_57f7(h);
                return;
            }
            0x57F5 => {
                pc = 0x586A;
                continue;
            }
            0x582A => {
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                h.a = 0x05;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x586A => {
                h.set_hl(0x5402);
                h.call_out(0x0010);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDCFE);
                h.and(0x70);
                if h.zero {
                    return;
                }
                pc = 0x5878;
            }
            0x5878 => {
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x588B;
                    continue;
                }
                pc = 0x587C;
            }
            0x587C => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5888;
            }
            0x5888 => {
                h.a = h.rd(0xDCFE);
                pc = 0x588B;
            }
            0x588B => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x58EA;
                    continue;
                }
                pc = 0x588F;
            }
            0x588F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x58B4;
                    continue;
                }
                pc = 0x589F;
            }
            0x589F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x58B4;
                    continue;
                }
                pc = 0x58AC;
            }
            0x58AC => {
                b53_4e33(h);
                b53_5ed9(h);
                if !h.carry {
                    pc = 0x58EA;
                    continue;
                }
                pc = 0x58B4;
            }
            0x58B4 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.d = h.a;
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.d;
                if h.zero {
                    pc = 0x58D1;
                    continue;
                }
                pc = 0x58CF;
            }
            0x58CF => {
                h.xor(0x01);
                pc = 0x58D1;
            }
            0x58D1 => {
                h.add(0x79);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6E;
                h.call_out(0x1B2C);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x58FB;
                continue;
            }
            0x58EA => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            0x58FB => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5912;
                    continue;
                }
                pc = 0x5908;
            }
            0x5908 => {
                h.a = h.rd(0xDD80);
                h.set_hl(0xDD9A);
                let v = h.rd(h.hl());
                h.and(v);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x5912;
            }
            0x5912 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5941;
                    continue;
                }
                pc = 0x5923;
            }
            0x5923 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5941;
                    continue;
                }
                pc = 0x592A;
            }
            0x592A => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                let v = h.h;
                let v = h.rl(v);
                h.h = v;
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x5941 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5978;
                    continue;
                }
                pc = 0x5946;
            }
            0x5946 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xB682);
                h.a = 0xA8;
                h.wr(0xDD6F, h.a);
                h.a = h.l;
                h.wr(0xDD70, h.a);
                h.a = h.h;
                h.wr(0xDD71, h.a);
                h.a = h.rd(0xDB88);
                h.call_out(0x2FCC);
                h.a = h.rd(0xDB8A);
                h.cp(0x51);
                if h.zero {
                    b53_5973(h);
                }
                b53_5d73(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x5978 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    pc = 0x599A;
                    continue;
                }
                pc = 0x597E;
            }
            0x597E => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x599A;
                    continue;
                }
                pc = 0x5985;
            }
            0x5985 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b53_5db1(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x599A => {
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x599E;
            }
            0x599E => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59A5;
            }
            0x59A5 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x5C);
                if h.carry {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59AC;
            }
            0x59AC => {
                h.cp(0x64);
                if !h.carry {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59B0;
            }
            0x59B0 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b53_5db1(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
            }
            0x59C3 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x59EC;
                    continue;
                }
                pc = 0x59D3;
            }
            0x59D3 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.b = h.h;
                h.c = h.l;
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59EC;
                continue;
            }
            0x59EC => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x07);
                if h.zero {
                    pc = 0x5A44;
                    continue;
                }
                pc = 0x59FA;
            }
            0x59FA => {
                h.and(0x03);
                h.c = h.a;
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                if !h.zero {
                    pc = 0x5A15;
                    continue;
                }
                pc = 0x5A07;
            }
            0x5A07 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A0F;
            }
            0x5A0F => {
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                pc = 0x5A25;
                continue;
            }
            0x5A15 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A1C;
            }
            0x5A1C => {
                let v = h.c;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5A0F;
                    continue;
                }
                pc = 0x5A20;
            }
            0x5A20 => {
                h.a = 0x0A;
                h.call_out(0x1E0D);
                pc = 0x5A25;
            }
            0x5A25 => {
                h.a = h.rd(0xDB89);
                h.set_de(0xDB42);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5A3A;
                    continue;
                }
                pc = 0x5A36;
            }
            0x5A36 => {
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                pc = 0x5A3A;
            }
            0x5A3A => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b53_5a6f(h);
                return;
            }
            0x5A44 => {
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A49;
            }
            0x5A49 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A50;
            }
            0x5A50 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x3C);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A57;
            }
            0x5A57 => {
                h.cp(0x3E);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A5B;
            }
            0x5A5B => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                let v = h.h;
                let v = h.rl(v);
                h.h = v;
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x5A6F;
            }
            0x5A6F => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x5AB4;
                    continue;
                }
                pc = 0x5A7A;
            }
            0x5A7A => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x5A89;
            }
            0x5A89 => {
                b53_4ff3(h);
                h.a = h.rd(0xDD70);
                h.l = h.a;
                h.a = h.rd(0xDD71);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0x5501);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x1B);
                if !h.zero {
                    return;
                }
                pc = 0x5AAF;
            }
            0x5AAF => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x5AB4 => {
                h.a = h.rd(0xDD6F);
                h.b = h.a;
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5AD2;
                    continue;
                }
                pc = 0x5ABC;
            }
            0x5ABC => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x5ACC;
                    continue;
                }
                pc = 0x5AC8;
            }
            0x5AC8 => {
                let v = h.b | (1 << 4);
                h.b = v;
                pc = 0x5ACE;
                continue;
            }
            0x5ACC => {
                let v = h.b & !(1 << 4);
                h.b = v;
                pc = 0x5ACE;
            }
            0x5ACE => {
                h.a = h.b;
                h.wr(0xDD6F, h.a);
                pc = 0x5AD2;
            }
            0x5AD2 => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5AEC;
                    continue;
                }
                pc = 0x5AD9;
            }
            0x5AD9 => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x5AEC;
                    continue;
                }
                pc = 0x5ADD;
            }
            0x5ADD => {
                h.set_hl(0x5501);
                h.call_out(0x0010);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.a = h.rd(0xDA80);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5AED;
                    continue;
                }
                pc = 0x5AEC;
            }
            0x5AEC => {
                return;
            }
            0x5AED => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5AF7;
            }
            0x5AF7 => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    return;
                }
                pc = 0x5AFA;
            }
            0x5AFA => {
                h.set_hl(0x5502);
                h.call_out(0x0010);
                h.set_hl(0x5F04);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x84);
                if h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B0E;
            }
            0x5B0E => {
                h.cp(0x88);
                if !h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B12;
            }
            0x5B12 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5B17;
            }
            0x5B17 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5B4C;
                    continue;
                }
                pc = 0x5B22;
            }
            0x5B22 => {
                b53_5cbc(h);
                h.a = h.rd(0xDD70);
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B32;
            }
            0x5B32 => {
                b53_5c8d(h);
                if !h.carry {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B37;
            }
            0x5B37 => {
                b53_5bc6(h);
                pc = 0x5B3A;
            }
            0x5B3A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B45;
            }
            0x5B45 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B79;
                continue;
            }
            0x5B4C => {
                h.set_hl(0x5503);
                h.call_out(0x0010);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD71);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B6A;
            }
            0x5B6A => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B6F;
            }
            0x5B6F => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B79;
                    continue;
                }
                pc = 0x5B76;
            }
            0x5B76 => {
                b53_5c07(h);
                pc = 0x5B79;
            }
            0x5B79 => {
                h.a = h.rd(0xC822);
                h.l = h.a;
                h.a = h.rd(0xC823);
                h.h = h.a;
                st.push(h.hl());
                b53_4ff3(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x24);
                if h.zero {
                    b53_5bad(h);
                }
                h.a = h.rd(0xC823);
                h.cp(0x29);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5B9D;
            }
            0x5B9D => {
                h.a = h.rd(0xC822);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5BA3;
            }
            0x5BA3 => {
                h.a = 0x6D;
                h.call_out(0x1B2C);
                pc = 0x5BA8;
            }
            0x5BA8 => {
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$527A`: reads `$DB88`, `$DB89`, `$DB8A`, `$DD6C`; writes `$DA33`, `$DB89`; calls home routines `$00:$2FA5`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_527a(h: &mut Home) {
    let mut pc: u16 = 0x527A;
    loop {
        match pc {
            0x527A => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5289;
                    continue;
                }
                pc = 0x5284;
            }
            0x5284 => {
                h.cp(0x08);
                if h.zero {
                    pc = 0x5289;
                    continue;
                }
                pc = 0x5288;
            }
            0x5288 => {
                return;
            }
            0x5289 => {
                h.set_hl(0x5806);
                h.call_out(0x0010);
                h.set_hl(0x5007);
                h.call_out(0x0010);
                h.set_hl(0x5500);
                h.call_out(0x0010);
                h.a = 0x18;
                h.wr(0xDA33, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x14);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52A1;
            }
            0x52A1 => {
                h.cp(0x24);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52A5;
            }
            0x52A5 => {
                h.cp(0x26);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52A9;
            }
            0x52A9 => {
                h.cp(0x2A);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52AD;
            }
            0x52AD => {
                h.cp(0x89);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52B1;
            }
            0x52B1 => {
                h.cp(0x80);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52B5;
            }
            0x52B5 => {
                h.cp(0x8A);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52B9;
            }
            0x52B9 => {
                h.cp(0x8B);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52BD;
            }
            0x52BD => {
                h.cp(0x8F);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52C1;
            }
            0x52C1 => {
                h.cp(0x83);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x52C5;
            }
            0x52C5 => {
                h.cp(0xA5);
                if !h.zero {
                    return;
                }
                pc = 0x52C8;
            }
            0x52C8 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    return;
                }
                pc = 0x52CF;
            }
            0x52CF => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x52E2;
            }
            0x52E2 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                pc = 0x52C8;
                continue;
            }
            _ => return,
        }
    }
}

/// `$53:$537A` (also entered at `$53:$53A9`, `$53:$5504`, `$53:$583A`, `$53:$5A6F`, `$53:$5AED`, `$53:$5B07`): reads `$C1C8`, `$C822`, `$C823`, `$C863`, `$C899`, `$C89A`, `$DA80`, `$DA82` ...; writes `$C1C8`, `$C1C9`, `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DB50`, `$DB56` ...; calls home routines `$00:$1B2C`, `$00:$1E0D`, `$00:$2F45`, `$00:$2F6C`, `$00:$2F76`, `$00:$2FA5`, `$00:$2FCC`; calls `$53:$43C5`, `$53:$44A0`, `$53:$4E33`, `$53:$4FF3`, `$53:$5091`, `$53:$5504`, `$53:$57F7`, `$53:$5810` ...; hands off to `$1B2C`, `$1E0D`, `$2F45`, `$2F6C`, `$2F76`, `$2FA5`, `$2FCC`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_537a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x537A;
    loop {
        match pc {
            0x537A => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD68);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x53A9;
                    continue;
                }
                pc = 0x5385;
            }
            0x5385 => {
                h.a = h.rd(0xDB89);
                h.c = h.a;
                pc = 0x5389;
            }
            0x5389 => {
                h.and(0x03);
                h.cp(0x02);
                if h.zero {
                    pc = 0x53A3;
                    continue;
                }
                pc = 0x538F;
            }
            0x538F => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.a = h.c;
                h.call_out(0x2FA5);
                h.a = h.c;
                if h.carry {
                    pc = 0x5389;
                    continue;
                }
                pc = 0x5397;
            }
            0x5397 => {
                h.wr(0xDB89, h.a);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x53A3 => {
                h.a = h.rd(0xDD73);
                h.wr(0xDB89, h.a);
                pc = 0x53A9;
            }
            0x53A9 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5411;
                    continue;
                }
                pc = 0x53B4;
            }
            0x53B4 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5411;
                    continue;
                }
                pc = 0x53CD;
            }
            0x53CD => {
                h.a = h.rd(0xDB89);
                h.wr(0xC1C8, h.a);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5411;
                    continue;
                }
                pc = 0x53E0;
            }
            0x53E0 => {
                h.a = h.rd(h.hl());
                h.wr(0xDD72, h.a);
                b53_5091(h);
                h.a = h.rd(0xC1C8);
                h.set_hl(0xC180);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xC190);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = 0x6C;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5411 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x541D;
            }
            0x541D => {
                h.set_hl(0x5402);
                h.call_out(0x0010);
                b53_4e33(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if h.zero {
                    pc = 0x5458;
                    continue;
                }
                pc = 0x5432;
            }
            0x5432 => {
                h.a = h.rd(0xDCFF);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5458;
                    continue;
                }
                pc = 0x5439;
            }
            0x5439 => {
                h.a = 0x05;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                b53_44a0(h);
                h.a = 0xC1;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                return;
            }
            0x5458 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x5460;
            }
            0x5460 => {
                h.a = h.rd(0xDB89);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.b = h.a;
                h.set_hl(0xDB00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x5476;
            }
            0x5476 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x547D;
            }
            0x547D => {
                h.a = h.rd(0xDB8A);
                h.cp(0x8F);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5485;
            }
            0x5485 => {
                h.a = h.b;
                h.set_hl(0xDB4A);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.rrca();
                h.rrca();
                h.and(0x03);
                h.c = h.a;
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.or(h.c);
                h.c = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x54A2;
            }
            0x54A2 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(h.hl(), h.c);
                h.b = h.a;
                h.a = h.c;
                h.sub(h.b);
                h.b = h.a;
                h.a = h.rd(0xDD69);
                h.add(h.b);
                h.wr(0xDD69, h.a);
                h.a = h.c;
                h.wr(0xDB89, h.a);
                h.b = 0x02;
                b53_5ece(h);
                b53_44a0(h);
                h.a = 0x81;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            0x54D6 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54DD;
            }
            0x54DD => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54E3;
            }
            0x54E3 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54F0;
            }
            0x54F0 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5544;
                    continue;
                }
                pc = 0x5504;
            }
            0x5504 => {
                h.a = h.b;
                h.set_hl(0xC180);
                st.push(h.bc());
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = h.rd(0xDB89);
                h.wr(0xC1C8, h.a);
                h.set_hl(0xC190);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.b;
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), h.b);
                h.a = 0x80;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x04;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5544 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                pc = 0x554D;
            }
            0x554D => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5554;
            }
            0x5554 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5594;
                    continue;
                }
                pc = 0x555B;
            }
            0x555B => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5564;
            }
            0x5564 => {
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 5);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.zero {
                    pc = 0x557A;
                    continue;
                }
                pc = 0x5576;
            }
            0x5576 => {
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5594;
                    continue;
                }
                pc = 0x557A;
            }
            0x557A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD72, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xC1C8, h.a);
                b53_5091(h);
                h.a = h.rd(0xDB61);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x558E;
            }
            0x558E => {
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5594 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x55CA;
                    continue;
                }
                pc = 0x559C;
            }
            0x559C => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55A3;
            }
            0x55A3 => {
                b53_5ca1(h);
                if h.zero {
                    pc = 0x55CA;
                    continue;
                }
                pc = 0x55A8;
            }
            0x55A8 => {
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                b53_44a0(h);
                h.a = 0x01;
                b53_5e38(h);
                h.a = 0x02;
                h.wr(0xDD6D, h.a);
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                h.a = 0x7D;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            0x55CA => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55D2;
            }
            0x55D2 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55D9;
            }
            0x55D9 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x22);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55E8;
            }
            0x55E8 => {
                h.a = 0x00;
                h.wr(0xDD6D, h.a);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x55F8;
                    continue;
                }
                pc = 0x55F1;
            }
            0x55F1 => {
                let v = h.rd(h.hl()) & !(1 << 5);
                h.wr(h.hl(), v);
                h.a = 0x07;
                h.wr(0xDD6D, h.a);
                pc = 0x55F8;
            }
            0x55F8 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if h.zero {
                    pc = 0x5605;
                    continue;
                }
                pc = 0x5602;
            }
            0x5602 => {
                h.a = h.rd(0xDB88);
                pc = 0x5605;
            }
            0x5605 => {
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.add(0x7B);
                h.a = h.a;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x04;
                b53_5e38(h);
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5622 => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x5628;
            }
            0x5628 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x5636;
                    continue;
                }
                pc = 0x562C;
            }
            0x562C => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x5630;
            }
            0x5630 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x5636;
                    continue;
                }
                pc = 0x5634;
            }
            0x5634 => {
                pc = 0x5678;
                continue;
            }
            0x5636 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x56A8;
                continue;
            }
            0x563C => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x5648;
            }
            0x5648 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x564F;
            }
            0x564F => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x565F;
            }
            0x565F => {
                b53_44a0(h);
                h.a = 0x6E;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b53_583a(h);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                return;
            }
            0x5678 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x567F;
            }
            0x567F => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x568C;
            }
            0x568C => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x56A0;
            }
            0x56A0 => {
                b53_5504(h);
                h.set_hl(0xDD6E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x56A8 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x30);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56AF;
            }
            0x56AF => {
                h.cp(0x31);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56B3;
            }
            0x56B3 => {
                h.cp(0x32);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56B7;
            }
            0x56B7 => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56BB;
            }
            0x56BB => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56BF;
            }
            0x56BF => {
                h.cp(0xAD);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56C3;
            }
            0x56C3 => {
                h.cp(0x8F);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56C7;
            }
            0x56C7 => {
                h.cp(0x89);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56CB;
            }
            0x56CB => {
                h.cp(0x8B);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56CF;
            }
            0x56CF => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56D7;
            }
            0x56D7 => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x56E1 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0xC0);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56F3;
            }
            0x56F3 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56FA;
            }
            0x56FA => {
                b53_5844(h);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56FF;
            }
            0x56FF => {
                h.a = h.rd(0xDB8A);
                h.cp(0x52);
                if h.zero {
                    pc = 0x5715;
                    continue;
                }
                pc = 0x5706;
            }
            0x5706 => {
                h.cp(0x53);
                if h.zero {
                    pc = 0x5715;
                    continue;
                }
                pc = 0x570A;
            }
            0x570A => {
                h.cp(0x14);
                if h.zero {
                    pc = 0x5746;
                    continue;
                }
                pc = 0x570E;
            }
            0x570E => {
                b53_583a(h);
                h.a = 0xBA;
                pc = 0x5731;
                continue;
            }
            0x5715 => {
                h.a = h.rd(0xDD69);
                h.cp(0x02);
                if !h.carry {
                    pc = 0x570E;
                    continue;
                }
                pc = 0x571C;
            }
            0x571C => {
                h.a = 0x00;
                h.wr(0xC1C9, h.a);
                h.a = 0x10;
                h.wr(0xDD69, h.a);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0xC2;
                pc = 0x5731;
            }
            0x5731 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b53_44a0(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                pc = 0x5746;
            }
            0x5746 => {
                return;
            }
            0x5747 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5763;
                    continue;
                }
                pc = 0x574E;
            }
            0x574E => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5763;
                    continue;
                }
                pc = 0x575B;
            }
            0x575B => {
                b53_44a0(h);
                h.a = 0xC1;
                pc = 0x582A;
                continue;
            }
            0x5763 => {
                b53_4e33(h);
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x576D;
            }
            0x576D => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5785;
                    continue;
                }
                pc = 0x577A;
            }
            0x577A => {
                h.a = h.rd(0xC899);
                h.cp(0xA0);
                if !h.carry {
                    pc = 0x5785;
                    continue;
                }
                pc = 0x5781;
            }
            0x5781 => {
                b53_5810(h);
                return;
            }
            0x5785 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if h.zero {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x5793;
            }
            0x5793 => {
                h.a = h.rd(0xC89A);
                h.cp(0x60);
                if !h.carry {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x579A;
            }
            0x579A => {
                b53_5810(h);
                return;
            }
            0x579E => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57A5;
            }
            0x57A5 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57AD;
            }
            0x57AD => {
                b53_5857(h);
                if h.zero {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57B2;
            }
            0x57B2 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if h.zero {
                    pc = 0x57C8;
                    continue;
                }
                pc = 0x57C0;
            }
            0x57C0 => {
                h.a = h.rd(0xC899);
                h.and(0x01);
                if h.zero {
                    pc = 0x57F1;
                    continue;
                }
                pc = 0x57C8;
            }
            0x57C8 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC03);
                b53_5d68(h);
                h.set_bc(0x01C0);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x57E5;
                    continue;
                }
                pc = 0x57D9;
            }
            0x57D9 => {
                h.set_bc(0x0020);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x57E9;
                    continue;
                }
                pc = 0x57E1;
            }
            0x57E1 => {
                h.b = 0x02;
                pc = 0x57EB;
                continue;
            }
            0x57E5 => {
                h.b = 0x2B;
                pc = 0x57EB;
                continue;
            }
            0x57E9 => {
                h.b = 0x08;
                pc = 0x57EB;
            }
            0x57EB => {
                h.a = h.rd(0xC899);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57F1;
            }
            0x57F1 => {
                b53_57f7(h);
                return;
            }
            0x57F5 => {
                pc = 0x586A;
                continue;
            }
            0x582A => {
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                h.a = 0x05;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x586A => {
                h.set_hl(0x5402);
                h.call_out(0x0010);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDCFE);
                h.and(0x70);
                if h.zero {
                    return;
                }
                pc = 0x5878;
            }
            0x5878 => {
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x588B;
                    continue;
                }
                pc = 0x587C;
            }
            0x587C => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5888;
            }
            0x5888 => {
                h.a = h.rd(0xDCFE);
                pc = 0x588B;
            }
            0x588B => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x58EA;
                    continue;
                }
                pc = 0x588F;
            }
            0x588F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x58B4;
                    continue;
                }
                pc = 0x589F;
            }
            0x589F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x58B4;
                    continue;
                }
                pc = 0x58AC;
            }
            0x58AC => {
                b53_4e33(h);
                b53_5ed9(h);
                if !h.carry {
                    pc = 0x58EA;
                    continue;
                }
                pc = 0x58B4;
            }
            0x58B4 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.d = h.a;
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.d;
                if h.zero {
                    pc = 0x58D1;
                    continue;
                }
                pc = 0x58CF;
            }
            0x58CF => {
                h.xor(0x01);
                pc = 0x58D1;
            }
            0x58D1 => {
                h.add(0x79);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6E;
                h.call_out(0x1B2C);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x58FB;
                continue;
            }
            0x58EA => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            0x58FB => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5912;
                    continue;
                }
                pc = 0x5908;
            }
            0x5908 => {
                h.a = h.rd(0xDD80);
                h.set_hl(0xDD9A);
                let v = h.rd(h.hl());
                h.and(v);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x5912;
            }
            0x5912 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5941;
                    continue;
                }
                pc = 0x5923;
            }
            0x5923 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5941;
                    continue;
                }
                pc = 0x592A;
            }
            0x592A => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                let v = h.h;
                let v = h.rl(v);
                h.h = v;
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x5941 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5978;
                    continue;
                }
                pc = 0x5946;
            }
            0x5946 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xB682);
                h.a = 0xA8;
                h.wr(0xDD6F, h.a);
                h.a = h.l;
                h.wr(0xDD70, h.a);
                h.a = h.h;
                h.wr(0xDD71, h.a);
                h.a = h.rd(0xDB88);
                h.call_out(0x2FCC);
                h.a = h.rd(0xDB8A);
                h.cp(0x51);
                if h.zero {
                    b53_5973(h);
                }
                b53_5d73(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x5978 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    pc = 0x599A;
                    continue;
                }
                pc = 0x597E;
            }
            0x597E => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x599A;
                    continue;
                }
                pc = 0x5985;
            }
            0x5985 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b53_5db1(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x599A => {
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x599E;
            }
            0x599E => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59A5;
            }
            0x59A5 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x5C);
                if h.carry {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59AC;
            }
            0x59AC => {
                h.cp(0x64);
                if !h.carry {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59B0;
            }
            0x59B0 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b53_5db1(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
            }
            0x59C3 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x59EC;
                    continue;
                }
                pc = 0x59D3;
            }
            0x59D3 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.b = h.h;
                h.c = h.l;
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59EC;
                continue;
            }
            0x59EC => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x07);
                if h.zero {
                    pc = 0x5A44;
                    continue;
                }
                pc = 0x59FA;
            }
            0x59FA => {
                h.and(0x03);
                h.c = h.a;
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                if !h.zero {
                    pc = 0x5A15;
                    continue;
                }
                pc = 0x5A07;
            }
            0x5A07 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A0F;
            }
            0x5A0F => {
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                pc = 0x5A25;
                continue;
            }
            0x5A15 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A1C;
            }
            0x5A1C => {
                let v = h.c;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5A0F;
                    continue;
                }
                pc = 0x5A20;
            }
            0x5A20 => {
                h.a = 0x0A;
                h.call_out(0x1E0D);
                pc = 0x5A25;
            }
            0x5A25 => {
                h.a = h.rd(0xDB89);
                h.set_de(0xDB42);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5A3A;
                    continue;
                }
                pc = 0x5A36;
            }
            0x5A36 => {
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                pc = 0x5A3A;
            }
            0x5A3A => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b53_5a6f(h);
                return;
            }
            0x5A44 => {
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A49;
            }
            0x5A49 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A50;
            }
            0x5A50 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x3C);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A57;
            }
            0x5A57 => {
                h.cp(0x3E);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A5B;
            }
            0x5A5B => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                let v = h.h;
                let v = h.rl(v);
                h.h = v;
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x5A6F;
            }
            0x5A6F => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x5AB4;
                    continue;
                }
                pc = 0x5A7A;
            }
            0x5A7A => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x5A89;
            }
            0x5A89 => {
                b53_4ff3(h);
                h.a = h.rd(0xDD70);
                h.l = h.a;
                h.a = h.rd(0xDD71);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0x5501);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x1B);
                if !h.zero {
                    return;
                }
                pc = 0x5AAF;
            }
            0x5AAF => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x5AB4 => {
                h.a = h.rd(0xDD6F);
                h.b = h.a;
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5AD2;
                    continue;
                }
                pc = 0x5ABC;
            }
            0x5ABC => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x5ACC;
                    continue;
                }
                pc = 0x5AC8;
            }
            0x5AC8 => {
                let v = h.b | (1 << 4);
                h.b = v;
                pc = 0x5ACE;
                continue;
            }
            0x5ACC => {
                let v = h.b & !(1 << 4);
                h.b = v;
                pc = 0x5ACE;
            }
            0x5ACE => {
                h.a = h.b;
                h.wr(0xDD6F, h.a);
                pc = 0x5AD2;
            }
            0x5AD2 => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5AEC;
                    continue;
                }
                pc = 0x5AD9;
            }
            0x5AD9 => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x5AEC;
                    continue;
                }
                pc = 0x5ADD;
            }
            0x5ADD => {
                h.set_hl(0x5501);
                h.call_out(0x0010);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.a = h.rd(0xDA80);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5AED;
                    continue;
                }
                pc = 0x5AEC;
            }
            0x5AEC => {
                return;
            }
            0x5AED => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5AF7;
            }
            0x5AF7 => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    return;
                }
                pc = 0x5AFA;
            }
            0x5AFA => {
                h.set_hl(0x5502);
                h.call_out(0x0010);
                h.set_hl(0x5F04);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x84);
                if h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B0E;
            }
            0x5B0E => {
                h.cp(0x88);
                if !h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B12;
            }
            0x5B12 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5B17;
            }
            0x5B17 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5B4C;
                    continue;
                }
                pc = 0x5B22;
            }
            0x5B22 => {
                b53_5cbc(h);
                h.a = h.rd(0xDD70);
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B32;
            }
            0x5B32 => {
                b53_5c8d(h);
                if !h.carry {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B37;
            }
            0x5B37 => {
                b53_5bc6(h);
                pc = 0x5B3A;
            }
            0x5B3A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B45;
            }
            0x5B45 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B79;
                continue;
            }
            0x5B4C => {
                h.set_hl(0x5503);
                h.call_out(0x0010);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD71);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B6A;
            }
            0x5B6A => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B6F;
            }
            0x5B6F => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B79;
                    continue;
                }
                pc = 0x5B76;
            }
            0x5B76 => {
                b53_5c07(h);
                pc = 0x5B79;
            }
            0x5B79 => {
                h.a = h.rd(0xC822);
                h.l = h.a;
                h.a = h.rd(0xC823);
                h.h = h.a;
                st.push(h.hl());
                b53_4ff3(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x24);
                if h.zero {
                    b53_5bad(h);
                }
                h.a = h.rd(0xC823);
                h.cp(0x29);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5B9D;
            }
            0x5B9D => {
                h.a = h.rd(0xC822);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5BA3;
            }
            0x5BA3 => {
                h.a = 0x6D;
                h.call_out(0x1B2C);
                pc = 0x5BA8;
            }
            0x5BA8 => {
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$53A9` (also entered at `$53:$5504`, `$53:$583A`, `$53:$5A6F`, `$53:$5AED`, `$53:$5B07`): reads `$C1C8`, `$C822`, `$C823`, `$C863`, `$C899`, `$C89A`, `$DA80`, `$DA82` ...; writes `$C1C8`, `$C1C9`, `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DB50`, `$DB56` ...; calls home routines `$00:$1B2C`, `$00:$1E0D`, `$00:$2F45`, `$00:$2F6C`, `$00:$2F76`, `$00:$2FA5`, `$00:$2FCC`; calls `$53:$43C5`, `$53:$44A0`, `$53:$4E33`, `$53:$4FF3`, `$53:$5091`, `$53:$5504`, `$53:$57F7`, `$53:$5810` ...; hands off to `$1B2C`, `$1E0D`, `$2F45`, `$2F6C`, `$2F76`, `$2FA5`, `$2FCC`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_53a9(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x53A9;
    loop {
        match pc {
            0x53A9 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5411;
                    continue;
                }
                pc = 0x53B4;
            }
            0x53B4 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5411;
                    continue;
                }
                pc = 0x53CD;
            }
            0x53CD => {
                h.a = h.rd(0xDB89);
                h.wr(0xC1C8, h.a);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5411;
                    continue;
                }
                pc = 0x53E0;
            }
            0x53E0 => {
                h.a = h.rd(h.hl());
                h.wr(0xDD72, h.a);
                b53_5091(h);
                h.a = h.rd(0xC1C8);
                h.set_hl(0xC180);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xC190);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = 0x6C;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5411 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x541D;
            }
            0x541D => {
                h.set_hl(0x5402);
                h.call_out(0x0010);
                b53_4e33(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if h.zero {
                    pc = 0x5458;
                    continue;
                }
                pc = 0x5432;
            }
            0x5432 => {
                h.a = h.rd(0xDCFF);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5458;
                    continue;
                }
                pc = 0x5439;
            }
            0x5439 => {
                h.a = 0x05;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                b53_44a0(h);
                h.a = 0xC1;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                return;
            }
            0x5458 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x5460;
            }
            0x5460 => {
                h.a = h.rd(0xDB89);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.b = h.a;
                h.set_hl(0xDB00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x54D6;
                    continue;
                }
                pc = 0x5476;
            }
            0x5476 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x547D;
            }
            0x547D => {
                h.a = h.rd(0xDB8A);
                h.cp(0x8F);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5485;
            }
            0x5485 => {
                h.a = h.b;
                h.set_hl(0xDB4A);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.rrca();
                h.rrca();
                h.and(0x03);
                h.c = h.a;
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.or(h.c);
                h.c = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x54A2;
            }
            0x54A2 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(h.hl(), h.c);
                h.b = h.a;
                h.a = h.c;
                h.sub(h.b);
                h.b = h.a;
                h.a = h.rd(0xDD69);
                h.add(h.b);
                h.wr(0xDD69, h.a);
                h.a = h.c;
                h.wr(0xDB89, h.a);
                h.b = 0x02;
                b53_5ece(h);
                b53_44a0(h);
                h.a = 0x81;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            0x54D6 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54DD;
            }
            0x54DD => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54E3;
            }
            0x54E3 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x554D;
                    continue;
                }
                pc = 0x54F0;
            }
            0x54F0 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5544;
                    continue;
                }
                pc = 0x5504;
            }
            0x5504 => {
                h.a = h.b;
                h.set_hl(0xC180);
                st.push(h.bc());
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = h.rd(0xDB89);
                h.wr(0xC1C8, h.a);
                h.set_hl(0xC190);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.b;
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), h.b);
                h.a = 0x80;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x04;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5544 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                pc = 0x554D;
            }
            0x554D => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5554;
            }
            0x5554 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5594;
                    continue;
                }
                pc = 0x555B;
            }
            0x555B => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x5564;
            }
            0x5564 => {
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 5);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.zero {
                    pc = 0x557A;
                    continue;
                }
                pc = 0x5576;
            }
            0x5576 => {
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5594;
                    continue;
                }
                pc = 0x557A;
            }
            0x557A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD72, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xC1C8, h.a);
                b53_5091(h);
                h.a = h.rd(0xDB61);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x558E;
            }
            0x558E => {
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5594 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x55CA;
                    continue;
                }
                pc = 0x559C;
            }
            0x559C => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55A3;
            }
            0x55A3 => {
                b53_5ca1(h);
                if h.zero {
                    pc = 0x55CA;
                    continue;
                }
                pc = 0x55A8;
            }
            0x55A8 => {
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                b53_44a0(h);
                h.a = 0x01;
                b53_5e38(h);
                h.a = 0x02;
                h.wr(0xDD6D, h.a);
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                h.a = 0x7D;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            0x55CA => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55D2;
            }
            0x55D2 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55D9;
            }
            0x55D9 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x22);
                if h.zero {
                    pc = 0x5622;
                    continue;
                }
                pc = 0x55E8;
            }
            0x55E8 => {
                h.a = 0x00;
                h.wr(0xDD6D, h.a);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x55F8;
                    continue;
                }
                pc = 0x55F1;
            }
            0x55F1 => {
                let v = h.rd(h.hl()) & !(1 << 5);
                h.wr(h.hl(), v);
                h.a = 0x07;
                h.wr(0xDD6D, h.a);
                pc = 0x55F8;
            }
            0x55F8 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if h.zero {
                    pc = 0x5605;
                    continue;
                }
                pc = 0x5602;
            }
            0x5602 => {
                h.a = h.rd(0xDB88);
                pc = 0x5605;
            }
            0x5605 => {
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.add(0x7B);
                h.a = h.a;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x04;
                b53_5e38(h);
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                return;
            }
            0x5622 => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x5628;
            }
            0x5628 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x5636;
                    continue;
                }
                pc = 0x562C;
            }
            0x562C => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x5630;
            }
            0x5630 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x5636;
                    continue;
                }
                pc = 0x5634;
            }
            0x5634 => {
                pc = 0x5678;
                continue;
            }
            0x5636 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x56A8;
                continue;
            }
            0x563C => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x5648;
            }
            0x5648 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x564F;
            }
            0x564F => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x56A8;
                    continue;
                }
                pc = 0x565F;
            }
            0x565F => {
                b53_44a0(h);
                h.a = 0x6E;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b53_583a(h);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                return;
            }
            0x5678 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x567F;
            }
            0x567F => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x568C;
            }
            0x568C => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x563C;
                    continue;
                }
                pc = 0x56A0;
            }
            0x56A0 => {
                b53_5504(h);
                h.set_hl(0xDD6E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x56A8 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x30);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56AF;
            }
            0x56AF => {
                h.cp(0x31);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56B3;
            }
            0x56B3 => {
                h.cp(0x32);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56B7;
            }
            0x56B7 => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56BB;
            }
            0x56BB => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56BF;
            }
            0x56BF => {
                h.cp(0xAD);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56C3;
            }
            0x56C3 => {
                h.cp(0x8F);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56C7;
            }
            0x56C7 => {
                h.cp(0x89);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56CB;
            }
            0x56CB => {
                h.cp(0x8B);
                if h.zero {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56CF;
            }
            0x56CF => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x56E1;
                    continue;
                }
                pc = 0x56D7;
            }
            0x56D7 => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x56E1 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0xC0);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56F3;
            }
            0x56F3 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56FA;
            }
            0x56FA => {
                b53_5844(h);
                if h.zero {
                    pc = 0x5747;
                    continue;
                }
                pc = 0x56FF;
            }
            0x56FF => {
                h.a = h.rd(0xDB8A);
                h.cp(0x52);
                if h.zero {
                    pc = 0x5715;
                    continue;
                }
                pc = 0x5706;
            }
            0x5706 => {
                h.cp(0x53);
                if h.zero {
                    pc = 0x5715;
                    continue;
                }
                pc = 0x570A;
            }
            0x570A => {
                h.cp(0x14);
                if h.zero {
                    pc = 0x5746;
                    continue;
                }
                pc = 0x570E;
            }
            0x570E => {
                b53_583a(h);
                h.a = 0xBA;
                pc = 0x5731;
                continue;
            }
            0x5715 => {
                h.a = h.rd(0xDD69);
                h.cp(0x02);
                if !h.carry {
                    pc = 0x570E;
                    continue;
                }
                pc = 0x571C;
            }
            0x571C => {
                h.a = 0x00;
                h.wr(0xC1C9, h.a);
                h.a = 0x10;
                h.wr(0xDD69, h.a);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0xC2;
                pc = 0x5731;
            }
            0x5731 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b53_44a0(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                pc = 0x5746;
            }
            0x5746 => {
                return;
            }
            0x5747 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5763;
                    continue;
                }
                pc = 0x574E;
            }
            0x574E => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5763;
                    continue;
                }
                pc = 0x575B;
            }
            0x575B => {
                b53_44a0(h);
                h.a = 0xC1;
                pc = 0x582A;
                continue;
            }
            0x5763 => {
                b53_4e33(h);
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x576D;
            }
            0x576D => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5785;
                    continue;
                }
                pc = 0x577A;
            }
            0x577A => {
                h.a = h.rd(0xC899);
                h.cp(0xA0);
                if !h.carry {
                    pc = 0x5785;
                    continue;
                }
                pc = 0x5781;
            }
            0x5781 => {
                b53_5810(h);
                return;
            }
            0x5785 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if h.zero {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x5793;
            }
            0x5793 => {
                h.a = h.rd(0xC89A);
                h.cp(0x60);
                if !h.carry {
                    pc = 0x579E;
                    continue;
                }
                pc = 0x579A;
            }
            0x579A => {
                b53_5810(h);
                return;
            }
            0x579E => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57A5;
            }
            0x57A5 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57AD;
            }
            0x57AD => {
                b53_5857(h);
                if h.zero {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57B2;
            }
            0x57B2 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if h.zero {
                    pc = 0x57C8;
                    continue;
                }
                pc = 0x57C0;
            }
            0x57C0 => {
                h.a = h.rd(0xC899);
                h.and(0x01);
                if h.zero {
                    pc = 0x57F1;
                    continue;
                }
                pc = 0x57C8;
            }
            0x57C8 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC03);
                b53_5d68(h);
                h.set_bc(0x01C0);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x57E5;
                    continue;
                }
                pc = 0x57D9;
            }
            0x57D9 => {
                h.set_bc(0x0020);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x57E9;
                    continue;
                }
                pc = 0x57E1;
            }
            0x57E1 => {
                h.b = 0x02;
                pc = 0x57EB;
                continue;
            }
            0x57E5 => {
                h.b = 0x2B;
                pc = 0x57EB;
                continue;
            }
            0x57E9 => {
                h.b = 0x08;
                pc = 0x57EB;
            }
            0x57EB => {
                h.a = h.rd(0xC899);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x57F5;
                    continue;
                }
                pc = 0x57F1;
            }
            0x57F1 => {
                b53_57f7(h);
                return;
            }
            0x57F5 => {
                pc = 0x586A;
                continue;
            }
            0x582A => {
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                h.a = 0x05;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x586A => {
                h.set_hl(0x5402);
                h.call_out(0x0010);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDCFE);
                h.and(0x70);
                if h.zero {
                    return;
                }
                pc = 0x5878;
            }
            0x5878 => {
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x588B;
                    continue;
                }
                pc = 0x587C;
            }
            0x587C => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5888;
            }
            0x5888 => {
                h.a = h.rd(0xDCFE);
                pc = 0x588B;
            }
            0x588B => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x58EA;
                    continue;
                }
                pc = 0x588F;
            }
            0x588F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x58B4;
                    continue;
                }
                pc = 0x589F;
            }
            0x589F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x58B4;
                    continue;
                }
                pc = 0x58AC;
            }
            0x58AC => {
                b53_4e33(h);
                b53_5ed9(h);
                if !h.carry {
                    pc = 0x58EA;
                    continue;
                }
                pc = 0x58B4;
            }
            0x58B4 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.d = h.a;
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.d;
                if h.zero {
                    pc = 0x58D1;
                    continue;
                }
                pc = 0x58CF;
            }
            0x58CF => {
                h.xor(0x01);
                pc = 0x58D1;
            }
            0x58D1 => {
                h.add(0x79);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6E;
                h.call_out(0x1B2C);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x58FB;
                continue;
            }
            0x58EA => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            0x58FB => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5912;
                    continue;
                }
                pc = 0x5908;
            }
            0x5908 => {
                h.a = h.rd(0xDD80);
                h.set_hl(0xDD9A);
                let v = h.rd(h.hl());
                h.and(v);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x5912;
            }
            0x5912 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5941;
                    continue;
                }
                pc = 0x5923;
            }
            0x5923 => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5941;
                    continue;
                }
                pc = 0x592A;
            }
            0x592A => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                let v = h.h;
                let v = h.rl(v);
                h.h = v;
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x5941 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5978;
                    continue;
                }
                pc = 0x5946;
            }
            0x5946 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xB682);
                h.a = 0xA8;
                h.wr(0xDD6F, h.a);
                h.a = h.l;
                h.wr(0xDD70, h.a);
                h.a = h.h;
                h.wr(0xDD71, h.a);
                h.a = h.rd(0xDB88);
                h.call_out(0x2FCC);
                h.a = h.rd(0xDB8A);
                h.cp(0x51);
                if h.zero {
                    b53_5973(h);
                }
                b53_5d73(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x5978 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    pc = 0x599A;
                    continue;
                }
                pc = 0x597E;
            }
            0x597E => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x599A;
                    continue;
                }
                pc = 0x5985;
            }
            0x5985 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b53_5db1(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
                continue;
            }
            0x599A => {
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x599E;
            }
            0x599E => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59A5;
            }
            0x59A5 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x5C);
                if h.carry {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59AC;
            }
            0x59AC => {
                h.cp(0x64);
                if !h.carry {
                    pc = 0x59C3;
                    continue;
                }
                pc = 0x59B0;
            }
            0x59B0 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b53_5db1(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59C3;
            }
            0x59C3 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x59EC;
                    continue;
                }
                pc = 0x59D3;
            }
            0x59D3 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.b = h.h;
                h.c = h.l;
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x59EC;
                continue;
            }
            0x59EC => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x07);
                if h.zero {
                    pc = 0x5A44;
                    continue;
                }
                pc = 0x59FA;
            }
            0x59FA => {
                h.and(0x03);
                h.c = h.a;
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                if !h.zero {
                    pc = 0x5A15;
                    continue;
                }
                pc = 0x5A07;
            }
            0x5A07 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A0F;
            }
            0x5A0F => {
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                pc = 0x5A25;
                continue;
            }
            0x5A15 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A1C;
            }
            0x5A1C => {
                let v = h.c;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5A0F;
                    continue;
                }
                pc = 0x5A20;
            }
            0x5A20 => {
                h.a = 0x0A;
                h.call_out(0x1E0D);
                pc = 0x5A25;
            }
            0x5A25 => {
                h.a = h.rd(0xDB89);
                h.set_de(0xDB42);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5A3A;
                    continue;
                }
                pc = 0x5A36;
            }
            0x5A36 => {
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                pc = 0x5A3A;
            }
            0x5A3A => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b53_5a6f(h);
                return;
            }
            0x5A44 => {
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A49;
            }
            0x5A49 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A50;
            }
            0x5A50 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x3C);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A57;
            }
            0x5A57 => {
                h.cp(0x3E);
                if h.zero {
                    pc = 0x5A6F;
                    continue;
                }
                pc = 0x5A5B;
            }
            0x5A5B => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                let v = h.h;
                let v = h.rl(v);
                h.h = v;
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x5A6F;
            }
            0x5A6F => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x5AB4;
                    continue;
                }
                pc = 0x5A7A;
            }
            0x5A7A => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x5A89;
            }
            0x5A89 => {
                b53_4ff3(h);
                h.a = h.rd(0xDD70);
                h.l = h.a;
                h.a = h.rd(0xDD71);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0x5501);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x1B);
                if !h.zero {
                    return;
                }
                pc = 0x5AAF;
            }
            0x5AAF => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x5AB4 => {
                h.a = h.rd(0xDD6F);
                h.b = h.a;
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5AD2;
                    continue;
                }
                pc = 0x5ABC;
            }
            0x5ABC => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x5ACC;
                    continue;
                }
                pc = 0x5AC8;
            }
            0x5AC8 => {
                let v = h.b | (1 << 4);
                h.b = v;
                pc = 0x5ACE;
                continue;
            }
            0x5ACC => {
                let v = h.b & !(1 << 4);
                h.b = v;
                pc = 0x5ACE;
            }
            0x5ACE => {
                h.a = h.b;
                h.wr(0xDD6F, h.a);
                pc = 0x5AD2;
            }
            0x5AD2 => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5AEC;
                    continue;
                }
                pc = 0x5AD9;
            }
            0x5AD9 => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x5AEC;
                    continue;
                }
                pc = 0x5ADD;
            }
            0x5ADD => {
                h.set_hl(0x5501);
                h.call_out(0x0010);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.a = h.rd(0xDA80);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5AED;
                    continue;
                }
                pc = 0x5AEC;
            }
            0x5AEC => {
                return;
            }
            0x5AED => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5AF7;
            }
            0x5AF7 => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    return;
                }
                pc = 0x5AFA;
            }
            0x5AFA => {
                h.set_hl(0x5502);
                h.call_out(0x0010);
                h.set_hl(0x5F04);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x84);
                if h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B0E;
            }
            0x5B0E => {
                h.cp(0x88);
                if !h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B12;
            }
            0x5B12 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5B17;
            }
            0x5B17 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5B4C;
                    continue;
                }
                pc = 0x5B22;
            }
            0x5B22 => {
                b53_5cbc(h);
                h.a = h.rd(0xDD70);
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B32;
            }
            0x5B32 => {
                b53_5c8d(h);
                if !h.carry {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B37;
            }
            0x5B37 => {
                b53_5bc6(h);
                pc = 0x5B3A;
            }
            0x5B3A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B45;
            }
            0x5B45 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B79;
                continue;
            }
            0x5B4C => {
                h.set_hl(0x5503);
                h.call_out(0x0010);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD71);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B6A;
            }
            0x5B6A => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B6F;
            }
            0x5B6F => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B79;
                    continue;
                }
                pc = 0x5B76;
            }
            0x5B76 => {
                b53_5c07(h);
                pc = 0x5B79;
            }
            0x5B79 => {
                h.a = h.rd(0xC822);
                h.l = h.a;
                h.a = h.rd(0xC823);
                h.h = h.a;
                st.push(h.hl());
                b53_4ff3(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x24);
                if h.zero {
                    b53_5bad(h);
                }
                h.a = h.rd(0xC823);
                h.cp(0x29);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5B9D;
            }
            0x5B9D => {
                h.a = h.rd(0xC822);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5BA3;
            }
            0x5BA3 => {
                h.a = 0x6D;
                h.call_out(0x1B2C);
                pc = 0x5BA8;
            }
            0x5BA8 => {
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5504`: reads `$DB88`, `$DB89`; writes `$C1C8`, `$C822`, `$C823`, `$DB50`, `$DB89`, `$DD6E`; calls `$53:$43C5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5504(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.b;
    h.set_hl(0xC180);
    st.push(h.bc());
    h.wr(0xDB50, h.a);
    b53_43c5(h);
    h.a = h.rd(0xDB89);
    h.wr(0xC1C8, h.a);
    h.set_hl(0xC190);
    h.wr(0xDB50, h.a);
    b53_43c5(h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    h.a = h.b;
    h.wr(0xDB89, h.a);
    h.a = h.rd(0xDB88);
    h.set_hl(0xDCED);
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), h.b);
    h.a = 0x80;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.set_hl(0x4C00);
    h.call_out(0x0010);
    h.a = 0x04;
    h.wr(0xDD6E, h.a);
}

/// `$53:$57F7`: writes `$C822`, `$C823`; calls home routines `$00:$1B2C`; calls `$53:$44A0`, `$53:$583A`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_57f7(h: &mut Home) {
    b53_44a0(h);
    h.a = 0x78;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.set_hl(0x4C00);
    h.call_out(0x0010);
    b53_583a(h);
    h.a = 0x6F;
    h.call_out(0x1B2C);
}

/// `$53:$5810` (also entered at `$53:$583A`): reads `$C863`, `$DB88`, `$DB89`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`; calls home routines `$00:$1B2C`; calls `$53:$44A0`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5810(h: &mut Home) {
    let mut pc: u16 = 0x5810;
    loop {
        match pc {
            0x5810 => {
                b53_44a0(h);
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if h.zero {
                    pc = 0x5820;
                    continue;
                }
                pc = 0x581D;
            }
            0x581D => {
                h.a = h.rd(0xDB88);
                pc = 0x5820;
            }
            0x5820 => {
                h.cp(0x04);
                if h.carry {
                    pc = 0x5828;
                    continue;
                }
                pc = 0x5824;
            }
            0x5824 => {
                h.a = 0xB6;
                pc = 0x582A;
                continue;
            }
            0x5828 => {
                h.a = 0xB7;
                pc = 0x582A;
            }
            0x582A => {
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x6F;
                h.call_out(0x1B2C);
                h.a = 0x05;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$583A`: writes `$D9ED`, `$D9EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_583a(h: &mut Home) {
    h.a = 0x05;
    h.wr(0xD9ED, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
}

/// `$53:$5844`: reads `$DB88`, `$DB8A`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5844(h: &mut Home) {
    let mut pc: u16 = 0x5844;
    loop {
        match pc {
            0x5844 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x42);
                if !h.zero {
                    return;
                }
                pc = 0x584A;
            }
            0x584A => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5857`: reads `$DB88`, `$DB8A`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5857(h: &mut Home) {
    let mut pc: u16 = 0x5857;
    loop {
        match pc {
            0x5857 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x41);
                if !h.zero {
                    return;
                }
                pc = 0x585D;
            }
            0x585D => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x03);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$58F6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_58f6(h: &mut Home) {
    h.set_hl(0xD9EE);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$53:$5973`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5973(h: &mut Home) {
    let v = h.h;
    let v = h.srl(v);
    h.h = v;
    let v = h.l;
    let v = h.rr(v);
    h.l = v;
}

/// `$53:$5A6F` (also entered at `$53:$5AED`, `$53:$5B07`): reads `$C822`, `$C823`, `$DA80`, `$DA82`, `$DB56`, `$DB57`, `$DB8A`, `$DD6F` ...; writes `$C1C9`, `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DD6F`; calls home routines `$00:$1B2C`; calls `$53:$4FF3`, `$53:$5BAD`, `$53:$5BC6`, `$53:$5C07`, `$53:$5C8D`, `$53:$5CBC`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5a6f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5A6F;
    loop {
        match pc {
            0x5A6F => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x5AB4;
                    continue;
                }
                pc = 0x5A7A;
            }
            0x5A7A => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x5A89;
            }
            0x5A89 => {
                b53_4ff3(h);
                h.a = h.rd(0xDD70);
                h.l = h.a;
                h.a = h.rd(0xDD71);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0x5501);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x1B);
                if !h.zero {
                    return;
                }
                pc = 0x5AAF;
            }
            0x5AAF => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x5AB4 => {
                h.a = h.rd(0xDD6F);
                h.b = h.a;
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5AD2;
                    continue;
                }
                pc = 0x5ABC;
            }
            0x5ABC => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x5ACC;
                    continue;
                }
                pc = 0x5AC8;
            }
            0x5AC8 => {
                let v = h.b | (1 << 4);
                h.b = v;
                pc = 0x5ACE;
                continue;
            }
            0x5ACC => {
                let v = h.b & !(1 << 4);
                h.b = v;
                pc = 0x5ACE;
            }
            0x5ACE => {
                h.a = h.b;
                h.wr(0xDD6F, h.a);
                pc = 0x5AD2;
            }
            0x5AD2 => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5AEC;
                    continue;
                }
                pc = 0x5AD9;
            }
            0x5AD9 => {
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x5AEC;
                    continue;
                }
                pc = 0x5ADD;
            }
            0x5ADD => {
                h.set_hl(0x5501);
                h.call_out(0x0010);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.a = h.rd(0xDA80);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5AED;
                    continue;
                }
                pc = 0x5AEC;
            }
            0x5AEC => {
                return;
            }
            0x5AED => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5AF7;
            }
            0x5AF7 => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    return;
                }
                pc = 0x5AFA;
            }
            0x5AFA => {
                h.set_hl(0x5502);
                h.call_out(0x0010);
                h.set_hl(0x5F04);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x84);
                if h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B0E;
            }
            0x5B0E => {
                h.cp(0x88);
                if !h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B12;
            }
            0x5B12 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5B17;
            }
            0x5B17 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5B4C;
                    continue;
                }
                pc = 0x5B22;
            }
            0x5B22 => {
                b53_5cbc(h);
                h.a = h.rd(0xDD70);
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B32;
            }
            0x5B32 => {
                b53_5c8d(h);
                if !h.carry {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B37;
            }
            0x5B37 => {
                b53_5bc6(h);
                pc = 0x5B3A;
            }
            0x5B3A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B45;
            }
            0x5B45 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B79;
                continue;
            }
            0x5B4C => {
                h.set_hl(0x5503);
                h.call_out(0x0010);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD71);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B6A;
            }
            0x5B6A => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B6F;
            }
            0x5B6F => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B79;
                    continue;
                }
                pc = 0x5B76;
            }
            0x5B76 => {
                b53_5c07(h);
                pc = 0x5B79;
            }
            0x5B79 => {
                h.a = h.rd(0xC822);
                h.l = h.a;
                h.a = h.rd(0xC823);
                h.h = h.a;
                st.push(h.hl());
                b53_4ff3(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x24);
                if h.zero {
                    b53_5bad(h);
                }
                h.a = h.rd(0xC823);
                h.cp(0x29);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5B9D;
            }
            0x5B9D => {
                h.a = h.rd(0xC822);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5BA3;
            }
            0x5BA3 => {
                h.a = 0x6D;
                h.call_out(0x1B2C);
                pc = 0x5BA8;
            }
            0x5BA8 => {
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5AED` (also entered at `$53:$5B07`): reads `$C822`, `$C823`, `$DA82`, `$DB8A`, `$DD6F`, `$DD70`, `$DD71`; writes `$C1C9`, `$C822`, `$C823`, `$D9ED`, `$D9EE`; calls home routines `$00:$1B2C`; calls `$53:$4FF3`, `$53:$5BAD`, `$53:$5BC6`, `$53:$5C07`, `$53:$5C8D`, `$53:$5CBC`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5aed(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5AED;
    loop {
        match pc {
            0x5AED => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x5AF7;
            }
            0x5AF7 => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    return;
                }
                pc = 0x5AFA;
            }
            0x5AFA => {
                h.set_hl(0x5502);
                h.call_out(0x0010);
                h.set_hl(0x5F04);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x84);
                if h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B0E;
            }
            0x5B0E => {
                h.cp(0x88);
                if !h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B12;
            }
            0x5B12 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5B17;
            }
            0x5B17 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5B4C;
                    continue;
                }
                pc = 0x5B22;
            }
            0x5B22 => {
                b53_5cbc(h);
                h.a = h.rd(0xDD70);
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B32;
            }
            0x5B32 => {
                b53_5c8d(h);
                if !h.carry {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B37;
            }
            0x5B37 => {
                b53_5bc6(h);
                pc = 0x5B3A;
            }
            0x5B3A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B45;
            }
            0x5B45 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B79;
                continue;
            }
            0x5B4C => {
                h.set_hl(0x5503);
                h.call_out(0x0010);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD71);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B6A;
            }
            0x5B6A => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B6F;
            }
            0x5B6F => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B79;
                    continue;
                }
                pc = 0x5B76;
            }
            0x5B76 => {
                b53_5c07(h);
                pc = 0x5B79;
            }
            0x5B79 => {
                h.a = h.rd(0xC822);
                h.l = h.a;
                h.a = h.rd(0xC823);
                h.h = h.a;
                st.push(h.hl());
                b53_4ff3(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x24);
                if h.zero {
                    b53_5bad(h);
                }
                h.a = h.rd(0xC823);
                h.cp(0x29);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5B9D;
            }
            0x5B9D => {
                h.a = h.rd(0xC822);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5BA3;
            }
            0x5BA3 => {
                h.a = 0x6D;
                h.call_out(0x1B2C);
                pc = 0x5BA8;
            }
            0x5BA8 => {
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5B07`: reads `$C822`, `$C823`, `$DA82`, `$DB8A`, `$DD6F`, `$DD70`, `$DD71`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`; calls home routines `$00:$1B2C`; calls `$53:$4FF3`, `$53:$5BAD`, `$53:$5BC6`, `$53:$5C07`, `$53:$5C8D`, `$53:$5CBC`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5b07(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5B07;
    loop {
        match pc {
            0x5B07 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x84);
                if h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B0E;
            }
            0x5B0E => {
                h.cp(0x88);
                if !h.carry {
                    pc = 0x5B17;
                    continue;
                }
                pc = 0x5B12;
            }
            0x5B12 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5B17;
            }
            0x5B17 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5B4C;
                    continue;
                }
                pc = 0x5B22;
            }
            0x5B22 => {
                b53_5cbc(h);
                h.a = h.rd(0xDD70);
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B32;
            }
            0x5B32 => {
                b53_5c8d(h);
                if !h.carry {
                    pc = 0x5B3A;
                    continue;
                }
                pc = 0x5B37;
            }
            0x5B37 => {
                b53_5bc6(h);
                pc = 0x5B3A;
            }
            0x5B3A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B45;
            }
            0x5B45 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B79;
                continue;
            }
            0x5B4C => {
                h.set_hl(0x5503);
                h.call_out(0x0010);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD71);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5B6F;
                    continue;
                }
                pc = 0x5B6A;
            }
            0x5B6A => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5B6F;
            }
            0x5B6F => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5B79;
                    continue;
                }
                pc = 0x5B76;
            }
            0x5B76 => {
                b53_5c07(h);
                pc = 0x5B79;
            }
            0x5B79 => {
                h.a = h.rd(0xC822);
                h.l = h.a;
                h.a = h.rd(0xC823);
                h.h = h.a;
                st.push(h.hl());
                b53_4ff3(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xC822, h.a);
                h.a = h.h;
                h.wr(0xC823, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x24);
                if h.zero {
                    b53_5bad(h);
                }
                h.a = h.rd(0xC823);
                h.cp(0x29);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5B9D;
            }
            0x5B9D => {
                h.a = h.rd(0xC822);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5BA8;
                    continue;
                }
                pc = 0x5BA3;
            }
            0x5BA3 => {
                h.a = 0x6D;
                h.call_out(0x1B2C);
                pc = 0x5BA8;
            }
            0x5BA8 => {
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5BAD`: reads `$DD72`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5bad(h: &mut Home) {
    let mut pc: u16 = 0x5BAD;
    loop {
        match pc {
            0x5BAD => {
                h.a = h.rd(0xDD72);
                h.cp(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x5BB3;
            }
            0x5BB3 => {
                h.set_hl(0xC180);
                pc = 0x5BB6;
            }
            0x5BB6 => {
                h.a = h.rd(h.hl());
                h.cp(0xF0);
                if h.zero {
                    pc = 0x5BBE;
                    continue;
                }
                pc = 0x5BBB;
            }
            0x5BBB => {
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5BB6;
                continue;
            }
            0x5BBE => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.cp(0x24);
                if !h.carry {
                    return;
                }
                pc = 0x5BC3;
            }
            0x5BC3 => {
                h.wr(h.hl(), 0xF0);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5BC6`: reads `$C823`; writes `$C823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5bc6(h: &mut Home) {
    let mut pc: u16 = 0x5BC6;
    loop {
        match pc {
            0x5BC6 => {
                h.a = h.rd(0xC823);
                h.cp(0x82);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BCD;
            }
            0x5BCD => {
                h.cp(0xCC);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BD1;
            }
            0x5BD1 => {
                h.cp(0xE8);
                if h.zero {
                    pc = 0x5BFB;
                    continue;
                }
                pc = 0x5BD5;
            }
            0x5BD5 => {
                h.cp(0x88);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BD9;
            }
            0x5BD9 => {
                h.cp(0x8A);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BDD;
            }
            0x5BDD => {
                h.cp(0x86);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BE1;
            }
            0x5BE1 => {
                h.cp(0x8E);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BE5;
            }
            0x5BE5 => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BE9;
            }
            0x5BE9 => {
                h.cp(0xB0);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BED;
            }
            0x5BED => {
                h.cp(0xB2);
                if h.zero {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BF1;
            }
            0x5BF1 => {
                h.cp(0xB5);
                if h.zero {
                    pc = 0x5C01;
                    continue;
                }
                pc = 0x5BF5;
            }
            0x5BF5 => {
                return;
            }
            0x5BF6 => {
                h.set_hl(0xC823);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5BFB => {
                h.a = 0xE3;
                h.wr(0xC823, h.a);
                return;
            }
            0x5C01 => {
                h.a = 0xD2;
                h.wr(0xC823, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5C07`: reads `$C823`, `$DB8A`; writes `$C823`; calls `$53:$5C8D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5c07(h: &mut Home) {
    let mut pc: u16 = 0x5C07;
    loop {
        match pc {
            0x5C07 => {
                h.a = h.rd(0xC823);
                h.cp(0xCA);
                if h.zero {
                    pc = 0x5C1F;
                    continue;
                }
                pc = 0x5C0E;
            }
            0x5C0E => {
                h.cp(0xC3);
                if h.zero {
                    pc = 0x5C30;
                    continue;
                }
                pc = 0x5C12;
            }
            0x5C12 => {
                h.cp(0xB6);
                if h.zero {
                    pc = 0x5C3A;
                    continue;
                }
                pc = 0x5C16;
            }
            0x5C16 => {
                h.cp(0xB8);
                if h.zero {
                    pc = 0x5C44;
                    continue;
                }
                pc = 0x5C1A;
            }
            0x5C1A => {
                h.cp(0xC9);
                if h.zero {
                    pc = 0x5C1F;
                    continue;
                }
                pc = 0x5C1E;
            }
            0x5C1E => {
                return;
            }
            0x5C1F => {
                b53_5c8d(h);
                if !h.carry {
                    return;
                }
                pc = 0x5C23;
            }
            0x5C23 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x7D);
                if h.zero {
                    pc = 0x5C6E;
                    continue;
                }
                pc = 0x5C2A;
            }
            0x5C2A => {
                h.a = 0xC7;
                h.wr(0xC823, h.a);
                return;
            }
            0x5C30 => {
                b53_5c8d(h);
                if h.carry {
                    return;
                }
                pc = 0x5C34;
            }
            0x5C34 => {
                h.a = 0xB8;
                h.wr(0xC823, h.a);
                return;
            }
            0x5C3A => {
                b53_5c8d(h);
                if !h.carry {
                    return;
                }
                pc = 0x5C3E;
            }
            0x5C3E => {
                h.a = 0xB7;
                h.wr(0xC823, h.a);
                return;
            }
            0x5C44 => {
                b53_5c8d(h);
                if !h.carry {
                    return;
                }
                pc = 0x5C48;
            }
            0x5C48 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x6B);
                if h.carry {
                    return;
                }
                pc = 0x5C4E;
            }
            0x5C4E => {
                h.cp(0x6E);
                if h.zero {
                    return;
                }
                pc = 0x5C51;
            }
            0x5C51 => {
                h.cp(0x71);
                if h.zero {
                    return;
                }
                pc = 0x5C54;
            }
            0x5C54 => {
                h.cp(0x75);
                if !h.carry {
                    return;
                }
                pc = 0x5C57;
            }
            0x5C57 => {
                h.cp(0x6E);
                if h.carry {
                    pc = 0x5C68;
                    continue;
                }
                pc = 0x5C5B;
            }
            0x5C5B => {
                h.cp(0x6F);
                if h.zero {
                    pc = 0x5C6E;
                    continue;
                }
                pc = 0x5C5F;
            }
            0x5C5F => {
                h.cp(0x70);
                if h.zero {
                    pc = 0x5C7A;
                    continue;
                }
                pc = 0x5C63;
            }
            0x5C63 => {
                h.cp(0x75);
                if h.carry {
                    pc = 0x5C74;
                    continue;
                }
                pc = 0x5C67;
            }
            0x5C67 => {
                return;
            }
            0x5C68 => {
                h.a = 0xC3;
                h.wr(0xC823, h.a);
                return;
            }
            0x5C6E => {
                h.a = 0xC4;
                h.wr(0xC823, h.a);
                return;
            }
            0x5C74 => {
                h.add(0x53);
                h.wr(0xC823, h.a);
                return;
            }
            0x5C7A => {
                h.a = 0xCA;
                h.wr(0xC823, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5C8D`: reads `$C863`, `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5c8d(h: &mut Home) {
    let mut pc: u16 = 0x5C8D;
    loop {
        match pc {
            0x5C8D => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5C9A;
                    continue;
                }
                pc = 0x5C94;
            }
            0x5C94 => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                return;
            }
            0x5C9A => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5CA1`: reads `$DB89`, `$DB8A`, `$DCFD`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5ca1(h: &mut Home) {
    let mut pc: u16 = 0x5CA1;
    loop {
        match pc {
            0x5CA1 => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    return;
                }
                pc = 0x5CA7;
            }
            0x5CA7 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x43);
                if h.zero {
                    return;
                }
                pc = 0x5CAD;
            }
            0x5CAD => {
                h.cp(0x8F);
                if h.zero {
                    return;
                }
                pc = 0x5CB0;
            }
            0x5CB0 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5CBC`: reads `$DB4C`, `$DB89`, `$DB8A`, `$DCFF`; writes `$D9F2`, `$D9F3`, `$DB4C`, `$DB4D`, `$DB4E`; calls home routines `$00:$2F45`, `$00:$2F6C`, `$00:$2FE1`, `$00:$2FEF`; hands off to `$2F45`, `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5cbc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5CBC;
    loop {
        match pc {
            0x5CBC => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    return;
                }
                pc = 0x5CC8;
            }
            0x5CC8 => {
                h.set_hl(0x5402);
                h.call_out(0x0010);
                h.a = h.rd(0xDCFF);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    return;
                }
                pc = 0x5CD2;
            }
            0x5CD2 => {
                h.a = h.rd(0xDB8A);
                h.wr(0xDB4C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDB4D, h.a);
                h.a = 0x04;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5400);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.c = h.a;
                h.b = 0x00;
                h.e = h.c;
                h.d = h.b;
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:3", h);
                let v = h.bc();
                h.add_hl(v);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:1", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x5D16;
                    continue;
                }
                pc = 0x5D01;
            }
            0x5D01 => {
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                if !h.carry {
                    pc = 0x5D14;
                    continue;
                }
                pc = 0x5D0F;
            }
            0x5D0F => {
                h.set_de(0x0000);
                pc = 0x5D16;
                continue;
            }
            0x5D14 => {
                h.b = h.h;
                h.c = h.l;
                pc = 0x5D16;
            }
            0x5D16 => {
                h.a = h.e;
                h.wr(0xD9F2, h.a);
                h.a = h.d;
                h.wr(0xD9F3, h.a);
                h.a = 0x01;
                let v = h.a;
                h.or(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5D22`: reads `$D9F2`, `$D9F3`, `$DB89`; writes `$C822`, `$C823`, `$DB4E`, `$DB4F`, `$DB50`; calls home routines `$00:$0A7C`; calls `$53:$43C5`, `$53:$5CBC`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5d22(h: &mut Home) {
    b53_5cbc(h);
    h.a = h.rd(0xD9F2);
    h.c = h.a;
    h.a = h.rd(0xD9F3);
    h.b = h.a;
    h.a = h.rd(0xDB89);
    h.set_hl(0xDBC3);
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.add(h.c);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.adc(h.b);
    h.wr(h.hl(), h.a);
    h.set_hl(0xC190);
    dispatch_home("decimal_bc_trim", h);
    h.set_hl(0xC180);
    h.a = h.l;
    h.wr(0xDB4E, h.a);
    h.a = h.h;
    h.wr(0xDB4F, h.a);
    h.a = h.rd(0xDB89);
    h.wr(0xDB50, h.a);
    b53_43c5(h);
    h.a = 0x8D;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.set_hl(0x4C00);
    h.call_out(0x0010);
}

/// `$53:$5D68`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5d68(h: &mut Home) {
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

/// `$53:$5D73`: reads `$C899`, `$C89A`; calls home routines `$00:$1E0D`, `$00:$2F45`; hands off to `$1E0D`, `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5d73(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5D73;
    loop {
        match pc {
            0x5D73 => {
                st.push(h.hl());
                h.a = 0x0A;
                h.call_out(0x1E0D);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.h;
                h.or(h.l);
                if !h.zero {
                    pc = 0x5D82;
                    continue;
                }
                pc = 0x5D7E;
            }
            0x5D7E => {
                h.h = h.d;
                h.l = h.e;
                pc = 0x5DB0;
                continue;
            }
            0x5D82 => {
                h.a = h.rd(0xC899);
                h.c = h.a;
                h.a = h.rd(0xC89A);
                h.b = h.a;
                h.and(0x03);
                h.b = h.a;
                pc = 0x5D8E;
            }
            0x5D8E => {
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x5D9B;
                    continue;
                }
                pc = 0x5D93;
            }
            0x5D93 => {
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                pc = 0x5D8E;
                continue;
            }
            0x5D9B => {
                h.h = h.d;
                h.l = h.e;
                let v = h.b;
                let v = h.srl(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                if h.carry {
                    pc = 0x5DA6;
                    continue;
                }
                pc = 0x5DA3;
            }
            0x5DA3 => {
                let v = h.bc();
                h.add_hl(v);
                pc = 0x5DB0;
                continue;
            }
            0x5DA6 => {
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                if !h.carry {
                    pc = 0x5DB0;
                    continue;
                }
                pc = 0x5DAE;
            }
            0x5DAE => {
                h.h = h.d;
                h.l = h.e;
                pc = 0x5DB0;
            }
            0x5DB0 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5DB1`: reads `$C899`, `$C89A`; calls home routines `$00:$2F45`; calls `$53:$4E33`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5db1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5DB1;
    loop {
        match pc {
            0x5DB1 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b53_4e33(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.b = h.h;
                h.c = h.l;
                let v = h.b;
                let v = h.srl(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x5DC8;
                    continue;
                }
                pc = 0x5DC6;
            }
            0x5DC6 => {
                h.c = 0x01;
                pc = 0x5DC8;
            }
            0x5DC8 => {
                st.push(h.hl());
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                pc = 0x5DD1;
            }
            0x5DD1 => {
                h.call_out(0x2F45);
                if h.carry {
                    pc = 0x5DDE;
                    continue;
                }
                pc = 0x5DD6;
            }
            0x5DD6 => {
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                pc = 0x5DD1;
                continue;
            }
            0x5DDE => {
                h.b = h.h;
                h.c = h.l;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                let v = h.h;
                let v = h.rl(v);
                h.h = v;
                let v = h.bc();
                h.add_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5DE7`: reads `$DB88`, `$DB89`, `$DD69`; writes `$DD6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5de7(h: &mut Home) {
    h.wr(0xDD6C, h.a);
    h.set_hl(0xC1C0);
    h.a = h.rd(0xDB88);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDB89);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDD69);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDB88);
    h.set_de(0xDCEC);
    let v = h.a;
    h.add(v);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.de());
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDB89);
    h.set_bc(0xDCEC);
    let v = h.a;
    h.add(v);
    h.add(h.c);
    h.c = h.a;
    h.a = 0x00;
    h.adc(h.b);
    h.b = h.a;
    h.a = h.rd(h.bc());
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.set_bc(h.bc().wrapping_add(1));
    h.a = h.rd(h.bc());
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.de());
    h.wr(h.bc(), h.a);
    h.set_bc(h.bc().wrapping_sub(1));
    h.set_de(h.de().wrapping_sub(1));
    h.a = h.rd(h.de());
    h.wr(h.bc(), h.a);
    h.a = h.rd(0xDB89);
    h.set_de(0xDD13);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.wr(h.hl(), h.a);
    h.a = 0x02;
    h.wr(h.de(), h.a);
}

/// `$53:$5E35` (also entered at `$53:$5E38`): reads `$C1C0`, `$DB4C`, `$DB88`, `$DB89`, `$DCFC`, `$DD6C`; writes `$D9ED`, `$D9EE`, `$DB88`, `$DB89`, `$DD69`; calls `$53:$5DE7`, `$53:$5EA0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5e35(h: &mut Home) {
    let mut pc: u16 = 0x5E35;
    loop {
        match pc {
            0x5E35 => {
                h.a = h.rd(0xDB4C);
                b53_5de7(h);
                h.a = h.rd(0xDB89);
                h.wr(0xDB88, h.a);
                h.a = h.rd(0xDCFC);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5E53;
                    continue;
                }
                pc = 0x5E48;
            }
            0x5E48 => {
                h.a = h.rd(0xDD6C);
                h.cp(0x04);
                if h.zero {
                    pc = 0x5E53;
                    continue;
                }
                pc = 0x5E4F;
            }
            0x5E4F => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x5E69;
                    continue;
                }
                pc = 0x5E53;
            }
            0x5E53 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xC1C0);
                h.wr(0xDB89, h.a);
                h.wr(h.hl(), h.a);
                pc = 0x5E7E;
                continue;
            }
            0x5E69 => {
                h.set_hl(0x5808);
                h.call_out(0x0010);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                pc = 0x5E7E;
            }
            0x5E7E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD69, h.a);
                h.a = 0x00;
                h.wr(0xD9ED, h.a);
                h.a = 0x02;
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD6C);
                h.cp(0x08);
                if h.zero {
                    return;
                }
                pc = 0x5E92;
            }
            0x5E92 => {
                h.cp(0x01);
                if h.zero {
                    b53_5ea0(h);
                }
                h.a = 0x01;
                h.set_hl(0xD9ED);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5E38`: reads `$C1C0`, `$DB88`, `$DB89`, `$DCFC`, `$DD6C`; writes `$D9ED`, `$D9EE`, `$DB88`, `$DB89`, `$DD69`; calls `$53:$5DE7`, `$53:$5EA0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5e38(h: &mut Home) {
    let mut pc: u16 = 0x5E38;
    loop {
        match pc {
            0x5E38 => {
                b53_5de7(h);
                h.a = h.rd(0xDB89);
                h.wr(0xDB88, h.a);
                h.a = h.rd(0xDCFC);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5E53;
                    continue;
                }
                pc = 0x5E48;
            }
            0x5E48 => {
                h.a = h.rd(0xDD6C);
                h.cp(0x04);
                if h.zero {
                    pc = 0x5E53;
                    continue;
                }
                pc = 0x5E4F;
            }
            0x5E4F => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x5E69;
                    continue;
                }
                pc = 0x5E53;
            }
            0x5E53 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xC1C0);
                h.wr(0xDB89, h.a);
                h.wr(h.hl(), h.a);
                pc = 0x5E7E;
                continue;
            }
            0x5E69 => {
                h.set_hl(0x5808);
                h.call_out(0x0010);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                pc = 0x5E7E;
            }
            0x5E7E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD69, h.a);
                h.a = 0x00;
                h.wr(0xD9ED, h.a);
                h.a = 0x02;
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDD6C);
                h.cp(0x08);
                if h.zero {
                    return;
                }
                pc = 0x5E92;
            }
            0x5E92 => {
                h.cp(0x01);
                if h.zero {
                    b53_5ea0(h);
                }
                h.a = 0x01;
                h.set_hl(0xD9ED);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5EA0`: reads `$DB88`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5ea0(h: &mut Home) {
    let mut pc: u16 = 0x5EA0;
    loop {
        match pc {
            0x5EA0 => {
                h.a = h.rd(0xDB88);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.set_hl(0xDB4A);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x03);
                if h.zero {
                    return;
                }
                pc = 0x5EB4;
            }
            0x5EB4 => {
                h.a = h.rd(h.hl());
                h.and(0xFC);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.c = h.a;
                h.b = 0x01;
                pc = 0x5EC0;
            }
            0x5EC0 => {
                h.a = h.c;
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5EC0;
                    continue;
                }
                pc = 0x5ECD;
            }
            0x5ECD => {
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5ECE`: writes `$DB89`; calls `$53:$5DE7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5ece(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.bc());
    h.a = h.b;
    b53_5de7(h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    h.a = h.c;
    h.wr(0xDB89, h.a);
}

/// `$53:$5ED9`: reads `$C86C`, `$C899`, `$DB88`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5ed9(h: &mut Home) {
    let mut pc: u16 = 0x5ED9;
    loop {
        match pc {
            0x5ED9 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5EEB;
                    continue;
                }
                pc = 0x5EDF;
            }
            0x5EDF => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5EEB;
                    continue;
                }
                pc = 0x5EE6;
            }
            0x5EE6 => {
                h.set_de(0x4102);
                pc = 0x5EEE;
                continue;
            }
            0x5EEB => {
                h.set_de(0x4025);
                pc = 0x5EEE;
            }
            0x5EEE => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDC3C);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5F0F;
                    continue;
                }
                pc = 0x5F05;
            }
            0x5F05 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x5F0F;
                    continue;
                }
                pc = 0x5F09;
            }
            0x5F09 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x5F0F;
                    continue;
                }
                pc = 0x5F0D;
            }
            0x5F0D => {
                h.a = 0x04;
                pc = 0x5F0F;
            }
            0x5F0F => {
                h.b = h.a;
                h.a = h.rd(0xC899);
                h.cp(h.b);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5F15` (also entered at `$53:$5F6E`, `$53:$5FA7`): reads `$C86C`, `$C899`, `$D9EE`, `$DB89`, `$DCFF`; writes `$C822`, `$C823`, `$D9EE`, `$DB4E`, `$DB4F`, `$DB50`; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$2F6C`; calls `$53:$43C5`, `$53:$4E33`, `$53:$5FB6`, `$53:$5FF0`, `$53:$5FFA`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5f15(h: &mut Home) {
    let mut pc: u16 = 0x5F15;
    loop {
        match pc {
            0x5F15 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x5F19);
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
            0x5F21 => {
                h.set_hl(0xD9F2);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    b53_5ffa(h);
                }
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x90);
                if h.zero {
                    pc = 0x5F66;
                    continue;
                }
                pc = 0x5F37;
            }
            0x5F37 => {
                h.a = h.rd(0xDCFF);
                let v = h.a;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5F66;
                    continue;
                }
                pc = 0x5F3E;
            }
            0x5F3E => {
                b53_4e33(h);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5F52;
                    continue;
                }
                pc = 0x5F47;
            }
            0x5F47 => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5F52;
                    continue;
                }
                pc = 0x5F4E;
            }
            0x5F4E => {
                h.b = 0x40;
                pc = 0x5F54;
                continue;
            }
            0x5F52 => {
                h.b = 0xAA;
                pc = 0x5F54;
            }
            0x5F54 => {
                h.a = h.rd(0xC899);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x5F66;
                    continue;
                }
                pc = 0x5F5A;
            }
            0x5F5A => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9F2);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x5F6E;
                    continue;
                }
                pc = 0x5F65;
            }
            0x5F65 => {
                return;
            }
            0x5F66 => {
                h.a = 0x03;
                h.wr(0xD9EE, h.a);
                b53_5ff0(h);
                return;
            }
            0x5F6E => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x5F7E;
            }
            0x5F7E => {
                h.a = h.rd(h.hl());
                h.and(0x63);
                h.wr(h.hl(), h.a);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = 0xDB;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDD13);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x03);
                return;
            }
            0x5FB6 => {
                b53_5fb6(h);
                return;
            }
            0x5FF0 => {
                b53_5ff0(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5F6E` (also entered at `$53:$5FA7`): reads `$DB89`; writes `$C822`, `$C823`, `$DB4E`, `$DB4F`, `$DB50`; calls home routines `$00:$2F6C`; calls `$53:$43C5`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5f6e(h: &mut Home) {
    let mut pc: u16 = 0x5F6E;
    loop {
        match pc {
            0x5F6E => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x5F7E;
            }
            0x5F7E => {
                h.a = h.rd(h.hl());
                h.and(0x63);
                h.wr(h.hl(), h.a);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = 0xDB;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDD13);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x03);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5FA7`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5fa7(h: &mut Home) {
    h.a = h.rd(0xDB89);
    h.set_hl(0xDD13);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), 0x03);
}

/// `$53:$5FB6` (also entered at `$53:$5FF0`): reads `$DB89`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DB4E`, `$DB4F`, `$DB50`; calls home routines `$00:$2F6C`; calls `$53:$43C5`, `$53:$5FA7`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5fb6(h: &mut Home) {
    let mut pc: u16 = 0x5FB6;
    loop {
        match pc {
            0x5FB6 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5FF0;
                    continue;
                }
                pc = 0x5FC7;
            }
            0x5FC7 => {
                h.a = h.rd(h.hl());
                h.and(0x63);
                h.wr(h.hl(), h.a);
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b53_43c5(h);
                h.a = 0xDC;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b53_5fa7(h);
                return;
            }
            0x5FF0 => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$5FF0`: writes `$D9ED`, `$D9EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5ff0(h: &mut Home) {
    h.a = 0x06;
    h.wr(0xD9ED, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
}

/// `$53:$5FFA`: reads `$DB89`, `$DD6C`, `$DD6E`; calls home routines `$00:$2F6C`, `$00:$2FA5`; hands off to `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_5ffa(h: &mut Home) {
    let mut pc: u16 = 0x5FFA;
    loop {
        match pc {
            0x5FFA => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5FFF;
            }
            0x5FFF => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6004;
            }
            0x6004 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x600B;
            }
            0x600B => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    return;
                }
                pc = 0x6017;
            }
            0x6017 => {
                h.set_hl(0x5307);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6132`: reads `$DB89`; writes `$C822`, `$C823`; calls home routines `$00:$2F6C`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6132(h: &mut Home) {
    let mut pc: u16 = 0x6132;
    loop {
        match pc {
            0x6132 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6142;
            }
            0x6142 => {
                h.wr(h.hl(), 0x00);
                h.a = 0xD9;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6152`: reads `$DB89`; writes `$C822`, `$C823`; calls home routines `$00:$2F6C`; calls `$53:$626B`, `$53:$647C`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6152(h: &mut Home) {
    let mut pc: u16 = 0x6152;
    loop {
        match pc {
            0x6152 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x616B;
                    continue;
                }
                pc = 0x6163;
            }
            0x6163 => {
                b53_647c(h);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x616B => {
                h.wr(h.hl(), 0x00);
                b53_626b(h);
                h.a = 0xAD;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$61C2`: reads `$DB89`; writes `$D9EE`, `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_61c2(h: &mut Home) {
    let mut pc: u16 = 0x61C2;
    loop {
        match pc {
            0x61C2 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x02);
                if h.zero {
                    pc = 0x61D4;
                    continue;
                }
                pc = 0x61CB;
            }
            0x61CB => {
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x61D4 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.or(0x03);
                h.wr(0xDB89, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6252`: writes `$D9EE`, `$DD72`, `$DD73`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6252(h: &mut Home) {
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD72, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD73, h.a);
}

/// `$53:$626B`: reads `$C86C`, `$DB89`; writes `$DB4C`; calls home routines `$00:$2F45`; calls `$53:$62CF`, `$53:$62DA`, `$53:$62F1`, `$53:$63C7`; hands off to `$2F45`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_626b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x626B;
    loop {
        match pc {
            0x626B => {
                h.a = h.rd(0xDB89);
                h.wr(0xDB4C, h.a);
                h.set_hl(0x510A);
                h.call_out(0x0010);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6287;
                    continue;
                }
                pc = 0x627B;
            }
            0x627B => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                if h.carry {
                    pc = 0x6287;
                    continue;
                }
                pc = 0x6282;
            }
            0x6282 => {
                b53_63c7(h);
                pc = 0x628A;
                continue;
            }
            0x6287 => {
                b53_62f1(h);
                pc = 0x628A;
            }
            0x628A => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b53_62cf(h);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBB3);
                b53_62cf(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x62AC;
                    continue;
                }
                pc = 0x62A3;
            }
            0x62A3 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b53_62da(h);
                pc = 0x62AC;
            }
            0x62AC => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBC3);
                b53_62cf(h);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBD3);
                b53_62cf(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x62CE;
                    continue;
                }
                pc = 0x62C5;
            }
            0x62C5 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBC3);
                b53_62da(h);
                pc = 0x62CE;
            }
            0x62CE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$62CF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_62cf(h: &mut Home) {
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

/// `$53:$62DA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_62da(h: &mut Home) {
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.b = h.h;
    h.c = h.l;
    h.a = h.l;
    h.add(0x10);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.bc(), h.a);
    h.set_bc(h.bc().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.wr(h.bc(), h.a);
}

/// `$53:$62F1` (also entered at `$53:$63C7`): reads `$DB89`; writes `$DA12`, `$DA13`; calls home routines `$00:$224A`, `$00:$224F`; calls `$53:$5D68`, `$53:$653B`, `$53:$6546`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_62f1(h: &mut Home) {
    let mut pc: u16 = 0x62F1;
    loop {
        match pc {
            0x62F1 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x63C7;
                    continue;
                }
                pc = 0x62FB;
            }
            0x62FB => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB13);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBB3);
                b53_653b(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB17);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBD3);
                b53_653b(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB19);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBE3);
                b53_653b(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB1B);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBF3);
                b53_653b(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB1D);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC03);
                b53_653b(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB1F);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC13);
                b53_653b(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB0C);
                dispatch_home("record_byte", h);
                h.b = h.a;
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB9B);
                b53_6546(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB25);
                dispatch_home("record_byte", h);
                h.b = h.a;
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC44);
                b53_6546(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB26);
                dispatch_home("record_byte", h);
                h.b = h.a;
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC54);
                b53_6546(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB28);
                dispatch_home("record_byte", h);
                h.b = h.a;
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC4C);
                b53_6546(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB27);
                dispatch_home("record_byte", h);
                h.b = h.a;
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC5C);
                b53_6546(h);
                return;
            }
            0x63C7 => {
                h.sub(0x04);
                h.set_hl(0xDA03);
                b53_5d68(h);
                h.a = h.l;
                h.wr(0xDA12, h.a);
                h.a = h.h;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1401);
                h.call_out(0x0010);
                h.set_hl(0xDA1C);
                h.a = h.rd(0xDB89);
                h.set_de(0xDB9B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.rd(0xDB89);
                h.b = h.a;
                h.set_de(0xDBB3);
                let v = h.a;
                h.add(v);
                h.c = h.a;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.c;
                h.set_de(0xDBD3);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.c;
                h.set_de(0xDBE3);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.c;
                h.set_de(0xDBF3);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.c;
                h.set_de(0xDC03);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.c;
                h.set_de(0xDC13);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.b;
                h.set_de(0xDC44);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.b;
                h.set_de(0xDC54);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.b;
                h.set_de(0xDC4C);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.b;
                h.set_de(0xDC5C);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$63C7`: reads `$DB89`; writes `$DA12`, `$DA13`; calls `$53:$5D68`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_63c7(h: &mut Home) {
    h.sub(0x04);
    h.set_hl(0xDA03);
    b53_5d68(h);
    h.a = h.l;
    h.wr(0xDA12, h.a);
    h.a = h.h;
    h.wr(0xDA13, h.a);
    h.set_hl(0x1401);
    h.call_out(0x0010);
    h.set_hl(0xDA1C);
    h.a = h.rd(0xDB89);
    h.set_de(0xDB9B);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.rd(0xDB89);
    h.b = h.a;
    h.set_de(0xDBB3);
    let v = h.a;
    h.add(v);
    h.c = h.a;
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.c;
    h.set_de(0xDBD3);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.c;
    h.set_de(0xDBE3);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.c;
    h.set_de(0xDBF3);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.c;
    h.set_de(0xDC03);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.c;
    h.set_de(0xDC13);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.b;
    h.set_de(0xDC44);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.b;
    h.set_de(0xDC54);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.b;
    h.set_de(0xDC4C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
    h.a = h.b;
    h.set_de(0xDC5C);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.de(), h.a);
}

/// `$53:$647C`: reads `$C86C`, `$DB89`; calls home routines `$00:$224F`; calls `$53:$64BA`, `$53:$653B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_647c(h: &mut Home) {
    let mut pc: u16 = 0x647C;
    loop {
        match pc {
            0x647C => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x648D;
                    continue;
                }
                pc = 0x6482;
            }
            0x6482 => {
                h.a = h.rd(0xDB89);
                h.cp(0x03);
                if h.carry {
                    pc = 0x648D;
                    continue;
                }
                pc = 0x6489;
            }
            0x6489 => {
                b53_64ba(h);
                return;
            }
            0x648D => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x6495;
            }
            0x6495 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB1B);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBF3);
                b53_653b(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xCB1D);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC03);
                b53_653b(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$64BA`: reads `$DB89`; writes `$DA12`, `$DA13`; calls home routines `$00:$2F6C`; calls `$53:$5D68`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_64ba(h: &mut Home) {
    let mut pc: u16 = 0x64BA;
    loop {
        match pc {
            0x64BA => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x64C2;
            }
            0x64C2 => {
                h.set_hl(0xDA03);
                b53_5d68(h);
                h.a = h.l;
                h.wr(0xDA12, h.a);
                h.a = h.h;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1401);
                h.call_out(0x0010);
                h.set_hl(0xDA25);
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.add(v);
                h.set_de(0xDC03);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.set_hl(0xDA23);
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.add(v);
                h.set_de(0xDBF3);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x3F);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$653B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_653b(h: &mut Home) {
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.c;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.b);
}

/// `$53:$6546`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6546(h: &mut Home) {
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), h.b);
}

/// `$53:$654F`: reads `$C863`; calls home routines `$00:$1577`, `$00:$1DE6`; calls `$53:$6593`; hands off to `$1577`, `$1DE6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_654f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x654F;
    loop {
        match pc {
            0x654F => {
                b53_6593(h);
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.b;
                if h.zero {
                    pc = 0x6560;
                    continue;
                }
                pc = 0x655A;
            }
            0x655A => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x6592;
                    continue;
                }
                pc = 0x655E;
            }
            0x655E => {
                pc = 0x656A;
                continue;
            }
            0x6560 => {
                h.cp(0x04);
                if h.carry {
                    pc = 0x6592;
                    continue;
                }
                pc = 0x6564;
            }
            0x6564 => {
                h.cp(0x07);
                if h.zero {
                    pc = 0x6592;
                    continue;
                }
                pc = 0x6568;
            }
            0x6568 => {
                h.sub(0x04);
                pc = 0x656A;
            }
            0x656A => {
                st.push(h.bc());
                h.set_bc(0x0240);
                h.call_out(0x1DE6);
                h.set_bc(0x9000);
                let v = h.bc();
                h.add_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                st.push(h.hl());
                h.l = h.c;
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
                h.call_out(0x1577);
                h.set_hl(0x5110);
                h.call_out(0x0010);
                h.set_hl(0x1708);
                h.call_out(0x0010);
                pc = 0x6592;
            }
            0x6592 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6593`: reads `$C81D`; writes `$FF70`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6593(h: &mut Home) {
    let mut pc: u16 = 0x6593;
    loop {
        match pc {
            0x6593 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6598;
            }
            0x6598 => {
                h.a = 0x02;
                h.wr(0xFF70, h.a);
                h.a = h.b;
                h.set_hl(0xDB00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), h.c);
                h.a = 0x00;
                h.wr(0xFF70, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$65AC`: reads `$D9EE`, `$DB56`, `$DB57`, `$DB89`, `$DD72`, `$DD73`; writes `$C822`, `$C823`, `$DB56`, `$DB57`, `$DD72`; dispatches through `rst $00` jump tables of 5 entries; calls home routines `$00:$1B2C`, `$00:$2F6C`; calls `$53:$44A0`, `$53:$4FF3`, `$53:$66A6`, `$53:$66BD`, `$53:$66D6`, `$53:$66E1`, `$53:$66E8`, `$53:$66FA`; hands off to `$1B2C`, `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_65ac(h: &mut Home) {
    let mut pc: u16 = 0x65AC;
    loop {
        match pc {
            0x65AC => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x65B0);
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
            0x65BA => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.wr(0xDD72, h.a);
                h.set_hl(0x5707);
                h.call_out(0x0010);
                h.a = h.rd(0xDD72);
                h.c = h.a;
                h.a = h.rd(0xDD73);
                h.b = h.a;
                let v = h.b;
                let v = h.srl(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                b53_66e1(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBF3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                b53_66e8(h);
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                b53_66d6(h);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x661A;
                    continue;
                }
                pc = 0x65FE;
            }
            0x65FE => {
                b53_4ff3(h);
                h.a = 0x86;
                h.wr(0xC823, h.a);
                b53_66fa(h);
                h.a = 0x72;
                h.call_out(0x1B2C);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            0x661A => {
                return;
            }
            0x661B => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.wr(0xDD72, h.a);
                h.set_hl(0x5708);
                h.call_out(0x0010);
                h.a = h.rd(0xDD72);
                h.c = h.a;
                h.a = h.rd(0xDD73);
                h.b = h.a;
                let v = h.b;
                let v = h.srl(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                b53_66e1(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC03);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                b53_66e8(h);
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                b53_66d6(h);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x667B;
                    continue;
                }
                pc = 0x665F;
            }
            0x665F => {
                b53_4ff3(h);
                h.a = 0x95;
                h.wr(0xC823, h.a);
                b53_66fa(h);
                h.a = 0x72;
                h.call_out(0x1B2C);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            0x667B => {
                return;
            }
            0x667C => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x66A5;
                    continue;
                }
                pc = 0x668D;
            }
            0x668D => {
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                b53_44a0(h);
                h.a = 0x98;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x84;
                h.call_out(0x1B2C);
                return;
            }
            0x66A5 => {
                return;
            }
            0x66A6 => {
                b53_66a6(h);
                return;
            }
            0x66BD => {
                b53_66bd(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$66A6`: reads `$DB89`; calls home routines `$00:$2F6C`, `$00:$2FA5`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_66a6(h: &mut Home) {
    let mut pc: u16 = 0x66A6;
    loop {
        match pc {
            0x66A6 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x66B1;
            }
            0x66B1 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$66BD`: writes `$D9EE`, `$DD72`, `$DD73`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_66bd(h: &mut Home) {
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0xD9ED);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD72, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD73, h.a);
}

/// `$53:$66D6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_66d6(h: &mut Home) {
    let mut pc: u16 = 0x66D6;
    loop {
        match pc {
            0x66D6 => {
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                if !h.carry {
                    return;
                }
                pc = 0x66DD;
            }
            0x66DD => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$66E1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_66e1(h: &mut Home) {
    let mut pc: u16 = 0x66E1;
    loop {
        match pc {
            0x66E1 => {
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    return;
                }
                pc = 0x66E4;
            }
            0x66E4 => {
                h.set_bc(0x0001);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$66E8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_66e8(h: &mut Home) {
    let mut pc: u16 = 0x66E8;
    loop {
        match pc {
            0x66E8 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.sub(h.c);
                h.e = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.sbc(h.b);
                h.d = h.a;
                if h.carry {
                    pc = 0x66F4;
                    continue;
                }
                pc = 0x66F0;
            }
            0x66F0 => {
                h.or(h.e);
                if h.zero {
                    pc = 0x66F4;
                    continue;
                }
                pc = 0x66F3;
            }
            0x66F3 => {
                if !h.carry {
                    return;
                }
                pc = 0x66F4;
            }
            0x66F4 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.c = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.b = h.a;
                h.set_bc(h.bc().wrapping_sub(1));
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$66FA`: reads `$DB89`; writes `$C822`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_66fa(h: &mut Home) {
    let mut pc: u16 = 0x66FA;
    loop {
        match pc {
            0x66FA => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x6705;
                    continue;
                }
                pc = 0x6701;
            }
            0x6701 => {
                h.set_hl(0xC823);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6705;
            }
            0x6705 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6866`: reads `$C86C`, `$DB56`, `$DB57`, `$DB89`; writes `$D9ED`, `$D9F0`, `$DB4C`, `$DD61`; calls `$53:$6C48`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6866(h: &mut Home) {
    let mut pc: u16 = 0x6866;
    loop {
        match pc {
            0x6866 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6887;
            }
            0x6887 => {
                h.a = h.rd(0xDB89);
                h.wr(0xDB4C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F0, h.a);
                h.set_hl(0x5103);
                h.call_out(0x0010);
                b53_6c48(h);
                if h.carry {
                    pc = 0x68AF;
                    continue;
                }
                pc = 0x689A;
            }
            0x689A => {
                h.set_hl(0x5801);
                h.call_out(0x0010);
                h.a = 0x03;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x68A8;
            }
            0x68A8 => {
                h.a = h.rd(0xDB89);
                h.wr(0xDD61, h.a);
                return;
            }
            0x68AF => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$68B4` (also entered at `$53:$68E9`): reads `$C1C8`, `$DB88`, `$DB89`, `$DD6C`; writes `$C1C8`, `$D9EE`, `$DB89`, `$DD6E`; calls `$53:$68E9`, `$53:$690E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_68b4(h: &mut Home) {
    let mut pc: u16 = 0x68B4;
    loop {
        match pc {
            0x68B4 => {
                h.a = h.rd(0xC1C8);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x68DF;
                    continue;
                }
                pc = 0x68BB;
            }
            0x68BB => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.a = h.rd(0xC1C8);
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xDB89);
                h.wr(h.hl(), h.a);
                h.a = 0xFF;
                h.wr(0xC1C8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDD6E, h.a);
                pc = 0x68DF;
            }
            0x68DF => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x68FD;
                    continue;
                }
                pc = 0x68E5;
            }
            0x68E5 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x68F1;
            }
            0x68F1 => {
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b53_690e(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x68FD => {
                h.set_hl(0x5207);
                h.call_out(0x0010);
                b53_68e9(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$68E9`: reads `$DB89`; writes `$D9EE`; calls `$53:$690E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_68e9(h: &mut Home) {
    let mut pc: u16 = 0x68E9;
    loop {
        match pc {
            0x68E9 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x68F1;
            }
            0x68F1 => {
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b53_690e(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$690E`: reads `$C863`, `$DB88`, `$DB89`, `$DCFE`, `$DD6C`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DD6D`, `$DD6E`; calls home routines `$00:$2F6C`; calls `$53:$5E38`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_690e(h: &mut Home) {
    let mut pc: u16 = 0x690E;
    loop {
        match pc {
            0x690E => {
                h.a = h.rd(0xDCFE);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    return;
                }
                pc = 0x6914;
            }
            0x6914 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x691A;
            }
            0x691A => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x22);
                if h.zero {
                    return;
                }
                pc = 0x6927;
            }
            0x6927 => {
                h.a = 0x00;
                h.wr(0xDD6D, h.a);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x6937;
                    continue;
                }
                pc = 0x6930;
            }
            0x6930 => {
                let v = h.rd(h.hl()) & !(1 << 5);
                h.wr(h.hl(), v);
                h.a = 0x07;
                h.wr(0xDD6D, h.a);
                pc = 0x6937;
            }
            0x6937 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if h.zero {
                    pc = 0x6944;
                    continue;
                }
                pc = 0x6941;
            }
            0x6941 => {
                h.a = h.rd(0xDB88);
                pc = 0x6944;
            }
            0x6944 => {
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.add(0x7B);
                h.a = h.a;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x04;
                b53_5e38(h);
                h.a = 0x02;
                h.wr(0xDD6E, h.a);
                h.a = 0x03;
                h.wr(0xD9ED, h.a);
                h.a = 0x03;
                h.wr(0xD9EE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$696B` (also entered at `$53:$6971`): reads `$C899`, `$DB56`, `$DB57`, `$DB88`, `$DB8A`, `$DD73`; writes `$C822`, `$C823`, `$DB56`, `$DB57`, `$DB89`, `$DD73`; calls home routines `$00:$1B2C`, `$00:$1E0D`, `$00:$2FA5`, `$00:$2FE8`; calls `$53:$44B5`, `$53:$4E33`, `$53:$4FFD`, `$53:$6C59`; hands off to `$1B2C`, `$1E0D`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_696b(h: &mut Home) {
    let mut pc: u16 = 0x696B;
    loop {
        match pc {
            0x696B => {
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x697C;
            }
            0x697C => {
                b53_4e33(h);
                b53_44b5(h);
                h.a = h.rd(0xDB88);
                dispatch_home("word_table_front:2", h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.a = h.rd(0xC899);
                h.cp(0x7F);
                if h.carry {
                    pc = 0x69D7;
                    continue;
                }
                pc = 0x6997;
            }
            0x6997 => {
                h.a = 0x64;
                h.call_out(0x1E0D);
                h.a = h.h;
                h.or(h.l);
                if !h.zero {
                    pc = 0x69A3;
                    continue;
                }
                pc = 0x69A0;
            }
            0x69A0 => {
                h.set_hl(0x0001);
                pc = 0x69A3;
            }
            0x69A3 => {
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.or(h.c);
                if h.zero {
                    pc = 0x69D7;
                    continue;
                }
                pc = 0x69B4;
            }
            0x69B4 => {
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                b53_4ffd(h);
                h.a = 0x85;
                h.wr(0xC823, h.a);
                h.a = 0xFF;
                h.wr(0xDD73, h.a);
                pc = 0x69F2;
                continue;
            }
            0x69CB => {
                h.a = 0xE5;
                h.wr(0xC823, h.a);
                h.a = 0xFF;
                h.wr(0xDD73, h.a);
                pc = 0x69F2;
                continue;
            }
            0x69D7 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x96);
                if h.zero {
                    pc = 0x69CB;
                    continue;
                }
                pc = 0x69DE;
            }
            0x69DE => {
                h.a = 0xFF;
                h.wr(0xDD73, h.a);
                h.a = 0xE7;
                h.wr(0xC823, h.a);
                b53_6c59(h);
                if !h.carry {
                    pc = 0x69F2;
                    continue;
                }
                pc = 0x69ED;
            }
            0x69ED => {
                h.a = 0xEA;
                h.wr(0xC823, h.a);
                pc = 0x69F2;
            }
            0x69F2 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xDD73);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x6A00;
            }
            0x6A00 => {
                h.call_out(0x1B2C);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6971`: reads `$C899`, `$DB56`, `$DB57`, `$DB88`, `$DB8A`, `$DD73`; writes `$C822`, `$C823`, `$DB56`, `$DB57`, `$DD73`; calls home routines `$00:$1B2C`, `$00:$1E0D`, `$00:$2FA5`, `$00:$2FE8`; calls `$53:$44B5`, `$53:$4E33`, `$53:$4FFD`, `$53:$6C59`; hands off to `$1B2C`, `$1E0D`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6971(h: &mut Home) {
    let mut pc: u16 = 0x6971;
    loop {
        match pc {
            0x6971 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x697C;
            }
            0x697C => {
                b53_4e33(h);
                b53_44b5(h);
                h.a = h.rd(0xDB88);
                dispatch_home("word_table_front:2", h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.a = h.rd(0xC899);
                h.cp(0x7F);
                if h.carry {
                    pc = 0x69D7;
                    continue;
                }
                pc = 0x6997;
            }
            0x6997 => {
                h.a = 0x64;
                h.call_out(0x1E0D);
                h.a = h.h;
                h.or(h.l);
                if !h.zero {
                    pc = 0x69A3;
                    continue;
                }
                pc = 0x69A0;
            }
            0x69A0 => {
                h.set_hl(0x0001);
                pc = 0x69A3;
            }
            0x69A3 => {
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.or(h.c);
                if h.zero {
                    pc = 0x69D7;
                    continue;
                }
                pc = 0x69B4;
            }
            0x69B4 => {
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                b53_4ffd(h);
                h.a = 0x85;
                h.wr(0xC823, h.a);
                h.a = 0xFF;
                h.wr(0xDD73, h.a);
                pc = 0x69F2;
                continue;
            }
            0x69CB => {
                h.a = 0xE5;
                h.wr(0xC823, h.a);
                h.a = 0xFF;
                h.wr(0xDD73, h.a);
                pc = 0x69F2;
                continue;
            }
            0x69D7 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x96);
                if h.zero {
                    pc = 0x69CB;
                    continue;
                }
                pc = 0x69DE;
            }
            0x69DE => {
                h.a = 0xFF;
                h.wr(0xDD73, h.a);
                h.a = 0xE7;
                h.wr(0xC823, h.a);
                b53_6c59(h);
                if !h.carry {
                    pc = 0x69F2;
                    continue;
                }
                pc = 0x69ED;
            }
            0x69ED => {
                h.a = 0xEA;
                h.wr(0xC823, h.a);
                pc = 0x69F2;
            }
            0x69F2 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xDD73);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x6A00;
            }
            0x6A00 => {
                h.call_out(0x1B2C);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6A04`: reads `$C86C`, `$D9ED`, `$DB56`, `$DB57`, `$DB88`, `$DB89`; writes `$D9ED`, `$D9F0`, `$DB4C`, `$DB89`, `$DD61`; calls home routines `$00:$2FA5`; calls `$53:$6C59`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6a04(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6A04;
    loop {
        match pc {
            0x6A04 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x6A39;
                    continue;
                }
                pc = 0x6A10;
            }
            0x6A10 => {
                h.set_hl(0xDBA3);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6A2A;
            }
            0x6A2A => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                pc = 0x6A39;
            }
            0x6A39 => {
                h.a = h.rd(0xDB88);
                h.wr(0xDB4C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F0, h.a);
                h.set_hl(0x5103);
                h.call_out(0x0010);
                h.a = h.rd(0xDB89);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                b53_6c59(h);
                if h.carry {
                    pc = 0x6A70;
                    continue;
                }
                pc = 0x6A56;
            }
            0x6A56 => {
                h.a = h.rd(0xD9ED);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0x5801);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6A74;
                    continue;
                }
                pc = 0x6A68;
            }
            0x6A68 => {
                h.a = h.rd(0xDB89);
                h.wr(0xDD61, h.a);
                pc = 0x6A74;
                continue;
            }
            0x6A70 => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                pc = 0x6A74;
            }
            0x6A74 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xDB89, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6A79` (also entered at `$53:$6A89`): reads `$DB88`; writes `$D9ED`, `$D9EE`, `$DD72`, `$DD73`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6a79(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDBC3);
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    let v = h.a;
    h.xor(v);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
    h.a = 0x06;
    h.wr(0xD9ED, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD72, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD73, h.a);
}

/// `$53:$6A89`: writes `$D9ED`, `$D9EE`, `$DD72`, `$DD73`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6a89(h: &mut Home) {
    h.a = 0x06;
    h.wr(0xD9ED, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD72, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDD73, h.a);
}

/// `$53:$6A9B`: reads `$D9EE`; dispatches through `rst $00` jump tables of 5 entries; calls `$53:$696B`, `$53:$6AAD`, `$53:$6ADD`, `$53:$6B53`, `$53:$6B7E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6a9b(h: &mut Home) {
    let mut pc: u16 = 0x6A9B;
    loop {
        match pc {
            0x6A9B => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6A9F);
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
            0x696B => {
                b53_696b(h);
                return;
            }
            0x6AAD => {
                b53_6aad(h);
                return;
            }
            0x6ADD => {
                b53_6add(h);
                return;
            }
            0x6B53 => {
                b53_6b53(h);
                return;
            }
            0x6B7E => {
                b53_6b7e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6AAD`: reads `$DB89`; writes `$DD73`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6aad(h: &mut Home) {
    let mut pc: u16 = 0x6AAD;
    loop {
        match pc {
            0x6AAD => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xDD73, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB88);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x6AD4;
                    continue;
                }
                pc = 0x6ABE;
            }
            0x6ABE => {
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6AD4;
                    continue;
                }
                pc = 0x6ACC;
            }
            0x6ACC => {
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x6ACF;
            }
            0x6ACF => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6AD4 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6ADD`: reads `$C863`, `$DB89`; writes `$DB5C`, `$DD73`; calls home routines `$00:$1577`, `$00:$2F6C`; calls `$53:$44A0`, `$53:$654F`, `$53:$6BC1`; hands off to `$1577`, `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6add(h: &mut Home) {
    let mut pc: u16 = 0x6ADD;
    loop {
        match pc {
            0x6ADD => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x9E;
                h.wr(0xDD73, h.a);
                b53_6bc1(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.a;
                h.xor(v);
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
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                h.b = h.a;
                if !h.zero {
                    pc = 0x6B1E;
                    continue;
                }
                pc = 0x6B18;
            }
            0x6B18 => {
                h.cp(0x03);
                if h.carry {
                    pc = 0x6B31;
                    continue;
                }
                pc = 0x6B1C;
            }
            0x6B1C => {
                pc = 0x6B22;
                continue;
            }
            0x6B1E => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x6B31;
                    continue;
                }
                pc = 0x6B22;
            }
            0x6B22 => {
                h.set_hl(0xDC3C);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.c = h.rd(h.hl());
                b53_654f(h);
                pc = 0x6B42;
                continue;
            }
            0x6B31 => {
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.set_hl(0x8DA0);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.set_de(0x5B02);
                h.call_out(0x1577);
                pc = 0x6B42;
            }
            0x6B42 => {
                h.a = 0x9E;
                h.wr(0xDD73, h.a);
                h.a = 0xFF;
                h.wr(0xDB5C, h.a);
                b53_44a0(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6B53`: reads `$C86C`, `$DB88`; writes `$DB5C`, `$DD73`; calls `$53:$44A0`, `$53:$6BC1`, `$53:$6C59`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6b53(h: &mut Home) {
    let mut pc: u16 = 0x6B53;
    loop {
        match pc {
            0x6B53 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b53_6bc1(h);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.a = 0x84;
                h.wr(0xDD73, h.a);
                b53_44a0(h);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6B72;
                    continue;
                }
                pc = 0x6B6C;
            }
            0x6B6C => {
                b53_6c59(h);
                if !h.carry {
                    return;
                }
                pc = 0x6B70;
            }
            0x6B70 => {
                pc = 0x6B78;
                continue;
            }
            0x6B72 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if !h.carry {
                    return;
                }
                pc = 0x6B78;
            }
            0x6B78 => {
                h.a = 0x70;
                h.wr(0xDB5C, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6B7E`: reads `$C86C`, `$DB5C`, `$DB88`, `$DB89`, `$DD73`; writes `$C822`, `$C823`, `$D9EE`; calls home routines `$00:$1B2C`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6b7e(h: &mut Home) {
    let mut pc: u16 = 0x6B7E;
    loop {
        match pc {
            0x6B7E => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD73);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6BB0;
                    continue;
                }
                pc = 0x6B88;
            }
            0x6B88 => {
                h.a = h.rd(0xDD73);
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xDB5C);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6BB0;
                    continue;
                }
                pc = 0x6B9D;
            }
            0x6B9D => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6BAA;
                    continue;
                }
                pc = 0x6BA3;
            }
            0x6BA3 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x6BB0;
                    continue;
                }
                pc = 0x6BAA;
            }
            0x6BAA => {
                h.a = h.rd(0xDB5C);
                h.call_out(0x1B2C);
                pc = 0x6BB0;
            }
            0x6BB0 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x6BB8;
            }
            0x6BB8 => {
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6BC1`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6bc1(h: &mut Home) {
    h.a = h.rd(0xDB89);
    h.set_hl(0xDBB3);
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.e = h.a;
    h.a = h.rd(0xDB89);
    h.set_hl(0xDBA3);
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), h.e);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.d);
}

/// `$53:$6BE2`: reads `$DB89`, `$DB8A`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$D9F0`, `$DB89`; calls home routines `$00:$2FA5`; calls `$53:$44A0`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6be2(h: &mut Home) {
    let mut pc: u16 = 0x6BE2;
    loop {
        match pc {
            0x6BE2 => {
                h.a = h.rd(0xDB89);
                h.cp(0x03);
                if h.zero {
                    pc = 0x6C3E;
                    continue;
                }
                pc = 0x6BE9;
            }
            0x6BE9 => {
                h.cp(0x06);
                if h.zero {
                    pc = 0x6C0A;
                    continue;
                }
                pc = 0x6BED;
            }
            0x6BED => {
                h.cp(0x03);
                if h.carry {
                    pc = 0x6C1B;
                    continue;
                }
                pc = 0x6BF1;
            }
            0x6BF1 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDB89, h.a);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x6BE2;
                    continue;
                }
                pc = 0x6BFA;
            }
            0x6BFA => {
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                h.a = 0x0B;
                h.wr(0xD9EE, h.a);
                h.a = 0x00;
                h.wr(0xD9F0, h.a);
                return;
            }
            0x6C0A => {
                h.a = h.rd(0xDB8A);
                h.cp(0xA4);
                if h.zero {
                    pc = 0x6C3E;
                    continue;
                }
                pc = 0x6C11;
            }
            0x6C11 => {
                h.a = 0x00;
                h.wr(0xDB89, h.a);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x6BE2;
                    continue;
                }
                pc = 0x6C1B;
            }
            0x6C1B => {
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x6C38;
                    continue;
                }
                pc = 0x6C20;
            }
            0x6C20 => {
                h.a = h.rd(0xDB89);
                b53_44a0(h);
                h.a = 0xAA;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6C38 => {
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6BE2;
                continue;
            }
            0x6C3E => {
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6C48`: reads `$C863`, `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6c48(h: &mut Home) {
    let mut pc: u16 = 0x6C48;
    loop {
        match pc {
            0x6C48 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if !h.zero {
                    pc = 0x6C55;
                    continue;
                }
                pc = 0x6C52;
            }
            0x6C52 => {
                h.cp(0x04);
                return;
            }
            0x6C55 => {
                h.cp(0x04);
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$53:$6C59`: reads `$C863`, `$DB88`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b53_6c59(h: &mut Home) {
    let mut pc: u16 = 0x6C59;
    loop {
        match pc {
            0x6C59 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB88);
                if !h.zero {
                    pc = 0x6C66;
                    continue;
                }
                pc = 0x6C63;
            }
            0x6C63 => {
                h.cp(0x04);
                return;
            }
            0x6C66 => {
                h.cp(0x04);
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b53_43c5" => b53_43c5(h),
        "b53_43c9" => b53_43c9(h),
        "b53_4416" => b53_4416(h),
        "b53_44a0" => b53_44a0(h),
        "b53_44b5" => b53_44b5(h),
        "b53_44ca" => b53_44ca(h),
        "b53_4657" => b53_4657(h),
        "b53_4799" => b53_4799(h),
        "b53_490a" => b53_490a(h),
        "b53_493d" => b53_493d(h),
        "b53_4963" => b53_4963(h),
        "b53_49dc" => b53_49dc(h),
        "b53_49e8" => b53_49e8(h),
        "b53_4a04" => b53_4a04(h),
        "b53_4a4c" => b53_4a4c(h),
        "b53_4aeb" => b53_4aeb(h),
        "b53_4b39" => b53_4b39(h),
        "b53_4b4f" => b53_4b4f(h),
        "b53_4b92" => b53_4b92(h),
        "b53_4be3" => b53_4be3(h),
        "b53_4c50" => b53_4c50(h),
        "b53_4ce5" => b53_4ce5(h),
        "b53_4cec" => b53_4cec(h),
        "b53_4d1d" => b53_4d1d(h),
        "b53_4e01" => b53_4e01(h),
        "b53_4e33" => b53_4e33(h),
        "b53_4e63" => b53_4e63(h),
        "b53_4eb1" => b53_4eb1(h),
        "b53_4ed6" => b53_4ed6(h),
        "b53_4f32" => b53_4f32(h),
        "b53_4f3f" => b53_4f3f(h),
        "b53_4f4c" => b53_4f4c(h),
        "b53_4f58" => b53_4f58(h),
        "b53_4fd2" => b53_4fd2(h),
        "b53_4fd6" => b53_4fd6(h),
        "b53_4fda" => b53_4fda(h),
        "b53_4ff3" => b53_4ff3(h),
        "b53_4ffd" => b53_4ffd(h),
        "b53_500c" => b53_500c(h),
        "b53_5091" => b53_5091(h),
        "b53_5192" => b53_5192(h),
        "b53_520c" => b53_520c(h),
        "b53_527a" => b53_527a(h),
        "b53_537a" => b53_537a(h),
        "b53_53a9" => b53_53a9(h),
        "b53_5504" => b53_5504(h),
        "b53_57f7" => b53_57f7(h),
        "b53_5810" => b53_5810(h),
        "b53_583a" => b53_583a(h),
        "b53_5844" => b53_5844(h),
        "b53_5857" => b53_5857(h),
        "b53_58f6" => b53_58f6(h),
        "b53_5973" => b53_5973(h),
        "b53_5a6f" => b53_5a6f(h),
        "b53_5aed" => b53_5aed(h),
        "b53_5b07" => b53_5b07(h),
        "b53_5bad" => b53_5bad(h),
        "b53_5bc6" => b53_5bc6(h),
        "b53_5c07" => b53_5c07(h),
        "b53_5c8d" => b53_5c8d(h),
        "b53_5ca1" => b53_5ca1(h),
        "b53_5cbc" => b53_5cbc(h),
        "b53_5d22" => b53_5d22(h),
        "b53_5d68" => b53_5d68(h),
        "b53_5d73" => b53_5d73(h),
        "b53_5db1" => b53_5db1(h),
        "b53_5de7" => b53_5de7(h),
        "b53_5e35" => b53_5e35(h),
        "b53_5e38" => b53_5e38(h),
        "b53_5ea0" => b53_5ea0(h),
        "b53_5ece" => b53_5ece(h),
        "b53_5ed9" => b53_5ed9(h),
        "b53_5f15" => b53_5f15(h),
        "b53_5f6e" => b53_5f6e(h),
        "b53_5fa7" => b53_5fa7(h),
        "b53_5fb6" => b53_5fb6(h),
        "b53_5ff0" => b53_5ff0(h),
        "b53_5ffa" => b53_5ffa(h),
        "b53_6132" => b53_6132(h),
        "b53_6152" => b53_6152(h),
        "b53_61c2" => b53_61c2(h),
        "b53_6252" => b53_6252(h),
        "b53_626b" => b53_626b(h),
        "b53_62cf" => b53_62cf(h),
        "b53_62da" => b53_62da(h),
        "b53_62f1" => b53_62f1(h),
        "b53_63c7" => b53_63c7(h),
        "b53_647c" => b53_647c(h),
        "b53_64ba" => b53_64ba(h),
        "b53_653b" => b53_653b(h),
        "b53_6546" => b53_6546(h),
        "b53_654f" => b53_654f(h),
        "b53_6593" => b53_6593(h),
        "b53_65ac" => b53_65ac(h),
        "b53_66a6" => b53_66a6(h),
        "b53_66bd" => b53_66bd(h),
        "b53_66d6" => b53_66d6(h),
        "b53_66e1" => b53_66e1(h),
        "b53_66e8" => b53_66e8(h),
        "b53_66fa" => b53_66fa(h),
        "b53_6866" => b53_6866(h),
        "b53_68b4" => b53_68b4(h),
        "b53_68e9" => b53_68e9(h),
        "b53_690e" => b53_690e(h),
        "b53_696b" => b53_696b(h),
        "b53_6971" => b53_6971(h),
        "b53_6a04" => b53_6a04(h),
        "b53_6a79" => b53_6a79(h),
        "b53_6a89" => b53_6a89(h),
        "b53_6a9b" => b53_6a9b(h),
        "b53_6aad" => b53_6aad(h),
        "b53_6add" => b53_6add(h),
        "b53_6b53" => b53_6b53(h),
        "b53_6b7e" => b53_6b7e(h),
        "b53_6bc1" => b53_6bc1(h),
        "b53_6be2" => b53_6be2(h),
        "b53_6c48" => b53_6c48(h),
        "b53_6c59" => b53_6c59(h),
        _ => return false,
    }
    true
}
