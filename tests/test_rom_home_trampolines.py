"""Check the bank $00 far-call trampoline table against the original ROM bytes."""
import re
import unittest
from pathlib import Path

from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]
ROM = ROOT / 'Dragon_Warrior_Monsters.gbc'
ENTRY = re.compile(r'\((0x[0-9A-Fa-f]{4}),\s*(0x[0-9A-Fa-f]{2}),\s*(0x[0-9A-Fa-f]{2})\)')


def table():
    text = (ROOT / 'src' / 'home_bank.rs').read_text()
    body = text.split('FAR_CALLS', 1)[1].split('];', 1)[0]
    return [(int(a, 16), int(b, 16), int(i, 16)) for a, b, i in ENTRY.findall(body)]


class HomeTrampolineChecks(unittest.TestCase):
    def test_the_table_holds_twenty_five_entries(self):
        self.assertEqual(len(table()), 25)

    @unittest.skipUnless(ROM.exists(), 'requires the local ROM')
    def test_every_entry_matches_five_rom_bytes(self):
        rom = ROM.read_bytes()
        for addr, bank, index in table():
            self.assertEqual(rom[addr:addr + 5], bytes([0x21, index, bank, 0xD7, 0xC9]),
                             f'$00:{addr:04X}')

    @unittest.skipUnless(ROM.exists(), 'requires the local ROM')
    def test_running_each_trampoline_dispatches_its_table_entry(self):
        rom = ROM.read_bytes()
        for addr, bank, index in table():
            cpu = LeafCpu(rom, 1)
            seen = []
            cpu.stubs[0x10] = lambda c: seen.append(c.pair(2))
            cpu.run(addr, budget=64)
            self.assertEqual(seen, [(bank << 8) | index], f'$00:{addr:04X}')


if __name__ == '__main__':
    unittest.main()