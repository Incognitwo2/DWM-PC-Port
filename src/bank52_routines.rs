//! Bank `$52` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`.
//!
//! Every function is a mechanical translation of one ROM routine: its basic blocks are
//! the states of the `match pc` loop and each instruction is the `Home` helper with the
//! same effect on registers, memory and the zero / carry flags. Calls into the home bank
//! go to the native ports in `home_routines`, or are logged as outside calls when none
//! exists. `tests/test_rom_bank52.py` runs each routine against the ROM bytes.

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

/// `$52:$41CD`: calls `$52:$54E7`, `$52:$5BFF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_41cd(h: &mut Home) {
    b52_5bff(h);
    b52_54e7(h);
}

/// `$52:$41D4`: calls `$52:$54E7`, `$52:$5C0D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_41d4(h: &mut Home) {
    b52_5c0d(h);
    b52_54e7(h);
}

/// `$52:$41DB`: calls `$52:$54E7`, `$52:$5C1B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_41db(h: &mut Home) {
    b52_5c1b(h);
    b52_54e7(h);
}

/// `$52:$41E2`: calls `$52:$54E7`, `$52:$5C27`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_41e2(h: &mut Home) {
    b52_5c27(h);
    b52_54e7(h);
}

/// `$52:$41E9`: calls `$52:$54E7`, `$52:$5C43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_41e9(h: &mut Home) {
    b52_5c43(h);
    b52_54e7(h);
}

/// `$52:$41F0`: calls `$52:$54E7`, `$52:$5C35`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_41f0(h: &mut Home) {
    b52_5c35(h);
    b52_54e7(h);
}

/// `$52:$41F7`: reads `$DB89`; writes `$D9F0`; calls `$52:$545D`, `$52:$54AF`, `$52:$5C51`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_41f7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x41F7;
    loop {
        match pc {
            0x41F7 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F0, h.a);
                b52_5c51(h);
                if !h.carry {
                    pc = 0x4225;
                    continue;
                }
                pc = 0x4200;
            }
            0x4200 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x01);
                h.set_hl(0xB8E8);
                b52_54af(h);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            0x4225 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$422B`: writes `$D9ED`, `$D9EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_422b(h: &mut Home) {
    h.a = 0x03;
    h.wr(0xD9ED, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
}

/// `$52:$4235` (also entered at `$52:$4262`): reads `$DB89`; writes `$DB4E`, `$DB4F`, `$DB50`; calls home routines `$00:$2F6C`; calls `$52:$545D`, `$52:$5475`, `$52:$54D2`, `$52:$5C8F`, `$52:$6B48`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4235(h: &mut Home) {
    let mut pc: u16 = 0x4235;
    loop {
        match pc {
            0x4235 => {
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x8C);
                if !h.zero {
                    pc = 0x4276;
                    continue;
                }
                pc = 0x4257;
            }
            0x4257 => {
                b52_5c8f(h);
                if !h.carry {
                    pc = 0x4270;
                    continue;
                }
                pc = 0x425C;
            }
            0x425C => {
                h.set_hl(0xBCCC);
                b52_54d2(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.or(0x8C);
                h.wr(h.hl(), h.a);
                return;
            }
            0x4270 => {
                h.a = 0xBC;
                b52_545d(h);
                return;
            }
            0x4276 => {
                h.a = 0xBD;
                b52_5475(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4262`: reads `$DB89`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4262(h: &mut Home) {
    h.a = h.rd(0xDB89);
    h.set_hl(0xDB02);
    h.call_out(0x2F6C);
    h.a = h.rd(h.hl());
    h.or(0x8C);
    h.wr(h.hl(), h.a);
}

/// `$52:$427C`: reads `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$545D`, `$52:$548D`, `$52:$54D2`, `$52:$5CBC`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_427c(h: &mut Home) {
    let mut pc: u16 = 0x427C;
    loop {
        match pc {
            0x427C => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x42A0;
                    continue;
                }
                pc = 0x4289;
            }
            0x4289 => {
                b52_5cbc(h);
                if !h.carry {
                    pc = 0x42A4;
                    continue;
                }
                pc = 0x428E;
            }
            0x428E => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.set_hl(0xB888);
                b52_54d2(h);
                return;
            }
            0x42A0 => {
                b52_548d(h);
                return;
            }
            0x42A4 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$42AA`: reads `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$545D`, `$52:$548D`, `$52:$5493`, `$52:$5CDA`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_42aa(h: &mut Home) {
    let mut pc: u16 = 0x42AA;
    loop {
        match pc {
            0x42AA => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x42CE;
                    continue;
                }
                pc = 0x42B7;
            }
            0x42B7 => {
                b52_5cda(h);
                if !h.carry {
                    pc = 0x42D2;
                    continue;
                }
                pc = 0x42BC;
            }
            0x42BC => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                h.set_hl(0xB898);
                b52_5493(h);
                return;
            }
            0x42CE => {
                b52_548d(h);
                return;
            }
            0x42D2 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$42D8`: reads `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$545D`, `$52:$5475`, `$52:$54AF`, `$52:$5D05`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_42d8(h: &mut Home) {
    let mut pc: u16 = 0x42D8;
    loop {
        match pc {
            0x42D8 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if h.zero {
                    pc = 0x42EB;
                    continue;
                }
                pc = 0x42E5;
            }
            0x42E5 => {
                h.a = 0xBE;
                b52_5475(h);
                return;
            }
            0x42EB => {
                b52_5d05(h);
                if !h.carry {
                    pc = 0x4302;
                    continue;
                }
                pc = 0x42F0;
            }
            0x42F0 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                h.set_hl(0xB88E);
                b52_54af(h);
                return;
            }
            0x4302 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4308`: reads `$DB89`; calls `$52:$545D`, `$52:$54AF`, `$52:$5D25`, `$52:$5D48`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4308(h: &mut Home) {
    let mut pc: u16 = 0x4308;
    loop {
        match pc {
            0x4308 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x432A;
                    continue;
                }
                pc = 0x4315;
            }
            0x4315 => {
                b52_5d25(h);
                if !h.carry {
                    pc = 0x4324;
                    continue;
                }
                pc = 0x431A;
            }
            0x431A => {
                b52_5d48(h);
                h.set_hl(0xB88A);
                b52_54af(h);
                return;
            }
            0x4324 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            0x432A => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4330`: reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`, `$52:$54A1`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4330(h: &mut Home) {
    let mut pc: u16 = 0x4330;
    loop {
        match pc {
            0x4330 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4346;
                    continue;
                }
                pc = 0x433D;
            }
            0x433D => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.set_hl(0x8C00);
                b52_54a1(h);
                return;
            }
            0x4346 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$434A`: reads `$DB89`; calls `$52:$5377`, `$52:$545D`, `$52:$5475`, `$52:$54AF`, `$52:$5DCC`, `$52:$5DFC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_434a(h: &mut Home) {
    let mut pc: u16 = 0x434A;
    loop {
        match pc {
            0x434A => {
                b52_5dcc(h);
                if !h.carry {
                    pc = 0x4367;
                    continue;
                }
                pc = 0x434F;
            }
            0x434F => {
                b52_5dfc(h);
                if !h.carry {
                    pc = 0x4361;
                    continue;
                }
                pc = 0x4354;
            }
            0x4354 => {
                h.a = h.rd(0xDB89);
                b52_5377(h);
                h.set_hl(0xB886);
                b52_54af(h);
                return;
            }
            0x4361 => {
                h.a = 0xBB;
                b52_5475(h);
                return;
            }
            0x4367 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$436D`: reads `$DB89`; calls `$52:$536C`, `$52:$5475`, `$52:$5493`, `$52:$5E3E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_436d(h: &mut Home) {
    let mut pc: u16 = 0x436D;
    loop {
        match pc {
            0x436D => {
                b52_5e3e(h);
                if !h.carry {
                    pc = 0x437F;
                    continue;
                }
                pc = 0x4372;
            }
            0x4372 => {
                h.set_hl(0x9292);
                b52_5493(h);
                h.a = h.rd(0xDB89);
                b52_536c(h);
                return;
            }
            0x437F => {
                h.a = 0xBB;
                b52_5475(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4385`: reads `$DB89`; calls `$52:$5377`, `$52:$545D`, `$52:$5475`, `$52:$54AF`, `$52:$5E94`, `$52:$5EB4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4385(h: &mut Home) {
    let mut pc: u16 = 0x4385;
    loop {
        match pc {
            0x4385 => {
                b52_5e94(h);
                if !h.carry {
                    pc = 0x43A2;
                    continue;
                }
                pc = 0x438A;
            }
            0x438A => {
                b52_5eb4(h);
                if !h.carry {
                    pc = 0x439C;
                    continue;
                }
                pc = 0x438F;
            }
            0x438F => {
                h.a = h.rd(0xDB89);
                b52_5377(h);
                h.set_hl(0xB895);
                b52_54af(h);
                return;
            }
            0x439C => {
                h.a = 0xBB;
                b52_5475(h);
                return;
            }
            0x43A2 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$43A8`: reads `$DB89`; calls `$52:$536C`, `$52:$5475`, `$52:$5493`, `$52:$5F08`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_43a8(h: &mut Home) {
    let mut pc: u16 = 0x43A8;
    loop {
        match pc {
            0x43A8 => {
                b52_5f08(h);
                if !h.carry {
                    pc = 0x43BA;
                    continue;
                }
                pc = 0x43AD;
            }
            0x43AD => {
                h.set_hl(0x9797);
                b52_5493(h);
                h.a = h.rd(0xDB89);
                b52_536c(h);
                return;
            }
            0x43BA => {
                h.a = 0xBB;
                b52_5475(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$43C0`: reads `$DB89`, `$DD72`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$5481`, `$52:$548D`; hands off to `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_43c0(h: &mut Home) {
    let mut pc: u16 = 0x43C0;
    loop {
        match pc {
            0x43C0 => {
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.c = h.a;
                h.b = 0x04;
                h.d = 0x00;
                pc = 0x43CA;
            }
            0x43CA => {
                h.a = h.c;
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x43F3;
                    continue;
                }
                pc = 0x43D7;
            }
            0x43D7 => {
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x43DE;
                    continue;
                }
                pc = 0x43DB;
            }
            0x43DB => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                let v = h.rd(h.hl()) | (1 << 2);
                h.wr(h.hl(), v);
                pc = 0x43DE;
            }
            0x43DE => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x43CA;
                    continue;
                }
                pc = 0x43E2;
            }
            0x43E2 => {
                h.a = h.d;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x43F7;
                    continue;
                }
                pc = 0x43E6;
            }
            0x43E6 => {
                h.set_hl(0x5803);
                h.call_out(0x0010);
                h.a = h.rd(0xDD72);
                h.add(0x09);
                b52_5481(h);
                return;
            }
            0x43F3 => {
                let v = h.rd(h.hl()) & !(1 << 2);
                h.wr(h.hl(), v);
                pc = 0x43DE;
                continue;
            }
            0x43F7 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$43FB`: reads `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$548D`, `$52:$54BD`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_43fb(h: &mut Home) {
    let mut pc: u16 = 0x43FB;
    loop {
        match pc {
            0x43FB => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x4411;
                    continue;
                }
                pc = 0x4408;
            }
            0x4408 => {
                let v = h.rd(h.hl()) | (1 << 2);
                h.wr(h.hl(), v);
                h.set_hl(0x9090);
                b52_54bd(h);
                return;
            }
            0x4411 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4415`: reads `$DB88`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$548D`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4415(h: &mut Home) {
    let mut pc: u16 = 0x4415;
    loop {
        match pc {
            0x4415 => {
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.c = h.a;
                h.b = 0x03;
                pc = 0x441D;
            }
            0x441D => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x442C;
                    continue;
                }
                pc = 0x4423;
            }
            0x4423 => {
                h.a = h.c;
                h.set_hl(0xDB05);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                pc = 0x442C;
            }
            0x442C => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x441D;
                    continue;
                }
                pc = 0x4430;
            }
            0x4430 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4434`: reads `$DB88`, `$DB8A`; calls home routines `$00:$2F6C`; calls `$52:$5475`, `$52:$5493`, `$52:$54BD`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4434(h: &mut Home) {
    let mut pc: u16 = 0x4434;
    loop {
        match pc {
            0x4434 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                h.a = h.rd(0xDB8A);
                h.cp(0x28);
                if h.zero {
                    pc = 0x4455;
                    continue;
                }
                pc = 0x4444;
            }
            0x4444 => {
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x4466;
                    continue;
                }
                pc = 0x4448;
            }
            0x4448 => {
                h.a = h.rd(h.hl());
                h.and(0xDD);
                h.or(0x20);
                h.wr(h.hl(), h.a);
                h.set_hl(0x9999);
                b52_54bd(h);
                return;
            }
            0x4455 => {
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x4466;
                    continue;
                }
                pc = 0x4459;
            }
            0x4459 => {
                h.a = h.rd(h.hl());
                h.and(0xDD);
                h.or(0x02);
                h.wr(h.hl(), h.a);
                h.set_hl(0x9A9A);
                b52_5493(h);
                return;
            }
            0x4466 => {
                h.a = 0xBB;
                b52_5475(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$446C`: reads `$DB88`; calls `$52:$5382`, `$52:$54BD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_446c(h: &mut Home) {
    h.a = h.rd(0xDB88);
    b52_5382(h);
    h.set_hl(0xA0A0);
    b52_54bd(h);
}

/// `$52:$4479` (also entered at `$52:$447F`): reads `$C86C`, `$DB88`, `$DB89`; writes `$DB89`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$5506`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4479(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4479;
    loop {
        match pc {
            0x4479 => {
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x449C;
                    continue;
                }
                pc = 0x4485;
            }
            0x4485 => {
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x449C;
                    continue;
                }
                pc = 0x448C;
            }
            0x448C => {
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                st.push(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.b = 0x01;
                h.a = h.rd(0xDB89);
                h.c = h.a;
                pc = 0x44AA;
                continue;
            }
            0x449C => {
                h.b = 0x04;
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.c = h.a;
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                pc = 0x44AA;
            }
            0x44AA => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x44B4;
                    continue;
                }
                pc = 0x44B0;
            }
            0x44B0 => {
                h.a = h.rd(h.hl());
                h.or(0xC0);
                h.wr(h.hl(), h.a);
                pc = 0x44B4;
            }
            0x44B4 => {
                h.a = 0x08;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x44AA;
                    continue;
                }
                pc = 0x44C0;
            }
            0x44C0 => {
                b52_5506(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$447F`: reads `$C86C`, `$DB89`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$5506`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_447f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x447F;
    loop {
        match pc {
            0x447F => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x449C;
                    continue;
                }
                pc = 0x4485;
            }
            0x4485 => {
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x449C;
                    continue;
                }
                pc = 0x448C;
            }
            0x448C => {
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                st.push(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.b = 0x01;
                h.a = h.rd(0xDB89);
                h.c = h.a;
                pc = 0x44AA;
                continue;
            }
            0x449C => {
                h.b = 0x04;
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.c = h.a;
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                pc = 0x44AA;
            }
            0x44AA => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x44B4;
                    continue;
                }
                pc = 0x44B0;
            }
            0x44B0 => {
                h.a = h.rd(h.hl());
                h.or(0xC0);
                h.wr(h.hl(), h.a);
                pc = 0x44B4;
            }
            0x44B4 => {
                h.a = 0x08;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x44AA;
                    continue;
                }
                pc = 0x44C0;
            }
            0x44C0 => {
                b52_5506(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$44C4`: reads `$DB89`; calls home routines `$00:$2F45`, `$00:$2FA5`; calls `$52:$545D`, `$52:$54F8`, `$52:$607D`, `$52:$6AB8`; hands off to `$2F45`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_44c4(h: &mut Home) {
    let mut pc: u16 = 0x44C4;
    loop {
        match pc {
            0x44C4 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x44D2;
                    continue;
                }
                pc = 0x44CC;
            }
            0x44CC => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            0x44D2 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.a = 0x0F;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.call_out(0x2F45);
                if h.zero {
                    pc = 0x44CC;
                    continue;
                }
                pc = 0x44EE;
            }
            0x44EE => {
                b52_607d(h);
                h.set_hl(0xBB84);
                b52_54f8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$44F8`: reads `$C899`, `$DB88`, `$DB89`, `$DB8A`; writes `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$51DD`, `$52:$545D`, `$52:$548D`, `$52:$54BD`, `$52:$5559`, `$52:$6AB8`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_44f8(h: &mut Home) {
    let mut pc: u16 = 0x44F8;
    loop {
        match pc {
            0x44F8 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x456D;
                    continue;
                }
                pc = 0x4500;
            }
            0x4500 => {
                if h.zero {
                    pc = 0x457A;
                    continue;
                }
                pc = 0x4502;
            }
            0x4502 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x30);
                if !h.zero {
                    pc = 0x453A;
                    continue;
                }
                pc = 0x4509;
            }
            0x4509 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0x80);
                if !h.carry {
                    pc = 0x4567;
                    continue;
                }
                pc = 0x4513;
            }
            0x4513 => {
                pc = 0x453A;
                continue;
            }
            0x4515 => {
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.c = h.a;
                h.or(0x03);
                h.b = h.a;
                pc = 0x451E;
            }
            0x451E => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.zero {
                    pc = 0x4526;
                    continue;
                }
                pc = 0x4524;
            }
            0x4524 => {
                if h.carry {
                    pc = 0x452D;
                    continue;
                }
                pc = 0x4526;
            }
            0x4526 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.c = h.a;
                h.cp(h.b);
                if h.carry {
                    pc = 0x451E;
                    continue;
                }
                pc = 0x452B;
            }
            0x452B => {
                pc = 0x4574;
                continue;
            }
            0x452D => {
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.wr(h.hl(), h.c);
                pc = 0x453A;
            }
            0x453A => {
                h.a = h.rd(0xDB89);
                h.b = h.a;
                h.set_hl(0xDBB3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.a = h.rd(0xDB8A);
                h.cp(0x30);
                if !h.zero {
                    pc = 0x4552;
                    continue;
                }
                pc = 0x454E;
            }
            0x454E => {
                let v = h.d;
                let v = h.srl(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                pc = 0x4552;
            }
            0x4552 => {
                h.a = h.b;
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.e;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.d);
                h.a = h.b;
                b52_51dd(h);
                h.set_hl(0x9E9E);
                b52_54bd(h);
                return;
            }
            0x4567 => {
                h.a = 0xC0;
                b52_545d(h);
                return;
            }
            0x456D => {
                h.a = h.rd(0xDB8A);
                h.cp(0x30);
                if !h.zero {
                    pc = 0x4515;
                    continue;
                }
                pc = 0x4574;
            }
            0x4574 => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            0x457A => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$457E`: writes `$D9ED`, `$D9EE`, `$D9EF`, `$DD72`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_457e(h: &mut Home) {
    h.a = 0x04;
    h.wr(0xD9ED, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
    h.wr(0xDD72, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EF, h.a);
}

/// `$52:$458F`: calls `$52:$519E`, `$52:$545D`, `$52:$54BD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_458f(h: &mut Home) {
    let mut pc: u16 = 0x458F;
    loop {
        match pc {
            0x458F => {
                b52_519e(h);
                h.and(0x03);
                if h.zero {
                    pc = 0x45A1;
                    continue;
                }
                pc = 0x4596;
            }
            0x4596 => {
                h.a = h.rd(h.hl());
                h.and(0xFC);
                h.wr(h.hl(), h.a);
                h.set_hl(0x9C9C);
                b52_54bd(h);
                return;
            }
            0x45A1 => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$45A7`: reads `$DB89`; calls `$52:$519E`, `$52:$545D`, `$52:$54BD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_45a7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x45A7;
    loop {
        match pc {
            0x45A7 => {
                b52_519e(h);
                h.and(0xCC);
                if h.zero {
                    pc = 0x45D2;
                    continue;
                }
                pc = 0x45AE;
            }
            0x45AE => {
                st.push(h.hl());
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x45B8;
                    continue;
                }
                pc = 0x45B3;
            }
            0x45B3 => {
                h.set_hl(0x9D9D);
                pc = 0x45BB;
                continue;
            }
            0x45B8 => {
                h.set_hl(0xDBDB);
                pc = 0x45BB;
            }
            0x45BB => {
                b52_54bd(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(h.hl());
                h.and(0x33);
                h.wr(h.hl(), h.a);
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
            0x45D2 => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$45D8`: reads `$DB89`; calls `$52:$519E`, `$52:$545D`, `$52:$54BD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_45d8(h: &mut Home) {
    let mut pc: u16 = 0x45D8;
    loop {
        match pc {
            0x45D8 => {
                b52_519e(h);
                h.and(0x10);
                if h.zero {
                    pc = 0x45F8;
                    continue;
                }
                pc = 0x45DF;
            }
            0x45DF => {
                h.a = h.rd(h.hl());
                h.and(0xEF);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDD13);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x03);
                h.set_hl(0xDCDC);
                b52_54bd(h);
                return;
            }
            0x45F8 => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$45FE`: calls `$52:$519E`, `$52:$545D`, `$52:$54BD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_45fe(h: &mut Home) {
    let mut pc: u16 = 0x45FE;
    loop {
        match pc {
            0x45FE => {
                b52_519e(h);
                h.and(0x20);
                if h.zero {
                    pc = 0x4610;
                    continue;
                }
                pc = 0x4605;
            }
            0x4605 => {
                h.a = h.rd(h.hl());
                h.and(0xDF);
                h.wr(h.hl(), h.a);
                h.set_hl(0x9F9F);
                b52_54bd(h);
                return;
            }
            0x4610 => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4616`: writes `$D9ED`, `$DD6B`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4616(h: &mut Home) {
    h.set_hl(0x5303);
    h.call_out(0x0010);
    h.a = 0x00;
    h.wr(0xDD6B, h.a);
    h.a = 0x01;
    h.wr(0xD9ED, h.a);
}

/// `$52:$4625`: calls `$52:$519A`, `$52:$54EA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4625(h: &mut Home) {
    b52_519a(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$462F`: reads `$DB56`, `$DB57`; writes `$DB56`, `$DB57`; calls `$52:$519A`, `$52:$54EA`, `$52:$6979`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_462f(h: &mut Home) {
    b52_519a(h);
    h.a = h.rd(0xDB56);
    h.l = h.a;
    h.a = h.rd(0xDB57);
    h.h = h.a;
    b52_6979(h);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$464C`: calls `$52:$54E7`, `$52:$6214`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_464c(h: &mut Home) {
    b52_6214(h);
    b52_54e7(h);
}

/// `$52:$4653`: reads `$DB56`, `$DB57`, `$DB88`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F6C`; calls `$52:$519A`, `$52:$54EA`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4653(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB08);
    h.call_out(0x2F6C);
    let v = h.rd(h.hl()) | (1 << 2);
    h.wr(h.hl(), v);
    b52_519a(h);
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
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$467C`: calls `$52:$54E7`, `$52:$6232`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_467c(h: &mut Home) {
    b52_6232(h);
    b52_54e7(h);
}

/// `$52:$4683`: reads `$C899`, `$DB88`, `$DB89`, `$DB8A`; calls home routines `$00:$2F6C`, `$00:$2F76`, `$00:$2FA5`; calls `$52:$545D`, `$52:$548D`, `$52:$54EA`; hands off to `$2F6C`, `$2F76`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4683(h: &mut Home) {
    let mut pc: u16 = 0x4683;
    loop {
        match pc {
            0x4683 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x46B4;
                    continue;
                }
                pc = 0x468B;
            }
            0x468B => {
                h.a = h.rd(0xDB8A);
                h.cp(0x3F);
                if h.zero {
                    pc = 0x46A2;
                    continue;
                }
                pc = 0x4692;
            }
            0x4692 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x46A2;
                    continue;
                }
                pc = 0x469A;
            }
            0x469A => {
                h.b = 0xA0;
                h.a = h.rd(0xC899);
                h.cp(h.b);
                if h.carry {
                    pc = 0x46B8;
                    continue;
                }
                pc = 0x46A2;
            }
            0x46A2 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xB682);
                b52_54ea(h);
                return;
            }
            0x46B4 => {
                b52_548d(h);
                return;
            }
            0x46B8 => {
                h.a = 0x78;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$46BE`: reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_46be(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB06);
    h.call_out(0x2F6C);
    h.a = h.rd(h.hl());
    h.or(0x03);
    h.wr(h.hl(), h.a);
    b52_548d(h);
}

/// `$52:$46CF`: reads `$DB56`, `$DB57`, `$DB88`; writes `$D9ED`, `$D9EE`, `$DB56`, `$DB57`; calls home routines `$00:$2F6C`; calls `$52:$519A`, `$52:$548D`, `$52:$54EA`, `$52:$6979`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_46cf(h: &mut Home) {
    let mut pc: u16 = 0x46CF;
    loop {
        match pc {
            0x46CF => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if !h.zero {
                    pc = 0x46EE;
                    continue;
                }
                pc = 0x46DD;
            }
            0x46DD => {
                h.a = h.rd(h.hl());
                h.or(0x0C);
                h.wr(h.hl(), h.a);
                b52_548d(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0x06;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x46EE => {
                h.a = h.rd(h.hl());
                h.and(0xF3);
                h.wr(h.hl(), h.a);
                b52_519a(h);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6979(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.set_hl(0xB682);
                b52_54ea(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$470F`: reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_470f(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB06);
    h.call_out(0x2F6C);
    h.a = h.rd(h.hl());
    h.or(0x30);
    h.wr(h.hl(), h.a);
    b52_548d(h);
}

/// `$52:$4720`: calls `$52:$54EA`, `$52:$6298`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4720(h: &mut Home) {
    b52_6298(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$472A`: calls `$52:$54EA`, `$52:$62A9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_472a(h: &mut Home) {
    b52_62a9(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4734`: calls `$52:$54EA`, `$52:$62BA`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4734(h: &mut Home) {
    b52_62ba(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$473E`: calls `$52:$54EA`, `$52:$62CB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_473e(h: &mut Home) {
    b52_62cb(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4748`: calls `$52:$54EA`, `$52:$62DC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4748(h: &mut Home) {
    b52_62dc(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4752`: calls `$52:$54EA`, `$52:$6311`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4752(h: &mut Home) {
    b52_6311(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$475C`: calls `$52:$54EA`, `$52:$631F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_475c(h: &mut Home) {
    b52_631f(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4766`: calls `$52:$54EA`, `$52:$632D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4766(h: &mut Home) {
    b52_632d(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4770`: calls `$52:$54EA`, `$52:$6357`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4770(h: &mut Home) {
    b52_6357(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$477A`: calls `$52:$54EA`, `$52:$6365`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_477a(h: &mut Home) {
    b52_6365(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4784`: calls `$52:$54EA`, `$52:$6373`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4784(h: &mut Home) {
    b52_6373(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$478E`: calls `$52:$54EA`, `$52:$6381`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_478e(h: &mut Home) {
    b52_6381(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4798`: reads `$DB63`, `$DB64`, `$DB88`, `$DB89`, `$DB8A`; writes `$DB63`, `$DB64`, `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$4807`, `$52:$519A`, `$52:$54EA`, `$52:$69C6`, `$52:$6AB8`, `$52:$6B2E`, `$52:$6B43`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4798(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4798;
    loop {
        match pc {
            0x4798 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x51);
                if h.zero {
                    pc = 0x47AC;
                    continue;
                }
                pc = 0x479F;
            }
            0x479F => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    b52_4807(h);
                }
                h.d = 0x00;
                pc = 0x47BB;
                continue;
            }
            0x47AC => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                h.d = 0x01;
                pc = 0x47BB;
            }
            0x47BB => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBE3);
                b52_6ab8(h);
                h.a = h.l;
                h.wr(0xDB63, h.a);
                h.a = h.h;
                h.wr(0xDB64, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                st.push(h.hl());
                h.a = h.d;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x47D9;
                    continue;
                }
                pc = 0x47D4;
            }
            0x47D4 => {
                b52_69c6(h);
                pc = 0x47E2;
                continue;
            }
            0x47D9 => {
                b52_6b43(h);
                h.b = h.h;
                h.c = h.l;
                b52_6b2e(h);
                let v = h.bc();
                h.add_hl(v);
                pc = 0x47E2;
            }
            0x47E2 => {
                h.a = h.rd(0xDB63);
                h.c = h.a;
                h.a = h.rd(0xDB64);
                h.b = h.a;
                h.a = h.l;
                h.wr(h.bc(), h.a);
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.h;
                h.wr(h.bc(), h.a);
                b52_519a(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(0xDB63);
                h.c = h.a;
                h.a = h.rd(0xDB64);
                h.b = h.a;
                h.a = h.l;
                h.wr(h.bc(), h.a);
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.h;
                h.wr(h.bc(), h.a);
                h.set_hl(0xB682);
                b52_54ea(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4807`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4807(h: &mut Home) {
    h.set_hl(0x580A);
    h.call_out(0x0010);
}

/// `$52:$480C`: reads `$C86C`, `$C899`, `$DB88`, `$DB8A`, `$DD69`; writes `$C822`, `$C823`, `$D9EE`, `$D9EF`, `$DB51`, `$DB56`, `$DB57`, `$DB89` ...; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$545D`, `$52:$54EA`, `$52:$5559`, `$52:$63DC`, `$52:$6AB8`; hands off to `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_480c(h: &mut Home) {
    let mut pc: u16 = 0x480C;
    loop {
        match pc {
            0x480C => {
                h.a = h.rd(0xDD69);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x486B;
                    continue;
                }
                pc = 0x4813;
            }
            0x4813 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.and(0x01);
                if h.zero {
                    pc = 0x4859;
                    continue;
                }
                pc = 0x481D;
            }
            0x481D => {
                h.a = 0x03;
                h.wr(0xD9EF, h.a);
                h.a = 0x0F;
                h.wr(0xDD69, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.wr(0xC822, h.a);
                h.a = 0xA1;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x4847;
            }
            0x4847 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    return;
                }
                pc = 0x484D;
            }
            0x484D => {
                h.set_hl(0xDD69);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB8A);
                h.cp(0x52);
                if h.zero {
                    return;
                }
                pc = 0x4857;
            }
            0x4857 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x4859 => {
                h.a = 0xFF;
                h.wr(0xDD69, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDB56, h.a);
                h.wr(0xDB57, h.a);
                h.a = 0xC2;
                b52_545d(h);
                return;
            }
            0x486B => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x50F8;
                    continue;
                }
                pc = 0x487E;
            }
            0x487E => {
                b52_63dc(h);
                h.set_hl(0xB682);
                b52_54ea(h);
                return;
            }
            0x50F8 => {
                h.a = 0x05;
                h.wr(0xDB51, h.a);
                h.a = 0x02;
                h.wr(0xDD6B, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4888`: reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4888(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB06);
    h.call_out(0x2F6C);
    let v = h.rd(h.hl()) | (1 << 7);
    h.wr(h.hl(), v);
    b52_548d(h);
}

/// `$52:$4897`: reads `$DB56`, `$DB57`; writes `$DB56`, `$DB57`; calls `$52:$519A`, `$52:$54EA`, `$52:$69B7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4897(h: &mut Home) {
    b52_519a(h);
    h.a = h.rd(0xDB56);
    h.l = h.a;
    h.a = h.rd(0xDB57);
    h.h = h.a;
    b52_69b7(h);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$48B4`: reads `$DB56`, `$DB57`, `$DB88`, `$DB89`, `$DD69`; writes `$DB56`, `$DB57`, `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$519A`, `$52:$548D`, `$52:$54EA`, `$52:$69B7`, `$52:$69D2`, `$52:$69E1`, `$52:$6AB8`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_48b4(h: &mut Home) {
    let mut pc: u16 = 0x48B4;
    loop {
        match pc {
            0x48B4 => {
                h.a = h.rd(0xDD69);
                h.cp(0x05);
                if !h.carry {
                    pc = 0x4914;
                    continue;
                }
                pc = 0x48BB;
            }
            0x48BB => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x48F5;
                    continue;
                }
                pc = 0x48C3;
            }
            0x48C3 => {
                b52_519a(h);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.a = h.rd(0xDD69);
                h.cp(0x01);
                if h.zero {
                    pc = 0x48DE;
                    continue;
                }
                pc = 0x48D5;
            }
            0x48D5 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x48E3;
                    continue;
                }
                pc = 0x48D9;
            }
            0x48D9 => {
                b52_69e1(h);
                pc = 0x48E6;
                continue;
            }
            0x48DE => {
                b52_69b7(h);
                pc = 0x48E6;
                continue;
            }
            0x48E3 => {
                b52_69d2(h);
                pc = 0x48E6;
            }
            0x48E6 => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.set_hl(0xB682);
                b52_54ea(h);
                return;
            }
            0x48F5 => {
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.or(0x02);
                h.b = h.a;
                h.a = h.rd(0xDB89);
                h.cp(h.b);
                if h.zero {
                    pc = 0x4914;
                    continue;
                }
                pc = 0x4903;
            }
            0x4903 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(0xDB89);
                h.wr(h.hl(), h.a);
                pc = 0x4914;
            }
            0x4914 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4918`: reads `$DB8A`; calls `$52:$54E7`, `$52:$641A`, `$52:$6491`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4918(h: &mut Home) {
    let mut pc: u16 = 0x4918;
    loop {
        match pc {
            0x4918 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x59);
                if h.zero {
                    pc = 0x4924;
                    continue;
                }
                pc = 0x491F;
            }
            0x491F => {
                b52_641a(h);
                pc = 0x4927;
                continue;
            }
            0x4924 => {
                b52_6491(h);
                pc = 0x4927;
            }
            0x4927 => {
                b52_54e7(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$492B`: calls `$52:$54E7`, `$52:$6506`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_492b(h: &mut Home) {
    b52_6506(h);
    b52_54e7(h);
}

/// `$52:$4932`: calls `$52:$54E7`, `$52:$5539`, `$52:$6514`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4932(h: &mut Home) {
    b52_6514(h);
    b52_5539(h);
    b52_54e7(h);
}

/// `$52:$493C`: calls `$52:$54E7`, `$52:$5539`, `$52:$6522`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_493c(h: &mut Home) {
    b52_6522(h);
    b52_5539(h);
    b52_54e7(h);
}

/// `$52:$4946`: calls `$52:$54E7`, `$52:$6530`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4946(h: &mut Home) {
    b52_6530(h);
    b52_54e7(h);
}

/// `$52:$494D`: calls `$52:$54E7`, `$52:$653E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_494d(h: &mut Home) {
    b52_653e(h);
    b52_54e7(h);
}

/// `$52:$4954`: reads `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$5469`, `$52:$548D`, `$52:$54BD`, `$52:$65B5`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4954(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4954;
    loop {
        match pc {
            0x4954 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4977;
                    continue;
                }
                pc = 0x4961;
            }
            0x4961 => {
                st.push(h.hl());
                b52_65b5(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.carry {
                    pc = 0x496E;
                    continue;
                }
                pc = 0x4968;
            }
            0x4968 => {
                h.a = 0xC3;
                b52_5469(h);
                return;
            }
            0x496E => {
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                h.set_hl(0xCFCF);
                b52_54bd(h);
                return;
            }
            0x4977 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$497B`: reads `$DB4C`, `$DB89`, `$DB8A`; writes `$DB4C`; calls home routines `$00:$2F6C`; calls `$52:$5469`, `$52:$548D`, `$52:$54BD`, `$52:$65C9`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_497b(h: &mut Home) {
    let mut pc: u16 = 0x497B;
    loop {
        match pc {
            0x497B => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(0xDB8A);
                h.cp(0x6D);
                if h.zero {
                    pc = 0x4997;
                    continue;
                }
                pc = 0x498B;
            }
            0x498B => {
                h.a = 0xCE;
                h.wr(0xDB4C, h.a);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if !h.zero {
                    pc = 0x49CE;
                    continue;
                }
                pc = 0x4995;
            }
            0x4995 => {
                pc = 0x49A0;
                continue;
            }
            0x4997 => {
                h.a = 0xD0;
                h.wr(0xDB4C, h.a);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x49CE;
                    continue;
                }
                pc = 0x49A0;
            }
            0x49A0 => {
                b52_65c9(h);
                if h.carry {
                    pc = 0x49AB;
                    continue;
                }
                pc = 0x49A5;
            }
            0x49A5 => {
                h.a = 0xC3;
                b52_5469(h);
                return;
            }
            0x49AB => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(0xDB8A);
                h.cp(0x6D);
                if h.zero {
                    pc = 0x49C1;
                    continue;
                }
                pc = 0x49BB;
            }
            0x49BB => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) & !(1 << 1);
                h.wr(h.hl(), v);
                pc = 0x49C5;
                continue;
            }
            0x49C1 => {
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                pc = 0x49C5;
            }
            0x49C5 => {
                h.a = h.rd(0xDB4C);
                h.h = h.a;
                h.l = h.a;
                b52_54bd(h);
                return;
            }
            0x49CE => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$49D2`: reads `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$5469`, `$52:$548D`, `$52:$54BD`, `$52:$65D5`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_49d2(h: &mut Home) {
    let mut pc: u16 = 0x49D2;
    loop {
        match pc {
            0x49D2 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x49FC;
                    continue;
                }
                pc = 0x49DF;
            }
            0x49DF => {
                b52_65d5(h);
                if h.carry {
                    pc = 0x49EA;
                    continue;
                }
                pc = 0x49E4;
            }
            0x49E4 => {
                h.a = 0xB8;
                b52_5469(h);
                return;
            }
            0x49EA => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                h.set_hl(0xD1D1);
                b52_54bd(h);
                return;
            }
            0x49FC => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4A00`: calls `$52:$5422`, `$52:$5469`, `$52:$548D`, `$52:$5493`, `$52:$65E3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4a00(h: &mut Home) {
    let mut pc: u16 = 0x4A00;
    loop {
        match pc {
            0x4A00 => {
                b52_5422(h);
                let v = h.rd(h.hl());
                h.bit(v, 5);
                if !h.zero {
                    pc = 0x4A18;
                    continue;
                }
                pc = 0x4A07;
            }
            0x4A07 => {
                b52_65e3(h);
                if !h.carry {
                    pc = 0x4A1C;
                    continue;
                }
                pc = 0x4A0C;
            }
            0x4A0C => {
                b52_5422(h);
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                h.set_hl(0xA7A7);
                b52_5493(h);
                return;
            }
            0x4A18 => {
                b52_548d(h);
                return;
            }
            0x4A1C => {
                h.a = 0xB8;
                b52_5469(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4A22`: reads `$DB89`, `$DB8A`; calls home routines `$00:$2F6C`; calls `$52:$5469`, `$52:$548D`, `$52:$5493`, `$52:$5CDA`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4a22(h: &mut Home) {
    let mut pc: u16 = 0x4A22;
    loop {
        match pc {
            0x4A22 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if !h.zero {
                    pc = 0x4A53;
                    continue;
                }
                pc = 0x4A30;
            }
            0x4A30 => {
                b52_5cda(h);
                if !h.carry {
                    pc = 0x4A4D;
                    continue;
                }
                pc = 0x4A35;
            }
            0x4A35 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB8A);
                h.add(0x30);
                h.h = h.a;
                h.l = h.a;
                b52_5493(h);
                return;
            }
            0x4A4D => {
                h.a = 0xB8;
                b52_5469(h);
                return;
            }
            0x4A53 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4A57`: calls `$52:$5422`, `$52:$5469`, `$52:$5475`, `$52:$5493`, `$52:$5C51`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4a57(h: &mut Home) {
    let mut pc: u16 = 0x4A57;
    loop {
        match pc {
            0x4A57 => {
                b52_5422(h);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4A6F;
                    continue;
                }
                pc = 0x4A5E;
            }
            0x4A5E => {
                b52_5c51(h);
                if !h.carry {
                    pc = 0x4A75;
                    continue;
                }
                pc = 0x4A63;
            }
            0x4A63 => {
                b52_5422(h);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xA4A4);
                b52_5493(h);
                return;
            }
            0x4A6F => {
                h.a = 0xBB;
                b52_5475(h);
                return;
            }
            0x4A75 => {
                h.a = 0xB8;
                b52_5469(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4A7B`: reads `$DB89`; calls `$52:$545D`, `$52:$5493`, `$52:$5D25`, `$52:$5D7A`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4a7b(h: &mut Home) {
    let mut pc: u16 = 0x4A7B;
    loop {
        match pc {
            0x4A7B => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x4A9D;
                    continue;
                }
                pc = 0x4A88;
            }
            0x4A88 => {
                b52_5d25(h);
                if !h.carry {
                    pc = 0x4A97;
                    continue;
                }
                pc = 0x4A8D;
            }
            0x4A8D => {
                b52_5d7a(h);
                h.set_hl(0xA5A5);
                b52_5493(h);
                return;
            }
            0x4A97 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            0x4A9D => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4AA3`: reads `$C899`, `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`, `$52:$5559`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4aa3(h: &mut Home) {
    let mut pc: u16 = 0x4AA3;
    loop {
        match pc {
            0x4AA3 => {
                b52_5559(h);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                if !h.zero {
                    pc = 0x4AC1;
                    continue;
                }
                pc = 0x4AB4;
            }
            0x4AB4 => {
                h.a = h.rd(0xC899);
                h.and(0x04);
                h.add(0x04);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF3);
                h.or(h.b);
                h.wr(h.hl(), h.a);
                pc = 0x4AC1;
            }
            0x4AC1 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4AC5`: calls `$52:$5422`, `$52:$545D`, `$52:$548D`, `$52:$5493`, `$52:$65E3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ac5(h: &mut Home) {
    let mut pc: u16 = 0x4AC5;
    loop {
        match pc {
            0x4AC5 => {
                b52_5422(h);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x4AE3;
                    continue;
                }
                pc = 0x4ACC;
            }
            0x4ACC => {
                b52_65e3(h);
                if !h.carry {
                    pc = 0x4ADD;
                    continue;
                }
                pc = 0x4AD1;
            }
            0x4AD1 => {
                b52_5422(h);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                h.set_hl(0xA6A6);
                b52_5493(h);
                return;
            }
            0x4ADD => {
                h.a = 0xC8;
                b52_545d(h);
                return;
            }
            0x4AE3 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4AE7`: reads `$DB89`, `$DB8A`; calls `$52:$5377`, `$52:$5422`, `$52:$5469`, `$52:$548D`, `$52:$54BD`, `$52:$5DCC`, `$52:$65E3`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ae7(h: &mut Home) {
    let mut pc: u16 = 0x4AE7;
    loop {
        match pc {
            0x4AE7 => {
                b52_5422(h);
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x4B30;
                    continue;
                }
                pc = 0x4AEE;
            }
            0x4AEE => {
                h.a = h.rd(0xDB8A);
                h.cp(0x7A);
                if h.zero {
                    pc = 0x4AFA;
                    continue;
                }
                pc = 0x4AF5;
            }
            0x4AF5 => {
                b52_65e3(h);
                pc = 0x4AFD;
                continue;
            }
            0x4AFA => {
                b52_5dcc(h);
                pc = 0x4AFD;
            }
            0x4AFD => {
                if !h.carry {
                    pc = 0x4B2A;
                    continue;
                }
                pc = 0x4AFF;
            }
            0x4AFF => {
                b52_5422(h);
                let v = h.rd(h.hl()) | (1 << 3);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB8A);
                h.cp(0x79);
                if h.zero {
                    pc = 0x4B1F;
                    continue;
                }
                pc = 0x4B0B;
            }
            0x4B0B => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBF3);
                b52_6ab8(h);
                h.a = 0x01;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0x00);
                h.a = h.rd(0xDB89);
                b52_5377(h);
                pc = 0x4B1F;
            }
            0x4B1F => {
                h.a = h.rd(0xDB8A);
                h.add(0x2F);
                h.h = h.a;
                h.l = h.a;
                b52_54bd(h);
                return;
            }
            0x4B2A => {
                h.a = 0xCA;
                b52_5469(h);
                return;
            }
            0x4B30 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4B34`: reads `$DB89`; calls `$52:$5422`, `$52:$545D`, `$52:$548D`, `$52:$54BD`, `$52:$65FF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4b34(h: &mut Home) {
    let mut pc: u16 = 0x4B34;
    loop {
        match pc {
            0x4B34 => {
                b52_5422(h);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x4B4C;
                    continue;
                }
                pc = 0x4B3B;
            }
            0x4B3B => {
                b52_65ff(h);
                if !h.carry {
                    pc = 0x4B50;
                    continue;
                }
                pc = 0x4B40;
            }
            0x4B40 => {
                b52_5422(h);
                let v = h.rd(h.hl()) | (1 << 2);
                h.wr(h.hl(), v);
                h.set_hl(0xABAB);
                b52_54bd(h);
                return;
            }
            0x4B4C => {
                b52_548d(h);
                return;
            }
            0x4B50 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB8B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 4);
                h.a = 0xC9;
                if h.zero {
                    pc = 0x4B64;
                    continue;
                }
                pc = 0x4B62;
            }
            0x4B62 => {
                h.a = 0xC1;
                pc = 0x4B64;
            }
            0x4B64 => {
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4B68`: reads `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$5422`, `$52:$5469`, `$52:$548D`, `$52:$54BD`, `$52:$65E3`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4b68(h: &mut Home) {
    let mut pc: u16 = 0x4B68;
    loop {
        match pc {
            0x4B68 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x4B88;
                    continue;
                }
                pc = 0x4B70;
            }
            0x4B70 => {
                b52_5422(h);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x4B88;
                    continue;
                }
                pc = 0x4B77;
            }
            0x4B77 => {
                b52_65e3(h);
                if !h.carry {
                    pc = 0x4B8C;
                    continue;
                }
                pc = 0x4B7C;
            }
            0x4B7C => {
                b52_5422(h);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                h.set_hl(0xAAAA);
                b52_54bd(h);
                return;
            }
            0x4B88 => {
                b52_548d(h);
                return;
            }
            0x4B8C => {
                h.a = 0xCA;
                b52_5469(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4B92`: reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4b92(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB08);
    h.call_out(0x2F6C);
    let v = h.rd(h.hl()) | (1 << 3);
    h.wr(h.hl(), v);
    b52_548d(h);
}

/// `$52:$4BA1`: writes `$D9ED`, `$D9EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ba1(h: &mut Home) {
    h.a = 0x03;
    h.wr(0xD9ED, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
}

/// `$52:$4BAB`: calls `$52:$5493`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4bab(h: &mut Home) {
    h.set_hl(0x530A);
    h.call_out(0x0010);
    h.set_hl(0xAEAE);
    b52_5493(h);
}

/// `$52:$4BB6`: writes `$D9ED`, `$D9EE`; calls `$52:$545D`, `$52:$5C51`, `$52:$6612`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4bb6(h: &mut Home) {
    let mut pc: u16 = 0x4BB6;
    loop {
        match pc {
            0x4BB6 => {
                b52_5c51(h);
                if !h.carry {
                    pc = 0x4BCA;
                    continue;
                }
                pc = 0x4BBB;
            }
            0x4BBB => {
                b52_6612(h);
                if !h.carry {
                    pc = 0x4BCA;
                    continue;
                }
                pc = 0x4BC0;
            }
            0x4BC0 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = 0x03;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x4BCA => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4BD0`: reads `$C899`, `$DB4C`, `$DB88`, `$DB8A`; writes `$DB89`; calls `$52:$545D`, `$52:$5475`, `$52:$5493`, `$52:$5559`, `$52:$6648`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4bd0(h: &mut Home) {
    let mut pc: u16 = 0x4BD0;
    loop {
        match pc {
            0x4BD0 => {
                b52_5559(h);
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
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x4C25;
                    continue;
                }
                pc = 0x4BE7;
            }
            0x4BE7 => {
                h.a = 0xC0;
                h.b = h.a;
                h.a = h.rd(0xC899);
                h.cp(h.b);
                if !h.carry {
                    pc = 0x4C2B;
                    continue;
                }
                pc = 0x4BF0;
            }
            0x4BF0 => {
                let v = h.rd(h.hl()) | (1 << 2);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB8A);
                b52_6648(h);
                h.a = h.rd(0xDB4C);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x00);
                h.a = h.rd(0xDB4C);
                h.set_hl(0xDC3C);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xDB8A);
                h.add(0x54);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB4C);
                h.wr(0xDB89, h.a);
                h.set_hl(0xAFAF);
                b52_5493(h);
                return;
            }
            0x4C25 => {
                h.a = 0xBB;
                b52_5475(h);
                return;
            }
            0x4C2B => {
                h.a = 0xCB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4C31`: writes `$D9ED`, `$D9EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4c31(h: &mut Home) {
    h.a = 0x03;
    h.wr(0xD9ED, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xD9EE, h.a);
}

/// `$52:$4C3B`: reads `$DB89`, `$DB8A`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4c3b(h: &mut Home) {
    let mut pc: u16 = 0x4C3B;
    loop {
        match pc {
            0x4C3B => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB8A);
                h.cp(0x8A);
                if h.zero {
                    pc = 0x4C6E;
                    continue;
                }
                pc = 0x4C4D;
            }
            0x4C4D => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x02);
                if h.zero {
                    pc = 0x4C5C;
                    continue;
                }
                pc = 0x4C56;
            }
            0x4C56 => {
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x4C3B;
                continue;
            }
            0x4C5C => {
                h.a = h.rd(0xDB89);
                h.rra();
                h.rra();
                h.and(0x01);
                h.set_hl(0xDB00);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                pc = 0x4C6E;
            }
            0x4C6E => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4C72`: reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4c72(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB08);
    h.call_out(0x2F6C);
    let v = h.rd(h.hl()) | (1 << 5);
    h.wr(h.hl(), v);
    b52_548d(h);
}

/// `$52:$4C81`: reads `$DB88`, `$DB8A`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4c81(h: &mut Home) {
    let mut pc: u16 = 0x4C81;
    loop {
        match pc {
            0x4C81 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(0xDB8A);
                h.cp(0x90);
                if h.zero {
                    pc = 0x4C9B;
                    continue;
                }
                pc = 0x4C91;
            }
            0x4C91 => {
                h.sub(0x8C);
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(h.b);
                h.wr(h.hl(), h.a);
                pc = 0x4CA1;
                continue;
            }
            0x4C9B => {
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(0x04);
                h.wr(h.hl(), h.a);
                pc = 0x4CA1;
            }
            0x4CA1 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4CA5`: reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ca5(h: &mut Home) {
    let mut pc: u16 = 0x4CA5;
    loop {
        match pc {
            0x4CA5 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x4CB1;
                    continue;
                }
                pc = 0x4CAC;
            }
            0x4CAC => {
                h.set_hl(0xDB01);
                pc = 0x4CB4;
                continue;
            }
            0x4CB1 => {
                h.set_hl(0xDB00);
                pc = 0x4CB4;
            }
            0x4CB4 => {
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4CD8;
                    continue;
                }
                pc = 0x4CB8;
            }
            0x4CB8 => {
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                h.a = 0x4A;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xDB88);
                h.and(0x03);
                h.rla_a();
                h.rla_a();
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.or(h.b);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 1);
                h.wr(h.hl(), v);
                pc = 0x4CD8;
            }
            0x4CD8 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4CDC`: reads `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$545D`, `$52:$548D`, `$52:$54D2`, `$52:$6692`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4cdc(h: &mut Home) {
    let mut pc: u16 = 0x4CDC;
    loop {
        match pc {
            0x4CDC => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x4D06;
                    continue;
                }
                pc = 0x4CE9;
            }
            0x4CE9 => {
                b52_6692(h);
                if !h.carry {
                    pc = 0x4D00;
                    continue;
                }
                pc = 0x4CEE;
            }
            0x4CEE => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                h.set_hl(0xB0B0);
                b52_54d2(h);
                return;
            }
            0x4D00 => {
                h.a = 0xB8;
                b52_545d(h);
                return;
            }
            0x4D06 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4D0A`: reads `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$5469`, `$52:$548D`, `$52:$54D2`, `$52:$669E`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4d0a(h: &mut Home) {
    let mut pc: u16 = 0x4D0A;
    loop {
        match pc {
            0x4D0A => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4D2E;
                    continue;
                }
                pc = 0x4D17;
            }
            0x4D17 => {
                b52_669e(h);
                if !h.carry {
                    pc = 0x4D32;
                    continue;
                }
                pc = 0x4D1C;
            }
            0x4D1C => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 7);
                h.wr(h.hl(), v);
                h.set_hl(0xB2B2);
                b52_54d2(h);
                return;
            }
            0x4D2E => {
                b52_548d(h);
                return;
            }
            0x4D32 => {
                h.a = 0xC9;
                b52_5469(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4D38`: reads `$DB5A`, `$DB5B`, `$DB5C`, `$DB5D`, `$DB88`; writes `$DB5A`, `$DB5B`, `$DB5C`, `$DB5D`; calls home routines `$00:$2F45`; calls `$52:$545D`, `$52:$5493`, `$52:$6AB8`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4d38(h: &mut Home) {
    let mut pc: u16 = 0x4D38;
    loop {
        match pc {
            0x4D38 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBB3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.wr(0xDB5A, h.a);
                h.a = h.b;
                h.wr(0xDB5B, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.l;
                h.wr(0xDB5C, h.a);
                h.a = h.h;
                h.wr(0xDB5D, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.call_out(0x2F45);
                if h.zero {
                    pc = 0x4D8C;
                    continue;
                }
                pc = 0x4D65;
            }
            0x4D65 => {
                h.set_bc(0x01F4);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(0xDB5A);
                h.c = h.a;
                h.a = h.rd(0xDB5B);
                h.b = h.a;
                h.call_out(0x2F45);
                if h.carry {
                    pc = 0x4D78;
                    continue;
                }
                pc = 0x4D76;
            }
            0x4D76 => {
                h.h = h.b;
                h.l = h.c;
                pc = 0x4D78;
            }
            0x4D78 => {
                h.a = h.rd(0xDB5C);
                h.c = h.a;
                h.a = h.rd(0xDB5D);
                h.b = h.a;
                h.a = h.l;
                h.wr(h.bc(), h.a);
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.h;
                h.wr(h.bc(), h.a);
                h.set_hl(0x8484);
                b52_5493(h);
                return;
            }
            0x4D8C => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4D92`: reads `$C899`, `$DB88`; writes `$D9ED`, `$D9EE`, `$D9EF`, `$DD72`; calls home routines `$00:$2F6C`; calls `$52:$545D`, `$52:$548D`, `$52:$5559`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4d92(h: &mut Home) {
    let mut pc: u16 = 0x4D92;
    loop {
        match pc {
            0x4D92 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x10);
                if !h.zero {
                    pc = 0x4DAA;
                    continue;
                }
                pc = 0x4DA0;
            }
            0x4DA0 => {
                h.a = h.rd(h.hl());
                h.and(0xCF);
                h.or(0x20);
                h.wr(h.hl(), h.a);
                b52_548d(h);
                return;
            }
            0x4DAA => {
                h.a = h.rd(h.hl());
                h.and(0xCF);
                h.wr(h.hl(), h.a);
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0x80);
                if h.carry {
                    pc = 0x4DE3;
                    continue;
                }
                pc = 0x4DB8;
            }
            0x4DB8 => {
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.b = 0x03;
                pc = 0x4DC8;
            }
            0x4DC8 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0x01);
                if h.zero {
                    pc = 0x4DD2;
                    continue;
                }
                pc = 0x4DCD;
            }
            0x4DCD => {
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4DC8;
                    continue;
                }
                pc = 0x4DD0;
            }
            0x4DD0 => {
                pc = 0x4DE3;
                continue;
            }
            0x4DD2 => {
                h.a = 0x04;
                h.wr(0xD9ED, h.a);
                h.wr(0xDD72, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EF, h.a);
                return;
            }
            0x4DE3 => {
                h.a = 0xCB;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4DE9`: reads `$C899`; writes `$D9ED`, `$D9EE`, `$D9EF`, `$DD72`; calls `$52:$545D`, `$52:$5559`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4de9(h: &mut Home) {
    let mut pc: u16 = 0x4DE9;
    loop {
        match pc {
            0x4DE9 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0x7F);
                if h.carry {
                    pc = 0x4DF9;
                    continue;
                }
                pc = 0x4DF3;
            }
            0x4DF3 => {
                h.a = 0xBB;
                b52_545d(h);
                return;
            }
            0x4DF9 => {
                h.a = 0x04;
                h.wr(0xD9ED, h.a);
                h.wr(0xDD72, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EF, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4E0A`: calls `$52:$548D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e0a(h: &mut Home) {
    b52_548d(h);
}

/// `$52:$4E0E`: calls `$52:$54BD`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e0e(h: &mut Home) {
    h.set_hl(0x9191);
    b52_54bd(h);
}

/// `$52:$4E15`: calls `$52:$54EA`, `$52:$6304`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e15(h: &mut Home) {
    b52_6304(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4E1F`: calls `$52:$54EA`, `$52:$6349`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e1f(h: &mut Home) {
    b52_6349(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4E29`: calls `$52:$54EA`, `$52:$633B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e29(h: &mut Home) {
    b52_633b(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4E33`: calls `$52:$54E7`, `$52:$66AC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e33(h: &mut Home) {
    b52_66ac(h);
    b52_54e7(h);
}

/// `$52:$4E3A`: reads `$DB88`; writes `$D9ED`; calls `$52:$548D`, `$52:$7242`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e3a(h: &mut Home) {
    let mut pc: u16 = 0x4E3A;
    loop {
        match pc {
            0x4E3A => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0xFF);
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x4E64;
                    continue;
                }
                pc = 0x4E4F;
            }
            0x4E4F => {
                h.and(0x03);
                h.set_hl(0xDC33);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.b);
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
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                b52_7242(h);
                pc = 0x4E64;
            }
            0x4E64 => {
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4E6D`: reads `$DB56`, `$DB57`; writes `$DB56`, `$DB57`; calls `$52:$519A`, `$52:$54EA`, `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e6d(h: &mut Home) {
    b52_519a(h);
    h.a = h.rd(0xDB56);
    h.l = h.a;
    h.a = h.rd(0xDB57);
    h.h = h.a;
    b52_6b43(h);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    h.set_hl(0xCA82);
    b52_54ea(h);
}

/// `$52:$4E8A`: reads `$C899`; calls `$52:$519A`, `$52:$545D`, `$52:$54EA`, `$52:$5559`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4e8a(h: &mut Home) {
    let mut pc: u16 = 0x4E8A;
    loop {
        match pc {
            0x4E8A => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0x40);
                if h.carry {
                    pc = 0x4E9E;
                    continue;
                }
                pc = 0x4E94;
            }
            0x4E94 => {
                b52_519a(h);
                h.set_hl(0xB682);
                b52_54ea(h);
                return;
            }
            0x4E9E => {
                h.a = 0xB6;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4EA4`: reads `$C899`; calls `$52:$519A`, `$52:$545D`, `$52:$54EA`, `$52:$5559`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ea4(h: &mut Home) {
    let mut pc: u16 = 0x4EA4;
    loop {
        match pc {
            0x4EA4 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0xC0);
                if h.carry {
                    pc = 0x4EB8;
                    continue;
                }
                pc = 0x4EAE;
            }
            0x4EAE => {
                b52_519a(h);
                h.set_hl(0xB682);
                b52_54ea(h);
                return;
            }
            0x4EB8 => {
                h.a = 0xB6;
                b52_545d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4EBE`: reads `$DB88`; writes `$DB89`; calls `$52:$519A`, `$52:$54EA`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ebe(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.wr(0xDB89, h.a);
    h.set_hl(0xDCED);
    b52_6ab8(h);
    h.a = h.rd(0xDB88);
    h.wr(h.hl(), h.a);
    b52_519a(h);
    h.set_hl(0xB682);
    b52_54ea(h);
}

/// `$52:$4ED8` (also entered at `$52:$4EE3`): reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$548D`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ed8(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB05);
    h.call_out(0x2F6C);
    let v = h.rd(h.hl()) | (1 << 2);
    h.wr(h.hl(), v);
    b52_548d(h);
}

/// `$52:$4EE3`: calls `$52:$548D`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ee3(h: &mut Home) {
    b52_548d(h);
}

/// `$52:$4EE7`: reads `$DB88`; calls home routines `$00:$2F6C`; calls `$52:$54A1`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ee7(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB02);
    h.call_out(0x2F6C);
    let v = h.rd(h.hl()) | (1 << 6);
    h.wr(h.hl(), v);
    h.set_hl(0xCF00);
    b52_54a1(h);
}

/// `$52:$4EF9`: the Vault service (`src/story.rs`); reads `$DB88`, `$DB89`, `$DB8A`; writes `$D9ED`, `$DB88`; calls `$52:$4E3A`, `$52:$54BD`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ef9(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4EF9;
    loop {
        match pc {
            0x4EF9 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB88);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xDB89);
                h.wr(0xDB88, h.a);
                b52_4e3a(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xDB88, h.a);
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                h.set_hl(0xE9E9);
                h.a = h.rd(0xDB8A);
                h.cp(0xA4);
                if h.zero {
                    pc = 0x4F28;
                    continue;
                }
                pc = 0x4F25;
            }
            0x4F25 => {
                h.set_hl(0x2929);
                pc = 0x4F28;
            }
            0x4F28 => {
                b52_54bd(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4F2C`: writes `$DB8A`; calls `$52:$44C4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4f2c(h: &mut Home) {
    h.a = 0x2F;
    h.wr(0xDB8A, h.a);
    b52_44c4(h);
}

/// `$52:$4F35`: reads `$DB88`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$548D`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4f35(h: &mut Home) {
    let mut pc: u16 = 0x4F35;
    loop {
        match pc {
            0x4F35 => {
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.c = h.a;
                h.b = 0x03;
                pc = 0x4F3D;
            }
            0x4F3D => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x4F4C;
                    continue;
                }
                pc = 0x4F43;
            }
            0x4F43 => {
                h.a = h.c;
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 3);
                h.wr(h.hl(), v);
                pc = 0x4F4C;
            }
            0x4F4C => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x4F3D;
                    continue;
                }
                pc = 0x4F50;
            }
            0x4F50 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4F54`: reads `$DB89`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$545D`, `$52:$548D`, `$52:$54D2`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4f54(h: &mut Home) {
    let mut pc: u16 = 0x4F54;
    loop {
        match pc {
            0x4F54 => {
                h.a = h.rd(0xDB89);
                h.c = h.a;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x4F7B;
                    continue;
                }
                pc = 0x4F5D;
            }
            0x4F5D => {
                h.a = h.c;
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x4F75;
                    continue;
                }
                pc = 0x4F68;
            }
            0x4F68 => {
                h.a = h.rd(h.hl());
                h.and(0x73);
                h.or(0x8C);
                h.wr(h.hl(), h.a);
                h.set_hl(0xCCCC);
                b52_54d2(h);
                return;
            }
            0x4F75 => {
                h.a = 0xBD;
                b52_545d(h);
                return;
            }
            0x4F7B => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4F7F`: reads `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$548D`, `$52:$54BD`, `$52:$6AB8`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4f7f(h: &mut Home) {
    let mut pc: u16 = 0x4F7F;
    loop {
        match pc {
            0x4F7F => {
                h.a = h.rd(0xDB89);
                h.c = h.a;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x4F9D;
                    continue;
                }
                pc = 0x4F88;
            }
            0x4F88 => {
                h.a = h.c;
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.or(v);
                if h.zero {
                    pc = 0x4F9D;
                    continue;
                }
                pc = 0x4F93;
            }
            0x4F93 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.set_hl(0x7272);
                b52_54bd(h);
                return;
            }
            0x4F9D => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4FA1`: reads `$DB88`; writes `$DB89`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$548D`, `$52:$54EA`, `$52:$66BA`, `$52:$6AB8`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4fa1(h: &mut Home) {
    let mut pc: u16 = 0x4FA1;
    loop {
        match pc {
            0x4FA1 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x4FC8;
                    continue;
                }
                pc = 0x4FB3;
            }
            0x4FB3 => {
                b52_66ba(h);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.set_hl(0xB682);
                b52_54ea(h);
                return;
            }
            0x4FC8 => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4FCC`: calls `$52:$5422`, `$52:$548D`, `$52:$54D2`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4fcc(h: &mut Home) {
    let mut pc: u16 = 0x4FCC;
    loop {
        match pc {
            0x4FCC => {
                b52_5422(h);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    pc = 0x4FDC;
                    continue;
                }
                pc = 0x4FD3;
            }
            0x4FD3 => {
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.set_hl(0xB5B5);
                b52_54d2(h);
                return;
            }
            0x4FDC => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$4FFC`: reads `$DB89`; calls home routines `$00:$2FE1`; calls `$52:$548D`, `$52:$54BD`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_4ffc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x4FFC;
    loop {
        match pc {
            0x4FFC => {
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:1", h);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x501B;
                    continue;
                }
                pc = 0x5011;
            }
            0x5011 => {
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.c);
                h.set_hl(0x7676);
                b52_54bd(h);
                return;
            }
            0x501B => {
                b52_548d(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$501F`: reads `$DB88`, `$DB89`, `$DD69`; writes `$D9EE`, `$DB56`, `$DB57`, `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$548D`, `$52:$54F8`, `$52:$6AB8`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_501f(h: &mut Home) {
    let mut pc: u16 = 0x501F;
    loop {
        match pc {
            0x501F => {
                h.a = h.rd(0xDD69);
                h.c = h.a;
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.cp(0x08);
                if !h.carry {
                    pc = 0x5066;
                    continue;
                }
                pc = 0x5028;
            }
            0x5028 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x506A;
                    continue;
                }
                pc = 0x5030;
            }
            0x5030 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.cp(0x01);
                if !h.zero {
                    pc = 0x5044;
                    continue;
                }
                pc = 0x5040;
            }
            0x5040 => {
                h.a = h.d;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5054;
                    continue;
                }
                pc = 0x5044;
            }
            0x5044 => {
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.e;
                h.wr(0xDB56, h.a);
                h.a = h.d;
                h.wr(0xDB57, h.a);
                h.set_hl(0x8585);
                b52_54f8(h);
                return;
            }
            0x5054 => {
                h.set_hl(0x0001);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.set_hl(0x8282);
                b52_54f8(h);
                return;
            }
            0x5066 => {
                b52_548d(h);
                return;
            }
            0x506A => {
                h.a = h.c;
                h.and(0x03);
                h.b = h.a;
                h.a = h.c;
                h.cp(0x04);
                if h.carry {
                    pc = 0x507B;
                    continue;
                }
                pc = 0x5073;
            }
            0x5073 => {
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.or(h.b);
                pc = 0x5083;
                continue;
            }
            0x507B => {
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.xor(0x04);
                h.or(h.b);
                pc = 0x5083;
            }
            0x5083 => {
                h.b = h.a;
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.wr(h.hl(), h.b);
                h.a = h.b;
                h.wr(0xDB89, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$50E2`: calls `$52:$50E9`, `$52:$6C23`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_50e2(h: &mut Home) {
    b52_6c23(h);
    b52_50e9(h);
}

/// `$52:$50E9`: reads `$DB56`, `$DB57`; calls home routines `$00:$0A7C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_50e9(h: &mut Home) {
    h.set_hl(0xC190);
    h.a = h.rd(0xDB56);
    h.c = h.a;
    h.a = h.rd(0xDB57);
    h.b = h.a;
    dispatch_home("decimal_bc_trim", h);
}

/// `$52:$5143`: reads `$DB89`; writes `$C822`, `$C823`, `$DB50`, `$DD6B`; calls home routines `$00:$1B2C`; calls `$52:$6B48`, `$52:$7FCB`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5143(h: &mut Home) {
    h.set_hl(0xC180);
    h.a = h.rd(0xDB89);
    h.wr(0xDB50, h.a);
    b52_6b48(h);
    b52_7fcb(h);
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    let v = h.a;
    let v = h.srl(v);
    h.a = v;
    h.xor(0x01);
    h.add(0xB6);
    h.l = h.a;
    h.h = 0x00;
    h.a = h.h;
    h.wr(0xC822, h.a);
    h.a = h.l;
    h.wr(0xC823, h.a);
    h.a = 0x00;
    h.wr(0xDD6B, h.a);
    h.set_hl(0xD9EF);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.a = 0x6F;
    h.call_out(0x1B2C);
}

/// `$52:$519A`: calls `$52:$60D7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_519a(h: &mut Home) {
    b52_60d7(h);
}

/// `$52:$519E`: reads `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_519e(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xDB56, h.a);
    h.a = 0x00;
    h.wr(0xDB57, h.a);
    h.a = h.rd(0xDB89);
    h.set_hl(0xDB02);
    h.call_out(0x2F6C);
    h.a = h.rd(h.hl());
}

/// `$52:$51DD`: calls home routines `$00:$2F6C`; calls `$52:$5213`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_51dd(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    st.push(h.bc());
    h.b = h.a;
    h.set_hl(0xDD1B);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), 0x00);
    h.a = h.b;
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
    h.a = h.b;
    h.set_hl(0xDC3C);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.c = h.rd(h.hl());
    b52_5213(h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$5213`: reads `$C863`; calls home routines `$00:$1577`, `$00:$1DE6`; calls `$52:$5257`; hands off to `$1577`, `$1DE6`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5213(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5213;
    loop {
        match pc {
            0x5213 => {
                b52_5257(h);
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.b;
                if h.zero {
                    pc = 0x5224;
                    continue;
                }
                pc = 0x521E;
            }
            0x521E => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x5256;
                    continue;
                }
                pc = 0x5222;
            }
            0x5222 => {
                pc = 0x522E;
                continue;
            }
            0x5224 => {
                h.cp(0x04);
                if h.carry {
                    pc = 0x5256;
                    continue;
                }
                pc = 0x5228;
            }
            0x5228 => {
                h.cp(0x07);
                if h.zero {
                    pc = 0x5256;
                    continue;
                }
                pc = 0x522C;
            }
            0x522C => {
                h.sub(0x04);
                pc = 0x522E;
            }
            0x522E => {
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
                pc = 0x5256;
            }
            0x5256 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5257`: reads `$C81D`; writes `$FF70`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5257(h: &mut Home) {
    let mut pc: u16 = 0x5257;
    loop {
        match pc {
            0x5257 => {
                h.a = h.rd(0xC81D);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x525C;
            }
            0x525C => {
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

/// `$52:$5270`: reads `$DD72`, `$DD73`; writes `$DD72`; calls home routines `$00:$2F45`; hands off to `$2F45`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5270(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5270;
    loop {
        match pc {
            0x5270 => {
                st.push(h.hl());
                h.wr(0xDD72, h.a);
                h.set_hl(0x5704);
                h.call_out(0x0010);
                h.a = h.rd(0xDD72);
                h.c = h.a;
                h.a = h.rd(0xDD73);
                h.b = h.a;
                h.set_hl(0x03E7);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x528B;
                    continue;
                }
                pc = 0x5288;
            }
            0x5288 => {
                h.set_bc(0x03E7);
                pc = 0x528B;
            }
            0x528B => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$528D`: reads `$DD72`, `$DD73`; writes `$DD72`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_528d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.wr(0xDD72, h.a);
    h.set_hl(0x5705);
    h.call_out(0x0010);
    h.a = h.rd(0xDD72);
    h.c = h.a;
    h.a = h.rd(0xDD73);
    h.b = h.a;
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$529F`: reads `$DD72`, `$DD73`; writes `$DD72`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_529f(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.wr(0xDD72, h.a);
    h.set_hl(0x5706);
    h.call_out(0x0010);
    h.a = h.rd(0xDD72);
    h.c = h.a;
    h.a = h.rd(0xDD73);
    h.b = h.a;
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$52B1`: reads `$DD72`, `$DD73`; writes `$DD72`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_52b1(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.wr(0xDD72, h.a);
    h.set_hl(0x5707);
    h.call_out(0x0010);
    h.a = h.rd(0xDD72);
    h.c = h.a;
    h.a = h.rd(0xDD73);
    h.b = h.a;
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$52C6`: reads `$DD72`, `$DD73`; writes `$DD72`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_52c6(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.wr(0xDD72, h.a);
    h.set_hl(0x5708);
    h.call_out(0x0010);
    h.a = h.rd(0xDD72);
    h.c = h.a;
    h.a = h.rd(0xDD73);
    h.b = h.a;
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$52D8`: reads `$C86C`, `$DA18`; writes `$DA12`, `$DA13`, `$DA31`; calls home routines `$00:$2229`; calls `$52:$6AB1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_52d8(h: &mut Home) {
    let mut pc: u16 = 0x52D8;
    loop {
        match pc {
            0x52D8 => {
                h.b = h.a;
                h.cp(0x03);
                if h.carry {
                    pc = 0x530D;
                    continue;
                }
                pc = 0x52DD;
            }
            0x52DD => {
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x5315;
                    continue;
                }
                pc = 0x52E3;
            }
            0x52E3 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                h.a = h.b;
                if !h.zero {
                    pc = 0x530D;
                    continue;
                }
                pc = 0x52EA;
            }
            0x52EA => {
                h.and(0x03);
                h.set_hl(0xDA03);
                b52_6ab1(h);
                pc = 0x52F2;
            }
            0x52F2 => {
                h.a = h.l;
                h.wr(0xDA12, h.a);
                h.a = h.h;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1401);
                h.call_out(0x0010);
                h.a = h.rd(0xDA18);
                h.wr(0xDA31, h.a);
                h.set_hl(0x0301);
                h.call_out(0x0010);
                h.set_hl(0xDA42);
                pc = 0x5324;
                continue;
            }
            0x530D => {
                h.set_hl(0xCB29);
                dispatch_home("monster_record", h);
                pc = 0x5324;
                continue;
            }
            0x5315 => {
                h.a = h.b;
                h.set_hl(0xDC3C);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x01;
                pc = 0x52F2;
                continue;
            }
            0x5324 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5325`: reads `$C86C`; writes `$DA12`, `$DA13`; calls home routines `$00:$2229`; calls `$52:$6AB1`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5325(h: &mut Home) {
    let mut pc: u16 = 0x5325;
    loop {
        match pc {
            0x5325 => {
                h.b = h.a;
                h.cp(0x03);
                if h.carry {
                    pc = 0x5352;
                    continue;
                }
                pc = 0x532A;
            }
            0x532A => {
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x535C;
                    continue;
                }
                pc = 0x5330;
            }
            0x5330 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                h.a = h.b;
                if !h.zero {
                    pc = 0x5352;
                    continue;
                }
                pc = 0x5337;
            }
            0x5337 => {
                h.sub(0x04);
                h.set_hl(0xDA03);
                b52_6ab1(h);
                pc = 0x533F;
            }
            0x533F => {
                h.a = h.l;
                h.wr(0xDA12, h.a);
                h.a = h.h;
                h.wr(0xDA13, h.a);
                h.set_hl(0x1401);
                h.call_out(0x0010);
                h.set_hl(0xDA2D);
                h.b = 0x04;
                pc = 0x536B;
                continue;
            }
            0x5352 => {
                h.set_hl(0xCAEA);
                dispatch_home("monster_record", h);
                h.b = 0x08;
                pc = 0x536B;
                continue;
            }
            0x535C => {
                h.a = h.b;
                h.set_hl(0xDC3C);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x01;
                pc = 0x533F;
                continue;
            }
            0x536B => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$536C`: calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_536c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.set_hl(0xDB08);
    h.call_out(0x2F6C);
    let v = h.rd(h.hl()) | (1 << 6);
    h.wr(h.hl(), v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$5377`: calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5377(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.set_hl(0xDB08);
    h.call_out(0x2F6C);
    let v = h.rd(h.hl()) | (1 << 7);
    h.wr(h.hl(), v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$5382`: calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5382(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.set_hl(0xDB08);
    h.call_out(0x2F6C);
    h.a = h.rd(h.hl());
    h.or(0xC0);
    h.wr(h.hl(), h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$5422`: reads `$DB89`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5422(h: &mut Home) {
    h.a = h.rd(0xDB89);
    h.set_hl(0xDB05);
    h.call_out(0x2F6C);
}

/// `$52:$545D`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_545d(h: &mut Home) {
    h.wr(0xDD70, h.a);
    h.wr(0xDD71, h.a);
    h.a = 0x80;
    h.wr(0xDD6F, h.a);
}

/// `$52:$5469`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5469(h: &mut Home) {
    h.wr(0xDD70, h.a);
    h.wr(0xDD71, h.a);
    h.a = 0x88;
    h.wr(0xDD6F, h.a);
}

/// `$52:$5475`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5475(h: &mut Home) {
    h.wr(0xDD70, h.a);
    h.wr(0xDD71, h.a);
    h.a = 0x84;
    h.wr(0xDD6F, h.a);
}

/// `$52:$5481`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5481(h: &mut Home) {
    h.wr(0xDD70, h.a);
    h.wr(0xDD71, h.a);
    h.a = 0x93;
    h.wr(0xDD6F, h.a);
}

/// `$52:$548D`: writes `$DD6F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_548d(h: &mut Home) {
    h.a = 0x40;
    h.wr(0xDD6F, h.a);
}

/// `$52:$5493`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5493(h: &mut Home) {
    h.a = 0x90;
    h.wr(0xDD6F, h.a);
    h.a = h.l;
    h.wr(0xDD70, h.a);
    h.a = h.h;
    h.wr(0xDD71, h.a);
}

/// `$52:$54A1`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_54a1(h: &mut Home) {
    h.a = 0xD0;
    h.wr(0xDD6F, h.a);
    h.a = h.l;
    h.wr(0xDD70, h.a);
    h.a = h.h;
    h.wr(0xDD71, h.a);
}

/// `$52:$54AF`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_54af(h: &mut Home) {
    h.a = 0x98;
    h.wr(0xDD6F, h.a);
    h.a = h.l;
    h.wr(0xDD70, h.a);
    h.a = h.h;
    h.wr(0xDD71, h.a);
}

/// `$52:$54BD`: writes `$DB56`, `$DB57`, `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_54bd(h: &mut Home) {
    h.a = 0x90;
    h.wr(0xDD6F, h.a);
    h.a = h.l;
    h.wr(0xDD70, h.a);
    h.a = h.h;
    h.wr(0xDD71, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDB56, h.a);
    h.wr(0xDB57, h.a);
}

/// `$52:$54D2`: writes `$DB56`, `$DB57`, `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_54d2(h: &mut Home) {
    h.a = 0x98;
    h.wr(0xDD6F, h.a);
    h.a = h.l;
    h.wr(0xDD70, h.a);
    h.a = h.h;
    h.wr(0xDD71, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xDB56, h.a);
    h.wr(0xDB57, h.a);
}

/// `$52:$54E7` (also entered at `$52:$54EA`): writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_54e7(h: &mut Home) {
    h.set_hl(0xB882);
    h.a = 0xA8;
    h.wr(0xDD6F, h.a);
    h.a = h.l;
    h.wr(0xDD70, h.a);
    h.a = h.h;
    h.wr(0xDD71, h.a);
}

/// `$52:$54EA`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_54ea(h: &mut Home) {
    h.a = 0xA8;
    h.wr(0xDD6F, h.a);
    h.a = h.l;
    h.wr(0xDD70, h.a);
    h.a = h.h;
    h.wr(0xDD71, h.a);
}

/// `$52:$54F8`: writes `$DD6F`, `$DD70`, `$DD71`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_54f8(h: &mut Home) {
    h.a = 0xA0;
    h.wr(0xDD6F, h.a);
    h.a = h.l;
    h.wr(0xDD70, h.a);
    h.a = h.h;
    h.wr(0xDD71, h.a);
}

/// `$52:$5506`: reads `$C86C`, `$DB88`; calls home routines `$00:$2FA5`; calls `$52:$5493`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5506(h: &mut Home) {
    let mut pc: u16 = 0x5506;
    loop {
        match pc {
            0x5506 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x5512;
                    continue;
                }
                pc = 0x550D;
            }
            0x550D => {
                h.set_bc(0x0300);
                pc = 0x551B;
                continue;
            }
            0x5512 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x5532;
                    continue;
                }
                pc = 0x5518;
            }
            0x5518 => {
                h.set_bc(0x0304);
                pc = 0x551B;
            }
            0x551B => {
                h.d = 0x00;
                pc = 0x551D;
            }
            0x551D => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x5524;
                    continue;
                }
                pc = 0x5523;
            }
            0x5523 => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                pc = 0x5524;
            }
            0x5524 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x551D;
                    continue;
                }
                pc = 0x5528;
            }
            0x5528 => {
                h.a = h.d;
                h.cp(0x01);
                if h.zero {
                    pc = 0x5532;
                    continue;
                }
                pc = 0x552D;
            }
            0x552D => {
                h.set_hl(0x9393);
                pc = 0x5535;
                continue;
            }
            0x5532 => {
                h.set_hl(0x9494);
                pc = 0x5535;
            }
            0x5535 => {
                b52_5493(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5539`: reads `$DB56`, `$DB57`, `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F6C`; calls `$52:$6B43`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5539(h: &mut Home) {
    let mut pc: u16 = 0x5539;
    loop {
        match pc {
            0x5539 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB04);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    return;
                }
                pc = 0x5545;
            }
            0x5545 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6b43(h);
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

/// `$52:$5559`: reads `$C1ED`, `$C1EE`, `$C86C`, `$C899`, `$C89A`; writes `$C1ED`, `$C1EE`, `$C899`, `$C89A`; calls home routines `$00:$12D0`; hands off to `$12D0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5559(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5559;
    loop {
        match pc {
            0x5559 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x5563;
                    continue;
                }
                pc = 0x555F;
            }
            0x555F => {
                h.call_out(0x12D0);
                return;
            }
            0x5563 => {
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

/// `$52:$5589`: reads `$DB77`, `$DB78`, `$DB89`; writes `$C822`, `$C823`, `$DB4C`, `$DB4D`, `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$55C0`, `$52:$6AB1`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5589(h: &mut Home) {
    let mut pc: u16 = 0x5589;
    loop {
        match pc {
            0x5589 => {
                h.a = 0x00;
                h.wr(0xDB4D, h.a);
                h.a = h.rd(0xDB77);
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB78);
                h.wr(0xDB4C, h.a);
                h.sub(0xB0);
                h.set_hl(0x55C1);
                b52_6ab1(h);
                h.a = h.rd(0xDB78);
                h.cp(0xBB);
                h.a = h.rd(0xDB89);
                if h.zero {
                    pc = 0x55B1;
                    continue;
                }
                pc = 0x55AC;
            }
            0x55AC => {
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x55B5;
                    continue;
                }
                pc = 0x55B1;
            }
            0x55B1 => {
                b52_55c0(h);
                return;
            }
            0x55B5 => {
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.a = 0xBF;
                h.wr(0xC823, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$55C0`: calls `$52:$5671`, `$52:$5672`, `$52:$577A`, `$52:$584D`, `$52:$5872`, `$52:$5897`, `$52:$58BC`, `$52:$58DE` ....
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_55c0(h: &mut Home) {
    match h.hl() {
        0x5671 => {
            b52_5671(h);
        }
        0x5672 => {
            b52_5672(h);
        }
        0x577A => {
            b52_577a(h);
        }
        0x584D => {
            b52_584d(h);
        }
        0x5872 => {
            b52_5872(h);
        }
        0x5897 => {
            b52_5897(h);
        }
        0x58BC => {
            b52_58bc(h);
        }
        0x58DE => {
            b52_58de(h);
        }
        0x5903 => {
            b52_5903(h);
        }
        0x5940 => {
            b52_5940(h);
        }
        0x59B8 => {
            b52_59b8(h);
        }
        0x5A03 => {
            b52_5a03(h);
        }
        0x5A1B => {
            b52_5a1b(h);
        }
        0x5A33 => {
            b52_5a33(h);
        }
        0x5A6A => {
            b52_5a6a(h);
        }
        0x5A82 => {
            b52_5a82(h);
        }
        0x5A9A => {
            b52_5a9a(h);
        }
        _ => h.call_out(h.hl()),
    }
}

/// `$52:$560B` (also entered at `$52:$561B`): reads `$DB55`, `$DB78`; writes `$C822`, `$C823`, `$DB55`, `$DB8A`, `$DD6B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_560b(h: &mut Home) {
    let mut pc: u16 = 0x560B;
    loop {
        match pc {
            0x560B => {
                h.a = h.rd(0xDB78);
                h.cp(0xB3);
                if h.zero {
                    pc = 0x5616;
                    continue;
                }
                pc = 0x5612;
            }
            0x5612 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB8A, h.a);
                pc = 0x5616;
            }
            0x5616 => {
                h.a = 0xBB;
                h.wr(0xDB55, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDB55);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xDD6B, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$561B`: reads `$DB55`; writes `$C822`, `$C823`, `$DD6B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_561b(h: &mut Home) {
    h.a = 0x00;
    h.wr(0xC822, h.a);
    h.a = h.rd(0xDB55);
    h.wr(0xC823, h.a);
    h.a = 0x00;
    h.wr(0xDD6B, h.a);
}

/// `$52:$562C`: reads `$DB55`, `$DB78`, `$DB89`; writes `$C822`, `$C823`, `$DB8A`, `$DD6B`; calls home routines `$00:$0C80`; calls `$52:$6C23`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_562c(h: &mut Home) {
    let mut pc: u16 = 0x562C;
    loop {
        match pc {
            0x562C => {
                h.a = 0x01;
                h.wr(0xDB8A, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0x5004);
                h.call_out(0x0010);
                b52_6c23(h);
                h.set_de(0xCA42);
                h.set_hl(0xC1A0);
                h.call_out(0x0C80);
                h.a = h.rd(0xDB78);
                h.cp(0xC2);
                if h.carry {
                    pc = 0x565A;
                    continue;
                }
                pc = 0x564B;
            }
            0x564B => {
                h.cp(0xC7);
                if !h.carry {
                    pc = 0x565A;
                    continue;
                }
                pc = 0x564F;
            }
            0x564F => {
                h.set_hl(0x5809);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xC822, h.a);
                pc = 0x5665;
                continue;
            }
            0x565A => {
                h.a = h.rd(0xDB55);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                pc = 0x5665;
            }
            0x5665 => {
                h.a = h.rd(0xDB78);
                h.wr(0xDB8A, h.a);
                h.a = 0x01;
                h.wr(0xDD6B, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5671`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5671(_h: &mut Home) {}

/// `$52:$5672` (also entered at `$52:$560B`, `$52:$561B`): reads `$DB4C`, `$DB4D`, `$DB55`, `$DB5A`, `$DB5B`, `$DB78`, `$DB89`, `$DD69`; writes `$C822`, `$C823`, `$DB4E`, `$DB55`, `$DB5A`, `$DB5B`, `$DB8A`, `$DD6B`; calls home routines `$00:$2F45`, `$00:$2FA5`, `$00:$2FDA`, `$00:$2FE8`; calls `$52:$562C`, `$52:$5BC4`, `$52:$5BD1`, `$52:$679C`, `$52:$69EF`, `$52:$6AB8`, `$52:$6B32`; hands off to `$2F45`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5672(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5672;
    loop {
        match pc {
            0x560B => {
                h.a = h.rd(0xDB78);
                h.cp(0xB3);
                if h.zero {
                    pc = 0x5616;
                    continue;
                }
                pc = 0x5612;
            }
            0x5612 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB8A, h.a);
                pc = 0x5616;
            }
            0x5616 => {
                h.a = 0xBB;
                h.wr(0xDB55, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDB55);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xDD6B, h.a);
                return;
            }
            0x5672 => {
                h.a = h.rd(0xDB78);
                h.cp(0xB3);
                if !h.zero {
                    pc = 0x56CE;
                    continue;
                }
                pc = 0x5679;
            }
            0x5679 => {
                h.set_hl(0xDD69);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD69);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x5684;
            }
            0x5684 => {
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.c = h.a;
                h.b = 0x03;
                pc = 0x568C;
            }
            0x568C => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x5698;
                    continue;
                }
                pc = 0x5692;
            }
            0x5692 => {
                h.a = h.c;
                b52_69ef(h);
                if !h.zero {
                    pc = 0x56A3;
                    continue;
                }
                pc = 0x5698;
            }
            0x5698 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x568C;
                    continue;
                }
                pc = 0x569C;
            }
            0x569C => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB8A, h.a);
                pc = 0x5616;
                continue;
            }
            0x56A3 => {
                h.a = h.rd(0xDB89);
                b52_69ef(h);
                if h.zero {
                    pc = 0x560B;
                    continue;
                }
                pc = 0x56AC;
            }
            0x56AC => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:0", h);
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                pc = 0x5733;
                continue;
            }
            0x56CE => {
                h.a = h.rd(0xDB89);
                b52_69ef(h);
                if h.zero {
                    pc = 0x560B;
                    continue;
                }
                pc = 0x56D7;
            }
            0x56D7 => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                if h.carry {
                    pc = 0x56E5;
                    continue;
                }
                pc = 0x56DE;
            }
            0x56DE => {
                h.a = 0x0F;
                h.wr(0xDB4E, h.a);
                pc = 0x56EA;
                continue;
            }
            0x56E5 => {
                h.a = 0x0B;
                h.wr(0xDB4E, h.a);
                pc = 0x56EA;
            }
            0x56EA => {
                h.set_hl(0x5401);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.l = h.a;
                h.a = h.rd(0xDB4D);
                h.h = h.a;
                b52_679c(h);
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:2", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.bc();
                h.add_hl(v);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:0", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x5733;
                    continue;
                }
                pc = 0x5717;
            }
            0x5717 => {
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.rd(0xDB5A);
                h.l = h.a;
                h.a = h.rd(0xDB5B);
                h.h = h.a;
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                pc = 0x5733;
            }
            0x5733 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.a = h.rd(0xDB5A);
                h.c = h.a;
                h.a = h.rd(0xDB5B);
                h.b = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.b = h.h;
                h.c = h.l;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.rd(0xDB5A);
                h.l = h.a;
                h.a = h.rd(0xDB5B);
                h.h = h.a;
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5766;
                    continue;
                }
                pc = 0x575E;
            }
            0x575E => {
                h.b = h.h;
                h.c = h.l;
                b52_6b32(h);
                b52_5bd1(h);
                pc = 0x5766;
            }
            0x5766 => {
                h.a = 0x84;
                h.wr(0xDB55, h.a);
                b52_562c(h);
                b52_5bc4(h);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xDD6B, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$577A` (also entered at `$52:$560B`, `$52:$561B`): reads `$DB4C`, `$DB4D`, `$DB55`, `$DB5A`, `$DB5B`, `$DB78`, `$DB89`; writes `$C822`, `$C823`, `$DB4E`, `$DB55`, `$DB5A`, `$DB5B`, `$DB8A`, `$DD6B`; calls home routines `$00:$2F45`, `$00:$2FE1`, `$00:$2FEF`; calls `$52:$562C`, `$52:$5BC4`, `$52:$5BD1`, `$52:$679C`, `$52:$6A01`, `$52:$6AB8`; hands off to `$2F45`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_577a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x577A;
    loop {
        match pc {
            0x560B => {
                h.a = h.rd(0xDB78);
                h.cp(0xB3);
                if h.zero {
                    pc = 0x5616;
                    continue;
                }
                pc = 0x5612;
            }
            0x5612 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB8A, h.a);
                pc = 0x5616;
            }
            0x5616 => {
                h.a = 0xBB;
                h.wr(0xDB55, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDB55);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xDD6B, h.a);
                return;
            }
            0x577A => {
                h.a = h.rd(0xDB78);
                h.cp(0xB5);
                if !h.zero {
                    pc = 0x57AC;
                    continue;
                }
                pc = 0x5781;
            }
            0x5781 => {
                h.a = h.rd(0xDB89);
                b52_6a01(h);
                if h.zero {
                    pc = 0x560B;
                    continue;
                }
                pc = 0x578A;
            }
            0x578A => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:1", h);
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                pc = 0x5811;
                continue;
            }
            0x57AC => {
                h.a = h.rd(0xDB89);
                b52_6a01(h);
                if h.zero {
                    pc = 0x560B;
                    continue;
                }
                pc = 0x57B5;
            }
            0x57B5 => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                if h.carry {
                    pc = 0x57C3;
                    continue;
                }
                pc = 0x57BC;
            }
            0x57BC => {
                h.a = 0x10;
                h.wr(0xDB4E, h.a);
                pc = 0x57C8;
                continue;
            }
            0x57C3 => {
                h.a = 0x0B;
                h.wr(0xDB4E, h.a);
                pc = 0x57C8;
            }
            0x57C8 => {
                h.set_hl(0x5401);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.l = h.a;
                h.a = h.rd(0xDB4D);
                h.h = h.a;
                b52_679c(h);
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:3", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = h.bc();
                h.add_hl(v);
                st.push(h.hl());
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:1", h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x5811;
                    continue;
                }
                pc = 0x57F5;
            }
            0x57F5 => {
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                h.a = h.rd(0xDB5A);
                h.l = h.a;
                h.a = h.rd(0xDB5B);
                h.h = h.a;
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                pc = 0x5811;
            }
            0x5811 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.a = h.rd(0xDB5A);
                h.c = h.a;
                h.a = h.rd(0xDB5B);
                h.b = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.b = h.h;
                h.c = h.l;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.rd(0xDB5A);
                h.l = h.a;
                h.a = h.rd(0xDB5B);
                h.h = h.a;
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5841;
                    continue;
                }
                pc = 0x583C;
            }
            0x583C => {
                h.b = h.h;
                h.c = h.l;
                b52_5bd1(h);
                pc = 0x5841;
            }
            0x5841 => {
                h.a = 0x76;
                h.wr(0xDB55, h.a);
                b52_562c(h);
                b52_5bc4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$584D`: reads `$DB89`; writes `$DB55`; calls home routines `$00:$2F6C`; calls `$52:$562C`, `$52:$5BAA`, `$52:$5BB9`, `$52:$5BC4`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_584d(h: &mut Home) {
    let mut pc: u16 = 0x584D;
    loop {
        match pc {
            0x584D => {
                h.a = 0x9C;
                h.wr(0xDB55, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if !h.zero {
                    pc = 0x5864;
                    continue;
                }
                pc = 0x5860;
            }
            0x5860 => {
                b52_5bb9(h);
                return;
            }
            0x5864 => {
                h.a = h.rd(h.hl());
                h.and(0xFC);
                h.wr(h.hl(), h.a);
                b52_5baa(h);
                b52_562c(h);
                b52_5bc4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5872`: reads `$DB89`; writes `$DB55`; calls home routines `$00:$2F6C`; calls `$52:$562C`, `$52:$5BB9`, `$52:$5BC4`, `$52:$6B0B`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5872(h: &mut Home) {
    let mut pc: u16 = 0x5872;
    loop {
        match pc {
            0x5872 => {
                h.a = 0x9D;
                h.wr(0xDB55, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x40);
                if !h.zero {
                    pc = 0x5889;
                    continue;
                }
                pc = 0x5885;
            }
            0x5885 => {
                b52_5bb9(h);
                return;
            }
            0x5889 => {
                b52_6b0b(h);
                h.a = h.rd(h.hl());
                h.and(0xBF);
                h.wr(h.hl(), h.a);
                b52_562c(h);
                b52_5bc4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5897`: reads `$DB89`; writes `$DB55`; calls home routines `$00:$2F6C`; calls `$52:$562C`, `$52:$5BB9`, `$52:$5BC4`, `$52:$6B0B`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5897(h: &mut Home) {
    let mut pc: u16 = 0x5897;
    loop {
        match pc {
            0x5897 => {
                h.a = 0xDC;
                h.wr(0xDB55, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x10);
                if !h.zero {
                    pc = 0x58AE;
                    continue;
                }
                pc = 0x58AA;
            }
            0x58AA => {
                b52_5bb9(h);
                return;
            }
            0x58AE => {
                b52_6b0b(h);
                h.a = h.rd(h.hl());
                h.and(0xEF);
                h.wr(h.hl(), h.a);
                b52_562c(h);
                b52_5bc4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$58BC`: reads `$DB89`; writes `$DB55`; calls home routines `$00:$2F6C`; calls `$52:$562C`, `$52:$5BB9`, `$52:$5BC4`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_58bc(h: &mut Home) {
    let mut pc: u16 = 0x58BC;
    loop {
        match pc {
            0x58BC => {
                h.a = 0x9F;
                h.wr(0xDB55, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x20);
                if !h.zero {
                    pc = 0x58D3;
                    continue;
                }
                pc = 0x58CF;
            }
            0x58CF => {
                b52_5bb9(h);
                return;
            }
            0x58D3 => {
                h.a = h.rd(h.hl());
                h.and(0xDF);
                h.wr(h.hl(), h.a);
                b52_562c(h);
                b52_5bc4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$58DE`: reads `$DB89`; writes `$DB55`; calls home routines `$00:$2F6C`; calls `$52:$562C`, `$52:$5BB9`, `$52:$5BC4`, `$52:$6B0B`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_58de(h: &mut Home) {
    let mut pc: u16 = 0x58DE;
    loop {
        match pc {
            0x58DE => {
                h.a = 0xDB;
                h.wr(0xDB55, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x8C);
                if !h.zero {
                    pc = 0x58F5;
                    continue;
                }
                pc = 0x58F1;
            }
            0x58F1 => {
                b52_5bb9(h);
                return;
            }
            0x58F5 => {
                b52_6b0b(h);
                h.a = h.rd(h.hl());
                h.and(0x73);
                h.wr(h.hl(), h.a);
                b52_562c(h);
                b52_5bc4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5903`: reads `$DB77`; writes `$DB4C`, `$DB55`; calls home routines `$00:$2FA5`; calls `$52:$51DD`, `$52:$562C`, `$52:$5BB9`, `$52:$6AB8`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5903(h: &mut Home) {
    let mut pc: u16 = 0x5903;
    loop {
        match pc {
            0x5903 => {
                h.a = h.rd(0xDB77);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x593C;
                    continue;
                }
                pc = 0x590B;
            }
            0x590B => {
                if h.zero {
                    pc = 0x593C;
                    continue;
                }
                pc = 0x590D;
            }
            0x590D => {
                h.a = h.rd(0xDB77);
                h.wr(0xDB4C, h.a);
                h.set_hl(0x510A);
                h.call_out(0x0010);
                h.a = h.rd(0xDB77);
                h.b = h.a;
                b52_51dd(h);
                h.a = h.b;
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.d = h.h;
                h.e = h.l;
                h.a = h.b;
                h.set_hl(0xDBB3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.a = 0x9E;
                h.wr(0xDB55, h.a);
                b52_562c(h);
                return;
            }
            0x593C => {
                b52_5bb9(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5940`: reads `$C899`, `$C89A`, `$DB4C`, `$DB4D`, `$DB77`; writes `$DA33`, `$DB4E`, `$DB8A`; calls home routines `$00:$2F45`; calls `$52:$562C`, `$52:$6AB8`; hands off to `$2F45`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5940(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5940;
    loop {
        match pc {
            0x5940 => {
                h.a = 0x01;
                h.wr(0xDB8A, h.a);
                h.a = h.rd(0xDB77);
                h.cp(0x04);
                if h.carry {
                    pc = 0x5984;
                    continue;
                }
                pc = 0x594C;
            }
            0x594C => {
                h.sub(0x04);
                h.set_hl(0xDB83);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                st.push(h.hl());
                h.a = 0x0F;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5401);
                h.call_out(0x0010);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.a = h.rd(0xDB4C);
                h.c = h.a;
                h.a = h.rd(0xDB4D);
                h.b = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = h.bc();
                h.add_hl(v);
                h.set_bc(0x0640);
                h.call_out(0x2F45);
                h.b = h.h;
                h.c = h.l;
                if h.carry {
                    pc = 0x597E;
                    continue;
                }
                pc = 0x597B;
            }
            0x597B => {
                h.set_bc(0x0640);
                pc = 0x597E;
            }
            0x597E => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                pc = 0x59B0;
                continue;
            }
            0x5984 => {
                h.set_hl(0xDC23);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                st.push(h.hl());
                h.a = 0x0B;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5401);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(0xDB4C);
                h.c = h.a;
                h.a = h.rd(0xDB4D);
                h.b = h.a;
                h.a = h.l;
                h.sub(h.c);
                h.c = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.b = h.a;
                if !h.carry {
                    pc = 0x59AC;
                    continue;
                }
                pc = 0x59A9;
            }
            0x59A9 => {
                h.set_bc(0x0000);
                pc = 0x59AC;
            }
            0x59AC => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                pc = 0x59B0;
            }
            0x59B0 => {
                b52_562c(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA33, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$59B8`: reads `$DB77`; writes `$DA33`, `$DB8A`; calls home routines `$00:$2F45`; calls `$52:$562C`, `$52:$6AB8`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_59b8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x59B8;
    loop {
        match pc {
            0x59B8 => {
                h.a = 0x01;
                h.wr(0xDB8A, h.a);
                h.a = h.rd(0xDB77);
                h.cp(0x04);
                if h.carry {
                    pc = 0x59E0;
                    continue;
                }
                pc = 0x59C4;
            }
            0x59C4 => {
                h.sub(0x04);
                h.set_hl(0xDB83);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.set_bc(0x0005);
                let v = h.bc();
                h.add_hl(v);
                h.set_bc(0x0400);
                h.call_out(0x2F45);
                h.b = h.h;
                h.c = h.l;
                if h.carry {
                    pc = 0x59F7;
                    continue;
                }
                pc = 0x59DB;
            }
            0x59DB => {
                h.set_bc(0x0400);
                pc = 0x59F7;
                continue;
            }
            0x59E0 => {
                h.set_hl(0xDC23);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.sub(0x05);
                h.l = h.a;
                h.a = h.h;
                h.sbc(0x00);
                h.h = h.a;
                h.b = h.h;
                h.c = h.l;
                if !h.carry {
                    pc = 0x59F7;
                    continue;
                }
                pc = 0x59F4;
            }
            0x59F4 => {
                h.set_bc(0x0000);
                pc = 0x59F7;
            }
            0x59F7 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                b52_562c(h);
                let v = h.a;
                h.xor(v);
                h.wr(0xDA33, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5A03`: reads `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$5AB2`, `$52:$5AD4`, `$52:$6756`, `$52:$67C0`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5a03(h: &mut Home) {
    let mut pc: u16 = 0x5A03;
    loop {
        match pc {
            0x5A03 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x5A0A;
            }
            0x5A0A => {
                b52_5ab2(h);
                b52_67c0(h);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x03);
                b52_6756(h);
                b52_5ad4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5A1B`: reads `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$5AB2`, `$52:$5AD4`, `$52:$6756`, `$52:$67C0`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5a1b(h: &mut Home) {
    let mut pc: u16 = 0x5A1B;
    loop {
        match pc {
            0x5A1B => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x5A22;
            }
            0x5A22 => {
                b52_5ab2(h);
                b52_67c0(h);
                h.rlca();
                h.rlca();
                h.and(0x03);
                b52_6756(h);
                b52_5ad4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5A33`: reads `$DB77`, `$DB89`; writes `$DB55`, `$DB8A`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$562C`, `$52:$5B9E`, `$52:$5CBC`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5a33(h: &mut Home) {
    let mut pc: u16 = 0x5A33;
    loop {
        match pc {
            0x5A33 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x5A3A;
            }
            0x5A3A => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if !h.zero {
                    return;
                }
                pc = 0x5A46;
            }
            0x5A46 => {
                b52_5cbc(h);
                if !h.carry {
                    pc = 0x5A62;
                    continue;
                }
                pc = 0x5A4B;
            }
            0x5A4B => {
                h.a = 0x01;
                h.wr(0xDB8A, h.a);
                h.a = h.rd(0xDB77);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = 0x88;
                h.wr(0xDB55, h.a);
                pc = 0x5A66;
                continue;
            }
            0x5A62 => {
                b52_5b9e(h);
                return;
            }
            0x5A66 => {
                b52_562c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5A6A`: reads `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$5AB2`, `$52:$5AD4`, `$52:$6756`, `$52:$67BB`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5a6a(h: &mut Home) {
    let mut pc: u16 = 0x5A6A;
    loop {
        match pc {
            0x5A6A => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x5A71;
            }
            0x5A71 => {
                b52_5ab2(h);
                b52_67bb(h);
                h.rrca();
                h.rrca();
                h.and(0x03);
                b52_6756(h);
                b52_5ad4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5A82`: reads `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$5AB2`, `$52:$5AD4`, `$52:$6756`, `$52:$67CF`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5a82(h: &mut Home) {
    let mut pc: u16 = 0x5A82;
    loop {
        match pc {
            0x5A82 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x5A89;
            }
            0x5A89 => {
                b52_5ab2(h);
                b52_67cf(h);
                h.rrca();
                h.rrca();
                h.and(0x03);
                b52_6756(h);
                b52_5ad4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5A9A`: reads `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$5AB2`, `$52:$5AD4`, `$52:$6756`, `$52:$67BB`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5a9a(h: &mut Home) {
    let mut pc: u16 = 0x5A9A;
    loop {
        match pc {
            0x5A9A => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x5AA1;
            }
            0x5AA1 => {
                b52_5ab2(h);
                b52_67bb(h);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x03);
                b52_6756(h);
                b52_5ad4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5AB2`: reads `$DB4C`, `$DB4D`; writes `$DB4E`, `$DB54`, `$DB55`; calls `$52:$679C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5ab2(h: &mut Home) {
    h.a = 0x0B;
    h.wr(0xDB4E, h.a);
    h.set_hl(0x5401);
    h.call_out(0x0010);
    h.a = 0x82;
    h.wr(0xDB55, h.a);
    h.a = 0x00;
    h.wr(0xDB54, h.a);
    h.a = h.rd(0xDB4C);
    h.l = h.a;
    h.a = h.rd(0xDB4D);
    h.h = h.a;
    b52_679c(h);
    h.set_hl(0x0000);
}

/// `$52:$5AD4`: reads `$DB56`, `$DB57`; calls `$52:$5AF6`, `$52:$5B26`, `$52:$5B98`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5ad4(h: &mut Home) {
    let mut pc: u16 = 0x5AD4;
    loop {
        match pc {
            0x5AD4 => {
                h.a = h.rd(0xDB56);
                h.e = h.a;
                h.a = h.rd(0xDB57);
                h.d = h.a;
                h.a = h.e;
                h.or(h.d);
                if h.zero {
                    pc = 0x5AF2;
                    continue;
                }
                pc = 0x5AE0;
            }
            0x5AE0 => {
                b52_5af6(h);
                if h.carry {
                    pc = 0x5AF2;
                    continue;
                }
                pc = 0x5AE5;
            }
            0x5AE5 => {
                b52_5b26(h);
                h.set_hl(0x5F04);
                h.call_out(0x0010);
                h.set_hl(0x5502);
                h.call_out(0x0010);
                pc = 0x5AF5;
                continue;
            }
            0x5AF2 => {
                b52_5b98(h);
                pc = 0x5AF5;
            }
            0x5AF5 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5AF6`: reads `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$1E0D`, `$00:$2F6C`; calls `$52:$6B43`; hands off to `$1E0D`, `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5af6(h: &mut Home) {
    let mut pc: u16 = 0x5AF6;
    loop {
        match pc {
            0x5AF6 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if h.zero {
                    pc = 0x5B24;
                    continue;
                }
                pc = 0x5B04;
            }
            0x5B04 => {
                h.h = h.d;
                h.l = h.e;
                let v = h.a;
                h.bit(v, 1);
                if !h.zero {
                    pc = 0x5B0F;
                    continue;
                }
                pc = 0x5B0A;
            }
            0x5B0A => {
                b52_6b43(h);
                pc = 0x5B14;
                continue;
            }
            0x5B0F => {
                h.a = 0x0A;
                h.call_out(0x1E0D);
                pc = 0x5B14;
            }
            0x5B14 => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.d = h.h;
                h.e = h.l;
                h.a = h.h;
                h.or(h.l);
                if !h.zero {
                    pc = 0x5B24;
                    continue;
                }
                pc = 0x5B22;
            }
            0x5B22 => {
                h.carry = true;
                return;
            }
            0x5B24 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5B26`: reads `$DB5A`, `$DB5B`, `$DB61`, `$DB62`, `$DB89`; writes `$DB55`, `$DB5A`, `$DB5B`, `$DB61`, `$DB62`, `$DB8A`; calls `$52:$50E9`, `$52:$562C`, `$52:$5BE3`, `$52:$6AB8`, `$52:$6B32`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5b26(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5B26;
    loop {
        match pc {
            0x5B26 => {
                h.a = 0x01;
                h.wr(0xDB8A, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.l;
                h.wr(0xDB61, h.a);
                h.a = h.h;
                h.wr(0xDB62, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.sub(h.e);
                h.c = h.a;
                h.a = h.h;
                h.sbc(h.d);
                h.b = h.a;
                h.a = h.e;
                h.wr(0xDB5A, h.a);
                h.a = h.d;
                h.wr(0xDB5B, h.a);
                if !h.carry {
                    pc = 0x5B71;
                    continue;
                }
                pc = 0x5B4D;
            }
            0x5B4D => {
                h.a = h.rd(0xDB61);
                h.l = h.a;
                h.a = h.rd(0xDB62);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.wr(0xDB5A, h.a);
                h.a = h.d;
                h.wr(0xDB5B, h.a);
                h.set_bc(0x0000);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                pc = 0x5B71;
            }
            0x5B71 => {
                st.push(h.bc());
                h.a = h.rd(0xDB5A);
                h.c = h.a;
                h.a = h.rd(0xDB5B);
                h.b = h.a;
                b52_6b32(h);
                b52_5be3(h);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.rd(0xDB61);
                h.l = h.a;
                h.a = h.rd(0xDB62);
                h.h = h.a;
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = 0x82;
                h.wr(0xDB55, h.a);
                b52_50e9(h);
                b52_562c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5B98` (also entered at `$52:$5B9E`): writes `$DB55`; calls `$52:$561B`, `$52:$5BE3`, `$52:$6C23`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5b98(h: &mut Home) {
    h.set_bc(0x0002);
    b52_5be3(h);
    h.a = 0xB8;
    h.wr(0xDB55, h.a);
    b52_6c23(h);
    b52_561b(h);
}

/// `$52:$5B9E`: writes `$DB55`; calls `$52:$561B`, `$52:$6C23`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5b9e(h: &mut Home) {
    h.a = 0xB8;
    h.wr(0xDB55, h.a);
    b52_6c23(h);
    b52_561b(h);
}

/// `$52:$5BAA`: reads `$DB89`; calls `$52:$5BD1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5baa(h: &mut Home) {
    let mut pc: u16 = 0x5BAA;
    loop {
        match pc {
            0x5BAA => {
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5BB8;
                    continue;
                }
                pc = 0x5BB1;
            }
            0x5BB1 => {
                h.set_bc(0x0064);
                b52_5bd1(h);
                return;
            }
            0x5BB8 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5BB9`: reads `$DB89`; calls `$52:$560B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5bb9(h: &mut Home) {
    let mut pc: u16 = 0x5BB9;
    loop {
        match pc {
            0x5BB9 => {
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x5BC0;
                    continue;
                }
                pc = 0x5BC0;
            }
            0x5BC0 => {
                b52_560b(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5BC4`: reads `$DB89`; calls home routines `$00:$1B2C`; hands off to `$1B2C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5bc4(h: &mut Home) {
    let mut pc: u16 = 0x5BC4;
    loop {
        match pc {
            0x5BC4 => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x5BD0;
                    continue;
                }
                pc = 0x5BCB;
            }
            0x5BCB => {
                h.a = 0x70;
                h.call_out(0x1B2C);
                pc = 0x5BD0;
            }
            0x5BD0 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5BD1`: reads `$DB83`, `$DB84`; writes `$DB83`, `$DB84`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5bd1(h: &mut Home) {
    h.a = h.rd(0xDB83);
    h.l = h.a;
    h.a = h.rd(0xDB84);
    h.h = h.a;
    let v = h.bc();
    h.add_hl(v);
    h.a = h.l;
    h.wr(0xDB83, h.a);
    h.a = h.h;
    h.wr(0xDB84, h.a);
}

/// `$52:$5BE3`: reads `$DB83`, `$DB84`; writes `$DB83`, `$DB84`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5be3(h: &mut Home) {
    let mut pc: u16 = 0x5BE3;
    loop {
        match pc {
            0x5BE3 => {
                h.a = h.rd(0xDB83);
                h.l = h.a;
                h.a = h.rd(0xDB84);
                h.h = h.a;
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                if !h.carry {
                    pc = 0x5BF6;
                    continue;
                }
                pc = 0x5BF3;
            }
            0x5BF3 => {
                h.set_hl(0x0000);
                pc = 0x5BF6;
            }
            0x5BF6 => {
                h.a = h.l;
                h.wr(0xDB83, h.a);
                h.a = h.h;
                h.wr(0xDB84, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5BFF`: calls `$52:$66D6`, `$52:$6756`, `$52:$67BB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5bff(h: &mut Home) {
    b52_66d6(h);
    b52_67bb(h);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$5C0D`: calls `$52:$66D6`, `$52:$6756`, `$52:$67BB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5c0d(h: &mut Home) {
    b52_66d6(h);
    b52_67bb(h);
    h.rrca();
    h.rrca();
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$5C1B`: calls `$52:$66D6`, `$52:$6756`, `$52:$67BB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5c1b(h: &mut Home) {
    b52_66d6(h);
    b52_67bb(h);
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$5C27` (also entered at `$52:$5C2A`): calls `$52:$66D6`, `$52:$6756`, `$52:$67C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5c27(h: &mut Home) {
    b52_66d6(h);
    b52_67c0(h);
    h.rlca();
    h.rlca();
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$5C2A`: calls `$52:$6756`, `$52:$67C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5c2a(h: &mut Home) {
    b52_67c0(h);
    h.rlca();
    h.rlca();
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$5C35`: calls `$52:$66D6`, `$52:$6756`, `$52:$67C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5c35(h: &mut Home) {
    b52_66d6(h);
    b52_67c0(h);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$5C43`: calls `$52:$66D6`, `$52:$6756`, `$52:$67C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5c43(h: &mut Home) {
    b52_66d6(h);
    b52_67c0(h);
    h.rrca();
    h.rrca();
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$5C51`: reads `$DB4E`, `$DB8A`; writes `$DB4E`, `$DB56`, `$DB57`; calls `$52:$6706`, `$52:$6710`, `$52:$6733`, `$52:$6749`, `$52:$67C5`, `$52:$6B21`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5c51(h: &mut Home) {
    let mut pc: u16 = 0x5C51;
    loop {
        match pc {
            0x5C51 => {
                b52_6b21(h);
                if h.zero {
                    pc = 0x6B1E;
                    continue;
                }
                pc = 0x5C57;
            }
            0x5C57 => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b52_6706(h);
                b52_67c5(h);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x03);
                h.wr(0xDB4E, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x72);
                if h.carry {
                    pc = 0x5C81;
                    continue;
                }
                pc = 0x5C76;
            }
            0x5C76 => {
                h.cp(0x82);
                if h.zero {
                    pc = 0x5C88;
                    continue;
                }
                pc = 0x5C7A;
            }
            0x5C7A => {
                h.a = h.rd(0xDB4E);
                b52_6710(h);
                return;
            }
            0x5C81 => {
                h.a = h.rd(0xDB4E);
                b52_6749(h);
                return;
            }
            0x5C88 => {
                h.a = h.rd(0xDB4E);
                b52_6733(h);
                return;
            }
            0x6B1E => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5C8F` (also entered at `$52:$6710`): reads `$DB4E`, `$DB8A`; writes `$DB4E`, `$DB56`, `$DB57`; calls `$52:$66D6`, `$52:$6749`, `$52:$67C5`, `$52:$67EC`, `$52:$6802`, `$52:$680F`, `$52:$6ADC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5c8f(h: &mut Home) {
    let mut pc: u16 = 0x5C8F;
    loop {
        match pc {
            0x5C8F => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b52_66d6(h);
                b52_67c5(h);
                h.rlca();
                h.rlca();
                h.and(0x03);
                h.wr(0xDB4E, h.a);
                b52_6adc(h);
                if h.zero {
                    pc = 0x5CAE;
                    continue;
                }
                pc = 0x5CAC;
            }
            0x5CAC => {
                h.carry = true;
                return;
            }
            0x5CAE => {
                h.a = h.rd(0xDB8A);
                h.cp(0x15);
                h.a = h.rd(0xDB4E);
                if h.zero {
                    pc = 0x6710;
                    continue;
                }
                pc = 0x5CB9;
            }
            0x5CB9 => {
                b52_6749(h);
                return;
            }
            0x6710 => {
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x6719;
                    continue;
                }
                pc = 0x6714;
            }
            0x6714 => {
                b52_680f(h);
                pc = 0x6725;
                continue;
            }
            0x6719 => {
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6722;
                    continue;
                }
                pc = 0x671D;
            }
            0x671D => {
                b52_6802(h);
                pc = 0x6725;
                continue;
            }
            0x6722 => {
                b52_67ec(h);
                pc = 0x6725;
            }
            0x6725 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5CBC`: writes `$DB56`, `$DB57`; calls `$52:$6706`, `$52:$6710`, `$52:$67C5`, `$52:$6ADC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5cbc(h: &mut Home) {
    let mut pc: u16 = 0x5CBC;
    loop {
        match pc {
            0x5CBC => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b52_6706(h);
                b52_67c5(h);
                h.and(0x03);
                b52_6adc(h);
                if h.zero {
                    pc = 0x5CD6;
                    continue;
                }
                pc = 0x5CD4;
            }
            0x5CD4 => {
                h.carry = true;
                return;
            }
            0x5CD6 => {
                b52_6710(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5CDA`: reads `$DB8A`; writes `$DB56`, `$DB57`; calls `$52:$6706`, `$52:$6710`, `$52:$6749`, `$52:$67C0`, `$52:$6ADC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5cda(h: &mut Home) {
    let mut pc: u16 = 0x5CDA;
    loop {
        match pc {
            0x5CDA => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b52_6706(h);
                b52_67c0(h);
                h.and(0x03);
                b52_6adc(h);
                if h.zero {
                    pc = 0x5CF4;
                    continue;
                }
                pc = 0x5CF2;
            }
            0x5CF2 => {
                h.carry = true;
                return;
            }
            0x5CF4 => {
                h.b = h.a;
                h.a = h.rd(0xDB8A);
                h.cp(0x72);
                h.a = h.b;
                if h.zero {
                    pc = 0x5D01;
                    continue;
                }
                pc = 0x5CFD;
            }
            0x5CFD => {
                b52_6710(h);
                return;
            }
            0x5D01 => {
                b52_6749(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5D05`: writes `$DB56`, `$DB57`; calls `$52:$6706`, `$52:$6749`, `$52:$67CA`, `$52:$6ADC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5d05(h: &mut Home) {
    let mut pc: u16 = 0x5D05;
    loop {
        match pc {
            0x5D05 => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b52_6706(h);
                b52_67ca(h);
                h.rlca();
                h.rlca();
                h.and(0x03);
                b52_6adc(h);
                if h.zero {
                    pc = 0x5D21;
                    continue;
                }
                pc = 0x5D1F;
            }
            0x5D1F => {
                h.carry = true;
                return;
            }
            0x5D21 => {
                b52_6749(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5D25`: writes `$DB4E`, `$DB5A`, `$DB5B`; calls `$52:$6706`, `$52:$6710`, `$52:$67C5`, `$52:$6ADC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5d25(h: &mut Home) {
    let mut pc: u16 = 0x5D25;
    loop {
        match pc {
            0x5D25 => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                b52_6706(h);
                b52_67c5(h);
                h.rrca();
                h.rrca();
                h.and(0x03);
                h.wr(0xDB4E, h.a);
                b52_6adc(h);
                if h.zero {
                    pc = 0x5D44;
                    continue;
                }
                pc = 0x5D42;
            }
            0x5D42 => {
                h.carry = true;
                return;
            }
            0x5D44 => {
                b52_6710(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5D48`: reads `$DB88`; calls `$52:$5D7A`, `$52:$6A01`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5d48(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5D48;
    loop {
        match pc {
            0x5D48 => {
                b52_5d7a(h);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.b = h.h;
                h.c = h.l;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.rd(0xDB88);
                b52_6a01(h);
                if !h.carry {
                    pc = 0x5D79;
                    continue;
                }
                pc = 0x5D67;
            }
            0x5D67 => {
                h.a = h.rd(0xDB88);
                h.set_bc(0xDBD4);
                let v = h.a;
                h.add(v);
                h.add(h.c);
                h.c = h.a;
                h.a = 0x00;
                h.adc(h.b);
                h.b = h.a;
                h.a = h.rd(h.bc());
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.rd(h.bc());
                h.wr(h.hl(), h.a);
                pc = 0x5D79;
            }
            0x5D79 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5D7A`: reads `$DB56`, `$DB57`, `$DB88`, `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F45`; calls `$52:$6AB8`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5d7a(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5D7A;
    loop {
        match pc {
            0x5D7A => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.or(h.h);
                if h.zero {
                    pc = 0x5DB9;
                    continue;
                }
                pc = 0x5D8A;
            }
            0x5D8A => {
                h.a = h.rd(0xDB88);
                h.set_de(0xDB9B);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.add(0x05);
                h.c = h.a;
                h.b = 0x00;
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x5DA7;
                    continue;
                }
                pc = 0x5DA5;
            }
            0x5DA5 => {
                h.b = h.h;
                h.c = h.l;
                pc = 0x5DA7;
            }
            0x5DA7 => {
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                pc = 0x5DC4;
                continue;
            }
            0x5DB9 => {
                h.set_bc(0x0000);
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                pc = 0x5DC4;
            }
            0x5DC4 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5DCC`: reads `$DB8A`; writes `$DB4E`, `$DB5A`, `$DB5B`; calls `$52:$6706`, `$52:$6710`, `$52:$6749`, `$52:$67CA`, `$52:$6ADC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5dcc(h: &mut Home) {
    let mut pc: u16 = 0x5DCC;
    loop {
        match pc {
            0x5DCC => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                b52_6706(h);
                b52_67ca(h);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x03);
                h.wr(0xDB4E, h.a);
                b52_6adc(h);
                if h.zero {
                    pc = 0x5DEB;
                    continue;
                }
                pc = 0x5DE9;
            }
            0x5DE9 => {
                h.carry = true;
                return;
            }
            0x5DEB => {
                h.b = h.a;
                h.a = h.rd(0xDB8A);
                h.cp(0x7A);
                h.a = h.b;
                if h.zero {
                    pc = 0x5DF8;
                    continue;
                }
                pc = 0x5DF4;
            }
            0x5DF4 => {
                b52_6710(h);
                return;
            }
            0x5DF8 => {
                b52_6749(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5DFC`: reads `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F45`, `$00:$2FD3`; calls `$52:$52B1`, `$52:$6AB8`, `$52:$6B32`; hands off to `$2F45`, `$2FD3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5dfc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5DFC;
    loop {
        match pc {
            0x5DFC => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FD3);
                h.b = h.h;
                h.c = h.l;
                h.set_hl(0x0001);
                h.call_out(0x2F45);
                if h.carry {
                    pc = 0x5E0E;
                    continue;
                }
                pc = 0x5E0C;
            }
            0x5E0C => {
                let v = h.a;
                h.xor(v);
                return;
            }
            0x5E0E => {
                h.a = h.rd(0xDB89);
                b52_52b1(h);
                b52_6b32(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBF3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.or(h.h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.zero {
                    pc = 0x5E3C;
                    continue;
                }
                pc = 0x5E27;
            }
            0x5E27 => {
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                if !h.carry {
                    pc = 0x5E3A;
                    continue;
                }
                pc = 0x5E37;
            }
            0x5E37 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                pc = 0x5E3A;
            }
            0x5E3A => {
                h.carry = true;
                return;
            }
            0x5E3C => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5E3E`: reads `$DB56`, `$DB57`, `$DB89`; writes `$DB56`, `$DB57`; calls `$52:$52B1`, `$52:$6A13`, `$52:$6AB8`, `$52:$6B32`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5e3e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5E3E;
    loop {
        match pc {
            0x5E3E => {
                h.a = h.rd(0xDB89);
                b52_6a13(h);
                if !h.carry {
                    pc = 0x5E92;
                    continue;
                }
                pc = 0x5E46;
            }
            0x5E46 => {
                if h.zero {
                    pc = 0x5E92;
                    continue;
                }
                pc = 0x5E48;
            }
            0x5E48 => {
                h.a = h.rd(0xDB89);
                b52_52b1(h);
                b52_6b32(h);
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBF3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB89);
                st.push(h.hl());
                b52_6a13(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.carry {
                    pc = 0x5E90;
                    continue;
                }
                pc = 0x5E72;
            }
            0x5E72 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.e = h.rd(h.hl());
                h.d = h.a;
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                h.a = h.rd(0xDB56);
                h.sub(h.e);
                h.e = h.a;
                h.a = h.rd(0xDB57);
                h.sbc(h.d);
                h.d = h.a;
                h.a = h.e;
                h.wr(0xDB56, h.a);
                h.a = h.d;
                h.wr(0xDB57, h.a);
                pc = 0x5E90;
            }
            0x5E90 => {
                h.carry = true;
                return;
            }
            0x5E92 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5E94`: writes `$DB5A`, `$DB5B`; calls `$52:$6706`, `$52:$6710`, `$52:$67CA`, `$52:$6ADC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5e94(h: &mut Home) {
    let mut pc: u16 = 0x5E94;
    loop {
        match pc {
            0x5E94 => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                b52_6706(h);
                b52_67ca(h);
                h.rrca();
                h.rrca();
                h.and(0x03);
                b52_6adc(h);
                if h.zero {
                    pc = 0x5EB0;
                    continue;
                }
                pc = 0x5EAE;
            }
            0x5EAE => {
                h.carry = true;
                return;
            }
            0x5EB0 => {
                b52_6710(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5EB4`: reads `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F45`; calls `$52:$52C6`, `$52:$6AB8`, `$52:$6B32`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5eb4(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5EB4;
    loop {
        match pc {
            0x5EB4 => {
                h.a = h.rd(0xDB89);
                b52_52c6(h);
                b52_6b32(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC03);
                b52_6ab8(h);
                st.push(h.hl());
                h.d = 0x00;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.call_out(0x2F45);
                if !h.zero {
                    pc = 0x5ED3;
                    continue;
                }
                pc = 0x5ED1;
            }
            0x5ED1 => {
                h.d = 0x01;
                pc = 0x5ED3;
            }
            0x5ED3 => {
                st.push(h.bc());
                h.set_bc(0x0002);
                h.call_out(0x2F45);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.carry {
                    pc = 0x5F06;
                    continue;
                }
                pc = 0x5EDE;
            }
            0x5EDE => {
                h.a = h.c;
                h.sub(h.d);
                h.c = h.a;
                h.a = h.b;
                h.sbc(0x00);
                h.b = h.a;
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                h.a = h.rd(h.hl());
                h.e = h.a;
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.d = h.a;
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                if !h.carry {
                    pc = 0x5F04;
                    continue;
                }
                pc = 0x5EF7;
            }
            0x5EF7 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), 0x01);
                h.set_de(h.de().wrapping_sub(1));
                h.a = h.e;
                h.wr(0xDB56, h.a);
                h.a = h.d;
                h.wr(0xDB57, h.a);
                pc = 0x5F04;
            }
            0x5F04 => {
                h.carry = true;
                return;
            }
            0x5F06 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5F08`: reads `$DB56`, `$DB57`, `$DB89`; writes `$DB56`, `$DB57`; calls `$52:$52C6`, `$52:$6A49`, `$52:$6AB8`, `$52:$6B32`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5f08(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5F08;
    loop {
        match pc {
            0x5F08 => {
                h.a = h.rd(0xDB89);
                b52_6a49(h);
                if !h.carry {
                    pc = 0x5F5C;
                    continue;
                }
                pc = 0x5F10;
            }
            0x5F10 => {
                h.a = h.rd(0xDB89);
                b52_52c6(h);
                b52_6b32(h);
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDC03);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.add(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.adc(h.b);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB89);
                st.push(h.hl());
                b52_6a49(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.carry {
                    pc = 0x5F5A;
                    continue;
                }
                pc = 0x5F3A;
            }
            0x5F3A => {
                h.set_hl(h.hl().wrapping_sub(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.sub(h.c);
                h.e = h.a;
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.d = h.a;
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.c);
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.c;
                h.sub(h.e);
                h.e = h.a;
                h.a = h.b;
                h.sbc(h.d);
                h.d = h.a;
                h.a = h.e;
                h.wr(0xDB56, h.a);
                h.a = h.d;
                h.wr(0xDB57, h.a);
                pc = 0x5F5A;
            }
            0x5F5A => {
                h.carry = true;
                return;
            }
            0x5F5C => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$5F5E`: reads `$DB4C`, `$DB88`, `$DB89`; writes `$DB4C`, `$DB4D`, `$DB4E`; calls home routines `$00:$2F45`; calls `$52:$5213`, `$52:$5270`, `$52:$528D`, `$52:$529F`, `$52:$52B1`, `$52:$52C6`, `$52:$52D8`, `$52:$5325` ...; hands off to `$2F45`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_5f5e(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x5F5E;
    loop {
        match pc {
            0x5F5E => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xC1CD);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x80);
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDB89);
                b52_5270(h);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.call_out(0x2F45);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.carry {
                    pc = 0x5F8A;
                    continue;
                }
                pc = 0x5F87;
            }
            0x5F87 => {
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                pc = 0x5F8A;
            }
            0x5F8A => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBB3);
                b52_6ab8(h);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.rd(0xDB89);
                b52_528d(h);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.call_out(0x2F45);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.carry {
                    pc = 0x5FB2;
                    continue;
                }
                pc = 0x5FAF;
            }
            0x5FAF => {
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                pc = 0x5FB2;
            }
            0x5FB2 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBD3);
                b52_6ab8(h);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBE3);
                b52_6ab8(h);
                h.a = h.rd(0xDB89);
                b52_529f(h);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBF3);
                b52_6ab8(h);
                h.a = h.rd(0xDB89);
                b52_52b1(h);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDC03);
                b52_6ab8(h);
                h.a = h.rd(0xDB89);
                b52_52c6(h);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.a = h.rd(0xDB89);
                b52_52d8(h);
                h.a = h.rd(0xDB88);
                h.set_de(0xDD28);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                b52_6a75(h);
                h.a = h.rd(0xDB89);
                b52_5325(h);
                h.a = h.rd(0xDB88);
                h.set_de(0xDC64);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.c = 0x00;
                pc = 0x6024;
            }
            0x6024 => {
                h.a = h.rd(h.hl());
                h.wr(0xDB4C, h.a);
                h.cp(0xDB);
                if h.zero {
                    b52_6077(h);
                }
                h.cp(0xFF);
                if h.zero {
                    pc = 0x605D;
                    continue;
                }
                pc = 0x6031;
            }
            0x6031 => {
                h.a = 0x00;
                h.wr(0xDB4D, h.a);
                h.a = 0x01;
                h.wr(0xDB4E, h.a);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                st.push(h.bc());
                st.push(h.de());
                st.push(h.hl());
                h.set_hl(0x5400);
                h.call_out(0x0010);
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
                h.a = h.rd(0xDB4C);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x0F);
                h.a = h.a;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x6024;
                    continue;
                }
                pc = 0x6058;
            }
            0x6058 => {
                h.a = h.c;
                h.cp(0x08);
                if h.zero {
                    pc = 0x606B;
                    continue;
                }
                pc = 0x605D;
            }
            0x605D => {
                h.a = 0x00;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                h.a = 0xFF;
                h.wr(h.de(), h.a);
                h.set_de(h.de().wrapping_add(1));
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.a = h.c;
                h.cp(0x08);
                if !h.zero {
                    pc = 0x605D;
                    continue;
                }
                pc = 0x606B;
            }
            0x606B => {
                b52_6acf(h);
                h.c = h.rd(h.hl());
                h.a = h.rd(0xDB88);
                h.b = h.a;
                b52_5213(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6077`: writes `$DB4C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6077(h: &mut Home) {
    h.a = 0xFF;
    h.wr(0xDB4C, h.a);
}

/// `$52:$607D`: reads `$DB56`, `$DB57`, `$DB89`, `$DB8A`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F45`, `$00:$2FDA`; calls `$52:$66D6`, `$52:$6AB8`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_607d(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x607D;
    loop {
        match pc {
            0x607D => {
                h.a = h.rd(0xDB8A);
                h.cp(0x2D);
                if h.zero {
                    pc = 0x609D;
                    continue;
                }
                pc = 0x6084;
            }
            0x6084 => {
                h.cp(0x2F);
                if h.zero {
                    pc = 0x609D;
                    continue;
                }
                pc = 0x6088;
            }
            0x6088 => {
                h.cp(0x32);
                if h.zero {
                    pc = 0x609D;
                    continue;
                }
                pc = 0x608C;
            }
            0x608C => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x609D;
                    continue;
                }
                pc = 0x6090;
            }
            0x6090 => {
                b52_66d6(h);
                h.a = h.rd(0xDB56);
                h.e = h.a;
                h.a = h.rd(0xDB57);
                h.d = h.a;
                pc = 0x60B1;
                continue;
            }
            0x609D => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBB3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.wr(0xDB56, h.a);
                h.a = h.d;
                h.wr(0xDB57, h.a);
                pc = 0x60B1;
            }
            0x60B1 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.add(h.e);
                h.c = h.a;
                h.a = h.h;
                h.adc(h.d);
                h.b = h.a;
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:0", h);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x60D1;
                    continue;
                }
                pc = 0x60CF;
            }
            0x60CF => {
                h.b = h.h;
                h.c = h.l;
                pc = 0x60D1;
            }
            0x60D1 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$60D7`: reads `$C899`, `$C89A`, `$DB56`, `$DB57`, `$DB88`, `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$1E0D`, `$00:$2F45`, `$00:$2F4B`, `$00:$2FCC`; calls `$52:$5559`, `$52:$61EC`, `$52:$6AB8`, `$52:$6B32`, `$52:$6B37`, `$52:$6B3B`; hands off to `$1E0D`, `$2F45`, `$2F4B`, `$2FCC`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_60d7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x60D7;
    loop {
        match pc {
            0x60D7 => {
                b52_5559(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBF3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                b52_6b32(h);
                h.a = h.rd(0xDB88);
                h.call_out(0x2FCC);
                h.call_out(0x2F45);
                if h.zero {
                    pc = 0x6112;
                    continue;
                }
                pc = 0x60F4;
            }
            0x60F4 => {
                if h.carry {
                    pc = 0x6112;
                    continue;
                }
                pc = 0x60F6;
            }
            0x60F6 => {
                h.a = h.l;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.d = h.a;
                let v = h.d;
                let v = h.srl(v);
                h.d = v;
                let v = h.e;
                let v = h.rr(v);
                h.e = v;
                st.push(h.hl());
                st.push(h.bc());
                h.b = h.d;
                h.c = h.e;
                b52_6b37(h);
                h.call_out(0x2F45);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if h.zero {
                    pc = 0x611D;
                    continue;
                }
                pc = 0x610E;
            }
            0x610E => {
                if !h.carry {
                    pc = 0x611D;
                    continue;
                }
                pc = 0x6110;
            }
            0x6110 => {
                pc = 0x6138;
                continue;
            }
            0x6112 => {
                h.a = h.rd(0xC899);
                h.and(0x01);
                h.e = h.a;
                h.d = 0x00;
                pc = 0x6183;
                continue;
            }
            0x611D => {
                b52_6b37(h);
                h.a = h.h;
                h.or(h.l);
                if h.zero {
                    pc = 0x6112;
                    continue;
                }
                pc = 0x6124;
            }
            0x6124 => {
                h.b = h.h;
                h.c = h.l;
                st.push(h.hl());
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.call_out(0x2F4B);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.d = h.b;
                h.e = h.c;
                pc = 0x6183;
                continue;
            }
            0x6138 => {
                st.push(h.de());
                h.h = h.d;
                h.l = h.e;
                b52_6b3b(h);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.a = h.h;
                h.or(h.l);
                if h.zero {
                    pc = 0x6173;
                    continue;
                }
                pc = 0x6143;
            }
            0x6143 => {
                st.push(h.hl());
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.c;
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                st.push(h.de());
                h.call_out(0x1E0D);
                let v = st.pop().unwrap_or(0);
                h.set_de(v);
                h.c = h.a;
                h.b = 0x00;
                b52_6b32(h);
                h.a = h.rd(0xC89A);
                h.and(0x0F);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6173;
                    continue;
                }
                pc = 0x6162;
            }
            0x6162 => {
                let v = h.a;
                h.bit(v, 3);
                if !h.zero {
                    pc = 0x616E;
                    continue;
                }
                pc = 0x6166;
            }
            0x6166 => {
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                pc = 0x6173;
                continue;
            }
            0x616E => {
                h.h = h.b;
                h.l = h.c;
                let v = h.de();
                h.add_hl(v);
                h.d = h.h;
                h.e = h.l;
                pc = 0x6173;
            }
            0x6173 => {
                h.a = h.rd(0xC899);
                h.and(0x03);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6183;
                    continue;
                }
                pc = 0x617B;
            }
            0x617B => {
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6182;
                    continue;
                }
                pc = 0x617F;
            }
            0x617F => {
                h.set_de(h.de().wrapping_add(1));
                pc = 0x6183;
                continue;
            }
            0x6182 => {
                h.set_de(h.de().wrapping_sub(1));
                pc = 0x6183;
            }
            0x6183 => {
                h.a = h.e;
                h.wr(0xDB56, h.a);
                h.a = h.d;
                h.wr(0xDB57, h.a);
                b52_61ec(h);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.or(h.l);
                if !h.zero {
                    return;
                }
                pc = 0x6199;
            }
            0x6199 => {
                h.b = h.a;
                h.a = h.rd(0xC89A);
                h.and(0x01);
                h.c = h.a;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$61EC`: reads `$C86C`, `$DB56`, `$DB57`, `$DB89`; writes `$DB56`, `$DB57`; calls `$52:$69B7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_61ec(h: &mut Home) {
    let mut pc: u16 = 0x61EC;
    loop {
        match pc {
            0x61BD => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x61CD;
            }
            0x61CD => {
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x61CF;
            }
            0x61CF => {
                pc = 0x6205;
                continue;
            }
            0x61EC => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x61BD;
                    continue;
                }
                pc = 0x61F2;
            }
            0x61F2 => {
                h.a = h.rd(0xDB89);
                h.cp(0x03);
                if !h.carry {
                    return;
                }
                pc = 0x61F8;
            }
            0x61F8 => {
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x61FA;
            }
            0x61FA => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.a = h.rd(0xDB89);
                pc = 0x6205;
            }
            0x6205 => {
                h.cp(0x02);
                if !h.zero {
                    return;
                }
                pc = 0x6208;
            }
            0x6208 => {
                b52_69b7(h);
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

/// `$52:$6214`: reads `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$2FE8`; calls `$52:$6706`, `$52:$6756`, `$52:$67CA`, `$52:$69B7`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6214(h: &mut Home) {
    h.a = h.rd(0xDB89);
    dispatch_home("word_table_front:2", h);
    b52_69b7(h);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
    b52_6706(h);
    b52_67ca(h);
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$6232`: reads `$C86C`, `$DB56`, `$DB57`, `$DB73`, `$DB88`, `$DB89`; writes `$DB56`, `$DB57`; calls home routines `$00:$2FE8`; calls `$52:$6706`, `$52:$6733`, `$52:$67CA`, `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6232(h: &mut Home) {
    let mut pc: u16 = 0x6232;
    loop {
        match pc {
            0x6232 => {
                b52_6706(h);
                b52_67ca(h);
                h.and(0x03);
                b52_6733(h);
                if !h.carry {
                    pc = 0x628B;
                    continue;
                }
                pc = 0x623F;
            }
            0x623F => {
                h.a = h.rd(0xDB88);
                dispatch_home("word_table_front:2", h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.a = h.h;
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6259;
                    continue;
                }
                pc = 0x6254;
            }
            0x6254 => {
                h.a = h.l;
                h.cp(0x01);
                if h.zero {
                    pc = 0x6281;
                    continue;
                }
                pc = 0x6259;
            }
            0x6259 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6265;
                    continue;
                }
                pc = 0x625F;
            }
            0x625F => {
                h.a = h.rd(0xDB73);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x626E;
                    continue;
                }
                pc = 0x6265;
            }
            0x6265 => {
                h.a = h.rd(0xDB89);
                dispatch_home("word_table_front:2", h);
                h.set_hl(h.hl().wrapping_sub(1));
                pc = 0x627A;
                continue;
            }
            0x626E => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.set_hl(h.hl().wrapping_sub(1));
                b52_6b43(h);
                pc = 0x627A;
            }
            0x627A => {
                h.a = h.h;
                h.or(h.l);
                if !h.zero {
                    pc = 0x6281;
                    continue;
                }
                pc = 0x627E;
            }
            0x627E => {
                h.set_hl(0x0001);
                pc = 0x6281;
            }
            0x6281 => {
                h.carry = true;
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x628B => {
                h.set_hl(0x0000);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6298`: calls `$52:$60D7`, `$52:$6706`, `$52:$6782`, `$52:$67BB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6298(h: &mut Home) {
    b52_60d7(h);
    b52_6706(h);
    b52_67bb(h);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    b52_6782(h);
}

/// `$52:$62A9`: calls `$52:$60D7`, `$52:$6706`, `$52:$6782`, `$52:$67C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_62a9(h: &mut Home) {
    b52_60d7(h);
    b52_6706(h);
    b52_67c0(h);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    b52_6782(h);
}

/// `$52:$62BA`: calls `$52:$60D7`, `$52:$6706`, `$52:$6782`, `$52:$67C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_62ba(h: &mut Home) {
    b52_60d7(h);
    b52_6706(h);
    b52_67c0(h);
    h.rlca();
    h.rlca();
    h.and(0x03);
    b52_6782(h);
}

/// `$52:$62CB`: calls `$52:$60D7`, `$52:$6706`, `$52:$6782`, `$52:$67C0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_62cb(h: &mut Home) {
    b52_60d7(h);
    b52_6706(h);
    b52_67c0(h);
    h.rrca();
    h.rrca();
    h.and(0x03);
    b52_6782(h);
}

/// `$52:$62DC`: reads `$DB56`, `$DB57`, `$DB89`; writes `$DB56`, `$DB57`; calls `$52:$60D7`, `$52:$6979`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_62dc(h: &mut Home) {
    let mut pc: u16 = 0x62DC;
    loop {
        match pc {
            0x62DC => {
                b52_60d7(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB8B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    pc = 0x6303;
                    continue;
                }
                pc = 0x62EF;
            }
            0x62EF => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6979(h);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x6303;
            }
            0x6303 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6304`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6304(h: &mut Home) {
    let mut pc: u16 = 0x6304;
    loop {
        match pc {
            0x6304 => {
                b52_60d7(h);
                b52_6ac0(h);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6310;
                    continue;
                }
                pc = 0x630D;
            }
            0x630D => {
                b52_6965(h);
                pc = 0x6310;
            }
            0x6310 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6311`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6311(h: &mut Home) {
    let mut pc: u16 = 0x6311;
    loop {
        match pc {
            0x6311 => {
                b52_60d7(h);
                b52_6ac0(h);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x631E;
                    continue;
                }
                pc = 0x631B;
            }
            0x631B => {
                b52_6965(h);
                pc = 0x631E;
            }
            0x631E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$631F`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_631f(h: &mut Home) {
    let mut pc: u16 = 0x631F;
    loop {
        match pc {
            0x631F => {
                b52_60d7(h);
                b52_6ac0(h);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x632C;
                    continue;
                }
                pc = 0x6329;
            }
            0x6329 => {
                b52_6965(h);
                pc = 0x632C;
            }
            0x632C => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$632D`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_632d(h: &mut Home) {
    let mut pc: u16 = 0x632D;
    loop {
        match pc {
            0x632D => {
                b52_60d7(h);
                b52_6ac0(h);
                h.cp(0x03);
                if !h.zero {
                    pc = 0x633A;
                    continue;
                }
                pc = 0x6337;
            }
            0x6337 => {
                b52_6965(h);
                pc = 0x633A;
            }
            0x633A => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$633B`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_633b(h: &mut Home) {
    let mut pc: u16 = 0x633B;
    loop {
        match pc {
            0x633B => {
                b52_60d7(h);
                b52_6ac0(h);
                h.cp(0x04);
                if !h.zero {
                    pc = 0x6348;
                    continue;
                }
                pc = 0x6345;
            }
            0x6345 => {
                b52_6965(h);
                pc = 0x6348;
            }
            0x6348 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6349`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6349(h: &mut Home) {
    let mut pc: u16 = 0x6349;
    loop {
        match pc {
            0x6349 => {
                b52_60d7(h);
                b52_6ac0(h);
                h.cp(0x05);
                if !h.zero {
                    pc = 0x6356;
                    continue;
                }
                pc = 0x6353;
            }
            0x6353 => {
                b52_6965(h);
                pc = 0x6356;
            }
            0x6356 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6357`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6357(h: &mut Home) {
    let mut pc: u16 = 0x6357;
    loop {
        match pc {
            0x6357 => {
                b52_60d7(h);
                b52_6ac0(h);
                h.cp(0x06);
                if !h.zero {
                    pc = 0x6364;
                    continue;
                }
                pc = 0x6361;
            }
            0x6361 => {
                b52_6965(h);
                pc = 0x6364;
            }
            0x6364 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6365`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6365(h: &mut Home) {
    let mut pc: u16 = 0x6365;
    loop {
        match pc {
            0x6365 => {
                b52_60d7(h);
                b52_6ac0(h);
                h.cp(0x07);
                if !h.zero {
                    pc = 0x6372;
                    continue;
                }
                pc = 0x636F;
            }
            0x636F => {
                b52_6965(h);
                pc = 0x6372;
            }
            0x6372 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6373`: calls `$52:$60D7`, `$52:$6965`, `$52:$6AC0`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6373(h: &mut Home) {
    let mut pc: u16 = 0x6373;
    loop {
        match pc {
            0x6373 => {
                b52_60d7(h);
                b52_6ac0(h);
                h.cp(0x08);
                if !h.zero {
                    pc = 0x6380;
                    continue;
                }
                pc = 0x637D;
            }
            0x637D => {
                b52_6965(h);
                pc = 0x6380;
            }
            0x6380 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6381`: reads `$C86C`, `$DB4C`, `$DB4D`, `$DB56`, `$DB57`, `$DB88`, `$DB8A`; writes `$DB4C`, `$DB4D`, `$DB4E`, `$DB56`, `$DB57`; calls `$52:$6706`, `$52:$676C`, `$52:$679C`, `$52:$67C0`, `$52:$6980`, `$52:$6AC0`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6381(h: &mut Home) {
    let mut pc: u16 = 0x6381;
    loop {
        match pc {
            0x6381 => {
                h.a = h.rd(0xDB8A);
                h.wr(0xDB4C, h.a);
                h.a = 0x00;
                h.wr(0xDB4D, h.a);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x63A0;
                    continue;
                }
                pc = 0x6392;
            }
            0x6392 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x63A0;
                    continue;
                }
                pc = 0x6399;
            }
            0x6399 => {
                h.a = 0x0F;
                h.wr(0xDB4E, h.a);
                pc = 0x63A5;
                continue;
            }
            0x63A0 => {
                h.a = 0x0B;
                h.wr(0xDB4E, h.a);
                pc = 0x63A5;
            }
            0x63A5 => {
                h.set_hl(0x5401);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.l = h.a;
                h.a = h.rd(0xDB4D);
                h.h = h.a;
                b52_679c(h);
                b52_6ac0(h);
                h.cp(0x07);
                if !h.zero {
                    pc = 0x63CE;
                    continue;
                }
                pc = 0x63BB;
            }
            0x63BB => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6980(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x63CE;
            }
            0x63CE => {
                b52_6706(h);
                b52_67c0(h);
                h.rlca();
                h.rlca();
                h.and(0x03);
                b52_676c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$63DC`: reads `$C86C`, `$DB88`; writes `$DB56`, `$DB57`; calls `$52:$6706`, `$52:$6756`, `$52:$67D9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_63dc(h: &mut Home) {
    let mut pc: u16 = 0x63DC;
    loop {
        match pc {
            0x63DC => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB9B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x00;
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6403;
                    continue;
                }
                pc = 0x63F1;
            }
            0x63F1 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x6403;
                    continue;
                }
                pc = 0x63F8;
            }
            0x63F8 => {
                h.a = h.l;
                let v = h.a;
                let v = h.srl(v);
                h.a = v;
                h.add(h.l);
                h.l = h.a;
                h.a = h.h;
                h.adc(0x00);
                h.h = h.a;
                pc = 0x6404;
                continue;
            }
            0x6403 => {
                let v = h.hl();
                h.add_hl(v);
                pc = 0x6404;
            }
            0x6404 => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b52_6706(h);
                b52_67d9(h);
                let v = h.a;
                let v = h.swap(v);
                h.a = v;
                h.and(0x03);
                b52_6756(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$641A`: reads `$C86C`, `$C899`, `$C89A`, `$DB56`, `$DB57`, `$DB88`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F45`, `$00:$2F4B`; calls `$52:$5559`, `$52:$5C2A`, `$52:$6706`, `$52:$69E8`, `$52:$6B32`; hands off to `$2F45`, `$2F4B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_641a(h: &mut Home) {
    let mut pc: u16 = 0x641A;
    loop {
        match pc {
            0x641A => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB9B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x00;
                h.b = h.h;
                h.c = h.l;
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x643D;
                    continue;
                }
                pc = 0x6431;
            }
            0x6431 => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x643D;
                    continue;
                }
                pc = 0x6438;
            }
            0x6438 => {
                b52_6b32(h);
                pc = 0x6442;
                continue;
            }
            0x643D => {
                let v = h.bc();
                h.add_hl(v);
                let v = h.bc();
                h.add_hl(v);
                h.set_bc(0x000A);
                pc = 0x6442;
            }
            0x6442 => {
                let v = h.bc();
                h.add_hl(v);
                h.set_bc(0x00B4);
                h.call_out(0x2F45);
                if h.carry {
                    pc = 0x644E;
                    continue;
                }
                pc = 0x644B;
            }
            0x644B => {
                h.set_hl(0x00B4);
                pc = 0x644E;
            }
            0x644E => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b52_69e8(h);
                h.b = h.h;
                h.c = h.l;
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.call_out(0x2F4B);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                let v = h.b;
                let v = h.sra(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                if !h.carry {
                    pc = 0x647F;
                    continue;
                }
                pc = 0x6477;
            }
            0x6477 => {
                h.a = h.l;
                h.sub(h.c);
                h.c = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.b = h.a;
                pc = 0x6482;
                continue;
            }
            0x647F => {
                let v = h.bc();
                h.add_hl(v);
                h.b = h.h;
                h.c = h.l;
                pc = 0x6482;
            }
            0x6482 => {
                h.a = h.c;
                h.wr(0xDB56, h.a);
                h.a = h.b;
                h.wr(0xDB57, h.a);
                b52_6706(h);
                b52_5c2a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6491`: reads `$C86C`, `$C899`, `$C89A`, `$DB56`, `$DB57`, `$DB88`; writes `$DB56`, `$DB57`; calls home routines `$00:$1E0D`, `$00:$2F45`, `$00:$2F4B`; calls `$52:$5559`, `$52:$5C2A`, `$52:$6706`, `$52:$6B32`; hands off to `$1E0D`, `$2F45`, `$2F4B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6491(h: &mut Home) {
    let mut pc: u16 = 0x6491;
    loop {
        match pc {
            0x6491 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB9B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x00;
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x64B1;
                    continue;
                }
                pc = 0x64A6;
            }
            0x64A6 => {
                h.cp(0x04);
                if h.carry {
                    pc = 0x64B1;
                    continue;
                }
                pc = 0x64AA;
            }
            0x64AA => {
                h.b = h.h;
                h.c = h.l;
                b52_6b32(h);
                pc = 0x64B5;
                continue;
            }
            0x64B1 => {
                let v = h.hl();
                h.add_hl(v);
                h.set_bc(0x001E);
                pc = 0x64B5;
            }
            0x64B5 => {
                let v = h.bc();
                h.add_hl(v);
                h.set_bc(0x0096);
                h.call_out(0x2F45);
                if h.carry {
                    pc = 0x64C1;
                    continue;
                }
                pc = 0x64BE;
            }
            0x64BE => {
                h.set_hl(0x0096);
                pc = 0x64C1;
            }
            0x64C1 => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.a = 0x05;
                h.call_out(0x1E0D);
                h.b = h.h;
                h.c = h.l;
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.call_out(0x2F4B);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                let v = h.b;
                let v = h.sra(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                if h.carry {
                    pc = 0x64EF;
                    continue;
                }
                pc = 0x64EC;
            }
            0x64EC => {
                let v = h.bc();
                h.add_hl(v);
                pc = 0x64F7;
                continue;
            }
            0x64EF => {
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                if h.carry {
                    pc = 0x64FF;
                    continue;
                }
                pc = 0x64F7;
            }
            0x64F7 => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x64FF;
            }
            0x64FF => {
                b52_6706(h);
                b52_5c2a(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6506`: calls `$52:$66D6`, `$52:$676C`, `$52:$67D9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6506(h: &mut Home) {
    b52_66d6(h);
    b52_67d9(h);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    b52_676c(h);
}

/// `$52:$6514`: calls `$52:$66D6`, `$52:$676C`, `$52:$67CF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6514(h: &mut Home) {
    b52_66d6(h);
    b52_67cf(h);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    b52_676c(h);
}

/// `$52:$6522`: calls `$52:$66D6`, `$52:$676C`, `$52:$67CF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6522(h: &mut Home) {
    b52_66d6(h);
    b52_67cf(h);
    h.rrca();
    h.rrca();
    h.and(0x03);
    b52_676c(h);
}

/// `$52:$6530`: calls `$52:$66D6`, `$52:$676C`, `$52:$67BB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6530(h: &mut Home) {
    b52_66d6(h);
    b52_67bb(h);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    b52_676c(h);
}

/// `$52:$653E`: reads `$C899`, `$C89A`, `$DB56`, `$DB57`, `$DB88`; writes `$DB56`, `$DB57`; calls home routines `$00:$2F4B`, `$00:$2FEF`; calls `$52:$5559`, `$52:$6706`, `$52:$676C`, `$52:$67CF`, `$52:$69E1`, `$52:$6B3F`; hands off to `$2F4B`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_653e(h: &mut Home) {
    let mut pc: u16 = 0x653E;
    loop {
        match pc {
            0x653E => {
                h.a = h.rd(0xDB88);
                h.e = h.a;
                dispatch_home("word_table_front:3", h);
                let v = h.hl();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.a = h.e;
                h.set_hl(0xDB9B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.l = h.rd(h.hl());
                h.h = 0x00;
                let v = h.hl();
                h.add_hl(v);
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                let v = h.bc();
                h.add_hl(v);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                b52_69e1(h);
                b52_6b3f(h);
                h.a = h.l;
                h.or(h.h);
                if h.zero {
                    pc = 0x65A7;
                    continue;
                }
                pc = 0x6577;
            }
            0x6577 => {
                h.b = h.h;
                h.c = h.l;
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.l = h.a;
                h.a = h.rd(0xC89A);
                h.h = h.a;
                h.call_out(0x2F4B);
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                h.a = h.rd(0xC899);
                h.and(0x01);
                if h.zero {
                    pc = 0x659E;
                    continue;
                }
                pc = 0x6596;
            }
            0x6596 => {
                h.a = h.l;
                h.sub(h.c);
                h.l = h.a;
                h.a = h.h;
                h.sbc(h.b);
                h.h = h.a;
                pc = 0x659F;
                continue;
            }
            0x659E => {
                let v = h.bc();
                h.add_hl(v);
                pc = 0x659F;
            }
            0x659F => {
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                pc = 0x65A7;
            }
            0x65A7 => {
                b52_6706(h);
                b52_67cf(h);
                h.rlca();
                h.rlca();
                h.and(0x03);
                b52_676c(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$65B5`: calls `$52:$6706`, `$52:$6749`, `$52:$67D4`, `$52:$6B21`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_65b5(h: &mut Home) {
    let mut pc: u16 = 0x65B5;
    loop {
        match pc {
            0x65B5 => {
                b52_6b21(h);
                if h.zero {
                    pc = 0x6B1E;
                    continue;
                }
                pc = 0x65BB;
            }
            0x65BB => {
                b52_6706(h);
                b52_67d4(h);
                h.rlca();
                h.rlca();
                h.and(0x03);
                b52_6749(h);
                return;
            }
            0x6B1E => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$65C9`: calls `$52:$6706`, `$52:$6749`, `$52:$67CF`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_65c9(h: &mut Home) {
    b52_6706(h);
    b52_67cf(h);
    h.and(0x03);
    b52_6749(h);
}

/// `$52:$65D5`: calls `$52:$6706`, `$52:$6749`, `$52:$67D4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_65d5(h: &mut Home) {
    b52_6706(h);
    b52_67d4(h);
    let v = h.a;
    let v = h.swap(v);
    h.a = v;
    h.and(0x03);
    b52_6749(h);
}

/// `$52:$65E3`: reads `$DB8A`; calls `$52:$6706`, `$52:$6710`, `$52:$6749`, `$52:$67D4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_65e3(h: &mut Home) {
    let mut pc: u16 = 0x65E3;
    loop {
        match pc {
            0x65E3 => {
                b52_6706(h);
                b52_67d4(h);
                h.rrca();
                h.rrca();
                h.and(0x03);
                h.b = h.a;
                h.a = h.rd(0xDB8A);
                h.cp(0x7C);
                h.a = h.b;
                if !h.carry {
                    pc = 0x65FB;
                    continue;
                }
                pc = 0x65F6;
            }
            0x65F6 => {
                b52_6710(h);
                pc = 0x65FE;
                continue;
            }
            0x65FB => {
                b52_6749(h);
                pc = 0x65FE;
            }
            0x65FE => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$65FF`: reads `$DB89`; calls `$52:$65E3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_65ff(h: &mut Home) {
    let mut pc: u16 = 0x65FF;
    loop {
        match pc {
            0x65FF => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB8B);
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
                pc = 0x660E;
            }
            0x660E => {
                b52_65e3(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6612`: reads `$DB89`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6612(h: &mut Home) {
    let mut pc: u16 = 0x6612;
    loop {
        match pc {
            0x6612 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBF3);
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
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x6646;
                    continue;
                }
                pc = 0x6627;
            }
            0x6627 => {
                h.a = 0x0F;
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x6646;
                    continue;
                }
                pc = 0x6637;
            }
            0x6637 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 1);
                if h.zero {
                    pc = 0x6646;
                    continue;
                }
                pc = 0x6644;
            }
            0x6644 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            0x6646 => {
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6648`: reads `$DB88`, `$DB8A`; calls home routines `$00:$2F6C`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6648(h: &mut Home) {
    let mut pc: u16 = 0x6648;
    loop {
        match pc {
            0x6648 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x84);
                if h.zero {
                    pc = 0x665D;
                    continue;
                }
                pc = 0x664F;
            }
            0x664F => {
                h.cp(0x85);
                if h.zero {
                    pc = 0x6663;
                    continue;
                }
                pc = 0x6653;
            }
            0x6653 => {
                h.cp(0x86);
                if h.zero {
                    pc = 0x6669;
                    continue;
                }
                pc = 0x6657;
            }
            0x6657 => {
                h.set_hl(0x5108);
                h.call_out(0x0010);
                pc = 0x666D;
                continue;
            }
            0x665D => {
                h.set_hl(0x5105);
                h.call_out(0x0010);
                pc = 0x666D;
                continue;
            }
            0x6663 => {
                h.set_hl(0x5106);
                h.call_out(0x0010);
                pc = 0x666D;
                continue;
            }
            0x6669 => {
                h.set_hl(0x5107);
                h.call_out(0x0010);
                pc = 0x666D;
            }
            0x666D => {
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.or(0x03);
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
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6684`: reads `$DB88`; calls `$52:$5213`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6684(h: &mut Home) {
    h.set_hl(0x5109);
    h.call_out(0x0010);
    h.c = 0xC9;
    h.a = h.rd(0xDB88);
    h.b = h.a;
    b52_5213(h);
}

/// `$52:$6692`: calls `$52:$6706`, `$52:$6710`, `$52:$67D4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6692(h: &mut Home) {
    b52_6706(h);
    b52_67d4(h);
    h.and(0x03);
    b52_6710(h);
}

/// `$52:$669E`: calls `$52:$6706`, `$52:$6710`, `$52:$67D9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_669e(h: &mut Home) {
    b52_6706(h);
    b52_67d9(h);
    h.rlca();
    h.rlca();
    h.and(0x03);
    b52_6710(h);
}

/// `$52:$66AC`: calls `$52:$66D6`, `$52:$6756`, `$52:$67D9`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_66ac(h: &mut Home) {
    b52_66d6(h);
    b52_67d9(h);
    h.rrca();
    h.rrca();
    h.and(0x03);
    b52_6756(h);
}

/// `$52:$66BA`: reads `$DB88`; calls `$52:$519A`, `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_66ba(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    h.a = h.rd(0xDB88);
    h.set_hl(0xDBE3);
    b52_6ab8(h);
    st.push(h.hl());
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.c = h.a;
    st.push(h.bc());
    h.a = 0x01;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_sub(1));
    h.wr(h.hl(), 0x90);
    b52_519a(h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
    h.a = h.c;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.b);
}

/// `$52:$66D6` (also entered at `$52:$6706`): reads `$C86C`, `$DB4C`, `$DB4D`, `$DB88`, `$DB89`, `$DB8A`; writes `$DB4C`, `$DB4D`, `$DB4E`; calls home routines `$00:$2F6C`; calls `$52:$679C`; hands off to `$2F6C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_66d6(h: &mut Home) {
    let mut pc: u16 = 0x66D6;
    loop {
        match pc {
            0x66D6 => {
                h.a = h.rd(0xDB8A);
                h.wr(0xDB4C, h.a);
                h.a = 0x00;
                h.wr(0xDB4D, h.a);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x66F2;
                    continue;
                }
                pc = 0x66E7;
            }
            0x66E7 => {
                h.a = h.rd(0xDB88);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x66F2;
                    continue;
                }
                pc = 0x66EE;
            }
            0x66EE => {
                h.a = 0x0F;
                pc = 0x66F4;
                continue;
            }
            0x66F2 => {
                h.a = 0x0B;
                pc = 0x66F4;
            }
            0x66F4 => {
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5401);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                h.l = h.a;
                h.a = h.rd(0xDB4D);
                h.h = h.a;
                b52_679c(h);
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB05);
                h.call_out(0x2F6C);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6706`: reads `$DB89`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6706(h: &mut Home) {
    h.a = h.rd(0xDB89);
    h.set_hl(0xDB05);
    h.call_out(0x2F6C);
}

/// `$52:$6710`: calls `$52:$67EC`, `$52:$6802`, `$52:$680F`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6710(h: &mut Home) {
    let mut pc: u16 = 0x6710;
    loop {
        match pc {
            0x6710 => {
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x6719;
                    continue;
                }
                pc = 0x6714;
            }
            0x6714 => {
                b52_680f(h);
                pc = 0x6725;
                continue;
            }
            0x6719 => {
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6722;
                    continue;
                }
                pc = 0x671D;
            }
            0x671D => {
                b52_6802(h);
                pc = 0x6725;
                continue;
            }
            0x6722 => {
                b52_67ec(h);
                pc = 0x6725;
            }
            0x6725 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6733`: calls `$52:$6802`, `$52:$680F`, `$52:$6825`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6733(h: &mut Home) {
    let mut pc: u16 = 0x6733;
    loop {
        match pc {
            0x6733 => {
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x673C;
                    continue;
                }
                pc = 0x6737;
            }
            0x6737 => {
                b52_6825(h);
                pc = 0x6748;
                continue;
            }
            0x673C => {
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6745;
                    continue;
                }
                pc = 0x6740;
            }
            0x6740 => {
                b52_6802(h);
                pc = 0x6748;
                continue;
            }
            0x6745 => {
                b52_680f(h);
                pc = 0x6748;
            }
            0x6748 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6749`: calls `$52:$67EC`, `$52:$6825`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6749(h: &mut Home) {
    let mut pc: u16 = 0x6749;
    loop {
        match pc {
            0x6749 => {
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6752;
                    continue;
                }
                pc = 0x674D;
            }
            0x674D => {
                b52_67ec(h);
                pc = 0x6755;
                continue;
            }
            0x6752 => {
                b52_6825(h);
                pc = 0x6755;
            }
            0x6755 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6756`: calls `$52:$683C`, `$52:$684F`, `$52:$6862`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6756(h: &mut Home) {
    let mut pc: u16 = 0x6756;
    loop {
        match pc {
            0x6756 => {
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x675F;
                    continue;
                }
                pc = 0x675A;
            }
            0x675A => {
                b52_684f(h);
                pc = 0x676B;
                continue;
            }
            0x675F => {
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x6768;
                    continue;
                }
                pc = 0x6763;
            }
            0x6763 => {
                b52_6862(h);
                pc = 0x676B;
                continue;
            }
            0x6768 => {
                b52_683c(h);
                pc = 0x676B;
            }
            0x676B => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$676C`: calls `$52:$684F`, `$52:$6862`, `$52:$6879`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_676c(h: &mut Home) {
    let mut pc: u16 = 0x676C;
    loop {
        match pc {
            0x676C => {
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x6775;
                    continue;
                }
                pc = 0x6770;
            }
            0x6770 => {
                b52_6879(h);
                pc = 0x6781;
                continue;
            }
            0x6775 => {
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if h.zero {
                    pc = 0x677E;
                    continue;
                }
                pc = 0x6779;
            }
            0x6779 => {
                b52_6862(h);
                pc = 0x6781;
                continue;
            }
            0x677E => {
                b52_684f(h);
                pc = 0x6781;
            }
            0x6781 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6782`: calls `$52:$683C`, `$52:$6862`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6782(h: &mut Home) {
    let mut pc: u16 = 0x6782;
    loop {
        match pc {
            0x6782 => {
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x678B;
                    continue;
                }
                pc = 0x6786;
            }
            0x6786 => {
                b52_683c(h);
                pc = 0x678E;
                continue;
            }
            0x678B => {
                b52_6862(h);
                pc = 0x678E;
            }
            0x678E => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$679C`: reads `$C899`, `$DB4E`; writes `$DB56`, `$DB57`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_679c(h: &mut Home) {
    let mut pc: u16 = 0x679C;
    loop {
        match pc {
            0x679C => {
                h.a = h.rd(0xDB4E);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x67B2;
                    continue;
                }
                pc = 0x67A2;
            }
            0x67A2 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.c = h.a;
                h.a = h.rd(0xC899);
                pc = 0x67A7;
            }
            0x67A7 => {
                h.cp(h.c);
                if h.carry {
                    pc = 0x67AE;
                    continue;
                }
                pc = 0x67AA;
            }
            0x67AA => {
                h.sub(h.c);
                if !h.carry {
                    pc = 0x67A7;
                    continue;
                }
                pc = 0x67AD;
            }
            0x67AD => {
                h.a = h.c;
                pc = 0x67AE;
            }
            0x67AE => {
                h.c = h.a;
                h.b = 0x00;
                let v = h.bc();
                h.add_hl(v);
                pc = 0x67B2;
            }
            0x67B2 => {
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

/// `$52:$67BB`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_67bb(h: &mut Home) {
    let mut pc: u16 = 0x67BB;
    loop {
        match pc {
            0x67BB => {
                h.set_de(0xDD28);
                pc = 0x67DC;
                continue;
            }
            0x67DC => {
                h.a = h.rd(0xDB89);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$67C0`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_67c0(h: &mut Home) {
    let mut pc: u16 = 0x67C0;
    loop {
        match pc {
            0x67C0 => {
                h.set_de(0xDD29);
                pc = 0x67DC;
                continue;
            }
            0x67DC => {
                h.a = h.rd(0xDB89);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$67C5`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_67c5(h: &mut Home) {
    let mut pc: u16 = 0x67C5;
    loop {
        match pc {
            0x67C5 => {
                h.set_de(0xDD2A);
                pc = 0x67DC;
                continue;
            }
            0x67DC => {
                h.a = h.rd(0xDB89);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$67CA`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_67ca(h: &mut Home) {
    let mut pc: u16 = 0x67CA;
    loop {
        match pc {
            0x67CA => {
                h.set_de(0xDD2B);
                pc = 0x67DC;
                continue;
            }
            0x67DC => {
                h.a = h.rd(0xDB89);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$67CF`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_67cf(h: &mut Home) {
    let mut pc: u16 = 0x67CF;
    loop {
        match pc {
            0x67CF => {
                h.set_de(0xDD2C);
                pc = 0x67DC;
                continue;
            }
            0x67DC => {
                h.a = h.rd(0xDB89);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$67D4`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_67d4(h: &mut Home) {
    let mut pc: u16 = 0x67D4;
    loop {
        match pc {
            0x67D4 => {
                h.set_de(0xDD2D);
                pc = 0x67DC;
                continue;
            }
            0x67DC => {
                h.a = h.rd(0xDB89);
                h.b = h.a;
                let v = h.a;
                h.add(v);
                h.add(h.b);
                let v = h.a;
                h.add(v);
                h.add(h.b);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.de());
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$67D9`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_67d9(h: &mut Home) {
    h.set_de(0xDD2E);
    h.a = h.rd(0xDB89);
    h.b = h.a;
    let v = h.a;
    h.add(v);
    h.add(h.b);
    let v = h.a;
    h.add(v);
    h.add(h.b);
    h.add(h.e);
    h.e = h.a;
    h.a = 0x00;
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
}

/// `$52:$67EC`: reads `$C899`; calls `$52:$5559`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_67ec(h: &mut Home) {
    let mut pc: u16 = 0x67EC;
    loop {
        match pc {
            0x67EC => {
                let v = h.a;
                h.and(v);
                if !h.zero {
                    pc = 0x67F1;
                    continue;
                }
                pc = 0x67EF;
            }
            0x67EF => {
                h.carry = true;
                return;
            }
            0x67F1 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x67F8;
                    continue;
                }
                pc = 0x67F5;
            }
            0x67F5 => {
                pc = 0x6890;
                continue;
            }
            0x67F8 => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x67FF;
                    continue;
                }
                pc = 0x67FC;
            }
            0x67FC => {
                pc = 0x68A2;
                continue;
            }
            0x67FF => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            0x6890 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0xD8);
                return;
            }
            0x68A2 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0x7F);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6802`: reads `$C899`; calls `$52:$5559`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6802(h: &mut Home) {
    let mut pc: u16 = 0x6802;
    loop {
        match pc {
            0x6802 => {
                h.cp(0x02);
                if !h.carry {
                    pc = 0x6807;
                    continue;
                }
                pc = 0x6806;
            }
            0x6806 => {
                return;
            }
            0x6807 => {
                if !h.zero {
                    pc = 0x680C;
                    continue;
                }
                pc = 0x6809;
            }
            0x6809 => {
                pc = 0x6899;
                continue;
            }
            0x680C => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            0x6899 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0xBF);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$680F`: reads `$C899`; calls `$52:$5559`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_680f(h: &mut Home) {
    let mut pc: u16 = 0x680F;
    loop {
        match pc {
            0x680F => {
                let v = h.a;
                h.and(v);
                if !h.zero {
                    pc = 0x6814;
                    continue;
                }
                pc = 0x6812;
            }
            0x6812 => {
                h.carry = true;
                return;
            }
            0x6814 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x681B;
                    continue;
                }
                pc = 0x6818;
            }
            0x6818 => {
                pc = 0x6899;
                continue;
            }
            0x681B => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x6822;
                    continue;
                }
                pc = 0x681F;
            }
            0x681F => {
                pc = 0x68AB;
                continue;
            }
            0x6822 => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            0x6899 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0xBF);
                return;
            }
            0x68AB => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0x66);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6825`: reads `$C899`; calls `$52:$5559`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6825(h: &mut Home) {
    let mut pc: u16 = 0x6825;
    loop {
        match pc {
            0x6825 => {
                let v = h.a;
                h.and(v);
                if !h.zero {
                    pc = 0x682B;
                    continue;
                }
                pc = 0x6828;
            }
            0x6828 => {
                pc = 0x6899;
                continue;
            }
            0x682B => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x6832;
                    continue;
                }
                pc = 0x682F;
            }
            0x682F => {
                pc = 0x68A2;
                continue;
            }
            0x6832 => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x6839;
                    continue;
                }
                pc = 0x6836;
            }
            0x6836 => {
                pc = 0x68B4;
                continue;
            }
            0x6839 => {
                h.carry = true;
                h.carry = !h.carry;
                return;
            }
            0x6899 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0xBF);
                return;
            }
            0x68A2 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0x7F);
                return;
            }
            0x68B4 => {
                b52_5559(h);
                h.a = h.rd(0xC899);
                h.cp(0x3F);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$683C`: reads `$DB56`, `$DB57`; writes `$DB56`, `$DB57`; calls `$52:$69A8`, `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_683c(h: &mut Home) {
    let mut pc: u16 = 0x683C;
    loop {
        match pc {
            0x683C => {
                let v = h.a;
                h.and(v);
                if h.zero {
                    return;
                }
                pc = 0x683E;
            }
            0x683E => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x6845;
                    continue;
                }
                pc = 0x6842;
            }
            0x6842 => {
                pc = 0x68E5;
                continue;
            }
            0x6845 => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x684C;
                    continue;
                }
                pc = 0x6849;
            }
            0x6849 => {
                pc = 0x690D;
                continue;
            }
            0x684C => {
                pc = 0x695D;
                continue;
            }
            0x68E5 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_69a8(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x690D => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6b43(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x695D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB56, h.a);
                h.wr(0xDB57, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$684F`: reads `$DB56`, `$DB57`; writes `$DB56`, `$DB57`; calls `$52:$69C6`, `$52:$69E1`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_684f(h: &mut Home) {
    let mut pc: u16 = 0x684F;
    loop {
        match pc {
            0x684F => {
                let v = h.a;
                h.and(v);
                if h.zero {
                    return;
                }
                pc = 0x6851;
            }
            0x6851 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x6858;
                    continue;
                }
                pc = 0x6855;
            }
            0x6855 => {
                pc = 0x68F9;
                continue;
            }
            0x6858 => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x685F;
                    continue;
                }
                pc = 0x685C;
            }
            0x685C => {
                pc = 0x6921;
                continue;
            }
            0x685F => {
                pc = 0x695D;
                continue;
            }
            0x68F9 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_69c6(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x6921 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_69e1(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x695D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB56, h.a);
                h.wr(0xDB57, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6862`: reads `$DB56`, `$DB57`; writes `$DB56`, `$DB57`; calls `$52:$6980`, `$52:$698B`, `$52:$69C6`, `$52:$69E8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6862(h: &mut Home) {
    let mut pc: u16 = 0x6862;
    loop {
        match pc {
            0x6862 => {
                let v = h.a;
                h.and(v);
                if !h.zero {
                    pc = 0x6868;
                    continue;
                }
                pc = 0x6865;
            }
            0x6865 => {
                pc = 0x68BD;
                continue;
            }
            0x6868 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x686F;
                    continue;
                }
                pc = 0x686C;
            }
            0x686C => {
                pc = 0x68D1;
                continue;
            }
            0x686F => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x6876;
                    continue;
                }
                pc = 0x6873;
            }
            0x6873 => {
                pc = 0x68F9;
                continue;
            }
            0x6876 => {
                pc = 0x6935;
                continue;
            }
            0x68BD => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6980(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x68D1 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_698b(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x68F9 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_69c6(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x6935 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_69e8(h);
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

/// `$52:$6879`: reads `$DB56`, `$DB57`; writes `$DB56`, `$DB57`; calls `$52:$69C6`, `$52:$6B3F`, `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6879(h: &mut Home) {
    let mut pc: u16 = 0x6879;
    loop {
        match pc {
            0x6879 => {
                let v = h.a;
                h.and(v);
                if !h.zero {
                    pc = 0x687F;
                    continue;
                }
                pc = 0x687C;
            }
            0x687C => {
                pc = 0x68F9;
                continue;
            }
            0x687F => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x6886;
                    continue;
                }
                pc = 0x6883;
            }
            0x6883 => {
                pc = 0x690D;
                continue;
            }
            0x6886 => {
                h.cp(0x02);
                if !h.zero {
                    pc = 0x688D;
                    continue;
                }
                pc = 0x688A;
            }
            0x688A => {
                pc = 0x6949;
                continue;
            }
            0x688D => {
                pc = 0x695D;
                continue;
            }
            0x68F9 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_69c6(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x690D => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6b43(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x6949 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6b3f(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                return;
            }
            0x695D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB56, h.a);
                h.wr(0xDB57, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6965`: reads `$DB56`, `$DB57`; writes `$DB56`, `$DB57`; calls `$52:$6979`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6965(h: &mut Home) {
    h.a = h.rd(0xDB56);
    h.l = h.a;
    h.a = h.rd(0xDB57);
    h.h = h.a;
    b52_6979(h);
    h.a = h.l;
    h.wr(0xDB56, h.a);
    h.a = h.h;
    h.wr(0xDB57, h.a);
}

/// `$52:$6979`: calls `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6979(h: &mut Home) {
    h.b = h.h;
    h.c = h.l;
    b52_6b43(h);
    let v = h.bc();
    h.add_hl(v);
}

/// `$52:$6980`: calls `$52:$6B2E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6980(h: &mut Home) {
    h.b = h.h;
    h.c = h.l;
    b52_6b2e(h);
    let v = h.bc();
    h.add_hl(v);
    b52_6b2e(h);
    let v = h.bc();
    h.add_hl(v);
}

/// `$52:$698B`: calls `$52:$6B2A`, `$52:$6B2E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_698b(h: &mut Home) {
    h.b = h.h;
    h.c = h.l;
    b52_6b2a(h);
    let v = h.bc();
    h.add_hl(v);
    b52_6b2e(h);
    let v = h.bc();
    h.add_hl(v);
}

/// `$52:$69A8`: calls home routines `$00:$1DE6`, `$00:$1E1E`; hands off to `$1DE6`, `$1E1E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_69a8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
    h.b = h.h;
    h.c = h.l;
    h.a = 0x55;
    h.call_out(0x1DE6);
    h.a = 0x64;
    h.call_out(0x1E1E);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
}

/// `$52:$69B7`: calls home routines `$00:$1DE6`, `$00:$1E1E`; hands off to `$1DE6`, `$1E1E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_69b7(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
    h.b = h.h;
    h.c = h.l;
    h.a = 0x08;
    h.call_out(0x1DE6);
    h.a = 0x0A;
    h.call_out(0x1E1E);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
}

/// `$52:$69C6`: calls `$52:$6B32`, `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_69c6(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.bc());
    b52_6b43(h);
    h.b = h.h;
    h.c = h.l;
    b52_6b32(h);
    let v = h.bc();
    h.add_hl(v);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
}

/// `$52:$69D2`: calls home routines `$00:$1DE6`, `$00:$1E1E`; hands off to `$1DE6`, `$1E1E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_69d2(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.de());
    h.b = h.h;
    h.c = h.l;
    h.a = 0x06;
    h.call_out(0x1DE6);
    h.a = 0x0A;
    h.call_out(0x1E1E);
    let v = st.pop().unwrap_or(0);
    h.set_de(v);
}

/// `$52:$69E1`: calls `$52:$69B7`, `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_69e1(h: &mut Home) {
    b52_69b7(h);
    b52_6b43(h);
}

/// `$52:$69E8`: calls `$52:$69D2`, `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_69e8(h: &mut Home) {
    b52_69d2(h);
    b52_6b43(h);
}

/// `$52:$69EF`: calls home routines `$00:$2F45`, `$00:$2FDA`, `$00:$2FE8`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_69ef(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    st.push(h.bc());
    h.b = h.a;
    dispatch_home("word_table_front:2", h);
    st.push(h.hl());
    h.a = h.b;
    dispatch_home("word_table_front:0", h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    h.call_out(0x2F45);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$6A01`: calls home routines `$00:$2F45`, `$00:$2FE1`, `$00:$2FEF`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6a01(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    st.push(h.bc());
    h.b = h.a;
    dispatch_home("word_table_front:3", h);
    st.push(h.hl());
    h.a = h.b;
    dispatch_home("word_table_front:1", h);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    h.call_out(0x2F45);
    let v = st.pop().unwrap_or(0);
    h.set_bc(v);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$6A13`: reads `$C86C`, `$DB4C`; writes `$DB4C`; calls home routines `$00:$2F45`, `$00:$2FD3`; calls `$52:$52B1`; hands off to `$2F45`, `$2FD3`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6a13(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6A13;
    loop {
        match pc {
            0x6A13 => {
                h.wr(0xDB4C, h.a);
                h.call_out(0x2FD3);
                h.set_bc(0x03E7);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x6A45;
                    continue;
                }
                pc = 0x6A21;
            }
            0x6A21 => {
                st.push(h.hl());
                h.a = h.rd(0xDB4C);
                b52_52b1(h);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6A35;
                    continue;
                }
                pc = 0x6A2E;
            }
            0x6A2E => {
                h.a = h.rd(0xDB4C);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x6A39;
                    continue;
                }
                pc = 0x6A35;
            }
            0x6A35 => {
                let v = h.c;
                let v = h.sla(v);
                h.c = v;
                let v = h.b;
                let v = h.rl(v);
                h.b = v;
                pc = 0x6A39;
            }
            0x6A39 => {
                let v = h.c;
                let v = h.sla(v);
                h.c = v;
                let v = h.b;
                let v = h.rl(v);
                h.b = v;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x6A45;
                    continue;
                }
                pc = 0x6A43;
            }
            0x6A43 => {
                h.carry = true;
                return;
            }
            0x6A45 => {
                if h.zero {
                    pc = 0x6A43;
                    continue;
                }
                pc = 0x6A47;
            }
            0x6A47 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6A49`: reads `$DB4C`; writes `$DB4C`, `$DD74`; calls home routines `$00:$2F45`; calls `$52:$52C6`, `$52:$6AB1`, `$52:$6AF5`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6a49(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6A49;
    loop {
        match pc {
            0x6A49 => {
                h.wr(0xDB4C, h.a);
                h.set_hl(0xDC03);
                b52_6ab1(h);
                h.set_bc(0x01FF);
                h.call_out(0x2F45);
                if h.zero {
                    pc = 0x6A73;
                    continue;
                }
                pc = 0x6A5A;
            }
            0x6A5A => {
                if !h.carry {
                    pc = 0x6A73;
                    continue;
                }
                pc = 0x6A5C;
            }
            0x6A5C => {
                st.push(h.hl());
                h.a = h.rd(0xDB4C);
                b52_52c6(h);
                h.a = h.rd(0xDB4C);
                h.wr(0xDD74, h.a);
                b52_6af5(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.call_out(0x2F45);
                if !h.carry {
                    pc = 0x6A73;
                    continue;
                }
                pc = 0x6A72;
            }
            0x6A72 => {
                return;
            }
            0x6A73 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6A75`: writes `$DB4C`, `$DB4D`, `$DB4E`, `$DB4F`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6a75(h: &mut Home) {
    h.a = h.l;
    h.wr(0xDB4C, h.a);
    h.a = h.h;
    h.wr(0xDB4D, h.a);
    h.a = h.e;
    h.wr(0xDB4E, h.a);
    h.a = h.d;
    h.wr(0xDB4F, h.a);
    h.set_hl(0x5101);
    h.call_out(0x0010);
}

/// `$52:$6AB1`: calls `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6ab1(h: &mut Home) {
    b52_6ab8(h);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
}

/// `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6ab8(h: &mut Home) {
    let v = h.a;
    h.add(v);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
}

/// `$52:$6AC0`: reads `$DA33`; writes `$DA31`; calls `$52:$6ACF`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6ac0(h: &mut Home) {
    b52_6acf(h);
    h.a = h.rd(h.hl());
    h.wr(0xDA31, h.a);
    h.set_hl(0x0301);
    h.call_out(0x0010);
    h.a = h.rd(0xDA33);
}

/// `$52:$6ACF`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6acf(h: &mut Home) {
    h.a = h.rd(0xDB89);
    h.set_hl(0xDC3C);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
}

/// `$52:$6ADC`: reads `$DB88`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6adc(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6ADC;
    loop {
        match pc {
            0x6ADC => {
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x6ADF;
            }
            0x6ADF => {
                st.push(h.bc());
                st.push(h.hl());
                h.b = h.a;
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x04);
                h.a = h.b;
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6AF5`: reads `$C86C`, `$DD74`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6af5(h: &mut Home) {
    let mut pc: u16 = 0x6AF5;
    loop {
        match pc {
            0x6AF5 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6B02;
                    continue;
                }
                pc = 0x6AFB;
            }
            0x6AFB => {
                h.a = h.rd(0xDD74);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x6B06;
                    continue;
                }
                pc = 0x6B02;
            }
            0x6B02 => {
                let v = h.c;
                let v = h.sla(v);
                h.c = v;
                let v = h.b;
                let v = h.rl(v);
                h.b = v;
                pc = 0x6B06;
            }
            0x6B06 => {
                let v = h.c;
                let v = h.sla(v);
                h.c = v;
                let v = h.b;
                let v = h.rl(v);
                h.b = v;
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6B0B`: reads `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b0b(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    h.a = h.rd(0xDB89);
    h.set_hl(0xDD13);
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.wr(h.hl(), 0x03);
    let v = st.pop().unwrap_or(0);
    h.a = (v >> 8) as u8;
    h.zero = v & 0x80 != 0;
    h.carry = v & 0x10 != 0;
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$6B21`: reads `$DB4C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b21(h: &mut Home) {
    h.set_hl(0x5310);
    h.call_out(0x0010);
    h.a = h.rd(0xDB4C);
    let v = h.a;
    h.or(v);
}

/// `$52:$6B2A` (also entered at `$52:$6B2E`, `$52:$6B32`).
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b2a(h: &mut Home) {
    let v = h.b;
    let v = h.srl(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.b;
    let v = h.srl(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.b;
    let v = h.srl(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
}

/// `$52:$6B2E` (also entered at `$52:$6B32`).
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b2e(h: &mut Home) {
    let v = h.b;
    let v = h.srl(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
    let v = h.b;
    let v = h.srl(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
}

/// `$52:$6B32`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b32(h: &mut Home) {
    let v = h.b;
    let v = h.srl(v);
    h.b = v;
    let v = h.c;
    let v = h.rr(v);
    h.c = v;
}

/// `$52:$6B37` (also entered at `$52:$6B3B`, `$52:$6B3F`, `$52:$6B43`).
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b37(h: &mut Home) {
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
}

/// `$52:$6B3B` (also entered at `$52:$6B3F`, `$52:$6B43`).
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b3b(h: &mut Home) {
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
}

/// `$52:$6B3F` (also entered at `$52:$6B43`).
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b3f(h: &mut Home) {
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
}

/// `$52:$6B43`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b43(h: &mut Home) {
    let v = h.h;
    let v = h.srl(v);
    h.h = v;
    let v = h.l;
    let v = h.rr(v);
    h.l = v;
}

/// `$52:$6B48` (also entered at `$52:$6B4C`): reads `$C86C`, `$DB50`; writes `$DB4D`; calls home routines `$00:$0C80`, `$00:$2229`; calls `$52:$6B4C`, `$52:$6B99`; hands off to `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b48(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6B48;
    loop {
        match pc {
            0x6B48 => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x6B66;
                    continue;
                }
                pc = 0x6B4C;
            }
            0x6B4C => {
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
                pc = 0x6B5B;
            }
            0x6B5B => {
                h.a = h.rd(h.hl());
                h.cp(0xF0);
                if h.zero {
                    return;
                }
                pc = 0x6B5F;
            }
            0x6B5F => {
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x6B5B;
                continue;
            }
            0x6B62 => {
                h.a = h.b;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                b52_6b4c(h);
                return;
            }
            0x6B66 => {
                st.push(h.bc());
                h.b = h.a;
                h.and(0x03);
                h.cp(0x03);
                h.a = h.b;
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if h.zero {
                    pc = 0x6B8F;
                    continue;
                }
                pc = 0x6B70;
            }
            0x6B70 => {
                st.push(h.bc());
                h.b = h.a;
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6B62;
                    continue;
                }
                pc = 0x6B78;
            }
            0x6B78 => {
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
                    pc = 0x6B8C;
                    continue;
                }
                pc = 0x6B8B;
            }
            0x6B8B => {
                h.a = h.b;
                pc = 0x6B8C;
            }
            0x6B8C => {
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                if !h.zero {
                    pc = 0x6BB7;
                    continue;
                }
                pc = 0x6B8F;
            }
            0x6B8F => {
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                b52_6b99(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.set_hl(0x5104);
                h.call_out(0x0010);
                return;
            }
            0x6BB7 => {
                b52_6b4c(h);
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
                    pc = 0x6BE3;
                    continue;
                }
                pc = 0x6BD5;
            }
            0x6BD5 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x6BED;
                    continue;
                }
                pc = 0x6BD9;
            }
            0x6BD9 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x6C09;
                    continue;
                }
                pc = 0x6BDD;
            }
            0x6BDD => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x6C09;
                    continue;
                }
                pc = 0x6BE1;
            }
            0x6BE1 => {
                pc = 0x6C18;
                continue;
            }
            0x6BE3 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x6C0E;
                    continue;
                }
                pc = 0x6BE7;
            }
            0x6BE7 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if h.zero {
                    pc = 0x6C09;
                    continue;
                }
                pc = 0x6BEB;
            }
            0x6BEB => {
                pc = 0x6C18;
                continue;
            }
            0x6BED => {
                h.d = 0x00;
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_sub(1));
                h.set_hl(h.hl().wrapping_sub(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x6BF7;
                    continue;
                }
                pc = 0x6BF6;
            }
            0x6BF6 => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                pc = 0x6BF7;
            }
            0x6BF7 => {
                h.set_hl(h.hl().wrapping_add(1));
                let v = h.rd(h.hl());
                h.cp(v);
                if !h.zero {
                    pc = 0x6BFC;
                    continue;
                }
                pc = 0x6BFB;
            }
            0x6BFB => {
                let v = h.d;
                let v = h.inc8(v);
                h.d = v;
                pc = 0x6BFC;
            }
            0x6BFC => {
                h.a = h.d;
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6C18;
                    continue;
                }
                pc = 0x6C00;
            }
            0x6C00 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x6C0E;
                    continue;
                }
                pc = 0x6C04;
            }
            0x6C04 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = 0x03;
                pc = 0x6C11;
                continue;
            }
            0x6C09 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = 0x01;
                pc = 0x6C11;
                continue;
            }
            0x6C0E => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = 0x02;
                pc = 0x6C11;
            }
            0x6C11 => {
                h.wr(0xDB4D, h.a);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), 0xF0);
                return;
            }
            0x6C18 => {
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

/// `$52:$6B4C`: calls home routines `$00:$0C80`, `$00:$2229`; hands off to `$0C80`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b4c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6B4C;
    loop {
        match pc {
            0x6B4C => {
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
                pc = 0x6B5B;
            }
            0x6B5B => {
                h.a = h.rd(h.hl());
                h.cp(0xF0);
                if h.zero {
                    return;
                }
                pc = 0x6B5F;
            }
            0x6B5F => {
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x6B5B;
                continue;
            }
            _ => return,
        }
    }
}

/// `$52:$6B99`: writes `$DB5E`, `$DB5F`, `$DB60`; calls home routines `$00:$097A`; hands off to `$097A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6b99(h: &mut Home) {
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

/// `$52:$6C23`: reads `$DB89`; writes `$DB4E`, `$DB4F`, `$DB50`; calls `$52:$6B48`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6c23(h: &mut Home) {
    h.set_hl(0xC180);
    h.a = h.l;
    h.wr(0xDB4E, h.a);
    h.a = h.h;
    h.wr(0xDB4F, h.a);
    h.a = h.rd(0xDB89);
    h.wr(0xDB50, h.a);
    b52_6b48(h);
}

/// `$52:$6C4D`: reads `$D9ED`, `$D9EF`, `$D9F0`, `$DA33`, `$DA82`, `$DB4C`, `$DB53`, `$DB77` ...; writes `$C822`, `$C823`, `$C8DA`, `$D9ED`, `$D9EF`, `$D9F0`, `$DA33`, `$DB50` ...; dispatches through `rst $00` jump tables of 28 entries; calls home routines `$00:$097A`, `$00:$0C80`, `$00:$2F6C`, `$00:$2FA5`; calls `$52:$5589`, `$52:$6B48`, `$52:$6C98`, `$52:$6CB2`, `$52:$6D56`, `$52:$6E2B`, `$52:$6E74`, `$52:$6FFA` ...; hands off to `$097A`, `$0C80`, `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6c4d(h: &mut Home) {
    let mut pc: u16 = 0x6C4D;
    loop {
        match pc {
            0x6C4D => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6C5C;
                    continue;
                }
                pc = 0x6C53;
            }
            0x6C53 => {
                h.set_hl(0x5F05);
                h.call_out(0x0010);
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6C5C;
            }
            0x6C5C => {
                h.a = h.rd(0xD9ED);
                h.set_hl(0x6C60);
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
            0x6F56 => {
                h.set_hl(0x5311);
                h.call_out(0x0010);
                return;
            }
            0x727A => {
                h.a = h.rd(0xDB78);
                h.cp(0xD5);
                if !h.zero {
                    pc = 0x7286;
                    continue;
                }
                pc = 0x7281;
            }
            0x7281 => {
                h.set_hl(0x5408);
                h.call_out(0x0010);
                return;
            }
            0x7286 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EF, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F0, h.a);
                h.a = 0x80;
                h.wr(0xC8DA, h.a);
                h.a = 0x10;
                h.wr(0xDB88, h.a);
                h.set_hl(0x580D);
                h.call_out(0x0010);
                h.a = 0x00;
                h.wr(0xDB8A, h.a);
                h.set_de(0xCA42);
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.a = h.rd(0xDB78);
                h.sub(0xAF);
                h.l = h.a;
                h.h = 0x08;
                h.set_de(0xC190);
                h.call_out(0x097A);
                h.set_hl(0xC1A0);
                h.a = h.rd(0xDB77);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                h.set_hl(0x5807);
                h.call_out(0x0010);
                h.a = 0x18;
                h.wr(0xDA33, h.a);
                h.a = h.rd(0xDB4C);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDB78);
                h.cp(0xC2);
                if h.carry {
                    pc = 0x72FB;
                    continue;
                }
                pc = 0x72DF;
            }
            0x72DF => {
                h.cp(0xC7);
                if !h.carry {
                    pc = 0x72FB;
                    continue;
                }
                pc = 0x72E3;
            }
            0x72E3 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDB77);
                h.cp(0x04);
                if !h.zero {
                    pc = 0x72FB;
                    continue;
                }
                pc = 0x72EF;
            }
            0x72EF => {
                h.a = h.rd(0xDC40);
                h.cp(0xD7);
                if !h.zero {
                    pc = 0x72FB;
                    continue;
                }
                pc = 0x72F6;
            }
            0x72F6 => {
                h.a = 0x14;
                h.wr(0xD9ED, h.a);
                pc = 0x72FB;
            }
            0x72FB => {
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB77);
                h.wr(0xDB52, h.a);
                h.a = 0x10;
                h.wr(0xDB88, h.a);
                return;
            }
            0x730F => {
                h.set_hl(0xC180);
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                h.a = 0xBA;
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x0C;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xDB78);
                h.cp(0xC2);
                if h.carry {
                    return;
                }
                pc = 0x7334;
            }
            0x7334 => {
                h.a = 0x01;
                h.wr(0xDB8A, h.a);
                return;
            }
            0x733A => {
                h.a = h.rd(0xDB77);
                h.set_hl(0xDB07);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0xC0);
                if !h.zero {
                    pc = 0x730F;
                    continue;
                }
                pc = 0x7348;
            }
            0x7348 => {
                h.set_hl(0xD9EF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b52_5589(h);
                return;
            }
            0x7350 => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x735B;
                    continue;
                }
                pc = 0x7356;
            }
            0x7356 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x735B => {
                h.a = h.rd(0xD9EF);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x7375;
                    continue;
                }
                pc = 0x7361;
            }
            0x7361 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x73B3;
                    continue;
                }
                pc = 0x7365;
            }
            0x7365 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x73BC;
                    continue;
                }
                pc = 0x7369;
            }
            0x7369 => {
                h.cp(0x03);
                if h.zero {
                    pc = 0x733A;
                    continue;
                }
                pc = 0x736D;
            }
            0x736D => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x73F0;
                    continue;
                }
                pc = 0x7372;
            }
            0x7372 => {
                pc = 0x73F0;
                continue;
            }
            0x7375 => {
                h.a = h.rd(0xDB77);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x739D;
                    continue;
                }
                pc = 0x737D;
            }
            0x737D => {
                h.a = h.rd(0xDB78);
                h.cp(0xBB);
                if h.zero {
                    pc = 0x739D;
                    continue;
                }
                pc = 0x7384;
            }
            0x7384 => {
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.a = 0xBB;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x0C;
                h.wr(0xD9ED, h.a);
                h.a = 0x00;
                h.wr(0xDB8A, h.a);
                return;
            }
            0x739D => {
                h.set_hl(0xD9EF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB77);
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB78);
                h.wr(0xDB8A, h.a);
                b52_75b5(h);
                if h.carry {
                    return;
                }
                pc = 0x73B1;
            }
            0x73B1 => {
                pc = 0x7384;
                continue;
            }
            0x73B3 => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.set_hl(0xD9EF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x73BC => {
                h.set_hl(0xD9EF);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9F0);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDD68);
                h.cp(0x02);
                if !h.zero {
                    return;
                }
                pc = 0x73CA;
            }
            0x73CA => {
                h.a = h.rd(0xDB53);
                h.b = h.a;
                h.a = h.rd(0xD9F0);
                h.cp(h.b);
                if h.zero {
                    return;
                }
                pc = 0x73D3;
            }
            0x73D3 => {
                h.a = h.rd(0xDB89);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDB89, h.a);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    return;
                }
                pc = 0x73DF;
            }
            0x73DF => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x73D3;
                    continue;
                }
                pc = 0x73E7;
            }
            0x73E7 => {
                h.set_hl(0xD9EF);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9EF);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x73F0 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F0, h.a);
                h.a = h.rd(0xDD6B);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7408;
                    continue;
                }
                pc = 0x73FA;
            }
            0x73FA => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x04;
                h.wr(0xD9EF, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            0x7408 => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xDD6B, h.a);
                h.a = 0x0A;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x6C98 => {
                b52_6c98(h);
                return;
            }
            0x6CB2 => {
                b52_6cb2(h);
                return;
            }
            0x6D56 => {
                b52_6d56(h);
                return;
            }
            0x6E2B => {
                b52_6e2b(h);
                return;
            }
            0x6E74 => {
                b52_6e74(h);
                return;
            }
            0x6FFA => {
                b52_6ffa(h);
                return;
            }
            0x7227 => {
                b52_7227(h);
                return;
            }
            0x7242 => {
                b52_7242(h);
                return;
            }
            0x7416 => {
                b52_7416(h);
                return;
            }
            0x7474 => {
                b52_7474(h);
                return;
            }
            0x74ED => {
                b52_74ed(h);
                return;
            }
            0x74F1 => {
                b52_74f1(h);
                return;
            }
            0x7590 => {
                b52_7590(h);
                return;
            }
            0x7599 => {
                b52_7599(h);
                return;
            }
            0x75A3 => {
                b52_75a3(h);
                return;
            }
            0x75A8 => {
                b52_75a8(h);
                return;
            }
            0x75B4 => {
                b52_75b4(h);
                return;
            }
            0x7EB5 => {
                b52_7eb5(h);
                return;
            }
            0x7ED9 => {
                b52_7ed9(h);
                return;
            }
            0x7EDE => {
                b52_7ede(h);
                return;
            }
            0x7EE3 => {
                b52_7ee3(h);
                return;
            }
            0x7EE8 => {
                b52_7ee8(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6C98`: reads `$D9ED`, `$DB4C`, `$DB77`, `$DB78`, `$DC40`; writes `$C822`, `$C823`, `$C8DA`, `$D9ED`, `$D9EF`, `$D9F0`, `$DA33`, `$DB50` ...; calls home routines `$00:$097A`, `$00:$0C80`; calls `$52:$6B48`; hands off to `$097A`, `$0C80`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6c98(h: &mut Home) {
    let mut pc: u16 = 0x6C98;
    loop {
        match pc {
            0x6C98 => {
                h.set_hl(0x5300);
                h.call_out(0x0010);
                h.a = h.rd(0xD9ED);
                h.cp(0x09);
                if !h.zero {
                    return;
                }
                pc = 0x6CA2;
            }
            0x6CA2 => {
                let v = h.a;
                h.xor(v);
                h.set_hl(0xD9EE);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xFF;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = 0xFE;
                h.wr(h.hl(), h.a);
                pc = 0x727A;
                continue;
            }
            0x727A => {
                h.a = h.rd(0xDB78);
                h.cp(0xD5);
                if !h.zero {
                    pc = 0x7286;
                    continue;
                }
                pc = 0x7281;
            }
            0x7281 => {
                h.set_hl(0x5408);
                h.call_out(0x0010);
                return;
            }
            0x7286 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EF, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F0, h.a);
                h.a = 0x80;
                h.wr(0xC8DA, h.a);
                h.a = 0x10;
                h.wr(0xDB88, h.a);
                h.set_hl(0x580D);
                h.call_out(0x0010);
                h.a = 0x00;
                h.wr(0xDB8A, h.a);
                h.set_de(0xCA42);
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.a = h.rd(0xDB78);
                h.sub(0xAF);
                h.l = h.a;
                h.h = 0x08;
                h.set_de(0xC190);
                h.call_out(0x097A);
                h.set_hl(0xC1A0);
                h.a = h.rd(0xDB77);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                h.set_hl(0x5807);
                h.call_out(0x0010);
                h.a = 0x18;
                h.wr(0xDA33, h.a);
                h.a = h.rd(0xDB4C);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDB78);
                h.cp(0xC2);
                if h.carry {
                    pc = 0x72FB;
                    continue;
                }
                pc = 0x72DF;
            }
            0x72DF => {
                h.cp(0xC7);
                if !h.carry {
                    pc = 0x72FB;
                    continue;
                }
                pc = 0x72E3;
            }
            0x72E3 => {
                h.a = 0x01;
                h.wr(0xC822, h.a);
                h.a = h.rd(0xDB77);
                h.cp(0x04);
                if !h.zero {
                    pc = 0x72FB;
                    continue;
                }
                pc = 0x72EF;
            }
            0x72EF => {
                h.a = h.rd(0xDC40);
                h.cp(0xD7);
                if !h.zero {
                    pc = 0x72FB;
                    continue;
                }
                pc = 0x72F6;
            }
            0x72F6 => {
                h.a = 0x14;
                h.wr(0xD9ED, h.a);
                pc = 0x72FB;
            }
            0x72FB => {
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB77);
                h.wr(0xDB52, h.a);
                h.a = 0x10;
                h.wr(0xDB88, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6CB2` (also entered at `$52:$6D56`): reads `$C863`, `$C86C`, `$D9ED`, `$D9EE`, `$DA82`, `$DB56`, `$DB57`, `$DB88` ...; writes `$C1C9`, `$D9ED`, `$D9EE`, `$D9F1`, `$DD72`; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$41CD`, `$52:$41D4`, `$52:$41DB`, `$52:$41E2`, `$52:$41E9`, `$52:$41F0`, `$52:$41F7`, `$52:$422B` ...; hands off to `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6cb2(h: &mut Home) {
    let mut pc: u16 = 0x6CB2;
    loop {
        match pc {
            0x6CB2 => {
                h.a = h.rd(0xD9EE);
                h.cp(0x0B);
                if h.zero {
                    pc = 0x6CC7;
                    continue;
                }
                pc = 0x6CB9;
            }
            0x6CB9 => {
                h.cp(0x10);
                if h.zero {
                    pc = 0x6CF2;
                    continue;
                }
                pc = 0x6CBD;
            }
            0x6CBD => {
                h.set_hl(0x5305);
                h.call_out(0x0010);
                h.a = h.rd(0xD9EE);
                h.cp(0x0B);
                if !h.zero {
                    return;
                }
                pc = 0x6CC7;
            }
            0x6CC7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xC1C9, h.a);
                h.a = h.rd(0xDB8A);
                h.c = h.a;
                h.b = 0x00;
                h.set_hl(0x4011);
                let v = h.bc();
                h.add_hl(v);
                let v = h.bc();
                h.add_hl(v);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                match h.hl() {
                    0x41CD => b52_41cd(h),
                    0x41D4 => b52_41d4(h),
                    0x41DB => b52_41db(h),
                    0x41E2 => b52_41e2(h),
                    0x41E9 => b52_41e9(h),
                    0x41F0 => b52_41f0(h),
                    0x41F7 => b52_41f7(h),
                    0x422B => b52_422b(h),
                    0x4235 => b52_4235(h),
                    0x427C => b52_427c(h),
                    0x42AA => b52_42aa(h),
                    0x42D8 => b52_42d8(h),
                    0x4308 => b52_4308(h),
                    0x4330 => b52_4330(h),
                    0x434A => b52_434a(h),
                    0x436D => b52_436d(h),
                    0x4385 => b52_4385(h),
                    0x43A8 => b52_43a8(h),
                    0x43C0 => b52_43c0(h),
                    0x43FB => b52_43fb(h),
                    0x4415 => b52_4415(h),
                    0x4434 => b52_4434(h),
                    0x446C => b52_446c(h),
                    0x4479 => b52_4479(h),
                    0x447F => b52_447f(h),
                    0x44C4 => b52_44c4(h),
                    0x44F8 => b52_44f8(h),
                    0x457E => b52_457e(h),
                    0x458F => b52_458f(h),
                    0x45A7 => b52_45a7(h),
                    0x45D8 => b52_45d8(h),
                    0x45FE => b52_45fe(h),
                    0x4616 => b52_4616(h),
                    0x4625 => b52_4625(h),
                    0x462F => b52_462f(h),
                    0x464C => b52_464c(h),
                    0x4653 => b52_4653(h),
                    0x467C => b52_467c(h),
                    0x4683 => b52_4683(h),
                    0x46BE => b52_46be(h),
                    0x46CF => b52_46cf(h),
                    0x470F => b52_470f(h),
                    0x4720 => b52_4720(h),
                    0x472A => b52_472a(h),
                    0x4734 => b52_4734(h),
                    0x473E => b52_473e(h),
                    0x4748 => b52_4748(h),
                    0x4752 => b52_4752(h),
                    0x475C => b52_475c(h),
                    0x4766 => b52_4766(h),
                    0x4770 => b52_4770(h),
                    0x477A => b52_477a(h),
                    0x4784 => b52_4784(h),
                    0x478E => b52_478e(h),
                    0x4798 => b52_4798(h),
                    0x480C => b52_480c(h),
                    0x4888 => b52_4888(h),
                    0x4897 => b52_4897(h),
                    0x48B4 => b52_48b4(h),
                    0x4918 => b52_4918(h),
                    0x492B => b52_492b(h),
                    0x4932 => b52_4932(h),
                    0x493C => b52_493c(h),
                    0x4946 => b52_4946(h),
                    0x494D => b52_494d(h),
                    0x4954 => b52_4954(h),
                    0x497B => b52_497b(h),
                    0x49D2 => b52_49d2(h),
                    0x4A00 => b52_4a00(h),
                    0x4A22 => b52_4a22(h),
                    0x4A57 => b52_4a57(h),
                    0x4A7B => b52_4a7b(h),
                    0x4AA3 => b52_4aa3(h),
                    0x4AC5 => b52_4ac5(h),
                    0x4AE7 => b52_4ae7(h),
                    0x4B34 => b52_4b34(h),
                    0x4B68 => b52_4b68(h),
                    0x4B92 => b52_4b92(h),
                    0x4BA1 => b52_4ba1(h),
                    0x4BAB => b52_4bab(h),
                    0x4BB6 => b52_4bb6(h),
                    0x4BD0 => b52_4bd0(h),
                    0x4C31 => b52_4c31(h),
                    0x4C3B => b52_4c3b(h),
                    0x4C72 => b52_4c72(h),
                    0x4C81 => b52_4c81(h),
                    0x4CA5 => b52_4ca5(h),
                    0x4CDC => b52_4cdc(h),
                    0x4D0A => b52_4d0a(h),
                    0x4D38 => b52_4d38(h),
                    0x4D92 => b52_4d92(h),
                    0x4DE9 => b52_4de9(h),
                    0x4E0A => b52_4e0a(h),
                    0x4E0E => b52_4e0e(h),
                    0x4E15 => b52_4e15(h),
                    0x4E1F => b52_4e1f(h),
                    0x4E29 => b52_4e29(h),
                    0x4E33 => b52_4e33(h),
                    0x4E3A => b52_4e3a(h),
                    0x4E6D => b52_4e6d(h),
                    0x4E8A => b52_4e8a(h),
                    0x4EA4 => b52_4ea4(h),
                    0x4EBE => b52_4ebe(h),
                    0x4ED8 => b52_4ed8(h),
                    0x4EE3 => b52_4ee3(h),
                    0x4EE7 => b52_4ee7(h),
                    0x4EF9 => b52_4ef9(h),
                    0x4F2C => b52_4f2c(h),
                    0x4F35 => b52_4f35(h),
                    0x4F54 => b52_4f54(h),
                    0x4F7F => b52_4f7f(h),
                    0x4FA1 => b52_4fa1(h),
                    0x4FCC => b52_4fcc(h),
                    0x4FFC => b52_4ffc(h),
                    0x501F => b52_501f(h),
                    _ => h.call_out(h.hl()),
                }
                h.a = h.rd(0xD9EE);
                h.cp(0x0C);
                if !h.zero {
                    return;
                }
                pc = 0x6CE3;
            }
            0x6CE3 => {
                h.a = h.rd(0xD9ED);
                h.cp(0x01);
                if !h.zero {
                    return;
                }
                pc = 0x6CE9;
            }
            0x6CE9 => {
                h.set_hl(0x5305);
                h.call_out(0x0010);
                return;
            }
            0x6CF2 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x29);
                if h.zero {
                    pc = 0x6D20;
                    continue;
                }
                pc = 0x6D01;
            }
            0x6D01 => {
                h.cp(0xAA);
                if h.zero {
                    pc = 0x6D0A;
                    continue;
                }
                pc = 0x6D05;
            }
            0x6D05 => {
                h.cp(0xD5);
                if !h.zero {
                    pc = 0x6D56;
                    continue;
                }
                pc = 0x6D0A;
            }
            0x6D0A => {
                h.a = 0x04;
                h.wr(0xD9ED, h.a);
                b52_6684(h);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 4);
                h.wr(h.hl(), v);
                b52_6e74(h);
                return;
            }
            0x6D20 => {
                h.a = 0x05;
                h.wr(0xD9ED, h.a);
                b52_5f5e(h);
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) | (1 << 5);
                h.wr(h.hl(), v);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6F56;
                    continue;
                }
                pc = 0x6D3E;
            }
            0x6D3E => {
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x6F56;
                    continue;
                }
                pc = 0x6D46;
            }
            0x6D46 => {
                h.and(0x03);
                h.set_hl(0xC1CA);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(0xDB89);
                h.wr(h.hl(), h.a);
                return;
            }
            0x6D56 => {
                h.a = h.rd(0xDD80);
                h.set_hl(0xDD9A);
                let v = h.rd(h.hl());
                h.and(v);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x6D60;
            }
            0x6D60 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6D65;
            }
            0x6D65 => {
                h.a = h.rd(0xDB8A);
                h.cp(0xA4);
                if h.zero {
                    pc = 0x6D70;
                    continue;
                }
                pc = 0x6D6C;
            }
            0x6D6C => {
                h.cp(0xA2);
                if !h.zero {
                    pc = 0x6D77;
                    continue;
                }
                pc = 0x6D70;
            }
            0x6D70 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6E6F;
                continue;
            }
            0x6D77 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD72, h.a);
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB8A);
                h.cp(0x1A);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6D8B;
            }
            0x6D8B => {
                h.cp(0x75);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6D90;
            }
            0x6D90 => {
                h.cp(0x76);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6D95;
            }
            0x6D95 => {
                h.cp(0x15);
                if h.carry {
                    pc = 0x6DB0;
                    continue;
                }
                pc = 0x6D99;
            }
            0x6D99 => {
                h.cp(0x71);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6D9E;
            }
            0x6D9E => {
                h.cp(0x37);
                if h.zero {
                    pc = 0x6DB0;
                    continue;
                }
                pc = 0x6DA2;
            }
            0x6DA2 => {
                h.cp(0x38);
                if h.zero {
                    pc = 0x6DB0;
                    continue;
                }
                pc = 0x6DA6;
            }
            0x6DA6 => {
                h.cp(0x3A);
                if h.carry {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DAB;
            }
            0x6DAB => {
                h.cp(0x94);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DB0;
            }
            0x6DB0 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x12);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DB8;
            }
            0x6DB8 => {
                h.cp(0x13);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DBD;
            }
            0x6DBD => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DC5;
            }
            0x6DC5 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                if h.carry {
                    pc = 0x6DE8;
                    continue;
                }
                pc = 0x6DE1;
            }
            0x6DE1 => {
                h.a = h.d;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.e);
                h.or(h.e);
                if !h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DE8;
            }
            0x6DE8 => {
                h.a = 0x1A;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F1, h.a);
                return;
            }
            0x6DF2 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if h.zero {
                    pc = 0x6E02;
                    continue;
                }
                pc = 0x6DFC;
            }
            0x6DFC => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E00;
            }
            0x6E00 => {
                pc = 0x6E0A;
                continue;
            }
            0x6E02 => {
                h.cp(0x04);
                if h.carry {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E06;
            }
            0x6E06 => {
                h.cp(0x07);
                if h.zero {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E0A;
            }
            0x6E0A => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E12;
            }
            0x6E12 => {
                h.a = 0x1A;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F1, h.a);
                return;
            }
            0x6E26 => {
                h.set_hl(0x5006);
                h.call_out(0x0010);
                return;
            }
            0x6E6F => {
                h.set_hl(0x530F);
                h.call_out(0x0010);
                return;
            }
            0x6F56 => {
                h.set_hl(0x5311);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6D56`: reads `$C863`, `$DA82`, `$DB56`, `$DB57`, `$DB89`, `$DB8A`, `$DD6F`, `$DD80`; writes `$D9ED`, `$D9F1`, `$DD72`; calls home routines `$00:$2FA5`; calls `$52:$6AB8`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6d56(h: &mut Home) {
    let mut pc: u16 = 0x6D56;
    loop {
        match pc {
            0x6D56 => {
                h.a = h.rd(0xDD80);
                h.set_hl(0xDD9A);
                let v = h.rd(h.hl());
                h.and(v);
                h.cp(0xFF);
                if !h.zero {
                    return;
                }
                pc = 0x6D60;
            }
            0x6D60 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6D65;
            }
            0x6D65 => {
                h.a = h.rd(0xDB8A);
                h.cp(0xA4);
                if h.zero {
                    pc = 0x6D70;
                    continue;
                }
                pc = 0x6D6C;
            }
            0x6D6C => {
                h.cp(0xA2);
                if !h.zero {
                    pc = 0x6D77;
                    continue;
                }
                pc = 0x6D70;
            }
            0x6D70 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6E6F;
                continue;
            }
            0x6D77 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD72, h.a);
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB8A);
                h.cp(0x1A);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6D8B;
            }
            0x6D8B => {
                h.cp(0x75);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6D90;
            }
            0x6D90 => {
                h.cp(0x76);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6D95;
            }
            0x6D95 => {
                h.cp(0x15);
                if h.carry {
                    pc = 0x6DB0;
                    continue;
                }
                pc = 0x6D99;
            }
            0x6D99 => {
                h.cp(0x71);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6D9E;
            }
            0x6D9E => {
                h.cp(0x37);
                if h.zero {
                    pc = 0x6DB0;
                    continue;
                }
                pc = 0x6DA2;
            }
            0x6DA2 => {
                h.cp(0x38);
                if h.zero {
                    pc = 0x6DB0;
                    continue;
                }
                pc = 0x6DA6;
            }
            0x6DA6 => {
                h.cp(0x3A);
                if h.carry {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DAB;
            }
            0x6DAB => {
                h.cp(0x94);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DB0;
            }
            0x6DB0 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x12);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DB8;
            }
            0x6DB8 => {
                h.cp(0x13);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DBD;
            }
            0x6DBD => {
                h.a = h.rd(0xDD6F);
                let v = h.a;
                h.bit(v, 5);
                if h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DC5;
            }
            0x6DC5 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                if h.carry {
                    pc = 0x6DE8;
                    continue;
                }
                pc = 0x6DE1;
            }
            0x6DE1 => {
                h.a = h.d;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.e);
                h.or(h.e);
                if !h.zero {
                    pc = 0x6DF2;
                    continue;
                }
                pc = 0x6DE8;
            }
            0x6DE8 => {
                h.a = 0x1A;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F1, h.a);
                return;
            }
            0x6DF2 => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if h.zero {
                    pc = 0x6E02;
                    continue;
                }
                pc = 0x6DFC;
            }
            0x6DFC => {
                h.cp(0x03);
                if !h.carry {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E00;
            }
            0x6E00 => {
                pc = 0x6E0A;
                continue;
            }
            0x6E02 => {
                h.cp(0x04);
                if h.carry {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E06;
            }
            0x6E06 => {
                h.cp(0x07);
                if h.zero {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E0A;
            }
            0x6E0A => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x6E26;
                    continue;
                }
                pc = 0x6E12;
            }
            0x6E12 => {
                h.a = 0x1A;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9F1, h.a);
                return;
            }
            0x6E26 => {
                h.set_hl(0x5006);
                h.call_out(0x0010);
                return;
            }
            0x6E6F => {
                h.set_hl(0x530F);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6E2B`: reads `$DB8A`; calls `$52:$6FFA`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6e2b(h: &mut Home) {
    let mut pc: u16 = 0x6E2B;
    loop {
        match pc {
            0x6E2B => {
                h.a = h.rd(0xDB8A);
                h.cp(0x14);
                if h.zero {
                    pc = 0x6E60;
                    continue;
                }
                pc = 0x6E32;
            }
            0x6E32 => {
                h.cp(0x80);
                if h.zero {
                    pc = 0x6E5B;
                    continue;
                }
                pc = 0x6E36;
            }
            0x6E36 => {
                h.cp(0x82);
                if h.zero {
                    pc = 0x6E65;
                    continue;
                }
                pc = 0x6E3A;
            }
            0x6E3A => {
                h.cp(0x83);
                if h.zero {
                    pc = 0x6E5B;
                    continue;
                }
                pc = 0x6E3E;
            }
            0x6E3E => {
                h.cp(0xA5);
                if h.zero {
                    pc = 0x6E5B;
                    continue;
                }
                pc = 0x6E42;
            }
            0x6E42 => {
                h.cp(0x88);
                if h.zero {
                    pc = 0x6E6A;
                    continue;
                }
                pc = 0x6E46;
            }
            0x6E46 => {
                h.cp(0x89);
                if h.zero {
                    pc = 0x6E6A;
                    continue;
                }
                pc = 0x6E4A;
            }
            0x6E4A => {
                h.cp(0xA2);
                if h.zero {
                    pc = 0x6E6F;
                    continue;
                }
                pc = 0x6E4E;
            }
            0x6E4E => {
                h.cp(0xA4);
                if h.zero {
                    pc = 0x6E6F;
                    continue;
                }
                pc = 0x6E52;
            }
            0x6E52 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b52_6ffa(h);
                return;
            }
            0x6E5B => {
                h.set_hl(0x530B);
                h.call_out(0x0010);
                return;
            }
            0x6E60 => {
                h.set_hl(0x530D);
                h.call_out(0x0010);
                return;
            }
            0x6E65 => {
                h.set_hl(0x530C);
                h.call_out(0x0010);
                return;
            }
            0x6E6A => {
                h.set_hl(0x5304);
                h.call_out(0x0010);
                return;
            }
            0x6E6F => {
                h.set_hl(0x530F);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6E74`: reads `$C825`, `$D9EE`, `$DA33`, `$DA82`, `$DB61`, `$DB62`, `$DB89`, `$DB8A`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DA33`, `$DB61`, `$DB62`; dispatches through `rst $00` jump tables of 4, 3, 3, 3, 3, 4, 4, 4 entries; calls home routines `$00:$2F6C`, `$00:$2FA5`; calls `$52:$4262`, `$52:$5C8F`, `$52:$65B5`, `$52:$65C9`, `$52:$6ECF`, `$52:$77C8`, `$52:$77E2`, `$52:$7892` ...; hands off to `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6e74(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6E74;
    loop {
        match pc {
            0x6E74 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x6E79;
            }
            0x6E79 => {
                h.a = h.rd(0xDA82);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x6E7E;
            }
            0x6E7E => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6E89;
                    continue;
                }
                pc = 0x6E84;
            }
            0x6E84 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x6E89 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x32);
                if h.zero {
                    pc = 0x6EF1;
                    continue;
                }
                pc = 0x6E90;
            }
            0x6E90 => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x6EF1;
                    continue;
                }
                pc = 0x6E94;
            }
            0x6E94 => {
                h.cp(0x3B);
                if h.zero {
                    pc = 0x6EF6;
                    continue;
                }
                pc = 0x6E98;
            }
            0x6E98 => {
                h.cp(0x3E);
                if h.zero {
                    pc = 0x6F02;
                    continue;
                }
                pc = 0x6E9C;
            }
            0x6E9C => {
                h.cp(0x3C);
                if h.zero {
                    pc = 0x6F0E;
                    continue;
                }
                pc = 0x6EA0;
            }
            0x6EA0 => {
                h.cp(0x67);
                if h.zero {
                    pc = 0x6F1A;
                    continue;
                }
                pc = 0x6EA4;
            }
            0x6EA4 => {
                h.cp(0x68);
                if h.zero {
                    pc = 0x6F24;
                    continue;
                }
                pc = 0x6EA8;
            }
            0x6EA8 => {
                h.cp(0x69);
                if h.zero {
                    pc = 0x6F2E;
                    continue;
                }
                pc = 0x6EAD;
            }
            0x6EAD => {
                h.cp(0x80);
                if h.zero {
                    pc = 0x6F38;
                    continue;
                }
                pc = 0x6EB2;
            }
            0x6EB2 => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x6F42;
                    continue;
                }
                pc = 0x6EB7;
            }
            0x6EB7 => {
                h.cp(0xAA);
                if h.zero {
                    pc = 0x6F4E;
                    continue;
                }
                pc = 0x6EBC;
            }
            0x6EBC => {
                h.cp(0xD5);
                if h.zero {
                    pc = 0x6F4E;
                    continue;
                }
                pc = 0x6EC1;
            }
            0x6EC1 => {
                b52_6ecf(h);
                if !h.zero {
                    pc = 0x6F52;
                    continue;
                }
                pc = 0x6EC7;
            }
            0x6EC7 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6F56;
                continue;
            }
            0x6EF1 => {
                h.set_hl(0x530E);
                h.call_out(0x0010);
                return;
            }
            0x6EF6 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6EFA);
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
            0x6F02 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F06);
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
            0x6F0E => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F12);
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
            0x6F1A => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F1E);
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
            0x6F24 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F28);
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
            0x6F2E => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F32);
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
            0x6F38 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F3C);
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
            0x6F42 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F46);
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
            0x6F4E => {
                b52_7ab5(h);
                return;
            }
            0x6F52 => {
                b52_7bec(h);
                return;
            }
            0x6F56 => {
                h.set_hl(0x5311);
                h.call_out(0x0010);
                return;
            }
            0x7A95 => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.b = h.a;
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x7AB0;
                    continue;
                }
                pc = 0x7AA5;
            }
            0x7AA5 => {
                h.a = h.b;
                h.call_out(0x2FA5);
                if h.zero {
                    pc = 0x7A95;
                    continue;
                }
                pc = 0x7AAB;
            }
            0x7AAB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x7AB0 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7B31 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B3D;
            }
            0x7B3D => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.l;
                h.wr(0xDB61, h.a);
                h.a = h.h;
                h.wr(0xDB62, h.a);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if !h.zero {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B53;
            }
            0x7B53 => {
                b52_65c9(h);
                if !h.carry {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B58;
            }
            0x7B58 => {
                h.a = h.rd(0xDB61);
                h.l = h.a;
                h.a = h.rd(0xDB62);
                h.h = h.a;
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = 0xCE;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7B70 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7B75 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B81;
            }
            0x7B81 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B8E;
            }
            0x7B8E => {
                b52_5c8f(h);
                if !h.carry {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B93;
            }
            0x7B93 => {
                b52_4262(h);
                h.c = 0xCC;
                b52_7fcb(h);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x7BA0;
                    continue;
                }
                pc = 0x7B9F;
            }
            0x7B9F => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x7BA0;
            }
            0x7BA0 => {
                h.a = h.c;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = 0x04;
                h.wr(0xD9ED, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7BB2 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7BB7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BC3;
            }
            0x7BC3 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BD0;
            }
            0x7BD0 => {
                st.push(h.hl());
                b52_65b5(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.carry {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BD7;
            }
            0x7BD7 => {
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                h.a = 0xCF;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7BE7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x77C8 => {
                b52_77c8(h);
                return;
            }
            0x77E2 => {
                b52_77e2(h);
                return;
            }
            0x7892 => {
                b52_7892(h);
                return;
            }
            0x78A3 => {
                b52_78a3(h);
                return;
            }
            0x7920 => {
                b52_7920(h);
                return;
            }
            0x797C => {
                b52_797c(h);
                return;
            }
            0x798E => {
                b52_798e(h);
                return;
            }
            0x79A4 => {
                b52_79a4(h);
                return;
            }
            0x79B5 => {
                b52_79b5(h);
                return;
            }
            0x7A49 => {
                b52_7a49(h);
                return;
            }
            0x7A5F => {
                b52_7a5f(h);
                return;
            }
            0x7A69 => {
                b52_7a69(h);
                return;
            }
            0x7A80 => {
                b52_7a80(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6ECF`: reads `$DB89`, `$DCFD`, `$DD6C`, `$DD6E`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6ecf(h: &mut Home) {
    let mut pc: u16 = 0x6ECF;
    loop {
        match pc {
            0x6ECF => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x6ED7;
                    continue;
                }
                pc = 0x6ED5;
            }
            0x6ED5 => {
                let v = h.a;
                h.xor(v);
                return;
            }
            0x6ED7 => {
                h.a = h.rd(0xDD6C);
                h.and(0x08);
                h.cp(0x08);
                if h.zero {
                    return;
                }
                pc = 0x6EDF;
            }
            0x6EDF => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB09);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 2);
                if h.zero {
                    return;
                }
                pc = 0x6EEB;
            }
            0x6EEB => {
                h.a = h.rd(0xDCFD);
                let v = h.a;
                h.bit(v, 7);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$6FFA` (also entered at `$52:$7085`, `$52:$710E`): reads `$C1C8`, `$C1C9`, `$C89A`, `$DA33`, `$DB82`, `$DB88`, `$DB89`, `$DB8A` ...; writes `$C1C8`, `$C822`, `$C823`, `$D9EC`, `$D9ED`, `$D9EE`, `$D9EF`, `$DA33` ...; calls home routines `$00:$097A`, `$00:$2F6C`, `$00:$2F76`, `$00:$2FA5`; calls `$52:$6AB8`, `$52:$6C23`, `$52:$7139`, `$52:$76C8`, `$52:$7782`, `$52:$7B1A`, `$52:$7D77`, `$52:$7D7C` ...; hands off to `$097A`, `$2F6C`, `$2F76`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_6ffa(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x6FFA;
    loop {
        match pc {
            0x6F5B => {
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDCFF);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6F65;
            }
            0x6F65 => {
                b52_7fd8(h);
                if h.carry {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6F6B;
            }
            0x6F6B => {
                h.a = 0x12;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x6F71 => {
                h.a = h.rd(0xDD69);
                h.cp(0x04);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6F79;
            }
            0x6F79 => {
                h.set_hl(0x5805);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x6F83 => {
                h.a = h.rd(0xDD69);
                h.cp(0x02);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6F8B;
            }
            0x6F8B => {
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if !h.carry {
                    return;
                }
                pc = 0x6F97;
            }
            0x6F97 => {
                h.set_hl(0x5805);
                h.call_out(0x0010);
                return;
            }
            0x6F9C => {
                h.a = h.rd(0xDD69);
                h.cp(0x13);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6FA4;
            }
            0x6FA4 => {
                h.b = 0x03;
                pc = 0x6FB2;
                continue;
            }
            0x6FA8 => {
                h.a = h.rd(0xDD69);
                h.cp(0x17);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6FB0;
            }
            0x6FB0 => {
                h.b = 0x07;
                pc = 0x6FB2;
            }
            0x6FB2 => {
                h.and(h.b);
                h.c = h.a;
                h.a = h.rd(0xC89A);
                h.and(h.b);
                h.cp(h.c);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6FBC;
            }
            0x6FBC => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 0);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6FCA;
            }
            0x6FCA => {
                h.set_hl(0x5805);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x6FD4 => {
                h.a = h.rd(0xDD69);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6FDC;
            }
            0x6FDC => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(h.hl(), h.a);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6FEE;
            }
            0x6FEE => {
                h.a = h.rd(h.hl());
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x6FD4;
                    continue;
                }
                pc = 0x6FF4;
            }
            0x6FF4 => {
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x6FFA => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x7005;
                    continue;
                }
                pc = 0x7000;
            }
            0x7000 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x7005 => {
                h.a = h.rd(0xC1C8);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x702C;
                    continue;
                }
                pc = 0x700C;
            }
            0x700C => {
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
                pc = 0x702C;
            }
            0x702C => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                b52_7e85(h);
                b52_7782(h);
                if h.carry {
                    pc = 0x70E0;
                    continue;
                }
                pc = 0x7039;
            }
            0x7039 => {
                b52_7dd7(h);
                if h.carry {
                    return;
                }
                pc = 0x703D;
            }
            0x703D => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD6B, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x50);
                if h.zero {
                    pc = 0x6F83;
                    continue;
                }
                pc = 0x7049;
            }
            0x7049 => {
                h.cp(0x51);
                if h.zero {
                    pc = 0x6F71;
                    continue;
                }
                pc = 0x704E;
            }
            0x704E => {
                h.cp(0x52);
                if h.zero {
                    pc = 0x6F9C;
                    continue;
                }
                pc = 0x7053;
            }
            0x7053 => {
                h.cp(0x53);
                if h.zero {
                    pc = 0x6FA8;
                    continue;
                }
                pc = 0x7058;
            }
            0x7058 => {
                h.cp(0x57);
                if h.zero {
                    pc = 0x6FD4;
                    continue;
                }
                pc = 0x705D;
            }
            0x705D => {
                h.cp(0xA7);
                if h.zero {
                    pc = 0x714C;
                    continue;
                }
                pc = 0x7062;
            }
            0x7062 => {
                h.cp(0xA8);
                if h.zero {
                    pc = 0x714C;
                    continue;
                }
                pc = 0x7067;
            }
            0x7067 => {
                h.cp(0xAF);
                if h.zero {
                    pc = 0x714C;
                    continue;
                }
                pc = 0x706C;
            }
            0x706C => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD13);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = 0x03;
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDCFC);
                h.and(0x03);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x7184;
                    continue;
                }
                pc = 0x7085;
            }
            0x7085 => {
                b52_7d77(h);
                h.a = h.rd(0xDD6D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    b52_7d7c(h);
                }
                b52_7b1a(h);
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x70A4;
                    continue;
                }
                pc = 0x709C;
            }
            0x709C => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.set_hl(0x5006);
                h.call_out(0x0010);
                pc = 0x70A4;
            }
            0x70A4 => {
                b52_7dcd(h);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x6F5B;
                    continue;
                }
                pc = 0x70AC;
            }
            0x70AC => {
                b52_7ef1(h);
                if !h.carry {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x70B2;
            }
            0x70B2 => {
                h.a = h.rd(0xDB82);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDB82, h.a);
                h.cp(0x09);
                if !h.carry {
                    pc = 0x7120;
                    continue;
                }
                pc = 0x70BD;
            }
            0x70BD => {
                b52_7782(h);
                if h.carry {
                    pc = 0x70E0;
                    continue;
                }
                pc = 0x70C2;
            }
            0x70C2 => {
                h.a = h.rd(0xDB82);
                h.set_hl(0xDB79);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x7120;
                    continue;
                }
                pc = 0x70D3;
            }
            0x70D3 => {
                h.cp(0x10);
                if h.zero {
                    pc = 0x70DC;
                    continue;
                }
                pc = 0x70D7;
            }
            0x70D7 => {
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x70B2;
                    continue;
                }
                pc = 0x70DC;
            }
            0x70DC => {
                h.set_hl(0xD9EC);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x70E0;
            }
            0x70E0 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x52);
                if h.carry {
                    pc = 0x710E;
                    continue;
                }
                pc = 0x70E7;
            }
            0x70E7 => {
                h.cp(0x54);
                if !h.carry {
                    pc = 0x710E;
                    continue;
                }
                pc = 0x70EB;
            }
            0x70EB => {
                h.a = h.rd(0xC1C9);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x7111;
                    continue;
                }
                pc = 0x70F1;
            }
            0x70F1 => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                h.a = 0xDA;
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x1B;
                h.wr(0xD9ED, h.a);
                h.a = 0x07;
                h.wr(0xD9EC, h.a);
                return;
            }
            0x710E => {
                b52_76c8(h);
                pc = 0x7111;
            }
            0x7111 => {
                b52_7b1a(h);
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
                return;
            }
            0x7120 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB82, h.a);
                h.set_hl(0xD9EC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xDB00);
                h.a = h.rd(h.hl());
                h.and(0x50);
                if !h.zero {
                    b52_7139(h);
                }
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.and(0x50);
                if !h.zero {
                    b52_7139(h);
                }
                return;
            }
            0x714C => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(0xDD69);
                h.cp(0x08);
                if !h.carry {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x715D;
            }
            0x715D => {
                h.cp(0x04);
                if !h.zero {
                    pc = 0x7169;
                    continue;
                }
                pc = 0x7161;
            }
            0x7161 => {
                h.a = h.rd(h.hl());
                h.and(0x04);
                h.xor(0x04);
                h.wr(h.hl(), h.a);
                pc = 0x7176;
                continue;
            }
            0x7169 => {
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x7176;
                    continue;
                }
                pc = 0x7170;
            }
            0x7170 => {
                h.set_hl(0xDD69);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x714C;
                continue;
            }
            0x7176 => {
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EF, h.a);
                return;
            }
            0x7184 => {
                h.a = h.rd(0xDD6C);
                h.cp(0x02);
                if h.zero {
                    pc = 0x71F8;
                    continue;
                }
                pc = 0x718C;
            }
            0x718C => {
                h.cp(0x10);
                if h.zero {
                    pc = 0x719C;
                    continue;
                }
                pc = 0x7190;
            }
            0x7190 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x7198;
                    continue;
                }
                pc = 0x7194;
            }
            0x7194 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x719C;
                    continue;
                }
                pc = 0x7198;
            }
            0x7198 => {
                b52_7ef1(h);
                return;
            }
            0x719C => {
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.bit(v, 2);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                if h.zero {
                    pc = 0x71A8;
                    continue;
                }
                pc = 0x71A4;
            }
            0x71A4 => {
                h.a = 0x07;
                pc = 0x71AA;
                continue;
            }
            0x71A8 => {
                h.a = 0x03;
                pc = 0x71AA;
            }
            0x71AA => {
                h.c = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(h.c);
                if h.zero {
                    pc = 0x7085;
                    continue;
                }
                pc = 0x71B0;
            }
            0x71B0 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x95);
                if h.zero {
                    pc = 0x71D7;
                    continue;
                }
                pc = 0x71C7;
            }
            0x71C7 => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x71D7;
                    continue;
                }
                pc = 0x71CB;
            }
            0x71CB => {
                h.cp(0xAD);
                if h.zero {
                    pc = 0x71D7;
                    continue;
                }
                pc = 0x71CF;
            }
            0x71CF => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7184;
                    continue;
                }
                pc = 0x71D7;
            }
            0x71D7 => {
                h.set_hl(0xDD13);
                h.a = h.rd(0xDB88);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x02);
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(0xDB89);
                h.wr(h.hl(), h.a);
                return;
            }
            0x71F8 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x7085;
                    continue;
                }
                pc = 0x7201;
            }
            0x7201 => {
                b52_6c23(h);
                h.a = h.rd(0xDB8A);
                h.l = h.a;
                h.h = 0x06;
                h.set_de(0xC190);
                h.call_out(0x097A);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = 0xD7;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x40;
                h.wr(0xDB4C, h.a);
                h.set_hl(0x5309);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7085` (also entered at `$52:$710E`): reads `$C1C9`, `$DB82`, `$DB88`, `$DB89`, `$DB8A`, `$DCFC`, `$DCFF`, `$DD6C` ...; writes `$C822`, `$C823`, `$D9EC`, `$D9ED`, `$DB4C`, `$DB82`, `$DB89`; calls home routines `$00:$097A`, `$00:$2F76`, `$00:$2FA5`; calls `$52:$6AB8`, `$52:$6C23`, `$52:$7139`, `$52:$76C8`, `$52:$7782`, `$52:$7B1A`, `$52:$7D77`, `$52:$7D7C` ...; hands off to `$097A`, `$2F76`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7085(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7085;
    loop {
        match pc {
            0x6F5B => {
                let v = h.rd(h.hl()) & !(1 << 6);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDCFF);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6F65;
            }
            0x6F65 => {
                b52_7fd8(h);
                if h.carry {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x6F6B;
            }
            0x6F6B => {
                h.a = 0x12;
                h.wr(0xD9ED, h.a);
                return;
            }
            0x706C => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD13);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = 0x03;
                h.wr(h.hl(), h.a);
                h.a = h.rd(0xDCFC);
                h.and(0x03);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x7184;
                    continue;
                }
                pc = 0x7085;
            }
            0x7085 => {
                b52_7d77(h);
                h.a = h.rd(0xDD6D);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    b52_7d7c(h);
                }
                b52_7b1a(h);
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x70A4;
                    continue;
                }
                pc = 0x709C;
            }
            0x709C => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.set_hl(0x5006);
                h.call_out(0x0010);
                pc = 0x70A4;
            }
            0x70A4 => {
                b52_7dcd(h);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x6F5B;
                    continue;
                }
                pc = 0x70AC;
            }
            0x70AC => {
                b52_7ef1(h);
                if !h.carry {
                    pc = 0x706C;
                    continue;
                }
                pc = 0x70B2;
            }
            0x70B2 => {
                h.a = h.rd(0xDB82);
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                h.wr(0xDB82, h.a);
                h.cp(0x09);
                if !h.carry {
                    pc = 0x7120;
                    continue;
                }
                pc = 0x70BD;
            }
            0x70BD => {
                b52_7782(h);
                if h.carry {
                    pc = 0x70E0;
                    continue;
                }
                pc = 0x70C2;
            }
            0x70C2 => {
                h.a = h.rd(0xDB82);
                h.set_hl(0xDB79);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x7120;
                    continue;
                }
                pc = 0x70D3;
            }
            0x70D3 => {
                h.cp(0x10);
                if h.zero {
                    pc = 0x70DC;
                    continue;
                }
                pc = 0x70D7;
            }
            0x70D7 => {
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x70B2;
                    continue;
                }
                pc = 0x70DC;
            }
            0x70DC => {
                h.set_hl(0xD9EC);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                pc = 0x70E0;
            }
            0x70E0 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x52);
                if h.carry {
                    pc = 0x710E;
                    continue;
                }
                pc = 0x70E7;
            }
            0x70E7 => {
                h.cp(0x54);
                if !h.carry {
                    pc = 0x710E;
                    continue;
                }
                pc = 0x70EB;
            }
            0x70EB => {
                h.a = h.rd(0xC1C9);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x7111;
                    continue;
                }
                pc = 0x70F1;
            }
            0x70F1 => {
                h.set_hl(0x5605);
                h.call_out(0x0010);
                h.a = 0xDA;
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x1B;
                h.wr(0xD9ED, h.a);
                h.a = 0x07;
                h.wr(0xD9EC, h.a);
                return;
            }
            0x710E => {
                b52_76c8(h);
                pc = 0x7111;
            }
            0x7111 => {
                b52_7b1a(h);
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
                return;
            }
            0x7120 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDB82, h.a);
                h.set_hl(0xD9EC);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xDB00);
                h.a = h.rd(h.hl());
                h.and(0x50);
                if !h.zero {
                    b52_7139(h);
                }
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.and(0x50);
                if !h.zero {
                    b52_7139(h);
                }
                return;
            }
            0x7184 => {
                h.a = h.rd(0xDD6C);
                h.cp(0x02);
                if h.zero {
                    pc = 0x71F8;
                    continue;
                }
                pc = 0x718C;
            }
            0x718C => {
                h.cp(0x10);
                if h.zero {
                    pc = 0x719C;
                    continue;
                }
                pc = 0x7190;
            }
            0x7190 => {
                h.cp(0x04);
                if h.zero {
                    pc = 0x7198;
                    continue;
                }
                pc = 0x7194;
            }
            0x7194 => {
                h.cp(0x01);
                if !h.zero {
                    pc = 0x719C;
                    continue;
                }
                pc = 0x7198;
            }
            0x7198 => {
                b52_7ef1(h);
                return;
            }
            0x719C => {
                h.a = h.rd(0xDB89);
                let v = h.a;
                h.bit(v, 2);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                if h.zero {
                    pc = 0x71A8;
                    continue;
                }
                pc = 0x71A4;
            }
            0x71A4 => {
                h.a = 0x07;
                pc = 0x71AA;
                continue;
            }
            0x71A8 => {
                h.a = 0x03;
                pc = 0x71AA;
            }
            0x71AA => {
                h.c = h.a;
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.cp(h.c);
                if h.zero {
                    pc = 0x7085;
                    continue;
                }
                pc = 0x71B0;
            }
            0x71B0 => {
                let v = h.a;
                let v = h.inc8(v);
                h.a = v;
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(h.hl(), h.a);
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB8A);
                h.cp(0x95);
                if h.zero {
                    pc = 0x71D7;
                    continue;
                }
                pc = 0x71C7;
            }
            0x71C7 => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x71D7;
                    continue;
                }
                pc = 0x71CB;
            }
            0x71CB => {
                h.cp(0xAD);
                if h.zero {
                    pc = 0x71D7;
                    continue;
                }
                pc = 0x71CF;
            }
            0x71CF => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7184;
                    continue;
                }
                pc = 0x71D7;
            }
            0x71D7 => {
                h.set_hl(0xDD13);
                h.a = h.rd(0xDB88);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x02);
                h.a = 0x01;
                h.wr(0xD9ED, h.a);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(0xDB89);
                h.wr(h.hl(), h.a);
                return;
            }
            0x71F8 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x7085;
                    continue;
                }
                pc = 0x7201;
            }
            0x7201 => {
                b52_6c23(h);
                h.a = h.rd(0xDB8A);
                h.l = h.a;
                h.h = 0x06;
                h.set_de(0xC190);
                h.call_out(0x097A);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = 0xD7;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x40;
                h.wr(0xDB4C, h.a);
                h.set_hl(0x5309);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$710E`: calls `$52:$76C8`, `$52:$7B1A`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_710e(h: &mut Home) {
    b52_76c8(h);
    b52_7b1a(h);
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
}

/// `$52:$7139`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7139(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(h.hl());
    h.a = h.rd(h.hl());
    h.and(0xAF);
    h.wr(h.hl(), h.a);
    h.a = 0x4A;
    h.add(h.l);
    h.l = h.a;
    h.a = 0x00;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.and(0x03);
    h.wr(h.hl(), h.a);
    let v = st.pop().unwrap_or(0);
    h.set_hl(v);
}

/// `$52:$7227`: writes `$D9ED`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7227(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xD9ED, h.a);
    h.set_hl(0xD9EC);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
}

/// `$52:$7242`: reads `$C825`, `$C87E`, `$D9F0`, `$DB89`, `$DB8A`; writes `$C87E`, `$D9ED`, `$DB4C`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7242(h: &mut Home) {
    let mut pc: u16 = 0x7242;
    loop {
        match pc {
            0x7242 => {
                h.a = h.rd(0xDB89);
                h.wr(0xDB4C, h.a);
                h.set_hl(0x5103);
                h.call_out(0x0010);
                h.a = h.rd(0xC87E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7257;
                    continue;
                }
                pc = 0x7252;
            }
            0x7252 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x7257;
            }
            0x7257 => {
                h.a = h.rd(0xD9F0);
                h.cp(0x01);
                if !h.zero {
                    pc = 0x7262;
                    continue;
                }
                pc = 0x725E;
            }
            0x725E => {
                h.set_hl(0x5801);
                h.call_out(0x0010);
                pc = 0x7262;
            }
            0x7262 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xC87E, h.a);
                h.set_hl(0x5005);
                h.call_out(0x0010);
                h.a = h.rd(0xDB8A);
                h.cp(0x3B);
                if h.zero {
                    pc = 0x7274;
                    continue;
                }
                pc = 0x7271;
            }
            0x7271 => {
                h.cp(0x3E);
                if !h.zero {
                    return;
                }
                pc = 0x7274;
            }
            0x7274 => {
                h.a = 0x04;
                h.wr(0xD9ED, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7416`: reads `$DB77`, `$DB89`; writes `$C822`, `$C823`, `$D9ED`, `$DA33`, `$DB50`, `$DB53`, `$DD61`; calls home routines `$00:$2FA5`; calls `$52:$6B48`, `$52:$7242`, `$52:$7474`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7416(h: &mut Home) {
    let mut pc: u16 = 0x7416;
    loop {
        match pc {
            0x7416 => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7428;
                    continue;
                }
                pc = 0x741E;
            }
            0x741E => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                let v = h.a;
                h.xor(v);
                h.wr(0xDB53, h.a);
                b52_7474(h);
                return;
            }
            0x7428 => {
                h.a = h.rd(0xDB89);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x744B;
                    continue;
                }
                pc = 0x7431;
            }
            0x7431 => {
                h.a = h.rd(0xDB77);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.cp(0xFF);
                if h.zero {
                    pc = 0x746A;
                    continue;
                }
                pc = 0x7442;
            }
            0x7442 => {
                b52_7242(h);
                h.a = h.rd(0xDB77);
                h.wr(0xDD61, h.a);
                pc = 0x744B;
            }
            0x744B => {
                h.set_hl(0xC180);
                h.a = h.rd(0xDB77);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                h.a = 0xE4;
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x05;
                h.wr(0xDA33, h.a);
                pc = 0x746A;
            }
            0x746A => {
                h.a = 0x0C;
                h.wr(0xD9ED, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xDB53, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7474`: reads `$DA33`, `$DB4C`, `$DB53`, `$DB77`, `$DB78`, `$DB8A`; writes `$DA33`, `$DB4C`, `$DB4D`, `$DB4E`, `$DB77`, `$DB78`; calls home routines `$00:$2FA5`; calls `$52:$7085`, `$52:$74F1`, `$52:$74FB`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7474(h: &mut Home) {
    let mut pc: u16 = 0x7474;
    loop {
        match pc {
            0x7474 => {
                h.a = h.rd(0xDA33);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x747F;
                    continue;
                }
                pc = 0x747A;
            }
            0x747A => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                h.wr(0xDA33, h.a);
                return;
            }
            0x747F => {
                h.a = h.rd(0xDB53);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x74D1;
                    continue;
                }
                pc = 0x7485;
            }
            0x7485 => {
                h.set_hl(0x5006);
                h.call_out(0x0010);
                h.a = h.rd(0xDB78);
                h.wr(0xDB4C, h.a);
                h.a = 0x00;
                h.wr(0xDB4D, h.a);
                h.a = 0x02;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5400);
                h.call_out(0x0010);
                h.a = h.rd(0xDB4C);
                let v = h.a;
                h.bit(v, 0);
                if h.zero {
                    pc = 0x74D5;
                    continue;
                }
                pc = 0x74A4;
            }
            0x74A4 => {
                h.a = h.rd(0xDB78);
                h.cp(0xC5);
                if !h.zero {
                    pc = 0x74AF;
                    continue;
                }
                pc = 0x74AB;
            }
            0x74AB => {
                b52_74fb(h);
                if !h.carry {
                    return;
                }
                pc = 0x74AF;
            }
            0x74AF => {
                h.a = h.rd(0xDB78);
                h.b = h.a;
                h.a = 0xFF;
                h.wr(0xDB77, h.a);
                h.a = 0xFF;
                h.wr(0xDB78, h.a);
                h.a = h.rd(0xDB8A);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x74C8;
                    continue;
                }
                pc = 0x74C3;
            }
            0x74C3 => {
                h.a = h.b;
                h.cp(0xC9);
                if !h.zero {
                    pc = 0x74D1;
                    continue;
                }
                pc = 0x74C8;
            }
            0x74C8 => {
                h.set_hl(0x5406);
                h.call_out(0x0010);
                h.a = h.rd(0xDB53);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x74D1;
            }
            0x74D1 => {
                b52_7085(h);
                return;
            }
            0x74D5 => {
                h.a = h.rd(0xDB77);
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x74A4;
                    continue;
                }
                pc = 0x74DE;
            }
            0x74DE => {
                h.set_hl(0xDB77);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB77);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x74D5;
                    continue;
                }
                pc = 0x74EA;
            }
            0x74EA => {
                b52_74f1(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$74ED`: calls `$52:$7085`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_74ed(h: &mut Home) {
    b52_7085(h);
}

/// `$52:$74F1`: writes `$D9ED`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_74f1(h: &mut Home) {
    h.a = 0x0A;
    h.wr(0xD9ED, h.a);
    h.set_hl(0xD9EF);
    let v = h.rd(h.hl());
    let v = h.dec8(v);
    h.wr(h.hl(), v);
}

/// `$52:$74FB`: reads `$DB77`, `$DB89`, `$DD69`; writes `$C822`, `$C823`, `$DB89`, `$DD69`; calls home routines `$00:$12D0`, `$00:$2F6C`, `$00:$2FA5`; calls `$52:$6C23`; hands off to `$12D0`, `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_74fb(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x74FB;
    loop {
        match pc {
            0x74FB => {
                h.call_out(0x12D0);
                h.a = h.rd(0xDD69);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7514;
                    continue;
                }
                pc = 0x7504;
            }
            0x7504 => {
                h.a = h.rd(0xDB77);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x7511;
                    continue;
                }
                pc = 0x750B;
            }
            0x750B => {
                h.c = 0x04;
                pc = 0x7515;
                continue;
            }
            0x750F => {
                h.carry = true;
                return;
            }
            0x7511 => {
                h.c = h.a;
                pc = 0x7515;
                continue;
            }
            0x7514 => {
                h.c = h.a;
                pc = 0x7515;
            }
            0x7515 => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x7525;
                    continue;
                }
                pc = 0x751B;
            }
            0x751B => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                h.a = h.c;
                h.and(0x03);
                h.cp(0x02);
                if h.zero {
                    pc = 0x750F;
                    continue;
                }
                pc = 0x7523;
            }
            0x7523 => {
                pc = 0x7515;
                continue;
            }
            0x7525 => {
                h.a = h.c;
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x7532;
                    continue;
                }
                pc = 0x752A;
            }
            0x752A => {
                h.a = h.c;
                h.wr(0xDD69, h.a);
                h.set_hl(0xDD69);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x7532;
            }
            0x7532 => {
                h.a = h.c;
                h.set_hl(0xDD2C);
                let v = h.a;
                h.add(v);
                h.add(h.c);
                let v = h.a;
                h.add(v);
                h.add(h.c);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                h.and(0x03);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x7552;
                    continue;
                }
                pc = 0x7546;
            }
            0x7546 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x7556;
                    continue;
                }
                pc = 0x754A;
            }
            0x754A => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x755A;
                    continue;
                }
                pc = 0x754E;
            }
            0x754E => {
                h.a = 0xFF;
                pc = 0x755C;
                continue;
            }
            0x7552 => {
                h.a = 0x40;
                pc = 0x755C;
                continue;
            }
            0x7556 => {
                h.a = 0x80;
                pc = 0x755C;
                continue;
            }
            0x755A => {
                h.a = 0xC0;
                pc = 0x755C;
            }
            0x755C => {
                h.set_hl(0xC899);
                let v = h.rd(h.hl());
                h.cp(v);
                h.a = h.c;
                h.wr(0xDB89, h.a);
                if !h.carry {
                    pc = 0x758A;
                    continue;
                }
                pc = 0x7566;
            }
            0x7566 => {
                h.a = h.c;
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if !h.zero {
                    pc = 0x758A;
                    continue;
                }
                pc = 0x7572;
            }
            0x7572 => {
                st.push(h.bc());
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                b52_6c23(h);
                h.a = 0xCE;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.set_hl(0x5004);
                h.call_out(0x0010);
                pc = 0x758A;
            }
            0x758A => {
                h.a = h.rd(0xDB89);
                h.cp(0x04);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7590`: writes `$D9ED`; calls `$52:$7085`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7590(h: &mut Home) {
    b52_7085(h);
    h.a = 0x00;
    h.wr(0xD9ED, h.a);
}

/// `$52:$7599`: writes `$D9ED`, `$D9EE`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7599(h: &mut Home) {
    let v = h.a;
    h.xor(v);
    h.wr(0xD9ED, h.a);
    h.a = 0x01;
    h.wr(0xD9EE, h.a);
}

/// `$52:$75A3`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_75a3(h: &mut Home) {
    h.set_hl(0x5301);
    h.call_out(0x0010);
}

/// `$52:$75A8` (also entered at `$52:$7C98`): reads `$D9EE`, `$DB56`, `$DB57`, `$DB88`, `$DB89`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$DA82`, `$DA83`, `$DB4C`, `$DB4E` ...; dispatches through `rst $00` jump tables of 4 entries; calls home routines `$00:$2FA5`; calls `$52:$50E2`, `$52:$5143`, `$52:$6AB8`, `$52:$6B43`, `$52:$6B48`, `$52:$7C98`, `$52:$7FCB`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_75a8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x75A8;
    loop {
        match pc {
            0x75A8 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x75AC);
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
            0x7C76 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                b52_7c98(h);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x7C84;
            }
            0x7C84 => {
                h.set_hl(0x5F04);
                h.call_out(0x0010);
                h.set_hl(0x5500);
                h.call_out(0x0010);
                h.a = 0x80;
                h.wr(0xDB54, h.a);
                return;
            }
            0x7C98 => {
                h.a = h.rd(0xDB88);
                h.l = h.a;
                h.a = h.rd(0xDB89);
                h.h = h.a;
                h.a = h.l;
                h.wr(0xDB89, h.a);
                h.a = h.h;
                h.wr(0xDB88, h.a);
                return;
            }
            0x7CA9 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7C98;
                    continue;
                }
                pc = 0x7CB5;
            }
            0x7CB5 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6b43(h);
                h.a = h.l;
                h.wr(0xDB56, h.a);
                h.a = h.h;
                h.wr(0xDB57, h.a);
                h.a = h.h;
                h.or(h.l);
                if h.zero {
                    pc = 0x7D1E;
                    continue;
                }
                pc = 0x7CCC;
            }
            0x7CCC => {
                b52_50e2(h);
                h.c = 0x82;
                b52_7fcb(h);
                let v = h.a;
                h.bit(v, 2);
                if !h.zero {
                    pc = 0x7CDA;
                    continue;
                }
                pc = 0x7CD8;
            }
            0x7CD8 => {
                h.c = 0x83;
                pc = 0x7CDA;
            }
            0x7CDA => {
                h.a = h.c;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xDA82, h.a);
                h.a = 0x00;
                h.wr(0xDA83, h.a);
                b52_7c98(h);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.d = h.rd(h.hl());
                h.e = h.a;
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                h.a = h.e;
                h.sub(h.c);
                h.e = h.a;
                h.a = h.d;
                h.sbc(h.b);
                h.d = h.a;
                h.wr(h.hl(), h.d);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.set_hl(h.hl().wrapping_sub(1));
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.wr(h.hl(), h.e);
                h.a = h.d;
                h.or(h.e);
                if h.zero {
                    pc = 0x7D16;
                    continue;
                }
                pc = 0x7D13;
            }
            0x7D13 => {
                st.push(h.bc());
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                if !h.carry {
                    return;
                }
                pc = 0x7D16;
            }
            0x7D16 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7D1E => {
                b52_5143(h);
                return;
            }
            0x7D22 => {
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB88);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.b = 0xE3;
                h.a = h.rd(0xDB88);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.add(h.b);
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.wr(0xDB4C, h.a);
                h.set_hl(0x5103);
                h.call_out(0x0010);
                h.a = h.rd(0xDB89);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                h.set_hl(0x5801);
                h.call_out(0x0010);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xDB89, h.a);
                return;
            }
            0x7D6D => {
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

/// `$52:$75B4`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_75b4(_h: &mut Home) {}

/// `$52:$75B5`: reads `$DB89`; calls home routines `$00:$2F6C`, `$00:$2FA5`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_75b5(h: &mut Home) {
    let mut pc: u16 = 0x75B5;
    loop {
        match pc {
            0x75B5 => {
                h.cp(0xC2);
                if h.carry {
                    return;
                }
                pc = 0x75B8;
            }
            0x75B8 => {
                h.cp(0xC7);
                if h.carry {
                    pc = 0x75BE;
                    continue;
                }
                pc = 0x75BC;
            }
            0x75BC => {
                h.carry = true;
                return;
            }
            0x75BE => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.and(0xCC);
                if !h.zero {
                    pc = 0x75DD;
                    continue;
                }
                pc = 0x75CC;
            }
            0x75CC => {
                h.set_hl(h.hl().wrapping_add(1));
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.and(0x3F);
                if !h.zero {
                    pc = 0x75DD;
                    continue;
                }
                pc = 0x75D3;
            }
            0x75D3 => {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.and(0x0C);
                if !h.zero {
                    pc = 0x75DD;
                    continue;
                }
                pc = 0x75D8;
            }
            0x75D8 => {
                h.a = h.rd(h.hl());
                h.and(0xC0);
                if h.zero {
                    pc = 0x75BC;
                    continue;
                }
                pc = 0x75DD;
            }
            0x75DD => {
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x75BE;
                    continue;
                }
                pc = 0x75E7;
            }
            0x75E7 => {
                h.a = h.rd(h.hl());
                h.and(0x03);
                h.cp(0x02);
                if h.carry {
                    pc = 0x75DD;
                    continue;
                }
                pc = 0x75EE;
            }
            0x75EE => {
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$76C8`: reads `$C863`, `$C86C`, `$DB55`; writes `$C822`, `$C823`, `$D9EC`, `$DB4E`, `$DB55`, `$DB73`, `$DD6B`; calls home routines `$00:$0C80`, `$00:$1AE1`, `$00:$1B2C`, `$00:$2F6C`, `$00:$2FA5`; hands off to `$0C80`, `$1AE1`, `$1B2C`, `$2F6C`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_76c8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x76C8;
    loop {
        match pc {
            0x76C8 => {
                h.set_bc(0x0300);
                pc = 0x76CB;
            }
            0x76CB => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x76DC;
                    continue;
                }
                pc = 0x76D1;
            }
            0x76D1 => {
                h.a = h.c;
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x7709;
                    continue;
                }
                pc = 0x76DC;
            }
            0x76DC => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x76CB;
                    continue;
                }
                pc = 0x76E0;
            }
            0x76E0 => {
                h.a = 0x0E;
                h.wr(0xD9EC, h.a);
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x76F6;
                    continue;
                }
                pc = 0x76EB;
            }
            0x76EB => {
                h.set_hl(0x500A);
                h.call_out(0x0010);
                h.a = 0x01;
                h.wr(0xDB55, h.a);
                pc = 0x7743;
                continue;
            }
            0x76F6 => {
                h.set_de(0xCA42);
                h.set_hl(0xC180);
                h.call_out(0x0C80);
                h.set_hl(0x00EB);
                h.a = 0x01;
                h.wr(0xDB55, h.a);
                pc = 0x7737;
                continue;
            }
            0x7709 => {
                h.set_bc(0x0304);
                pc = 0x770C;
            }
            0x770C => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7723;
                    continue;
                }
                pc = 0x7712;
            }
            0x7712 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x777B;
                    continue;
                }
                pc = 0x7718;
            }
            0x7718 => {
                h.a = h.c;
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    pc = 0x777B;
                    continue;
                }
                pc = 0x7723;
            }
            0x7723 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x770C;
                    continue;
                }
                pc = 0x7727;
            }
            0x7727 => {
                h.a = 0x00;
                h.wr(0xDB55, h.a);
                h.a = 0x00;
                h.wr(0xDB4E, h.a);
                h.set_hl(0x5009);
                h.call_out(0x0010);
                pc = 0x7743;
                continue;
            }
            0x7737 => {
                h.a = h.h;
                h.wr(0xC822, h.a);
                h.a = h.l;
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                pc = 0x7743;
            }
            0x7743 => {
                h.c = 0x69;
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB55);
                if h.zero {
                    pc = 0x7754;
                    continue;
                }
                pc = 0x774F;
            }
            0x774F => {
                h.xor(0x01);
                h.wr(0xDB55, h.a);
                pc = 0x7754;
            }
            0x7754 => {
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x775E;
                    continue;
                }
                pc = 0x7757;
            }
            0x7757 => {
                h.a = 0xFF;
                h.wr(0xDB73, h.a);
                h.c = 0x4F;
                pc = 0x775E;
            }
            0x775E => {
                st.push(h.bc());
                h.a = 0x02;
                h.call_out(0x1AE1);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.c;
                h.call_out(0x1B2C);
                h.a = 0x00;
                h.wr(0xDB4E, h.a);
                h.a = 0x0A;
                h.wr(0xD9EC, h.a);
                h.carry = true;
                h.a = h.rd(0xDB55);
                h.wr(0xDD6B, h.a);
                return;
            }
            0x777B => {
                h.a = 0xFF;
                h.wr(0xDD6B, h.a);
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7782`: calls `$52:$77A8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7782(h: &mut Home) {
    let mut pc: u16 = 0x7782;
    loop {
        match pc {
            0x7782 => {
                h.set_bc(0x0300);
                b52_77a8(h);
                if !h.carry {
                    pc = 0x7795;
                    continue;
                }
                pc = 0x778A;
            }
            0x778A => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                b52_77a8(h);
                if !h.carry {
                    pc = 0x7795;
                    continue;
                }
                pc = 0x7790;
            }
            0x7790 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                b52_77a8(h);
                if h.carry {
                    return;
                }
                pc = 0x7795;
            }
            0x7795 => {
                h.set_bc(0x0304);
                b52_77a8(h);
                if !h.carry {
                    pc = 0x77A7;
                    continue;
                }
                pc = 0x779D;
            }
            0x779D => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                b52_77a8(h);
                if !h.carry {
                    pc = 0x77A7;
                    continue;
                }
                pc = 0x77A3;
            }
            0x77A3 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                b52_77a8(h);
                pc = 0x77A7;
            }
            0x77A7 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$77A8`: reads `$C86C`; calls home routines `$00:$2F6C`, `$00:$2FA5`; hands off to `$2F6C`, `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_77a8(h: &mut Home) {
    let mut pc: u16 = 0x77A8;
    loop {
        match pc {
            0x77A8 => {
                h.a = h.rd(0xC86C);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x77B7;
                    continue;
                }
                pc = 0x77AE;
            }
            0x77AE => {
                h.a = h.c;
                h.cp(0x04);
                if h.carry {
                    pc = 0x77B7;
                    continue;
                }
                pc = 0x77B3;
            }
            0x77B3 => {
                h.call_out(0x2FA5);
                return;
            }
            0x77B7 => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if h.carry {
                    return;
                }
                pc = 0x77BC;
            }
            0x77BC => {
                h.a = h.c;
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if h.zero {
                    return;
                }
                pc = 0x77C6;
            }
            0x77C6 => {
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$77C8` (also entered at `$52:$797C`, `$52:$7BEC`): reads `$C899`, `$D9EE`, `$DB56`, `$DB57`, `$DB61`, `$DB62`, `$DB88`, `$DB89` ...; writes `$C822`, `$C823`, `$C899`, `$D9ED`, `$D9EE`, `$DB4E`, `$DB4F`, `$DB50` ...; dispatches through `rst $00` jump tables of 4, 3, 3, 3, 3, 4, 4, 4 entries; calls home routines `$00:$2F6C`, `$00:$2F76`, `$00:$2FA5`; calls `$52:$4262`, `$52:$5559`, `$52:$5C8F`, `$52:$65B5`, `$52:$65C9`, `$52:$6B43`, `$52:$6B48`, `$52:$6ECF` ...; hands off to `$2F6C`, `$2F76`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_77c8(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x77C8;
    loop {
        match pc {
            0x6E89 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x32);
                if h.zero {
                    pc = 0x6EF1;
                    continue;
                }
                pc = 0x6E90;
            }
            0x6E90 => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x6EF1;
                    continue;
                }
                pc = 0x6E94;
            }
            0x6E94 => {
                h.cp(0x3B);
                if h.zero {
                    pc = 0x6EF6;
                    continue;
                }
                pc = 0x6E98;
            }
            0x6E98 => {
                h.cp(0x3E);
                if h.zero {
                    pc = 0x6F02;
                    continue;
                }
                pc = 0x6E9C;
            }
            0x6E9C => {
                h.cp(0x3C);
                if h.zero {
                    pc = 0x6F0E;
                    continue;
                }
                pc = 0x6EA0;
            }
            0x6EA0 => {
                h.cp(0x67);
                if h.zero {
                    pc = 0x6F1A;
                    continue;
                }
                pc = 0x6EA4;
            }
            0x6EA4 => {
                h.cp(0x68);
                if h.zero {
                    pc = 0x6F24;
                    continue;
                }
                pc = 0x6EA8;
            }
            0x6EA8 => {
                h.cp(0x69);
                if h.zero {
                    pc = 0x6F2E;
                    continue;
                }
                pc = 0x6EAD;
            }
            0x6EAD => {
                h.cp(0x80);
                if h.zero {
                    pc = 0x6F38;
                    continue;
                }
                pc = 0x6EB2;
            }
            0x6EB2 => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x6F42;
                    continue;
                }
                pc = 0x6EB7;
            }
            0x6EB7 => {
                h.cp(0xAA);
                if h.zero {
                    pc = 0x6F4E;
                    continue;
                }
                pc = 0x6EBC;
            }
            0x6EBC => {
                h.cp(0xD5);
                if h.zero {
                    pc = 0x6F4E;
                    continue;
                }
                pc = 0x6EC1;
            }
            0x6EC1 => {
                b52_6ecf(h);
                if !h.zero {
                    pc = 0x6F52;
                    continue;
                }
                pc = 0x6EC7;
            }
            0x6EC7 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6F56;
                continue;
            }
            0x6EF1 => {
                h.set_hl(0x530E);
                h.call_out(0x0010);
                return;
            }
            0x6EF6 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6EFA);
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
            0x6F02 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F06);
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
            0x6F0E => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F12);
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
            0x6F1A => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F1E);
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
            0x6F24 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F28);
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
            0x6F2E => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F32);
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
            0x6F38 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F3C);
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
            0x6F42 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F46);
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
            0x6F4E => {
                b52_7ab5(h);
                return;
            }
            0x6F52 => {
                b52_7bec(h);
                return;
            }
            0x6F56 => {
                h.set_hl(0x5311);
                h.call_out(0x0010);
                return;
            }
            0x77C8 => {
                b52_7997(h);
                if h.carry {
                    return;
                }
                pc = 0x77CC;
            }
            0x77CC => {
                h.a = h.rd(0xDB88);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x797C;
                    continue;
                }
                pc = 0x77D5;
            }
            0x77D5 => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.set_hl(0x5504);
                h.call_out(0x0010);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x797C => {
                b52_6ecf(h);
                if !h.zero {
                    pc = 0x7BEC;
                    continue;
                }
                pc = 0x7982;
            }
            0x7982 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xD9EE, h.a);
                pc = 0x6F56;
                continue;
            }
            0x7A95 => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.b = h.a;
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x7AB0;
                    continue;
                }
                pc = 0x7AA5;
            }
            0x7AA5 => {
                h.a = h.b;
                h.call_out(0x2FA5);
                if h.zero {
                    pc = 0x7A95;
                    continue;
                }
                pc = 0x7AAB;
            }
            0x7AAB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x7AB0 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7B31 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B3D;
            }
            0x7B3D => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.l;
                h.wr(0xDB61, h.a);
                h.a = h.h;
                h.wr(0xDB62, h.a);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if !h.zero {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B53;
            }
            0x7B53 => {
                b52_65c9(h);
                if !h.carry {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B58;
            }
            0x7B58 => {
                h.a = h.rd(0xDB61);
                h.l = h.a;
                h.a = h.rd(0xDB62);
                h.h = h.a;
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = 0xCE;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7B70 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7B75 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B81;
            }
            0x7B81 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B8E;
            }
            0x7B8E => {
                b52_5c8f(h);
                if !h.carry {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B93;
            }
            0x7B93 => {
                b52_4262(h);
                h.c = 0xCC;
                b52_7fcb(h);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x7BA0;
                    continue;
                }
                pc = 0x7B9F;
            }
            0x7B9F => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x7BA0;
            }
            0x7BA0 => {
                h.a = h.c;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = 0x04;
                h.wr(0xD9ED, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7BB2 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7BB7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BC3;
            }
            0x7BC3 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BD0;
            }
            0x7BD0 => {
                st.push(h.hl());
                b52_65b5(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.carry {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BD7;
            }
            0x7BD7 => {
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                h.a = 0xCF;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7BE7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7BEC => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6E89;
                    continue;
                }
                pc = 0x7BF3;
            }
            0x7BF3 => {
                h.a = 0x13;
                h.wr(0xD9ED, h.a);
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB89);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x7982;
                    continue;
                }
                pc = 0x7C0D;
            }
            0x7C0D => {
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                b52_5559(h);
                h.b = 0x00;
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if h.zero {
                    pc = 0x7C32;
                    continue;
                }
                pc = 0x7C2B;
            }
            0x7C2B => {
                h.set_hl(0xC899);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                h.b = 0x01;
                pc = 0x7C32;
            }
            0x7C32 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6b43(h);
                h.a = h.h;
                h.or(h.l);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7C47;
                    continue;
                }
                pc = 0x7C42;
            }
            0x7C42 => {
                h.a = 0x01;
                h.wr(0xC899, h.a);
                pc = 0x7C47;
            }
            0x7C47 => {
                h.a = h.rd(0xC899);
                h.and(0x01);
                h.add(0xD5);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                let v = h.b;
                h.bit(v, 0);
                if !h.zero {
                    b52_7c92(h);
                }
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xC899);
                h.and(0x01);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xC899);
                h.and(0x01);
                if h.zero {
                    return;
                }
                pc = 0x7C6D;
            }
            0x7C6D => {
                h.a = h.rd(0xD9EE);
                h.add(0x01);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x77E2 => {
                b52_77e2(h);
                return;
            }
            0x7892 => {
                b52_7892(h);
                return;
            }
            0x78A3 => {
                b52_78a3(h);
                return;
            }
            0x7920 => {
                b52_7920(h);
                return;
            }
            0x798E => {
                b52_798e(h);
                return;
            }
            0x79A4 => {
                b52_79a4(h);
                return;
            }
            0x79B5 => {
                b52_79b5(h);
                return;
            }
            0x7A49 => {
                b52_7a49(h);
                return;
            }
            0x7A5F => {
                b52_7a5f(h);
                return;
            }
            0x7A69 => {
                b52_7a69(h);
                return;
            }
            0x7A80 => {
                b52_7a80(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$77E2` (also entered at `$52:$7840`): reads `$DB56`, `$DB57`, `$DB5A`, `$DB5B`, `$DB88`; writes `$D9EE`, `$D9EF`, `$D9F0`, `$DB55`, `$DB5A`, `$DB5B`; calls home routines `$00:$0A7C`, `$00:$2F45`; calls `$52:$6AB8`, `$52:$7840`, `$52:$7868`, `$52:$7875`, `$52:$78F4`, `$52:$7FCB`; hands off to `$2F45`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_77e2(h: &mut Home) {
    let mut pc: u16 = 0x77E2;
    loop {
        match pc {
            0x77E2 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB56);
                h.c = h.a;
                h.a = h.rd(0xDB57);
                h.b = h.a;
                let v = h.b;
                let v = h.srl(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                let v = h.b;
                let v = h.srl(v);
                h.b = v;
                let v = h.c;
                let v = h.rr(v);
                h.c = v;
                h.a = h.c;
                h.wr(0xDB5A, h.a);
                h.a = h.b;
                h.wr(0xDB5B, h.a);
                h.a = h.b;
                h.or(h.c);
                if !h.zero {
                    pc = 0x780F;
                    continue;
                }
                pc = 0x7806;
            }
            0x7806 => {
                h.set_bc(h.bc().wrapping_add(1));
                h.a = h.c;
                h.wr(0xDB5A, h.a);
                h.a = h.b;
                h.wr(0xDB5B, h.a);
                pc = 0x780F;
            }
            0x780F => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.d = h.h;
                h.e = h.l;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.call_out(0x2F45);
                h.h = h.d;
                h.l = h.e;
                if h.carry {
                    pc = 0x782E;
                    continue;
                }
                pc = 0x7824;
            }
            0x7824 => {
                if h.zero {
                    pc = 0x782E;
                    continue;
                }
                pc = 0x7826;
            }
            0x7826 => {
                h.a = h.rd(h.hl());
                h.sub(h.c);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.sbc(h.b);
                h.wr(h.hl(), h.a);
                b52_7840(h);
                return;
            }
            0x782E => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.a = 0xFF;
                h.wr(0xD9EF, h.a);
                h.a = 0xFF;
                h.wr(0xD9F0, h.a);
                h.a = 0x02;
                h.wr(0xD9EE, h.a);
                h.set_hl(0xC190);
                h.a = h.rd(0xDB5A);
                h.c = h.a;
                h.a = h.rd(0xDB5B);
                h.b = h.a;
                dispatch_home("decimal_bc_trim", h);
                h.a = 0x82;
                h.wr(0xDB55, h.a);
                b52_7fcb(h);
                h.cp(0x04);
                if h.carry {
                    pc = 0x785E;
                    continue;
                }
                pc = 0x785A;
            }
            0x785A => {
                h.set_hl(0xDB55);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x785E;
            }
            0x785E => {
                b52_7868(h);
                if h.zero {
                    b52_7875(h);
                }
                b52_78f4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7840`: reads `$DB5A`, `$DB5B`; writes `$DB55`; calls home routines `$00:$0A7C`; calls `$52:$7868`, `$52:$7875`, `$52:$78F4`, `$52:$7FCB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7840(h: &mut Home) {
    let mut pc: u16 = 0x7840;
    loop {
        match pc {
            0x7840 => {
                h.set_hl(0xC190);
                h.a = h.rd(0xDB5A);
                h.c = h.a;
                h.a = h.rd(0xDB5B);
                h.b = h.a;
                dispatch_home("decimal_bc_trim", h);
                h.a = 0x82;
                h.wr(0xDB55, h.a);
                b52_7fcb(h);
                h.cp(0x04);
                if h.carry {
                    pc = 0x785E;
                    continue;
                }
                pc = 0x785A;
            }
            0x785A => {
                h.set_hl(0xDB55);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x785E;
            }
            0x785E => {
                b52_7868(h);
                if h.zero {
                    b52_7875(h);
                }
                b52_78f4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7868`: reads `$DB88`, `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7868(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.and(0x04);
    h.b = h.a;
    h.a = h.rd(0xDB89);
    h.and(0x04);
    h.cp(h.b);
}

/// `$52:$7875`: reads `$DB55`; writes `$DB55`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7875(h: &mut Home) {
    h.a = h.rd(0xDB55);
    h.xor(0x01);
    h.wr(0xDB55, h.a);
}

/// `$52:$787E`: reads `$DB55`; writes `$DB55`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_787e(h: &mut Home) {
    let mut pc: u16 = 0x787E;
    loop {
        match pc {
            0x787E => {
                h.a = h.rd(0xDB55);
                h.cp(0x85);
                if h.zero {
                    return;
                }
                pc = 0x7884;
            }
            0x7884 => {
                h.cp(0xE7);
                if h.zero {
                    pc = 0x788C;
                    continue;
                }
                pc = 0x7888;
            }
            0x7888 => {
                h.a = 0xE7;
                pc = 0x788E;
                continue;
            }
            0x788C => {
                h.a = 0xEA;
                pc = 0x788E;
            }
            0x788E => {
                h.wr(0xDB55, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7892`: calls `$52:$7997`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7892(h: &mut Home) {
    let mut pc: u16 = 0x7892;
    loop {
        match pc {
            0x7892 => {
                b52_7997(h);
                if h.carry {
                    return;
                }
                pc = 0x7896;
            }
            0x7896 => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.set_hl(0x5504);
                h.call_out(0x0010);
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

/// `$52:$78A3`: reads `$DB88`; writes `$D9EE`, `$D9EF`, `$D9F0`, `$DB55`; calls `$52:$6AB8`, `$52:$7868`, `$52:$787E`, `$52:$78F4`, `$52:$7FCB`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_78a3(h: &mut Home) {
    let mut pc: u16 = 0x78A3;
    loop {
        match pc {
            0x78A3 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.b = h.rd(h.hl());
                h.c = h.a;
                h.set_bc(h.bc().wrapping_sub(1));
                h.a = h.b;
                h.or(h.c);
                if h.zero {
                    pc = 0x78C0;
                    continue;
                }
                pc = 0x78B4;
            }
            0x78B4 => {
                h.a = 0x03;
                h.wr(0xD9EE, h.a);
                h.a = 0x00;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), 0x01);
                pc = 0x78E5;
                continue;
            }
            0x78C0 => {
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_sub(1));
                h.wr(h.hl(), h.a);
                h.a = 0xFF;
                h.wr(0xD9EF, h.a);
                h.a = 0x03;
                h.wr(0xD9F0, h.a);
                h.a = 0x02;
                h.wr(0xD9EE, h.a);
                h.a = 0xEA;
                h.wr(0xDB55, h.a);
                b52_7fcb(h);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x78EA;
                    continue;
                }
                pc = 0x78DE;
            }
            0x78DE => {
                h.a = 0xE7;
                h.wr(0xDB55, h.a);
                pc = 0x78EA;
                continue;
            }
            0x78E5 => {
                h.a = 0x85;
                h.wr(0xDB55, h.a);
                pc = 0x78EA;
            }
            0x78EA => {
                b52_7868(h);
                if h.zero {
                    b52_787e(h);
                }
                b52_78f4(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$78F4`: reads `$DB55`, `$DB88`; writes `$C822`, `$C823`, `$DB4E`, `$DB4F`, `$DB50`; calls `$52:$6B48`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_78f4(h: &mut Home) {
    h.set_hl(0x5004);
    h.call_out(0x0010);
    h.set_hl(0xC180);
    h.a = h.l;
    h.wr(0xDB4E, h.a);
    h.a = h.h;
    h.wr(0xDB4F, h.a);
    h.a = h.rd(0xDB88);
    h.wr(0xDB50, h.a);
    b52_6b48(h);
    h.a = 0x00;
    h.wr(0xC822, h.a);
    h.a = h.rd(0xDB55);
    h.wr(0xC823, h.a);
    h.set_hl(0x4C00);
    h.call_out(0x0010);
    h.set_hl(0x5006);
    h.call_out(0x0010);
}

/// `$52:$7920`: reads `$D9EF`, `$D9F0`, `$DB55`, `$DB88`; writes `$C822`, `$C823`, `$D9ED`, `$D9EE`, `$D9EF`, `$D9F0`, `$DB4E`, `$DB4F` ...; calls `$52:$6B48`, `$52:$7868`, `$52:$787E`, `$52:$7A18`, `$52:$7FCB`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7920(h: &mut Home) {
    let mut pc: u16 = 0x7920;
    loop {
        match pc {
            0x7920 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xD9EF);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x792E;
                    continue;
                }
                pc = 0x792B;
            }
            0x792B => {
                h.wr(0xD9ED, h.a);
                pc = 0x792E;
            }
            0x792E => {
                h.a = h.rd(0xD9F0);
                h.cp(0xFF);
                if h.zero {
                    pc = 0x7938;
                    continue;
                }
                pc = 0x7935;
            }
            0x7935 => {
                h.wr(0xD9EE, h.a);
                pc = 0x7938;
            }
            0x7938 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EF, h.a);
                h.wr(0xD9F0, h.a);
                b52_7a18(h);
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB88);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                b52_7fcb(h);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x7966;
                    continue;
                }
                pc = 0x7962;
            }
            0x7962 => {
                h.a = 0xE7;
                pc = 0x7968;
                continue;
            }
            0x7966 => {
                h.a = 0xEA;
                pc = 0x7968;
            }
            0x7968 => {
                h.wr(0xDB55, h.a);
                b52_7868(h);
                if h.zero {
                    b52_787e(h);
                }
                h.a = h.rd(0xDB55);
                h.wr(0xC823, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$797C` (also entered at `$52:$7BEC`): reads `$C899`, `$D9EE`, `$DB56`, `$DB57`, `$DB61`, `$DB62`, `$DB89`, `$DB8A` ...; writes `$C822`, `$C823`, `$C899`, `$D9ED`, `$D9EE`, `$DB4E`, `$DB4F`, `$DB50` ...; dispatches through `rst $00` jump tables of 4, 3, 3, 3, 3, 4, 4, 4 entries; calls home routines `$00:$2F6C`, `$00:$2F76`, `$00:$2FA5`; calls `$52:$4262`, `$52:$5559`, `$52:$5C8F`, `$52:$65B5`, `$52:$65C9`, `$52:$6B43`, `$52:$6B48`, `$52:$6ECF` ...; hands off to `$2F6C`, `$2F76`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_797c(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x797C;
    loop {
        match pc {
            0x6E89 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x32);
                if h.zero {
                    pc = 0x6EF1;
                    continue;
                }
                pc = 0x6E90;
            }
            0x6E90 => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x6EF1;
                    continue;
                }
                pc = 0x6E94;
            }
            0x6E94 => {
                h.cp(0x3B);
                if h.zero {
                    pc = 0x6EF6;
                    continue;
                }
                pc = 0x6E98;
            }
            0x6E98 => {
                h.cp(0x3E);
                if h.zero {
                    pc = 0x6F02;
                    continue;
                }
                pc = 0x6E9C;
            }
            0x6E9C => {
                h.cp(0x3C);
                if h.zero {
                    pc = 0x6F0E;
                    continue;
                }
                pc = 0x6EA0;
            }
            0x6EA0 => {
                h.cp(0x67);
                if h.zero {
                    pc = 0x6F1A;
                    continue;
                }
                pc = 0x6EA4;
            }
            0x6EA4 => {
                h.cp(0x68);
                if h.zero {
                    pc = 0x6F24;
                    continue;
                }
                pc = 0x6EA8;
            }
            0x6EA8 => {
                h.cp(0x69);
                if h.zero {
                    pc = 0x6F2E;
                    continue;
                }
                pc = 0x6EAD;
            }
            0x6EAD => {
                h.cp(0x80);
                if h.zero {
                    pc = 0x6F38;
                    continue;
                }
                pc = 0x6EB2;
            }
            0x6EB2 => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x6F42;
                    continue;
                }
                pc = 0x6EB7;
            }
            0x6EB7 => {
                h.cp(0xAA);
                if h.zero {
                    pc = 0x6F4E;
                    continue;
                }
                pc = 0x6EBC;
            }
            0x6EBC => {
                h.cp(0xD5);
                if h.zero {
                    pc = 0x6F4E;
                    continue;
                }
                pc = 0x6EC1;
            }
            0x6EC1 => {
                b52_6ecf(h);
                if !h.zero {
                    pc = 0x6F52;
                    continue;
                }
                pc = 0x6EC7;
            }
            0x6EC7 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6F56;
                continue;
            }
            0x6EF1 => {
                h.set_hl(0x530E);
                h.call_out(0x0010);
                return;
            }
            0x6EF6 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6EFA);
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
            0x6F02 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F06);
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
            0x6F0E => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F12);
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
            0x6F1A => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F1E);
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
            0x6F24 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F28);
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
            0x6F2E => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F32);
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
            0x6F38 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F3C);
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
            0x6F42 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F46);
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
            0x6F4E => {
                b52_7ab5(h);
                return;
            }
            0x6F52 => {
                b52_7bec(h);
                return;
            }
            0x6F56 => {
                h.set_hl(0x5311);
                h.call_out(0x0010);
                return;
            }
            0x797C => {
                b52_6ecf(h);
                if !h.zero {
                    pc = 0x7BEC;
                    continue;
                }
                pc = 0x7982;
            }
            0x7982 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xD9EE, h.a);
                pc = 0x6F56;
                continue;
            }
            0x7A95 => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.b = h.a;
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x7AB0;
                    continue;
                }
                pc = 0x7AA5;
            }
            0x7AA5 => {
                h.a = h.b;
                h.call_out(0x2FA5);
                if h.zero {
                    pc = 0x7A95;
                    continue;
                }
                pc = 0x7AAB;
            }
            0x7AAB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x7AB0 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7B31 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B3D;
            }
            0x7B3D => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.l;
                h.wr(0xDB61, h.a);
                h.a = h.h;
                h.wr(0xDB62, h.a);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if !h.zero {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B53;
            }
            0x7B53 => {
                b52_65c9(h);
                if !h.carry {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B58;
            }
            0x7B58 => {
                h.a = h.rd(0xDB61);
                h.l = h.a;
                h.a = h.rd(0xDB62);
                h.h = h.a;
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = 0xCE;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7B70 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7B75 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B81;
            }
            0x7B81 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B8E;
            }
            0x7B8E => {
                b52_5c8f(h);
                if !h.carry {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B93;
            }
            0x7B93 => {
                b52_4262(h);
                h.c = 0xCC;
                b52_7fcb(h);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x7BA0;
                    continue;
                }
                pc = 0x7B9F;
            }
            0x7B9F => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x7BA0;
            }
            0x7BA0 => {
                h.a = h.c;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = 0x04;
                h.wr(0xD9ED, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7BB2 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7BB7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BC3;
            }
            0x7BC3 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BD0;
            }
            0x7BD0 => {
                st.push(h.hl());
                b52_65b5(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.carry {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BD7;
            }
            0x7BD7 => {
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                h.a = 0xCF;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7BE7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7BEC => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6E89;
                    continue;
                }
                pc = 0x7BF3;
            }
            0x7BF3 => {
                h.a = 0x13;
                h.wr(0xD9ED, h.a);
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB89);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x7982;
                    continue;
                }
                pc = 0x7C0D;
            }
            0x7C0D => {
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                b52_5559(h);
                h.b = 0x00;
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if h.zero {
                    pc = 0x7C32;
                    continue;
                }
                pc = 0x7C2B;
            }
            0x7C2B => {
                h.set_hl(0xC899);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                h.b = 0x01;
                pc = 0x7C32;
            }
            0x7C32 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6b43(h);
                h.a = h.h;
                h.or(h.l);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7C47;
                    continue;
                }
                pc = 0x7C42;
            }
            0x7C42 => {
                h.a = 0x01;
                h.wr(0xC899, h.a);
                pc = 0x7C47;
            }
            0x7C47 => {
                h.a = h.rd(0xC899);
                h.and(0x01);
                h.add(0xD5);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                let v = h.b;
                h.bit(v, 0);
                if !h.zero {
                    b52_7c92(h);
                }
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xC899);
                h.and(0x01);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xC899);
                h.and(0x01);
                if h.zero {
                    return;
                }
                pc = 0x7C6D;
            }
            0x7C6D => {
                h.a = h.rd(0xD9EE);
                h.add(0x01);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x77C8 => {
                b52_77c8(h);
                return;
            }
            0x77E2 => {
                b52_77e2(h);
                return;
            }
            0x7892 => {
                b52_7892(h);
                return;
            }
            0x78A3 => {
                b52_78a3(h);
                return;
            }
            0x7920 => {
                b52_7920(h);
                return;
            }
            0x798E => {
                b52_798e(h);
                return;
            }
            0x79A4 => {
                b52_79a4(h);
                return;
            }
            0x79B5 => {
                b52_79b5(h);
                return;
            }
            0x7A49 => {
                b52_7a49(h);
                return;
            }
            0x7A5F => {
                b52_7a5f(h);
                return;
            }
            0x7A69 => {
                b52_7a69(h);
                return;
            }
            0x7A80 => {
                b52_7a80(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$798E`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_798e(h: &mut Home) {
    h.set_hl(0xD9EE);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    h.set_hl(0x4C00);
    h.call_out(0x0010);
}

/// `$52:$7997`: reads `$DB88`; calls home routines `$00:$2FA5`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7997(h: &mut Home) {
    let mut pc: u16 = 0x7997;
    loop {
        match pc {
            0x7997 => {
                h.a = h.rd(0xDB88);
                h.call_out(0x2FA5);
                if !h.carry {
                    return;
                }
                pc = 0x799E;
            }
            0x799E => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$79A4`: calls `$52:$7997`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_79a4(h: &mut Home) {
    let mut pc: u16 = 0x79A4;
    loop {
        match pc {
            0x79A4 => {
                b52_7997(h);
                if h.carry {
                    return;
                }
                pc = 0x79A8;
            }
            0x79A8 => {
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                h.set_hl(0x5504);
                h.call_out(0x0010);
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

/// `$52:$79B5`: reads `$DB88`; writes `$D9EE`, `$D9EF`, `$D9F0`, `$DB5A`, `$DB5B`; calls `$52:$69B7`, `$52:$6AB8`, `$52:$7840`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_79b5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x79B5;
    loop {
        match pc {
            0x79B5 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBA3);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                st.push(h.hl());
                b52_69b7(h);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.l;
                h.wr(0xDB5A, h.a);
                h.a = h.h;
                h.wr(0xDB5B, h.a);
                let v = st.pop().unwrap_or(0);
                h.set_bc(v);
                h.a = h.c;
                h.sub(h.l);
                h.c = h.a;
                h.a = h.b;
                h.sbc(h.h);
                h.b = h.a;
                if h.carry {
                    pc = 0x79E5;
                    continue;
                }
                pc = 0x79E0;
            }
            0x79E0 => {
                h.or(h.c);
                if h.zero {
                    pc = 0x79E5;
                    continue;
                }
                pc = 0x79E3;
            }
            0x79E3 => {
                pc = 0x79E8;
                continue;
            }
            0x79E5 => {
                h.set_bc(0x0000);
                pc = 0x79E8;
            }
            0x79E8 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.c;
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.b);
                h.or(h.c);
                if !h.zero {
                    pc = 0x7A02;
                    continue;
                }
                pc = 0x79EF;
            }
            0x79EF => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.dec8(v);
                h.wr(h.hl(), v);
                h.a = 0x04;
                h.wr(0xD9EF, h.a);
                h.a = 0xFF;
                h.wr(0xD9F0, h.a);
                h.a = 0x02;
                h.wr(0xD9EE, h.a);
                pc = 0x7A02;
            }
            0x7A02 => {
                b52_7840(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7A18`: reads `$DB88`, `$DB89`; writes `$DB89`, `$DD61`; calls `$52:$7242`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7a18(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7A18;
    loop {
        match pc {
            0x7A18 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDD1B);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.wr(h.hl(), 0x01);
                h.a = h.rd(0xDB89);
                st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
                h.a = h.rd(0xDB88);
                h.wr(0xDB89, h.a);
                b52_7242(h);
                let v = st.pop().unwrap_or(0);
                h.a = (v >> 8) as u8;
                h.zero = v & 0x80 != 0;
                h.carry = v & 0x10 != 0;
                h.wr(0xDB89, h.a);
                h.a = h.rd(0xDB88);
                h.cp(0x04);
                if h.carry {
                    pc = 0x7A48;
                    continue;
                }
                pc = 0x7A3E;
            }
            0x7A3E => {
                h.cp(0x07);
                if h.zero {
                    pc = 0x7A48;
                    continue;
                }
                pc = 0x7A42;
            }
            0x7A42 => {
                h.a = h.rd(0xDB88);
                h.wr(0xDD61, h.a);
                pc = 0x7A48;
            }
            0x7A48 => {
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7A49`: reads `$DB88`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7a49(h: &mut Home) {
    let mut pc: u16 = 0x7A49;
    loop {
        match pc {
            0x7A49 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB03);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 4);
                if !h.zero {
                    pc = 0x7A5A;
                    continue;
                }
                pc = 0x7A56;
            }
            0x7A56 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x7A5A;
            }
            0x7A5A => {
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

/// `$52:$7A5F`: reads `$DB88`; writes `$DB89`; calls `$52:$5F5E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7a5f(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.wr(0xDB89, h.a);
    b52_5f5e(h);
}

/// `$52:$7A69`: reads `$DB89`; calls home routines `$00:$2FA5`; calls `$52:$44F8`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7a69(h: &mut Home) {
    let mut pc: u16 = 0x7A69;
    loop {
        match pc {
            0x7A69 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.zero {
                    pc = 0x7A7B;
                    continue;
                }
                pc = 0x7A75;
            }
            0x7A75 => {
                if !h.carry {
                    pc = 0x7A7B;
                    continue;
                }
                pc = 0x7A77;
            }
            0x7A77 => {
                b52_44f8(h);
                return;
            }
            0x7A7B => {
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

/// `$52:$7A80`: writes `$C822`, `$C823`; calls `$52:$6C23`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7a80(h: &mut Home) {
    h.set_hl(0xD9EE);
    let v = h.rd(h.hl());
    let v = h.inc8(v);
    h.wr(h.hl(), v);
    b52_6c23(h);
    h.a = 0x9E;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.set_hl(0x4C00);
    h.call_out(0x0010);
}

/// `$52:$7AB5`: reads `$C899`, `$DB88`; writes `$D9ED`; calls home routines `$00:$2FA5`; calls `$52:$6AB8`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7ab5(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7AB5;
    loop {
        match pc {
            0x7AB5 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCEC);
                b52_6ab8(h);
                st.push(h.hl());
                h.a = h.rd(0xC899);
                h.and(0x03);
                h.set_hl(0x7AFF);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                h.a = h.rd(h.hl());
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.c = h.a;
                st.push(h.hl());
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.xor(0x04);
                h.b = h.a;
                h.a = h.c;
                h.cp(0x3A);
                if !h.zero {
                    pc = 0x7AF6;
                    continue;
                }
                pc = 0x7ADF;
            }
            0x7ADF => {
                h.a = h.rd(0xC899);
                h.and(0x03);
                h.add(h.b);
                pc = 0x7AE5;
            }
            0x7AE5 => {
                h.b = h.a;
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x7AF6;
                    continue;
                }
                pc = 0x7AEB;
            }
            0x7AEB => {
                h.a = h.b;
                h.and(0x03);
                if !h.zero {
                    pc = 0x7AF3;
                    continue;
                }
                pc = 0x7AF0;
            }
            0x7AF0 => {
                h.b = h.a;
                h.or(0x03);
                pc = 0x7AF3;
            }
            0x7AF3 => {
                let v = h.a;
                let v = h.dec8(v);
                h.a = v;
                pc = 0x7AE5;
                continue;
            }
            0x7AF6 => {
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                h.a = h.b;
                h.wr(h.hl(), h.a);
                h.a = 0x00;
                h.wr(0xD9ED, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7B1A`: reads `$DB88`, `$DB8A`; calls `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7b1a(h: &mut Home) {
    let mut pc: u16 = 0x7B1A;
    loop {
        match pc {
            0x7B1A => {
                h.a = h.rd(0xDB8A);
                h.cp(0x32);
                if h.zero {
                    pc = 0x7B24;
                    continue;
                }
                pc = 0x7B21;
            }
            0x7B21 => {
                h.cp(0x66);
                if !h.zero {
                    return;
                }
                pc = 0x7B24;
            }
            0x7B24 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDBC3);
                b52_6ab8(h);
                let v = h.a;
                h.xor(v);
                h.wr(h.hl(), h.a);
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.hl(), h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7BEC`: reads `$C899`, `$D9EE`, `$DB56`, `$DB57`, `$DB61`, `$DB62`, `$DB89`, `$DB8A` ...; writes `$C822`, `$C823`, `$C899`, `$D9ED`, `$D9EE`, `$DB4E`, `$DB4F`, `$DB50` ...; dispatches through `rst $00` jump tables of 4, 3, 3, 3, 3, 4, 4, 4 entries; calls home routines `$00:$2F6C`, `$00:$2F76`, `$00:$2FA5`; calls `$52:$4262`, `$52:$5559`, `$52:$5C8F`, `$52:$65B5`, `$52:$65C9`, `$52:$6B43`, `$52:$6B48`, `$52:$6ECF` ...; hands off to `$2F6C`, `$2F76`, `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7bec(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    let mut pc: u16 = 0x7BEC;
    loop {
        match pc {
            0x6E89 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x32);
                if h.zero {
                    pc = 0x6EF1;
                    continue;
                }
                pc = 0x6E90;
            }
            0x6E90 => {
                h.cp(0x96);
                if h.zero {
                    pc = 0x6EF1;
                    continue;
                }
                pc = 0x6E94;
            }
            0x6E94 => {
                h.cp(0x3B);
                if h.zero {
                    pc = 0x6EF6;
                    continue;
                }
                pc = 0x6E98;
            }
            0x6E98 => {
                h.cp(0x3E);
                if h.zero {
                    pc = 0x6F02;
                    continue;
                }
                pc = 0x6E9C;
            }
            0x6E9C => {
                h.cp(0x3C);
                if h.zero {
                    pc = 0x6F0E;
                    continue;
                }
                pc = 0x6EA0;
            }
            0x6EA0 => {
                h.cp(0x67);
                if h.zero {
                    pc = 0x6F1A;
                    continue;
                }
                pc = 0x6EA4;
            }
            0x6EA4 => {
                h.cp(0x68);
                if h.zero {
                    pc = 0x6F24;
                    continue;
                }
                pc = 0x6EA8;
            }
            0x6EA8 => {
                h.cp(0x69);
                if h.zero {
                    pc = 0x6F2E;
                    continue;
                }
                pc = 0x6EAD;
            }
            0x6EAD => {
                h.cp(0x80);
                if h.zero {
                    pc = 0x6F38;
                    continue;
                }
                pc = 0x6EB2;
            }
            0x6EB2 => {
                h.cp(0x95);
                if h.zero {
                    pc = 0x6F42;
                    continue;
                }
                pc = 0x6EB7;
            }
            0x6EB7 => {
                h.cp(0xAA);
                if h.zero {
                    pc = 0x6F4E;
                    continue;
                }
                pc = 0x6EBC;
            }
            0x6EBC => {
                h.cp(0xD5);
                if h.zero {
                    pc = 0x6F4E;
                    continue;
                }
                pc = 0x6EC1;
            }
            0x6EC1 => {
                b52_6ecf(h);
                if !h.zero {
                    pc = 0x6F52;
                    continue;
                }
                pc = 0x6EC7;
            }
            0x6EC7 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                pc = 0x6F56;
                continue;
            }
            0x6EF1 => {
                h.set_hl(0x530E);
                h.call_out(0x0010);
                return;
            }
            0x6EF6 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6EFA);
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
            0x6F02 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F06);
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
            0x6F0E => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F12);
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
            0x6F1A => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F1E);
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
            0x6F24 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F28);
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
            0x6F2E => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F32);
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
            0x6F38 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F3C);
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
            0x6F42 => {
                h.a = h.rd(0xD9EE);
                h.set_hl(0x6F46);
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
            0x6F4E => {
                b52_7ab5(h);
                return;
            }
            0x6F52 => {
                b52_7bec(h);
                return;
            }
            0x6F56 => {
                h.set_hl(0x5311);
                h.call_out(0x0010);
                return;
            }
            0x7982 => {
                h.set_hl(0xD9ED);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = 0x00;
                h.wr(0xD9EE, h.a);
                pc = 0x6F56;
                continue;
            }
            0x7A95 => {
                h.set_hl(0x5004);
                h.call_out(0x0010);
                h.set_hl(0xDB89);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(h.hl());
                h.b = h.a;
                h.and(0x03);
                h.cp(0x03);
                if h.zero {
                    pc = 0x7AB0;
                    continue;
                }
                pc = 0x7AA5;
            }
            0x7AA5 => {
                h.a = h.b;
                h.call_out(0x2FA5);
                if h.zero {
                    pc = 0x7A95;
                    continue;
                }
                pc = 0x7AAB;
            }
            0x7AAB => {
                let v = h.a;
                h.xor(v);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x7AB0 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7B31 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B3D;
            }
            0x7B3D => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.l;
                h.wr(0xDB61, h.a);
                h.a = h.h;
                h.wr(0xDB62, h.a);
                h.a = h.rd(h.hl());
                h.and(0x03);
                if !h.zero {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B53;
            }
            0x7B53 => {
                b52_65c9(h);
                if !h.carry {
                    pc = 0x7B70;
                    continue;
                }
                pc = 0x7B58;
            }
            0x7B58 => {
                h.a = h.rd(0xDB61);
                h.l = h.a;
                h.a = h.rd(0xDB62);
                h.h = h.a;
                let v = h.rd(h.hl()) | (1 << 0);
                h.wr(h.hl(), v);
                h.a = 0xCE;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7B70 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7B75 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B81;
            }
            0x7B81 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 7);
                if !h.zero {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B8E;
            }
            0x7B8E => {
                b52_5c8f(h);
                if !h.carry {
                    pc = 0x7BB2;
                    continue;
                }
                pc = 0x7B93;
            }
            0x7B93 => {
                b52_4262(h);
                h.c = 0xCC;
                b52_7fcb(h);
                h.cp(0x04);
                if !h.carry {
                    pc = 0x7BA0;
                    continue;
                }
                pc = 0x7B9F;
            }
            0x7B9F => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                pc = 0x7BA0;
            }
            0x7BA0 => {
                h.a = h.c;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.a = 0x04;
                h.wr(0xD9ED, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7BB2 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7BB7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                h.a = h.rd(0xDB89);
                h.call_out(0x2FA5);
                if h.carry {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BC3;
            }
            0x7BC3 => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 6);
                if !h.zero {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BD0;
            }
            0x7BD0 => {
                st.push(h.hl());
                b52_65b5(h);
                let v = st.pop().unwrap_or(0);
                h.set_hl(v);
                if !h.carry {
                    pc = 0x7BE7;
                    continue;
                }
                pc = 0x7BD7;
            }
            0x7BD7 => {
                let v = h.rd(h.hl()) | (1 << 6);
                h.wr(h.hl(), v);
                h.a = 0xCF;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.set_hl(0x5F06);
                h.call_out(0x0010);
                return;
            }
            0x7BE7 => {
                h.set_hl(0xD9EE);
                let v = h.rd(h.hl());
                let v = h.inc8(v);
                h.wr(h.hl(), v);
                return;
            }
            0x7BEC => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x6E89;
                    continue;
                }
                pc = 0x7BF3;
            }
            0x7BF3 => {
                h.a = 0x13;
                h.wr(0xD9ED, h.a);
                h.set_hl(0xC180);
                h.a = h.l;
                h.wr(0xDB4E, h.a);
                h.a = h.h;
                h.wr(0xDB4F, h.a);
                h.a = h.rd(0xDB89);
                h.b = h.a;
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x7982;
                    continue;
                }
                pc = 0x7C0D;
            }
            0x7C0D => {
                h.a = h.rd(0xDB89);
                h.wr(0xDB50, h.a);
                b52_6b48(h);
                b52_5559(h);
                h.b = 0x00;
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB42);
                h.add(h.l);
                h.l = h.a;
                h.a = 0x00;
                h.adc(h.h);
                h.h = h.a;
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if h.zero {
                    pc = 0x7C32;
                    continue;
                }
                pc = 0x7C2B;
            }
            0x7C2B => {
                h.set_hl(0xC899);
                let v = h.rd(h.hl()) & !(1 << 0);
                h.wr(h.hl(), v);
                h.b = 0x01;
                pc = 0x7C32;
            }
            0x7C32 => {
                h.a = h.rd(0xDB56);
                h.l = h.a;
                h.a = h.rd(0xDB57);
                h.h = h.a;
                b52_6b43(h);
                h.a = h.h;
                h.or(h.l);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7C47;
                    continue;
                }
                pc = 0x7C42;
            }
            0x7C42 => {
                h.a = 0x01;
                h.wr(0xC899, h.a);
                pc = 0x7C47;
            }
            0x7C47 => {
                h.a = h.rd(0xC899);
                h.and(0x01);
                h.add(0xD5);
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                let v = h.b;
                h.bit(v, 0);
                if !h.zero {
                    b52_7c92(h);
                }
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                h.a = h.rd(0xC899);
                h.and(0x01);
                h.wr(0xD9EE, h.a);
                h.a = h.rd(0xC899);
                h.and(0x01);
                if h.zero {
                    return;
                }
                pc = 0x7C6D;
            }
            0x7C6D => {
                h.a = h.rd(0xD9EE);
                h.add(0x01);
                h.wr(0xD9EE, h.a);
                return;
            }
            0x77C8 => {
                b52_77c8(h);
                return;
            }
            0x77E2 => {
                b52_77e2(h);
                return;
            }
            0x7892 => {
                b52_7892(h);
                return;
            }
            0x78A3 => {
                b52_78a3(h);
                return;
            }
            0x7920 => {
                b52_7920(h);
                return;
            }
            0x797C => {
                b52_797c(h);
                return;
            }
            0x798E => {
                b52_798e(h);
                return;
            }
            0x79A4 => {
                b52_79a4(h);
                return;
            }
            0x79B5 => {
                b52_79b5(h);
                return;
            }
            0x7A49 => {
                b52_7a49(h);
                return;
            }
            0x7A5F => {
                b52_7a5f(h);
                return;
            }
            0x7A69 => {
                b52_7a69(h);
                return;
            }
            0x7A80 => {
                b52_7a80(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7C92`: writes `$C823`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7c92(h: &mut Home) {
    h.a = 0x6A;
    h.wr(0xC823, h.a);
}

/// `$52:$7C98`: reads `$DB88`, `$DB89`; writes `$DB88`, `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7c98(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.l = h.a;
    h.a = h.rd(0xDB89);
    h.h = h.a;
    h.a = h.l;
    h.wr(0xDB89, h.a);
    h.a = h.h;
    h.wr(0xDB88, h.a);
}

/// `$52:$7D77`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7d77(h: &mut Home) {
    h.set_hl(0x5701);
    h.call_out(0x0010);
}

/// `$52:$7D7C`: reads `$DB74`, `$DB75`, `$DB89`, `$DD6D`; writes `$DD6D`; calls home routines `$00:$2FA5`; hands off to `$2FA5`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7d7c(h: &mut Home) {
    let mut pc: u16 = 0x7D7C;
    loop {
        match pc {
            0x7D7C => {
                h.a = h.rd(0xDD6D);
                h.cp(0x02);
                if !h.zero {
                    pc = 0x7DC8;
                    continue;
                }
                pc = 0x7D83;
            }
            0x7D83 => {
                h.a = h.rd(0xDB89);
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
                h.bit(v, 5);
                if h.zero {
                    pc = 0x7DC8;
                    continue;
                }
                pc = 0x7D97;
            }
            0x7D97 => {
                h.a = h.rd(0xDB89);
                h.e = h.a;
                h.and(0x04);
                h.c = h.a;
                h.cp(0x04);
                if h.carry {
                    pc = 0x7DA7;
                    continue;
                }
                pc = 0x7DA2;
            }
            0x7DA2 => {
                h.a = h.rd(0xDB75);
                pc = 0x7DAA;
                continue;
            }
            0x7DA7 => {
                h.a = h.rd(0xDB74);
                pc = 0x7DAA;
            }
            0x7DAA => {
                h.b = h.a;
                pc = 0x7DAB;
            }
            0x7DAB => {
                h.a = h.c;
                h.cp(h.e);
                if h.zero {
                    pc = 0x7DB1;
                    continue;
                }
                pc = 0x7DAF;
            }
            0x7DAF => {
                if !h.carry {
                    pc = 0x7DB7;
                    continue;
                }
                pc = 0x7DB1;
            }
            0x7DB1 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7DAB;
                    continue;
                }
                pc = 0x7DB5;
            }
            0x7DB5 => {
                pc = 0x7DC8;
                continue;
            }
            0x7DB7 => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if !h.carry {
                    pc = 0x7DC3;
                    continue;
                }
                pc = 0x7DBD;
            }
            0x7DBD => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7DB7;
                    continue;
                }
                pc = 0x7DC1;
            }
            0x7DC1 => {
                pc = 0x7DC8;
                continue;
            }
            0x7DC3 => {
                let v = h.a;
                h.xor(v);
                h.wr(0xDD6D, h.a);
                return;
            }
            0x7DC8 => {
                h.set_hl(0x4C03);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7DCD`: reads `$DB88`; calls home routines `$00:$2F6C`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7dcd(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDB06);
    h.call_out(0x2F6C);
}

/// `$52:$7DD7`: reads `$DB88`, `$DB89`, `$DB8A`, `$DCFC`, `$DCFF`, `$DD6C`, `$DD6E`; writes `$C1C9`, `$DB4C`, `$DD6C`; calls home routines `$00:$2F6C`, `$00:$2F76`; calls `$52:$7E74`, `$52:$7EF1`; hands off to `$2F6C`, `$2F76`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7dd7(h: &mut Home) {
    let mut pc: u16 = 0x7DD7;
    loop {
        match pc {
            0x7DD7 => {
                h.a = h.rd(0xDB8A);
                h.cp(0x7F);
                if !h.zero {
                    pc = 0x7DE0;
                    continue;
                }
                pc = 0x7DDE;
            }
            0x7DDE => {
                let v = h.a;
                h.xor(v);
                return;
            }
            0x7DE0 => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    pc = 0x7DDE;
                    continue;
                }
                pc = 0x7DE6;
            }
            0x7DE6 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x7DF9;
                    continue;
                }
                pc = 0x7DEC;
            }
            0x7DEC => {
                h.cp(0x08);
                if h.zero {
                    pc = 0x7DDE;
                    continue;
                }
                pc = 0x7DF0;
            }
            0x7DF0 => {
                h.cp(0x20);
                if !h.zero {
                    pc = 0x7DDE;
                    continue;
                }
                pc = 0x7DF4;
            }
            0x7DF4 => {
                b52_7ef1(h);
                pc = 0x7DDE;
                continue;
            }
            0x7DF9 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDB06);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0x0C);
                h.cp(0x0C);
                if h.zero {
                    return;
                }
                pc = 0x7E08;
            }
            0x7E08 => {
                h.a = h.rd(0xDCFC);
                let v = h.a;
                h.bit(v, 4);
                if h.zero {
                    pc = 0x7DDE;
                    continue;
                }
                pc = 0x7E0F;
            }
            0x7E0F => {
                h.a = h.rd(0xDB89);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl());
                h.bit(v, 3);
                if h.zero {
                    pc = 0x7DDE;
                    continue;
                }
                pc = 0x7E1C;
            }
            0x7E1C => {
                h.a = h.rd(0xDB89);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x7DDE;
                    continue;
                }
                pc = 0x7E24;
            }
            0x7E24 => {
                h.a = h.rd(0xDCFF);
                let v = h.a;
                h.bit(v, 2);
                if h.zero {
                    pc = 0x7E44;
                    continue;
                }
                pc = 0x7E2B;
            }
            0x7E2B => {
                h.a = 0xD3;
                b52_7e74(h);
                h.a = 0x08;
                h.wr(0xDD6C, h.a);
                h.a = 0x08;
                h.wr(0xDB4C, h.a);
                h.set_hl(0x5309);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xC1C9, h.a);
                h.carry = true;
                return;
            }
            0x7E44 => {
                h.a = 0xD4;
                b52_7e74(h);
                let v = h.a;
                h.xor(v);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7E74`: writes `$C822`, `$C823`; calls `$52:$6C23`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7e74(h: &mut Home) {
    let mut st: Vec<u16> = Vec::new();
    st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);
    b52_6c23(h);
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
}

/// `$52:$7E85` (also entered at `$52:$7EA7`): reads `$DB88`, `$DD6D`, `$DD6E`; writes `$DB89`; calls home routines `$00:$2F6C`; calls `$52:$6AB8`, `$52:$7EA7`; hands off to `$2F6C`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7e85(h: &mut Home) {
    let mut pc: u16 = 0x7E85;
    loop {
        match pc {
            0x7E85 => {
                h.a = h.rd(0xDD6E);
                let v = h.a;
                h.or(v);
                if h.zero {
                    return;
                }
                pc = 0x7E8A;
            }
            0x7E8A => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x7E96;
                    continue;
                }
                pc = 0x7E8E;
            }
            0x7E8E => {
                h.a = h.rd(0xDD6D);
                h.cp(0x02);
                if h.zero {
                    pc = 0x7EA7;
                    continue;
                }
                pc = 0x7E95;
            }
            0x7E95 => {
                return;
            }
            0x7E96 => {
                b52_7ea7(h);
                h.set_hl(0xDB08);
                h.call_out(0x2F6C);
                let v = h.rd(h.hl()) & !(1 << 4);
                h.wr(h.hl(), v);
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.rd(h.hl());
                h.and(0x0F);
                h.wr(h.hl(), h.a);
                return;
            }
            0x7EA7 => {
                h.a = h.rd(0xDB88);
                h.set_hl(0xDCED);
                b52_6ab8(h);
                h.a = h.rd(h.hl());
                h.wr(0xDB89, h.a);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7EA7`: reads `$DB88`; writes `$DB89`; calls `$52:$6AB8`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7ea7(h: &mut Home) {
    h.a = h.rd(0xDB88);
    h.set_hl(0xDCED);
    b52_6ab8(h);
    h.a = h.rd(h.hl());
    h.wr(0xDB89, h.a);
}

/// `$52:$7EB5`: writes `$C822`, `$C823`, `$DB77`, `$DB78`, `$DB8A`; calls `$52:$7085`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7eb5(h: &mut Home) {
    h.a = 0xBB;
    h.wr(0xC823, h.a);
    let v = h.a;
    h.xor(v);
    h.wr(0xC822, h.a);
    h.set_hl(0x4C00);
    h.call_out(0x0010);
    h.a = 0x01;
    h.wr(0xDB8A, h.a);
    h.a = 0xFF;
    h.wr(0xDB77, h.a);
    h.a = 0xFF;
    h.wr(0xDB78, h.a);
    h.set_hl(0x5406);
    h.call_out(0x0010);
    b52_7085(h);
}

/// `$52:$7ED9`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7ed9(h: &mut Home) {
    h.set_hl(0x5700);
    h.call_out(0x0010);
}

/// `$52:$7EDE`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7ede(h: &mut Home) {
    h.set_hl(0x580C);
    h.call_out(0x0010);
}

/// `$52:$7EE3`: far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7ee3(h: &mut Home) {
    h.set_hl(0x510F);
    h.call_out(0x0010);
}

/// `$52:$7EE8`: reads `$C825`; calls `$52:$710E`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7ee8(h: &mut Home) {
    let mut pc: u16 = 0x7EE8;
    loop {
        match pc {
            0x7EE8 => {
                h.a = h.rd(0xC825);
                let v = h.a;
                h.or(v);
                if !h.zero {
                    return;
                }
                pc = 0x7EED;
            }
            0x7EED => {
                b52_710e(h);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7EF1`: reads `$DB4C`, `$DB88`, `$DB89`, `$DD6C`; writes `$C822`, `$C823`, `$DB4C`, `$DB88`, `$DB89`, `$DD69`, `$DD6C`, `$DD6D`; calls home routines `$00:$2F6C`, `$00:$2F76`; calls `$52:$7FB2`; hands off to `$2F6C`, `$2F76`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7ef1(h: &mut Home) {
    let mut pc: u16 = 0x7EF1;
    loop {
        match pc {
            0x7EF1 => {
                h.a = h.rd(0xDD6C);
                let v = h.a;
                h.or(v);
                if h.zero {
                    pc = 0x7FC9;
                    continue;
                }
                pc = 0x7EF8;
            }
            0x7EF8 => {
                h.set_hl(0xC1C0);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDB88, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDB89, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xDD69, h.a);
                h.a = h.rd(0xDB88);
                h.set_de(0xDCEC);
                let v = h.a;
                h.add(v);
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
                h.a = h.rd(0xDB89);
                h.set_de(0xDCEC);
                let v = h.a;
                h.add(v);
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
                h.a = h.rd(0xDB89);
                h.set_de(0xDD13);
                h.add(h.e);
                h.e = h.a;
                h.a = 0x00;
                h.adc(h.d);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.wr(h.de(), h.a);
                h.a = h.rd(0xDD6C);
                h.cp(0x40);
                if h.zero {
                    pc = 0x7FC9;
                    continue;
                }
                pc = 0x7F41;
            }
            0x7F41 => {
                h.cp(0x01);
                if h.zero {
                    pc = 0x7F9E;
                    continue;
                }
                pc = 0x7F45;
            }
            0x7F45 => {
                h.cp(0x02);
                if h.zero {
                    pc = 0x7F55;
                    continue;
                }
                pc = 0x7F49;
            }
            0x7F49 => {
                h.cp(0x04);
                if h.zero {
                    b52_7fb2(h);
                }
                pc = 0x7F4E;
            }
            0x7F4E => {
                h.a = 0x00;
                h.wr(0xDD6C, h.a);
                let v = h.a;
                h.xor(v);
                return;
            }
            0x7F55 => {
                h.a = h.rd(0xDB89);
                h.rrca();
                h.rrca();
                h.and(0x01);
                h.set_hl(0xDB4A);
                h.add(h.l);
                h.l = h.a;
                h.a = h.rd(h.hl());
                h.rrca();
                h.rrca();
                h.and(0x03);
                h.l = h.a;
                h.a = h.rd(0xDB89);
                h.and(0x04);
                h.or(h.l);
                h.wr(0xDB4C, h.a);
                h.call_out(0x2F76);
                if h.carry {
                    pc = 0x7F83;
                    continue;
                }
                pc = 0x7F75;
            }
            0x7F75 => {
                h.a = h.rd(0xDB4C);
                h.set_hl(0xDB02);
                h.call_out(0x2F6C);
                h.a = h.rd(h.hl());
                h.and(0xC0);
                if h.zero {
                    pc = 0x7F4E;
                    continue;
                }
                pc = 0x7F83;
            }
            0x7F83 => {
                h.a = h.rd(0xDB89);
                h.or(0x03);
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
                h.a = h.rd(h.hl());
                h.or(0x03);
                h.wr(h.hl(), h.a);
                pc = 0x7FC9;
                continue;
            }
            0x7F9E => {
                h.a = 0xD9;
                h.wr(0xC823, h.a);
                h.a = 0x00;
                h.wr(0xC822, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                let v = h.a;
                h.xor(v);
                h.wr(0xDD6D, h.a);
                pc = 0x7F4E;
                continue;
            }
            0x7FC9 => {
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7FB2`: reads `$DD6D`; writes `$C822`, `$C823`, `$DD6D`; far-calls through `rst $10`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7fb2(h: &mut Home) {
    let mut pc: u16 = 0x7FB2;
    loop {
        match pc {
            0x7FB2 => {
                h.a = h.rd(0xDD6D);
                h.cp(0x07);
                if !h.zero {
                    return;
                }
                pc = 0x7FB8;
            }
            0x7FB8 => {
                h.a = 0xDE;
                h.wr(0xC823, h.a);
                let v = h.a;
                h.xor(v);
                h.wr(0xC822, h.a);
                h.wr(0xDD6D, h.a);
                h.set_hl(0x4C00);
                h.call_out(0x0010);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7FCB`: reads `$C863`, `$DB88`, `$DB89`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7fcb(h: &mut Home) {
    let mut pc: u16 = 0x7FCB;
    loop {
        match pc {
            0x7FCB => {
                h.a = h.rd(0xC863);
                let v = h.a;
                h.bit(v, 1);
                h.a = h.rd(0xDB89);
                if h.zero {
                    return;
                }
                pc = 0x7FD4;
            }
            0x7FD4 => {
                h.a = h.rd(0xDB88);
                return;
            }
            _ => return,
        }
    }
}

/// `$52:$7FD8`: reads `$DB88`; calls home routines `$00:$2FA5`; hands off to `$2FA5`.
/// Translated from the ROM bytes; checked against them by the bank oracle.
pub fn b52_7fd8(h: &mut Home) {
    let mut pc: u16 = 0x7FD8;
    loop {
        match pc {
            0x7FD8 => {
                h.a = h.rd(0xDB88);
                h.and(0x04);
                h.xor(0x04);
                h.c = h.a;
                h.b = 0x03;
                pc = 0x7FE2;
            }
            0x7FE2 => {
                h.a = h.c;
                h.call_out(0x2FA5);
                if !h.carry {
                    return;
                }
                pc = 0x7FE7;
            }
            0x7FE7 => {
                let v = h.c;
                let v = h.inc8(v);
                h.c = v;
                let v = h.b;
                let v = h.dec8(v);
                h.b = v;
                if !h.zero {
                    pc = 0x7FE2;
                    continue;
                }
                pc = 0x7FEB;
            }
            0x7FEB => {
                h.carry = true;
                return;
            }
            _ => return,
        }
    }
}

pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "b52_41cd" => b52_41cd(h),
        "b52_41d4" => b52_41d4(h),
        "b52_41db" => b52_41db(h),
        "b52_41e2" => b52_41e2(h),
        "b52_41e9" => b52_41e9(h),
        "b52_41f0" => b52_41f0(h),
        "b52_41f7" => b52_41f7(h),
        "b52_422b" => b52_422b(h),
        "b52_4235" => b52_4235(h),
        "b52_4262" => b52_4262(h),
        "b52_427c" => b52_427c(h),
        "b52_42aa" => b52_42aa(h),
        "b52_42d8" => b52_42d8(h),
        "b52_4308" => b52_4308(h),
        "b52_4330" => b52_4330(h),
        "b52_434a" => b52_434a(h),
        "b52_436d" => b52_436d(h),
        "b52_4385" => b52_4385(h),
        "b52_43a8" => b52_43a8(h),
        "b52_43c0" => b52_43c0(h),
        "b52_43fb" => b52_43fb(h),
        "b52_4415" => b52_4415(h),
        "b52_4434" => b52_4434(h),
        "b52_446c" => b52_446c(h),
        "b52_4479" => b52_4479(h),
        "b52_447f" => b52_447f(h),
        "b52_44c4" => b52_44c4(h),
        "b52_44f8" => b52_44f8(h),
        "b52_457e" => b52_457e(h),
        "b52_458f" => b52_458f(h),
        "b52_45a7" => b52_45a7(h),
        "b52_45d8" => b52_45d8(h),
        "b52_45fe" => b52_45fe(h),
        "b52_4616" => b52_4616(h),
        "b52_4625" => b52_4625(h),
        "b52_462f" => b52_462f(h),
        "b52_464c" => b52_464c(h),
        "b52_4653" => b52_4653(h),
        "b52_467c" => b52_467c(h),
        "b52_4683" => b52_4683(h),
        "b52_46be" => b52_46be(h),
        "b52_46cf" => b52_46cf(h),
        "b52_470f" => b52_470f(h),
        "b52_4720" => b52_4720(h),
        "b52_472a" => b52_472a(h),
        "b52_4734" => b52_4734(h),
        "b52_473e" => b52_473e(h),
        "b52_4748" => b52_4748(h),
        "b52_4752" => b52_4752(h),
        "b52_475c" => b52_475c(h),
        "b52_4766" => b52_4766(h),
        "b52_4770" => b52_4770(h),
        "b52_477a" => b52_477a(h),
        "b52_4784" => b52_4784(h),
        "b52_478e" => b52_478e(h),
        "b52_4798" => b52_4798(h),
        "b52_4807" => b52_4807(h),
        "b52_480c" => b52_480c(h),
        "b52_4888" => b52_4888(h),
        "b52_4897" => b52_4897(h),
        "b52_48b4" => b52_48b4(h),
        "b52_4918" => b52_4918(h),
        "b52_492b" => b52_492b(h),
        "b52_4932" => b52_4932(h),
        "b52_493c" => b52_493c(h),
        "b52_4946" => b52_4946(h),
        "b52_494d" => b52_494d(h),
        "b52_4954" => b52_4954(h),
        "b52_497b" => b52_497b(h),
        "b52_49d2" => b52_49d2(h),
        "b52_4a00" => b52_4a00(h),
        "b52_4a22" => b52_4a22(h),
        "b52_4a57" => b52_4a57(h),
        "b52_4a7b" => b52_4a7b(h),
        "b52_4aa3" => b52_4aa3(h),
        "b52_4ac5" => b52_4ac5(h),
        "b52_4ae7" => b52_4ae7(h),
        "b52_4b34" => b52_4b34(h),
        "b52_4b68" => b52_4b68(h),
        "b52_4b92" => b52_4b92(h),
        "b52_4ba1" => b52_4ba1(h),
        "b52_4bab" => b52_4bab(h),
        "b52_4bb6" => b52_4bb6(h),
        "b52_4bd0" => b52_4bd0(h),
        "b52_4c31" => b52_4c31(h),
        "b52_4c3b" => b52_4c3b(h),
        "b52_4c72" => b52_4c72(h),
        "b52_4c81" => b52_4c81(h),
        "b52_4ca5" => b52_4ca5(h),
        "b52_4cdc" => b52_4cdc(h),
        "b52_4d0a" => b52_4d0a(h),
        "b52_4d38" => b52_4d38(h),
        "b52_4d92" => b52_4d92(h),
        "b52_4de9" => b52_4de9(h),
        "b52_4e0a" => b52_4e0a(h),
        "b52_4e0e" => b52_4e0e(h),
        "b52_4e15" => b52_4e15(h),
        "b52_4e1f" => b52_4e1f(h),
        "b52_4e29" => b52_4e29(h),
        "b52_4e33" => b52_4e33(h),
        "b52_4e3a" => b52_4e3a(h),
        "b52_4e6d" => b52_4e6d(h),
        "b52_4e8a" => b52_4e8a(h),
        "b52_4ea4" => b52_4ea4(h),
        "b52_4ebe" => b52_4ebe(h),
        "b52_4ed8" => b52_4ed8(h),
        "b52_4ee3" => b52_4ee3(h),
        "b52_4ee7" => b52_4ee7(h),
        "b52_4ef9" => b52_4ef9(h),
        "b52_4f2c" => b52_4f2c(h),
        "b52_4f35" => b52_4f35(h),
        "b52_4f54" => b52_4f54(h),
        "b52_4f7f" => b52_4f7f(h),
        "b52_4fa1" => b52_4fa1(h),
        "b52_4fcc" => b52_4fcc(h),
        "b52_4ffc" => b52_4ffc(h),
        "b52_501f" => b52_501f(h),
        "b52_50e2" => b52_50e2(h),
        "b52_50e9" => b52_50e9(h),
        "b52_5143" => b52_5143(h),
        "b52_519a" => b52_519a(h),
        "b52_519e" => b52_519e(h),
        "b52_51dd" => b52_51dd(h),
        "b52_5213" => b52_5213(h),
        "b52_5257" => b52_5257(h),
        "b52_5270" => b52_5270(h),
        "b52_528d" => b52_528d(h),
        "b52_529f" => b52_529f(h),
        "b52_52b1" => b52_52b1(h),
        "b52_52c6" => b52_52c6(h),
        "b52_52d8" => b52_52d8(h),
        "b52_5325" => b52_5325(h),
        "b52_536c" => b52_536c(h),
        "b52_5377" => b52_5377(h),
        "b52_5382" => b52_5382(h),
        "b52_5422" => b52_5422(h),
        "b52_545d" => b52_545d(h),
        "b52_5469" => b52_5469(h),
        "b52_5475" => b52_5475(h),
        "b52_5481" => b52_5481(h),
        "b52_548d" => b52_548d(h),
        "b52_5493" => b52_5493(h),
        "b52_54a1" => b52_54a1(h),
        "b52_54af" => b52_54af(h),
        "b52_54bd" => b52_54bd(h),
        "b52_54d2" => b52_54d2(h),
        "b52_54e7" => b52_54e7(h),
        "b52_54ea" => b52_54ea(h),
        "b52_54f8" => b52_54f8(h),
        "b52_5506" => b52_5506(h),
        "b52_5539" => b52_5539(h),
        "b52_5559" => b52_5559(h),
        "b52_5589" => b52_5589(h),
        "b52_55c0" => b52_55c0(h),
        "b52_560b" => b52_560b(h),
        "b52_561b" => b52_561b(h),
        "b52_562c" => b52_562c(h),
        "b52_5671" => b52_5671(h),
        "b52_5672" => b52_5672(h),
        "b52_577a" => b52_577a(h),
        "b52_584d" => b52_584d(h),
        "b52_5872" => b52_5872(h),
        "b52_5897" => b52_5897(h),
        "b52_58bc" => b52_58bc(h),
        "b52_58de" => b52_58de(h),
        "b52_5903" => b52_5903(h),
        "b52_5940" => b52_5940(h),
        "b52_59b8" => b52_59b8(h),
        "b52_5a03" => b52_5a03(h),
        "b52_5a1b" => b52_5a1b(h),
        "b52_5a33" => b52_5a33(h),
        "b52_5a6a" => b52_5a6a(h),
        "b52_5a82" => b52_5a82(h),
        "b52_5a9a" => b52_5a9a(h),
        "b52_5ab2" => b52_5ab2(h),
        "b52_5ad4" => b52_5ad4(h),
        "b52_5af6" => b52_5af6(h),
        "b52_5b26" => b52_5b26(h),
        "b52_5b98" => b52_5b98(h),
        "b52_5b9e" => b52_5b9e(h),
        "b52_5baa" => b52_5baa(h),
        "b52_5bb9" => b52_5bb9(h),
        "b52_5bc4" => b52_5bc4(h),
        "b52_5bd1" => b52_5bd1(h),
        "b52_5be3" => b52_5be3(h),
        "b52_5bff" => b52_5bff(h),
        "b52_5c0d" => b52_5c0d(h),
        "b52_5c1b" => b52_5c1b(h),
        "b52_5c27" => b52_5c27(h),
        "b52_5c2a" => b52_5c2a(h),
        "b52_5c35" => b52_5c35(h),
        "b52_5c43" => b52_5c43(h),
        "b52_5c51" => b52_5c51(h),
        "b52_5c8f" => b52_5c8f(h),
        "b52_5cbc" => b52_5cbc(h),
        "b52_5cda" => b52_5cda(h),
        "b52_5d05" => b52_5d05(h),
        "b52_5d25" => b52_5d25(h),
        "b52_5d48" => b52_5d48(h),
        "b52_5d7a" => b52_5d7a(h),
        "b52_5dcc" => b52_5dcc(h),
        "b52_5dfc" => b52_5dfc(h),
        "b52_5e3e" => b52_5e3e(h),
        "b52_5e94" => b52_5e94(h),
        "b52_5eb4" => b52_5eb4(h),
        "b52_5f08" => b52_5f08(h),
        "b52_5f5e" => b52_5f5e(h),
        "b52_6077" => b52_6077(h),
        "b52_607d" => b52_607d(h),
        "b52_60d7" => b52_60d7(h),
        "b52_61ec" => b52_61ec(h),
        "b52_6214" => b52_6214(h),
        "b52_6232" => b52_6232(h),
        "b52_6298" => b52_6298(h),
        "b52_62a9" => b52_62a9(h),
        "b52_62ba" => b52_62ba(h),
        "b52_62cb" => b52_62cb(h),
        "b52_62dc" => b52_62dc(h),
        "b52_6304" => b52_6304(h),
        "b52_6311" => b52_6311(h),
        "b52_631f" => b52_631f(h),
        "b52_632d" => b52_632d(h),
        "b52_633b" => b52_633b(h),
        "b52_6349" => b52_6349(h),
        "b52_6357" => b52_6357(h),
        "b52_6365" => b52_6365(h),
        "b52_6373" => b52_6373(h),
        "b52_6381" => b52_6381(h),
        "b52_63dc" => b52_63dc(h),
        "b52_641a" => b52_641a(h),
        "b52_6491" => b52_6491(h),
        "b52_6506" => b52_6506(h),
        "b52_6514" => b52_6514(h),
        "b52_6522" => b52_6522(h),
        "b52_6530" => b52_6530(h),
        "b52_653e" => b52_653e(h),
        "b52_65b5" => b52_65b5(h),
        "b52_65c9" => b52_65c9(h),
        "b52_65d5" => b52_65d5(h),
        "b52_65e3" => b52_65e3(h),
        "b52_65ff" => b52_65ff(h),
        "b52_6612" => b52_6612(h),
        "b52_6648" => b52_6648(h),
        "b52_6684" => b52_6684(h),
        "b52_6692" => b52_6692(h),
        "b52_669e" => b52_669e(h),
        "b52_66ac" => b52_66ac(h),
        "b52_66ba" => b52_66ba(h),
        "b52_66d6" => b52_66d6(h),
        "b52_6706" => b52_6706(h),
        "b52_6710" => b52_6710(h),
        "b52_6733" => b52_6733(h),
        "b52_6749" => b52_6749(h),
        "b52_6756" => b52_6756(h),
        "b52_676c" => b52_676c(h),
        "b52_6782" => b52_6782(h),
        "b52_679c" => b52_679c(h),
        "b52_67bb" => b52_67bb(h),
        "b52_67c0" => b52_67c0(h),
        "b52_67c5" => b52_67c5(h),
        "b52_67ca" => b52_67ca(h),
        "b52_67cf" => b52_67cf(h),
        "b52_67d4" => b52_67d4(h),
        "b52_67d9" => b52_67d9(h),
        "b52_67ec" => b52_67ec(h),
        "b52_6802" => b52_6802(h),
        "b52_680f" => b52_680f(h),
        "b52_6825" => b52_6825(h),
        "b52_683c" => b52_683c(h),
        "b52_684f" => b52_684f(h),
        "b52_6862" => b52_6862(h),
        "b52_6879" => b52_6879(h),
        "b52_6965" => b52_6965(h),
        "b52_6979" => b52_6979(h),
        "b52_6980" => b52_6980(h),
        "b52_698b" => b52_698b(h),
        "b52_69a8" => b52_69a8(h),
        "b52_69b7" => b52_69b7(h),
        "b52_69c6" => b52_69c6(h),
        "b52_69d2" => b52_69d2(h),
        "b52_69e1" => b52_69e1(h),
        "b52_69e8" => b52_69e8(h),
        "b52_69ef" => b52_69ef(h),
        "b52_6a01" => b52_6a01(h),
        "b52_6a13" => b52_6a13(h),
        "b52_6a49" => b52_6a49(h),
        "b52_6a75" => b52_6a75(h),
        "b52_6ab1" => b52_6ab1(h),
        "b52_6ab8" => b52_6ab8(h),
        "b52_6ac0" => b52_6ac0(h),
        "b52_6acf" => b52_6acf(h),
        "b52_6adc" => b52_6adc(h),
        "b52_6af5" => b52_6af5(h),
        "b52_6b0b" => b52_6b0b(h),
        "b52_6b21" => b52_6b21(h),
        "b52_6b2a" => b52_6b2a(h),
        "b52_6b2e" => b52_6b2e(h),
        "b52_6b32" => b52_6b32(h),
        "b52_6b37" => b52_6b37(h),
        "b52_6b3b" => b52_6b3b(h),
        "b52_6b3f" => b52_6b3f(h),
        "b52_6b43" => b52_6b43(h),
        "b52_6b48" => b52_6b48(h),
        "b52_6b4c" => b52_6b4c(h),
        "b52_6b99" => b52_6b99(h),
        "b52_6c23" => b52_6c23(h),
        "b52_6c4d" => b52_6c4d(h),
        "b52_6c98" => b52_6c98(h),
        "b52_6cb2" => b52_6cb2(h),
        "b52_6d56" => b52_6d56(h),
        "b52_6e2b" => b52_6e2b(h),
        "b52_6e74" => b52_6e74(h),
        "b52_6ecf" => b52_6ecf(h),
        "b52_6ffa" => b52_6ffa(h),
        "b52_7085" => b52_7085(h),
        "b52_710e" => b52_710e(h),
        "b52_7139" => b52_7139(h),
        "b52_7227" => b52_7227(h),
        "b52_7242" => b52_7242(h),
        "b52_7416" => b52_7416(h),
        "b52_7474" => b52_7474(h),
        "b52_74ed" => b52_74ed(h),
        "b52_74f1" => b52_74f1(h),
        "b52_74fb" => b52_74fb(h),
        "b52_7590" => b52_7590(h),
        "b52_7599" => b52_7599(h),
        "b52_75a3" => b52_75a3(h),
        "b52_75a8" => b52_75a8(h),
        "b52_75b4" => b52_75b4(h),
        "b52_75b5" => b52_75b5(h),
        "b52_76c8" => b52_76c8(h),
        "b52_7782" => b52_7782(h),
        "b52_77a8" => b52_77a8(h),
        "b52_77c8" => b52_77c8(h),
        "b52_77e2" => b52_77e2(h),
        "b52_7840" => b52_7840(h),
        "b52_7868" => b52_7868(h),
        "b52_7875" => b52_7875(h),
        "b52_787e" => b52_787e(h),
        "b52_7892" => b52_7892(h),
        "b52_78a3" => b52_78a3(h),
        "b52_78f4" => b52_78f4(h),
        "b52_7920" => b52_7920(h),
        "b52_797c" => b52_797c(h),
        "b52_798e" => b52_798e(h),
        "b52_7997" => b52_7997(h),
        "b52_79a4" => b52_79a4(h),
        "b52_79b5" => b52_79b5(h),
        "b52_7a18" => b52_7a18(h),
        "b52_7a49" => b52_7a49(h),
        "b52_7a5f" => b52_7a5f(h),
        "b52_7a69" => b52_7a69(h),
        "b52_7a80" => b52_7a80(h),
        "b52_7ab5" => b52_7ab5(h),
        "b52_7b1a" => b52_7b1a(h),
        "b52_7bec" => b52_7bec(h),
        "b52_7c92" => b52_7c92(h),
        "b52_7c98" => b52_7c98(h),
        "b52_7d77" => b52_7d77(h),
        "b52_7d7c" => b52_7d7c(h),
        "b52_7dcd" => b52_7dcd(h),
        "b52_7dd7" => b52_7dd7(h),
        "b52_7e74" => b52_7e74(h),
        "b52_7e85" => b52_7e85(h),
        "b52_7ea7" => b52_7ea7(h),
        "b52_7eb5" => b52_7eb5(h),
        "b52_7ed9" => b52_7ed9(h),
        "b52_7ede" => b52_7ede(h),
        "b52_7ee3" => b52_7ee3(h),
        "b52_7ee8" => b52_7ee8(h),
        "b52_7ef1" => b52_7ef1(h),
        "b52_7fb2" => b52_7fb2(h),
        "b52_7fcb" => b52_7fcb(h),
        "b52_7fd8" => b52_7fd8(h),
        _ => return false,
    }
    true
}
