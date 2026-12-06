//! Bank `$03` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank03.py` runs each routine against the ROM bytes.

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

/// `$03:$4013`: reads `$C864`, `$C865`; writes `$C864`; dispatches through `rst $00` jump tables of 4 entries; calls `$03:$402C`, `$03:$414D`, `$03:$4182`, `$03:$41B7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_4013(h: &mut Home) {
    let mut pc: u16 = 0x4013;
    loop {
        match pc {
            0x4013 => {
                h.a = h.rd(0xC864);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4020;
                    continue;
                }
                pc = 0x401A;
            }
            0x401A => {
                let v = h.a | (1 << 6);
                h.a = v;
                h.wr(0xC864, h.a);
                return;
            }
            0x4020 => {
                h.a = h.rd(0xC865);
                h.set_hl(0x4024);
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
            0x402C => {
                b03_402c(h);
                return;
            }
            0x414D => {
                b03_414d(h);
                return;
            }
            0x4182 => {
                b03_4182(h);
                return;
            }
            0x41B7 => {
                b03_41b7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$402C`: reads `$C863`, `$C88A`, `$C88B`, `$C8D2`, `$C8DA`, `$FF01`; writes `$C841`, `$C863`, `$C864`, `$C865`, `$C866`, `$C867`, `$C86C`, `$C86D` ...; calls home routines `$00:$1220`, `$00:$1275`, `$00:$1B2C`, `$00:$20EE`, `$00:$21B2`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_402c(h: &mut Home) {
    let mut pc: u16 = 0x402C;
    loop {
        match pc {
            0x402C => {
                dispatch_home("serial_wait", h);
                h.a = h.rd(0xFF01);
                h.b = h.a;
                h.cp(0xF0);
                if h.zero {
                    pc = 0x4071;
                    continue;
                }
                pc = 0x4036;
            }
            0x4036 => {
                h.cp(0xF1);
                if h.zero {
                    pc = 0x4071;
                    continue;
                }
                pc = 0x403A;
            }
            0x403A => {
                h.cp(0xF2);
                if !h.zero {
                    pc = 0x4049;
                    continue;
                }
                pc = 0x403E;
            }
            0x403E => {
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                h.cp(0x02);
                if h.zero {
                    pc = 0x405E;
                    continue;
                }
                pc = 0x4047;
            }
            0x4047 => {
                pc = 0x4056;
                continue;
            }
            0x4049 => {
                h.cp(0xF3);
                if !h.zero {
                    pc = 0x4056;
                    continue;
                }
                pc = 0x404D;
            }
            0x404D => {
                h.a = h.rd(0xC8DA);
                h.and(0x7F);
                h.cp(0x03);
                if h.zero {
                    pc = 0x405E;
                    continue;
                }
                pc = 0x4056;
            }
            0x4056 => {
                h.a = 0xFF;
                h.wr(0xC8DF, h.a);
                pc = 0x4142;
                continue;
            }
            0x405E => {
                h.a = h.rd(0xC863);
                let v = h.a | (1 << 0);
                h.a = v;
                let v = h.a & !(1 << 1);
                h.a = v;
                h.wr(0xC863, h.a);
                h.a = h.b;
                h.cp(0xF2);
                if !h.zero {
                    pc = 0x4107;
                    continue;
                }
                pc = 0x406E;
            }
            0x406E => {
                pc = 0x40C8;
                continue;
            }
            0x4071 => {
                h.set_hl(0xA002);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4142;
                    continue;
                }
                pc = 0x407B;
            }
            0x407B => {
                h.a = h.rd(0xC88A);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x40B5;
                    continue;
                }
                pc = 0x4081;
            }
            0x4081 => {
                h.a = h.rd(0xC88B);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x40B5;
                    continue;
                }
                pc = 0x4088;
            }
            0x4088 => {
                h.a = h.rd(0xC8D2);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x40B5;
                    continue;
                }
                pc = 0x408F;
            }
            0x408F => {
                h.a = h.b;
                h.cp(0xF0);
                if !h.zero {
                    pc = 0x40A2;
                    continue;
                }
                pc = 0x4094;
            }
            0x4094 => {
                h.a = h.rd(0xC8DA);
                h.cp(0x02);
                if h.zero {
                    pc = 0x40B8;
                    continue;
                }
                pc = 0x409B;
            }
            0x409B => {
                h.a = 0x02;
                h.wr(0xC8E0, h.a);
                pc = 0x40B5;
                continue;
            }
            0x40A2 => {
                h.a = h.b;
                h.cp(0xF1);
                if !h.zero {
                    pc = 0x40B5;
                    continue;
                }
                pc = 0x40A7;
            }
            0x40A7 => {
                h.a = h.rd(0xC8DA);
                h.cp(0x03);
                if h.zero {
                    pc = 0x40B8;
                    continue;
                }
                pc = 0x40AE;
            }
            0x40AE => {
                h.a = 0x03;
                h.wr(0xC8E0, h.a);
                pc = 0x40B5;
                continue;
            }
            0x40B5 => {
                pc = 0x4142;
                continue;
            }
            0x40B8 => {
                h.a = h.rd(0xC863);
                let v = h.a | (1 << 0);
                h.a = v;
                let v = h.a | (1 << 1);
                h.a = v;
                h.wr(0xC863, h.a);
                h.a = h.b;
                h.cp(0xF0);
                if !h.zero {
                    pc = 0x4107;
                    continue;
                }
                pc = 0x40C8;
            }
            0x40C8 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = 0x00;
                h.wr(0xC841, h.a);
                h.a = 0x01;
                h.wr(0xC86C, h.a);
                dispatch_home("load_game", h);
                h.set_hl(0x0109);
                h.call_out(0x0010);
                h.set_hl(0xC88A);
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x02;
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
                h.a = 0x02;
                h.wr(0xC865, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC866, h.a);
                h.a = 0x00;
                h.wr(0xC867, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86D, h.a);
                pc = 0x4142;
                continue;
            }
            0x4107 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = 0x00;
                h.wr(0xC841, h.a);
                h.a = 0x01;
                h.wr(0xC86C, h.a);
                dispatch_home("load_game", h);
                h.set_hl(0xC88A);
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x03;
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
                h.a = 0x03;
                h.wr(0xC865, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC866, h.a);
                h.a = 0x00;
                h.wr(0xC867, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC86D, h.a);
                pc = 0x4142;
                continue;
            }
            0x4142 => {
                h.a = 0x03;
                h.wr(0xC864, h.a);
                h.a = 0xF8;
                dispatch_home("serial_send_ext", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$414D`: reads `$C863`, `$C86C`; calls `$03:$415E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_414d(h: &mut Home) {
    let mut pc: u16 = 0x414D;
    loop {
        match pc {
            0x414D => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x415D;
                    continue;
                }
                pc = 0x4153;
            }
            0x4153 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x415D;
                    continue;
                }
                pc = 0x415A;
            }
            0x415A => {
                b03_415e(h);
                pc = 0x415D;
            }
            0x415D => {
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$415E`: reads `$C866`; dispatches through `rst $00` jump tables of 2 entries; calls `$03:$4166`, `$03:$416A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_415e(h: &mut Home) {
    let mut pc: u16 = 0x415E;
    loop {
        match pc {
            0x415E => {
                h.a = h.rd(0xC866);
                h.set_hl(0x4162);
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
            0x4166 => {
                b03_4166(h);
                return;
            }
            0x416A => {
                b03_416a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$4166`: calls `$03:$42D5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_4166(h: &mut Home) {
    b03_42d5(h);
}

/// `$03:$416A`: calls `$03:$4387`, `$03:$441B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_416a(h: &mut Home) {
    let mut pc: u16 = 0x416A;
    loop {
        match pc {
            0x416A => {
                b03_4387(h);
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                if !h.zero {
                    return;
                }
                pc = 0x4175;
            }
            0x4175 => {
                b03_441b(h);
                h.set_hl(0x5002);
                h.call_out(0x0010);
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$4182`: reads `$C863`, `$C86C`; calls `$03:$4193`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_4182(h: &mut Home) {
    let mut pc: u16 = 0x4182;
    loop {
        match pc {
            0x4182 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4192;
                    continue;
                }
                pc = 0x4188;
            }
            0x4188 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4192;
                    continue;
                }
                pc = 0x418F;
            }
            0x418F => {
                b03_4193(h);
                pc = 0x4192;
            }
            0x4192 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$4193`: reads `$C866`; dispatches through `rst $00` jump tables of 2 entries; calls `$03:$419B`, `$03:$419F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_4193(h: &mut Home) {
    let mut pc: u16 = 0x4193;
    loop {
        match pc {
            0x4193 => {
                h.a = h.rd(0xC866);
                h.set_hl(0x4197);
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
            0x419B => {
                b03_419b(h);
                return;
            }
            0x419F => {
                b03_419f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$419B`: calls `$03:$42D5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_419b(h: &mut Home) {
    b03_42d5(h);
}

/// `$03:$419F`: calls `$03:$4387`, `$03:$441B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_419f(h: &mut Home) {
    let mut pc: u16 = 0x419F;
    loop {
        match pc {
            0x419F => {
                b03_4387(h);
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                if !h.zero {
                    return;
                }
                pc = 0x41AA;
            }
            0x41AA => {
                b03_441b(h);
                h.set_hl(0x1502);
                h.call_out(0x0010);
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$41B7`: reads `$C863`, `$C86C`; calls `$03:$41C8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_41b7(h: &mut Home) {
    let mut pc: u16 = 0x41B7;
    loop {
        match pc {
            0x41B7 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x41C7;
                    continue;
                }
                pc = 0x41BD;
            }
            0x41BD => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x41C7;
                    continue;
                }
                pc = 0x41C4;
            }
            0x41C4 => {
                b03_41c8(h);
                pc = 0x41C7;
            }
            0x41C7 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$41C8`: reads `$C866`; dispatches through `rst $00` jump tables of 2 entries; calls `$03:$41D0`, `$03:$41D4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_41c8(h: &mut Home) {
    let mut pc: u16 = 0x41C8;
    loop {
        match pc {
            0x41C8 => {
                h.a = h.rd(0xC866);
                h.set_hl(0x41CC);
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
            0x41D0 => {
                b03_41d0(h);
                return;
            }
            0x41D4 => {
                b03_41d4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$41D0`: calls `$03:$42D5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_41d0(h: &mut Home) {
    b03_42d5(h);
}

/// `$03:$41D4`: calls `$03:$4387`, `$03:$441B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_41d4(h: &mut Home) {
    let mut pc: u16 = 0x41D4;
    loop {
        match pc {
            0x41D4 => {
                b03_4387(h);
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                if !h.zero {
                    return;
                }
                pc = 0x41DF;
            }
            0x41DF => {
                b03_441b(h);
                h.set_hl(0x1503);
                h.call_out(0x0010);
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$42D5`: reads `$C863`, `$C86A`, `$C86F`, `$C870`, `$C871`, `$C872`, `$C873`, `$C874` ...; writes `$C866`, `$C86A`, `$C86E`, `$C86F`, `$C870`, `$C871`, `$C872`, `$C874` ...; calls home routines `$00:$12EE`, `$00:$1364`; hands off to `$12EE`, `$1364`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_42d5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x42D5;
    loop {
        match pc {
            0x4226 => {
                h.a = 0x20;
                pc = 0x4228;
            }
            0x4228 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                if !h.zero {
                    pc = 0x4228;
                    continue;
                }
                pc = 0x422B;
            }
            0x422B => {
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl()) | (1 << 2);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xC866, h.a);
                h.a = 0xF3;
                dispatch_home("serial_send_int", h);
                return;
            }
            0x42D5 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x42E6;
                    continue;
                }
                pc = 0x42DC;
            }
            0x42DC => {
                h.a = 0x01;
                h.wr(0xC866, h.a);
                h.a = 0xF9;
                dispatch_home("serial_send_ext", h);
                return;
            }
            0x42E6 => {
                h.a = h.rd(0xC8A2);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x4226;
                    continue;
                }
                pc = 0x42EE;
            }
            0x42EE => {
                h.a = h.rd(0xC873);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4311;
                    continue;
                }
                pc = 0x42F5;
            }
            0x42F5 => {
                h.a = h.rd(0xFF01);
                h.wr(0xC86A, h.a);
                h.a = h.rd(0xC86A);
                h.wr(0xC86E, h.a);
                h.call_out(0x12EE);
                h.call_out(0x1364);
                h.a = 0x01;
                h.wr(0xC866, h.a);
                h.a = h.rd(0xC873);
                dispatch_home("serial_send_int", h);
                return;
            }
            0x4311 => {
                h.set_hl(0xC871);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x436C;
                    continue;
                }
                pc = 0x4318;
            }
            0x4318 => {
                h.a = h.rd(0xC86F);
                h.l = h.a;
                h.a = h.rd(0xC870);
                h.h = h.a;
                h.a = h.rd(0xFF01);
                h.wr(h.hl(), h.a);
                h.call_out(0x12EE);
                h.call_out(0x1364);
                h.a = h.rd(0xC86F);
                h.add(0x01);
                h.wr(0xC86F, h.a);
                h.a = h.rd(0xC870);
                h.adc(0x00);
                h.wr(0xC870, h.a);
                h.a = h.rd(0xC871);
                h.sub(0x01);
                h.wr(0xC871, h.a);
                h.a = h.rd(0xC872);
                h.sbc(0x00);
                h.wr(0xC872, h.a);
                h.a = h.rd(0xC874);
                h.l = h.a;
                h.a = h.rd(0xC875);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(0xC874);
                h.add(0x01);
                h.wr(0xC874, h.a);
                h.a = h.rd(0xC875);
                h.adc(0x00);
                h.wr(0xC875, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = 0x01;
                h.wr(0xC866, h.a);
                h.a = h.rd(h.hl());
                dispatch_home("serial_send_int", h);
                return;
            }
            0x436C => {
                h.a = 0x01;
                h.wr(0xC866, h.a);
                h.a = h.rd(0xFF01);
                h.wr(0xC86A, h.a);
                h.a = h.rd(0xC86A);
                h.wr(0xC86E, h.a);
                h.call_out(0x12EE);
                h.call_out(0x1364);
                h.a = 0xF0;
                dispatch_home("serial_send_int", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$4387`: reads `$C84E`, `$C84F`, `$C863`, `$C86A`, `$C86F`, `$C870`, `$C871`, `$C872` ...; writes `$C842`, `$C843`, `$C866`, `$C86A`, `$C86E`, `$C86F`, `$C870`, `$C871` ...; calls home routines `$00:$1275`, `$00:$1364`; hands off to `$1364`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_4387(h: &mut Home) {
    let mut pc: u16 = 0x4387;
    loop {
        match pc {
            0x4279 => {
                h.a = h.rd(0xC84E);
                h.wr(0xC842, h.a);
                h.a = h.rd(0xC84F);
                h.wr(0xC843, h.a);
                h.a = h.rd(0xC873);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x429C;
                    continue;
                }
                pc = 0x428C;
            }
            0x428C => {
                h.a = h.rd(0xC874);
                h.sub(0x01);
                h.wr(0xC874, h.a);
                h.a = h.rd(0xC875);
                h.sbc(0x00);
                h.wr(0xC875, h.a);
                pc = 0x429C;
            }
            0x429C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC866, h.a);
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            0x42C1 => {
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl()) & !(1 << 2);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC866, h.a);
                h.a = 0xFB;
                dispatch_home("serial_send_ext", h);
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                return;
            }
            0x4387 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x4407;
                    continue;
                }
                pc = 0x438E;
            }
            0x438E => {
                h.a = h.rd(0xC8C7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x43A0;
                    continue;
                }
                pc = 0x4394;
            }
            0x4394 => {
                h.a = h.rd(0xFF01);
                h.wr(0xC86A, h.a);
                h.cp(0xF3);
                if h.zero {
                    pc = 0x4279;
                    continue;
                }
                pc = 0x439E;
            }
            0x439E => {
                pc = 0x43A5;
                continue;
            }
            0x43A0 => {
                h.a = h.rd(0xFF01);
                h.wr(0xC86A, h.a);
                pc = 0x43A5;
            }
            0x43A5 => {
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC873);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x43BF;
                    continue;
                }
                pc = 0x43B1;
            }
            0x43B1 => {
                h.a = h.rd(0xC86A);
                h.wr(0xC86E, h.a);
                h.call_out(0x1364);
                let v = h.a;
                h.xor(v);
                h.wr(0xC866, h.a);
                return;
            }
            0x43BF => {
                h.set_hl(0xC871);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x43F9;
                    continue;
                }
                pc = 0x43C6;
            }
            0x43C6 => {
                h.a = h.rd(0xC86F);
                h.l = h.a;
                h.a = h.rd(0xC870);
                h.h = h.a;
                h.a = h.rd(0xFF01);
                h.wr(h.hl(), h.a);
                h.call_out(0x1364);
                h.a = h.rd(0xC86F);
                h.add(0x01);
                h.wr(0xC86F, h.a);
                h.a = h.rd(0xC870);
                h.adc(0x00);
                h.wr(0xC870, h.a);
                h.a = h.rd(0xC871);
                h.sub(0x01);
                h.wr(0xC871, h.a);
                h.a = h.rd(0xC872);
                h.sbc(0x00);
                h.wr(0xC872, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC866, h.a);
                return;
            }
            0x43F9 => {
                h.a = h.rd(0xC86A);
                h.wr(0xC86E, h.a);
                h.call_out(0x1364);
                let v = h.a;
                h.xor(v);
                h.wr(0xC866, h.a);
                return;
            }
            0x4407 => {
                h.set_hl(0xC8A2);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x42C1;
                    continue;
                }
                pc = 0x440F;
            }
            0x440F => {
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC866, h.a);
                h.a = 0xFA;
                dispatch_home("serial_send_ext", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$441B`: reads `$C825`, `$C8A4`, `$C8A5`; writes `$C8A4`, `$C8A5`, `$C8C8`, `$C8C9`; calls home routines `$00:$0618`, `$00:$17EC`; hands off to `$0618`, `$17EC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_441b(h: &mut Home) {
    let mut pc: u16 = 0x441B;
    loop {
        match pc {
            0x441B => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4424;
                    continue;
                }
                pc = 0x4421;
            }
            0x4421 => {
                h.call_out(0x0618);
                pc = 0x4424;
            }
            0x4424 => {
                h.call_out(0x17EC);
                h.a = h.rd(0xC8A4);
                h.add(0x01);
                h.wr(0xC8A4, h.a);
                h.a = h.rd(0xC8A5);
                h.adc(0x00);
                h.wr(0xC8A5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8C8, h.a);
                h.wr(0xC8C9, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$443F`: calls `$03:$4446`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_443f(h: &mut Home) {
    h.set_de(0xDA33);
    b03_4446(h);
}

/// `$03:$4446`: reads `$DA31`; calls home routines `$00:$1DBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_4446(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4446;
    loop {
        match pc {
            0x4446 => {
                st.push(h.de());
                h.a = h.rd(0xDA31);
                h.c = 0x2B;
                dispatch_home("mul_a_c", h);
                h.a = h.l;
                h.add(0x61);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x44);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.b = 0x2B;
                pc = 0x445A;
            }
            0x445A => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x445A;
                    continue;
                }
                pc = 0x4460;
            }
            0x4460 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6980`: calls `$03:$6987`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6980(h: &mut Home) {
    h.set_de(0xDA62);
    b03_6987(h);
}

/// `$03:$6987`: reads `$DA5E`; calls home routines `$00:$1DBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6987(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6987;
    loop {
        match pc {
            0x6987 => {
                st.push(h.de());
                h.a = h.rd(0xDA5E);
                h.c = 0x0C;
                dispatch_home("mul_a_c", h);
                h.a = h.l;
                h.add(0xDA);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x71);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.b = 0x0C;
                pc = 0x699B;
            }
            0x699B => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x699B;
                    continue;
                }
                pc = 0x69A1;
            }
            0x69A1 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6A04`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6a04(_h: &mut Home) {}

/// `$03:$6A05`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224F`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6a05(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6A05;
    loop {
        match pc {
            0x6A05 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6A09;
            }
            0x6A09 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB13);
                dispatch_home("record_word", h);
                st.push(h.bc());
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB11);
                dispatch_home("record_word", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.or(h.l);
                if !h.zero {
                    return;
                }
                pc = 0x6A26;
            }
            0x6A26 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6AD7`: reads `$DA60`; writes `$DA60`; calls home routines `$00:$0C80`, `$00:$2229`, `$00:$224A`, `$00:$224F`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6ad7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6AD7;
    loop {
        match pc {
            0x6AD7 => {
                h.wr(0xDA60, h.a);
                h.set_hl(0xCA8D);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    return;
                }
                pc = 0x6ADF;
            }
            0x6ADF => {
                st.push(h.de());
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.bit(v, 7);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                if !h.zero {
                    return;
                }
                pc = 0x6AEA;
            }
            0x6AEA => {
                st.push(h.de());
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB13);
                dispatch_home("record_word", h);
                st.push(h.bc());
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB11);
                dispatch_home("record_word", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    return;
                }
                pc = 0x6B09;
            }
            0x6B09 => {
                st.push(h.de());
                h.a = h.d;
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.set_hl(0xC1B0);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(0xDA60);
                h.set_hl(0xCAC2);
                dispatch_home("monster_record", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x0C80);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6B29`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224F`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6b29(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6B29;
    loop {
        match pc {
            0x6B29 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6B2D;
            }
            0x6B2D => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB17);
                dispatch_home("record_word", h);
                st.push(h.bc());
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB15);
                dispatch_home("record_word", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.or(h.l);
                if !h.zero {
                    return;
                }
                pc = 0x6B4A;
            }
            0x6B4A => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6B50`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6b50(h: &mut Home) {
    let mut pc: u16 = 0x6B50;
    loop {
        match pc {
            0x6B50 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6B54;
            }
            0x6B54 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x6B60;
            }
            0x6B60 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6B66`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6b66(h: &mut Home) {
    let mut pc: u16 = 0x6B66;
    loop {
        match pc {
            0x6B66 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6B6A;
            }
            0x6B6A => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    return;
                }
                pc = 0x6B76;
            }
            0x6B76 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6B7C`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6b7c(h: &mut Home) {
    let mut pc: u16 = 0x6B7C;
    loop {
        match pc {
            0x6B7C => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6B80;
            }
            0x6B80 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    return;
                }
                pc = 0x6B8C;
            }
            0x6B8C => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6B92`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6b92(h: &mut Home) {
    let mut pc: u16 = 0x6B92;
    loop {
        match pc {
            0x6B92 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6B96;
            }
            0x6B96 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x6BA2;
            }
            0x6BA2 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6BA8`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6ba8(h: &mut Home) {
    let mut pc: u16 = 0x6BA8;
    loop {
        match pc {
            0x6BA8 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6BAC;
            }
            0x6BAC => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x6BB8;
            }
            0x6BB8 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6BBE`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6bbe(h: &mut Home) {
    let mut pc: u16 = 0x6BBE;
    loop {
        match pc {
            0x6BBE => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x6BCA;
            }
            0x6BCA => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6BD0`: reads `$DA60`; calls home routines `$00:$224F`; calls `$03:$6E11`, `$03:$7110`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6bd0(h: &mut Home) {
    let mut pc: u16 = 0x6BD0;
    loop {
        match pc {
            0x6BD0 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6BD4;
            }
            0x6BD4 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB13);
                dispatch_home("record_word", h);
                h.set_hl(0x03E7);
                b03_7110(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6BE4`: reads `$DA60`; calls home routines `$00:$224F`; calls `$03:$6E11`, `$03:$7110`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6be4(h: &mut Home) {
    let mut pc: u16 = 0x6BE4;
    loop {
        match pc {
            0x6BE4 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6BE8;
            }
            0x6BE8 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB17);
                dispatch_home("record_word", h);
                h.set_hl(0x03E7);
                b03_7110(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6BF8`: reads `$DA60`; calls home routines `$00:$224F`; calls `$03:$6E11`, `$03:$7110`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6bf8(h: &mut Home) {
    let mut pc: u16 = 0x6BF8;
    loop {
        match pc {
            0x6BF8 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6BFC;
            }
            0x6BFC => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB19);
                dispatch_home("record_word", h);
                h.set_hl(0x03E7);
                b03_7110(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6C0C`: reads `$DA60`; calls home routines `$00:$224F`; calls `$03:$6E11`, `$03:$7110`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6c0c(h: &mut Home) {
    let mut pc: u16 = 0x6C0C;
    loop {
        match pc {
            0x6C0C => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6C10;
            }
            0x6C10 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB1B);
                dispatch_home("record_word", h);
                h.set_hl(0x03E7);
                b03_7110(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6C20`: reads `$DA60`; calls home routines `$00:$224F`; calls `$03:$6E11`, `$03:$7110`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6c20(h: &mut Home) {
    let mut pc: u16 = 0x6C20;
    loop {
        match pc {
            0x6C20 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6C24;
            }
            0x6C24 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB1D);
                dispatch_home("record_word", h);
                h.set_hl(0x01FF);
                b03_7110(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6C34`: reads `$DA60`; calls home routines `$00:$224F`; calls `$03:$6E11`, `$03:$7110`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6c34(h: &mut Home) {
    let mut pc: u16 = 0x6C34;
    loop {
        match pc {
            0x6C34 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6C38;
            }
            0x6C38 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB1F);
                dispatch_home("record_word", h);
                h.set_hl(0x00FF);
                b03_7110(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6C48` (also entered at `$03:$6C4C`): calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6c48(h: &mut Home) {
    let mut pc: u16 = 0x6C48;
    loop {
        match pc {
            0x6C48 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6C4C;
            }
            0x6C4C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6C4C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6c4c(_h: &mut Home) {}

/// `$03:$6C63`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6c63(h: &mut Home) {
    let mut pc: u16 = 0x6C63;
    loop {
        match pc {
            0x6C63 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6C67;
            }
            0x6C67 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB25);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6C72;
            }
            0x6C72 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6C78`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6c78(h: &mut Home) {
    let mut pc: u16 = 0x6C78;
    loop {
        match pc {
            0x6C78 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6C7C;
            }
            0x6C7C => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB26);
                dispatch_home("record_byte", h);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x6C88;
            }
            0x6C88 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6C8E`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6c8e(h: &mut Home) {
    let mut pc: u16 = 0x6C8E;
    loop {
        match pc {
            0x6C8E => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6C92;
            }
            0x6C92 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB26);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6C9D;
            }
            0x6C9D => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6CA3`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6ca3(h: &mut Home) {
    let mut pc: u16 = 0x6CA3;
    loop {
        match pc {
            0x6CA3 => {
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6CA7;
            }
            0x6CA7 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB28);
                dispatch_home("record_byte", h);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x6CB3;
            }
            0x6CB3 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6CCE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6cce(_h: &mut Home) {}

/// `$03:$6DC0`: reads `$C969`; writes `$DA5E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6dc0(h: &mut Home) {
    let mut pc: u16 = 0x6DC0;
    loop {
        match pc {
            0x6DC0 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6DC7;
                    continue;
                }
                pc = 0x6DC6;
            }
            0x6DC6 => {
                return;
            }
            0x6DC7 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6DCD`: reads `$C93E`, `$C969`; writes `$DA5E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6dcd(h: &mut Home) {
    let mut pc: u16 = 0x6DCD;
    loop {
        match pc {
            0x6DCD => {
                h.a = h.rd(0xC93E);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x6DD9;
                    continue;
                }
                pc = 0x6DD4;
            }
            0x6DD4 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6DD9;
            }
            0x6DD9 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6DDF`: reads `$C969`; writes `$DA5E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6ddf(h: &mut Home) {
    let mut pc: u16 = 0x6DDF;
    loop {
        match pc {
            0x6DDF => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6DE4;
            }
            0x6DE4 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6E11`: reads `$DA60`; writes `$DA5E`; calls home routines `$00:$224A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6e11(h: &mut Home) {
    let mut pc: u16 = 0x6E11;
    loop {
        match pc {
            0x6E11 => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB0B);
                dispatch_home("record_byte", h);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    return;
                }
                pc = 0x6E1D;
            }
            0x6E1D => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                let v = h.a;
                h.or(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6E89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6e89(_h: &mut Home) {}

/// `$03:$6EA8`: writes `$DA60`; calls `$03:$6EC4`, `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6ea8(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xDA60, h.a);
    b03_6ec4(h);
    h.a = 0x01;
    h.wr(0xDA60, h.a);
    b03_6ec4(h);
    h.a = 0x02;
    h.wr(0xDA60, h.a);
    b03_6ec4(h);
    b03_7134(h);
}

/// `$03:$6EC4`: reads `$C899`, `$DA60`, `$DA6B`; calls home routines `$00:$12D0`, `$00:$1DFB`, `$00:$22A0`; hands off to `$12D0`, `$1DFB`, `$22A0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6ec4(h: &mut Home) {
    h.call_out(0x12D0);
    h.a = h.rd(0xC899);
    h.b = h.a;
    h.a = 0x0B;
    h.call_out(0x1DFB);
    h.b = h.a;
    h.a = h.rd(0xDA6B);
    h.add(h.b);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    h.call_out(0x22A0);
}

/// `$03:$6EDF`: calls `$03:$6EF2`, `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6edf(h: &mut Home) {
    h.a = 0x00;
    b03_6ef2(h);
    h.a = 0x01;
    b03_6ef2(h);
    h.a = 0x02;
    b03_6ef2(h);
    b03_7134(h);
}

/// `$03:$6EF2`: reads `$DA60`; writes `$DA60`; calls home routines `$00:$224F`, `$00:$225D`; calls `$03:$6E11`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6ef2(h: &mut Home) {
    let mut pc: u16 = 0x6EF2;
    loop {
        match pc {
            0x6EF2 => {
                h.set_hl(0xCA8D);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    return;
                }
                pc = 0x6EF7;
            }
            0x6EF7 => {
                h.wr(0xDA60, h.a);
                b03_6e11(h);
                if !h.zero {
                    return;
                }
                pc = 0x6EFE;
            }
            0x6EFE => {
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB13);
                dispatch_home("record_word", h);
                h.a = h.rd(0xDA60);
                h.set_hl(0xCB11);
                dispatch_home("record_store_word", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$6F11`: reads `$C899`, `$DA60`, `$DA6B`; calls home routines `$00:$12D0`, `$00:$1DFB`, `$00:$22D2`; calls `$03:$7134`; hands off to `$12D0`, `$1DFB`, `$22D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6f11(h: &mut Home) {
    h.call_out(0x12D0);
    h.a = h.rd(0xC899);
    h.b = h.a;
    h.a = 0x0B;
    h.call_out(0x1DFB);
    h.b = h.a;
    h.a = h.rd(0xDA6B);
    h.add(h.b);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    h.call_out(0x22D2);
    b03_7134(h);
}

/// `$03:$6F2F`: reads `$DA60`; calls home routines `$00:$224F`, `$00:$225D`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6f2f(h: &mut Home) {
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB17);
    dispatch_home("record_word", h);
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB15);
    dispatch_home("record_store_word", h);
    b03_7134(h);
}

/// `$03:$6F45`: reads `$DA60`; calls home routines `$00:$2229`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6f45(h: &mut Home) {
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB0B);
    dispatch_home("monster_record", h);
    let v = h.rd(h.hl()) & !(1 << 2);
    h.wr(h.hl(), v);
    b03_7134(h);
}

/// `$03:$6F54`: reads `$DA60`; calls home routines `$00:$2229`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6f54(h: &mut Home) {
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB0B);
    dispatch_home("monster_record", h);
    let v = h.rd(h.hl()) & !(1 << 3);
    h.wr(h.hl(), v);
    b03_7134(h);
}

/// `$03:$6F63`: reads `$DA60`; calls home routines `$00:$2229`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6f63(h: &mut Home) {
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB0B);
    dispatch_home("monster_record", h);
    let v = h.rd(h.hl()) & !(1 << 4);
    h.wr(h.hl(), v);
    b03_7134(h);
}

/// `$03:$6F72`: reads `$DA60`; calls home routines `$00:$2229`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6f72(h: &mut Home) {
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB0B);
    dispatch_home("monster_record", h);
    let v = h.rd(h.hl()) & !(1 << 0);
    h.wr(h.hl(), v);
    b03_7134(h);
}

/// `$03:$6F81`: reads `$DA60`; calls home routines `$00:$2229`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6f81(h: &mut Home) {
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB0B);
    dispatch_home("monster_record", h);
    let v = h.rd(h.hl()) & !(1 << 1);
    h.wr(h.hl(), v);
    b03_7134(h);
}

/// `$03:$6F90`: reads `$DA60`; calls home routines `$00:$2229`, `$00:$224F`, `$00:$225D`; calls `$03:$7134`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6f90(h: &mut Home) {
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB0B);
    dispatch_home("monster_record", h);
    h.wr(h.hl(), 0x00);
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB13);
    dispatch_home("record_word", h);
    h.a = h.rd(0xDA60);
    h.set_hl(0xCB11);
    dispatch_home("record_store_word", h);
    h.set_hl(0x0103);
    h.call_out(0x0010);
    b03_7134(h);
}

/// `$03:$6FB5`: reads `$DA60`, `$DA6B`; calls home routines `$00:$23E6`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6fb5(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat16:8:call", h);
    b03_7134(h);
}

/// `$03:$6FC5`: reads `$DA60`, `$DA6B`; calls home routines `$00:$2400`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6fc5(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat16:10:call", h);
    b03_7134(h);
}

/// `$03:$6FD5`: reads `$DA60`, `$DA6B`; calls home routines `$00:$2304`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6fd5(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat16:0:call", h);
    b03_7134(h);
}

/// `$03:$6FE5`: reads `$DA60`, `$DA6B`; calls home routines `$00:$231E`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6fe5(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat16:2:call", h);
    b03_7134(h);
}

/// `$03:$6FF5`: reads `$DA60`, `$DA6B`; calls home routines `$00:$2338`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_6ff5(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat16:4:call", h);
    b03_7134(h);
}

/// `$03:$7005`: reads `$DA60`, `$DA6B`; calls home routines `$00:$2352`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7005(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat16:6:call", h);
    b03_7134(h);
}

/// `$03:$7050`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7050(_h: &mut Home) {}

/// `$03:$7051`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7051(_h: &mut Home) {}

/// `$03:$7052`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7052(_h: &mut Home) {}

/// `$03:$7053`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7053(_h: &mut Home) {}

/// `$03:$7054`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7054(_h: &mut Home) {}

/// `$03:$7055`: calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7055(h: &mut Home) {
    b03_7134(h);
}

/// `$03:$7059`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7059(_h: &mut Home) {}

/// `$03:$706A`: reads `$DA60`, `$DA6B`; calls home routines `$00:$2392`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_706a(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat8:0", h);
    b03_7134(h);
}

/// `$03:$707A`: reads `$DA60`, `$DA6B`; calls home routines `$00:$23CE`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_707a(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat8:3", h);
    b03_7134(h);
}

/// `$03:$708A`: reads `$DA60`, `$DA6B`; calls home routines `$00:$23DA`; calls `$03:$7134`; hands off to `$23DA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_708a(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    h.call_out(0x23DA);
    b03_7134(h);
}

/// `$03:$709A`: reads `$DA60`, `$DA6B`; calls home routines `$00:$239E`; calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_709a(h: &mut Home) {
    h.a = h.rd(0xDA6B);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.rd(0xDA60);
    dispatch_home("stat8:1", h);
    b03_7134(h);
}

/// `$03:$70BA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_70ba(_h: &mut Home) {}

/// `$03:$70BB`: calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_70bb(h: &mut Home) {
    b03_7134(h);
}

