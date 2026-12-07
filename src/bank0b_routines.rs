//! Bank `$0B` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank0b.py` runs each routine against the ROM bytes.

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

/// `$0B:$4088`: reads `$C968`, `$C969`; writes `$C8A6`, `$C8A7`, `$FF9D`, `$FF9E`, `$FF9F`, `$FFA0`; calls home routines `$00:$1577`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_4088(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4088;
    loop {
        match pc {
            0x4088 => {
                h.set_de(0x26DD);
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4094;
                    continue;
                }
                pc = 0x4091;
            }
            0x4091 => {
                h.set_de(0x2A5D);
                pc = 0x4094;
            }
            0x4094 => {
                h.a = h.rd(0xC968);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.de();
                h.add_hl(v);
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                st.push(h.hl());
                h.set_hl(0x9000);
                h.call_out(0x1577);
                h.a = h.rd(0xC968);
                h.a = 0x08;
                if !h.zero {
                    pc = 0x40C0;
                    continue;
                }
                pc = 0x40B0;
            }
            0x40B0 => {
                h.set_de(0x291D);
                h.set_hl(0x8800);
                h.call_out(0x1577);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8A6, h.a);
                h.wr(0xC8A7, h.a);
                pc = 0x40C0;
            }
            0x40C0 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF9D, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF9E, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF9F, h.a);
                h.a = h.rd(h.hl());
                h.wr(0xFFA0, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0B:$4239`: reads `$C925`, `$C968`, `$C969`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_4239(h: &mut Home) {
    let mut pc: u16 = 0x4239;
    loop {
        match pc {
            0x4239 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4244;
                    continue;
                }
                pc = 0x423F;
            }
            0x423F => {
                h.set_hl(0x1609);
                h.call_out(0x0010);
                return;
            }
            0x4244 => {
                h.set_hl(0x4B43);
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
                h.e = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.e);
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
                return;
            }
            _ => return,
        }
    }
}

/// `$0B:$4274`: reads `$C925`, `$C926`, `$C92B`, `$C968`, `$C969`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_4274(h: &mut Home) {
    let mut pc: u16 = 0x4274;
    loop {
        match pc {
            0x4274 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42AC;
                    continue;
                }
                pc = 0x427A;
            }
            0x427A => {
                h.set_hl(0x4B43);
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
                h.e = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.e);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                return;
            }
            0x42AC => {
                h.a = h.rd(0xC926);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x42B7;
                    continue;
                }
                pc = 0x42B3;
            }
            0x42B3 => {
                h.set_hl(0x4308);
                return;
            }
            0x42B7 => {
                h.set_hl(0x42C8);
                h.a = h.rd(0xC92B);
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
                return;
            }
            _ => return,
        }
    }
}

/// `$0B:$4309`: reads `$C925`, `$C962`, `$C963`, `$C969`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_4309(h: &mut Home) {
    let mut pc: u16 = 0x4309;
    loop {
        match pc {
            0x4309 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x430E;
            }
            0x430E => {
                h.set_hl(0xC960);
                h.a = h.rd(0xC925);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    return;
                }
                pc = 0x4316;
            }
            0x4316 => {
                h.a = h.rd(0xC962);
                h.l = h.a;
                h.a = h.rd(0xC963);
                h.h = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = 0x3C;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.a = h.l;
                h.add(0x1F);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = 0x3E;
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

/// `$0B:$4332`: writes `$FFD5`, `$FFD6`; calls `$0B:$433F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_4332(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xFFD6, h.a);
    h.set_hl(0xD7D2);
    b0b_433f(h);
    h.wr(0xFFD5, h.a);
}

