"""Run the gate NPC event handlers `$04:$6A61`-`$6BDF` (opcodes `$53`-`$59`) from the ROM and
compare the observable state with `Game::gate_event` (`combat-probe --gate-event`).

Both sides start from the same RNG state, gold, bag and party stats and report the RNG state,
`D8E1`, the text subject buffers `C180`/`C190`, the gold, the bag and the party's six stats.
The ROM's bag is the 20-slot byte array `CA51` (`0`/`$FF` free); the port keeps a compact list.
"""
import os
import random
import subprocess
import unittest
from pathlib import Path

from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]
HANDLERS = {0x52: 0x69A9, 0x54: 0x6ACE, 0x55: 0x6AFA, 0x56: 0x6B3A, 0x57: 0x6B73, 0x59: 0x6BDF}
# far calls (`rst $10`) and the script word reader are outside the handlers' own effects
STUBS = (0x0010,)
RECORD = 0x95
STAT_AT = (0x13, 0x17, 0x19, 0x1B, 0x1D, 0x1F)


def rom_run(rom, rng_state, op, arg, gold, bag, party):
    cpu = LeafCpu(rom, 4)
    m = cpu.mem
    for at in STUBS:
        cpu.stubs[at] = lambda _c: None
    # the word reader `$71EF` returns the script argument in BC
    def read_word(c):
        c.reg[0], c.reg[1] = arg >> 8, arg & 255
    cpu.stubs[0x71EF] = read_word
    # `$097A` (subject text: kind H, value L, buffer DE) and `$09C7` (a 24-bit number in
    # `FFD5`-`FFD7` for the buffer at HL) hand the text to bank `$41`/`$01` code; the port keeps
    # the same kind/value bytes in `C180`/`C190`, so the oracle records them the same way.
    def subject(c):
        at = c.reg[2] << 8 | c.reg[3]
        c.mem[at], c.mem[at + 1] = c.reg[4], c.reg[5]
    def number(c):
        at = c.reg[4] << 8 | c.reg[5]
        c.mem[at] = 1
        c.mem[at + 1], c.mem[at + 2], c.mem[at + 3] = c.mem[0xFFD5], c.mem[0xFFD6], c.mem[0xFFD7]
    cpu.stubs[0x097A] = subject
    cpu.stubs[0x09C7] = number
    m[0xC899], m[0xC89A] = rng_state >> 8, rng_state & 255
    for i in range(3):
        m[0xCA4B + i] = gold >> (8 * i) & 255
    for i in range(20):
        m[0xCA51 + i] = bag[i] if i < len(bag) else 0
    m[0xCA8E] = m[0xCA8F] = m[0xCA90] = 0xFF  # unused team slots
    for i, stats in enumerate(party):
        m[0xCA8E + i] = i
        m[0xCB0C + i * RECORD] = stats[6]
        for off, value in zip(STAT_AT, stats[:6]):
            at = 0xCB00 + off - 0x00 + i * RECORD
            m[at], m[at + 1] = value & 255, value >> 8
    cpu.run(HANDLERS[op], budget=300000)
    out = [m[0xC899] << 8 | m[0xC89A], m[0xD8E1]]
    out += [m[a] for a in (0xC180, 0xC181, 0xC182, 0xC183, 0xC190, 0xC191)]
    out.append(m[0xCA4B] | m[0xCA4C] << 8 | m[0xCA4D] << 16)
    out += [m[a] for a in range(0xDA02, 0xDA0A)]
    items = [b for b in m[0xCA51:0xCA51 + 20] if b not in (0, 0xFF)]
    out += [len(items)] + items
    for i in range(len(party)):
        for off in STAT_AT:
            at = 0xCB00 + off + i * RECORD
            out.append(m[at] | m[at + 1] << 8)
    return out


