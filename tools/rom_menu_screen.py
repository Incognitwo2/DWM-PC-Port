#!/usr/bin/env python3
"""Run one cartridge menu screen on the emulator and print what it draws.

The menus draw into the background map, so the screen is the 20x18 tile map at `$9800` with
the tile graphics in VRAM. Output (stdout): 144 lines of 160 characters, `#` where a background
pixel has colour index 2 or 3 (the ink the port's `ui_tile` draws) and `.` elsewhere, then 18
lines of 20 two-digit hex tile ids.

Scenarios: `arena CLEARED GOLD [PRESS..]`, with CLEARED the classes beaten (`CAB4`), GOLD the
purse and PRESS joypad bits (0 A, 1 B, 4 Right, 5 Left, 6 Up, 7 Down) applied one per 45 frames.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / 'tools'))
import battle_rng_trace as battle  # noqa: E402
import emit_graphics  # noqa: E402
from extract_story import CHARMAP  # noqa: E402

BUTTONS = {0: 0x01, 1: 0x02, 4: 0x10, 5: 0x20, 6: 0x40, 7: 0x80}
GAP = 45


def log_texts(b):
    """Record every text id the ROM prints (`$0AD9`, hl = the id)."""
    def hook(g):
        TEXTS.append(g.h << 8 | g.l)
        # The substitution buffers (`C180`-`C1AF`: kind byte, then the value) at each text.
        buffers = []
        for at in (0xC180, 0xC190, 0xC1A0):
            raw = bytes(g.mem[at:at + 16])
            raw = raw[:raw.index(0xF0)] if 0xF0 in raw else raw
            buffers.append(''.join(CHARMAP.get(x, '?') for x in raw))
        BUFFERS.append('|'.join(buffers))

    b.g.hooks[0x0AD9] = hook


def boot():
    b = battle.setup([1], [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret  # the sound engine's update, run by the VBlank handler
    m = b.g.mem
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    return b


BUFFERS = []  # `C180`-`C1AF` at each of those texts
TEXTS = []  # text ids the ROM prints (`$0AD9`), in order
HOLD_SCENE = False  # keep `$5F:$46B1` off the shrine's list (`C0D8`)
TEXT = True  # run the typewriter; the shrine scenarios turn it off (they skip greetings)


def frame(b, bank, entry, press=0):
    m = b.g.mem
    m[0xC846] = m[0xC845] = m[0xC847] = press
    if not TEXT:
        m[0xC825] = 0
    m[0xDD80] = m[0xDD9A] = 0xFF
    if HOLD_SCENE:
        # The harness' mode routine (`$5F:$46A6`) would count up in `C0D8`, the lists.
        b.g.hooks[0x46A6] = lambda g: b._ret(g) if g.rom_bank == 0x5F else None
    b.call(bank, entry, budget=60_000_000)
    # Text states: run the typewriter (ROM0 `$0618`) until it is done.
    for _ in range(400 if TEXT else 0):
        if not m[0xC825]:
            break
        b.call(0, 0x0618, budget=30_000_000)


A_TWO_FRAMES = False


def run_menu(b, menu, bank, entry, presses=(), frames=40):
    m = b.g.mem
    m[0xC8EF], m[0xC905] = menu, 0
    for _ in range(frames):
        frame(b, bank, entry)
    for bit in presses:
        for _ in range(2 if bit == 0 and A_TWO_FRAMES else 1):
            frame(b, bank, entry, BUTTONS[bit])
        for _ in range(GAP):
            frame(b, bank, entry)


def screen(b):
    """(ink rows, tile id rows) of the background as the LCD shows it."""
    m = b.g.mem
    scx, scy = m[0xFF43], m[0xFF42]
    unsigned = m[0xFF40] & 0x10
    map_base = 0x9C00 if m[0xFF40] & 0x08 else 0x9800

    def pixel(x, y):
        x, y = (x + scx) & 255, (y + scy) & 255
        tile = m[map_base + (y >> 3) * 32 + (x >> 3)]
        base = 0x8000 + tile * 16 if unsigned else 0x9000 + (tile - 256 if tile > 127 else tile) * 16
        row = base + (y & 7) * 2
        bit = 7 - (x & 7)
        return ((m[row] >> bit) & 1) | (((m[row + 1] >> bit) & 1) << 1)

    ink = [''.join('#' if pixel(x, y) >= INK_MIN else '.' for x in range(160)) for y in range(144)]
    ids = [' '.join('%02x' % m[map_base + ((r + (scy >> 3)) & 31) * 32 + ((c + (scx >> 3)) & 31)]
                    for c in range(20)) for r in range(18)]
    return ink, ids


NAMES = ['Bolt', 'Tile', 'Pill', 'Wolf', 'Mage', 'Fawn', 'Sill']  # record names, see `set_names`


def set_names(m, count):
    """Give the first COUNT roster records the names in NAMES (`+1`..`+8`: font tiles, `$F0` fill)."""
    def code(ch):
        return ord(ch) - ord('A') + 0x24 if ch.isupper() else ord(ch) - ord('a') + 0x3E
    for i in range(count):
        name = bytes(code(c) for c in NAMES[i % len(NAMES)])
        m[0xCAC2 + 0x95 * i:0xCAC2 + 0x95 * i + 8] = name + b'\xf0' * (8 - len(name))
        m[0xCAC1 + 0x95 * i + 0x0B] = i % 2  # gender: even male, odd female


def set_gold(m, gold):
    m[0xCA4B], m[0xCA4C], m[0xCA4D] = gold & 255, gold >> 8 & 255, gold >> 16


def settled(b, bank, entry):
    """The screen once the blinking cursor `$E8` is drawn."""
    for _ in range(60):
        ink, ids = screen(b)
        if any('e8' in row.split() for row in ids):
            break
        frame(b, bank, entry)
    return ink, ids


def arena(cleared, gold, presses=()):
    b = boot()
    log_texts(b)
    b.g.mem[0xCAB4] = cleared
    set_gold(b.g.mem, gold)
    run_menu(b, 4, 9, 0x5B64, presses)
    return settled(b, 9, 0x5B64)


SELL_BAG = (1, 2, 2, 7, 0x28, 0x28, 0x28)


def shop(gold, presses=(), bag=()):
    """The shop's BUY/SELL/EXIT window (`$09:$45F3`, menu 0); `bag` fills `CA51`."""
    b = boot()
    log_texts(b)
    set_gold(b.g.mem, gold)
    for i in range(20):
        b.g.mem[0xCA51 + i] = bag[i] if i < len(bag) else 0xFF
    b.g.mem[0xC8F0], b.g.mem[0xC8F1] = 0x80, 0x06
    run_menu(b, 0, 9, 0x45F3, presses, frames=60)
    ink, ids = settled(b, 9, 0x45F3)
    # The quantity box blinks its edited digit (`$E6`): step on to the phase that shows it.
    for _ in range(60):
        if not any('e6' in row.split()[:8] for row in ids[10:13]):
            break
        frame(b, 9, 0x45F3)
        ink, ids = screen(b)
    return ink, ids