/// `$0B:$433F`: reads `$FF8E`, `$FFD6`; writes `$FFD6`; calls `$0B:$4274`, `$0B:$43E5`, `$0B:$4452`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_433f(h: &mut Home) {
    let mut pc: u16 = 0x433F;
    loop {
        match pc {
            0x433F => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4366;
                    continue;
                }
                pc = 0x4344;
            }
            0x4344 => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4357;
                    continue;
                }
                pc = 0x4348;
            }
            0x4348 => {
                b0b_43e5(h);
                if !h.zero {
                    pc = 0x4357;
                    continue;
                }
                pc = 0x434D;
            }
            0x434D => {
                h.a = h.l;
                h.add(0x04);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                return;
            }
            0x4357 => {
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(0xFFD6);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xFFD6, h.a);
                pc = 0x433F;
                continue;
            }
            0x4366 => {
                h.a = 0xFF;
                h.wr(0xFFD6, h.a);
                b0b_4274(h);
                pc = 0x436D;
            }
            0x436D => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4371;
            }
            0x4371 => {
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x43A1;
                    continue;
                }
                pc = 0x4375;
            }
            0x4375 => {
                h.and(0xF0);
                h.cp(0x80);
                if !h.zero {
                    pc = 0x4397;
                    continue;
                }
                pc = 0x437B;
            }
            0x437B => {
                b0b_4452(h);
                if !h.zero {
                    pc = 0x4397;
                    continue;
                }
                pc = 0x4380;
            }
            0x4380 => {
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x0F);
                if h.zero {
                    pc = 0x438D;
                    continue;
                }
                pc = 0x4387;
            }
            0x4387 => {
                h.b = h.a;
                h.a = h.rd(0xFF8E);
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4397;
                    continue;
                }
                pc = 0x438D;
            }
            0x438D => {
                h.a = h.l;
                h.add(0x04);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                return;
            }
            0x4397 => {
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x436D;
                continue;
            }
            0x43A1 => {
                h.a = 0xFF;
                return;
            }
            _ => return,
        }
    }
}

