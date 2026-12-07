//! Bank `$18` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank18.py` runs each routine against the ROM bytes.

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

/// `$18:$400B`: reads `$C8C3`, `$C8C4`, `$C8C5`, `$C8C6`; writes `$C83E`, `$C83F`, `$C865`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$C8D6` ...; calls home routines `$00:$098F`, `$00:$1264`, `$00:$12C7`, `$00:$14CF`, `$00:$1688`, `$00:$223B`; calls `$18:$42D1`, `$18:$4604`, `$18:$5340`; hands off to `$11CB`, `$1264`, `$14CF`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_400b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x400B;
    loop {
        match pc {
            0x400B => {
                let v = h.a;
                h.xor(v);
                h.set_hl(0xC8DA);
                h.set_bc(0x0008);
                dispatch_home("fill_bc", h);
                let v = h.a;
                h.xor(v);
                h.set_hl(0xC827);
                h.set_bc(0x0012);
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
                h.set_hl(0xC817);
                h.wr(h.hl(), 0x00);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0801);
                h.call_out(0x0010);
                h.set_hl(0x1702);
                h.call_out(0x0010);
                h.set_hl(0x1709);
                h.call_out(0x0010);
                h.set_hl(0x170A);
                h.call_out(0x0010);
                h.a = 0xFC;
                h.call_out(0x1688);
                h.set_hl(0x9800);
                h.set_bc(0x0400);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.set_de(0x3F03);
                h.set_hl(0x8800);
                h.call_out(0x14CF);
                h.set_de(0x2E00);
                h.set_hl(0x8D00);
                h.call_out(0x14CF);
                h.set_de(0x2F00);
                h.set_hl(0x8000);
                h.call_out(0x14CF);
                h.a = h.rd(0xC8C3);
                h.wr(0xCA8D, h.a);
                h.a = h.rd(0xC8C4);
                h.wr(0xCA8E, h.a);
                h.a = h.rd(0xC8C5);
                h.wr(0xCA8F, h.a);
                h.a = h.rd(0xC8C6);
                h.wr(0xCA90, h.a);
                b18_42d1(h);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x40D0;
                    continue;
                }
                pc = 0x4096;
            }
            0x4096 => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x40D0;
                    continue;
                }
                pc = 0x40A0;
            }
            0x40A0 => {
                h.set_de(0x313F);
                st.push(h.de());
                b18_42d1(h);
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x40CA;
                    continue;
                }
                pc = 0x40B2;
            }
            0x40B2 => {
                b18_42d1(h);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.l = h.rd(h.hl());
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x23);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x41);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                pc = 0x40CA;
            }
            0x40CA => {
                h.set_hl(0x8200);
                h.call_out(0x14CF);
                pc = 0x40D0;
            }
            0x40D0 => {
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_hl(0x5605);
                h.call_out(0x0010);
                h.set_hl(0x99C1);
                h.a = h.l;
                h.wr(0xC83E, h.a);
                h.a = h.h;
                h.wr(0xC83F, h.a);
                h.set_hl(0xCAC1);
                h.set_de(0xA1FB);
                h.set_bc(0x0BA4);
                b18_4604(h);
                b18_5340(h);
                h.a = 0x07;
                h.wr(0xFFB5, h.a);
                h.a = 0xFF;
                h.wr(0xFFB6, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.call_out(0x1264);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8A4, h.a);
                h.wr(0xC8A5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC892, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC865, h.a);
                h.a = 0x03;
                h.wr(0xC8A1, h.a);
                h.a = 0x01;
                h.call_out(0x11CB);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$42D1`: reads `$C8BA`, `$DB55`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_42d1(h: &mut Home) {
    let mut pc: u16 = 0x42D1;
    loop {
        match pc {
            0x42D1 => {
                h.a = h.rd(0xDB55);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42DA;
                    continue;
                }
                pc = 0x42D7;
            }
            0x42D7 => {
                h.a = 0x15;
                return;
            }
            0x42DA => {
                h.a = h.rd(0xC8BA);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$42DE`: reads `$C8D2`; dispatches through `rst $00` jump tables of 32 entries; calls `$18:$4325`, `$18:$434F`, `$18:$4369`, `$18:$4379`, `$18:$4395`, `$18:$43B1`, `$18:$43CD`, `$18:$4405` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_42de(h: &mut Home) {
    let mut pc: u16 = 0x42DE;
    loop {
        match pc {
            0x42DE => {
                b18_4dda(h);
                h.a = h.rd(0xC8D2);
                h.set_hl(0x42E5);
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
            0x4325 => {
                b18_4325(h);
                return;
            }
            0x434F => {
                b18_434f(h);
                return;
            }
            0x4369 => {
                b18_4369(h);
                return;
            }
            0x4379 => {
                b18_4379(h);
                return;
            }
            0x4395 => {
                b18_4395(h);
                return;
            }
            0x43B1 => {
                b18_43b1(h);
                return;
            }
            0x43CD => {
                b18_43cd(h);
                return;
            }
            0x4405 => {
                b18_4405(h);
                return;
            }
            0x4468 => {
                b18_4468(h);
                return;
            }
            0x44AD => {
                b18_44ad(h);
                return;
            }
            0x44E1 => {
                b18_44e1(h);
                return;
            }
            0x4515 => {
                b18_4515(h);
                return;
            }
            0x458B => {
                b18_458b(h);
                return;
            }
            0x462A => {
                b18_462a(h);
                return;
            }
            0x4659 => {
                b18_4659(h);
                return;
            }
            0x4696 => {
                b18_4696(h);
                return;
            }
            0x46A1 => {
                b18_46a1(h);
                return;
            }
            0x46AC => {
                b18_46ac(h);
                return;
            }
            0x47BB => {
                b18_47bb(h);
                return;
            }
            0x4A5A => {
                b18_4a5a(h);
                return;
            }
            0x4B04 => {
                b18_4b04(h);
                return;
            }
            0x4B09 => {
                b18_4b09(h);
                return;
            }
            0x4B46 => {
                b18_4b46(h);
                return;
            }
            0x4BE3 => {
                b18_4be3(h);
                return;
            }
            0x4BF9 => {
                b18_4bf9(h);
                return;
            }
            0x4C49 => {
                b18_4c49(h);
                return;
            }
            0x4CDD => {
                b18_4cdd(h);
                return;
            }
            0x4D1A => {
                b18_4d1a(h);
                return;
            }
            0x4D25 => {
                b18_4d25(h);
                return;
            }
            0x4D4E => {
                b18_4d4e(h);
                return;
            }
            0x4D96 => {
                b18_4d96(h);
                return;
            }
            0x4DB0 => {
                b18_4db0(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4325`: writes `$C822`, `$C823`; calls `$18:$4FD5`, `$18:$5006`, `$18:$503B`, `$18:$5142`, `$18:$5244`, `$18:$5390`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4325(h: &mut Home) {
    h.a = 0x02;
    h.wr(0xC822, h.a);
    h.a = 0x4A;
    h.wr(0xC823, h.a);
    h.set_hl(0x96C0);
    h.set_de(0x1001);
    b18_503b(h);
    b18_5142(h);
    b18_5390(h);
    h.set_de(0x2E07);
    b18_4fd5(h);
    b18_5006(h);
    b18_5244(h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$18:$434F`: reads `$C850`, `$DB55`; calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_434f(h: &mut Home) {
    let mut pc: u16 = 0x434F;
    loop {
        match pc {
            0x434F => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4368;
                    continue;
                }
                pc = 0x4355;
            }
            0x4355 => {
                h.set_hl(0x0246);
                h.a = h.rd(0xDB55);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4361;
                    continue;
                }
                pc = 0x435E;
            }
            0x435E => {
                h.set_hl(0x0247);
                pc = 0x4361;
            }
            0x4361 => {
                dispatch_home("far_set_map", h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4368;
            }
            0x4368 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4369`: reads `$C825`; writes `$C8DA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4369(h: &mut Home) {
    let mut pc: u16 = 0x4369;
    loop {
        match pc {
            0x4369 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4378;
                    continue;
                }
                pc = 0x436F;
            }
            0x436F => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x0C;
                h.wr(0xC8DA, h.a);
                pc = 0x4378;
            }
            0x4378 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4379`: reads `$C8DA`; writes `$C8DA`; calls `$18:$4E8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4379(h: &mut Home) {
    let mut pc: u16 = 0x4379;
    loop {
        match pc {
            0x4379 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x4381;
            }
            0x4381 => {
                h.a = 0x00;
                b18_4e8f(h);
                h.a = 0x07;
                b18_4e8f(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x0C;
                h.wr(0xC8DA, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4395`: reads `$C8DA`; writes `$C8DA`; calls `$18:$4E8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4395(h: &mut Home) {
    let mut pc: u16 = 0x4395;
    loop {
        match pc {
            0x4395 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x439D;
            }
            0x439D => {
                h.a = 0x01;
                b18_4e8f(h);
                h.a = 0x06;
                b18_4e8f(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x0C;
                h.wr(0xC8DA, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$43B1`: reads `$C8DA`; writes `$C8DA`; calls `$18:$4E8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_43b1(h: &mut Home) {
    let mut pc: u16 = 0x43B1;
    loop {
        match pc {
            0x43B1 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x43B9;
            }
            0x43B9 => {
                h.a = 0x02;
                b18_4e8f(h);
                h.a = 0x05;
                b18_4e8f(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x0C;
                h.wr(0xC8DA, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$43CD`: reads `$C8DA`; writes `$C8D2`, `$C8DA`, `$C8DB`; calls home routines `$00:$223B`; calls `$18:$42D1`, `$18:$4E8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_43cd(h: &mut Home) {
    let mut pc: u16 = 0x43CD;
    loop {
        match pc {
            0x43CD => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x43D5;
            }
            0x43D5 => {
                h.a = 0x03;
                b18_4e8f(h);
                h.a = 0x04;
                b18_4e8f(h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x20;
                h.wr(0xC8DA, h.a);
                h.a = 0x00;
                h.wr(0xC8DB, h.a);
                b18_42d1(h);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x43FF;
                    continue;
                }
                pc = 0x43F4;
            }
            0x43F4 => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x43FF;
                    continue;
                }
                pc = 0x43FE;
            }
            0x43FE => {
                return;
            }
            0x43FF => {
                h.a = 0x1A;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4405`: reads `$C8DA`, `$C8DB`; writes `$C8DA`, `$C8DB`, `$C8DC`, `$C8DD`; calls `$18:$4455`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4405(h: &mut Home) {
    let mut pc: u16 = 0x4405;
    loop {
        match pc {
            0x4405 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x440D;
            }
            0x440D => {
                h.set_hl(0x98C0);
                h.a = h.rd(0xC8DB);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                b18_4455(h);
                h.set_hl(0x98D3);
                h.a = h.rd(0xC8DB);
                h.b = h.a;
                h.a = h.l;
                h.sub(h.b);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                b18_4455(h);
                h.a = 0x04;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.cp(0x0A);
                if !h.zero {
                    return;
                }
                pc = 0x443C;
            }
            0x443C => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0xB0;
                h.wr(0xC8DA, h.a);
                h.a = 0xC0;
                h.wr(0xC8DB, h.a);
                h.a = 0xF8;
                h.wr(0xC8DC, h.a);
                h.a = 0x1E;
                h.wr(0xC8DD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4455`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4455(h: &mut Home) {
    let mut pc: u16 = 0x4455;
    loop {
        match pc {
            0x4455 => {
                h.b = 0x06;
                pc = 0x4457;
            }
            0x4457 => {
                h.a = 0xE0;
                dispatch_home("vram_store", h);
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
                    pc = 0x4457;
                    continue;
                }
                pc = 0x4467;
            }
            0x4467 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4468`: reads `$C8DA`, `$C8DB`, `$C8DC`, `$C8DD`; writes `$C8DA`, `$C8DB`, `$C8DD`; calls `$18:$4DFC`, `$18:$4E00`, `$18:$4E2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4468(h: &mut Home) {
    let mut pc: u16 = 0x4468;
    loop {
        match pc {
            0x4468 => {
                h.a = h.rd(0xC8DD);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DD, h.a);
                if !h.zero {
                    pc = 0x449A;
                    continue;
                }
                pc = 0x4471;
            }
            0x4471 => {
                h.a = 0x01;
                h.wr(0xC8DD, h.a);
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                b18_4dfc(h);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                b18_4e2c(h);
                h.a = h.rd(0xC8DA);
                h.cp(0x60);
                if !h.zero {
                    return;
                }
                pc = 0x4490;
            }
            0x4490 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x1E;
                h.wr(0xC8DD, h.a);
                return;
            }
            0x449A => {
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                h.a = h.rd(0xC8DB);
                b18_4e2c(h);
                h.a = h.rd(0xC8DC);
                b18_4e00(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$44AD`: reads `$C8DA`, `$C8DB`, `$C8DC`, `$C8DD`; writes `$C8DB`, `$C8DD`; calls `$18:$4DFC`, `$18:$4E00`, `$18:$4E2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_44ad(h: &mut Home) {
    let mut pc: u16 = 0x44AD;
    loop {
        match pc {
            0x449A => {
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                h.a = h.rd(0xC8DB);
                b18_4e2c(h);
                h.a = h.rd(0xC8DC);
                b18_4e00(h);
                return;
            }
            0x44AD => {
                h.a = h.rd(0xC8DD);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DD, h.a);
                if !h.zero {
                    pc = 0x449A;
                    continue;
                }
                pc = 0x44B6;
            }
            0x44B6 => {
                h.a = 0x01;
                h.wr(0xC8DD, h.a);
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                h.a = h.rd(0xC8DC);
                b18_4e00(h);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                b18_4e2c(h);
                h.a = h.rd(0xC8DB);
                h.cp(0x50);
                if !h.zero {
                    return;
                }
                pc = 0x44D7;
            }
            0x44D7 => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x1E;
                h.wr(0xC8DD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$44E1`: reads `$C8DA`, `$C8DB`, `$C8DC`, `$C8DD`; writes `$C8DC`, `$C8DD`; calls `$18:$4DFC`, `$18:$4E00`, `$18:$4E2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_44e1(h: &mut Home) {
    let mut pc: u16 = 0x44E1;
    loop {
        match pc {
            0x449A => {
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                h.a = h.rd(0xC8DB);
                b18_4e2c(h);
                h.a = h.rd(0xC8DC);
                b18_4e00(h);
                return;
            }
            0x44E1 => {
                h.a = h.rd(0xC8DD);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DD, h.a);
                if !h.zero {
                    pc = 0x449A;
                    continue;
                }
                pc = 0x44EA;
            }
            0x44EA => {
                h.a = 0x01;
                h.wr(0xC8DD, h.a);
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                h.a = h.rd(0xC8DB);
                b18_4e2c(h);
                h.a = h.rd(0xC8DC);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DC, h.a);
                b18_4e00(h);
                h.a = h.rd(0xC8DC);
                h.cp(0x40);
                if !h.zero {
                    return;
                }
                pc = 0x450B;
            }
            0x450B => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x3C;
                h.wr(0xC8DD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4515`: reads `$C8DA`, `$C8DB`, `$C8DC`, `$C8DD`, `$DB55`; writes `$C8DB`, `$C8DC`, `$C8DD`; calls home routines `$00:$096D`, `$00:$0C80`, `$00:$223B`; calls `$18:$42D1`, `$18:$4DFC`, `$18:$4E00`, `$18:$4E2C`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4515(h: &mut Home) {
    let mut pc: u16 = 0x4515;
    loop {
        match pc {
            0x449A => {
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                h.a = h.rd(0xC8DB);
                b18_4e2c(h);
                h.a = h.rd(0xC8DC);
                b18_4e00(h);
                return;
            }
            0x4515 => {
                h.a = h.rd(0xC8DD);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DD, h.a);
                if h.zero {
                    pc = 0x4525;
                    continue;
                }
                pc = 0x451E;
            }
            0x451E => {
                h.cp(0x1E);
                if h.carry {
                    pc = 0x4578;
                    continue;
                }
                pc = 0x4522;
            }
            0x4522 => {
                pc = 0x449A;
                continue;
            }
            0x4525 => {
                h.a = 0x01;
                h.wr(0xC8DD, h.a);
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                h.a = h.rd(0xC8DC);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DC, h.a);
                b18_4dfc(h);
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                b18_4e2c(h);
                h.a = h.rd(0xC8DB);
                h.cp(0xFE);
                if !h.zero {
                    return;
                }
                pc = 0x454A;
            }
            0x454A => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_de(0xC8BB);
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                b18_42d1(h);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                h.set_hl(0x0248);
                h.a = h.rd(0xDB55);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4574;
                    continue;
                }
                pc = 0x4571;
            }
            0x4571 => {
                h.set_hl(0x0249);
                pc = 0x4574;
            }
            0x4574 => {
                dispatch_home("far_set_map", h);
                return;
            }
            0x4578 => {
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                h.a = h.rd(0xC8DB);
                b18_4e2c(h);
                h.a = h.rd(0xC8DC);
                b18_4dfc(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$458B`: reads `$C825`, `$D703`, `$DB55`; writes `$C8D2`; calls home routines `$00:$096D`, `$00:$2197`, `$00:$2670`; calls `$18:$4604`, `$18:$4617`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_458b(h: &mut Home) {
    let mut pc: u16 = 0x458B;
    loop {
        match pc {
            0x458B => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4590;
            }
            0x4590 => {
                h.a = h.rd(0xDB55);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x45FE;
                    continue;
                }
                pc = 0x4596;
            }
            0x4596 => {
                h.set_de(0xCAC1);
                h.b = 0x00;
                pc = 0x459B;
            }
            0x459B => {
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x45B8;
                    continue;
                }
                pc = 0x459F;
            }
            0x459F => {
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
                    pc = 0x459B;
                    continue;
                }
                pc = 0x45AD;
            }
            0x45AD => {
                h.set_hl(0x024B);
                dispatch_home("far_set_map", h);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x45B8 => {
                h.set_hl(0xD5D0);
                h.set_de(0xD6FA);
                h.b = 0x95;
                pc = 0x45C0;
            }
            0x45C0 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x45C0;
                    continue;
                }
                pc = 0x45C6;
            }
            0x45C6 => {
                h.set_hl(0xCA8D);
                h.set_de(0xA1C7);
                h.set_bc(0x0007);
                b18_4604(h);
                h.set_hl(0xCA94);
                h.set_de(0xA1CE);
                h.set_bc(0x0020);
                b18_4604(h);
                h.set_hl(0xCA94);
                h.a = h.rd(0xD703);
                dispatch_home("bit_set_a", h);
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0xCA94);
                h.set_de(0xA1CE);
                h.set_bc(0x0020);
                b18_4617(h);
                dispatch_home("save_extra", h);
                pc = 0x45FE;
            }
            0x45FE => {
                h.a = 0x1A;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4604`: writes `$0100`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4604(h: &mut Home) {
    let mut pc: u16 = 0x4604;
    loop {
        match pc {
            0x4604 => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                pc = 0x4609;
            }
            0x4609 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x4609;
                    continue;
                }
                pc = 0x4611;
            }
            0x4611 => {
                h.a = 0x00;
                h.wr(0x0100, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4617`: writes `$0100`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4617(h: &mut Home) {
    let mut pc: u16 = 0x4617;
    loop {
        match pc {
            0x4617 => {
                h.a = 0x0A;
                h.wr(0x0100, h.a);
                pc = 0x461C;
            }
            0x461C => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x461C;
                    continue;
                }
                pc = 0x4624;
            }
            0x4624 => {
                h.a = 0x00;
                h.wr(0x0100, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$462A`: reads `$C825`; calls `$18:$463D`, `$18:$5006`, `$18:$5142`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_462a(h: &mut Home) {
    let mut pc: u16 = 0x462A;
    loop {
        match pc {
            0x462A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x462F;
            }
            0x462F => {
                b18_5142(h);
                b18_463d(h);
                b18_5006(h);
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

/// `$18:$463D`: reads `$C8DE`; calls `$18:$4EEE`, `$18:$4FD5`, `$18:$5244`, `$18:$5303`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_463d(h: &mut Home) {
    b18_4eee(h);
    h.set_de(0x2E07);
    b18_4fd5(h);
    h.set_de(0x547A);
    b18_4fd5(h);
    b18_5244(h);
    h.set_de(0x4690);
    h.a = h.rd(0xC8DE);
    b18_5303(h);
}

/// `$18:$4659`: reads `$C846`, `$C8DE`; writes `$C8D2`, `$C8E0`; calls home routines `$00:$1B2C`; calls `$18:$51EB`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4659(h: &mut Home) {
    let mut pc: u16 = 0x4659;
    loop {
        match pc {
            0x4659 => {
                h.set_de(0x4690);
                h.set_hl(0xC8DE);
                h.b = 0x02;
                b18_51eb(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4672;
                    continue;
                }
                pc = 0x466B;
            }
            0x466B => {
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x468F;
                continue;
            }
            0x4672 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x468F;
                    continue;
                }
                pc = 0x467A;
            }
            0x467A => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DE);
                h.cp(0x81);
                if h.zero {
                    pc = 0x466B;
                    continue;
                }
                pc = 0x4686;
            }
            0x4686 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E0, h.a);
                h.a = 0x1B;
                h.wr(0xC8D2, h.a);
                pc = 0x468F;
            }
            0x468F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4696`: calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4696(h: &mut Home) {
    h.set_hl(0x024C);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$18:$46A1`: reads `$C825`; writes `$C8D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_46a1(h: &mut Home) {
    let mut pc: u16 = 0x46A1;
    loop {
        match pc {
            0x46A1 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x46A6;
            }
            0x46A6 => {
                h.a = 0x1A;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$46AC`: reads `$C8E0`; writes `$C8D2`; calls home routines `$00:$096D`; calls `$18:$46D6`, `$18:$471E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_46ac(h: &mut Home) {
    let mut pc: u16 = 0x46AC;
    loop {
        match pc {
            0x46AC => {
                b18_46d6(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x46BE;
                    continue;
                }
                pc = 0x46B2;
            }
            0x46B2 => {
                h.set_hl(0x0252);
                dispatch_home("far_set_map", h);
                h.a = 0x1E;
                h.wr(0xC8D2, h.a);
                return;
            }
            0x46BE => {
                b18_471e(h);
                h.set_hl(0x024D);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if h.zero {
                    pc = 0x46CE;
                    continue;
                }
                pc = 0x46CB;
            }
            0x46CB => {
                h.set_hl(0x0253);
                pc = 0x46CE;
            }
            0x46CE => {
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

/// `$18:$46D6`: reads `$C8E0`; writes `$C8D8`; calls `$18:$4774`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_46d6(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x46D6;
    loop {
        match pc {
            0x46D6 => {
                h.set_de(0xCAC1);
                h.b = 0x00;
                h.c = 0x00;
                pc = 0x46DD;
            }
            0x46DD => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x470A;
                    continue;
                }
                pc = 0x46E2;
            }
            0x46E2 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x470A;
                    continue;
                }
                pc = 0x46E6;
            }
            0x46E6 => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b18_4774(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    pc = 0x470A;
                    continue;
                }
                pc = 0x46F1;
            }
            0x46F1 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                h.l = h.a;
                h.a = h.rd(h.de());
                h.h = h.a;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.or(h.h);
                h.and(0x01);
                h.xor(h.l);
                if !h.zero {
                    pc = 0x470A;
                    continue;
                }
                pc = 0x4709;
            }
            0x4709 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x470A;
            }
            0x470A => {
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
                    pc = 0x46DD;
                    continue;
                }
                pc = 0x4719;
            }
            0x4719 => {
                h.a = h.c;
                h.wr(0xC8D8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$471E`: reads `$C8E0`; calls home routines `$00:$12C7`; calls `$18:$4774`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_471e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x471E;
    loop {
        match pc {
            0x471E => {
                h.set_hl(0xC0D8);
                h.set_bc(0x0014);
                h.a = 0xFF;
                dispatch_home("fill_bc", h);
                h.set_hl(0xC0D8);
                h.set_de(0xCAC1);
                h.b = 0x00;
                h.c = 0x00;
                pc = 0x4733;
            }
            0x4733 => {
                st.push(h.de());
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4763;
                    continue;
                }
                pc = 0x4738;
            }
            0x4738 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x4763;
                    continue;
                }
                pc = 0x473C;
            }
            0x473C => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b18_4774(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    pc = 0x4763;
                    continue;
                }
                pc = 0x4747;
            }
            0x4747 => {
                h.a = h.e;
                h.add(0x63);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                st.push(h.hl());
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                h.l = h.a;
                h.a = h.rd(h.de());
                h.h = h.a;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.or(h.h);
                h.and(0x01);
                h.xor(h.l);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.zero {
                    pc = 0x4763;
                    continue;
                }
                pc = 0x4761;
            }
            0x4761 => {
                h.wr(h.hl(), h.c);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4763;
            }
            0x4763 => {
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
                let v = h.inc8(v);
                h.b = v;
                h.a = h.b;
                h.cp(0x14);
                if !h.zero {
                    pc = 0x4733;
                    continue;
                }
                pc = 0x4773;
            }
            0x4773 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4774`: calls home routines `$00:$20EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4774(h: &mut Home) {
    let mut pc: u16 = 0x4774;
    loop {
        match pc {
            0x4774 => {
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x47B5;
                    continue;
                }
                pc = 0x477D;
            }
            0x477D => {
                h.set_hl(0xA1F3);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x47B5;
                    continue;
                }
                pc = 0x4786;
            }
            0x4786 => {
                h.set_hl(0xA1F4);
                dispatch_home("sram_read", h);
                h.cp(h.b);
                if h.zero {
                    pc = 0x47B7;
                    continue;
                }
                pc = 0x478F;
            }
            0x478F => {
                h.set_hl(0xA1F3);
                dispatch_home("sram_read", h);
                h.cp(0x01);
                if h.zero {
                    pc = 0x47B5;
                    continue;
                }
                pc = 0x4799;
            }
            0x4799 => {
                h.set_hl(0xA1F5);
                dispatch_home("sram_read", h);
                h.cp(h.b);
                if h.zero {
                    pc = 0x47B7;
                    continue;
                }
                pc = 0x47A2;
            }
            0x47A2 => {
                h.set_hl(0xA1F3);
                dispatch_home("sram_read", h);
                h.cp(0x02);
                if h.zero {
                    pc = 0x47B5;
                    continue;
                }
                pc = 0x47AC;
            }
            0x47AC => {
                h.set_hl(0xA1F6);
                dispatch_home("sram_read", h);
                h.cp(h.b);
                if h.zero {
                    pc = 0x47B7;
                    continue;
                }
                pc = 0x47B5;
            }
            0x47B5 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            0x47B7 => {
                h.a = 0x01;
                let v = h.a;
                h.or(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$47BB`: reads `$C825`; calls `$18:$47D4`, `$18:$480D`, `$18:$4970`, `$18:$5006`, `$18:$5142`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_47bb(h: &mut Home) {
    let mut pc: u16 = 0x47BB;
    loop {
        match pc {
            0x47BB => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x47C0;
            }
            0x47C0 => {
                b18_5142(h);
                b18_4970(h);
                b18_480d(h);
                b18_47d4(h);
                b18_5006(h);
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

/// `$18:$47D4`: reads `$C8D8`, `$C8E0`; calls `$18:$49F8`, `$18:$4D38`, `$18:$4FD5`, `$18:$5244`, `$18:$52E1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_47d4(h: &mut Home) {
    let mut pc: u16 = 0x47D4;
    loop {
        match pc {
            0x47D4 => {
                b18_4d38(h);
                h.set_de(0x5577);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if !h.zero {
                    pc = 0x47ED;
                    continue;
                }
                pc = 0x47E1;
            }
            0x47E1 => {
                h.set_de(0x55F7);
                b18_4fd5(h);
                b18_49f8(h);
                h.set_de(0x549F);
                pc = 0x47ED;
            }
            0x47ED => {
                b18_4fd5(h);
                b18_5244(h);
                h.set_de(0x4AEC);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if h.zero {
                    pc = 0x4800;
                    continue;
                }
                pc = 0x47FD;
            }
            0x47FD => {
                h.set_de(0x4AF8);
                pc = 0x4800;
            }
            0x4800 => {
                h.b = 0x04;
                h.a = h.rd(0xC8D8);
                h.c = h.a;
                h.set_hl(0xC8E2);
                b18_52e1(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$480D` (also entered at `$18:$482E`): reads `$C8E0`, `$C8E3`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$18:$482E`, `$18:$487C`, `$18:$48C0`, `$18:$5074`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_480d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x480D;
    loop {
        match pc {
            0x480D => {
                h.a = h.rd(0xC8E3);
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
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4869;
                    continue;
                }
                pc = 0x4822;
            }
            0x4822 => {
                h.set_hl(0x9000);
                b18_482e(h);
                b18_482e(h);
                b18_482e(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x484F;
                    continue;
                }
                pc = 0x4835;
            }
            0x4835 => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b18_5074(h);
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
            0x484F => {
                h.b = 0x20;
                pc = 0x4851;
            }
            0x4851 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4851;
                    continue;
                }
                pc = 0x485D;
            }
            0x485D => {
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
            0x4869 => {
                h.set_hl(0x9000);
                b18_487c(h);
                b18_487c(h);
                b18_487c(h);
                b18_487c(h);
                b18_48c0(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$482E`: calls home routines `$00:$1AB9`, `$00:$223B`; calls `$18:$5074`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_482e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x482E;
    loop {
        match pc {
            0x482E => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x484F;
                    continue;
                }
                pc = 0x4835;
            }
            0x4835 => {
                h.a = h.rd(h.de());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b18_5074(h);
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
            0x484F => {
                h.b = 0x20;
                pc = 0x4851;
            }
            0x4851 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4851;
                    continue;
                }
                pc = 0x485D;
            }
            0x485D => {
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

/// `$18:$487C`: writes `$C822`, `$C823`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$18:$503B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_487c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x487C;
    loop {
        match pc {
            0x487C => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x48A6;
                    continue;
                }
                pc = 0x4883;
            }
            0x4883 => {
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.wr(0xC823, h.a);
                h.a = 0x05;
                h.wr(0xC822, h.a);
                h.set_de(0x0901);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                b18_503b(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x90);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x48A6 => {
                h.b = 0x48;
                pc = 0x48A8;
            }
            0x48A8 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x48A8;
                    continue;
                }
                pc = 0x48B4;
            }
            0x48B4 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x90);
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

/// `$18:$48C0` (also entered at `$18:$48DA`): reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8E3`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$1AB9`, `$00:$223B`; calls `$18:$48DA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_48c0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x48C0;
    loop {
        match pc {
            0x48C0 => {
                h.a = h.rd(0xC8E3);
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
                h.set_hl(0x9240);
                b18_48da(h);
                b18_48da(h);
                b18_48da(h);
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4956;
                    continue;
                }
                pc = 0x48E1;
            }
            0x48E1 => {
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                h.a = 0x98;
                if !h.zero {
                    pc = 0x48FB;
                    continue;
                }
                pc = 0x48EE;
            }
            0x48EE => {
                h.a = h.l;
                h.add(0xA8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.add(0xA7);
                pc = 0x48FB;
            }
            0x48FB => {
                h.wr(0xC180, h.a);
                h.a = 0xF0;
                h.wr(0xC181, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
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
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x4956 => {
                h.b = 0x08;
                pc = 0x4958;
            }
            0x4958 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4958;
                    continue;
                }
                pc = 0x4964;
            }
            0x4964 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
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

/// `$18:$48DA`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$1AB9`, `$00:$223B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_48da(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x48DA;
    loop {
        match pc {
            0x48DA => {
                st.push(h.de());
                st.push(h.hl());
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4956;
                    continue;
                }
                pc = 0x48E1;
            }
            0x48E1 => {
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.cp(0x02);
                h.a = 0x98;
                if !h.zero {
                    pc = 0x48FB;
                    continue;
                }
                pc = 0x48EE;
            }
            0x48EE => {
                h.a = h.l;
                h.add(0xA8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x01);
                h.add(0xA7);
                pc = 0x48FB;
            }
            0x48FB => {
                h.wr(0xC180, h.a);
                h.a = 0xF0;
                h.wr(0xC181, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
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
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_de(h.de().wrapping_add(1));
                return;
            }
            0x4956 => {
                h.b = 0x08;
                pc = 0x4958;
            }
            0x4958 => {
                h.a = 0xFF;
                dispatch_home("vram_store_inc", h);
                let v = h.a;
                h.xor(v);
                dispatch_home("vram_store_inc", h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4958;
                    continue;
                }
                pc = 0x4964;
            }
            0x4964 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x10);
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

/// `$18:$4970`: reads `$C827`, `$C828`, `$C829`, `$C82A`, `$C8E0`, `$C8E2`, `$C8E3`; writes `$C180`, `$C181`, `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$223B`; calls `$18:$5074`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4970(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4970;
    loop {
        match pc {
            0x4970 => {
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x4976;
            }
            0x4976 => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0x9100);
                b18_5074(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCACC);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                h.set_hl(0x9140);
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

/// `$18:$49F8`: reads `$C8E0`, `$C8E2`, `$C8E3`; calls home routines `$00:$223B`; calls `$18:$4774`, `$18:$4F79`, `$18:$5434`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_49f8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x49F8;
    loop {
        match pc {
            0x49F8 => {
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x49FE;
            }
            0x49FE => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCB0C);
                dispatch_home("record_ptr", h);
                h.c = h.rd(h.hl());
                h.b = 0x00;
                h.set_hl(0x0161);
                b18_4f79(h);
                h.a = 0xDE;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                b18_5434(h);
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
                    pc = 0x4A46;
                    continue;
                }
                pc = 0x4A3F;
            }
            0x4A3F => {
                b18_4774(h);
                if !h.zero {
                    pc = 0x4A46;
                    continue;
                }
                pc = 0x4A44;
            }
            0x4A44 => {
                pc = 0x4A50;
                continue;
            }
            0x4A46 => {
                h.set_hl(0x0169);
                b18_4f79(h);
                h.a = 0xE3;
                h.wr(h.hl(), h.a);
                return;
            }
            0x4A50 => {
                h.set_hl(0x0169);
                b18_4f79(h);
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4A5A`: reads `$C825`, `$C846`, `$C8D8`, `$C8E0`, `$C8E2`, `$C8E3`; writes `$C8D2`, `$C8DF`, `$CAC0`; calls home routines `$00:$096D`, `$00:$1B2C`; calls `$18:$480D`, `$18:$4970`, `$18:$49F8`, `$18:$4D38`, `$18:$5006`, `$18:$5142`, `$18:$5162`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4a5a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4A5A;
    loop {
        match pc {
            0x4A5A => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4A5F;
            }
            0x4A5F => {
                h.set_de(0x4AEC);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if h.zero {
                    pc = 0x4A6C;
                    continue;
                }
                pc = 0x4A69;
            }
            0x4A69 => {
                h.set_de(0x4AF8);
                pc = 0x4A6C;
            }
            0x4A6C => {
                h.set_hl(0xC8E2);
                h.a = h.rd(0xC8D8);
                h.c = h.a;
                h.b = 0x04;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b18_5162(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E2);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4A8D;
                    continue;
                }
                pc = 0x4A84;
            }
            0x4A84 => {
                b18_4970(h);
                b18_49f8(h);
                b18_5006(h);
                pc = 0x4A8D;
            }
            0x4A8D => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xC8E3);
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x4AA0;
                    continue;
                }
                pc = 0x4A94;
            }
            0x4A94 => {
                b18_480d(h);
                b18_4970(h);
                b18_49f8(h);
                b18_5006(h);
                pc = 0x4AA0;
            }
            0x4AA0 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4ABD;
                    continue;
                }
                pc = 0x4AA7;
            }
            0x4AA7 => {
                h.set_hl(0x0251);
                dispatch_home("far_set_map", h);
                b18_5142(h);
                b18_4d38(h);
                b18_5006(h);
                h.a = 0x1D;
                h.wr(0xC8D2, h.a);
                pc = 0x4AEB;
                continue;
            }
            0x4ABD => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AEB;
                    continue;
                }
                pc = 0x4AC5;
            }
            0x4AC5 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DF, h.a);
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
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
                pc = 0x4AEB;
            }
            0x4AEB => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4B04`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4b04(h: &mut Home) {
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$18:$4B09`: reads `$C825`; calls `$18:$4B1C`, `$18:$5006`, `$18:$5142`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4b09(h: &mut Home) {
    let mut pc: u16 = 0x4B09;
    loop {
        match pc {
            0x4B09 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4B0E;
            }
            0x4B0E => {
                b18_5142(h);
                b18_4b1c(h);
                b18_5006(h);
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

/// `$18:$4B1C`: reads `$C8DF`, `$C8E0`; calls `$18:$47D4`, `$18:$4FD5`, `$18:$5244`, `$18:$5303`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4b1c(h: &mut Home) {
    let mut pc: u16 = 0x4B1C;
    loop {
        match pc {
            0x4B1C => {
                b18_47d4(h);
                h.set_de(0x54F9);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if h.zero {
                    pc = 0x4B2C;
                    continue;
                }
                pc = 0x4B29;
            }
            0x4B29 => {
                h.set_de(0x5523);
                pc = 0x4B2C;
            }
            0x4B2C => {
                b18_4fd5(h);
                b18_5244(h);
                h.set_de(0x4BB8);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if h.zero {
                    pc = 0x4B3F;
                    continue;
                }
                pc = 0x4B3C;
            }
            0x4B3C => {
                h.set_de(0x4BBE);
                pc = 0x4B3F;
            }
            0x4B3F => {
                h.a = h.rd(0xC8DF);
                b18_5303(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4B46`: reads `$C846`, `$C8DF`, `$C8E0`; writes `$C90D`, `$C90E`; calls home routines `$00:$1B2C`, `$00:$20EE`; calls `$18:$47D4`, `$18:$480D`, `$18:$4970`, `$18:$5006`, `$18:$5142`, `$18:$51EB`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4b46(h: &mut Home) {
    let mut pc: u16 = 0x4B46;
    loop {
        match pc {
            0x4B46 => {
                h.set_de(0x4BB8);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if h.zero {
                    pc = 0x4B53;
                    continue;
                }
                pc = 0x4B50;
            }
            0x4B50 => {
                h.set_de(0x4BBE);
                pc = 0x4B53;
            }
            0x4B53 => {
                h.set_hl(0xC8DF);
                h.b = 0x02;
                b18_51eb(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4B80;
                    continue;
                }
                pc = 0x4B62;
            }
            0x4B62 => {
                b18_5142(h);
                b18_4970(h);
                b18_480d(h);
                b18_47d4(h);
                b18_5006(h);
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
                pc = 0x4BB7;
                continue;
            }
            0x4B80 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4BB7;
                    continue;
                }
                pc = 0x4B88;
            }
            0x4B88 => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = h.rd(0xC8DF);
                h.cp(0x81);
                if h.zero {
                    pc = 0x4BA2;
                    continue;
                }
                pc = 0x4B94;
            }
            0x4B94 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC90D, h.a);
                h.wr(0xC90E, h.a);
                h.set_hl(0xC8D2);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4BB7;
                continue;
            }
            0x4BA2 => {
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
                h.set_hl(0xA1C7);
                dispatch_home("sram_read", h);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4BB7;
                    continue;
                }
                pc = 0x4BB7;
            }
            0x4BB7 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4BE3`: reads `$C906`; writes `$C8EB`, `$C906`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4be3(h: &mut Home) {
    let mut pc: u16 = 0x4BE3;
    loop {
        match pc {
            0x4BE3 => {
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
                pc = 0x4BF4;
            }
            0x4BF4 => {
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

/// `$18:$4BF9`: reads `$C8E0`; writes `$C822`, `$C823`, `$C8D2`; calls home routines `$00:$0609`, `$00:$096D`, `$00:$1577`; calls `$18:$480D`, `$18:$4970`, `$18:$503B`, `$18:$5142`; hands off to `$0609`, `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4bf9(h: &mut Home) {
    let mut pc: u16 = 0x4BF9;
    loop {
        match pc {
            0x4BF9 => {
                h.set_de(0x3F03);
                h.set_hl(0x8800);
                h.call_out(0x1577);
                h.set_de(0x2E00);
                h.set_hl(0x8D00);
                h.call_out(0x1577);
                h.set_de(0x2F00);
                h.set_hl(0x8000);
                h.call_out(0x1577);
                h.a = 0x02;
                h.wr(0xC822, h.a);
                h.a = 0x4A;
                h.wr(0xC823, h.a);
                h.set_hl(0x96C0);
                h.set_de(0x1001);
                b18_503b(h);
                h.set_hl(0x024D);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if h.zero {
                    pc = 0x4C34;
                    continue;
                }
                pc = 0x4C31;
            }
            0x4C31 => {
                h.set_hl(0x0253);
                pc = 0x4C34;
            }
            0x4C34 => {
                dispatch_home("far_set_map", h);
                h.call_out(0x0609);
                b18_5142(h);
                b18_4970(h);
                b18_480d(h);
                h.a = 0x14;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4C49`: reads `$C8E0`, `$C8E2`, `$C8E3`, `$D703`; calls home routines `$00:$096D`, `$00:$0C80`, `$00:$2197`, `$00:$223B`, `$00:$2670`; calls `$18:$4604`, `$18:$4617`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4c49(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4C49;
    loop {
        match pc {
            0x4C49 => {
                h.a = h.rd(0xC8E3);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.b = h.a;
                h.a = h.rd(0xC8E2);
                h.and(0x7F);
                h.add(h.b);
                h.set_hl(0xC0D8);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4C76;
                    continue;
                }
                pc = 0x4C65;
            }
            0x4C65 => {
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(0xCAC2);
                dispatch_home("record_ptr", h);
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC190);
                h.call_out(0x0C80);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x4C76;
            }
            0x4C76 => {
                st.push(h.hl());
                h.set_hl(0xCA8D);
                h.set_de(0xA1C7);
                h.set_bc(0x0007);
                b18_4604(h);
                h.set_hl(0xCA94);
                h.set_de(0xA1CE);
                h.set_bc(0x0020);
                b18_4604(h);
                h.set_hl(0xCA94);
                h.a = h.rd(0xD703);
                dispatch_home("bit_set_a", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(h.hl());
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0xD5D0);
                h.set_de(0xD6FA);
                h.b = 0x95;
                pc = 0x4CB0;
            }
            0x4CB0 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4CB0;
                    continue;
                }
                pc = 0x4CB6;
            }
            0x4CB6 => {
                h.set_hl(0x0105);
                h.call_out(0x0010);
                h.set_hl(0xCA94);
                h.set_de(0xA1CE);
                h.set_bc(0x0020);
                b18_4617(h);
                dispatch_home("save_extra", h);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4CD8;
                    continue;
                }
                pc = 0x4CD2;
            }
            0x4CD2 => {
                h.set_hl(0x0254);
                dispatch_home("far_set_map", h);
                pc = 0x4CD8;
            }
            0x4CD8 => {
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

/// `$18:$4CDD`: reads `$C825`; writes `$C863`, `$C864`, `$C865`, `$C866`, `$C86C`, `$C86D`, `$C86E`, `$C873`; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4cdd(h: &mut Home) {
    let mut pc: u16 = 0x4CDD;
    loop {
        match pc {
            0x4CDD => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4CE2;
            }
            0x4CE2 => {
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

/// `$18:$4D1A`: calls home routines `$00:$096D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4d1a(h: &mut Home) {
    h.set_hl(0x0251);
    dispatch_home("far_set_map", h);
    h.set_hl(0xC8D2);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$18:$4D25`: reads `$C825`; calls `$18:$4D38`, `$18:$5006`, `$18:$5142`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4d25(h: &mut Home) {
    let mut pc: u16 = 0x4D25;
    loop {
        match pc {
            0x4D25 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4D2A;
            }
            0x4D2A => {
                b18_5142(h);
                b18_4d38(h);
                b18_5006(h);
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

/// `$18:$4D38`: reads `$C8E0`; calls `$18:$463D`, `$18:$4FD5`, `$18:$5244`, `$18:$5303`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4d38(h: &mut Home) {
    b18_463d(h);
    h.set_de(0x5552);
    b18_4fd5(h);
    b18_5244(h);
    h.set_de(0x4D90);
    h.a = h.rd(0xC8E0);
    b18_5303(h);
}

/// `$18:$4D4E`: reads `$C846`; writes `$C8D2`, `$C8E2`, `$C8E3`; calls home routines `$00:$096D`, `$00:$1B2C`; calls `$18:$463D`, `$18:$5006`, `$18:$5142`, `$18:$51EB`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4d4e(h: &mut Home) {
    let mut pc: u16 = 0x4D4E;
    loop {
        match pc {
            0x4D4E => {
                h.set_de(0x4D90);
                h.set_hl(0xC8E0);
                h.b = 0x02;
                b18_51eb(h);
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4D76;
                    continue;
                }
                pc = 0x4D60;
            }
            0x4D60 => {
                h.set_hl(0x024F);
                dispatch_home("far_set_map", h);
                b18_5142(h);
                b18_463d(h);
                b18_5006(h);
                h.a = 0x0E;
                h.wr(0xC8D2, h.a);
                pc = 0x4D8F;
                continue;
            }
            0x4D76 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4D8F;
                    continue;
                }
                pc = 0x4D7E;
            }
            0x4D7E => {
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.a = 0x11;
                h.wr(0xC8D2, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E2, h.a);
                h.wr(0xC8E3, h.a);
                pc = 0x4D8F;
            }
            0x4D8F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4D96`: reads `$C825`; writes `$C8D2`; calls home routines `$00:$096D`; calls `$18:$4D38`, `$18:$5006`, `$18:$5142`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4d96(h: &mut Home) {
    let mut pc: u16 = 0x4D96;
    loop {
        match pc {
            0x4D96 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4D9B;
            }
            0x4D9B => {
                h.set_hl(0x0251);
                dispatch_home("far_set_map", h);
                b18_5142(h);
                b18_4d38(h);
                b18_5006(h);
                h.a = 0x1D;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4DB0`: reads `$C825`, `$C8E0`; writes `$C8D2`; calls home routines `$00:$096D`; calls `$18:$47D4`, `$18:$480D`, `$18:$4970`, `$18:$5006`, `$18:$5142`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4db0(h: &mut Home) {
    let mut pc: u16 = 0x4DB0;
    loop {
        match pc {
            0x4DB0 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4DB5;
            }
            0x4DB5 => {
                b18_5142(h);
                b18_4970(h);
                b18_480d(h);
                b18_47d4(h);
                b18_5006(h);
                h.set_hl(0x024D);
                h.a = h.rd(0xC8E0);
                h.and(0x01);
                if h.zero {
                    pc = 0x4DD1;
                    continue;
                }
                pc = 0x4DCE;
            }
            0x4DCE => {
                h.set_hl(0x0253);
                pc = 0x4DD1;
            }
            0x4DD1 => {
                dispatch_home("far_set_map", h);
                h.a = 0x13;
                h.wr(0xC8D2, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4DDA`: reads `$C8D2`, `$C8DA`; calls home routines `$00:$223B`; calls `$18:$42D1`, `$18:$4DFC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4dda(h: &mut Home) {
    let mut pc: u16 = 0x4DDA;
    loop {
        match pc {
            0x4DDA => {
                b18_42d1(h);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4DE0;
            }
            0x4DE0 => {
                h.set_hl(0xCAC1);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4DE9;
            }
            0x4DE9 => {
                h.a = h.rd(0xC8D2);
                h.cp(0x0C);
                if h.carry {
                    return;
                }
                pc = 0x4DEF;
            }
            0x4DEF => {
                h.cp(0x17);
                if h.zero {
                    return;
                }
                pc = 0x4DF2;
            }
            0x4DF2 => {
                h.cp(0x18);
                if h.zero {
                    return;
                }
                pc = 0x4DF5;
            }
            0x4DF5 => {
                h.a = h.rd(0xC8DA);
                b18_4dfc(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4DFC`: reads `$C8A4`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4dfc(h: &mut Home) {
    let mut pc: u16 = 0x4DFC;
    loop {
        match pc {
            0x4DFC => {
                h.c = 0x20;
                pc = 0x4E02;
                continue;
            }
            0x4E02 => {
                h.cp(0xE0);
                if !h.carry {
                    return;
                }
                pc = 0x4E05;
            }
            0x4E05 => {
                h.set_hl(0xFFC3);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x58;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x02;
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x4E20;
                    continue;
                }
                pc = 0x4E1E;
            }
            0x4E1E => {
                h.b = 0x03;
                pc = 0x4E20;
            }
            0x4E20 => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0402);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4E00`: reads `$C8A4`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4e00(h: &mut Home) {
    let mut pc: u16 = 0x4E00;
    loop {
        match pc {
            0x4E00 => {
                h.c = 0x00;
                h.cp(0xE0);
                if !h.carry {
                    return;
                }
                pc = 0x4E05;
            }
            0x4E05 => {
                h.set_hl(0xFFC3);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x58;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x02;
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x4E20;
                    continue;
                }
                pc = 0x4E1E;
            }
            0x4E1E => {
                h.b = 0x03;
                pc = 0x4E20;
            }
            0x4E20 => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0402);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4E2C`: reads `$C8A4`; calls home routines `$00:$223B`; calls `$18:$42D1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4e2c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4E2C;
    loop {
        match pc {
            0x4E2C => {
                h.c = 0x20;
                pc = 0x4E32;
                continue;
            }
            0x4E32 => {
                h.cp(0xE0);
                if !h.carry {
                    return;
                }
                pc = 0x4E35;
            }
            0x4E35 => {
                h.set_hl(0xFFC3);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x58;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b18_42d1(h);
                h.set_hl(0xCB24);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4E7F;
                    continue;
                }
                pc = 0x4E55;
            }
            0x4E55 => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b18_42d1(h);
                h.set_hl(0xCACA);
                dispatch_home("record_ptr", h);
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.add(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = 0x02;
                h.a = h.rd(0xC8A4);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x4E73;
                    continue;
                }
                pc = 0x4E71;
            }
            0x4E71 => {
                h.b = 0x03;
                pc = 0x4E73;
            }
            0x4E73 => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x20;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0402);
                h.call_out(0x0010);
                return;
            }
            0x4E7F => {
                h.a = 0x55;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x20;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0500);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4E8F`: reads `$DB55`; calls `$18:$4ED1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4e8f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4E8F;
    loop {
        match pc {
            0x4E8F => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_de(0x4F46);
                h.a = h.rd(0xDB55);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4E9C;
                    continue;
                }
                pc = 0x4E99;
            }
            0x4E99 => {
                h.set_de(0x4F4E);
                pc = 0x4E9C;
            }
            0x4E9C => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                h.add(v);
                h.set_hl(0x0042);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4EB3;
            }
            0x4EB3 => {
                h.add(0x80);
                b18_4ed1(h);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                b18_4ed1(h);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.l;
                h.add(0x1F);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                b18_4ed1(h);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                b18_4ed1(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4ED1`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4ed1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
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
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    st.push(h.hl());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.a = h.l;
    h.add(0x00);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x98);
    h.h = h.a;
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    dispatch_home("vram_store", h);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$18:$4EEE` (also entered at `$18:$4F0E`): reads `$DB55`; calls `$18:$4F0E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4eee(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4EEE;
    loop {
        match pc {
            0x4EEE => {
                h.a = 0x00;
                b18_4f0e(h);
                h.a = 0x01;
                b18_4f0e(h);
                h.a = 0x02;
                b18_4f0e(h);
                h.a = 0x04;
                b18_4f0e(h);
                h.a = 0x05;
                b18_4f0e(h);
                h.a = 0x06;
                b18_4f0e(h);
                h.a = 0x07;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_de(0x4F46);
                h.a = h.rd(0xDB55);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4F1B;
                    continue;
                }
                pc = 0x4F18;
            }
            0x4F18 => {
                h.set_de(0x4F4E);
                pc = 0x4F1B;
            }
            0x4F1B => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                h.add(v);
                h.set_hl(0xC542);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4F32;
            }
            0x4F32 => {
                h.add(0x80);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.l;
                h.add(0x1F);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4F0E`: reads `$DB55`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4f0e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4F0E;
    loop {
        match pc {
            0x4F0E => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_de(0x4F46);
                h.a = h.rd(0xDB55);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4F1B;
                    continue;
                }
                pc = 0x4F18;
            }
            0x4F18 => {
                h.set_de(0x4F4E);
                pc = 0x4F1B;
            }
            0x4F1B => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                h.add(v);
                h.set_hl(0xC542);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4F32;
            }
            0x4F32 => {
                h.add(0x80);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.l;
                h.add(0x1F);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4F56`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4f56(h: &mut Home) {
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

/// `$18:$4F65`: reads `$C8D6`, `$C8D7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4f65(h: &mut Home) {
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

/// `$18:$4F79`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4f79(h: &mut Home) {
    h.a = h.l;
    h.add(0x00);
    h.l = h.a;
    h.a = h.h;
    h.adc(0xC5);
    h.h = h.a;
}

/// `$18:$4F82`: calls `$18:$4F56`, `$18:$4F65`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4f82(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4F82;
    loop {
        match pc {
            0x4F82 => {
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                b18_4f65(h);
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x4F97;
                    continue;
                }
                pc = 0x4F90;
            }
            0x4F90 => {
                h.b = h.a;
                pc = 0x4F91;
            }
            0x4F91 => {
                b18_4f56(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4F91;
                    continue;
                }
                pc = 0x4F97;
            }
            0x4F97 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$4FD5`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$18:$4F79`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_4fd5(h: &mut Home) {
    let mut pc: u16 = 0x4FD5;
    loop {
        match pc {
            0x4FD5 => {
                h.a = h.rd(h.de());
                h.l = h.a;
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.h = h.a;
                h.set_de(h.de().wrapping_add(1));
                b18_4f79(h);
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                pc = 0x4FE4;
            }
            0x4FE4 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x4FE9;
            }
            0x4FE9 => {
                h.cp(0xD8);
                if !h.zero {
                    pc = 0x5003;
                    continue;
                }
                pc = 0x4FED;
            }
            0x4FED => {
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
                pc = 0x4FE4;
                continue;
            }
            0x5003 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4FE4;
                continue;
            }
            _ => return,
        }
    }
}

/// `$18:$5006`: reads `$C8D6`, `$C8D7`; calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5006(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5006;
    loop {
        match pc {
            0x5006 => {
                h.a = h.rd(0xC8D6);
                h.l = h.a;
                h.a = h.rd(0xC8D7);
                h.h = h.a;
                h.set_de(0xC500);
                h.c = 0x12;
                pc = 0x5013;
            }
            0x5013 => {
                h.b = 0x20;
                st.push(h.hl());
                pc = 0x5016;
            }
            0x5016 => {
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
                    pc = 0x5016;
                    continue;
                }
                pc = 0x502A;
            }
            0x502A => {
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
                    pc = 0x5013;
                    continue;
                }
                pc = 0x503A;
            }
            0x503A => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$503B`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_503b(h: &mut Home) {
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

/// `$18:$5074`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C822`, `$C823`, `$C827`, `$C828`, `$C829`, `$C82A`; calls home routines `$00:$0C80`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5074(h: &mut Home) {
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

/// `$18:$5142`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5142(h: &mut Home) {
    let mut pc: u16 = 0x5142;
    loop {
        match pc {
            0x5142 => {
                h.set_hl(0xC500);
                h.set_bc(0x0240);
                pc = 0x5148;
            }
            0x5148 => {
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x5148;
                    continue;
                }
                pc = 0x5150;
            }
            0x5150 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$5162` (also entered at `$18:$51EB`): reads `$C825`, `$C846`, `$C847`, `$C8E1`; writes `$C8D9`, `$C8E1`; calls home routines `$00:$1DFB`; calls `$18:$5249`, `$18:$52A8`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5162(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5162;
    loop {
        match pc {
            0x5162 => {
                h.a = h.c;
                h.wr(0xC8E1, h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x51C9;
                    continue;
                }
                pc = 0x516F;
            }
            0x516F => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x518F;
                    continue;
                }
                pc = 0x5176;
            }
            0x5176 => {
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
                    pc = 0x51AD;
                    continue;
                }
                pc = 0x518B;
            }
            0x518B => {
                h.a = h.c;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x51AD;
                continue;
            }
            0x518F => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x51C9;
                    continue;
                }
                pc = 0x5196;
            }
            0x5196 => {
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
                    pc = 0x51AD;
                    continue;
                }
                pc = 0x51AB;
            }
            0x51AB => {
                h.a = 0x00;
                pc = 0x51AD;
            }
            0x51AD => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                h.cp(h.c);
                if !h.zero {
                    pc = 0x520C;
                    continue;
                }
                pc = 0x51B2;
            }
            0x51B2 => {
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
                    pc = 0x520C;
                    continue;
                }
                pc = 0x51C2;
            }
            0x51C2 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.carry {
                    pc = 0x520C;
                    continue;
                }
                pc = 0x51C6;
            }
            0x51C6 => {
                h.wr(h.hl(), h.a);
                pc = 0x520C;
                continue;
            }
            0x51C9 => {
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                b18_52a8(h);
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
                    pc = 0x51EB;
                    continue;
                }
                pc = 0x51E6;
            }
            0x51E6 => {
                h.a = h.rd(0xC8E1);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.b = h.a;
                pc = 0x51EB;
            }
            0x51EB => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x51FD;
                    continue;
                }
                pc = 0x51F4;
            }
            0x51F4 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x520B;
                    continue;
                }
                pc = 0x51F9;
            }
            0x51F9 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x520B;
                continue;
            }
            0x51FD => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5214;
                    continue;
                }
                pc = 0x5204;
            }
            0x5204 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x520B;
                    continue;
                }
                pc = 0x5209;
            }
            0x5209 => {
                h.a = 0x00;
                pc = 0x520B;
            }
            0x520B => {
                h.wr(h.hl(), h.a);
                pc = 0x520C;
            }
            0x520C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8D9, h.a);
                st.push(h.hl());
                st.push(h.de());
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                pc = 0x5214;
            }
            0x5214 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x521D;
                    continue;
                }
                pc = 0x521B;
            }
            0x521B => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x521D;
            }
            0x521D => {
                h.a = h.rd(h.hl());
                b18_5249(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$51EB`: reads `$C846`, `$C847`; writes `$C8D9`; calls `$18:$5249`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_51eb(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x51EB;
    loop {
        match pc {
            0x51EB => {
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 6);
                if h.zero {
                    pc = 0x51FD;
                    continue;
                }
                pc = 0x51F4;
            }
            0x51F4 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x520B;
                    continue;
                }
                pc = 0x51F9;
            }
            0x51F9 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                h.a = h.b;
                pc = 0x520B;
                continue;
            }
            0x51FD => {
                h.a = h.rd(0xC847);
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x5214;
                    continue;
                }
                pc = 0x5204;
            }
            0x5204 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.cp(h.b);
                if h.carry {
                    pc = 0x520B;
                    continue;
                }
                pc = 0x5209;
            }
            0x5209 => {
                h.a = 0x00;
                pc = 0x520B;
            }
            0x520B => {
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
                pc = 0x5214;
            }
            0x5214 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x521D;
                    continue;
                }
                pc = 0x521B;
            }
            0x521B => {
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                pc = 0x521D;
            }
            0x521D => {
                h.a = h.rd(h.hl());
                b18_5249(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$5244`: writes `$C8D9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5244(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC8D9, h.a);
}

/// `$18:$5249`: reads `$C8D9`, `$FFD5`, `$FFD6`; writes `$C8D9`, `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$18:$4F82`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5249(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5249;
    loop {
        match pc {
            0x5249 => {
                h.c = h.a;
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x525E;
                    continue;
                }
                pc = 0x524E;
            }
            0x524E => {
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
                pc = 0x525E;
            }
            0x525E => {
                h.c = h.a;
                h.b = 0x00;
                pc = 0x5261;
            }
            0x5261 => {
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
                pc = 0x526B;
            }
            0x526B => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b18_4f82(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.c;
                h.and(0x7F);
                h.cp(h.b);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x5291;
                    continue;
                }
                pc = 0x5280;
            }
            0x5280 => {
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5291;
                    continue;
                }
                pc = 0x5286;
            }
            0x5286 => {
                h.a = h.rd(0xC8D9);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x5291;
                    continue;
                }
                pc = 0x528F;
            }
            0x528F => {
                h.a = 0xE8;
                pc = 0x5291;
            }
            0x5291 => {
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
                pc = 0x5261;
                continue;
            }
            _ => return,
        }
    }
}

/// `$18:$52A8`: reads `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1AAD`; calls `$18:$4F82`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_52a8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x52A8;
    loop {
        match pc {
            0x52A8 => {
                h.a = h.b;
                h.cp(h.c);
                if !h.carry {
                    return;
                }
                pc = 0x52AB;
            }
            0x52AB => {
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
                pc = 0x52B9;
            }
            0x52B9 => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                st.push(h.de());
                st.push(h.bc());
                b18_4f82(h);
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

/// `$18:$52E1` (also entered at `$18:$5303`): reads `$C8D9`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$18:$4F82`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_52e1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x52E1;
    loop {
        match pc {
            0x52E1 => {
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
                    pc = 0x52FA;
                    continue;
                }
                pc = 0x52F8;
            }
            0x52F8 => {
                h.a = 0xE7;
                pc = 0x52FA;
            }
            0x52FA => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.carry {
                    pc = 0x5302;
                    continue;
                }
                pc = 0x52FE;
            }
            0x52FE => {
                h.a = h.rd(h.bc());
                h.add(0xF1);
                h.wr(h.hl(), h.a);
                pc = 0x5302;
            }
            0x5302 => {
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
                b18_4f82(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x532E;
                    continue;
                }
                pc = 0x5323;
            }
            0x5323 => {
                h.a = h.rd(0xC8D9);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x532E;
                    continue;
                }
                pc = 0x532C;
            }
            0x532C => {
                h.a = 0xE8;
                pc = 0x532E;
            }
            0x532E => {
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

/// `$18:$5303`: reads `$C8D9`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls `$18:$4F82`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5303(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5303;
    loop {
        match pc {
            0x5303 => {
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
                b18_4f82(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0xE9;
                let v = h.c;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x532E;
                    continue;
                }
                pc = 0x5323;
            }
            0x5323 => {
                h.a = h.rd(0xC8D9);
                let v = h.a;
                h.bit(v, 4);
                h.a = 0xE0;
                if !h.zero {
                    pc = 0x532E;
                    continue;
                }
                pc = 0x532C;
            }
            0x532C => {
                h.a = 0xE8;
                pc = 0x532E;
            }
            0x532E => {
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

/// `$18:$5340` (also entered at `$18:$5378`): reads `$CA8D`; calls home routines `$00:$14CF`, `$00:$224A`; calls `$18:$5378`; hands off to `$14CF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5340(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5340;
    loop {
        match pc {
            0x5340 => {
                h.a = h.rd(0xCA8D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5345;
            }
            0x5345 => {
                h.a = 0x00;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x9000);
                b18_5378(h);
                h.a = h.rd(0xCA8D);
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x5359;
            }
            0x5359 => {
                h.a = 0x01;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x9240);
                b18_5378(h);
                h.a = h.rd(0xCA8D);
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x536D;
            }
            0x536D => {
                h.a = 0x02;
                h.set_hl(0xCACA);
                dispatch_home("record_byte", h);
                h.set_hl(0x9480);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x537B;
            }
            0x537B => {
                st.push(h.hl());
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
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x14CF);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$5378`: calls home routines `$00:$14CF`; hands off to `$14CF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5378(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5378;
    loop {
        match pc {
            0x5378 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x537B;
            }
            0x537B => {
                st.push(h.hl());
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
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x14CF);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$5390`: reads `$CA8D`; calls `$18:$53F8`, `$18:$5410`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5390(h: &mut Home) {
    let mut pc: u16 = 0x5390;
    loop {
        match pc {
            0x5390 => {
                h.a = h.rd(0xCA8D);
                h.cp(0x03);
                if h.zero {
                    pc = 0x53CB;
                    continue;
                }
                pc = 0x5397;
            }
            0x5397 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x53AC;
                    continue;
                }
                pc = 0x539B;
            }
            0x539B => {
                h.a = 0x00;
                h.set_hl(0x00C7);
                b18_53f8(h);
                h.a = 0x00;
                h.set_hl(0x00C7);
                b18_5410(h);
                return;
            }
            0x53AC => {
                h.a = 0x00;
                h.set_hl(0x00C4);
                b18_53f8(h);
                h.set_hl(0x00CA);
                b18_53f8(h);
                h.a = 0x00;
                h.set_hl(0x00C4);
                b18_5410(h);
                h.a = 0x01;
                h.set_hl(0x00CA);
                b18_5410(h);
                return;
            }
            0x53CB => {
                h.a = 0x00;
                h.set_hl(0x00C1);
                b18_53f8(h);
                h.set_hl(0x00C7);
                b18_53f8(h);
                h.set_hl(0x00CD);
                b18_53f8(h);
                h.a = 0x00;
                h.set_hl(0x00C1);
                b18_5410(h);
                h.a = 0x01;
                h.set_hl(0x00C7);
                b18_5410(h);
                h.a = 0x02;
                h.set_hl(0x00CD);
                b18_5410(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$53F8`: calls `$18:$4F79`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_53f8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x53F8;
    loop {
        match pc {
            0x53F8 => {
                h.c = 0x06;
                pc = 0x53FA;
            }
            0x53FA => {
                st.push(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b18_4f79(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.b = 0x06;
                pc = 0x5402;
            }
            0x5402 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5402;
                    continue;
                }
                pc = 0x5407;
            }
            0x5407 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_de(0x0020);
                let v = h.de();
                h.add_hl(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x53FA;
                    continue;
                }
                pc = 0x540F;
            }
            0x540F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$5410`: writes `$C81E`, `$C81F`, `$C820`, `$C821`; calls home routines `$00:$2229`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5410(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.a = h.l;
    h.wr(0xC820, h.a);
    h.a = h.h;
    h.wr(0xC821, h.a);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.set_hl(0xCACA);
    dispatch_home("monster_record", h);
    h.a = h.rd(h.hl());
    h.wr(0xC81E, h.a);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    h.add(0x04);
    h.wr(0xC81F, h.a);
    h.set_hl(0x1706);
    h.call_out(0x0010);
    h.set_hl(0x1708);
    h.call_out(0x0010);
}

/// `$18:$5434`: calls `$18:$5450`, `$18:$5465`, `$18:$546B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5434(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5434;
    loop {
        match pc {
            0x5434 => {
                h.set_de(0x000A);
                st.push(h.bc());
                b18_5450(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x544B;
                    continue;
                }
                pc = 0x543F;
            }
            0x543F => {
                h.set_de(0x000A);
                b18_5450(h);
                b18_5465(h);
                b18_546b(h);
                pc = 0x544B;
            }
            0x544B => {
                h.a = h.c;
                b18_5465(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$18:$5450`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5450(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5450;
    loop {
        match pc {
            0x5450 => {
                st.push(h.hl());
                h.h = 0xFF;
                pc = 0x5453;
            }
            0x5453 => {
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
                    pc = 0x5453;
                    continue;
                }
                pc = 0x545C;
            }
            0x545C => {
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

/// `$18:$5465`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_5465(h: &mut Home) {
    h.add(0xF0);
    dispatch_home("vram_store", h);
}

/// `$18:$546B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_546b(h: &mut Home) {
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

/// `$18:$567F`: calls home routines `$00:$05B6`; hands off to `$05B6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b18_567f(h: &mut Home) {
    h.set_de(0x561D);
    h.call_out(0x05B6);
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b18_400b" => b18_400b(h),
        "b18_42d1" => b18_42d1(h),
        "b18_42de" => b18_42de(h),
        "b18_4325" => b18_4325(h),
        "b18_434f" => b18_434f(h),
        "b18_4369" => b18_4369(h),
        "b18_4379" => b18_4379(h),
        "b18_4395" => b18_4395(h),
        "b18_43b1" => b18_43b1(h),
        "b18_43cd" => b18_43cd(h),
        "b18_4405" => b18_4405(h),
        "b18_4455" => b18_4455(h),
        "b18_4468" => b18_4468(h),
        "b18_44ad" => b18_44ad(h),
        "b18_44e1" => b18_44e1(h),
        "b18_4515" => b18_4515(h),
        "b18_458b" => b18_458b(h),
        "b18_4604" => b18_4604(h),
        "b18_4617" => b18_4617(h),
        "b18_462a" => b18_462a(h),
        "b18_463d" => b18_463d(h),
        "b18_4659" => b18_4659(h),
        "b18_4696" => b18_4696(h),
        "b18_46a1" => b18_46a1(h),
        "b18_46ac" => b18_46ac(h),
        "b18_46d6" => b18_46d6(h),
        "b18_471e" => b18_471e(h),
        "b18_4774" => b18_4774(h),
        "b18_47bb" => b18_47bb(h),
        "b18_47d4" => b18_47d4(h),
        "b18_480d" => b18_480d(h),
        "b18_482e" => b18_482e(h),
        "b18_487c" => b18_487c(h),
        "b18_48c0" => b18_48c0(h),
        "b18_48da" => b18_48da(h),
        "b18_4970" => b18_4970(h),
        "b18_49f8" => b18_49f8(h),
        "b18_4a5a" => b18_4a5a(h),
        "b18_4b04" => b18_4b04(h),
        "b18_4b09" => b18_4b09(h),
        "b18_4b1c" => b18_4b1c(h),
        "b18_4b46" => b18_4b46(h),
        "b18_4be3" => b18_4be3(h),
        "b18_4bf9" => b18_4bf9(h),
        "b18_4c49" => b18_4c49(h),
        "b18_4cdd" => b18_4cdd(h),
        "b18_4d1a" => b18_4d1a(h),
        "b18_4d25" => b18_4d25(h),
        "b18_4d38" => b18_4d38(h),
        "b18_4d4e" => b18_4d4e(h),
        "b18_4d96" => b18_4d96(h),
        "b18_4db0" => b18_4db0(h),
        "b18_4dda" => b18_4dda(h),
        "b18_4dfc" => b18_4dfc(h),
        "b18_4e00" => b18_4e00(h),
        "b18_4e2c" => b18_4e2c(h),
        "b18_4e8f" => b18_4e8f(h),
        "b18_4ed1" => b18_4ed1(h),
        "b18_4eee" => b18_4eee(h),
        "b18_4f0e" => b18_4f0e(h),
        "b18_4f56" => b18_4f56(h),
        "b18_4f65" => b18_4f65(h),
        "b18_4f79" => b18_4f79(h),
        "b18_4f82" => b18_4f82(h),
        "b18_4fd5" => b18_4fd5(h),
        "b18_5006" => b18_5006(h),
        "b18_503b" => b18_503b(h),
        "b18_5074" => b18_5074(h),
        "b18_5142" => b18_5142(h),
        "b18_5162" => b18_5162(h),
        "b18_51eb" => b18_51eb(h),
        "b18_5244" => b18_5244(h),
        "b18_5249" => b18_5249(h),
        "b18_52a8" => b18_52a8(h),
        "b18_52e1" => b18_52e1(h),
        "b18_5303" => b18_5303(h),
        "b18_5340" => b18_5340(h),
        "b18_5378" => b18_5378(h),
        "b18_5390" => b18_5390(h),
        "b18_53f8" => b18_53f8(h),
        "b18_5410" => b18_5410(h),
        "b18_5434" => b18_5434(h),
        "b18_5450" => b18_5450(h),
        "b18_5465" => b18_5465(h),
        "b18_546b" => b18_546b(h),
        "b18_567f" => b18_567f(h),
        _ => return false,
    }
    true
}
