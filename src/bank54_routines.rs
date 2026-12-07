//! Bank `$54` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank54.py` runs each routine against the ROM bytes.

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

/// `$54:$5249`: reads `$DB4C`, `$DB4D`, `$DB4E`; writes `$DB4C`, `$DB4D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5249(h: &mut Home) {
    h.a = h.rd(0xDB4C);
    h.c = h.a;
    h.a = h.rd(0xDB4D);
    h.b = h.a;
    h.set_hl(0x4013);
    let v = h.bc();
    h.add_hl(v);
    let v = h.bc();
    h.add_hl(v);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
    h.a = h.rd(0xDB4E);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.c = h.a;
    h.wr(0xDB4C, h.a);
    h.a = h.b;
    h.wr(0xDB4D, h.a);
}

/// `$54:$526E`: reads `$DB4C`, `$DB4D`, `$DB4E`; writes `$DB4C`, `$DB4D`, `$DB4E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_526e(h: &mut Home) {
    h.a = h.rd(0xDB4C);
    h.c = h.a;
    h.a = h.rd(0xDB4D);
    h.b = h.a;
    h.set_hl(0x4013);
    let v = h.bc();
    h.add_hl(v);
    let v = h.bc();
    h.add_hl(v);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
    h.a = h.rd(0xDB4E);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.c = h.a;
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.wr(0xDB4E, h.a);
    h.a = h.c;
    h.wr(0xDB4C, h.a);
    h.a = h.b;
    h.wr(0xDB4D, h.a);
}

/// `$54:$5298`: reads `$DB8A`; writes `$DCFC`, `$DCFD`, `$DCFE`, `$DCFF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5298(h: &mut Home) {
    h.a = h.rd(0xDB8A);
    h.c = h.a;
    h.b = 0x00;
    h.set_hl(0x4013);
    let v = h.bc();
    h.add_hl(v);
    let v = h.bc();
    h.add_hl(v);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
    h.a = 0x02;
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xDCFC, h.a);
    h.a = 0x05;
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xDCFD, h.a);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xDCFE, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xDCFF, h.a);
}

