//! Bank $00 home routines ported onto the `Home` register model.
//!
//! Every function cites the ROM address it ports; `tests/test_rom_home_routines.py`
//! runs the ROM bytes and these functions on the same seeded state and compares
//! registers, flags, RAM and the ordered ROM-write / outside-call log.

use crate::home_cpu::Home;

/// `$00:$1DBE` (falling into `$00:$1DC5`): HL = A * C, the 8x8 shift-and-add
/// multiply. `$1DBE` clears B and HL, then the nibble step at `$1DC5` runs
/// twice — each pass consumes four bits of A from the bottom, adding BC to HL
/// for each set bit and shifting BC left.
pub fn mul_a_c(h: &mut Home) {
    h.b = 0;
    h.h = 0;
    h.l = 0;
    mul_nibbles(h);
    mul_nibbles(h);
}

/// `$00:$1DC5`: one four-bit pass of the multiply (see `mul_a_c`).
pub fn mul_nibbles(h: &mut Home) {
    for _ in 0..4 {
        h.rrca();
        if !h.carry {
            // jr nc: flags stay from rrca
        } else {
            let bc = h.bc();
            h.add_hl(bc);
        }
        h.c = h.sla(h.c);
        h.b = h.rl(h.b);
    }
}

/// `$00:$2208`: maps a battle-slot byte in A to the value stored at
/// `$CA8E + (A & $7F)` — unless the field-mode flag `$C86C` is set and the
/// mode `$C88A` is 2, in which case A comes back unchanged. Returns HL at the
/// table entry in the mapped case.
pub fn slot_lookup(h: &mut Home) {
    let b = h.a;
    let c = h.c;
    let b_saved = h.b;
    h.b = b;
    h.a = h.rd(0xC86C);
    h.test_a();
    if !h.zero {
        h.a = h.rd(0xC88A);
        h.cp(2);
        if h.zero {
            h.a = h.b;
            h.b = b_saved;
            h.c = c;
            return;
        }
    }
    h.a = h.b;
    h.b = b_saved;
    h.c = c;
    h.set_hl(0xCA8E);
    h.and(0x7F);
    h.add(h.l);
    h.l = h.a;
    h.a = 0;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
}

/// The caller's register frame, saved with `push af/bc/de/hl` and restored
/// verbatim — flags included — by the matching pops.
#[derive(Clone, Copy)]
struct Frame {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
    zero: bool,
    carry: bool,
}

impl Frame {
    fn save(h: &Home) -> Frame {
        Frame {
            a: h.a,
            b: h.b,
            c: h.c,
            d: h.d,
            e: h.e,
            h: h.h,
            l: h.l,
            zero: h.zero,
            carry: h.carry,
        }
    }
}

/// `$00:$2229`: HL += `$95` * slot, where the slot is `slot_lookup` of A.
/// The record stride `$95` is one battle-monster record; every other
/// register and the flags come back as they went in.
pub fn monster_record(h: &mut Home) {
    let f = Frame::save(h);
    slot_lookup(h);
    h.c = 0x95;
    mul_a_c(h);
    h.set_bc(u16::from(f.h) << 8 | u16::from(f.l));
    let bc = h.bc();
    h.add_hl(bc);
    h.a = f.a;
    h.b = f.b;
    h.c = f.c;
    h.d = f.d;
    h.e = f.e;
    h.zero = f.zero;
    h.carry = f.carry;
}

/// `$00:$223B`: HL += `$95` * (A & `$7F`) — the record offset for a slot byte
/// that is already resolved. B, C, D, E come back unchanged.
pub fn record_ptr(h: &mut Home) {
    let (b, c, d, e) = (h.b, h.c, h.d, h.e);
    let hl = h.hl();
    h.c = 0x95;
    h.and(0x7F);
    mul_a_c(h);
    h.set_bc(hl);
    let bc = h.bc();
    h.add_hl(bc);
    h.b = b;
    h.c = c;
    h.d = d;
    h.e = e;
}

/// `$00:$224A`: A = the byte at HL + `$95` * slot (HL is the field offset).
pub fn record_byte(h: &mut Home) {
    monster_record(h);
    h.a = h.rd(h.hl());
}

/// `$00:$224F`: BC = the word at HL + `$95` * slot; HL ends on its high byte.
pub fn record_word(h: &mut Home) {
    monster_record(h);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.c = h.a;
}

/// `$00:$225D`: stores BC as the word at HL + `$95` * slot; HL ends on the
/// high byte and BC is unchanged.
pub fn record_store_word(h: &mut Home) {
    let bc = h.bc();
    monster_record(h);
    h.set_bc(bc);
    h.a = h.c;
    let hl = h.hl();
    h.wr(hl, h.a);
    h.wr(hl.wrapping_add(1), h.b);
    h.set_hl(hl.wrapping_add(1));
}

/// `$00:$2266`: HL += `$95` * (`$CAC0` & `$7F`) with the slot taken from the
/// active-monster byte `$CAC0` (the value at `$CA8E` + that index is the
/// record number). Every other register and the flags are preserved.
pub fn active_record(h: &mut Home) {
    let f = Frame::save(h);
    let index = h.rd(0xCAC0) & 0x7F;
    h.a = h.rd(0xCA8E + u16::from(index));
    h.c = 0x95;
    mul_a_c(h);
    h.set_bc(u16::from(f.h) << 8 | u16::from(f.l));
    let bc = h.bc();
    h.add_hl(bc);
    h.a = f.a;
    h.b = f.b;
    h.c = f.c;
    h.d = f.d;
    h.e = f.e;
    h.zero = f.zero;
    h.carry = f.carry;
}

/// `$00:$2284`: A = the byte at HL + the active record.
pub fn active_byte(h: &mut Home) {
    active_record(h);
    h.a = h.rd(h.hl());
}

/// `$00:$2289`: BC = the word at HL + the active record; HL on the high byte.
pub fn active_word(h: &mut Home) {
    active_record(h);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.b = h.rd(h.hl());
    h.c = h.a;
}

/// `$00:$2442` and `$00:$2462`: resolve A through `slot_lookup` and keep HL.
pub fn resolve_keep_hl(h: &mut Home) {
    let hl = h.hl();
    slot_lookup(h);
    h.set_hl(hl);
}

/// `$00:$2482`: the word at [HL] plus DE, held to the cap BC; stores the
/// result back and leaves HL on the high byte. A carry out of the 16-bit add
/// takes the wrapped sum rather than the cap.
pub fn add16_cap(h: &mut Home) {
    let ptr = h.hl();
    h.a = h.rd(ptr);
    h.h = h.rd(ptr.wrapping_add(1));
    h.l = h.a;
    let de = h.de();
    h.add_hl(de);
    let mut take_sum = h.carry;
    if !take_sum {
        h.a = h.l;
        h.sub(h.c);
        h.a = h.h;
        h.sbc(h.b);
        take_sum = h.carry;
    }
    if take_sum {
        h.c = h.l;
        h.b = h.h;
    }
    h.set_hl(ptr);
    h.a = h.c;
    h.wr(ptr, h.a);
    h.wr(ptr.wrapping_add(1), h.b);
    h.set_hl(ptr.wrapping_add(1));
}

/// `$00:$2496`: the word at [HL] minus DE, floored at the BC value: a result
/// that borrows, or falls below BC, becomes BC. Stores the word back; HL
/// ends on the high byte.
pub fn sub16_floor(h: &mut Home) {
    let ptr = h.hl();
    h.a = h.rd(ptr);
    h.h = h.rd(ptr.wrapping_add(1));
    h.l = h.a;
    h.sub(h.e);
    h.l = h.a;
    h.a = h.h;
    h.sbc(h.d);
    h.h = h.a;
    let mut keep_bc = h.carry;
    if !keep_bc {
        h.a = h.l;
        h.sub(h.c);
        h.a = h.h;
        h.sbc(h.b);
        keep_bc = h.carry;
    }
    if !keep_bc {
        h.c = h.l;
        h.b = h.h;
    }
    h.set_hl(ptr);
    h.a = h.c;
    h.wr(ptr, h.a);
    h.wr(ptr.wrapping_add(1), h.b);
    h.set_hl(ptr.wrapping_add(1));
}

/// `$00:$24AF`: the byte at [HL] plus E, held to the cap C (a carry out also
/// takes C); stored back.
pub fn add8_cap(h: &mut Home) {
    h.a = h.rd(h.hl());
    h.add(h.e);
    if h.carry {
        h.a = h.c;
    } else {
        h.cp(h.c);
        if !h.carry {
            h.a = h.c;
        }
    }
    h.wr(h.hl(), h.a);
}

/// `$00:$24B9`: the byte at [HL] minus E; a borrow, or a result at or above
/// C, stores C instead.
pub fn sub8_cap(h: &mut Home) {
    h.a = h.rd(h.hl());
    h.sub(h.e);
    let mut take_c = h.carry;
    if !take_c {
        h.cp(h.c);
        take_c = h.carry;
    }
    if take_c {
        h.a = h.c;
    }
    h.wr(h.hl(), h.a);
}

fn store24(h: &mut Home, ptr: u16) {
    h.set_hl(ptr);
    h.a = h.e;
    h.wr(ptr, h.a);
    h.a = h.d;
    h.wr(ptr.wrapping_add(1), h.a);
    h.wr(ptr.wrapping_add(2), h.c);
    h.set_hl(ptr.wrapping_add(2));
}

fn add24_capped(h: &mut Home, lim: [u8; 3]) {
    let ptr = h.hl();
    h.a = h.rd(ptr);
    h.add(h.e);
    h.e = h.a;
    h.a = h.rd(ptr.wrapping_add(1));
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(ptr.wrapping_add(2));
    h.adc(h.c);
    h.c = h.a;
    h.a = h.e;
    h.sub(lim[0]);
    h.a = h.d;
    h.sbc(lim[1]);
    h.a = h.c;
    h.sbc(lim[2]);
    if !h.carry {
        h.e = lim[0];
        h.d = lim[1];
        h.c = lim[2];
    }
    store24(h, ptr);
}

/// `$00:$24C3`: the 24-bit counter at [HL] plus CDE, capped at 99,999
/// (`$01869F`). HL ends on the top byte.
pub fn add24_cap_99999(h: &mut Home) {
    add24_capped(h, [0x9F, 0x86, 0x01]);
}

/// `$00:$24E4`: the same counter capped at 999,999 (`$0F423F`).
pub fn add24_cap_999999(h: &mut Home) {
    add24_capped(h, [0x3F, 0x42, 0x0F]);
}

/// `$00:$2500`: the 24-bit counter at [HL] minus CDE, floored at zero.
pub fn sub24_floor(h: &mut Home) {
    let ptr = h.hl();
    h.a = h.rd(ptr);
    h.sub(h.e);
    h.e = h.a;
    h.a = h.rd(ptr.wrapping_add(1));
    h.sbc(h.d);
    h.d = h.a;
    h.a = h.rd(ptr.wrapping_add(2));
    h.sbc(h.c);
    h.c = h.a;
    if h.carry {
        h.e = 0;
        h.d = 0;
        h.c = 0;
    }
    store24(h, ptr);
}

/// `$00:$2448`, `$00:$2455`, `$00:$2468`, `$00:$2475`: the record-relative
/// stat adjusters. DE is the field offset, HL the amount and BC the cap or
/// floor; the field's address is DE + `$95` * slot, and `op` then applies the
/// amount there.
fn via_record(h: &mut Home, op: fn(&mut Home)) {
    let bc = h.bc();
    let amount = h.hl();
    h.set_hl(h.de());
    record_ptr(h);
    h.set_de(amount);
    h.set_bc(bc);
    op(h);
}

pub fn stat_add16(h: &mut Home) {
    via_record(h, add16_cap);
}
pub fn stat_add8(h: &mut Home) {
    via_record(h, add8_cap);
}
pub fn stat_sub16(h: &mut Home) {
    via_record(h, sub16_floor);
}
pub fn stat_sub8(h: &mut Home) {
    via_record(h, sub8_cap);
}

/// The sixteen-bit stat entry points: `$00:$2304`/`$00:$2307`,
/// `$00:$2311`/`$00:$2314`, `$00:$231E`/`$00:$2321`, `$00:$232B`/`$00:$232E`,
/// `$00:$2338`/`$00:$233B`, `$00:$2345`/`$00:$2348`, `$00:$2352`/`$00:$2355`,
/// `$00:$235F`/`$00:$2362`, `$00:$23E6`/`$00:$23E9`, `$00:$23F3`/`$00:$23F6`,
/// `$00:$2400`/`$00:$2403` and `$00:$240D`/`$00:$2410`. Each row is
/// (call-site address, body address, field offset, amount, adds). The call
/// site is `call $2442` (add) or `call $2462` (subtract) falling into the
/// body, which loads DE = field offset and BC = the cap `amount`.
pub const STAT16_ROWS: [(u16, u16, u16, u16, bool); 12] = [
    (0x2304, 0x2307, 0xCB19, 0x03E7, true),
    (0x2311, 0x2314, 0xCB19, 0x0001, false),
    (0x231E, 0x2321, 0xCB1B, 0x03E7, true),
    (0x232B, 0x232E, 0xCB1B, 0x0001, false),
    (0x2338, 0x233B, 0xCB1D, 0x01FF, true),
    (0x2345, 0x2348, 0xCB1D, 0x0001, false),
    (0x2352, 0x2355, 0xCB1F, 0x00FF, true),
    (0x235F, 0x2362, 0xCB1F, 0x0001, false),
    (0x23E6, 0x23E9, 0xCB13, 0x03E7, true),
    (0x23F3, 0x23F6, 0xCB13, 0x0001, false),
    (0x2400, 0x2403, 0xCB17, 0x03E7, true),
    (0x240D, 0x2410, 0xCB17, 0x0001, false),
];

/// Runs one `STAT16_ROWS` row; `with_call` also runs the leading
/// `call $2442/$2462` that the call-site address includes.
pub fn stat16_row(h: &mut Home, row: usize, with_call: bool) {
    let (_, _, field, bound, add) = STAT16_ROWS[row];
    if with_call {
        resolve_keep_hl(h);
    }
    h.set_de(field);
    h.set_bc(bound);
    if add {
        stat_add16(h);
    } else {
        stat_sub16(h);
    }
}

/// The eight-bit stat entry points `$00:$2392`, `$00:$239E`, `$00:$23AA` and
/// `$00:$23CE`: (address,
/// field, cap byte, adds). Each starts with `call $2442/$2462`, then calls
/// `$2455` (add, cap `$FF`) or `$2475` (subtract, floor `$00`).
pub const STAT8_ROWS: [(u16, u16, u8, bool); 4] = [
    (0x2392, 0xCB25, 0x00, false),
    (0x239E, 0xCB28, 0xFF, true),
    (0x23AA, 0xCB28, 0x00, false),
    (0x23CE, 0xCB26, 0xFF, true),
];

pub fn stat8_row(h: &mut Home, row: usize) {
    let (_, field, cap, add) = STAT8_ROWS[row];
    resolve_keep_hl(h);
    h.set_de(field);
    h.c = cap;
    if add {
        stat_add8(h);
    } else {
        stat_sub8(h);
    }
}

/// `$00:$241A`: counter at `$CA4B` plus the amount in HL (moved to CDE: C =
/// E, D = H, E = L), capped at 99,999.
pub fn counter_add_99999(h: &mut Home) {
    h.c = h.e;
    h.d = h.h;
    h.e = h.l;
    h.set_hl(0xCA4B);
    add24_cap_99999(h);
}

/// `$00:$2424`: the same operand shuffle, subtracting from the counter at
/// `$CA4B` with a zero floor.
pub fn counter_sub_ca4b(h: &mut Home) {
    h.c = h.e;
    h.d = h.h;
    h.e = h.l;
    h.set_hl(0xCA4B);
    sub24_floor(h);
}

/// `$00:$242E`: adds to the counter at `$CA4E`, capped at 999,999.
pub fn counter_add_999999(h: &mut Home) {
    h.c = h.e;
    h.d = h.h;
    h.e = h.l;
    h.set_hl(0xCA4E);
    add24_cap_999999(h);
}

/// `$00:$2438`: subtracts from the counter at `$CA4E`, floored at zero.
pub fn counter_sub_ca4e(h: &mut Home) {
    h.c = h.e;
    h.d = h.h;
    h.e = h.l;
    h.set_hl(0xCA4E);
    sub24_floor(h);
}

/// `$00:$22BE`: C (a stat, amount 0) from the record of A: HL = the field
/// pointer, BC = 0, then `sub16_floor` on DE = the saved HL.
pub fn record_stat_floor(h: &mut Home) {
    let hl = h.hl();
    resolve_keep_hl(h);
    let saved = h.hl();
    h.set_hl(0xCB11);
    record_ptr(h);
    h.set_de(saved);
    h.set_bc(0);
    sub16_floor(h);
    let _ = hl;
}

/// `$00:$2652`: the "text control" test on `$C968`/`$C969`: Z with A = 0 when
/// the high byte is zero and the low byte is `$5D`, `$5E` or below `$30`;
/// otherwise NZ with A = 1.
pub fn text_not_plain(h: &mut Home) {
    h.a = h.rd(0xC969);
    h.test_a();
    if h.zero {
        h.a = h.rd(0xC968);
        h.cp(0x5D);
        let mut plain = h.zero;
        if !plain {
            h.cp(0x5E);
            plain = h.zero;
        }
        if !plain {
            h.a = h.rd(0xC968);
            h.cp(0x30);
            plain = h.carry;
        }
        if plain {
            h.a = 0;
            h.xor(0);
            return;
        }
    }
    h.a = 1;
    h.test_a();
}

/// The bit masks `$00:$26D5`: bit 7 first.
pub const BIT_MASKS: [u8; 8] = [0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01];

/// `$00:$2683`: A's bit number selects a flag in the bitmap at HL — HL moves
/// by A / 8 and A returns the mask `BIT_MASKS[A & 7]`.
pub fn bit_locate_a(h: &mut Home) {
    let f = Frame::save(h);
    for _ in 0..3 {
        h.a = h.srl(h.a);
    }
    h.add(h.l);
    h.l = h.a;
    h.a = 0;
    h.adc(h.h);
    h.h = h.a;
    h.a = f.a;
    h.zero = f.zero;
    h.carry = f.carry;
    let hl = h.hl();
    h.and(7);
    h.set_hl(0x26D5);
    h.add(h.l);
    h.l = h.a;
    h.a = 0;
    h.adc(h.h);
    h.h = h.a;
    h.a = BIT_MASKS[usize::from(h.l.wrapping_sub(0xD5) & 7)];
    h.set_hl(hl);
}

/// `$00:$26B3`: the same locate for a bit number in BC over the bitmap at
/// `$D99B` — HL = `$D99B` + BC / 8, A = the mask of C & 7.
pub fn bit_locate_bc(h: &mut Home) {
    let bc = h.bc();
    h.b = h.srl(h.b);
    h.c = h.rr(h.c);
    h.b = h.srl(h.b);
    h.c = h.rr(h.c);
    h.b = h.srl(h.b);
    h.c = h.rr(h.c);
    h.set_hl(0xD99B);
    let shifted = h.bc();
    h.add_hl(shifted);
    h.set_bc(bc);
    let hl = h.hl();
    h.a = h.c;
    h.and(7);
    h.set_hl(0x26D5);
    h.add(h.l);
    h.l = h.a;
    h.a = 0;
    h.adc(h.h);
    h.h = h.a;
    h.a = BIT_MASKS[usize::from(h.l.wrapping_sub(0xD5) & 7)];
    h.set_hl(hl);
}

/// `$00:$2670`: sets the bit (A) of the bitmap at HL.
pub fn bit_set_a(h: &mut Home) {
    bit_locate_a(h);
    h.or(h.rd(h.hl()));
    h.wr(h.hl(), h.a);
}

/// `$00:$267E`: tests the bit (A) of the bitmap at HL: A = mask & byte.
pub fn bit_test_a(h: &mut Home) {
    bit_locate_a(h);
    h.and(h.rd(h.hl()));
}

/// `$00:$26A6`: clears the bit (BC) of the bitmap at `$D99B`.
pub fn bit_clear_bc(h: &mut Home) {
    bit_locate_bc(h);
    h.xor(0xFF);
    h.and(h.rd(h.hl()));
    h.wr(h.hl(), h.a);
}

/// `$00:$26AE`: tests the bit (BC) of the bitmap at `$D99B`.
pub fn bit_test_bc(h: &mut Home) {
    bit_locate_bc(h);
    h.and(h.rd(h.hl()));
}

/// `ld [$2100],a; swap a; rra; and $03; ld [$4100],a`: selects ROM bank A and
/// mirrors its upper bits into the RAM-bank register, as the ROM's bank-switch
/// sequences at `$00:$0026`, `$00:$0880` and `$00:$08C1` do.
fn select_bank(h: &mut Home) {
    h.wr(0x2100, h.a);
    h.a = h.swap(h.a);
    h.rra();
    h.and(3);
    h.wr(0x4100, h.a);
}

