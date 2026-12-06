use dwm_port::home_bank::{
    FAR_CALLS, VBLANK_VECTOR_TARGET, bump_c85a, bump_cd90, clamp_add_e, clamp_sub_e,
    de1c_de1f_gate, div_e, far_call_slot, fill_bc, fill4, hram_mask_11de, hram_write_1227,
    indirect_jump_target, lcdc_clear_high, lcdc_set_bit6, lcdc_stat_127f, lcdc_wait_c8a1,
    restore_frame, rot2, rst00_shuffle, save_frame, shl1_load, shl3_add, stat_busy,
    store_de26_de27, store_digit, vblank_store, vblank_store_inc,
};

#[test]
fn entries_are_unique_ascending_bank_zero_addresses() {
    assert_eq!(FAR_CALLS.len(), 25);
    let mut previous = 0;
    for (addr, bank, _index) in FAR_CALLS {
        assert!(addr < 0x4000, "{addr:#06X} leaves bank $00");
        assert!(addr > previous, "{addr:#06X} is not ascending");
        previous = addr;
        assert_ne!(bank, 0, "{addr:#06X} trampolines to bank $00");
    }
}

#[test]
fn addresses_form_two_stride_five_runs() {
    let addrs: Vec<u32> = FAR_CALLS.iter().map(|entry| entry.0).collect();
    let first_run: Vec<u32> = addrs
        .iter()
        .copied()
        .take_while(|addr| *addr <= 0x0364)
        .collect();
    assert_eq!(
        first_run,
        (0x032D..=0x0364).step_by(5).collect::<Vec<u32>>()
    );
    let second_run: Vec<u32> = addrs.iter().copied().skip(first_run.len()).collect();
    assert_eq!(
        second_run,
        (0x052D..=0x0569).step_by(5).collect::<Vec<u32>>()
    );
}

#[test]
fn store_digit_writes_the_terminator_after_the_value() {
    let mut mem = vec![0u8; 0x10000];
    assert_eq!(store_digit(&mut mem, 0xC89B, 0x37), (0xC89C, 0xF0));
    assert_eq!(&mem[0xC89B..0xC89D], &[0x37, 0xF0]);
    // HL wraps at $FFFF: the terminator lands at $0000.
    assert_eq!(store_digit(&mut mem, 0xFFFF, 0xA5), (0x0000, 0xF0));
    assert_eq!(mem[0xFFFF], 0xA5);
    assert_eq!(mem[0x0000], 0xF0);
}

#[test]
fn fill4_writes_four_bytes_and_advances_hl() {
    let mut mem = vec![0u8; 0x10000];
    assert_eq!(fill4(&mut mem, 0xFFB7, 0x00), 0xFFBB);
    assert_eq!(&mem[0xFFB7..0xFFBB], &[0, 0, 0, 0]);
    // HL wraps at $FFFF: the last byte lands at $0002.
    assert_eq!(fill4(&mut mem, 0xFFFD, 0x5A), 0x0001);
    assert_eq!(&mem[0xFFFD..0x10000], &[0x5A; 3]);
    assert_eq!(mem[0x0000], 0x5A);
}

#[test]
fn rot2_matches_two_right_rotations() {
    for d in 0..=255u8 {
        let rotated = (d >> 2) | ((d & 0x03) << 6);
        assert_eq!(rot2(d), (rotated, rotated, rotated == 0, d & 0x02 != 0));
    }
    assert_eq!(rot2(0x00), (0x00, 0x00, true, false));
    assert_eq!(rot2(0x01), (0x40, 0x40, false, false));
    assert_eq!(rot2(0x02), (0x80, 0x80, false, true));
    assert_eq!(rot2(0xD9), (0x76, 0x76, false, false));
    assert_eq!(rot2(0xFF), (0xFF, 0xFF, false, true));
}

#[test]
fn bump_cd90_wraps_at_zero() {
    let mut mem = vec![0u8; 0x10000];
    mem[0xCD90] = 0xFE;
    assert_eq!(bump_cd90(&mut mem), 0xFF);
    assert_eq!(bump_cd90(&mut mem), 0x00);
}

#[test]
fn indirect_jump_target_reads_the_little_endian_word() {
    let mut mem = vec![0u8; 0x10000];
    mem[0xC89B] = 0x34;
    mem[0xC89C] = 0x12;
    assert_eq!(indirect_jump_target(&mem, 0xC89B), 0x1234);
    mem[0xFFFF] = 0xCD;
    mem[0x0000] = 0xAB;
    assert_eq!(indirect_jump_target(&mem, 0xFFFF), 0xABCD);
}

