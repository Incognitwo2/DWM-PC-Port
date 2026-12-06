"""Oracle for the bank $0A field-menu routines translated onto `Home`.

`tools/sm83_to_rust.py` turns each ROM routine into a native function in
`src/bank0a_routines.rs`; `tests/bank0a_units.json` lists the routines with
the call targets stubbed on both sides, the RAM bytes they read and the
jump-table index ranges. Each routine runs from its ROM entry with bank $0A
mapped at $4000 (LeafCpu) and through `home-probe` on the same seeded state;
registers, flags, the RAM diff and the ordered log of ROM writes and outside
calls must agree. `BANK0a_COVERAGE=1` also prints the blocks no seed reached.
"""
import json
import os
import random
import unittest
from pathlib import Path

import test_rom_home_routines as base
from test_rom_home_routines import HomeHarness, SPECS, base_regs, run_rom, spec

UNITS = json.loads((Path(__file__).with_name('bank0a_units.json')).read_text())['units']
# per-routine seed hints: {address: {'regs': {...}, 'seeds': {addr: value or (lo, hi)}}}
HINTS = {
}
# routines whose branches the default 40 seeded cases leave partly unvisited run more
MORE_CASES = {0x4241, 0x4538, 0x4610, 0x474B, 0x487D, 0x4D04, 0x4DEB, 0x4ED3, 0x4F14, 0x51C1, 0x5231, 0x5927, 0x5947, 0x5971, 0x5A41, 0x5A5B, 0x5AF1, 0x5B9B, 0x5E1E, 0x61D2, 0x61F2, 0x621C, 0x6287, 0x62E8, 0x6302, 0x6398, 0x63F7, 0x645F, 0x6551, 0x6585, 0x66AA, 0x670F, 0x6764, 0x67BD, 0x6B38, 0x6B82, 0x6E3F}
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
        seeds[0xFF41] = rng.randrange(256) & ~2  # VRAM is accessible: the STAT waits fall through
        regs.update(hint.get('regs', {}))
        for a, v in hint.get('seeds', {}).items():
            seeds[a] = rng.randrange(*v) if isinstance(v, tuple) else v
        return regs, seeds
    return gen


for unit in UNITS:
    spec(unit['name'], unit['addr'], make_gen(unit), out=unit['out'],
         n=600 if unit['addr'] in MORE_CASES else 40,
         budget=BUDGET.get(unit['addr'], 400000),
         bank=10, terminating=True)


class Bank0aChecks(HomeHarness):
    def test_coverage_report(self):
        if not os.environ.get('BANK0a_COVERAGE'):
            self.skipTest('set BANK0a_COVERAGE=1')
        for unit in UNITS:
            s = SPECS[unit['name']]
            rng = random.Random(1)
            seen = set()
            for _ in range(s['n']):
                regs, seeds = s['gen'](rng)
                try:
                    cpu = base.HomeCpu(self.rom, 10)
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
    setattr(Bank0aChecks, f"test_{_unit['name']}_matches_the_rom", _make(_unit['name']))
