"""Check the bank $00 leaf routines against the original ROM bytes.

Each routine runs on LeafCpu from its entry address and on the native
counterpart through the combat probe; the case lists are generated once
and fed to both sides unchanged.
"""
import os
import random
import subprocess
import unittest
from pathlib import Path

from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]
ROM = ROOT / 'Dragon_Warrior_Monsters.gbc'


def pregenerate():
    """Concrete case lists, generated once and shared by both sides."""
    rng = random.Random(0x0AD4)
    cases = {}

    edges = [0x0000, 0x0001, 0x7FFF, 0x8000, 0xFFFE, 0xFFFF]
    values = [0x00, 0x01, 0x7F, 0x80, 0xEF, 0xF0, 0xFE, 0xFF]
    cases['store_digit'] = [(hl, a) for hl in edges for a in values]
    cases['store_digit'] += [(rng.randrange(0x10000), rng.randrange(0x100))
                             for _ in range(500)]

    edges = [0x0000, 0x8000, 0xFFFC, 0xFFFD, 0xFFFE, 0xFFFF]
    values = [0x00, 0x01, 0xA5, 0xFF]
    cases['fill4'] = [(hl, a) for hl in edges for a in values]
    cases['fill4'] += [(rng.randrange(0x10000), rng.randrange(0x100))
                       for _ in range(500)]

    cases['rot2'] = list(range(0x100))
    cases['rot2'] += [rng.randrange(0x100) for _ in range(300)]

    edges = [0x00, 0x01, 0x7F, 0x80, 0xFE, 0xFF]
    cases['bump_cd90'] = list(edges)
    cases['bump_cd90'] += [rng.randrange(0x100) for _ in range(500)]

    hl_edges = [0x0000, 0x0001, 0x7FFF, 0x8000, 0xFFFE, 0xFFFF]

    cases['jump_target'] = [(hl, w) for hl in hl_edges
                            for w in (0x0100, 0x0234, 0x4000, 0x8000, 0xFFFE)]
    cases['jump_target'] += [(rng.randrange(0x10000), rng.randrange(0x0100, 0xFFFF))
                             for _ in range(500)]

    cases['slot'] = [(hl,) for hl in hl_edges]
    cases['slot'] += [(rng.randrange(0x10000),) for _ in range(500)]

    def frame_af():
        return ((rng.randrange(0x100) << 8)
                | (rng.randrange(2) << 7) | (rng.randrange(2) << 4))

    cases['save_frame'] = [((a << 8) | (z << 7) | (c << 4), bc, 0x8000, 0xC0DE)
                           for a in (0x00, 0x01, 0x7F, 0x80, 0xFF)
                           for z in (0, 1) for c in (0, 1)
                           for bc in (0x0000, 0xFFFF, 0x1234)]
    cases['save_frame'] += [(frame_af(), rng.randrange(0x10000),
                             rng.randrange(0x10000), rng.randrange(0x10000))
                            for _ in range(500)]
    cases['restore_frame'] = list(cases['save_frame'])

    stat_edges = [0x00, 0x01, 0x7F, 0x80, 0xFE, 0xFF]
    cases['stat_busy'] = list(stat_edges)
    cases['stat_busy'] += [rng.randrange(0x100) for _ in range(500)]

    lcdc_edges = [0x00, 0x01, 0x3F, 0x40, 0x7F, 0x80, 0xC7, 0xFF]
    cases['lcdc_set_bit6'] = list(lcdc_edges)
    cases['lcdc_set_bit6'] += [rng.randrange(0x100) for _ in range(500)]
    cases['lcdc_clear_high'] = list(cases['lcdc_set_bit6'])

    cases['hram_1227'] = [(a, i0, iff) for a in (0x00, 0xFF, 0x42)
                          for i0 in (0x00, 0xFF) for iff in (0x00, 0xFF)]
    cases['hram_1227'] += [(rng.randrange(0x100), rng.randrange(0x100),
                            rng.randrange(0x100)) for _ in range(500)]

    cases['hram_11de'] = [(i0, iff) for i0 in (0x00, 0xFF)
                          for iff in (0x00, 0xE2, 0xE3, 0xFF)]
    cases['hram_11de'] += [(rng.randrange(0x100), rng.randrange(0x100))
                           for _ in range(500)]

    cases['lcdc_stat_127f'] = [(a, ist, ilc) for a in (0x00, 0xFF, 0x91)
                               for ist in (0x00, 0xFF) for ilc in (0x00, 0xFF)]
    cases['lcdc_stat_127f'] += [(rng.randrange(0x100), rng.randrange(0x100),
                                 rng.randrange(0x100)) for _ in range(500)]

    cases['bump_c85a'] = [0x00, 0x01, 0xFD, 0xFE, 0xFF]
    cases['bump_c85a'] += [rng.randrange(0x100) for _ in range(500)]

    # $00:$12C7 fill BC bytes at HL with A. Random cases keep the region inside
    # high memory (HL >= $4000, no wrap) so every store lands on both sides;
    # the explicit edges add BC = 0, a wrapping region, and regions that cover
    # the routine's own code window.
    cases['fill_bc'] = [(hl, a, bc) for hl in (0x4000, 0x7FFF, 0xC000, 0xFFFE)
                        for a in (0x00, 0x42, 0xFF)
                        for bc in (0x0000, 0x0001, 0x00FF, 0x0100)]
    cases['fill_bc'] += [(0xC000, 0x42, 0x0000), (0xFF00, 0x37, 0x0200),
                         (0x1200, 0x42, 0x0100), (0x12C7, 0x42, 0x0010),
                         (0x3FFF, 0x42, 0x0002), (0x0000, 0xA5, 0x0003)]
    fill_random = []
    while len(fill_random) < 500:
        hl = rng.randrange(0x4000, 0x10000)
        a = rng.randrange(0x100)
        bc = rng.randrange(1, 0x10000)
        if hl + bc > 0x10000:
            continue
        fill_random.append((hl, a, bc))
    cases['fill_bc'] += fill_random

    # $00:$09BD divide A by E. Random HL stays in high memory; the edges add
    # the code window ($09C4-$09C6, the store clobbers the routine tail) and
    # the wrap at $FFFF.
    cases['div_e'] = [(hl, a, e) for hl in (0x4000, 0xC000, 0xFFFF)
                      for a in (0x00, 0x01, 0x7F, 0x80, 0xFF)
                      for e in (0x01, 0x02, 0x7F, 0xFF)]
    cases['div_e'] += [(0x09C4, 0x07, 0x02), (0x09C5, 0x07, 0x02),
                       (0x09C6, 0x07, 0x02), (0x09BD, 0xFF, 0x01),
                       (0x0100, 0x0A, 0x03), (0x2000, 0xFF, 0x0F)]
    cases['div_e'] += [(rng.randrange(0x4000, 0x10000), rng.randrange(0x100),
                        rng.randrange(1, 0x100)) for _ in range(500)]

    # $00:$24AF / $00:$24B9 clamp [HL] after adding / subtracting E. The edges
    # add the code windows ($24AF-$24B8 and $24B9-$24C2) where the store
    # clobbers the routine tail; there the initial [HL] is the ROM byte itself.
    clamp_values = (0x00, 0x01, 0x10, 0x7F, 0x80, 0xF0, 0xFE, 0xFF)
    clamp_es = (0x00, 0x01, 0x10, 0x20, 0x7F, 0x80, 0xFF)
    cases['clamp_add_e'] = [(hl, v, e, c) for hl in (0x4000, 0xC000)
                            for v in clamp_values for e in clamp_es
                            for c in (0x00, 0x30, 0xFF)]
    cases['clamp_add_e'] += [(0x24AF, 0, 0x20, 0x30), (0x24B7, 0, 0x20, 0x30),
                             (0x24B8, 0, 0x20, 0x30), (0x0100, 0x10, 0x20, 0x30)]
    cases['clamp_add_e'] += [(rng.randrange(0x4000, 0x10000), rng.randrange(0x100),
                              rng.randrange(0x100), rng.randrange(0x100))
                             for _ in range(500)]
    cases['clamp_sub_e'] = [(hl, v, e, c) for hl in (0x4000, 0xC000)
                            for v in clamp_values for e in clamp_es
                            for c in (0x00, 0x30, 0xFF)]
    cases['clamp_sub_e'] += [(0x24B9, 0, 0x20, 0x30), (0x24C1, 0, 0x20, 0x30),
                             (0x24C2, 0, 0x20, 0x30), (0x0100, 0x10, 0x20, 0x30)]
    cases['clamp_sub_e'] += [(rng.randrange(0x4000, 0x10000), rng.randrange(0x100),
                              rng.randrange(0x100), rng.randrange(0x100))
                             for _ in range(500)]

    # $00:$2F6C / $00:$2FF6 scale A and add it to HL; $2FF6 loads the word.
    cases['shl3_add'] = [(hl, a) for hl in (0x0000, 0x00FF, 0x7FFF, 0x8000, 0xFFFE, 0xFFFF)
                         for a in (0x00, 0x01, 0x1F, 0x20, 0x7F, 0x80, 0xFF)]
    cases['shl3_add'] += [(rng.randrange(0x10000), rng.randrange(0x100))
                          for _ in range(500)]
    # $2FF6 reads the word at HL + (A*2 & $FF); keep that address out of the
    # routine's own code window ($2FF6-$3000) so the oracle prefill cannot
    # clobber the bytes it is about to execute.
    shl1_random = []
    while len(shl1_random) < 500:
        hl = rng.randrange(0x10000)
        a = rng.randrange(0x100)
        lo = rng.randrange(0x100)
        hi = rng.randrange(0x100)
        if 0x2FF5 <= (hl + ((a * 2) & 0xFF)) & 0xFFFF <= 0x3000:
            continue
        shl1_random.append((hl, a, lo, hi))
    cases['shl1_load'] = [(hl, a, lo, hi)
                          for hl in (0x0000, 0x4000, 0xC000, 0xFFFF)
                          for a in (0x00, 0x01, 0x7F, 0x80, 0xFF)
                          for lo, hi in ((0x34, 0x12), (0x00, 0xFF), (0xCD, 0xAB))]
    cases['shl1_load'] += shl1_random

    # $00:$3A48 gate on ($DE1C & $DE1F). The edges add the all-zero, all-one
    # and single-bit-overlap masks; the random cases cover the rest.
    cases['de1c_gate'] = [(de1c, de1f)
                          for de1c, de1f in ((0x00, 0x00), (0x00, 0xFF), (0xFF, 0x00),
                                             (0xFF, 0xFF), (0x81, 0x80), (0x03, 0x04),
                                             (0x0F, 0xF0), (0x80, 0x7F))]
    cases['de1c_gate'] += [(rng.randrange(0x100), rng.randrange(0x100))
                           for _ in range(500)]

    # $00:$0521 register shuffle. B straddles the six-decrement wrap; C, L and
    # A cover the bit patterns the dead writes overwrite.
    cases['rst00_shuffle'] = [(b, c, l, a)
                              for b in (0x00, 0x01, 0x05, 0x06, 0x07, 0xFF)
                              for c in (0x00, 0x80, 0xFF)
                              for l in (0x00, 0x7F, 0xFF)
                              for a in (0x00, 0x10, 0x90, 0xFF)]
    cases['rst00_shuffle'] += [(rng.randrange(0x100), rng.randrange(0x100),
                                rng.randrange(0x100), rng.randrange(0x100))
                               for _ in range(500)]

    # $00:$1240 / $00:$1AAD / $00:$1AB9 wait for LCDC bit 1. The edges add the
    # busy (bit 1 set) and clear (bit 1 set... 0x9D clears it) bytes; the
    # random cases draw a full LCDC byte and BGP / stored value.
    lcdc_busy_edges = [0x00, 0x02, 0x9D, 0x9F, 0xFD, 0xFF]
    cases['lcdc_wait_c8a1'] = [(lcdc, c8a1) for lcdc in lcdc_busy_edges
                               for c8a1 in (0x00, 0xE7, 0xFF)]
    cases['lcdc_wait_c8a1'] += [(rng.randrange(0x100), rng.randrange(0x100))
                                for _ in range(500)]

    hl_store_edges = [0x0000, 0x4000, 0x7FFF, 0xC000, 0xFFFE, 0xFFFF]
    store_values = [0x00, 0x42, 0xFF]
    cases['vblank_store'] = [(hl, a, lcdc) for hl in hl_store_edges
                             for a in store_values for lcdc in lcdc_busy_edges]
    # Keep the random HL out of the two routines' own code windows
    # ($1AAD-$1AC4) so the store cannot clobber the ret it falls through to.
    vblank_random = []
    while len(vblank_random) < 500:
        hl = rng.randrange(0x10000)
        a = rng.randrange(0x100)
        lcdc = rng.randrange(0x100)
        if 0x1AAD <= hl <= 0x1AC8:
            continue
        vblank_random.append((hl, a, lcdc))
    cases['vblank_store'] += vblank_random
    cases['vblank_store_inc'] = [(hl, a, lcdc) for hl in hl_store_edges
                                 for a in store_values for lcdc in lcdc_busy_edges]
    cases['vblank_store_inc'] += vblank_random

    cases['store_de26'] = [(b, c) for b in (0x00, 0x01, 0xFF)
                           for c in (0x00, 0x7F, 0xFF)]
    cases['store_de26'] += [(rng.randrange(0x100), rng.randrange(0x100))
                            for _ in range(500)]
    return cases


