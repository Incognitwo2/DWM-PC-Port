//! Native counterparts of bank $00 home-bank routines.

/// The far-call trampolines of bank $00, ported as one table. Each ROM
/// function is five bytes — `ld hl,$BBNN; rst $10; ret` — at `$00:$032D`,
/// `$00:$0332`, `$00:$0337`, `$00:$033C`, `$00:$0341`, `$00:$0346`,
/// `$00:$034B`, `$00:$0350`, `$00:$0355`, `$00:$035A`, `$00:$035F`,
/// `$00:$0364`, `$00:$052D`, `$00:$0532`, `$00:$0537`, `$00:$053C`,
/// `$00:$0541`, `$00:$0546`, `$00:$054B`, `$00:$0550`, `$00:$0555`,
/// `$00:$055A`, `$00:$055F`, `$00:$0564`, and `$00:$0569`. The `rst $10`
/// dispatcher reads H as the target bank and L as the index into that bank's
/// far-call table, so each entry is (trampoline address, target bank, index).
pub const FAR_CALLS: [(u32, u8, u8); 25] = [
    (0x032D, 0x15, 0x00),
    (0x0332, 0x01, 0x00),
    (0x0337, 0x50, 0x00),
    (0x033C, 0x02, 0x01),
    (0x0341, 0x5F, 0x00),
    (0x0346, 0x5F, 0x08),
    (0x034B, 0x18, 0x00),
    (0x0350, 0x55, 0x0D),
    (0x0355, 0x59, 0x00),
    (0x035A, 0x59, 0x02),
    (0x035F, 0x59, 0x04),
    (0x0364, 0x56, 0x03),
    (0x052D, 0x15, 0x01),
    (0x0532, 0x01, 0x01),
    (0x0537, 0x50, 0x01),
    (0x053C, 0x02, 0x02),
    (0x0541, 0x5F, 0x01),
    (0x0546, 0x5F, 0x09),
    (0x054B, 0x18, 0x01),
    (0x0550, 0x55, 0x0E),
    (0x0555, 0x59, 0x01),
    (0x055A, 0x59, 0x03),
    (0x055F, 0x59, 0x05),
    (0x0564, 0x56, 0x04),
    (0x0569, 0x56, 0x08),
];

/// `$00:$0AD4`: stores A at [HL], advances HL, and writes the `$F0`
/// terminator at the new [HL] — the decimal display's digit store, whose
/// inline twin at `$00:$09B8` does the same three bytes. Returns the new
/// HL and A; no flags change.
pub fn store_digit(mem: &mut [u8], hl: u16, a: u8) -> (u16, u8) {
    mem[hl as usize] = a;
    let next = hl.wrapping_add(1);
    mem[next as usize] = 0xF0;
    (next, 0xF0)
}

/// `$00:$1412`: stores A at [HL] through [HL+3] and advances HL by four —
/// the four-byte fill the power-on initialization calls with A = 0 and
/// HL = `$FFB7` (call site 0x140B). Returns the new HL; A and the flags
/// are untouched.
pub fn fill4(mem: &mut [u8], hl: u16, a: u8) -> u16 {
    for offset in 0..4u16 {
        mem[hl.wrapping_add(offset) as usize] = a;
    }
    hl.wrapping_add(4)
}

/// `$00:$19F6` and `$00:$1A8C`: rotate D right twice and copy it to A —
/// the first step of the palette-fade packers, each falling through to
/// its tail (0x19FB clamps the field against B, 0x1A91 caps it at 3).
/// Returns the new D, A, zero and carry.
pub fn rot2(d: u8) -> (u8, u8, bool, bool) {
    let rotated = (d >> 2) | ((d & 0x03) << 6);
    (rotated, rotated, rotated == 0, d & 0x02 != 0)
}

/// `$00:$3CE8`: increments the mode machine's step counter `$CD90` — the
/// transition tails at `$00:$3C47` and `$00:$3C60` jump here after their
/// checks pass. Returns the new counter byte.
pub fn bump_cd90(mem: &mut [u8]) -> u8 {
    mem[0xCD90] = mem[0xCD90].wrapping_add(1);
    mem[0xCD90]
}

