//! Bank `$15` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank15.py` runs each routine against the ROM bytes.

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

/// `$15:$404F`: writes `$C863`, `$C864`, `$C865`, `$C866`, `$C86C`, `$C86D`, `$C892`, `$C8A1` ...; calls home routines `$00:$1688`; hands off to `$11CB`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_404f(h: &mut Home) {
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    h.set_hl(0x5F02);
    h.call_out(0x0010);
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
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    h.a = 0x00;
    h.wr(0xC865, h.a);
    h.a = 0x00;
    h.wr(0xC866, h.a);
    h.wr(0xC86C, h.a);
    h.wr(0xC86D, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC863, h.a);
    h.wr(0xC864, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$15:$4172`: writes `$C86E`, `$C873`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$C8D6`, `$C8D7` ...; calls home routines `$00:$098F`, `$00:$12C7`, `$00:$14CF`, `$00:$1688`, `$00:$1AE1`; calls `$15:$5E8B`, `$15:$60DF`; hands off to `$11CB`, `$14CF`, `$1688`, `$1AE1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4172(h: &mut Home) {
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    h.a = 0xFC;
    h.call_out(0x1688);
    h.a = 0x04;
    h.wr(0xC8EE, h.a);
    b15_60df(h);
    h.set_de(0x2E1E);
    h.set_hl(0x9000);
    h.call_out(0x14CF);
    h.set_de(0x2E1F);
    h.set_hl(0x8800);
    h.call_out(0x14CF);
    h.set_de(0x2E20);
    h.set_hl(0x8A00);
    h.call_out(0x14CF);
    h.set_de(0x2E00);
    h.set_hl(0x8D00);
    h.call_out(0x14CF);
    h.set_hl(0x8B00);
    h.set_de(0x1202);
    dispatch_home("far_store_window", h);
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC8D2);
    h.set_bc(0x0008);
    dispatch_home("fill_bc", h);
    h.set_hl(0x9800);
    h.a = h.l;
    h.wr(0xC8D6, h.a);
    h.a = h.h;
    h.wr(0xC8D7, h.a);
    b15_5e8b(h);
    h.set_hl(0xC0D8);
    h.set_bc(0x0017);
    h.a = 0xFF;
    dispatch_home("fill_bc", h);
    h.a = 0x24;
    h.call_out(0x1AE1);
    h.a = 0x07;
    h.wr(0xFFB5, h.a);
    h.a = 0xFF;
    h.wr(0xFFB6, h.a);
    h.a = 0x00;
    h.wr(0xFFBB, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC873, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC86E, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    h.a = 0x09;
    h.call_out(0x11CB);
}

/// `$15:$4218`: writes `$C86E`, `$C873`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$C8D6`, `$C8D7` ...; calls home routines `$00:$098F`, `$00:$12C7`, `$00:$14CF`, `$00:$1688`, `$00:$1AE1`; calls `$15:$5E8B`, `$15:$60DF`; hands off to `$11CB`, `$14CF`, `$1688`, `$1AE1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4218(h: &mut Home) {
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    h.a = 0xFC;
    h.call_out(0x1688);
    h.a = 0x04;
    h.wr(0xC8EE, h.a);
    b15_60df(h);
    h.set_de(0x2E1E);
    h.set_hl(0x9000);
    h.call_out(0x14CF);
    h.set_de(0x2E1F);
    h.set_hl(0x8800);
    h.call_out(0x14CF);
    h.set_de(0x2E20);
    h.set_hl(0x8A00);
    h.call_out(0x14CF);
    h.set_de(0x2E00);
    h.set_hl(0x8D00);
    h.call_out(0x14CF);
    h.set_hl(0x8B00);
    h.set_de(0x1202);
    dispatch_home("far_store_window", h);
    h.set_hl(0xC8DA);
    h.set_bc(0x0008);
    h.a = 0x00;
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC8D2);
    h.set_bc(0x0008);
    dispatch_home("fill_bc", h);
    h.set_hl(0x9800);
    h.a = h.l;
    h.wr(0xC8D6, h.a);
    h.a = h.h;
    h.wr(0xC8D7, h.a);
    b15_5e8b(h);
    h.a = 0x24;
    h.call_out(0x1AE1);
    h.a = 0x07;
    h.wr(0xFFB5, h.a);
    h.a = 0xFF;
    h.wr(0xFFB6, h.a);
    h.a = 0x00;
    h.wr(0xFFBB, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC873, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC86E, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    h.a = 0x09;
    h.call_out(0x11CB);
}

/// `$15:$42B3`: reads `$C864`, `$C86D`, `$C88B`, `$C88E`; writes `$C86D`; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$126B`; calls `$15:$42C0`, `$15:$42F1`, `$15:$46B9`, `$15:$5462`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_42b3(h: &mut Home) {
    let mut pc: u16 = 0x42B3;
    loop {
        match pc {
            0x42B3 => {
                h.a = h.rd(0xC88B);
                h.set_hl(0x42B7);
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
            0x42CA => {
                b15_42f1(h);
                h.a = h.rd(0xC86D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x42EF;
                    continue;
                }
                pc = 0x42D4;
            }
            0x42D4 => {
                h.a = h.rd(0xC86D);
                h.b = h.a;
                let v = h.a;
                h.xor(v);
                h.wr(0xC86D, h.a);
                h.a = h.rd(0xC88E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42EF;
                    continue;
                }
                pc = 0x42E2;
            }
            0x42E2 => {
                h.a = h.b;
                dispatch_home("serial_send_int", h);
                pc = 0x42E6;
            }
            0x42E6 => {
                h.a = h.rd(0xC864);
                h.and(0x03);
                h.cp(0x03);
                if !h.zero {
                    pc = 0x42E6;
                    continue;
                }
                pc = 0x42EF;
            }
            0x42EF => {
                return;
            }
            0x42C0 => {
                b15_42c0(h);
                return;
            }
            0x46B9 => {
                b15_46b9(h);
                return;
            }
            0x5462 => {
                b15_5462(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$42C0`: calls home routines `$00:$1275`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_42c0(h: &mut Home) {
    h.a = 0xF4;
    dispatch_home("serial_send_ext", h);
    h.set_hl(0x5F03);
    h.call_out(0x0010);
}

/// `$15:$42F1`: reads `$C81C`, `$C825`, `$C846`, `$C850`, `$C8D2`, `$C8DA`, `$C8E0`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C8D2`, `$C8D3`, `$C8DA`, `$C8DF` ...; dispatches through `rst $00` jump tables of 6 entries; calls home routines `$00:$096D`, `$00:$1275`, `$00:$1688`, `$00:$1B2C`, `$00:$20EE`; calls `$15:$43C5`, `$15:$5D8F`, `$15:$5DC0`, `$15:$5E7C`, `$15:$5F85`, `$15:$5FE3`, `$15:$60A2`; hands off to `$1688`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_42f1(h: &mut Home) {
    let mut pc: u16 = 0x42F1;
    loop {
        match pc {
            0x42F1 => {
                h.a = h.rd(0xC8D2);
                h.set_hl(0x42F5);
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
            0x4301 => {
                h.a = 0xF4;
                dispatch_home("serial_send_ext", h);
                b15_5e7c(h);
                h.set_de(0x6454);
                h.set_hl(0xA002);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4318;
                    continue;
                }
                pc = 0x4315;
            }
            0x4315 => {
                h.set_de(0x647D);
                pc = 0x4318;
            }
            0x4318 => {
                b15_5d8f(h);
                b15_5fe3(h);
                h.set_de(0x43B2);
                h.set_hl(0xA002);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x432D;
                    continue;
                }
                pc = 0x432A;
            }
            0x432A => {
                h.set_de(0x43B7);
                pc = 0x432D;
            }
            0x432D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                h.a = h.rd(0xC8DA);
                h.wr(0xC8E0, h.a);
                b15_60a2(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4342 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                h.a = 0xF4;
                if !h.zero {
                    dispatch_home("serial_send_ext", h);
                }
                if !h.zero {
                    return;
                }
                pc = 0x434C;
            }
            0x434C => {
                h.set_de(0x43B2);
                h.b = 0x01;
                h.set_hl(0xA002);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x435F;
                    continue;
                }
                pc = 0x435A;
            }
            0x435A => {
                h.set_de(0x43B7);
                h.b = 0x04;
                pc = 0x435F;
            }
            0x435F => {
                h.set_hl(0xC8DA);
                h.a = h.rd(0xC8E0);
                h.wr(0xC8DA, h.a);
                b15_5f85(h);
                h.a = h.rd(0xC8DA);
                h.wr(0xC8E0, h.a);
                h.set_de(0x43B6);
                h.set_hl(0xA002);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4380;
                    continue;
                }
                pc = 0x437D;
            }
            0x437D => {
                h.set_de(0x43C1);
                pc = 0x4380;
            }
            0x4380 => {
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                dispatch_home("serial_send_ext", h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x43B1;
                    continue;
                }
                pc = 0x4397;
            }
            0x4397 => {
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                h.cp(0x02);
                if h.zero {
                    pc = 0x43A9;
                    continue;
                }
                pc = 0x43A0;
            }
            0x43A0 => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x43A9;
                    continue;
                }
                pc = 0x43A4;
            }
            0x43A4 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                pc = 0x43A9;
            }
            0x43A9 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8D3, h.a);
                pc = 0x43B1;
            }
            0x43B1 => {
                return;
            }
            0x43DF => {
                h.a = 0xF4;
                dispatch_home("serial_send_ext", h);
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = 0x01;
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
            0x4402 => {
                h.a = 0xF4;
                dispatch_home("serial_send_ext", h);
                h.a = h.rd(0xC81C);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x4422;
                    continue;
                }
                pc = 0x440E;
            }
            0x440E => {
                h.set_hl(0x0270);
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b15_5d8f(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4422 => {
                h.set_hl(0x021B);
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b15_5d8f(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4436 => {
                h.a = 0xF4;
                dispatch_home("serial_send_ext", h);
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4440;
            }
            0x4440 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8D2, h.a);
                return;
            }
            0x43C5 => {
                b15_43c5(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$43C5`: reads `$C8D3`, `$C8DA`, `$C8DF`, `$C8EB`, `$CA8D`, `$CAB7`, `$CAB8`, `$D974`; writes `$C841`, `$C86D`, `$C8D2`, `$C8EA`, `$C8EB`, `$D9E7`; dispatches through `rst $00` jump tables of 4, 2 entries; calls home routines `$00:$1275`, `$00:$1B2C`, `$00:$2082`, `$00:$20AD`, `$00:$20EE`, `$00:$21B2`, `$00:$224A`; calls `$15:$4592`, `$15:$45AE`, `$15:$45FC`, `$15:$461E`, `$15:$5D33`, `$15:$5D8F`, `$15:$5DC0`, `$15:$5E2E`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_43c5(h: &mut Home) {
    let mut pc: u16 = 0x43C5;
    loop {
        match pc {
            0x43C5 => {
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                h.b = h.a;
                h.set_hl(0xA002);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x43D5;
                    continue;
                }
                pc = 0x43D4;
            }
            0x43D4 => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                pc = 0x43D5;
            }
            0x43D5 => {
                h.a = h.b;
                h.set_hl(0x43D7);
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
            0x4445 => {
                h.a = 0xF4;
                dispatch_home("serial_send_ext", h);
                h.a = h.rd(0xC8D3);
                h.set_hl(0x444E);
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
            0x4452 => {
                dispatch_home("load_game", h);
                h.set_hl(0x1700);
                h.call_out(0x0010);
                pc = 0x44D7;
                continue;
            }
            0x44D7 => {
                h.a = h.rd(0xD974);
                h.cp(0x06);
                if h.zero {
                    pc = 0x44E3;
                    continue;
                }
                pc = 0x44DE;
            }
            0x44DE => {
                h.a = 0x80;
                h.wr(0xC8EA, h.a);
                pc = 0x44E3;
            }
            0x44E3 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x44EE;
                    continue;
                }
                pc = 0x44EA;
            }
            0x44EA => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                pc = 0x44EE;
            }
            0x44EE => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9E7, h.a);
                h.set_hl(0x0103);
                h.call_out(0x0010);
                h.set_de(0xCA42);
                h.set_hl(0x9000);
                b15_5e2e(h);
                b15_45ae(h);
                h.set_de(0x673B);
                b15_5d8f(h);
                h.a = h.rd(0xCAB8);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x014D);
                b15_5d33(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.a = h.rd(0xCAB7);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x0150);
                b15_5d33(h);
                dispatch_home("window_decimal_bc_tail_20ad", h);
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4578;
                    continue;
                }
                pc = 0x452C;
            }
            0x452C => {
                h.set_hl(0xCB0C);
                h.a = 0x00;
                dispatch_home("record_byte", h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x01A4);
                b15_5d33(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    pc = 0x457E;
                    continue;
                }
                pc = 0x4547;
            }
            0x4547 => {
                h.set_hl(0xCB0C);
                h.a = 0x01;
                dispatch_home("record_byte", h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x01AA);
                b15_5d33(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x4584;
                    continue;
                }
                pc = 0x4562;
            }
            0x4562 => {
                h.set_hl(0xCB0C);
                h.a = 0x02;
                dispatch_home("record_byte", h);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x01B0);
                b15_5d33(h);
                dispatch_home("window_decimal_bc_trim_2082", h);
                pc = 0x458A;
                continue;
            }
            0x4578 => {
                h.set_hl(0x0181);
                b15_4592(h);
                pc = 0x457E;
            }
            0x457E => {
                h.set_hl(0x0187);
                b15_4592(h);
                pc = 0x4584;
            }
            0x4584 => {
                h.set_hl(0x018D);
                b15_4592(h);
                pc = 0x458A;
            }
            0x458A => {
                b15_5dc0(h);
                h.set_hl(0xC8D3);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4677 => {
                h.a = h.rd(0xC8DF);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4689;
                    continue;
                }
                pc = 0x467E;
            }
            0x467E => {
                h.a = 0x00;
                h.wr(0xC841, h.a);
                h.a = 0xF0;
                h.wr(0xC86D, h.a);
                return;
            }
            0x4689 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86D, h.a);
                h.a = 0x04;
                h.wr(0xC8D2, h.a);
                return;
            }
            0x4698 => {
                h.a = h.rd(0xC8DF);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x46AA;
                    continue;
                }
                pc = 0x469F;
            }
            0x469F => {
                h.a = 0x00;
                h.wr(0xC841, h.a);
                h.a = 0xF1;
                h.wr(0xC86D, h.a);
                return;
            }
            0x46AA => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86D, h.a);
                h.a = 0x04;
                h.wr(0xC8D2, h.a);
                return;
            }
            0x45FC => {
                b15_45fc(h);
                return;
            }
            0x461E => {
                b15_461e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4592`: calls `$15:$5D33`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4592(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    b15_5d33(h);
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
    b15_5d33(h);
    h.a = 0xE0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.a);
}

/// `$15:$45AE`: calls home routines `$00:$2229`; calls `$15:$45E5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_45ae(h: &mut Home) {
    h.set_hl(0xCAC2);
    h.a = 0x00;
    dispatch_home("monster_record", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x9040);
    h.a = 0x01;
    b15_45e5(h);
    h.set_hl(0xCAC2);
    h.a = 0x01;
    dispatch_home("monster_record", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x9080);
    h.a = 0x02;
    b15_45e5(h);
    h.set_hl(0xCAC2);
    h.a = 0x02;
    dispatch_home("monster_record", h);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(0x90C0);
    h.a = 0x03;
    b15_45e5(h);
}

/// `$15:$45E5` (also entered at `$15:$5E2E`): reads `$C827`, `$C828`, `$C829`, `$C82A`, `$CA8D`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$0C80`, `$00:$1AB9`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_45e5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x45E5;
    loop {
        match pc {
            0x45E5 => {
                h.b = h.a;
                h.a = h.rd(0xCA8D);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x5E2E;
                    continue;
                }
                pc = 0x45ED;
            }
            0x45ED => {
                h.b = 0x20;
                pc = 0x45EF;
            }
            0x45EF => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x45EF;
                    continue;
                }
                pc = 0x45FB;
            }
            0x45FB => {
                return;
            }
            0x5E2E => {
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
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$45FC`: reads `$C846`; calls home routines `$00:$1B2C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_45fc(h: &mut Home) {
    let mut pc: u16 = 0x45FC;
    loop {
        match pc {
            0x45FC => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x460E;
                    continue;
                }
                pc = 0x4603;
            }
            0x4603 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x461D;
                continue;
            }
            0x460E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x461D;
                    continue;
                }
                pc = 0x4615;
            }
            0x4615 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x461D;
            }
            0x461D => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$461E`: reads `$C8D3`; dispatches through `rst $00` jump tables of 3 entries; calls home routines `$00:$1275`; calls `$15:$462D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_461e(h: &mut Home) {
    let mut pc: u16 = 0x461E;
    loop {
        match pc {
            0x461E => {
                h.a = 0xF4;
                dispatch_home("serial_send_ext", h);
                h.a = h.rd(0xC8D3);
                h.set_hl(0x4627);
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
            0x462D => {
                b15_462d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$462D`: writes `$C8EA`, `$C8EE`, `$C968`, `$C969`, `$C96A`, `$C96B`, `$CA8D`, `$CA8E` ...; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_462d(h: &mut Home) {
    h.set_hl(0xFF8A);
    h.set_bc(0x0021);
    let v = h.a;
    h.xor(v);
    dispatch_home("fill_bc", h);
    h.set_hl(0xC8EA);
    h.set_bc(0x1100);
    let v = h.a;
    h.xor(v);
    dispatch_home("fill_bc", h);
    h.a = 0x04;
    h.wr(0xC8EE, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8EA, h.a);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xD8D7, h.a);
    h.a = 0x2F;
    h.wr(0xC968, h.a);
    h.wr(0xC96A, h.a);
    h.a = 0x00;
    h.wr(0xC969, h.a);
    h.wr(0xC96B, h.a);
    h.a = 0x00;
    h.wr(0xCA8D, h.a);
    h.a = 0xFF;
    h.wr(0xCA8E, h.a);
    h.a = 0xFF;
    h.wr(0xCA8F, h.a);
    h.a = 0xFF;
    h.wr(0xCA90, h.a);
}

/// `$15:$46B9`: reads `$C8D2`; calls home routines `$00:$047E`; calls `$15:$53B2`, `$15:$53EE`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_46b9(h: &mut Home) {
    let mut pc: u16 = 0x46B9;
    loop {
        match pc {
            0x46B9 => {
                dispatch_home("script_tick", h);
                h.a = h.rd(0xC8D2);
                h.cp(0x06);
                if h.zero {
                    pc = 0x46CC;
                    continue;
                }
                pc = 0x46C3;
            }
            0x46C3 => {
                h.cp(0x14);
                if h.zero {
                    pc = 0x46CC;
                    continue;
                }
                pc = 0x46C7;
            }
            0x46C7 => {
                h.cp(0x1C);
                if h.zero {
                    pc = 0x46CC;
                    continue;
                }
                pc = 0x46CB;
            }
            0x46CB => {
                return;
            }
            0x46CC => {
                b15_53b2(h);
                b15_53ee(h);
                h.set_hl(0x1702);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$46D7`: reads `$C8D2`; dispatches through `rst $00` jump tables of 37 entries; calls `$15:$4725`, `$15:$47B7`, `$15:$4944`, `$15:$4A0F`, `$15:$4A14`, `$15:$4A3D`, `$15:$4B0B`, `$15:$4B21` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_46d7(h: &mut Home) {
    let mut pc: u16 = 0x46D7;
    loop {
        match pc {
            0x46D7 => {
                h.a = h.rd(0xC8D2);
                h.set_hl(0x46DB);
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
            0x4725 => {
                b15_4725(h);
                return;
            }
            0x47B7 => {
                b15_47b7(h);
                return;
            }
            0x4944 => {
                b15_4944(h);
                return;
            }
            0x4A0F => {
                b15_4a0f(h);
                return;
            }
            0x4A14 => {
                b15_4a14(h);
                return;
            }
            0x4A3D => {
                b15_4a3d(h);
                return;
            }
            0x4B0B => {
                b15_4b0b(h);
                return;
            }
            0x4B21 => {
                b15_4b21(h);
                return;
            }
            0x4B57 => {
                b15_4b57(h);
                return;
            }
            0x4B6B => {
                b15_4b6b(h);
                return;
            }
            0x4B93 => {
                b15_4b93(h);
                return;
            }
            0x4BE9 => {
                b15_4be9(h);
                return;
            }
            0x4BFD => {
                b15_4bfd(h);
                return;
            }
            0x4C25 => {
                b15_4c25(h);
                return;
            }
            0x4C94 => {
                b15_4c94(h);
                return;
            }
            0x4D22 => {
                b15_4d22(h);
                return;
            }
            0x4DC8 => {
                b15_4dc8(h);
                return;
            }
            0x4E59 => {
                b15_4e59(h);
                return;
            }
            0x4E5E => {
                b15_4e5e(h);
                return;
            }
            0x4E87 => {
                b15_4e87(h);
                return;
            }
            0x4F5B => {
                b15_4f5b(h);
                return;
            }
            0x4F71 => {
                b15_4f71(h);
                return;
            }
            0x4FA7 => {
                b15_4fa7(h);
                return;
            }
            0x4FB7 => {
                b15_4fb7(h);
                return;
            }
            0x4FF8 => {
                b15_4ff8(h);
                return;
            }
            0x5010 => {
                b15_5010(h);
                return;
            }
            0x5020 => {
                b15_5020(h);
                return;
            }
            0x504D => {
                b15_504d(h);
                return;
            }
            0x50E3 => {
                b15_50e3(h);
                return;
            }
            0x50FE => {
                b15_50fe(h);
                return;
            }
            0x5134 => {
                b15_5134(h);
                return;
            }
            0x5168 => {
                b15_5168(h);
                return;
            }
            0x51AA => {
                b15_51aa(h);
                return;
            }
            0x51BA => {
                b15_51ba(h);
                return;
            }
            0x52A1 => {
                b15_52a1(h);
                return;
            }
            0x533C => {
                b15_533c(h);
                return;
            }
            0x535C => {
                b15_535c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4725`: calls `$15:$4730`, `$15:$476F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4725(h: &mut Home) {
    b15_4730(h);
    b15_476f(h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$4730`: reads `$C0EC`, `$C0ED`, `$C0EE`; writes `$C8D8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4730(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4730;
    loop {
        match pc {
            0x4730 => {
                h.set_de(0xCAC1);
                h.b = 0x00;
                h.c = 0x00;
                pc = 0x4737;
            }
            0x4737 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x475B;
                    continue;
                }
                pc = 0x473C;
            }
            0x473C => {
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
                    pc = 0x475B;
                    continue;
                }
                pc = 0x4748;
            }
            0x4748 => {
                h.a = h.rd(0xC0EC);
                h.cp(h.b);
                if h.zero {
                    pc = 0x475B;
                    continue;
                }
                pc = 0x474E;
            }
            0x474E => {
                h.a = h.rd(0xC0ED);
                h.cp(h.b);
                if h.zero {
                    pc = 0x475B;
                    continue;
                }
                pc = 0x4754;
            }
            0x4754 => {
                h.a = h.rd(0xC0EE);
                h.cp(h.b);
                if h.zero {
                    pc = 0x475B;
                    continue;
                }
                pc = 0x475A;
            }
            0x475A => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x475B;
            }
            0x475B => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x95);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                h.a = h.b;
                h.cp(0x14);
                if !h.zero {
                    pc = 0x4737;
                    continue;
                }
                pc = 0x476A;
            }
            0x476A => {
                h.a = h.c;
                h.wr(0xC8D8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$476F`: reads `$C0EC`, `$C0ED`, `$C0EE`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_476f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x476F;
    loop {
        match pc {
            0x476F => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4784;
            }
            0x4784 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x47A9;
                    continue;
                }
                pc = 0x4789;
            }
            0x4789 => {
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
                    pc = 0x47A9;
                    continue;
                }
                pc = 0x4795;
            }
            0x4795 => {
                h.a = h.rd(0xC0EC);
                h.cp(h.c);
                if h.zero {
                    pc = 0x47A9;
                    continue;
                }
                pc = 0x479B;
            }
            0x479B => {
                h.a = h.rd(0xC0ED);
                h.cp(h.c);
                if h.zero {
                    pc = 0x47A9;
                    continue;
                }
                pc = 0x47A1;
            }
            0x47A1 => {
                h.a = h.rd(0xC0EE);
                h.cp(h.c);
                if h.zero {
                    pc = 0x47A9;
                    continue;
                }
                pc = 0x47A7;
            }
            0x47A7 => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x47A9;
            }
            0x47A9 => {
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
                    pc = 0x4784;
                    continue;
                }
                pc = 0x47B6;
            }
            0x47B6 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$47B7`: reads `$C825`; calls home routines `$00:$096D`; calls `$15:$47DD`, `$15:$480B`, `$15:$4860`, `$15:$4AFB`, `$15:$5DC0`, `$15:$5E7C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_47b7(h: &mut Home) {
    let mut pc: u16 = 0x47B7;
    loop {
        match pc {
            0x47B7 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x47BC;
            }
            0x47BC => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                b15_5e7c(h);
                b15_4860(h);
                b15_480b(h);
                b15_47dd(h);
                b15_4afb(h);
                b15_5dc0(h);
                h.set_hl(0x0225);
                dispatch_home("far_set_map", h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$47DD`: reads `$C8D8`; calls `$15:$48E5`, `$15:$5D8F`, `$15:$5FE3`, `$15:$6080`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_47dd(h: &mut Home) {
    h.set_de(0x6928);
    b15_5d8f(h);
    b15_48e5(h);
    h.set_de(0x67B5);
    b15_5d8f(h);
    h.set_de(0x680F);
    b15_5d8f(h);
    h.set_de(0x2E07);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x4A03);
    h.b = 0x04;
    h.a = h.rd(0xC8D8);
    h.c = h.a;
    h.set_hl(0xC8DA);
    b15_6080(h);
}

/// `$15:$480B` (also entered at `$15:$4825`): reads `$C8DB`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$15:$4825`, `$15:$5E2E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_480b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x480B;
    loop {
        match pc {
            0x480B => {
                h.a = h.rd(0xC8DB);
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
                h.set_hl(0x9100);
                b15_4825(h);
                b15_4825(h);
                b15_4825(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4846;
                    continue;
                }
                pc = 0x482C;
            }
            0x482C => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b15_5e2e(h);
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
            0x4846 => {
                h.b = 0x20;
                pc = 0x4848;
            }
            0x4848 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4848;
                    continue;
                }
                pc = 0x4854;
            }
            0x4854 => {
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

/// `$15:$4825`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$15:$5E2E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4825(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4825;
    loop {
        match pc {
            0x4825 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4846;
                    continue;
                }
                pc = 0x482C;
            }
            0x482C => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b15_5e2e(h);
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
            0x4846 => {
                h.b = 0x20;
                pc = 0x4848;
            }
            0x4848 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4848;
                    continue;
                }
                pc = 0x4854;
            }
            0x4854 => {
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

/// `$15:$4860`: reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8DA`, `$C8DB`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$223B`; calls `$15:$5E2E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4860(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4860;
    loop {
        match pc {
            0x4860 => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4879;
            }
            0x4879 => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x9000);
                b15_5e2e(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.set_hl(0x9200);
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
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$48E5`: reads `$C8DA`, `$C8DB`; calls home routines `$00:$223B`; calls `$15:$4F14`, `$15:$5D33`, `$15:$6135`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_48e5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x48E5;
    loop {
        match pc {
            0x48E5 => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x48FE;
            }
            0x48FE => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x0161);
                b15_5d33(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                b15_6135(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if h.zero {
                    pc = 0x4930;
                    continue;
                }
                pc = 0x4929;
            }
            0x4929 => {
                b15_4f14(h);
                if !h.zero {
                    pc = 0x4930;
                    continue;
                }
                pc = 0x492E;
            }
            0x492E => {
                pc = 0x493A;
                continue;
            }
            0x4930 => {
                h.set_hl(0x0169);
                b15_5d33(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                return;
            }
            0x493A => {
                h.set_hl(0x0169);
                b15_5d33(h);
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4944`: reads `$C0EC`, `$C0ED`, `$C0EE`, `$C825`, `$C846`, `$C850`, `$C8D8`, `$C8DA` ...; writes `$C0EC`, `$C0ED`, `$C0EE`, `$C873`, `$C8D2`, `$C8DC`, `$CAC0`; calls home routines `$00:$096D`, `$00:$1B2C`; calls `$15:$480B`, `$15:$4860`, `$15:$48E5`, `$15:$4AFB`, `$15:$5391`, `$15:$5DC0`, `$15:$5EFC`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4944(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4944;
    loop {
        match pc {
            0x4944 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4949;
            }
            0x4949 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x494E;
            }
            0x494E => {
                b15_5391(h);
                if h.zero {
                    return;
                }
                pc = 0x4952;
            }
            0x4952 => {
                h.set_de(0x4A03);
                h.set_hl(0xC8DA);
                h.a = h.rd(0xC8D8);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b15_5efc(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4976;
                    continue;
                }
                pc = 0x496D;
            }
            0x496D => {
                b15_4860(h);
                b15_48e5(h);
                b15_5dc0(h);
                pc = 0x4976;
            }
            0x4976 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DB);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4989;
                    continue;
                }
                pc = 0x497D;
            }
            0x497D => {
                b15_480b(h);
                b15_4860(h);
                b15_48e5(h);
                b15_5dc0(h);
                pc = 0x4989;
            }
            0x4989 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x49D4;
                    continue;
                }
                pc = 0x4990;
            }
            0x4990 => {
                h.a = h.rd(0xC0EE);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x499E;
                    continue;
                }
                pc = 0x4997;
            }
            0x4997 => {
                h.a = 0xFF;
                h.wr(0xC0EE, h.a);
                pc = 0x49B8;
                continue;
            }
            0x499E => {
                h.a = h.rd(0xC0ED);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x49AC;
                    continue;
                }
                pc = 0x49A5;
            }
            0x49A5 => {
                h.a = 0xFF;
                h.wr(0xC0ED, h.a);
                pc = 0x49B8;
                continue;
            }
            0x49AC => {
                h.a = h.rd(0xC0EC);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x49C2;
                    continue;
                }
                pc = 0x49B3;
            }
            0x49B3 => {
                h.a = 0xFF;
                h.wr(0xC0EC, h.a);
                pc = 0x49B8;
            }
            0x49B8 => {
                b15_4afb(h);
                h.a = 0x00;
                h.wr(0xC8D2, h.a);
                pc = 0x4A02;
                continue;
            }
            0x49C2 => {
                h.set_hl(0x022D);
                dispatch_home("far_set_map", h);
                h.a = 0x24;
                h.wr(0xC8D2, h.a);
                h.a = 0xFD;
                h.wr(0xC873, h.a);
                pc = 0x4A02;
                continue;
            }
            0x49D4 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4A02;
                    continue;
                }
                pc = 0x49DC;
            }
            0x49DC => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8DA);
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
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4A02;
            }
            0x4A02 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4A0F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4a0f(h: &mut Home) {
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$4A14`: reads `$C825`; calls `$15:$4A27`, `$15:$5DC0`, `$15:$5E7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4a14(h: &mut Home) {
    let mut pc: u16 = 0x4A14;
    loop {
        match pc {
            0x4A14 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4A19;
            }
            0x4A19 => {
                b15_5e7c(h);
                b15_4a27(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4A27`: reads `$C8DC`; calls `$15:$47DD`, `$15:$5D8F`, `$15:$5FE3`, `$15:$60A2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4a27(h: &mut Home) {
    b15_47dd(h);
    h.set_de(0x6849);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x4AF5);
    h.a = h.rd(0xC8DC);
    b15_60a2(h);
}

/// `$15:$4A3D`: reads `$C0EC`, `$C0ED`, `$C846`, `$C8DC`, `$CAC0`; writes `$C0EC`, `$C0ED`, `$C0EE`, `$C90D`, `$C90E`; calls home routines `$00:$1B2C`; calls `$15:$4730`, `$15:$47DD`, `$15:$480B`, `$15:$4860`, `$15:$4AFB`, `$15:$5391`, `$15:$5DC0`, `$15:$5E7C` ...; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4a3d(h: &mut Home) {
    let mut pc: u16 = 0x4A3D;
    loop {
        match pc {
            0x4A3D => {
                b15_5391(h);
                if h.zero {
                    return;
                }
                pc = 0x4A41;
            }
            0x4A41 => {
                h.set_de(0x4AF5);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b15_5f85(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4A71;
                    continue;
                }
                pc = 0x4A53;
            }
            0x4A53 => {
                b15_5e7c(h);
                b15_4860(h);
                b15_480b(h);
                b15_47dd(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x4AF4;
                continue;
            }
            0x4A71 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF4;
                    continue;
                }
                pc = 0x4A79;
            }
            0x4A79 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4A93;
                    continue;
                }
                pc = 0x4A85;
            }
            0x4A85 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4AF4;
                continue;
            }
            0x4A93 => {
                h.a = h.rd(0xC0EC);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4AA2;
                    continue;
                }
                pc = 0x4A9A;
            }
            0x4A9A => {
                h.a = h.rd(0xCAC0);
                h.wr(0xC0EC, h.a);
                pc = 0x4AD3;
                continue;
            }
            0x4AA2 => {
                h.a = h.rd(0xC0ED);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4AB1;
                    continue;
                }
                pc = 0x4AA9;
            }
            0x4AA9 => {
                h.a = h.rd(0xCAC0);
                h.wr(0xC0ED, h.a);
                pc = 0x4AD3;
                continue;
            }
            0x4AB1 => {
                h.a = h.rd(0xCAC0);
                h.wr(0xC0EE, h.a);
                b15_4afb(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4AD3 => {
                b15_4afb(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b15_4730(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4AF4;
                    continue;
                }
                pc = 0x4AE8;
            }
            0x4AE8 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4AF4;
            }
            0x4AF4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4AFB`: calls `$15:$4825`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4afb(h: &mut Home) {
    h.set_de(0xC0EC);
    h.set_hl(0x9040);
    b15_4825(h);
    b15_4825(h);
    b15_4825(h);
}

/// `$15:$4B0B`: reads `$C906`; writes `$C8EB`, `$C906`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4b0b(h: &mut Home) {
    let mut pc: u16 = 0x4B0B;
    loop {
        match pc {
            0x4B0B => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                h.set_hl(0x0701);
                h.call_out(0x0010);
                h.a = h.rd(0xC906);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4B1C;
            }
            0x4B1C => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4B21`: writes `$C8D2`; calls home routines `$00:$0609`, `$00:$096D`, `$00:$1577`; calls `$15:$47DD`, `$15:$480B`, `$15:$4860`, `$15:$4A27`, `$15:$4AFB`, `$15:$5DC0`, `$15:$5E7C`; hands off to `$0609`, `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4b21(h: &mut Home) {
    h.set_de(0x2E1E);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    h.set_de(0x2E1F);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_hl(0x0225);
    dispatch_home("far_set_map", h);
    h.call_out(0x0609);
    b15_5e7c(h);
    b15_4860(h);
    b15_480b(h);
    b15_47dd(h);
    b15_4a27(h);
    b15_4afb(h);
    b15_5dc0(h);
    h.a = 0x05;
    h.wr(0xC8D2, h.a);
}

/// `$15:$4B57`: calls home routines `$00:$096D`; calls `$15:$5D8F`, `$15:$5DC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4b57(h: &mut Home) {
    h.set_de(0x2E07);
    b15_5d8f(h);
    b15_5dc0(h);
    h.set_hl(0x0227);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$4B6B`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$15:$4B80`, `$15:$5DC0`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4b6b(h: &mut Home) {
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
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b15_4b80(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4B80`: reads `$C8DD`; calls `$15:$5D8F`, `$15:$5FE3`, `$15:$60A2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4b80(h: &mut Home) {
    h.set_de(0x6873);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x4BE3);
    h.a = h.rd(0xC8DD);
    b15_60a2(h);
}

/// `$15:$4B93`: reads `$C846`, `$C8DD`; writes `$C8D2`, `$C8DA`, `$C8DB`; calls home routines `$00:$1B2C`; calls `$15:$4730`, `$15:$476F`, `$15:$47DD`, `$15:$480B`, `$15:$4860`, `$15:$5391`, `$15:$5F85`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4b93(h: &mut Home) {
    let mut pc: u16 = 0x4B93;
    loop {
        match pc {
            0x4B93 => {
                b15_5391(h);
                if h.zero {
                    return;
                }
                pc = 0x4B97;
            }
            0x4B97 => {
                h.set_de(0x4BE3);
                h.set_hl(0xC8DD);
                h.b = 0x02;
                b15_5f85(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4BB0;
                    continue;
                }
                pc = 0x4BA9;
            }
            0x4BA9 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4BE2;
                continue;
            }
            0x4BB0 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4BE2;
                    continue;
                }
                pc = 0x4BB8;
            }
            0x4BB8 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DD);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4BA9;
                    continue;
                }
                pc = 0x4BC4;
            }
            0x4BC4 => {
                b15_4730(h);
                b15_476f(h);
                b15_4860(h);
                b15_480b(h);
                b15_47dd(h);
                h.a = 0x01;
                h.wr(0xC8D2, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DA, h.a);
                h.wr(0xC8DB, h.a);
                pc = 0x4BE2;
                continue;
            }
            0x4BE2 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4BE9`: calls home routines `$00:$096D`; calls `$15:$5D8F`, `$15:$5DC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4be9(h: &mut Home) {
    h.set_de(0x2E07);
    b15_5d8f(h);
    b15_5dc0(h);
    h.set_hl(0x0228);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$4BFD`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$15:$4C12`, `$15:$5DC0`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4bfd(h: &mut Home) {
    let mut pc: u16 = 0x4BFD;
    loop {
        match pc {
            0x4BFD => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4C02;
            }
            0x4C02 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b15_4c12(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4C12`: reads `$C8DE`; calls `$15:$5D8F`, `$15:$5FE3`, `$15:$60A2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4c12(h: &mut Home) {
    h.set_de(0x6873);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x4C8E);
    h.a = h.rd(0xC8DE);
    b15_60a2(h);
}

/// `$15:$4C25`: reads `$C846`, `$C8DE`; writes `$C8D2`, `$C8DA`, `$C8DB`, `$CAC0`, `$D665`; calls home routines `$00:$096D`, `$00:$1B2C`; calls `$15:$47DD`, `$15:$480B`, `$15:$4860`, `$15:$4CC2`, `$15:$4CEC`, `$15:$5391`, `$15:$5D8F`, `$15:$5DC0` ...; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4c25(h: &mut Home) {
    let mut pc: u16 = 0x4C25;
    loop {
        match pc {
            0x4BE2 => {
                return;
            }
            0x4C25 => {
                b15_5391(h);
                if h.zero {
                    return;
                }
                pc = 0x4C29;
            }
            0x4C29 => {
                h.set_de(0x4C8E);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b15_5f85(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4C5C;
                    continue;
                }
                pc = 0x4C3B;
            }
            0x4C3B => {
                h.set_de(0x2E07);
                b15_5d8f(h);
                b15_5dc0(h);
                h.set_hl(0x0229);
                dispatch_home("far_set_map", h);
                h.a = 0x14;
                h.wr(0xCAC0, h.a);
                h.a = 0x00;
                h.wr(0xD665, h.a);
                h.a = 0x16;
                h.wr(0xC8D2, h.a);
                pc = 0x4C8D;
                continue;
            }
            0x4C5C => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4BE2;
                    continue;
                }
                pc = 0x4C64;
            }
            0x4C64 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4C3B;
                    continue;
                }
                pc = 0x4C70;
            }
            0x4C70 => {
                b15_4cc2(h);
                b15_4cec(h);
                b15_4860(h);
                b15_480b(h);
                b15_47dd(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DA, h.a);
                h.wr(0xC8DB, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4C8D;
                continue;
            }
            0x4C8D => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4C94`: reads `$C8D8`; writes `$C8D2`, `$CAC0`, `$D665`; calls home routines `$00:$096D`; calls `$15:$4CC2`, `$15:$4CEC`, `$15:$5D8F`, `$15:$5DC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4c94(h: &mut Home) {
    let mut pc: u16 = 0x4C94;
    loop {
        match pc {
            0x4C94 => {
                b15_4cc2(h);
                b15_4cec(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC8D8);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4CA3;
            }
            0x4CA3 => {
                h.set_de(0x2E07);
                b15_5d8f(h);
                b15_5dc0(h);
                h.set_hl(0x0229);
                dispatch_home("far_set_map", h);
                h.a = 0x14;
                h.wr(0xCAC0, h.a);
                h.a = 0x00;
                h.wr(0xD665, h.a);
                h.a = 0x16;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4CC2`: writes `$C8D8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4cc2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4CC2;
    loop {
        match pc {
            0x4CC2 => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4CC9;
            }
            0x4CC9 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4CDB;
                    continue;
                }
                pc = 0x4CCE;
            }
            0x4CCE => {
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
                    pc = 0x4CDB;
                    continue;
                }
                pc = 0x4CDA;
            }
            0x4CDA => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x4CDB;
            }
            0x4CDB => {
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
                    pc = 0x4CC9;
                    continue;
                }
                pc = 0x4CE7;
            }
            0x4CE7 => {
                h.a = h.c;
                h.wr(0xC8D8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4CEC`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4cec(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4CEC;
    loop {
        match pc {
            0x4CEC => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x4D01;
            }
            0x4D01 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4D14;
                    continue;
                }
                pc = 0x4D06;
            }
            0x4D06 => {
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
                    pc = 0x4D14;
                    continue;
                }
                pc = 0x4D12;
            }
            0x4D12 => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4D14;
            }
            0x4D14 => {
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
                    pc = 0x4D01;
                    continue;
                }
                pc = 0x4D21;
            }
            0x4D21 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4D22`: reads `$C825`; calls home routines `$00:$096D`; calls `$15:$4860`, `$15:$4D45`, `$15:$4D73`, `$15:$5DC0`, `$15:$5E7C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4d22(h: &mut Home) {
    let mut pc: u16 = 0x4D22;
    loop {
        match pc {
            0x4D22 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4D27;
            }
            0x4D27 => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                b15_5e7c(h);
                b15_4860(h);
                b15_4d73(h);
                b15_4d45(h);
                b15_5dc0(h);
                h.set_hl(0x022A);
                dispatch_home("far_set_map", h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4D45`: reads `$C8D8`; calls `$15:$48E5`, `$15:$5D8F`, `$15:$5FE3`, `$15:$6080`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4d45(h: &mut Home) {
    h.set_de(0x6928);
    b15_5d8f(h);
    b15_48e5(h);
    h.set_de(0x67B5);
    b15_5d8f(h);
    h.set_de(0x680F);
    b15_5d8f(h);
    h.set_de(0x2E07);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x4E4D);
    h.b = 0x04;
    h.a = h.rd(0xC8D8);
    h.c = h.a;
    h.set_hl(0xC8DA);
    b15_6080(h);
}

/// `$15:$4D73` (also entered at `$15:$4D8D`): reads `$C8DB`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$15:$4D8D`, `$15:$5E2E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4d73(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D73;
    loop {
        match pc {
            0x4D73 => {
                h.a = h.rd(0xC8DB);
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
                h.set_hl(0x9100);
                b15_4d8d(h);
                b15_4d8d(h);
                b15_4d8d(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4DAE;
                    continue;
                }
                pc = 0x4D94;
            }
            0x4D94 => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b15_5e2e(h);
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
            0x4DAE => {
                h.b = 0x20;
                pc = 0x4DB0;
            }
            0x4DB0 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4DB0;
                    continue;
                }
                pc = 0x4DBC;
            }
            0x4DBC => {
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

/// `$15:$4D8D`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$15:$5E2E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4d8d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D8D;
    loop {
        match pc {
            0x4D8D => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4DAE;
                    continue;
                }
                pc = 0x4D94;
            }
            0x4D94 => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b15_5e2e(h);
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
            0x4DAE => {
                h.b = 0x20;
                pc = 0x4DB0;
            }
            0x4DB0 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4DB0;
                    continue;
                }
                pc = 0x4DBC;
            }
            0x4DBC => {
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

/// `$15:$4DC8`: reads `$C825`, `$C846`, `$C850`, `$C8D8`, `$C8DA`, `$C8DB`; writes `$C8D2`, `$C8DC`, `$C8DD`, `$CAC0`; calls home routines `$00:$1B2C`; calls `$15:$4860`, `$15:$48E5`, `$15:$4D73`, `$15:$5391`, `$15:$5DC0`, `$15:$5EFC`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4dc8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4DC8;
    loop {
        match pc {
            0x4DC8 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4DCD;
            }
            0x4DCD => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4DD2;
            }
            0x4DD2 => {
                b15_5391(h);
                if h.zero {
                    return;
                }
                pc = 0x4DD6;
            }
            0x4DD6 => {
                h.set_de(0x4E4D);
                h.set_hl(0xC8DA);
                h.a = h.rd(0xC8D8);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b15_5efc(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4DFA;
                    continue;
                }
                pc = 0x4DF1;
            }
            0x4DF1 => {
                b15_4860(h);
                b15_48e5(h);
                b15_5dc0(h);
                pc = 0x4DFA;
            }
            0x4DFA => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DB);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4E0D;
                    continue;
                }
                pc = 0x4E01;
            }
            0x4E01 => {
                b15_4d73(h);
                b15_4860(h);
                b15_48e5(h);
                b15_5dc0(h);
                pc = 0x4E0D;
            }
            0x4E0D => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4E1B;
                    continue;
                }
                pc = 0x4E14;
            }
            0x4E14 => {
                h.a = 0x0B;
                h.wr(0xC8D2, h.a);
                pc = 0x4E4C;
                continue;
            }
            0x4E1B => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4E4C;
                    continue;
                }
                pc = 0x4E23;
            }
            0x4E23 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                h.wr(0xC8DD, h.a);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8DA);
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
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4E4C;
            }
            0x4E4C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4E59`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4e59(h: &mut Home) {
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$4E5E`: reads `$C825`; calls `$15:$4E71`, `$15:$5DC0`, `$15:$5E7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4e5e(h: &mut Home) {
    let mut pc: u16 = 0x4E5E;
    loop {
        match pc {
            0x4E5E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4E63;
            }
            0x4E63 => {
                b15_5e7c(h);
                b15_4e71(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4E71`: reads `$C8DC`; calls `$15:$4D45`, `$15:$5D8F`, `$15:$5FE3`, `$15:$60A2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4e71(h: &mut Home) {
    b15_4d45(h);
    h.set_de(0x6849);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x4F0E);
    h.a = h.rd(0xC8DC);
    b15_60a2(h);
}

/// `$15:$4E87`: reads `$C846`, `$C8DC`, `$CAC0`; writes `$C8D2`, `$C90D`, `$C90E`; calls home routines `$00:$096D`, `$00:$1B2C`, `$00:$223B`; calls `$15:$4860`, `$15:$4D45`, `$15:$4D73`, `$15:$4F14`, `$15:$5391`, `$15:$5DC0`, `$15:$5E7C`, `$15:$5F85`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4e87(h: &mut Home) {
    let mut pc: u16 = 0x4E87;
    loop {
        match pc {
            0x4E87 => {
                b15_5391(h);
                if h.zero {
                    return;
                }
                pc = 0x4E8B;
            }
            0x4E8B => {
                h.set_de(0x4F0E);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b15_5f85(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4EBB;
                    continue;
                }
                pc = 0x4E9D;
            }
            0x4E9D => {
                b15_5e7c(h);
                b15_4860(h);
                b15_4d73(h);
                b15_4d45(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x4F0D;
                continue;
            }
            0x4EBB => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4F0D;
                    continue;
                }
                pc = 0x4EC3;
            }
            0x4EC3 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4EDD;
                    continue;
                }
                pc = 0x4ECF;
            }
            0x4ECF => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4F0D;
                continue;
            }
            0x4EDD => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xCAC0);
                h.b = h.a;
                b15_4f14(h);
                if !h.zero {
                    pc = 0x4F00;
                    continue;
                }
                pc = 0x4EF2;
            }
            0x4EF2 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x4F0D;
                    continue;
                }
                pc = 0x4F00;
            }
            0x4F00 => {
                h.set_hl(0x025C);
                dispatch_home("far_set_map", h);
                h.a = 0x23;
                h.wr(0xC8D2, h.a);
                pc = 0x4F0D;
                continue;
            }
            0x4F0D => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4F14`: calls home routines `$00:$20EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4f14(h: &mut Home) {
    let mut pc: u16 = 0x4F14;
    loop {
        match pc {
            0x4F14 => {
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4F55;
                    continue;
                }
                pc = 0x4F1D;
            }
            0x4F1D => {
                h.set_hl(0xA1F3);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4F55;
                    continue;
                }
                pc = 0x4F26;
            }
            0x4F26 => {
                h.set_hl(0xA1F4);
                dispatch_home("sram_read", h);
                h.cp(h.b);
                if h.zero {
                    pc = 0x4F57;
                    continue;
                }
                pc = 0x4F2F;
            }
            0x4F2F => {
                h.set_hl(0xA1F3);
                dispatch_home("sram_read", h);
                h.cp(0x01);
                if h.zero {
                    pc = 0x4F55;
                    continue;
                }
                pc = 0x4F39;
            }
            0x4F39 => {
                h.set_hl(0xA1F5);
                dispatch_home("sram_read", h);
                h.cp(h.b);
                if h.zero {
                    pc = 0x4F57;
                    continue;
                }
                pc = 0x4F42;
            }
            0x4F42 => {
                h.set_hl(0xA1F3);
                dispatch_home("sram_read", h);
                h.cp(0x02);
                if h.zero {
                    pc = 0x4F55;
                    continue;
                }
                pc = 0x4F4C;
            }
            0x4F4C => {
                h.set_hl(0xA1F6);
                dispatch_home("sram_read", h);
                h.cp(h.b);
                if h.zero {
                    pc = 0x4F57;
                    continue;
                }
                pc = 0x4F55;
            }
            0x4F55 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            0x4F57 => {
                h.a = 0x01;
                let v = h.a;
                h.or(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4F5B`: reads `$C906`; writes `$C8EB`, `$C906`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4f5b(h: &mut Home) {
    let mut pc: u16 = 0x4F5B;
    loop {
        match pc {
            0x4F5B => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                h.set_hl(0x0701);
                h.call_out(0x0010);
                h.a = h.rd(0xC906);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4F6C;
            }
            0x4F6C => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4F71`: writes `$C8D2`; calls home routines `$00:$0609`, `$00:$096D`, `$00:$1577`; calls `$15:$4860`, `$15:$4AFB`, `$15:$4D45`, `$15:$4D73`, `$15:$4E71`, `$15:$5DC0`, `$15:$5E7C`; hands off to `$0609`, `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4f71(h: &mut Home) {
    h.set_de(0x2E1E);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    h.set_de(0x2E1F);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_hl(0x022A);
    dispatch_home("far_set_map", h);
    h.call_out(0x0609);
    b15_5e7c(h);
    b15_4860(h);
    b15_4d73(h);
    b15_4d45(h);
    b15_4e71(h);
    b15_4afb(h);
    b15_5dc0(h);
    h.a = 0x12;
    h.wr(0xC8D2, h.a);
}

/// `$15:$4FA7`: writes `$C873`; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4fa7(h: &mut Home) {
    h.set_hl(0x021F);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.a = 0x01;
    h.wr(0xC873, h.a);
}

/// `$15:$4FB7`: reads `$C86E`, `$CAC0`; writes `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874`, `$C875`, `$C8BA` ...; calls home routines `$00:$223B`; calls `$15:$5391`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4fb7(h: &mut Home) {
    let mut pc: u16 = 0x4FB7;
    loop {
        match pc {
            0x4FB7 => {
                b15_5391(h);
                if h.zero {
                    return;
                }
                pc = 0x4FBB;
            }
            0x4FBB => {
                h.a = h.rd(0xC86E);
                h.cp(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x4FC1;
            }
            0x4FC1 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x95;
                h.wr(0xC871, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC872, h.a);
                h.a = h.rd(0xCAC0);
                h.wr(0xC8BA, h.a);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.l;
                h.wr(0xC874, h.a);
                h.a = h.h;
                h.wr(0xC875, h.a);
                h.set_hl(0xD6FA);
                h.a = h.l;
                h.wr(0xC86F, h.a);
                h.a = h.h;
                h.wr(0xC870, h.a);
                h.a = 0xFF;
                h.wr(0xC873, h.a);
                h.a = 0x01;
                h.wr(0xC8C7, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$4FF8`: reads `$C86E`; writes `$C825`, `$C873`, `$C8C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_4ff8(h: &mut Home) {
    let mut pc: u16 = 0x4FF8;
    loop {
        match pc {
            0x4FF8 => {
                h.a = h.rd(0xC86E);
                h.cp(0xF0);
                if !h.zero {
                    return;
                }
                pc = 0x4FFE;
            }
            0x4FFE => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8C7, h.a);
                h.a = 0x00;
                h.wr(0xC873, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC825, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5010`: reads `$C825`; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5010(h: &mut Home) {
    let mut pc: u16 = 0x5010;
    loop {
        match pc {
            0x5010 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5015;
            }
            0x5015 => {
                h.set_hl(0x022B);
                dispatch_home("far_set_map", h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5020`: reads `$C825`; writes `$C8DD`; calls `$15:$5037`, `$15:$5DC0`, `$15:$5E7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5020(h: &mut Home) {
    let mut pc: u16 = 0x5020;
    loop {
        match pc {
            0x5020 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5025;
            }
            0x5025 => {
                b15_5e7c(h);
                b15_5037(h);
                b15_5dc0(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5037`: reads `$C8DD`; calls `$15:$4D45`, `$15:$5D8F`, `$15:$5FE3`, `$15:$60A2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5037(h: &mut Home) {
    b15_4d45(h);
    h.set_de(0x6898);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x50DB);
    h.a = h.rd(0xC8DD);
    b15_60a2(h);
}

/// `$15:$504D`: reads `$C846`, `$C86E`, `$C8DD`, `$D6FA`; writes `$C873`, `$C8D2`, `$C90D`, `$C90E`; calls home routines `$00:$096D`, `$00:$1B2C`; calls `$15:$5F85`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_504d(h: &mut Home) {
    let mut pc: u16 = 0x504D;
    loop {
        match pc {
            0x504D => {
                h.a = h.rd(0xC86E);
                h.cp(0xFE);
                if !h.zero {
                    pc = 0x5067;
                    continue;
                }
                pc = 0x5054;
            }
            0x5054 => {
                h.set_hl(0x022E);
                dispatch_home("far_set_map", h);
                h.a = 0x1E;
                h.wr(0xC8D2, h.a);
                h.a = 0xFE;
                h.wr(0xC873, h.a);
                pc = 0x50DA;
                continue;
            }
            0x5067 => {
                h.set_de(0x50DB);
                h.set_hl(0xC8DD);
                h.b = 0x03;
                b15_5f85(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x508C;
                    continue;
                }
                pc = 0x5079;
            }
            0x5079 => {
                h.set_hl(0x022D);
                dispatch_home("far_set_map", h);
                h.a = 0x1E;
                h.wr(0xC8D2, h.a);
                h.a = 0xFE;
                h.wr(0xC873, h.a);
                pc = 0x50DA;
                continue;
            }
            0x508C => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x50DA;
                    continue;
                }
                pc = 0x5094;
            }
            0x5094 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DD);
                h.cp(0x80);
                if h.zero {
                    pc = 0x50C6;
                    continue;
                }
                pc = 0x50A0;
            }
            0x50A0 => {
                h.cp(0x82);
                if h.zero {
                    pc = 0x5079;
                    continue;
                }
                pc = 0x50A4;
            }
            0x50A4 => {
                h.a = h.rd(0xD6FA);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x50B8;
                    continue;
                }
                pc = 0x50AA;
            }
            0x50AA => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x50DA;
                continue;
            }
            0x50B8 => {
                h.set_hl(0x022F);
                dispatch_home("far_set_map", h);
                h.a = 0x19;
                h.wr(0xC8D2, h.a);
                pc = 0x50DA;
                continue;
            }
            0x50C6 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x50DA;
            }
            0x50DA => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$50E3`: reads `$C906`; writes `$C8EB`, `$C906`, `$CAC0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_50e3(h: &mut Home) {
    let mut pc: u16 = 0x50E3;
    loop {
        match pc {
            0x50E3 => {
                h.a = 0x15;
                h.wr(0xCAC0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                h.set_hl(0x0701);
                h.call_out(0x0010);
                h.a = h.rd(0xC906);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x50F9;
            }
            0x50F9 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$50FE`: writes `$C8D2`; calls home routines `$00:$0609`, `$00:$096D`, `$00:$1577`; calls `$15:$4860`, `$15:$4AFB`, `$15:$4D45`, `$15:$4D73`, `$15:$5037`, `$15:$5DC0`, `$15:$5E7C`; hands off to `$0609`, `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_50fe(h: &mut Home) {
    h.set_de(0x2E1E);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    h.set_de(0x2E1F);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_hl(0x022B);
    dispatch_home("far_set_map", h);
    h.call_out(0x0609);
    b15_5e7c(h);
    b15_4860(h);
    b15_4d73(h);
    b15_4d45(h);
    b15_4afb(h);
    b15_5037(h);
    b15_5dc0(h);
    h.a = 0x1A;
    h.wr(0xC8D2, h.a);
}

/// `$15:$5134`: reads `$C86E`; writes `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874`, `$C875`, `$C8C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5134(h: &mut Home) {
    let mut pc: u16 = 0x5134;
    loop {
        match pc {
            0x5134 => {
                h.a = h.rd(0xC86E);
                h.cp(0xFE);
                if !h.zero {
                    return;
                }
                pc = 0x513A;
            }
            0x513A => {
                h.a = 0x64;
                h.wr(0xC871, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC872, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC874, h.a);
                h.a = h.h;
                h.wr(0xC875, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC86F, h.a);
                h.a = h.h;
                h.wr(0xC870, h.a);
                h.a = 0xFF;
                h.wr(0xC873, h.a);
                h.a = 0x01;
                h.wr(0xC8C7, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5168`: reads `$C86E`; writes `$C863`, `$C864`, `$C865`, `$C866`, `$C86C`, `$C86D`, `$C86E`, `$C873` ...; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5168(h: &mut Home) {
    let mut pc: u16 = 0x5168;
    loop {
        match pc {
            0x5168 => {
                h.a = h.rd(0xC86E);
                h.cp(0xF0);
                if !h.zero {
                    return;
                }
                pc = 0x516E;
            }
            0x516E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8C7, h.a);
                h.set_hl(0xC88A);
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC865, h.a);
                h.a = 0x00;
                h.wr(0xC866, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC863, h.a);
                h.wr(0xC864, h.a);
                h.wr(0xC86C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86E, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC873, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86D, h.a);
                h.a = 0x04;
                h.call_out(0x1688);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$51AA`: writes `$C873`; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_51aa(h: &mut Home) {
    h.set_hl(0x021F);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.a = 0x01;
    h.wr(0xC873, h.a);
}

/// `$15:$51BA`: reads `$C0EC`, `$C0ED`, `$C0EE`, `$C86E`, `$C8C4`, `$C8C5`, `$C8C6`; writes `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874`, `$C875`, `$C8C3` ...; calls home routines `$00:$096D`; calls `$15:$5287`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_51ba(h: &mut Home) {
    let mut pc: u16 = 0x51BA;
    loop {
        match pc {
            0x51BA => {
                h.a = h.rd(0xC86E);
                h.cp(0xFE);
                if !h.zero {
                    pc = 0x51D4;
                    continue;
                }
                pc = 0x51C1;
            }
            0x51C1 => {
                h.set_hl(0x022E);
                dispatch_home("far_set_map", h);
                h.a = 0x1E;
                h.wr(0xC8D2, h.a);
                h.a = 0xFE;
                h.wr(0xC873, h.a);
                pc = 0x5286;
                continue;
            }
            0x51D4 => {
                h.a = h.rd(0xC86E);
                h.cp(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x51DA;
            }
            0x51DA => {
                h.a = h.rd(0xC0EC);
                h.set_de(0xC300);
                b15_5287(h);
                h.a = h.rd(0xC0ED);
                h.set_de(0xC395);
                b15_5287(h);
                h.a = h.rd(0xC0EE);
                h.set_de(0xC42A);
                b15_5287(h);
                h.set_hl(0xC300);
                h.set_de(0xCAC1);
                h.b = 0x95;
                pc = 0x51FD;
            }
            0x51FD => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x51FD;
                    continue;
                }
                pc = 0x5209;
            }
            0x5209 => {
                h.a = h.rd(0xC0EC);
                h.wr(0xC8C4, h.a);
                h.a = h.rd(0xC0ED);
                h.wr(0xC8C5, h.a);
                h.a = h.rd(0xC0EE);
                h.wr(0xC8C6, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8C3, h.a);
                h.a = h.rd(0xC8C4);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5243;
                    continue;
                }
                pc = 0x5226;
            }
            0x5226 => {
                h.a = 0x01;
                h.wr(0xC8C3, h.a);
                h.a = h.rd(0xC8C5);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5243;
                    continue;
                }
                pc = 0x5232;
            }
            0x5232 => {
                h.a = 0x02;
                h.wr(0xC8C3, h.a);
                h.a = h.rd(0xC8C6);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x5243;
                    continue;
                }
                pc = 0x523E;
            }
            0x523E => {
                h.a = 0x03;
                h.wr(0xC8C3, h.a);
                pc = 0x5243;
            }
            0x5243 => {
                h.set_hl(0xCA42);
                h.set_de(0xCACD);
                h.b = 0x08;
                pc = 0x524B;
            }
            0x524B => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x524B;
                    continue;
                }
                pc = 0x5251;
            }
            0x5251 => {
                h.set_hl(0x01BF);
                h.a = h.l;
                h.wr(0xC871, h.a);
                h.a = h.h;
                h.wr(0xC872, h.a);
                h.set_hl(0xCAC1);
                h.a = h.l;
                h.wr(0xC874, h.a);
                h.a = h.h;
                h.wr(0xC875, h.a);
                h.set_hl(0xCD15);
                h.a = h.l;
                h.wr(0xC86F, h.a);
                h.a = h.h;
                h.wr(0xC870, h.a);
                h.a = 0xFF;
                h.wr(0xC873, h.a);
                h.a = 0x01;
                h.wr(0xC8C7, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0x022C);
                dispatch_home("far_set_map", h);
                pc = 0x5286;
            }
            0x5286 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5287`: calls home routines `$00:$223B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5287(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5287;
    loop {
        match pc {
            0x5287 => {
                h.and(0x7F);
                h.cp(0x7F);
                if !h.zero {
                    pc = 0x5290;
                    continue;
                }
                pc = 0x528D;
            }
            0x528D => {
                let v = h.a;
                h.xor(v);
                h.wr(h.de(), h.a);
                return;
            }
            0x5290 => {
                st.push(h.de());
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.b = 0x95;
                pc = 0x529A;
            }
            0x529A => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x529A;
                    continue;
                }
                pc = 0x52A0;
            }
            0x52A0 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$52A1`: reads `$C863`, `$C86E`, `$C8BA`, `$CAC1`, `$CB56`, `$CBEB`; writes `$C865`, `$C866`, `$C86E`, `$C873`, `$C8BA`, `$C8C7`, `$CA8D`, `$CA8E` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_52a1(h: &mut Home) {
    let mut pc: u16 = 0x52A1;
    loop {
        match pc {
            0x52A1 => {
                h.a = h.rd(0xC86E);
                h.cp(0xF0);
                if !h.zero {
                    return;
                }
                pc = 0x52A7;
            }
            0x52A7 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8C7, h.a);
                h.set_hl(0x010B);
                h.call_out(0x0010);
                h.set_hl(0xCAC1);
                h.set_de(0xCAC1);
                h.b = 0x95;
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x52C1;
                    continue;
                }
                pc = 0x52BE;
            }
            0x52BE => {
                h.set_de(0xCD15);
                pc = 0x52C1;
            }
            0x52C1 => {
                h.c = h.rd(h.hl());
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.c = h.rd(h.hl());
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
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
                    pc = 0x52C1;
                    continue;
                }
                pc = 0x52D6;
            }
            0x52D6 => {
                h.a = 0xFF;
                h.wr(0xCA8E, h.a);
                h.wr(0xCA8F, h.a);
                h.wr(0xCA90, h.a);
                h.b = 0x00;
                h.a = h.rd(0xCAC1);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5307;
                    continue;
                }
                pc = 0x52E9;
            }
            0x52E9 => {
                h.a = 0x00;
                h.wr(0xCA8E, h.a);
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                h.a = h.rd(0xCB56);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5307;
                    continue;
                }
                pc = 0x52F5;
            }
            0x52F5 => {
                h.a = 0x01;
                h.wr(0xCA8F, h.a);
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                h.a = h.rd(0xCBEB);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5307;
                    continue;
                }
                pc = 0x5301;
            }
            0x5301 => {
                h.a = 0x02;
                h.wr(0xCA90, h.a);
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                pc = 0x5307;
            }
            0x5307 => {
                h.a = h.b;
                h.wr(0xCA8D, h.a);
                h.a = h.rd(0xC8BA);
                h.cp(0x14);
                if !h.zero {
                    pc = 0x5317;
                    continue;
                }
                pc = 0x5312;
            }
            0x5312 => {
                h.a = 0xFF;
                h.wr(0xC8BA, h.a);
                pc = 0x5317;
            }
            0x5317 => {
                h.set_hl(0xC88A);
                h.a = 0x02;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xC865, h.a);
                h.a = 0x00;
                h.wr(0xC866, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC873, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$533C`: reads `$C825`; writes `$C8D2`; calls home routines `$00:$096D`; calls `$15:$4860`, `$15:$4D45`, `$15:$4D73`, `$15:$5DC0`, `$15:$5E7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_533c(h: &mut Home) {
    let mut pc: u16 = 0x533C;
    loop {
        match pc {
            0x533C => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5341;
            }
            0x5341 => {
                b15_5e7c(h);
                b15_4860(h);
                b15_4d73(h);
                b15_4d45(h);
                b15_5dc0(h);
                h.set_hl(0x022A);
                dispatch_home("far_set_map", h);
                h.a = 0x10;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$535C`: reads `$C86E`; writes `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874`, `$C875`, `$C8C7` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_535c(h: &mut Home) {
    let mut pc: u16 = 0x535C;
    loop {
        match pc {
            0x535C => {
                h.a = h.rd(0xC86E);
                h.cp(0xFD);
                if !h.zero {
                    return;
                }
                pc = 0x5362;
            }
            0x5362 => {
                h.a = 0x64;
                h.wr(0xC871, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC872, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC874, h.a);
                h.a = h.h;
                h.wr(0xC875, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC86F, h.a);
                h.a = h.h;
                h.wr(0xC870, h.a);
                h.a = 0xFF;
                h.wr(0xC873, h.a);
                h.a = 0x1F;
                h.wr(0xC8D2, h.a);
                h.a = 0x01;
                h.wr(0xC8C7, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5391`: reads `$C86E`; writes `$C873`, `$C8D2`; calls home routines `$00:$096D`; calls `$15:$5D8F`, `$15:$5DC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5391(h: &mut Home) {
    let mut pc: u16 = 0x5391;
    loop {
        match pc {
            0x5391 => {
                h.a = h.rd(0xC86E);
                h.cp(0xFD);
                if !h.zero {
                    return;
                }
                pc = 0x5397;
            }
            0x5397 => {
                h.set_hl(0x022E);
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b15_5d8f(h);
                b15_5dc0(h);
                h.a = 0x24;
                h.wr(0xC8D2, h.a);
                h.a = 0xFD;
                h.wr(0xC873, h.a);
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$53B2`: reads `$C8A4`, `$C90E`, `$CAC0`; calls home routines `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_53b2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x53B2;
    loop {
        match pc {
            0x53B2 => {
                h.a = h.rd(0xC90E);
                h.cp(0x05);
                if !h.zero {
                    return;
                }
                pc = 0x53B8;
            }
            0x53B8 => {
                h.set_hl(0xCACA);
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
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
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x53E1;
                    continue;
                }
                pc = 0x53DF;
            }
            0x53DF => {
                h.b = 0x01;
                pc = 0x53E1;
            }
            0x53E1 => {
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

/// `$15:$53EE`: reads `$C8A4`, `$C90E`, `$CAC0`; calls home routines `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_53ee(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x53EE;
    loop {
        match pc {
            0x53EE => {
                h.a = h.rd(0xC90E);
                h.cp(0x09);
                if !h.zero {
                    return;
                }
                pc = 0x53F4;
            }
            0x53F4 => {
                h.set_hl(0xCAD6);
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5401;
            }
            0x5401 => {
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
                    pc = 0x5420;
                    continue;
                }
                pc = 0x541E;
            }
            0x541E => {
                h.b = 0x01;
                pc = 0x5420;
            }
            0x5420 => {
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
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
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
                    pc = 0x5455;
                    continue;
                }
                pc = 0x5453;
            }
            0x5453 => {
                h.b = 0x01;
                pc = 0x5455;
            }
            0x5455 => {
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

/// `$15:$5462`: reads `$C8D2`; calls home routines `$00:$047E`; calls `$15:$5C60`, `$15:$5C9C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5462(h: &mut Home) {
    let mut pc: u16 = 0x5462;
    loop {
        match pc {
            0x5462 => {
                dispatch_home("script_tick", h);
                h.a = h.rd(0xC8D2);
                h.cp(0x06);
                if h.zero {
                    pc = 0x5471;
                    continue;
                }
                pc = 0x546C;
            }
            0x546C => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x5471;
                    continue;
                }
                pc = 0x5470;
            }
            0x5470 => {
                return;
            }
            0x5471 => {
                b15_5c60(h);
                b15_5c9c(h);
                h.set_hl(0x1702);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$547C`: reads `$C8D2`; dispatches through `rst $00` jump tables of 26 entries; calls `$15:$54B4`, `$15:$551F`, `$15:$55BF`, `$15:$5659`, `$15:$565E`, `$15:$5687`, `$15:$572F`, `$15:$5745` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_547c(h: &mut Home) {
    let mut pc: u16 = 0x547C;
    loop {
        match pc {
            0x547C => {
                h.a = h.rd(0xC8D2);
                h.set_hl(0x5480);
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
            0x54B4 => {
                b15_54b4(h);
                return;
            }
            0x551F => {
                b15_551f(h);
                return;
            }
            0x55BF => {
                b15_55bf(h);
                return;
            }
            0x5659 => {
                b15_5659(h);
                return;
            }
            0x565E => {
                b15_565e(h);
                return;
            }
            0x5687 => {
                b15_5687(h);
                return;
            }
            0x572F => {
                b15_572f(h);
                return;
            }
            0x5745 => {
                b15_5745(h);
                return;
            }
            0x5775 => {
                b15_5775(h);
                return;
            }
            0x5785 => {
                b15_5785(h);
                return;
            }
            0x57C3 => {
                b15_57c3(h);
                return;
            }
            0x582F => {
                b15_582f(h);
                return;
            }
            0x583A => {
                b15_583a(h);
                return;
            }
            0x5863 => {
                b15_5863(h);
                return;
            }
            0x58E9 => {
                b15_58e9(h);
                return;
            }
            0x5904 => {
                b15_5904(h);
                return;
            }
            0x5934 => {
                b15_5934(h);
                return;
            }
            0x595C => {
                b15_595c(h);
                return;
            }
            0x5990 => {
                b15_5990(h);
                return;
            }
            0x59D2 => {
                b15_59d2(h);
                return;
            }
            0x59E1 => {
                b15_59e1(h);
                return;
            }
            0x5A0F => {
                b15_5a0f(h);
                return;
            }
            0x5A7B => {
                b15_5a7b(h);
                return;
            }
            0x5A8B => {
                b15_5a8b(h);
                return;
            }
            0x5ADF => {
                b15_5adf(h);
                return;
            }
            0x5C0A => {
                b15_5c0a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$54B4`: calls `$15:$54BF`, `$15:$54E9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_54b4(h: &mut Home) {
    b15_54bf(h);
    b15_54e9(h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$54BF`: writes `$C8D8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_54bf(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x54BF;
    loop {
        match pc {
            0x54BF => {
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x54C6;
            }
            0x54C6 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x54D8;
                    continue;
                }
                pc = 0x54CB;
            }
            0x54CB => {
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
                    pc = 0x54D8;
                    continue;
                }
                pc = 0x54D7;
            }
            0x54D7 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x54D8;
            }
            0x54D8 => {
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
                    pc = 0x54C6;
                    continue;
                }
                pc = 0x54E4;
            }
            0x54E4 => {
                h.a = h.c;
                h.wr(0xC8D8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$54E9`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_54e9(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x54E9;
    loop {
        match pc {
            0x54E9 => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x14;
                h.c = 0x00;
                pc = 0x54FE;
            }
            0x54FE => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5511;
                    continue;
                }
                pc = 0x5503;
            }
            0x5503 => {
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
                    pc = 0x5511;
                    continue;
                }
                pc = 0x550F;
            }
            0x550F => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5511;
            }
            0x5511 => {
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
                    pc = 0x54FE;
                    continue;
                }
                pc = 0x551E;
            }
            0x551E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$551F`: reads `$C825`; calls home routines `$00:$096D`; calls `$15:$4860`, `$15:$5542`, `$15:$556A`, `$15:$5DC0`, `$15:$5E7C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_551f(h: &mut Home) {
    let mut pc: u16 = 0x551F;
    loop {
        match pc {
            0x551F => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5524;
            }
            0x5524 => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                b15_5e7c(h);
                b15_4860(h);
                b15_556a(h);
                b15_5542(h);
                b15_5dc0(h);
                h.set_hl(0x021C);
                dispatch_home("far_set_map", h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5542`: reads `$C8D8`; calls `$15:$48E5`, `$15:$5D8F`, `$15:$5FE3`, `$15:$6080`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5542(h: &mut Home) {
    h.set_de(0x6928);
    b15_5d8f(h);
    b15_48e5(h);
    h.set_de(0x67B5);
    b15_5d8f(h);
    h.set_de(0x2E07);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x564D);
    h.b = 0x04;
    h.a = h.rd(0xC8D8);
    h.c = h.a;
    h.set_hl(0xC8DA);
    b15_6080(h);
}

/// `$15:$556A` (also entered at `$15:$5584`): reads `$C8DB`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$15:$5584`, `$15:$5E2E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_556a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x556A;
    loop {
        match pc {
            0x556A => {
                h.a = h.rd(0xC8DB);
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
                h.set_hl(0x9100);
                b15_5584(h);
                b15_5584(h);
                b15_5584(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x55A5;
                    continue;
                }
                pc = 0x558B;
            }
            0x558B => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b15_5e2e(h);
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
            0x55A5 => {
                h.b = 0x20;
                pc = 0x55A7;
            }
            0x55A7 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x55A7;
                    continue;
                }
                pc = 0x55B3;
            }
            0x55B3 => {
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

/// `$15:$5584`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$15:$5E2E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5584(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5584;
    loop {
        match pc {
            0x5584 => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x55A5;
                    continue;
                }
                pc = 0x558B;
            }
            0x558B => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b15_5e2e(h);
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
            0x55A5 => {
                h.b = 0x20;
                pc = 0x55A7;
            }
            0x55A7 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x55A7;
                    continue;
                }
                pc = 0x55B3;
            }
            0x55B3 => {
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

/// `$15:$55BF`: reads `$C825`, `$C846`, `$C850`, `$C8D8`, `$C8DA`, `$C8DB`; writes `$C873`, `$C8D2`, `$C8DC`, `$CAC0`; calls home routines `$00:$096D`, `$00:$1B2C`; calls `$15:$4860`, `$15:$48E5`, `$15:$556A`, `$15:$5C3F`, `$15:$5DC0`, `$15:$5EFC`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_55bf(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x55BF;
    loop {
        match pc {
            0x55BF => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x55C4;
            }
            0x55C4 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x55C9;
            }
            0x55C9 => {
                b15_5c3f(h);
                if h.zero {
                    return;
                }
                pc = 0x55CD;
            }
            0x55CD => {
                h.set_de(0x564D);
                h.set_hl(0xC8DA);
                h.a = h.rd(0xC8D8);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b15_5efc(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DA);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x55F1;
                    continue;
                }
                pc = 0x55E8;
            }
            0x55E8 => {
                b15_4860(h);
                b15_48e5(h);
                b15_5dc0(h);
                pc = 0x55F1;
            }
            0x55F1 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8DB);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x5604;
                    continue;
                }
                pc = 0x55F8;
            }
            0x55F8 => {
                b15_556a(h);
                b15_4860(h);
                b15_48e5(h);
                b15_5dc0(h);
                pc = 0x5604;
            }
            0x5604 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x561E;
                    continue;
                }
                pc = 0x560C;
            }
            0x560C => {
                h.set_hl(0x0221);
                dispatch_home("far_set_map", h);
                h.a = 0x19;
                h.wr(0xC8D2, h.a);
                h.a = 0xFD;
                h.wr(0xC873, h.a);
                pc = 0x564C;
                continue;
            }
            0x561E => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x564C;
                    continue;
                }
                pc = 0x5626;
            }
            0x5626 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DC, h.a);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8DA);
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
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x564C;
            }
            0x564C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5659`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5659(h: &mut Home) {
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$565E`: reads `$C825`; calls `$15:$5671`, `$15:$5DC0`, `$15:$5E7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_565e(h: &mut Home) {
    let mut pc: u16 = 0x565E;
    loop {
        match pc {
            0x565E => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5663;
            }
            0x5663 => {
                b15_5e7c(h);
                b15_5671(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5671`: reads `$C8DC`; calls `$15:$5542`, `$15:$5D8F`, `$15:$5FE3`, `$15:$60A2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5671(h: &mut Home) {
    b15_5542(h);
    h.set_de(0x6849);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x5729);
    h.a = h.rd(0xC8DC);
    b15_60a2(h);
}

/// `$15:$5687`: reads `$C846`, `$C8DC`, `$CAC0`; writes `$C8D2`, `$C90D`, `$C90E`; calls home routines `$00:$096D`, `$00:$1B2C`, `$00:$223B`; calls `$15:$4860`, `$15:$4F14`, `$15:$5542`, `$15:$556A`, `$15:$5C3F`, `$15:$5DC0`, `$15:$5E7C`, `$15:$5F85`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5687(h: &mut Home) {
    let mut pc: u16 = 0x5687;
    loop {
        match pc {
            0x5687 => {
                b15_5c3f(h);
                if h.zero {
                    return;
                }
                pc = 0x568B;
            }
            0x568B => {
                h.set_de(0x5729);
                h.set_hl(0xC8DC);
                h.b = 0x02;
                b15_5f85(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x56BB;
                    continue;
                }
                pc = 0x569D;
            }
            0x569D => {
                b15_5e7c(h);
                b15_4860(h);
                b15_556a(h);
                b15_5542(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x5728;
                continue;
            }
            0x56BB => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5728;
                    continue;
                }
                pc = 0x56C3;
            }
            0x56C3 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DC);
                h.cp(0x81);
                if h.zero {
                    pc = 0x56DD;
                    continue;
                }
                pc = 0x56CF;
            }
            0x56CF => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5728;
                continue;
            }
            0x56DD => {
                h.a = h.rd(0xCAC0);
                h.b = h.a;
                b15_4f14(h);
                if !h.zero {
                    pc = 0x56F4;
                    continue;
                }
                pc = 0x56E6;
            }
            0x56E6 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                if !h.zero {
                    pc = 0x5701;
                    continue;
                }
                pc = 0x56F4;
            }
            0x56F4 => {
                h.set_hl(0x025D);
                dispatch_home("far_set_map", h);
                h.a = 0x10;
                h.wr(0xC8D2, h.a);
                pc = 0x5728;
                continue;
            }
            0x5701 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x0A);
                if !h.carry {
                    pc = 0x571C;
                    continue;
                }
                pc = 0x570F;
            }
            0x570F => {
                h.set_hl(0x0230);
                dispatch_home("far_set_map", h);
                h.a = 0x10;
                h.wr(0xC8D2, h.a);
                pc = 0x5728;
                continue;
            }
            0x571C => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5728;
            }
            0x5728 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$572F`: reads `$C906`; writes `$C8EB`, `$C906`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_572f(h: &mut Home) {
    let mut pc: u16 = 0x572F;
    loop {
        match pc {
            0x572F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                h.set_hl(0x0701);
                h.call_out(0x0010);
                h.a = h.rd(0xC906);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5740;
            }
            0x5740 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5745`: writes `$C8D2`; calls home routines `$00:$0609`, `$00:$096D`, `$00:$1577`; calls `$15:$4860`, `$15:$556A`, `$15:$5671`, `$15:$5DC0`, `$15:$5E7C`; hands off to `$0609`, `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5745(h: &mut Home) {
    h.set_de(0x2E1E);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    h.set_de(0x2E1F);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_hl(0x021C);
    dispatch_home("far_set_map", h);
    h.call_out(0x0609);
    b15_5e7c(h);
    b15_4860(h);
    b15_556a(h);
    b15_5671(h);
    b15_5dc0(h);
    h.a = 0x05;
    h.wr(0xC8D2, h.a);
}

/// `$15:$5775`: writes `$C873`; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5775(h: &mut Home) {
    h.set_hl(0x021F);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.a = 0x01;
    h.wr(0xC873, h.a);
}

/// `$15:$5785`: reads `$C86E`, `$CAC0`; writes `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874`, `$C875`, `$C8C7`; calls home routines `$00:$223B`; calls `$15:$5C3F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5785(h: &mut Home) {
    let mut pc: u16 = 0x5785;
    loop {
        match pc {
            0x5785 => {
                b15_5c3f(h);
                if h.zero {
                    return;
                }
                pc = 0x5789;
            }
            0x5789 => {
                h.a = h.rd(0xC86E);
                h.cp(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x578F;
            }
            0x578F => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x95;
                h.wr(0xC871, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC872, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.l;
                h.wr(0xC874, h.a);
                h.a = h.h;
                h.wr(0xC875, h.a);
                h.set_hl(0xD6FA);
                h.a = h.l;
                h.wr(0xC86F, h.a);
                h.a = h.h;
                h.wr(0xC870, h.a);
                h.a = 0xFF;
                h.wr(0xC873, h.a);
                h.a = 0x01;
                h.wr(0xC8C7, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$57C3`: reads `$C86E`, `$CAC0`, `$D705`; writes `$C873`, `$C8C7`, `$C8D2`; calls home routines `$00:$096D`, `$00:$1DBE`, `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_57c3(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x57C3;
    loop {
        match pc {
            0x57C3 => {
                h.a = h.rd(0xC86E);
                h.cp(0xF0);
                if !h.zero {
                    return;
                }
                pc = 0x57C9;
            }
            0x57C9 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8C7, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                h.a = h.rd(0xD705);
                h.and(0x01);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.cp(h.b);
                if !h.zero {
                    pc = 0x57EF;
                    continue;
                }
                pc = 0x57E2;
            }
            0x57E2 => {
                h.set_hl(0x021E);
                dispatch_home("far_set_map", h);
                h.a = 0x10;
                h.wr(0xC8D2, h.a);
                pc = 0x582E;
                continue;
            }
            0x57EF => {
                h.a = h.rd(0xCAC0);
                h.d = h.a;
                h.set_hl(0x0107);
                h.call_out(0x0010);
                h.a = h.d;
                h.c = 0x1B;
                dispatch_home("mul_a_c", h);
                st.push(h.hl());
                h.d = 0x15;
                h.set_hl(0x0107);
                h.call_out(0x0010);
                h.a = h.d;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.l;
                h.add(0x7B);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x61);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5825;
                    continue;
                }
                pc = 0x5818;
            }
            0x5818 => {
                h.set_hl(0x025E);
                dispatch_home("far_set_map", h);
                h.a = 0x10;
                h.wr(0xC8D2, h.a);
                pc = 0x582E;
                continue;
            }
            0x5825 => {
                h.a = 0x00;
                h.wr(0xC873, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x582E;
            }
            0x582E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$582F`: calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_582f(h: &mut Home) {
    h.set_hl(0x0220);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$583A`: reads `$C825`; calls `$15:$584D`, `$15:$5DC0`, `$15:$5E7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_583a(h: &mut Home) {
    let mut pc: u16 = 0x583A;
    loop {
        match pc {
            0x583A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x583F;
            }
            0x583F => {
                b15_5e7c(h);
                b15_584d(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$584D`: reads `$C8DD`; calls `$15:$5542`, `$15:$5D8F`, `$15:$5FE3`, `$15:$60A2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_584d(h: &mut Home) {
    b15_5542(h);
    h.set_de(0x68E0);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x58E1);
    h.a = h.rd(0xC8DD);
    b15_60a2(h);
}

/// `$15:$5863`: reads `$C846`, `$C86E`, `$C8DD`; writes `$C873`, `$C8D2`, `$C90D`, `$C90E`; calls home routines `$00:$096D`, `$00:$1B2C`; calls `$15:$5F85`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5863(h: &mut Home) {
    let mut pc: u16 = 0x5863;
    loop {
        match pc {
            0x5863 => {
                h.a = h.rd(0xC86E);
                h.cp(0xFE);
                if !h.zero {
                    pc = 0x587D;
                    continue;
                }
                pc = 0x586A;
            }
            0x586A => {
                h.set_hl(0x0222);
                dispatch_home("far_set_map", h);
                h.a = 0x11;
                h.wr(0xC8D2, h.a);
                h.a = 0xFE;
                h.wr(0xC873, h.a);
                pc = 0x58E0;
                continue;
            }
            0x587D => {
                h.set_de(0x58E1);
                h.set_hl(0xC8DD);
                h.b = 0x03;
                b15_5f85(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x58A2;
                    continue;
                }
                pc = 0x588F;
            }
            0x588F => {
                h.set_hl(0x0221);
                dispatch_home("far_set_map", h);
                h.a = 0x11;
                h.wr(0xC8D2, h.a);
                h.a = 0xFE;
                h.wr(0xC873, h.a);
                pc = 0x58E0;
                continue;
            }
            0x58A2 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x58E0;
                    continue;
                }
                pc = 0x58AA;
            }
            0x58AA => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DD);
                h.cp(0x80);
                if h.zero {
                    pc = 0x58C8;
                    continue;
                }
                pc = 0x58B6;
            }
            0x58B6 => {
                h.cp(0x82);
                if h.zero {
                    pc = 0x588F;
                    continue;
                }
                pc = 0x58BA;
            }
            0x58BA => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x58E0;
                continue;
            }
            0x58C8 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x58E0;
            }
            0x58E0 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$58E9`: reads `$C906`; writes `$C8EB`, `$C906`, `$CAC0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_58e9(h: &mut Home) {
    let mut pc: u16 = 0x58E9;
    loop {
        match pc {
            0x58E9 => {
                h.a = 0x15;
                h.wr(0xCAC0, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                h.set_hl(0x0701);
                h.call_out(0x0010);
                h.a = h.rd(0xC906);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x58FF;
            }
            0x58FF => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5904`: writes `$C8D2`; calls home routines `$00:$0609`, `$00:$096D`, `$00:$1577`; calls `$15:$4860`, `$15:$556A`, `$15:$584D`, `$15:$5DC0`, `$15:$5E7C`; hands off to `$0609`, `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5904(h: &mut Home) {
    h.set_de(0x2E1E);
    h.set_hl(0x9000);
    h.call_out(0x1577);
    h.set_de(0x2E1F);
    h.set_hl(0x8800);
    h.call_out(0x1577);
    h.set_hl(0x0220);
    dispatch_home("far_set_map", h);
    h.call_out(0x0609);
    b15_5e7c(h);
    b15_4860(h);
    b15_556a(h);
    b15_584d(h);
    b15_5dc0(h);
    h.a = 0x0D;
    h.wr(0xC8D2, h.a);
}

/// `$15:$5934`: reads `$C825`; writes `$C873`, `$C8D2`; calls home routines `$00:$0609`, `$00:$096D`; calls `$15:$4860`, `$15:$5542`, `$15:$556A`, `$15:$5DC0`, `$15:$5E7C`; hands off to `$0609`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5934(h: &mut Home) {
    let mut pc: u16 = 0x5934;
    loop {
        match pc {
            0x5934 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5939;
            }
            0x5939 => {
                h.a = 0x00;
                h.wr(0xC873, h.a);
                h.set_hl(0x021C);
                dispatch_home("far_set_map", h);
                h.call_out(0x0609);
                b15_5e7c(h);
                b15_4860(h);
                b15_556a(h);
                b15_5542(h);
                b15_5dc0(h);
                h.a = 0x02;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$595C`: reads `$C86E`; writes `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874`, `$C875`, `$C8C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_595c(h: &mut Home) {
    let mut pc: u16 = 0x595C;
    loop {
        match pc {
            0x595C => {
                h.a = h.rd(0xC86E);
                h.cp(0xFE);
                if !h.zero {
                    return;
                }
                pc = 0x5962;
            }
            0x5962 => {
                h.a = 0x64;
                h.wr(0xC871, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC872, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC874, h.a);
                h.a = h.h;
                h.wr(0xC875, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC86F, h.a);
                h.a = h.h;
                h.wr(0xC870, h.a);
                h.a = 0xFF;
                h.wr(0xC873, h.a);
                h.a = 0x01;
                h.wr(0xC8C7, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5990`: reads `$C86E`; writes `$C863`, `$C864`, `$C865`, `$C866`, `$C86C`, `$C86D`, `$C86E`, `$C873` ...; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5990(h: &mut Home) {
    let mut pc: u16 = 0x5990;
    loop {
        match pc {
            0x5990 => {
                h.a = h.rd(0xC86E);
                h.cp(0xF0);
                if !h.zero {
                    return;
                }
                pc = 0x5996;
            }
            0x5996 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8C7, h.a);
                h.set_hl(0xC88A);
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC865, h.a);
                h.a = 0x00;
                h.wr(0xC866, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC863, h.a);
                h.wr(0xC864, h.a);
                h.wr(0xC86C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86E, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC873, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86D, h.a);
                h.a = 0x04;
                h.call_out(0x1688);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$59D2`: writes `$C8DE`; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_59d2(h: &mut Home) {
    h.set_hl(0x0223);
    dispatch_home("far_set_map", h);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8DE, h.a);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$15:$59E1`: reads `$C825`; calls home routines `$00:$1B2C`; calls `$15:$59F9`, `$15:$5DC0`, `$15:$5E7C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_59e1(h: &mut Home) {
    let mut pc: u16 = 0x59E1;
    loop {
        match pc {
            0x59E1 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x59E6;
            }
            0x59E6 => {
                h.a = 0x5C;
                h.call_out(0x1B2C);
                b15_5e7c(h);
                b15_59f9(h);
                b15_5dc0(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$59F9`: reads `$C8DE`; calls `$15:$584D`, `$15:$5D8F`, `$15:$5FE3`, `$15:$60A2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_59f9(h: &mut Home) {
    b15_584d(h);
    h.set_de(0x6716);
    b15_5d8f(h);
    b15_5fe3(h);
    h.set_de(0x5A75);
    h.a = h.rd(0xC8DE);
    b15_60a2(h);
}

/// `$15:$5A0F`: reads `$C846`, `$C86E`, `$C8DE`; writes `$C873`, `$C8D2`, `$C90D`, `$C90E`; calls home routines `$00:$096D`, `$00:$1B2C`; calls `$15:$584D`, `$15:$5DC0`, `$15:$5E7C`, `$15:$5F85`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5a0f(h: &mut Home) {
    let mut pc: u16 = 0x5A0F;
    loop {
        match pc {
            0x58E0 => {
                return;
            }
            0x5A0F => {
                h.a = h.rd(0xC86E);
                h.cp(0xFE);
                if !h.zero {
                    pc = 0x5A29;
                    continue;
                }
                pc = 0x5A16;
            }
            0x5A16 => {
                h.set_hl(0x0222);
                dispatch_home("far_set_map", h);
                h.a = 0x11;
                h.wr(0xC8D2, h.a);
                h.a = 0xFE;
                h.wr(0xC873, h.a);
                pc = 0x58E0;
                continue;
            }
            0x5A29 => {
                h.set_de(0x5A75);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b15_5f85(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x5A52;
                    continue;
                }
                pc = 0x5A3B;
            }
            0x5A3B => {
                b15_5e7c(h);
                b15_584d(h);
                b15_5dc0(h);
                h.set_hl(0x0220);
                dispatch_home("far_set_map", h);
                h.a = 0x0C;
                h.wr(0xC8D2, h.a);
                pc = 0x5A74;
                continue;
            }
            0x5A52 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5A74;
                    continue;
                }
                pc = 0x5A5A;
            }
            0x5A5A => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x5A3B;
                    continue;
                }
                pc = 0x5A66;
            }
            0x5A66 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x5A74;
                continue;
            }
            0x5A74 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5A7B`: writes `$C873`; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5a7b(h: &mut Home) {
    h.set_hl(0x021F);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.a = 0x01;
    h.wr(0xC873, h.a);
}

/// `$15:$5A8B`: reads `$C86E`; writes `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874`, `$C875`, `$C8C7` ...; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5a8b(h: &mut Home) {
    let mut pc: u16 = 0x5A8B;
    loop {
        match pc {
            0x58E0 => {
                return;
            }
            0x5A8B => {
                h.a = h.rd(0xC86E);
                h.cp(0xFE);
                if !h.zero {
                    pc = 0x5AA5;
                    continue;
                }
                pc = 0x5A92;
            }
            0x5A92 => {
                h.set_hl(0x0222);
                dispatch_home("far_set_map", h);
                h.a = 0x11;
                h.wr(0xC8D2, h.a);
                h.a = 0xFE;
                h.wr(0xC873, h.a);
                pc = 0x58E0;
                continue;
            }
            0x5AA5 => {
                h.a = h.rd(0xC86E);
                h.cp(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x5AAB;
            }
            0x5AAB => {
                h.a = 0x64;
                h.wr(0xC871, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC872, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC874, h.a);
                h.a = h.h;
                h.wr(0xC875, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC86F, h.a);
                h.a = h.h;
                h.wr(0xC870, h.a);
                h.a = 0xFF;
                h.wr(0xC873, h.a);
                h.a = 0x01;
                h.wr(0xC8C7, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0x0224);
                dispatch_home("far_set_map", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5ADF`: reads `$C86E`, `$C8DA`, `$C8DB`, `$CAC0`; writes `$0100`, `$C863`, `$C864`, `$C865`, `$C866`, `$C86C`, `$C86D`, `$C86E` ...; calls home routines `$00:$097A`, `$00:$0C80`, `$00:$1688`, `$00:$2197`, `$00:$223B`; hands off to `$097A`, `$0C80`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5adf(h: &mut Home) {
    let mut pc: u16 = 0x5ADF;
    loop {
        match pc {
            0x5ADF => {
                h.a = h.rd(0xC86E);
                h.cp(0xF0);
                if !h.zero {
                    return;
                }
                pc = 0x5AE5;
            }
            0x5AE5 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8C7, h.a);
                h.set_hl(0xC88A);
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC865, h.a);
                h.a = 0x00;
                h.wr(0xC866, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC863, h.a);
                h.wr(0xC864, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86E, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC873, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86D, h.a);
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8DA);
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
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.set_de(0xD665);
                h.b = 0x95;
                pc = 0x5B41;
            }
            0x5B41 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5B41;
                    continue;
                }
                pc = 0x5B47;
            }
            0x5B47 => {
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.add(0x10);
                h.wr(0xD7CA, h.a);
                h.a = 0x01;
                h.wr(0xD7CB, h.a);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x00);
                h.a = 0x15;
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.add(0x10);
                h.wr(0xD7CC, h.a);
                h.a = 0x01;
                h.wr(0xD7CD, h.a);
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0x1600);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86C, h.a);
                h.set_hl(0xCA94);
                h.set_de(0xA1CE);
                h.b = 0x20;
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                pc = 0x5B93;
            }
            0x5B93 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5B93;
                    continue;
                }
                pc = 0x5B99;
            }
            0x5B99 => {
                h.a = 0x00;
                h.wr(0x0100, h.a);
                dispatch_home("save_extra", h);
                h.a = 0x14;
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.a = 0x15;
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.a = h.rd(0xCAC0);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.l = h.rd(h.hl());
                h.h = 0x05;
                h.set_de(0xC1A0);
                h.call_out(0x097A);
                h.a = 0x04;
                h.wr(0xC8EE, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EA, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8EB, h.a);
                h.a = 0x08;
                h.wr(0xC968, h.a);
                h.wr(0xC96A, h.a);
                h.a = 0x00;
                h.wr(0xC969, h.a);
                h.wr(0xC96B, h.a);
                h.a = 0x00;
                h.wr(0xCA8D, h.a);
                h.a = 0xFF;
                h.wr(0xCA8E, h.a);
                h.a = 0xFF;
                h.wr(0xCA8F, h.a);
                h.a = 0xFF;
                h.wr(0xCA90, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5C0A`: reads `$C86E`; writes `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874`, `$C875`, `$C8C7` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5c0a(h: &mut Home) {
    let mut pc: u16 = 0x5C0A;
    loop {
        match pc {
            0x5C0A => {
                h.a = h.rd(0xC86E);
                h.cp(0xFD);
                if !h.zero {
                    return;
                }
                pc = 0x5C10;
            }
            0x5C10 => {
                h.a = 0x64;
                h.wr(0xC871, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC872, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC874, h.a);
                h.a = h.h;
                h.wr(0xC875, h.a);
                h.set_hl(0xC300);
                h.a = h.l;
                h.wr(0xC86F, h.a);
                h.a = h.h;
                h.wr(0xC870, h.a);
                h.a = 0xFF;
                h.wr(0xC873, h.a);
                h.a = 0x12;
                h.wr(0xC8D2, h.a);
                h.a = 0x01;
                h.wr(0xC8C7, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5C3F`: reads `$C86E`; writes `$C873`, `$C8D2`; calls home routines `$00:$096D`; calls `$15:$5D8F`, `$15:$5DC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5c3f(h: &mut Home) {
    let mut pc: u16 = 0x5C3F;
    loop {
        match pc {
            0x5C3F => {
                h.a = h.rd(0xC86E);
                h.cp(0xFD);
                if !h.zero {
                    return;
                }
                pc = 0x5C45;
            }
            0x5C45 => {
                h.set_hl(0x0222);
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                b15_5d8f(h);
                b15_5dc0(h);
                h.a = 0x19;
                h.wr(0xC8D2, h.a);
                h.a = 0xFD;
                h.wr(0xC873, h.a);
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5C60`: reads `$C8A4`, `$C90E`, `$CAC0`; calls home routines `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5c60(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5C60;
    loop {
        match pc {
            0x5C60 => {
                h.a = h.rd(0xC90E);
                h.cp(0x05);
                if !h.zero {
                    return;
                }
                pc = 0x5C66;
            }
            0x5C66 => {
                h.set_hl(0xCACA);
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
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
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5C8F;
                    continue;
                }
                pc = 0x5C8D;
            }
            0x5C8D => {
                h.b = 0x01;
                pc = 0x5C8F;
            }
            0x5C8F => {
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

/// `$15:$5C9C`: reads `$C8A4`, `$C90E`, `$CAC0`; calls home routines `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5c9c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5C9C;
    loop {
        match pc {
            0x5C9C => {
                h.a = h.rd(0xC90E);
                h.cp(0x09);
                if !h.zero {
                    return;
                }
                pc = 0x5CA2;
            }
            0x5CA2 => {
                h.set_hl(0xCAD6);
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5CAF;
            }
            0x5CAF => {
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
                    pc = 0x5CCE;
                    continue;
                }
                pc = 0x5CCC;
            }
            0x5CCC => {
                h.b = 0x01;
                pc = 0x5CCE;
            }
            0x5CCE => {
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
                h.a = h.rd(0xCAC0);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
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
                    pc = 0x5D03;
                    continue;
                }
                pc = 0x5D01;
            }
            0x5D01 => {
                h.b = 0x01;
                pc = 0x5D03;
            }
            0x5D03 => {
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

/// `$15:$5D10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5d10(h: &mut Home) {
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

/// `$15:$5D1F`: reads `$C8D6`, `$C8D7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5d1f(h: &mut Home) {
    h.a = h.rd(0xC8D6);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC8D7);
    h.adc(h.h);
    h.and(0x03);
    h.h = h.a;
    h.a = h.rd(0xC8D7);
    h.and(0xFC);
    h.or(h.h);
    h.h = h.a;
}

/// `$15:$5D33`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5d33(h: &mut Home) {
    h.a = h.l;
    h.add(0x00);
    h.l = h.a;
    h.a = h.h;
    h.adc(0xC5);
    h.h = h.a;
}

/// `$15:$5D3C`: calls `$15:$5D10`, `$15:$5D1F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5d3c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5D3C;
    loop {
        match pc {
            0x5D3C => {
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                b15_5d1f(h);
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x5D51;
                    continue;
                }
                pc = 0x5D4A;
            }
            0x5D4A => {
                h.b = h.a;
                pc = 0x5D4B;
            }
            0x5D4B => {
                b15_5d10(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5D4B;
                    continue;
                }
                pc = 0x5D51;
            }
            0x5D51 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5D8F`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$15:$5D33`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5d8f(h: &mut Home) {
    let mut pc: u16 = 0x5D8F;
    loop {
        match pc {
            0x5D8F => {
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                b15_5d33(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                pc = 0x5D9E;
            }
            0x5D9E => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x5DA3;
            }
            0x5DA3 => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x5DBD;
                    continue;
                }
                pc = 0x5DA7;
            }
            0x5DA7 => {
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
                pc = 0x5D9E;
                continue;
            }
            0x5DBD => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5D9E;
                continue;
            }
            _ => return,
        }
    }
}

/// `$15:$5DC0`: reads `$C8D6`, `$C8D7`; calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5dc0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5DC0;
    loop {
        match pc {
            0x5DC0 => {
                h.a = h.rd(0xC8D6);
                h.l = h.a;
                h.a = h.rd(0xC8D7);
                h.h = h.a;
                h.set_de(0xC500);
                h.c = 0x12;
                pc = 0x5DCD;
            }
            0x5DCD => {
                h.b = 0x20;
                st.push(h.hl());
                pc = 0x5DD0;
            }
            0x5DD0 => {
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
                    pc = 0x5DD0;
                    continue;
                }
                pc = 0x5DE4;
            }
            0x5DE4 => {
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
                    pc = 0x5DCD;
                    continue;
                }
                pc = 0x5DF4;
            }
            0x5DF4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5E2E`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$0C80`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5e2e(h: &mut Home) {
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

/// `$15:$5E7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5e7c(h: &mut Home) {
    let mut pc: u16 = 0x5E7C;
    loop {
        match pc {
            0x5E7C => {
                h.set_hl(0xC500);
                h.set_bc(0x0240);
                pc = 0x5E82;
            }
            0x5E82 => {
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x5E82;
                    continue;
                }
                pc = 0x5E8A;
            }
            0x5E8A => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5E8B`: calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5e8b(h: &mut Home) {
    let mut pc: u16 = 0x5E8B;
    loop {
        match pc {
            0x5E8B => {
                h.set_hl(0x9800);
                h.set_bc(0x0400);
                pc = 0x5E91;
            }
            0x5E91 => {
                h.a = 0xE0;
                dispatch_home("vram_store_inc", h);
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x5E91;
                    continue;
                }
                pc = 0x5E9B;
            }
            0x5E9B => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5EFC` (also entered at `$15:$5F85`): reads `$C825`, `$C846`, `$C847`, `$C8E1`; writes `$C8D9`, `$C8E1`; calls home routines `$00:$1DFB`; calls `$15:$5FE8`, `$15:$6047`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5efc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5EFC;
    loop {
        match pc {
            0x5EFC => {
                h.a = h.c;
                h.wr(0xC8E1, h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5F63;
                    continue;
                }
                pc = 0x5F09;
            }
            0x5F09 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x5F29;
                    continue;
                }
                pc = 0x5F10;
            }
            0x5F10 => {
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
                    pc = 0x5F47;
                    continue;
                }
                pc = 0x5F25;
            }
            0x5F25 => {
                h.a = h.c;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x5F47;
                continue;
            }
            0x5F29 => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x5F63;
                    continue;
                }
                pc = 0x5F30;
            }
            0x5F30 => {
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
                    pc = 0x5F47;
                    continue;
                }
                pc = 0x5F45;
            }
            0x5F45 => {
                h.a = 0x00;
                pc = 0x5F47;
            }
            0x5F47 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                h.cp(h.c);
                if !h.zero {
                    pc = 0x5FAB;
                    continue;
                }
                pc = 0x5F4C;
            }
            0x5F4C => {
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
                    pc = 0x5FAB;
                    continue;
                }
                pc = 0x5F5C;
            }
            0x5F5C => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    pc = 0x5FAB;
                    continue;
                }
                pc = 0x5F60;
            }
            0x5F60 => {
                h.wr(h.hl(), h.a);
                pc = 0x5FAB;
                continue;
            }
            0x5F63 => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b15_6047(h);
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
                    pc = 0x5F85;
                    continue;
                }
                pc = 0x5F80;
            }
            0x5F80 => {
                h.a = h.rd(0xC8E1);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.b = h.a;
                pc = 0x5F85;
            }
            0x5F85 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.b;
                h.cp(0x01);
                if h.zero {
                    pc = 0x5FB3;
                    continue;
                }
                pc = 0x5F8C;
            }
            0x5F8C => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x5F9C;
                    continue;
                }
                pc = 0x5F93;
            }
            0x5F93 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x5FAA;
                    continue;
                }
                pc = 0x5F98;
            }
            0x5F98 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x5FAA;
                continue;
            }
            0x5F9C => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5FB3;
                    continue;
                }
                pc = 0x5FA3;
            }
            0x5FA3 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x5FAA;
                    continue;
                }
                pc = 0x5FA8;
            }
            0x5FA8 => {
                h.a = 0x00;
                pc = 0x5FAA;
            }
            0x5FAA => {
                h.wr(h.hl(), h.a);
                pc = 0x5FAB;
            }
            0x5FAB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8D9, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x5FB3;
            }
            0x5FB3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5FBC;
                    continue;
                }
                pc = 0x5FBA;
            }
            0x5FBA => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x5FBC;
            }
            0x5FBC => {
                h.a = h.rd(h.hl());
                b15_5fe8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5F85`: reads `$C846`, `$C847`; writes `$C8D9`; calls `$15:$5FE8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5f85(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5F85;
    loop {
        match pc {
            0x5F85 => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.b;
                h.cp(0x01);
                if h.zero {
                    pc = 0x5FB3;
                    continue;
                }
                pc = 0x5F8C;
            }
            0x5F8C => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x5F9C;
                    continue;
                }
                pc = 0x5F93;
            }
            0x5F93 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x5FAA;
                    continue;
                }
                pc = 0x5F98;
            }
            0x5F98 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x5FAA;
                continue;
            }
            0x5F9C => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5FB3;
                    continue;
                }
                pc = 0x5FA3;
            }
            0x5FA3 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x5FAA;
                    continue;
                }
                pc = 0x5FA8;
            }
            0x5FA8 => {
                h.a = 0x00;
                pc = 0x5FAA;
            }
            0x5FAA => {
                h.wr(h.hl(), h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8D9, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x5FB3;
            }
            0x5FB3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x5FBC;
                    continue;
                }
                pc = 0x5FBA;
            }
            0x5FBA => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x5FBC;
            }
            0x5FBC => {
                h.a = h.rd(h.hl());
                b15_5fe8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$5FE3`: writes `$C8D9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5fe3(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC8D9, h.a);
}

/// `$15:$5FE8`: reads `$C8D9`, `$FFD5`, `$FFD6`; writes `$C8D9`, `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$15:$5D3C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_5fe8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5FE8;
    loop {
        match pc {
            0x5FE8 => {
                h.c = h.a;
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5FFD;
                    continue;
                }
                pc = 0x5FED;
            }
            0x5FED => {
                h.a = h.rd(0xC8D9);
                h.and(0x0F);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xC8D9);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8D9, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.a = h.c;
                if !h.zero {
                    return;
                }
                pc = 0x5FFD;
            }
            0x5FFD => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x6000;
            }
            0x6000 => {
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
                pc = 0x600A;
            }
            0x600A => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b15_5d3c(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6030;
                    continue;
                }
                pc = 0x601F;
            }
            0x601F => {
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x6030;
                    continue;
                }
                pc = 0x6025;
            }
            0x6025 => {
                h.a = h.rd(0xC8D9);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x6030;
                    continue;
                }
                pc = 0x602E;
            }
            0x602E => {
                h.a = 0xE8;
                pc = 0x6030;
            }
            0x6030 => {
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
                pc = 0x6000;
                continue;
            }
            _ => return,
        }
    }
}

/// `$15:$6047`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$15:$5D3C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_6047(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6047;
    loop {
        match pc {
            0x6047 => {
                h.a = h.b;
                h.cp(h.c);
                if !h.carry {
                    return;
                }
                pc = 0x604A;
            }
            0x604A => {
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
                pc = 0x6058;
            }
            0x6058 => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b15_5d3c(h);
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

/// `$15:$6080` (also entered at `$15:$60A2`): reads `$C8D9`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$15:$5D3C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_6080(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6080;
    loop {
        match pc {
            0x6080 => {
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
                    pc = 0x6099;
                    continue;
                }
                pc = 0x6097;
            }
            0x6097 => {
                h.a = 0xE7;
                pc = 0x6099;
            }
            0x6099 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.carry {
                    pc = 0x60A1;
                    continue;
                }
                pc = 0x609D;
            }
            0x609D => {
                h.a = h.rd(h.bc());
                h.add(0xF1);
                h.wr(h.hl(), h.a);
                pc = 0x60A1;
            }
            0x60A1 => {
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
                b15_5d3c(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x60CD;
                    continue;
                }
                pc = 0x60C2;
            }
            0x60C2 => {
                h.a = h.rd(0xC8D9);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x60CD;
                    continue;
                }
                pc = 0x60CB;
            }
            0x60CB => {
                h.a = 0xE8;
                pc = 0x60CD;
            }
            0x60CD => {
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

/// `$15:$60A2`: reads `$C8D9`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$15:$5D3C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_60a2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x60A2;
    loop {
        match pc {
            0x60A2 => {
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
                b15_5d3c(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x60CD;
                    continue;
                }
                pc = 0x60C2;
            }
            0x60C2 => {
                h.a = h.rd(0xC8D9);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x60CD;
                    continue;
                }
                pc = 0x60CB;
            }
            0x60CB => {
                h.a = 0xE8;
                pc = 0x60CD;
            }
            0x60CD => {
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

/// `$15:$60DF`: reads `$A000`, `$A001`, `$A002`; writes `$0100`, `$A000`, `$A001`; calls home routines `$00:$210E`; calls `$15:$612D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_60df(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x60DF;
    loop {
        match pc {
            0x60DF => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.a = h.rd(0xA002);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x610A;
                    continue;
                }
                pc = 0x60EA;
            }
            0x60EA => {
                h.set_hl(0xA002);
                h.set_bc(0x1FFE);
                dispatch_home("sram_checksum", h);
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.a = h.rd(0xA000);
                h.l = h.a;
                h.a = h.rd(0xA001);
                h.h = h.a;
                h.a = h.l;
                h.sub(h.e);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.d);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x6127;
                    continue;
                }
                pc = 0x610A;
            }
            0x610A => {
                h.set_hl(0xA002);
                h.set_bc(0x1FFE);
                st.push(h.hl());
                st.push(h.bc());
                b15_612d(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                dispatch_home("sram_checksum", h);
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                h.a = h.e;
                h.wr(0xA000, h.a);
                h.a = h.d;
                h.wr(0xA001, h.a);
                pc = 0x6127;
            }
            0x6127 => {
                h.a = 0x00;
                h.wr(0x0100, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$612D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_612d(h: &mut Home) {
    let mut pc: u16 = 0x612D;
    loop {
        match pc {
            0x612D => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x612D;
                    continue;
                }
                pc = 0x6134;
            }
            0x6134 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$6135`: calls `$15:$6151`, `$15:$6166`, `$15:$616C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_6135(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6135;
    loop {
        match pc {
            0x6135 => {
                h.set_de(0x000A);
                st.push(h.bc());
                b15_6151(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x614C;
                    continue;
                }
                pc = 0x6140;
            }
            0x6140 => {
                h.set_de(0x000A);
                b15_6151(h);
                b15_6166(h);
                b15_616c(h);
                pc = 0x614C;
            }
            0x614C => {
                h.a = h.c;
                b15_6166(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$15:$6151`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_6151(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6151;
    loop {
        match pc {
            0x6151 => {
                st.push(h.hl());
                h.h = 0xFF;
                pc = 0x6154;
            }
            0x6154 => {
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
                    pc = 0x6154;
                    continue;
                }
                pc = 0x615D;
            }
            0x615D => {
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

/// `$15:$6166`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_6166(h: &mut Home) {
    h.add(0xF0);
    dispatch_home("vram_store", h);
}

/// `$15:$616C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b15_616c(h: &mut Home) {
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
        "b15_404f" => b15_404f(h),
        "b15_4172" => b15_4172(h),
        "b15_4218" => b15_4218(h),
        "b15_42b3" => b15_42b3(h),
        "b15_42c0" => b15_42c0(h),
        "b15_42f1" => b15_42f1(h),
        "b15_43c5" => b15_43c5(h),
        "b15_4592" => b15_4592(h),
        "b15_45ae" => b15_45ae(h),
        "b15_45e5" => b15_45e5(h),
        "b15_45fc" => b15_45fc(h),
        "b15_461e" => b15_461e(h),
        "b15_462d" => b15_462d(h),
        "b15_46b9" => b15_46b9(h),
        "b15_46d7" => b15_46d7(h),
        "b15_4725" => b15_4725(h),
        "b15_4730" => b15_4730(h),
        "b15_476f" => b15_476f(h),
        "b15_47b7" => b15_47b7(h),
        "b15_47dd" => b15_47dd(h),
        "b15_480b" => b15_480b(h),
        "b15_4825" => b15_4825(h),
        "b15_4860" => b15_4860(h),
        "b15_48e5" => b15_48e5(h),
        "b15_4944" => b15_4944(h),
        "b15_4a0f" => b15_4a0f(h),
        "b15_4a14" => b15_4a14(h),
        "b15_4a27" => b15_4a27(h),
        "b15_4a3d" => b15_4a3d(h),
        "b15_4afb" => b15_4afb(h),
        "b15_4b0b" => b15_4b0b(h),
        "b15_4b21" => b15_4b21(h),
        "b15_4b57" => b15_4b57(h),
        "b15_4b6b" => b15_4b6b(h),
        "b15_4b80" => b15_4b80(h),
        "b15_4b93" => b15_4b93(h),
        "b15_4be9" => b15_4be9(h),
        "b15_4bfd" => b15_4bfd(h),
        "b15_4c12" => b15_4c12(h),
        "b15_4c25" => b15_4c25(h),
        "b15_4c94" => b15_4c94(h),
        "b15_4cc2" => b15_4cc2(h),
        "b15_4cec" => b15_4cec(h),
        "b15_4d22" => b15_4d22(h),
        "b15_4d45" => b15_4d45(h),
        "b15_4d73" => b15_4d73(h),
        "b15_4d8d" => b15_4d8d(h),
        "b15_4dc8" => b15_4dc8(h),
        "b15_4e59" => b15_4e59(h),
        "b15_4e5e" => b15_4e5e(h),
        "b15_4e71" => b15_4e71(h),
        "b15_4e87" => b15_4e87(h),
        "b15_4f14" => b15_4f14(h),
        "b15_4f5b" => b15_4f5b(h),
        "b15_4f71" => b15_4f71(h),
        "b15_4fa7" => b15_4fa7(h),
        "b15_4fb7" => b15_4fb7(h),
        "b15_4ff8" => b15_4ff8(h),
        "b15_5010" => b15_5010(h),
        "b15_5020" => b15_5020(h),
        "b15_5037" => b15_5037(h),
        "b15_504d" => b15_504d(h),
        "b15_50e3" => b15_50e3(h),
        "b15_50fe" => b15_50fe(h),
        "b15_5134" => b15_5134(h),
        "b15_5168" => b15_5168(h),
        "b15_51aa" => b15_51aa(h),
        "b15_51ba" => b15_51ba(h),
        "b15_5287" => b15_5287(h),
        "b15_52a1" => b15_52a1(h),
        "b15_533c" => b15_533c(h),
        "b15_535c" => b15_535c(h),
        "b15_5391" => b15_5391(h),
        "b15_53b2" => b15_53b2(h),
        "b15_53ee" => b15_53ee(h),
        "b15_5462" => b15_5462(h),
        "b15_547c" => b15_547c(h),
        "b15_54b4" => b15_54b4(h),
        "b15_54bf" => b15_54bf(h),
        "b15_54e9" => b15_54e9(h),
        "b15_551f" => b15_551f(h),
        "b15_5542" => b15_5542(h),
        "b15_556a" => b15_556a(h),
        "b15_5584" => b15_5584(h),
        "b15_55bf" => b15_55bf(h),
        "b15_5659" => b15_5659(h),
        "b15_565e" => b15_565e(h),
        "b15_5671" => b15_5671(h),
        "b15_5687" => b15_5687(h),
        "b15_572f" => b15_572f(h),
        "b15_5745" => b15_5745(h),
        "b15_5775" => b15_5775(h),
        "b15_5785" => b15_5785(h),
        "b15_57c3" => b15_57c3(h),
        "b15_582f" => b15_582f(h),
        "b15_583a" => b15_583a(h),
        "b15_584d" => b15_584d(h),
        "b15_5863" => b15_5863(h),
        "b15_58e9" => b15_58e9(h),
        "b15_5904" => b15_5904(h),
        "b15_5934" => b15_5934(h),
        "b15_595c" => b15_595c(h),
        "b15_5990" => b15_5990(h),
        "b15_59d2" => b15_59d2(h),
        "b15_59e1" => b15_59e1(h),
        "b15_59f9" => b15_59f9(h),
        "b15_5a0f" => b15_5a0f(h),
        "b15_5a7b" => b15_5a7b(h),
        "b15_5a8b" => b15_5a8b(h),
        "b15_5adf" => b15_5adf(h),
        "b15_5c0a" => b15_5c0a(h),
        "b15_5c3f" => b15_5c3f(h),
        "b15_5c60" => b15_5c60(h),
        "b15_5c9c" => b15_5c9c(h),
        "b15_5d10" => b15_5d10(h),
        "b15_5d1f" => b15_5d1f(h),
        "b15_5d33" => b15_5d33(h),
        "b15_5d3c" => b15_5d3c(h),
        "b15_5d8f" => b15_5d8f(h),
        "b15_5dc0" => b15_5dc0(h),
        "b15_5e2e" => b15_5e2e(h),
        "b15_5e7c" => b15_5e7c(h),
        "b15_5e8b" => b15_5e8b(h),
        "b15_5efc" => b15_5efc(h),
        "b15_5f85" => b15_5f85(h),
        "b15_5fe3" => b15_5fe3(h),
        "b15_5fe8" => b15_5fe8(h),
        "b15_6047" => b15_6047(h),
        "b15_6080" => b15_6080(h),
        "b15_60a2" => b15_60a2(h),
        "b15_60df" => b15_60df(h),
        "b15_612d" => b15_612d(h),
        "b15_6135" => b15_6135(h),
        "b15_6151" => b15_6151(h),
        "b15_6166" => b15_6166(h),
        "b15_616c" => b15_616c(h),
        _ => return false,
    }
    true
}
