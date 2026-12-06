//! Bank `$55` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank55.py` runs each routine against the ROM bytes.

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

/// `$55:$401F`: calls `$55:$404A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_401f(h: &mut Home) {
    h.set_hl(0x4070);
    b55_404a(h);
}

/// `$55:$4026`: reads `$DB89`; calls `$55:$404A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4026(h: &mut Home) {
    let mut pc: u16 = 0x4026;
    loop {
        match pc {
            0x4026 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x402E;
            }
            0x402E => {
                h.set_hl(0x4074);
                b55_404a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$4035`: calls `$55:$404A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4035(h: &mut Home) {
    h.set_hl(0x4078);
    b55_404a(h);
}

/// `$55:$403C`: calls `$55:$404A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_403c(h: &mut Home) {
    h.set_hl(0x407C);
    b55_404a(h);
}

/// `$55:$4043`: calls `$55:$404A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4043(h: &mut Home) {
    h.set_hl(0x4080);
    b55_404a(h);
}

/// `$55:$404A`: reads `$C863`, `$DB88`, `$DB8A`; calls home routines `$00:$1B2C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_404a(h: &mut Home) {
    let mut pc: u16 = 0x404A;
    loop {
        match pc {
            0x404A => {
                h.a = h.rd(0xC863);
                h.and(0x02);
                h.b = h.a;
                h.a = h.rd(0xDB88);
                h.and(0x04);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.xor(h.b);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.a = h.rd(0xDB8A);
                h.c = h.a;
                h.b = 0x00;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x406C;
            }
            0x406C => {
                h.call_out(0x1B2C);
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$4774`: writes `$C822`, `$C823`; calls `$55:$4823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4774(h: &mut Home) {
    h.set_hl(0x97C0);
    h.set_de(0x0601);
    h.a = 0x01;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b55_4823(h);
    h.set_hl(0x8800);
    h.set_de(0x0C01);
    h.a = 0x09;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b55_4823(h);
}

/// `$55:$479B`: writes `$C822`, `$C823`; calls `$55:$4823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_479b(h: &mut Home) {
    h.set_hl(0x8850);
    h.set_de(0x1801);
    h.a = 0x03;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b55_4823(h);
}

/// `$55:$47AF`: writes `$C822`, `$C823`; calls `$55:$4823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_47af(h: &mut Home) {
    h.set_hl(0x8800);
    h.set_de(0x0501);
    h.a = 0x04;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b55_4823(h);
}

/// `$55:$47C3`: writes `$C822`, `$C823`; calls `$55:$4823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_47c3(h: &mut Home) {
    h.set_hl(0x8800);
    h.set_de(0x0501);
    h.a = 0x05;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b55_4823(h);
}

/// `$55:$47D7`: writes `$C822`, `$C823`; calls `$55:$4823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_47d7(h: &mut Home) {
    h.set_hl(0x8850);
    h.set_de(0x0601);
    h.a = 0x06;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b55_4823(h);
}

/// `$55:$47EB`: writes `$C822`, `$C823`; calls `$55:$4823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_47eb(h: &mut Home) {
    h.set_hl(0x8800);
    h.set_de(0x0B01);
    h.a = 0x02;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b55_4823(h);
}

/// `$55:$47FF`: writes `$C822`, `$C823`; calls `$55:$4823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_47ff(h: &mut Home) {
    h.set_hl(0x8860);
    h.set_de(0x0201);
    h.a = 0x07;
    h.wr(0xC823, h.a);
    h.a = 0x03;
    h.wr(0xC822, h.a);
    b55_4823(h);
}

/// `$55:$4813` (also entered at `$55:$4823`): reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls `$55:$4863`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4813(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.set_hl(0x8820);
    h.set_de(0x0701);
    h.a = 0x0A;
    h.wr(0xC823, h.a);
    h.a = 0x03;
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
    b55_4863(h);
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

/// `$55:$4823`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; calls `$55:$4863`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4823(h: &mut Home) {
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
    b55_4863(h);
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

/// `$55:$4863`: calls home routines `$00:$0609`; calls `$55:$486D`; hands off to `$0609`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4863(h: &mut Home) {
    h.set_de(0x48A9);
    b55_486d(h);
    h.call_out(0x0609);
}

/// `$55:$486D`: reads `$C827`, `$C828`; writes `$C825`, `$C826`, `$C82B`, `$C82C`, `$C82D`, `$C82E`, `$C82F`, `$C830` ...; calls `$55:$4924`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_486d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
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
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    b55_4924(h);
    h.a = h.e;
    h.wr(0xC82D, h.a);
    h.a = h.d;
    h.wr(0xC82E, h.a);
    h.a = h.e;
    h.wr(0xC831, h.a);
    h.a = h.d;
    h.wr(0xC832, h.a);
    h.a = 0x01;
    h.wr(0xC825, h.a);
    h.a = 0x00;
    h.wr(0xC826, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC839, h.a);
}

/// `$55:$4924`: reads `$4000`, `$C823`; writes `$C824`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4924(h: &mut Home) {
    h.a = h.rd(0x4000);
    h.wr(0xC824, h.a);
    h.a = h.rd(0xC823);
    h.l = h.a;
    h.h = 0x00;
    let v = h.hl();
    h.add_hl(v);
    let v = h.de();
    h.add_hl(v);
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
}

