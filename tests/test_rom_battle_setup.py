"""Execute bank $51 battle-setup routines against the native rules."""
import os
import random
import subprocess
import unittest
from pathlib import Path
from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]


def original_wild_hp(rom, hp, word):
    """$51:$4A61 on the HP word at $DBA3 with $DB73 = 0 and the RNG state `word`."""
    cpu = LeafCpu(rom, 0x51)
    cpu.mem[0xDB73] = 0
    cpu.mem[0xC899], cpu.mem[0xC89A] = word & 255, word >> 8
    cpu.set_word(0xDBA3, hp)
    cpu.set_pair(2, 0xDBA3)
    cpu.run(0x4A61, budget=3_000_000)
    return cpu.word(0xDBA3)


class RomBattleSetupChecks(unittest.TestCase):
    def setUp(self):
        self.probe = Path(os.environ.get('DWM_COMBAT_PROBE', ROOT / 'target' / 'debug' / 'combat-probe'))
        if not self.probe.exists():
            self.skipTest('Run make check to build the native arithmetic probe')
        self.rom = (ROOT / 'Dragon_Warrior_Monsters.gbc').read_bytes()

    def run_probe(self, mode, rows):
        run = subprocess.run([str(self.probe), mode], input=''.join(' '.join(map(str, r)) + '\n' for r in rows),
                             capture_output=True, text=True, check=True)
        return list(map(int, run.stdout.split()))

    def test_opponent_hp_jitter_matches_original_bytes(self):
        rng = random.Random(0x4A61)
        hps = [1, 2, 3, 7, 16, 100, 444, 999, 1500] + rng.sample(range(2, 1000), 60)
        cases = [(hp, w) for hp in hps for w in [0, 1, 255, 256, 0xFFFF] + rng.sample(range(65536), 12)
                 if hp >= 16 or w < 2000]
        self.assertEqual(self.run_probe('--wildhp', cases), [original_wild_hp(self.rom, *c) for c in cases])


if __name__ == '__main__':
    unittest.main()