/// Waits for the STAT mode bit that blocks VRAM access; the model assumes the
/// bit is already clear when the wait ends.
fn wait_stat_vram(h: &mut Home) {
    h.a = h.rd(0xFF41);
    h.bit(h.a, 1);
}

/// `$00:$0CEE`: advances L one column inside its 32-byte background row —
/// the low five bits increment and wrap, the row bits are kept. A and the
/// flags are preserved.
pub fn next_column(h: &mut Home) {
    let (a, zero, carry) = (h.a, h.zero, h.carry);
    h.l = (h.l & 0xE0) | (h.l.wrapping_add(1) & 0x1F);
    h.a = a;
    h.zero = zero;
    h.carry = carry;
}

/// `$00:$0CE7`: `next_column` B times (256 when B is zero).
pub fn next_columns(h: &mut Home) {
    loop {
        next_column(h);
        h.b = h.dec8(h.b);
        if h.zero {
            break;
        }
    }
}

/// `$00:$0D34`: stores `$E0` through the `$1AAD` write helper and advances
/// one column, B times.
pub fn blank_columns(h: &mut Home) {
    loop {
        h.a = 0xE0;
        h.call_out(0x1AAD);
        next_column(h);
        h.b = h.dec8(h.b);
        if h.zero {
            break;
        }
    }
}

/// `$00:$0D11`: HL += the background map offset of the scroll position
/// (`$FFBB` row, `$FFB7` column, both in pixels) and folds it into the
/// `$9800` map: H = `$98` | (H & 3). Leaves BC holding the offset.
pub fn bg_map_address(h: &mut Home) {
    let hl = h.hl();
    h.a = h.rd(0xFFBB);
    h.and(0xF8);
    h.l = h.a;
    h.h = 0;
    h.add_hl(h.hl());
    h.add_hl(h.hl());
    h.a = h.rd(0xFFB7);
    h.and(0xF8);
    h.rrca();
    h.rrca();
    h.rrca();
    h.add(h.l);
    h.c = h.a;
    h.b = h.h;
    h.set_hl(hl);
    h.a = h.c;
    h.add(h.l);
    h.l = h.a;
    h.a = h.b;
    h.adc(h.h);
    h.and(3);
    h.h = h.a;
    h.and(3);
    h.or(0x98);
    h.h = h.a;
}

/// `$00:$0D78`: B = the byte at [HL] read from ROM bank `$C824`, restoring
/// the current bank afterwards; A = B.
pub fn read_banked_byte(h: &mut Home) {
    h.a = h.rd(0x4000);
    let saved = h.a;
    h.a = h.rd(0xC824);
    h.wr(0x2100, h.a);
    h.a = h.rd(h.hl());
    h.b = h.a;
    h.a = saved;
    h.wr(0x2100, h.a);
    h.a = h.b;
}

/// `$00:$0ABF` (and its byte-identical twin `$00:$20BE`): A = BC / DE and BC = BC mod DE by repeated subtraction; HL is
/// preserved. A zero divisor never ends in the ROM; the model stops after the
/// 16-bit wrap.
pub fn divide_bc_de(h: &mut Home) {
    let hl = h.hl();
    h.h = 0xFF;
    loop {
        h.h = h.inc8(h.h);
        h.a = h.c;
        h.sub(h.e);
        h.c = h.a;
        h.a = h.b;
        h.sbc(h.d);
        h.b = h.a;
        if h.carry || h.h == 0xFF && h.de() == 0 {
            break;
        }
    }
    h.a = h.c;
    h.add(h.e);
    h.c = h.a;
    h.a = h.b;
    h.adc(h.d);
    h.b = h.a;
    h.a = h.h;
    h.set_hl(hl);
}

/// `$00:$091A`: DE = `$4010` + L * 16 (the tile source of tile number L) and
/// HL = the VRAM write cursor word at `$C82B`.
pub fn tile_source(h: &mut Home) {
    h.set_de(0x4010);
    h.h = 0;
    for _ in 0..4 {
        h.add_hl(h.hl());
    }
    let de = h.de();
    h.add_hl(de);
    h.e = h.l;
    h.d = h.h;
    h.a = h.rd(0xC82B);
    h.l = h.a;
    h.a = h.rd(0xC82C);
    h.h = h.a;
}

fn store_cursor(h: &mut Home) {
    h.a = h.l;
    h.wr(0xC82B, h.a);
    h.a = h.h;
    h.wr(0xC82C, h.a);
}

/// `$00:$08A2`: copies eight two-byte tile rows from the tile source to the
/// VRAM cursor, waiting for VRAM access before each pair, and saves the
/// advanced cursor.
pub fn copy_tile_2bpp(h: &mut Home) {
    tile_source(h);
    h.c = 8;
    loop {
        wait_stat_vram(h);
        h.a = h.rd(h.de());
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.e = h.inc8(h.e);
        h.a = h.rd(h.de());
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.set_de(h.de().wrapping_add(1));
        h.c = h.dec8(h.c);
        if h.zero {
            break;
        }
    }
    store_cursor(h);
}

/// `$00:$08E3`: ORs a 16-byte tile onto VRAM at the cursor minus 16, waiting
/// for VRAM access per byte; the thirteenth byte also has bit 1 cleared.
pub fn or_tile(h: &mut Home) {
    tile_source(h);
    h.a = h.l;
    h.sub(0x10);
    h.l = h.a;
    h.a = h.h;
    h.sbc(0);
    h.h = h.a;
    h.b = 0x10;
    loop {
        h.a = h.b;
        h.cp(0x0D);
        wait_stat_vram(h);
        h.a = h.rd(h.de());
        h.or(h.rd(h.hl()));
        if h.b == 0x0D {
            h.and(0xFD);
        }
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.set_de(h.de().wrapping_add(1));
        h.b = h.dec8(h.b);
        if h.zero {
            break;
        }
    }
    store_cursor(h);
}

/// `$00:$0880`: L = A; selects bank `$4F`, runs `copy_tile_2bpp`, and
/// restores the previous bank.
pub fn copy_tile_bank4f(h: &mut Home) {
    h.l = h.a;
    h.a = h.rd(0x4000);
    let saved = h.a;
    h.a = 0x4F;
    select_bank(h);
    copy_tile_2bpp(h);
    h.a = saved;
    select_bank(h);
}

/// `$00:$08C1`: the same bank round trip around `or_tile`.
pub fn or_tile_bank4f(h: &mut Home) {
    h.l = h.a;
    h.a = h.rd(0x4000);
    let saved = h.a;
    h.a = 0x4F;
    select_bank(h);
    or_tile(h);
    h.a = saved;
    select_bank(h);
}

/// `$00:$0864`: if bit 5 of the flag byte `$C825` is set, clears it, moves
/// the cursor to `$0060`, blanks nine columns and stores `$EE` — the
/// one-shot text-box clear. Returns at once when the bit is clear.
pub fn clear_textbox_once(h: &mut Home) {
    h.a = h.rd(0xC825);
    h.bit(h.a, 5);
    if h.zero {
        return;
    }
    h.a &= !0x20;
    h.wr(0xC825, h.a);
    h.set_hl(0x0060);
    h.call_out(0x0CFD);
    h.b = 9;
    next_columns(h);
    h.a = 0xEE;
    h.call_out(0x1AAD);
}

/// `$00:$092F` and `$00:$093D`: resolves a two-level map table. DE is the
/// table base; the entry for `$C822` selects a second table whose entry for
/// `$C823` is returned in DE. The current bank byte goes to `$C824`.
pub fn map_table_lookup(h: &mut Home) {
    let (a, zero, carry) = (h.a, h.zero, h.carry);
    let bank = h.rd(0x4000);
    h.a = bank;
    h.wr(0xC824, bank);
    h.l = h.rd(0xC822);
    h.h = 0;
    h.add_hl(h.hl());
    let de = h.de();
    h.add_hl(de);
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.l = h.rd(0xC823);
    h.h = 0;
    h.add_hl(h.hl());
    let de = h.de();
    h.add_hl(de);
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.wr(0x2100, bank);
    let _ = (a, zero, carry);
    h.a = bank;
    h.zero = zero;
    h.carry = carry;
}

/// `$00:$0954`: HL = the word at `$C82D` (the stream pointer) and the stored
/// pointer advances by one.
pub fn stream_pointer_next(h: &mut Home) {
    h.l = h.rd(0xC82D);
    h.h = h.rd(0xC82E);
    h.a = h.rd(0xC82D);
    h.add(1);
    h.wr(0xC82D, h.a);
    h.a = h.rd(0xC82E);
    h.adc(0);
    h.wr(0xC82E, h.a);
}

/// `$00:$096D`: stores HL into `$C822`/`$C823` (H first) and far-calls bank
/// `$41` entry 0 through `rst $10`.
pub fn far_set_map(h: &mut Home) {
    h.a = h.h;
    h.wr(0xC822, h.a);
    h.a = h.l;
    h.wr(0xC823, h.a);
    h.set_hl(0x4100);
    h.call_out(0x0010);
}

/// `$00:$098F`: stores HL then DE into `$C827`-`$C82A` and far-calls bank
/// `$56` entry 5 through `rst $10`.
pub fn far_store_window(h: &mut Home) {
    h.a = h.l;
    h.wr(0xC827, h.a);
    h.a = h.h;
    h.wr(0xC828, h.a);
    h.a = h.e;
    h.wr(0xC829, h.a);
    h.a = h.d;
    h.wr(0xC82A, h.a);
    h.set_hl(0x5605);
    h.call_out(0x0010);
}

/// `$00:$0AD4`: stores A at [HL], advances HL and writes the `$F0`
/// terminator at the new [HL]; A ends as `$F0`, the flags are untouched.
pub fn store_digit(h: &mut Home) {
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xF0;
    h.wr(h.hl(), h.a);
}