#[test]
fn vblank_vector_points_at_the_handler() {
    assert_eq!(VBLANK_VECTOR_TARGET, 0x036E);
}

#[test]
fn far_call_slot_adds_the_table_base_to_the_low_byte() {
    assert_eq!(far_call_slot(0x0000), 0x4001);
    assert_eq!(far_call_slot(0x0039), 0x403A);
    assert_eq!(far_call_slot(0x1234), 0x4035);
    assert_eq!(far_call_slot(0xABFF), 0x4100);
}

#[test]
fn save_and_restore_frame_round_trip() {
    let mut stack = vec![0xFFFFu16];
    save_frame(&mut stack, 0x1290, 0x5678, 0x9ABC, 0xDEF0);
    assert_eq!(stack, vec![0xFFFF, 0x1290, 0x5678, 0x9ABC, 0xDEF0]);
    assert_eq!(restore_frame(&mut stack), (0xDEF0, 0x9ABC, 0x5678, 0x1290));
    assert_eq!(stack, vec![0xFFFF]);
}

#[test]
fn stat_busy_is_bit_seven() {
    assert!(!stat_busy(0x00));
    assert!(!stat_busy(0x7F));
    assert!(stat_busy(0x80));
    assert!(stat_busy(0xFF));
}

#[test]
fn lcdc_helpers_set_and_clear_the_right_bits() {
    assert_eq!(lcdc_set_bit6(0x00), 0x40);
    assert_eq!(lcdc_set_bit6(0x9F), 0xDF);
    assert_eq!(lcdc_clear_high(0x9F), 0x07);
    assert_eq!(lcdc_clear_high(0xFF), 0x07);
}

#[test]
fn hram_write_1227_stores_a_and_clears_ff0f() {
    let mut mem = vec![0u8; 0x10000];
    mem[0xFF0F] = 0xAA;
    mem[0xFFFF] = 0xBB;
    hram_write_1227(&mut mem, 0x42);
    assert_eq!(mem[0xFF0F], 0x00);
    assert_eq!(mem[0xFFFF], 0x42);
}

#[test]
fn bump_c85a_adds_two_and_wraps() {
    let mut mem = vec![0u8; 0x10000];
    mem[0xC85A] = 0xFE;
    assert_eq!(bump_c85a(&mut mem), 0x00);
    assert_eq!(bump_c85a(&mut mem), 0x02);
}

#[test]
fn hram_mask_11de_clears_ff0f_and_masks_ffff() {
    let mut mem = vec![0u8; 0x10000];
    mem[0xFF0F] = 0x01;
    mem[0xFFFF] = 0xE3;
    hram_mask_11de(&mut mem);
    assert_eq!(mem[0xFF0F], 0x00);
    assert_eq!(mem[0xFFFF], 0xE2);
}

#[test]
fn lcdc_stat_127f_stores_a_in_lcdc_and_clears_stat() {
    let mut mem = vec![0u8; 0x10000];
    mem[0xFF02] = 0xFF;
    mem[0xFF01] = 0x80;
    lcdc_stat_127f(&mut mem, 0x91);
    assert_eq!(mem[0xFF02], 0x00);
    assert_eq!(mem[0xFF01], 0x91);
}

#[test]
fn fill_bc_fills_bc_bytes_and_wraps_at_zero() {
    let mut mem = vec![0u8; 0x10000];
    assert_eq!(fill_bc(&mut mem, 0xFFFE, 0x42, 3), 0x0001);
    assert_eq!(&mem[0xFFFE..0x10000], &[0x42; 2]);
    assert_eq!(mem[0x0000], 0x42);
    assert_eq!(mem[0x0001], 0x00);
    let mut mem = vec![0u8; 0x10000];
    assert_eq!(fill_bc(&mut mem, 0xC000, 0xA5, 1), 0xC001);
    assert_eq!(mem[0xC000], 0xA5);
    assert_eq!(mem[0xC001], 0x00);
    let mut mem = vec![0u8; 0x10000];
    assert_eq!(fill_bc(&mut mem, 0xC000, 0x5A, 0), 0xC000);
    assert_eq!(mem[0xC000], 0x5A);
    assert_eq!(mem[0x3FFF], 0x5A);
    assert_eq!(mem[0xFFFF], 0x5A);
}