/// `$55:$4936`: writes `$C8A1`, `$C8DA`; calls home routines `$00:$098F`, `$00:$12C7`, `$00:$1AE1`; calls `$55:$496C`; hands off to `$11CB`, `$1AE1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4936(h: &mut Home) {
    h.set_hl(0x9000);
    h.set_de(0x1007);
    dispatch_home("far_store_window", h);
    h.set_hl(0x1709);
    h.call_out(0x0010);
    h.set_hl(0x170A);
    h.call_out(0x0010);
    h.set_hl(0x1708);
    h.call_out(0x0010);
    h.set_hl(0xC0A0);
    h.set_bc(0x0010);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8DA, h.a);
    b55_496c(h);
    h.a = 0x00;
    h.call_out(0x1AE1);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$55:$496C`: reads `$C88B`; dispatches through `rst $00` jump tables of 6 entries; calls `$55:$497C`, `$55:$499E`, `$55:$49E2`, `$55:$4A4F`, `$55:$4A9E`, `$55:$4ACB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_496c(h: &mut Home) {
    let mut pc: u16 = 0x496C;
    loop {
        match pc {
            0x496C => {
                h.a = h.rd(0xC88B);
                h.set_hl(0x4970);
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
            0x497C => {
                b55_497c(h);
                return;
            }
            0x499E => {
                b55_499e(h);
                return;
            }
            0x49E2 => {
                b55_49e2(h);
                return;
            }
            0x4A4F => {
                b55_4a4f(h);
                return;
            }
            0x4A9E => {
                b55_4a9e(h);
                return;
            }
            0x4ACB => {
                b55_4acb(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$497C`: writes `$C823`; calls `$55:$4B22`, `$55:$4B33`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_497c(h: &mut Home) {
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    h.set_hl(0x8800);
    h.a = 0x03;
    h.wr(0xC823, h.a);
    b55_4b22(h);
    h.set_hl(0x98A3);
    h.set_bc(0x1002);
    h.a = 0x80;
    b55_4b33(h);
}

/// `$55:$499E`: reads `$C8AD`, `$C8AE`, `$C8AF`, `$C8B0`; writes `$C822`, `$C823`; calls `$55:$4B1A`, `$55:$4B22`, `$55:$4B33`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_499e(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.a = 0x05;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    h.set_hl(0x9120);
    h.set_de(0x1006);
    h.a = 0x07;
    h.wr(0xC823, h.a);
    b55_4b1a(h);
    h.set_hl(0x8800);
    h.a = 0x08;
    h.wr(0xC823, h.a);
    b55_4b22(h);
    h.set_hl(0xC0A0);
    h.a = h.rd(0xC8AD);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC8AE);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC8AF);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC8B0);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.set_hl(0x9884);
    h.set_bc(0x1006);
    h.a = 0x12;
    b55_4b33(h);
}

/// `$55:$49E2`: writes `$C822`, `$C823`, `$C8DA`; calls home routines `$00:$12C7`, `$00:$14CF`; calls `$55:$4A47`, `$55:$4D44`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_49e2(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.a = 0x05;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    h.set_de(0x2F11);
    h.set_hl(0x8800);
    dispatch_home("lz_ram_guarded", h);
    h.set_hl(0x9800);
    h.set_bc(0x0400);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
    h.set_hl(0x9887);
    h.a = 0x80;
    h.b = 0x06;
    b55_4a47(h);
    h.set_hl(0x98A7);
    h.b = 0x06;
    b55_4a47(h);
    h.set_hl(0x98C7);
    h.b = 0x06;
    b55_4a47(h);
    h.set_hl(0x98E7);
    h.b = 0x06;
    b55_4a47(h);
    h.set_hl(0x9907);
    h.b = 0x06;
    b55_4a47(h);
    h.set_hl(0x9927);
    h.b = 0x06;
    b55_4a47(h);
    h.set_hl(0x9967);
    h.a = 0xA4;
    h.b = 0x09;
    b55_4a47(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8DA, h.a);
    b55_4d44(h);
}

/// `$55:$4A47`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4a47(h: &mut Home) {
    let mut pc: u16 = 0x4A47;
    loop {
        match pc {
            0x4A47 => {
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4A47;
                    continue;
                }
                pc = 0x4A4E;
            }
            0x4A4E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$4A4F`: reads `$C8AB`, `$C968`, `$C969`, `$CA8D`, `$CA8E`, `$CA8F`, `$CA90`; writes `$C822`, `$C823`, `$FFB7`; calls `$55:$4B1A`, `$55:$4B33`, `$55:$4ED3`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4a4f(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.a = 0x05;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    h.set_hl(0x9120);
    h.set_de(0x0A0A);
    h.a = 0x04;
    h.wr(0xC823, h.a);
    b55_4b1a(h);
    h.set_hl(0xC0A0);
    h.a = h.rd(0xC969);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC968);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xCA8D);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xCA8E);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xCA8F);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xCA90);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC8AB);
    h.wr(h.hl(), h.a);
    h.a = 0x1C;
    h.wr(0xFFB7, h.a);
    h.set_hl(0x9885);
    h.set_bc(0x0A0A);
    h.a = 0x12;
    b55_4b33(h);
    b55_4ed3(h);
}

/// `$55:$4A9E`: writes `$C0A0`, `$C0A1`, `$C822`, `$C823`; calls `$55:$4B1A`, `$55:$4B33`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4a9e(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.a = 0x05;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    h.set_hl(0x9120);
    h.set_de(0x1006);
    h.a = 0x06;
    h.wr(0xC823, h.a);
    b55_4b1a(h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC0A0, h.a);
    h.wr(0xC0A1, h.a);
    h.set_hl(0x9884);
    h.set_bc(0x1006);
    h.a = 0x12;
    b55_4b33(h);
}

/// `$55:$4ACB`: reads `$DA02`, `$DA03`, `$DA04`, `$DA05`, `$DA06`, `$DA07`, `$DA08`; writes `$C822`, `$C823`, `$FFB7`; calls `$55:$4B1A`, `$55:$4B33`, `$55:$5232`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4acb(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.a = 0x05;
    h.wr(0xC823, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
    h.set_hl(0x9120);
    h.set_de(0x0A0A);
    h.a = 0x09;
    h.wr(0xC823, h.a);
    b55_4b1a(h);
    h.set_hl(0xC0A0);
    h.a = h.rd(0xDA02);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDA03);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDA04);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDA05);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDA06);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDA07);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xDA08);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x24;
    h.wr(0xFFB7, h.a);
    h.set_hl(0x9885);
    h.set_bc(0x0A0A);
    h.a = 0x12;
    b55_4b33(h);
    b55_5232(h);
}

/// `$55:$4B1A` (also entered at `$55:$4B22`): writes `$C822`, `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4b1a(h: &mut Home) {
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
}

/// `$55:$4B22`: writes `$C822`, `$C827`, `$C828`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4b22(h: &mut Home) {
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.set_hl(0x4102);
    h.call_out(0x0010);
}