class HomeLeafChecks(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cases = pregenerate()
        if not ROM.exists():
            raise unittest.SkipTest('requires the local ROM')
        cls.rom = ROM.read_bytes()
        cls.probe = Path(os.environ.get(
            'DWM_COMBAT_PROBE', ROOT / 'target' / 'debug' / 'combat-probe'))
        if not cls.probe.exists():
            raise unittest.SkipTest('run make check to build the native probe')

    def run_probe(self, mode, rows):
        run = subprocess.run([str(self.probe), mode],
                             input=''.join(' '.join(map(str, row)) + '\n' for row in rows),
                             capture_output=True, text=True, check=True)
        lines = [[int(x) for x in line.split()] for line in run.stdout.splitlines() if line.strip()]
        self.assertEqual(len(lines), len(rows), f'{mode} returned one row per input')
        return lines

    def test_store_digit_matches_the_rom(self):
        cases = self.cases['store_digit']
        native = self.run_probe('--home-store-digit', cases)
        for (hl, a), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.set_pair(2, hl)
            cpu.reg[7] = a
            cpu.run(0x0AD4, budget=16)
            expected = [cpu.mem[hl], cpu.mem[(hl + 1) & 0xFFFF], (hl + 1) & 0xFFFF, cpu.reg[7]]
            self.assertEqual(expected, actual, f'$00:$0AD4 hl={hl:04X} a={a:02X}')

    def test_fill4_matches_the_rom(self):
        cases = self.cases['fill4']
        native = self.run_probe('--home-fill4', cases)
        for (hl, a), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.set_pair(2, hl)
            cpu.reg[7] = a
            cpu.run(0x1412, budget=16)
            expected = [cpu.mem[(hl + offset) & 0xFFFF] for offset in range(4)]
            expected += [(hl + 4) & 0xFFFF, cpu.reg[7]]
            self.assertEqual(expected, actual, f'$00:$1412 hl={hl:04X} a={a:02X}')

    def test_rot2_matches_both_rom_fragments(self):
        cases = self.cases['rot2']
        native = self.run_probe('--home-rot2', [(d,) for d in cases])
        for d, actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.reg[2] = d
            cpu.stubs[0x19FB] = lambda c: None
            cpu.run(0x19F6, budget=16)
            self.assertEqual([cpu.reg[2], cpu.reg[7], int(cpu.zero), int(cpu.carry)], actual,
                             f'$00:$19F6 d={d:02X}')
        for d, actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.reg[2] = d
            cpu.stubs[0x1A91] = lambda c: None
            cpu.run(0x1A8C, budget=16)
            self.assertEqual([cpu.reg[2], cpu.reg[7], int(cpu.zero), int(cpu.carry)], actual,
                             f'$00:$1A8C d={d:02X}')

    def test_bump_cd90_matches_the_rom(self):
        cases = self.cases['bump_cd90']
        native = self.run_probe('--home-bump-cd90', [(v,) for v in cases])
        for value, actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xCD90] = value
            cpu.run(0x3CE8, budget=16)
            self.assertEqual([cpu.mem[0xCD90]], actual, f'$00:$3CE8 v={value:02X}')

    def test_indirect_jump_target_matches_the_rom(self):
        cases = self.cases['jump_target']
        native = self.run_probe('--home-jump-target',
                                [(hl, w & 0xFF, w >> 8) for hl, w in cases])
        for (hl, w), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.set_pair(2, hl)
            cpu.mem[hl] = w & 0xFF
            cpu.mem[(hl + 1) & 0xFFFF] = w >> 8
            hit = []
            cpu.stubs[w] = lambda c: hit.append(w)
            cpu.run(0x0008, budget=16)
            self.assertEqual(actual, [w], f'$00:$0008 hl={hl:04X} w={w:04X}')
            self.assertEqual(hit, [w], f'$00:$0008 hl={hl:04X} w={w:04X} rom jump')

    def test_vblank_vector_matches_the_rom(self):
        native = self.run_probe('--home-vblank', [(0,)])
        self.assertEqual(native, [[0x036E]])
        self.assertEqual(self.rom[0x0040:0x0044], bytes([0xF3, 0xC3, 0x6E, 0x03]))
        jp_target = self.rom[0x0042] | (self.rom[0x0043] << 8)
        self.assertEqual(jp_target, 0x036E)
        cpu = LeafCpu(self.rom, 1)
        hit = []
        cpu.stubs[0x036E] = lambda c: hit.append(0x036E)
        cpu.run(0x0040, budget=16)
        self.assertEqual(hit, [0x036E])

    def test_far_call_slot_matches_the_rom(self):
        cases = self.cases['slot']
        native = self.run_probe('--home-slot', cases)
        for (hl,), actual in zip(cases, native):
            slot = actual[0]
            cpu = LeafCpu(self.rom, 1)
            cpu.set_pair(2, hl)
            cpu.mem[slot] = 0x34
            cpu.mem[(slot + 1) & 0xFFFF] = 0x12
            hit = []
            cpu.stubs[0x1234] = lambda c: hit.append(0x1234)
            cpu.stubs[0x002A] = lambda c: None
            cpu.run(0x0021, budget=16)
            self.assertEqual(slot, 0x4001 + (hl & 0xFF), f'$00:$0021 hl={hl:04X}')
            self.assertEqual(hit, [0x1234],
                             f'$00:$0021 hl={hl:04X} rom slot {slot:04X}')

    def test_save_frame_matches_the_rom(self):
        cases = self.cases['save_frame']
        native = self.run_probe('--home-save-frame', cases)
        for (af, bc, de, hl), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.set_pair(3, af)
            cpu.set_pair(0, bc)
            cpu.set_pair(1, de)
            cpu.set_pair(2, hl)
            cpu.stubs[0x0066] = lambda c: c.stack.append(0xFFFF)
            cpu.run(0x0061, budget=16)
            self.assertEqual(actual, cpu.stack,
                             f'$00:$0061 af={af:04X} bc={bc:04X} de={de:04X} hl={hl:04X}')

    def test_restore_frame_matches_the_rom(self):
        cases = self.cases['restore_frame']
        native = self.run_probe('--home-restore-frame', cases)
        tramp = bytes([0xF5, 0xC5, 0xD5, 0xE5, 0xC3, 0x40, 0x2F])
        for (af, bc, de, hl), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xC000:0xC000 + len(tramp)] = tramp
            cpu.set_pair(3, af)
            cpu.set_pair(0, bc)
            cpu.set_pair(1, de)
            cpu.set_pair(2, hl)
            cpu.stubs[0x2F44] = lambda c: None
            cpu.run(0xC000, budget=32)
            self.assertEqual(actual,
                             [cpu.pair(2), cpu.pair(1), cpu.pair(0), cpu.pair(3)],
                             f'$00:$2F40 af={af:04X} bc={bc:04X} de={de:04X} hl={hl:04X}')

    def test_stat_busy_matches_the_rom(self):
        cases = self.cases['stat_busy']
        native = self.run_probe('--home-stat-busy', [(s,) for s in cases])
        for stat, actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xFF02] = stat
            try:
                cpu.run(0x1220, budget=64)
                rom_busy = False
            except ValueError:
                rom_busy = True
            self.assertEqual(actual, [int(rom_busy)], f'$00:$1220 stat={stat:02X}')

    def test_lcdc_set_bit6_matches_the_rom(self):
        cases = self.cases['lcdc_set_bit6']
        native = self.run_probe('--home-lcdc-set-bit6', [(l,) for l in cases])
        for lcdc, actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xFF41] = lcdc
            cpu.run(0x125D, budget=16)
            self.assertEqual(actual, [cpu.mem[0xFF41]], f'$00:$125D lcdc={lcdc:02X}')

    def test_lcdc_clear_high_matches_the_rom(self):
        cases = self.cases['lcdc_clear_high']
        native = self.run_probe('--home-lcdc-clear-high', [(l,) for l in cases])
        for lcdc, actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xFF41] = lcdc
            cpu.run(0x1264, budget=16)
            self.assertEqual(actual, [cpu.mem[0xFF41]], f'$00:$1264 lcdc={lcdc:02X}')

    def test_hram_write_1227_matches_the_rom(self):
        cases = self.cases['hram_1227']
        native = self.run_probe('--home-hram-1227', cases)
        for (a, i0, iff), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xFF0F] = i0
            cpu.mem[0xFFFF] = iff
            cpu.reg[7] = a
            cpu.run(0x1227, budget=16)
            self.assertEqual(actual, [cpu.mem[0xFF0F], cpu.mem[0xFFFF]],
                             f'$00:$1227 a={a:02X} i0={i0:02X} iff={iff:02X}')

    def test_bump_c85a_matches_the_rom(self):
        cases = self.cases['bump_c85a']
        native = self.run_probe('--home-bump-c85a', [(v,) for v in cases])
        for value, actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xC85A] = value
            cpu.stubs[0x18ED] = lambda c: None
            cpu.run(0x18E5, budget=16)
            self.assertEqual(actual, [cpu.mem[0xC85A]], f'$00:$18E5 v={value:02X}')

    def test_hram_mask_11de_matches_the_rom(self):
        cases = self.cases['hram_11de']
        native = self.run_probe('--home-hram-11de', cases)
        for (i0, iff), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xFF0F] = i0
            cpu.mem[0xFFFF] = iff
            cpu.stubs[0x11E7] = lambda c: None
            cpu.run(0x11DE, budget=16)
            self.assertEqual(actual, [cpu.mem[0xFF0F], cpu.mem[0xFFFF]],
                             f'$00:$11DE i0={i0:02X} iff={iff:02X}')

    def test_lcdc_stat_127f_matches_the_rom(self):
        cases = self.cases['lcdc_stat_127f']
        native = self.run_probe('--home-lcdc-stat-127f', cases)
        for (a, ist, ilc), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xFF02] = ist
            cpu.mem[0xFF01] = ilc
            cpu.reg[7] = a
            cpu.run(0x127F, budget=16)
            self.assertEqual(actual, [cpu.mem[0xFF02], cpu.mem[0xFF01]],
                             f'$00:$127F a={a:02X} ist={ist:02X} ilc={ilc:02X}')

    def test_fill_bc_matches_the_rom(self):
        cases = self.cases['fill_bc']
        native = self.run_probe('--home-fill-bc', cases)
        for (hl, a, bc), actual in zip(cases, native):
            count = bc if bc else 0x10000
            canary_off = max(bc, 1)
            canary_addr = (hl + canary_off) & 0xFFFF
            # Native side: flat memory, every store lands. The canary sits one
            # byte past the region (BC >= 1) or inside it (BC = 0).
            native_expected = [(hl + count) & 0xFFFF, a,
                               a if bc == 0 else (0xA0 + bc) & 0xFF]
            self.assertEqual(actual, native_expected,
                             f'$00:$12C7 hl={hl:04X} a={a:02X} bc={bc:04X} native')
            # ROM side: protected stores. A low HL keeps the ROM byte because
            # the store is discarded; the canary is pre-seeded one byte past
            # the region so an off-by-one fill would overwrite it.
            cpu = LeafCpu(self.rom, 1)
            cpu.rom_protect = True
            cpu.mem[canary_addr] = (0xA0 + canary_off) & 0xFF
            cpu.set_pair(2, hl)
            cpu.reg[7] = a
            cpu.set_pair(0, bc)
            cpu.run(0x12C7, budget=7 * count + 64)
            mem_hl = a if hl >= 0x4000 else self.rom[hl]
            if bc >= 1 or canary_addr < 0x4000:
                canary = (0xA0 + canary_off) & 0xFF
            else:
                canary = a
            self.assertEqual([cpu.pair(2), cpu.mem[hl], cpu.mem[canary_addr]],
                             [(hl + count) & 0xFFFF, mem_hl, canary],
                             f'$00:$12C7 hl={hl:04X} a={a:02X} bc={bc:04X} rom')

    def test_div_e_matches_the_rom(self):
        cases = self.cases['div_e']
        native = self.run_probe('--home-div-e', cases)
        for (hl, a, e), actual in zip(cases, native):
            quotient, remainder = divmod(a, e)
            self.assertEqual(actual, [(hl + 1) & 0xFFFF, quotient, remainder],
                             f'$00:$09BD hl={hl:04X} a={a:02X} e={e:02X} native')
            cpu = LeafCpu(self.rom, 1)
            cpu.rom_protect = True
            cpu.set_pair(2, hl)
            cpu.reg[7] = a
            cpu.reg[3] = e
            cpu.run(0x09BD, budget=8 * 256 + 64)
            mem_hl = quotient if hl >= 0x4000 else self.rom[hl]
            self.assertEqual([cpu.pair(2), cpu.mem[hl], cpu.reg[7]],
                             [(hl + 1) & 0xFFFF, mem_hl, remainder],
                             f'$00:$09BD hl={hl:04X} a={a:02X} e={e:02X} rom')

    def test_clamp_add_e_matches_the_rom(self):
        cases = self.cases['clamp_add_e']
        rows = [(hl, v if hl >= 0x4000 else self.rom[hl], e, c)
                for hl, v, e, c in cases]
        native = self.run_probe('--home-clamp-add-e', rows)
        for (hl, v, e, c), actual in zip(cases, native):
            start = v if hl >= 0x4000 else self.rom[hl]
            total = start + e
            stored = c if total > 0xFF else min(total, c)
            self.assertEqual(actual, [stored, stored],
                             f'$00:$24AF hl={hl:04X} v={v:02X} e={e:02X} c={c:02X} native')
            cpu = LeafCpu(self.rom, 1)
            cpu.rom_protect = True
            if hl >= 0x4000:
                cpu.mem[hl] = v
            cpu.set_pair(2, hl)
            cpu.reg[3] = e
            cpu.reg[1] = c
            cpu.run(0x24AF, budget=32)
            mem_hl = stored if hl >= 0x4000 else self.rom[hl]
            self.assertEqual([cpu.reg[7], cpu.mem[hl]], [stored, mem_hl],
                             f'$00:$24AF hl={hl:04X} v={v:02X} e={e:02X} c={c:02X} rom')

    def test_clamp_sub_e_matches_the_rom(self):
        cases = self.cases['clamp_sub_e']
        rows = [(hl, v if hl >= 0x4000 else self.rom[hl], e, c)
                for hl, v, e, c in cases]
        native = self.run_probe('--home-clamp-sub-e', rows)
        for (hl, v, e, c), actual in zip(cases, native):
            start = v if hl >= 0x4000 else self.rom[hl]
            stored = c if start < e else max(start - e, c)
            self.assertEqual(actual, [stored, stored],
                             f'$00:$24B9 hl={hl:04X} v={v:02X} e={e:02X} c={c:02X} native')
            cpu = LeafCpu(self.rom, 1)
            cpu.rom_protect = True
            if hl >= 0x4000:
                cpu.mem[hl] = v
            cpu.set_pair(2, hl)
            cpu.reg[3] = e
            cpu.reg[1] = c
            cpu.run(0x24B9, budget=32)
            mem_hl = stored if hl >= 0x4000 else self.rom[hl]
            self.assertEqual([cpu.reg[7], cpu.mem[hl]], [stored, mem_hl],
                             f'$00:$24B9 hl={hl:04X} v={v:02X} e={e:02X} c={c:02X} rom')

    def test_shl3_add_matches_the_rom(self):
        cases = self.cases['shl3_add']
        native = self.run_probe('--home-shl3-add', cases)
        for (hl, a), actual in zip(cases, native):
            expected = (hl + ((a * 8) & 0xFF)) & 0xFFFF
            self.assertEqual(actual, [expected],
                             f'$00:$2F6C hl={hl:04X} a={a:02X} native')
            cpu = LeafCpu(self.rom, 1)
            cpu.set_pair(2, hl)
            cpu.reg[7] = a
            cpu.run(0x2F6C, budget=16)
            self.assertEqual([cpu.pair(2)], [expected],
                             f'$00:$2F6C hl={hl:04X} a={a:02X} rom')

    def test_shl1_load_matches_the_rom(self):
        cases = self.cases['shl1_load']
        native = self.run_probe('--home-shl1-load', cases)
        for (hl, a, lo, hi), actual in zip(cases, native):
            address = (hl + ((a * 2) & 0xFF)) & 0xFFFF
            word = lo | (hi << 8)
            self.assertEqual(actual, [address, word],
                             f'$00:$2FF6 hl={hl:04X} a={a:02X} native')
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[address] = lo
            cpu.mem[(address + 1) & 0xFFFF] = hi
            cpu.set_pair(2, hl)
            cpu.reg[7] = a
            cpu.run(0x2FF6, budget=16)
            self.assertEqual([cpu.pair(2)], [word],
                             f'$00:$2FF6 hl={hl:04X} a={a:02X} rom')

    def test_de1c_gate_matches_the_rom(self):
        cases = self.cases['de1c_gate']
        native = self.run_probe('--home-de1c-gate', cases)
        for (de1c, de1f), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xC000:0xC004] = bytes([0xCD, 0x48, 0x3A, 0xC9])  # call $3A48; ret
            cpu.mem[0xDE1C] = de1c
            cpu.mem[0xDE1F] = de1f
            fired = []
            cpu.stubs[0xC003] = lambda c: fired.append(1)
            cpu.run(0xC000, budget=32)
            pc, af = actual
            if fired:
                self.assertEqual((pc, af), (0xC003, cpu.pair(3)),
                                 f'$00:$3A48 de1c={de1c:02X} de1f={de1f:02X} clear')
            else:
                self.assertEqual((pc, af), (0xFFFF, cpu.pair(3)),
                                 f'$00:$3A48 de1c={de1c:02X} de1f={de1f:02X} set')

    def test_rst00_shuffle_matches_the_rom(self):
        cases = self.cases['rst00_shuffle']
        native = self.run_probe('--home-rst00-shuffle', cases)
        for (b, c, l, a), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.reg[0] = b   # B
            cpu.reg[1] = c   # C
            cpu.reg[5] = l   # L
            cpu.reg[7] = a   # A
            hit = []
            cpu.stubs[0x052D] = lambda cc: hit.append(1)
            cpu.run(0x0521, budget=32)
            self.assertEqual(hit, [1], f'$00:$0521 b={b:02X} fall-through')
            self.assertEqual(actual, [cpu.reg[2], cpu.reg[3], cpu.reg[5], cpu.reg[0]],
                             f'$00:$0521 b={b:02X} c={c:02X} l={l:02X} a={a:02X}')

    def test_lcdc_wait_c8a1_matches_the_rom(self):
        cases = self.cases['lcdc_wait_c8a1']
        native = self.run_probe('--home-lcdc-wait-c8a1', cases)
        for (lcdc, c8a1), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[0xFF41] = lcdc
            cpu.mem[0xC8A1] = c8a1
            cpu.mem[0xFF40] = 0
            try:
                cpu.run(0x1240, budget=64)
                busy = False
            except ValueError:
                busy = True
            self.assertEqual(actual, [int(busy), cpu.mem[0xFF40]],
                             f'$00:$1240 lcdc={lcdc:02X} c8a1={c8a1:02X}')

    def test_vblank_store_matches_the_rom(self):
        cases = self.cases['vblank_store']
        native = self.run_probe('--home-vblank-store', cases)
        for (hl, a, lcdc), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[hl] = 0xFF
            cpu.set_pair(2, hl)
            cpu.reg[7] = a
            cpu.mem[0xFF41] = lcdc
            try:
                cpu.run(0x1AAD, budget=64)
                busy = False
            except ValueError:
                busy = True
            self.assertEqual(actual, [int(busy), cpu.mem[hl]],
                             f'$00:$1AAD hl={hl:04X} a={a:02X} lcdc={lcdc:02X}')

    def test_vblank_store_inc_matches_the_rom(self):
        cases = self.cases['vblank_store_inc']
        native = self.run_probe('--home-vblank-store-inc', cases)
        for (hl, a, lcdc), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.mem[hl] = 0xFF
            cpu.set_pair(2, hl)
            cpu.reg[7] = a
            cpu.mem[0xFF41] = lcdc
            try:
                cpu.run(0x1AB9, budget=64)
                busy = False
            except ValueError:
                busy = True
            self.assertEqual(actual, [int(busy), cpu.pair(2), cpu.mem[hl]],
                             f'$00:$1AB9 hl={hl:04X} a={a:02X} lcdc={lcdc:02X}')

    def test_store_de26_matches_the_rom(self):
        cases = self.cases['store_de26']
        native = self.run_probe('--home-store-de26', cases)
        for (b, c), actual in zip(cases, native):
            cpu = LeafCpu(self.rom, 1)
            cpu.reg[0] = b
            cpu.reg[1] = c
            cpu.mem[0xDE26] = 0xAA
            cpu.mem[0xDE27] = 0xBB
            cpu.mem[0xDE28] = 0xCC
            cpu.run(0x336D, budget=16)
            self.assertEqual(actual, [cpu.mem[0xDE26], cpu.mem[0xDE27], cpu.mem[0xDE28]],
                             f'$00:$336D b={b:02X} c={c:02X}')

    def test_every_case_list_holds_at_least_five_hundred_inputs(self):
        for name, cases in self.cases.items():
            self.assertGreaterEqual(len(cases), 500, name)


if __name__ == '__main__':
    unittest.main()