/// `$00:$0008`: the indirect-jump tail shared by the `rst $00` handler and
/// the `rst $10` far-call dispatcher; the bank `$58` battle-cinema code calls
/// it too. Loads the little-endian word at [HL] and jumps to it; returns the
/// jump target.
pub fn indirect_jump_target(mem: &[u8], hl: u16) -> u16 {
    u16::from_le_bytes([mem[hl as usize], mem[hl.wrapping_add(1) as usize]])
}

/// `$00:$0040`: the VBlank vector — `di; jp $036E`. The handler disables
/// interrupts and jumps to the VBlank entry at `$036E`; the native port keeps
/// that handler address as a constant.
pub const VBLANK_VECTOR_TARGET: u16 = 0x036E;

/// `$00:$0021`: the far-call slot step of the `rst $10` dispatcher — keeps
/// the low byte of HL and adds the table base `$4001`, so the dispatcher reads
/// the target word from `$4001 + (HL & 0xFF)`. Returns the slot address.
pub fn far_call_slot(hl: u16) -> u16 {
    0x4001 + (hl & 0xFF)
}

/// `$00:$0061`: the interrupt handler frame save — `di; push af; push bc;
/// push de; push hl`. Pushes the four register pairs onto the stack, AF
/// deepest and HL on top.
pub fn save_frame(stack: &mut Vec<u16>, af: u16, bc: u16, de: u16, hl: u16) {
    stack.push(af);
    stack.push(bc);
    stack.push(de);
    stack.push(hl);
}

/// `$00:$2F40`: the interrupt handler frame restore — `pop hl; pop de;
/// pop bc; pop af; reti`. Pops the four pairs that `$00:$0061` pushed, in
/// reverse; returns them as (HL, DE, BC, AF).
pub fn restore_frame(stack: &mut Vec<u16>) -> (u16, u16, u16, u16) {
    let hl = stack.pop().unwrap();
    let de = stack.pop().unwrap();
    let bc = stack.pop().unwrap();
    let af = stack.pop().unwrap();
    (hl, de, bc, af)
}

/// `$00:$1220`: the STAT busy wait — `ldh a,[$02]; bit 7,a; jr nz,$1220;
/// ret`. Loops while STAT bit 7 is set; returns whether the routine keeps
/// looping (bit 7 clear is the exit).
pub fn stat_busy(stat: u8) -> bool {
    stat & 0x80 != 0
}

/// `$00:$125D`: sets LCDC bit 6 — `ldh a,[$41]; or $40; ldh [$41],a; ret`.
/// Returns the new LCDC byte.
pub fn lcdc_set_bit6(lcdc: u8) -> u8 {
    lcdc | 0x40
}

/// `$00:$1264`: clears LCDC bits 3-7 — `ldh a,[$41]; and $07; ldh [$41],a;
/// ret`. Returns the new LCDC byte.
pub fn lcdc_clear_high(lcdc: u8) -> u8 {
    lcdc & 0x07
}

/// `$00:$1227`: stores the input byte at `$FFFF` and zero at `$FF0F` —
/// `ld b,a; xor a; ldh [$0F],a; ld a,b; ldh [$FF],a; ret`.
pub fn hram_write_1227(mem: &mut [u8], a: u8) {
    mem[0xFF0F] = 0;
    mem[0xFFFF] = a;
}

/// `$00:$18E5`: adds two to the counter at `$C85A` — `ld a,[$C85A];
/// add a,$02; ld [$C85A],a`, falling through to the next routine. Returns
/// the new counter byte.
pub fn bump_c85a(mem: &mut [u8]) -> u8 {
    mem[0xC85A] = mem[0xC85A].wrapping_add(2);
    mem[0xC85A]
}

/// `$00:$11DE`: clears `$FF0F` and masks `$FFFF` with `$E2` — `xor a;
/// ldh [$0F],a; ldh a,[$FF]; and $E2; ldh [$FF],a`.
pub fn hram_mask_11de(mem: &mut [u8]) {
    mem[0xFF0F] = 0;
    mem[0xFFFF] &= 0xE2;
}

