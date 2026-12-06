"""Execute bank $57's tactic training ($6FD2) and its $7092 clamp against the probe."""
import os
import random
import subprocess
import unittest
from pathlib import Path
from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]
GROUP_BASES = (0xDC44, 0xDC4C, 0xDC54, 0xDC5C)


def original_training(rom, tactic, level, tendencies, slot=0):
    """Run $57:$6FD2 (menu round, PLAN) and read back the four tendencies."""
    cpu = LeafCpu(rom, 0x57)
    cpu.mem[0xD9EC] = 5
    cpu.mem[0xC86C] = 0
    cpu.mem[0xDD72] = 0x81
    cpu.mem[0xDB88] = slot
    cpu.mem[0xDD03 + slot] = tactic
    cpu.mem[0xDB9B + slot] = level
    for base, value in zip(GROUP_BASES, tendencies):
        cpu.mem[base + slot] = value
    # Stop the state machine once training has handed off to state 1 ($7129).
    cpu.stubs[0x7129] = lambda cpu: None
    cpu.run(0x6FD2)
    return [cpu.mem[base + slot] for base in GROUP_BASES]


class RomTacticTrainingChecks(unittest.TestCase):
    def setUp(self):
        self.probe = Path(os.environ.get('DWM_COMBAT_PROBE', ROOT / 'target' / 'debug' / 'combat-probe'))
        if not self.probe.exists():
            self.skipTest('Run make check to build the native arithmetic probe')
        self.rom = (ROOT / 'Dragon_Warrior_Monsters.gbc').read_bytes()

    def run_probe(self, rows):
        run = subprocess.run([str(self.probe), '--tactic-training'],
                             input=''.join(' '.join(map(str, r)) + '\n' for r in rows),
                             capture_output=True, text=True, check=True)
        return [tuple(int(x) for x in line.split()) for line in run.stdout.splitlines()]

    def test_training_matches_original_bytes(self):
        # Every tactic, the level-band boundaries, high/low evasion, and the
        # clamp edges at 0 and $FF.
        levels = (0, 9, 10, 19, 20, 29, 30, 99, 255)
        values = (0, 1, 2, 3, 100, 250, 254, 255)
        cases = []
        for tactic in range(4):
            for level in levels:
                for ev in (0x96, 0x97, 0x98, 0xFF):
                    for phys in values:
                        for stat in (0, 2, 100, 255):
                            for sup in (0, 5, 255):
                                cases.append((tactic, (phys, stat, sup, ev), level))
        rng = random.Random(0x6FD2)
        for _ in range(4000):
            cases.append((rng.randrange(4),
                          tuple(rng.randrange(256) for _ in range(4)),
                          rng.randrange(120)))
        rows = [(t, *tend, level) for t, tend, level in cases]
        expected = [original_training(self.rom, t, level, tend) for t, tend, level in cases]
        actual = self.run_probe(rows)
        self.assertEqual(len(actual), len(cases))
        for case, want, got in zip(cases, expected, actual):
            self.assertEqual(got, tuple(want), f'tactic/tendencies/level={case}')

    def test_clamp_saturates_at_edges(self):
        # CHARGE row0 (+7 physical, -1 status): high physical saturates at $FF,
        # low status saturates at 0.
        self.assertEqual(original_training(self.rom, 0, 5, (250, 0, 0, 0)),
                         [255, 0, 0, 3])
        self.assertEqual(original_training(self.rom, 0, 5, (0, 0, 0, 0)),
                         [7, 0, 0, 3])
        # COMMAND row0 (-1 evasion): low evasion saturates at 0.
        self.assertEqual(original_training(self.rom, 3, 5, (0, 0, 0, 1)),
                         [0, 0, 0, 0])


if __name__ == '__main__':
    unittest.main()
