//! Bank `$06` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank06.py` runs each routine against the ROM bytes.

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

/// `$06:$400F` (also entered at `$06:$4028`): reads `$C8EB`, `$C91E`; calls `$06:$4043`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_400f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x400F;
    loop {
        match pc {
            0x400F => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x4015;
            }
            0x4015 => {
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    return;
                }
                pc = 0x4018;
            }
            0x4018 => {
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    return;
                }
                pc = 0x401B;
            }
            0x401B => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x401E;
            }
            0x401E => {
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x4028;
                    continue;
                }
                pc = 0x4022;
            }
            0x4022 => {
                h.a = h.rd(0xC91E);
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x4028;
            }
            0x4028 => {
                h.set_hl(0xD7D2);
                pc = 0x402B;
            }
            0x402B => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x402F;
            }
            0x402F => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.cp(0xFF);
                st.push(h.hl());
                if !h.zero {
                    b06_4043(h);
                }
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x402B;
                continue;
            }
            _ => return,
        }
    }
}

/// `$06:$4028`: calls `$06:$4043`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4028(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4028;
    loop {
        match pc {
            0x4028 => {
                h.set_hl(0xD7D2);
                pc = 0x402B;
            }
            0x402B => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x402F;
            }
            0x402F => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.cp(0xFF);
                st.push(h.hl());
                if !h.zero {
                    b06_4043(h);
                }
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x402B;
                continue;
            }
            _ => return,
        }
    }
}