/// `$0B:$43A4`: reads `$D8D7`, `$FF90`; writes `$FFD5`; calls `$0B:$43B8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_43a4(h: &mut Home) {
    let mut pc: u16 = 0x43A4;
    loop {
        match pc {
            0x43A4 => {
                h.a = 0xFF;
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x43AD;
            }
            0x43AD => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x43B2;
            }
            0x43B2 => {
                b0b_43b8(h);
                h.wr(0xFFD5, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$0B:$43B8`: calls `$0B:$4274`, `$0B:$4452`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_43b8(h: &mut Home) {
    let mut pc: u16 = 0x43B8;
    loop {
        match pc {
            0x43B8 => {
                b0b_4274(h);
                pc = 0x43BB;
            }
            0x43BB => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x43BF;
            }
            0x43BF => {
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x43E2;
                    continue;
                }
                pc = 0x43C3;
            }
            0x43C3 => {
                h.and(0xF0);
                h.cp(0x90);
                if !h.zero {
                    pc = 0x43D8;
                    continue;
                }
                pc = 0x43C9;
            }
            0x43C9 => {
                b0b_4452(h);
                if !h.zero {
                    pc = 0x43D8;
                    continue;
                }
                pc = 0x43CE;
            }
            0x43CE => {
                h.a = h.l;
                h.add(0x04);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                return;
            }
            0x43D8 => {
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x43BB;
                continue;
            }
            0x43E2 => {
                h.a = 0xFF;
                return;
            }
            _ => return,
        }
    }
}

/// `$0B:$43E5`: reads `$FFDB`, `$FFDC`, `$FFDD`, `$FFDE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_43e5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43E5;
    loop {
        match pc {
            0x43E5 => {
                st.push(h.hl());
                st.push(h.bc());
                st.push(h.de());
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x43F4;
            }
            0x43F4 => {
                h.a = h.l;
                h.add(0x13);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(0xFFDB);
                let v = h.rd(h.hl());
                h.sub(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.c = h.a;
                h.a = h.rd(0xFFDC);
                let v = h.rd(h.hl());
                h.sbc(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.a;
                if !h.zero {
                    pc = 0x440F;
                    continue;
                }
                pc = 0x4408;
            }
            0x4408 => {
                h.a = h.c;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x440D;
            }
            0x440D => {
                pc = 0x4422;
                continue;
            }
            0x440F => {
                h.a = h.c;
                h.a = !h.a;
                h.add(0x01);
                h.c = h.a;
                h.a = h.b;
                h.a = !h.a;
                h.adc(0x00);
                h.b = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x441D;
            }
            0x441D => {
                h.a = h.c;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x4422;
            }
            0x4422 => {
                h.a = h.rd(0xFFDD);
                let v = h.rd(h.hl());
                h.sub(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.c = h.a;
                h.a = h.rd(0xFFDE);
                let v = h.rd(h.hl());
                h.sbc(v);
                h.b = h.a;
                if !h.zero {
                    pc = 0x4434;
                    continue;
                }
                pc = 0x442D;
            }
            0x442D => {
                h.a = h.c;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x4432;
            }
            0x4432 => {
                pc = 0x4447;
                continue;
            }
            0x4434 => {
                h.a = h.c;
                h.a = !h.a;
                h.add(0x01);
                h.c = h.a;
                h.a = h.b;
                h.a = !h.a;
                h.adc(0x00);
                h.b = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x4442;
            }
            0x4442 => {
                h.a = h.c;
                h.cp(0x10);
                if !h.carry {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x4447;
            }
            0x4447 => {
                let v = h.a;
                h.xor(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            0x444C => {
                let v = h.a;
                h.xor(v);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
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

/// `$0B:$4452`: reads `$FFDB`, `$FFDC`, `$FFDD`, `$FFDE`; calls home routines `$00:$1DFB`; hands off to `$1DFB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_4452(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4452;
    loop {
        match pc {
            0x4447 => {
                let v = h.a;
                h.xor(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            0x444C => {
                let v = h.a;
                h.xor(v);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            0x4452 => {
                st.push(h.hl());
                st.push(h.bc());
                st.push(h.de());
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFDB);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.b = h.a;
                h.a = h.rd(0xFFDC);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0xF0);
                h.or(h.b);
                h.b = h.a;
                h.a = 0x0A;
                h.call_out(0x1DFB);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x446E;
            }
            0x446E => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFFDD);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.b = h.a;
                h.a = h.rd(0xFFDE);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0xF0);
                h.or(h.b);
                h.b = h.a;
                h.a = 0x08;
                h.call_out(0x1DFB);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x444C;
                    continue;
                }
                pc = 0x4486;
            }
            0x4486 => {
                pc = 0x4447;
                continue;
            }
            _ => return,
        }
    }
}

/// `$0B:$4488`: reads `$C850`, `$C88E`, `$C88F`, `$C8EB`, `$C925`, `$C968`, `$C969`, `$C96D` ...; writes `$C905`, `$C968`, `$C969`, `$C96C`, `$C96D`, `$C96E`, `$C96F`, `$C970` ...; calls home routines `$00:$1688`, `$00:$1B2C`, `$00:$2652`; hands off to `$1688`, `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_4488(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4488;
    loop {
        match pc {
            0x4488 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x448D;
            }
            0x448D => {
                h.a = h.rd(0xC88E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4492;
            }
            0x4492 => {
                h.a = h.rd(0xC88F);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4497;
            }
            0x4497 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x449D;
            }
            0x449D => {
                h.a = h.rd(0xFF90);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x44A2;
            }
            0x44A2 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x44A7;
            }
            0x44A7 => {
                h.set_hl(0x4B43);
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
                h.e = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.e);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.set_bc(0x2DE7);
                h.a = h.rd(0xC925);
                let v = h.a;
                h.add(v);
                h.add(h.c);
                h.c = h.a;
                h.a = 0x00;
                h.adc(h.b);
                h.b = h.a;
                h.a = h.rd(h.bc());
                h.e = h.a;
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.rd(h.bc());
                h.d = h.a;
                pc = 0x44EC;
            }
            0x44EC => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x44F0;
            }
            0x44F0 => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4504;
                    continue;
                }
                pc = 0x44F4;
            }
            0x44F4 => {
                h.cp(0x09);
                if h.zero {
                    pc = 0x4504;
                    continue;
                }
                pc = 0x44F8;
            }
            0x44F8 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4504;
                    continue;
                }
                pc = 0x44FE;
            }
            0x44FE => {
                h.cp(0x07);
                if h.zero {
                    pc = 0x4504;
                    continue;
                }
                pc = 0x4502;
            }
            0x4502 => {
                pc = 0x4513;
                continue;
            }
            0x4504 => {
                h.a = h.rd(0xFF97);
                h.sub(h.e);
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x4513;
                    continue;
                }
                pc = 0x450A;
            }
            0x450A => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF98);
                h.sub(h.d);
                let v = h.rd(h.hl());
                h.cp(v);
                h.set_hl(h.hl().wrapping_sub(1));
                if h.zero {
                    pc = 0x45A8;
                    continue;
                }
                pc = 0x4513;
            }
            0x4513 => {
                h.a = h.l;
                h.add(0x07);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x44EC;
                continue;
            }
            0x45A8 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xC96D, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xC96E, h.a);
                h.set_de(0x2DE7);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.and(0x0F);
                let v = h.a;
                h.add(v);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.rd(h.hl());
                h.add(v);
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.b = h.a;
                h.and(0xF0);
                h.c = h.a;
                h.a = h.b;
                h.and(0x0F);
                h.b = h.a;
                h.a = h.c;
                h.add(0x08);
                h.c = h.a;
                h.a = h.b;
                h.adc(0x00);
                h.b = h.a;
                h.a = h.c;
                h.wr(0xC96F, h.a);
                h.a = h.b;
                h.wr(0xC970, h.a);
                h.a = h.rd(h.de());
                let v = h.rd(h.hl());
                h.add(v);
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.b = h.a;
                h.and(0xF0);
                h.c = h.a;
                h.a = h.b;
                h.and(0x0F);
                h.b = h.a;
                h.a = h.c;
                h.add(0x08);
                h.c = h.a;
                h.a = h.b;
                h.adc(0x00);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x4601;
                    continue;
                }
                pc = 0x45F9;
            }
            0x45F9 => {
                h.a = h.c;
                h.add(0x08);
                h.c = h.a;
                h.a = h.b;
                h.adc(0x00);
                h.b = h.a;
                pc = 0x4601;
            }
            0x4601 => {
                h.a = h.c;
                h.wr(0xC971, h.a);
                h.a = h.b;
                h.wr(0xC972, h.a);
                h.a = 0x01;
                h.wr(0xC96C, h.a);
                h.a = h.rd(0xC96E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x466B;
                    continue;
                }
                pc = 0x4614;
            }
            0x4614 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4627;
                    continue;
                }
                pc = 0x461A;
            }
            0x461A => {
                h.a = h.rd(0xC968);
                h.cp(0x10);
                if !h.zero {
                    pc = 0x4627;
                    continue;
                }
                pc = 0x4621;
            }
            0x4621 => {
                h.a = h.rd(0xFF95);
                h.cp(0x68);
                if h.zero {
                    pc = 0x462C;
                    continue;
                }
                pc = 0x4627;
            }
            0x4627 => {
                dispatch_home("text_not_plain", h);
                if h.zero {
                    pc = 0x465B;
                    continue;
                }
                pc = 0x462C;
            }
            0x462C => {
                h.a = h.rd(0xC968);
                h.l = h.a;
                h.a = h.rd(0xC969);
                h.h = h.a;
                st.push(h.hl());
                h.a = h.rd(0xC96D);
                h.l = h.a;
                h.a = h.rd(0xC96E);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC968, h.a);
                h.a = h.h;
                h.wr(0xC969, h.a);
                dispatch_home("text_not_plain", h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.l;
                h.wr(0xC968, h.a);
                h.a = h.h;
                h.wr(0xC969, h.a);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                if !h.zero {
                    pc = 0x465B;
                    continue;
                }
                pc = 0x4655;
            }
            0x4655 => {
                h.set_hl(0x0109);
                h.call_out(0x0010);
                pc = 0x466B;
                continue;
            }
            0x465B => {
                h.a = 0x03;
                h.call_out(0x1688);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x51;
                h.call_out(0x1B2C);
                pc = 0x4674;
                continue;
            }
            0x466B => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                pc = 0x4674;
            }
            0x4674 => {
                h.a = h.rd(0xC968);
                h.a = h.rd(0xC968);
                h.cp(0x53);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x467E;
            }
            0x467E => {
                h.cp(0x61);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x4682;
            }
            0x4682 => {
                h.cp(0x62);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x4686;
            }
            0x4686 => {
                h.cp(0x63);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x468A;
            }
            0x468A => {
                h.cp(0x64);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x468E;
            }
            0x468E => {
                h.cp(0x54);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x4692;
            }
            0x4692 => {
                h.cp(0x55);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x4696;
            }
            0x4696 => {
                h.cp(0x56);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x469A;
            }
            0x469A => {
                h.cp(0x57);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x469E;
            }
            0x469E => {
                h.cp(0x58);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x46A2;
            }
            0x46A2 => {
                h.cp(0x59);
                if h.zero {
                    pc = 0x46D5;
                    continue;
                }
                pc = 0x46A6;
            }
            0x46A6 => {
                return;
            }
            0x46D5 => {
                h.set_hl(0x1608);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$0B:$477E`: reads `$C925`, `$FFD5`, `$FFD6`, `$FFD7`; writes `$FFD5`, `$FFD6`, `$FFD7`; calls `$0B:$4839`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_477e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x477E;
    loop {
        match pc {
            0x477E => {
                h.set_de(0xD7D2);
                pc = 0x4781;
            }
            0x4781 => {
                h.a = h.e;
                h.wr(0xFFD5, h.a);
                h.a = h.d;
                h.wr(0xFFD6, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x478C;
            }
            0x478C => {
                let v = h.a;
                h.bit(v, 7);
                if h.zero {
                    pc = 0x479A;
                    continue;
                }
                pc = 0x4790;
            }
            0x4790 => {
                h.a = h.l;
                h.add(0x04);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x4781;
                continue;
            }
            0x479A => {
                h.wr(0xFFD7, h.a);
                h.set_bc(0x2DE7);
                h.a = h.rd(0xC925);
                let v = h.a;
                h.add(v);
                h.add(h.c);
                h.c = h.a;
                h.a = 0x00;
                h.adc(h.b);
                h.b = h.a;
                st.push(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.bc());
                let v = h.rd(h.hl());
                h.add(v);
                h.wr(h.de(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.rd(h.bc());
                let v = h.rd(h.hl());
                h.add(v);
                h.wr(h.de(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(0xFFD7);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x03);
                h.wr(h.de(), h.a);
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.e = h.a;
                h.a = h.rd(0xFFD6);
                h.d = h.a;
                h.a = h.e;
                h.add(0x11);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                st.push(h.hl());
                b0b_4839(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFFD5);
                h.e = h.a;
                h.a = h.rd(0xFFD6);
                h.d = h.a;
                h.a = h.e;
                h.add(0x16);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.de(), h.a);
                h.a = h.rd(0xFFD5);
                h.e = h.a;
                h.a = h.rd(0xFFD6);
                h.d = h.a;
                h.a = h.e;
                h.add(0x18);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.c = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.c;
                h.and(0x0F);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.c = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.c;
                h.and(0x0F);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x20);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                pc = 0x4781;
                continue;
            }
            _ => return,
        }
    }
}

/// `$0B:$482B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_482b(h: &mut Home) {
    let mut pc: u16 = 0x482B;
    loop {
        match pc {
            0x482B => {
                h.set_hl(0xD7BE);
                h.b = 0x06;
                pc = 0x4830;
            }
            0x4830 => {
                h.a = 0xFF;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4830;
                    continue;
                }
                pc = 0x4838;
            }
            0x4838 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$0B:$4839`: reads `$C968`, `$C969`; calls home routines `$00:$1577`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b0b_4839(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4839;
    loop {
        match pc {
            0x4839 => {
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x483C;
            }
            0x483C => {
                h.b = 0x00;
                h.cp(0xE0);
                if h.zero {
                    pc = 0x48BA;
                    continue;
                }
                pc = 0x4842;
            }
            0x4842 => {
                h.b = 0x20;
                h.cp(0xE1);
                if h.zero {
                    pc = 0x48BF;
                    continue;
                }
                pc = 0x4848;
            }
            0x4848 => {
                h.b = 0x30;
                h.cp(0xE2);
                if h.zero {
                    pc = 0x48BF;
                    continue;
                }
                pc = 0x484E;
            }
            0x484E => {
                h.b = 0x40;
                h.cp(0xE3);
                if h.zero {
                    pc = 0x48BF;
                    continue;
                }
                pc = 0x4854;
            }
            0x4854 => {
                h.cp(0xF0);
                if h.carry {
                    pc = 0x488A;
                    continue;
                }
                pc = 0x4858;
            }
            0x4858 => {
                h.and(0x03);
                let v = h.a;
                h.add(v);
                h.set_hl(0xD7CA);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_sub(1));
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4887;
                    continue;
                }
                pc = 0x4872;
            }
            0x4872 => {
                st.push(h.de());
                h.a = h.e;
                h.sub(0x10);
                h.e = h.a;
                h.a = h.d;
                h.sbc(0x00);
                h.d = h.a;
                h.a = 0xFF;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_sub(1));
                h.set_de(h.de().wrapping_sub(1));
                h.a = 0x00;
                h.wr(h.de(), h.a);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0x00;
                return;
            }
            0x4887 => {
                h.e = h.b;
                pc = 0x488C;
                continue;
            }
            0x488A => {
                h.e = 0x00;
                pc = 0x488C;
            }
            0x488C => {
                h.set_hl(0xD7BE);
                h.b = 0x06;
                h.c = 0x00;
                h.d = h.a;
                pc = 0x4894;
            }
            0x4894 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x48F6;
                    continue;
                }
                pc = 0x4899;
            }
            0x4899 => {
                h.cp(h.d);
                if !h.zero {
                    pc = 0x48A2;
                    continue;
                }
                pc = 0x489C;
            }
            0x489C => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.cp(h.e);
                if h.zero {
                    pc = 0x4945;
                    continue;
                }
                pc = 0x48A2;
            }
            0x48A2 => {
                h.a = h.rd(h.hl());
                h.cp(0x55);
                if h.zero {
                    pc = 0x48AB;
                    continue;
                }
                pc = 0x48A7;
            }
            0x48A7 => {
                h.cp(0x15);
                if !h.zero {
                    pc = 0x48B1;
                    continue;
                }
                pc = 0x48AB;
            }
            0x48AB => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x48B1;
                    continue;
                }
                pc = 0x48B0;
            }
            0x48B0 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x48B1;
            }
            0x48B1 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4894;
                    continue;
                }
                pc = 0x48B7;
            }
            0x48B7 => {
                h.a = 0x50;
                return;
            }
            0x48BA => {
                h.a = 0x5E;
                h.wr(h.de(), h.a);
                h.a = h.b;
                return;
            }
            0x48BF => {
                h.sub(0xE1);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(0xCA8E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x48E1;
                    continue;
                }
                pc = 0x48D0;
            }
            0x48D0 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                st.push(h.de());
                h.a = h.e;
                h.sub(0x10);
                h.e = h.a;
                h.a = h.d;
                h.sbc(0x00);
                h.d = h.a;
                h.a = 0xFF;
                h.wr(h.de(), h.a);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = 0x00;
                return;
            }
            0x48E1 => {
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0xCA91);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_sub(1));
                h.set_de(h.de().wrapping_sub(1));
                h.a = 0x01;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.b;
                return;
            }
            0x48F6 => {
                h.wr(h.hl(), h.d);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.e);
                st.push(h.bc());
                h.a = h.e;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x490B;
                    continue;
                }
                pc = 0x48FE;
            }
            0x48FE => {
                h.set_hl(0x2ADF);
                h.a = h.d;
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                pc = 0x4917;
                continue;
            }
            0x490B => {
                h.l = h.d;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x74);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x49);
                h.h = h.a;
                pc = 0x4917;
            }
            0x4917 => {
                h.e = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.a = h.c;
                h.add(0x80);
                h.h = h.a;
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x492A;
                    continue;
                }
                pc = 0x4924;
            }
            0x4924 => {
                h.a = h.h;
                h.add(0x07);
                h.h = h.a;
                pc = 0x493F;
                continue;
            }
            0x492A => {
                h.a = h.rd(0xC968);
                h.cp(0x08);
                if h.zero {
                    pc = 0x493F;
                    continue;
                }
                pc = 0x4931;
            }
            0x4931 => {
                h.cp(0x45);
                if !h.zero {
                    pc = 0x493B;
                    continue;
                }
                pc = 0x4935;
            }
            0x4935 => {
                h.a = h.h;
                h.add(0x02);
                h.h = h.a;
                pc = 0x493F;
                continue;
            }
            0x493B => {
                h.a = h.h;
                h.add(0x05);
                h.h = h.a;
                pc = 0x493F;
            }
            0x493F => {
                h.l = 0x00;
                h.call_out(0x1577);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                pc = 0x4945;
            }
            0x4945 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4964;
                    continue;
                }
                pc = 0x494B;
            }
            0x494B => {
                h.a = h.rd(0xC968);
                h.cp(0x08);
                if h.zero {
                    pc = 0x495E;
                    continue;
                }
                pc = 0x4952;
            }
            0x4952 => {
                h.cp(0x45);
                if h.zero {
                    pc = 0x496C;
                    continue;
                }
                pc = 0x4956;
            }
            0x4956 => {
                h.a = h.c;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(0x50);
                return;
            }
            0x495E => {
                h.a = h.c;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                return;
            }
            0x4964 => {
                h.a = h.c;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(0x70);
                return;
            }
            0x496C => {
                h.a = h.c;
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                let v = h.a;
                h.add(v);
                h.add(0x20);
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b0b_4088" => b0b_4088(h),
        "b0b_4239" => b0b_4239(h),
        "b0b_4274" => b0b_4274(h),
        "b0b_4309" => b0b_4309(h),
        "b0b_4332" => b0b_4332(h),
        "b0b_433f" => b0b_433f(h),
        "b0b_43a4" => b0b_43a4(h),
        "b0b_43b8" => b0b_43b8(h),
        "b0b_43e5" => b0b_43e5(h),
        "b0b_4452" => b0b_4452(h),
        "b0b_4488" => b0b_4488(h),
        "b0b_477e" => b0b_477e(h),
        "b0b_482b" => b0b_482b(h),
        "b0b_4839" => b0b_4839(h),
        _ => return false,
    }
    true
}