/// `$00:$127F`: stores the input byte in LCDC (`$FF01`) and clears STAT
/// (`$FF02`) — `ld b,a; ld a,$00; ldh [$02],a; ld a,b; ldh [$01],a; ret`.
pub fn lcdc_stat_127f(mem: &mut [u8], a: u8) {
    mem[0xFF02] = 0;
    mem[0xFF01] = a;
}

/// `$00:$12C7`: fills BC bytes at HL with A — `ld d,a; loop: ld [hl],d;
/// inc hl; dec bc; ld a,b; or c; jr nz,loop; ret`. BC = 0 fills the whole
/// 64 KiB space because the decrement wraps. Returns the new HL.
pub fn fill_bc(mem: &mut [u8], hl: u16, a: u8, bc: u16) -> u16 {
    let count = if bc == 0 { 0x10000 } else { bc as usize };
    for i in 0..count {
        mem[hl.wrapping_add(i as u16) as usize] = a;
    }
    hl.wrapping_add(count as u16)
}

/// `$00:$09BD`: divides A by E by repeated subtraction — D counts the
/// successful subtractions, the quotient goes to [HL], HL advances, and the
/// remainder stays in A. E must be nonzero; E = 0 never borrows and loops
/// forever. Returns the new HL and the remainder.
pub fn div_e(mem: &mut [u8], hl: u16, a: u8, e: u8) -> (u16, u8) {
    let mut d = 0xFFu8;
    let mut a = a;
    loop {
        d = d.wrapping_add(1);
        let (next, borrow) = a.overflowing_sub(e);
        a = next;
        if !borrow {
            continue;
        }
        break;
    }
    let remainder = a.wrapping_add(e);
    mem[hl as usize] = d;
    (hl.wrapping_add(1), remainder)
}

/// `$00:$24AF`: clamps [HL] after adding E — `ld a,[hl]; add a,e; jr c,
/// $24B6; cp c; jr c,$24B7; ld a,c; ld [hl],a; ret`. An 8-bit overflow of
/// the sum selects C, so the stored byte is min([HL] + E, C) in 9-bit
/// arithmetic. Returns the stored byte.
pub fn clamp_add_e(mem: &mut [u8], hl: u16, e: u8, c: u8) -> u8 {
    let sum = mem[hl as usize] as u16 + e as u16;
    let stored = if sum > 0xFF {
        c
    } else {
        sum.min(c as u16) as u8
    };
    mem[hl as usize] = stored;
    stored
}

/// `$00:$24B9`: clamps [HL] after subtracting E — `ld a,[hl]; sub e;
/// jr c,$24C0; cp c; jr nc,$24C1; ld a,c; ld [hl],a; ret`. An 8-bit
/// borrow selects C, so the stored byte is max([HL] - E, C). Returns the
/// stored byte.
pub fn clamp_sub_e(mem: &mut [u8], hl: u16, e: u8, c: u8) -> u8 {
    let value = mem[hl as usize];
    let stored = if value < e { c } else { (value - e).max(c) };
    mem[hl as usize] = stored;
    stored
}

/// `$00:$2F6C`: adds A scaled by eight to HL — `add a,a; add a,a; add a,a;
/// add a,l; ld l,a; ld a,$00; adc a,h; ld h,a; ret`. The three shifts keep
/// only the low byte of A*8, so the result is HL + (A*8 mod 256) with the
/// low-byte carry propagating into H. Returns the new HL.
pub fn shl3_add(hl: u16, a: u8) -> u16 {
    hl.wrapping_add((a as u16 * 8) & 0xFF)
}

/// `$00:$2FF6`: adds A scaled by two to HL and loads the word there —
/// `add a,a; add a,l; ld l,a; ld a,$00; adc a,h; ld h,a; ld a,[hl+];
/// ld h,[hl]; ld l,a; ret`. The address is HL + (A*2 mod 256); the final
/// HL is the little-endian word stored at that address. Returns the
/// intermediate address and the loaded word.
pub fn shl1_load(mem: &[u8], hl: u16, a: u8) -> (u16, u16) {
    let address = hl.wrapping_add((a as u16 * 2) & 0xFF);
    let word = u16::from_le_bytes([mem[address as usize], mem[address.wrapping_add(1) as usize]]);
    (address, word)
}