/// `$00:$09BD`: one decimal digit — D = A / E by repeated subtraction, A =
/// A mod E, and the digit D is stored at [HL] (HL advances).
pub fn decimal_digit(h: &mut Home) {
    h.d = 0xFF;
    loop {
        h.d = h.inc8(h.d);
        h.sub(h.e);
        if !h.carry {
            continue;
        }
        break;
    }
    h.add(h.e);
    h.wr(h.hl(), h.d);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$00:$09A4`: writes the decimal digits of the byte A at HL — hundreds
/// and tens only when needed — followed by the `$F0` terminator.
pub fn decimal_byte(h: &mut Home) {
    h.cp(0x64);
    if !h.carry {
        h.e = 0x64;
        decimal_digit(h);
        h.e = 0x0A;
        decimal_digit(h);
    } else {
        h.cp(0x0A);
        if !h.carry {
            h.e = 0x0A;
            decimal_digit(h);
        }
    }
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    h.a = 0xF0;
    h.wr(h.hl(), h.a);
}

/// `$00:$0A52` (twin `$00:$2036`): divides the 24-bit counter at `$FFD5` by the divisor
/// (`$FFDB` : D : E) by repeated subtraction. A = the quotient; the counter
/// keeps the remainder and HL is preserved.
pub fn div24_step(h: &mut Home) {
    let hl = h.hl();
    h.a = h.rd(0xFFDB);
    h.l = h.a;
    h.h = 0xFF;
    loop {
        h.h = h.inc8(h.h);
        h.a = h.rd(0xFFD5);
        h.sub(h.e);
        h.wr(0xFFD5, h.a);
        h.a = h.rd(0xFFD6);
        h.sbc(h.d);
        h.wr(0xFFD6, h.a);
        h.a = h.rd(0xFFD7);
        h.sbc(h.l);
        h.wr(0xFFD7, h.a);
        if h.carry {
            break;
        }
    }
    h.a = h.rd(0xFFD5);
    h.add(h.e);
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xFFD6);
    h.adc(h.d);
    h.wr(0xFFD6, h.a);
    h.a = h.rd(0xFFD7);
    h.adc(h.l);
    h.wr(0xFFD7, h.a);
    h.a = h.h;
    h.set_hl(hl);
}

/// `$00:$0A2E` (twin `$00:$2012`): `div24_step` on a scratch copy — the counter at `$FFD5` is
/// saved to `$C0A0` and restored, so A reports whether the divisor fits.
pub fn div24_probe(h: &mut Home) {
    for i in 0..3 {
        h.a = h.rd(0xFFD5 + i);
        h.wr(0xC0A0 + i, h.a);
    }
    div24_step(h);
    let (a, zero, carry) = (h.a, h.zero, h.carry);
    for i in 0..3 {
        h.a = h.rd(0xC0A0 + i);
        h.wr(0xFFD5 + i, h.a);
    }
    h.a = a;
    h.zero = zero;
    h.carry = carry;
}

/// `$00:$0A9F`: writes BC as four decimal digits with leading zeros —
/// thousands, hundreds, tens through `divide_bc_de`, then the ones in C.
pub fn decimal_bc_full(h: &mut Home) {
    for d in [0x03E8u16, 0x0064, 0x000A] {
        h.set_de(d);
        divide_bc_de(h);
        store_digit(h);
    }
    h.a = h.c;
    store_digit(h);
}

/// `$00:$0A7C`: writes BC in decimal without leading zeros — the first
/// divisor that fits starts the output (`$0AA8` / `$0AB1` / `$0ABA` entry
/// points of `decimal_bc_full`).
pub fn decimal_bc_trim(h: &mut Home) {
    let divisors = [0x03E8u16, 0x0064, 0x000A];
    for (i, d) in divisors.iter().enumerate() {
        h.set_de(*d);
        let bc = h.bc();
        divide_bc_de(h);
        h.set_bc(bc);
        h.test_a();
        if !h.zero {
            for d in &divisors[i..] {
                h.set_de(*d);
                divide_bc_de(h);
                store_digit(h);
            }
            h.a = h.c;
            store_digit(h);
            return;
        }
    }
    h.a = h.c;
    store_digit(h);
}

/// `$00:$09C7`: writes the 24-bit value at `$FFD5` in decimal at HL without
/// leading zeros: the first of 1,000,000 / 100,000 / 10,000 that fits starts
/// the output, then the low four digits come from BC.
pub fn decimal_24(h: &mut Home) {
    let steps: [(u8, u16); 3] = [(0x0F, 0x4240), (0x01, 0x86A0), (0x00, 0x2710)];
    let mut start = steps.len();
    for (i, (top, low)) in steps.iter().enumerate() {
        h.a = *top;
        h.wr(0xFFDB, h.a);
        h.set_de(*low);
        div24_probe(h);
        h.test_a();
        if !h.zero {
            start = i;
            break;
        }
    }
    if start == steps.len() {
        h.a = h.rd(0xFFD5);
        h.c = h.a;
        h.a = h.rd(0xFFD6);
        h.b = h.a;
        decimal_bc_trim(h);
        return;
    }
    for (top, low) in &steps[start..] {
        h.a = *top;
        h.wr(0xFFDB, h.a);
        h.set_de(*low);
        div24_step(h);
        store_digit(h);
    }
    h.a = h.rd(0xFFD5);
    h.c = h.a;
    h.a = h.rd(0xFFD6);
    h.b = h.a;
    decimal_bc_full(h);
}

/// `$00:$1AAD`: stores A at [HL] once VRAM is accessible; A and the flags
/// are preserved.
pub fn vram_store(h: &mut Home) {
    h.wr(h.hl(), h.a);
}

/// `$00:$1AB9`: `vram_store` that also advances HL.
pub fn vram_store_inc(h: &mut Home) {
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
}

/// `$00:$1AC5`: when the colour flag `$C81D` is set, stores A at [HL] in
/// VRAM bank 1 (`$FF4F` = 1 around the store); A comes back `$00` in that
/// case and unchanged when the flag is clear. The flags are preserved.
pub fn vram_store_bank1(h: &mut Home) {
    if h.rd(0xC81D) == 0 {
        return;
    }
    h.wr(0xFF4F, 1);
    h.wr(h.hl(), h.a);
    h.a = 0;
    h.wr(0xFF4F, 0);
}

/// `$00:$0CFD`: HL = (`$C83E` + HL) wrapped inside the 1 KiB background map
/// that `$C83F` selects: the sum's high bits keep only `$C83F`'s own map bits.
pub fn bg_cursor_add(h: &mut Home) {
    h.a = h.rd(0xC83E);
    h.add(h.l);
    h.l = h.a;
    h.a = h.rd(0xC83F);
    h.adc(h.h);
    h.and(3);
    h.h = h.a;
    h.a = h.rd(0xC83F);
    h.and(0xFC);
    h.or(h.h);
    h.h = h.a;
}

/// `$00:$0CA0`: fills a rectangle of the background map with consecutive
/// tile numbers. HL is the top-left cell; the tile number starts at
/// `$C827/$C828` / 16 and the size is C rows by B columns from
/// `$C829/$C82A`.
pub fn fill_bg_rect(h: &mut Home) {
    let cursor = h.hl();
    h.wr(0xC83E, h.l);
    h.wr(0xC83F, h.h);
    h.e = h.rd(0xC827);
    h.d = h.rd(0xC828);
    for _ in 0..4 {
        h.d = h.srl(h.d);
        h.e = h.rr(h.e);
    }
    h.c = h.rd(0xC829);
    h.b = h.rd(0xC82A);
    h.l = h.rd(0xC83E);
    h.h = h.rd(0xC83F);
    let _ = cursor;
    loop {
        let bc = h.bc();
        loop {
            h.a = h.e;
            vram_store(h);
            next_column(h);
            h.e = h.inc8(h.e);
            h.b = h.dec8(h.b);
            if h.zero {
                break;
            }
        }
        h.set_bc(bc);
        h.set_hl(0x0040);
        bg_cursor_add(h);
        h.c = h.dec8(h.c);
        if h.zero {
            break;
        }
    }
}

/// One branch of a `$00:$0B3E`-style resource selector.
struct Branch {
    limit: Option<u8>,
    d_inc: u8,
    e_sub: u8,
    table: u16,
}

/// The selectors at `$00:$0B3E`, `$0B69`, `$0B93`, `$0BBE`, `$0BFD`,
/// `$0C13`, `$0C3F` and `$0C6A`: DE is a resource number; subtract the
/// block's base (`hi` << 8), split it at a limit into two sub-tables, store
/// the (D, E) pair in `$C822`/`$C823`, and far-call table HL through
/// `rst $10`.
pub const RESOURCE_SELECTORS: [(u16, u8); 8] = [
    (0x0B3E, 0x02),
    (0x0B69, 0x03),
    (0x0B93, 0x04),
    (0x0BBE, 0x05),
    (0x0BFD, 0x06),
    (0x0C13, 0x07),
    (0x0C3F, 0x08),
    (0x0C6A, 0x09),
];

fn selector_branches(index: usize) -> Vec<Branch> {
    let b = |limit, d_inc, e_sub, table| Branch {
        limit,
        d_inc,
        e_sub,
        table,
    };
    match index {
        0 => vec![b(Some(0x44), 1, 0, 0x4400), b(None, 0, 0x44, 0x4500)],
        1 => vec![b(Some(0xC8), 0, 0, 0x4600), b(None, 0, 0xC8, 0x4700)],
        2 => vec![b(Some(0x74), 1, 0, 0x4700), b(None, 0, 0x74, 0x4800)],
        3 => vec![
            b(Some(0x12), 1, 0, 0x4800),
            b(Some(0xE0), 0, 0x12, 0x4900),
            b(None, 0, 0xE0, 0x4A00),
        ],
        4 => vec![b(None, 1, 0, 0x4A00)],
        5 => vec![b(Some(0xC0), 2, 0, 0x4A00), b(None, 0, 0xC0, 0x4B00)],
        6 => vec![b(Some(0x68), 1, 0, 0x4B00), b(None, 0, 0x68, 0x4E00)],
        _ => vec![b(None, 1, 0, 0x4E00)],
    }
}

pub fn resource_selector(h: &mut Home, index: usize) {
    h.a = h.e;
    h.sub(0);
    h.e = h.a;
    h.a = h.d;
    h.sbc(RESOURCE_SELECTORS[index].1);
    h.d = h.a;
    h.a = h.e;
    for branch in selector_branches(index) {
        if let Some(limit) = branch.limit {
            h.cp(limit);
            if !h.carry {
                continue;
            }
        }
        for _ in 0..branch.d_inc {
            h.d = h.inc8(h.d);
        }
        if branch.e_sub != 0 || (branch.limit.is_none() && branch.d_inc == 0) {
            h.sub(branch.e_sub);
            h.e = h.a;
        }
        h.a = h.d;
        h.wr(0xC822, h.a);
        h.a = h.e;
        h.wr(0xC823, h.a);
        h.set_hl(branch.table);
        h.call_out(0x0010);
        return;
    }
}

/// `$00:$12C7`: stores A in every byte of the BC-byte block at HL (65,536
/// bytes when BC is zero). D takes A; A and the flags end as `b | c` = 0.
pub fn fill_bc(h: &mut Home) {
    h.d = h.a;
    loop {
        h.wr(h.hl(), h.d);
        h.set_hl(h.hl().wrapping_add(1));
        h.set_bc(h.bc().wrapping_sub(1));
        h.a = h.b;
        h.or(h.c);
        if h.zero {
            break;
        }
    }
}

/// `$00:$1412` and the doubled call at `$00:$140B`: stores A at [HL]..[HL+3]
/// and advances HL by four. `$140B` clears A, points HL at `$FFB7`, calls
/// `$1412` and falls into it again, zeroing `$FFB7`-`$FFBE`.
pub fn fill4(h: &mut Home) {
    for _ in 0..4 {
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
    }
}

pub fn clear_scroll_shadow(h: &mut Home) {
    h.a = 0;
    h.xor(0);
    h.set_hl(0xFFB7);
    fill4(h);
    fill4(h);
}

/// `$00:$0D40`: copies tile number A (16 bytes at `$4010` + A * 16 of bank
/// `$4F`) to [HL] as eight byte pairs, then restores the previous bank.
pub fn copy_tile_direct(h: &mut Home) {
    let hl = h.hl();
    h.l = h.a;
    h.set_de(0x4010);
    h.h = 0;
    for _ in 0..4 {
        h.add_hl(h.hl());
    }
    let de = h.de();
    h.add_hl(de);
    h.e = h.l;
    h.d = h.h;
    h.set_hl(hl);
    h.a = h.rd(0x4000);
    let saved = h.a;
    h.a = 0x4F;
    select_bank(h);
    h.b = 8;
    loop {
        h.a = h.rd(h.de());
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.e = h.inc8(h.e);
        h.a = h.rd(h.de());
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.set_de(h.de().wrapping_add(1));
        h.b = h.dec8(h.b);
        if h.zero {
            break;
        }
    }
    h.a = saved;
    select_bank(h);
}

/// `$00:$0FDD`: compares the background tile under the sprite at [DE] with
/// `$FFD4`: the tile's map cell is computed from the sprite's position and
/// the scroll (`$FFBB`, `$FFB7`), read once VRAM is accessible, and compared
/// with CP (flags only). HL and BC are preserved.
pub fn sprite_tile_cmp(h: &mut Home) {
    let (hl, bc) = (h.hl(), h.bc());
    h.a = h.rd(0xFFBB);
    h.b = h.a;
    h.e = h.dec8(h.e);
    h.a = h.rd(h.de());
    h.e = h.inc8(h.e);
    h.add(h.b);
    h.sub(0x0C);
    h.and(0xF8);
    h.l = h.a;
    h.h = 0;
    h.add_hl(h.hl());
    h.add_hl(h.hl());
    h.a = h.rd(0xFFB7);
    h.b = h.a;
    h.a = h.rd(h.de());
    h.add(h.b);
    h.sub(4);
    h.and(0xF8);
    h.rrca();
    h.rrca();
    h.rrca();
    h.add(h.l);
    h.l = h.a;
    h.a = h.h;
    h.and(3);
    h.adc(0x98);
    h.h = h.a;
    h.a = h.rd(0xFFD4);
    h.b = h.a;
    wait_stat_vram(h);
    h.a = h.rd(h.hl());
    h.cp(h.b);
    h.set_bc(bc);
    h.set_hl(hl);
}

/// `$00:$1013`: when the sound-busy flag `$C81C` is set, burns `$1B58` loop
/// passes (DE counts down to zero); otherwise returns at once.
pub fn delay_short(h: &mut Home) {
    h.a = h.rd(0xC81C);
    h.test_a();
    if h.zero {
        return;
    }
    h.set_de(0);
    h.a = 0;
    h.or(0);
}

/// `$00:$10CF`: `delay_long` — BC passes of the `$06D6` countdown, when the
/// flag `$C81C` is set.
pub fn delay_long(h: &mut Home) {
    h.a = h.rd(0xC81C);
    h.test_a();
    if h.zero {
        return;
    }
    loop {
        h.set_de(0);
        h.set_bc(h.bc().wrapping_sub(1));
        h.a = h.b;
        h.or(h.c);
        if h.zero {
            break;
        }
    }
    let _ = h.a;
}

/// `$00:$11BC`: zeroes the 16 bytes at `$C777`; HL and BC are preserved.
pub fn clear_c777(h: &mut Home) {
    let (hl, bc) = (h.hl(), h.bc());
    h.a = 0;
    h.xor(0);
    h.set_hl(0xC777);
    h.c = 16;
    loop {
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.c = h.dec8(h.c);
        if h.zero {
            break;
        }
    }
    h.set_bc(bc);
    h.set_hl(hl);
}

/// `$00:$11E7`: when the LCD is on (bit 7 of `$FF40`), waits for line `$91`
/// and turns it off, clearing bit 7 of the shadow `$C8A1` too. The model
/// assumes the line counter reaches `$91`.
pub fn lcd_off(h: &mut Home) {
    h.set_hl(0xFF40);
    h.bit(h.rd(h.hl()), 7);
    if h.zero {
        return;
    }
    h.a = 0x91;
    h.cp(0x91);
    let v = h.rd(0xFF40) & 0x7F;
    h.wr(0xFF40, v);
    h.set_hl(0xC8A1);
    let v = h.rd(0xC8A1) & 0x7F;
    h.wr(0xC8A1, v);
}

/// `$00:$11FB`: sets bit 7 of the LCDC shadow `$C8A1`, writes it to LCDC and,
/// when `$C81C` is set, requests bank `$08` entry 0 through `rst $10` and
/// runs `delay_short`.
pub fn lcd_on(h: &mut Home) {
    h.set_hl(0xC8A1);
    let v = h.rd(0xC8A1) | 0x80;
    h.wr(0xC8A1, v);
    h.a = v;
    h.wr(0xFF40, h.a);
    h.a = h.rd(0xC81C);
    h.test_a();
    if h.zero {
        return;
    }
    h.a = 1;
    h.wr(0xC774, h.a);
    h.set_hl(0x0800);
    h.call_out(0x0010);
    delay_short(h);
}

/// `$00:$122F`: copies the scroll shadows to the hardware: `$FFB7` to SCX,
/// `$FFBB` to SCY, `$FFB5` to WX and `$FFB6` to WY.
pub fn scroll_to_hardware(h: &mut Home) {
    for (src, dst) in [
        (0xFFB7u16, 0xFF43u16),
        (0xFFBB, 0xFF42),
        (0xFFB5, 0xFF4B),
        (0xFFB6, 0xFF4A),
    ] {
        h.a = h.rd(src);
        h.wr(dst, h.a);
    }
}

/// `$00:$124C`: requests bank `$17` entry 3 through `rst $10`, then loads the
/// palette registers BGP/OBP0/OBP1 from the shadows at `$C89B`-`$C89D`.
pub fn palette_from_shadow(h: &mut Home) {
    h.set_hl(0x1703);
    h.call_out(0x0010);
    h.set_hl(0xC89B);
    for dst in [0xFF47u16, 0xFF48, 0xFF49] {
        h.a = h.rd(h.hl());
        h.wr(dst, h.a);
        if dst != 0xFF49 {
            h.set_hl(h.hl().wrapping_add(1));
        }
    }
}

/// `$00:$127F`: B = A; clears `$FF02`, then stores B at `$FF01`.
pub fn serial_regs(h: &mut Home) {
    h.b = h.a;
    h.a = 0;
    h.wr(0xFF02, h.a);
    h.a = h.b;
    h.wr(0xFF01, h.a);
}

/// `$00:$126B` and `$00:$1275`: sends byte A on the serial port — `$126B`
/// starts a transfer with the internal clock (`$81`), `$1275` waits on the
/// external one (`$80`).
pub fn serial_send(h: &mut Home, internal: bool) {
    serial_regs(h);
    h.a = if internal { 0x81 } else { 0x80 };
    h.wr(0xFF02, h.a);
}

/// `$00:$1288`: clears work RAM (`$C000`-`$DDFF`) and high RAM
/// (`$FF8A`-`$FFFD`) while keeping the colour flag `$C81D`.
pub fn clear_ram(h: &mut Home) {
    let (a, zero, carry) = (h.rd(0xC81D), h.zero, h.carry);
    h.set_hl(0xC000);
    h.set_bc(0x1E00);
    h.a = 0;
    fill_bc(h);
    h.set_hl(0xFF8A);
    h.set_bc(0x0074);
    h.a = 0;
    fill_bc(h);
    h.a = a;
    h.zero = zero;
    h.carry = carry;
    h.wr(0xC81D, a);
}

/// `$00:$12A5`: clears both 1 KiB background maps; in colour mode also the
/// attribute maps of VRAM bank 1.
pub fn clear_bg_maps(h: &mut Home) {
    h.set_hl(0x9800);
    h.set_bc(0x0800);
    h.a = 0;
    fill_bc(h);
    h.a = h.rd(0xC81D);
    h.test_a();
    if h.zero {
        return;
    }
    h.a = 1;
    h.wr(0xFF4F, h.a);
    h.set_hl(0x9800);
    h.set_bc(0x0800);
    h.a = 0;
    fill_bc(h);
    h.a = 0;
    h.wr(0xFF4F, h.a);
}

/// `$00:$13EF`: sets the three palette shadows `$C89B`-`$C89D` to `$D2`,
/// `$D2`, `$E2` and copies them to `$C89E`-`$C8A0`.
pub fn palette_defaults(h: &mut Home) {
    h.set_hl(0xC89B);
    for v in [0xD2u8, 0xD2, 0xE2] {
        h.a = v;
        h.wr(h.hl(), h.a);
        if v != 0xE2 {
            h.set_hl(h.hl().wrapping_add(1));
        }
    }
    h.set_hl(0xC89E);
    for src in [0xC89Bu16, 0xC89C, 0xC89D] {
        h.a = h.rd(src);
        h.wr(h.hl(), h.a);
        if src != 0xC89D {
            h.set_hl(h.hl().wrapping_add(1));
        }
    }
}

/// `$00:$1417`: resets the sprite count `$FFCB` and clears the 160-byte
/// shadow OAM at `$C000`.
pub fn clear_oam(h: &mut Home) {
    h.a = 0;
    h.xor(0);
    h.wr(0xFFCB, h.a);
    h.set_hl(0xC000);
    h.set_bc(0x00A0);
    fill_bc(h);
}

/// `$00:$1424`: clears the unused sprite slots from `$FFCB` up to 40 in the
/// shadow OAM (the Y byte of each four-byte entry).
pub fn clear_unused_sprites(h: &mut Home) {
    h.a = h.rd(0xFFCB);
    h.cp(0x28);
    if h.zero {
        return;
    }
    h.l = h.a;
    h.l = h.sla(h.l);
    h.l = h.sla(h.l);
    h.h = 0xC0;
    h.sub(0x28);
    h.b = h.a;
    h.a = 0;
    h.xor(0);
    loop {
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.l = h.inc8(h.l);
        h.l = h.inc8(h.l);
        h.l = h.inc8(h.l);
        h.b = h.inc8(h.b);
        if h.zero {
            break;
        }
    }
}

/// `$00:$1627`: opens a compressed block. D is the ROM bank and E the entry
/// number in that bank's pointer table at `$4001`; the entry points at a
/// header of the output length (BC), the repeat marker byte (`$FFAB`), and
/// then the stream (DE). HL is the destination, kept in `$FFAC/$FFAD`; the
/// destination's end goes to `$FFB1/$FFB2` and its start to `$FFB3/$FFB4`.
pub fn lz_open(h: &mut Home) {
    h.a = h.d;
    select_bank(h);
    let hl = h.hl();
    h.l = h.e;
    h.h = 0;
    h.add_hl(h.hl());
    h.set_de(0x4001);
    let de = h.de();
    h.add_hl(de);
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.set_hl(hl);
    h.a = h.rd(h.de());
    h.c = h.a;
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.de());
    h.b = h.a;
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.de());
    h.wr(0xFFAB, h.a);
    h.set_de(h.de().wrapping_add(1));
    h.a = h.l;
    h.wr(0xFFAC, h.a);
    h.a = h.h;
    h.wr(0xFFAD, h.a);
    h.add_hl(h.bc());
    h.a = h.l;
    h.wr(0xFFB1, h.a);
    h.a = h.h;
    h.wr(0xFFB2, h.a);
    h.set_hl(hl);
    h.a = h.l;
    h.wr(0xFFB3, h.a);
    h.a = h.h;
    h.wr(0xFFB4, h.a);
}

fn lz_put(h: &mut Home, vram: bool) {
    if vram {
        vram_store_inc(h);
    } else {
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
    }
}

/// `$00:$14E1` (to RAM) and `$00:$1589` (to VRAM, waiting for VRAM access
/// per byte): the decompressor. Literal bytes are copied; the marker byte
/// starts a back-reference of (offset, count) into the already written
/// window, with a count of `$13` + the next byte when the nibble field is
/// `$0F`; references that fall outside the window read as zero. The ROM bank
/// that was mapped on entry is restored on exit.
pub fn lz_decode(h: &mut Home, vram: bool) {
    h.a = h.rd(0x4000);
    let bank = h.a;
    lz_open(h);
    'next: loop {
        h.a = h.rd(h.de());
        h.set_de(h.de().wrapping_add(1));
        let hl = h.hl();
        h.set_hl(0xFFAB);
        let marker = h.rd(0xFFAB);
        h.cp(marker);
        h.set_hl(hl);
        if !h.zero {
            lz_put(h, vram);
            h.set_bc(h.bc().wrapping_sub(1));
            h.a = h.b;
            h.or(h.c);
            if h.zero {
                break 'next;
            }
            continue 'next;
        }
        h.a = h.rd(h.de());
        h.wr(0xFFB0, h.a);
        h.set_de(h.de().wrapping_add(1));
        h.a = h.rd(h.de());
        h.wr(0xFFAF, h.a);
        h.set_de(h.de().wrapping_add(1));
        h.a = h.rd(0xFFAF);
        let packed = h.a;
        h.and(0x0F);
        h.add(4);
        h.cp(0x13);
        if h.zero {
            h.a = h.rd(h.de());
            h.set_de(h.de().wrapping_add(1));
            h.add(0x13);
        }
        h.wr(0xFFAF, h.a);
        h.a = packed;
        let after_ref = h.de();
        h.a = h.swap(h.a);
        h.and(0x0F);
        h.d = h.a;
        h.a = h.rd(0xFFB0);
        h.e = h.a;
        let dst = h.hl();
        h.l = h.rd(0xFFAC);
        h.h = h.rd(0xFFAD);
        let de = h.de();
        h.add_hl(de);
        h.e = h.l;
        h.d = h.h;
        h.set_hl(dst);
        loop {
            // Source address DE against the window [start, end).
            h.a = h.rd(0xFFB2);
            h.cp(h.d);
            let inside_top = if h.zero {
                h.a = h.rd(0xFFB1);
                h.cp(h.e);
                h.zero || h.carry
            } else {
                h.carry
            };
            let mut zero_fill = false;
            let mut read = true;
            if !inside_top {
                // end > source: read at DE as is.
            } else {
                h.a = 0xF0;
                h.add(h.d);
                h.d = h.a;
                h.a = h.rd(0xFFB4);
                h.cp(h.d);
                if h.zero {
                    h.a = h.rd(0xFFB3);
                    h.cp(h.e);
                    if h.zero || h.carry {
                        // below the start: read DE
                    } else {
                        zero_fill = true;
                    }
                } else if !h.carry {
                    zero_fill = true;
                }
                if zero_fill {
                    h.a = 0x10;
                    h.add(h.d);
                    h.d = h.a;
                    h.a = 0;
                    h.xor(0);
                    read = false;
                }
            }
            if read {
                if vram {
                    wait_stat_vram(h);
                }
                h.a = h.rd(h.de());
            }
            lz_put(h, vram);
            h.set_de(h.de().wrapping_add(1));
            h.set_bc(h.bc().wrapping_sub(1));
            h.a = h.b;
            h.or(h.c);
            if h.zero {
                h.set_de(after_ref);
                break 'next;
            }
            h.a = h.rd(0xFFAF);
            h.a = h.dec8(h.a);
            h.wr(0xFFAF, h.a);
            if h.zero {
                break;
            }
        }
        h.set_de(after_ref);
    }
    h.a = bank;
    select_bank(h);
}

/// `$00:$14CF` and `$00:$1577`: the decompressors behind the `$DA78` busy
/// byte, which serialises their use (the model assumes it starts clear).
pub fn lz_guarded(h: &mut Home, vram: bool) {
    h.a = h.rd(0xDA78);
    h.test_a();
    h.a = h.inc8(h.a);
    h.wr(0xDA78, h.a);
    lz_decode(h, vram);
    h.a = 0;
    h.xor(0);
    h.wr(0xDA78, h.a);
}

/// `$00:$1AA1`: ends a fade — clears the fade-direction byte `$C850`.
pub fn fade_done(h: &mut Home) {
    h.a = 0;
    h.xor(0);
    h.wr(0xC850, h.a);
}

/// `$00:$1948`: moves a five-bit colour channel in A by the fade step B —
/// up (clamped at `$1F`) when bit 7 of `$C851` is clear, down (clamped at
/// zero) when it is set. C is clobbered with `$C851`.
pub fn fade_channel(h: &mut Home) {
    let (a, zero, carry) = (h.a, h.zero, h.carry);
    h.a = h.rd(0xC851);
    h.c = h.a;
    h.a = a;
    h.zero = zero;
    h.carry = carry;
    h.bit(h.c, 7);
    if !h.zero {
        h.and(0x1F);
        h.sub(h.b);
        if h.carry {
            h.a = 0;
            h.xor(0);
        }
        return;
    }
    h.and(0x1F);
    h.add(h.b);
    h.cp(0x1F);
    if !h.carry {
        h.a = 0x1F;
    }
}

/// `$00:$18ED`: fades one 15-bit colour: reads the source colour from
/// `$C7F7` + `$C85A`, steps its three channels by `$C856` through
/// `fade_channel`, and stores the result at `$C7D7` + `$C85A`.
pub fn fade_color(h: &mut Home) {
    h.set_hl(0xC7F7);
    h.a = h.rd(0xC85A);
    h.add(h.l);
    h.l = h.a;
    h.a = 0;
    h.adc(h.h);
    h.h = h.a;
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    let source = h.de();
    h.set_hl(0);
    h.a = h.rd(0xC856);
    h.b = h.a;
    h.a = h.e;
    fade_channel(h);
    h.l = h.a;
    for _ in 0..3 {
        h.e = h.sla(h.e);
        h.d = h.rl(h.d);
    }
    h.a = h.d;
    fade_channel(h);
    h.d = h.a;
    h.e = 0;
    for _ in 0..3 {
        h.d = h.srl(h.d);
        h.e = h.rr(h.e);
    }
    let de = h.de();
    h.add_hl(de);
    h.set_de(source);
    h.a = h.d;
    h.a = h.srl(h.a);
    h.a = h.srl(h.a);
    fade_channel(h);
    h.a = h.sla(h.a);
    h.a = h.sla(h.a);
    h.add(h.h);
    h.h = h.a;
    h.set_de(h.hl());
    h.set_hl(0xC7D7);
    h.b = 0;
    h.a = h.rd(0xC85A);
    h.c = h.a;
    let bc = h.bc();
    h.add_hl(bc);
    h.wr(h.hl(), h.e);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.d);
}

/// `$00:$18E5`: advances the palette index `$C85A` by two and fades that
/// colour; `$00:$18DC` fades four consecutive colours (the index, then +2,
/// +4, +6) — one four-colour palette.
pub fn fade_next_color(h: &mut Home) {
    h.a = h.rd(0xC85A);
    h.add(2);
    h.wr(0xC85A, h.a);
    fade_color(h);
}

pub fn fade_palette(h: &mut Home) {
    fade_color(h);
    fade_next_color(h);
    fade_next_color(h);
    fade_next_color(h);
}

/// `$00:$18C0`: builds the palette upload packet — eight bytes from HL, two
/// skipped, six more — at DE, then flags it (`$C774` = `$FF`) and requests
/// bank 8 entry 0 through `rst $10`.
pub fn palette_packet(h: &mut Home) {
    h.c = 8;
    loop {
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.wr(h.de(), h.a);
        h.set_de(h.de().wrapping_add(1));
        h.c = h.dec8(h.c);
        if h.zero {
            break;
        }
    }
    h.set_hl(h.hl().wrapping_add(2));
    h.c = 6;
    loop {
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.wr(h.de(), h.a);
        h.set_de(h.de().wrapping_add(1));
        h.c = h.dec8(h.c);
        if h.zero {
            break;
        }
    }
    h.a = 0xFF;
    h.wr(0xC774, h.a);
    h.set_hl(0x0800);
    h.call_out(0x0010);
}

/// `$00:$185F`: one colour-fade step over the palettes selected by the mask
/// `$C852` (bits 0-1 background palettes at index 0 and 8, bits 2-3 the
/// sprite palettes at `$10`/`$18` when bit 4 is set), then uploads the
/// packet — the second packet follows a short delay when bit 4 is set.
pub fn fade_step(h: &mut Home) {
    let mask = |bit: u8, h: &mut Home| {
        h.a = h.rd(0xC852);
        h.bit(h.a, bit);
    };
    mask(0, h);
    h.a = 0;
    h.wr(0xC85A, h.a);
    if !h.zero {
        fade_palette(h);
    }
    mask(1, h);
    h.a = 8;
    h.wr(0xC85A, h.a);
    if !h.zero {
        fade_palette(h);
    }
    mask(4, h);
    if !h.zero {
        mask(2, h);
        h.a = 0x10;
        h.wr(0xC85A, h.a);
        if !h.zero {
            fade_palette(h);
        }
        mask(3, h);
        h.a = 0x18;
        h.wr(0xC85A, h.a);
        if !h.zero {
            fade_palette(h);
        }
    }
    clear_c777(h);
    h.set_hl(0xC7D7);
    h.set_de(0xC777);
    h.a = 1;
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    palette_packet(h);
    h.a = h.rd(0xC852);
    h.bit(h.a, 4);
    if h.zero {
        return;
    }
    delay_short(h);
    clear_c777(h);
    h.set_hl(0xC7E7);
    h.set_de(0xC777);
    h.a = 9;
    h.wr(h.de(), h.a);
    h.set_de(h.de().wrapping_add(1));
    palette_packet(h);
}

/// `$00:$19FB` / `$00:$19F6` and `$00:$1A91` / `$00:$1A8C`: pack one two-bit
/// field of the monochrome palette byte D into C, faded by B — `down`
/// subtracts (floor 0), otherwise adds (cap 3). `$19F6`/`$1A8C` rotate D by
/// two first.
fn mono_field(h: &mut Home, down: bool) {
    h.and(3);
    if down {
        h.sub(h.b);
        if h.carry {
            h.a = 0;
            h.xor(0);
        }
    } else {
        h.add(h.b);
        h.cp(3);
        if !h.carry {
            h.a = 3;
        }
    }
    h.or(h.c);
    h.c = h.a;
    h.c = h.rrc(h.c);
    h.c = h.rrc(h.c);
}

pub fn mono_field_down(h: &mut Home) {
    mono_field(h, true);
}

pub fn mono_field_down_rot(h: &mut Home) {
    h.d = h.rrc(h.d);
    h.d = h.rrc(h.d);
    h.a = h.d;
    mono_field(h, true);
}

pub fn mono_field_up(h: &mut Home) {
    mono_field(h, false);
}

pub fn mono_field_up_rot(h: &mut Home) {
    h.d = h.rrc(h.d);
    h.d = h.rrc(h.d);
    h.a = h.d;
    mono_field(h, false);
}

/// `$00:$19E0` / `$00:$1A76`: fades the monochrome palette byte A (four
/// two-bit shades) by `$C856` and stores the packed result at [HL].
pub fn mono_palette(h: &mut Home, down: bool) {
    h.d = h.a;
    h.a = h.rd(0xC856);
    h.b = h.a;
    h.c = 0;
    h.a = h.d;
    if down {
        mono_field_down(h);
        for _ in 0..3 {
            mono_field_down_rot(h);
        }
    } else {
        mono_field_up(h);
        for _ in 0..3 {
            mono_field_up_rot(h);
        }
    }
    h.wr(h.hl(), h.c);
}

/// `$00:$19BA` / `$00:$1A50`: fades the three monochrome palettes whose bits
/// are set in `$C851` (sources `$C853`-`$C855`) into `$C89B`-`$C89D`.
pub fn mono_palettes(h: &mut Home, down: bool) {
    h.a = h.rd(0xC851);
    h.bit(h.a, 0);
    h.a = h.rd(0xC853);
    h.set_hl(0xC89B);
    if !h.zero {
        mono_palette(h, down);
    }
    h.a = h.rd(0xC851);
    h.bit(h.a, 1);
    h.a = h.rd(0xC854);
    h.set_hl(h.hl().wrapping_add(1));
    if !h.zero {
        mono_palette(h, down);
    }
    h.a = h.rd(0xC851);
    h.bit(h.a, 2);
    h.a = h.rd(0xC855);
    h.set_hl(h.hl().wrapping_add(1));
    if !h.zero {
        mono_palette(h, down);
    }
}

/// `$00:$1969` and `$00:$1A08`: one tick of the monochrome fade. The delay
/// counter `$C858` runs down; at zero the palettes are rebuilt, the delay
/// reloads from `$C857` and the step `$C856` moves — up to 4 when bit 7 of
/// `$C850` is clear, down to `$FF` otherwise — ending the fade there.
pub fn fade_tick_mono(h: &mut Home, down_palettes: bool) {
    h.a = h.rd(0xC850);
    h.bit(h.a, 7);
    let fading_out = !h.zero;
    h.a = h.rd(0xC858);
    h.test_a();
    if !h.zero {
        h.a = h.dec8(h.a);
        h.wr(0xC858, h.a);
        return;
    }
    mono_palettes(h, down_palettes);
    h.a = h.rd(0xC857);
    h.wr(0xC858, h.a);
    h.a = h.rd(0xC856);
    if fading_out {
        h.a = h.dec8(h.a);
        h.wr(0xC856, h.a);
        h.cp(0xFF);
    } else {
        h.a = h.inc8(h.a);
        h.wr(0xC856, h.a);
        h.cp(4);
    }
    if h.zero {
        fade_done(h);
    }
}

pub fn fade_tick_mono_1969(h: &mut Home) {
    h.a = h.rd(0xC851);
    h.bit(h.a, 7);
    if !h.zero {
        fade_tick_mono(h, false);
    } else {
        fade_tick_mono(h, true);
    }
}

/// `$00:$1ED5`: resets the VRAM-copy packet queue — clears the 32 bytes at
/// `$C777`, writes the header (`$20`, count 0) and points the write cursor
/// `$C775/$C776` at `$C779`.
pub fn packet_queue_reset(h: &mut Home) {
    h.set_hl(0xC777);
    h.set_bc(0x0020);
    h.a = 0;
    h.xor(0);
    fill_bc(h);
    h.a = 0x20;
    h.wr(0xC777, h.a);
    h.a = 0;
    h.wr(0xC778, h.a);
    h.set_hl(0xC779);
    h.a = h.l;
    h.wr(0xC775, h.a);
    h.a = h.h;
    h.wr(0xC776, h.a);
}

fn packet_tail(h: &mut Home, mut de: u16) {
    h.set_de(de);
    h.a = h.h;
    h.wr(de, h.a);
    de = de.wrapping_add(1);
    h.a = h.l;
    h.wr(de, h.a);
    de = de.wrapping_add(1);
    h.a = h.h;
    h.add(h.b);
    h.wr(de, h.a);
    de = de.wrapping_add(1);
    h.a = h.l;
    h.add(h.c);
    h.wr(de, h.a);
    de = de.wrapping_add(1);
    h.set_de(de);
    h.a = h.e;
    h.wr(0xC775, h.a);
    h.a = h.d;
    h.wr(0xC776, h.a);
    h.set_hl(0xC778);
    let v = h.rd(0xC778);
    let v = h.inc8(v);
    h.wr(0xC778, v);
}

/// The four-times-replicated shade byte of `$00:$1EF5` / `$00:$1F27`: the
/// two-bit value in A repeated across all four fields.
fn replicate_shade(h: &mut Home, v: u8) {
    h.a = h.a.wrapping_add(h.a);
    h.a = h.a.wrapping_add(h.a);
    h.or(v);
    h.a = h.a.wrapping_add(h.a);
    h.a = h.a.wrapping_add(h.a);
    h.or(v);
}

/// `$00:$1EF5`: queues a fill packet — type 2, the shade A replicated, then
/// the rectangle origin HL and extent HL + BC — at the queue cursor and
/// counts it in `$C778`.
pub fn packet_fill(h: &mut Home) {
    h.d = h.a;
    h.a = h.a.wrapping_add(h.a);
    h.a = h.a.wrapping_add(h.a);
    h.or(h.d);
    h.a = h.a.wrapping_add(h.a);
    h.a = h.a.wrapping_add(h.a);
    h.or(h.d);
    let shade = h.a;
    h.e = h.rd(0xC775);
    h.d = h.rd(0xC776);
    let mut de = h.de();
    h.a = 2;
    h.wr(de, h.a);
    de = de.wrapping_add(1);
    h.a = shade;
    h.wr(de, h.a);
    de = de.wrapping_add(1);
    packet_tail(h, de);
}

/// `$00:$1F27`: the same packet with the packet type taken from D (the first
/// byte) and the shade from E; flags follow the `pop af` of the register
/// pair as in the ROM.
pub fn packet_fill_typed(h: &mut Home) {
    h.e = h.a;
    let e_shade = h.e;
    replicate_shade(h, e_shade);
    let shade = h.a;
    let (d0, e0) = (h.d, h.e);
    h.e = h.rd(0xC775);
    h.d = h.rd(0xC776);
    // pop af from the saved DE: A = D, flags = E's bits 7 and 4
    h.a = d0;
    h.zero = e0 & 0x80 != 0;
    h.carry = e0 & 0x10 != 0;
    let mut de = h.de();
    h.wr(de, h.a);
    de = de.wrapping_add(1);
    h.a = shade;
    h.wr(de, h.a);
    de = de.wrapping_add(1);
    packet_tail(h, de);
}

/// `$00:$1F59`: finishes the queue: when it holds packets, rewrites the
/// header byte `$C777` with `$21` + (used bytes / 16 mod 8), flags it
/// (`$C774` = `$FF`) and requests bank 8 entry 0 through `rst $10`.
pub fn packet_queue_flush(h: &mut Home) {
    h.a = h.rd(0xC778);
    h.test_a();
    if h.zero {
        return;
    }
    h.l = h.rd(0xC775);
    h.h = h.rd(0xC776);
    h.a = h.l;
    h.sub(0x77);
    h.l = h.a;
    h.a = h.h;
    h.sbc(0xC7);
    h.h = h.a;
    for _ in 0..4 {
        h.h = h.srl(h.h);
        h.l = h.rr(h.l);
    }
    h.a = h.l;
    h.and(7);
    h.add(0x21);
    h.wr(0xC777, h.a);
    h.a = 0xFF;
    h.wr(0xC774, h.a);
    h.set_hl(0x0800);
    h.call_out(0x0010);
}

/// `$00:$20D3`: the window digit write — A + `$F0` stored at [HL].
pub fn window_digit(h: &mut Home) {
    h.add(0xF0);
    vram_store(h);
}

/// `$00:$20D9`: the window blank write — `$E0` stored at [HL].
pub fn window_blank(h: &mut Home) {
    h.a = 0xE0;
    vram_store(h);
}

/// `$00:$2095`, `$20A1`, `$20AD`, `$20B9` (`$00:$2060` trims): BC as four
/// window digits, thousands first, each followed by the column advance of
/// `$20DF` (the twin of `next_column`).
fn window_digits_from(h: &mut Home, first: usize) {
    for d in &[0x03E8u16, 0x0064, 0x000A][first..] {
        h.set_de(*d);
        divide_bc_de(h);
        window_digit(h);
        next_column(h);
    }
    h.a = h.c;
    window_digit(h);
}

pub fn window_decimal_bc_full(h: &mut Home) {
    window_digits_from(h, 0);
}

/// `$00:$2060`: BC as window digits with leading zeros blanked. The entries
/// `$00:$2071` (hundreds first) and `$00:$2082` (tens first) join the same
/// sequence part-way.
pub fn window_decimal_bc_trim(h: &mut Home) {
    window_trim_from(h, 0);
}

pub fn window_decimal_bc_trim_2071(h: &mut Home) {
    window_trim_from(h, 1);
}

/// `$00:$20AD`: the tens and ones digits of the same sequence.
pub fn window_decimal_bc_tail_20ad(h: &mut Home) {
    window_digits_from(h, 2);
}

pub fn window_decimal_bc_trim_2082(h: &mut Home) {
    window_trim_from(h, 2);
}

fn window_trim_from(h: &mut Home, first: usize) {
    let divisors = [0x03E8u16, 0x0064, 0x000A];
    for (i, d) in divisors.iter().enumerate().skip(first) {
        h.set_de(*d);
        let bc = h.bc();
        divide_bc_de(h);
        h.set_bc(bc);
        h.test_a();
        if !h.zero {
            window_digits_from(h, i);
            return;
        }
        window_blank(h);
        next_column(h);
    }
    h.a = h.c;
    window_digit(h);
}

/// `$00:$1F90` (with `$1FA5`, `$1FB9`, `$1FD6`, `$1FE7`, `$1FF8`): the
/// 24-bit counter at `$FFD5` as window digits — the same million / hundred
/// thousand / ten thousand split as `decimal_24`, blanking leading zeros.
pub fn window_decimal_24(h: &mut Home) {
    let steps: [(u8, u16); 3] = [(0x0F, 0x4240), (0x01, 0x86A0), (0x00, 0x2710)];
    let mut start = steps.len();
    for (i, (top, low)) in steps.iter().enumerate() {
        h.a = *top;
        h.wr(0xFFDB, h.a);
        h.set_de(*low);
        div24_probe(h);
        h.test_a();
        if !h.zero {
            start = i;
            break;
        }
        window_blank(h);
        next_column(h);
    }
    if start == steps.len() {
        h.a = h.rd(0xFFD5);
        h.c = h.a;
        h.a = h.rd(0xFFD6);
        h.b = h.a;
        window_decimal_bc_trim(h);
        return;
    }
    for (top, low) in &steps[start..] {
        h.a = *top;
        h.wr(0xFFDB, h.a);
        h.set_de(*low);
        div24_step(h);
        window_digit(h);
        next_column(h);
    }
    h.a = h.rd(0xFFD5);
    h.c = h.a;
    h.a = h.rd(0xFFD6);
    h.b = h.a;
    window_decimal_bc_full(h);
}

/// `$00:$20EE`: A = the save-RAM byte at [HL] (RAM enable `$0A` written to
/// `$0100` around the read). The flags are preserved.
pub fn sram_read(h: &mut Home) {
    h.wr(0x0100, 0x0A);
    let v = h.rd(h.hl());
    h.wr(0x0100, 0);
    h.a = v;
}

/// `$00:$20FE`: stores A at the save-RAM address HL; A ends `$00`.
pub fn sram_write(h: &mut Home) {
    let a = h.a;
    h.wr(0x0100, 0x0A);
    h.wr(h.hl(), a);
    h.a = 0;
    h.wr(0x0100, 0);
}

/// `$00:$210E`: the save checksum — the sum of BC bytes at HL plus `$4638`,
/// returned in DE. A and the flags end as `b | c` = 0.
pub fn sram_checksum(h: &mut Home) {
    h.wr(0x0100, 0x0A);
    h.set_de(0x4638);
    loop {
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.add(h.e);
        h.e = h.a;
        h.a = 0;
        h.adc(h.d);
        h.d = h.a;
        h.set_bc(h.bc().wrapping_sub(1));
        h.a = h.b;
        h.or(h.c);
        if h.zero {
            break;
        }
    }
    h.a = 0;
    h.wr(0x0100, h.a);
}

/// `$00:$2184`: copies BC bytes from RAM at HL to save RAM at DE.
pub fn sram_store_block(h: &mut Home) {
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    loop {
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.wr(h.de(), h.a);
        h.set_de(h.de().wrapping_add(1));
        h.set_bc(h.bc().wrapping_sub(1));
        h.a = h.b;
        h.or(h.c);
        if h.zero {
            break;
        }
    }
    h.a = 0;
    h.wr(0x0100, h.a);
}

/// `$00:$21F5`: copies BC bytes from save RAM at DE to RAM at HL.
pub fn sram_load_block(h: &mut Home) {
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    loop {
        h.a = h.rd(h.de());
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.set_de(h.de().wrapping_add(1));
        h.set_bc(h.bc().wrapping_sub(1));
        h.a = h.b;
        h.or(h.c);
        if h.zero {
            break;
        }
    }
    h.a = 0;
    h.wr(0x0100, h.a);
}

/// `$00:$2158` (the tail of `$00:$2128` and `$00:$2197`): marks the save
/// valid (`$A002` = 1), checksums `$A002` + `$1FFE` bytes and stores the sum
/// at `$A000/$A001`.
pub fn sram_seal(h: &mut Home) {
    h.set_hl(0xA002);
    h.a = 1;
    h.wr(0x0100, 0x0A);
    h.wr(h.hl(), h.a);
    h.wr(0x0100, 0);
    h.set_hl(0xA002);
    h.set_bc(0x1FFE);
    sram_checksum(h);
    h.wr(0x0100, 0x0A);
    h.set_hl(0xA000);
    h.wr(h.hl(), h.e);
    h.set_hl(h.hl().wrapping_add(1));
    h.wr(h.hl(), h.d);
    h.a = 0;
    h.wr(0x0100, h.a);
}

/// The save blocks of `$00:$2128` / `$00:$21B2`: (RAM address, save-RAM
/// address, length).
pub const SAVE_BLOCKS: [(u16, u16, u16); 4] = [
    (0xFF8A, 0xA003, 0x0021),
    (0xC8EA, 0xA024, 0x1100),
    (0xC300, 0xBCC8, 0x0200),
    (0xC200, 0xBEC8, 0x0100),
];

/// `$00:$2128`: writes the four save blocks to save RAM and seals it.
pub fn save_game(h: &mut Home) {
    for (ram, sram, len) in SAVE_BLOCKS {
        h.set_hl(ram);
        h.set_de(sram);
        h.set_bc(len);
        sram_store_block(h);
    }
    sram_seal(h);
}

/// `$00:$2197`: writes the two extra blocks (`$CAC1` x `$0BA4` to `$A1FB`,
/// `$CA8D` x 7 to `$A1C7`) and seals the save.
pub fn save_extra(h: &mut Home) {
    h.set_hl(0xCAC1);
    h.set_de(0xA1FB);
    h.set_bc(0x0BA4);
    sram_store_block(h);
    h.set_hl(0xCA8D);
    h.set_de(0xA1C7);
    h.set_bc(0x0007);
    sram_store_block(h);
    sram_seal(h);
}

/// `$00:$21B2`: when the validity byte `$A002` is non-zero, reads the four
/// save blocks back into RAM.
pub fn load_game(h: &mut Home) {
    h.set_hl(0xA002);
    h.a = 0x0A;
    h.wr(0x0100, h.a);
    h.a = h.rd(h.hl());
    let v = h.a;
    h.a = 0;
    h.wr(0x0100, h.a);
    h.a = v;
    h.test_a();
    if h.zero {
        return;
    }
    for (ram, sram, len) in SAVE_BLOCKS {
        h.set_hl(ram);
        h.set_de(sram);
        h.set_bc(len);
        sram_load_block(h);
    }
}

/// `$00:$1082`: reads the joypad four times (stopping early when a read
/// repeats the first) and folds each reading — direction and button nibbles
/// read through the `$FF00` select lines — into the key-state words at
/// `$C76C` (held, newly pressed).
pub fn joypad_read(h: &mut Home) {
    h.a = h.rd(0xFF00);
    h.b = 4;
    h.c = h.a;
    loop {
        // $108D: fold one reading in
        h.a ^= 0xFF;
        h.and(3);
        h.a = h.sla(h.a);
        h.d = 0;
        h.e = h.a;
        h.set_hl(0xC76C);
        let de = h.de();
        h.add_hl(de);
        h.a = 0x20;
        h.wr(0xFF00, h.a);
        h.a = h.rd(0xFF00);
        h.a = h.rd(0xFF00);
        h.a ^= 0xFF;
        h.and(0x0F);
        h.a = h.swap(h.a);
        h.d = h.a;
        h.a = 0x30;
        h.wr(0xFF00, h.a);
        h.a = 0x10;
        h.wr(0xFF00, h.a);
        for _ in 0..6 {
            h.a = h.rd(0xFF00);
        }
        h.a ^= 0xFF;
        h.and(0x0F);
        h.or(h.d);
        h.d = h.a;
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.xor(h.d);
        h.and(h.d);
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_sub(1));
        h.a = h.d;
        h.wr(h.hl(), h.a);
        h.a = 0x30;
        h.wr(0xFF00, h.a);
        h.b = h.dec8(h.b);
        if h.zero {
            return;
        }
        h.a = h.rd(0xFF00);
        h.cp(h.c);
        if h.zero {
            return;
        }
    }
}

fn splash_tile_map(h: &mut Home) {
    h.set_hl(0x9800);
    h.set_de(0x000C);
    h.a = 0x80;
    h.c = 0x0D;
    loop {
        h.b = 0x14;
        loop {
            h.wr(h.hl(), h.a);
            h.set_hl(h.hl().wrapping_add(1));
            h.a = h.inc8(h.a);
            h.b = h.dec8(h.b);
            if h.zero {
                break;
            }
        }
        let de = h.de();
        h.add_hl(de);
        h.c = h.dec8(h.c);
        if h.zero {
            break;
        }
    }
}

fn splash_show(h: &mut Home) {
    h.a = 0x81;
    h.wr(0xFF40, h.a);
    h.wr(0xC8A1, h.a);
    h.set_bc(5);
    delay_long(h);
    h.set_hl(0x0800);
    h.call_out(0x0010);
    h.set_bc(6);
    delay_long(h);
    lcd_off(h);
}

/// `$00:$10E5`: shows a compressed splash screen on the DMG — stores A in
/// `$C774`, and when `$C81C` is set clears LCD state and tile RAM, unpacks
/// block DE into `$8800` with the RAM decompressor, builds the 20x13
/// background map and holds the picture for a while before switching off.
pub fn splash_compressed(h: &mut Home) {
    h.wr(0xC774, h.a);
    h.a = h.rd(0xC81C);
    h.test_a();
    if h.zero {
        return;
    }
    lcd_off(h);
    clear_scroll_shadow(h);
    h.a = 0;
    h.xor(0);
    h.wr(0xFF43, h.a);
    h.wr(0xFF42, h.a);
    let de = h.de();
    h.set_hl(0x8800);
    h.set_bc(0x1000);
    h.a = 0;
    fill_bc(h);
    h.set_de(de);
    h.a = 0xE4;
    h.wr(0xFF47, h.a);
    h.set_hl(0x8800);
    lz_guarded(h, false);
    splash_tile_map(h);
    splash_show(h);
}

/// `$00:$113E`: the same splash for an uncompressed block — D is the ROM
/// bank, E the entry in its pointer table, BC the byte count copied to
/// `$8800`; the previous bank is restored afterwards.
pub fn splash_raw(h: &mut Home) {
    h.wr(0xC774, h.a);
    h.a = h.rd(0xC81C);
    h.test_a();
    if h.zero {
        return;
    }
    let bc = h.bc();
    lcd_off(h);
    clear_scroll_shadow(h);
    h.a = 0;
    h.xor(0);
    h.wr(0xFF43, h.a);
    h.wr(0xFF42, h.a);
    h.a = 0xE4;
    h.wr(0xFF47, h.a);
    h.set_bc(bc);
    h.a = h.rd(0x4000);
    let bank = h.a;
    h.a = h.d;
    select_bank(h);
    h.a = h.e;
    h.a = h.a.wrapping_add(h.a);
    h.e = h.a;
    h.d = 0;
    h.set_hl(0x4001);
    let de = h.de();
    h.add_hl(de);
    h.e = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.d = h.rd(h.hl());
    h.set_hl(0x8800);
    loop {
        h.a = h.rd(h.de());
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.set_de(h.de().wrapping_add(1));
        h.set_bc(h.bc().wrapping_sub(1));
        h.a = h.b;
        h.or(h.c);
        if h.zero {
            break;
        }
    }
    splash_tile_map(h);
    splash_show(h);
    h.a = bank;
    select_bank(h);
}

/// `$00:$1DA2`: sends the byte `$F5` over the link — the external-clock
/// send when bit 1 of `$C863` is set, the internal one otherwise — and waits
/// for bit 6 of `$C864` (assumed to come up).
pub fn link_send_f5(h: &mut Home) {
    h.a = h.rd(0xC863);
    h.bit(h.a, 1);
    h.a = 0xF5;
    if !h.zero {
        serial_send(h, false);
    }
    h.a = h.rd(0xC863);
    h.bit(h.a, 1);
    h.a = 0xF5;
    if h.zero {
        serial_send(h, true);
    }
    h.a = h.rd(0xC864);
    h.bit(h.a, 6);
}

/// `$00:$1660` and `$00:$1671`: `$1660` copies the three monochrome palette
/// shadows `$C89B`-`$C89D` to `$C853`-`$C855`, then both fall into the fade
/// reset — clears `$C856`-`$C85A` and `$C850`, sets the direction mask
/// `$C851` = 7 and the palette mask `$C852` = `$1F`.
pub fn fade_reset(h: &mut Home) {
    h.a = 0;
    h.xor(0);
    h.set_hl(0xC856);
    for _ in 0..5 {
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
    }
    h.set_hl(h.hl().wrapping_sub(1));
    h.wr(0xC850, h.a);
    h.a = 7;
    h.wr(0xC851, h.a);
    h.a = 0x1F;
    h.wr(0xC852, h.a);
}

pub fn fade_save_palettes(h: &mut Home) {
    h.set_hl(0xC853);
    for src in [0xC89Bu16, 0xC89C, 0xC89D] {
        h.a = h.rd(src);
        h.wr(h.hl(), h.a);
        if src != 0xC89D {
            h.set_hl(h.hl().wrapping_add(1));
        }
    }
    fade_reset(h);
}

/// `$00:$143C`: flushes the pending background-map write: the block queued
/// at `$C740` (destination) with its mode `$C742` (0 = row, 1.. = column,
/// `$FF` = none), length `$C743` and data from `$C744`; in colour mode the
/// block is written again into VRAM bank 1 from the data that follows. The
/// pending destination is cleared afterwards.
pub fn vram_queue_flush(h: &mut Home) {
    h.a = h.rd(0xC740);
    h.e = h.a;
    h.a = h.rd(0xC741);
    h.d = h.a;
    h.or(h.e);
    if h.zero {
        return;
    }
    h.a = h.rd(0xC743);
    h.b = h.a;
    h.set_hl(0xC744);
    h.a = h.rd(0xC742);
    h.cp(0xFF);
    if h.zero {
        return;
    }
    h.test_a();
    if h.zero {
        // row write: the column wraps inside its 32-cell row
        h.a = h.e;
        h.and(0xE0);
        h.c = h.a;
        for pass in 0..2 {
            if pass == 1 {
                h.a = h.rd(0xC81D);
                h.test_a();
                if h.zero {
                    break;
                }
                h.a = 1;
                h.wr(0xFF4F, h.a);
                h.a = h.rd(0xC740);
                h.e = h.a;
                h.a = h.rd(0xC741);
                h.d = h.a;
                h.a = h.rd(0xC743);
                h.b = h.a;
            }
            loop {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.e = h.inc8(h.e);
                h.a = h.e;
                h.and(0x1F);
                h.or(h.c);
                h.e = h.a;
                h.b = h.dec8(h.b);
                if h.zero {
                    break;
                }
            }
            if pass == 1 {
                h.a = 0;
                h.wr(0xFF4F, h.a);
            }
        }
    } else {
        for pass in 0..2 {
            if pass == 1 {
                h.a = h.rd(0xC81D);
                h.test_a();
                if h.zero {
                    break;
                }
                h.a = 1;
                h.wr(0xFF4F, h.a);
                h.a = h.rd(0xC740);
                h.e = h.a;
                h.a = h.rd(0xC741);
                h.d = h.a;
                h.a = h.rd(0xC743);
                h.b = h.a;
            }
            loop {
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(h.de(), h.a);
                h.a = h.e;
                h.add(0x20);
                h.e = h.a;
                h.a = h.d;
                h.adc(0);
                h.a &= !0x04;
                h.d = h.a;
                h.b = h.dec8(h.b);
                if h.zero {
                    break;
                }
            }
            if pass == 1 {
                h.a = 0;
                h.wr(0xFF4F, h.a);
            }
        }
    }
    h.a = 0;
    h.xor(0);
    h.wr(0xC740, h.a);
    h.wr(0xC741, h.a);
}

/// `$00:$1227`: clears the pending-interrupt flags `$FF0F` and loads the
/// enable mask A into `$FFFF`. Ends with A = the mask and the flags of
/// `xor a` (zero set).
pub fn interrupt_enable(h: &mut Home) {
    h.b = h.a;
    h.a = 0;
    h.xor(0);
    h.wr(0xFF0F, h.a);
    h.a = h.b;
    h.wr(0xFFFF, h.a);
}

/// `$00:$1220`: waits for the serial transfer flag (bit 7 of `$FF02`) to
/// clear; the model assumes it already has.
pub fn serial_wait(h: &mut Home) {
    h.a = h.rd(0xFF02);
    h.bit(h.a, 7);
}

/// One staged load of `$00:$1C89`: (bank, entry, byte count or zero for the
/// compressed splash).
const SPLASH_STEPS: [[(u8, u16, u16); 3]; 4] = [
    [
        (0x10, 0x0805, 0x1000),
        (0x11, 0x0806, 0x1000),
        (0x0F, 0x0807, 0),
    ],
    [
        (0x10, 0x0808, 0x1000),
        (0x11, 0x2C00, 0x1000),
        (0x0F, 0x0809, 0),
    ],
    [
        (0x10, 0x2C01, 0x1000),
        (0x11, 0x3211, 0x1000),
        (0x0F, 0x3212, 0),
    ],
    [
        (0x10, 0x2E24, 0x1000),
        (0x11, 0x2E25, 0x1000),
        (0x0F, 0x3213, 0),
    ],
];

/// `$00:$1C89`: switches the splash picture to scene A (0-3) unless it is
/// already `$C81B`: remembers the scene, then shows the two raw tile blocks
/// and the compressed picture of that scene.
pub fn splash_scene(h: &mut Home) {
    h.set_hl(0xC81B);
    let current = h.rd(0xC81B);
    h.cp(current);
    if h.zero {
        return;
    }
    h.wr(0xC81B, h.a);
    for scene in 0..4u8 {
        h.cp(scene);
        if !h.zero {
            continue;
        }
        for (k, (bank, entry, count)) in SPLASH_STEPS[usize::from(scene)].iter().enumerate() {
            h.a = *bank;
            h.set_de(*entry);
            if k < 2 {
                h.set_bc(*count);
                splash_raw(h);
                delay_short(h);
            } else {
                splash_compressed(h);
            }
        }
        return;
    }
}

/// `$00:$1D45`: link-cable handshake teardown. In link mode (`$C86C` set)
/// enables only the serial interrupt, flags the link busy in `$C864`, waits
/// (the long `$6000` delay when `$C863` bit 1 is clear), sends `$F5`
/// (`$1DA2` — its wait depends on an interrupt, so the model records the
/// call), re-sends until the received byte is `$F5`, clears the busy flags
/// and answers `$F8` when bit 1 of `$C863` is set. Always clears `$C866`
/// and the 14 bytes at `$C842`.
pub fn link_teardown(h: &mut Home) {
    h.a = h.rd(0xC86C);
    h.test_a();
    if !h.zero {
        h.a = 8;
        interrupt_enable(h);
        h.a = h.rd(0xC864);
        h.a |= 0x80;
        h.a &= !0x40;
        h.wr(0xC864, h.a);
        h.a = h.rd(0xC863);
        h.bit(h.a, 1);
        if h.zero {
            h.set_hl(0);
            h.a = h.h;
            h.or(h.l);
        }
        h.call_out(0x1DA2);
        serial_wait(h);
        h.a = h.rd(0xFF01);
        h.cp(0xF5);
        if !h.zero {
            h.call_out(0x1DA2);
        }
        h.a = h.rd(0xC864);
        h.a &= !0x80;
        h.wr(0xC864, h.a);
        h.a = h.rd(0xC864);
        h.a &= !0x01;
        h.a &= !0x02;
        h.wr(0xC864, h.a);
        h.a = h.rd(0xC863);
        h.bit(h.a, 1);
        h.a = 0xF8;
        if !h.zero {
            serial_send(h, false);
        }
    }
    h.a = 0;
    h.xor(0);
    h.wr(0xC866, h.a);
    h.set_hl(0xC842);
    h.b = 0x0E;
    loop {
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        h.b = h.dec8(h.b);
        if h.zero {
            break;
        }
    }
}

/// `$00:$2518`: clears the party panel buffer `$C1C0` (64 bytes) — with
/// `$DC` when no party is shown (`$CA8D` zero), `$E0` otherwise — and draws
/// up to three party entries at `$C1C0`, `$C1C7`, `$C1CE`.
pub fn party_panel(h: &mut Home) {
    h.a = h.rd(0xCA8D);
    h.test_a();
    h.set_hl(0xC1C0);
    h.set_bc(0x0040);
    if h.zero {
        h.a = 0xDC;
        fill_bc(h);
        return;
    }
    h.a = 0xE0;
    fill_bc(h);
    h.a = h.rd(0xCA8D);
    h.test_a();
    if h.zero {
        return;
    }
    for (slot, at) in [(0u8, 0xC1C0u16), (1, 0xC1C7), (2, 0xC1CE)] {
        if slot > 0 {
            h.a = h.rd(0xCA8D);
            h.cp(slot);
            if h.zero {
                return;
            }
        }
        h.set_hl(at);
        h.a = slot;
        party_entry(h);
    }
}

/// `$00:$255F`: draws party entry A at HL in the panel buffer: the name tiles
/// and a level / HP readout — in the short form (`$CA3F` zero) the two
/// numbers `$CB11` and `$CB15` as window digits, otherwise the level `$CB0C`
/// and the status flag icons of `$CB0B` (bits 0, 2, 7).
pub fn party_entry(h: &mut Home) {
    h.wr(0xFFD5, h.a);
    h.a = h.rd(0xCA3F);
    h.test_a();
    if h.zero {
        let hl = h.hl();
        h.a = h.rd(0xFFD5);
        h.add(0xDA);
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
        for tile in [0xE1u8, 0xE3] {
            h.a = tile;
            h.wr(h.hl(), h.a);
            h.set_hl(h.hl().wrapping_add(1));
        }
        let cursor = h.hl();
        h.set_hl(0xCB11);
        h.a = h.rd(0xFFD5);
        record_word(h);
        h.set_hl(cursor);
        window_decimal_bc_trim_2071(h);
        h.set_hl(hl);
        h.a = h.l;
        h.add(0x20);
        h.l = h.a;
        h.a = h.h;
        h.adc(0);
        h.h = h.a;
        for tile in [0xE0u8, 0xE2, 0xE3] {
            h.a = tile;
            h.wr(h.hl(), h.a);
            h.set_hl(h.hl().wrapping_add(1));
        }
        let cursor = h.hl();
        h.set_hl(0xCB15);
        h.a = h.rd(0xFFD5);
        record_word(h);
        h.set_hl(cursor);
        window_decimal_bc_trim_2071(h);
        return;
    }
    let base = h.hl();
    h.a = h.rd(0xFFD5);
    h.add(0xDA);
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    for tile in [0xDEu8, 0xDF, 0xE4] {
        h.a = tile;
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
    }
    let cursor = h.hl();
    h.set_hl(0xCB0C);
    h.a = h.rd(0xFFD5);
    record_byte(h);
    h.set_hl(cursor);
    h.c = h.a;
    h.b = 0;
    window_decimal_bc_trim_2082(h);
    h.set_hl(base);
    h.a = h.l;
    h.add(0x21);
    h.l = h.a;
    h.a = h.h;
    h.adc(0);
    h.h = h.a;
    let cursor = h.hl();
    h.set_hl(0xCB0B);
    h.a = h.rd(0xFFD5);
    record_byte(h);
    h.b = h.a;
    h.set_hl(cursor);
    for (bit, icon, advance) in [(0u8, 0xD7u8, true), (2, 0xD8, true), (7, 0xD9, false)] {
        h.bit(h.b, bit);
        h.a = 0xE0;
        if !h.zero {
            h.a = icon;
        }
        h.wr(h.hl(), h.a);
        if advance {
            h.set_hl(h.hl().wrapping_add(2));
        }
    }
}

/// `$00:$25F1`: copies the 20x2 party panel from `$C1C0` into the background
/// map at the scroll origin, writing each tile and (in colour mode) its
/// attribute `$07`.
pub fn draw_panel(h: &mut Home) {
    h.a = h.rd(0xFFBB);
    h.and(0xF8);
    h.l = h.a;
    h.a = 0;
    h.xor(0);
    h.l = h.sla(h.l);
    h.rla_a();
    h.l = h.sla(h.l);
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
    h.a = 0;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.l;
    h.add(0);
    h.l = h.a;
    h.a = h.h;
    h.adc(2);
    h.h = h.a;
    h.h &= !0x04;
    h.set_de(0xC1C0);
    h.c = 2;
    loop {
        h.b = 0x14;
        let row = h.hl();
        loop {
            h.a = h.rd(h.de());
            vram_store(h);
            h.a = 7;
            vram_store_bank1(h);
            h.a = h.l;
            h.and(0xE0);
            let keep = h.a;
            h.a = h.l;
            h.a = h.inc8(h.a);
            h.and(0x1F);
            h.l = h.a;
            h.a = keep;
            h.or(h.l);
            h.l = h.a;
            h.set_de(h.de().wrapping_add(1));
            h.b = h.dec8(h.b);
            if h.zero {
                break;
            }
        }
        h.set_hl(row);
        h.a = h.e;
        h.add(0x0C);
        h.e = h.a;
        h.a = h.d;
        h.adc(0);
        h.d = h.a;
        let bc = h.bc();
        h.set_bc(0x0020);
        let step = h.bc();
        h.add_hl(step);
        h.a = h.h;
        h.and(3);
        h.or(0x98);
        h.h = h.a;
        h.set_bc(bc);
        h.c = h.dec8(h.c);
        if h.zero {
            break;
        }
    }
}

/// `$00:$2FF6`: HL = the word at HL + 2 * A (the offset wraps inside the low
/// byte, as `add a,a; add a,l` does).
pub fn word_table_load(h: &mut Home) {
    h.a = h.a.wrapping_add(h.a);
    h.add(h.l);
    h.l = h.a;
    h.a = 0;
    h.adc(h.h);
    h.h = h.a;
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.h = h.rd(h.hl());
    h.l = h.a;
}

/// The six table front-ends `$00:$2FDA`, `$00:$2FE1`, `$00:$2FE8`,
/// `$00:$2FEF` (and the already-native `$2FCC`, `$2FD3`): HL = the word table
/// at the given base, indexed by A through `word_table_load`.
pub const WORD_TABLE_BASES: [(u16, u16); 4] = [
    (0x2FDA, 0xDBB3),
    (0x2FE1, 0xDBD3),
    (0x2FE8, 0xDBA3),
    (0x2FEF, 0xDBC3),
];

pub fn word_table_front(h: &mut Home, which: usize) {
    h.set_hl(WORD_TABLE_BASES[which].1);
    word_table_load(h);
}

/// `$00:$2EFA`: the STAT interrupt body that clears the sprite-enable bit: waits
/// for the LCD mode bits to clear (assumed) and clears bit 1 of LCDC, then
/// jumps to the common interrupt exit `$00:$2F40` (recorded as a call).
pub fn stat_clear_obj(h: &mut Home) {
    h.a = h.rd(0xFF41);
    h.and(3);
    h.a = h.rd(0xFF40);
    h.a &= !0x02;
    h.wr(0xFF40, h.a);
    h.call_out(0x2F40);
}

/// `$00:$2F08`: the raster-scroll body for the X scroll — SCX takes the
/// per-line offset at `$C100` + LY, LYC advances by two, and past line `$80`
/// the scroll returns to `$FFB7` with LYC reset to 1.
pub fn raster_scroll_x(h: &mut Home) {
    h.a = h.rd(0xFF44);
    h.l = h.a;
    h.h = 0xC1;
    h.a = h.rd(h.hl());
    h.wr(0xFF43, h.a);
    h.a = h.rd(0xFF45);
    h.add(2);
    h.wr(0xFF45, h.a);
    h.cp(0x80);
    if !h.carry {
        h.a = h.rd(0xFFB7);
        h.wr(0xFF43, h.a);
        h.a = 1;
        h.wr(0xFF45, h.a);
    }
    h.call_out(0x2F40);
}

/// `$00:$2F24`: the same for the Y scroll (SCY from `$C100` + LY; wraps past
/// line `$81` to `$FFBB` with LYC reset to 0).
pub fn raster_scroll_y(h: &mut Home) {
    h.a = h.rd(0xFF44);
    h.l = h.a;
    h.h = 0xC1;
    h.a = h.rd(h.hl());
    h.wr(0xFF42, h.a);
    h.a = h.rd(0xFF45);
    h.add(2);
    h.wr(0xFF45, h.a);
    h.cp(0x81);
    if !h.carry {
        h.a = h.rd(0xFFBB);
        h.wr(0xFF42, h.a);
        h.a = 0;
        h.wr(0xFF45, h.a);
    }
    h.call_out(0x2F40);
}

fn party_far(h: &mut Home, value: u8) {
    h.a = value;
    h.wr(0xFFC3, h.a);
    h.a = h.rd(0xDA81);
    h.cp(0x15);
    h.set_hl(if h.zero { 0x5D00 } else { 0x5E00 });
    h.call_out(0x0010);
}

/// `$00:$3001`: refreshes the party sprite banks. Does nothing without
/// `$DA80`; when both link slots `$DB88`/`$DB89` agree (differences under 4
/// after the side mask), clears `$DD60`/`$DD62`. Otherwise far-calls bank
/// `$5F` entry 7 and then picks bank `$5C`/`$5D`/`$5E` by the scene `$DA81`;
/// scenes `$15` (when `$DB8A` is `$C5`) and `$2C` place up to three sprite
/// rows at X `$20`, `$50`, `$80` (or `$50`; `$38`, `$68`) from the party
/// flags `$DD1F`-`$DD21` and the layout `$DB75`.
pub fn party_sprites(h: &mut Home) {
    h.a = h.rd(0xDA80);
    h.test_a();
    if h.zero {
        return;
    }
    h.a = h.rd(0xC863);
    h.and(0x02);
    h.a = h.sla(h.a);
    h.b = h.a;
    h.a = h.rd(0xDB88);
    h.xor(h.b);
    h.cp(4);
    let mut differ = !h.carry;
    if !differ {
        h.a = h.rd(0xDB89);
        h.xor(h.b);
        h.cp(4);
        differ = !h.carry;
    }
    if !differ {
        h.a = 0;
        h.wr(0xDD60, h.a);
        h.a = 0;
        h.wr(0xDD62, h.a);
        return;
    }
    h.set_hl(0x5F07);
    h.call_out(0x0010);
    h.a = h.rd(0xDA81);
    h.cp(0xFF);
    if h.zero {
        return;
    }
    h.cp(0x0E);
    if h.carry {
        h.set_hl(0x5C00);
        h.call_out(0x0010);
        return;
    }
    h.cp(0x15);
    let mut layout = h.zero;
    if layout {
        h.a = h.rd(0xDB8A);
        h.cp(0xC5);
        if !h.zero {
            h.set_hl(0x5D00);
            h.call_out(0x0010);
            return;
        }
    } else {
        h.cp(0x21);
        if h.carry {
            h.set_hl(0x5D00);
            h.call_out(0x0010);
            return;
        }
        h.cp(0x2C);
        layout = h.zero;
        if !layout {
            h.set_hl(0x5E00);
            h.call_out(0x0010);
            return;
        }
    }
    h.a = h.rd(0xDB75);
    h.cp(1);
    if h.zero {
        h.a = h.rd(0xDD1F);
        h.test_a();
        if !h.zero {
            return;
        }
        party_far(h, 0x50);
        return;
    }
    h.cp(2);
    if h.zero {
        h.a = h.rd(0xDD1F);
        h.test_a();
        if h.zero {
            party_far(h, 0x38);
        }
        h.a = h.rd(0xDD20);
        h.test_a();
        if !h.zero {
            return;
        }
        party_far(h, 0x68);
        return;
    }
    for (flag, x, last) in [
        (0xDD1Fu16, 0x20u8, false),
        (0xDD20, 0x50, false),
        (0xDD21, 0x80, true),
    ] {
        h.a = h.rd(flag);
        h.test_a();
        if !h.zero {
            if last {
                return;
            }
            continue;
        }
        party_far(h, x);
    }
}

/// The sound-bank table at `$00:$3466`: (first command id, table pointer,
/// ROM bank) per bank, ended by an id of `$FF`.
pub const SOUND_BANKS: [(u8, u16, u8); 4] = [
    (0x00, 0x4001, 0x1C),
    (0x21, 0x4001, 0x1D),
    (0x37, 0x4001, 0x1E),
    (0xFF, 0xFA00, 0x40),
];

/// `$00:$337A`: marks channel `$DE23` busy — bit `$DE23` of the mask
/// `$DE28` is set.
pub fn sound_channel_mark(h: &mut Home) {
    h.a = h.rd(0xDE23);
    h.a = h.inc8(h.a);
    h.b = h.a;
    h.a = 1;
    loop {
        h.b = h.dec8(h.b);
        if h.zero {
            break;
        }
        h.a = h.a.wrapping_add(h.a);
    }
    h.b = h.a;
    h.a = h.rd(0xDE28);
    h.or(h.b);
    h.wr(0xDE28, h.a);
}

/// `$00:$3390`: when every channel in the request mask `$DE26` is marked in
/// `$DE28`, writes the volume nibble `$DE27` into the channel records
/// (`$DD84` + `$1A` per channel) of the requested channels and clears the
/// request; the mask `$DE28` ends cleared either way.
pub fn sound_volume_apply(h: &mut Home) {
    h.a = h.rd(0xDE28);
    h.set_hl(0xDE26);
    let mask = h.rd(0xDE26);
    h.and(mask);
    h.cp(mask);
    if h.zero {
        h.set_hl(0xDD84);
        h.a = h.rd(0xDE27);
        h.and(0x0F);
        h.b = h.a;
        h.a = h.rd(0xDE26);
        loop {
            h.a = h.srl(h.a);
            h.wr(0xDE28, h.a);
            if !h.carry {
                // channel not requested
            } else {
                h.a = h.rd(h.hl());
                h.and(0xF0);
                h.or(h.b);
                h.wr(h.hl(), h.a);
            }
            h.a = h.l;
            h.add(0x1A);
            h.l = h.a;
            h.a = h.h;
            h.adc(0);
            h.h = h.a;
            h.a = h.rd(0xDE28);
            h.and(h.a);
            if h.zero {
                break;
            }
        }
        h.a = 0;
        h.xor(0);
        h.wr(0xDE26, h.a);
    }
    h.a = 0;
    h.xor(0);
    h.wr(0xDE28, h.a);
}

/// `$00:$33D2`: starts the sound command `$DE24`: finds its bank in
/// `SOUND_BANKS`, reads the command's four-byte record from that bank's
/// table and installs it in the channel slot `$DD80` + the record's channel
/// byte (clearing the slot's volume mask bits in `$DE1D`, zeroing the
/// progress bytes and marking the slot), then advances `$DE24`. The entry
/// points `$00:$33C9`, `$33CC` and `$33CF` run it four, three and two times.
pub fn sound_command_start(h: &mut Home) {
    let (saved_bc, saved_de, saved_hl) = (h.bc(), h.de(), h.hl());
    h.a = h.rd(0xDE24);
    let mut entry = 0;
    while !{
        h.cp(SOUND_BANKS[entry].0);
        h.carry
    } {
        entry += 1;
    }
    h.a = h.rd(0x4000);
    let saved = h.a;
    let (first, ptr, bank) = SOUND_BANKS[entry - 1];
    h.a = bank;
    select_bank(h);
    h.set_de(ptr);
    h.a = h.rd(0xDE24);
    h.sub(first);
    h.l = h.a;
    h.h = 0;
    h.add_hl(h.hl());
    h.add_hl(h.hl());
    let de = h.de();
    h.add_hl(de);
    h.set_de(h.hl());
    h.a = h.rd(h.de());
    h.set_de(h.de().wrapping_add(1));
    h.c = h.a;
    h.b = 0;
    h.set_hl(0xDD80);
    let bc2 = h.bc();
    h.add_hl(bc2);
    h.a = h.rd(h.hl());
    h.cp(0xFF);
    if !h.zero {
        h.set_hl(h.hl().wrapping_add(1));
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_sub(1));
        h.b = 0xEE;
        h.and(3);
        if !h.zero {
            h.b = 0xDD;
            h.cp(1);
            if !h.zero {
                h.b = 0xBB;
                h.cp(2);
                if !h.zero {
                    h.b = 0x77;
                }
            }
        }
        h.a = h.rd(0xDE1D);
        h.and(h.b);
        h.wr(0xDE1D, h.a);
    }
    h.a = 0;
    h.wr(h.hl(), h.a);
    h.set_hl(h.hl().wrapping_add(1));
    for _ in 0..3 {
        h.a = h.rd(h.de());
        h.set_de(h.de().wrapping_add(1));
        h.wr(h.hl(), h.a);
        h.set_hl(h.hl().wrapping_add(1));
    }
    h.a = h.rd(0x4000);
    h.wr(h.hl(), h.a);
    let slot = h.hl();
    h.set_hl(slot.wrapping_add(5));
    h.a = 0xFF;
    h.wr(h.hl(), h.a);
    h.set_hl(slot);
    h.set_de(0x0015);
    let de = h.de();
    h.add_hl(de);
    h.a = 0;
    h.wr(h.hl(), h.a);
    h.a = saved;
    select_bank(h);
    h.a = h.rd(0xDE24);
    h.a = h.inc8(h.a);
    h.wr(0xDE24, h.a);
    h.set_hl(saved_hl);
    h.set_de(saved_de);
    h.set_bc(saved_bc);
}

/// `$00:$33C9`, `$33CC`, `$33CF`: run `sound_command_start` four, three or
/// two times (the entries are `call $33D2` chained into the body).
pub fn sound_command_start_n(h: &mut Home, times: usize) {
    for _ in 0..times {
        sound_command_start(h);
    }
}

/// Writes the first `SOUND_BANKS` bytes into `$8000`..: the oracle compares
/// them with the ROM table at `$00:$3466`.
pub fn sound_table_dump(h: &mut Home) {
    let mut at = 0x8000u16;
    for (first, ptr, bank) in SOUND_BANKS.iter().take(3) {
        for b in [*first, *ptr as u8, (*ptr >> 8) as u8, *bank] {
            h.wr(at, b);
            at += 1;
        }
    }
    h.wr(at, SOUND_BANKS[3].0);
}

/// `$00:$3A48`: the channel gate — `$DE1C` AND `$DE1F`. Returns `true` when
/// they overlap: the ROM then pops its own return address into AF (A and
/// the flags take the bytes of that address), so the *caller* returns too
/// (`call $3A48` at the head of `$3905`, `$3974`, `$3A30` and `$3A38`;
/// `return_address` is the address after that call).
pub fn sound_gate(h: &mut Home, return_address: u16) -> bool {
    h.a = h.rd(0xDE1F);
    h.b = h.a;
    h.a = h.rd(0xDE1C);
    h.and(h.b);
    if h.zero {
        return false;
    }
    // `pop af` loads A and the flags from the discarded return address.
    h.a = (return_address >> 8) as u8;
    h.zero = return_address & 0x80 != 0;
    h.carry = return_address & 0x10 != 0;
    true
}

/// `$00:$3954` / `$00:$395D` / `$00:$393C`: writes the byte in A to the
/// sound register `$FF00` + C + `$DE21` (the channel's register base). The
/// full `$393C` entry first sets bit 3 of the envelope byte when its low
/// three bits are clear, compares it with the register `$FF12`+base and only
/// writes (and then also writes `$FFF7` to base + `$14`) when it changed.
pub fn sound_reg_write(h: &mut Home) {
    h.b = h.a;
    h.a = h.rd(0xDE21);
    h.add(h.c);
    h.c = h.a;
    h.a = h.b;
    h.wr(0xFF00 + u16::from(h.c), h.a);
}

pub fn sound_envelope_write(h: &mut Home) {
    h.b = h.a;
    h.and(7);
    if h.zero {
        h.a = h.b;
        h.or(8);
        h.b = h.a;
    }
    h.a = h.rd(0xDE21);
    h.add(0x12);
    h.c = h.a;
    h.a = h.rd(0xFF00 + u16::from(h.c));
    h.cp(h.b);
    if h.zero {
        return;
    }
    h.a = h.b;
    h.wr(0xFF00 + u16::from(h.c), h.a);
    h.a = h.rd(0xFFF7);
    h.c = 0x14;
    sound_reg_write(h);
}

/// `$00:$3A30`: runs the gate, then writes envelope 0.
pub fn sound_silence(h: &mut Home) {
    if sound_gate(h, 0x3A33) {
        return;
    }
    h.a = 0;
    sound_envelope_write(h);
}

/// `$00:$3A38`: runs the gate, then clears the channel's bits (`$DE1F`) in
/// the active mask `$DE1D`.
pub fn sound_mask_clear(h: &mut Home) {
    if sound_gate(h, 0x3A3B) {
        return;
    }
    h.a = h.rd(0xDE1F);
    h.a ^= 0xFF;
    h.b = h.a;
    h.a = h.rd(0xDE1D);
    h.and(h.b);
    h.wr(0xDE1D, h.a);
}

/// `$00:$392E`: the channel's envelope step — channel mode `$DE1E` = 2 takes
/// the plain write (`$395D`), a running note (`$FFF0` non-zero) the table
/// path (`$398E`), otherwise the current volume `$FFEB` is written.
pub fn sound_volume_step(h: &mut Home) {
    h.a = h.rd(0xDE1E);
    h.cp(2);
    if h.zero {
        sound_volume_plain(h);
        return;
    }
    h.a = h.rd(0xFFF0);
    h.test_a();
    if !h.zero {
        sound_note_table(h);
        return;
    }
    h.a = h.rd(0xFFEB);
    sound_envelope_write(h);
}

/// `$00:$395D`: writes the volume `$FFEB` to the envelope register.
pub fn sound_volume_plain(h: &mut Home) {
    h.a = h.rd(0xFFEB);
    h.c = 0x12;
    sound_reg_write(h);
}

/// `$00:$3905`: the note-on step: gate, then (unless the channel mode
/// `$DE1E` is 3, a note is playing, or the flag byte `$FFE5` lacks bit 7) the
/// frequency low byte `$FFF6` plus the offset table entry `$3B83` + (the
/// octave bits of `$FFE5` | the note `$DE22`) is written to base + `$13`.
pub fn sound_note_on(h: &mut Home) {
    if sound_gate(h, 0x3908) {
        return;
    }
    h.a = h.rd(0xDE1E);
    h.cp(3);
    if h.zero {
        return;
    }
    h.a = h.rd(0xFFFB);
    h.test_a();
    if !h.zero {
        return;
    }
    h.a = h.rd(0xFFE5);
    h.bit(h.a, 7);
    if h.zero {
        return;
    }
    h.and(0x70);
    h.b = h.a;
    h.a = h.rd(0xDE22);
    h.and(0x0F);
    h.or(h.b);
    h.e = h.a;
    h.d = 0;
    h.set_hl(0x3B83);
    let de = h.de();
    h.add_hl(de);
    h.a = h.rd(0xFFF6);
    h.add(h.rd(h.hl()));
    h.c = 0x13;
    sound_reg_write(h);
}

/// `$00:$38C6`: the volume ramp: with a ramp running (`$FFF3` non-zero) and
/// the channel mode not 2, the delay `$FFF5` counts down; at zero it reloads
/// from `$FFF4` and moves the volume `$FFEB` one step (upper nibble) up
/// (bit 7 of `$FFF3` clear) or down, then writes it through
/// `sound_envelope_write`.
pub fn sound_ramp(h: &mut Home) {
    h.a = h.rd(0xDE1E);
    h.cp(2);
    if h.zero {
        return;
    }
    h.a = h.rd(0xFFF3);
    h.test_a();
    if h.zero {
        return;
    }
    h.set_hl(0xFFF5);
    let v = h.rd(0xFFF5);
    let v = h.dec8(v);
    h.wr(0xFFF5, v);
    if !h.zero {
        return;
    }
    h.a = h.rd(0xFFEB);
    h.a = h.swap(h.a);
    h.cp(0x10);
    if !h.carry {
        return;
    }
    h.and(0x0F);
    h.b = h.a;
    h.a = h.rd(0xFFF4);
    h.wr(0xFFF5, h.a);
    h.set_hl(0xFFF3);
    h.a = h.rd(0xFFF3);
    h.bit(h.a, 7);
    if h.zero {
        let v = h.rd(0xFFF3);
        let v = h.dec8(v);
        h.wr(0xFFF3, v);
        h.a = h.b;
        h.cp(0x0F);
        if h.zero {
            return;
        }
        h.a = h.rd(0xFFEB);
        h.add(0x10);
        h.wr(0xFFEB, h.a);
        sound_envelope_write(h);
    } else {
        let v = h.rd(0xFFF3);
        let v = h.inc8(v);
        h.wr(0xFFF3, v);
        h.a = h.b;
        h.test_a();
        if h.zero {
            return;
        }
        h.a = h.rd(0xFFEB);
        h.sub(0x10);
        h.wr(0xFFEB, h.a);
        sound_envelope_write(h);
    }
}

/// `$00:$3963`: with E the note index, when the volume `$FFEB` is not above
/// the swapped half-note value, stores its envelope shape bits in `$FF1C`.
fn sound_wave_level(h: &mut Home) {
    h.a = h.e;
    h.a = h.srl(h.a);
    h.add(2);
    h.a = h.swap(h.a);
    h.set_hl(0xFFEB);
    h.cp(h.rd(0xFFEB));
    if h.carry {
        return;
    }
    h.and(0x60);
    h.wr(0xFF1C, h.a);
}

/// `$00:$3974` (entered also at `$398E`): the note-length/volume table
/// update. Runs the gate; with no frequency set and the length byte clear it
/// ends by `sound_silence`; otherwise, for a running note it divides the
/// step `$FFF2` by the length `$FFF1` bit by bit into E, looks up the
/// envelope level in the ROM table at `$326E` and the volume curve at
/// `$3A83`, and writes the result (or the plain level on wave channels).
pub fn sound_note_table(h: &mut Home) {
    h.a = h.rd(0xFFF1);
    h.test_a();
    if h.zero {
        return;
    }
    h.e = 0;
    h.c = h.a;
    h.a = h.rd(0xFFF2);
    h.b = 4;
    loop {
        h.a = h.a.wrapping_add(h.a);
        h.cp(h.c);
        if !h.carry {
            h.sub(h.c);
        }
        h.carry = !h.carry;
        h.e = h.rl(h.e);
        h.b = h.dec8(h.b);
        if h.zero {
            break;
        }
    }
    h.a = h.rd(0xDE1E);
    h.cp(2);
    if h.zero {
        sound_wave_level(h);
        return;
    }
    h.a = h.rd(0xFFF0);
    h.or(h.e);
    h.e = h.a;
    h.d = 0;
    let de = h.de();
    h.a = h.rd(0xFFFC);
    h.set_de(0x326E);
    h.a = h.sla(h.a);
    h.add(h.e);
    h.e = h.a;
    h.a = 0;
    h.xor(0);
    h.adc(h.d);
    h.d = h.a;
    h.a = h.rd(h.de());
    h.l = h.a;
    h.set_de(h.de().wrapping_add(1));
    h.a = h.rd(h.de());
    h.h = h.a;
    h.set_de(de);
    h.a = h.l;
    h.sub(0x10);
    h.l = h.a;
    h.a = h.h;
    h.sbc(0);
    h.h = h.a;
    let de = h.de();
    h.add_hl(de);
    h.a = h.rd(0xFFEB);
    h.a = h.swap(h.a);
    h.e = h.a;
    h.a = h.rd(h.hl());
    h.h = h.a;
    h.and(0xF0);
    h.or(h.e);
    h.e = h.a;
    h.bit(h.h, 2);
    if h.zero {
        h.b = h.inc8(h.b);
        h.a = h.c;
        h.a = h.swap(h.a);
        h.and(0x0F);
        if !h.zero {
            h.b = h.a;
            h.bit(h.e, 3);
            let keep;
            if h.zero {
                h.b = h.sla(h.b);
                h.bit(h.e, 2);
                if h.zero {
                    h.b = h.sla(h.b);
                    h.bit(h.e, 1);
                    keep = !h.zero;
                    if !keep {
                        h.b = 0;
                    }
                } else {
                    keep = true;
                }
            } else {
                keep = true;
            }
            if keep {
                h.a = h.b;
                h.cp(8);
                if !h.carry {
                    h.b = 0;
                }
            }
        }
    }
    h.bit(h.h, 1);
    if !h.zero {
        h.a = h.b;
        if !h.zero {
            h.b = h.srl(h.b);
        }
    }
    h.a = h.h;
    h.and(0x08);
    h.or(h.b);
    h.b = h.a;
    h.bit(h.h, 0);
    if !h.zero {
        h.set_hl(0x3A83);
        let de = h.de();
        h.add_hl(de);
        h.a = h.rd(h.hl());
        h.or(h.b);
        sound_envelope_write(h);
        return;
    }
    h.c = 0x12;
    h.a = h.rd(0xDE21);
    h.add(h.c);
    h.c = h.a;
    h.a = h.rd(0xFF00 + u16::from(h.c));
    h.and(0x08);
    h.l = h.a;
    h.a = h.h;
    h.and(0x08);
    h.cp(h.l);
    if h.zero {
        return;
    }
    h.set_hl(0x3A83);
    let de = h.de();
    h.add_hl(de);
    h.a = h.rd(h.hl());
    h.or(h.b);
    sound_envelope_write(h);
}

/// `$00:$3974`: the entry — gate, then, with no frequency byte `$FFF6` and
/// no length in `$FFF7`'s low bits, silences the channel; otherwise falls to
/// the note table when mode 2 or a note is running.
pub fn sound_note_update(h: &mut Home) {
    if sound_gate(h, 0x3977) {
        return;
    }
    h.a = h.rd(0xFFF6);
    h.test_a();
    if h.zero {
        h.a = h.rd(0xFFF7);
        h.and(0x7F);
        if h.zero {
            sound_silence(h);
            return;
        }
    }
    h.a = h.rd(0xDE1E);
    h.cp(2);
    if !h.zero {
        h.a = h.rd(0xFFF0);
        h.test_a();
        if h.zero {
            return;
        }
    }
    sound_note_table(h);
}

/// `$00:$3C03`: loads wave pattern number `$FFED` into wave RAM unless it is
/// already the loaded one (`$DE2B`): turns the wave channel off (`$FF1A`),
/// then falls into the copy at `$3C13` with D = 0 and E = pattern * 16.
pub fn wave_load(h: &mut Home) {
    h.a = h.rd(0xDE2B);
    h.b = h.a;
    h.a = h.rd(0xFFED);
    h.cp(h.b);
    if h.zero {
        return;
    }
    h.wr(0xDE2B, h.a);
    h.e = h.a;
    h.e = h.swap(h.e);
    h.xor(h.a);
    h.wr(0xFF1A, h.a);
    h.d = h.a;
    wave_copy_tail(h);
}

/// `$00:$3C13` (mid-instruction entry into `$3C03`'s `ldh [$1A],a`): D is
/// first loaded from `[DE]`, then the 16 bytes at `$316E` + DE go to wave RAM.
pub fn wave_copy(h: &mut Home) {
    h.a = h.rd(h.de());
    h.d = h.a;
    wave_copy_tail(h);
}

fn wave_copy_tail(h: &mut Home) {
    h.set_hl(0x316E);
    let de = h.de();
    h.add_hl(de);
    h.set_de(0xFF30);
    h.b = 0x10;
    loop {
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.wr(h.de(), h.a);
        h.set_de(h.de().wrapping_add(1));
        h.b = h.dec8(h.b);
        if h.zero {
            break;
        }
    }
}

/// `$00:$3CA7`: reloads wave RAM through `$3C13`, takes bit 7 of the byte
/// HL then points at (rotated into bit 0), and hands `[$C9C1]` * 2 plus that
/// bit to `rst $28`; after it returns, `rst $20` with D = `$CC`. Both RST
/// targets are outside calls for the oracle (`$0028` lies inside the far-call
/// routine, so the ROM's own use of it is not a plain subroutine).
pub fn wave_select(h: &mut Home) {
    let saved = h.hl();
    wave_copy(h);
    h.a = h.rd(h.hl());
    h.and(0x80);
    h.rlca();
    h.b = h.a;
    h.set_hl(saved);
    h.a = h.rd(0xC9C1);
    h.add(h.a);
    h.add(h.b);
    h.call_out(0x0028);
    h.a = h.rd(h.hl());
    h.d = 0xCC;
    h.call_out(0x0020);
}

/// `$00:$3F66`: `call $093D`, then `wave_select` with HL = `$3E01`; when
/// `$093D` returned NZ it ends there, otherwise it advances `[$CD90]`
/// (`$3CE8`) and returns A = 0.
pub fn wave_select_step(h: &mut Home) {
    h.call_out(0x093D);
    let (a, z, c) = (h.a, h.zero, h.carry);
    h.set_hl(0x3E01);
    wave_select(h);
    h.a = a;
    h.zero = z;
    h.carry = c;
    if !h.zero {
        return;
    }
    h.set_hl(0xCD90);
    let v = h.rd(0xCD90);
    let v = h.inc8(v);
    h.wr(0xCD90, v);
    h.xor(h.a);
}

/// `$00:$3EC9` (the data bytes `77 3F` precede the entry at `$3ECB`): runs
/// `wave_select_step`; on Z clears `[$CCB7]` and continues at `$091E` with
/// HL = `$3ED9`.
pub fn wave_select_finish(h: &mut Home) {
    wave_select_step(h);
    if !h.zero {
        return;
    }
    h.xor(h.a);
    h.wr(0xCCB7, h.a);
    h.set_hl(0x3ED9);
    h.call_out(0x091E);
}

/// Interrupt vectors. `$00:$0048` (LCD STAT) and `$00:$0058` (serial) jump
/// to the handlers at `$2EEA` / `$2EDD`; `$00:$0050` (timer) and `$00:$0060`
/// (joypad) are a bare `reti`. Each is also run from its vector address on
/// ROM by the oracle specs for each vector.
pub fn isr_stat(h: &mut Home) {
    h.call_out(0x2EEA);
}

pub fn isr_timer(_h: &mut Home) {}

pub fn isr_serial(h: &mut Home) {
    h.call_out(0x2EDD);
}

pub fn isr_joypad(_h: &mut Home) {}

/// The register frame an interrupt entry has pushed (`push af/bc/de/hl`)
/// when `isr_frame` starts: the oracle preloads the ROM stack with these.
pub const ISR_AF: u16 = 0x5B90;
pub const ISR_BC: u16 = 0x3C4D;
pub const ISR_DE: u16 = 0x7E2F;
pub const ISR_HL: u16 = 0x9A15;

fn pop_frame(h: &mut Home) {
    h.set_hl(ISR_HL);
    h.set_de(ISR_DE);
    h.set_bc(ISR_BC);
    h.a = (ISR_AF >> 8) as u8;
    h.zero = ISR_AF & 0x80 != 0;
    h.carry = ISR_AF & 0x10 != 0;
}

/// `$00:$00C2`: copies the staged video registers at `$C991`.. into the
/// scroll, window, palette and LYC registers (`$FF42`, `$FF43`, `$FF4A`,
/// `$FF4B`, `$FF47`-`$FF49`, `$FF45`), latches `$DDC1` into `$DDC0` and the
/// staged LCDC `$C990` into `$FF40`; a non-zero `$DDC7` continues at `$1214`.
pub fn video_latch(h: &mut Home) {
    h.set_hl(0xC991);
    for reg in [0xFF42u16, 0xFF43, 0xFF4A, 0xFF4B, 0xFF47, 0xFF48, 0xFF49] {
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.wr(reg, h.a);
    }
    h.a = h.rd(h.hl());
    h.wr(0xFF45, h.a);
    h.a = h.rd(0xDDC1);
    h.wr(0xDDC0, h.a);
    h.a = h.rd(0xC990);
    h.wr(0xFF40, h.a);
    h.a = h.rd(0xDDC7);
    h.test_a();
    if h.zero {
        return;
    }
    h.call_out(0x1214);
}

/// `$00:$047E`: the per-frame script-cursor tick. With the cursor active
/// (`$C86C`) it advances the 16-bit counter `$C8C8`; a carry into the high
/// byte hands over to `$015A`; otherwise, unless bit 1 of `$C863` or `$C8A2`
/// is set, it falls into the fetch at `$04A6`.
pub fn script_tick(h: &mut Home) {
    h.a = h.rd(0xC86C);
    h.test_a();
    if h.zero {
        return;
    }
    h.a = h.rd(0xC8C8);
    h.add(1);
    h.wr(0xC8C8, h.a);
    h.a = h.rd(0xC8C9);
    h.adc(0);
    h.wr(0xC8C9, h.a);
    h.a = h.rd(0xC8C9);
    h.test_a();
    if !h.zero {
        h.call_out(0x015A);
        return;
    }
    h.a = h.rd(0xC863);
    h.bit(h.a, 1);
    if !h.zero {
        return;
    }
    h.a = h.rd(0xC8A2);
    h.bit(h.a, 1);
    if !h.zero {
        return;
    }
    script_fetch(h);
}

/// `$00:$04A6`: stages the cursor position `$C842`/`$C843` into
/// `$C84E`/`$C84F`, then fetches the next script byte (see
/// `script_fetch_store`).
pub fn script_fetch(h: &mut Home) {
    h.a = h.rd(0xC842);
    script_fetch_store(h);
}

/// `$00:$04A7`, entered in the middle of the `ld a,[$C842]` operand: the
/// bytes decode as `ld b,d; ret z`, and fall into the store at `$04A9`.
pub fn script_fetch_b(h: &mut Home) {
    h.b = h.d;
    if h.zero {
        return;
    }
    script_fetch_store(h);
}

fn script_fetch_store(h: &mut Home) {
    h.wr(0xC84E, h.a);
    h.a = h.rd(0xC843);
    h.wr(0xC84F, h.a);
    h.call_out(0x12EE);
    h.a = h.rd(0xC873);
    h.cp(0xFF);
    if !h.zero {
        h.a = 0;
        h.wr(0xC866, h.a);
        h.a = h.rd(0xC873);
        h.call_out(0x126B);
        return;
    }
    h.set_hl(0xC871);
    h.a = h.rd(h.hl());
    h.set_hl(h.hl().wrapping_add(1));
    h.or(h.rd(h.hl()));
    if h.zero {
        h.a = 0;
        h.wr(0xC866, h.a);
        h.a = 0xF0;
        h.call_out(0x126B);
        return;
    }
    h.a = h.rd(0xC874);
    h.l = h.a;
    h.a = h.rd(0xC875);
    h.h = h.a;
    let hl = h.hl();
    h.a = h.rd(0xC874);
    h.add(1);
    h.wr(0xC874, h.a);
    h.a = h.rd(0xC875);
    h.adc(0);
    h.wr(0xC875, h.a);
    h.set_hl(hl);
    h.a = 0;
    h.wr(0xC866, h.a);
    script_emit(h);
}

/// `$00:$04ED`: hands the byte at HL to `$126B`.
pub fn script_emit(h: &mut Home) {
    h.a = h.rd(h.hl());
    h.call_out(0x126B);
}

/// `$00:$056E`: the screen shake. `$C8B1` / `$C8B2` count down; each step
/// offsets SCY (`$FF42`) / SCX (`$FF43`) by a triangle wave of the counter,
/// `(c & 7 or c & 7 ^ 7) - 4` with C = counter * 2.
pub fn screen_shake(h: &mut Home) {
    for (counter, reg) in [(0xC8B1u16, 0xFF42u16), (0xC8B2, 0xFF43)] {
        h.a = h.rd(counter);
        h.test_a();
        if h.zero {
            continue;
        }
        h.a = h.a.wrapping_sub(1);
        h.wr(counter, h.a);
        h.a = h.rd(reg);
        h.b = h.a;
        h.a = h.rd(counter);
        h.add(h.a);
        h.c = h.a;
        h.and(7);
        h.bit(h.c, 3);
        if h.zero {
            h.xor(7);
        }
        h.sub(4);
        h.add(h.b);
        h.wr(reg, h.a);
    }
}

/// `$00:$05AD`: with `$C8A3` set, calls `$143C`.
pub fn effect_tick(h: &mut Home) {
    h.a = h.rd(0xC8A3);
    h.test_a();
    if h.zero {
        return;
    }
    h.call_out(0x143C);
}

/// `$00:$062F`: the prologue of the window redraw: reads the current bank
/// byte, selects bank `$C824` (`$2100`) and its upper bits (`$4100`), then
/// continues at `$0641` (not ported here).
pub fn window_prologue(h: &mut Home) {
    h.a = h.rd(0x4000);
    h.a = h.rd(0xC824);
    h.wr(0x2100, h.a);
    h.a = h.swap(h.a);
    h.rra();
    h.and(3);
    h.wr(0x4100, h.a);
    h.call_out(0x0641);
}

/// `$00:$0066` (also `$0071`-`$00BD`): the frame body. VBlank off in LCDC
/// (`$FF40` bits 0 and 1 cleared), the frame counter `$DDC2` advances, and
/// with `$C984` clear it runs the DMA and sprite build (`$FF90`, `$0EF7`)
/// and then falls into the block at `$0081`; otherwise it latches the
/// video registers, re-enables the saved interrupt mask `$C999`, runs the
/// script emit `$04ED`, restores the interrupt frame and ends with the fetch
/// at `$04A7`.
pub fn isr_frame(h: &mut Home) {
    h.set_hl(0xFF40);
    let v = h.rd(0xFF40) & !3;
    h.wr(0xFF40, v);
    h.set_hl(0xDDC2);
    let v = h.rd(0xDDC2);
    let v = h.inc8(v);
    h.wr(0xDDC2, v);
    h.a = h.rd(0xC984);
    h.test_a();
    if h.zero {
        h.a = h.inc8(h.a);
        h.wr(0xC984, h.a);
        h.call_out(0xFF90);
        h.call_out(0x0EF7);
        h.call_out(0x0081);
        return;
    }
    video_latch(h);
    h.xor(h.a);
    h.wr(0xFF0F, h.a);
    h.a = h.rd(0xC999);
    h.wr(0xFFFF, h.a);
    script_emit(h);
    pop_frame(h);
    script_fetch_b(h);
}

/// `$00:$0EE3`: builds the OAM entries for a sprite list at HL into the
/// buffer at DE. Entries are `y, x, tile, attr` and end with a `$80` y byte;
/// bit 5 of `$FFCA` (the horizontal flip flag) selects the mirrored loop at
/// `$0F63`, otherwise the plain loop at `$0EE9` runs. An entry is dropped
/// (HL advances, the half-written OAM bytes are cleared) when its screen
/// position leaves the visible window or fails the `$FFD3` screen-region
/// test (`$0F02`-`$0F1D`) or `sprite_tile_cmp`; the sprite counter `$FFCB`
/// counts kept entries and the build ends when it reaches `$28`.
/// The loop body is the one cited at `$0EF7` (its first stored byte).
pub fn oam_build(h: &mut Home) {
    h.a = h.rd(0xFFCA);
    h.and(0x20);
    oam_loop(h, !h.zero);
}

fn oam_loop(h: &mut Home, mirrored: bool) {
    loop {
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.cp(0x80);
        if h.zero {
            return;
        }
        h.c = h.a;
        h.b = 0;
        h.rlca();
        if h.carry {
            h.b = h.dec8(h.b);
        }
        h.a = h.rd(0xFFCD);
        h.add(h.c);
        h.c = h.a;
        h.a = h.rd(0xFFCE);
        h.adc(h.b);
        let mut keep = h.zero;
        if keep {
            h.a = h.c;
            h.cp(0xA8);
            keep = h.carry;
        }
        if keep {
            h.a = h.rd(0xFFD3);
            h.test_a();
            if !h.zero {
                h.cp(1);
                if h.zero {
                    h.a = h.c;
                    h.cp(0x34);
                    keep = !h.carry;
                } else {
                    h.cp(2);
                    if h.zero {
                        h.a = h.c;
                        h.cp(0x71);
                        keep = h.carry;
                    }
                }
            }
        }
        if !keep {
            h.set_hl(h.hl().wrapping_add(3));
            continue;
        }
        h.a = h.c;
        h.wr(h.de(), h.a);
        h.e = h.inc8(h.e);
        h.a = h.rd(h.hl());
        h.set_hl(h.hl().wrapping_add(1));
        h.c = h.a;
        h.b = 0;
        h.rlca();
        if h.carry {
            h.b = h.dec8(h.b);
        }
        if mirrored {
            h.a = h.rd(0xFFD1);
            h.sub(h.c);
            h.c = h.a;
            h.a = h.rd(0xFFD2);
            h.sbc(h.b);
        } else {
            h.a = h.rd(0xFFCF);
            h.add(h.c);
            h.c = h.a;
            h.a = h.rd(0xFFD0);
            h.adc(h.b);
        }
        let mut ok = false;
        if h.zero {
            h.a = h.c;
            h.cp(0xB8);
            ok = h.carry;
        }
        if ok {
            h.a = h.c;
            h.wr(h.de(), h.a);
            sprite_tile_cmp(h);
            if !h.carry {
                oam_drop(h);
                continue;
            }
            h.e = h.inc8(h.e);
            h.a = h.rd(0xFFC9);
            h.b = h.a;
            h.a = h.rd(h.hl());
            h.set_hl(h.hl().wrapping_add(1));
            h.add(h.b);
            h.wr(h.de(), h.a);
            h.e = h.inc8(h.e);
            h.a = h.rd(0xFFCA);
            h.xor(h.rd(h.hl()));
            h.set_hl(h.hl().wrapping_add(1));
            h.wr(h.de(), h.a);
            h.e = h.inc8(h.e);
            h.a = h.rd(0xFFCB);
            h.a = h.a.wrapping_add(1);
            h.wr(0xFFCB, h.a);
            h.cp(0x28);
            if h.zero {
                return;
            }
        } else {
            oam_drop(h);
        }
    }
}

/// `$00:$0F3D` / `$00:$0FB7`: drops the entry being built — skips its tile
/// and attribute bytes, steps DE back and clears the y byte stored there.
fn oam_drop(h: &mut Home) {
    h.set_hl(h.hl().wrapping_add(2));
    h.e = h.dec8(h.e);
    h.xor(h.a);
    h.wr(h.de(), h.a);
}

/// `$00:$35EA`: the sound engine's per-channel command interpreter. The
/// stream position is the 16-bit word index in `$FFE4`/`$FFFD` (doubled and
/// added to the table base `$FFE6`/`$FFE7`); it reads one command at a time
/// until a note (`$00`-`$9F`) has been played or the stream ends (`$FF`).
///
/// Commands: `$A0` set the volume nibble, `$A1` set the wave/pattern (wave
/// channel loads `$316E` + 16 * n into wave RAM), `$A2` duty / envelope,
/// `$A3` vibrato, `$A5` swap the mask, `$A6` master volume, `$A7` play the
/// operand as a note index, `$A8` the sound table select, `$AE`/`$AF` the
/// flag nibbles of `$FFE9`, `$B0`-`$BF` the two loop counters
/// (`$FFEE`/`$FFEF`), `$C0`-`$CF` the swap-nibble length, `$D0`-`$EF` the
/// ramp steps, `$FD` marks the loop start, `$FC` jumps, `$FF` ends the
/// channel. The note path (`$37EE`..`$38B7`) looks the pitch up in the
/// table at `$3A53` (or the noise table at `$37C5`) and writes the channel
/// registers through the helpers above.
///
/// Every label of the ROM routine is a state of the loop below, so the
/// control flow — including the `jp $35EA` re-entries — is the ROM's.
pub fn sound_interpret(h: &mut Home) {
    let mut pc: u16 = 0x35EA;
    loop {
        match pc {
            0x35EA => {
                h.a = h.rd(0xFFE4);
                h.l = h.a;
                h.a = h.rd(0xFFFD);
                h.h = h.a;
                let hl = h.hl();
                h.add_hl(hl);
                h.a = h.rd(0xFFE6);
                h.e = h.a;
                h.a = h.rd(0xFFE7);
                h.d = h.a;
                let de = h.de();
                h.add_hl(de);
                pc = 0x35F8;
            }
            0x35F8 => {
                h.a = h.rd(0xFFE4);
                h.add(1);
                h.wr(0xFFE4, h.a);
                h.a = h.rd(0xFFFD);
                h.adc(0);
                h.wr(0xFFFD, h.a);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(0xD0);
                if !h.carry {
                    pc = 0x3630;
                    continue;
                }
                h.cp(0xB0);
                if !h.carry {
                    pc = 0x366E;
                    continue;
                }
                h.cp(0xA0);
                pc = if h.carry { 0x37EE } else { 0x36CB };
            }
            0x3615 => {
                h.cp(0xFD);
                if !h.zero {
                    pc = 0x3624;
                    continue;
                }
                h.a = h.rd(0xFFE4);
                h.wr(0xFFF8, h.a);
                h.a = h.rd(0xFFFD);
                h.wr(0xFFFE, h.a);
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x35F8;
            }
            0x3624 => {
                h.cp(0xFF);
                if !h.zero {
                    h.set_hl(h.hl().wrapping_add(1));
                    pc = 0x35F8;
                    continue;
                }
                h.wr(0xFFE4, h.a);
                h.wr(0xFFFD, h.a);
                sound_mask_clear(h);
                return;
            }
            0x3630 => {
                h.cp(0xF0);
                if !h.carry {
                    pc = 0x3615;
                    continue;
                }
                h.cp(0xE0);
                if !h.carry {
                    h.and(0x0F);
                    h.a = !h.a;
                    h.a = h.inc8(h.a);
                } else {
                    h.and(0x0F);
                }
                h.b = h.a;
                h.a = h.rd(0xDE1E);
                h.cp(2);
                if !h.zero {
                    h.a = h.b;
                    h.wr(0xFFF3, h.a);
                    h.a = h.rd(h.hl());
                    h.wr(0xFFF4, h.a);
                    h.wr(0xFFF5, h.a);
                }
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x35F8;
            }
            0x3653 => {
                h.and(0x0F);
                h.b = h.a;
                h.a = h.rd(0xDE1E);
                h.cp(2);
                if !h.zero {
                    h.a = h.rd(0xFFEB);
                    h.and(0x0F);
                    if h.zero {
                        h.a = h.rd(h.hl());
                        h.wr(0xFFF1, h.a);
                        h.a = h.b;
                        h.a = h.swap(h.a);
                        h.wr(0xFFF0, h.a);
                    }
                }
                h.set_hl(h.hl().wrapping_add(1));
                pc = 0x35F8;
            }
            0x366E => {
                h.cp(0xC0);
                if !h.carry {
                    pc = 0x3653;
                    continue;
                }
                h.and(0x0F);
                if h.zero {
                    pc = 0x3699;
                    continue;
                }
                h.e = h.a;
                h.a = h.rd(h.hl());
                h.test_a();
                if h.zero {
                    h.a = h.rd(0xFFEE);
                    h.a = h.dec8(h.a);
                    h.wr(0xFFEE, h.a);
                    if h.zero {
                        pc = 0x35EA;
                        continue;
                    }
                    h.bit(h.a, 7);
                    if h.zero {
                        pc = 0x3699;
                        continue;
                    }
                    h.a = h.e;
                    h.wr(0xFFEE, h.a);
                } else {
                    h.a = h.rd(0xFFEF);
                    h.a = h.dec8(h.a);
                    h.wr(0xFFEF, h.a);
                    if h.zero {
                        h.a = h.rd(0xFFE4);
                        h.add(1);
                        h.wr(0xFFE4, h.a);
                        pc = 0x35EA;
                        continue;
                    }
                    h.bit(h.a, 7);
                    if h.zero {
                        pc = 0x3699;
                        continue;
                    }
                    h.a = h.e;
                    h.wr(0xFFEF, h.a);
                }
                pc = 0x3699;
            }
            0x3699 => {
                h.a = h.rd(h.hl());
                h.cp(0xFC);
                if h.zero {
                    h.set_hl(h.hl().wrapping_add(1));
                    h.a = h.rd(h.hl());
                    h.set_hl(h.hl().wrapping_add(1));
                    h.wr(0xFFE4, h.a);
                    h.a = h.rd(h.hl());
                    h.wr(0xFFFD, h.a);
                } else {
                    h.a = h.rd(0xFFF8);
                    h.wr(0xFFE4, h.a);
                    h.a = h.rd(0xFFFE);
                    h.wr(0xFFFD, h.a);
                }
                pc = 0x35EA;
            }
            0x36CB => {
                h.cp(0xA0);
                if !h.zero {
                    pc = 0x36E5;
                    continue;
                }
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.a = h.swap(h.a);
                h.wr(0xFFEB, h.a);
                h.a = h.rd(0xDE1F);
                h.b = h.a;
                h.a = h.rd(0xDE1C);
                h.and(h.b);
                if h.zero {
                    sound_envelope_write(h);
                }
                pc = 0x35F8;
            }
            0x36E5 => {
                h.cp(0xA1);
                if !h.zero {
                    pc = 0x3725;
                    continue;
                }
                h.a = h.rd(0xDE1E);
                h.cp(2);
                if !h.zero {
                    h.a = h.rd(h.hl());
                    h.set_hl(h.hl().wrapping_add(1));
                    h.wr(0xFFED, h.a);
                    pc = 0x35F8;
                    continue;
                }
                h.xor(h.a);
                h.wr(0xFF1A, h.a);
                h.d = h.a;
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.e = h.a;
                h.wr(0xFFED, h.a);
                h.a = h.rd(0xDE1F);
                h.b = h.a;
                h.a = h.rd(0xDE1C);
                h.and(h.b);
                if h.zero {
                    let saved = h.hl();
                    h.a = h.e;
                    h.wr(0xDE2B, h.a);
                    h.e = h.swap(h.e);
                    h.set_hl(0x316E);
                    let de = h.de();
                    h.add_hl(de);
                    h.set_de(0xFF30);
                    h.b = 0x10;
                    loop {
                        h.a = h.rd(h.hl());
                        h.set_hl(h.hl().wrapping_add(1));
                        h.wr(h.de(), h.a);
                        h.set_de(h.de().wrapping_add(1));
                        h.b = h.dec8(h.b);
                        if h.zero {
                            break;
                        }
                    }
                    h.set_hl(saved);
                }
                pc = 0x35F8;
            }
            0x3725 => {
                h.cp(0xA2);
                if !h.zero {
                    pc = 0x3746;
                    continue;
                }
                h.a = h.rd(0xDE1E);
                h.cp(2);
                if h.zero {
                    h.a = h.rd(h.hl());
                    h.set_hl(h.hl().wrapping_add(1));
                    h.wr(0xFFF1, h.a);
                } else {
                    h.a = h.rd(h.hl());
                    h.set_hl(h.hl().wrapping_add(1));
                    h.rrca();
                    h.rrca();
                    h.and(0xC0);
                    h.d = h.a;
                    h.a = h.rd(0xFFE9);
                    h.and(0x3F);
                    h.or(h.d);
                    h.wr(0xFFE9, h.a);
                }
                pc = 0x35F8;
            }
            0x3746 => {
                h.cp(0xA3);
                if !h.zero {
                    pc = 0x376D;
                    continue;
                }
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.bit(h.a, 7);
                if h.zero {
                    h.b = h.a;
                    h.and(0x0F);
                    h.add(h.a);
                    h.wr(0xFFFA, h.a);
                    h.wr(0xFFFB, h.a);
                    h.a = h.b;
                    h.and(0x70);
                    h.e = h.a;
                    h.a = h.rd(0xFFE5);
                    h.and(0x0F);
                    h.or(h.e);
                    h.or(0x80);
                } else {
                    h.a = h.rd(0xFFE5);
                    h.and(0x0F);
                }
                h.wr(0xFFE5, h.a);
                pc = 0x35F8;
            }
            0x376D => {
                h.cp(0xA5);
                if !h.zero {
                    pc = 0x377F;
                    continue;
                }
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.cp(1);
                if h.zero {
                    h.a = h.rd(0xFFF9);
                    h.a = h.swap(h.a);
                }
                h.wr(0xFFF9, h.a);
                pc = 0x35F8;
            }
            0x377F => {
                h.cp(0xA6);
                if !h.zero {
                    pc = 0x3789;
                    continue;
                }
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFF24, h.a);
                pc = 0x35F8;
            }
            0x3789 => {
                h.cp(0xA7);
                if !h.zero {
                    pc = 0x3793;
                    continue;
                }
                h.a = h.rd(h.hl());
                h.wr(0xFFEC, h.a);
                pc = 0x38A5;
            }
            0x3793 => {
                h.cp(0xA8);
                if !h.zero {
                    pc = 0x379D;
                    continue;
                }
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.wr(0xFFFC, h.a);
                pc = 0x35F8;
            }
            0x379D => {
                h.cp(0xAE);
                if !h.zero {
                    pc = 0x37AF;
                    continue;
                }
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.and(0x10);
                h.b = h.a;
                h.a = h.rd(0xFFE9);
                h.and(0xEF);
                h.or(h.b);
                h.wr(0xFFE9, h.a);
                pc = 0x35F8;
            }
            0x37AF => {
                h.cp(0xAF);
                if h.zero {
                    h.a = h.rd(h.hl());
                    h.set_hl(h.hl().wrapping_add(1));
                    h.and(0x0F);
                    h.b = h.a;
                    h.a = h.rd(0xFFE9);
                    h.and(0xF0);
                    h.or(h.b);
                    h.wr(0xFFE9, h.a);
                } else {
                    h.set_hl(h.hl().wrapping_add(1));
                }
                pc = 0x35F8;
            }
            0x37D5 => {
                h.xor(h.a);
                h.wr(0xFFF6, h.a);
                h.a = 0x80;
                h.wr(0xFFF7, h.a);
                h.a = h.rd(0xDE1E);
                h.cp(2);
                if !h.zero {
                    sound_silence(h);
                    return;
                }
                if sound_gate(h, 0x37EA) {
                    return;
                }
                h.xor(h.a);
                h.wr(0xFF1A, h.a);
                return;
            }
            0x37EE => {
                h.b = h.a;
                h.a = h.rd(h.hl());
                h.wr(0xFFEC, h.a);
                h.a = h.rd(0xDE1E);
                h.cp(3);
                if !h.zero {
                    pc = 0x3815;
                    continue;
                }
                h.a = h.b;
                h.cp(0x1F);
                if h.zero {
                    pc = 0x37D5;
                    continue;
                }
                h.cp(0x10);
                if !h.carry {
                    h.l = h.a;
                    h.h = 0;
                } else {
                    h.set_hl(0x37C5);
                    h.add(h.l);
                    h.l = h.a;
                    h.a = h.h;
                    h.adc(0);
                    h.h = h.a;
                    h.l = h.rd(h.hl());
                    h.h = 0;
                }
                pc = 0x3848;
            }
            0x3815 => {
                h.a = h.b;
                h.and(0x0F);
                h.cp(0x0C);
                if !h.carry {
                    pc = 0x37D5;
                    continue;
                }
                h.add(h.a);
                h.e = h.a;
                h.a = h.rd(0xFFE9);
                h.and(0x10);
                if !h.zero {
                    h.a = h.e;
                    h.add(0x18);
                    h.e = h.a;
                }
                h.d = 0;
                h.set_hl(0x3A53);
                let de = h.de();
                h.add_hl(de);
                h.a = h.rd(h.hl());
                h.set_hl(h.hl().wrapping_add(1));
                h.h = h.rd(h.hl());
                h.l = h.a;
                h.a = h.b;
                h.a = h.swap(h.a);
                h.and(0x0F);
                if !h.zero {
                    h.b = h.a;
                    loop {
                        h.h = h.srl(h.h);
                        h.l = h.rr(h.l);
                        h.b = h.dec8(h.b);
                        if h.zero {
                            break;
                        }
                    }
                }
                h.a = 0;
                h.sub(h.l);
                h.l = h.a;
                h.a = 8;
                h.sbc(h.h);
                h.h = h.a;
                pc = 0x3848;
            }
            0x3848 => {
                h.xor(h.a);
                h.wr(0xFFF2, h.a);
                if sound_gate(h, 0x384E) {
                    return;
                }
                h.a = h.rd(0xDE1E);
                h.cp(2);
                if h.zero {
                    wave_load(h);
                    h.a = 0x80;
                    h.wr(0xFF1A, h.a);
                }
                let saved = h.hl();
                sound_volume_step(h);
                h.set_hl(saved);
                h.a = h.rd(0xDE1E);
                h.test_a();
                h.a = h.rd(0xFFED);
                h.c = 0x10;
                if h.zero {
                    sound_reg_write(h);
                }
                h.a = h.l;
                h.c = 0x13;
                sound_reg_write(h);
                h.a = h.l;
                h.cp(2);
                if h.carry {
                    h.a = 2;
                } else {
                    h.cp(0xFE);
                    if !h.carry {
                        h.a = 0xFD;
                    }
                }
                h.wr(0xFFF6, h.a);
                h.a = h.rd(0xDE1E);
                h.cp(2);
                if h.zero {
                    h.xor(h.a);
                    h.wr(0xFF1B, h.a);
                    h.a = h.rd(0xFF26);
                    h.and(4);
                    if !h.zero {
                        h.a = h.h;
                        h.and(7);
                        pc = 0x389E;
                        continue;
                    }
                    pc = 0x3899;
                    continue;
                }
                // `cp $02; jr nc` after the zero test: only A < 2 falls through
                h.cp(2);
                if h.carry {
                    h.a = h.rd(0xFFE9);
                    h.and(0xC0);
                    h.or(0x3F);
                    h.c = 0x11;
                    sound_reg_write(h);
                }
                pc = 0x3899;
            }
            0x3899 => {
                h.a = h.h;
                h.and(7);
                h.or(0x80);
                pc = 0x389E;
            }
            0x389E => {
                h.wr(0xFFF7, h.a);
                h.c = 0x14;
                sound_reg_write(h);
                pc = 0x38A5;
            }
            0x38A5 => {
                h.a = h.rd(0xDE20);
                h.b = h.a;
                h.a = !h.a;
                h.c = h.a;
                h.a = h.rd(0xFFF9);
                h.and(h.b);
                h.b = h.a;
                h.a = h.rd(0xDE1D);
                h.and(h.c);
                h.or(h.b);
                h.wr(0xDE1D, h.a);
                return;
            }
            _ => unreachable!("sound interpreter label {pc:04X}"),
        }
    }
}

/// Name-to-routine table the oracle probe drives.
pub fn dispatch(name: &str, h: &mut Home) -> bool {
    match name {
        "mul_a_c" => mul_a_c(h),
        "slot_lookup" => slot_lookup(h),
        "sound_interpret" => sound_interpret(h),
        "oam_build" => oam_build(h),
        "isr_stat" => isr_stat(h),
        "isr_timer" => isr_timer(h),
        "isr_serial" => isr_serial(h),
        "isr_joypad" => isr_joypad(h),
        "video_latch" => video_latch(h),
        "script_tick" => script_tick(h),
        "script_fetch" => script_fetch(h),
        "script_fetch_b" => script_fetch_b(h),
        "script_emit" => script_emit(h),
        "screen_shake" => screen_shake(h),
        "effect_tick" => effect_tick(h),
        "window_prologue" => window_prologue(h),
        "isr_frame" => isr_frame(h),
        "wave_load" => wave_load(h),
        "wave_copy" => wave_copy(h),
        "wave_select" => wave_select(h),
        "wave_select_step" => wave_select_step(h),
        "wave_select_finish" => wave_select_finish(h),
        "sound_reg_write" => sound_reg_write(h),
        "sound_envelope_write" => sound_envelope_write(h),
        "sound_silence" => sound_silence(h),
        "sound_mask_clear" => sound_mask_clear(h),
        "sound_volume_step" => sound_volume_step(h),
        "sound_volume_plain" => sound_volume_plain(h),
        "sound_note_on" => sound_note_on(h),
        "sound_ramp" => sound_ramp(h),
        "sound_note_table" => sound_note_table(h),
        "sound_note_update" => sound_note_update(h),
        "sound_channel_mark" => sound_channel_mark(h),
        "sound_volume_apply" => sound_volume_apply(h),
        "sound_command_start" => sound_command_start(h),
        "sound_table_dump" => sound_table_dump(h),
        _ if name.starts_with("sound_command_start_n:") => {
            sound_command_start_n(h, name[22..].parse().unwrap())
        }
        "word_table_load" => word_table_load(h),
        "stat_clear_obj" => stat_clear_obj(h),
        "raster_scroll_x" => raster_scroll_x(h),
        "raster_scroll_y" => raster_scroll_y(h),
        "party_sprites" => party_sprites(h),
        _ if name.starts_with("word_table_front:") => {
            word_table_front(h, name[17..].parse().unwrap())
        }
        "interrupt_enable" => interrupt_enable(h),
        "serial_wait" => serial_wait(h),
        "splash_scene" => splash_scene(h),
        "link_teardown" => link_teardown(h),
        "joypad_read" => joypad_read(h),
        "splash_compressed" => splash_compressed(h),
        "splash_raw" => splash_raw(h),
        "link_send_f5" => link_send_f5(h),
        "fade_reset" => fade_reset(h),
        "fade_save_palettes" => fade_save_palettes(h),
        "vram_queue_flush" => vram_queue_flush(h),
        "packet_queue_reset" => packet_queue_reset(h),
        "packet_fill" => packet_fill(h),
        "packet_fill_typed" => packet_fill_typed(h),
        "packet_queue_flush" => packet_queue_flush(h),
        "window_digit" => window_digit(h),
        "window_blank" => window_blank(h),
        "window_decimal_bc_full" => window_decimal_bc_full(h),
        "window_decimal_bc_trim" => window_decimal_bc_trim(h),
        "window_decimal_bc_trim_2071" => window_decimal_bc_trim_2071(h),
        "window_decimal_bc_trim_2082" => window_decimal_bc_trim_2082(h),
        "window_decimal_bc_tail_20ad" => window_decimal_bc_tail_20ad(h),
        "party_panel" => party_panel(h),
        "party_entry" => party_entry(h),
        "draw_panel" => draw_panel(h),
        "window_decimal_24" => window_decimal_24(h),
        "sram_read" => sram_read(h),
        "sram_write" => sram_write(h),
        "sram_checksum" => sram_checksum(h),
        "sram_store_block" => sram_store_block(h),
        "sram_load_block" => sram_load_block(h),
        "sram_seal" => sram_seal(h),
        "save_game" => save_game(h),
        "save_extra" => save_extra(h),
        "load_game" => load_game(h),
        "fade_done" => fade_done(h),
        "fade_channel" => fade_channel(h),
        "fade_color" => fade_color(h),
        "fade_next_color" => fade_next_color(h),
        "fade_palette" => fade_palette(h),
        "palette_packet" => palette_packet(h),
        "fade_step" => fade_step(h),
        "mono_field_down" => mono_field_down(h),
        "mono_field_down_rot" => mono_field_down_rot(h),
        "mono_field_up" => mono_field_up(h),
        "mono_field_up_rot" => mono_field_up_rot(h),
        "mono_palette_down" => mono_palette(h, true),
        "mono_palette_up" => mono_palette(h, false),
        "mono_palettes_down" => mono_palettes(h, true),
        "mono_palettes_up" => mono_palettes(h, false),
        "fade_tick_mono_1969" => fade_tick_mono_1969(h),
        "fade_tick_mono_1a08" => fade_tick_mono(h, false),
        "lz_open" => lz_open(h),
        "lz_ram" => lz_decode(h, false),
        "lz_vram" => lz_decode(h, true),
        "lz_ram_guarded" => lz_guarded(h, false),
        "lz_vram_guarded" => lz_guarded(h, true),
        "fill_bc" => fill_bc(h),
        "fill4" => fill4(h),
        "clear_scroll_shadow" => clear_scroll_shadow(h),
        "copy_tile_direct" => copy_tile_direct(h),
        "sprite_tile_cmp" => sprite_tile_cmp(h),
        "delay_short" => delay_short(h),
        "delay_long" => delay_long(h),
        "clear_c777" => clear_c777(h),
        "lcd_off" => lcd_off(h),
        "lcd_on" => lcd_on(h),
        "scroll_to_hardware" => scroll_to_hardware(h),
        "palette_from_shadow" => palette_from_shadow(h),
        "serial_regs" => serial_regs(h),
        "serial_send_int" => serial_send(h, true),
        "serial_send_ext" => serial_send(h, false),
        "clear_ram" => clear_ram(h),
        "clear_bg_maps" => clear_bg_maps(h),
        "palette_defaults" => palette_defaults(h),
        "clear_oam" => clear_oam(h),
        "clear_unused_sprites" => clear_unused_sprites(h),
        "vram_store" => vram_store(h),
        "vram_store_inc" => vram_store_inc(h),
        "vram_store_bank1" => vram_store_bank1(h),
        "bg_cursor_add" => bg_cursor_add(h),
        "fill_bg_rect" => fill_bg_rect(h),
        _ if name.starts_with("selector:") => resource_selector(h, name[9..].parse().unwrap()),
        "store_digit" => store_digit(h),
        "decimal_digit" => decimal_digit(h),
        "decimal_byte" => decimal_byte(h),
        "div24_step" => div24_step(h),
        "div24_probe" => div24_probe(h),
        "decimal_bc_full" => decimal_bc_full(h),
        "decimal_bc_trim" => decimal_bc_trim(h),
        "decimal_24" => decimal_24(h),
        "next_column" => next_column(h),
        "next_columns" => next_columns(h),
        "blank_columns" => blank_columns(h),
        "bg_map_address" => bg_map_address(h),
        "read_banked_byte" => read_banked_byte(h),
        "divide_bc_de" => divide_bc_de(h),
        "tile_source" => tile_source(h),
        "copy_tile_2bpp" => copy_tile_2bpp(h),
        "or_tile" => or_tile(h),
        "copy_tile_bank4f" => copy_tile_bank4f(h),
        "or_tile_bank4f" => or_tile_bank4f(h),
        "clear_textbox_once" => clear_textbox_once(h),
        "map_table_lookup" => map_table_lookup(h),
        "stream_pointer_next" => stream_pointer_next(h),
        "far_set_map" => far_set_map(h),
        "far_store_window" => far_store_window(h),
        "monster_record" => monster_record(h),
        "record_ptr" => record_ptr(h),
        "record_byte" => record_byte(h),
        "record_word" => record_word(h),
        "record_store_word" => record_store_word(h),
        "active_record" => active_record(h),
        "active_byte" => active_byte(h),
        "active_word" => active_word(h),
        "resolve_keep_hl" => resolve_keep_hl(h),
        "add16_cap" => add16_cap(h),
        "sub16_floor" => sub16_floor(h),
        "add8_cap" => add8_cap(h),
        "sub8_cap" => sub8_cap(h),
        "add24_cap_99999" => add24_cap_99999(h),
        "add24_cap_999999" => add24_cap_999999(h),
        "sub24_floor" => sub24_floor(h),
        "stat_add16" => stat_add16(h),
        "stat_add8" => stat_add8(h),
        "stat_sub16" => stat_sub16(h),
        "stat_sub8" => stat_sub8(h),
        "counter_add_99999" => counter_add_99999(h),
        "counter_sub_ca4b" => counter_sub_ca4b(h),
        "counter_add_999999" => counter_add_999999(h),
        "counter_sub_ca4e" => counter_sub_ca4e(h),
        "record_stat_floor" => record_stat_floor(h),
        "text_not_plain" => text_not_plain(h),
        "bit_locate_a" => bit_locate_a(h),
        "bit_locate_bc" => bit_locate_bc(h),
        "bit_set_a" => bit_set_a(h),
        "bit_test_a" => bit_test_a(h),
        "bit_clear_bc" => bit_clear_bc(h),
        "bit_test_bc" => bit_test_bc(h),
        _ if name.starts_with("stat16:") => {
            let mut parts = name[7..].split(':');
            let row: usize = parts.next().unwrap().parse().unwrap();
            stat16_row(h, row, parts.next() == Some("call"));
        }
        _ if name.starts_with("stat8:") => stat8_row(h, name[6..].parse().unwrap()),
        _ => return false,
    }
    true
}