/// `$06:$4043`: reads `$C899`, `$C8A6`, `$C8EB`, `$C925`, `$C926`, `$D7B4`, `$D7B5`, `$D8D7` ...; writes `$D7B4`, `$D7B5`, `$FFD5`, `$FFD6`; dispatches through `rst $00` jump tables of 16 entries; calls `$06:$4070`, `$06:$4090`, `$06:$4100`, `$06:$4122`, `$06:$41A5`, `$06:$4266`, `$06:$42D7`, `$06:$4309` ...; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4043(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4043;
    loop {
        match pc {
            0x4043 => {
                h.a = h.l;
                h.wr(0xFFD5, h.a);
                h.a = h.h;
                h.wr(0xFFD6, h.a);
                h.a = h.rd(h.hl());
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    return;
                }
                pc = 0x404D;
            }
            0x404D => {
                h.and(0x0F);
                h.set_hl(0x4050);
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
            0x40B1 => {
                h.a = h.rd(0xC8A6);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x40B9;
            }
            0x40B9 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x40FD;
                    continue;
                }
                pc = 0x40C8;
            }
            0x40C8 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.and(0x01);
                h.xor(0x01);
                let v = h.a;
                h.add(v);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x40FD;
                    continue;
                }
                pc = 0x40D6;
            }
            0x40D6 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x40FD;
                    continue;
                }
                pc = 0x40DD;
            }
            0x40DD => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_4100(h);
                h.a = h.c;
                h.sub(h.e);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.b = h.a;
                h.a = h.c;
                h.or(h.b);
                if !h.zero {
                    pc = 0x40FD;
                    continue;
                }
                pc = 0x40EC;
            }
            0x40EC => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x01);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x10);
                pc = 0x40FD;
            }
            0x40FD => {
                pc = 0x4A48;
                continue;
            }
            0x4691 => {
                h.a = h.rd(0xC925);
                h.b = h.a;
                h.a = h.rd(0xC926);
                h.cp(h.b);
                if !h.zero {
                    return;
                }
                pc = 0x469A;
            }
            0x469A => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x46A0;
            }
            0x46A0 => {
                h.a = h.rd(0xC8A6);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x46A8;
            }
            0x46A8 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x46F1;
                    continue;
                }
                pc = 0x46B7;
            }
            0x46B7 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x46F1;
                    continue;
                }
                pc = 0x46C6;
            }
            0x46C6 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x46F1;
                    continue;
                }
                pc = 0x46CD;
            }
            0x46CD => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_46f4(h);
                h.cp(0x00);
                if h.zero {
                    pc = 0x46F1;
                    continue;
                }
                pc = 0x46D6;
            }
            0x46D6 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x46E1;
                    continue;
                }
                pc = 0x46DA;
            }
            0x46DA => {
                h.a = h.rd(0xC899);
                h.and(0xC0);
                if !h.zero {
                    pc = 0x46F1;
                    continue;
                }
                pc = 0x46E1;
            }
            0x46E1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(0xC899);
                h.and(0x03);
                h.wr(h.hl(), h.a);
                pc = 0x46F1;
            }
            0x46F1 => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                return;
            }
            0x4070 => {
                b06_4070(h);
                return;
            }
            0x4090 => {
                b06_4090(h);
                return;
            }
            0x4122 => {
                b06_4122(h);
                return;
            }
            0x41A5 => {
                b06_41a5(h);
                return;
            }
            0x4266 => {
                b06_4266(h);
                return;
            }
            0x42D7 => {
                b06_42d7(h);
                return;
            }
            0x4309 => {
                b06_4309(h);
                return;
            }
            0x433F => {
                b06_433f(h);
                return;
            }
            0x43B0 => {
                b06_43b0(h);
                return;
            }
            0x441F => {
                b06_441f(h);
                return;
            }
            0x44C5 => {
                b06_44c5(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4070`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4070(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4070;
    loop {
        match pc {
            0x4070 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x408D;
                    continue;
                }
                pc = 0x407E;
            }
            0x407E => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4085;
            }
            0x4085 => {
                h.a = h.rd(0xC8A6);
                h.and(0x07);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x408D;
            }
            0x408D => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$4090`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4090(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4090;
    loop {
        match pc {
            0x4090 => {
                h.a = h.rd(0xC8A6);
                h.and(0x07);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x4098;
            }
            0x4098 => {
                h.a = h.rd(0xC8A6);
                h.and(0x0F);
                if !h.zero {
                    pc = 0x40AE;
                    continue;
                }
                pc = 0x409F;
            }
            0x409F => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x03);
                h.wr(h.hl(), h.a);
                pc = 0x40AE;
            }
            0x40AE => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$4100`: reads `$FFD5`, `$FFD6`; dispatches through `rst $00` jump tables of 2 entries; calls `$06:$4110`, `$06:$4119`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4100(h: &mut Home) {
    let mut pc: u16 = 0x4100;
    loop {
        match pc {
            0x4100 => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0x410C);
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
            0x4110 => {
                b06_4110(h);
                return;
            }
            0x4119 => {
                b06_4119(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4110`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4110(h: &mut Home) {
    let mut pc: u16 = 0x4110;
    loop {
        match pc {
            0x4110 => {
                h.set_bc(0x0001);
                h.set_de(0x0020);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4119`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4119(h: &mut Home) {
    let mut pc: u16 = 0x4119;
    loop {
        match pc {
            0x4119 => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFE0);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4122`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; calls `$06:$416D`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4122(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4122;
    loop {
        match pc {
            0x4122 => {
                h.a = h.rd(0xC8A6);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x412A;
            }
            0x412A => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x416A;
                    continue;
                }
                pc = 0x4139;
            }
            0x4139 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.and(0x03);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x416A;
                    continue;
                }
                pc = 0x4143;
            }
            0x4143 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x416A;
                    continue;
                }
                pc = 0x414A;
            }
            0x414A => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_416d(h);
                h.a = h.c;
                h.sub(h.e);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.b = h.a;
                h.a = h.c;
                h.or(h.b);
                if !h.zero {
                    pc = 0x416A;
                    continue;
                }
                pc = 0x4159;
            }
            0x4159 => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.and(0x03);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x10);
                pc = 0x416A;
            }
            0x416A => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$416D`: reads `$FFD5`, `$FFD6`; dispatches through `rst $00` jump tables of 4 entries; calls `$06:$4181`, `$06:$418A`, `$06:$4193`, `$06:$419C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_416d(h: &mut Home) {
    let mut pc: u16 = 0x416D;
    loop {
        match pc {
            0x416D => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0x4179);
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
            0x4181 => {
                b06_4181(h);
                return;
            }
            0x418A => {
                b06_418a(h);
                return;
            }
            0x4193 => {
                b06_4193(h);
                return;
            }
            0x419C => {
                b06_419c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4181`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4181(h: &mut Home) {
    let mut pc: u16 = 0x4181;
    loop {
        match pc {
            0x4181 => {
                h.set_bc(0x0001);
                h.set_de(0x0020);
                pc = 0x4A01;
                continue;
            }
            0x4A01 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4A07;
            }
            0x4A07 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A47;
                    continue;
                }
                pc = 0x4A3B;
            }
            0x4A3B => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A47;
            }
            0x4A47 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$418A`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_418a(h: &mut Home) {
    let mut pc: u16 = 0x418A;
    loop {
        match pc {
            0x418A => {
                h.set_bc(0xFFFF);
                h.set_de(0x0000);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4193`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4193(h: &mut Home) {
    let mut pc: u16 = 0x4193;
    loop {
        match pc {
            0x4193 => {
                h.set_bc(0xFFFF);
                h.set_de(0x0000);
                pc = 0x4A01;
                continue;
            }
            0x4A01 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4A07;
            }
            0x4A07 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A47;
                    continue;
                }
                pc = 0x4A3B;
            }
            0x4A3B => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A47;
            }
            0x4A47 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$419C`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_419c(h: &mut Home) {
    let mut pc: u16 = 0x419C;
    loop {
        match pc {
            0x419C => {
                h.set_bc(0x0001);
                h.set_de(0x0020);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$41A5`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; calls `$06:$41FA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_41a5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x41A5;
    loop {
        match pc {
            0x41A5 => {
                h.a = h.rd(0xC8A6);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x41AD;
            }
            0x41AD => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x41F7;
                    continue;
                }
                pc = 0x41BC;
            }
            0x41BC => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.and(0x07);
                h.set_de(0x425E);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x41F7;
                    continue;
                }
                pc = 0x41D0;
            }
            0x41D0 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x41F7;
                    continue;
                }
                pc = 0x41D7;
            }
            0x41D7 => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_41fa(h);
                h.a = h.c;
                h.sub(h.e);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.b = h.a;
                h.a = h.c;
                h.or(h.b);
                if !h.zero {
                    pc = 0x41F7;
                    continue;
                }
                pc = 0x41E6;
            }
            0x41E6 => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x07);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x10);
                pc = 0x41F7;
            }
            0x41F7 => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$41FA`: reads `$FFD5`, `$FFD6`; dispatches through `rst $00` jump tables of 8 entries; calls `$06:$4216`, `$06:$421F`, `$06:$4228`, `$06:$4231`, `$06:$423A`, `$06:$4243`, `$06:$424C`, `$06:$4255`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_41fa(h: &mut Home) {
    let mut pc: u16 = 0x41FA;
    loop {
        match pc {
            0x41FA => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0x4206);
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
            0x4216 => {
                b06_4216(h);
                return;
            }
            0x421F => {
                b06_421f(h);
                return;
            }
            0x4228 => {
                b06_4228(h);
                return;
            }
            0x4231 => {
                b06_4231(h);
                return;
            }
            0x423A => {
                b06_423a(h);
                return;
            }
            0x4243 => {
                b06_4243(h);
                return;
            }
            0x424C => {
                b06_424c(h);
                return;
            }
            0x4255 => {
                b06_4255(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4216`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4216(h: &mut Home) {
    let mut pc: u16 = 0x4216;
    loop {
        match pc {
            0x4216 => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFD0);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$421F`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_421f(h: &mut Home) {
    let mut pc: u16 = 0x421F;
    loop {
        match pc {
            0x421F => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFD0);
                pc = 0x4A01;
                continue;
            }
            0x4A01 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4A07;
            }
            0x4A07 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A47;
                    continue;
                }
                pc = 0x4A3B;
            }
            0x4A3B => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A47;
            }
            0x4A47 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4228`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4228(h: &mut Home) {
    let mut pc: u16 = 0x4228;
    loop {
        match pc {
            0x4228 => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFA0);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4231`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4231(h: &mut Home) {
    let mut pc: u16 = 0x4231;
    loop {
        match pc {
            0x4231 => {
                h.set_bc(0x0001);
                h.set_de(0x0000);
                pc = 0x4A01;
                continue;
            }
            0x4A01 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4A07;
            }
            0x4A07 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A47;
                    continue;
                }
                pc = 0x4A3B;
            }
            0x4A3B => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A47;
            }
            0x4A47 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$423A`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_423a(h: &mut Home) {
    let mut pc: u16 = 0x423A;
    loop {
        match pc {
            0x423A => {
                h.set_bc(0x0001);
                h.set_de(0xFFD0);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4243`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4243(h: &mut Home) {
    let mut pc: u16 = 0x4243;
    loop {
        match pc {
            0x4243 => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFD0);
                pc = 0x4A01;
                continue;
            }
            0x4A01 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4A07;
            }
            0x4A07 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A47;
                    continue;
                }
                pc = 0x4A3B;
            }
            0x4A3B => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A47;
            }
            0x4A47 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$424C`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_424c(h: &mut Home) {
    let mut pc: u16 = 0x424C;
    loop {
        match pc {
            0x424C => {
                h.set_bc(0x0001);
                h.set_de(0x0000);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4255`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4255(h: &mut Home) {
    let mut pc: u16 = 0x4255;
    loop {
        match pc {
            0x4255 => {
                h.set_bc(0x0001);
                h.set_de(0x0000);
                pc = 0x4A01;
                continue;
            }
            0x4A01 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4A07;
            }
            0x4A07 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A47;
                    continue;
                }
                pc = 0x4A3B;
            }
            0x4A3B => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A47;
            }
            0x4A47 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4266`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; calls `$06:$42B5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4266(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4266;
    loop {
        match pc {
            0x4266 => {
                h.a = h.rd(0xC8A6);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x426E;
            }
            0x426E => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42B2;
                    continue;
                }
                pc = 0x427D;
            }
            0x427D => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.and(0x01);
                h.xor(0x01);
                let v = h.a;
                h.add(v);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x42B2;
                    continue;
                }
                pc = 0x428B;
            }
            0x428B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x42B2;
                    continue;
                }
                pc = 0x4292;
            }
            0x4292 => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_42b5(h);
                h.a = h.c;
                h.sub(h.e);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.b = h.a;
                h.a = h.c;
                h.or(h.b);
                if !h.zero {
                    pc = 0x42B2;
                    continue;
                }
                pc = 0x42A1;
            }
            0x42A1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x01);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x10);
                pc = 0x42B2;
            }
            0x42B2 => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$42B5`: reads `$FFD5`, `$FFD6`; dispatches through `rst $00` jump tables of 2 entries; calls `$06:$42C5`, `$06:$42CE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_42b5(h: &mut Home) {
    let mut pc: u16 = 0x42B5;
    loop {
        match pc {
            0x42B5 => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0x42C1);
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
            0x42C5 => {
                b06_42c5(h);
                return;
            }
            0x42CE => {
                b06_42ce(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$42C5`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_42c5(h: &mut Home) {
    let mut pc: u16 = 0x42C5;
    loop {
        match pc {
            0x42C5 => {
                h.set_bc(0x0001);
                h.set_de(0x0030);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$42CE`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_42ce(h: &mut Home) {
    let mut pc: u16 = 0x42CE;
    loop {
        match pc {
            0x42CE => {
                h.set_bc(0xFFFF);
                h.set_de(0x0000);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$42D7`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_42d7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x42D7;
    loop {
        match pc {
            0x42D7 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x42F4;
                    continue;
                }
                pc = 0x42E5;
            }
            0x42E5 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x42EC;
            }
            0x42EC => {
                h.a = h.rd(0xC8A6);
                h.and(0x07);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x42F4;
            }
            0x42F4 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4306;
                    continue;
                }
                pc = 0x42FA;
            }
            0x42FA => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4306;
            }
            0x4306 => {
                pc = 0x4A83;
                continue;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$4309`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4309(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4309;
    loop {
        match pc {
            0x4309 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x433C;
                    continue;
                }
                pc = 0x4317;
            }
            0x4317 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x431E;
            }
            0x431E => {
                h.a = h.rd(0xC8A6);
                h.and(0x07);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x4326;
            }
            0x4326 => {
                h.a = h.rd(0xFFD5);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x03);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.l;
                h.add(0x06);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                pc = 0x433C;
            }
            0x433C => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$433F`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; calls `$06:$438E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_433f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x433F;
    loop {
        match pc {
            0x433F => {
                h.a = h.rd(0xC8A6);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x4347;
            }
            0x4347 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x438B;
                    continue;
                }
                pc = 0x4356;
            }
            0x4356 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.and(0x01);
                h.xor(0x01);
                let v = h.a;
                h.add(v);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x438B;
                    continue;
                }
                pc = 0x4364;
            }
            0x4364 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x438B;
                    continue;
                }
                pc = 0x436B;
            }
            0x436B => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_438e(h);
                h.a = h.c;
                h.sub(h.e);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.b = h.a;
                h.a = h.c;
                h.or(h.b);
                if !h.zero {
                    pc = 0x438B;
                    continue;
                }
                pc = 0x437A;
            }
            0x437A => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x01);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x10);
                pc = 0x438B;
            }
            0x438B => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$438E`: reads `$FFD5`, `$FFD6`; dispatches through `rst $00` jump tables of 2 entries; calls `$06:$439E`, `$06:$43A7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_438e(h: &mut Home) {
    let mut pc: u16 = 0x438E;
    loop {
        match pc {
            0x438E => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0x439A);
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
            0x439E => {
                b06_439e(h);
                return;
            }
            0x43A7 => {
                b06_43a7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$439E`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_439e(h: &mut Home) {
    let mut pc: u16 = 0x439E;
    loop {
        match pc {
            0x439E => {
                h.set_bc(0x0001);
                h.set_de(0x0010);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$43A7`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_43a7(h: &mut Home) {
    let mut pc: u16 = 0x43A7;
    loop {
        match pc {
            0x43A7 => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFF0);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$43B0`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; calls `$06:$43FD`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_43b0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x43B0;
    loop {
        match pc {
            0x43B0 => {
                h.a = h.rd(0xC8A6);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x43B8;
            }
            0x43B8 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x43FA;
                    continue;
                }
                pc = 0x43C7;
            }
            0x43C7 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.and(0x01);
                let v = h.a;
                h.add(v);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x43FA;
                    continue;
                }
                pc = 0x43D3;
            }
            0x43D3 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x43FA;
                    continue;
                }
                pc = 0x43DA;
            }
            0x43DA => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_43fd(h);
                h.a = h.c;
                h.sub(h.e);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.b = h.a;
                h.a = h.c;
                h.or(h.b);
                if !h.zero {
                    pc = 0x43FA;
                    continue;
                }
                pc = 0x43E9;
            }
            0x43E9 => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x01);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x10);
                pc = 0x43FA;
            }
            0x43FA => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$43FD`: reads `$FFD5`, `$FFD6`; dispatches through `rst $00` jump tables of 2 entries; calls `$06:$440D`, `$06:$4416`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_43fd(h: &mut Home) {
    let mut pc: u16 = 0x43FD;
    loop {
        match pc {
            0x43FD => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0x4409);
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
            0x440D => {
                b06_440d(h);
                return;
            }
            0x4416 => {
                b06_4416(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$440D`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_440d(h: &mut Home) {
    let mut pc: u16 = 0x440D;
    loop {
        match pc {
            0x440D => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFE0);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4416`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4416(h: &mut Home) {
    let mut pc: u16 = 0x4416;
    loop {
        match pc {
            0x4416 => {
                h.set_bc(0x0001);
                h.set_de(0x0020);
                pc = 0x49BA;
                continue;
            }
            0x49BA => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x49C0;
            }
            0x49C0 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                if !h.zero {
                    pc = 0x4A00;
                    continue;
                }
                pc = 0x49F4;
            }
            0x49F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                pc = 0x4A00;
            }
            0x4A00 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$441F`: reads `$C8A6`, `$C8EB`, `$D7B4`, `$D7B5`, `$D8D7`, `$FF8E`, `$FFD5`, `$FFD6`; writes `$D7B4`, `$D7B5`; calls `$06:$446D`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_441f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x441F;
    loop {
        match pc {
            0x441F => {
                h.a = h.rd(0xC8A6);
                h.and(0x07);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x4427;
            }
            0x4427 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x446A;
                    continue;
                }
                pc = 0x4436;
            }
            0x4436 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x446A;
                    continue;
                }
                pc = 0x4445;
            }
            0x4445 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x446A;
                    continue;
                }
                pc = 0x444C;
            }
            0x444C => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_446d(h);
                h.a = h.c;
                h.sub(h.e);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.b = h.a;
                h.a = h.c;
                h.or(h.b);
                if !h.zero {
                    pc = 0x446A;
                    continue;
                }
                pc = 0x445B;
            }
            0x445B => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.and(0x01);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                pc = 0x446A;
            }
            0x446A => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$446D`: reads `$FFD5`, `$FFD6`; dispatches through `rst $00` jump tables of 2 entries; calls `$06:$447D`, `$06:$4486`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_446d(h: &mut Home) {
    let mut pc: u16 = 0x446D;
    loop {
        match pc {
            0x446D => {
                h.a = h.rd(0xFFD5);
                h.add(0x08);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(0x4479);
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
            0x447D => {
                b06_447d(h);
                return;
            }
            0x4486 => {
                b06_4486(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$447D`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_447d(h: &mut Home) {
    let mut pc: u16 = 0x447D;
    loop {
        match pc {
            0x447D => {
                h.set_bc(0x0001);
                h.set_de(0x0010);
                pc = 0x448F;
                continue;
            }
            0x448F => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4495;
            }
            0x4495 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4486`: reads `$C8EB`, `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4486(h: &mut Home) {
    let mut pc: u16 = 0x4486;
    loop {
        match pc {
            0x4486 => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFF0);
                pc = 0x448F;
                continue;
            }
            0x448F => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4495;
            }
            0x4495 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$44C5`: reads `$C899`, `$C8A6`, `$C8EB`, `$C925`, `$C926`, `$D7B4`, `$D7B5`, `$D8D7` ...; writes `$D7B4`, `$D7B5`; calls `$06:$4543`, `$06:$457D`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_44c5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x44C5;
    loop {
        match pc {
            0x44C5 => {
                h.a = h.rd(0xC925);
                h.b = h.a;
                h.a = h.rd(0xC926);
                h.cp(h.b);
                if !h.zero {
                    return;
                }
                pc = 0x44CE;
            }
            0x44CE => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    return;
                }
                pc = 0x44D4;
            }
            0x44D4 => {
                h.a = h.rd(0xC8A6);
                h.and(0x01);
                if !h.zero {
                    pc = 0x4AA1;
                    continue;
                }
                pc = 0x44DC;
            }
            0x44DC => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4540;
                    continue;
                }
                pc = 0x44EB;
            }
            0x44EB => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4540;
                    continue;
                }
                pc = 0x44FA;
            }
            0x44FA => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4540;
                    continue;
                }
                pc = 0x4501;
            }
            0x4501 => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b06_4543(h);
                h.cp(0x00);
                if h.zero {
                    pc = 0x4540;
                    continue;
                }
                pc = 0x450A;
            }
            0x450A => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x4524;
                    continue;
                }
                pc = 0x450E;
            }
            0x450E => {
                b06_457d(h);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x04);
                h.a = h.rd(0xC899);
                h.and(0xC0);
                if !h.zero {
                    pc = 0x4540;
                    continue;
                }
                pc = 0x4524;
            }
            0x4524 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x04);
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(0xC899);
                h.and(0x03);
                h.wr(h.hl(), h.a);
                pc = 0x4540;
            }
            0x4540 => {
                pc = 0x4A48;
                continue;
            }
            0x4A48 => {
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x4A5B;
                    continue;
                }
                pc = 0x4A56;
            }
            0x4A56 => {
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x4A5B;
            }
            0x4A5B => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4A6D;
                    continue;
                }
                pc = 0x4A61;
            }
            0x4A61 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                pc = 0x4A6D;
            }
            0x4A6D => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x4A83;
                    continue;
                }
                pc = 0x4A7B;
            }
            0x4A7B => {
                h.a = h.rd(0xFF8E);
                h.add(0x02);
                h.and(0x03);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                pc = 0x4A83;
            }
            0x4A83 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_de(0x4B1B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.l;
                h.add(0x11);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                pc = 0x4AA1;
            }
            0x4AA1 => {
                h.a = h.rd(0xFFD5);
                h.add(0x05);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4AAE;
            }
            0x4AAE => {
                h.b = 0x06;
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.b = 0x03;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4ABC;
                    continue;
                }
                pc = 0x4ABA;
            }
            0x4ABA => {
                h.b = 0x00;
                pc = 0x4ABC;
            }
            0x4ABC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_de(0x4B17);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.add(h.b);
                h.b = h.a;
                h.a = h.l;
                h.add(0x0A);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xD7B4, h.a);
                h.a = h.h;
                h.wr(0xD7B5, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.cp(h.b);
                if !h.zero {
                    pc = 0x4AE8;
                    continue;
                }
                pc = 0x4AE0;
            }
            0x4AE0 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x4AF7;
                    continue;
                }
                pc = 0x4AE7;
            }
            0x4AE7 => {
                return;
            }
            0x4AE8 => {
                h.wr(h.hl(), h.b);
                let v = h.a;
                h.xor(v);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                pc = 0x4AF7;
            }
            0x4AF7 => {
                h.a = h.rd(0xD7B4);
                h.l = h.a;
                h.a = h.rd(0xD7B5);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4B09;
                    continue;
                }
                pc = 0x4B04;
            }
            0x4B04 => {
                h.set_hl(0x0200);
                h.call_out(0x0010);
                return;
            }
            0x4B09 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.hl());
                h.wr(h.hl(), 0x00);
                h.set_hl(0x0200);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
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

/// `$06:$4543`: reads `$C8EB`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFAA`, `$FFD5`, `$FFD6`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$1E31`; calls `$06:$4559`, `$06:$4562`, `$06:$4574`; hands off to `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4543(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4543;
    loop {
        match pc {
            0x4543 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x03);
                h.set_hl(0x4551);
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
            0x456B => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFF0);
                pc = 0x4874;
                continue;
            }
            0x4874 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x487A;
            }
            0x487A => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x488B;
            }
            0x488B => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                st.push(h.bc());
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48CC;
            }
            0x48CC => {
                h.cp(0x0D);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48D0;
            }
            0x48D0 => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48D4;
            }
            0x48D4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x4903 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.d = h.rd(h.hl());
                h.a = h.e;
                h.add(h.c);
                h.e = h.a;
                h.a = h.d;
                h.adc(h.b);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x493C;
                    continue;
                }
                pc = 0x4937;
            }
            0x4937 => {
                h.a = h.e;
                h.cp(0x50);
                if h.carry {
                    pc = 0x496B;
                    continue;
                }
                pc = 0x493C;
            }
            0x493C => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x496B => {
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                h.a = 0x00;
                if !h.zero {
                    return;
                }
                pc = 0x498B;
            }
            0x498B => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                h.a = 0x01;
                return;
            }
            0x4559 => {
                b06_4559(h);
                return;
            }
            0x4562 => {
                b06_4562(h);
                return;
            }
            0x4574 => {
                b06_4574(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4559`: reads `$C8EB`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFAA`, `$FFD5`, `$FFD6`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; calls home routines `$00:$1E31`; hands off to `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4559(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4559;
    loop {
        match pc {
            0x4559 => {
                h.set_bc(0x0001);
                h.set_de(0x0010);
                pc = 0x4874;
                continue;
            }
            0x4874 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x487A;
            }
            0x487A => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x488B;
            }
            0x488B => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                st.push(h.bc());
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48CC;
            }
            0x48CC => {
                h.cp(0x0D);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48D0;
            }
            0x48D0 => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48D4;
            }
            0x48D4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x4903 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.d = h.rd(h.hl());
                h.a = h.e;
                h.add(h.c);
                h.e = h.a;
                h.a = h.d;
                h.adc(h.b);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x493C;
                    continue;
                }
                pc = 0x4937;
            }
            0x4937 => {
                h.a = h.e;
                h.cp(0x50);
                if h.carry {
                    pc = 0x496B;
                    continue;
                }
                pc = 0x493C;
            }
            0x493C => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x496B => {
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                h.a = 0x00;
                if !h.zero {
                    return;
                }
                pc = 0x498B;
            }
            0x498B => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                h.a = 0x01;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4562`: reads `$C8EB`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFAA`, `$FFD5`, `$FFD6`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; calls home routines `$00:$1E31`; hands off to `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4562(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4562;
    loop {
        match pc {
            0x4562 => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFF0);
                pc = 0x472E;
                continue;
            }
            0x472E => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4734;
            }
            0x4734 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x4745;
            }
            0x4745 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                st.push(h.bc());
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x4786;
            }
            0x4786 => {
                h.cp(0x0D);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x478A;
            }
            0x478A => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x478E;
            }
            0x478E => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x47BD => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.d = h.rd(h.hl());
                h.a = h.e;
                h.add(h.c);
                h.e = h.a;
                h.a = h.d;
                h.adc(h.b);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x47F6;
                    continue;
                }
                pc = 0x47F1;
            }
            0x47F1 => {
                h.a = h.e;
                h.cp(0x70);
                if h.carry {
                    pc = 0x4825;
                    continue;
                }
                pc = 0x47F6;
            }
            0x47F6 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x4825 => {
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                h.a = 0x00;
                if !h.zero {
                    return;
                }
                pc = 0x4845;
            }
            0x4845 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                h.a = 0x01;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4574`: reads `$C8EB`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFAA`, `$FFD5`, `$FFD6`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; calls home routines `$00:$1E31`; hands off to `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4574(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4574;
    loop {
        match pc {
            0x4574 => {
                h.set_bc(0x0001);
                h.set_de(0x0010);
                pc = 0x472E;
                continue;
            }
            0x472E => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4734;
            }
            0x4734 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x4745;
            }
            0x4745 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                st.push(h.bc());
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x4786;
            }
            0x4786 => {
                h.cp(0x0D);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x478A;
            }
            0x478A => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x478E;
            }
            0x478E => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x47BD => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.d = h.rd(h.hl());
                h.a = h.e;
                h.add(h.c);
                h.e = h.a;
                h.a = h.d;
                h.adc(h.b);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x47F6;
                    continue;
                }
                pc = 0x47F1;
            }
            0x47F1 => {
                h.a = h.e;
                h.cp(0x70);
                if h.carry {
                    pc = 0x4825;
                    continue;
                }
                pc = 0x47F6;
            }
            0x47F6 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x4825 => {
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                h.a = 0x00;
                if !h.zero {
                    return;
                }
                pc = 0x4845;
            }
            0x4845 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                h.a = 0x01;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$457D`: reads `$D8D7`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFD5`, `$FFD6`; writes `$C915`, `$C916`, `$C917`, `$C918`, `$D8D3`, `$D8D4`, `$D8D7`; calls `$06:$467C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_457d(h: &mut Home) {
    let mut pc: u16 = 0x457D;
    loop {
        match pc {
            0x457D => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.set_bc(0x0010);
                h.a = h.rd(0xFF92);
                h.e = h.a;
                h.a = h.rd(0xFF93);
                h.d = h.a;
                b06_467c(h);
                if !h.zero {
                    pc = 0x45AE;
                    continue;
                }
                pc = 0x4595;
            }
            0x4595 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.set_bc(0x0000);
                h.a = h.rd(0xFF95);
                h.e = h.a;
                h.a = h.rd(0xFF96);
                h.d = h.a;
                b06_467c(h);
                if h.zero {
                    pc = 0x463F;
                    continue;
                }
                pc = 0x45AE;
            }
            0x45AE => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.set_bc(0xFFF0);
                h.a = h.rd(0xFF92);
                h.e = h.a;
                h.a = h.rd(0xFF93);
                h.d = h.a;
                b06_467c(h);
                if !h.zero {
                    pc = 0x45DE;
                    continue;
                }
                pc = 0x45C6;
            }
            0x45C6 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.set_bc(0x0000);
                h.a = h.rd(0xFF95);
                h.e = h.a;
                h.a = h.rd(0xFF96);
                h.d = h.a;
                b06_467c(h);
                if h.zero {
                    pc = 0x463F;
                    continue;
                }
                pc = 0x45DE;
            }
            0x45DE => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.set_bc(0x0000);
                h.a = h.rd(0xFF92);
                h.e = h.a;
                h.a = h.rd(0xFF93);
                h.d = h.a;
                b06_467c(h);
                if !h.zero {
                    pc = 0x460E;
                    continue;
                }
                pc = 0x45F6;
            }
            0x45F6 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.set_bc(0x0010);
                h.a = h.rd(0xFF95);
                h.e = h.a;
                h.a = h.rd(0xFF96);
                h.d = h.a;
                b06_467c(h);
                if h.zero {
                    pc = 0x463F;
                    continue;
                }
                pc = 0x460E;
            }
            0x460E => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.set_bc(0x0000);
                h.a = h.rd(0xFF92);
                h.e = h.a;
                h.a = h.rd(0xFF93);
                h.d = h.a;
                b06_467c(h);
                if !h.zero {
                    pc = 0x463E;
                    continue;
                }
                pc = 0x4626;
            }
            0x4626 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.set_bc(0xFFF0);
                h.a = h.rd(0xFF95);
                h.e = h.a;
                h.a = h.rd(0xFF96);
                h.d = h.a;
                b06_467c(h);
                if h.zero {
                    pc = 0x463F;
                    continue;
                }
                pc = 0x463E;
            }
            0x463E => {
                return;
            }
            0x463F => {
                h.a = h.rd(0xFFD5);
                h.add(0x04);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xD8D4, h.a);
                h.a = 0x70;
                h.wr(0xD8D3, h.a);
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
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
                pc = 0x4661;
            }
            0x4661 => {
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    return;
                }
                pc = 0x4664;
            }
            0x4664 => {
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

/// `$06:$467C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_467c(h: &mut Home) {
    let mut pc: u16 = 0x467C;
    loop {
        match pc {
            0x467C => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.l;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.e;
                h.and(0xF0);
                h.or(0x08);
                h.cp(h.l);
                if !h.zero {
                    return;
                }
                pc = 0x468D;
            }
            0x468D => {
                h.a = h.d;
                h.cp(h.h);
                if !h.zero {
                    return;
                }
                pc = 0x4690;
            }
            0x4690 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$46F4`: reads `$C8EB`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFAA`, `$FFD5`, `$FFD6`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$1E31`; calls `$06:$470A`, `$06:$4713`, `$06:$471C`; hands off to `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_46f4(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x46F4;
    loop {
        match pc {
            0x46F4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x06);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x03);
                h.set_hl(0x4702);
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
                h.set_bc(0x0001);
                h.set_de(0x0010);
                pc = 0x472E;
                continue;
            }
            0x472E => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4734;
            }
            0x4734 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x4745;
            }
            0x4745 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                st.push(h.bc());
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x4786;
            }
            0x4786 => {
                h.cp(0x0D);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x478A;
            }
            0x478A => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x478E;
            }
            0x478E => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x47BD => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.d = h.rd(h.hl());
                h.a = h.e;
                h.add(h.c);
                h.e = h.a;
                h.a = h.d;
                h.adc(h.b);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x47F6;
                    continue;
                }
                pc = 0x47F1;
            }
            0x47F1 => {
                h.a = h.e;
                h.cp(0x70);
                if h.carry {
                    pc = 0x4825;
                    continue;
                }
                pc = 0x47F6;
            }
            0x47F6 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x4825 => {
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                h.a = 0x00;
                if !h.zero {
                    return;
                }
                pc = 0x4845;
            }
            0x4845 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                h.a = 0x01;
                return;
            }
            0x470A => {
                b06_470a(h);
                return;
            }
            0x4713 => {
                b06_4713(h);
                return;
            }
            0x471C => {
                b06_471c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$470A`: reads `$C8EB`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFAA`, `$FFD5`, `$FFD6`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; calls home routines `$00:$1E31`; hands off to `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_470a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x470A;
    loop {
        match pc {
            0x470A => {
                h.set_bc(0x0001);
                h.set_de(0x0010);
                pc = 0x4874;
                continue;
            }
            0x4874 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x487A;
            }
            0x487A => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x488B;
            }
            0x488B => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                st.push(h.bc());
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48CC;
            }
            0x48CC => {
                h.cp(0x0D);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48D0;
            }
            0x48D0 => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48D4;
            }
            0x48D4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x4903 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.d = h.rd(h.hl());
                h.a = h.e;
                h.add(h.c);
                h.e = h.a;
                h.a = h.d;
                h.adc(h.b);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x493C;
                    continue;
                }
                pc = 0x4937;
            }
            0x4937 => {
                h.a = h.e;
                h.cp(0x50);
                if h.carry {
                    pc = 0x496B;
                    continue;
                }
                pc = 0x493C;
            }
            0x493C => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x496B => {
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                h.a = 0x00;
                if !h.zero {
                    return;
                }
                pc = 0x498B;
            }
            0x498B => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                h.a = 0x01;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4713`: reads `$C8EB`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFAA`, `$FFD5`, `$FFD6`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; calls home routines `$00:$1E31`; hands off to `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4713(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4713;
    loop {
        match pc {
            0x4713 => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFF0);
                pc = 0x472E;
                continue;
            }
            0x472E => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x4734;
            }
            0x4734 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x4745;
            }
            0x4745 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                st.push(h.bc());
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x4786;
            }
            0x4786 => {
                h.cp(0x0D);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x478A;
            }
            0x478A => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x47BD;
                    continue;
                }
                pc = 0x478E;
            }
            0x478E => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x47BD => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.d = h.rd(h.hl());
                h.a = h.e;
                h.add(h.c);
                h.e = h.a;
                h.a = h.d;
                h.adc(h.b);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x02);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x47F6;
                    continue;
                }
                pc = 0x47F1;
            }
            0x47F1 => {
                h.a = h.e;
                h.cp(0x70);
                if h.carry {
                    pc = 0x4825;
                    continue;
                }
                pc = 0x47F6;
            }
            0x47F6 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x4825 => {
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                h.a = 0x00;
                if !h.zero {
                    return;
                }
                pc = 0x4845;
            }
            0x4845 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                h.a = 0x01;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$471C`: reads `$C8EB`, `$FF92`, `$FF93`, `$FF95`, `$FF96`, `$FFAA`, `$FFD5`, `$FFD6`; writes `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; calls home routines `$00:$1E31`; hands off to `$1E31`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_471c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x471C;
    loop {
        match pc {
            0x471C => {
                h.set_bc(0xFFFF);
                h.set_de(0xFFF0);
                pc = 0x4874;
                continue;
            }
            0x4874 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x487A;
            }
            0x487A => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x488B;
            }
            0x488B => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.de();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xFFA7, h.a);
                h.a = h.h;
                h.wr(0xFFA8, h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.wr(0xFFA5, h.a);
                h.a = h.h;
                h.wr(0xFFA6, h.a);
                st.push(h.bc());
                h.call_out(0x1E31);
                h.a = h.rd(0xFFAA);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.cp(0x0C);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48CC;
            }
            0x48CC => {
                h.cp(0x0D);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48D0;
            }
            0x48D0 => {
                h.cp(0x0E);
                if h.zero {
                    pc = 0x4903;
                    continue;
                }
                pc = 0x48D4;
            }
            0x48D4 => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x4903 => {
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.d = h.rd(h.hl());
                h.a = h.e;
                h.add(h.c);
                h.e = h.a;
                h.a = h.d;
                h.adc(h.b);
                h.d = h.a;
                h.a = h.rd(0xFFD5);
                h.add(0x03);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.h = h.a;
                h.and(0xF0);
                h.or(0x08);
                h.l = h.a;
                h.a = h.h;
                h.and(0x0F);
                h.h = h.a;
                h.a = h.e;
                h.sub(h.l);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.h);
                h.d = h.a;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x493C;
                    continue;
                }
                pc = 0x4937;
            }
            0x4937 => {
                h.a = h.e;
                h.cp(0x50);
                if h.carry {
                    pc = 0x496B;
                    continue;
                }
                pc = 0x493C;
            }
            0x493C => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x08);
                h.a = 0x02;
                return;
            }
            0x496B => {
                st.push(h.hl());
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.c = h.a;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.c;
                h.and(0x0F);
                h.a = 0x00;
                if !h.zero {
                    return;
                }
                pc = 0x498B;
            }
            0x498B => {
                h.a = h.rd(0xFFD5);
                h.add(0x18);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x1A);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x08);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xFFD5);
                h.add(0x07);
                h.l = h.a;
                h.a = h.rd(0xFFD6);
                h.adc(0x00);
                h.h = h.a;
                h.wr(h.hl(), 0x10);
                h.a = 0x01;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4B1F`: reads `$D8D7`, `$FF92`, `$FF93`, `$FF95`, `$FF96`; calls `$06:$4B58`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4b1f(h: &mut Home) {
    let mut pc: u16 = 0x4B1F;
    loop {
        match pc {
            0x4B1F => {
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) & !(1 << 5);
                h.wr(h.hl(), v);
                h.set_hl(0xD7D2);
                pc = 0x4B27;
            }
            0x4B27 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4B40;
                    continue;
                }
                pc = 0x4B2C;
            }
            0x4B2C => {
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) & !(1 << 5);
                h.wr(h.hl(), v);
                h.a = h.l;
                h.add(0x1B);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x4B27;
                continue;
            }
            0x4B40 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4B45;
            }
            0x4B45 => {
                h.set_hl(0xFFDB);
                h.a = h.rd(0xFF92);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF93);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF95);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(0xFF96);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                b06_4b58(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4B58`: reads `$FFDB`, `$FFDD`; calls `$06:$4BA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4b58(h: &mut Home) {
    let mut pc: u16 = 0x4B58;
    loop {
        match pc {
            0x4B58 => {
                h.a = h.rd(0xFFDB);
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4B6C;
                    continue;
                }
                pc = 0x4B60;
            }
            0x4B60 => {
                h.a = h.rd(0xFFDD);
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4B89;
                    continue;
                }
                pc = 0x4B68;
            }
            0x4B68 => {
                b06_4ba6(h);
                return;
            }
            0x4B6C => {
                h.set_hl(0xFFDB);
                h.a = h.rd(h.hl());
                h.add(0x08);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(0x00);
                h.wr(h.hl(), h.a);
                b06_4ba6(h);
                h.set_hl(0xFFDB);
                h.a = h.rd(h.hl());
                h.sub(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(0x00);
                h.wr(h.hl(), h.a);
                b06_4ba6(h);
                return;
            }
            0x4B89 => {
                h.set_hl(0xFFDD);
                h.a = h.rd(h.hl());
                h.add(0x08);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(0x00);
                h.wr(h.hl(), h.a);
                b06_4ba6(h);
                h.set_hl(0xFFDD);
                h.a = h.rd(h.hl());
                h.sub(0x10);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(0x00);
                h.wr(h.hl(), h.a);
                b06_4ba6(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4BA6`: reads `$FFDB`, `$FFDC`, `$FFDD`, `$FFDE`; writes `$FFD5`, `$FFD6`; calls `$06:$4BF0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4ba6(h: &mut Home) {
    let mut pc: u16 = 0x4BA6;
    loop {
        match pc {
            0x4BA6 => {
                h.a = h.rd(0xFFDB);
                h.l = h.a;
                h.a = h.rd(0xFFDC);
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
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xFFDD);
                h.l = h.a;
                h.a = h.rd(0xFFDE);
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
                h.wr(0xFFD6, h.a);
                h.d = 0x00;
                h.set_hl(0xD7D2);
                pc = 0x4BD3;
            }
            0x4BD3 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4BD7;
            }
            0x4BD7 => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4BE4;
                    continue;
                }
                pc = 0x4BDB;
            }
            0x4BDB => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.cp(0x4D);
                if h.zero {
                    pc = 0x4BE4;
                    continue;
                }
                pc = 0x4BE1;
            }
            0x4BE1 => {
                b06_4bf0(h);
                pc = 0x4BE4;
            }
            0x4BE4 => {
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                pc = 0x4BD3;
                continue;
            }
            _ => return,
        }
    }
}

/// `$06:$4BF0`: writes `$D7BD`; calls `$06:$4C72`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4bf0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4BF0;
    loop {
        match pc {
            0x4BF0 => {
                st.push(h.hl());
                st.push(h.bc());
                st.push(h.de());
                h.a = h.l;
                h.add(0x18);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.a = h.e;
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4C17;
                    continue;
                }
                pc = 0x4C09;
            }
            0x4C09 => {
                h.a = h.l;
                h.and(0x0F);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x4C37;
                    continue;
                }
                pc = 0x4C10;
            }
            0x4C10 => {
                b06_4c72(h);
                if !h.zero {
                    pc = 0x4C6E;
                    continue;
                }
                pc = 0x4C15;
            }
            0x4C15 => {
                pc = 0x4C55;
                continue;
            }
            0x4C17 => {
                st.push(h.hl());
                st.push(h.de());
                h.a = h.e;
                h.add(0x08);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                b06_4c72(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.zero {
                    pc = 0x4C55;
                    continue;
                }
                pc = 0x4C28;
            }
            0x4C28 => {
                h.a = h.e;
                h.add(0xF8);
                h.e = h.a;
                h.a = h.d;
                h.adc(0xFF);
                h.d = h.a;
                b06_4c72(h);
                if !h.zero {
                    pc = 0x4C6E;
                    continue;
                }
                pc = 0x4C35;
            }
            0x4C35 => {
                pc = 0x4C55;
                continue;
            }
            0x4C37 => {
                st.push(h.hl());
                st.push(h.de());
                h.a = h.l;
                h.add(0x08);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                b06_4c72(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.zero {
                    pc = 0x4C55;
                    continue;
                }
                pc = 0x4C48;
            }
            0x4C48 => {
                h.a = h.l;
                h.add(0xF8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                b06_4c72(h);
                if !h.zero {
                    pc = 0x4C6E;
                    continue;
                }
                pc = 0x4C55;
            }
            0x4C55 => {
                h.set_hl(0xFF90);
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.d;
                h.wr(0xD7BD, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                st.push(h.hl());
                h.a = h.l;
                h.add(0x05);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            0x4C6E => {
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

/// `$06:$4C72`: reads `$FFD5`, `$FFD6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4c72(h: &mut Home) {
    let mut pc: u16 = 0x4C72;
    loop {
        match pc {
            0x4C72 => {
                let v = h.d;
                let v = h.swap(v);
                h.d = v;
                let v = h.e;
                let v = h.swap(v);
                h.e = v;
                h.a = h.d;
                h.and(0xF0);
                h.d = h.a;
                h.a = h.e;
                h.and(0x0F);
                h.or(h.d);
                h.b = h.a;
                h.a = h.rd(0xFFD5);
                h.cp(h.b);
                if !h.zero {
                    return;
                }
                pc = 0x4C83;
            }
            0x4C83 => {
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
                h.a = h.rd(0xFFD6);
                h.cp(h.c);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4CBC`: reads `$C8EB`, `$C8EC`, `$C8EF`, `$C91E`, `$C969`; calls `$06:$4D0A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4cbc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4CBC;
    loop {
        match pc {
            0x4CBC => {
                h.a = h.rd(0xC8EC);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4CC1;
            }
            0x4CC1 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    return;
                }
                pc = 0x4CC7;
            }
            0x4CC7 => {
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    return;
                }
                pc = 0x4CCA;
            }
            0x4CCA => {
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x4CCD;
            }
            0x4CCD => {
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x4CD7;
                    continue;
                }
                pc = 0x4CD1;
            }
            0x4CD1 => {
                h.a = h.rd(0xC8EF);
                h.cp(0x0F);
                if h.zero {
                    return;
                }
                pc = 0x4CD7;
            }
            0x4CD7 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x4CEA;
                    continue;
                }
                pc = 0x4CDE;
            }
            0x4CDE => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4CEA;
                    continue;
                }
                pc = 0x4CE4;
            }
            0x4CE4 => {
                h.a = h.rd(0xC91E);
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x4CEA;
            }
            0x4CEA => {
                h.set_de(0xD7D2);
                pc = 0x4CED;
            }
            0x4CED => {
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4CF1;
            }
            0x4CF1 => {
                let v = h.a;
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4CFF;
                    continue;
                }
                pc = 0x4CF5;
            }
            0x4CF5 => {
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_sub(1));
                h.cp(0xFF);
                st.push(h.de());
                if !h.zero {
                    b06_4d0a(h);
                }
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                pc = 0x4CFF;
            }
            0x4CFF => {
                h.a = h.e;
                h.add(0x20);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                pc = 0x4CED;
                continue;
            }
            _ => return,
        }
    }
}

