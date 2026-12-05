"""`$51:$499F` and `$4A00` rewrite skill ids when a battle is set up."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]
ROM = (ROOT / 'Dragon_Warrior_Monsters.gbc').read_bytes()


def rewritten(db93, link, skills=(0x70, 0x19, 0x2A, 0x97)):
    cpu = LeafCpu(ROM, 0x51)
    for slot in range(8):
        cpu.mem[0xDD1B + slot] = 0 if slot < 7 else 0xFF  # DD1B: 0 = standing
        cpu.mem[0xDB93 + slot] = db93
        for k in range(8):
            cpu.mem[0xDC65 + slot * 16 + 2 * k] = skills[k] if k < 4 else 0xFF
    cpu.mem[0xC86C] = link
    cpu.run(0x499F, budget=2_000_000)
    return {slot: [cpu.mem[0xDC65 + slot * 16 + 2 * k] for k in range(4)] for slot in range(7)}


def handler(skill):
    """Bank `$52` per-skill handler table at `$4011 + 2 * id`."""
    at = 0x52 * 0x4000 + 0x11 + 2 * skill
    return ROM[at] | ROM[at + 1] << 8


class SkillSubstitution(unittest.TestCase):
    def test_opponents_get_their_own_ids_outside_link_play(self):
        for slot, ids in rewritten(1, 0).items():
            self.assertEqual(ids, [0x70, 0xDA, 0xDC, 0xDB] if slot >= 4 else [0x70, 0x19, 0x2A, 0x97])

    def test_link_play_leaves_the_opponents_ids(self):
        self.assertEqual(rewritten(1, 1)[5], [0x70, 0x19, 0x2A, 0x97])

    def test_zero_db93_turns_ahhh_into_dd_on_every_slot(self):
        for ids in rewritten(0, 0).values():
            self.assertEqual(ids[0], 0xDD)

    def test_which_substitutions_change_the_handler(self):
        self.assertEqual(handler(0x19), handler(0xDA))  # PanicAll: same routine
        self.assertNotEqual(handler(0x2A), handler(0xDC))  # Ironize: `$447F` vs `$4479`
        self.assertNotEqual(handler(0x70), handler(0xDD))  # Ahhh: `$4A00` vs `$4E6D`
        self.assertEqual((handler(0x2A), handler(0xDC)), (0x447F, 0x4479))
        self.assertEqual((handler(0x70), handler(0xDD)), (0x4A00, 0x4E6D))


if __name__ == '__main__':
    unittest.main()