/// `$54:$535F`: reads `$DB4C`, `$DB4D`; writes `$DB4C`, `$DB4D`, `$DB4E`; calls `$54:$5249`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_535f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x535F;
    loop {
        match pc {
            0x535F => {
                h.a = h.rd(0xDB4C);
                h.cp(0xD5);
                if h.zero {
                    pc = 0x539D;
                    continue;
                }
                pc = 0x5366;
            }
            0x5366 => {
                if !h.carry {
                    pc = 0x53A6;
                    continue;
                }
                pc = 0x5368;
            }
            0x5368 => {
                h.a = 0x00;
                h.wr(0xDB4D, h.a);
                h.a = 0x0A;
                h.wr(0xDB4E, h.a);
                h.a = h.rd(0xDB4C);
                h.l = h.a;
                h.a = h.rd(0xDB4D);
                h.h = h.a;
                st.push(h.hl());
                b54_5249(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(0xDB4C);
                h.cp(0x01);
                if h.zero {
                    pc = 0x53A6;
                    continue;
                }
                pc = 0x5386;
            }
            0x5386 => {
                h.a = h.l;
                h.wr(0xDB4C, h.a);
                h.a = h.h;
                h.wr(0xDB4D, h.a);
                st.push(h.hl());
                h.a = 0x02;
                h.wr(0xDB4E, h.a);
                b54_5249(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.wr(0xDB4D, h.a);
                return;
            }
            0x539D => {
                h.wr(0xDB4D, h.a);
                h.a = 0x12;
                h.wr(0xDB4C, h.a);
                return;
            }
            0x53A6 => {
                h.a = 0x00;
                h.wr(0xDB4C, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$54:$53AC`: reads `$C8DB`, `$C8DC`, `$DA5E`, `$DA65`, `$DB4C`; writes `$DA5E`, `$DA5F`, `$DB4C`, `$DB53`; calls `$54:$53F6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_53ac(h: &mut Home) {
    let mut pc: u16 = 0x53AC;
    loop {
        match pc {
            0x53AC => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB53, h.a);
                h.a = h.rd(0xC8DC);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8DB);
                h.and(0x7F);
                h.add(h.b);
                h.a = h.a;
                h.wr(0xDB4C, h.a);
                h.set_hl(0xCA51);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDA5E, h.a);
                h.set_hl(0x0302);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.wr(0xDA5F, h.a);
                h.set_hl(0x0308);
                h.call_out(0x0010);
                h.a = h.rd(0xDA5E);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x53F5;
                    continue;
                }
                pc = 0x53E2;
            }
            0x53E2 => {
                h.a = h.rd(0xDA65);
                h.cp(0x64);
                if h.zero {
                    pc = 0x53F5;
                    continue;
                }
                pc = 0x53E9;
            }
            0x53E9 => {
                h.a = 0x01;
                h.wr(0xDB53, h.a);
                b54_53f6(h);
                h.set_hl(0x5008);
                h.call_out(0x0010);
                pc = 0x53F5;
            }
            0x53F5 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$54:$53F6`: reads `$DB8A`; calls home routines `$00:$097A`; hands off to `$097A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_53f6(h: &mut Home) {
    h.a = h.rd(0xDB8A);
    h.sub(0xAF);
    h.l = h.a;
    h.h = 0x08;
    h.set_de(0xC190);
    h.call_out(0x097A);
}

/// `$54:$5415`: reads `$C825`; writes `$C822`, `$C823`; calls `$54:$55A0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5415(h: &mut Home) {
    let mut pc: u16 = 0x5415;
    loop {
        match pc {
            0x5415 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x541A;
            }
            0x541A => {
                h.a = 0x04;
                h.wr(0xC822, h.a);
                h.a = 0x00;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b54_55a0(h);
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

/// `$54:$5430`: reads `$C825`, `$DA33`; writes `$C822`, `$C823`, `$DA33`; calls `$54:$5591`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5430(h: &mut Home) {
    let mut pc: u16 = 0x5430;
    loop {
        match pc {
            0x5430 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5435;
            }
            0x5435 => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5440;
                    continue;
                }
                pc = 0x543B;
            }
            0x543B => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x5440 => {
                h.a = 0x04;
                h.wr(0xC822, h.a);
                h.a = 0x01;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b54_5591(h);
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

/// `$54:$5456`: reads `$C825`, `$DA33`, `$DC40`; writes `$C822`, `$C823`, `$D9EF`, `$DA33`, `$DB5E`, `$DB5F`; calls home routines `$00:$097A`, `$00:$267E`, `$00:$2FA5`; calls `$54:$5591`; hands off to `$097A`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5456(h: &mut Home) {
    let mut pc: u16 = 0x5456;
    loop {
        match pc {
            0x5456 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x545B;
            }
            0x545B => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5466;
                    continue;
                }
                pc = 0x5461;
            }
            0x5461 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x5466 => {
                h.a = 0x04;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x54A2;
                    continue;
                }
                pc = 0x546D;
            }
            0x546D => {
                h.set_de(0xC180);
                h.a = h.e;
                h.wr(0xDB5E, h.a);
                h.a = h.d;
                h.wr(0xDB5F, h.a);
                h.a = h.rd(0xDC40);
                h.l = h.a;
                h.h = 0x05;
                h.call_out(0x097A);
                h.a = h.rd(0xDC40);
                h.wr(0xD9EF, h.a);
                h.set_hl(0xCA94);
                dispatch_home("bit_test_a", h);
                h.a = 0x02;
                if !h.zero {
                    pc = 0x5493;
                    continue;
                }
                pc = 0x5491;
            }
            0x5491 => {
                h.a = 0x03;
                pc = 0x5493;
            }
            0x5493 => {
                h.wr(0xC823, h.a);
                h.a = 0x04;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b54_5591(h);
                pc = 0x54A2;
            }
            0x54A2 => {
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

/// `$54:$54A7`: reads `$C825`, `$DA33`, `$DC41`; writes `$C822`, `$C823`, `$D9F0`, `$DA33`, `$DB5E`, `$DB5F`; calls home routines `$00:$097A`, `$00:$267E`, `$00:$2FA5`; calls `$54:$5591`; hands off to `$097A`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_54a7(h: &mut Home) {
    let mut pc: u16 = 0x54A7;
    loop {
        match pc {
            0x54A7 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x54AC;
            }
            0x54AC => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x54B7;
                    continue;
                }
                pc = 0x54B2;
            }
            0x54B2 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x54B7 => {
                h.a = 0x05;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x5503;
                    continue;
                }
                pc = 0x54BE;
            }
            0x54BE => {
                h.set_de(0xC180);
                h.a = h.e;
                h.wr(0xDB5E, h.a);
                h.a = h.d;
                h.wr(0xDB5F, h.a);
                h.a = h.rd(0xDC41);
                h.l = h.a;
                h.h = 0x05;
                h.call_out(0x097A);
                h.a = h.rd(0xDC41);
                h.set_hl(0xDC40);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x54E2;
                    continue;
                }
                pc = 0x54DB;
            }
            0x54DB => {
                h.a = 0x04;
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x5503;
                    continue;
                }
                pc = 0x54E2;
            }
            0x54E2 => {
                h.wr(0xD9F0, h.a);
                h.a = h.rd(0xDC41);
                h.set_hl(0xCA94);
                dispatch_home("bit_test_a", h);
                h.a = 0x02;
                if !h.zero {
                    pc = 0x54F4;
                    continue;
                }
                pc = 0x54F2;
            }
            0x54F2 => {
                h.a = 0x03;
                pc = 0x54F4;
            }
            0x54F4 => {
                h.wr(0xC823, h.a);
                h.a = 0x04;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b54_5591(h);
                pc = 0x5503;
            }
            0x5503 => {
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

/// `$54:$5508`: reads `$C825`, `$DA33`, `$DC42`; writes `$C822`, `$C823`, `$D9F1`, `$DA33`, `$DB5E`, `$DB5F`; calls home routines `$00:$097A`, `$00:$267E`, `$00:$2FA5`; calls `$54:$5591`; hands off to `$097A`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5508(h: &mut Home) {
    let mut pc: u16 = 0x5508;
    loop {
        match pc {
            0x5508 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x550D;
            }
            0x550D => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5518;
                    continue;
                }
                pc = 0x5513;
            }
            0x5513 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x5518 => {
                h.a = 0x06;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x5572;
                    continue;
                }
                pc = 0x551F;
            }
            0x551F => {
                h.set_de(0xC180);
                h.a = h.e;
                h.wr(0xDB5E, h.a);
                h.a = h.d;
                h.wr(0xDB5F, h.a);
                h.a = h.rd(0xDC42);
                h.l = h.a;
                h.h = 0x05;
                h.call_out(0x097A);
                h.a = h.rd(0xDC42);
                h.set_hl(0xDC40);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x5543;
                    continue;
                }
                pc = 0x553C;
            }
            0x553C => {
                h.a = 0x04;
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x5572;
                    continue;
                }
                pc = 0x5543;
            }
            0x5543 => {
                h.a = h.rd(0xDC42);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x5551;
                    continue;
                }
                pc = 0x554A;
            }
            0x554A => {
                h.a = 0x05;
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x5572;
                    continue;
                }
                pc = 0x5551;
            }
            0x5551 => {
                h.wr(0xD9F1, h.a);
                h.a = h.rd(0xDC42);
                h.set_hl(0xCA94);
                dispatch_home("bit_test_a", h);
                h.a = 0x02;
                if !h.zero {
                    pc = 0x5563;
                    continue;
                }
                pc = 0x5561;
            }
            0x5561 => {
                h.a = 0x03;
                pc = 0x5563;
            }
            0x5563 => {
                h.wr(0xC823, h.a);
                h.a = 0x04;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                b54_5591(h);
                pc = 0x5572;
            }
            0x5572 => {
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

/// `$54:$5577`: reads `$C825`, `$DA33`; writes `$D9ED`, `$D9EE`, `$DA33`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5577(h: &mut Home) {
    let mut pc: u16 = 0x5577;
    loop {
        match pc {
            0x5577 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x557C;
            }
            0x557C => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5587;
                    continue;
                }
                pc = 0x5582;
            }
            0x5582 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x5587 => {
                h.a = 0x0D;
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

/// `$54:$5591`: reads `$C8EE`; writes `$DA33`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5591(h: &mut Home) {
    let mut pc: u16 = 0x5591;
    loop {
        match pc {
            0x5591 => {
                h.a = h.rd(0xC8EE);
                h.cp(0x07);
                if h.zero {
                    pc = 0x55B6;
                    continue;
                }
                pc = 0x5598;
            }
            0x5598 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.b = h.a;
                h.a = 0x00;
                h.c = 0x0A;
                pc = 0x55B0;
                continue;
            }
            0x55B0 => {
                h.add(h.c);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x55B0;
                    continue;
                }
                pc = 0x55B4;
            }
            0x55B4 => {
                pc = 0x55B7;
                continue;
            }
            0x55B6 => {
                let v = h.a;
                h.xor(v);
                pc = 0x55B7;
            }
            0x55B7 => {
                h.wr(0xDA33, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$54:$55A0`: reads `$C8EE`; writes `$DA33`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_55a0(h: &mut Home) {
    let mut pc: u16 = 0x55A0;
    loop {
        match pc {
            0x55A0 => {
                h.a = h.rd(0xC8EE);
                h.cp(0x07);
                if h.zero {
                    pc = 0x55B6;
                    continue;
                }
                pc = 0x55A7;
            }
            0x55A7 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.b = h.a;
                h.a = 0x20;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if h.zero {
                    pc = 0x55B7;
                    continue;
                }
                pc = 0x55AE;
            }
            0x55AE => {
                h.c = 0x0A;
                pc = 0x55B0;
            }
            0x55B0 => {
                h.add(h.c);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x55B0;
                    continue;
                }
                pc = 0x55B4;
            }
            0x55B4 => {
                pc = 0x55B7;
                continue;
            }
            0x55B6 => {
                let v = h.a;
                h.xor(v);
                pc = 0x55B7;
            }
            0x55B7 => {
                h.wr(0xDA33, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$54:$55BB`: reads `$DB83`, `$DB84`, `$DD61`; writes `$DB4C`, `$DB4D`; calls home routines `$00:$12D0`, `$00:$267E`; calls `$54:$560E`, `$54:$5655`, `$54:$5683`; hands off to `$12D0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_55bb(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x55BB;
    loop {
        match pc {
            0x55BB => {
                h.call_out(0x12D0);
                h.a = h.rd(0xDD61);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5609;
                    continue;
                }
                pc = 0x55C4;
            }
            0x55C4 => {
                h.and(0x03);
                h.set_hl(0xDB85);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB4D, h.a);
                h.cp(0x07);
                if h.zero {
                    pc = 0x5609;
                    continue;
                }
                pc = 0x55D7;
            }
            0x55D7 => {
                h.a = h.rd(0xDD61);
                h.set_hl(0xDC3C);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0xCA94);
                dispatch_home("bit_test_a", h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.c;
                h.wr(0xDB4C, h.a);
                st.push(h.bc());
                h.a = h.rd(0xDB83);
                h.l = h.a;
                h.a = h.rd(0xDB84);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                if !h.zero {
                    pc = 0x5601;
                    continue;
                }
                pc = 0x55FC;
            }
            0x55FC => {
                b54_560e(h);
                pc = 0x5604;
                continue;
            }
            0x5601 => {
                b54_5655(h);
                pc = 0x5604;
            }
            0x5604 => {
                b54_5683(h);
                if h.carry {
                    pc = 0x560D;
                    continue;
                }
                pc = 0x5609;
            }
            0x5609 => {
                h.set_hl(0xD9EC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x560D;
            }
            0x560D => {
                return;
            }
            _ => return,
        }
    }
}

/// `$54:$560E`: reads `$DB4D`; calls home routines `$00:$1E0D`; hands off to `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_560e(h: &mut Home) {
    let mut pc: u16 = 0x560E;
    loop {
        match pc {
            0x560E => {
                h.a = h.rd(0xDB4D);
                h.d = h.h;
                h.e = h.l;
                h.cp(0x01);
                if h.zero {
                    pc = 0x562D;
                    continue;
                }
                pc = 0x5617;
            }
            0x5617 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x5632;
                    continue;
                }
                pc = 0x561B;
            }
            0x561B => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x5635;
                    continue;
                }
                pc = 0x561F;
            }
            0x561F => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x5637;
                    continue;
                }
                pc = 0x5623;
            }
            0x5623 => {
                h.cp(0x05);
                if h.zero {
                    pc = 0x563D;
                    continue;
                }
                pc = 0x5627;
            }
            0x5627 => {
                h.cp(0x06);
                if h.zero {
                    pc = 0x5644;
                    continue;
                }
                pc = 0x562B;
            }
            0x562B => {
                pc = 0x5654;
                continue;
            }
            0x562D => {
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.de();
                h.add_hl(v);
                pc = 0x5654;
                continue;
            }
            0x5632 => {
                let v = h.hl();
                h.add_hl(v);
                pc = 0x5654;
                continue;
            }
            0x5635 => {
                pc = 0x5654;
                continue;
            }
            0x5637 => {
                let v = h.h;
                let v = h.srl(v);
                h.h = v;
                let v = h.l;
                let v = h.rr(v);
                h.l = v;
                pc = 0x5654;
                continue;
            }
            0x563D => {
                h.a = 0x05;
                h.call_out(0x1E0D);
                pc = 0x5654;
                continue;
            }
            0x5644 => {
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
                pc = 0x5654;
            }
            0x5654 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$54:$5655`: reads `$DB4D`; calls home routines `$00:$1E0D`; hands off to `$1E0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5655(h: &mut Home) {
    let mut pc: u16 = 0x5655;
    loop {
        match pc {
            0x5655 => {
                h.a = h.rd(0xDB4D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5682;
                    continue;
                }
                pc = 0x565B;
            }
            0x565B => {
                h.cp(0x03);
                if h.carry {
                    pc = 0x566C;
                    continue;
                }
                pc = 0x565F;
            }
            0x565F => {
                h.cp(0x06);
                if h.carry {
                    pc = 0x5676;
                    continue;
                }
                pc = 0x5663;
            }
            0x5663 => {
                if !h.zero {
                    pc = 0x5682;
                    continue;
                }
                pc = 0x5665;
            }
            0x5665 => {
                h.a = 0x14;
                h.call_out(0x1E0D);
                pc = 0x5682;
                continue;
            }
            0x566C => {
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
                pc = 0x5682;
                continue;
            }
            0x5676 => {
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
                pc = 0x5682;
            }
            0x5682 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$54:$5683`: reads `$C899`, `$C89A`, `$DB4D`; calls home routines `$00:$12D0`, `$00:$1E0D`, `$00:$2F45`; hands off to `$12D0`, `$1E0D`, `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b54_5683(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5683;
    loop {
        match pc {
            0x5683 => {
                h.a = h.rd(0xDB4D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x56C5;
                    continue;
                }
                pc = 0x5689;
            }
            0x5689 => {
                h.cp(0x07);
                if h.zero {
                    pc = 0x56C7;
                    continue;
                }
                pc = 0x568D;
            }
            0x568D => {
                st.push(h.hl());
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.a = 0x5B;
                h.call_out(0x1E0D);
                h.add(0x0A);
                h.c = h.a;
                h.b = 0x00;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x2F45);
                if h.carry {
                    pc = 0x56C7;
                    continue;
                }
                pc = 0x56A9;
            }
            0x56A9 => {
                h.call_out(0x12D0);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.a = 0x64;
                h.call_out(0x1E0D);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x005A);
                h.call_out(0x2F45);
                if h.carry {
                    pc = 0x56C7;
                    continue;
                }
                pc = 0x56C5;
            }
            0x56C5 => {
                h.carry = true;
                return;
            }
            0x56C7 => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b54_5249" => b54_5249(h),
        "b54_526e" => b54_526e(h),
        "b54_5298" => b54_5298(h),
        "b54_535f" => b54_535f(h),
        "b54_53ac" => b54_53ac(h),
        "b54_53f6" => b54_53f6(h),
        "b54_5415" => b54_5415(h),
        "b54_5430" => b54_5430(h),
        "b54_5456" => b54_5456(h),
        "b54_54a7" => b54_54a7(h),
        "b54_5508" => b54_5508(h),
        "b54_5577" => b54_5577(h),
        "b54_5591" => b54_5591(h),
        "b54_55a0" => b54_55a0(h),
        "b54_55bb" => b54_55bb(h),
        "b54_560e" => b54_560e(h),
        "b54_5655" => b54_5655(h),
        "b54_5683" => b54_5683(h),
        _ => return false,
    }
    true
}
