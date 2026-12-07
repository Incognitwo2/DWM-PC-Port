"""Oracle for the bank $13 field-menu routines translated onto `Home`.

`tools/sm83_to_rust.py` turns each ROM routine into a native function in
`src/bank13_routines.rs`; `tests/bank13_units.json` lists the routines with
the call targets stubbed on both sides, the RAM bytes they read and the
jump-table index ranges. Each routine runs from its ROM entry with bank $13
mapped at $4000 (LeafCpu) and through `home-probe` on the same seeded state;
registers, flags, the RAM diff and the ordered log of ROM writes and outside
calls must agree. `BANK13_COVERAGE=1` also prints the blocks no seed reached.
"""
import json
import os
import random
import unittest
from pathlib import Path

import test_rom_home_routines as base
from test_rom_home_routines import HomeHarness, SPECS, base_regs, run_rom, spec

UNITS = json.loads((Path(__file__).with_name('bank13_units.json')).read_text())['units']
# per-routine seed hints: {address: {'regs': {...}, 'seeds': {addr: value or (lo, hi)}}}
HINTS = {
    # C908 indexes the nine-entry word table at $773D
    0x73EB: {'seeds': {0xC908: (0, 9)}},
    0x75E1: {'seeds': {0xC908: (0, 9)}},
    # HL points into that word table
    0x76C4: {'regs': {'h': 0x77, 'l': [0x3D + 2 * k for k in range(9)]}},
}
# routines whose branches the default 40 seeded cases leave partly unvisited run more
MORE_CASES = set()
# routines that run long (whole-screen redraws) get a bigger ROM instruction budget
BUDGET = {}


def small(rng):
    return rng.choice((0, 0, 1, 2, 3, 4, 5, 7, 0x0F, 0x80, 0xFF, rng.randrange(256), rng.randrange(256)))


def make_gen(unit):
    reads = unit['reads']
    rst_index = unit['rst_index']
    hint = HINTS.get(unit['addr'], {})

    def gen(rng):
        regs = base_regs(rng)
        seeds = {}
        for a in rng.sample(range(0xC800, 0xCB00), 40):
            seeds[a] = small(rng)
        for a in reads:
            seeds[a] = small(rng)
        # BC is often a loop count: keep it small so the ROM loops finish
        if rng.random() < 0.8:
            regs['b'], regs['c'] = 0, rng.randrange(9)
        for hi, lo in (('d', 'e'), ('h', 'l')):
            if rng.random() < 0.7:
                p = rng.randrange(0xC000, 0xDF00)
                regs[hi], regs[lo] = divmod(p, 256)
                for k in range(-4, 24):
                    seeds.setdefault(p + k, small(rng))
        limits = {}
        for addr, n in rst_index:
            limits[addr] = min(n, limits.get(addr, n))
        for addr, n in limits.items():
            seeds[addr] = rng.randrange(n)
        for lo, hi, off, n in unit.get('rst_ptr', []):
            # the dispatch index lives `off` bytes into a struct an HRAM pointer names
            ptr = rng.randrange(0xC900, 0xCA00)
            seeds[lo], seeds[hi] = ptr & 255, ptr >> 8
            seeds[ptr + off] = rng.randrange(n)
        seeds[0xDA78] = 0  # the LZ loader's spin lock is free
        seeds[0xFF41] = rng.randrange(256) & ~2  # VRAM is accessible: the STAT waits fall through
        for r, v in hint.get('regs', {}).items():
            regs[r] = rng.randrange(*v) if isinstance(v, tuple) else rng.choice(v) if isinstance(v, list) else v
        for a, v in hint.get('seeds', {}).items():
            seeds[a] = rng.randrange(*v) if isinstance(v, tuple) else v
        return regs, seeds
    return gen


for unit in UNITS:
    spec(unit['name'], unit['addr'], make_gen(unit), out=unit['out'],
         n=600 if unit['addr'] in MORE_CASES else 40,
         budget=BUDGET.get(unit['addr'], 400000),
         bank=19, terminating=True)


class Bank13Checks(HomeHarness):
    def test_coverage_report(self):
        if not os.environ.get('BANK13_COVERAGE'):
            self.skipTest('set BANK13_COVERAGE=1')
        for unit in UNITS:
            s = SPECS[unit['name']]
            rng = random.Random(1)
            seen = set()
            for _ in range(s['n']):
                regs, seeds = s['gen'](rng)
                try:
                    cpu = base.HomeCpu(self.rom, 19)
                    cpu.visited = seen
                    for a, v in seeds.items():
                        cpu.mem[a] = v
                    cpu.reg = [regs['b'], regs['c'], regs['d'], regs['e'], regs['h'], regs['l'], 0, regs['a']]
                    cpu.zero, cpu.carry = bool(regs['zero']), bool(regs['carry'])
                    for t in s['out']:
                        cpu.stubs[t] = lambda c: None
                    cpu.run(s['entry'], budget=s['budget'])
                except ValueError:
                    pass
            miss = [b for b in unit['blocks'] if b not in seen]
            if miss:
                print(f"{unit['name']}: {len(miss)}/{len(unit['blocks'])} blocks missed: "
                      + ' '.join(f'{b:04X}' for b in miss[:12]))


def _make(name):
    def test(self):
        self.check(name)
    test.__name__ = f'test_{name}_matches_the_rom'
    return test


for _unit in UNITS:
    setattr(Bank13Checks, f"test_{_unit['name']}_matches_the_rom", _make(_unit['name']))