class RomGateEventChecks(unittest.TestCase):
    def setUp(self):
        self.probe = Path(os.environ.get("DWM_COMBAT_PROBE", ROOT / "target/debug/combat-probe"))
        if not self.probe.exists():
            self.skipTest("Run make check to build the native probe")
        self.rom = (ROOT / "Dragon_Warrior_Monsters.gbc").read_bytes()

    def native(self, cases):
        lines = []
        for rng_state, op, arg, gold, bag, party in cases:
            nums = [rng_state, op, arg, gold, len(bag), *bag, len(party)]
            for stats in party:
                nums += list(stats)
            lines.append(" ".join(map(str, nums)))
        run = subprocess.run([str(self.probe), "--gate-event"], input="\n".join(lines) + "\n",
                             capture_output=True, text=True, check=True)
        return [list(map(int, line.split())) for line in run.stdout.splitlines()]

    def compare(self, op, cases):
        want = [rom_run(self.rom, c[0], op, c[2], c[3], c[4], c[5]) for c in cases]
        for case, w in zip(cases, want):
            if op == 0x52:
                # the port starts the battle here and the formation draws consume the RNG; the
                # handler's own three steps are checked through the team ids
                w[0] = 0
            if op == 0x57:
                # the merchant script's idle frames step the RNG once; the port does it in the handler
                w[0] = (w[0] * 5 + 0x1357) & 0xFFFF
            if op == 0x59 and w[1] != 0xFF:
                # text buffers: the ROM names the stat by text index `$35 + stat` and copies the
                # monster's name with `$0C80`; the port keeps the stat index and the party slot
                w[7] -= 0x35
                w[2] = w[3] = 0
        have = self.native([(c[0], op, c[2], c[3], c[4], c[5]) for c in cases])
        self.assertEqual(len(have), len(cases))
        for case, w, h in zip(cases, want, have):
            if op == 0x52:
                h[0] = 0
            if op == 0x59:
                h[2] = h[3] = 0
            self.assertEqual(h, w, case)

    def bag_cases(self, rng, n=200):
        out = []
        for _ in range(n):
            size = rng.choice([0, 1, 2, 5, 12, 19, 20])
            bag = [rng.randrange(1, 0x30) for _ in range(size)]
            out.append((rng.randrange(65536), 0, 0, 100, bag, []))
        return out

    def test_gift_items_and_bag_removal(self):
        rng = random.Random(0x5457)
        for op in (0x54, 0x57, 0x55):
            self.compare(op, self.bag_cases(rng))

    def test_tax(self):
        rng = random.Random(0x56)
        cases = [(rng.randrange(65536), 0, 0, rng.choice([0, 1, 9, 10, 11, 99, 1000, 99999, rng.randrange(100000)]), [], [])
                 for _ in range(200)]
        self.compare(0x56, cases)

    def test_master_team(self):
        rng = random.Random(0x52)
        cases = []
        for _ in range(400):
            party = [(10, 10, 10, 10, 10, 10, rng.choice([1, 5, 19, 20, 40, 60, 85, 99, rng.randrange(1, 100)]))
                     for _ in range(rng.randrange(1, 4))]
            cases.append((rng.randrange(65536), 0, 0, 100, [], party))
        for levels in ([99, 99, 99], [90, 90, 90], [100, 100, 60], [85, 85, 86], [99, 99, 58], [99, 99, 57]):
            party = [(10, 10, 10, 10, 10, 10, lv) for lv in levels]
            cases.append((rng.randrange(65536), 0, 0, 100, [], party))
        self.compare(0x52, cases)

    def test_medicine(self):
        rng = random.Random(0x59)
        cases = []
        for _ in range(300):
            party = [tuple(rng.choice([1, 10, 50, 200, 300, 500, 990, 999, rng.randrange(1000)]) for _ in range(6))
                     + (5,) for _ in range(rng.randrange(1, 4))]
            cases.append((rng.randrange(65536), 0, rng.randrange(len(party)), 100, [], party))
        self.compare(0x59, cases)

    def probe_lines(self, flag, rows):
        run = subprocess.run([str(self.probe), flag], input="".join(" ".join(map(str, r)) + "\n" for r in rows),
                             capture_output=True, text=True, check=True)
        return [int(x) for x in run.stdout.split()]

    def test_facing(self):
        """Event `$53`: the direction the NPC turns (`D7D8`), -1 when the cells coincide."""
        rng = random.Random(0x53)
        rows = []
        for _ in range(500):
            px, py = rng.randrange(0x400), rng.randrange(0x400)
            nx = rng.choice([px, px ^ 8, rng.randrange(0x400)])
            ny = rng.choice([py, py ^ 8, rng.randrange(0x400)])
            rows.append((px, py, nx, ny))
        want = []
        for px, py, nx, ny in rows:
            cpu = LeafCpu(self.rom, 4)
            m = cpu.mem
            cpu.stubs[0x454B] = lambda _c: None
            m[0xFF92], m[0xFF93], m[0xFF95], m[0xFF96] = px & 255, px >> 8, py & 255, py >> 8
            m[0xD7EA], m[0xD7EB], m[0xD7EC], m[0xD7ED] = nx & 255, nx >> 8, ny & 255, ny >> 8
            m[0xD7D8] = 0x77
            cpu.run(0x6A61, budget=2000)
            want.append(-1 if m[0xD7D8] == 0x77 else (m[0xD7D8] - 2) & 3)
        have = [-1 if t < 0 else t for t in self.probe_lines("--gate-face", rows)]
        self.assertEqual(have, want)

    def test_floor_warp(self):
        """Event `$58`: the floor index `C939` after the wizard's warp, for every floor/last pair."""
        rows = [(floor, last) for floor in range(0, 256, 3) for last in range(0, 256, 5)]
        want = []
        for floor, last in rows:
            cpu = LeafCpu(self.rom, 4)
            cpu.mem[0xC939], cpu.mem[0xC93A] = floor, last
            cpu.run(0x6BA0, budget=2000)
            want.append(cpu.mem[0xC939])
        self.assertEqual(self.probe_lines("--gate-warp", rows), want)


if __name__ == "__main__":
    unittest.main()
