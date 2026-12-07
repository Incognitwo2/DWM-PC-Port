"""Event `$0D` (`$04:$5968`, write one byte of an actor slot) against `Game::script_write`.

The handler stores the low byte of its third argument at `D7D2 + 32 * (actor - 1) + offset`, or
at an absolute address for actor 0. `combat-probe --script-write` reports the port's slot bytes
for the offsets it models (+0 type, +5 flags, +8/+9 patrol, +$18..+$1B pixel centre); the ROM
run says what each byte must hold.

The offsets the game's scripts write (a scan of every script in banks `$0C`-`$0F`) are 0, 5, 8,
`$10`, `$14`, `$18` and `$1A`, plus the absolute `$FF90` for actor 0. The port ignores `$10` and
`$14` (one GreatLog script each); `test_ignored_offsets_are_not_read` shows none of the bank `$06`
actor routines reads them.
"""
import os
import random
import subprocess
import unittest
from pathlib import Path

from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]
SLOT = 0xD7D2
TRACKED = (0, 5, 8, 9, 0x18, 0x19, 0x1A, 0x1B)


def rom_write(rom, actor, field, value, image):
    cpu = LeafCpu(rom, 4)
    words = iter((actor, field, value))
    def read_word(c):
        w = next(words)
        c.reg[0], c.reg[1] = w >> 8, w & 255
    cpu.stubs[0x71EF] = read_word
    cpu.stubs[0x55F5] = lambda _c: None
    m = cpu.mem
    for i, b in enumerate(image):
        m[SLOT + 32 * (actor - 1) + i if actor else 0] = b
    cpu.run(0x5968, budget=2000)
    return cpu


class ActorWriteChecks(unittest.TestCase):
    def setUp(self):
        self.probe = Path(os.environ.get("DWM_COMBAT_PROBE", ROOT / "target/debug/combat-probe"))
        if not self.probe.exists():
            self.skipTest("Run make check to build the native probe")
        self.rom = (ROOT / "Dragon_Warrior_Monsters.gbc").read_bytes()

    def test_slot_bytes_after_a_write_match_the_rom(self):
        rng = random.Random(0x0D)
        rows, want = [], []
        for _ in range(600):
            actor = rng.randrange(1, 4)
            field = rng.choice(TRACKED)
            image = [rng.randrange(256) for _ in range(32)]
            image[0] &= 0xBF  # a visible actor: the port derives `hidden` from bit 6 of the write
            value = rng.randrange(256)
            cpu = rom_write(self.rom, actor, field, value, image)
            slot = SLOT + 32 * (actor - 1)
            want.append([cpu.mem[slot + o] for o in (0, 5, 8, 9, 0x18, 0x19, 0x1A, 0x1B)])
            px, py = image[0x18] | image[0x19] << 8, image[0x1A] | image[0x1B] << 8
            rows.append((actor, field, image[0], image[5], image[8], image[9], px, py, value))
        run = subprocess.run([str(self.probe), "--script-write"],
                             input="".join(" ".join(map(str, r)) + "\n" for r in rows),
                             capture_output=True, text=True, check=True)
        have = [list(map(int, line.split())) for line in run.stdout.splitlines()]
        self.assertEqual(len(have), len(want))
        for row, h, w in zip(rows, have, want):
            self.assertEqual(h, w, row)

    def test_actor_zero_stores_at_an_absolute_address(self):
        rng = random.Random(0xFF90)
        for address in (0xFF90, 0xC8EB, 0xD8E1, 0xDA02):
            for _ in range(20):
                value = rng.randrange(256)
                cpu = rom_write(self.rom, 0, address, value, [])
                run = subprocess.run([str(self.probe), "--script-write"],
                                     input=f"0 {address} 0 0 0 0 0 0 {value}\n",
                                     capture_output=True, text=True, check=True)
                self.assertEqual(int(run.stdout), cpu.mem[address])

    def test_ignored_offsets_are_not_read(self):
        """Bytes +$10 and +$14 change no register, RAM byte or logged call in the actor routines."""
        import test_rom_bank06  # registers the bank $06 oracle specs
        from test_rom_home_routines import SPECS, run_rom
        rng = random.Random(0x1014)
        for name in ("b06_400f", "b06_4028", "b06_4043", "b06_4b1f", "b06_4cbc"):
            spec = SPECS[name]
            for _ in range(80):
                regs, seeds = spec["gen"](rng)
                for sl in range(3):
                    for i in range(32):
                        seeds[SLOT + 32 * sl + i] = rng.randrange(256)
                    seeds[SLOT + 32 * sl] = rng.randrange(16) | rng.choice((0, 0x10, 0x20, 0x30))
                    seeds[SLOT + 32 * sl + 1] = rng.randrange(0xFE)
                seeds[SLOT + 96] = 0xFF
                seeds[0xC8EB] = 0
                regs["h"], regs["l"] = SLOT >> 8, SLOT & 255
                try:
                    ref = run_rom(self.rom, name, regs, seeds)
                except ValueError:
                    continue
                for off in (0x10, 0x14):
                    for sl in range(2):
                        at = SLOT + 32 * sl + off
                        other = dict(seeds)
                        other[at] = (seeds[at] + rng.randrange(1, 256)) & 255
                        alt = run_rom(self.rom, name, regs, other)
                        strip = lambda diff: [(a, v) for a, v in diff if a != at]
                        self.assertEqual((strip(alt[1]), alt[2], alt[0]), (strip(ref[1]), ref[2], ref[0]),
                                         (name, hex(at)))


if __name__ == "__main__":
    unittest.main()