/// `$55:$4B33`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4b33(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4B33;
    loop {
        match pc {
            0x4B33 => {
                st.push(h.hl());
                h.d = h.b;
                pc = 0x4B35;
            }
            0x4B35 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4B35;
                    continue;
                }
                pc = 0x4B3A;
            }
            0x4B3A => {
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
                    pc = 0x4B33;
                    continue;
                }
                pc = 0x4B49;
            }
            0x4B49 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$4B4A`: reads `$C846`, `$C847`, `$C88B`, `$C8A4`, `$C8DA`, `$C968`, `$C969`; writes `$C88A`, `$C88B`, `$C8AB`, `$C8DA`, `$C8EA`, `$C8EB`, `$C935`, `$C968` ...; dispatches through `rst $00` jump tables of 6 entries; calls home routines `$00:$1688`, `$00:$1AB9`, `$00:$1B2C`; calls `$55:$4B82`, `$55:$4BF4`, `$55:$4D02`, `$55:$4ED3`, `$55:$4FA0`, `$55:$5116`, `$55:$5366`; hands off to `$1688`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4b4a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4B4A;
    loop {
        match pc {
            0x4B4A => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x4B72;
                    continue;
                }
                pc = 0x4B51;
            }
            0x4B51 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDF0B, h.a);
                h.wr(0xDF0C, h.a);
                h.wr(0xDF02, h.a);
                h.wr(0xDF03, h.a);
                h.wr(0xDF00, h.a);
                h.wr(0xDF01, h.a);
                h.a = 0x0B;
                h.wr(0xC88A, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC88B, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4B72 => {
                h.a = h.rd(0xC88B);
                h.set_hl(0x4B76);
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
            0x4DA4 => {
                h.a = h.rd(0xC846);
                h.and(0x08);
                if h.zero {
                    pc = 0x4E0A;
                    continue;
                }
                pc = 0x4DAB;
            }
            0x4DAB => {
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = 0x01;
                h.wr(0xC88A, h.a);
                h.a = 0x00;
                h.wr(0xC88B, h.a);
                pc = 0x4DBA;
            }
            0x4DBA => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC0A0);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xC969, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xC968, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xCA8D, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xCA8E, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xCA8F, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xCA90, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFD5, h.a);
                h.a = h.rd(h.hl());
                h.wr(0xC8AB, h.a);
                h.a = h.rd(0xC969);
                h.wr(0xC8EA, h.a);
                h.a = h.rd(0xC969);
                h.wr(0xC96C, h.a);
                h.a = h.rd(0xC968);
                h.wr(0xC96D, h.a);
                h.a = h.rd(0xC969);
                h.wr(0xC96E, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC935, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                return;
            }
            0x4E0A => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4E17;
                    continue;
                }
                pc = 0x4E11;
            }
            0x4E11 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x4E22;
                continue;
            }
            0x4E17 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4E2C;
                    continue;
                }
                pc = 0x4E1E;
            }
            0x4E1E => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                pc = 0x4E22;
            }
            0x4E22 => {
                h.and(0x07);
                h.wr(0xC8DA, h.a);
                h.a = 0x59;
                h.call_out(0x1B2C);
                pc = 0x4E2C;
            }
            0x4E2C => {
                h.a = h.rd(0xC8DA);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0xC0A0);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(0xC847);
                h.and(0x10);
                if h.zero {
                    pc = 0x4E40;
                    continue;
                }
                pc = 0x4E3D;
            }
            0x4E3D => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4E53;
                continue;
            }
            0x4E40 => {
                h.a = h.rd(0xC847);
                h.and(0x20);
                if h.zero {
                    pc = 0x4E4A;
                    continue;
                }
                pc = 0x4E47;
            }
            0x4E47 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x4E53;
                continue;
            }
            0x4E4A => {
                h.a = h.rd(0xC846);
                h.and(0x01);
                if h.zero {
                    pc = 0x4E85;
                    continue;
                }
                pc = 0x4E51;
            }
            0x4E51 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                pc = 0x4E53;
            }
            0x4E53 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DA);
                h.b = 0x02;
                h.cp(0x00);
                if h.zero {
                    b55_4ed3(h);
                }
                h.b = 0x60;
                h.cp(0x01);
                if h.zero {
                    b55_4ed3(h);
                }
                h.b = 0x04;
                h.cp(0x02);
                if h.zero {
                    b55_4ed3(h);
                }
                h.b = 0x0A;
                h.cp(0x03);
                if h.zero {
                    b55_4ed3(h);
                }
                h.b = 0x0A;
                h.cp(0x04);
                if h.zero {
                    b55_4ed3(h);
                }
                h.b = 0x0A;
                h.cp(0x05);
                if h.zero {
                    b55_4ed3(h);
                }
                pc = 0x4E85;
            }
            0x4E85 => {
                h.a = h.rd(0xC846);
                h.and(0x02);
                if h.zero {
                    pc = 0x4E93;
                    continue;
                }
                pc = 0x4E8C;
            }
            0x4E8C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC88B, h.a);
                pc = 0x4DBA;
                continue;
            }
            0x4E93 => {
                h.set_de(0xC0A0);
                h.set_hl(0x98CC);
                h.b = 0x01;
                h.c = 0x08;
                pc = 0x4E9D;
            }
            0x4E9D => {
                st.push(h.de());
                st.push(h.hl());
                st.push(h.bc());
                h.a = h.rd(0xC8DA);
                h.add(h.c);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4EBB;
                    continue;
                }
                pc = 0x4EA8;
            }
            0x4EA8 => {
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x4EBB;
                    continue;
                }
                pc = 0x4EAF;
            }
            0x4EAF => {
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                pc = 0x4EC3;
                continue;
            }
            0x4EBB => {
                h.a = h.rd(h.de());
                h.b = 0x01;
                h.c = 0x00;
                b55_5366(h);
                pc = 0x4EC3;
            }
            0x4EC3 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x4E9D;
                    continue;
                }
                pc = 0x4ED2;
            }
            0x4ED2 => {
                return;
            }
            0x4B82 => {
                b55_4b82(h);
                return;
            }
            0x4BF4 => {
                b55_4bf4(h);
                return;
            }
            0x4D02 => {
                b55_4d02(h);
                return;
            }
            0x4FA0 => {
                b55_4fa0(h);
                return;
            }
            0x5116 => {
                b55_5116(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$4B82`: reads `$C0A0`, `$C846`, `$C847`, `$C8AD`, `$C8AE`, `$C8AF`, `$C8B0`; writes `$C0A0`, `$C88B`; calls home routines `$00:$1AB9`, `$00:$1B2C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4b82(h: &mut Home) {
    let mut pc: u16 = 0x4B82;
    loop {
        match pc {
            0x4B82 => {
                h.a = h.rd(0xC847);
                h.and(0x90);
                if h.zero {
                    pc = 0x4B95;
                    continue;
                }
                pc = 0x4B89;
            }
            0x4B89 => {
                h.a = h.rd(0xC0A0);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(0x06);
                if !h.zero {
                    pc = 0x4BA6;
                    continue;
                }
                pc = 0x4B91;
            }
            0x4B91 => {
                h.a = 0x00;
                pc = 0x4BA6;
                continue;
            }
            0x4B95 => {
                h.a = h.rd(0xC847);
                h.and(0x60);
                if h.zero {
                    pc = 0x4BAE;
                    continue;
                }
                pc = 0x4B9C;
            }
            0x4B9C => {
                h.a = h.rd(0xC0A0);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4BA6;
                    continue;
                }
                pc = 0x4BA4;
            }
            0x4BA4 => {
                h.a = 0x05;
                pc = 0x4BA6;
            }
            0x4BA6 => {
                h.wr(0xC0A0, h.a);
                h.a = 0x59;
                h.call_out(0x1B2C);
                pc = 0x4BAE;
            }
            0x4BAE => {
                h.a = h.rd(0xC0A0);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.add(0xA0);
                h.set_hl(0x9922);
                h.b = 0x10;
                pc = 0x4BBA;
            }
            0x4BBA => {
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4BBA;
                    continue;
                }
                pc = 0x4BC1;
            }
            0x4BC1 => {
                h.a = h.rd(0xC846);
                h.and(0x01);
                if h.zero {
                    return;
                }
                pc = 0x4BC7;
            }
            0x4BC7 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC0A0);
                h.cp(0x05);
                if h.zero {
                    pc = 0x4BDC;
                    continue;
                }
                pc = 0x4BD3;
            }
            0x4BD3 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC88B, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4BDC => {
                h.set_hl(0xC88A);
                h.a = h.rd(0xC8AD);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC8AE);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC8AF);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xC8B0);
                h.wr(h.hl(), h.a);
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

/// `$55:$4BF4`: reads `$C0A0`, `$C846`, `$C847`, `$C899`, `$C8A4`, `$C8DA`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C8DA`, `$C8EA`, `$C8EB`, `$DA02` ...; calls home routines `$00:$12D0`, `$00:$1688`, `$00:$1AB9`, `$00:$1B2C`, `$00:$1DFB`; calls `$55:$5315`; hands off to `$12D0`, `$1688`, `$1B2C`, `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4bf4(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4BF4;
    loop {
        match pc {
            0x4BF4 => {
                h.a = h.rd(0xC846);
                h.and(0x08);
                if h.zero {
                    pc = 0x4C52;
                    continue;
                }
                pc = 0x4BFB;
            }
            0x4BFB => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDA03, h.a);
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDA05, h.a);
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDA07, h.a);
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                h.b = h.a;
                h.a = 0x03;
                h.call_out(0x1DFB);
                h.wr(0xDA02, h.a);
                h.a = 0x04;
                h.call_out(0x1688);
                h.set_hl(0xC0A0);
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
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xC88D, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EA, h.a);
                return;
            }
            0x4C52 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4C5F;
                    continue;
                }
                pc = 0x4C59;
            }
            0x4C59 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x4C6A;
                continue;
            }
            0x4C5F => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4C74;
                    continue;
                }
                pc = 0x4C66;
            }
            0x4C66 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                pc = 0x4C6A;
            }
            0x4C6A => {
                h.and(0x03);
                h.wr(0xC8DA, h.a);
                h.a = 0x59;
                h.call_out(0x1B2C);
                pc = 0x4C74;
            }
            0x4C74 => {
                h.a = h.rd(0xC8DA);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0xC0A0);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(0xC847);
                h.and(0x10);
                if h.zero {
                    pc = 0x4C88;
                    continue;
                }
                pc = 0x4C85;
            }
            0x4C85 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4C9B;
                continue;
            }
            0x4C88 => {
                h.a = h.rd(0xC847);
                h.and(0x20);
                if h.zero {
                    pc = 0x4C92;
                    continue;
                }
                pc = 0x4C8F;
            }
            0x4C8F => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x4C9B;
                continue;
            }
            0x4C92 => {
                h.a = h.rd(0xC846);
                h.and(0x01);
                if h.zero {
                    pc = 0x4CA0;
                    continue;
                }
                pc = 0x4C99;
            }
            0x4C99 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                pc = 0x4C9B;
            }
            0x4C9B => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                pc = 0x4CA0;
            }
            0x4CA0 => {
                h.a = h.rd(0xC846);
                h.and(0x02);
                if h.zero {
                    pc = 0x4CB5;
                    continue;
                }
                pc = 0x4CA7;
            }
            0x4CA7 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC88B, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4CB5 => {
                h.set_de(0xC0A0);
                h.set_hl(0x98CD);
                h.b = 0x01;
                h.c = 0x04;
                pc = 0x4CBF;
            }
            0x4CBF => {
                st.push(h.de());
                st.push(h.hl());
                st.push(h.bc());
                h.a = h.rd(0xC8DA);
                h.add(h.c);
                h.cp(0x04);
                if !h.zero {
                    pc = 0x4CDA;
                    continue;
                }
                pc = 0x4CCA;
            }
            0x4CCA => {
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x4CDA;
                    continue;
                }
                pc = 0x4CD1;
            }
            0x4CD1 => {
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                pc = 0x4CDE;
                continue;
            }
            0x4CDA => {
                h.a = h.rd(h.de());
                b55_5315(h);
                pc = 0x4CDE;
            }
            0x4CDE => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x4CBF;
                    continue;
                }
                pc = 0x4CED;
            }
            0x4CED => {
                h.a = h.rd(0xC0A0);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(0x80);
                h.set_hl(0x98C4);
                h.b = 0x08;
                pc = 0x4CFA;
            }
            0x4CFA => {
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4CFA;
                    continue;
                }
                pc = 0x4D01;
            }
            0x4D01 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$4D02` (also entered at `$55:$4D44`): reads `$C846`, `$C847`, `$C8DA`; writes `$C81E`, `$C81F`, `$C820`, `$C821`, `$C822`, `$C823`, `$C827`, `$C828` ...; calls home routines `$00:$1577`, `$00:$1B2C`; calls `$55:$5326`; hands off to `$1577`, `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4d02(h: &mut Home) {
    let mut pc: u16 = 0x4D02;
    loop {
        match pc {
            0x4D02 => {
                h.set_hl(0x9988);
                h.a = h.rd(0xC8DA);
                h.b = 0x01;
                h.c = 0x00;
                b55_5326(h);
                h.a = h.rd(0xC846);
                h.and(0x02);
                if h.zero {
                    pc = 0x4D24;
                    continue;
                }
                pc = 0x4D16;
            }
            0x4D16 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC88B, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4D24 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4D31;
                    continue;
                }
                pc = 0x4D2B;
            }
            0x4D2B => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x4D3C;
                continue;
            }
            0x4D31 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4DA3;
                    continue;
                }
                pc = 0x4D38;
            }
            0x4D38 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                pc = 0x4D3C;
            }
            0x4D3C => {
                h.wr(0xC8DA, h.a);
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DA);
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
                h.a = h.rd(0xC8DA);
                h.wr(0xC81E, h.a);
                h.a = 0x04;
                h.wr(0xC81F, h.a);
                h.set_hl(0x0087);
                h.a = h.l;
                h.wr(0xC820, h.a);
                h.a = h.h;
                h.wr(0xC821, h.a);
                h.set_hl(0x1706);
                h.call_out(0x0010);
                h.set_hl(0x1708);
                h.call_out(0x0010);
                h.a = h.rd(0xC8DA);
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_hl(0x0901);
                h.a = h.l;
                h.wr(0xC829, h.a);
                h.a = h.h;
                h.wr(0xC82A, h.a);
                h.set_hl(0x8A40);
                h.a = h.l;
                h.wr(0xC827, h.a);
                h.a = h.h;
                h.wr(0xC828, h.a);
                h.set_hl(0x5605);
                h.call_out(0x0010);
                h.set_hl(0x4102);
                h.call_out(0x0010);
                pc = 0x4DA3;
            }
            0x4DA3 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$4D44`: reads `$C8DA`; writes `$C81E`, `$C81F`, `$C820`, `$C821`, `$C822`, `$C823`, `$C827`, `$C828` ...; calls home routines `$00:$1577`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4d44(h: &mut Home) {
    h.a = h.rd(0xC8DA);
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
    h.a = h.rd(0xC8DA);
    h.wr(0xC81E, h.a);
    h.a = 0x04;
    h.wr(0xC81F, h.a);
    h.set_hl(0x0087);
    h.a = h.l;
    h.wr(0xC820, h.a);
    h.a = h.h;
    h.wr(0xC821, h.a);
    h.set_hl(0x1706);
    h.call_out(0x0010);
    h.set_hl(0x1708);
    h.call_out(0x0010);
    h.a = h.rd(0xC8DA);
    h.wr(0xC823, h.a);
    h.a = 0x05;
    h.wr(0xC822, h.a);
    h.set_hl(0x0901);
    h.a = h.l;
    h.wr(0xC829, h.a);
    h.a = h.h;
    h.wr(0xC82A, h.a);
    h.set_hl(0x8A40);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    h.set_hl(0x4102);
    h.call_out(0x0010);
}