/// `$06:$4D0A`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4d0a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D0A;
    loop {
        match pc {
            0x4D0A => {
                st.push(h.bc());
                st.push(h.de());
                h.a = h.e;
                h.add(0x18);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.set_hl(0xFFC3);
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.add(0x08);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                h.set_de(h.de().wrapping_add(1));
                h.adc(0x00);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.e;
                h.add(0x11);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x4D58;
                    continue;
                }
                pc = 0x4D3A;
            }
            0x4D3A => {
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.e;
                h.add(0xF8);
                h.e = h.a;
                h.a = h.d;
                h.adc(0xFF);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4D54;
                    continue;
                }
                pc = 0x4D4E;
            }
            0x4D4E => {
                h.set_hl(0x0500);
                h.call_out(0x0010);
                pc = 0x4D58;
                continue;
            }
            0x4D54 => {
                h.set_hl(0x0402);
                h.call_out(0x0010);
                pc = 0x4D58;
            }
            0x4D58 => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$4D5A`: reads `$C968`, `$C969`; calls home routines `$00:$1577`; hands off to `$1577`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_4d5a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4D5A;
    loop {
        match pc {
            0x4D5A => {
                h.set_hl(0xD7BE);
                h.b = 0x06;
                h.c = 0x00;
                pc = 0x4D61;
            }
            0x4D61 => {
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x4D65;
            }
            0x4D65 => {
                st.push(h.hl());
                st.push(h.bc());
                h.b = h.a;
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4D7A;
                    continue;
                }
                pc = 0x4D6D;
            }
            0x4D6D => {
                h.set_hl(0x2ADF);
                h.a = h.b;
                let v = h.a;
                h.add(v);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                pc = 0x4D86;
                continue;
            }
            0x4D7A => {
                h.l = h.b;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0xCC);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x4D);
                h.h = h.a;
                pc = 0x4D86;
            }
            0x4D86 => {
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
                    pc = 0x4D99;
                    continue;
                }
                pc = 0x4D93;
            }
            0x4D93 => {
                h.a = h.h;
                h.add(0x07);
                h.h = h.a;
                pc = 0x4DAE;
                continue;
            }
            0x4D99 => {
                h.a = h.rd(0xC968);
                h.cp(0x08);
                if h.zero {
                    pc = 0x4DAE;
                    continue;
                }
                pc = 0x4DA0;
            }
            0x4DA0 => {
                h.cp(0x45);
                if !h.zero {
                    pc = 0x4DAA;
                    continue;
                }
                pc = 0x4DA4;
            }
            0x4DA4 => {
                h.a = h.h;
                h.add(0x02);
                h.h = h.a;
                pc = 0x4DAE;
                continue;
            }
            0x4DAA => {
                h.a = h.h;
                h.add(0x05);
                h.h = h.a;
                pc = 0x4DAE;
            }
            0x4DAE => {
                h.h = h.a;
                h.l = 0x00;
                h.call_out(0x1577);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(h.hl());
                h.cp(0x55);
                if h.zero {
                    pc = 0x4DBF;
                    continue;
                }
                pc = 0x4DBB;
            }
            0x4DBB => {
                h.cp(0x15);
                if !h.zero {
                    pc = 0x4DC5;
                    continue;
                }
                pc = 0x4DBF;
            }
            0x4DBF => {
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x4DC5;
                    continue;
                }
                pc = 0x4DC4;
            }
            0x4DC4 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x4DC5;
            }
            0x4DC5 => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4D61;
                    continue;
                }
                pc = 0x4DCB;
            }
            0x4DCB => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$50C0`: calls `$06:$50C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_50c0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
    b06_50c7(h);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$06:$50C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_50c7(h: &mut Home) {
    let mut pc: u16 = 0x50C7;
    loop {
        match pc {
            0x50C7 => {
                h.b = 0x08;
                pc = 0x50C9;
            }
            0x50C9 => {
                h.a = h.rd(h.de());
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    return;
                }
                pc = 0x50CC;
            }
            0x50CC => {
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x50C9;
                    continue;
                }
                pc = 0x50D0;
            }
            0x50D0 => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$50D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_50d2(h: &mut Home) {
    let mut pc: u16 = 0x50D2;
    loop {
        match pc {
            0x50D2 => {
                h.set_de(0xC0D8);
                h.b = 0x28;
                pc = 0x50D7;
            }
            0x50D7 => {
                h.a = h.rd(h.de());
                h.cp(h.c);
                if h.zero {
                    return;
                }
                pc = 0x50DA;
            }
            0x50DA => {
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x50D7;
                    continue;
                }
                pc = 0x50DE;
            }
            0x50DE => {
                let v = h.b;
                let v = h.inc8(v);
                h.b = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$62A0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_62a0(h: &mut Home) {
    let mut pc: u16 = 0x62A0;
    loop {
        match pc {
            0x62A0 => {
                h.set_hl(0xC905);
                h.set_de(0xC876);
                h.b = 0x08;
                pc = 0x62A8;
            }
            0x62A8 => {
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
                    pc = 0x62A8;
                    continue;
                }
                pc = 0x62B1;
            }
            0x62B1 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6302`: reads `$C91E`; dispatches through `rst $00` jump tables of 5 entries; calls `$06:$6310`, `$06:$6328`, `$06:$63D7`, `$06:$66B8`, `$06:$66C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6302(h: &mut Home) {
    let mut pc: u16 = 0x6302;
    loop {
        match pc {
            0x6302 => {
                h.a = h.rd(0xC91E);
                h.set_hl(0x6306);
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
            0x6310 => {
                b06_6310(h);
                return;
            }
            0x6328 => {
                b06_6328(h);
                return;
            }
            0x63D7 => {
                b06_63d7(h);
                return;
            }
            0x66B8 => {
                b06_66b8(h);
                return;
            }
            0x66C7 => {
                b06_66c7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6310`: reads `$C925`; writes `$C91F`, `$C925`; calls `$06:$66E5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6310(h: &mut Home) {
    h.a = h.rd(0xC925);
    let v = h.a;
    let v = h.dec8(v);
    h.a = v;
    h.wr(0xC925, h.a);
    b06_66e5(h);
    h.set_hl(0x0B03);
    h.call_out(0x0010);
    h.a = 0x13;
    h.wr(0xC91F, h.a);
    h.set_hl(0xC91E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$06:$6328`: reads `$C91F`, `$FFB7`, `$FFB8`, `$FFBB`; writes `$C740`, `$C741`, `$C742`, `$C743`, `$C8A3`, `$C91F`, `$FFB7`, `$FFB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6328(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6328;
    loop {
        match pc {
            0x6328 => {
                h.a = h.rd(0xFFBB);
                h.and(0xF8);
                h.l = h.a;
                let v = h.a;
                h.xor(v);
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                h.h = 0x98;
                h.add(h.h);
                h.h = h.a;
                h.a = h.rd(0xFFB7);
                h.rrca();
                h.rrca();
                h.rrca();
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.and(0x1F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC740, h.a);
                h.a = h.h;
                h.wr(0xC741, h.a);
                h.a = h.rd(0xC91F);
                h.set_de(0xC500);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = 0x01;
                h.wr(0xC742, h.a);
                h.a = 0x10;
                h.wr(0xC743, h.a);
                h.set_hl(0xC744);
                h.b = 0x10;
                pc = 0x6369;
            }
            0x6369 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.e;
                h.add(0x20);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6369;
                    continue;
                }
                pc = 0x6376;
            }
            0x6376 => {
                h.a = h.rd(0xC91F);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_de(0xC200);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.b = 0x10;
                h.set_hl(0xC754);
                if h.carry {
                    pc = 0x63A0;
                    continue;
                }
                pc = 0x638D;
            }
            0x638D => {
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.e;
                h.add(0x10);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x638D;
                    continue;
                }
                pc = 0x639E;
            }
            0x639E => {
                pc = 0x63AF;
                continue;
            }
            0x63A0 => {
                h.a = h.rd(h.de());
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.e;
                h.add(0x10);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x63A0;
                    continue;
                }
                pc = 0x63AF;
            }
            0x63AF => {
                h.a = 0x01;
                h.wr(0xC8A3, h.a);
                h.a = h.rd(0xFFB7);
                h.l = h.a;
                h.a = h.rd(0xFFB8);
                h.h = h.a;
                h.a = h.l;
                h.add(0xF8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFB7, h.a);
                h.a = h.h;
                h.wr(0xFFB8, h.a);
                h.a = h.rd(0xC91F);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC91F, h.a);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x63D2;
            }
            0x63D2 => {
                h.set_hl(0xC91E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$63D7`: reads `$CA37`, `$FF8B`, `$FF8D`, `$FF92`, `$FF93`, `$FF95`, `$FF96`; writes `$CA37`, `$D9E8`, `$FFA5`, `$FFA6`, `$FFA7`, `$FFA8`; calls home routines `$00:$1E31`; calls `$06:$66F0`; hands off to `$1E31`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_63d7(h: &mut Home) {
    let mut pc: u16 = 0x63D7;
    loop {
        match pc {
            0x63D7 => {
                h.set_hl(0xC300);
                h.set_de(0xC500);
                h.set_bc(0x0200);
                pc = 0x63E0;
            }
            0x63E0 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x63E0;
                    continue;
                }
                pc = 0x63E8;
            }
            0x63E8 => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 2);
                h.wr(h.hl(), v);
                b06_66f0(h);
                h.b = 0x31;
                pc = 0x63F2;
            }
            0x63F2 => {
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
                    pc = 0x6427;
                    continue;
                }
                pc = 0x6423;
            }
            0x6423 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xCA37, h.a);
                pc = 0x6427;
            }
            0x6427 => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x63F2;
                    continue;
                }
                pc = 0x642A;
            }
            0x642A => {
                h.a = h.rd(0xFF92);
                h.wr(0xFFA5, h.a);
                h.a = h.rd(0xFF93);
                h.wr(0xFFA6, h.a);
                h.a = h.rd(0xFF95);
                h.wr(0xFFA7, h.a);
                h.a = h.rd(0xFF96);
                h.wr(0xFFA8, h.a);
                h.call_out(0x1E31);
                h.set_hl(0x010A);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9E8, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6446`: reads `$C91E`; dispatches through `rst $00` jump tables of 5 entries; calls `$06:$63D7`, `$06:$6454`, `$06:$646B`, `$06:$66B8`, `$06:$66C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6446(h: &mut Home) {
    let mut pc: u16 = 0x6446;
    loop {
        match pc {
            0x6446 => {
                h.a = h.rd(0xC91E);
                h.set_hl(0x644A);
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
            0x63D7 => {
                b06_63d7(h);
                return;
            }
            0x6454 => {
                b06_6454(h);
                return;
            }
            0x646B => {
                b06_646b(h);
                return;
            }
            0x66B8 => {
                b06_66b8(h);
                return;
            }
            0x66C7 => {
                b06_66c7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6454`: reads `$C925`; writes `$C91F`, `$C925`; calls `$06:$66E5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6454(h: &mut Home) {
    h.a = h.rd(0xC925);
    let v = h.a;
    let v = h.inc8(v);
    h.a = v;
    h.wr(0xC925, h.a);
    b06_66e5(h);
    h.set_hl(0x0B03);
    h.call_out(0x0010);
    let v = h.a;
    h.xor(v);
    h.wr(0xC91F, h.a);
    h.set_hl(0xC91E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$06:$646B`: reads `$C91F`, `$FFB7`, `$FFB8`, `$FFBB`; writes `$C740`, `$C741`, `$C742`, `$C743`, `$C8A3`, `$C91F`, `$FFB7`, `$FFB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_646b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x646B;
    loop {
        match pc {
            0x646B => {
                h.a = h.rd(0xFFBB);
                h.and(0xF8);
                h.l = h.a;
                let v = h.a;
                h.xor(v);
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                h.h = 0x98;
                h.add(h.h);
                h.h = h.a;
                h.a = h.rd(0xFFB7);
                h.rrca();
                h.rrca();
                h.rrca();
                h.add(0x14);
                h.and(0x1F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC740, h.a);
                h.a = h.h;
                h.wr(0xC741, h.a);
                h.a = h.rd(0xC91F);
                h.set_de(0xC500);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = 0x01;
                h.wr(0xC742, h.a);
                h.a = 0x10;
                h.wr(0xC743, h.a);
                h.set_hl(0xC744);
                h.b = 0x10;
                pc = 0x64AD;
            }
            0x64AD => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.e;
                h.add(0x20);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x64AD;
                    continue;
                }
                pc = 0x64BA;
            }
            0x64BA => {
                h.a = h.rd(0xC91F);
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_de(0xC200);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.b = 0x10;
                h.set_hl(0xC754);
                if h.carry {
                    pc = 0x64E4;
                    continue;
                }
                pc = 0x64D1;
            }
            0x64D1 => {
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.e;
                h.add(0x10);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x64D1;
                    continue;
                }
                pc = 0x64E2;
            }
            0x64E2 => {
                pc = 0x64F3;
                continue;
            }
            0x64E4 => {
                h.a = h.rd(h.de());
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.e;
                h.add(0x10);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x64E4;
                    continue;
                }
                pc = 0x64F3;
            }
            0x64F3 => {
                h.a = 0x01;
                h.wr(0xC8A3, h.a);
                h.a = h.rd(0xFFB7);
                h.l = h.a;
                h.a = h.rd(0xFFB8);
                h.h = h.a;
                h.a = h.l;
                h.add(0x08);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFB7, h.a);
                h.a = h.h;
                h.wr(0xFFB8, h.a);
                h.a = h.rd(0xC91F);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC91F, h.a);
                h.cp(0x14);
                if !h.zero {
                    return;
                }
                pc = 0x6516;
            }
            0x6516 => {
                h.set_hl(0xC91E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$651B`: reads `$C91E`; dispatches through `rst $00` jump tables of 5 entries; calls `$06:$63D7`, `$06:$6529`, `$06:$6542`, `$06:$66B8`, `$06:$66C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_651b(h: &mut Home) {
    let mut pc: u16 = 0x651B;
    loop {
        match pc {
            0x651B => {
                h.a = h.rd(0xC91E);
                h.set_hl(0x651F);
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
            0x63D7 => {
                b06_63d7(h);
                return;
            }
            0x6529 => {
                b06_6529(h);
                return;
            }
            0x6542 => {
                b06_6542(h);
                return;
            }
            0x66B8 => {
                b06_66b8(h);
                return;
            }
            0x66C7 => {
                b06_66c7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6529`: reads `$C925`; writes `$C91F`, `$C925`; calls `$06:$66E5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6529(h: &mut Home) {
    h.a = h.rd(0xC925);
    h.sub(0x04);
    h.wr(0xC925, h.a);
    b06_66e5(h);
    h.set_hl(0x0B03);
    h.call_out(0x0010);
    h.a = 0x0F;
    h.wr(0xC91F, h.a);
    h.set_hl(0xC91E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$06:$6542`: reads `$C91F`, `$FFB7`, `$FFBB`, `$FFBC`; writes `$C740`, `$C741`, `$C742`, `$C743`, `$C8A3`, `$C91F`, `$FFBB`, `$FFBC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6542(h: &mut Home) {
    let mut pc: u16 = 0x6542;
    loop {
        match pc {
            0x6542 => {
                h.a = h.rd(0xFFBB);
                h.and(0xF8);
                h.l = h.a;
                let v = h.a;
                h.xor(v);
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                h.h = 0x98;
                h.add(h.h);
                h.h = h.a;
                h.a = h.rd(0xFFB7);
                h.rrca();
                h.rrca();
                h.rrca();
                h.and(0x1F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.l;
                h.add(0xE0);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x03);
                h.h = h.a;
                let v = h.h & !(1 << 2);
                h.h = v;
                h.a = h.l;
                h.wr(0xC740, h.a);
                h.a = h.h;
                h.wr(0xC741, h.a);
                h.a = h.rd(0xC91F);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.e = h.l;
                h.d = h.h;
                h.a = 0x00;
                h.wr(0xC742, h.a);
                h.a = 0x14;
                h.wr(0xC743, h.a);
                h.set_hl(0xC744);
                h.b = 0x14;
                pc = 0x6595;
            }
            0x6595 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6595;
                    continue;
                }
                pc = 0x659B;
            }
            0x659B => {
                h.a = h.rd(0xC91F);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC2);
                h.h = h.a;
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC758);
                h.b = 0x0A;
                pc = 0x65B4;
            }
            0x65B4 => {
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x65B4;
                    continue;
                }
                pc = 0x65C2;
            }
            0x65C2 => {
                h.a = 0x01;
                h.wr(0xC8A3, h.a);
                h.a = h.rd(0xFFBB);
                h.l = h.a;
                h.a = h.rd(0xFFBC);
                h.h = h.a;
                h.a = h.l;
                h.add(0xF8);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xFF);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFBB, h.a);
                h.a = h.h;
                h.wr(0xFFBC, h.a);
                h.a = h.rd(0xC91F);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC91F, h.a);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x65E5;
            }
            0x65E5 => {
                h.set_hl(0xC91E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$65EA`: reads `$C91E`; dispatches through `rst $00` jump tables of 5 entries; calls `$06:$63D7`, `$06:$65F8`, `$06:$6610`, `$06:$66B8`, `$06:$66C7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_65ea(h: &mut Home) {
    let mut pc: u16 = 0x65EA;
    loop {
        match pc {
            0x65EA => {
                h.a = h.rd(0xC91E);
                h.set_hl(0x65EE);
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
            0x63D7 => {
                b06_63d7(h);
                return;
            }
            0x65F8 => {
                b06_65f8(h);
                return;
            }
            0x6610 => {
                b06_6610(h);
                return;
            }
            0x66B8 => {
                b06_66b8(h);
                return;
            }
            0x66C7 => {
                b06_66c7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$65F8`: reads `$C925`; writes `$C91F`, `$C925`; calls `$06:$66E5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_65f8(h: &mut Home) {
    h.a = h.rd(0xC925);
    h.add(0x04);
    h.wr(0xC925, h.a);
    b06_66e5(h);
    h.set_hl(0x0B03);
    h.call_out(0x0010);
    let v = h.a;
    h.xor(v);
    h.wr(0xC91F, h.a);
    h.set_hl(0xC91E);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$06:$6610`: reads `$C91F`, `$FFB7`, `$FFBB`, `$FFBC`; writes `$C740`, `$C741`, `$C742`, `$C743`, `$C8A3`, `$C91F`, `$FFBB`, `$FFBC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6610(h: &mut Home) {
    let mut pc: u16 = 0x6610;
    loop {
        match pc {
            0x6610 => {
                h.a = h.rd(0xFFBB);
                h.and(0xF8);
                h.l = h.a;
                let v = h.a;
                h.xor(v);
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                let v = h.l;
                let v = h.sla(v);
                h.l = v;
                h.rla_a();
                h.h = 0x98;
                h.add(h.h);
                h.h = h.a;
                h.a = h.rd(0xFFB7);
                h.rrca();
                h.rrca();
                h.rrca();
                h.and(0x1F);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x02);
                h.h = h.a;
                let v = h.h & !(1 << 2);
                h.h = v;
                h.a = h.l;
                h.wr(0xC740, h.a);
                h.a = h.h;
                h.wr(0xC741, h.a);
                h.a = h.rd(0xC91F);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC5);
                h.h = h.a;
                h.e = h.l;
                h.d = h.h;
                h.a = 0x00;
                h.wr(0xC742, h.a);
                h.a = 0x14;
                h.wr(0xC743, h.a);
                h.set_hl(0xC744);
                h.b = 0x14;
                pc = 0x6663;
            }
            0x6663 => {
                h.a = h.rd(h.de());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6663;
                    continue;
                }
                pc = 0x6669;
            }
            0x6669 => {
                h.a = h.rd(0xC91F);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.add(0x00);
                h.l = h.a;
                h.a = h.h;
                h.adc(0xC2);
                h.h = h.a;
                h.e = h.l;
                h.d = h.h;
                h.set_hl(0xC758);
                h.b = 0x0A;
                pc = 0x6682;
            }
            0x6682 => {
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.de());
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.set_de(h.de().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6682;
                    continue;
                }
                pc = 0x6690;
            }
            0x6690 => {
                h.a = 0x01;
                h.wr(0xC8A3, h.a);
                h.a = h.rd(0xFFBB);
                h.l = h.a;
                h.a = h.rd(0xFFBC);
                h.h = h.a;
                h.a = h.l;
                h.add(0x08);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xFFBB, h.a);
                h.a = h.h;
                h.wr(0xFFBC, h.a);
                h.a = h.rd(0xC91F);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC91F, h.a);
                h.cp(0x10);
                if !h.zero {
                    return;
                }
                pc = 0x66B3;
            }
            0x66B3 => {
                h.set_hl(0xC91E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$66B8`: reads `$C969`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_66b8(h: &mut Home) {
    let mut pc: u16 = 0x66B8;
    loop {
        match pc {
            0x66B8 => {
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x66C2;
                    continue;
                }
                pc = 0x66BE;
            }
            0x66BE => {
                h.set_hl(0x0B07);
                h.call_out(0x0010);
                pc = 0x66C2;
            }
            0x66C2 => {
                h.set_hl(0xC91E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$66C7`: reads `$C968`, `$C969`, `$D8D7`; writes `$D8D3`, `$D8D4`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_66c7(h: &mut Home) {
    let mut pc: u16 = 0x66C7;
    loop {
        match pc {
            0x66C7 => {
                h.set_hl(0xC91E);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x66D0;
            }
            0x66D0 => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x66D5;
            }
            0x66D5 => {
                h.a = 0x00;
                h.wr(0xD8D4, h.a);
                h.a = h.rd(0xC968);
                h.wr(0xD8D3, h.a);
                h.set_hl(0x0405);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$66E5`: writes `$FFB6`; calls `$06:$671F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_66e5(h: &mut Home) {
    h.a = 0x80;
    h.wr(0xFFB6, h.a);
    h.set_hl(0x9C00);
    b06_671f(h);
}

/// `$06:$66F0`: reads `$FFB7`, `$FFBB`; writes `$FFB6`; calls `$06:$671F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_66f0(h: &mut Home) {
    h.a = 0xFF;
    h.wr(0xFFB6, h.a);
    h.a = h.rd(0xFFBB);
    h.and(0xF8);
    h.l = h.a;
    let v = h.a;
    h.xor(v);
    let v = h.l;
    let v = h.sla(v);
    h.l = v;
    h.rla_a();
    let v = h.l;
    let v = h.sla(v);
    h.l = v;
    h.rla_a();
    h.h = 0x98;
    h.add(h.h);
    h.h = h.a;
    h.a = h.rd(0xFFB7);
    h.rrca();
    h.rrca();
    h.rrca();
    h.and(0x1F);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.l;
    h.add(0x00);
    h.l = h.a;
    h.a = h.h;
    h.adc(0x02);
    h.h = h.a;
    let v = h.h & !(1 << 2);
    h.h = v;
    b06_671f(h);
}

/// `$06:$671F`: reads `$C81D`; writes `$FF4F`; calls home routines `$00:$1AA6`, `$00:$1AAD`; calls `$06:$6771`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_671f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x671F;
    loop {
        match pc {
            0x671F => {
                st.push(h.hl());
                b06_6771(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6729;
            }
            0x6729 => {
                h.call_out(0x1AA6);
                h.a = 0x01;
                h.wr(0xFF4F, h.a);
                h.c = 0x02;
                pc = 0x6734;
            }
            0x6734 => {
                h.b = 0x14;
                st.push(h.hl());
                pc = 0x6737;
            }
            0x6737 => {
                h.a = 0x07;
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
                    pc = 0x6737;
                    continue;
                }
                pc = 0x674C;
            }
            0x674C => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.e;
                h.add(0x0C);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                st.push(h.bc());
                h.set_bc(0x0020);
                h.a = h.h;
                let v = h.bc();
                h.add_hl(v);
                h.and(0xFC);
                h.b = h.a;
                h.a = h.h;
                h.and(0x03);
                h.or(h.b);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x6734;
                    continue;
                }
                pc = 0x6767;
            }
            0x6767 => {
                h.call_out(0x1AA6);
                h.a = 0x00;
                h.wr(0xFF4F, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6771`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6771(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6771;
    loop {
        match pc {
            0x6771 => {
                h.set_de(0xC1C0);
                h.c = 0x02;
                pc = 0x6776;
            }
            0x6776 => {
                h.b = 0x14;
                st.push(h.hl());
                pc = 0x6779;
            }
            0x6779 => {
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
                    pc = 0x6779;
                    continue;
                }
                pc = 0x678D;
            }
            0x678D => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.e;
                h.add(0x0C);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                st.push(h.bc());
                h.set_bc(0x0020);
                h.a = h.h;
                let v = h.bc();
                h.add_hl(v);
                h.and(0xFC);
                h.b = h.a;
                h.a = h.h;
                h.and(0x03);
                h.or(h.b);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x6776;
                    continue;
                }
                pc = 0x67A8;
            }
            0x67A8 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$67E3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_67e3(h: &mut Home) {
    h.a = h.rd(h.hl());
    h.add(0x04);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.adc(0x00);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_sub(1));
    h.a = h.rd(h.hl());
    h.and(0xF8);
    h.wr(h.hl(), h.a);
}

/// `$06:$67F0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_67f0(h: &mut Home) {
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

/// `$06:$67FF`: reads `$C917`, `$C918`; writes `$C83B`; calls home routines `$00:$096D`, `$00:$0CA0`; calls `$06:$67F0`, `$06:$682F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_67ff(h: &mut Home) {
    let mut pc: u16 = 0x67FF;
    loop {
        match pc {
            0x67FF => {
                h.a = 0xFD;
                h.wr(0xC83B, h.a);
                h.set_hl(0x5605);
                h.call_out(0x0010);
                h.a = h.rd(0xC917);
                h.l = h.a;
                h.a = h.rd(0xC918);
                h.h = h.a;
                h.and(h.l);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6819;
                    continue;
                }
                pc = 0x6816;
            }
            0x6816 => {
                dispatch_home("far_set_map", h);
                pc = 0x6819;
            }
            0x6819 => {
                h.set_hl(0xC915);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0x0020);
                b06_682f(h);
                b06_67f0(h);
                dispatch_home("fill_bg_rect", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$682A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_682a(h: &mut Home) {
    h.set_hl(0xC915);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$06:$682F`: reads `$C919`, `$C91A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_682f(h: &mut Home) {
    h.a = h.rd(0xC919);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC91A);
    h.adc(h.h);
    h.and(0x03);
    h.h = h.a;
    h.a = h.rd(0xC91A);
    h.and(0xFC);
    h.or(h.h);
    h.h = h.a;
}

/// `$06:$68D4` (also entered at `$06:$690A`): reads `$C919`, `$C91A`; calls home routines `$00:$1AA6`; calls `$06:$67F0`, `$06:$690A`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_68d4(h: &mut Home) {
    let mut pc: u16 = 0x68D4;
    loop {
        match pc {
            0x68D4 => {
                h.set_hl(0xC915);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC919);
                h.l = h.a;
                h.a = h.rd(0xC91A);
                h.h = h.a;
                h.set_bc(0x0000);
                h.set_de(0xC100);
                b06_690a(h);
                h.set_bc(0x0020);
                h.set_de(0xC114);
                b06_690a(h);
                h.set_bc(0x0040);
                h.set_de(0xC128);
                b06_690a(h);
                h.set_bc(0x0060);
                h.set_de(0xC13C);
                b06_690a(h);
                h.set_bc(0x0080);
                h.set_de(0xC150);
                h.a = h.rd(0xC919);
                h.l = h.a;
                h.a = h.rd(0xC91A);
                h.h = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.h;
                h.and(0x03);
                h.h = h.a;
                h.a = h.rd(0xC91A);
                h.and(0xFC);
                h.or(h.h);
                h.h = h.a;
                h.b = 0x14;
                pc = 0x6920;
            }
            0x6920 => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                b06_67f0(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6920;
                    continue;
                }
                pc = 0x692E;
            }
            0x692E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$690A`: reads `$C919`, `$C91A`; calls home routines `$00:$1AA6`; calls `$06:$67F0`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_690a(h: &mut Home) {
    let mut pc: u16 = 0x690A;
    loop {
        match pc {
            0x690A => {
                h.a = h.rd(0xC919);
                h.l = h.a;
                h.a = h.rd(0xC91A);
                h.h = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.h;
                h.and(0x03);
                h.h = h.a;
                h.a = h.rd(0xC91A);
                h.and(0xFC);
                h.or(h.h);
                h.h = h.a;
                h.b = 0x14;
                pc = 0x6920;
            }
            0x6920 => {
                h.call_out(0x1AA6);
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                b06_67f0(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6920;
                    continue;
                }
                pc = 0x692E;
            }
            0x692E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$692F` (also entered at `$06:$6939`): calls home routines `$00:$1AAD`; calls `$06:$67F0`, `$06:$682F`, `$06:$694D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_692f(h: &mut Home) {
    h.set_hl(0xC915);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0x0040);
    b06_682f(h);
    h.a = 0xFE;
    dispatch_home("vram_store", h);
    b06_67f0(h);
    h.b = 0x12;
    h.a = 0xE0;
    b06_694d(h);
    h.a = 0xFF;
    dispatch_home("vram_store", h);
}

/// `$06:$6939`: calls home routines `$00:$1AAD`; calls `$06:$67F0`, `$06:$694D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6939(h: &mut Home) {
    h.a = 0xFE;
    dispatch_home("vram_store", h);
    b06_67f0(h);
    h.b = 0x12;
    h.a = 0xE0;
    b06_694d(h);
    h.a = 0xFF;
    dispatch_home("vram_store", h);
}

/// `$06:$694D`: calls home routines `$00:$1AAD`; calls `$06:$67F0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_694d(h: &mut Home) {
    let mut pc: u16 = 0x694D;
    loop {
        match pc {
            0x694D => {
                dispatch_home("vram_store", h);
                b06_67f0(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x694D;
                    continue;
                }
                pc = 0x6956;
            }
            0x6956 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6957`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6957(h: &mut Home) {
    h.a = h.rd(h.hl());
    h.add(0x04);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.adc(0x00);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_sub(1));
    h.a = h.rd(h.hl());
    h.and(0xF8);
    h.wr(h.hl(), h.a);
}

/// `$06:$6964`: calls `$06:$682F`, `$06:$6939`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6964(h: &mut Home) {
    h.set_hl(0xC915);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0x0020);
    b06_682f(h);
    b06_6939(h);
    h.set_hl(0x0060);
    b06_682f(h);
    b06_6939(h);
}

/// `$06:$6979`: reads `$C919`, `$C91A`, `$FFD3`; calls home routines `$00:$1AAD`, `$00:$1ED5`, `$00:$1F27`, `$00:$1F59`; calls `$06:$67F0`, `$06:$682F`, `$06:$694D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6979(h: &mut Home) {
    let mut pc: u16 = 0x6979;
    loop {
        match pc {
            0x6979 => {
                h.set_hl(0xC915);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC919);
                h.l = h.a;
                h.a = h.rd(0xC91A);
                h.h = h.a;
                h.a = 0xFA;
                dispatch_home("vram_store", h);
                b06_67f0(h);
                h.b = 0x12;
                h.a = 0xEF;
                b06_694d(h);
                h.a = 0xFB;
                dispatch_home("vram_store", h);
                h.set_hl(0x0080);
                b06_682f(h);
                h.a = 0xFC;
                dispatch_home("vram_store", h);
                b06_67f0(h);
                h.b = 0x12;
                h.a = 0xEE;
                b06_694d(h);
                h.a = 0xFD;
                dispatch_home("vram_store", h);
                dispatch_home("packet_queue_reset", h);
                h.set_hl(0x0000);
                h.a = h.rd(0xFFD3);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x69C2;
                    continue;
                }
                pc = 0x69BF;
            }
            0x69BF => {
                h.set_hl(0x000D);
                pc = 0x69C2;
            }
            0x69C2 => {
                h.a = 0x00;
                h.set_bc(0x1304);
                h.d = 0x01;
                dispatch_home("packet_fill_typed", h);
                dispatch_home("packet_queue_flush", h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$69D0`: reads `$C825`, `$C850`, `$C8AA`, `$C8EB`, `$C917`, `$C918`, `$CA4B`, `$CA4C` ...; writes `$C915`, `$C916`, `$C96C`, `$C96D`, `$C96E`, `$C96F`, `$C970`, `$C971` ...; calls home routines `$00:$1688`, `$00:$1E1E`; calls `$06:$6AC2`, `$06:$6AD7`; hands off to `$1688`, `$1E1E`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_69d0(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x69D0;
    loop {
        match pc {
            0x69D0 => {
                h.a = h.rd(0xC8AA);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x69D5;
            }
            0x69D5 => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x69DA;
            }
            0x69DA => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x69DF;
            }
            0x69DF => {
                h.a = h.rd(0xC917);
                h.l = h.a;
                h.a = h.rd(0xC918);
                h.h = h.a;
                h.and(h.l);
                h.cp(0xFF);
                if !h.zero {
                    pc = 0x6A02;
                    continue;
                }
                pc = 0x69ED;
            }
            0x69ED => {
                h.a = h.rd(0xD8D7);
                let v = h.a;
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6A02;
                    continue;
                }
                pc = 0x69F4;
            }
            0x69F4 => {
                h.a = h.rd(0xC8EB);
                let v = h.a;
                h.bit(v, 7);
                if !h.zero {
                    return;
                }
                pc = 0x69FA;
            }
            0x69FA => {
                let v = h.a;
                h.bit(v, 4);
                if !h.zero {
                    return;
                }
                pc = 0x69FD;
            }
            0x69FD => {
                h.set_hl(0x0406);
                h.call_out(0x0010);
                return;
            }
            0x6A02 => {
                h.a = h.rd(0xC918);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x6A25;
                    continue;
                }
                pc = 0x6A09;
            }
            0x6A09 => {
                h.a = h.rd(0xC917);
                h.cp(0x11);
                if !h.zero {
                    pc = 0x6A1A;
                    continue;
                }
                pc = 0x6A10;
            }
            0x6A10 => {
                b06_6ac2(h);
                h.a = h.rd(0xC917);
                h.cp(0x17);
                if !h.zero {
                    pc = 0x6A1A;
                    continue;
                }
                pc = 0x6A1A;
            }
            0x6A1A => {
                h.a = h.rd(0xC917);
                h.cp(0x17);
                if !h.zero {
                    pc = 0x6A25;
                    continue;
                }
                pc = 0x6A21;
            }
            0x6A21 => {
                b06_6ad7(h);
                return;
            }
            0x6A25 => {
                h.a = h.rd(0xC917);
                h.cp(0x1A);
                if !h.zero {
                    pc = 0x6AB9;
                    continue;
                }
                pc = 0x6A2D;
            }
            0x6A2D => {
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC915, h.a);
                h.wr(0xC916, h.a);
                h.a = 0x08;
                h.wr(0xD92B, h.a);
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xC96D, h.a);
                h.a = h.h;
                h.wr(0xC96E, h.a);
                h.set_hl(0x00E8);
                h.a = h.l;
                h.wr(0xC96F, h.a);
                h.a = h.h;
                h.wr(0xC970, h.a);
                h.set_hl(0x0058);
                h.a = h.l;
                h.wr(0xC971, h.a);
                h.a = h.h;
                h.wr(0xC972, h.a);
                h.a = 0x01;
                h.wr(0xC96C, h.a);
                h.set_hl(0xC8EA);
                let v = h.rd(h.hl()) & !(1 << 7);
                h.wr(h.hl(), v);
                h.a = h.rd(0xCA4B);
                h.l = h.a;
                h.a = h.rd(0xCA4C);
                h.h = h.a;
                h.a = h.rd(0xCA4D);
                h.e = h.a;
                h.a = 0x02;
                h.call_out(0x1E1E);
                h.a = h.l;
                h.wr(0xCA4B, h.a);
                h.a = h.h;
                h.wr(0xCA4C, h.a);
                h.a = h.e;
                h.wr(0xCA4D, h.a);
                h.set_hl(0xCA51);
                h.b = 0x14;
                pc = 0x6A8B;
            }
            0x6A8B => {
                h.a = h.rd(h.hl());
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6AA7;
                    continue;
                }
                pc = 0x6A8F;
            }
            0x6A8F => {
                h.cp(0xFF);
                if h.zero {
                    pc = 0x6AA7;
                    continue;
                }
                pc = 0x6A93;
            }
            0x6A93 => {
                h.wr(0xDA5E, h.a);
                st.push(h.hl());
                st.push(h.bc());
                h.set_hl(0x0302);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(0xDA6D);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x6AA7;
                    continue;
                }
                pc = 0x6AA5;
            }
            0x6AA5 => {
                h.wr(h.hl(), 0xFF);
                pc = 0x6AA7;
            }
            0x6AA7 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6A8B;
                    continue;
                }
                pc = 0x6AAB;
            }
            0x6AAB => {
                h.set_hl(0x0305);
                h.call_out(0x0010);
                h.a = 0x04;
                h.call_out(0x1688);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x6AB9 => {
                h.set_hl(0xC915);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0x0801);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6AC2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6ac2(h: &mut Home) {
    let mut pc: u16 = 0x6AC2;
    loop {
        match pc {
            0x6AC2 => {
                h.set_de(0xD793);
                pc = 0x6AC5;
            }
            0x6AC5 => {
                h.a = h.rd(h.de());
                h.cp(0xFF);
                if h.zero {
                    return;
                }
                pc = 0x6AC9;
            }
            0x6AC9 => {
                h.a = h.rd(h.de());
                let v = h.a & !(1 << 5);
                h.a = v;
                h.wr(h.de(), h.a);
                h.a = h.e;
                h.add(0x04);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                pc = 0x6AC5;
                continue;
            }
            _ => return,
        }
    }
}

/// `$06:$6AD7`: reads `$CAB4`; writes `$C905`, `$C915`, `$C916`, `$DA02`, `$DA03`, `$DA04`, `$DA09`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6ad7(h: &mut Home) {
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 0);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC915, h.a);
    h.wr(0xC916, h.a);
    h.a = h.rd(0xCAB4);
    let v = h.a;
    h.add(v);
    h.set_hl(0x6B0C);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(0xDA03, h.a);
    h.a = h.rd(h.hl());
    h.wr(0xDA04, h.a);
    h.a = 0x00;
    h.wr(0xDA02, h.a);
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) | (1 << 6);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC905, h.a);
    h.a = 0x00;
    h.wr(0xDA09, h.a);
}

/// `$06:$6B1E` (also entered at `$06:$6B3D`): reads `$C919`, `$C91A`; calls home routines `$00:$1AAD`; calls `$06:$67F0`, `$06:$682F`, `$06:$6B3D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6b1e(h: &mut Home) {
    let mut pc: u16 = 0x6B1E;
    loop {
        match pc {
            0x6B1E => {
                h.set_hl(0xC915);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC919);
                h.l = h.a;
                h.a = h.rd(0xC91A);
                h.h = h.a;
                h.set_de(0xC100);
                h.b = 0x14;
                b06_6b3d(h);
                h.set_hl(0x0080);
                b06_682f(h);
                h.set_de(0xC150);
                h.b = 0x14;
                pc = 0x6B3D;
            }
            0x6B3D => {
                h.a = h.rd(h.de());
                dispatch_home("vram_store", h);
                h.set_de(h.de().wrapping_add(1));
                b06_67f0(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6B3D;
                    continue;
                }
                pc = 0x6B48;
            }
            0x6B48 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6B3D`: calls home routines `$00:$1AAD`; calls `$06:$67F0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6b3d(h: &mut Home) {
    let mut pc: u16 = 0x6B3D;
    loop {
        match pc {
            0x6B3D => {
                h.a = h.rd(h.de());
                dispatch_home("vram_store", h);
                h.set_de(h.de().wrapping_add(1));
                b06_67f0(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6B3D;
                    continue;
                }
                pc = 0x6B48;
            }
            0x6B48 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6B49`: writes `$FFD3`; calls `$06:$682F`, `$06:$6B3D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6b49(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xFFD3, h.a);
    h.set_hl(0xC915);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0x0020);
    b06_682f(h);
    h.set_de(0xC114);
    h.b = 0x14;
    b06_6b3d(h);
    h.set_hl(0x0060);
    b06_682f(h);
    h.set_de(0xC13C);
    h.b = 0x14;
    b06_6b3d(h);
}

/// `$06:$6B6C`: calls `$06:$682F`, `$06:$6B3D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6b6c(h: &mut Home) {
    h.set_hl(0xC915);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0x0040);
    b06_682f(h);
    h.set_de(0xC128);
    h.b = 0x14;
    b06_6b3d(h);
}

/// `$06:$6B7D`: writes `$C915`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6b7d(h: &mut Home) {
    h.set_hl(0xC8EB);
    let v = h.rd(h.hl()) & !(1 << 0);
    h.wr(h.hl(), v);
    let v = h.a;
    h.xor(v);
    h.wr(0xC915, h.a);
}

/// `$06:$6BDB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6bdb(_h: &mut Home) {}

/// `$06:$6C56`: reads `$C906`; writes `$C892`, `$C8EC`, `$C906`, `$C907`, `$FF45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6c56(h: &mut Home) {
    let mut pc: u16 = 0x6C56;
    loop {
        match pc {
            0x6C56 => {
                h.a = h.rd(0xC906);
                h.and(0x01);
                h.wr(0xC8EC, h.a);
                h.a = h.rd(0xC906);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC906, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x6C66;
            }
            0x6C66 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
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

/// `$06:$6C7B` (also entered at `$06:$6CA3`): reads `$C8A6`, `$C907`, `$FFB7`, `$FFD5`, `$FFD6`; writes `$C8EC`, `$C907`, `$C908`, `$FFD5`, `$FFD6`; calls home routines `$00:$1DBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6c7b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6C7B;
    loop {
        match pc {
            0x6C7B => {
                h.a = 0x01;
                h.wr(0xC8EC, h.a);
                h.a = h.rd(0xC8A6);
                h.and(0x07);
                if !h.zero {
                    pc = 0x6CA3;
                    continue;
                }
                pc = 0x6C87;
            }
            0x6C87 => {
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
                h.cp(0x38);
                if h.carry {
                    pc = 0x6CA3;
                    continue;
                }
                pc = 0x6C9B;
            }
            0x6C9B => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC908, h.a);
                pc = 0x6CA3;
            }
            0x6CA3 => {
                h.a = h.rd(0xC907);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xC8A6);
                h.rra();
                h.rra();
                h.and(0x0F);
                h.e = h.a;
                h.d = 0x00;
                h.a = h.rd(0xC8A6);
                h.and(0x03);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x6CC5;
                    continue;
                }
                pc = 0x6CBB;
            }
            0x6CBB => {
                h.set_bc(0xC100);
                h.a = 0x20;
                h.wr(0xFFD6, h.a);
                pc = 0x6CE8;
                continue;
            }
            0x6CC5 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x6CD3;
                    continue;
                }
                pc = 0x6CC9;
            }
            0x6CC9 => {
                h.set_bc(0xC120);
                h.a = 0x40;
                h.wr(0xFFD6, h.a);
                pc = 0x6CE8;
                continue;
            }
            0x6CD3 => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x6CE1;
                    continue;
                }
                pc = 0x6CD7;
            }
            0x6CD7 => {
                h.set_bc(0xC140);
                h.a = 0x60;
                h.wr(0xFFD6, h.a);
                pc = 0x6CE8;
                continue;
            }
            0x6CE1 => {
                h.set_bc(0xC160);
                h.a = 0x80;
                h.wr(0xFFD6, h.a);
                pc = 0x6CE8;
            }
            0x6CE8 => {
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                h.a = h.e;
                h.and(0x0F);
                h.e = h.a;
                h.set_hl(0x6D0F);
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
                    pc = 0x6D02;
                    continue;
                }
                pc = 0x6CFD;
            }
            0x6CFD => {
                h.a = h.rd(0xFFB7);
                h.sub(h.h);
                pc = 0x6D05;
                continue;
            }
            0x6D02 => {
                h.a = h.rd(0xFFB7);
                h.add(h.h);
                pc = 0x6D05;
            }
            0x6D05 => {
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
                    pc = 0x6CE8;
                    continue;
                }
                pc = 0x6D0E;
            }
            0x6D0E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6CA3`: reads `$C8A6`, `$C907`, `$FFB7`, `$FFD5`, `$FFD6`; writes `$FFD5`, `$FFD6`; calls home routines `$00:$1DBE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6ca3(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6CA3;
    loop {
        match pc {
            0x6CA3 => {
                h.a = h.rd(0xC907);
                h.wr(0xFFD5, h.a);
                h.a = h.rd(0xC8A6);
                h.rra();
                h.rra();
                h.and(0x0F);
                h.e = h.a;
                h.d = 0x00;
                h.a = h.rd(0xC8A6);
                h.and(0x03);
                h.cp(0x00);
                if !h.zero {
                    pc = 0x6CC5;
                    continue;
                }
                pc = 0x6CBB;
            }
            0x6CBB => {
                h.set_bc(0xC100);
                h.a = 0x20;
                h.wr(0xFFD6, h.a);
                pc = 0x6CE8;
                continue;
            }
            0x6CC5 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x6CD3;
                    continue;
                }
                pc = 0x6CC9;
            }
            0x6CC9 => {
                h.set_bc(0xC120);
                h.a = 0x40;
                h.wr(0xFFD6, h.a);
                pc = 0x6CE8;
                continue;
            }
            0x6CD3 => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x6CE1;
                    continue;
                }
                pc = 0x6CD7;
            }
            0x6CD7 => {
                h.set_bc(0xC140);
                h.a = 0x60;
                h.wr(0xFFD6, h.a);
                pc = 0x6CE8;
                continue;
            }
            0x6CE1 => {
                h.set_bc(0xC160);
                h.a = 0x80;
                h.wr(0xFFD6, h.a);
                pc = 0x6CE8;
            }
            0x6CE8 => {
                let v = h.e;
                let v = h.inc8(v);
                h.e = v;
                h.a = h.e;
                h.and(0x0F);
                h.e = h.a;
                h.set_hl(0x6D0F);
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
                    pc = 0x6D02;
                    continue;
                }
                pc = 0x6CFD;
            }
            0x6CFD => {
                h.a = h.rd(0xFFB7);
                h.sub(h.h);
                pc = 0x6D05;
                continue;
            }
            0x6D02 => {
                h.a = h.rd(0xFFB7);
                h.add(h.h);
                pc = 0x6D05;
            }
            0x6D05 => {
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
                    pc = 0x6CE8;
                    continue;
                }
                pc = 0x6D0E;
            }
            0x6D0E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6D1F`: reads `$C8A6`, `$C908`; writes `$C892`, `$C89B`, `$C908`; calls `$06:$6CA3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6d1f(h: &mut Home) {
    let mut pc: u16 = 0x6D1F;
    loop {
        match pc {
            0x6D1F => {
                h.a = h.rd(0xC8A6);
                h.and(0x0F);
                if !h.zero {
                    pc = 0x6D3A;
                    continue;
                }
                pc = 0x6D26;
            }
            0x6D26 => {
                h.a = h.rd(0xC908);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xC908, h.a);
                h.cp(0x04);
                if !h.zero {
                    pc = 0x6D3A;
                    continue;
                }
                pc = 0x6D31;
            }
            0x6D31 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xC892, h.a);
                pc = 0x6D3A;
            }
            0x6D3A => {
                h.a = h.rd(0xC908);
                h.set_hl(0x6D4E);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xC89B, h.a);
                b06_6ca3(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6D53`: reads `$C96D`, `$C96E`, `$D92B`; writes `$C892`, `$C89B`, `$C89C`, `$C89D`, `$C8EC`, `$C905`, `$C906`, `$FF45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6d53(h: &mut Home) {
    let mut pc: u16 = 0x6D53;
    loop {
        match pc {
            0x6D53 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC88F);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x28;
                h.wr(0xC906, h.a);
                h.a = 0x00;
                h.wr(0xC89B, h.a);
                h.a = 0x00;
                h.wr(0xC89C, h.a);
                h.a = 0x00;
                h.wr(0xC89D, h.a);
                h.a = 0x01;
                h.wr(0xC8EC, h.a);
                h.a = h.rd(0xC96E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6D79;
            }
            0x6D79 => {
                h.a = h.rd(0xC96D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6D7E;
            }
            0x6D7E => {
                h.a = h.rd(0xD92B);
                h.cp(0x01);
                if h.zero {
                    return;
                }
                pc = 0x6D84;
            }
            0x6D84 => {
                h.cp(0x02);
                if h.zero {
                    return;
                }
                pc = 0x6D87;
            }
            0x6D87 => {
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x6D8A;
            }
            0x6D8A => {
                h.cp(0x04);
                if h.zero {
                    return;
                }
                pc = 0x6D8D;
            }
            0x6D8D => {
                h.cp(0x05);
                if h.zero {
                    return;
                }
                pc = 0x6D90;
            }
            0x6D90 => {
                h.a = 0x00;
                h.wr(0xC8EC, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 5);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.a = 0x7F;
                h.wr(0xFF45, h.a);
                h.a = 0x01;
                h.wr(0xC892, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6E12`: reads `$C969`; writes `$C892`, `$FF45`, `$FF90`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6e12(h: &mut Home) {
    let mut pc: u16 = 0x6E12;
    loop {
        match pc {
            0x6E12 => {
                h.a = 0x7F;
                h.wr(0xFF45, h.a);
                h.a = 0x01;
                h.wr(0xC892, h.a);
                h.a = h.rd(0xC969);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E23;
            }
            0x6E23 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xFF90, h.a);
                pc = 0x6E26;
            }
            0x6E26 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6E2B`: reads `$C850`, `$C906`; writes `$C8EC`, `$C905`, `$C906`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6e2b(h: &mut Home) {
    let mut pc: u16 = 0x6E2B;
    loop {
        match pc {
            0x6E2B => {
                h.a = h.rd(0xC850);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6E30;
            }
            0x6E30 => {
                h.a = h.rd(0xC906);
                h.and(0x01);
                h.wr(0xC8EC, h.a);
                h.a = h.rd(0xC906);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC906, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x6E40;
            }
            0x6E40 => {
                h.a = 0x00;
                h.wr(0xC8EC, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC905, h.a);
                h.set_hl(0xC8EB);
                let v = h.rd(h.hl()) & !(1 << 5);
                h.wr(h.hl(), v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6E4F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6e4f(h: &mut Home) {
    h.a = h.rd(h.hl());
    h.add(0x04);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.rd(h.hl());
    h.adc(0x00);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_sub(1));
    h.a = h.rd(h.hl());
    h.and(0xF8);
    h.wr(h.hl(), h.a);
}

/// `$06:$6E5C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6e5c(h: &mut Home) {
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

/// `$06:$6E6B`: reads `$C90B`, `$C90C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6e6b(h: &mut Home) {
    h.a = h.rd(0xC90B);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC90C);
    h.adc(h.h);
    h.and(0x03);
    h.h = h.a;
    h.a = h.rd(0xC90C);
    h.and(0xFC);
    h.or(h.h);
    h.h = h.a;
}

/// `$06:$6E7F`: calls home routines `$00:$1AAD`; calls `$06:$6E88`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6e7f(h: &mut Home) {
    b06_6e88(h);
    h.a = 0xE0;
    dispatch_home("vram_store", h);
}

/// `$06:$6E88`: calls `$06:$6E5C`, `$06:$6E6B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6e88(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6E88;
    loop {
        match pc {
            0x6E88 => {
                st.push(h.bc());
                h.b = h.l;
                h.a = h.l;
                h.and(0xE0);
                h.l = h.a;
                b06_6e6b(h);
                h.a = h.b;
                h.and(0x1F);
                if h.zero {
                    pc = 0x6E9D;
                    continue;
                }
                pc = 0x6E96;
            }
            0x6E96 => {
                h.b = h.a;
                pc = 0x6E97;
            }
            0x6E97 => {
                b06_6e5c(h);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6E97;
                    continue;
                }
                pc = 0x6E9D;
            }
            0x6E9D => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6E9F`: reads `$FFB7`, `$FFBB`; writes `$C906`, `$C90B`, `$C90C`; calls home routines `$00:$12C7`, `$00:$1B2C`; calls `$06:$6E4F`, `$06:$6E7F`, `$06:$7031`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6e9f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6E9F;
    loop {
        match pc {
            0x6E9F => {
                h.a = 0x55;
                h.call_out(0x1B2C);
                h.set_hl(0xFFB7);
                b06_6e4f(h);
                h.set_hl(0xFFBB);
                b06_6e4f(h);
                h.set_hl(0xC8DA);
                h.set_bc(0x0008);
                h.a = 0x00;
                dispatch_home("fill_bc", h);
                h.a = h.rd(0xFFBB);
                h.l = h.a;
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.rd(0xFFB7);
                h.rrca();
                h.rrca();
                h.rrca();
                h.add(h.l);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x98);
                h.h = h.a;
                h.and(0x03);
                h.or(0x98);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xC90B, h.a);
                h.a = h.h;
                h.wr(0xC90C, h.a);
                h.set_hl(0x0240);
                h.b = 0x0E;
                pc = 0x6EE0;
            }
            0x6EE0 => {
                st.push(h.bc());
                st.push(h.hl());
                h.b = 0x14;
                pc = 0x6EE4;
            }
            0x6EE4 => {
                st.push(h.bc());
                st.push(h.hl());
                b06_6e7f(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.set_hl(h.hl().wrapping_add(1));
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6EE4;
                    continue;
                }
                pc = 0x6EEF;
            }
            0x6EEF => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.l;
                h.add(0x20);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6EE0;
                    continue;
                }
                pc = 0x6EFC;
            }
            0x6EFC => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xC100);
                h.b = 0x80;
                pc = 0x6F05;
            }
            0x6F05 => {
                h.a = h.rd(0xFFBB);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6F05;
                    continue;
                }
                pc = 0x6F0B;
            }
            0x6F0B => {
                h.a = 0x1E;
                h.wr(0xC906, h.a);
                b06_7031(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6F14`: reads `$C906`; writes `$C892`, `$C8EC`, `$C906`, `$C907`, `$C908`, `$FF45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6f14(h: &mut Home) {
    let mut pc: u16 = 0x6F14;
    loop {
        match pc {
            0x6F14 => {
                h.a = h.rd(0xC906);
                h.and(0x01);
                h.wr(0xC8EC, h.a);
                h.a = h.rd(0xC906);
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xC906, h.a);
                if !h.zero {
                    return;
                }
                pc = 0x6F24;
            }
            0x6F24 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xC907, h.a);
                h.a = h.h;
                h.wr(0xC908, h.a);
                h.a = 0x02;
                h.wr(0xFF45, h.a);
                h.a = 0x03;
                h.wr(0xC892, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6F3F`: reads `$C907`, `$C908`, `$FFBB`; writes `$C180`, `$C181`, `$C182`, `$C183`, `$C8EC`, `$C907`, `$C908`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6f3f(h: &mut Home) {
    let mut pc: u16 = 0x6F3F;
    loop {
        match pc {
            0x6F3F => {
                h.a = h.rd(0xFFBB);
                h.add(0x20);
                h.wr(0xC180, h.a);
                h.wr(0xC181, h.a);
                h.wr(0xC182, h.a);
                h.wr(0xC183, h.a);
                h.a = 0x01;
                h.wr(0xC8EC, h.a);
                h.set_hl(0x0000);
                h.set_de(0xC140);
                h.set_bc(0xC140);
                pc = 0x6F5D;
            }
            0x6F5D => {
                h.a = h.h;
                h.add(h.e);
                h.cp(0x7C);
                if h.carry {
                    pc = 0x6F73;
                    continue;
                }
                pc = 0x6F63;
            }
            0x6F63 => {
                h.a = h.rd(0xFFBB);
                h.add(0x98);
                h.sub(h.e);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.rd(0xFFBB);
                h.sub(0x08);
                h.sub(h.c);
                h.wr(h.bc(), h.a);
                pc = 0x6F87;
                continue;
            }
            0x6F73 => {
                h.a = h.rd(0xC907);
                h.add(h.l);
                h.l = h.a;
                h.a = h.rd(0xC908);
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xFFBB);
                h.add(h.h);
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.rd(0xFFBB);
                h.sub(h.h);
                h.wr(h.bc(), h.a);
                pc = 0x6F87;
            }
            0x6F87 => {
                h.a = h.c;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6F5D;
                    continue;
                }
                pc = 0x6F8B;
            }
            0x6F8B => {
                h.a = h.rd(0xC907);
                h.l = h.a;
                h.a = h.rd(0xC908);
                h.h = h.a;
                h.cp(0x20);
                if !h.carry {
                    pc = 0x6FBE;
                    continue;
                }
                pc = 0x6F98;
            }
            0x6F98 => {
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
                h.add(0x02);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                h.a = h.rd(0xC907);
                h.c = h.a;
                h.a = h.rd(0xC908);
                h.b = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xC907, h.a);
                h.a = h.h;
                h.wr(0xC908, h.a);
                return;
            }
            0x6FBE => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC908, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$6FC7`: reads `$C908`, `$FFBB`; writes `$C892`, `$C908`, `$FF42`, `$FF45`, `$FFB6`; calls home routines `$00:$1AAD`; calls `$06:$6E88`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_6fc7(h: &mut Home) {
    let mut pc: u16 = 0x6FC7;
    loop {
        match pc {
            0x6FC7 => {
                h.set_hl(0x0000);
                h.a = h.rd(0xC908);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                b06_6e88(h);
                h.b = 0x10;
                pc = 0x6FD8;
            }
            0x6FD8 => {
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
                    pc = 0x6FD8;
                    continue;
                }
                pc = 0x6FE8;
            }
            0x6FE8 => {
                h.set_hl(0x0013);
                h.a = h.rd(0xC908);
                h.b = h.a;
                h.a = h.l;
                h.sub(h.b);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                b06_6e88(h);
                h.b = 0x10;
                pc = 0x6FFB;
            }
            0x6FFB => {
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
                    pc = 0x6FFB;
                    continue;
                }
                pc = 0x700B;
            }
            0x700B => {
                h.set_hl(0xC908);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC908);
                h.cp(0x0A);
                if !h.zero {
                    return;
                }
                pc = 0x7015;
            }
            0x7015 => {
                h.set_hl(0xC905);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC908, h.a);
                h.a = h.rd(0xFFBB);
                h.wr(0xFF42, h.a);
                h.a = 0xFF;
                h.wr(0xFFB6, h.a);
                h.a = 0x7F;
                h.wr(0xFF45, h.a);
                h.a = 0x01;
                h.wr(0xC892, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$7031`: reads `$C81D`; writes `$FF4F`, `$FFB6`; calls home routines `$00:$1AA6`, `$00:$1AAD`; calls `$06:$708A`; hands off to `$1AA6`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_7031(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7031;
    loop {
        match pc {
            0x7031 => {
                h.a = 0x80;
                h.wr(0xFFB6, h.a);
                h.set_hl(0x9C00);
                st.push(h.hl());
                b06_708a(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x7042;
            }
            0x7042 => {
                h.call_out(0x1AA6);
                h.a = 0x01;
                h.wr(0xFF4F, h.a);
                h.c = 0x02;
                pc = 0x704D;
            }
            0x704D => {
                h.b = 0x14;
                st.push(h.hl());
                pc = 0x7050;
            }
            0x7050 => {
                h.a = 0x07;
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
                    pc = 0x7050;
                    continue;
                }
                pc = 0x7065;
            }
            0x7065 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.e;
                h.add(0x0C);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                st.push(h.bc());
                h.set_bc(0x0020);
                h.a = h.h;
                let v = h.bc();
                h.add_hl(v);
                h.and(0xFC);
                h.b = h.a;
                h.a = h.h;
                h.and(0x03);
                h.or(h.b);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x704D;
                    continue;
                }
                pc = 0x7080;
            }
            0x7080 => {
                h.call_out(0x1AA6);
                h.a = 0x00;
                h.wr(0xFF4F, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$06:$708A`: calls home routines `$00:$1AAD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b06_708a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x708A;
    loop {
        match pc {
            0x708A => {
                h.set_de(0xC1C0);
                h.c = 0x02;
                pc = 0x708F;
            }
            0x708F => {
                h.b = 0x14;
                st.push(h.hl());
                pc = 0x7092;
            }
            0x7092 => {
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
                    pc = 0x7092;
                    continue;
                }
                pc = 0x70A6;
            }
            0x70A6 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.e;
                h.add(0x0C);
                h.e = h.a;
                h.a = h.d;
                h.adc(0x00);
                h.d = h.a;
                st.push(h.bc());
                h.set_bc(0x0020);
                h.a = h.h;
                let v = h.bc();
                h.add_hl(v);
                h.and(0xFC);
                h.b = h.a;
                h.a = h.h;
                h.and(0x03);
                h.or(h.b);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.c;
                let v = h.dec8(v);
                h.c = v;
                if !h.zero {
                    pc = 0x708F;
                    continue;
                }
                pc = 0x70C1;
            }
            0x70C1 => {
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b06_400f" => b06_400f(h),
        "b06_4028" => b06_4028(h),
        "b06_4043" => b06_4043(h),
        "b06_4070" => b06_4070(h),
        "b06_4090" => b06_4090(h),
        "b06_4100" => b06_4100(h),
        "b06_4110" => b06_4110(h),
        "b06_4119" => b06_4119(h),
        "b06_4122" => b06_4122(h),
        "b06_416d" => b06_416d(h),
        "b06_4181" => b06_4181(h),
        "b06_418a" => b06_418a(h),
        "b06_4193" => b06_4193(h),
        "b06_419c" => b06_419c(h),
        "b06_41a5" => b06_41a5(h),
        "b06_41fa" => b06_41fa(h),
        "b06_4216" => b06_4216(h),
        "b06_421f" => b06_421f(h),
        "b06_4228" => b06_4228(h),
        "b06_4231" => b06_4231(h),
        "b06_423a" => b06_423a(h),
        "b06_4243" => b06_4243(h),
        "b06_424c" => b06_424c(h),
        "b06_4255" => b06_4255(h),
        "b06_4266" => b06_4266(h),
        "b06_42b5" => b06_42b5(h),
        "b06_42c5" => b06_42c5(h),
        "b06_42ce" => b06_42ce(h),
        "b06_42d7" => b06_42d7(h),
        "b06_4309" => b06_4309(h),
        "b06_433f" => b06_433f(h),
        "b06_438e" => b06_438e(h),
        "b06_439e" => b06_439e(h),
        "b06_43a7" => b06_43a7(h),
        "b06_43b0" => b06_43b0(h),
        "b06_43fd" => b06_43fd(h),
        "b06_440d" => b06_440d(h),
        "b06_4416" => b06_4416(h),
        "b06_441f" => b06_441f(h),
        "b06_446d" => b06_446d(h),
        "b06_447d" => b06_447d(h),
        "b06_4486" => b06_4486(h),
        "b06_44c5" => b06_44c5(h),
        "b06_4543" => b06_4543(h),
        "b06_4559" => b06_4559(h),
        "b06_4562" => b06_4562(h),
        "b06_4574" => b06_4574(h),
        "b06_457d" => b06_457d(h),
        "b06_467c" => b06_467c(h),
        "b06_46f4" => b06_46f4(h),
        "b06_470a" => b06_470a(h),
        "b06_4713" => b06_4713(h),
        "b06_471c" => b06_471c(h),
        "b06_4b1f" => b06_4b1f(h),
        "b06_4b58" => b06_4b58(h),
        "b06_4ba6" => b06_4ba6(h),
        "b06_4bf0" => b06_4bf0(h),
        "b06_4c72" => b06_4c72(h),
        "b06_4cbc" => b06_4cbc(h),
        "b06_4d0a" => b06_4d0a(h),
        "b06_4d5a" => b06_4d5a(h),
        "b06_50c0" => b06_50c0(h),
        "b06_50c7" => b06_50c7(h),
        "b06_50d2" => b06_50d2(h),
        "b06_62a0" => b06_62a0(h),
        "b06_6302" => b06_6302(h),
        "b06_6310" => b06_6310(h),
        "b06_6328" => b06_6328(h),
        "b06_63d7" => b06_63d7(h),
        "b06_6446" => b06_6446(h),
        "b06_6454" => b06_6454(h),
        "b06_646b" => b06_646b(h),
        "b06_651b" => b06_651b(h),
        "b06_6529" => b06_6529(h),
        "b06_6542" => b06_6542(h),
        "b06_65ea" => b06_65ea(h),
        "b06_65f8" => b06_65f8(h),
        "b06_6610" => b06_6610(h),
        "b06_66b8" => b06_66b8(h),
        "b06_66c7" => b06_66c7(h),
        "b06_66e5" => b06_66e5(h),
        "b06_66f0" => b06_66f0(h),
        "b06_671f" => b06_671f(h),
        "b06_6771" => b06_6771(h),
        "b06_67e3" => b06_67e3(h),
        "b06_67f0" => b06_67f0(h),
        "b06_67ff" => b06_67ff(h),
        "b06_682a" => b06_682a(h),
        "b06_682f" => b06_682f(h),
        "b06_68d4" => b06_68d4(h),
        "b06_690a" => b06_690a(h),
        "b06_692f" => b06_692f(h),
        "b06_6939" => b06_6939(h),
        "b06_694d" => b06_694d(h),
        "b06_6957" => b06_6957(h),
        "b06_6964" => b06_6964(h),
        "b06_6979" => b06_6979(h),
        "b06_69d0" => b06_69d0(h),
        "b06_6ac2" => b06_6ac2(h),
        "b06_6ad7" => b06_6ad7(h),
        "b06_6b1e" => b06_6b1e(h),
        "b06_6b3d" => b06_6b3d(h),
        "b06_6b49" => b06_6b49(h),
        "b06_6b6c" => b06_6b6c(h),
        "b06_6b7d" => b06_6b7d(h),
        "b06_6bdb" => b06_6bdb(h),
        "b06_6c56" => b06_6c56(h),
        "b06_6c7b" => b06_6c7b(h),
        "b06_6ca3" => b06_6ca3(h),
        "b06_6d1f" => b06_6d1f(h),
        "b06_6d53" => b06_6d53(h),
        "b06_6e12" => b06_6e12(h),
        "b06_6e2b" => b06_6e2b(h),
        "b06_6e4f" => b06_6e4f(h),
        "b06_6e5c" => b06_6e5c(h),
        "b06_6e6b" => b06_6e6b(h),
        "b06_6e7f" => b06_6e7f(h),
        "b06_6e88" => b06_6e88(h),
        "b06_6e9f" => b06_6e9f(h),
        "b06_6f14" => b06_6f14(h),
        "b06_6f3f" => b06_6f3f(h),
        "b06_6fc7" => b06_6fc7(h),
        "b06_7031" => b06_7031(h),
        "b06_708a" => b06_708a(h),
        _ => return false,
    }
    true
}