/// `$00:$3A48`: the $DE1C/$DE1F gate — `ld a,[$DE1F]; ld b,a; ld a,[$DE1C];
/// and b; ret z; pop af; ret`. When the masked flag is zero the routine
/// returns normally with A = 0 and Z set; otherwise it pops AF and returns to
/// the next stack entry, abandoning the current frame. Returns the new PC and
/// the AF word: on the zero path AF is `$0080` (A = 0, Z set, C clear), on
/// the other path AF is the popped word with its bit 7 and bit 4 mapped onto
/// the Z and C flags.
pub fn de1c_de1f_gate(mem: &[u8], stack: &mut Vec<u16>) -> (u16, u16) {
    let masked = mem[0xDE1C] & mem[0xDE1F];
    if masked == 0 {
        let pc = stack.pop().unwrap();
        (pc, 0x0080)
    } else {
        let af_word = stack.pop().unwrap();
        let pc = stack.pop().unwrap();
        let af = (af_word & 0xFF00) | (af_word & 0x0090);
        (pc, af)
    }
}

/// `$00:$0521`: the register shuffle the bank `$5F` rst $00 table dispatches
/// to with index 4 — `ld d,b; dec b; ld d,l; dec b; ld e,d; dec b; ld e,a;
/// dec b; ld h,h; dec b; ld l,c; dec b`. The six word slots of the bank $00
/// rst $00 table execute as code: the dead first writes leave D = L, E = A,
/// L = C and B decremented by six, with H, A and C untouched, then execution
/// falls through to the `$052D` trampoline. Returns (D, E, L, B).
pub fn rst00_shuffle(b: u8, c: u8, l: u8, a: u8) -> (u8, u8, u8, u8) {
    (l, a, c, b.wrapping_sub(6))
}

/// `$00:$1240`: the LCDC busy wait and palette store — `ldh a,[$41]; bit 1,a;
/// jr nz,$1240; ld a,[$C8A1]; ldh [$40],a; ret`. Loops while LCDC bit 1 is
/// set, then copies `$C8A1` into BGP (`$FF40`). Returns whether the routine
/// keeps looping and the BGP byte after it.
pub fn lcdc_wait_c8a1(mem: &mut [u8], lcdc: u8) -> (bool, u8) {
    if lcdc & 0x02 != 0 {
        return (true, mem[0xFF40]);
    }
    let bgp = mem[0xC8A1];
    mem[0xFF40] = bgp;
    (false, bgp)
}

/// `$00:$1AAD`: the VBlank-gated byte store — `push af; di; ldh a,[$41];
/// bit 1,a; jr nz,$1AAF; pop af; ld [hl],a; ei; ret`. Loops while LCDC bit 1
/// is set, then stores A at [HL] without advancing HL. Returns whether the
/// routine keeps looping and the stored byte.
pub fn vblank_store(mem: &mut [u8], hl: u16, a: u8, lcdc: u8) -> (bool, u8) {
    if lcdc & 0x02 != 0 {
        return (true, mem[hl as usize]);
    }
    mem[hl as usize] = a;
    (false, a)
}

/// `$00:$1AB9`: the VBlank-gated byte store with HL advance — `push af; di;
/// ldh a,[$41]; bit 1,a; jr nz,$1ABB; pop af; ld [hl+],a; ei; ret`. Loops
/// while LCDC bit 1 is set, then stores A at [HL] and advances HL. Returns
/// whether the routine keeps looping, the new HL, and the stored byte.
pub fn vblank_store_inc(mem: &mut [u8], hl: u16, a: u8, lcdc: u8) -> (bool, u16, u8) {
    if lcdc & 0x02 != 0 {
        return (true, hl, mem[hl as usize]);
    }
    mem[hl as usize] = a;
    (false, hl.wrapping_add(1), a)
}

/// `$00:$336D`: stores B at `$DE26`, C at `$DE27` and zero at `$DE28` —
/// `ld a,b; ld [$DE26],a; ld a,c; ld [$DE27],a; xor a; ld [$DE28],a; ret`.
pub fn store_de26_de27(mem: &mut [u8], b: u8, c: u8) {
    mem[0xDE26] = b;
    mem[0xDE27] = c;
    mem[0xDE28] = 0;
}
