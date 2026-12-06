//! Bank `$5F` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank5f.py` runs each routine against the ROM bytes.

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

/// `$5F:$4017`: reads `$C88B`; writes `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$FFB7`, `$FFBB`; dispatches through `rst $00` jump tables of 2 entries; calls home routines `$00:$098F`, `$00:$1264`, `$00:$12C7`, `$00:$14CF`, `$00:$1688`, `$00:$1AE1`; calls `$5F:$40EB`, `$5F:$424A`, `$5F:$439D`, `$5F:$43BA`; hands off to `$11CB`, `$1264`, `$14CF`, `$1688`, `$1AE1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4017(h: &mut Home) {
    let mut pc: u16 = 0x4017;
    loop {
        match pc {
            0x4017 => {
                h.call_out(0x1264);
                h.set_hl(0xC817);
                h.wr(h.hl(), 0x00);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0801);
                h.call_out(0x0010);
                h.set_hl(0x9800);
                h.set_bc(0x0400);
                h.a = 0xE0;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xC88B);
                h.set_hl(0x4035);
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
            0x4039 => {
                h.set_hl(0x8000);
                h.set_bc(0x0C00);
                b5f_40eb(h);
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.set_de(0x2E00);
                h.set_hl(0x8D00);
                h.call_out(0x14CF);
                h.set_de(0x66B3);
                h.set_hl(0x9800);
                h.set_bc(0x1412);
                b5f_424a(h);
                let v = h.a;
                h.xor(v);
                h.set_hl(0xC0D8);
                h.set_bc(0x0028);
                dispatch_home("fill_bc", h);
                b5f_439d(h);
                b5f_43ba(h);
                h.a = 0xFC;
                h.call_out(0x1688);
                h.a = 0x21;
                h.call_out(0x1AE1);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFB7, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFBB, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8A4, h.a);
                h.wr(0xC8A5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC892, h.a);
                h.a = 0x11;
                h.wr(0xC8A1, h.a);
                h.a = 0x01;
                h.call_out(0x11CB);
                return;
            }
            0x4095 => {
                let v = h.a;
                h.xor(v);
                h.set_hl(0xC0D8);
                h.set_bc(0x0028);
                dispatch_home("fill_bc", h);
                h.set_hl(0x8800);
                h.set_bc(0x0800);
                b5f_40eb(h);
                h.set_de(0x42CF);
                h.set_hl(0x99A0);
                h.set_bc(0x1404);
                b5f_424a(h);
                h.set_de(0x2E00);
                h.set_hl(0x8D00);
                h.call_out(0x14CF);
                h.set_hl(0x8B00);
                h.set_de(0x1202);
                dispatch_home("far_store_window", h);
                h.a = 0xFC;
                h.call_out(0x1688);
                h.a = 0x31;
                h.call_out(0x1AE1);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFB7, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xFFBB, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8A4, h.a);
                h.wr(0xC8A5, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC892, h.a);
                h.a = 0x01;
                h.wr(0xC8A1, h.a);
                h.a = 0x01;
                h.call_out(0x11CB);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$40EB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_40eb(h: &mut Home) {
    let mut pc: u16 = 0x40EB;
    loop {
        match pc {
            0x40EB => {
                h.wr(h.hl(), 0xFF);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x40EB;
                    continue;
                }
                pc = 0x40F6;
            }
            0x40F6 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4104`: reads `$C0D8`; dispatches through `rst $00` jump tables of 5 entries; calls home routines `$00:$1688`; calls `$5F:$4120`, `$5F:$4163`, `$5F:$4178`, `$5F:$439D`, `$5F:$43BA`, `$5F:$440F`; hands off to `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4104(h: &mut Home) {
    let mut pc: u16 = 0x4104;
    loop {
        match pc {
            0x4104 => {
                h.a = h.rd(0xC0D8);
                h.set_hl(0x4108);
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
            0x4140 => {
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.cp(0x1A);
                if h.zero {
                    b5f_440f(h);
                }
                b5f_439d(h);
                b5f_43ba(h);
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4155 => {
                h.set_hl(0x0802);
                h.call_out(0x0010);
                h.a = 0xFC;
                h.call_out(0x1688);
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4120 => {
                b5f_4120(h);
                return;
            }
            0x4163 => {
                b5f_4163(h);
                return;
            }
            0x4178 => {
                b5f_4178(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4112`: reads `$C0D8`, `$C825`, `$C83C`, `$C846`; writes `$C822`, `$C823`, `$C8EA`, `$D8D7`, `$FF90`; dispatches through `rst $00` jump tables of 5 entries; calls home routines `$00:$096D`, `$00:$1B2C`, `$00:$2128`; calls `$5F:$41ED`, `$5F:$4244`, `$5F:$4298`; hands off to `$1B2C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4112(h: &mut Home) {
    let mut pc: u16 = 0x4112;
    loop {
        match pc {
            0x4112 => {
                h.a = h.rd(0xC0D8);
                h.set_hl(0x4116);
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
            0x41DA => {
                h.a = 0x07;
                h.wr(0xC822, h.a);
                h.a = 0x00;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C02);
                h.call_out(0x0010);
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x41F6 => {
                h.a = h.rd(0xC846);
                h.and(0x0F);
                if h.zero {
                    return;
                }
                pc = 0x41FC;
            }
            0x41FC => {
                h.set_hl(0x0256);
                dispatch_home("far_set_map", h);
                h.set_de(0x2E07);
                h.set_hl(0x9800);
                b5f_4298(h);
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4210 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4215;
            }
            0x4215 => {
                h.a = h.rd(0xC83C);
                let v = h.a;
                h.or(v);
                h.set_hl(0x0258);
                if !h.zero {
                    pc = 0x423C;
                    continue;
                }
                pc = 0x421E;
            }
            0x421E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFF90, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.a = 0x01;
                h.wr(0xC8EA, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                dispatch_home("save_game", h);
                h.a = 0x59;
                h.call_out(0x1B2C);
                h.set_hl(0x0257);
                pc = 0x423C;
            }
            0x423C => {
                dispatch_home("far_set_map", h);
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x41ED => {
                b5f_41ed(h);
                return;
            }
            0x4244 => {
                b5f_4244(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4120`: calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4120(h: &mut Home) {
    let mut pc: u16 = 0x4120;
    loop {
        match pc {
            0x4120 => {
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.cp(0x3C);
                if h.carry {
                    return;
                }
                pc = 0x4128;
            }
            0x4128 => {
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.cp(0x05);
                if h.carry {
                    return;
                }
                pc = 0x4130;
            }
            0x4130 => {
                h.wr(h.hl(), 0x00);
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x04;
                h.call_out(0x1688);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4163`: reads `$C0D9`; writes `$C0D8`, `$C88F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4163(h: &mut Home) {
    let mut pc: u16 = 0x4163;
    loop {
        match pc {
            0x4163 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC88F, h.a);
                h.a = h.rd(0xC0D9);
                h.cp(0x1A);
                if h.zero {
                    pc = 0x4173;
                    continue;
                }
                pc = 0x416E;
            }
            0x416E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                return;
            }
            0x4173 => {
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4178`: writes `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C96C`, `$C96D`, `$C96E`, `$C96F` ...; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4178(h: &mut Home) {
    let mut pc: u16 = 0x4178;
    loop {
        match pc {
            0x4178 => {
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.cp(0x3C);
                if h.carry {
                    return;
                }
                pc = 0x4180;
            }
            0x4180 => {
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.cp(0x05);
                if h.carry {
                    return;
                }
                pc = 0x4188;
            }
            0x4188 => {
                h.wr(h.hl(), 0x00);
                h.set_hl(0x002F);
                h.a = h.l;
                h.wr(0xC96D, h.a);
                h.a = h.h;
                h.wr(0xC96E, h.a);
                h.set_hl(0x0038);
                h.a = h.l;
                h.wr(0xC96F, h.a);
                h.a = h.h;
                h.wr(0xC970, h.a);
                h.set_hl(0x00C8);
                h.a = h.l;
                h.wr(0xC971, h.a);
                h.a = h.h;
                h.wr(0xC972, h.a);
                h.a = 0x01;
                h.wr(0xC96C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xFF90, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD8D7, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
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
                h.a = 0x04;
                h.call_out(0x1688);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$41ED`: writes `$C88F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_41ed(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC88F, h.a);
    h.set_hl(0xC0D8);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4244`: reads `$C825`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4244(h: &mut Home) {
    let mut pc: u16 = 0x4244;
    loop {
        match pc {
            0x4244 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4249;
            }
            0x4249 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$424A`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_424a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x424A;
    loop {
        match pc {
            0x424A => {
                st.push(h.bc());
                st.push(h.hl());
                pc = 0x424C;
            }
            0x424C => {
                h.a = h.rd(h.de());
                dispatch_home("vram_store", h);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x424C;
                    continue;
                }
                pc = 0x4255;
            }
            0x4255 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x424A;
                    continue;
                }
                pc = 0x4262;
            }
            0x4262 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4263`: reads `$C0FE`, `$C0FF`; writes `$C0FE`, `$C0FF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4263(h: &mut Home) {
    let mut pc: u16 = 0x4263;
    loop {
        match pc {
            0x4263 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.c = h.a;
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.b = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xC0FE, h.a);
                h.a = h.h;
                h.wr(0xC0FF, h.a);
                pc = 0x4272;
            }
            0x4272 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD8);
                if h.zero {
                    pc = 0x427E;
                    continue;
                }
                pc = 0x4278;
            }
            0x4278 => {
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x427B;
            }
            0x427B => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x4272;
                continue;
            }
            0x427E => {
                h.a = h.rd(0xC0FE);
                h.l = h.a;
                h.a = h.rd(0xC0FF);
                h.h = h.a;
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC0FE, h.a);
                h.a = h.h;
                h.wr(0xC0FF, h.a);
                pc = 0x4272;
                continue;
            }
            _ => return,
        }
    }
}

/// `$5F:$4298`: reads `$C0FE`, `$C0FF`; writes `$C0FE`, `$C0FF`; calls home routines `$00:$1AB9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4298(h: &mut Home) {
    let mut pc: u16 = 0x4298;
    loop {
        match pc {
            0x4298 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.c = h.a;
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.b = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xC0FE, h.a);
                h.a = h.h;
                h.wr(0xC0FF, h.a);
                pc = 0x42A7;
            }
            0x42A7 => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD8);
                if h.zero {
                    pc = 0x42B5;
                    continue;
                }
                pc = 0x42AD;
            }
            0x42AD => {
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x42B0;
            }
            0x42B0 => {
                dispatch_home("vram_store_inc", h);
                pc = 0x42A7;
                continue;
            }
            0x42B5 => {
                h.a = h.rd(0xC0FE);
                h.l = h.a;
                h.a = h.rd(0xC0FF);
                h.h = h.a;
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC0FE, h.a);
                h.a = h.h;
                h.wr(0xC0FF, h.a);
                pc = 0x42A7;
                continue;
            }
            _ => return,
        }
    }
}

/// `$5F:$431F`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_431f(h: &mut Home) {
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
    h.set_hl(0x8000);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_de(0x1402);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.set_hl(0x4C02);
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
    h.wr(0xC828, h.a);
    h.a = h.d;
    h.wr(0xC829, h.a);
}

/// `$5F:$435E`: reads `$C827`, `$C828`, `$C829`, `$C82A`; writes `$C827`, `$C828`, `$C829`, `$C82A`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_435e(h: &mut Home) {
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
    h.set_hl(0x8260);
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.set_de(0x0B0C);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.set_hl(0x4C02);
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
    h.wr(0xC828, h.a);
    h.a = h.d;
    h.wr(0xC829, h.a);
}

/// `$5F:$439D`: reads `$C0D9`; writes `$C822`, `$C823`; calls `$5F:$431F`, `$5F:$435E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_439d(h: &mut Home) {
    h.a = h.rd(0xC0D9);
    h.wr(0xC823, h.a);
    h.a = 0x05;
    h.wr(0xC822, h.a);
    b5f_431f(h);
    h.a = h.rd(0xC0D9);
    h.wr(0xC823, h.a);
    h.a = 0x06;
    h.wr(0xC822, h.a);
    b5f_435e(h);
}

/// `$5F:$43BA`: reads `$C0D9`; writes `$C0DC`, `$C0DD`, `$C0DE`, `$C81E`, `$C81F`, `$C820`, `$C821`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_43ba(h: &mut Home) {
    let mut pc: u16 = 0x43BA;
    loop {
        match pc {
            0x43BA => {
                h.a = h.rd(0xC0D9);
                h.set_hl(0x43F4);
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
                pc = 0x43CA;
            }
            0x43CA => {
                h.wr(0xC0DE, h.a);
                h.wr(0xC81E, h.a);
                h.a = 0x04;
                h.wr(0xC81F, h.a);
                h.set_hl(0x016D);
                h.a = h.l;
                h.wr(0xC820, h.a);
                h.a = h.h;
                h.wr(0xC821, h.a);
                h.set_hl(0x8AA0);
                h.a = h.l;
                h.wr(0xC0DC, h.a);
                h.a = h.h;
                h.wr(0xC0DD, h.a);
                h.set_hl(0x5111);
                h.call_out(0x0010);
                h.set_hl(0x1706);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$440F`: calls `$5F:$424A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_440f(h: &mut Home) {
    h.set_de(0x681B);
    h.set_hl(0x9800);
    h.set_bc(0x140B);
    b5f_424a(h);
}

/// `$5F:$442E`: reads `$C88D`; dispatches through `rst $00` jump tables of 3 entries; calls `$5F:$4439`, `$5F:$4486`, `$5F:$44D3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_442e(h: &mut Home) {
    let mut pc: u16 = 0x442E;
    loop {
        match pc {
            0x442E => {
                h.a = h.rd(0xC88D);
                h.set_hl(0x4432);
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
            0x4439 => {
                b5f_4439(h);
                return;
            }
            0x4486 => {
                b5f_4486(h);
                return;
            }
            0x44D3 => {
                b5f_44d3(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4439`: reads `$C81D`; writes `$C81E`, `$FF4F`; calls home routines `$00:$1013`, `$00:$12C7`, `$00:$14CF`, `$00:$1C89`; calls `$5F:$4263`; hands off to `$14CF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4439(h: &mut Home) {
    h.a = 0x02;
    dispatch_home("splash_scene", h);
    dispatch_home("delay_short", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0x9800);
    h.set_bc(0x0400);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.set_de(0x560E);
    h.set_hl(0x9000);
    h.call_out(0x14CF);
    h.set_de(0x669D);
    h.set_hl(0x9800);
    b5f_4263(h);
    h.a = 0x00;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.set_de(0x3F00);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    h.set_hl(0x9800);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        h.call_out(0x14CF);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
}

/// `$5F:$4486`: reads `$C81D`; writes `$C81E`, `$FF4F`; calls home routines `$00:$1013`, `$00:$12C7`, `$00:$14CF`, `$00:$1C89`; calls `$5F:$4263`; hands off to `$14CF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4486(h: &mut Home) {
    h.a = 0x02;
    dispatch_home("splash_scene", h);
    dispatch_home("delay_short", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0x9800);
    h.set_bc(0x0400);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.set_de(0x560C);
    h.set_hl(0x9000);
    h.call_out(0x14CF);
    h.set_de(0x666E);
    h.set_hl(0x9800);
    b5f_4263(h);
    h.a = 0x00;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.set_de(0x3F00);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    h.set_hl(0x9800);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        h.call_out(0x14CF);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
}

/// `$5F:$44D3`: reads `$C81D`; writes `$C81E`, `$FF4F`; calls home routines `$00:$1013`, `$00:$12C7`, `$00:$14CF`, `$00:$1C89`; calls `$5F:$4263`; hands off to `$14CF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_44d3(h: &mut Home) {
    h.a = 0x02;
    dispatch_home("splash_scene", h);
    dispatch_home("delay_short", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0x9800);
    h.set_bc(0x0400);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.set_de(0x5B1F);
    h.set_hl(0x9000);
    h.call_out(0x14CF);
    h.set_de(0x6457);
    h.set_hl(0x9800);
    b5f_4263(h);
    h.a = 0x00;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.set_de(0x3F00);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    h.set_hl(0x9800);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        h.call_out(0x14CF);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
}

/// `$5F:$4520`: reads `$C81D`; writes `$C81E`, `$FF4F`; calls home routines `$00:$12C7`, `$00:$1577`; hands off to `$1577`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4520(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.set_hl(0x9800);
    h.set_bc(0x0400);
    dispatch_home("fill_bc", h);
    h.a = 0xFF;
    h.set_hl(0x9000);
    h.set_bc(0x0010);
    dispatch_home("fill_bc", h);
    h.set_de(0x5B18);
    h.set_hl(0x8000);
    h.call_out(0x1577);
    h.set_de(0x5B19);
    h.set_hl(0x8040);
    h.call_out(0x1577);
    h.a = 0x00;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.a = 0x00;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170C);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    let v = h.a;
    h.xor(v);
    h.set_hl(0x9800);
    h.set_bc(0x0400);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    h.a = 0x00;
    if !h.zero {
        dispatch_home("fill_bc", h);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
}

/// `$5F:$4572`: reads `$C81D`; writes `$C81E`, `$FF4F`; calls home routines `$00:$12C7`, `$00:$14CF`; calls `$5F:$4263`; hands off to `$14CF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4572(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.set_hl(0x9800);
    h.set_bc(0x0400);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.set_de(0x5B20);
    h.set_hl(0x9000);
    h.call_out(0x14CF);
    h.set_de(0x5B21);
    h.set_hl(0x8800);
    h.call_out(0x14CF);
    h.set_de(0x64F1);
    h.set_hl(0x9800);
    b5f_4263(h);
    h.a = 0x01;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.set_de(0x3F02);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    h.set_hl(0x9800);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        h.call_out(0x14CF);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
}

/// `$5F:$46B1`: reads `$C0D8`, `$C850`; writes `$C0D8`; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_46b1(h: &mut Home) {
    let mut pc: u16 = 0x46B1;
    loop {
        match pc {
            0x46B1 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x46B6;
            }
            0x46B6 => {
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D8);
                h.cp(0x3C);
                if !h.zero {
                    return;
                }
                pc = 0x46C0;
            }
            0x46C0 => {
                h.a = 0x04;
                h.call_out(0x1688);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                h.set_hl(0xC88D);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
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

/// `$5F:$46D2`: reads `$C0D8`, `$C850`; writes `$C0D8`; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_46d2(h: &mut Home) {
    let mut pc: u16 = 0x46D2;
    loop {
        match pc {
            0x46D2 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x46D7;
            }
            0x46D7 => {
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D8);
                h.cp(0xB4);
                if !h.zero {
                    return;
                }
                pc = 0x46E1;
            }
            0x46E1 => {
                h.a = 0x04;
                h.call_out(0x1688);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                h.set_hl(0xC88D);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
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

/// `$5F:$4A60`: reads `$C863`, `$DB89`, `$DB8A`; writes `$DA83`; calls home routines `$00:$12C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4a60(h: &mut Home) {
    let mut pc: u16 = 0x4A60;
    loop {
        match pc {
            0x4A60 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x12);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A68;
            }
            0x4A68 => {
                h.cp(0x39);
                if h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A6C;
            }
            0x4A6C => {
                h.cp(0x37);
                if h.carry {
                    return;
                }
                pc = 0x4A6F;
            }
            0x4A6F => {
                h.cp(0x41);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A73;
            }
            0x4A73 => {
                h.cp(0x42);
                if h.carry {
                    return;
                }
                pc = 0x4A76;
            }
            0x4A76 => {
                h.cp(0x43);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A7A;
            }
            0x4A7A => {
                h.cp(0x44);
                if h.carry {
                    return;
                }
                pc = 0x4A7D;
            }
            0x4A7D => {
                h.cp(0x54);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A81;
            }
            0x4A81 => {
                h.cp(0x55);
                if h.carry {
                    return;
                }
                pc = 0x4A84;
            }
            0x4A84 => {
                h.cp(0x6A);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A88;
            }
            0x4A88 => {
                h.cp(0x73);
                if h.carry {
                    return;
                }
                pc = 0x4A8B;
            }
            0x4A8B => {
                h.cp(0x75);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A8F;
            }
            0x4A8F => {
                h.cp(0x7D);
                if h.carry {
                    return;
                }
                pc = 0x4A92;
            }
            0x4A92 => {
                h.cp(0x7F);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A96;
            }
            0x4A96 => {
                h.cp(0x81);
                if h.carry {
                    return;
                }
                pc = 0x4A99;
            }
            0x4A99 => {
                h.cp(0x84);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4A9D;
            }
            0x4A9D => {
                h.cp(0x88);
                if h.carry {
                    pc = 0x4B0B;
                    continue;
                }
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.cp(0x99);
                if h.carry {
                    return;
                }
                pc = 0x4AA4;
            }
            0x4AA4 => {
                h.cp(0x9C);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AA8;
            }
            0x4AA8 => {
                h.cp(0xA5);
                if h.carry {
                    return;
                }
                pc = 0x4AAB;
            }
            0x4AAB => {
                h.cp(0xA6);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AAF;
            }
            0x4AAF => {
                h.cp(0xAB);
                if h.carry {
                    return;
                }
                pc = 0x4AB2;
            }
            0x4AB2 => {
                h.cp(0xAC);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AB6;
            }
            0x4AB6 => {
                h.cp(0xAF);
                if h.carry {
                    return;
                }
                pc = 0x4AB9;
            }
            0x4AB9 => {
                h.cp(0xB0);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4ABD;
            }
            0x4ABD => {
                h.cp(0xC7);
                if h.carry {
                    return;
                }
                pc = 0x4AC0;
            }
            0x4AC0 => {
                h.cp(0xC9);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AC4;
            }
            0x4AC4 => {
                h.cp(0xCA);
                if h.carry {
                    return;
                }
                pc = 0x4AC7;
            }
            0x4AC7 => {
                h.cp(0xCC);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4ACB;
            }
            0x4ACB => {
                h.cp(0xD4);
                if h.carry {
                    return;
                }
                pc = 0x4ACE;
            }
            0x4ACE => {
                h.cp(0xD5);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AD2;
            }
            0x4AD2 => {
                h.cp(0xD6);
                if h.carry {
                    return;
                }
                pc = 0x4AD5;
            }
            0x4AD5 => {
                h.cp(0xDA);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AD9;
            }
            0x4AD9 => {
                h.cp(0xDD);
                if h.carry {
                    return;
                }
                pc = 0x4ADC;
            }
            0x4ADC => {
                h.cp(0xDE);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.cp(0xDF);
                if h.carry {
                    return;
                }
                pc = 0x4AE3;
            }
            0x4AE3 => {
                h.cp(0xE0);
                if h.carry {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                let v = h.a;
                h.xor(v);
                h.set_hl(0xDA82);
                h.set_bc(0x0006);
                dispatch_home("fill_bc", h);
                h.b = 0x03;
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4AFD;
                    continue;
                }
                pc = 0x4AFB;
            }
            0x4AFB => {
                h.b = 0x02;
                pc = 0x4AFD;
            }
            0x4AFD => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                h.a = h.b;
                if h.carry {
                    pc = 0x4B07;
                    continue;
                }
                pc = 0x4B05;
            }
            0x4B05 => {
                h.xor(0x01);
                pc = 0x4B07;
            }
            0x4B07 => {
                h.wr(0xDA83, h.a);
                return;
            }
            0x4B0B => {
                let v = h.a;
                h.xor(v);
                h.set_hl(0xDA82);
                h.set_bc(0x0006);
                dispatch_home("fill_bc", h);
                h.a = 0x04;
                h.wr(0xDA83, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4B60`: writes `$DA82`, `$DA84`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4b60(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
}

/// `$5F:$4BA5`: writes `$DA85`; calls `$5F:$4E1F`, `$5F:$4E3C`, `$5F:$50F4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4ba5(h: &mut Home) {
    h.a = 0x06;
    h.wr(0xDA85, h.a);
    b5f_4e3c(h);
    h.set_hl(0x50FF);
    b5f_50f4(h);
    h.set_de(0x9800);
    let v = h.de();
    h.add_hl(v);
    h.e = h.l;
    h.d = h.h;
    h.a = 0x03;
    h.set_hl(0x5109);
    b5f_50f4(h);
    h.c = 0x06;
    b5f_4e1f(h);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4BCB`: reads `$DB89`; writes `$DA85`; calls `$5F:$4E1F`, `$5F:$4E3C`, `$5F:$50F4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4bcb(h: &mut Home) {
    h.a = 0x06;
    h.wr(0xDA85, h.a);
    b5f_4e3c(h);
    h.set_hl(0x50FF);
    b5f_50f4(h);
    h.set_de(0x9800);
    let v = h.de();
    h.add_hl(v);
    h.e = h.l;
    h.d = h.h;
    h.a = h.rd(0xDB89);
    h.and(0x03);
    h.set_hl(0x5109);
    b5f_50f4(h);
    h.c = 0x06;
    b5f_4e1f(h);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4BF4`: writes `$DA82`, `$DA84`, `$DA85`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4bf4(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA85, h.a);
}

/// `$5F:$4C15`: writes `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4c15(h: &mut Home) {
    h.a = 0x02;
    h.wr(0xFFBB, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4C2F`: writes `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4c2f(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xFFBB, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4C3A`: writes `$DA82`, `$DA84`, `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4c3a(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xFFBB, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xFFB7, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
}

/// `$5F:$4C5C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4c5c(h: &mut Home) {
    h.set_hl(0xC89B);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4C6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4c6c(h: &mut Home) {
    h.set_hl(0xC89B);
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xE2);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4C7C`: writes `$DA82`, `$DA84`; calls `$5F:$4C6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4c7c(h: &mut Home) {
    b5f_4c6c(h);
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
}

/// `$5F:$4C95`: reads `$DA87`; writes `$DA86`, `$DA87`; calls `$5F:$506E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4c95(h: &mut Home) {
    let mut pc: u16 = 0x4C95;
    loop {
        match pc {
            0x4C95 => {
                b5f_506e(h);
                h.a = h.rd(0xDA87);
                h.cp(0x04);
                if h.carry {
                    return;
                }
                pc = 0x4C9E;
            }
            0x4C9E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDA86, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA87, h.a);
                h.set_hl(0xDA84);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4CAB`: reads `$DA85`; writes `$DA85`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4cab(h: &mut Home) {
    let mut pc: u16 = 0x4CAB;
    loop {
        match pc {
            0x4CAB => {
                h.set_hl(0xDA85);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDA85);
                h.cp(0x0A);
                if !h.zero {
                    return;
                }
                pc = 0x4CB5;
            }
            0x4CB5 => {
                h.set_hl(0xDA84);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA85, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4CBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4cbe(h: &mut Home) {
    h.set_hl(0xC89B);
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xE2);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4CCE`: writes `$DA82`, `$DA84`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4cce(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
}

/// `$5F:$4CF6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4cf6(h: &mut Home) {
    h.set_hl(0xC89B);
    h.a = h.rd(h.hl());
    h.xor(0xFF);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.xor(0xFF);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.xor(0xFF);
    h.wr(h.hl(), h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4D0A`: writes `$DA82`, `$DA84`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4d0a(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
}

/// `$5F:$4D14`: reads `$DA84`; dispatches through `rst $00` jump tables of 7 entries; calls `$5F:$4D26`, `$5F:$4D3C`, `$5F:$4D4F`, `$5F:$4D5F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4d14(h: &mut Home) {
    let mut pc: u16 = 0x4D14;
    loop {
        match pc {
            0x4D14 => {
                h.a = h.rd(0xDA84);
                h.set_hl(0x4D18);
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
            0x4D26 => {
                b5f_4d26(h);
                return;
            }
            0x4D3C => {
                b5f_4d3c(h);
                return;
            }
            0x4D4F => {
                b5f_4d4f(h);
                return;
            }
            0x4D5F => {
                b5f_4d5f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4D26`: reads `$DA87`; writes `$DA86`, `$DA87`; calls `$5F:$506E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4d26(h: &mut Home) {
    let mut pc: u16 = 0x4D26;
    loop {
        match pc {
            0x4D26 => {
                b5f_506e(h);
                h.a = h.rd(0xDA87);
                h.cp(0x04);
                if h.carry {
                    return;
                }
                pc = 0x4D2F;
            }
            0x4D2F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDA86, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA87, h.a);
                h.set_hl(0xDA84);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4D3C`: reads `$DA85`; writes `$DA85`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4d3c(h: &mut Home) {
    let mut pc: u16 = 0x4D3C;
    loop {
        match pc {
            0x4D3C => {
                h.set_hl(0xDA85);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDA85);
                h.cp(0x05);
                if !h.zero {
                    return;
                }
                pc = 0x4D46;
            }
            0x4D46 => {
                h.set_hl(0xDA84);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA85, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4D4F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4d4f(h: &mut Home) {
    h.set_hl(0xC89B);
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xE2);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4D5F`: writes `$DA82`, `$DA84`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4d5f(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
}

/// `$5F:$4D69`: reads `$DA84`; writes `$DA82`, `$DA84`, `$DA85`; calls `$5F:$4ED5`, `$5F:$4F49`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4d69(h: &mut Home) {
    let mut pc: u16 = 0x4D69;
    loop {
        match pc {
            0x4D69 => {
                h.a = h.rd(0xDA84);
                let v = h.a;
                h.or(v);
                if h.zero {
                    b5f_4ed5(h);
                }
                b5f_4f49(h);
                h.a = h.rd(0xDA84);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x4D78;
            }
            0x4D78 => {
                h.a = 0x01;
                h.wr(0xDA82, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA84, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA85, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4D86`: reads `$DA87`; writes `$C905`, `$C906`, `$C907`, `$C908`; calls `$5F:$4F9B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4d86(h: &mut Home) {
    let mut pc: u16 = 0x4D86;
    loop {
        match pc {
            0x4D86 => {
                h.a = h.rd(0xDA87);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4DA1;
                    continue;
                }
                pc = 0x4D8C;
            }
            0x4D8C => {
                h.set_hl(0xDA87);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC906, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC907, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC908, h.a);
                return;
            }
            0x4DA1 => {
                b5f_4f9b(h);
                h.set_hl(0xDA87);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4DA9`: reads `$DA84`; dispatches through `rst $00` jump tables of 4 entries; calls `$5F:$4DB5`, `$5F:$4DCB`, `$5F:$4DDE`, `$5F:$4DEE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4da9(h: &mut Home) {
    let mut pc: u16 = 0x4DA9;
    loop {
        match pc {
            0x4DA9 => {
                h.a = h.rd(0xDA84);
                h.set_hl(0x4DAD);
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
            0x4DB5 => {
                b5f_4db5(h);
                return;
            }
            0x4DCB => {
                b5f_4dcb(h);
                return;
            }
            0x4DDE => {
                b5f_4dde(h);
                return;
            }
            0x4DEE => {
                b5f_4dee(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4DB5`: reads `$DA87`; writes `$DA86`, `$DA87`; calls `$5F:$50B5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4db5(h: &mut Home) {
    let mut pc: u16 = 0x4DB5;
    loop {
        match pc {
            0x4DB5 => {
                b5f_50b5(h);
                h.a = h.rd(0xDA87);
                h.cp(0x04);
                if h.carry {
                    return;
                }
                pc = 0x4DBE;
            }
            0x4DBE => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDA86, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA87, h.a);
                h.set_hl(0xDA84);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4DCB`: reads `$DA85`; writes `$DA85`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4dcb(h: &mut Home) {
    let mut pc: u16 = 0x4DCB;
    loop {
        match pc {
            0x4DCB => {
                h.set_hl(0xDA85);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDA85);
                h.cp(0x0A);
                if !h.zero {
                    return;
                }
                pc = 0x4DD5;
            }
            0x4DD5 => {
                h.set_hl(0xDA84);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA85, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4DDE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4dde(h: &mut Home) {
    h.set_hl(0xC89B);
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xE2);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4DEE`: writes `$DA82`, `$DA84`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4dee(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
}

/// `$5F:$4DF8`: reads `$DA84`; dispatches through `rst $00` jump tables of 1 entries; calls `$5F:$4C5C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4df8(h: &mut Home) {
    let mut pc: u16 = 0x4DF8;
    loop {
        match pc {
            0x4DF8 => {
                h.a = h.rd(0xDA84);
                h.set_hl(0x4DFC);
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
            0x4C5C => {
                b5f_4c5c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4E1F`: reads `$DA85`; calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4e1f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4E1F;
    loop {
        match pc {
            0x4E1F => {
                st.push(h.de());
                h.a = h.rd(0xDA85);
                h.b = h.a;
                pc = 0x4E24;
            }
            0x4E24 => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4E24;
                    continue;
                }
                pc = 0x4E2F;
            }
            0x4E2F => {
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if h.zero {
                    return;
                }
                pc = 0x4E32;
            }
            0x4E32 => {
                h.a = 0x20;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                pc = 0x4E1F;
                continue;
            }
            _ => return,
        }
    }
}

/// `$5F:$4E3C`: reads `$C863`, `$C86C`, `$DB74`, `$DB75`, `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4e3c(h: &mut Home) {
    let mut pc: u16 = 0x4E3C;
    loop {
        match pc {
            0x4E3C => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4E4E;
                    continue;
                }
                pc = 0x4E42;
            }
            0x4E42 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4E4E;
                    continue;
                }
                pc = 0x4E49;
            }
            0x4E49 => {
                h.a = h.rd(0xDB74);
                pc = 0x4E51;
                continue;
            }
            0x4E4E => {
                h.a = h.rd(0xDB75);
                pc = 0x4E51;
            }
            0x4E51 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x4E7D;
                    continue;
                }
                pc = 0x4E55;
            }
            0x4E55 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x4E6C;
                    continue;
                }
                pc = 0x4E59;
            }
            0x4E59 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x4E7D;
                    continue;
                }
                pc = 0x4E62;
            }
            0x4E62 => {
                if h.carry {
                    pc = 0x4E68;
                    continue;
                }
                pc = 0x4E64;
            }
            0x4E64 => {
                h.a = 0x04;
                pc = 0x4E7F;
                continue;
            }
            0x4E68 => {
                h.a = 0x03;
                pc = 0x4E7F;
                continue;
            }
            0x4E6C => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x4E79;
                    continue;
                }
                pc = 0x4E75;
            }
            0x4E75 => {
                h.a = 0x01;
                pc = 0x4E7F;
                continue;
            }
            0x4E79 => {
                h.a = 0x02;
                pc = 0x4E7F;
                continue;
            }
            0x4E7D => {
                h.a = 0x00;
                pc = 0x4E7F;
            }
            0x4E7F => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4E80`: reads `$C863`, `$C86C`, `$DB74`, `$DB75`, `$DB88`; calls `$5F:$52D6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4e80(h: &mut Home) {
    let mut pc: u16 = 0x4E80;
    loop {
        match pc {
            0x4E80 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4EA3;
                    continue;
                }
                pc = 0x4E86;
            }
            0x4E86 => {
                b5f_52d6(h);
                if !h.zero {
                    pc = 0x4E97;
                    continue;
                }
                pc = 0x4E8B;
            }
            0x4E8B => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x4EA3;
                    continue;
                }
                pc = 0x4E92;
            }
            0x4E92 => {
                h.a = h.rd(0xDB74);
                pc = 0x4EA6;
                continue;
            }
            0x4E97 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x4EA3;
                    continue;
                }
                pc = 0x4E9E;
            }
            0x4E9E => {
                h.a = h.rd(0xDB74);
                pc = 0x4EA6;
                continue;
            }
            0x4EA3 => {
                h.a = h.rd(0xDB75);
                pc = 0x4EA6;
            }
            0x4EA6 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x4ED2;
                    continue;
                }
                pc = 0x4EAA;
            }
            0x4EAA => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x4EC1;
                    continue;
                }
                pc = 0x4EAE;
            }
            0x4EAE => {
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x4ED2;
                    continue;
                }
                pc = 0x4EB7;
            }
            0x4EB7 => {
                if h.carry {
                    pc = 0x4EBD;
                    continue;
                }
                pc = 0x4EB9;
            }
            0x4EB9 => {
                h.a = 0x04;
                pc = 0x4ED4;
                continue;
            }
            0x4EBD => {
                h.a = 0x03;
                pc = 0x4ED4;
                continue;
            }
            0x4EC1 => {
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x4ECE;
                    continue;
                }
                pc = 0x4ECA;
            }
            0x4ECA => {
                h.a = 0x01;
                pc = 0x4ED4;
                continue;
            }
            0x4ECE => {
                h.a = 0x02;
                pc = 0x4ED4;
                continue;
            }
            0x4ED2 => {
                h.a = 0x00;
                pc = 0x4ED4;
            }
            0x4ED4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4ED5`: reads `$DA84`, `$DA85`; dispatches through `rst $00` jump tables of 27 entries; calls `$5F:$4F14`, `$5F:$4F21`, `$5F:$4F2E`, `$5F:$4F39`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4ed5(h: &mut Home) {
    let mut pc: u16 = 0x4ED5;
    loop {
        match pc {
            0x4ED5 => {
                h.a = h.rd(0xDA84);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4EDA;
            }
            0x4EDA => {
                h.a = h.rd(0xDA85);
                h.set_hl(0x4EDE);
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
            0x4F14 => {
                b5f_4f14(h);
                return;
            }
            0x4F21 => {
                b5f_4f21(h);
                return;
            }
            0x4F2E => {
                b5f_4f2e(h);
                return;
            }
            0x4F39 => {
                b5f_4f39(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4F14`: writes `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4f14(h: &mut Home) {
    h.a = 0x04;
    h.wr(0xFFBB, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA85);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4F21`: writes `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4f21(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xFFBB, h.a);
    h.a = 0x03;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA85);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4F2E`: writes `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4f2e(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xFFBB, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA85);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$4F39`: writes `$DA84`, `$DA85`, `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4f39(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA84, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xFFBB, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xFFB7, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA85, h.a);
}

/// `$5F:$4F49`: reads `$DA85`; dispatches through `rst $00` jump tables of 27 entries; calls `$5F:$4F83`, `$5F:$4F8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4f49(h: &mut Home) {
    let mut pc: u16 = 0x4F49;
    loop {
        match pc {
            0x4F49 => {
                h.a = h.rd(0xDA85);
                h.set_hl(0x4F4D);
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
            0x4F83 => {
                b5f_4f83(h);
                return;
            }
            0x4F8F => {
                b5f_4f8f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4F83`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4f83(h: &mut Home) {
    h.set_hl(0xC89B);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
}

/// `$5F:$4F8F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4f8f(h: &mut Home) {
    h.set_hl(0xC89B);
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xD2);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0xE2);
}

/// `$5F:$4F9B`: reads `$C905`; dispatches through `rst $00` jump tables of 4 entries; calls `$5F:$4FA7`, `$5F:$4FC5`, `$5F:$5035`, `$5F:$504F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4f9b(h: &mut Home) {
    let mut pc: u16 = 0x4F9B;
    loop {
        match pc {
            0x4F9B => {
                h.a = h.rd(0xC905);
                h.set_hl(0x4F9F);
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
            0x4FA7 => {
                b5f_4fa7(h);
                return;
            }
            0x4FC5 => {
                b5f_4fc5(h);
                return;
            }
            0x5035 => {
                b5f_5035(h);
                return;
            }
            0x504F => {
                b5f_504f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4FA7`: reads `$FFB7`; writes `$C892`, `$C907`, `$FF45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4fa7(h: &mut Home) {
    let mut pc: u16 = 0x4FA7;
    loop {
        match pc {
            0x4FA7 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC100);
                h.b = 0x80;
                pc = 0x4FB0;
            }
            0x4FB0 => {
                h.a = h.rd(0xFFB7);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4FB0;
                    continue;
                }
                pc = 0x4FB6;
            }
            0x4FB6 => {
                h.a = 0x01;
                h.wr(0xC907, h.a);
                h.a = 0x02;
                h.wr(0xFF45, h.a);
                h.a = 0x02;
                h.wr(0xC892, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4FC5` (also entered at `$5F:$4FE8`): reads `$C907`, `$DA87`, `$FFB7`, `$FFD5`, `$FFD6`; writes `$C907`, `$C908`, `$FFD5`, `$FFD6`; calls home routines `$00:$1DBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4fc5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4FC5;
    loop {
        match pc {
            0x4FC5 => {
                h.a = h.rd(0xDA87);
                h.and(0x07);
                if !h.zero {
                    pc = 0x4FE8;
                    continue;
                }
                pc = 0x4FCC;
            }
            0x4FCC => {
                h.a = h.rd(0xC907);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.b = h.a;
                h.a = h.rd(0xC907);
                h.add(h.b);
                h.wr(0xC907, h.a);
                h.cp(0x1C);
                if h.carry {
                    pc = 0x4FE8;
                    continue;
                }
                pc = 0x4FE0;
            }
            0x4FE0 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC908, h.a);
                pc = 0x4FE8;
            }
            0x4FE8 => {
                h.a = h.rd(0xC907);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xDA87);
                h.rra();
                h.rra();
                h.and(0x0F);
                h.e = h.a;
                h.d = 0x00;
                h.set_bc(0xC12E);
                h.a = 0x66;
                h.wr(0xFFD6, h.a);
                pc = 0x4FFE;
            }
            0x4FFE => {
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                h.a = h.e;
                h.and(0x0F);
                h.e = h.a;
                h.set_hl(0x5025);
                let v = h.de();
                h.add_hl(v);
                st.push(h.bc());
                h.c = h.rd(h.hl());
                h.a = h.rd(0xFFD5);
                dispatch_home("mul_a_c", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.e;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5018;
                    continue;
                }
                pc = 0x5013;
            }
            0x5013 => {
                h.a = h.rd(0xFFB7);
                h.sub(h.h);
                pc = 0x501B;
                continue;
            }
            0x5018 => {
                h.a = h.rd(0xFFB7);
                h.add(h.h);
                pc = 0x501B;
            }
            0x501B => {
                h.wr(h.bc(), h.a);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.wr(h.bc(), h.a);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.a = h.rd(0xFFD6);
                h.cp(h.c);
                if !h.zero {
                    pc = 0x4FFE;
                    continue;
                }
                pc = 0x5024;
            }
            0x5024 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$4FE8`: reads `$C907`, `$DA87`, `$FFB7`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1DBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_4fe8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4FE8;
    loop {
        match pc {
            0x4FE8 => {
                h.a = h.rd(0xC907);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xDA87);
                h.rra();
                h.rra();
                h.and(0x0F);
                h.e = h.a;
                h.d = 0x00;
                h.set_bc(0xC12E);
                h.a = 0x66;
                h.wr(0xFFD6, h.a);
                pc = 0x4FFE;
            }
            0x4FFE => {
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                h.a = h.e;
                h.and(0x0F);
                h.e = h.a;
                h.set_hl(0x5025);
                let v = h.de();
                h.add_hl(v);
                st.push(h.bc());
                h.c = h.rd(h.hl());
                h.a = h.rd(0xFFD5);
                dispatch_home("mul_a_c", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.e;
                h.bit(v, 3);
                if h.zero {
                    pc = 0x5018;
                    continue;
                }
                pc = 0x5013;
            }
            0x5013 => {
                h.a = h.rd(0xFFB7);
                h.sub(h.h);
                pc = 0x501B;
                continue;
            }
            0x5018 => {
                h.a = h.rd(0xFFB7);
                h.add(h.h);
                pc = 0x501B;
            }
            0x501B => {
                h.wr(h.bc(), h.a);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.wr(h.bc(), h.a);
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.a = h.rd(0xFFD6);
                h.cp(h.c);
                if !h.zero {
                    pc = 0x4FFE;
                    continue;
                }
                pc = 0x5024;
            }
            0x5024 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5035`: reads `$C908`, `$DA87`; writes `$C908`; calls `$5F:$4FE8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5035(h: &mut Home) {
    let mut pc: u16 = 0x5035;
    loop {
        match pc {
            0x5035 => {
                h.a = h.rd(0xDA87);
                h.and(0x0F);
                if !h.zero {
                    pc = 0x504B;
                    continue;
                }
                pc = 0x503C;
            }
            0x503C => {
                h.a = h.rd(0xC908);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC908, h.a);
                h.cp(0x04);
                if !h.zero {
                    pc = 0x504B;
                    continue;
                }
                pc = 0x5047;
            }
            0x5047 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x504B;
            }
            0x504B => {
                b5f_4fe8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$504F`: writes `$C892`, `$C905`, `$C906`, `$C907`, `$C908`, `$DA82`, `$DA87`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_504f(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC892, h.a);
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA87, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC906, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC907, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC908, h.a);
}

/// `$5F:$506E`: writes `$DA86`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_506e(h: &mut Home) {
    let mut pc: u16 = 0x506E;
    loop {
        match pc {
            0x506E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDA86, h.a);
                h.set_hl(0xDA87);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.b = 0x03;
                h.c = 0x00;
                h.set_hl(0xC89B);
                pc = 0x507D;
            }
            0x507D => {
                h.a = h.rd(h.hl());
                h.and(0x03);
                h.add(0x01);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5088;
                    continue;
                }
                pc = 0x5086;
            }
            0x5086 => {
                h.a = 0x03;
                pc = 0x5088;
            }
            0x5088 => {
                h.or(h.c);
                h.c = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0C);
                h.add(0x04);
                h.cp(0x0D);
                if h.carry {
                    pc = 0x5095;
                    continue;
                }
                pc = 0x5093;
            }
            0x5093 => {
                h.a = 0x0C;
                pc = 0x5095;
            }
            0x5095 => {
                h.or(h.c);
                h.c = h.a;
                h.a = h.rd(h.hl());
                h.and(0x30);
                h.add(0x10);
                h.cp(0x31);
                if h.carry {
                    pc = 0x50A2;
                    continue;
                }
                pc = 0x50A0;
            }
            0x50A0 => {
                h.a = 0x30;
                pc = 0x50A2;
            }
            0x50A2 => {
                h.or(h.c);
                h.c = h.a;
                h.a = h.rd(h.hl());
                h.and(0xC0);
                h.add(0x40);
                h.cp(0xC1);
                if h.carry {
                    pc = 0x50AF;
                    continue;
                }
                pc = 0x50AD;
            }
            0x50AD => {
                h.a = 0xC0;
                pc = 0x50AF;
            }
            0x50AF => {
                h.or(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x507D;
                    continue;
                }
                pc = 0x50B4;
            }
            0x50B4 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$50B5`: writes `$DA86`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_50b5(h: &mut Home) {
    let mut pc: u16 = 0x50B5;
    loop {
        match pc {
            0x50B5 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDA86, h.a);
                h.set_hl(0xDA87);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.b = 0x03;
                h.c = 0x00;
                h.set_hl(0xC89B);
                pc = 0x50C4;
            }
            0x50C4 => {
                h.a = h.rd(h.hl());
                h.and(0x03);
                h.cp(0x00);
                if h.zero {
                    pc = 0x50CD;
                    continue;
                }
                pc = 0x50CB;
            }
            0x50CB => {
                h.sub(0x01);
                pc = 0x50CD;
            }
            0x50CD => {
                h.or(h.c);
                h.c = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0C);
                h.cp(0x00);
                if h.zero {
                    pc = 0x50D8;
                    continue;
                }
                pc = 0x50D6;
            }
            0x50D6 => {
                h.sub(0x04);
                pc = 0x50D8;
            }
            0x50D8 => {
                h.or(h.c);
                h.c = h.a;
                h.a = h.rd(h.hl());
                h.and(0x30);
                h.cp(0x00);
                if h.zero {
                    pc = 0x50E3;
                    continue;
                }
                pc = 0x50E1;
            }
            0x50E1 => {
                h.sub(0x10);
                pc = 0x50E3;
            }
            0x50E3 => {
                h.or(h.c);
                h.c = h.a;
                h.a = h.rd(h.hl());
                h.and(0xC0);
                h.cp(0x00);
                if h.zero {
                    pc = 0x50EE;
                    continue;
                }
                pc = 0x50EC;
            }
            0x50EC => {
                h.sub(0x40);
                pc = 0x50EE;
            }
            0x50EE => {
                h.or(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x50C4;
                    continue;
                }
                pc = 0x50F3;
            }
            0x50F3 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$50F4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_50f4(h: &mut Home) {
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

/// `$5F:$51A1`: reads `$DA84`; dispatches through `rst $00` jump tables of 28 entries; calls `$5F:$51DD`, `$5F:$51E7`, `$5F:$51F0`, `$5F:$51F9`, `$5F:$5202`, `$5F:$520B`, `$5F:$5214`, `$5F:$521D` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_51a1(h: &mut Home) {
    let mut pc: u16 = 0x51A1;
    loop {
        match pc {
            0x51A1 => {
                h.a = h.rd(0xDA84);
                h.set_hl(0x51A5);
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
            0x51DD => {
                b5f_51dd(h);
                return;
            }
            0x51E7 => {
                b5f_51e7(h);
                return;
            }
            0x51F0 => {
                b5f_51f0(h);
                return;
            }
            0x51F9 => {
                b5f_51f9(h);
                return;
            }
            0x5202 => {
                b5f_5202(h);
                return;
            }
            0x520B => {
                b5f_520b(h);
                return;
            }
            0x5214 => {
                b5f_5214(h);
                return;
            }
            0x521D => {
                b5f_521d(h);
                return;
            }
            0x522A => {
                b5f_522a(h);
                return;
            }
            0x5237 => {
                b5f_5237(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$51DD`: writes `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_51dd(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xFFB7, h.a);
    h.wr(0xFFBB, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$51E7`: writes `$FFB7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_51e7(h: &mut Home) {
    h.a = 0xFE;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$51F0`: writes `$FFB7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_51f0(h: &mut Home) {
    h.a = 0x02;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$51F9`: writes `$FFB7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_51f9(h: &mut Home) {
    h.a = 0xFC;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$5202`: writes `$FFB7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5202(h: &mut Home) {
    h.a = 0x04;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$520B`: writes `$FFB7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_520b(h: &mut Home) {
    h.a = 0xF8;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$5214`: writes `$FFB7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5214(h: &mut Home) {
    h.a = 0x08;
    h.wr(0xFFB7, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$521D`: writes `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_521d(h: &mut Home) {
    h.a = 0xF8;
    h.wr(0xFFB7, h.a);
    h.a = 0x02;
    h.wr(0xFFBB, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$522A`: writes `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_522a(h: &mut Home) {
    h.a = 0x08;
    h.wr(0xFFB7, h.a);
    h.a = 0x02;
    h.wr(0xFFBB, h.a);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$5237`: writes `$DA82`, `$DA84`, `$FFB7`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5237(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xFFB7, h.a);
    h.wr(0xFFBB, h.a);
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
}

/// `$5F:$5246` (also entered at `$5F:$52C8`): reads `$C863`, `$DA84`, `$DB88`; writes `$DA82`, `$DA84`, `$DA85`; dispatches through `rst $00` jump tables of 5 entries; calls home routines `$00:$2FA5`; calls `$5F:$5279`, `$5F:$529F`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5246(h: &mut Home) {
    let mut pc: u16 = 0x5246;
    loop {
        match pc {
            0x5246 => {
                h.a = h.rd(0xC863);
                h.b = h.a;
                h.a = h.rd(0xDB88);
                h.cp(0x07);
                if !h.carry {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x5251;
            }
            0x5251 => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x5255;
            }
            0x5255 => {
                let v = h.b;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x525F;
                    continue;
                }
                pc = 0x5259;
            }
            0x5259 => {
                h.cp(0x04);
                if h.carry {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x525D;
            }
            0x525D => {
                pc = 0x5263;
                continue;
            }
            0x525F => {
                h.cp(0x04);
                if !h.carry {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x5263;
            }
            0x5263 => {
                h.a = h.rd(0xDB88);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x52C8;
                    continue;
                }
                pc = 0x526B;
            }
            0x526B => {
                h.a = h.rd(0xDA84);
                h.set_hl(0x526F);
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
            0x52C8 => {
                h.a = 0x01;
                h.wr(0xDA82, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA84, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA85, h.a);
                return;
            }
            0x5279 => {
                b5f_5279(h);
                return;
            }
            0x529F => {
                b5f_529f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5279`: writes `$DA85`; calls `$5F:$4E1F`, `$5F:$4E80`, `$5F:$50F4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5279(h: &mut Home) {
    h.a = 0x06;
    h.wr(0xDA85, h.a);
    b5f_4e80(h);
    h.set_hl(0x50FF);
    b5f_50f4(h);
    h.set_de(0x9800);
    let v = h.de();
    h.add_hl(v);
    h.e = h.l;
    h.d = h.h;
    h.a = 0x03;
    h.set_hl(0x5109);
    b5f_50f4(h);
    h.c = 0x06;
    b5f_4e1f(h);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$529F`: reads `$DB88`; writes `$DA85`; calls `$5F:$4E1F`, `$5F:$4E80`, `$5F:$50F4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_529f(h: &mut Home) {
    h.a = 0x06;
    h.wr(0xDA85, h.a);
    b5f_4e80(h);
    h.set_hl(0x50FF);
    b5f_50f4(h);
    h.set_de(0x9800);
    let v = h.de();
    h.add_hl(v);
    h.e = h.l;
    h.d = h.h;
    h.a = h.rd(0xDB88);
    h.and(0x03);
    h.set_hl(0x5109);
    b5f_50f4(h);
    h.c = 0x06;
    b5f_4e1f(h);
    h.set_hl(0xDA84);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$5F:$52C8`: writes `$DA82`, `$DA84`, `$DA85`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_52c8(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA84, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDA85, h.a);
}

/// `$5F:$52D6`: reads `$D9EC`, `$D9ED`, `$DB8A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_52d6(h: &mut Home) {
    let mut pc: u16 = 0x52D6;
    loop {
        match pc {
            0x52D6 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x3B);
                if h.zero {
                    pc = 0x52E4;
                    continue;
                }
                pc = 0x52DD;
            }
            0x52DD => {
                h.cp(0x3C);
                if h.zero {
                    pc = 0x52E4;
                    continue;
                }
                pc = 0x52E1;
            }
            0x52E1 => {
                h.cp(0x3E);
                if !h.zero {
                    return;
                }
                pc = 0x52E4;
            }
            0x52E4 => {
                h.a = h.rd(0xD9EC);
                h.cp(0x07);
                if !h.zero {
                    return;
                }
                pc = 0x52EA;
            }
            0x52EA => {
                h.a = h.rd(0xD9ED);
                h.cp(0x04);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5441`: calls `$5F:$5591`, `$5F:$559B`, `$5F:$55A7`, `$5F:$55B1`, `$5F:$55CC`, `$5F:$55CD`, `$5F:$55D6`, `$5F:$55DF` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5441(h: &mut Home) {
    h.c = h.a;
    h.b = 0x00;
    h.set_hl(0x58BD);
    let v = h.bc();
    h.add_hl(v);
    let v = h.bc();
    h.add_hl(v);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
    match h.hl() {
        0x5591 => b5f_5591(h),
        0x559B => b5f_559b(h),
        0x55A7 => b5f_55a7(h),
        0x55B1 => b5f_55b1(h),
        0x55CC => b5f_55cc(h),
        0x55CD => b5f_55cd(h),
        0x55D6 => b5f_55d6(h),
        0x55DF => b5f_55df(h),
        0x55E8 => b5f_55e8(h),
        0x55F1 => b5f_55f1(h),
        0x55FA => b5f_55fa(h),
        0x5603 => b5f_5603(h),
        0x560C => b5f_560c(h),
        0x5615 => b5f_5615(h),
        0x561E => b5f_561e(h),
        0x5627 => b5f_5627(h),
        _ => h.call_out(h.hl()),
    }
}

/// `$5F:$544E`: reads `$C863`, `$DB88`, `$DB89`, `$DB8A`; writes `$DB53`, `$DB54`; calls `$5F:$5B8F`, `$5F:$5BA3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_544e(h: &mut Home) {
    let mut pc: u16 = 0x544E;
    loop {
        match pc {
            0x544E => {
                h.a = h.rd(0xDB8A);
                h.cp(0x1A);
                if h.carry {
                    pc = 0x54C3;
                    continue;
                }
                pc = 0x5455;
            }
            0x5455 => {
                h.cp(0x1C);
                if h.carry {
                    pc = 0x5461;
                    continue;
                }
                pc = 0x5459;
            }
            0x5459 => {
                h.cp(0x29);
                if h.zero {
                    pc = 0x5461;
                    continue;
                }
                pc = 0x545D;
            }
            0x545D => {
                h.cp(0x76);
                if !h.zero {
                    pc = 0x54C3;
                    continue;
                }
                pc = 0x5461;
            }
            0x5461 => {
                b5f_5b8f(h);
                if h.carry {
                    pc = 0x54C3;
                    continue;
                }
                pc = 0x5466;
            }
            0x5466 => {
                h.set_hl(0xDB74);
                h.a = h.rd(0xC863);
                h.and(0x02);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.xor(0x01);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB53, h.a);
                h.a = h.rd(h.hl());
                h.cp(0x01);
                if h.zero {
                    pc = 0x54B3;
                    continue;
                }
                pc = 0x5481;
            }
            0x5481 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x549D;
                    continue;
                }
                pc = 0x5485;
            }
            0x5485 => {
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x54B3;
                    continue;
                }
                pc = 0x548E;
            }
            0x548E => {
                if h.carry {
                    pc = 0x5499;
                    continue;
                }
                pc = 0x5490;
            }
            0x5490 => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x5495;
            }
            0x5495 => {
                h.a = 0x06;
                pc = 0x54BF;
                continue;
            }
            0x5499 => {
                h.a = 0x04;
                pc = 0x54BF;
                continue;
            }
            0x549D => {
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x54A7;
            }
            0x54A7 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x54AF;
                    continue;
                }
                pc = 0x54AB;
            }
            0x54AB => {
                h.a = 0x02;
                pc = 0x54BF;
                continue;
            }
            0x54AF => {
                h.a = 0x03;
                pc = 0x54BF;
                continue;
            }
            0x54B3 => {
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x54BD;
            }
            0x54BD => {
                h.a = 0x01;
                pc = 0x54BF;
            }
            0x54BF => {
                h.wr(0xDB54, h.a);
                return;
            }
            0x54C3 => {
                b5f_5b8f(h);
                if !h.carry {
                    pc = 0x5529;
                    continue;
                }
                pc = 0x54C8;
            }
            0x54C8 => {
                h.set_hl(0xDB74);
                h.a = h.rd(0xC863);
                h.and(0x02);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.xor(0x01);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB53, h.a);
                h.a = h.rd(h.hl());
                h.cp(0x01);
                if h.zero {
                    pc = 0x5513;
                    continue;
                }
                pc = 0x54E3;
            }
            0x54E3 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x54FE;
                    continue;
                }
                pc = 0x54E7;
            }
            0x54E7 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5513;
                    continue;
                }
                pc = 0x54F0;
            }
            0x54F0 => {
                if h.carry {
                    pc = 0x54FA;
                    continue;
                }
                pc = 0x54F2;
            }
            0x54F2 => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x54F6;
            }
            0x54F6 => {
                h.a = 0x06;
                pc = 0x551F;
                continue;
            }
            0x54FA => {
                h.a = 0x04;
                pc = 0x551F;
                continue;
            }
            0x54FE => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x550F;
                    continue;
                }
                pc = 0x5507;
            }
            0x5507 => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x550B;
            }
            0x550B => {
                h.a = 0x02;
                pc = 0x551F;
                continue;
            }
            0x550F => {
                h.a = 0x03;
                pc = 0x551F;
                continue;
            }
            0x5513 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x551D;
            }
            0x551D => {
                h.a = 0x01;
                pc = 0x551F;
            }
            0x551F => {
                h.wr(0xDB54, h.a);
                return;
            }
            0x5523 => {
                h.a = 0x08;
                h.wr(0xDB54, h.a);
                return;
            }
            0x5529 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x5532;
            }
            0x5532 => {
                b5f_5ba3(h);
                if !h.carry {
                    pc = 0x54C8;
                    continue;
                }
                pc = 0x5537;
            }
            0x5537 => {
                h.set_hl(0xDB74);
                h.a = h.rd(0xC863);
                h.and(0x02);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDB53, h.a);
                h.a = h.rd(h.hl());
                h.cp(0x01);
                if h.zero {
                    pc = 0x5583;
                    continue;
                }
                pc = 0x5550;
            }
            0x5550 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x556D;
                    continue;
                }
                pc = 0x5554;
            }
            0x5554 => {
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x5583;
                    continue;
                }
                pc = 0x555D;
            }
            0x555D => {
                if h.carry {
                    pc = 0x5569;
                    continue;
                }
                pc = 0x555F;
            }
            0x555F => {
                h.and(0x03);
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x5565;
            }
            0x5565 => {
                h.a = 0x06;
                pc = 0x551F;
                continue;
            }
            0x5569 => {
                h.a = 0x04;
                pc = 0x551F;
                continue;
            }
            0x556D => {
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.cp(0x01);
                if h.zero {
                    pc = 0x557F;
                    continue;
                }
                pc = 0x5576;
            }
            0x5576 => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x557B;
            }
            0x557B => {
                h.a = 0x02;
                pc = 0x551F;
                continue;
            }
            0x557F => {
                h.a = 0x03;
                pc = 0x551F;
                continue;
            }
            0x5583 => {
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5523;
                    continue;
                }
                pc = 0x558D;
            }
            0x558D => {
                h.a = 0x01;
                pc = 0x551F;
                continue;
            }
            _ => return,
        }
    }
}

/// `$5F:$5591` (also entered at `$5F:$55CC`): writes `$DA80`, `$DD68`; calls home routines `$00:$3103`; calls `$5F:$544E`, `$5F:$5630`, `$5F:$5696`; hands off to `$3103`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5591(h: &mut Home) {
    let mut pc: u16 = 0x5591;
    loop {
        match pc {
            0x5591 => {
                b5f_544e(h);
                h.a = 0x01;
                h.wr(0xDD68, h.a);
                pc = 0x55BB;
                continue;
            }
            0x55BB => {
                b5f_5630(h);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x55C1;
            }
            0x55C1 => {
                b5f_5696(h);
                h.call_out(0x3103);
                h.a = 0x01;
                h.wr(0xDA80, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$559B` (also entered at `$5F:$55CC`): writes `$DA80`, `$DB54`, `$DD68`; calls home routines `$00:$3103`; calls `$5F:$5630`, `$5F:$5696`; hands off to `$3103`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_559b(h: &mut Home) {
    let mut pc: u16 = 0x559B;
    loop {
        match pc {
            0x559B => {
                h.a = 0x01;
                h.wr(0xDB54, h.a);
                h.a = 0x01;
                h.wr(0xDD68, h.a);
                pc = 0x55BB;
                continue;
            }
            0x55BB => {
                b5f_5630(h);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x55C1;
            }
            0x55C1 => {
                b5f_5696(h);
                h.call_out(0x3103);
                h.a = 0x01;
                h.wr(0xDA80, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$55A7` (also entered at `$5F:$55CC`): writes `$DA80`, `$DD68`; calls home routines `$00:$3103`; calls `$5F:$544E`, `$5F:$5630`, `$5F:$5696`; hands off to `$3103`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55a7(h: &mut Home) {
    let mut pc: u16 = 0x55A7;
    loop {
        match pc {
            0x55A7 => {
                b5f_544e(h);
                h.a = 0x02;
                h.wr(0xDD68, h.a);
                pc = 0x55BB;
                continue;
            }
            0x55BB => {
                b5f_5630(h);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x55C1;
            }
            0x55C1 => {
                b5f_5696(h);
                h.call_out(0x3103);
                h.a = 0x01;
                h.wr(0xDA80, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$55B1` (also entered at `$5F:$55CC`): writes `$DA80`, `$DB54`, `$DD68`; calls home routines `$00:$3103`; calls `$5F:$5630`, `$5F:$5696`; hands off to `$3103`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55b1(h: &mut Home) {
    let mut pc: u16 = 0x55B1;
    loop {
        match pc {
            0x55B1 => {
                h.a = 0x00;
                h.wr(0xDB54, h.a);
                h.a = 0x00;
                h.wr(0xDD68, h.a);
                b5f_5630(h);
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x55C1;
            }
            0x55C1 => {
                b5f_5696(h);
                h.call_out(0x3103);
                h.a = 0x01;
                h.wr(0xDA80, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$55CC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55cc(_h: &mut Home) {}

/// `$5F:$55CD`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55cd(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x04;
    h.wr(0xDA83, h.a);
}

/// `$5F:$55D6`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55d6(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x05;
    h.wr(0xDA83, h.a);
}

/// `$5F:$55DF`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55df(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x06;
    h.wr(0xDA83, h.a);
}

/// `$5F:$55E8`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55e8(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x07;
    h.wr(0xDA83, h.a);
}

/// `$5F:$55F1`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55f1(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x08;
    h.wr(0xDA83, h.a);
}

/// `$5F:$55FA`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_55fa(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x09;
    h.wr(0xDA83, h.a);
}

/// `$5F:$5603`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5603(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x0A;
    h.wr(0xDA83, h.a);
}

/// `$5F:$560C`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_560c(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x0B;
    h.wr(0xDA83, h.a);
}

/// `$5F:$5615`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5615(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x0C;
    h.wr(0xDA83, h.a);
}

/// `$5F:$561E`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_561e(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x03;
    h.wr(0xDA83, h.a);
}

/// `$5F:$5627`: writes `$DA83`; calls `$5F:$4A60`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5627(h: &mut Home) {
    b5f_4a60(h);
    h.a = 0x0D;
    h.wr(0xDA83, h.a);
}

/// `$5F:$5630`: reads `$DB88`, `$DB8A`; writes `$DA81`; calls `$5F:$5B8F`, `$5F:$5BA3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5630(h: &mut Home) {
    let mut pc: u16 = 0x5630;
    loop {
        match pc {
            0x5630 => {
                h.a = h.rd(0xDB88);
                h.cp(0x10);
                if h.zero {
                    pc = 0x5649;
                    continue;
                }
                pc = 0x5637;
            }
            0x5637 => {
                b5f_5b8f(h);
                if h.carry {
                    pc = 0x563E;
                    continue;
                }
                pc = 0x563C;
            }
            0x563C => {
                pc = 0x565F;
                continue;
            }
            0x563E => {
                b5f_5ba3(h);
                if !h.carry {
                    pc = 0x564E;
                    continue;
                }
                pc = 0x5643;
            }
            0x5643 => {
                h.a = 0xFF;
                h.wr(0xDA81, h.a);
                return;
            }
            0x5649 => {
                b5f_5ba3(h);
                if h.carry {
                    pc = 0x5690;
                    continue;
                }
                pc = 0x564E;
            }
            0x564E => {
                h.a = h.rd(0xDB8A);
                h.set_de(0x56ED);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.wr(0xDA81, h.a);
                return;
            }
            0x565F => {
                h.a = h.rd(0xDB8A);
                h.cp(0x1A);
                if h.zero {
                    pc = 0x567F;
                    continue;
                }
                pc = 0x5666;
            }
            0x5666 => {
                h.cp(0x1B);
                if h.zero {
                    pc = 0x567F;
                    continue;
                }
                pc = 0x566A;
            }
            0x566A => {
                h.cp(0x80);
                if h.zero {
                    pc = 0x567F;
                    continue;
                }
                pc = 0x566E;
            }
            0x566E => {
                h.cp(0x29);
                if h.zero {
                    pc = 0x567F;
                    continue;
                }
                pc = 0x5672;
            }
            0x5672 => {
                h.cp(0xD5);
                if h.zero {
                    pc = 0x567F;
                    continue;
                }
                pc = 0x5676;
            }
            0x5676 => {
                h.cp(0xAA);
                if h.zero {
                    pc = 0x567F;
                    continue;
                }
                pc = 0x567A;
            }
            0x567A => {
                b5f_5ba3(h);
                if h.carry {
                    pc = 0x5690;
                    continue;
                }
                pc = 0x567F;
            }
            0x567F => {
                h.a = h.rd(0xDB8A);
                h.set_de(0x57D5);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.wr(0xDA81, h.a);
                return;
            }
            0x5690 => {
                h.a = 0xFF;
                h.wr(0xDA81, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5696`: reads `$DAA4`; writes `$D7B4`, `$D7B5`, `$DD62`, `$DD63`, `$DD64`; calls `$5F:$56B9`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5696(h: &mut Home) {
    b5f_56b9(h);
    h.a = h.rd(0xDAA4);
    h.wr(0xDD64, h.a);
    h.a = 0x60;
    h.wr(0xDD63, h.a);
    h.a = 0x00;
    h.wr(0xDD62, h.a);
    h.set_hl(0xDD62);
    h.a = h.l;
    h.wr(0xD7B4, h.a);
    h.a = h.h;
    h.wr(0xD7B5, h.a);
    h.set_hl(0x0200);
    h.call_out(0x0010);
}

/// `$5F:$56B9`: reads `$DB88`, `$DB8A`; writes `$DAA4`; calls `$5F:$5B8F`, `$5F:$5BA3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_56b9(h: &mut Home) {
    let mut pc: u16 = 0x56B9;
    loop {
        match pc {
            0x56B9 => {
                h.a = h.rd(0xDB88);
                h.cp(0x10);
                if h.zero {
                    pc = 0x56C7;
                    continue;
                }
                pc = 0x56C0;
            }
            0x56C0 => {
                b5f_5b8f(h);
                if h.carry {
                    pc = 0x56C7;
                    continue;
                }
                pc = 0x56C5;
            }
            0x56C5 => {
                pc = 0x56DC;
                continue;
            }
            0x56C7 => {
                b5f_5ba3(h);
                if h.carry {
                    return;
                }
                pc = 0x56CB;
            }
            0x56CB => {
                h.a = h.rd(0xDB8A);
                h.set_hl(0x56ED);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDAA4, h.a);
                return;
            }
            0x56DC => {
                h.a = h.rd(0xDB8A);
                h.set_hl(0x57D5);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xDAA4, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5B8F`: reads `$C863`, `$DB88`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5b8f(h: &mut Home) {
    let mut pc: u16 = 0x5B8F;
    loop {
        match pc {
            0x5B8F => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5B9C;
                    continue;
                }
                pc = 0x5B96;
            }
            0x5B96 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                return;
            }
            0x5B9C => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5BA3`: reads `$C863`, `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5ba3(h: &mut Home) {
    let mut pc: u16 = 0x5BA3;
    loop {
        match pc {
            0x5BA3 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5BB0;
                    continue;
                }
                pc = 0x5BAA;
            }
            0x5BAA => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                return;
            }
            0x5BB0 => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5BB7`: writes `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$C8DA`, `$D9F8`, `$D9F9`, `$DA82` ...; calls home routines `$00:$125D`, `$00:$1264`, `$00:$12C7`, `$00:$14CF`, `$00:$1688`; calls `$5F:$4263`, `$5F:$5ECC`, `$5F:$5F58`, `$5F:$5F86`, `$5F:$5FA5`, `$5F:$5FBC`, `$5F:$5FDB`; hands off to `$11CB`, `$125D`, `$1264`, `$14CF`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5bb7(h: &mut Home) {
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
    h.call_out(0x1264);
    h.set_hl(0xC817);
    h.wr(h.hl(), 0x00);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), 0x00);
    h.set_hl(0x0801);
    h.call_out(0x0010);
    h.a = 0xE0;
    h.set_hl(0xC500);
    h.set_bc(0x0240);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xDA82);
    h.set_bc(0x0006);
    dispatch_home("fill_bc", h);
    h.set_de(0xFF00);
    h.set_hl(0x9000);
    h.set_bc(0x0120);
    b5f_5ecc(h);
    h.set_de(0x6093);
    h.set_hl(0xC500);
    b5f_4263(h);
    h.set_de(0x60FE);
    h.set_hl(0xC500);
    b5f_4263(h);
    h.set_de(0x6169);
    h.set_hl(0xC500);
    b5f_4263(h);
    h.set_de(0x2E00);
    h.set_hl(0x8D00);
    h.call_out(0x14CF);
    h.set_hl(0x6195);
    h.set_de(0x8B90);
    b5f_5f58(h);
    h.set_hl(0x61AD);
    h.set_de(0x8AB0);
    b5f_5f58(h);
    b5f_5f86(h);
    b5f_5fa5(h);
    b5f_5fbc(h);
    b5f_5fdb(h);
    h.a = 0xFC;
    h.call_out(0x1688);
    h.set_hl(0x9800);
    h.a = h.l;
    h.wr(0xD9F8, h.a);
    h.a = h.h;
    h.wr(0xD9F9, h.a);
    h.set_hl(0x5005);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xDD68, h.a);
    h.a = 0x01;
    h.wr(0xDB54, h.a);
    h.a = 0x01;
    h.wr(0xDA82, h.a);
    h.a = 0x03;
    h.wr(0xC8DA, h.a);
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
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    h.call_out(0x125D);
    h.a = 0x03;
    h.call_out(0x11CB);
}

/// `$5F:$5C8D`: reads `$C850`, `$C8DA`, `$DA82`, `$DA83`, `$DD62`; dispatches through `rst $00` jump tables of 4, 4 entries; calls `$5F:$5CB3`, `$5F:$5CD3`, `$5F:$5CEF`, `$5F:$5D0A`, `$5F:$5EE0`, `$5F:$5EF4`, `$5F:$5F0B`, `$5F:$5F1F` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5c8d(h: &mut Home) {
    let mut pc: u16 = 0x5C8D;
    loop {
        match pc {
            0x5C8D => {
                h.a = h.rd(0xDA83);
                h.cp(0x09);
                if !h.zero {
                    pc = 0x5C9B;
                    continue;
                }
                pc = 0x5C94;
            }
            0x5C94 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5EC1;
                    continue;
                }
                pc = 0x5C9B;
            }
            0x5C9B => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5CA0;
            }
            0x5CA0 => {
                h.a = h.rd(0xDD62);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5EA3;
                    continue;
                }
                pc = 0x5CA7;
            }
            0x5CA7 => {
                h.a = h.rd(0xC8DA);
                h.set_hl(0x5CAB);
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
            0x5EA3 => {
                h.a = h.rd(0xDD62);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5EB5;
                    continue;
                }
                pc = 0x5EA9;
            }
            0x5EA9 => {
                b5f_5ffa(h);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                h.a = h.rd(0xDD62);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5EB5;
            }
            0x5EB5 => {
                h.a = h.rd(0xC8DA);
                h.set_hl(0x5EB9);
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
            0x5EC1 => {
                h.set_hl(0x5F05);
                h.call_out(0x0010);
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5ECA;
            }
            0x5ECA => {
                b5f_5f1f(h);
                return;
            }
            0x5CB3 => {
                b5f_5cb3(h);
                return;
            }
            0x5CD3 => {
                b5f_5cd3(h);
                return;
            }
            0x5CEF => {
                b5f_5cef(h);
                return;
            }
            0x5D0A => {
                b5f_5d0a(h);
                return;
            }
            0x5EE0 => {
                b5f_5ee0(h);
                return;
            }
            0x5EF4 => {
                b5f_5ef4(h);
                return;
            }
            0x5F0B => {
                b5f_5f0b(h);
                return;
            }
            0x5F1F => {
                b5f_5f1f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5CB3` (also entered at `$5F:$5E27`): reads `$C846`, `$C8DA`, `$C8DB`, `$DAA4`; writes `$C81E`, `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C8DA`, `$C8DB`, `$D7B4` ...; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$1577`, `$00:$1688`; calls `$5F:$5EE0`, `$5F:$5EF4`, `$5F:$5F0B`, `$5F:$5F1F`, `$5F:$5F36`, `$5F:$5F86`, `$5F:$6014`; hands off to `$1577`, `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5cb3(h: &mut Home) {
    let mut pc: u16 = 0x5CB3;
    loop {
        match pc {
            0x5CB3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5DD7;
                    continue;
                }
                pc = 0x5CBB;
            }
            0x5CBB => {
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5E3E;
                    continue;
                }
                pc = 0x5CC0;
            }
            0x5CC0 => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x5D75;
                    continue;
                }
                pc = 0x5CC5;
            }
            0x5CC5 => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5D61;
                    continue;
                }
                pc = 0x5CCA;
            }
            0x5CCA => {
                let v = h.a;
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x5D4C;
                    continue;
                }
                pc = 0x5CCE;
            }
            0x5CCE => {
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x5D36;
                    continue;
                }
                pc = 0x5CD2;
            }
            0x5CD2 => {
                return;
            }
            0x5D36 => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.a = h.rd(0xC8DB);
                h.cp(0x2D);
                if h.carry {
                    pc = 0x5D48;
                    continue;
                }
                pc = 0x5D44;
            }
            0x5D44 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DB, h.a);
                pc = 0x5D48;
            }
            0x5D48 => {
                b5f_5f86(h);
                return;
            }
            0x5D4C => {
                h.a = h.rd(0xC8DB);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DB, h.a);
                h.a = h.rd(0xC8DB);
                h.cp(0x2D);
                if h.carry {
                    pc = 0x5D48;
                    continue;
                }
                pc = 0x5D5A;
            }
            0x5D5A => {
                h.a = 0x2C;
                h.wr(0xC8DB, h.a);
                pc = 0x5D48;
                continue;
            }
            0x5D61 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DA);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5D88;
                    continue;
                }
                pc = 0x5D6F;
            }
            0x5D6F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DA, h.a);
                pc = 0x5D88;
                continue;
            }
            0x5D75 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DA);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5D88;
                    continue;
                }
                pc = 0x5D83;
            }
            0x5D83 => {
                h.a = 0x03;
                h.wr(0xC8DA, h.a);
                pc = 0x5D88;
            }
            0x5D88 => {
                h.set_hl(0x5D89);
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
            0x5DD7 => {
                h.a = h.rd(0xC8DB);
                h.set_hl(0x61EE);
                h.c = h.a;
                h.b = 0x00;
                let v = h.bc();
                h.add_hl(v);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.set_hl(0x8000);
                h.call_out(0x1577);
                h.a = h.rd(0xC8DB);
                h.wr(0xC81E, h.a);
                h.set_hl(0x170D);
                h.call_out(0x0010);
                h.set_hl(0x1708);
                h.call_out(0x0010);
                h.a = h.rd(0xC8DB);
                h.wr(0xDAA4, h.a);
                h.a = h.rd(0xC8DB);
                h.wr(0xDA81, h.a);
                h.a = h.rd(0xDAA4);
                h.wr(0xDD64, h.a);
                h.a = 0x60;
                h.wr(0xDD63, h.a);
                h.a = 0x00;
                h.wr(0xDD62, h.a);
                h.set_hl(0xDD62);
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                b5f_6014(h);
                h.set_hl(0xC6CD);
                b5f_5f36(h);
                b5f_5f36(h);
                b5f_5f36(h);
                h.set_hl(0xC56D);
                b5f_5f36(h);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                return;
            }
            0x5E3E => {
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = 0x07;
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
            0x5EE0 => {
                b5f_5ee0(h);
                return;
            }
            0x5EF4 => {
                b5f_5ef4(h);
                return;
            }
            0x5F0B => {
                b5f_5f0b(h);
                return;
            }
            0x5F1F => {
                b5f_5f1f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5CD3`: reads `$C846`, `$C8DA`, `$C8DC`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C8DA`, `$C8DC`; dispatches through `rst $00` jump tables of 2, 4 entries; calls home routines `$00:$1688`; calls `$5F:$5EE0`, `$5F:$5EF4`, `$5F:$5F0B`, `$5F:$5F1F`, `$5F:$5FA5`, `$5F:$606D`, `$5F:$607A`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5cd3(h: &mut Home) {
    let mut pc: u16 = 0x5CD3;
    loop {
        match pc {
            0x5CD3 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5E3E;
                    continue;
                }
                pc = 0x5CDB;
            }
            0x5CDB => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x5D75;
                    continue;
                }
                pc = 0x5CE0;
            }
            0x5CE0 => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5D61;
                    continue;
                }
                pc = 0x5CE4;
            }
            0x5CE4 => {
                let v = h.a;
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x5D91;
                    continue;
                }
                pc = 0x5CE9;
            }
            0x5CE9 => {
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x5D91;
                    continue;
                }
                pc = 0x5CEE;
            }
            0x5CEE => {
                return;
            }
            0x5D61 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DA);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5D88;
                    continue;
                }
                pc = 0x5D6F;
            }
            0x5D6F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DA, h.a);
                pc = 0x5D88;
                continue;
            }
            0x5D75 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DA);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5D88;
                    continue;
                }
                pc = 0x5D83;
            }
            0x5D83 => {
                h.a = 0x03;
                h.wr(0xC8DA, h.a);
                pc = 0x5D88;
            }
            0x5D88 => {
                h.set_hl(0x5D89);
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
            0x5D91 => {
                h.a = h.rd(0xC8DC);
                h.xor(0x01);
                h.wr(0xC8DC, h.a);
                b5f_5fa5(h);
                h.a = h.rd(0xC8DC);
                h.set_hl(0x5DA0);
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
            0x5E3E => {
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = 0x07;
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
            0x5EE0 => {
                b5f_5ee0(h);
                return;
            }
            0x5EF4 => {
                b5f_5ef4(h);
                return;
            }
            0x5F0B => {
                b5f_5f0b(h);
                return;
            }
            0x5F1F => {
                b5f_5f1f(h);
                return;
            }
            0x606D => {
                b5f_606d(h);
                return;
            }
            0x607A => {
                b5f_607a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5CEF`: reads `$C846`, `$C8DA`, `$C8DC`, `$C8DD`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C8DA`, `$C8DD`; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$1688`; calls `$5F:$5EE0`, `$5F:$5EF4`, `$5F:$5F0B`, `$5F:$5F1F`, `$5F:$5FBC`, `$5F:$607A`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5cef(h: &mut Home) {
    let mut pc: u16 = 0x5CEF;
    loop {
        match pc {
            0x5CEF => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5E3E;
                    continue;
                }
                pc = 0x5CF7;
            }
            0x5CF7 => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x5D75;
                    continue;
                }
                pc = 0x5CFB;
            }
            0x5CFB => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5D61;
                    continue;
                }
                pc = 0x5CFF;
            }
            0x5CFF => {
                let v = h.a;
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x5DC2;
                    continue;
                }
                pc = 0x5D04;
            }
            0x5D04 => {
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x5DA4;
                    continue;
                }
                pc = 0x5D09;
            }
            0x5D09 => {
                return;
            }
            0x5D61 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DA);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5D88;
                    continue;
                }
                pc = 0x5D6F;
            }
            0x5D6F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DA, h.a);
                pc = 0x5D88;
                continue;
            }
            0x5D75 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DA);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5D88;
                    continue;
                }
                pc = 0x5D83;
            }
            0x5D83 => {
                h.a = 0x03;
                h.wr(0xC8DA, h.a);
                pc = 0x5D88;
            }
            0x5D88 => {
                h.set_hl(0x5D89);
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
            0x5DA4 => {
                h.a = h.rd(0xC8DD);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DD, h.a);
                h.a = h.rd(0xC8DD);
                h.cp(0xD8);
                if h.carry {
                    pc = 0x5DB6;
                    continue;
                }
                pc = 0x5DB2;
            }
            0x5DB2 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DD, h.a);
                pc = 0x5DB6;
            }
            0x5DB6 => {
                b5f_5fbc(h);
                h.a = h.rd(0xC8DC);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5DBE;
            }
            0x5DBE => {
                b5f_607a(h);
                return;
            }
            0x5DC2 => {
                h.a = h.rd(0xC8DD);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DD, h.a);
                h.a = h.rd(0xC8DD);
                h.cp(0xD8);
                if h.carry {
                    pc = 0x5DB6;
                    continue;
                }
                pc = 0x5DD0;
            }
            0x5DD0 => {
                h.a = 0xD7;
                h.wr(0xC8DD, h.a);
                pc = 0x5DB6;
                continue;
            }
            0x5E3E => {
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = 0x07;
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
            0x5EE0 => {
                b5f_5ee0(h);
                return;
            }
            0x5EF4 => {
                b5f_5ef4(h);
                return;
            }
            0x5F0B => {
                b5f_5f0b(h);
                return;
            }
            0x5F1F => {
                b5f_5f1f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5D0A`: reads `$C846`, `$C8DA`, `$C8E1`, `$DA82`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C8DA`, `$C8E1`, `$DA83`, `$DB75` ...; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$12C7`, `$00:$1688`; calls `$5F:$5E27`, `$5F:$5EE0`, `$5F:$5EF4`, `$5F:$5F0B`, `$5F:$5F1F`, `$5F:$5FDB`; hands off to `$1688`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5d0a(h: &mut Home) {
    let mut pc: u16 = 0x5D0A;
    loop {
        match pc {
            0x5D0A => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5D30;
                    continue;
                }
                pc = 0x5D10;
            }
            0x5D10 => {
                h.a = h.rd(0xC846);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x5E87;
                    continue;
                }
                pc = 0x5D18;
            }
            0x5D18 => {
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5E3E;
                    continue;
                }
                pc = 0x5D1D;
            }
            0x5D1D => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x5D75;
                    continue;
                }
                pc = 0x5D21;
            }
            0x5D21 => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x5D61;
                    continue;
                }
                pc = 0x5D25;
            }
            0x5D25 => {
                let v = h.a;
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x5E72;
                    continue;
                }
                pc = 0x5D2A;
            }
            0x5D2A => {
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x5E5C;
                    continue;
                }
                pc = 0x5D2F;
            }
            0x5D2F => {
                return;
            }
            0x5D30 => {
                b5f_5e27(h);
                pc = 0x5EC1;
                continue;
            }
            0x5D61 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DA);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5D88;
                    continue;
                }
                pc = 0x5D6F;
            }
            0x5D6F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8DA, h.a);
                pc = 0x5D88;
                continue;
            }
            0x5D75 => {
                h.a = h.rd(0xC8DA);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8DA, h.a);
                h.a = h.rd(0xC8DA);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5D88;
                    continue;
                }
                pc = 0x5D83;
            }
            0x5D83 => {
                h.a = 0x03;
                h.wr(0xC8DA, h.a);
                pc = 0x5D88;
            }
            0x5D88 => {
                h.set_hl(0x5D89);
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
            0x5E3E => {
                h.a = 0x04;
                h.call_out(0x1688);
                h.a = 0x07;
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
            0x5E5C => {
                h.a = h.rd(0xC8E1);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC8E1, h.a);
                h.a = h.rd(0xC8E1);
                h.cp(0x0D);
                if h.carry {
                    pc = 0x5E6E;
                    continue;
                }
                pc = 0x5E6A;
            }
            0x5E6A => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC8E1, h.a);
                pc = 0x5E6E;
            }
            0x5E6E => {
                b5f_5fdb(h);
                return;
            }
            0x5E72 => {
                h.a = h.rd(0xC8E1);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC8E1, h.a);
                h.a = h.rd(0xC8E1);
                h.cp(0x0D);
                if h.carry {
                    pc = 0x5E6E;
                    continue;
                }
                pc = 0x5E80;
            }
            0x5E80 => {
                h.a = 0x0C;
                h.wr(0xC8E1, h.a);
                pc = 0x5E6E;
                continue;
            }
            0x5E87 => {
                h.a = 0x04;
                h.wr(0xDB89, h.a);
                h.a = 0x01;
                h.wr(0xDB75, h.a);
                let v = h.a;
                h.xor(v);
                h.set_hl(0xDA82);
                h.set_bc(0x0006);
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xC8E1);
                h.wr(0xDA83, h.a);
                b5f_5e27(h);
                return;
            }
            0x5EC1 => {
                h.set_hl(0x5F05);
                h.call_out(0x0010);
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5ECA;
            }
            0x5ECA => {
                b5f_5f1f(h);
                return;
            }
            0x5EE0 => {
                b5f_5ee0(h);
                return;
            }
            0x5EF4 => {
                b5f_5ef4(h);
                return;
            }
            0x5F0B => {
                b5f_5f0b(h);
                return;
            }
            0x5F1F => {
                b5f_5f1f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5E27`: calls `$5F:$5F36`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5e27(h: &mut Home) {
    h.set_hl(0xC6CD);
    b5f_5f36(h);
    b5f_5f36(h);
    b5f_5f36(h);
    h.set_hl(0xC56D);
    b5f_5f36(h);
    h.set_hl(0x5005);
    h.call_out(0x0010);
}

/// `$5F:$5ECC`: calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5ecc(h: &mut Home) {
    let mut pc: u16 = 0x5ECC;
    loop {
        match pc {
            0x5ECC => {
                h.call_out(0x1AA6);
                h.a = h.d;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.call_out(0x1AA6);
                h.a = h.e;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x5ECC;
                    continue;
                }
                pc = 0x5EDF;
            }
            0x5EDF => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5EE0`: calls `$5F:$5F33`, `$5F:$5F36`, `$5F:$5F47`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5ee0(h: &mut Home) {
    h.set_hl(0xC6CD);
    b5f_5f47(h);
    b5f_5f33(h);
    h.set_hl(0xC56D);
    b5f_5f36(h);
    h.set_hl(0x5005);
    h.call_out(0x0010);
}

/// `$5F:$5EF4`: calls `$5F:$5F36`, `$5F:$5F47`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5ef4(h: &mut Home) {
    h.set_hl(0xC6CD);
    b5f_5f36(h);
    b5f_5f47(h);
    b5f_5f36(h);
    h.set_hl(0xC56D);
    b5f_5f36(h);
    h.set_hl(0x5005);
    h.call_out(0x0010);
}

/// `$5F:$5F0B`: calls `$5F:$5F33`, `$5F:$5F36`, `$5F:$5F47`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5f0b(h: &mut Home) {
    h.set_hl(0xC6CD);
    b5f_5f33(h);
    b5f_5f47(h);
    h.set_hl(0xC56D);
    b5f_5f36(h);
    h.set_hl(0x5005);
    h.call_out(0x0010);
}

/// `$5F:$5F1F`: calls `$5F:$5F33`, `$5F:$5F36`, `$5F:$5F47`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5f1f(h: &mut Home) {
    h.set_hl(0xC6CD);
    b5f_5f36(h);
    b5f_5f33(h);
    h.set_hl(0xC56D);
    b5f_5f47(h);
    h.set_hl(0x5005);
    h.call_out(0x0010);
}

/// `$5F:$5F33` (also entered at `$5F:$5F36`): calls home routines `$00:$1AA6`; calls `$5F:$5F36`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5f33(h: &mut Home) {
    b5f_5f36(h);
    h.call_out(0x1AA6);
    h.a = 0xE0;
    h.wr(h.hl(), h.a);
    h.a = h.l;
    h.add(0x20);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
}

/// `$5F:$5F36`: calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5f36(h: &mut Home) {
    h.call_out(0x1AA6);
    h.a = 0xE0;
    h.wr(h.hl(), h.a);
    h.a = h.l;
    h.add(0x20);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
}

/// `$5F:$5F47`: calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5f47(h: &mut Home) {
    h.call_out(0x1AA6);
    h.a = 0xE8;
    h.wr(h.hl(), h.a);
    h.a = h.l;
    h.add(0x20);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x00);
    h.h = h.a;
}

/// `$5F:$5F58`: calls home routines `$00:$0D40`; calls `$5F:$5F78`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5f58(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5F58;
    loop {
        match pc {
            0x5F58 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x5F5C;
            }
            0x5F5C => {
                st.push(h.hl());
                st.push(h.de());
                h.set_hl(0xC180);
                st.push(h.de());
                dispatch_home("copy_tile_direct", h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.set_hl(0xC180);
                b5f_5f78(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = 0x10;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                pc = 0x5F58;
                continue;
            }
            _ => return,
        }
    }
}

/// `$5F:$5F78`: calls home routines `$00:$1AA6`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5f78(h: &mut Home) {
    let mut pc: u16 = 0x5F78;
    loop {
        match pc {
            0x5F78 => {
                h.b = 0x10;
                pc = 0x5F7A;
            }
            0x5F7A => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5F7A;
                    continue;
                }
                pc = 0x5F85;
            }
            0x5F85 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$5F86`: reads `$C8DB`; calls `$5F:$5F58`, `$5F:$6248`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5f86(h: &mut Home) {
    h.set_hl(0xC8DE);
    h.a = h.rd(0xC8DB);
    h.and(0xF0);
    b5f_6248(h);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC8DB);
    h.and(0x0F);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xFF;
    h.wr(h.hl(), h.a);
    h.set_de(0x8B40);
    h.set_hl(0xC8DE);
    b5f_5f58(h);
}

/// `$5F:$5FA5`: reads `$C8DC`; calls `$5F:$5F58`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5fa5(h: &mut Home) {
    h.set_hl(0x61B5);
    h.a = h.rd(0xC8DC);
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
    h.set_de(0x8B60);
    b5f_5f58(h);
}

/// `$5F:$5FBC`: reads `$C8DD`; calls `$5F:$5F58`, `$5F:$6248`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5fbc(h: &mut Home) {
    h.set_hl(0xC8DE);
    h.a = h.rd(0xC8DD);
    h.and(0xF0);
    b5f_6248(h);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC8DD);
    h.and(0x0F);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xFF;
    h.wr(h.hl(), h.a);
    h.set_de(0x8B20);
    h.set_hl(0xC8DE);
    b5f_5f58(h);
}

/// `$5F:$5FDB`: reads `$C8E1`; calls `$5F:$5F58`, `$5F:$6248`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5fdb(h: &mut Home) {
    h.set_hl(0xC8DE);
    h.a = h.rd(0xC8E1);
    h.and(0xF0);
    b5f_6248(h);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(0xC8E1);
    h.and(0x0F);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xFF;
    h.wr(h.hl(), h.a);
    h.set_de(0x8A90);
    h.set_hl(0xC8DE);
    b5f_5f58(h);
}

/// `$5F:$5FFA`: reads `$C8DB`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_5ffa(h: &mut Home) {
    let mut pc: u16 = 0x5FFA;
    loop {
        match pc {
            0x5FFA => {
                h.a = h.rd(0xC8DB);
                h.cp(0x0E);
                if h.carry {
                    pc = 0x600A;
                    continue;
                }
                pc = 0x6001;
            }
            0x6001 => {
                h.cp(0x21);
                if h.carry {
                    pc = 0x600F;
                    continue;
                }
                pc = 0x6005;
            }
            0x6005 => {
                h.set_hl(0x5E00);
                h.call_out(0x0010);
                return;
            }
            0x600A => {
                h.set_hl(0x5C00);
                h.call_out(0x0010);
                return;
            }
            0x600F => {
                h.set_hl(0x5D00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$6014`: reads `$C8DB`; writes `$C89C`, `$DB54`, `$DD68`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_6014(h: &mut Home) {
    let mut pc: u16 = 0x6014;
    loop {
        match pc {
            0x6014 => {
                h.set_hl(0xC89B);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xD0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xE0;
                h.wr(h.hl(), h.a);
                h.set_hl(0x61C1);
                h.a = h.rd(0xC8DB);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xC89C, h.a);
                h.a = h.rd(0xC8DB);
                h.cp(0x03);
                if h.zero {
                    pc = 0x6049;
                    continue;
                }
                pc = 0x6035;
            }
            0x6035 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x6049;
                    continue;
                }
                pc = 0x6039;
            }
            0x6039 => {
                h.cp(0x0A);
                if h.zero {
                    pc = 0x6049;
                    continue;
                }
                pc = 0x603D;
            }
            0x603D => {
                h.a = 0x01;
                h.wr(0xDD68, h.a);
                h.a = 0x01;
                h.wr(0xDB54, h.a);
                pc = 0x6053;
                continue;
            }
            0x6049 => {
                h.a = 0x00;
                h.wr(0xDD68, h.a);
                h.a = 0x00;
                h.wr(0xDB54, h.a);
                pc = 0x6053;
            }
            0x6053 => {
                h.a = h.rd(0xC8DB);
                h.cp(0x0E);
                if h.carry {
                    pc = 0x6063;
                    continue;
                }
                pc = 0x605A;
            }
            0x605A => {
                h.cp(0x21);
                if h.carry {
                    pc = 0x6068;
                    continue;
                }
                pc = 0x605E;
            }
            0x605E => {
                h.set_hl(0x5E01);
                h.call_out(0x0010);
                return;
            }
            0x6063 => {
                h.set_hl(0x5C01);
                h.call_out(0x0010);
                return;
            }
            0x6068 => {
                h.set_hl(0x5D01);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$5F:$606D`: calls `$5F:$5ECC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_606d(h: &mut Home) {
    h.set_de(0xFF00);
    h.set_hl(0x9000);
    h.set_bc(0x0120);
    b5f_5ecc(h);
}

/// `$5F:$607A`: reads `$C8DD`; calls home routines `$00:$1577`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_607a(h: &mut Home) {
    h.a = h.rd(0xC8DD);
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

/// `$5F:$6248`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b5f_6248(h: &mut Home) {
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b5f_4017" => b5f_4017(h),
        "b5f_40eb" => b5f_40eb(h),
        "b5f_4104" => b5f_4104(h),
        "b5f_4112" => b5f_4112(h),
        "b5f_4120" => b5f_4120(h),
        "b5f_4163" => b5f_4163(h),
        "b5f_4178" => b5f_4178(h),
        "b5f_41ed" => b5f_41ed(h),
        "b5f_4244" => b5f_4244(h),
        "b5f_424a" => b5f_424a(h),
        "b5f_4263" => b5f_4263(h),
        "b5f_4298" => b5f_4298(h),
        "b5f_431f" => b5f_431f(h),
        "b5f_435e" => b5f_435e(h),
        "b5f_439d" => b5f_439d(h),
        "b5f_43ba" => b5f_43ba(h),
        "b5f_440f" => b5f_440f(h),
        "b5f_442e" => b5f_442e(h),
        "b5f_4439" => b5f_4439(h),
        "b5f_4486" => b5f_4486(h),
        "b5f_44d3" => b5f_44d3(h),
        "b5f_4520" => b5f_4520(h),
        "b5f_4572" => b5f_4572(h),
        "b5f_46b1" => b5f_46b1(h),
        "b5f_46d2" => b5f_46d2(h),
        "b5f_4a60" => b5f_4a60(h),
        "b5f_4b60" => b5f_4b60(h),
        "b5f_4ba5" => b5f_4ba5(h),
        "b5f_4bcb" => b5f_4bcb(h),
        "b5f_4bf4" => b5f_4bf4(h),
        "b5f_4c15" => b5f_4c15(h),
        "b5f_4c2f" => b5f_4c2f(h),
        "b5f_4c3a" => b5f_4c3a(h),
        "b5f_4c5c" => b5f_4c5c(h),
        "b5f_4c6c" => b5f_4c6c(h),
        "b5f_4c7c" => b5f_4c7c(h),
        "b5f_4c95" => b5f_4c95(h),
        "b5f_4cab" => b5f_4cab(h),
        "b5f_4cbe" => b5f_4cbe(h),
        "b5f_4cce" => b5f_4cce(h),
        "b5f_4cf6" => b5f_4cf6(h),
        "b5f_4d0a" => b5f_4d0a(h),
        "b5f_4d14" => b5f_4d14(h),
        "b5f_4d26" => b5f_4d26(h),
        "b5f_4d3c" => b5f_4d3c(h),
        "b5f_4d4f" => b5f_4d4f(h),
        "b5f_4d5f" => b5f_4d5f(h),
        "b5f_4d69" => b5f_4d69(h),
        "b5f_4d86" => b5f_4d86(h),
        "b5f_4da9" => b5f_4da9(h),
        "b5f_4db5" => b5f_4db5(h),
        "b5f_4dcb" => b5f_4dcb(h),
        "b5f_4dde" => b5f_4dde(h),
        "b5f_4dee" => b5f_4dee(h),
        "b5f_4df8" => b5f_4df8(h),
        "b5f_4e1f" => b5f_4e1f(h),
        "b5f_4e3c" => b5f_4e3c(h),
        "b5f_4e80" => b5f_4e80(h),
        "b5f_4ed5" => b5f_4ed5(h),
        "b5f_4f14" => b5f_4f14(h),
        "b5f_4f21" => b5f_4f21(h),
        "b5f_4f2e" => b5f_4f2e(h),
        "b5f_4f39" => b5f_4f39(h),
        "b5f_4f49" => b5f_4f49(h),
        "b5f_4f83" => b5f_4f83(h),
        "b5f_4f8f" => b5f_4f8f(h),
        "b5f_4f9b" => b5f_4f9b(h),
        "b5f_4fa7" => b5f_4fa7(h),
        "b5f_4fc5" => b5f_4fc5(h),
        "b5f_4fe8" => b5f_4fe8(h),
        "b5f_5035" => b5f_5035(h),
        "b5f_504f" => b5f_504f(h),
        "b5f_506e" => b5f_506e(h),
        "b5f_50b5" => b5f_50b5(h),
        "b5f_50f4" => b5f_50f4(h),
        "b5f_51a1" => b5f_51a1(h),
        "b5f_51dd" => b5f_51dd(h),
        "b5f_51e7" => b5f_51e7(h),
        "b5f_51f0" => b5f_51f0(h),
        "b5f_51f9" => b5f_51f9(h),
        "b5f_5202" => b5f_5202(h),
        "b5f_520b" => b5f_520b(h),
        "b5f_5214" => b5f_5214(h),
        "b5f_521d" => b5f_521d(h),
        "b5f_522a" => b5f_522a(h),
        "b5f_5237" => b5f_5237(h),
        "b5f_5246" => b5f_5246(h),
        "b5f_5279" => b5f_5279(h),
        "b5f_529f" => b5f_529f(h),
        "b5f_52c8" => b5f_52c8(h),
        "b5f_52d6" => b5f_52d6(h),
        "b5f_5441" => b5f_5441(h),
        "b5f_544e" => b5f_544e(h),
        "b5f_5591" => b5f_5591(h),
        "b5f_559b" => b5f_559b(h),
        "b5f_55a7" => b5f_55a7(h),
        "b5f_55b1" => b5f_55b1(h),
        "b5f_55cc" => b5f_55cc(h),
        "b5f_55cd" => b5f_55cd(h),
        "b5f_55d6" => b5f_55d6(h),
        "b5f_55df" => b5f_55df(h),
        "b5f_55e8" => b5f_55e8(h),
        "b5f_55f1" => b5f_55f1(h),
        "b5f_55fa" => b5f_55fa(h),
        "b5f_5603" => b5f_5603(h),
        "b5f_560c" => b5f_560c(h),
        "b5f_5615" => b5f_5615(h),
        "b5f_561e" => b5f_561e(h),
        "b5f_5627" => b5f_5627(h),
        "b5f_5630" => b5f_5630(h),
        "b5f_5696" => b5f_5696(h),
        "b5f_56b9" => b5f_56b9(h),
        "b5f_5b8f" => b5f_5b8f(h),
        "b5f_5ba3" => b5f_5ba3(h),
        "b5f_5bb7" => b5f_5bb7(h),
        "b5f_5c8d" => b5f_5c8d(h),
        "b5f_5cb3" => b5f_5cb3(h),
        "b5f_5cd3" => b5f_5cd3(h),
        "b5f_5cef" => b5f_5cef(h),
        "b5f_5d0a" => b5f_5d0a(h),
        "b5f_5e27" => b5f_5e27(h),
        "b5f_5ecc" => b5f_5ecc(h),
        "b5f_5ee0" => b5f_5ee0(h),
        "b5f_5ef4" => b5f_5ef4(h),
        "b5f_5f0b" => b5f_5f0b(h),
        "b5f_5f1f" => b5f_5f1f(h),
        "b5f_5f33" => b5f_5f33(h),
        "b5f_5f36" => b5f_5f36(h),
        "b5f_5f47" => b5f_5f47(h),
        "b5f_5f58" => b5f_5f58(h),
        "b5f_5f78" => b5f_5f78(h),
        "b5f_5f86" => b5f_5f86(h),
        "b5f_5fa5" => b5f_5fa5(h),
        "b5f_5fbc" => b5f_5fbc(h),
        "b5f_5fdb" => b5f_5fdb(h),
        "b5f_5ffa" => b5f_5ffa(h),
        "b5f_6014" => b5f_6014(h),
        "b5f_606d" => b5f_606d(h),
        "b5f_607a" => b5f_607a(h),
        "b5f_6248" => b5f_6248(h),
        _ => return false,
    }
    true
}
