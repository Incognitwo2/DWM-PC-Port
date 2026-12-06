"""Oracle for the bank $02 field-menu routines translated onto `Home`.

`tools/sm83_to_rust.py` turns each ROM routine into a native function in
`src/bank02_routines.rs`; `tests/bank02_units.json` lists the routines with
the call targets stubbed on both sides, the RAM bytes they read and the
jump-table index ranges. Each routine runs from its ROM entry with bank $02
mapped at $4000 (LeafCpu) and through `home-probe` on the same seeded state;
registers, flags, the RAM diff and the ordered log of ROM writes and outside
calls must agree. `BANK02_COVERAGE=1` also prints the blocks no seed reached.
"""
import json
import os
import random
import unittest
from pathlib import Path

import test_rom_home_routines as base
from test_rom_home_routines import HomeHarness, SPECS, base_regs, run_rom, spec

UNITS = json.loads((Path(__file__).with_name('bank02_units.json')).read_text())['units']
# per-routine seed hints: {address: {'regs': {...}, 'seeds': {addr: value or (lo, hi)}}}
def _bank02_script_triples():
    """(i1, i2, i3) script-byte triples whose `$40B3` lookup is a command the `$409C` dispatcher
    handles: its `rst $00` (opcode `$FE`) only has five entries, a larger argument jumps through
    whatever follows the table, which the native port cannot mirror."""
    rom = (Path(__file__).resolve().parent.parent / 'Dragon_Warrior_Monsters.gbc').read_bytes()
    bank = rom[2 * 0x4000:3 * 0x4000]

    def word(a):
        if not 0x4000 <= a < 0x7FFF:
            raise IndexError(a)
        return bank[(a & 0x3FFF)] | bank[(a & 0x3FFF) + 1] << 8
    out = []
    for i1 in range(8):
        try:
            p1 = word(0x40E3 + 2 * i1)
            for i2 in range(16):
                p2 = word(p1 + 2 * i2)
                for i3 in range(24):
                    cb = word(p2 + 2 * i3)
                    c, b = cb & 255, cb >> 8
                    if c != 0xFE or b <= 4:
                        out.append((i1, i2, i3))
        except IndexError:
            continue
    return out


TRIPLES = _bank02_script_triples()
HINTS = {
    0x409C: {'triples': (0xC900, TRIPLES)},
}
# routines whose branches the default 40 seeded cases leave partly unvisited run more
MORE_CASES = set()
# routines that run long (whole-screen redraws) get a bigger ROM instruction budget
BUDGET = {a: 24000000 for a in (0x4E9F, 0x4EBF, 0x4F85, 0x5012, 0x509F)}
# the scene setups decompress whole tile sets on the ROM CPU: fewer seeded cases
FEW = {a: 6 for a in BUDGET}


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
        if 'triples' in hint:
            ptr, triples = hint['triples']
            ptr += rng.randrange(0, 0x100)
            seeds[0xD7B4], seeds[0xD7B5] = ptr & 255, ptr >> 8
            for k, v in enumerate(rng.choice(triples)):
                seeds[ptr + 1 + k] = v
        return regs, seeds
    return gen


for unit in UNITS:
    spec(unit['name'], unit['addr'], make_gen(unit), out=unit['out'],
         n=600 if unit['addr'] in MORE_CASES else FEW.get(unit['addr'], 40),
         budget=BUDGET.get(unit['addr'], 400000),
         bank=2, terminating=True)


class Bank02Checks(HomeHarness):
    def test_coverage_report(self):
        if not os.environ.get('BANK02_COVERAGE'):
            self.skipTest('set BANK02_COVERAGE=1')
        for unit in UNITS:
            s = SPECS[unit['name']]
            rng = random.Random(1)
            seen = set()
            for _ in range(s['n']):
                regs, seeds = s['gen'](rng)
                try:
                    cpu = base.HomeCpu(self.rom, 2)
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
    setattr(Bank02Checks, f"test_{_unit['name']}_matches_the_rom", _make(_unit['name']))