/// `$55:$4ED3`: reads `$C0A0`, `$C0A1`, `$C0A3`, `$C0A4`, `$C0A5`, `$C8DA`; writes `$C822`, `$C823`, `$C829`, `$C82A`; calls `$55:$4F87`, `$55:$4F8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4ed3(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4ED3;
    loop {
        match pc {
            0x4ED3 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xC8DA);
                h.set_hl(0xC0A0);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4EE6;
                    continue;
                }
                pc = 0x4EE4;
            }
            0x4EE4 => {
                h.wr(h.hl(), 0x00);
                pc = 0x4EE6;
            }
            0x4EE6 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4EED;
                    continue;
                }
                pc = 0x4EEB;
            }
            0x4EEB => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.wr(h.hl(), h.b);
                pc = 0x4EED;
            }
            0x4EED => {
                h.a = h.rd(0xC0A0);
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.set_hl(0x0701);
                h.a = h.l;
                h.wr(0xC829, h.a);
                h.a = h.h;
                h.wr(0xC82A, h.a);
                h.set_hl(0x8800);
                b55_4f8f(h);
                h.a = h.rd(0xC0A0);
                h.cp(0x00);
                if h.zero {
                    pc = 0x4F14;
                    continue;
                }
                pc = 0x4F10;
            }
            0x4F10 => {
                h.a = 0x03;
                pc = 0x4F19;
                continue;
            }
            0x4F14 => {
                h.a = h.rd(0xC0A1);
                h.add(0x04);
                pc = 0x4F19;
            }
            0x4F19 => {
                h.wr(0xC823, h.a);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.set_hl(0x0701);
                h.a = h.l;
                h.wr(0xC829, h.a);
                h.a = h.h;
                h.wr(0xC82A, h.a);
                h.set_hl(0x8870);
                b55_4f8f(h);
                h.a = 0x04;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xC0A3);
                h.wr(0xC823, h.a);
                h.set_hl(0x88E0);
                b55_4f8f(h);
                h.a = h.rd(0xC0A4);
                h.wr(0xC823, h.a);
                h.set_hl(0x8950);
                b55_4f8f(h);
                h.a = h.rd(0xC0A5);
                h.wr(0xC823, h.a);
                h.set_hl(0x89C0);
                b55_4f8f(h);
                h.set_hl(0x98D0);
                h.a = 0x80;
                h.b = 0x07;
                b55_4f87(h);
                h.set_hl(0x98F0);
                h.b = 0x07;
                b55_4f87(h);
                h.set_hl(0x9930);
                h.b = 0x07;
                b55_4f87(h);
                h.set_hl(0x9950);
                h.b = 0x07;
                b55_4f87(h);
                h.set_hl(0x9970);
                h.b = 0x07;
                b55_4f87(h);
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