def hatch(gold, count, eggs, presses=()):
    """The shrine with the last `eggs` of `count` records marked as eggs (`+$63`)."""
    return shrine(6, gold, count, presses, eggs)


def shrine(menu, gold, count, presses=(), eggs=0):
    """The breeding shrine (`$0A:$4BC3`, menus 5/6) with `count` monsters (enemy ids 1..)."""
    global TEXT
    TEXT = False
    b = battle.setup(list(range(1, min(count, 4) + 1)), [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret  # the sound engine's update, run by the VBlank handler
    log_texts(b)
    m = b.g.mem
    for i in range(4, count):
        b.create(i, i + 1)  # more records, outside the party
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    set_gold(m, gold)
    for i in range(count):
        m[0xCB0C + 0x95 * i] = 12  # level (`$0A:$5055` reads `CB0C` + record x `$95`)
    set_names(m, count)
    for i in range(count - eggs, count):
        m[0xCAC1 + 0x95 * i + 0x63] = 1
    run_menu(b, menu, 0x0A, 0x4BC3, presses)
    return settled(b, 0x0A, 0x4BC3)


def hatchinfo(gold, count, eggs, presses=()):
    """`hatch` with the presses the later states need: A lasts two frames, the lists stay."""
    global HOLD_SCENE, A_TWO_FRAMES
    HOLD_SCENE = A_TWO_FRAMES = True
    return hatch(gold, count, eggs, presses)


def takealong(party, presses=()):
    """Menu 11 (`$0A:$6966`) with `party` travellers and the newborn resting at the farm."""
    global TEXT, HOLD_SCENE, A_TWO_FRAMES
    TEXT = False
    HOLD_SCENE = A_TWO_FRAMES = True
    b = battle.setup(list(range(1, party + 1)), [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret
    log_texts(b)
    m = b.g.mem
    b.create(party, party + 1)
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    set_names(m, party + 1)
    for i in range(party + 1):
        m[0xCB0C + 0x95 * i] = 12
        m[0xCAC1 + 0x95 * i] = 2 if i < party else 1
    m[0xCA40] = party
    m[0xC83C] = 0xFF
    m[0xC8EF], m[0xC905] = 0xB, 0
    run_menu(b, 0xB, 0x0A, 0x6966, presses)
    return settled(b, 0x0A, 0x6966)


def eggsvc(gold, count, eggs, presses=()):
    """The egg service (`$0A:$6095`, menu 7) with the last `eggs` of `count` records as eggs."""
    global TEXT
    TEXT = True
    b = battle.setup(list(range(1, min(count, 4) + 1)), [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret
    log_texts(b)
    m = b.g.mem
    for i in range(4, count):
        b.create(i, i + 1)
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    set_gold(m, gold)
    for i in range(count):
        m[0xCB0C + 0x95 * i] = 12
    for i in range(count - eggs, count):
        m[0xCAC1 + 0x95 * i + 0x63] = 1
    m[0xC8F0], m[0xC8F1] = 0x80, 0x07
    run_menu(b, 7, 0x0A, 0x6095, (), frames=80)
    for bit in presses:
        if bit == 8:
            for _ in range(GAP * 4):
                frame(b, 0x0A, 0x6095)
            continue
        for _ in range(2 if bit == 0 else 1):
            frame(b, 0x0A, 0x6095, BUTTONS[bit])
        for _ in range(GAP * (4 if bit == 0 else 1)):
            frame(b, 0x0A, 0x6095)
    return settled(b, 0x0A, 0x6095)


def record(gold, count, presses=()):
    """The shrine's "record these parents?" YES/NO prompt (state `$11`) for a male/female pair.

    Scripted: the press timing of the shrine's states is irregular, so the walk to the prompt
    is fixed (pick row 1, OK, pick the next row, OK) and `presses` are applied at the prompt.
    """
    global TEXT
    TEXT = True
    b = battle.setup([1, 101, 11, 102], [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret
    log_texts(b)
    m = b.g.mem
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    set_gold(m, gold)
    for i in range(4):
        m[0xCB0C + 0x95 * i] = 12
    m[0xCAC1 + 0x0B], m[0xCAC1 + 0x95 + 0x0B] = 0, 1  # male, female
    m[0xC8EF], m[0xC905] = 6, 0

    def press(bit, wait=120):
        frame(b, 0x0A, 0x4BC3, BUTTONS[bit])
        for _ in range(wait):
            frame(b, 0x0A, 0x4BC3)
        for _ in range(100):
            frame(b, 0x0A, 0x4BC3)

    for _ in range(60):
        frame(b, 0x0A, 0x4BC3)
    for bit in (0, 0, 0, 7, 7, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 7, 0, 0, 0, 7, 0, 7):
        press(bit)
    m[0xCAC0], m[0xC8DD] = 2, 1  # second parent: the male at row 2; cursor on OK
    for _ in range(8):
        if m[0xC906] == 17 and not m[0xC825]:
            break
        press(0)
    for bit in presses:
        press(bit)
    return settled(b, 0x0A, 0x4BC3)


def npc(gold, count, presses=()):
    """Menu 5, the NPC breeding offer (`$0A:$442D`): the YES/NO offer, then the WHO list.

    `presses` are sent one at a time with the typewriter finished; once the list is up
    (`WHO` in row 1) the remaining presses move its cursor.
    """
    global TEXT
    TEXT = True
    b = battle.setup([1, 101, 11, 102][:count], [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret
    log_texts(b)
    m = b.g.mem
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    set_gold(m, gold)
    for i in range(count):
        m[0xCB0C + 0x95 * i] = 12
    set_names(m, count)
    m[0xC8EF], m[0xC905] = 5, 0

    def run(bit=None, wait=100):
        # A is seen once held for two frames; a direction held that long moves twice.
        for _ in range(2 if bit in (None, 0) else 1):
            frame(b, 0x0A, 0x442D, BUTTONS[bit] if bit is not None else 0)
        for _ in range(wait):
            frame(b, 0x0A, 0x442D)

    def listed():
        return screen(b)[1][1].split()[2:5] == ['9b', '94', '9c']

    def advance():
        # A until the state machine moved on and its text is typed (pages need dismissing).
        before = (m[0xC905], m[0xC906])
        for _ in range(12):
            run(0)
            if (m[0xC905], m[0xC906]) != before and not m[0xC825]:
                return

    run(None, 160)
    rest = list(presses)
    if rest and rest[0] == 0:
        # YES: A until the list is up.
        for _ in range(12):
            if listed():
                break
            run(0)
        rest = rest[1:]
    for bit in rest:
        if bit == 0:
            advance()
            continue
        # The first Up/Down after a window opens is dropped: repeat until something moved.
        before = bytes(m[0xC8DA:0xC8E3])
        for _ in range(3):
            run(bit)
            if bytes(m[0xC8DA:0xC8E3]) != before:
                break
    return settled(b, 0x0A, 0x442D)


def shop_sell(gold, presses=()):
    return shop(gold, presses, SELL_BAG)


def gates(count, presses=()):
    """The Travelers' Gates list (`$09:$5ECA`, menu 13) with the first COUNT arguments' flags set (`D99B` bit
    array, most significant bit first); the presses are joypad bits as for the other menus."""
    b = boot()
    m = b.g.mem
    flags, presses = presses[:count], presses[count:]
    for flag in flags:
        m[0xD99B + (flag >> 3)] |= 0x80 >> (flag & 7)
    log_texts(b)
    run_menu(b, 13, 9, 0x5ECA, presses, frames=30)
    return screen(b)


INK_MIN = 2  # the colour number from which a pixel counts as ink


def library_shade(minimum):
    """The Library with pixels of colour number MINIMUM or more as ink (a portrait's levels)."""
    def run(count, presses=()):
        global INK_MIN
        INK_MIN = minimum
        return library(count, presses)
    return run


def library(count, presses=()):
    """The Library (`$12:$6061`, menu 8) with the first COUNT arguments' species owned (`CA94` bit
    array, most significant bit first); the rest are joypad bits."""
    b = boot()
    m = b.g.mem
    owned, presses = presses[:count], presses[count:]
    for i in range(0xCA94, 0xCA94 + 30):
        m[i] = 0
    for species in owned:
        m[0xCA94 + (species >> 3)] |= 0x80 >> (species & 7)
    m[0xC8F0], m[0xC8F1] = 0x40, 0x07
    log_texts(b)
    run_menu(b, 8, 0x12, 0x6061, (), frames=80)
    for bit in presses:
        # The list's navigation clears this frame's A before the check (`$61E6`): A takes two
        # frames in a row.
        for _ in range(2 if bit == 0 else 1):
            frame(b, 0x12, 0x6061, BUTTONS[bit])
        for _ in range(GAP * (4 if bit == 0 else 1)):
            frame(b, 0x12, 0x6061)
    return settled(b, 0x12, 0x6061)


def vault(count, presses=()):
    """The Vault (`$09:$4EF9`, menu 2); the first COUNT arguments are bag items (`CA57`...), the
    rest joypad bits."""
    b = boot()
    m = b.g.mem
    bag, presses = presses[:count], presses[count:]
    m[0xCA51:0xCA51 + len(bag)] = bytes(bag)
    set_gold(m, 1234)
    log_texts(b)
    run_menu(b, 2, 9, 0x4EF9, (), frames=80)
    for bit in presses:
        if bit == 8:  # wait, no press (a typed text finishing)
            for _ in range(GAP * 4):
                frame(b, 9, 0x4EF9)
            continue
        for _ in range(2 if bit == 0 else 1):
            frame(b, 9, 0x4EF9, BUTTONS[bit])
        for _ in range(GAP * (4 if bit == 0 else 1)):
            frame(b, 9, 0x4EF9)
    return settled(b, 9, 0x4EF9)


def name_tiles(group, tiles, presses=()):
    """The ROM's text typer (`$09:$412F`, as `$47E7` calls it) for each string id: `tiles` tiles
    of ink, 8 rows each. Output is the same 160 + 18 line frame, so only the ink rows are used:
    row block n holds the n-th id after the two arguments at columns 0..tiles*8."""
    ink = [['.'] * 160 for _ in range(144)]
    for n, ident in enumerate(presses):
        # A fresh machine per name: the typer keeps state between calls (a second string's
        # letters can go missing).
        b = boot()
        m = b.g.mem
        for i in range(0x8800, 0x8800 + 16 * tiles):
            m[i] = 0
        m[0xC823], m[0xC822] = ident & 255, group
        b.g.h, b.g.l, b.g.d, b.g.e = 0x88, 0x00, 1, tiles
        b.call(9, 0x412F, budget=20_000_000)
        for t in range(tiles):
            for y in range(8):
                hi = m[0x8800 + t * 16 + 2 * y + 1]
                for x in range(8):
                    if hi >> (7 - x) & 1:
                        ink[n * 8 + y][t * 8 + x] = '#'
    return [''.join(r) for r in ink], ['00 ' * 19 + '00'] * 18


def library_text(species, owned, presses=()):
    """The Library page's parents (bank `$4D` group 0, nine tiles each) and description (group 1,
    three lines of eighteen tiles) from a fresh typer (`$12:$6456`): blocks 0-1 the parents,
    blocks 2-4 the description lines. The page's own typer is garbled by the lists before it."""
    b = boot()
    m = b.g.mem
    m[0xCAC0] = species
    for i in range(0xCA94, 0xCA94 + 30):
        m[i] = 0
    if owned:
        m[0xCA94 + (species >> 3)] |= 0x80 >> (species & 7)
    rows = []
    for group, hl, de in ((0, 0x91D0, 0x1201), (1, 0x94A0, 0x1203)):
        m[0xC822] = group
        m[0xC823] = species if group or owned else 0xFF
        b.g.h, b.g.l, b.g.d, b.g.e = hl >> 8, hl & 255, de >> 8, de & 255
        saved = m[0xFFFF]
        m[0xFFFF] = 0  # no VBlank handler between the typer's writes
        b.call(0x12, 0x6456, budget=40_000_000)
        m[0xFFFF] = saved
        tiles = [bytes(m[hl + 16 * t:hl + 16 * t + 16]) for t in range(18 if group == 0 else 54)]
        for first, count in ((0, 9), (9, 9)) if group == 0 else ((0, 18), (18, 18), (36, 18)):
            for y in range(8):
                row = ['.'] * 160
                for t in range(count):
                    hi = tiles[first + t][2 * y + 1]
                    for x in range(8):
                        if hi >> (7 - x) & 1:
                            row[t * 8 + x] = '#'
                rows.append(''.join(row))
    rows += ['.' * 160] * (144 - len(rows))
    return rows, ['00 ' * 19 + '00'] * 18


# name -> (function, number of leading scenario arguments before the presses)
def namer(count, presses=()):
    """Menu 9, the Monster Namer (`$12:$6842`): the party list, then "Are you sure?"."""
    global TEXT
    TEXT = True
    b = battle.setup([1, 101, 11][:count], [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret
    log_texts(b)
    m = b.g.mem
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    set_names(m, count)
    for i in range(count):
        m[0xCB0C + 0x95 * i] = 12
    m[0xC8F0], m[0xC8F1] = 0x40, 0x07
    run_menu(b, 9, 0x12, 0x6842, (), frames=80)
    for bit in presses:
        for _ in range(2 if bit == 0 else 1):
            frame(b, 0x12, 0x6842, 0 if bit == 8 else BUTTONS[bit])
        for _ in range(200):
            frame(b, 0x12, 0x6842)
    return settled(b, 0x12, 0x6842)


def vault_quantity(count, presses=()):
    """The Vault as `vault`, without the typewriter: the quantity question's never finishes in
    the harness, so with it the ROM never reaches the quantity box (state 7)."""
    global TEXT
    TEXT = False
    return vault(count, presses)


def vaultgold(stored, presses=()):
    """The Vault's gold amount (`$09:$5439`): the typewriter is skipped (its question never
    finishes in this harness), PRESSES move the digit/place."""
    global TEXT
    b = boot()
    m = b.g.mem
    set_gold(m, 1234)
    m[0xCA4E:0xCA51] = bytes([stored & 255, stored >> 8 & 255, stored >> 16])
    run_menu(b, 2, 9, 0x4EF9, (), frames=80)
    # PUT, (the question), GOLD: the real key path; the typewriter is then skipped.
    for bit in (8, 0, 8, 8, 0, 8, 8, 7, 8, 0):
        for _ in range(2 if bit == 0 else 1):
            frame(b, 9, 0x4EF9, BUTTONS[bit] if bit != 8 else 0)
        for _ in range(16 if bit != 7 else 4):
            frame(b, 9, 0x4EF9)
    TEXT = False
    for _ in range(30):
        frame(b, 9, 0x4EF9)
    for bit in presses:
        frame(b, 9, 0x4EF9, BUTTONS[bit])
        for _ in range(4):
            frame(b, 9, 0x4EF9)
    return screen(b)


def eggint(gold, presses=()):
    """The egg service's INFO page (`$0A:$6653`, state `$0D`) for the first egg of three records
    (two of them eggs), after EVALUATE, the egg and YES; the typewriter is skipped after the
    questions (it stalls the later states)."""
    global TEXT
    TEXT = True
    b = battle.setup([1, 2, 3], [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret
    log_texts(b)
    m = b.g.mem
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    set_gold(m, gold)
    for i in range(3):
        m[0xCB0C + 0x95 * i] = 12
    set_names(m, 3)
    for i in (1, 2):
        m[0xCAC1 + 0x95 * i + 0x63] = 1
    m[0xC8F0], m[0xC8F1] = 0x80, 0x07
    run_menu(b, 7, 0x0A, 0x6095, (), frames=80)

    def go(bit, n):
        for _ in range(2 if bit == 0 else 1):
            frame(b, 0x0A, 0x6095, BUTTONS[bit] if bit != 8 else 0)
        for _ in range(n):
            frame(b, 0x0A, 0x6095)

    for bit, n in [(8, 16), (0, 16), (8, 16), (8, 16), (0, 16), (8, 16), (8, 16)]:
        go(bit, n)
    TEXT = False
    for bit, n in [(0, 16), (8, 16), (0, 16), (8, 16), (8, 16)]:
        go(bit, n)
    for _ in range(180):
        frame(b, 0x0A, 0x6095)
    return screen(b)


SCENARIOS = {'arena': (arena, 2), 'shop': (shop, 1), 'shopsell': (shop_sell, 1), 'shrine': (shrine, 3), 'hatch': (hatch, 3), 'hatchinfo': (hatchinfo, 3), 'takealong': (takealong, 1), 'record': (record, 2), 'npc': (npc, 2), 'names': (name_tiles, 2), 'gates': (gates, 1), 'library': (library, 1), 'libpic1': (library_shade(1), 1), 'libpic3': (library_shade(3), 1), 'libtext': (library_text, 2), 'vault': (vault, 1), 'vaultqty': (vault_quantity, 1), 'eggsvc': (eggsvc, 3), 'namer': (namer, 1), 'vaultgold': (vaultgold, 1), 'eggint': (eggint, 1)}


def quantity_editor():
    """`$09:$434A` (the Vault's and shop's quantity editor) for every place, value, cap and
    direction: prints `place value cap key place' value'` lines (keys 7 down, 6 up, 5 left,
    4 right; place 1 is the units)."""
    b = boot()
    m = b.g.mem
    keys = {7: 0x80, 6: 0x40, 5: 0x20, 4: 0x10}
    lines = []
    for cap in (1, 2, 9, 10, 11, 19, 20, 40, 99):
        for place in (0, 1):
            for value in range(1, cap + 1):
                for key, bit in keys.items():
                    m[0xC8DD], m[0xC8DE] = place, value
                    m[0xC847], m[0xC846] = bit, 0
                    g = b.g
                    g.h, g.l, g.b, g.c, g.d, g.e = 0xC8, 0xDD, 2, cap, 0x4D, 0xB5
                    b.call(9, 0x434A, budget=2_000_000)
                    lines.append(f'{place} {value} {cap} {key} {m[0xC8DD] & 0x7F} {m[0xC8DE]}')
    return lines


def shop_deal(gold, bag, presses, screen=0, room=0):
    """The shop (menu 0) driven by PRESSES to the end of a deal: the gold, the bag (`CA51`...) and
    the texts the ROM printed. The typewriter is skipped (it stalls on some texts)."""
    global TEXT
    TEXT = False
    b = boot()
    log_texts(b)
    set_gold(b.g.mem, gold)
    for i in range(20):
        b.g.mem[0xCA51 + i] = bag[i] if i < len(bag) else 0xFF
    b.g.mem[0xC8F0], b.g.mem[0xC8F1] = 0x80, 0x06
    b.g.mem[0xC925], b.g.mem[0xC968] = screen, room
    run_menu(b, 0, 9, 0x45F3, (), frames=60)
    # No VBlank handler from here: it rewrites the joypad bytes (`C845`-`C847`) now and then
    # between the harness' write and the menu's read, which drops a press.
    b.g.mem[0xFFFF] = 0
    for bit in presses:
        frame(b, 9, 0x45F3, BUTTONS[bit])
        for _ in range(GAP):
            frame(b, 9, 0x45F3)
    for _ in range(60):
        frame(b, 9, 0x45F3)
    m = b.g.mem
    got = m[0xCA4B] | m[0xCA4C] << 8 | m[0xCA4D] << 16
    return got, [x for x in m[0xCA51:0xCA51 + 20] if x != 0xFF]


A, B, RIGHT, LEFT, UP, DOWN = 0, 1, 4, 5, 6, 7
FULL = [1] * 20
# (gold, bag, screen, room, presses): the shop's deals
DEALS = [
    # Buying: the list's first row is overwritten by the harness, so the rows start at the second.
    (500, [], 0, 0, [A, DOWN, A, A, A]),                       # one Lovewater
    (5000, [], 0, 0, [A, DOWN, A, LEFT, UP, A, A]),             # eleven
    (5000, [], 0, 0, [A, DOWN, A, LEFT, UP, UP, UP, A, A]),     # past the cap of 20
    (5000, [], 0, 0, [A, RIGHT, DOWN, A, A, A]),                # page 2, row 2
    (5, [], 0, 0, [A, DOWN, A, A, A]),                          # not enough gold
    (5000, [1] * 19, 0, 0, [A, DOWN, A, UP, A, A]),             # two into 19 held
    (5000, [1] * 20, 0, 0, [A, DOWN, A, A, A]),                 # a full bag
    (500, [], 0, 0, [A, DOWN, A, A, DOWN, A]),                  # NO
    (500, [], 0, 0, [B]),
    (500, [], 0, 0, [A, B]),
    (500, [], 0, 0, [A, DOWN, B]),
    (500, [], 0, 0, [A, DOWN, A, B]),
    (500, [], 0, 0, [A, DOWN, A, A, B]),
    (5000, [], 0, 0, [A, DOWN, A, A, A, A, A, A]),              # a second deal: the cursor after the first
    (5000, [], 0, 0, [A, RIGHT, DOWN, A, A, A, A, A, A, A]),
    (500, [], 0, 0, [A, UP, A, A, A]),
    (500, [], 2, 0, [A, DOWN, A, A, A]),
    (500, [], 4, 0, [A, DOWN, A, A, A]),
    (500, [], 5, 0, [A, DOWN, A, A, A]),
    (500, [], 1, 0, [A, DOWN, A, A, A]),
    (500, [], 3, 0, [A, DOWN, A, A, A]),
    (500, [], 0, 0x50, [A, DOWN, A, A, A]),
    (500, [], 0, 0x50, [A, RIGHT, DOWN, A, A, A]),
    # Selling
    (0, [1, 1, 2], 0, 0, [DOWN, A, A, A, A]),                   # one
    (0, [1, 1, 2], 0, 0, [DOWN, A, A, UP, A, A]),               # two
    (0, [1, 1, 2], 0, 0, [DOWN, A, A, UP, UP, A, A]),           # past the held count
    (0, [1, 1, 2], 0, 0, [DOWN, A, DOWN, A, A, A, A]),
    (0, [1, 1, 2], 0, 0, [DOWN, A, A, A, A, A, A, A, A]),       # a second sale
    (0, [], 0, 0, [DOWN, A]),                                   # nothing to sell
    (99990, [24], 0, 0, [DOWN, A, A, A, A]),                    # into the gold cap
    (99000, [37], 0, 0, [DOWN, A, A, A, A]),
    (0, [24], 0, 0, [DOWN, A, A, A, A]),
    (0, [25], 0, 0, [DOWN, A, A, A, A]),
    (0, [28], 0, 0, [DOWN, A, A, A, A]),
    (0, [37], 0, 0, [DOWN, A, A, A, A]),
    (0, [39], 0, 0, [DOWN, A, A, A, A]),
    (0, [40], 0, 0, [DOWN, A, A, A, A]),
    (0, [7], 0, 0, [DOWN, A, A, A, A]),
    (0, [1], 0, 0x50, [DOWN, A, A, A, A]),
    (0, [40], 0, 0x50, [DOWN, A, A, A, A]),
    (0, [31, 32, 33, 34, 35, 36, 42, 43], 0, 0, [DOWN, A, A, A, A]),
    (0, [1, 2, 7, 24], 0, 0, [DOWN, A, RIGHT, A, A, A]),
    (0, [1, 2], 0, 0, [DOWN, B]),
    (0, [1, 2], 0, 0, [DOWN, A, B]),
    (0, [1, 2], 0, 0, [DOWN, A, A, B]),
    (0, [1, 2], 0, 0, [DOWN, A, A, A, DOWN, A]),
    (0, [1], 0, 0, [A, B, DOWN, DOWN, A]),
]


def deal_lines():
    """`gold|bag|screen|room|presses => gold bag | texts` for each of the DEALS."""
    for gold, bag, screen, room, presses in DEALS:
        TEXTS.clear()
        got, left = shop_deal(gold, bag, presses, screen, room)
        yield (f"{gold}|{','.join(map(str, bag))}|{screen}|{room}|{','.join(map(str, presses))}"
               f" => {got}|{','.join(map(str, left))}|{' '.join(f'{t:X}' for t in TEXTS)}")


ARENA_DEALS = [
    # (classes cleared, gold, presses)
    (0, 500, [A, A]),                       # class G, YES
    (0, 500, [A, DOWN, A]),                 # NO
    (0, 500, [A, B]),                       # B at the question
    (0, 500, [B]),                          # B at the list
    (0, 5000, [DOWN, A, A]),                # class F
    (0, 5000, [DOWN, DOWN, A, A]),
    (0, 5000, [DOWN, DOWN, DOWN, A, A]),
    (0, 5000, [UP, A, A]),                  # the cursor wraps up
    (0, 5000, [DOWN, DOWN, DOWN, DOWN, A, A]),
    (0, 5, [DOWN, A, A]),                   # too poor for F
    (0, 0, [DOWN, A, A]),
    (0, 0, [A, A]),
    (0, 60, [DOWN, A, A]),                  # exactly the fee? (see ARENA fees)
    (0, 40, [DOWN, A, A]),
    (2, 500, [A, A]),                       # a cleared class
    (2, 500, [A, A, A]),
    (2, 500, [DOWN, DOWN, A, A]),
    (2, 5, [DOWN, DOWN, A, A]),
    (2, 500, [UP, A, A]),
    (4, 5000, [A, A]),                      # the second page
    (4, 5000, [DOWN, A, A]),
    (4, 5000, [UP, A, A]),
    (4, 100, [A, A]),
    (4, 0, [A, A]),
    (4, 5000, [DOWN, DOWN, DOWN, A, A]),
    (4, 5000, [DOWN, DOWN, DOWN, DOWN, A, A]),
    (6, 99999, [A, A]),
    (6, 99999, [DOWN, A, A]),
    (6, 99999, [DOWN, DOWN, A, A]),
    (7, 99999, [A, A]),
    (8, 99999, [A, A]),
    (8, 99999, [UP, A, A]),
    (3, 5000, [DOWN, A, A]),
    (3, 5000, [A, A]),
    (1, 5000, [A, A]),
    (1, 5000, [DOWN, A, A]),
]


def arena_deal_lines():
    """`cleared|gold|presses => gold|class|D9CD|cursor class|texts` for each of ARENA_DEALS."""
    global TEXT
    TEXT = False
    for cleared, gold, presses in ARENA_DEALS:
        TEXTS.clear()
        b = boot()
        log_texts(b)
        m = b.g.mem
        m[0xCAB4] = cleared
        set_gold(m, gold)
        m[0xD9CD], m[0xD9CE] = 77, 66
        run_menu(b, 4, 9, 0x5B64, (), frames=60)
        m[0xFFFF] = 0
        for bit in presses:
            frame(b, 9, 0x5B64, BUTTONS[bit])
            for _ in range(GAP):
                frame(b, 9, 0x5B64)
            if m[0xD9CD] != 77 or m[0xD9CE] != 66:
                break  # registered or left: the menu is done
        got = m[0xCA4B] | m[0xCA4C] << 8 | m[0xCA4D] << 16
        cursor = m[0xC8E3] * 4 + (m[0xC8E2] & 0x7F)
        yield (f"{cleared}|{gold}|{','.join(map(str, presses))} => {got}|{m[0xD9CE]}|{m[0xD9CD]}|"
               f"{cursor}|{' '.join(f'{t:X}' for t in TEXTS)}")


HATCH_DEALS = [
    # (gold, eggs, plus of each egg, presses): the shrine's HATCH EGG (`$0A:$590B`), whose
    # egg list asks INFO or OK (`$79BE`); OK pays (plus + 1) x 10 G.
    (500, 1, [0], [DOWN, A, A, DOWN, A]),            # HATCH, the egg, OK
    (500, 1, [5], [DOWN, A, A, DOWN, A]),
    (60, 1, [5], [DOWN, A, A, DOWN, A]),             # exactly the fee
    (59, 1, [5], [DOWN, A, A, DOWN, A]),             # one short
    (0, 1, [0], [DOWN, A, A, DOWN, A]),
    (500, 1, [0], [DOWN, A, A, B]),                  # B at INFO/OK: the list again
    (500, 1, [0], [DOWN, A, A, B, B]),               # ... and B at the list: the menu
    (500, 1, [0], [DOWN, A, A, B, A, DOWN, A]),      # back in the list, choose, OK
    (500, 1, [0], [DOWN, A, B]),                     # B at the list
    (500, 1, [0], [DOWN, A, A, DOWN, UP, A]),        # the cursor back on INFO is not OK
    (500, 2, [0, 3], [DOWN, A, A, DOWN, A]),         # the first egg
    (500, 2, [0, 3], [DOWN, A, DOWN, A, DOWN, A]),   # the second egg
    (500, 2, [0, 3], [DOWN, A, UP, A, DOWN, A]),
    (20, 2, [0, 3], [DOWN, A, DOWN, A, DOWN, A]),    # the second costs 40: too poor
    (20, 2, [0, 3], [DOWN, A, A, DOWN, A]),          # the first costs 10
    (500, 1, [0], [DOWN, A, DOWN, A]),               # the egg
    (500, 1, [0], [DOWN, A, A, A, B]),               # INFO, B on the page: the text again
    (500, 1, [0], [DOWN, A, A, A, A, DOWN, A]),      # A on the page, then OK
    (500, 1, [99], [DOWN, A, A, DOWN, A]),           # a large plus
    (999, 1, [98], [DOWN, A, A, DOWN, A]),
    (5, 1, [0], [A, B]),                             # BREED, B
]


def hatch_deal_lines():
    """`gold|eggs|plus|presses => gold|texts` for each of HATCH_DEALS."""
    global TEXT, HOLD_SCENE
    TEXT = False
    HOLD_SCENE = True
    for gold, eggs, pluses, presses in HATCH_DEALS:
        TEXTS.clear()
        count = 4 + eggs  # three in the party, one resting, then the eggs
        b = battle.setup([1, 2, 3], [1])
        b.far_stubs = {}
        b.g.hooks[0x3473] = b._ret
        log_texts(b)
        m = b.g.mem
        for i in range(3, count):
            b.create(i, i + 1)
        tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
        m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
        m[0xFF40] = 0x93
        set_gold(m, gold)
        for i in range(count):
            m[0xCB0C + 0x95 * i] = 12
        set_names(m, count)
        for k, plus in enumerate(pluses):
            m[0xCAC1 + 0x95 * (4 + k) + 0x63] = 1
            m[0xCB23 + 0x95 * (4 + k)] = plus
        m[0xC8EF], m[0xC905] = 6, 0
        for _ in range(40):
            frame(b, 0x0A, 0x4BC3)
        for bit in presses:
            for _ in range(2 if bit == 0 else 1):  # an A press lasts two frames
                frame(b, 0x0A, 0x4BC3, BUTTONS[bit])
            for _ in range(GAP):
                frame(b, 0x0A, 0x4BC3)
        got = m[0xCA4B] | m[0xCA4C] << 8 | m[0xCA4D] << 16
        yield (f"{gold}|{eggs}|{','.join(map(str, pluses))}|{','.join(map(str, presses))}"
               f" => {got}|{' '.join(f'{t:X}' for t in TEXTS)}")


def _breed_cases():
    """Parents picked by list row (Down r times, A, then INFO/OK: Down, A) over rosters of
    (level, female, in the party); the party is always the first records."""
    cases = []

    def pick(row):
        return [DOWN] * row + [A, DOWN, A]

    rosters = [
        [(12, 0, 1), (12, 1, 1), (12, 0, 1), (12, 1, 0)],      # three travellers, one resting
        [(12, 0, 1), (12, 1, 1), (12, 0, 0), (12, 1, 0)],      # two travellers
        [(12, 0, 1), (12, 1, 0), (12, 0, 0)],                  # one traveller
        [(12, 0, 1), (9, 1, 1), (10, 0, 1), (12, 1, 0)],       # a low level, and 10 exactly
        [(12, 0, 1), (12, 0, 1), (12, 1, 1), (12, 1, 0), (30, 0, 0)],
    ]
    for roster in rosters:
        n = len(roster)
        for r1 in range(min(n, 3)):
            for r2 in range(min(n - 1, 2)):
                cases.append((roster, [A] + pick(r1) + pick(r2) + [A]))        # YES
    cases.append((rosters[0], [A] + pick(0) + pick(0) + [DOWN, A]))          # NO
    cases.append((rosters[0], [A] + pick(0) + pick(0) + [B]))                # B
    cases.append((rosters[0], [A] + pick(0) + [B]))                          # B at INFO/OK
    cases.append((rosters[0], [A] + pick(0) + pick(0) + [B, B]))
    cases.append((rosters[0], [A, B]))
    cases.append((rosters[0], [A, A, DOWN, B, A, DOWN, A]))
    cases.append((rosters[0], [A, A, A, B]))                                 # INFO, B on the page
    cases.append((rosters[0], [A, A, A, A, DOWN, A]))                        # A on the page, OK
    return cases


BREED_DEALS = _breed_cases()


def breed_setup(records, gold=500):
    """The shrine (menu 6) over `records` = (level, female, in the party) and a roster order."""
    count = len(records)
    b = battle.setup([1, 2, 3], [1])
    b.far_stubs = {}
    b.g.hooks[0x3473] = b._ret
    log_texts(b)
    m = b.g.mem
    for i in range(3, count):
        b.create(i, i + 1)
    tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
    m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
    m[0xFF40] = 0x93
    set_gold(m, gold)
    set_names(m, count)
    party = [i for i, r in enumerate(records) if r[2]]
    for i, (level, female, member) in enumerate(records):
        m[0xCB0C + 0x95 * i] = level
        m[0xCAC1 + 0x95 * i + 0x0B] = int(female)
        m[0xCAC1 + 0x95 * i] = 2 if member else 1
    m[0xCA8D] = len(party)
    for k, i in enumerate(party):
        m[0xCA8E + k] = i
    m[0xC8EF], m[0xC905] = 6, 0
    return b


def run_presses(b, presses, bank=0x0A, entry=0x4BC3):
    for _ in range(40):
        frame(b, bank, entry)
    for bit in presses:
        for _ in range(2 if bit == 0 else 1):  # an A press lasts two frames
            frame(b, bank, entry, BUTTONS[bit])
        for _ in range(GAP):
            frame(b, bank, entry)


def breed_deal_lines():
    global TEXT, HOLD_SCENE
    TEXT = False
    HOLD_SCENE = True
    for records, presses in BREED_DEALS:
        TEXTS.clear()
        b = breed_setup(records)
        try:
            run_presses(b, presses)
        except RuntimeError:
            continue  # the harness' text routine ran out of budget: skip the case
        m = b.g.mem
        got = m[0xCA4B] | m[0xCA4C] << 8 | m[0xCA4D] << 16
        yield (f"{';'.join(f'{l},{int(f)},{int(p)}' for l, f, p in records)}|"
               f"{','.join(map(str, presses))} => {got}|{' '.join(f'{t:X}' for t in TEXTS)}")


def _npc_cases():
    """Menu 5 (`$0A:$442D`): the offer's YES/NO, the list (A then INFO/OK: Down, A), "start?" and
    the journal question; B and NO go back to the offer."""
    cases = []

    def pick(row):
        return [DOWN] * row + [A, DOWN, A]

    rosters = [
        [(12, 0, 1), (12, 1, 1), (12, 0, 1), (12, 1, 0)],   # three travellers
        [(12, 0, 1), (12, 1, 1), (12, 0, 0), (12, 1, 0)],   # two
        [(12, 0, 1), (12, 1, 0), (12, 0, 0)],               # one
        [(12, 0, 1), (9, 1, 1), (10, 0, 1), (12, 1, 0)],    # a low level, and 10 exactly
    ]
    for roster in rosters:
        for row in range(min(len(roster), 3)):
            cases.append((roster, [A] + pick(row) + [A, A]))          # the whole ceremony
    r0 = rosters[0]
    cases += [
        (r0, [A] + pick(0) + [DOWN, A]),             # NO at "start?"
        (r0, [A] + pick(0) + [B]),                   # B at "start?"
        (r0, [A] + pick(0) + [A, DOWN, A]),          # NO at the journal question
        (r0, [A] + pick(0) + [A, B]),                # B at the journal question
        (r0, [A, B]),                                # B at the list
        (r0, [A, A, A, B]),                          # INFO, B on the page
        (r0, [A, A, B]),                             # B at INFO/OK
        (r0, [A, DOWN, A, B]),
        (r0, [DOWN, A]),                             # NO at the offer
        (r0, [B]),                                   # B at the offer
        (r0, [A, B, A] + pick(1) + [A, A]),          # the offer again, then a different row
        (r0, [A, A, B, DOWN, A, DOWN, A, A, A]),     # the cursor stays after B at INFO/OK
    ]
    return cases


NPC_DEALS = _npc_cases()


def npc_deal_lines():
    """`records|presses => non-egg records left|texts` for each of NPC_DEALS."""
    global TEXT, HOLD_SCENE
    TEXT = False
    HOLD_SCENE = True
    for records, presses in NPC_DEALS:
        TEXTS.clear()
        b = breed_setup(records)
        m = b.g.mem
        m[0xC8EF], m[0xC8F7] = 5, 101
        try:
            run_presses(b, presses, entry=0x442D)
        except RuntimeError:
            continue
        left = sum(1 for i in range(20) if m[0xCAC1 + 0x95 * i] and not m[0xCAC1 + 0x95 * i + 0x63])
        yield (f"{';'.join(f'{l},{int(f)},{int(p)}' for l, f, p in records)}|"
               f"{','.join(map(str, presses))} => {left}|{' '.join(f'{t:X}' for t in TEXTS)}")


def _library_cases():
    """(species owned, presses): scripted walks through the families, species and pages, then
    seeded random ones."""
    import random
    rng = random.Random(7)
    owned_sets = [
        [1, 2, 3, 4, 5, 6, 7, 20, 21, 22, 23, 24, 25],
        [1, 2, 21],
        [20, 21, 22, 110, 111, 112],
        [],
    ]
    cases = [
        (owned_sets[0], [A, DOWN, A, RIGHT, LEFT, A, B, B]),
        (owned_sets[0], [DOWN, DOWN, A, A, B]),
        (owned_sets[0], [RIGHT, A, B, DOWN, A]),
        (owned_sets[1], [A, A, A, B, B, B]),
        (owned_sets[3], [A, A, B]),
    ]
    for owned in owned_sets[:3]:
        for _ in range(7):
            cases.append((owned, [rng.choice([A, A, B, UP, DOWN, DOWN, LEFT, RIGHT]) for _ in range(10)]))
    return cases


LIBRARY_DEALS = _library_cases()


def library_flow_lines():
    """`owned|presses => step;step...` with each step `mode family species page texts`."""
    global TEXT, HOLD_SCENE
    TEXT = True
    HOLD_SCENE = True
    for owned, presses in LIBRARY_DEALS:
        TEXTS.clear()
        b = boot()
        m = b.g.mem
        for i in range(0xCA94, 0xCA94 + 30):
            m[i] = 0
        for species in owned:
            m[0xCA94 + (species >> 3)] |= 0x80 >> (species & 7)
        m[0xC8F0], m[0xC8F1] = 0x40, 0x07
        log_texts(b)
        try:
            run_menu(b, 8, 0x12, 0x6061, (), frames=80)
            steps = []
            left = [False]

            def tick(press=0):
                frame(b, 0x12, 0x6061, press)
                if m[0xC905] == 4:
                    left[0] = True  # the menu's exit state; the harness would restart it

            def snapshot():
                return (m[0xC905], m[0xC906], bytes(m[0xC8DA:0xC8EA]), m[0xCAC0], len(TEXTS))

            for bit in presses:
                seen = len(TEXTS)
                before = snapshot()
                # The first press after a list opens is sometimes dropped by the harness: a
                # player would press again, so a press that changed nothing is repeated.
                for attempt in range(3):
                    for _ in range(2 if bit in (0, 1) else 1):
                        tick(BUTTONS[bit])
                    for _ in range(GAP * (4 if bit == 0 else 1)):
                        tick()
                    # A player reads the notice (`$6569`): A until the families are back.
                    for _ in range(6):
                        if m[0xC906] != 9 or m[0xC905] != 3:
                            break
                        for _ in range(2):
                            tick(BUTTONS[0])
                        for _ in range(GAP * 2):
                            tick()
                    if snapshot() != before or left[0]:
                        break
                mode = {2: 'F', 5: 'S', 7: 'P'}.get(m[0xC906], 'X') if m[0xC905] == 3 else 'E'
                if left[0]:
                    mode = 'E'
                steps.append(f"{mode} {m[0xC8DB] * 5 + (m[0xC8DA] & 0x7F)} "
                             f"{m[0xC8E3] * 5 + (m[0xC8E2] & 0x7F)} {m[0xCAC0]} "
                             + ','.join(f'{t:X}' for t in TEXTS[seen:]))
                if mode == 'E':
                    break
        except RuntimeError:
            continue
        yield f"{','.join(map(str, owned))}|{','.join(map(str, presses))} => " + ';'.join(steps)


def preview_deal_lines():
    """`eidA,eidB|owned species => text id|name` for the shrine's preview of the pair's child
    (`$0A:$5471`: `$6F9` owned, `$70C` listed in `$0A:$54C7`, else `$6FA`)."""
    import random
    global TEXT, HOLD_SCENE
    TEXT = False
    HOLD_SCENE = True
    rng = random.Random(11)
    cases = []
    for k in range(36):
        a, b = rng.sample(range(1, 150), 2)
        owned = sorted(rng.sample(range(0, 215), [0, 0, 40, 120, 215][k % 5]))
        cases.append((a, b, owned))
    pick = [DOWN] * 3 + [A, DOWN, A]
    for a, b, owned in cases:
        TEXTS.clear()
        BUFFERS.clear()
        try:
            bb = battle.setup([1, 2, 3], [1])
            bb.far_stubs = {}
            bb.g.hooks[0x3473] = bb._ret
            log_texts(bb)
            m = bb.g.mem
            bb.create(3, a)
            bb.create(4, b)
            tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
            m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
            m[0xFF40] = 0x93
            set_gold(m, 500)
            set_names(m, 5)
            for i in range(5):
                m[0xCB0C + 0x95 * i] = 12
                m[0xCAC1 + 0x95 * i] = 2 if i < 3 else 1
            m[0xCAC1 + 0x95 * 3 + 0x0B] = 0
            m[0xCAC1 + 0x95 * 4 + 0x0B] = 1
            m[0xCA8D] = 3
            for k in range(3):
                m[0xCA8E + k] = k
            for i in range(0xCA94, 0xCA94 + 30):
                m[i] = 0
            for species in owned:
                m[0xCA94 + (species >> 3)] |= 0x80 >> (species & 7)
            m[0xC8EF], m[0xC905] = 6, 0
            run_presses(bb, [A] + pick + pick)
        except RuntimeError:
            continue
        if (m[0xC8E8], m[0xCAC0]) != (3, 4):
            continue  # a dropped press picked other parents
        shown = [(t, buf) for t, buf in zip(TEXTS, BUFFERS) if t in (9, 0xA, 0x1C)]
        if not shown:
            continue
        t, buf = shown[-1]
        yield (f"{a},{b}|{','.join(map(str, owned))} => {t:X}|{buf}")


def _take_cases():
    """Menu 11 (`$0A:$6966`): "Take X with you now?" YES/NO; with a full party the list of the
    party and the newborn, INFO/OK on the one to send to the farm."""
    cases = []
    for party in (2, 3):
        cases += [
            (party, [A]),                              # YES
            (party, [DOWN, A]),                        # NO
            (party, [B]),                              # B
        ]
    cases += [
        (3, [A, A, DOWN, A]),                          # YES, the first, OK
        (3, [A, DOWN, A, DOWN, A]),                    # the second
        (3, [A, DOWN, DOWN, A, DOWN, A]),              # the third
        (3, [A, DOWN, DOWN, DOWN, A, DOWN, A]),        # the newborn itself
        (3, [A, A, A]),                                # INFO
        (3, [A, A, A, B]),                             # B on the page
        (3, [A, A, B]),                                # B at INFO/OK: back to the list
        (3, [A, B]),                                   # B at the list: the question again
        (3, [A, B, DOWN, A]),                          # ... and NO
        (3, [A, B, A, DOWN, A, DOWN, A]),
        (3, [A, A, DOWN, UP, A]),                      # the cursor back on INFO is not OK
    ]
    return cases


TAKE_DEALS = _take_cases()


def take_deal_lines():
    """`party|presses => party order|newborn|C83C|texts` for each of the TAKE_DEALS."""
    global TEXT, HOLD_SCENE
    TEXT = False
    HOLD_SCENE = True
    for party, presses in TAKE_DEALS:
        TEXTS.clear()
        b = battle.setup(list(range(1, party + 1)), [1])
        b.far_stubs = {}
        b.g.hooks[0x3473] = b._ret
        log_texts(b)
        m = b.g.mem
        b.create(party, party + 1)  # the newborn, resting at the farm
        tiles = emit_graphics.decode_stream(battle.ROM, 0x2e, 0)
        m[0x8D00:0x8D00 + len(tiles)] = bytes(tiles)
        m[0xFF40] = 0x93
        set_names(m, party + 1)
        for i in range(party + 1):
            m[0xCB0C + 0x95 * i] = 12
            m[0xCAC1 + 0x95 * i] = 2 if i < party else 1
        m[0xCA40] = party
        m[0xC83C] = 0xFF
        m[0xC8EF], m[0xC905] = 0xB, 0
        # The script reads `C83C` once the menu closes; the next entry (state 0, `$6974`) clears
        # it, so the closing is the second time state 0 runs.
        seen = []

        def entry(g, m=m, seen=seen, party=party):
            if len(seen) < 2:
                seen.append(g.mem[0xC83C])
                if len(seen) == 2:
                    order = [g.mem[0xCA8E + k] for k in range(g.mem[0xCA8D])]
                    seen.append((order, g.mem[0xCAC1 + 0x95 * party]))

        b.g.hooks[0x6974] = entry
        try:
            run_presses(b, presses, 0x0A, 0x6966)
        except RuntimeError:
            continue
        if len(seen) == 3:
            order, status = seen[2]
            closed = seen[1]
        else:
            order = [m[0xCA8E + k] for k in range(m[0xCA8D])]
            status, closed = m[0xCAC1 + 0x95 * party], -1  # still open
        yield (f"{party}|{','.join(map(str, presses))} => "
               f"{','.join(map(str, order))}|{status}|{closed}|"
               f"{' '.join(f'{t:X}' for t in TEXTS)}")


def main():
    name, *rest = sys.argv[1:]
    if name == 'takedeals':
        for line in take_deal_lines():
            print(line, flush=True)
        return
    if name == 'previews':
        for line in preview_deal_lines():
            print(line, flush=True)
        return
    if name == 'libflow':
        for line in library_flow_lines():
            print(line, flush=True)
        return
    if name == 'npcdeals':
        for line in npc_deal_lines():
            print(line, flush=True)
        return
    if name == 'breeddeals':
        for line in breed_deal_lines():
            print(line, flush=True)
        return
    if name == 'hatchdeals':
        for line in hatch_deal_lines():
            print(line, flush=True)
        return
    if name == 'arenadeals':
        for line in arena_deal_lines():
            print(line, flush=True)
        return
    if name == 'deals':
        for line in deal_lines():
            print(line, flush=True)
        return
    if name == 'deal':
        gold, count, *rest = [int(x) for x in rest]
        got, bag = shop_deal(gold, rest[:count], rest[count:])
        print(got, *bag)
        print('texts ' + ' '.join(f'{t:X}' for t in TEXTS))
        return
    if name == 'qty':
        print('\n'.join(quantity_editor()))
        return
    run, leading = SCENARIOS[name]
    values = [int(x) for x in rest]
    ink, ids = run(*values[:leading], presses=values[leading:])
    print('\n'.join(ink))
    print('\n'.join(ids))
    if TEXTS:
        print('texts ' + ' '.join(f'{t:X}' for t in TEXTS))
        print('buffers ' + ' '.join(BUFFERS))


if __name__ == '__main__':
    main()
