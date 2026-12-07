//! Bank `$02` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank02.py` runs each routine against the ROM bytes.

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

/// `$02:$4028`: reads `$D7B4`, `$D7B5`; dispatches through `rst $00` jump tables of 5 entries; calls home routines `$00:$1B2C`; calls `$02:$4096`, `$02:$409C`, `$02:$409F`, `$02:$40B3`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_4028(h: &mut Home) {
    let mut pc: u16 = 0x4028;
    loop {
        match pc {
            0x4028 => {
                h.a = h.rd(0xD7B4);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4038;
            }
            0x4038 => {
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4041;
                    continue;
                }
                pc = 0x403B;
            }
            0x403B => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                return;
            }
            0x4041 => {
                h.a = h.rd(0xD7B4);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b02_40b3(h);
                h.a = h.b;
                h.and(h.c);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4062;
                    continue;
                }
                pc = 0x4057;
            }
            0x4057 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                return;
            }
            0x4062 => {
                h.a = h.c;
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4067;
                    continue;
                }
                pc = 0x4067;
            }
            0x4067 => {
                h.a = h.c;
                h.cp(0xF8);
                if h.carry {
                    pc = 0x4086;
                    continue;
                }
                pc = 0x406C;
            }
            0x406C => {
                h.cp(0xFE);
                if !h.zero {
                    pc = 0x407C;
                    continue;
                }
                pc = 0x4070;
            }
            0x4070 => {
                h.a = h.b;
                h.set_hl(0x4072);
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
            0x407C => {
                h.cp(0xFD);
                if !h.zero {
                    pc = 0x4086;
                    continue;
                }
                pc = 0x4080;
            }
            0x4080 => {
                h.a = h.b;
                h.call_out(0x1B2C);
                pc = 0x4041;
                continue;
            }
            0x4086 => {
                h.a = h.rd(0xD7B4);
                h.add(0x04);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                return;
            }
            0x4096 => {
                b02_4096(h);
                return;
            }
            0x409C => {
                b02_409c(h);
                return;
            }
            0x409F => {
                b02_409f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$4096`: reads `$D7B4`, `$D7B5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_4096(h: &mut Home) {
    let mut pc: u16 = 0x4096;
    loop {
        match pc {
            0x4086 => {
                h.a = h.rd(0xD7B4);
                h.add(0x04);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                return;
            }
            0x4096 => {
                h.set_bc(0xFFFF);
                pc = 0x4086;
                continue;
            }
            _ => return,
        }
    }
}

/// `$02:$409C`: reads `$D7B4`, `$D7B5`; dispatches through `rst $00` jump tables of 5 entries; calls home routines `$00:$1B2C`; calls `$02:$4096`, `$02:$409F`, `$02:$40B3`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_409c(h: &mut Home) {
    let mut pc: u16 = 0x409C;
    loop {
        match pc {
            0x4041 => {
                h.a = h.rd(0xD7B4);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b02_40b3(h);
                h.a = h.b;
                h.and(h.c);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4062;
                    continue;
                }
                pc = 0x4057;
            }
            0x4057 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                return;
            }
            0x4062 => {
                h.a = h.c;
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x4067;
                    continue;
                }
                pc = 0x4067;
            }
            0x4067 => {
                h.a = h.c;
                h.cp(0xF8);
                if h.carry {
                    pc = 0x4086;
                    continue;
                }
                pc = 0x406C;
            }
            0x406C => {
                h.cp(0xFE);
                if !h.zero {
                    pc = 0x407C;
                    continue;
                }
                pc = 0x4070;
            }
            0x4070 => {
                h.a = h.b;
                h.set_hl(0x4072);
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
            0x407C => {
                h.cp(0xFD);
                if !h.zero {
                    pc = 0x4086;
                    continue;
                }
                pc = 0x4080;
            }
            0x4080 => {
                h.a = h.b;
                h.call_out(0x1B2C);
                pc = 0x4041;
                continue;
            }
            0x4086 => {
                h.a = h.rd(0xD7B4);
                h.add(0x04);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                return;
            }
            0x409C => {
                pc = 0x4041;
                continue;
            }
            0x4096 => {
                b02_4096(h);
                return;
            }
            0x409F => {
                b02_409f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$409F`: reads `$D7B4`, `$D7B5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_409f(h: &mut Home) {
    let mut pc: u16 = 0x409F;
    loop {
        match pc {
            0x4095 => {
                return;
            }
            0x409F => {
                h.a = h.rd(0xD7B4);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.adc(0x00);
                h.h = h.a;
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4095;
                continue;
            }
            _ => return,
        }
    }
}

/// `$02:$40B3`: reads `$D7B4`, `$D7B5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_40b3(h: &mut Home) {
    h.a = h.rd(0xD7B4);
    h.c = h.a;
    h.a = h.rd(0xD7B5);
    h.b = h.a;
    h.set_bc(h.bc().wrapping_add(1));
    h.a = h.rd(h.bc());
    let v = h.a;
    h.add(v);
    h.set_hl(0x40E3);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
    h.set_bc(h.bc().wrapping_add(1));
    h.a = h.rd(h.bc());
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
    h.set_bc(h.bc().wrapping_add(1));
    h.a = h.rd(h.bc());
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.c = h.a;
}

/// `$02:$4E9F`: reads `$C88B`; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$1264`, `$00:$1AE1`; calls `$02:$4EBF`, `$02:$4F85`, `$02:$5012`, `$02:$509F`; hands off to `$1264`, `$1AE1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_4e9f(h: &mut Home) {
    let mut pc: u16 = 0x4E9F;
    loop {
        match pc {
            0x4E9F => {
                h.call_out(0x1264);
                h.set_hl(0xC817);
                h.wr(h.hl(), 0x00);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0801);
                h.call_out(0x0010);
                h.a = 0x02;
                h.call_out(0x1AE1);
                h.a = h.rd(0xC88B);
                h.set_hl(0x4EB7);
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
            0x4EBF => {
                b02_4ebf(h);
                return;
            }
            0x4F85 => {
                b02_4f85(h);
                return;
            }
            0x5012 => {
                b02_5012(h);
                return;
            }
            0x509F => {
                b02_509f(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$4EBF`: reads `$C81D`; writes `$C81E`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$FF4F`, `$FFB5`, `$FFB6` ...; calls RAM/HRAM `$FF80`; calls home routines `$00:$122F`, `$00:$12C7`, `$00:$1417`, `$00:$14CF`, `$00:$1688`; calls `$02:$5C6D`; hands off to `$11CB`, `$1688`, `$FF80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_4ebf(h: &mut Home) {
    h.a = 0xFC;
    h.call_out(0x1688);
    h.set_de(0x5B17);
    h.set_hl(0x9000);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x5B18);
    h.set_hl(0x8600);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x5B19);
    h.set_hl(0x8640);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x5B1A);
    h.set_hl(0x8670);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x2F00);
    h.set_hl(0x8800);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x310D);
    h.set_hl(0x8A00);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x310E);
    h.set_hl(0x8B00);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x3110);
    h.set_hl(0x8C00);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x6DF0);
    h.set_hl(0x9800);
    b02_5c6d(h);
    h.set_de(0x7092);
    h.set_hl(0x9C00);
    b02_5c6d(h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.a = 0x02;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.set_hl(0x1702);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    h.set_de(0x3F04);
    h.set_hl(0x9800);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        dispatch_home("lz_ram_guarded", h);
    }
    h.set_de(0x3F04);
    h.set_hl(0x9C00);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        dispatch_home("lz_ram_guarded", h);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    h.a = 0x70;
    h.wr(0xFFBB, h.a);
    h.a = 0x00;
    h.wr(0xFFB5, h.a);
    h.a = 0x00;
    h.wr(0xFFB6, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    dispatch_home("scroll_to_hardware", h);
    dispatch_home("clear_oam", h);
    h.call_out(0xFF80);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$02:$4F85`: reads `$C81D`; writes `$C81E`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$FF4F`, `$FFB5`, `$FFB6` ...; calls RAM/HRAM `$FF80`; calls home routines `$00:$122F`, `$00:$12C7`, `$00:$1417`, `$00:$14CF`, `$00:$1688`; calls `$02:$5C6D`, `$02:$6A5B`; hands off to `$11CB`, `$1688`, `$FF80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_4f85(h: &mut Home) {
    h.a = 0xFC;
    h.call_out(0x1688);
    h.set_de(0x5B1B);
    h.set_hl(0x9000);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x5B1C);
    h.set_hl(0x8800);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0xFF00);
    h.set_hl(0x8FF0);
    h.set_bc(0x0008);
    b02_6a5b(h);
    h.set_de(0x720E);
    h.set_hl(0x9800);
    b02_5c6d(h);
    h.a = 0xFF;
    h.set_hl(0x9C00);
    h.set_bc(0x0040);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.a = 0x03;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.set_de(0x3F06);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    h.set_hl(0x9800);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        dispatch_home("lz_ram_guarded", h);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    h.a = 0x70;
    h.wr(0xFFBB, h.a);
    h.a = 0x00;
    h.wr(0xFFB5, h.a);
    h.a = 0x00;
    h.wr(0xFFB6, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    dispatch_home("scroll_to_hardware", h);
    dispatch_home("clear_oam", h);
    h.call_out(0xFF80);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$02:$5012`: reads `$C81D`; writes `$C81E`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$FF4F`, `$FFB5`, `$FFB6` ...; calls RAM/HRAM `$FF80`; calls home routines `$00:$122F`, `$00:$12C7`, `$00:$1417`, `$00:$14CF`, `$00:$1688`; calls `$02:$5C6D`, `$02:$6A5B`; hands off to `$11CB`, `$1688`, `$FF80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5012(h: &mut Home) {
    h.a = 0xFC;
    h.call_out(0x1688);
    h.set_de(0x5B1B);
    h.set_hl(0x9000);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x5B1C);
    h.set_hl(0x8800);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0xFF00);
    h.set_hl(0x8FF0);
    h.set_bc(0x0008);
    b02_6a5b(h);
    h.set_de(0x720E);
    h.set_hl(0x9800);
    b02_5c6d(h);
    h.a = 0xFF;
    h.set_hl(0x9C00);
    h.set_bc(0x0040);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.a = 0x03;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.set_de(0x3F06);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    h.set_hl(0x9800);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        dispatch_home("lz_ram_guarded", h);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    h.a = 0x70;
    h.wr(0xFFBB, h.a);
    h.a = 0x07;
    h.wr(0xFFB5, h.a);
    h.a = 0x80;
    h.wr(0xFFB6, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    dispatch_home("scroll_to_hardware", h);
    dispatch_home("clear_oam", h);
    h.call_out(0xFF80);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$02:$509F`: reads `$C81D`; writes `$C81E`, `$C892`, `$C8A1`, `$C8A4`, `$C8A5`, `$FF4F`, `$FFB5`, `$FFB6` ...; calls RAM/HRAM `$FF80`; calls home routines `$00:$122F`, `$00:$12C7`, `$00:$1417`, `$00:$14CF`, `$00:$1688`; calls `$02:$5C6D`, `$02:$6A5B`; hands off to `$11CB`, `$1688`, `$FF80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_509f(h: &mut Home) {
    h.a = 0xFC;
    h.call_out(0x1688);
    h.set_de(0x5B1D);
    h.set_hl(0x9000);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0x5B1E);
    h.set_hl(0x8800);
    dispatch_home("lz_ram_guarded", h);
    h.set_de(0xFF00);
    h.set_hl(0x8FF0);
    h.set_bc(0x0008);
    b02_6a5b(h);
    h.set_de(0x74B0);
    h.set_hl(0x9800);
    b02_5c6d(h);
    h.a = 0xFF;
    h.set_hl(0x9C00);
    h.set_bc(0x0040);
    dispatch_home("fill_bc", h);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    h.a = 0x04;
    h.wr(0xC81E, h.a);
    h.set_hl(0x170B);
    h.call_out(0x0010);
    h.set_de(0x3F07);
    h.a = 0x01;
    h.wr(0xFF4F, h.a);
    h.set_hl(0x9800);
    h.a = h.rd(0xC81D);
    let v = h.a;
    h.or(v);
    if !h.zero {
        dispatch_home("lz_ram_guarded", h);
    }
    h.a = 0x00;
    h.wr(0xFF4F, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC8A4, h.a);
    h.wr(0xC8A5, h.a);
    h.a = 0x00;
    h.wr(0xFFB7, h.a);
    h.a = 0x70;
    h.wr(0xFFBB, h.a);
    h.a = 0x07;
    h.wr(0xFFB5, h.a);
    h.a = 0x80;
    h.wr(0xFFB6, h.a);
    h.a = 0x03;
    h.wr(0xC8A1, h.a);
    dispatch_home("scroll_to_hardware", h);
    dispatch_home("clear_oam", h);
    h.call_out(0xFF80);
    let v = h.a;
    h.xor(v);
    h.wr(0xC892, h.a);
    h.a = 0x01;
    h.call_out(0x11CB);
}

/// `$02:$512C`: reads `$C88B`; dispatches through `rst $00` jump tables of 4 entries; calls `$02:$5138`, `$02:$5D06`, `$02:$5E98`, `$02:$5F70`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_512c(h: &mut Home) {
    let mut pc: u16 = 0x512C;
    loop {
        match pc {
            0x512C => {
                h.a = h.rd(0xC88B);
                h.set_hl(0x5130);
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
            0x5138 => {
                b02_5138(h);
                return;
            }
            0x5D06 => {
                b02_5d06(h);
                return;
            }
            0x5E98 => {
                b02_5e98(h);
                return;
            }
            0x5F70 => {
                b02_5f70(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5138`: reads `$C0FC`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C8A1`; dispatches through `rst $00` jump tables of 30 entries; calls `$02:$517E`, `$02:$5224`, `$02:$528A`, `$02:$5331`, `$02:$53D8`, `$02:$547F`, `$02:$5526`, `$02:$55D8` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5138(h: &mut Home) {
    let mut pc: u16 = 0x5138;
    loop {
        match pc {
            0x5138 => {
                b02_5ca2(h);
                b02_517e(h);
                h.a = h.rd(0xC0FC);
                h.set_hl(0x5142);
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
            0x5BD5 => {
                h.a = 0x01;
                h.wr(0xC88A, h.a);
                h.a = 0x00;
                h.wr(0xC88B, h.a);
                h.a = 0x00;
                h.wr(0xC88C, h.a);
                h.a = 0x00;
                h.wr(0xC88D, h.a);
                h.set_hl(0xC8EA);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x83;
                h.wr(0xC8A1, h.a);
                return;
            }
            0x5224 => {
                b02_5224(h);
                return;
            }
            0x528A => {
                b02_528a(h);
                return;
            }
            0x5331 => {
                b02_5331(h);
                return;
            }
            0x53D8 => {
                b02_53d8(h);
                return;
            }
            0x547F => {
                b02_547f(h);
                return;
            }
            0x5526 => {
                b02_5526(h);
                return;
            }
            0x55D8 => {
                b02_55d8(h);
                return;
            }
            0x568B => {
                b02_568b(h);
                return;
            }
            0x5732 => {
                b02_5732(h);
                return;
            }
            0x581F => {
                b02_581f(h);
                return;
            }
            0x590F => {
                b02_590f(h);
                return;
            }
            0x59B6 => {
                b02_59b6(h);
                return;
            }
            0x5A5D => {
                b02_5a5d(h);
                return;
            }
            0x5AE6 => {
                b02_5ae6(h);
                return;
            }
            0x5B35 => {
                b02_5b35(h);
                return;
            }
            0x5B80 => {
                b02_5b80(h);
                return;
            }
            0x5B8E => {
                b02_5b8e(h);
                return;
            }
            0x5BB6 => {
                b02_5bb6(h);
                return;
            }
            0x5BF8 => {
                b02_5bf8(h);
                return;
            }
            0x5C08 => {
                b02_5c08(h);
                return;
            }
            0x5C18 => {
                b02_5c18(h);
                return;
            }
            0x5C28 => {
                b02_5c28(h);
                return;
            }
            0x5C38 => {
                b02_5c38(h);
                return;
            }
            0x5C48 => {
                b02_5c48(h);
                return;
            }
            0x5C58 => {
                b02_5c58(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$517E`: reads `$C0FC`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_517e(h: &mut Home) {
    let mut pc: u16 = 0x517E;
    loop {
        match pc {
            0x517E => {
                h.a = h.rd(0xC0FC);
                h.cp(0x00);
                if h.zero {
                    pc = 0x5188;
                    continue;
                }
                pc = 0x5185;
            }
            0x5185 => {
                h.cp(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x5188;
            }
            0x5188 => {
                h.set_hl(0xFFC3);
                h.a = 0x48;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xF0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x0E;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x04;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xB0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0500);
                h.call_out(0x0010);
                h.set_hl(0xFFC3);
                h.a = 0x58;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xF0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x0D;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x04;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xA0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0500);
                h.call_out(0x0010);
                h.set_hl(0xFFC3);
                h.a = 0x68;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xF0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x04;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x80;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0402);
                h.call_out(0x0010);
                h.set_hl(0xFFC3);
                h.a = 0x28;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x10;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x04;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xC0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0500);
                h.call_out(0x0010);
                h.set_hl(0xFFC3);
                h.a = 0x78;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x10;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x04;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xC0;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(0x0500);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5224`: reads `$C0FD`, `$FFBB`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5224(h: &mut Home) {
    let mut pc: u16 = 0x5224;
    loop {
        match pc {
            0x5224 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0x03);
                if h.carry {
                    return;
                }
                pc = 0x522E;
            }
            0x522E => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xFFBB);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xFFBB);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x523A;
            }
            0x523A => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x80;
                h.wr(0xC0D9, h.a);
                h.a = 0x00;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x50;
                h.wr(0xC0E0, h.a);
                h.a = 0x30;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$528A`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_528a(h: &mut Home) {
    let mut pc: u16 = 0x528A;
    loop {
        match pc {
            0x528A => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0xE0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x40);
                if !h.zero {
                    pc = 0x52D7;
                    continue;
                }
                pc = 0x52CD;
            }
            0x52CD => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x52D7;
            }
            0x52D7 => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x52DC;
            }
            0x52DC => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x52E1;
            }
            0x52E1 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x40;
                h.wr(0xC0D9, h.a);
                h.a = 0x00;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x20;
                h.wr(0xC0E0, h.a);
                h.a = 0x20;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5331`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5331(h: &mut Home) {
    let mut pc: u16 = 0x5331;
    loop {
        match pc {
            0x5331 => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0xE0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x10);
                if !h.zero {
                    pc = 0x537E;
                    continue;
                }
                pc = 0x5374;
            }
            0x5374 => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x537E;
            }
            0x537E => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5383;
            }
            0x5383 => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5388;
            }
            0x5388 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0xA0;
                h.wr(0xC0D9, h.a);
                h.a = 0x30;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x80;
                h.wr(0xC0E0, h.a);
                h.a = 0x50;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$53D8`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_53d8(h: &mut Home) {
    let mut pc: u16 = 0x53D8;
    loop {
        match pc {
            0x53D8 => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0x28);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x70);
                if !h.zero {
                    pc = 0x5425;
                    continue;
                }
                pc = 0x541B;
            }
            0x541B => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x5425;
            }
            0x5425 => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x542A;
            }
            0x542A => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x542F;
            }
            0x542F => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x80;
                h.wr(0xC0D9, h.a);
                h.a = 0x00;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x70;
                h.wr(0xC0E0, h.a);
                h.a = 0x10;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$547F`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_547f(h: &mut Home) {
    let mut pc: u16 = 0x547F;
    loop {
        match pc {
            0x547F => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0xE0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x60);
                if !h.zero {
                    pc = 0x54CC;
                    continue;
                }
                pc = 0x54C2;
            }
            0x54C2 => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x54CC;
            }
            0x54CC => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x54D1;
            }
            0x54D1 => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x54D6;
            }
            0x54D6 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x40;
                h.wr(0xC0D9, h.a);
                h.a = 0x00;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x20;
                h.wr(0xC0E0, h.a);
                h.a = 0x20;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5526`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5526(h: &mut Home) {
    let mut pc: u16 = 0x5526;
    loop {
        match pc {
            0x5526 => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0xE0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x10);
                if !h.zero {
                    pc = 0x5573;
                    continue;
                }
                pc = 0x5569;
            }
            0x5569 => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x5573;
            }
            0x5573 => {
                h.a = h.rd(0xC0D9);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x557E;
                    continue;
                }
                pc = 0x5579;
            }
            0x5579 => {
                h.a = 0x01;
                h.wr(0xC0D8, h.a);
                pc = 0x557E;
            }
            0x557E => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5583;
            }
            0x5583 => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5588;
            }
            0x5588 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0xA0;
                h.wr(0xC0D9, h.a);
                h.a = 0x30;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x80;
                h.wr(0xC0E0, h.a);
                h.a = 0x50;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$55D8`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_55d8(h: &mut Home) {
    let mut pc: u16 = 0x55D8;
    loop {
        match pc {
            0x55D8 => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0x28);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x70);
                if !h.zero {
                    pc = 0x5625;
                    continue;
                }
                pc = 0x561B;
            }
            0x561B => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x5625;
            }
            0x5625 => {
                h.a = h.rd(0xC0D9);
                h.cp(0x38);
                if !h.zero {
                    pc = 0x5631;
                    continue;
                }
                pc = 0x562C;
            }
            0x562C => {
                h.a = 0x01;
                h.wr(0xC0D8, h.a);
                pc = 0x5631;
            }
            0x5631 => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5636;
            }
            0x5636 => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x563B;
            }
            0x563B => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x40;
                h.wr(0xC0D9, h.a);
                h.a = 0x00;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x20;
                h.wr(0xC0E0, h.a);
                h.a = 0x20;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$568B`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_568b(h: &mut Home) {
    let mut pc: u16 = 0x568B;
    loop {
        match pc {
            0x568B => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0xE0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x10);
                if !h.zero {
                    pc = 0x56D8;
                    continue;
                }
                pc = 0x56CE;
            }
            0x56CE => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x56D8;
            }
            0x56D8 => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x56DD;
            }
            0x56DD => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x56E2;
            }
            0x56E2 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x80;
                h.wr(0xC0D9, h.a);
                h.a = 0x00;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x30;
                h.wr(0xC0E0, h.a);
                h.a = 0x50;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5732`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5732(h: &mut Home) {
    let mut pc: u16 = 0x5732;
    loop {
        match pc {
            0x5732 => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0xE0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x20);
                if !h.zero {
                    pc = 0x577F;
                    continue;
                }
                pc = 0x5775;
            }
            0x5775 => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x577F;
            }
            0x577F => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5784;
            }
            0x5784 => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5789;
            }
            0x5789 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0xA0;
                h.wr(0xC0D9, h.a);
                h.a = 0x30;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x80;
                h.wr(0xC0E0, h.a);
                h.a = 0x50;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0E6, h.a);
                h.a = 0x40;
                h.wr(0xC0E7, h.a);
                h.a = 0x00;
                h.wr(0xC0E8, h.a);
                h.a = 0x00;
                h.wr(0xC0E9, h.a);
                h.a = 0x00;
                h.wr(0xC0EA, h.a);
                h.a = 0x02;
                h.wr(0xC0EB, h.a);
                h.a = 0x00;
                h.wr(0xC0EC, h.a);
                h.a = 0x01;
                h.wr(0xC0ED, h.a);
                h.a = 0x20;
                h.wr(0xC0EE, h.a);
                h.a = 0x20;
                h.wr(0xC0EF, h.a);
                h.a = 0x00;
                h.wr(0xC0F0, h.a);
                h.a = 0x00;
                h.wr(0xC0F1, h.a);
                h.a = 0x04;
                h.wr(0xC0F2, h.a);
                h.a = 0x00;
                h.wr(0xC0F3, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$581F`: reads `$C0D8`, `$C0D9`, `$C0DF`, `$C0E6`, `$C0E7`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_581f(h: &mut Home) {
    let mut pc: u16 = 0x581F;
    loop {
        match pc {
            0x581F => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = h.rd(0xC0E7);
                h.cp(0xE0);
                if !h.zero {
                    pc = 0x583F;
                    continue;
                }
                pc = 0x5836;
            }
            0x5836 => {
                h.a = 0x01;
                h.wr(0xC0E6, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                pc = 0x583F;
            }
            0x583F => {
                h.set_hl(0xC0E6);
                b02_6a80(h);
                h.set_hl(0xC0E7);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0E8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0ED);
                b02_6a80(h);
                h.a = h.rd(0xC0E7);
                h.cp(0x10);
                if !h.zero {
                    pc = 0x586B;
                    continue;
                }
                pc = 0x5866;
            }
            0x5866 => {
                h.a = 0x00;
                h.wr(0xC0ED, h.a);
                pc = 0x586B;
            }
            0x586B => {
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0x28);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x70);
                if !h.zero {
                    pc = 0x58B0;
                    continue;
                }
                pc = 0x58A6;
            }
            0x58A6 => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x58B0;
            }
            0x58B0 => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x58B5;
            }
            0x58B5 => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x58BA;
            }
            0x58BA => {
                h.a = h.rd(0xC0E6);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x58BF;
            }
            0x58BF => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x80;
                h.wr(0xC0D9, h.a);
                h.a = 0x00;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x50;
                h.wr(0xC0E0, h.a);
                h.a = 0x30;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$590F`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_590f(h: &mut Home) {
    let mut pc: u16 = 0x590F;
    loop {
        match pc {
            0x590F => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0xE0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x40);
                if !h.zero {
                    pc = 0x595C;
                    continue;
                }
                pc = 0x5952;
            }
            0x5952 => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x595C;
            }
            0x595C => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5961;
            }
            0x5961 => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5966;
            }
            0x5966 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x40;
                h.wr(0xC0D9, h.a);
                h.a = 0x00;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x20;
                h.wr(0xC0E0, h.a);
                h.a = 0x20;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$59B6`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_59b6(h: &mut Home) {
    let mut pc: u16 = 0x59B6;
    loop {
        match pc {
            0x59B6 => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0xE0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x10);
                if !h.zero {
                    pc = 0x5A03;
                    continue;
                }
                pc = 0x59F9;
            }
            0x59F9 => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x5A03;
            }
            0x5A03 => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5A08;
            }
            0x5A08 => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5A0D;
            }
            0x5A0D => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0xA0;
                h.wr(0xC0D9, h.a);
                h.a = 0x30;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x01;
                h.wr(0xC0DF, h.a);
                h.a = 0x80;
                h.wr(0xC0E0, h.a);
                h.a = 0x50;
                h.wr(0xC0E1, h.a);
                h.a = 0x00;
                h.wr(0xC0E2, h.a);
                h.a = 0x00;
                h.wr(0xC0E3, h.a);
                h.a = 0x04;
                h.wr(0xC0E4, h.a);
                h.a = 0x00;
                h.wr(0xC0E5, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5A5D`: reads `$C0D8`, `$C0D9`, `$C0DF`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0DF` ...; calls home routines `$00:$1AE1`, `$00:$1B2C`; calls `$02:$6A37`, `$02:$6A80`; hands off to `$1AE1`, `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5a5d(h: &mut Home) {
    let mut pc: u16 = 0x5A5D;
    loop {
        match pc {
            0x5A5D => {
                h.a = 0x00;
                h.wr(0xFFB7, h.a);
                h.a = 0x00;
                h.wr(0xFFBB, h.a);
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x60;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.set_hl(0xC0D9);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0DA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D9);
                h.cp(0x28);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x64;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DF);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.cp(0x70);
                if !h.zero {
                    pc = 0x5AAA;
                    continue;
                }
                pc = 0x5AA0;
            }
            0x5AA0 => {
                h.a = 0x00;
                h.wr(0xC0DF, h.a);
                h.a = 0x5D;
                h.call_out(0x1B2C);
                pc = 0x5AAA;
            }
            0x5AAA => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5AAF;
            }
            0x5AAF => {
                h.a = h.rd(0xC0DF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x5AB4;
            }
            0x5AB4 => {
                h.a = 0x02;
                h.call_out(0x1AE1);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x50;
                h.wr(0xC0D9, h.a);
                h.a = 0x90;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5AE6`: reads `$C0FD`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0FD` ...; calls `$02:$6A80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5ae6(h: &mut Home) {
    let mut pc: u16 = 0x5AE6;
    loop {
        match pc {
            0x5AE6 => {
                h.a = 0x02;
                h.wr(0xFFC7, h.a);
                h.a = 0x67;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.a = h.rd(0xC0FD);
                h.cp(0x78);
                if h.carry {
                    pc = 0x5B30;
                    continue;
                }
                pc = 0x5AFF;
            }
            0x5AFF => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x50;
                h.wr(0xC0D9, h.a);
                h.a = 0x90;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            0x5B30 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5B35`: reads `$C0FD`; writes `$C0D8`, `$C0D9`, `$C0DA`, `$C0DB`, `$C0DC`, `$C0DD`, `$C0DE`, `$C0FD` ...; calls `$02:$6A80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5b35(h: &mut Home) {
    let mut pc: u16 = 0x5B35;
    loop {
        match pc {
            0x5B35 => {
                h.a = 0x03;
                h.wr(0xFFC7, h.a);
                h.a = 0x67;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.a = h.rd(0xC0FD);
                h.cp(0x78);
                if h.carry {
                    pc = 0x5B7B;
                    continue;
                }
                pc = 0x5B4E;
            }
            0x5B4E => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0D8, h.a);
                h.a = 0x50;
                h.wr(0xC0D9, h.a);
                h.a = 0x88;
                h.wr(0xC0DA, h.a);
                h.a = 0x00;
                h.wr(0xC0DB, h.a);
                h.a = 0x00;
                h.wr(0xC0DC, h.a);
                h.a = 0x02;
                h.wr(0xC0DD, h.a);
                h.a = 0x00;
                h.wr(0xC0DE, h.a);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            0x5B7B => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5B80`: writes `$C0FD`, `$C8A1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5b80(h: &mut Home) {
    h.a = 0x8B;
    h.wr(0xC8A1, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC0FD, h.a);
    h.set_hl(0xC0FC);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$02:$5B8E`: reads `$C0FD`; writes `$C0FD`, `$FFC7`, `$FFC9`, `$FFCA`; calls `$02:$6A80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5b8e(h: &mut Home) {
    let mut pc: u16 = 0x5B8E;
    loop {
        match pc {
            0x5B8E => {
                h.a = 0x04;
                h.wr(0xFFC7, h.a);
                h.a = 0x67;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.a = h.rd(0xC0FD);
                h.cp(0x24);
                if h.carry {
                    pc = 0x5BB1;
                    continue;
                }
                pc = 0x5BA7;
            }
            0x5BA7 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            0x5BB1 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5BB6`: reads `$C0FD`, `$C850`; writes `$C0FD`; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5bb6(h: &mut Home) {
    let mut pc: u16 = 0x5BB6;
    loop {
        match pc {
            0x5BB6 => {
                h.a = h.rd(0xC0FD);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5BCB;
                    continue;
                }
                pc = 0x5BBC;
            }
            0x5BBC => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5BC1;
            }
            0x5BC1 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC0FD, h.a);
                return;
            }
            0x5BCB => {
                h.set_hl(0xC0FD);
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

/// `$02:$5BF8`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5bf8(h: &mut Home) {
    let mut pc: u16 = 0x5BF8;
    loop {
        match pc {
            0x5BF8 => {
                h.a = h.rd(0xC0FD);
                h.cp(0x18);
                if h.carry {
                    pc = 0x5C68;
                    continue;
                }
                pc = 0x5BFF;
            }
            0x5BFF => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5C68 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5C08`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5c08(h: &mut Home) {
    let mut pc: u16 = 0x5C08;
    loop {
        match pc {
            0x5C08 => {
                h.a = h.rd(0xC0FD);
                h.cp(0x28);
                if h.carry {
                    pc = 0x5C68;
                    continue;
                }
                pc = 0x5C0F;
            }
            0x5C0F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5C68 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5C18`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5c18(h: &mut Home) {
    let mut pc: u16 = 0x5C18;
    loop {
        match pc {
            0x5C18 => {
                h.a = h.rd(0xC0FD);
                h.cp(0x40);
                if h.carry {
                    pc = 0x5C68;
                    continue;
                }
                pc = 0x5C1F;
            }
            0x5C1F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5C68 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5C28`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5c28(h: &mut Home) {
    let mut pc: u16 = 0x5C28;
    loop {
        match pc {
            0x5C28 => {
                h.a = h.rd(0xC0FD);
                h.cp(0x3C);
                if h.carry {
                    pc = 0x5C68;
                    continue;
                }
                pc = 0x5C2F;
            }
            0x5C2F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5C68 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5C38`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5c38(h: &mut Home) {
    let mut pc: u16 = 0x5C38;
    loop {
        match pc {
            0x5C38 => {
                h.a = h.rd(0xC0FD);
                h.cp(0x78);
                if h.carry {
                    pc = 0x5C68;
                    continue;
                }
                pc = 0x5C3F;
            }
            0x5C3F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5C68 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5C48`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5c48(h: &mut Home) {
    let mut pc: u16 = 0x5C48;
    loop {
        match pc {
            0x5C48 => {
                h.a = h.rd(0xC0FD);
                h.cp(0xB4);
                if h.carry {
                    pc = 0x5C68;
                    continue;
                }
                pc = 0x5C4F;
            }
            0x5C4F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5C68 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5C58`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5c58(h: &mut Home) {
    let mut pc: u16 = 0x5C58;
    loop {
        match pc {
            0x5C58 => {
                h.a = h.rd(0xC0FD);
                h.cp(0xF0);
                if h.carry {
                    pc = 0x5C68;
                    continue;
                }
                pc = 0x5C5F;
            }
            0x5C5F => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5C68 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5C6D`: reads `$C0FE`, `$C0FF`; writes `$C0FE`, `$C0FF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5c6d(h: &mut Home) {
    let mut pc: u16 = 0x5C6D;
    loop {
        match pc {
            0x5C6D => {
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
                pc = 0x5C7C;
            }
            0x5C7C => {
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.cp(0xD8);
                if h.zero {
                    pc = 0x5C88;
                    continue;
                }
                pc = 0x5C82;
            }
            0x5C82 => {
                h.cp(0xD9);
                if h.zero {
                    return;
                }
                pc = 0x5C85;
            }
            0x5C85 => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x5C7C;
                continue;
            }
            0x5C88 => {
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
                pc = 0x5C7C;
                continue;
            }
            _ => return,
        }
    }
}

/// `$02:$5CA2`: reads `$C0F9`, `$C0FA`, `$C0FB`; writes `$C0F9`, `$C0FA`, `$C0FB`; calls home routines `$00:$1AA6`; calls `$02:$6AFF`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5ca2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5CA2;
    loop {
        match pc {
            0x5CA2 => {
                h.set_hl(0xC0FB);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FB);
                h.cp(0x18);
                if !h.zero {
                    return;
                }
                pc = 0x5CAC;
            }
            0x5CAC => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FB, h.a);
                h.set_hl(0xC0FA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FA);
                h.cp(0x05);
                if !h.zero {
                    pc = 0x5CBF;
                    continue;
                }
                pc = 0x5CBB;
            }
            0x5CBB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FA, h.a);
                pc = 0x5CBF;
            }
            0x5CBF => {
                h.set_hl(0x5CFC);
                h.a = h.rd(0xC0FA);
                b02_6aff(h);
                h.e = h.l;
                h.d = h.h;
                h.a = 0x10;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.b = 0x10;
                pc = 0x5CD4;
            }
            0x5CD4 => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.de());
                h.wr(0xC0F9, h.a);
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.call_out(0x1AA6);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.de(), h.a);
                h.a = h.rd(0xC0F9);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.call_out(0x1AA6);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5CD4;
                    continue;
                }
                pc = 0x5CFB;
            }
            0x5CFB => {
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5D06`: reads `$C0FC`, `$CA8D`, `$CA8E`, `$CA8F`, `$CA90`, `$CA91`, `$CA92`, `$CA93`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`, `$C96C`, `$C96D`, `$C96E`, `$C96F` ...; dispatches through `rst $00` jump tables of 5 entries; calls `$02:$5D17`, `$02:$5D36`, `$02:$5D4B`, `$02:$5D69`, `$02:$5DF7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5d06(h: &mut Home) {
    let mut pc: u16 = 0x5D06;
    loop {
        match pc {
            0x5D06 => {
                b02_5df7(h);
                h.a = h.rd(0xC0FC);
                h.set_hl(0x5D0D);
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
            0x5D7E => {
                h.a = 0x01;
                h.wr(0xC88A, h.a);
                h.a = 0x00;
                h.wr(0xC88B, h.a);
                h.a = 0x00;
                h.wr(0xC88C, h.a);
                h.a = 0x00;
                h.wr(0xC88D, h.a);
                h.set_hl(0x0004);
                h.a = h.l;
                h.wr(0xC96D, h.a);
                h.a = h.h;
                h.wr(0xC96E, h.a);
                h.set_hl(0x00F8);
                h.a = h.l;
                h.wr(0xC96F, h.a);
                h.a = h.h;
                h.wr(0xC970, h.a);
                h.set_hl(0x0038);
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
                h.set_hl(0xCAB9);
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
                h.a = h.rd(0xCA91);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA92);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xCA93);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.xor(v);
                h.wr(0xCA8D, h.a);
                h.a = 0xFF;
                h.wr(0xCA8E, h.a);
                h.wr(0xCA8F, h.a);
                h.wr(0xCA90, h.a);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5D17 => {
                b02_5d17(h);
                return;
            }
            0x5D36 => {
                b02_5d36(h);
                return;
            }
            0x5D4B => {
                b02_5d4b(h);
                return;
            }
            0x5D69 => {
                b02_5d69(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5D17`: reads `$C0FD`, `$FFBB`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5d17(h: &mut Home) {
    let mut pc: u16 = 0x5D17;
    loop {
        match pc {
            0x5D17 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0x05);
                if h.carry {
                    return;
                }
                pc = 0x5D21;
            }
            0x5D21 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xFFBB);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xFFBB);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5D2D;
            }
            0x5D2D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5D36`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5d36(h: &mut Home) {
    let mut pc: u16 = 0x5D36;
    loop {
        match pc {
            0x5D36 => {
                h.a = h.rd(0xC0FD);
                h.cp(0xB4);
                if !h.carry {
                    pc = 0x5D42;
                    continue;
                }
                pc = 0x5D3D;
            }
            0x5D3D => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5D42 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5D4B`: reads `$C0FD`, `$C850`; writes `$C0FD`; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5d4b(h: &mut Home) {
    let mut pc: u16 = 0x5D4B;
    loop {
        match pc {
            0x5D4B => {
                h.a = h.rd(0xC0FD);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5D5F;
                    continue;
                }
                pc = 0x5D51;
            }
            0x5D51 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5D56;
            }
            0x5D56 => {
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                return;
            }
            0x5D5F => {
                h.set_hl(0xC0FD);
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

/// `$02:$5D69`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5d69(h: &mut Home) {
    let mut pc: u16 = 0x5D69;
    loop {
        match pc {
            0x5D69 => {
                h.a = h.rd(0xC0FD);
                h.cp(0x78);
                if !h.carry {
                    pc = 0x5D75;
                    continue;
                }
                pc = 0x5D70;
            }
            0x5D70 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5D75 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5DF7`: reads `$C0F9`, `$C0FA`, `$C0FB`; writes `$C0F9`, `$C0FA`, `$C0FB`; calls home routines `$00:$1AA6`; calls `$02:$6AFF`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5df7(h: &mut Home) {
    let mut pc: u16 = 0x5DF7;
    loop {
        match pc {
            0x5DF7 => {
                h.set_hl(0xC0F9);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0F9);
                h.cp(0x19);
                if h.zero {
                    pc = 0x5E45;
                    continue;
                }
                pc = 0x5E02;
            }
            0x5E02 => {
                h.cp(0x32);
                if !h.zero {
                    return;
                }
                pc = 0x5E05;
            }
            0x5E05 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0F9, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FA, h.a);
                pc = 0x5E0D;
            }
            0x5E0D => {
                h.a = h.rd(0xC0FA);
                h.set_hl(0x5E8C);
                b02_6aff(h);
                h.e = h.l;
                h.d = h.h;
                h.a = 0x10;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.b = 0x10;
                pc = 0x5E22;
            }
            0x5E22 => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.de());
                h.wr(0xC0FB, h.a);
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.a = h.rd(0xC0FB);
                h.wr(h.hl(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5E22;
                    continue;
                }
                pc = 0x5E39;
            }
            0x5E39 => {
                h.set_hl(0xC0FA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FA);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x5E0D;
                    continue;
                }
                pc = 0x5E44;
            }
            0x5E44 => {
                return;
            }
            0x5E45 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FA, h.a);
                pc = 0x5E49;
            }
            0x5E49 => {
                h.a = h.rd(0xC0FA);
                h.set_hl(0x5E90);
                b02_6aff(h);
                h.e = h.l;
                h.d = h.h;
                h.a = 0x20;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.b = 0x20;
                pc = 0x5E5E;
            }
            0x5E5E => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.de());
                h.wr(0xC0FB, h.a);
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.call_out(0x1AA6);
                h.a = h.rd(0xC0FB);
                h.wr(h.hl(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x5E5E;
                    continue;
                }
                pc = 0x5E7C;
            }
            0x5E7C => {
                h.set_hl(0xC0FA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0FA);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FA);
                h.cp(0x04);
                if !h.zero {
                    pc = 0x5E49;
                    continue;
                }
                pc = 0x5E8B;
            }
            0x5E8B => {
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5E98`: reads `$C0FC`; dispatches through `rst $00` jump tables of 5 entries; calls `$02:$5DF7`, `$02:$5EA9`, `$02:$5EC9`, `$02:$5EE7`, `$02:$5F24`, `$02:$5F3D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5e98(h: &mut Home) {
    let mut pc: u16 = 0x5E98;
    loop {
        match pc {
            0x5E98 => {
                b02_5df7(h);
                h.a = h.rd(0xC0FC);
                h.set_hl(0x5E9F);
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
            0x5EA9 => {
                b02_5ea9(h);
                return;
            }
            0x5EC9 => {
                b02_5ec9(h);
                return;
            }
            0x5EE7 => {
                b02_5ee7(h);
                return;
            }
            0x5F24 => {
                b02_5f24(h);
                return;
            }
            0x5F3D => {
                b02_5f3d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5EA9`: reads `$C0FD`, `$FFBB`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5ea9(h: &mut Home) {
    let mut pc: u16 = 0x5EA9;
    loop {
        match pc {
            0x5EA9 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0x04);
                if h.carry {
                    return;
                }
                pc = 0x5EB3;
            }
            0x5EB3 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xFFBB);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xFFBB);
                h.cp(0x08);
                if !h.zero {
                    return;
                }
                pc = 0x5EC0;
            }
            0x5EC0 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5EC9`: reads `$C0FD`; writes `$C0D8`, `$C0FD`; calls home routines `$00:$1B2C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5ec9(h: &mut Home) {
    let mut pc: u16 = 0x5EC9;
    loop {
        match pc {
            0x5EC9 => {
                h.a = h.rd(0xC0FD);
                h.cp(0x78);
                if !h.carry {
                    pc = 0x5ED5;
                    continue;
                }
                pc = 0x5ED0;
            }
            0x5ED0 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5ED5 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x68;
                h.call_out(0x1B2C);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5EE7`: reads `$C0D8`, `$C0FD`; writes `$C0D8`, `$C0FD`, `$FFBB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5ee7(h: &mut Home) {
    let mut pc: u16 = 0x5EE7;
    loop {
        match pc {
            0x5EE7 => {
                h.a = h.rd(0xC0FD);
                h.cp(0xF0);
                if !h.carry {
                    pc = 0x5F19;
                    continue;
                }
                pc = 0x5EEE;
            }
            0x5EEE => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.and(0x03);
                h.cp(0x03);
                if !h.zero {
                    return;
                }
                pc = 0x5EFA;
            }
            0x5EFA => {
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0D8);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x5F09;
                    continue;
                }
                pc = 0x5F05;
            }
            0x5F05 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                pc = 0x5F09;
            }
            0x5F09 => {
                h.a = h.rd(0xC0D8);
                h.set_hl(0x5F22);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xFFBB, h.a);
                return;
            }
            0x5F19 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5F24`: one page of the Travelers' Gates list; reads `$C0FD`; writes `$C0D8`, `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5f24(h: &mut Home) {
    let mut pc: u16 = 0x5F24;
    loop {
        match pc {
            0x5F24 => {
                h.a = h.rd(0xC0FD);
                h.cp(0x3C);
                if !h.carry {
                    pc = 0x5F30;
                    continue;
                }
                pc = 0x5F2B;
            }
            0x5F2B => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5F30 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5F3D`: reads `$C0FD`, `$C850`; writes `$C88A`, `$C88B`, `$C88C`, `$C88D`; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5f3d(h: &mut Home) {
    let mut pc: u16 = 0x5F3D;
    loop {
        match pc {
            0x5F3D => {
                h.a = h.rd(0xC0FD);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5F66;
                    continue;
                }
                pc = 0x5F43;
            }
            0x5F43 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x5F48;
            }
            0x5F48 => {
                h.a = 0x01;
                h.wr(0xC88A, h.a);
                h.a = 0x00;
                h.wr(0xC88B, h.a);
                h.a = 0x00;
                h.wr(0xC88C, h.a);
                h.a = 0x00;
                h.wr(0xC88D, h.a);
                h.set_hl(0xC8EA);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xC88E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x5F66 => {
                h.set_hl(0xC0FD);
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

/// `$02:$5F70`: reads `$C0FC`; dispatches through `rst $00` jump tables of 1 entries; calls `$02:$5EA9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5f70(h: &mut Home) {
    let mut pc: u16 = 0x5F70;
    loop {
        match pc {
            0x5F70 => {
                h.a = h.rd(0xC0FC);
                h.set_hl(0x5F74);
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
            0x5EA9 => {
                b02_5ea9(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$5FA7`: calls home routines `$00:$12C7`, `$00:$1577`; calls `$02:$6A37`, `$02:$6A3D`, `$02:$6A43`, `$02:$6A49`, `$02:$6A4F`, `$02:$6A55`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5fa7(h: &mut Home) {
    h.set_de(0x5B18);
    h.set_hl(0x8700);
    h.call_out(0x1577);
    h.set_de(0x5B19);
    h.set_hl(0x8740);
    h.call_out(0x1577);
    let v = h.a;
    h.xor(v);
    h.set_hl(0xC0D8);
    h.set_bc(0x0028);
    dispatch_home("fill_bc", h);
    b02_6a37(h);
    b02_6a3d(h);
    b02_6a43(h);
    b02_6a49(h);
    b02_6a4f(h);
    b02_6a55(h);
}

/// `$02:$5FF8`: reads `$C0D8`, `$C0FD`; writes `$C0D8`, `$C0FD`, `$D9CB`; calls `$02:$5FA7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_5ff8(h: &mut Home) {
    let mut pc: u16 = 0x5FF8;
    loop {
        match pc {
            0x5FF8 => {
                h.a = h.rd(0xC0FD);
                h.b = h.a;
                h.a = h.rd(0xC0D8);
                h.or(h.b);
                if h.zero {
                    b02_5fa7(h);
                }
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0xF0);
                if h.carry {
                    return;
                }
                pc = 0x600D;
            }
            0x600D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.a = h.rd(0xC0D8);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x601D;
                    continue;
                }
                pc = 0x6018;
            }
            0x6018 => {
                h.set_hl(0xC0D8);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x601D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0D8, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9CB, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$602E`: reads `$C0FD`; writes `$C0FD`; calls `$02:$68A1`, `$02:$68EB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_602e(h: &mut Home) {
    let mut pc: u16 = 0x602E;
    loop {
        match pc {
            0x602E => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0x78);
                if h.carry {
                    return;
                }
                pc = 0x6038;
            }
            0x6038 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0D8);
                b02_68a1(h);
                h.set_hl(0xC0DE);
                b02_68eb(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$6105`: reads `$C0D9`, `$C0DA`, `$C0FD`; writes `$C0D9`, `$C0DA`, `$C0FD`, `$FFC7`, `$FFC9`, `$FFCA`; calls `$02:$6937`, `$02:$6981`, `$02:$6A19`, `$02:$6A37`, `$02:$6A43`, `$02:$6A80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6105(h: &mut Home) {
    let mut pc: u16 = 0x6105;
    loop {
        match pc {
            0x6105 => {
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.sub(0x02);
                h.wr(0xC0D9, h.a);
                h.a = h.rd(0xC0DA);
                h.add(0x02);
                h.wr(0xC0DA, h.a);
                h.a = h.rd(0xC0D9);
                h.cp(0x70);
                if h.zero {
                    b02_6a19(h);
                }
                h.a = h.rd(0xC0D9);
                let v = h.a;
                h.or(v);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x74;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DE);
                b02_6a80(h);
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0x3C);
                if h.carry {
                    return;
                }
                pc = 0x6152;
            }
            0x6152 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0D8);
                b02_6937(h);
                h.set_hl(0xC0E4);
                b02_6981(h);
                b02_6a43(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$616A`: reads `$C0D9`, `$C0DA`, `$C0E5`, `$C0E6`, `$C0FD`; writes `$C0D9`, `$C0DA`, `$C0E5`, `$C0E6`, `$C0FD`, `$C8A6`, `$C8A7`, `$FFC7` ...; calls `$02:$68A1`, `$02:$68EB`, `$02:$6937`, `$02:$6981`, `$02:$6A13`, `$02:$6A19`, `$02:$6A1F`, `$02:$6A25` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_616a(h: &mut Home) {
    let mut pc: u16 = 0x616A;
    loop {
        match pc {
            0x616A => {
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.sub(0x02);
                h.wr(0xC0D9, h.a);
                h.a = h.rd(0xC0DA);
                h.add(0x02);
                h.wr(0xC0DA, h.a);
                h.a = h.rd(0xC0D9);
                h.cp(0x10);
                if h.zero {
                    b02_6a19(h);
                }
                h.a = h.rd(0xC0D9);
                let v = h.a;
                h.or(v);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x74;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DE);
                b02_6a80(h);
                h.a = h.rd(0xC0FD);
                h.cp(0x10);
                if h.carry {
                    pc = 0x61FC;
                    continue;
                }
                pc = 0x61B4;
            }
            0x61B4 => {
                if !h.zero {
                    pc = 0x61B9;
                    continue;
                }
                pc = 0x61B6;
            }
            0x61B6 => {
                b02_6a1f(h);
                pc = 0x61B9;
            }
            0x61B9 => {
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0E4);
                b02_6a80(h);
                h.a = h.rd(0xC0E5);
                h.sub(0x02);
                h.wr(0xC0E5, h.a);
                h.a = h.rd(0xC0E6);
                h.add(0x02);
                h.wr(0xC0E6, h.a);
                h.a = h.rd(0xC0E5);
                h.cp(0x70);
                if h.zero {
                    b02_6a25(h);
                }
                h.a = h.rd(0xC0E5);
                let v = h.a;
                h.or(v);
                if h.zero {
                    b02_6a43(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x74;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0EA);
                b02_6a80(h);
                pc = 0x61FC;
            }
            0x61FC => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0xC8);
                if h.carry {
                    return;
                }
                pc = 0x6206;
            }
            0x6206 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0D8);
                b02_6937(h);
                h.set_hl(0xC0E4);
                b02_68a1(h);
                h.set_hl(0xC0EA);
                b02_68eb(h);
                h.set_hl(0xC0F0);
                b02_6981(h);
                b02_6a43(h);
                b02_6a4f(h);
                b02_6a13(h);
                h.set_hl(0xD9CB);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC8A6, h.a);
                h.wr(0xC8A7, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$648C`: reads `$C0FD`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_648c(h: &mut Home) {
    let mut pc: u16 = 0x648C;
    loop {
        match pc {
            0x648C => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0xAA);
                if h.carry {
                    return;
                }
                pc = 0x6496;
            }
            0x6496 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$649F`: reads `$C8A6`, `$C8A7`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_649f(h: &mut Home) {
    let mut pc: u16 = 0x649F;
    loop {
        match pc {
            0x649F => {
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
                if !h.zero {
                    return;
                }
                pc = 0x64C3;
            }
            0x64C3 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$64CC`: reads `$C8A6`, `$C8A7`; writes `$C0FD`; calls `$02:$6937`, `$02:$695C`, `$02:$6A13`, `$02:$6A43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_64cc(h: &mut Home) {
    let mut pc: u16 = 0x64CC;
    loop {
        match pc {
            0x64CC => {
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
                h.cp(0x0F);
                if !h.zero {
                    return;
                }
                pc = 0x64F2;
            }
            0x64F2 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0D8);
                b02_695c(h);
                h.set_hl(0xC0E4);
                b02_6937(h);
                b02_6a43(h);
                b02_6a13(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$650D`: reads `$C0D9`, `$C0DA`, `$C0E5`, `$C0E6`, `$C0FD`; writes `$C0D9`, `$C0DA`, `$C0E5`, `$C0E6`, `$C0FD`, `$FFC7`, `$FFC9`, `$FFCA`; calls `$02:$68A1`, `$02:$68C6`, `$02:$6911`, `$02:$6924`, `$02:$69A6`, `$02:$6A13`, `$02:$6A19`, `$02:$6A1F` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_650d(h: &mut Home) {
    let mut pc: u16 = 0x650D;
    loop {
        match pc {
            0x650D => {
                h.a = h.rd(0xC0FD);
                h.cp(0x30);
                h.set_hl(0xC0D8);
                if h.zero {
                    b02_68c6(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x40);
                h.set_hl(0xC0E4);
                if h.zero {
                    b02_68a1(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x30);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x40);
                if h.zero {
                    b02_6a43(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x30);
                h.set_hl(0xC0DE);
                if h.zero {
                    b02_6924(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x40);
                h.set_hl(0xC0EA);
                if h.zero {
                    b02_6911(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x10);
                if h.zero {
                    b02_6a1f(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x30);
                if h.zero {
                    b02_6a13(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x40);
                if h.zero {
                    b02_6a1f(h);
                }
                h.a = h.rd(0xC0FD);
                h.cp(0x40);
                if !h.carry {
                    pc = 0x6604;
                    continue;
                }
                pc = 0x6569;
            }
            0x6569 => {
                h.cp(0x30);
                if !h.carry {
                    pc = 0x65B9;
                    continue;
                }
                pc = 0x656D;
            }
            0x656D => {
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x22;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.add(0x02);
                h.wr(0xC0D9, h.a);
                h.a = h.rd(0xC0DA);
                h.add(0x02);
                h.wr(0xC0DA, h.a);
                h.a = h.rd(0xC0D9);
                h.cp(0x90);
                if h.zero {
                    b02_6a19(h);
                }
                h.a = h.rd(0xC0D9);
                h.cp(0xB0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x74;
                h.wr(0xFFC9, h.a);
                h.a = 0x22;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DE);
                b02_6a80(h);
                h.a = h.rd(0xC0FD);
                h.cp(0x10);
                if h.carry {
                    pc = 0x6692;
                    continue;
                }
                pc = 0x65B9;
            }
            0x65B9 => {
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0E4);
                b02_6a80(h);
                h.a = h.rd(0xC0E5);
                h.sub(0x02);
                h.wr(0xC0E5, h.a);
                h.a = h.rd(0xC0E6);
                h.add(0x02);
                h.wr(0xC0E6, h.a);
                h.a = h.rd(0xC0E5);
                h.cp(0x10);
                if h.zero {
                    b02_6a25(h);
                }
                h.a = h.rd(0xC0E5);
                let v = h.a;
                h.or(v);
                if h.zero {
                    b02_6a43(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x74;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0EA);
                b02_6a80(h);
                h.a = h.rd(0xC0FD);
                h.cp(0x30);
                if h.carry {
                    pc = 0x6692;
                    continue;
                }
                pc = 0x6604;
            }
            0x6604 => {
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x22;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.a = h.rd(0xC0D9);
                h.add(0x02);
                h.wr(0xC0D9, h.a);
                h.a = h.rd(0xC0DA);
                h.add(0x02);
                h.wr(0xC0DA, h.a);
                h.a = h.rd(0xC0D9);
                h.cp(0x80);
                if h.zero {
                    b02_6a19(h);
                }
                h.a = h.rd(0xC0D9);
                h.cp(0xB0);
                if h.zero {
                    b02_6a37(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x74;
                h.wr(0xFFC9, h.a);
                h.a = 0x22;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DE);
                b02_6a80(h);
                h.a = h.rd(0xC0FD);
                h.cp(0x40);
                if h.carry {
                    pc = 0x6692;
                    continue;
                }
                pc = 0x664F;
            }
            0x664F => {
                h.a = 0x00;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0E4);
                b02_6a80(h);
                h.a = h.rd(0xC0E5);
                h.sub(0x02);
                h.wr(0xC0E5, h.a);
                h.a = h.rd(0xC0E6);
                h.add(0x02);
                h.wr(0xC0E6, h.a);
                h.a = h.rd(0xC0E5);
                h.cp(0x20);
                if h.zero {
                    b02_6a25(h);
                }
                h.a = h.rd(0xC0E5);
                let v = h.a;
                h.or(v);
                if h.zero {
                    b02_6a43(h);
                }
                h.a = 0x01;
                h.wr(0xFFC7, h.a);
                h.a = 0x74;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0EA);
                b02_6a80(h);
                pc = 0x6692;
            }
            0x6692 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0xB4);
                if h.carry {
                    return;
                }
                pc = 0x669C;
            }
            0x669C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC0D8);
                b02_69a6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$66AB`: reads `$C0D8`, `$C0DA`, `$C0DE`, `$C0E0`, `$C0E4`, `$C0E6`, `$C0EA`, `$C0EC` ...; writes `$C0DA`, `$C0E0`, `$C0E6`, `$C0EC`, `$C0F2`, `$C0F8`, `$C0FD`, `$FFC7` ...; calls `$02:$6A13`, `$02:$6A1F`, `$02:$6A25`, `$02:$6A2B`, `$02:$6A31`, `$02:$6A37`, `$02:$6A3D`, `$02:$6A43` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_66ab(h: &mut Home) {
    let mut pc: u16 = 0x66AB;
    loop {
        match pc {
            0x66AB => {
                h.a = h.rd(0xC0DE);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x66DF;
                    continue;
                }
                pc = 0x66B1;
            }
            0x66B1 => {
                h.a = 0x05;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0DE);
                b02_6a80(h);
                h.a = h.rd(0xC0E0);
                h.sub(0x02);
                h.wr(0xC0E0, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x14);
                if !h.zero {
                    pc = 0x66D5;
                    continue;
                }
                pc = 0x66D2;
            }
            0x66D2 => {
                b02_6a31(h);
                pc = 0x66D5;
            }
            0x66D5 => {
                h.a = h.rd(0xC0E0);
                h.cp(0xF0);
                if h.carry {
                    pc = 0x66DF;
                    continue;
                }
                pc = 0x66DC;
            }
            0x66DC => {
                b02_6a3d(h);
                pc = 0x66DF;
            }
            0x66DF => {
                h.a = h.rd(0xC0F6);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6713;
                    continue;
                }
                pc = 0x66E5;
            }
            0x66E5 => {
                h.a = 0x05;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0F6);
                b02_6a80(h);
                h.a = h.rd(0xC0F8);
                h.sub(0x02);
                h.wr(0xC0F8, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x28);
                if !h.zero {
                    pc = 0x6709;
                    continue;
                }
                pc = 0x6706;
            }
            0x6706 => {
                b02_6a25(h);
                pc = 0x6709;
            }
            0x6709 => {
                h.a = h.rd(0xC0F8);
                h.cp(0xF0);
                if h.carry {
                    pc = 0x6713;
                    continue;
                }
                pc = 0x6710;
            }
            0x6710 => {
                b02_6a55(h);
                pc = 0x6713;
            }
            0x6713 => {
                h.a = h.rd(0xC0EA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6747;
                    continue;
                }
                pc = 0x6719;
            }
            0x6719 => {
                h.a = 0x05;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0EA);
                b02_6a80(h);
                h.a = h.rd(0xC0EC);
                h.sub(0x02);
                h.wr(0xC0EC, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x3C);
                if !h.zero {
                    pc = 0x673D;
                    continue;
                }
                pc = 0x673A;
            }
            0x673A => {
                b02_6a1f(h);
                pc = 0x673D;
            }
            0x673D => {
                h.a = h.rd(0xC0EC);
                h.cp(0xF0);
                if h.carry {
                    pc = 0x6747;
                    continue;
                }
                pc = 0x6744;
            }
            0x6744 => {
                b02_6a49(h);
                pc = 0x6747;
            }
            0x6747 => {
                h.a = h.rd(0xC0E4);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x677B;
                    continue;
                }
                pc = 0x674D;
            }
            0x674D => {
                h.a = 0x05;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0E4);
                b02_6a80(h);
                h.a = h.rd(0xC0E6);
                h.sub(0x02);
                h.wr(0xC0E6, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x50);
                if !h.zero {
                    pc = 0x6771;
                    continue;
                }
                pc = 0x676E;
            }
            0x676E => {
                b02_6a2b(h);
                pc = 0x6771;
            }
            0x6771 => {
                h.a = h.rd(0xC0E6);
                h.cp(0xF0);
                if h.carry {
                    pc = 0x677B;
                    continue;
                }
                pc = 0x6778;
            }
            0x6778 => {
                b02_6a43(h);
                pc = 0x677B;
            }
            0x677B => {
                h.a = h.rd(0xC0F0);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x67AF;
                    continue;
                }
                pc = 0x6781;
            }
            0x6781 => {
                h.a = 0x05;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0F0);
                b02_6a80(h);
                h.a = h.rd(0xC0F2);
                h.sub(0x02);
                h.wr(0xC0F2, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x64);
                if !h.zero {
                    pc = 0x67A5;
                    continue;
                }
                pc = 0x67A2;
            }
            0x67A2 => {
                b02_6a13(h);
                pc = 0x67A5;
            }
            0x67A5 => {
                h.a = h.rd(0xC0F2);
                h.cp(0xF0);
                if h.carry {
                    pc = 0x67AF;
                    continue;
                }
                pc = 0x67AC;
            }
            0x67AC => {
                b02_6a4f(h);
                pc = 0x67AF;
            }
            0x67AF => {
                h.a = h.rd(0xC0D8);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x67D9;
                    continue;
                }
                pc = 0x67B5;
            }
            0x67B5 => {
                h.a = 0x05;
                h.wr(0xFFC7, h.a);
                h.a = 0x70;
                h.wr(0xFFC9, h.a);
                h.a = 0x02;
                h.wr(0xFFCA, h.a);
                h.set_hl(0xC0D8);
                b02_6a80(h);
                h.a = h.rd(0xC0DA);
                h.sub(0x02);
                h.wr(0xC0DA, h.a);
                h.a = h.rd(0xC0DA);
                h.cp(0xF0);
                if h.carry {
                    pc = 0x67D9;
                    continue;
                }
                pc = 0x67D6;
            }
            0x67D6 => {
                b02_6a37(h);
                pc = 0x67D9;
            }
            0x67D9 => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC0FD);
                h.cp(0xB4);
                if h.carry {
                    return;
                }
                pc = 0x67E3;
            }
            0x67E3 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$67EC`: reads `$C8A6`, `$C8A7`; writes `$C0FD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_67ec(h: &mut Home) {
    let mut pc: u16 = 0x67EC;
    loop {
        match pc {
            0x67EC => {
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
                h.cp(0x10);
                if !h.zero {
                    return;
                }
                pc = 0x6812;
            }
            0x6812 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9CB);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$681F`: reads `$C0FD`; writes `$C0FD`, `$C89B`, `$C89C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_681f(h: &mut Home) {
    let mut pc: u16 = 0x681F;
    loop {
        match pc {
            0x681F => {
                h.set_hl(0xC0FD);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC89B, h.a);
                h.a = 0xFF;
                h.wr(0xC89C, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x06);
                if h.carry {
                    return;
                }
                pc = 0x6833;
            }
            0x6833 => {
                h.a = 0xC1;
                h.wr(0xC89B, h.a);
                h.a = 0xD2;
                h.wr(0xC89C, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x0C);
                if h.carry {
                    return;
                }
                pc = 0x6843;
            }
            0x6843 => {
                h.a = 0x00;
                h.wr(0xC89B, h.a);
                h.a = 0xFF;
                h.wr(0xC89C, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x12);
                if h.carry {
                    return;
                }
                pc = 0x6853;
            }
            0x6853 => {
                h.a = 0xC1;
                h.wr(0xC89B, h.a);
                h.a = 0xD2;
                h.wr(0xC89C, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x18);
                if h.carry {
                    return;
                }
                pc = 0x6863;
            }
            0x6863 => {
                h.a = 0x00;
                h.wr(0xC89B, h.a);
                h.a = 0xFF;
                h.wr(0xC89C, h.a);
                h.a = h.rd(0xC0FD);
                h.cp(0x1E);
                if h.carry {
                    return;
                }
                pc = 0x6873;
            }
            0x6873 => {
                h.a = 0xC1;
                h.wr(0xC89B, h.a);
                h.a = 0xD2;
                h.wr(0xC89C, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC0FD, h.a);
                h.set_hl(0xC0FC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$6886`: writes `$C0D8`, `$C0FC`, `$D951`, `$D9CB`; calls home routines `$00:$1688`; hands off to `$1688`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6886(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xC0FC, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC0D8, h.a);
    h.a = 0x03;
    h.call_out(0x1688);
    h.set_hl(0xC88F);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9CB, h.a);
    h.a = 0x08;
    h.wr(0xD951, h.a);
}

/// `$02:$68A1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_68a1(h: &mut Home) {
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x80;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x50;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x30;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$68C6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_68c6(h: &mut Home) {
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x20;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x50;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x30;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$68EB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_68eb(h: &mut Home) {
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x70;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x10;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$6911`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6911(h: &mut Home) {
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x30;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x50;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$6924`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6924(h: &mut Home) {
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x70;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x50;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$6937`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6937(h: &mut Home) {
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x40;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x20;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x20;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$695C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_695c(h: &mut Home) {
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x60;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x80;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x20;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$6981`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6981(h: &mut Home) {
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xA0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x30;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x80;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x50;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$69A6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_69a6(h: &mut Home) {
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x08;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x90;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x18;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x90;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x28;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x90;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x78;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x90;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x88;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x90;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x98;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x90;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x00;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0x02;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$02:$6A13`: writes `$C0D8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a13(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC0D8, h.a);
}

/// `$02:$6A19`: writes `$C0DE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a19(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC0DE, h.a);
}

/// `$02:$6A1F`: writes `$C0E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a1f(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC0E4, h.a);
}

/// `$02:$6A25`: writes `$C0EA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a25(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC0EA, h.a);
}

/// `$02:$6A2B`: writes `$C0F0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a2b(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC0F0, h.a);
}

/// `$02:$6A31`: writes `$C0F6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a31(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC0F6, h.a);
}

/// `$02:$6A37`: writes `$C0D8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a37(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xC0D8, h.a);
}

/// `$02:$6A3D`: writes `$C0DE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a3d(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xC0DE, h.a);
}

/// `$02:$6A43`: writes `$C0E4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a43(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xC0E4, h.a);
}

/// `$02:$6A49`: writes `$C0EA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a49(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xC0EA, h.a);
}

/// `$02:$6A4F`: writes `$C0F0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a4f(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xC0F0, h.a);
}

/// `$02:$6A55`: writes `$C0F6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a55(h: &mut Home) {
    h.a = 0x01;
    h.wr(0xC0F6, h.a);
}

/// `$02:$6A5B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a5b(h: &mut Home) {
    let mut pc: u16 = 0x6A5B;
    loop {
        match pc {
            0x6A5B => {
                h.a = h.d;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.e;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x6A5B;
                    continue;
                }
                pc = 0x6A64;
            }
            0x6A64 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$6A65`: calls home routines `$00:$0D91`; hands off to `$0D91`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a65(h: &mut Home) {
    h.set_de(0x6A6C);
    h.call_out(0x0D91);
}

/// `$02:$6A80`: reads `$C0FE`, `$C0FF`, `$FFC7`; writes `$C0FE`, `$C0FF`, `$FFC3`, `$FFC4`, `$FFC5`, `$FFC6`, `$FFC8`, `$FFD3`; calls `$02:$6A65`, `$02:$6AFF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6a80(h: &mut Home) {
    let mut pc: u16 = 0x6A80;
    loop {
        match pc {
            0x6A80 => {
                h.a = h.l;
                h.wr(0xC0FE, h.a);
                h.a = h.h;
                h.wr(0xC0FF, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6A8B;
            }
            0x6A8B => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFFC4, h.a);
                h.wr(0xFFC6, h.a);
                h.wr(0xFFD3, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFC3, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFC5, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFC8, h.a);
                b02_6a65(h);
                h.a = h.rd(0xC0FE);
                h.l = h.a;
                h.a = h.rd(0xC0FF);
                h.h = h.a;
                h.a = 0x05;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.e = h.l;
                h.d = h.h;
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(h.de(), h.a);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6AB5;
            }
            0x6AB5 => {
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.de(), h.a);
                h.set_hl(0x4E17);
                h.a = h.rd(0xFFC7);
                b02_6aff(h);
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_sub(1));
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6ADA;
                    continue;
                }
                pc = 0x6ACF;
            }
            0x6ACF => {
                h.cp(0xFE);
                if h.zero {
                    pc = 0x6AE6;
                    continue;
                }
                pc = 0x6AD3;
            }
            0x6AD3 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                return;
            }
            0x6ADA => {
                h.a = h.rd(0xC0FE);
                h.l = h.a;
                h.a = h.rd(0xC0FF);
                h.h = h.a;
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                return;
            }
            0x6AE6 => {
                h.set_hl(0x4E17);
                h.a = h.rd(0xFFC7);
                b02_6aff(h);
                let v = h.a;
                h.xor(v);
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.a;
                h.xor(v);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$02:$6AFF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6aff(h: &mut Home) {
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

/// `$02:$6B0A`: reads `$D7B4`, `$D7B5`; writes `$FFC8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b02_6b0a(h: &mut Home) {
    h.a = h.rd(0xD7B4);
    h.c = h.a;
    h.a = h.rd(0xD7B5);
    h.b = h.a;
    h.set_hl(0x40E3);
    h.a = h.rd(h.bc());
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
    h.set_bc(h.bc().wrapping_add(1));
    h.a = h.rd(h.bc());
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
    h.set_bc(h.bc().wrapping_add(1));
    h.a = h.rd(h.bc());
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.wr(0xFFC8, h.a);
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b02_4028" => b02_4028(h),
        "b02_4096" => b02_4096(h),
        "b02_409c" => b02_409c(h),
        "b02_409f" => b02_409f(h),
        "b02_40b3" => b02_40b3(h),
        "b02_4e9f" => b02_4e9f(h),
        "b02_4ebf" => b02_4ebf(h),
        "b02_4f85" => b02_4f85(h),
        "b02_5012" => b02_5012(h),
        "b02_509f" => b02_509f(h),
        "b02_512c" => b02_512c(h),
        "b02_5138" => b02_5138(h),
        "b02_517e" => b02_517e(h),
        "b02_5224" => b02_5224(h),
        "b02_528a" => b02_528a(h),
        "b02_5331" => b02_5331(h),
        "b02_53d8" => b02_53d8(h),
        "b02_547f" => b02_547f(h),
        "b02_5526" => b02_5526(h),
        "b02_55d8" => b02_55d8(h),
        "b02_568b" => b02_568b(h),
        "b02_5732" => b02_5732(h),
        "b02_581f" => b02_581f(h),
        "b02_590f" => b02_590f(h),
        "b02_59b6" => b02_59b6(h),
        "b02_5a5d" => b02_5a5d(h),
        "b02_5ae6" => b02_5ae6(h),
        "b02_5b35" => b02_5b35(h),
        "b02_5b80" => b02_5b80(h),
        "b02_5b8e" => b02_5b8e(h),
        "b02_5bb6" => b02_5bb6(h),
        "b02_5bf8" => b02_5bf8(h),
        "b02_5c08" => b02_5c08(h),
        "b02_5c18" => b02_5c18(h),
        "b02_5c28" => b02_5c28(h),
        "b02_5c38" => b02_5c38(h),
        "b02_5c48" => b02_5c48(h),
        "b02_5c58" => b02_5c58(h),
        "b02_5c6d" => b02_5c6d(h),
        "b02_5ca2" => b02_5ca2(h),
        "b02_5d06" => b02_5d06(h),
        "b02_5d17" => b02_5d17(h),
        "b02_5d36" => b02_5d36(h),
        "b02_5d4b" => b02_5d4b(h),
        "b02_5d69" => b02_5d69(h),
        "b02_5df7" => b02_5df7(h),
        "b02_5e98" => b02_5e98(h),
        "b02_5ea9" => b02_5ea9(h),
        "b02_5ec9" => b02_5ec9(h),
        "b02_5ee7" => b02_5ee7(h),
        "b02_5f24" => b02_5f24(h),
        "b02_5f3d" => b02_5f3d(h),
        "b02_5f70" => b02_5f70(h),
        "b02_5fa7" => b02_5fa7(h),
        "b02_5ff8" => b02_5ff8(h),
        "b02_602e" => b02_602e(h),
        "b02_6105" => b02_6105(h),
        "b02_616a" => b02_616a(h),
        "b02_648c" => b02_648c(h),
        "b02_649f" => b02_649f(h),
        "b02_64cc" => b02_64cc(h),
        "b02_650d" => b02_650d(h),
        "b02_66ab" => b02_66ab(h),
        "b02_67ec" => b02_67ec(h),
        "b02_681f" => b02_681f(h),
        "b02_6886" => b02_6886(h),
        "b02_68a1" => b02_68a1(h),
        "b02_68c6" => b02_68c6(h),
        "b02_68eb" => b02_68eb(h),
        "b02_6911" => b02_6911(h),
        "b02_6924" => b02_6924(h),
        "b02_6937" => b02_6937(h),
        "b02_695c" => b02_695c(h),
        "b02_6981" => b02_6981(h),
        "b02_69a6" => b02_69a6(h),
        "b02_6a13" => b02_6a13(h),
        "b02_6a19" => b02_6a19(h),
        "b02_6a1f" => b02_6a1f(h),
        "b02_6a25" => b02_6a25(h),
        "b02_6a2b" => b02_6a2b(h),
        "b02_6a31" => b02_6a31(h),
        "b02_6a37" => b02_6a37(h),
        "b02_6a3d" => b02_6a3d(h),
        "b02_6a43" => b02_6a43(h),
        "b02_6a49" => b02_6a49(h),
        "b02_6a4f" => b02_6a4f(h),
        "b02_6a55" => b02_6a55(h),
        "b02_6a5b" => b02_6a5b(h),
        "b02_6a65" => b02_6a65(h),
        "b02_6a80" => b02_6a80(h),
        "b02_6aff" => b02_6aff(h),
        "b02_6b0a" => b02_6b0a(h),
        _ => return false,
    }
    true
}