/// `$55:$4F87`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4f87(h: &mut Home) {
    let mut pc: u16 = 0x4F87;
    loop {
        match pc {
            0x4F87 => {
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4F87;
                    continue;
                }
                pc = 0x4F8E;
            }
            0x4F8E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$4F8F`: writes `$C827`, `$C828`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4f8f(h: &mut Home) {
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    h.set_hl(0x4102);
    h.call_out(0x0010);
}

/// `$55:$4FA0`: reads `$C0A0`, `$C0A1`, `$C846`, `$C847`, `$C8A4`, `$C8DA`; writes `$C88B`, `$C8DA`; calls home routines `$00:$1AB9`, `$00:$1AE1`, `$00:$1B2C`, `$00:$3331`; calls `$55:$5098`, `$55:$5315`; hands off to `$1AE1`, `$1B2C`, `$3331`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_4fa0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4FA0;
    loop {
        match pc {
            0x4FA0 => {
                h.a = h.rd(0xC846);
                h.and(0x08);
                if h.zero {
                    pc = 0x4FD2;
                    continue;
                }
                pc = 0x4FA7;
            }
            0x4FA7 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4FBE;
                    continue;
                }
                pc = 0x4FAD;
            }
            0x4FAD => {
                h.a = h.rd(0xC0A0);
                h.set_hl(0x50B4);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.call_out(0x1AE1);
                return;
            }
            0x4FBE => {
                h.call_out(0x3331);
                h.a = h.rd(0xC0A1);
                h.set_hl(0x50D4);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.call_out(0x1B2C);
                return;
            }
            0x4FD2 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4FDF;
                    continue;
                }
                pc = 0x4FD9;
            }
            0x4FD9 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x4FEA;
                continue;
            }
            0x4FDF => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4FF4;
                    continue;
                }
                pc = 0x4FE6;
            }
            0x4FE6 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                pc = 0x4FEA;
            }
            0x4FEA => {
                h.and(0x01);
                h.wr(0xC8DA, h.a);
                h.a = 0x59;
                h.call_out(0x1B2C);
                pc = 0x4FF4;
            }
            0x4FF4 => {
                h.a = h.rd(0xC8DA);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0xC0A0);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(0xC847);
                h.and(0x10);
                if h.zero {
                    pc = 0x5008;
                    continue;
                }
                pc = 0x5005;
            }
            0x5005 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x501B;
                continue;
            }
            0x5008 => {
                h.a = h.rd(0xC847);
                h.and(0x20);
                if h.zero {
                    pc = 0x5012;
                    continue;
                }
                pc = 0x500F;
            }
            0x500F => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x501B;
                continue;
            }
            0x5012 => {
                h.a = h.rd(0xC846);
                h.and(0x01);
                if h.zero {
                    pc = 0x5031;
                    continue;
                }
                pc = 0x5019;
            }
            0x5019 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                pc = 0x501B;
            }
            0x501B => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DA);
                h.b = 0x20;
                h.cp(0x00);
                if h.zero {
                    b55_5098(h);
                }
                h.b = 0x40;
                h.cp(0x01);
                if h.zero {
                    b55_5098(h);
                }
                pc = 0x5031;
            }
            0x5031 => {
                h.a = h.rd(0xC846);
                h.and(0x02);
                if h.zero {
                    pc = 0x5046;
                    continue;
                }
                pc = 0x5038;
            }
            0x5038 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC88B, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5046 => {
                h.set_de(0xC0A0);
                h.set_hl(0x98CA);
                h.b = 0x01;
                h.c = 0x02;
                pc = 0x5050;
            }
            0x5050 => {
                st.push(h.de());
                st.push(h.hl());
                st.push(h.bc());
                h.a = h.rd(0xC8DA);
                h.add(h.c);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x506B;
                    continue;
                }
                pc = 0x505B;
            }
            0x505B => {
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x506B;
                    continue;
                }
                pc = 0x5062;
            }
            0x5062 => {
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                pc = 0x506F;
                continue;
            }
            0x506B => {
                h.a = h.rd(h.de());
                b55_5315(h);
                pc = 0x506F;
            }
            0x506F => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                st.push(h.bc());
                h.a = h.c;
                h.set_bc(0x50D4);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x507C;
                    continue;
                }
                pc = 0x5079;
            }
            0x5079 => {
                h.set_bc(0x50B4);
                pc = 0x507C;
            }
            0x507C => {
                h.a = h.rd(h.de());
                h.add(h.c);
                h.c = h.a;
                h.a = 0x00;
                h.adc(h.b);
                h.b = h.a;
                h.a = h.rd(h.bc());
                h.set_hl(h.hl().wrapping_add(1));
                b55_5315(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x5050;
                    continue;
                }
                pc = 0x5097;
            }
            0x5097 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$5098`: reads `$C8DA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5098(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5098;
    loop {
        match pc {
            0x5098 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xC8DA);
                h.set_hl(0xC0A0);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x50AB;
                    continue;
                }
                pc = 0x50A9;
            }
            0x50A9 => {
                h.wr(h.hl(), 0x00);
                pc = 0x50AB;
            }
            0x50AB => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x50B2;
                    continue;
                }
                pc = 0x50B0;
            }
            0x50B0 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.wr(h.hl(), h.b);
                pc = 0x50B2;
            }
            0x50B2 => {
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

/// `$55:$5116`: reads `$C846`, `$C847`, `$C8A4`, `$C8DA`, `$CA8D`; writes `$C88A`, `$C88B`, `$C8DA`, `$DA02`, `$DA03`, `$DA04`, `$DA05`, `$DA06` ...; calls home routines `$00:$1688`, `$00:$1AB9`, `$00:$1B2C`; calls `$55:$5232`, `$55:$5366`, `$55:$5379`; hands off to `$1688`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5116(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5116;
    loop {
        match pc {
            0x5116 => {
                h.a = h.rd(0xC846);
                h.and(0x08);
                if h.zero {
                    pc = 0x5162;
                    continue;
                }
                pc = 0x511D;
            }
            0x511D => {
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = 0x02;
                h.wr(0xC88A, h.a);
                h.a = 0x00;
                h.wr(0xC88B, h.a);
                b55_5379(h);
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5139;
                    continue;
                }
                pc = 0x5135;
            }
            0x5135 => {
                h.set_hl(0xCA8D);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5139;
            }
            0x5139 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC0A0);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDA02, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDA03, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDA04, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDA05, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDA06, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDA07, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDA08, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5162 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x516F;
                    continue;
                }
                pc = 0x5169;
            }
            0x5169 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x517A;
                continue;
            }
            0x516F => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5184;
                    continue;
                }
                pc = 0x5176;
            }
            0x5176 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                pc = 0x517A;
            }
            0x517A => {
                h.and(0x07);
                h.wr(0xC8DA, h.a);
                h.a = 0x59;
                h.call_out(0x1B2C);
                pc = 0x5184;
            }
            0x5184 => {
                h.a = h.rd(0xC8DA);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0xC0A0);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(0xC847);
                h.and(0x10);
                if h.zero {
                    pc = 0x5198;
                    continue;
                }
                pc = 0x5195;
            }
            0x5195 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x51AB;
                continue;
            }
            0x5198 => {
                h.a = h.rd(0xC847);
                h.and(0x20);
                if h.zero {
                    pc = 0x51A2;
                    continue;
                }
                pc = 0x519F;
            }
            0x519F => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x51AB;
                continue;
            }
            0x51A2 => {
                h.a = h.rd(0xC846);
                h.and(0x01);
                if h.zero {
                    pc = 0x51E4;
                    continue;
                }
                pc = 0x51A9;
            }
            0x51A9 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                pc = 0x51AB;
            }
            0x51AB => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DA);
                h.b = 0x03;
                h.cp(0x00);
                if h.zero {
                    b55_5232(h);
                }
                h.b = 0x00;
                h.cp(0x01);
                if h.zero {
                    b55_5232(h);
                }
                h.b = 0x02;
                h.cp(0x02);
                if h.zero {
                    b55_5232(h);
                }
                h.b = 0x00;
                h.cp(0x03);
                if h.zero {
                    b55_5232(h);
                }
                h.b = 0x02;
                h.cp(0x04);
                if h.zero {
                    b55_5232(h);
                }
                h.b = 0x00;
                h.cp(0x05);
                if h.zero {
                    b55_5232(h);
                }
                h.b = 0x02;
                h.cp(0x06);
                if h.zero {
                    b55_5232(h);
                }
                pc = 0x51E4;
            }
            0x51E4 => {
                h.a = h.rd(0xC846);
                h.and(0x02);
                if h.zero {
                    pc = 0x51F2;
                    continue;
                }
                pc = 0x51EB;
            }
            0x51EB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC88B, h.a);
                pc = 0x5139;
                continue;
            }
            0x51F2 => {
                h.set_de(0xC0A0);
                h.set_hl(0x98CB);
                h.b = 0x01;
                h.c = 0x08;
                pc = 0x51FC;
            }
            0x51FC => {
                st.push(h.de());
                st.push(h.hl());
                st.push(h.bc());
                h.a = h.rd(0xC8DA);
                h.add(h.c);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x521A;
                    continue;
                }
                pc = 0x5207;
            }
            0x5207 => {
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x521A;
                    continue;
                }
                pc = 0x520E;
            }
            0x520E => {
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                dispatch_home("vram_store_inc", h);
                pc = 0x5222;
                continue;
            }
            0x521A => {
                h.a = h.rd(h.de());
                h.b = 0x01;
                h.c = 0x00;
                b55_5366(h);
                pc = 0x5222;
            }
            0x5222 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x51FC;
                    continue;
                }
                pc = 0x5231;
            }
            0x5231 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$5232`: reads `$C0A1`, `$C0A2`, `$C0A3`, `$C0A4`, `$C0A5`, `$C0A6`, `$C8DA`, `$DA03` ...; writes `$C822`, `$C823`, `$C829`, `$C82A`, `$DA03`, `$DA04`, `$DA05`, `$DA06` ...; calls `$55:$52FC`, `$55:$5304`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5232(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5232;
    loop {
        match pc {
            0x5232 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xC8DA);
                h.set_hl(0xC0A0);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x5245;
                    continue;
                }
                pc = 0x5243;
            }
            0x5243 => {
                h.wr(h.hl(), 0x00);
                pc = 0x5245;
            }
            0x5245 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x524C;
                    continue;
                }
                pc = 0x524A;
            }
            0x524A => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.wr(h.hl(), h.b);
                pc = 0x524C;
            }
            0x524C => {
                h.a = h.rd(0xC0A1);
                h.wr(0xDA03, h.a);
                h.a = h.rd(0xC0A2);
                h.wr(0xDA04, h.a);
                h.a = h.rd(0xC0A3);
                h.wr(0xDA05, h.a);
                h.a = h.rd(0xC0A4);
                h.wr(0xDA06, h.a);
                h.a = h.rd(0xC0A5);
                h.wr(0xDA07, h.a);
                h.a = h.rd(0xC0A6);
                h.wr(0xDA08, h.a);
                h.a = h.rd(0xDA03);
                h.l = h.a;
                h.a = h.rd(0xDA04);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDA12, h.a);
                h.a = h.h;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1400);
                h.call_out(0x0010);
                h.set_hl(0x0901);
                h.a = h.l;
                h.wr(0xC829, h.a);
                h.a = h.h;
                h.wr(0xC82A, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDA18);
                h.wr(0xC823, h.a);
                h.set_hl(0x8800);
                b55_5304(h);
                h.a = h.rd(0xDA05);
                h.l = h.a;
                h.a = h.rd(0xDA06);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDA12, h.a);
                h.a = h.h;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1400);
                h.call_out(0x0010);
                h.a = h.rd(0xDA18);
                h.wr(0xC823, h.a);
                h.set_hl(0x8890);
                b55_5304(h);
                h.a = h.rd(0xDA07);
                h.l = h.a;
                h.a = h.rd(0xDA08);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDA12, h.a);
                h.a = h.h;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1400);
                h.call_out(0x0010);
                h.a = h.rd(0xDA18);
                h.wr(0xC823, h.a);
                h.set_hl(0x8920);
                b55_5304(h);
                h.set_hl(0x98EF);
                h.a = 0x80;
                h.b = 0x09;
                b55_52fc(h);
                h.set_hl(0x992F);
                h.b = 0x09;
                b55_52fc(h);
                h.set_hl(0x996F);
                h.b = 0x09;
                b55_52fc(h);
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