#[test]
fn div_e_divides_a_by_e_by_repeated_subtraction() {
    let mut mem = vec![0u8; 0x10000];
    for e in 1..=255u8 {
        for a in (0..=255u8).step_by(7) {
            let (next, remainder) = div_e(&mut mem, 0xC000, a, e);
            assert_eq!(next, 0xC001);
            assert_eq!(mem[0xC000], a / e);
            assert_eq!(remainder, a % e);
        }
    }
    let mut mem = vec![0u8; 0x10000];
    assert_eq!(div_e(&mut mem, 0xFFFF, 0x07, 0x02), (0x0000, 0x01));
    assert_eq!(mem[0xFFFF], 0x03);
}

#[test]
fn clamp_add_e_stores_the_nine_bit_minimum_of_sum_and_c() {
    let mut mem = vec![0u8; 0x10000];
    for value in 0..=255u8 {
        for e in (0..=255u8).step_by(17) {
            for c in (0..=255u8).step_by(31) {
                mem[0xC000] = value;
                let sum = value as u16 + e as u16;
                let expected = if sum > 0xFF {
                    c
                } else {
                    sum.min(c as u16) as u8
                };
                assert_eq!(clamp_add_e(&mut mem, 0xC000, e, c), expected);
                assert_eq!(mem[0xC000], expected);
            }
        }
    }
    mem[0xC000] = 0x10;
    assert_eq!(clamp_add_e(&mut mem, 0xC000, 0x20, 0x30), 0x30);
    mem[0xC000] = 0xF0;
    assert_eq!(clamp_add_e(&mut mem, 0xC000, 0x20, 0x05), 0x05);
    mem[0xC000] = 0xFF;
    assert_eq!(clamp_add_e(&mut mem, 0xC000, 0x01, 0x7F), 0x7F);
}

#[test]
fn clamp_sub_e_stores_the_maximum_of_difference_and_c() {
    let mut mem = vec![0u8; 0x10000];
    for value in 0..=255u8 {
        for e in (0..=255u8).step_by(17) {
            for c in (0..=255u8).step_by(31) {
                mem[0xC000] = value;
                let expected = if value < e { c } else { (value - e).max(c) };
                assert_eq!(clamp_sub_e(&mut mem, 0xC000, e, c), expected);
                assert_eq!(mem[0xC000], expected);
            }
        }
    }
    mem[0xC000] = 0x10;
    assert_eq!(clamp_sub_e(&mut mem, 0xC000, 0x20, 0x30), 0x30);
    mem[0xC000] = 0x30;
    assert_eq!(clamp_sub_e(&mut mem, 0xC000, 0x10, 0x28), 0x28);
    mem[0xC000] = 0xFF;
    assert_eq!(clamp_sub_e(&mut mem, 0xC000, 0x01, 0x7F), 0xFE);
}

#[test]
fn shl3_add_adds_the_low_byte_of_a_times_eight() {
    for hl in [0x0000u16, 0x00FF, 0x7FFF, 0x8000, 0xFFFE, 0xFFFF] {
        for a in [0x00u8, 0x01, 0x1F, 0x20, 0x7F, 0x80, 0xFF] {
            assert_eq!(shl3_add(hl, a), hl.wrapping_add((a as u16 * 8) & 0xFF));
        }
    }
    assert_eq!(shl3_add(0x1234, 0x56), 0x12E4);
    assert_eq!(shl3_add(0xFFFF, 0xFF), 0x00F7);
}

#[test]
fn shl1_load_scales_a_by_two_and_loads_the_word() {
    let mut mem = vec![0u8; 0x10000];
    mem[0x4004] = 0x34;
    mem[0x4005] = 0x12;
    assert_eq!(shl1_load(&mem, 0x4000, 0x02), (0x4004, 0x1234));
    mem[0xC0FE] = 0xCD;
    mem[0xC0FF] = 0xAB;
    assert_eq!(shl1_load(&mem, 0xC000, 0x7F), (0xC0FE, 0xABCD));
    mem[0x0001] = 0x34;
    mem[0x0002] = 0x12;
    assert_eq!(shl1_load(&mem, 0xFFFF, 0x01), (0x0001, 0x1234));
}

