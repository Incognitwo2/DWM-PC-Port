"""Check the bank $4C battle-text print helpers against the original ROM bytes.

These routines only orchestrate the home-bank text engine (``$00:$05B6`` opens
the window, ``$00:$0609`` busy-waits on ``$C825``), so the oracle stubs those
cross-bank calls and verifies the bank $4C logic around them: the one-shot latch
of ``$C823``, the page-0 event dispatch of ``$DD6D`` and its clear. The port
reimplements the printing (``battle.rs::rom_text``, the story text window); these
checks pin the cartridge behaviour the catalogue in ``src/bank4c_map.rs`` cites.
"""
import unittest
from pathlib import Path

from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]
ROM = ROOT / 'Dragon_Warrior_Monsters.gbc'

PRINT = 0x42D1  # `$4C:$42D1` print the pending `$C823`/`$C822` message
PRINT_WAIT = 0x42EA  # `$4C:$42EA` print it, then wait for the print to finish
EVENT = 0x42F1  # `$4C:$42F1` dispatch the `$DD6D` event selector to page 0
WINDOW_OPEN = 0x05B6  # `$00:$05B6` open the text window from the page table
WAIT_PRINT = 0x0609  # `$00:$0609` busy-wait until `$C825` clears


def _cpu(rom, seen):
    """A bank $4C LeafCpu with the home-bank text engine stubbed out."""
    cpu = LeafCpu(rom, 0x4C)

    def open_window(c):
        seen.append(('open', c.pair(1), c.mem[0xC823], c.mem[0xC822]))

    cpu.stubs[WINDOW_OPEN] = open_window
    cpu.stubs[WAIT_PRINT] = lambda c: seen.append(('wait',))
    return cpu


class Bank4cPrintHelperTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not ROM.exists():
            raise unittest.SkipTest('requires the local ROM')
        cls.rom = ROM.read_bytes()

    def test_print_helper_latches_the_pending_message(self):
        # `$4C:$42D1`: a pending id opens the window from the page table (`de`
        # `$4009`) and latches `$C823` to `$FF` so it prints once.
        seen = []
        cpu = _cpu(self.rom, seen)
        cpu.mem[0xC822] = 0x02
        cpu.mem[0xC823] = 0x05
        cpu.run(PRINT)
        self.assertEqual(seen, [('open', 0x4009, 0x05, 0x02)])
        self.assertEqual(cpu.mem[0xC823], 0xFF)

    def test_print_helper_returns_when_nothing_is_pending(self):
        # `$C823` `$FF` means no message: the window is never opened.
        seen = []
        cpu = _cpu(self.rom, seen)
        cpu.mem[0xC822] = 0x00
        cpu.mem[0xC823] = 0xFF
        cpu.run(PRINT)
        self.assertEqual(seen, [])
        self.assertEqual(cpu.mem[0xC823], 0xFF)

    def test_print_and_wait_helper_prints_then_waits(self):
        # `$4C:$42EA`: print the pending message (`$42D1`), then call `$0609`.
        seen = []
        cpu = _cpu(self.rom, seen)
        cpu.mem[0xC822] = 0x07
        cpu.mem[0xC823] = 0x00  # page 7 message 0, "...TO BE CONTINUED"
        cpu.run(PRINT_WAIT)
        self.assertEqual(seen, [('open', 0x4009, 0x00, 0x07), ('wait',)])
        self.assertEqual(cpu.mem[0xC823], 0xFF)


class Bank4cEventDispatchTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not ROM.exists():
            raise unittest.SkipTest('requires the local ROM')
        cls.rom = ROM.read_bytes()

    def test_event_selector_maps_to_page_zero_message(self):
        # `$4C:$42F1`: `$C823 = $DD6D + $D7` on page 0, print it, clear `$DD6D`.
        # The values the battle code stores (`$52`, `$53`, `$57`) plus the two
        # edges: `$28` wraps the id to `$FF` (nothing prints) and `$29` wraps to
        # message 0.
        selectors = [0x00, 0x02, 0x03, 0x07, 0x08, 0x28, 0x29, 0xFF]
        for selector in selectors:
            with self.subTest(selector=selector):
                seen = []
                cpu = _cpu(self.rom, seen)
                cpu.mem[0xDD6D] = selector
                cpu.mem[0xC822] = 0x03  # a stale page the dispatcher must reset
                cpu.mem[0xC823] = 0x11  # a stale id it must overwrite
                cpu.run(EVENT)
                message_id = (selector + 0xD7) & 0xFF
                self.assertEqual(cpu.mem[0xC822], 0x00, 'page reset to 0')
                self.assertEqual(cpu.mem[0xDD6D], 0x00, 'selector cleared')
                self.assertEqual(cpu.mem[0xC823], 0xFF, 'id latched after printing')
                if message_id == 0xFF:
                    self.assertEqual(seen, [], 'no message prints for id $FF')
                else:
                    self.assertEqual(seen, [('open', 0x4009, message_id, 0x00)])


if __name__ == '__main__':
    unittest.main()