/// `$55:$52FC`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_52fc(h: &mut Home) {
    let mut pc: u16 = 0x52FC;
    loop {
        match pc {
            0x52FC => {
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x52FC;
                    continue;
                }
                pc = 0x5303;
            }
            0x5303 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$5304`: writes `$C827`, `$C828`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5304(h: &mut Home) {
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_hl(0x5605);
    h.call_out(0x0010);
    h.set_hl(0x4102);
    h.call_out(0x0010);
}

/// `$55:$5315`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5315(h: &mut Home) {
    h.c = h.a;
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x0F);
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    dispatch_home("vram_store_inc", h);
    h.a = h.c;
    h.and(0x0F);
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    dispatch_home("vram_store_inc", h);
}

/// `$55:$5326`: calls `$55:$534F`, `$55:$5357`, `$55:$535F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5326(h: &mut Home) {
    let mut pc: u16 = 0x5326;
    loop {
        match pc {
            0x5326 => {
                h.cp(0x64);
                if !h.carry {
                    pc = 0x5338;
                    continue;
                }
                pc = 0x532A;
            }
            0x532A => {
                b55_535f(h);
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x0A);
                if !h.carry {
                    pc = 0x5341;
                    continue;
                }
                pc = 0x5332;
            }
            0x5332 => {
                b55_535f(h);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x534A;
                continue;
            }
            0x5338 => {
                h.e = 0x64;
                b55_534f(h);
                b55_5357(h);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5341;
            }
            0x5341 => {
                h.e = 0x0A;
                b55_534f(h);
                b55_5357(h);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x534A;
            }
            0x534A => {
                h.d = h.a;
                b55_5357(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$534F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_534f(h: &mut Home) {
    let mut pc: u16 = 0x534F;
    loop {
        match pc {
            0x534F => {
                h.d = 0xFF;
                pc = 0x5351;
            }
            0x5351 => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                h.sub(h.e);
                if !h.carry {
                    pc = 0x5351;
                    continue;
                }
                pc = 0x5355;
            }
            0x5355 => {
                h.add(h.e);
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$5357`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5357(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.a = h.d;
    h.add(h.b);
    dispatch_home("vram_store", h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
}

/// `$55:$535F`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_535f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.a = h.c;
    dispatch_home("vram_store", h);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
}

/// `$55:$5366`: calls `$55:$5357`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5366(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.set_hl(h.hl().wrapping_add(1));
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x0F);
    h.d = h.a;
    b55_5357(h);
    h.set_hl(h.hl().wrapping_add(1));
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.and(0x0F);
    h.d = h.a;
    b55_5357(h);
}

/// `$55:$5379`: writes `$CA42`, `$CA43`, `$CA44`, `$CA45`, `$CA4B`, `$CA4C`, `$CA4D`, `$CA51` ...; calls `$55:$53F6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_5379(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5379;
    loop {
        match pc {
            0x5379 => {
                h.a = 0x6E;
                h.wr(0xCA42, h.a);
                h.a = 0x86;
                h.wr(0xCA43, h.a);
                h.a = 0x9C;
                h.wr(0xCA44, h.a);
                h.a = 0xF0;
                h.wr(0xCA45, h.a);
                h.a = 0x03;
                h.wr(0xCA8D, h.a);
                h.a = 0x00;
                h.wr(0xCA8E, h.a);
                h.a = 0x01;
                h.wr(0xCA8F, h.a);
                h.a = 0x02;
                h.wr(0xCA90, h.a);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x53A5;
            }
            0x53A5 => {
                st.push(h.bc());
                h.a = h.c;
                b55_53f6(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x53A5;
                    continue;
                }
                pc = 0x53AF;
            }
            0x53AF => {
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
                h.a = 0x02;
                h.wr(0xCAC1, h.a);
                h.a = 0x02;
                h.wr(0xCB56, h.a);
                h.a = 0x02;
                h.wr(0xCBEB, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$55:$53F6`: reads `$C899`, `$DA33`; writes `$DA12`, `$DA13`, `$DA14`, `$DA31`; calls home routines `$00:$12D0`, `$00:$223B`; calls `$55:$549C`, `$55:$54AC`; hands off to `$12D0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_53f6(h: &mut Home) {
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
    b55_549c(h);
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
    b55_549c(h);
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
    b55_54ac(h);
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
    b55_54ac(h);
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
    b55_54ac(h);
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
    b55_54ac(h);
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
    b55_54ac(h);
}

/// `$55:$549C`: calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_549c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    dispatch_home("record_ptr", h);
    h.wr(h.hl(), h.c);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
}

/// `$55:$54AC`: reads `$C899`; calls home routines `$00:$097A`, `$00:$12D0`, `$00:$223B`; hands off to `$097A`, `$12D0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b55_54ac(h: &mut Home) {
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

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b55_401f" => b55_401f(h),
        "b55_4026" => b55_4026(h),
        "b55_4035" => b55_4035(h),
        "b55_403c" => b55_403c(h),
        "b55_4043" => b55_4043(h),
        "b55_404a" => b55_404a(h),
        "b55_4774" => b55_4774(h),
        "b55_479b" => b55_479b(h),
        "b55_47af" => b55_47af(h),
        "b55_47c3" => b55_47c3(h),
        "b55_47d7" => b55_47d7(h),
        "b55_47eb" => b55_47eb(h),
        "b55_47ff" => b55_47ff(h),
        "b55_4813" => b55_4813(h),
        "b55_4823" => b55_4823(h),
        "b55_4863" => b55_4863(h),
        "b55_486d" => b55_486d(h),
        "b55_4924" => b55_4924(h),
        "b55_4936" => b55_4936(h),
        "b55_496c" => b55_496c(h),
        "b55_497c" => b55_497c(h),
        "b55_499e" => b55_499e(h),
        "b55_49e2" => b55_49e2(h),
        "b55_4a47" => b55_4a47(h),
        "b55_4a4f" => b55_4a4f(h),
        "b55_4a9e" => b55_4a9e(h),
        "b55_4acb" => b55_4acb(h),
        "b55_4b1a" => b55_4b1a(h),
        "b55_4b22" => b55_4b22(h),
        "b55_4b33" => b55_4b33(h),
        "b55_4b4a" => b55_4b4a(h),
        "b55_4b82" => b55_4b82(h),
        "b55_4bf4" => b55_4bf4(h),
        "b55_4d02" => b55_4d02(h),
        "b55_4d44" => b55_4d44(h),
        "b55_4ed3" => b55_4ed3(h),
        "b55_4f87" => b55_4f87(h),
        "b55_4f8f" => b55_4f8f(h),
        "b55_4fa0" => b55_4fa0(h),
        "b55_5098" => b55_5098(h),
        "b55_5116" => b55_5116(h),
        "b55_5232" => b55_5232(h),
        "b55_52fc" => b55_52fc(h),
        "b55_5304" => b55_5304(h),
        "b55_5315" => b55_5315(h),
        "b55_5326" => b55_5326(h),
        "b55_534f" => b55_534f(h),
        "b55_5357" => b55_5357(h),
        "b55_535f" => b55_535f(h),
        "b55_5366" => b55_5366(h),
        "b55_5379" => b55_5379(h),
        "b55_53f6" => b55_53f6(h),
        "b55_549c" => b55_549c(h),
        "b55_54ac" => b55_54ac(h),
        _ => return false,
    }
    true
}