#[test]
fn de1c_de1f_gate_returns_to_the_next_entry_when_the_mask_is_set() {
    let mut mem = vec![0u8; 0x10000];
    // Zero mask: ret z returns to the stack top with A = 0 and Z set.
    mem[0xDE1C] = 0x03;
    mem[0xDE1F] = 0x04;
    let mut stack = vec![0xFFFFu16, 0xC003];
    assert_eq!(de1c_de1f_gate(&mem, &mut stack), (0xC003, 0x0080));
    assert_eq!(stack, vec![0xFFFF]);
    // Set mask: pop af takes the top, ret takes the next entry.
    mem[0xDE1C] = 0xFF;
    mem[0xDE1F] = 0x0F;
    let mut stack = vec![0xFFFFu16, 0xC003, 0xC009];
    assert_eq!(de1c_de1f_gate(&mem, &mut stack), (0xC003, 0xC000));
    assert_eq!(stack, vec![0xFFFF]);
    // The popped AF word maps bit 7 onto Z and bit 4 onto C.
    mem[0xDE1C] = 0x81;
    mem[0xDE1F] = 0x80;
    let mut stack = vec![0xFFFFu16, 0x1234, 0x5678];
    assert_eq!(de1c_de1f_gate(&mem, &mut stack), (0x1234, 0x5610));
}

#[test]
fn rst00_shuffle_leaves_d_equal_l_and_e_equal_a() {
    assert_eq!(
        rst00_shuffle(0x09, 0xAA, 0xBB, 0xCC),
        (0xBB, 0xCC, 0xAA, 0x03)
    );
    assert_eq!(
        rst00_shuffle(0x06, 0x00, 0x00, 0x00),
        (0x00, 0x00, 0x00, 0x00)
    );
    assert_eq!(
        rst00_shuffle(0x00, 0x11, 0x22, 0x33),
        (0x22, 0x33, 0x11, 0xFA)
    );
    assert_eq!(
        rst00_shuffle(0xFF, 0x7F, 0x80, 0x01),
        (0x80, 0x01, 0x7F, 0xF9)
    );
}

#[test]
fn lcdc_wait_c8a1_stores_bgp_when_bit_one_is_clear() {
    let mut mem = vec![0u8; 0x10000];
    mem[0xC8A1] = 0xE7;
    // Bit 1 clear: BGP takes $C8A1.
    assert_eq!(lcdc_wait_c8a1(&mut mem, 0x9D), (false, 0xE7));
    assert_eq!(mem[0xFF40], 0xE7);
    // Bit 1 set: the loop never exits and BGP is untouched.
    mem[0xFF40] = 0x12;
    assert_eq!(lcdc_wait_c8a1(&mut mem, 0x9F), (true, 0x12));
    assert_eq!(mem[0xFF40], 0x12);
}

#[test]
fn vblank_store_writes_a_without_advancing_hl() {
    let mut mem = vec![0u8; 0x10000];
    // Bit 1 clear: [HL] = A, HL unchanged.
    assert_eq!(vblank_store(&mut mem, 0xC000, 0x42, 0x9D), (false, 0x42));
    assert_eq!(mem[0xC000], 0x42);
    // Bit 1 set: the sentinel survives.
    mem[0xC000] = 0xFF;
    assert_eq!(vblank_store(&mut mem, 0xC000, 0x42, 0x9F), (true, 0xFF));
    assert_eq!(mem[0xC000], 0xFF);
}

#[test]
fn vblank_store_inc_writes_a_and_advances_hl() {
    let mut mem = vec![0u8; 0x10000];
    // Bit 1 clear: [HL] = A, HL advances.
    assert_eq!(
        vblank_store_inc(&mut mem, 0xC000, 0x42, 0x9D),
        (false, 0xC001, 0x42)
    );
    assert_eq!(mem[0xC000], 0x42);
    // HL wraps at $FFFF.
    assert_eq!(
        vblank_store_inc(&mut mem, 0xFFFF, 0x5A, 0x9D),
        (false, 0x0000, 0x5A)
    );
    assert_eq!(mem[0xFFFF], 0x5A);
    // Bit 1 set: HL and the sentinel survive.
    mem[0xC000] = 0xFF;
    assert_eq!(
        vblank_store_inc(&mut mem, 0xC000, 0x42, 0x9F),
        (true, 0xC000, 0xFF)
    );
    assert_eq!(mem[0xC000], 0xFF);
}

#[test]
fn store_de26_de27_stores_b_c_and_zero() {
    let mut mem = vec![0u8; 0x10000];
    mem[0xDE26] = 0xAA;
    mem[0xDE27] = 0xBB;
    mem[0xDE28] = 0xCC;
    store_de26_de27(&mut mem, 0x11, 0x22);
    assert_eq!(&mem[0xDE26..0xDE29], &[0x11, 0x22, 0x00]);
    store_de26_de27(&mut mem, 0x00, 0xFF);
    assert_eq!(&mem[0xDE26..0xDE29], &[0x00, 0xFF, 0x00]);
}
