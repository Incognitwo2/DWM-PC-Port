"""Event opcode $16 (`$04:$5BD4`) only touches display state.

The handler calls `$00:$2518` (party sprites into the shadow OAM at `$C1C0`) and
`$00:$25F1` (the party strip in the BG map at `$9A00`). Run from the ROM on seeded
states, every write must land in the shadow OAM, the `$9A00` strip or the HRAM
scratch byte `$FFD5`; no game state (flags, party, actors) changes. The native port
redraws sprites and the strip from game state every frame, so skipping the call is
equivalent, which is what makes the opcode verified in docs/STORY_PARITY.md.
"""
import random
import unittest

import test_rom_home_routines as base
from test_rom_home_routines import base_regs, run_rom, spec

OUT = (0x0010,)


def gen(rng):
    regs = base_regs(rng)
    seeds = {a: rng.choice((0, 1, 2, 3, 4, 5, 0x80, 0xFF, rng.randrange(256)))
             for a in rng.sample(range(0xC800, 0xCB00), 60)}
    seeds[0xCA8D] = rng.randrange(5)  # party size
    seeds[0xFF41] = 0
    return regs, seeds


spec('story_op16', 0x5BD4, gen, out=OUT, bank=4, terminating=True, budget=400000)


class Op16Writes(base.HomeHarness):
    def test_only_display_state_is_written(self):
        rng = random.Random(0x16)
        for _ in range(150):
            regs, seeds = gen(rng)
            _, diff, log = run_rom(self.rom, 'story_op16', regs, seeds)
            self.assertEqual(log, [])
            for addr, _ in diff:
                shadow_oam = 0xC1C0 <= addr < 0xC200
                strip = 0x9A00 <= addr < 0x9A40
                self.assertTrue(shadow_oam or strip or addr == 0xFFD5, hex(addr))


if __name__ == '__main__':
    unittest.main()