/// `$03:$70BF`: calls `$03:$7134`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_70bf(h: &mut Home) {
    b03_7134(h);
}

/// `$03:$70F5`: reads `$C83C`; calls home routines `$00:$096D`, `$00:$1B2C`, `$00:$2128`; calls `$03:$7134`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_70f5(h: &mut Home) {
    let mut pc: u16 = 0x70F5;
    loop {
        match pc {
            0x70F5 => {
                h.a = h.rd(0xC83C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x710F;
                    continue;
                }
                pc = 0x70FB;
            }
            0x70FB => {
                b03_7134(h);
                dispatch_home("save_game", h);
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.h = 0x0D;
                h.l = 0x2F;
                dispatch_home("far_set_map", h);
                pc = 0x710F;
            }
            0x710F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$7110`: reads `$DA6B`; writes `$DA5E`; calls home routines `$00:$09A4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7110(h: &mut Home) {
    let mut pc: u16 = 0x7110;
    loop {
        match pc {
            0x7110 => {
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.or(h.l);
                if h.zero {
                    pc = 0x712E;
                    continue;
                }
                pc = 0x711A;
            }
            0x711A => {
                h.a = h.h;
                let v = h.a;
                h.or(v);
                h.a = h.rd(0xDA6B);
                if !h.zero {
                    pc = 0x7127;
                    continue;
                }
                pc = 0x7121;
            }
            0x7121 => {
                h.cp(h.l);
                if h.zero {
                    pc = 0x7127;
                    continue;
                }
                pc = 0x7124;
            }
            0x7124 => {
                if h.carry {
                    pc = 0x7127;
                    continue;
                }
                pc = 0x7126;
            }
            0x7126 => {
                h.a = h.l;
                pc = 0x7127;
            }
            0x7127 => {
                h.set_hl(0xC1B0);
                dispatch_home("decimal_byte", h);
                return;
            }
            0x712E => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$7134`: reads `$C899`, `$C89A`, `$DA5F`; writes `$DA5E`; calls home routines `$00:$12D0`, `$00:$1E0D`; calls `$03:$7160`; hands off to `$12D0`, `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7134(h: &mut Home) {
    let mut pc: u16 = 0x7134;
    loop {
        match pc {
            0x7134 => {
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.a = 0x64;
                h.call_out(0x1E0D);
                h.set_hl(0xDA65);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    return;
                }
                pc = 0x7149;
            }
            0x7149 => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                h.a = h.rd(0xDA5F);
                h.set_hl(0xCA51);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0xFF);
                b03_7160(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$7160`: calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7160(h: &mut Home) {
    let mut pc: u16 = 0x7160;
    loop {
        match pc {
            0x7160 => {
                h.set_hl(0xC0D8);
                h.set_de(0xCA51);
                h.b = 0x14;
                pc = 0x7168;
            }
            0x7168 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7168;
                    continue;
                }
                pc = 0x716E;
            }
            0x716E => {
                h.set_hl(0xCA51);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCA51);
                h.b = 0x14;
                pc = 0x7181;
            }
            0x7181 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    pc = 0x718C;
                    continue;
                }
                pc = 0x7186;
            }
            0x7186 => {
                h.cp(0x00);
                if h.zero {
                    pc = 0x718C;
                    continue;
                }
                pc = 0x718A;
            }
            0x718A => {
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                pc = 0x718C;
            }
            0x718C => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7181;
                    continue;
                }
                pc = 0x718F;
            }
            0x718F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$7190`: reads `$DA5E`; writes `$DA5E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_7190(h: &mut Home) {
    let mut pc: u16 = 0x7190;
    loop {
        match pc {
            0x7190 => {
                h.a = h.rd(0xDA5E);
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x7196;
            }
            0x7196 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x7199;
            }
            0x7199 => {
                h.set_hl(0xCA51);
                h.b = 0x14;
                pc = 0x719E;
            }
            0x719E => {
                h.a = h.rd(h.hl());
                h.cp(0x00);
                if h.zero {
                    pc = 0x71B1;
                    continue;
                }
                pc = 0x71A3;
            }
            0x71A3 => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x71B1;
                    continue;
                }
                pc = 0x71A7;
            }
            0x71A7 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x719E;
                    continue;
                }
                pc = 0x71AB;
            }
            0x71AB => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            0x71B1 => {
                h.a = h.rd(0xDA5E);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$03:$71B6`: reads `$DA5E`; writes `$DA5E`; calls `$03:$7160`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b03_71b6(h: &mut Home) {
    let mut pc: u16 = 0x71B6;
    loop {
        match pc {
            0x71B6 => {
                h.a = h.rd(0xDA5E);
                h.cp(0x00);
                if h.zero {
                    return;
                }
                pc = 0x71BC;
            }
            0x71BC => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x71BF;
            }
            0x71BF => {
                h.set_hl(0xCA51);
                h.b = 0x14;
                pc = 0x71C4;
            }
            0x71C4 => {
                h.a = h.rd(0xDA5E);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x71D4;
                    continue;
                }
                pc = 0x71CA;
            }
            0x71CA => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x71C4;
                    continue;
                }
                pc = 0x71CE;
            }
            0x71CE => {
                h.a = 0xFF;
                h.wr(0xDA5E, h.a);
                return;
            }
            0x71D4 => {
                h.wr(h.hl(), 0xFF);
                b03_7160(h);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b03_4013" => b03_4013(h),
        "b03_402c" => b03_402c(h),
        "b03_414d" => b03_414d(h),
        "b03_415e" => b03_415e(h),
        "b03_4166" => b03_4166(h),
        "b03_416a" => b03_416a(h),
        "b03_4182" => b03_4182(h),
        "b03_4193" => b03_4193(h),
        "b03_419b" => b03_419b(h),
        "b03_419f" => b03_419f(h),
        "b03_41b7" => b03_41b7(h),
        "b03_41c8" => b03_41c8(h),
        "b03_41d0" => b03_41d0(h),
        "b03_41d4" => b03_41d4(h),
        "b03_42d5" => b03_42d5(h),
        "b03_4387" => b03_4387(h),
        "b03_441b" => b03_441b(h),
        "b03_443f" => b03_443f(h),
        "b03_4446" => b03_4446(h),
        "b03_6980" => b03_6980(h),
        "b03_6987" => b03_6987(h),
        "b03_6a04" => b03_6a04(h),
        "b03_6a05" => b03_6a05(h),
        "b03_6ad7" => b03_6ad7(h),
        "b03_6b29" => b03_6b29(h),
        "b03_6b50" => b03_6b50(h),
        "b03_6b66" => b03_6b66(h),
        "b03_6b7c" => b03_6b7c(h),
        "b03_6b92" => b03_6b92(h),
        "b03_6ba8" => b03_6ba8(h),
        "b03_6bbe" => b03_6bbe(h),
        "b03_6bd0" => b03_6bd0(h),
        "b03_6be4" => b03_6be4(h),
        "b03_6bf8" => b03_6bf8(h),
        "b03_6c0c" => b03_6c0c(h),
        "b03_6c20" => b03_6c20(h),
        "b03_6c34" => b03_6c34(h),
        "b03_6c48" => b03_6c48(h),
        "b03_6c4c" => b03_6c4c(h),
        "b03_6c63" => b03_6c63(h),
        "b03_6c78" => b03_6c78(h),
        "b03_6c8e" => b03_6c8e(h),
        "b03_6ca3" => b03_6ca3(h),
        "b03_6cce" => b03_6cce(h),
        "b03_6dc0" => b03_6dc0(h),
        "b03_6dcd" => b03_6dcd(h),
        "b03_6ddf" => b03_6ddf(h),
        "b03_6e11" => b03_6e11(h),
        "b03_6e89" => b03_6e89(h),
        "b03_6ea8" => b03_6ea8(h),
        "b03_6ec4" => b03_6ec4(h),
        "b03_6edf" => b03_6edf(h),
        "b03_6ef2" => b03_6ef2(h),
        "b03_6f11" => b03_6f11(h),
        "b03_6f2f" => b03_6f2f(h),
        "b03_6f45" => b03_6f45(h),
        "b03_6f54" => b03_6f54(h),
        "b03_6f63" => b03_6f63(h),
        "b03_6f72" => b03_6f72(h),
        "b03_6f81" => b03_6f81(h),
        "b03_6f90" => b03_6f90(h),
        "b03_6fb5" => b03_6fb5(h),
        "b03_6fc5" => b03_6fc5(h),
        "b03_6fd5" => b03_6fd5(h),
        "b03_6fe5" => b03_6fe5(h),
        "b03_6ff5" => b03_6ff5(h),
        "b03_7005" => b03_7005(h),
        "b03_7050" => b03_7050(h),
        "b03_7051" => b03_7051(h),
        "b03_7052" => b03_7052(h),
        "b03_7053" => b03_7053(h),
        "b03_7054" => b03_7054(h),
        "b03_7055" => b03_7055(h),
        "b03_7059" => b03_7059(h),
        "b03_706a" => b03_706a(h),
        "b03_707a" => b03_707a(h),
        "b03_708a" => b03_708a(h),
        "b03_709a" => b03_709a(h),
        "b03_70ba" => b03_70ba(h),
        "b03_70bb" => b03_70bb(h),
        "b03_70bf" => b03_70bf(h),
        "b03_70f5" => b03_70f5(h),
        "b03_7110" => b03_7110(h),
        "b03_7134" => b03_7134(h),
        "b03_7160" => b03_7160(h),
        "b03_7190" => b03_7190(h),
        "b03_71b6" => b03_71b6(h),
        _ => return false,
    }
    true
}
