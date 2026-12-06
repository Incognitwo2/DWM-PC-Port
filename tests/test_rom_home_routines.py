"""Oracle for the bank $00 routines ported onto the `Home` register model.

Every routine runs from its entry address on LeafCpu (ROM bytes) and through
`home-probe` (native port) on the same seeded registers and RAM. Registers,
flags, the RAM diff above $8000 and the ordered log of ROM-region writes and
outside calls must agree. A routine's spec names its ROM entry, the outside
call targets that are stubbed on both sides, a seed generator, and any
registers or flags the ROM leaves undefined.
"""
import os
import random
import subprocess
import unittest
from pathlib import Path

from sm83_leaf import LeafCpu

ROOT = Path(__file__).resolve().parents[1]
ROM = ROOT / 'Dragon_Warrior_Monsters.gbc'
REGS = 'abcdehl'
RAND_REGS = ('a', 'b', 'c', 'd', 'e', 'h', 'l')


class HomeCpu(LeafCpu):
    def __init__(self, rom, bank=1):
        super().__init__(rom, bank)
        self.log = []

    def store(self, address, value):
        if address < 0x8000:
            self.log.append((0, address, value & 255))
        else:
            super().store(address, value)


def R(**kw):
    return kw


# name -> spec. entry: ROM address; out: outside-call stubs; gen(rng) ->
# (regs dict, {addr: value}); ignore: output columns not compared.
SPECS = {}


def spec(name, entry, gen, out=(), ignore=(), budget=2000, n=300, native=None, frame=False, halt=(), terminating=False, bank=1):
    """`native` names the probe routine when it differs from the test label —
    used for ROM twins that a single native function covers."""
    SPECS[name] = dict(entry=entry, gen=gen, out=tuple(out), ignore=set(ignore),
                       budget=budget, n=n, native=native or name, frame=frame, halt=tuple(halt), terminating=terminating, bank=bank)


def byte(rng):
    return rng.choice((0, 1, 0x7F, 0x80, 0xFE, 0xFF, rng.randrange(256), rng.randrange(256)))


def ram(rng, lo, hi):
    return rng.randrange(lo, hi)


def seeds_over(rng, addrs):
    return {a: byte(rng) for a in addrs}


def base_regs(rng):
    regs = {r: byte(rng) for r in RAND_REGS}
    regs['zero'] = rng.randrange(2)
    regs['carry'] = rng.randrange(2)
    return regs


def run_rom(rom, name, regs, seeds):
    s = SPECS[name]
    cpu = HomeCpu(rom, s['bank'])
    if s.get('frame'):
        # interrupt frame: af, bc, de, hl as `isr_frame` expects them popped
        cpu.preload = [0x5B90, 0x3C4D, 0x7E2F, 0x9A15]
    for a, v in seeds.items():
        cpu.mem[a] = v
    base = bytes(cpu.mem[0x8000:])
    for i, r in enumerate(REGS):
        cpu.reg[i] = regs[r]
    cpu.reg[7] = regs['a']
    cpu.zero, cpu.carry = bool(regs['zero']), bool(regs['carry'])
    for target in s['out']:
        def stub(c, target=target):
            c.log.append((1, target, c.reg[7], c.reg[0], c.reg[1], c.reg[2],
                          c.reg[3], c.reg[4], c.reg[5]))
            if target in s.get('halt', ()):
                c.stack[:] = [0xFFFF]
        cpu.stubs[target] = stub
    # register order in LeafCpu: b c d e h l (flags) a
    cpu.reg = [regs['b'], regs['c'], regs['d'], regs['e'], regs['h'], regs['l'], 0, regs['a']]
    cpu.run(s['entry'], budget=s['budget'])
    diff = [(0x8000 + i, v) for i, v in enumerate(cpu.mem[0x8000:]) if v != base[i]]
    out = [cpu.reg[7], cpu.reg[0], cpu.reg[1], cpu.reg[2], cpu.reg[3], cpu.reg[4],
           cpu.reg[5], int(cpu.zero), int(cpu.carry)]
    return out, diff, cpu.log


def flatten_log(log):
    flat = []
    for e in log:
        if e[0] == 1:
            # LeafCpu stub order is a,b,c,d,e,h,l as appended above
            flat.append(tuple(e))
        else:
            flat.append(tuple(e))
    return flat


class HomeHarness(unittest.TestCase):
    """Shared oracle harness; the specs live in the subclasses' modules."""

    @classmethod
    def setUpClass(cls):
        if not ROM.exists():
            raise unittest.SkipTest('requires the local ROM')
        cls.rom = ROM.read_bytes()
        combat = Path(os.environ.get(
            'DWM_COMBAT_PROBE', ROOT / 'target' / 'debug' / 'combat-probe'))
        cls.probe = Path(os.environ.get('DWM_HOME_PROBE', combat.parent / 'home-probe'))
        if not cls.probe.exists():
            raise unittest.SkipTest('run make check to build the native probe')

    def native(self, name, cases, bank=1):
        rows = []
        for regs, seeds in cases:
            row = [regs[r] for r in RAND_REGS] + [regs['zero'], regs['carry'], len(seeds)]
            for a, v in seeds.items():
                row += [a, v]
            rows.append(row)
        run = subprocess.run([str(self.probe), name, str(ROM), str(bank)],
                             input=''.join(' '.join(map(str, r)) + '\n' for r in rows),
                             capture_output=True, text=True, check=True)
        results = []
        for line in run.stdout.splitlines():
            v = [int(x) for x in line.split()]
            regs = v[:9]
            n = v[9]
            diff = [(v[10 + 2 * i], v[11 + 2 * i]) for i in range(n)]
            p = 10 + 2 * n
            m = v[p]
            p += 1
            log = []
            for _ in range(m):
                if v[p] == 0:
                    log.append((0, v[p + 1], v[p + 2]))
                    p += 3
                else:
                    log.append((1, v[p + 1], *v[p + 2:p + 9]))
                    p += 9
            results.append((regs, diff, log))
        self.assertEqual(len(results), len(cases))
        return results

    def check(self, name):
        s = SPECS[name]
        rng = random.Random(0xD00 + sum(map(ord, name)))
        cases = [s['gen'](rng) for _ in range(s['n'])]
        if s.get('terminating'):
            # some random command streams loop forever on the ROM; keep only
            # the cases the ROM finishes so the native run cannot hang either
            kept = []
            for regs, seeds in cases:
                try:
                    run_rom(self.rom, name, regs, seeds)
                except ValueError:
                    continue
                kept.append((regs, seeds))
            cases = kept
            self.assertGreaterEqual(len(cases), s['n'] // 5)
        native = self.native(s['native'], cases, s['bank'])
        cols = ['a', 'b', 'c', 'd', 'e', 'h', 'l', 'zero', 'carry']
        for (regs, seeds), (nregs, ndiff, nlog) in zip(cases, native):
            regs_out, diff, log = run_rom(self.rom, name, regs, seeds)
            keep = [i for i, c in enumerate(cols) if c not in s['ignore']]
            msg = f'{name} regs={regs} seeds={seeds}'
            self.assertEqual([regs_out[i] for i in keep], [nregs[i] for i in keep], msg)
            self.assertEqual(diff, ndiff, msg)
            self.assertEqual(flatten_log(log), flatten_log(nlog), msg)


class HomeRoutineChecks(HomeHarness):
    pass


def _make(name):
    def test(self):
        self.check(name)
    test.__name__ = f'test_{name}_matches_the_rom'
    return test


def register_tests():
    for name in SPECS:
        setattr(HomeRoutineChecks, f'test_{name}_matches_the_rom', _make(name))


# --- specs ---


def gen_plain(rng, seeds=()):
    return base_regs(rng), seeds_over(rng, seeds)


spec('mul_a_c', 0x1DBE, lambda rng: gen_plain(rng))
spec('slot_lookup', 0x2208,
     lambda rng: gen_plain(rng, [0xC86C, 0xC88A] + [0xCA8E + i for i in range(0, 0x100)]))


def gen_slot(rng, extra=(), hl_range=None, ptr_lo=0x8000):
    """Registers and RAM for a routine that resolves a battle slot in A."""
    regs = base_regs(rng)
    seeds = {0xC86C: rng.randrange(2) if rng.random() < 0.3 else 0, 0xC88A: rng.choice((0, 1, 2, 2))}
    for i in range(0x100):
        seeds[0xCA8E + i] = rng.randrange(3)
    seeds[0xCAC0] = rng.randrange(0x100)
    regs['a'] = rng.choice((0, 1, 2, 3, 0x7F, 0x80, 0x81, rng.randrange(256)))
    for a in extra:
        seeds[a] = byte(rng)
    if hl_range:
        regs['h'], regs['l'] = divmod(rng.randrange(*hl_range), 256)
    return regs, seeds


def rec_extra(base, span=0x300):
    return range(base, base + span)


spec('monster_record', 0x2229, lambda rng: gen_slot(rng))
spec('record_ptr', 0x223B, lambda rng: gen_slot(rng))
spec('record_byte', 0x224A, lambda rng: gen_slot(rng, rec_extra(0xC800, 0x600), (0xC800, 0xC900)))
spec('record_word', 0x224F, lambda rng: gen_slot(rng, rec_extra(0xC800, 0x600), (0xC800, 0xC900)))
spec('record_store_word', 0x225D, lambda rng: gen_slot(rng, (), (0xC800, 0xC900)))
spec('active_record', 0x2266, lambda rng: gen_slot(rng))
spec('active_byte', 0x2284, lambda rng: gen_slot(rng, rec_extra(0xC800, 0x600), (0xC800, 0xC900)))
spec('active_word', 0x2289, lambda rng: gen_slot(rng, rec_extra(0xC800, 0x600), (0xC800, 0xC900)))
spec('resolve_keep_hl', 0x2442, lambda rng: gen_slot(rng))


def gen_cap(rng, kind):
    """[HL] points at a stored value in work RAM; DE and BC are the operands."""
    regs = base_regs(rng)
    ptr = rng.randrange(0xC000, 0xFF00)
    regs['h'], regs['l'] = divmod(ptr, 256)
    seeds = {ptr + i: byte(rng) for i in range(3)}
    if kind == 'near16' and rng.random() < 0.5:
        regs['b'], regs['c'] = 0x03, 0xE7
    return regs, seeds


for _name, _entry in (('add16_cap', 0x2482), ('sub16_floor', 0x2496), ('add8_cap', 0x24AF),
                      ('sub8_cap', 0x24B9), ('add24_cap_99999', 0x24C3),
                      ('add24_cap_999999', 0x24E4), ('sub24_floor', 0x2500)):
    spec(_name, _entry, lambda rng: gen_cap(rng, 'near16'), n=500)


def gen_stat(rng):
    regs, seeds = gen_slot(rng)
    for i in range(0x200):
        seeds[0xCB00 + i] = byte(rng)
    return regs, seeds


spec('stat_add16', 0x2448, gen_stat, n=400)
spec('stat_sub16', 0x2468, gen_stat, n=400)
spec('stat_add8', 0x2455, gen_stat, n=400)
spec('stat_sub8', 0x2475, gen_stat, n=400)


def gen_counter(rng):
    regs = base_regs(rng)
    seeds = {0xCA4B + i: byte(rng) for i in range(9)}
    return regs, seeds


for _name, _entry in (('counter_add_99999', 0x241A), ('counter_sub_ca4b', 0x2424),
                      ('counter_add_999999', 0x242E), ('counter_sub_ca4e', 0x2438)):
    spec(_name, _entry, gen_counter, n=400)

spec('record_stat_floor', 0x22BE, gen_stat, n=300)


def gen_text(rng):
    regs = base_regs(rng)
    seeds = {0xC968: rng.choice((0x00, 0x2F, 0x30, 0x5D, 0x5E, 0x5F, 0xFF, rng.randrange(256))),
             0xC969: rng.choice((0, 0, 0, 1, rng.randrange(256)))}
    return regs, seeds


spec('text_not_plain', 0x2652, gen_text, n=300)


def gen_bits(rng):
    regs = base_regs(rng)
    ptr = rng.randrange(0xC000, 0xFF00)
    regs['h'], regs['l'] = divmod(ptr, 256)
    seeds = {ptr + i: byte(rng) for i in range(40)}
    return regs, seeds


def gen_bits_bc(rng):
    regs = base_regs(rng)
    regs['b'] = rng.choice((0, 0, 1, 2, rng.randrange(256)))
    seeds = {0xD99B + i: byte(rng) for i in range(0x400)}
    return regs, seeds


spec('bit_locate_a', 0x2683, gen_bits)
spec('bit_set_a', 0x2670, gen_bits)
spec('bit_test_a', 0x267E, gen_bits)
spec('bit_locate_bc', 0x26B3, gen_bits_bc)
spec('bit_clear_bc', 0x26A6, gen_bits_bc)
spec('bit_test_bc', 0x26AE, gen_bits_bc)

for _i, (_call, _body, *_rest) in enumerate(__import__('builtins').list(
        [(0x2304, 0x2307), (0x2311, 0x2314), (0x231E, 0x2321), (0x232B, 0x232E),
         (0x2338, 0x233B), (0x2345, 0x2348), (0x2352, 0x2355), (0x235F, 0x2362),
         (0x23E6, 0x23E9), (0x23F3, 0x23F6), (0x2400, 0x2403), (0x240D, 0x2410)])):
    spec(f'stat16:{_i}:call', _call, gen_stat, n=120)
    spec(f'stat16:{_i}:body', _body, gen_stat, n=120)
for _i, _entry in enumerate((0x2392, 0x239E, 0x23AA, 0x23CE)):
    spec(f'stat8:{_i}', _entry, gen_stat, n=200)


def test_bit_mask_table_matches_the_rom(self):
    self.assertEqual(list(self.rom[0x26D5:0x26DD]), [0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01])


HomeRoutineChecks.test_bit_mask_table_matches_the_rom = test_bit_mask_table_matches_the_rom

def gen_vram(rng):
    regs = base_regs(rng)
    regs['h'] = rng.choice((0x80, 0x90, 0x98, 0x9C))
    seeds = {0xFF41: rng.randrange(256) & ~2, 0xC82B: rng.randrange(256),
             0xC82C: rng.choice((0x80, 0x88, 0x90, 0x97, 0x98))}
    for i in range(0x40):
        seeds[0x8000 + (seeds[0xC82C] - 0x80) * 256 + seeds[0xC82B] + i - 0x10 & 0xFFFF] = byte(rng)
    return regs, seeds


def tile_ram(rng, regs, seeds):
    for i in range(0x40):
        seeds[(((seeds[0xC82C] << 8) | seeds[0xC82B]) - 0x10 + i) & 0xFFFF] = byte(rng)
    return regs, seeds


def gen_tile(rng):
    regs, seeds = gen_vram(rng)
    regs['a'] = regs['l'] = rng.randrange(0x20)
    seeds[0xC82B] = rng.randrange(0xE0)
    seeds[0xC82C] = rng.choice((0x80, 0x88, 0x90, 0x97))
    return tile_ram(rng, regs, seeds)


spec('next_column', 0x0CEE, lambda rng: gen_plain(rng))
spec('next_columns', 0x0CE7, lambda rng: gen_plain(rng), n=100, budget=20000)
spec('blank_columns', 0x0D34, lambda rng: gen_plain(rng), out=(0x1AAD,), n=100, budget=20000)
spec('bg_map_address', 0x0D11, lambda rng: gen_plain(rng, [0xFFBB, 0xFFB7]))
spec('read_banked_byte', 0x0D78, lambda rng: gen_plain(rng, [0xC824, 0x4000]))


def gen_div(rng):
    regs, seeds = gen_plain(rng)
    regs['d'], regs['e'] = rng.choice(((0, rng.randrange(1, 256)), (rng.randrange(1, 4), rng.randrange(256))))
    regs['b'], regs['c'] = rng.choice(((0, rng.randrange(256)), (rng.randrange(4), rng.randrange(256))))
    return regs, seeds


spec('divide_bc_de', 0x0ABF, gen_div, n=200, budget=200000)
spec('tile_source', 0x091A, lambda rng: gen_plain(rng, [0xC82B, 0xC82C]))
spec('copy_tile_2bpp', 0x08A2, gen_tile, n=150)
spec('or_tile', 0x08E3, gen_tile, n=150)
spec('copy_tile_bank4f', 0x0880, gen_tile, n=100)
spec('or_tile_bank4f', 0x08C1, gen_tile, n=100)
spec('clear_textbox_once', 0x0864, lambda rng: gen_plain(rng, [0xC825]), out=(0x0CFD, 0x1AAD), n=100)
spec('map_table_lookup', 0x092F, lambda rng: gen_plain(rng, [0xC822, 0xC823] + list(range(0x4000, 0x4600))), n=100)
spec('stream_pointer_next', 0x0954, lambda rng: gen_plain(rng, [0xC82D, 0xC82E]))
spec('far_set_map', 0x096D, lambda rng: gen_plain(rng), out=(0x0010,))
spec('far_store_window', 0x098F, lambda rng: gen_plain(rng), out=(0x0010,))

def gen_dec_hl(rng, extra=()):
    regs = base_regs(rng)
    ptr = rng.randrange(0xC000, 0xFE00)
    regs['h'], regs['l'] = divmod(ptr, 256)
    seeds = {ptr + i: byte(rng) for i in range(12)}
    for a in extra:
        seeds[a] = byte(rng)
    return regs, seeds


def gen_dec_byte(rng):
    regs, seeds = gen_dec_hl(rng)
    regs['a'] = rng.choice((0, 5, 9, 10, 99, 100, 199, 200, 255, rng.randrange(256)))
    regs['e'] = rng.randrange(1, 256)
    return regs, seeds


def counter24(rng):
    return rng.choice((0, 9, 10, 999, 1000, 9999, 10000, 99999, 100000, 999999, 1000000,
                       rng.randrange(1000), rng.randrange(0x1000000),
                       rng.randrange(1000000), rng.randrange(100000), rng.randrange(10000)))


def gen_dec24(rng):
    regs, seeds = gen_dec_hl(rng)
    v = counter24(rng)
    for i in range(3):
        seeds[0xFFD5 + i] = (v >> (8 * i)) & 255
    return regs, seeds


def gen_div24(rng):
    regs, seeds = gen_dec24(rng)
    seeds[0xFFDB] = rng.choice((0, 1, 0x0F))
    regs['d'], regs['e'] = rng.choice(((0x42, 0x40), (0x86, 0xA0), (0x27, 0x10), (0, 7),
                                         (rng.randrange(256), rng.randrange(1, 256))))
    if regs['d'] == 0 and regs['e'] == 0 and seeds[0xFFDB] == 0:
        regs['e'] = 1
    divisor = (seeds[0xFFDB] << 16) | (regs['d'] << 8) | regs['e']
    v = rng.randrange(min(0x1000000, divisor * 40 + 1))
    for i in range(3):
        seeds[0xFFD5 + i] = (v >> (8 * i)) & 255
    return regs, seeds


def gen_dec_bc(rng):
    regs, seeds = gen_dec_hl(rng)
    v = rng.choice((0, 9, 10, 99, 100, 999, 1000, 9999, 10000, 65535, rng.randrange(65536),
                    rng.randrange(1000), rng.randrange(100)))
    regs['b'], regs['c'] = divmod(v, 256)
    return regs, seeds


spec('store_digit', 0x0AD4, lambda rng: gen_dec_hl(rng))
spec('decimal_digit', 0x09BD, gen_dec_byte, n=200)
spec('decimal_byte', 0x09A4, gen_dec_byte, n=300, budget=20000)
spec('div24_step', 0x0A52, gen_div24, n=300, budget=300000)
spec('div24_probe', 0x0A2E, gen_div24, n=300, budget=300000)
spec('decimal_bc_full', 0x0A9F, gen_dec_bc, n=200, budget=200000)
spec('decimal_bc_trim', 0x0A7C, gen_dec_bc, n=200, budget=200000)
spec('decimal_24', 0x09C7, gen_dec24, n=300, budget=400000)

spec('vram_store', 0x1AAD, lambda rng: gen_vram(rng))
spec('vram_store_inc', 0x1AB9, lambda rng: gen_vram(rng))
def gen_bank1(rng):
    regs, seeds = gen_plain(rng, [0xC81D, 0xFF4F])
    seeds[0xFF41] = rng.randrange(256) & ~2
    return regs, seeds


spec('vram_store_bank1', 0x1AC5, gen_bank1)
spec('bg_cursor_add', 0x0CFD, lambda rng: gen_plain(rng, [0xC83E, 0xC83F]))


def gen_rect(rng):
    regs, seeds = gen_vram(rng)
    seeds.update({0xC827: rng.randrange(256), 0xC828: rng.randrange(4),
                  0xC829: rng.randrange(1, 4), 0xC82A: rng.randrange(1, 5),
                  0xC83E: rng.randrange(256), 0xC83F: rng.choice((0x98, 0x9C))})
    seeds[0xFF41] = 0
    return regs, seeds


spec('fill_bg_rect', 0x0CA0, gen_rect, n=100, budget=20000)


def gen_selector(rng, base):
    regs = base_regs(rng)
    seeds = {}
    regs['d'] = rng.choice((base, base, base + 1, base + 2, rng.randrange(256)))
    return regs, seeds


for _i, (_addr, _hi) in enumerate(((0x0B3E, 2), (0x0B69, 3), (0x0B93, 4), (0x0BBE, 5),
                                   (0x0BFD, 6), (0x0C13, 7), (0x0C3F, 8), (0x0C6A, 9))):
    spec(f'selector:{_i}', _addr, lambda rng, _hi=_hi: gen_selector(rng, _hi), out=(0x0010,), n=300)

def gen_fill(rng):
    regs = base_regs(rng)
    ptr = rng.randrange(0xC000, 0xFE00)
    regs['h'], regs['l'] = divmod(ptr, 256)
    regs['b'], regs['c'] = 0, rng.randrange(1, 40)
    return regs, {}


def gen_tile_direct(rng):
    regs = base_regs(rng)
    regs['h'] = rng.choice((0x80, 0x90, 0x98))
    regs['a'] = rng.randrange(0x20)
    return regs, {0x4000: rng.randrange(256)}


def gen_sprite(rng):
    regs = base_regs(rng)
    ptr = rng.randrange(0xC001, 0xC0A0)
    regs['d'], regs['e'] = divmod(ptr, 256)
    seeds = {ptr - 1: byte(rng), ptr: byte(rng), 0xFFBB: byte(rng), 0xFFB7: byte(rng),
             0xFFD4: byte(rng), 0xFF41: rng.randrange(256) & ~2}
    for i in range(0x400):
        seeds[0x9800 + i] = byte(rng)
    return regs, seeds


spec('fill_bc', 0x12C7, gen_fill, n=100, budget=5000)
spec('fill4', 0x1412, lambda rng: gen_dec_hl(rng))
spec('clear_scroll_shadow', 0x140B, lambda rng: gen_plain(rng, range(0xFFB7, 0xFFBF)))
spec('copy_tile_direct', 0x0D40, gen_tile_direct, n=100)
spec('sprite_tile_cmp', 0x0FDD, gen_sprite, n=300)
spec('delay_short', 0x1013, lambda rng: gen_plain(rng, [0xC81C]), n=6, budget=60000)


def gen_delay_long(rng):
    regs, seeds = gen_plain(rng, [0xC81C])
    regs['b'], regs['c'] = 0, rng.randrange(1, 3)
    return regs, seeds


spec('delay_long', 0x10CF, gen_delay_long, n=6, budget=60000)
spec('clear_c777', 0x11BC, lambda rng: gen_plain(rng, range(0xC777, 0xC788)))
spec('lcd_off', 0x11E7, lambda rng: gen_plain(rng, [0xFF40, 0xC8A1, 0xFF44]) if False else
     (lambda r: (r[0], {**r[1], 0xFF44: 0x91}))(gen_plain(rng, [0xFF40, 0xC8A1])))
spec('lcd_on', 0x11FB, lambda rng: gen_plain(rng, [0xC8A1, 0xC81C]), out=(0x0010,), n=6, budget=60000)
spec('scroll_to_hardware', 0x122F, lambda rng: gen_plain(rng, [0xFFB7, 0xFFBB, 0xFFB5, 0xFFB6]))
spec('palette_from_shadow', 0x124C, lambda rng: gen_plain(rng, [0xC89B, 0xC89C, 0xC89D]), out=(0x0010,))
spec('serial_regs', 0x127F, lambda rng: gen_plain(rng))
spec('serial_send_int', 0x126B, lambda rng: gen_plain(rng))
spec('serial_send_ext', 0x1275, lambda rng: gen_plain(rng))
spec('clear_ram', 0x1288, lambda rng: gen_plain(rng, [0xC81D, 0xC000, 0xDDFF, 0xC123, 0xFF90]), n=4, budget=2000000)
spec('clear_bg_maps', 0x12A5, lambda rng: gen_plain(rng, [0xC81D, 0x9800, 0x9C00]), n=6, budget=2000000)
spec('palette_defaults', 0x13EF, lambda rng: gen_plain(rng))
spec('clear_oam', 0x1417, lambda rng: gen_plain(rng, [0xFFCB, 0xC000, 0xC09F, 0xC050]), n=20, budget=20000)
spec('clear_unused_sprites', 0x1424, lambda rng: gen_plain(rng, [0xFFCB, 0xC000, 0xC090]) if False else
     (lambda r: (r[0], {**r[1], 0xFFCB: rng.randrange(0x29)}))(gen_plain(rng, range(0xC000, 0xC0B0))), n=100, budget=20000)

def gen_lz(rng, vram=False, guarded=False):
    regs = base_regs(rng)
    regs['d'] = rng.randrange(0x60)
    regs['e'] = rng.randrange(4)
    dest = rng.randrange(0x8000, 0x9800) if vram else rng.randrange(0xC000, 0xDF00)
    regs['h'], regs['l'] = divmod(dest, 256)
    length = rng.randrange(1, 70)
    marker = rng.choice((0x00, 0xE5, 0x5A, 0xFF))
    stream = 0x6000 + rng.randrange(0x100)
    seeds = {0x4000: rng.randrange(256), 0xFF41: rng.randrange(256) & ~2, 0xDA78: 0}
    table = 0x4001 + regs['e'] * 2
    seeds[table], seeds[table + 1] = stream & 255, stream >> 8
    seeds[stream], seeds[stream + 1], seeds[stream + 2] = length & 255, length >> 8, marker
    pos = stream + 3
    for _ in range(length * 3):
        if rng.random() < 0.3:
            seeds[pos] = marker
        else:
            seeds[pos] = rng.choice((0, 1, 0x20, 0x7F, rng.randrange(256)))
        if seeds[pos] == marker and rng.random() < 0.5:
            pass
        pos += 1
    # reference operands: bias offset/count bytes so windows are hit
    for k in range(stream + 3, pos):
        if seeds[k] == marker:
            seeds[k + 1] = rng.randrange(0x30) if rng.random() < 0.8 else rng.randrange(256)
            seeds[k + 2] = rng.choice((0x00, 0x01, 0x02, 0x0F, 0x1F, 0x10, rng.randrange(256)))
    return regs, seeds


spec('lz_open', 0x1627, lambda rng: gen_lz(rng), n=100)
spec('lz_ram', 0x14E1, lambda rng: gen_lz(rng), n=250, budget=200000)
spec('lz_vram', 0x1589, lambda rng: gen_lz(rng, True), n=250, budget=200000)
spec('lz_ram_guarded', 0x14CF, lambda rng: gen_lz(rng), n=100, budget=200000)
spec('lz_vram_guarded', 0x1577, lambda rng: gen_lz(rng, True), n=100, budget=200000)

def gen_fade(rng, step_max=0x1F):
    regs = base_regs(rng)
    seeds = {0xC850: rng.choice((0x00, 0x01, 0x80, 0x81, 0x7F)),
             0xC851: rng.randrange(256), 0xC852: rng.randrange(256),
             0xC853: byte(rng), 0xC854: byte(rng), 0xC855: byte(rng),
             0xC856: rng.randrange(step_max + 1), 0xC857: rng.randrange(4),
             0xC858: rng.choice((0, 0, 1, 3)), 0xC85A: rng.randrange(0, 0x18, 2),
             0xC81C: rng.choice((0, 0, 0, 1)), 0xC8A1: byte(rng)}
    for i in range(0x30):
        seeds[0xC7D7 + i] = byte(rng)
    for i in range(0x20):
        seeds[0xC89B + i] = byte(rng)
    return regs, seeds


def gen_fade_mono(rng):
    regs, seeds = gen_fade(rng, 4)
    return regs, seeds


def gen_mono_field(rng):
    regs, seeds = gen_fade(rng, 4)
    regs['b'] = rng.randrange(0, 5)
    regs['c'] = rng.choice((0, 0x40, rng.randrange(256)))
    return regs, seeds


def gen_hl_ram(rng):
    regs, seeds = gen_fade(rng, 4)
    ptr = rng.randrange(0xC000, 0xFE00)
    regs['h'], regs['l'] = divmod(ptr, 256)
    return regs, seeds


spec('fade_done', 0x1AA1, lambda rng: gen_plain(rng, [0xC850]))
spec('fade_channel', 0x1948, lambda rng: (lambda r: (dict(r[0], b=rng.randrange(0, 0x20)), r[1]))(gen_plain(rng, [0xC851])), n=400)
spec('fade_color', 0x18ED, gen_fade, n=300)
spec('fade_next_color', 0x18E5, gen_fade, n=200)
spec('fade_palette', 0x18DC, gen_fade, n=200)
spec('palette_packet', 0x18C0, lambda rng: (lambda r: (dict(r[0], h=0xC7, l=0xD7, d=0xC7, e=0x77), r[1]))(gen_fade(rng)), out=(0x0010,), n=100)
spec('fade_step', 0x185F, gen_fade, out=(0x0010,), n=60, budget=600000)
spec('mono_field_down', 0x19FB, gen_mono_field)
spec('mono_field_down_rot', 0x19F6, gen_mono_field)
spec('mono_field_up', 0x1A91, gen_mono_field)
spec('mono_field_up_rot', 0x1A8C, gen_mono_field)
spec('mono_palette_down', 0x19E0, gen_hl_ram)
spec('mono_palette_up', 0x1A76, gen_hl_ram)
spec('mono_palettes_down', 0x19BA, gen_fade_mono)
spec('mono_palettes_up', 0x1A50, gen_fade_mono)
spec('fade_tick_mono_1969', 0x1969, gen_fade_mono, n=300)
spec('fade_tick_mono_1a08', 0x1A08, gen_fade_mono, n=300)

# ROM twins: the window-tile code repeats the text-digit helpers byte for byte.
spec('next_column_twin_20df', 0x20DF, lambda rng: gen_plain(rng), native='next_column')
spec('divide_bc_de_twin_20be', 0x20BE, gen_div, n=200, budget=200000, native='divide_bc_de')
spec('div24_step_twin_2036', 0x2036, gen_div24, n=300, budget=300000, native='div24_step')
spec('div24_probe_twin_2012', 0x2012, gen_div24, n=300, budget=300000, native='div24_probe')
spec('window_digit', 0x20D3, lambda rng: gen_dec_hl(rng))
spec('window_blank', 0x20D9, lambda rng: gen_dec_hl(rng))
spec('window_decimal_bc_full', 0x2095, gen_dec_bc, n=200, budget=200000)
spec('window_decimal_bc_trim', 0x2060, gen_dec_bc, n=200, budget=200000)
spec('window_decimal_24', 0x1F90, gen_dec24, n=300, budget=400000)

spec('packet_queue_reset', 0x1ED5, lambda rng: gen_plain(rng, range(0xC774, 0xC79A)))


def gen_packet(rng):
    regs = base_regs(rng)
    cursor = rng.randrange(0xC779, 0xC790)
    seeds = {0xC775: cursor & 255, 0xC776: cursor >> 8, 0xC778: rng.randrange(256)}
    for i in range(0x30):
        seeds[0xC777 + i] = byte(rng)
    return regs, seeds


spec('packet_fill', 0x1EF5, gen_packet)
spec('packet_fill_typed', 0x1F27, gen_packet)
spec('packet_queue_flush', 0x1F59, gen_packet, out=(0x0010,))


def gen_sram_byte(rng):
    regs = base_regs(rng)
    ptr = rng.randrange(0xA000, 0xC000)
    regs['h'], regs['l'] = divmod(ptr, 256)
    return regs, {ptr: byte(rng), 0x0100: byte(rng)}


spec('sram_read', 0x20EE, gen_sram_byte)
spec('sram_write', 0x20FE, gen_sram_byte)


def gen_sram_block(rng):
    regs = base_regs(rng)
    src = rng.randrange(0xC000, 0xD000)
    dst = rng.randrange(0xA000, 0xB000)
    n_bytes = rng.randrange(1, 40)
    regs['h'], regs['l'] = divmod(src, 256)
    regs['d'], regs['e'] = divmod(dst, 256)
    regs['b'], regs['c'] = divmod(n_bytes, 256)
    seeds = {src + i: byte(rng) for i in range(n_bytes)}
    seeds.update({dst + i: byte(rng) for i in range(n_bytes)})
    return regs, seeds


def gen_checksum(rng):
    regs, seeds = gen_sram_block(rng)
    return regs, seeds


spec('sram_checksum', 0x210E, gen_checksum, n=100)
spec('sram_store_block', 0x2184, gen_sram_block, n=100)
spec('sram_load_block', 0x21F5, gen_sram_block, n=100)


def gen_save(rng):
    regs = base_regs(rng)
    seeds = {}
    for base, ln in ((0xFF8A, 0x21), (0xC8EA, 0x1100), (0xC300, 0x200), (0xC200, 0x100)):
        for k in rng.sample(range(ln), 12):
            seeds[base + k] = byte(rng)
    for k in rng.sample(range(0x2000), 40):
        seeds[0xA000 + k] = byte(rng)
    seeds[0xA002] = rng.choice((0, 1, 0xFF))
    return regs, seeds


spec('sram_seal', 0x2158, gen_save, n=4, budget=1000000)
spec('save_game', 0x2128, gen_save, n=3, budget=3000000)
spec('save_extra', 0x2197, gen_save, n=3, budget=3000000)
spec('load_game', 0x21B2, gen_save, n=6, budget=3000000)

spec('joypad_read', 0x1082, lambda rng: gen_plain(rng, [0xFF00, 0xC76C, 0xC76D, 0xC76E, 0xC76F, 0xC770, 0xC771]), n=300, budget=5000)
spec('link_send_f5', 0x1DA2, lambda rng: (lambda r: (r[0], {**r[1], 0xC864: 0x40 | r[1].get(0xC864, 0)}))(gen_plain(rng, [0xC863, 0xC864])), n=100)
spec('fade_reset', 0x1671, lambda rng: gen_plain(rng, [0xC850, 0xC851]))
spec('fade_save_palettes', 0x1660, lambda rng: gen_plain(rng, [0xC89B, 0xC89C, 0xC89D, 0xC850]))


def gen_splash(rng):
    regs = base_regs(rng)
    regs['d'] = rng.randrange(0x40)
    regs['e'] = rng.randrange(4)
    seeds = {0xC81C: rng.choice((0, 1, 1)), 0xFF40: byte(rng), 0xFF44: 0x91,
             0xC8A1: byte(rng), 0x4000: byte(rng), 0xDA78: 0, 0xFF41: 0}
    return regs, seeds


def gen_splash_raw(rng):
    regs, seeds = gen_splash(rng)
    regs['b'], regs['c'] = 0, rng.randrange(1, 20)
    table = 0x4001 + regs['e'] * 2
    seeds[table], seeds[table + 1] = 0x00, 0x70
    for k in range(40):
        seeds[0x7000 + k] = byte(rng)
    return regs, seeds


def gen_splash_lz(rng):
    regs, seeds = gen_lz(rng)
    seeds.update({0xC81C: 1, 0xFF40: byte(rng), 0xFF44: 0x91, 0xC8A1: byte(rng)})
    regs['d'] = rng.randrange(0x40)
    return regs, seeds


spec('splash_raw', 0x113E, gen_splash_raw, out=(0x0010,), n=8, budget=3000000)
spec('splash_compressed', 0x10E5, gen_splash_lz, out=(0x0010,), n=8, budget=5000000)


def gen_queue(rng):
    regs = base_regs(rng)
    dst = rng.randrange(0x9800, 0x9C00)
    seeds = {0xC740: dst & 255, 0xC741: dst >> 8, 0xC742: rng.choice((0, 0, 1, 1, 0xFF, 2)),
             0xC743: rng.randrange(1, 12), 0xC81D: rng.choice((0, 1)), 0xFF4F: 0}
    for k in range(0x40):
        seeds[0xC744 + k] = byte(rng)
    return regs, seeds


spec('vram_queue_flush', 0x143C, gen_queue, n=300, budget=20000)

spec('interrupt_enable', 0x1227, lambda rng: gen_plain(rng))
spec('serial_wait', 0x1220, lambda rng: gen_plain(rng, [0xFF02]) if False else
     (lambda r: (r[0], {0xFF02: byte(rng) & 0x7F}))(gen_plain(rng)))


def gen_scene(rng):
    regs, seeds = gen_splash_raw(rng)
    regs['a'] = rng.choice((0, 1, 2, 3, 4, 0xFF))
    seeds[0xC81B] = rng.choice((0xAA, regs['a'], rng.randrange(256)))
    seeds[0xC81C] = 1
    for e in (5, 6, 8, 0, 1, 0x11, 0x24, 0x25):
        seeds[0x4001 + 2 * e], seeds[0x4002 + 2 * e] = 0x00, 0x70
    for e in (7, 9, 0x12, 0x13):
        seeds[0x4001 + 2 * e], seeds[0x4002 + 2 * e] = 0x00, 0x7F
    seeds[0x7F00], seeds[0x7F01], seeds[0x7F02] = 24, 0, 0xE5
    for k in range(60):
        seeds[0x7F03 + k] = 0xE5 if rng.random() < 0.2 else byte(rng)
    return regs, seeds


spec('splash_scene', 0x1C89, gen_scene, out=(0x0010,), n=16, budget=20000000)


def gen_teardown(rng):
    regs = base_regs(rng)
    seeds = {0xC86C: rng.choice((0, 1)), 0xC864: byte(rng), 0xC863: byte(rng),
             0xFF02: byte(rng) & 0x7F, 0xFF01: rng.choice((0xF5, byte(rng)))}
    for k in range(0x10):
        seeds[0xC842 + k] = byte(rng)
    return regs, seeds


spec('link_teardown', 0x1D45, gen_teardown, out=(0x1DA2,), n=120, budget=300000)

spec('window_decimal_bc_trim_2071', 0x2071, gen_dec_bc, n=200, budget=200000)
spec('window_decimal_bc_trim_2082', 0x2082, gen_dec_bc, n=200, budget=200000)
spec('window_decimal_bc_tail_20ad', 0x20AD, gen_dec_bc, n=200, budget=200000)


def gen_party(rng):
    regs, seeds = gen_plain(rng)
    seeds = {}
    seeds[0xCA8D] = rng.choice((0, 1, 2, 3))
    seeds[0xCA3F] = rng.choice((0, 1))
    seeds[0xC86C] = 0
    for i in range(0x80):
        seeds[0xCA8E + i] = rng.randrange(3)
    for i in range(0x300):
        seeds[0xCB00 + i] = byte(rng)
    for i in range(0x20):
        seeds[0xC1C0 + i] = byte(rng)
    regs['a'] = rng.randrange(3)
    regs['h'], regs['l'] = 0xC1, rng.choice((0xC0, 0xC7, 0xCE))
    return regs, seeds


def gen_party_entry(rng):
    regs, seeds = gen_party(rng)
    return regs, seeds


spec('party_panel', 0x2518, gen_party, n=80, budget=500000)
spec('party_entry', 0x255F, gen_party_entry, n=150, budget=500000)


def gen_panel(rng):
    regs = base_regs(rng)
    seeds = {0xFFBB: byte(rng), 0xFFB7: byte(rng), 0xC81D: rng.choice((0, 1)), 0xFF4F: 0,
             0xFF41: 0}
    for i in range(0x40):
        seeds[0xC1C0 + i] = byte(rng)
    return regs, seeds


spec('draw_panel', 0x25F1, gen_panel, n=100, budget=100000)

def gen_word_table(rng, base=None):
    regs = base_regs(rng)
    if base is None:
        ptr = rng.randrange(0xC000, 0xFE00)
        regs['h'], regs['l'] = divmod(ptr, 256)
    else:
        ptr = base
    seeds = {(ptr + i) & 0xFFFF: byte(rng) for i in range(0x200)}
    seeds = {a: v for a, v in seeds.items() if not 0x2FF5 <= a <= 0x3000}
    return regs, seeds


spec('word_table_load', 0x2FF6, lambda rng: (lambda r: (r[0], {a: v for a, v in r[1].items() if a >= 0x8000}))(gen_word_table(rng)), n=300)
for _i, (_entry, _base) in enumerate(((0x2FDA, 0xDBB3), (0x2FE1, 0xDBD3), (0x2FE8, 0xDBA3), (0x2FEF, 0xDBC3))):
    spec(f'word_table_front:{_i}', _entry, lambda rng, _b=_base: gen_word_table(rng, _b), n=100)
spec('stat_clear_obj', 0x2EFA, out=(0x2F40,), gen=lambda rng: (lambda r: (r[0], {0xFF41: byte(rng) & ~3, 0xFF40: byte(rng)}))(gen_plain(rng)))


def gen_raster(rng):
    regs = base_regs(rng)
    seeds = {0xFF44: rng.randrange(0x90), 0xFF45: rng.choice((0, 0x7C, 0x7E, 0x7F, 0x80, rng.randrange(256))),
             0xFFB7: byte(rng), 0xFFBB: byte(rng)}
    for i in range(0x100):
        seeds[0xC100 + i] = byte(rng)
    return regs, seeds


spec('raster_scroll_x', 0x2F08, gen_raster, out=(0x2F40,))
spec('raster_scroll_y', 0x2F24, gen_raster, out=(0x2F40,))


def gen_party_sprites(rng):
    regs = base_regs(rng)
    seeds = {0xDA80: rng.choice((0, 1, 1, 1)), 0xC863: byte(rng),
             0xDB88: rng.choice((0, 1, 2, 3, 4, 5, byte(rng))), 0xDB89: rng.choice((0, 1, 2, 3, 4, 5, byte(rng))),
             0xDA81: rng.choice((0xFF, 0x05, 0x0D, 0x0E, 0x14, 0x15, 0x16, 0x20, 0x21, 0x2B, 0x2C, 0x30)),
             0xDB8A: rng.choice((0xC5, 0xC4)), 0xDB75: rng.choice((0, 1, 2, 3)),
             0xDD1F: rng.choice((0, 1)), 0xDD20: rng.choice((0, 1)), 0xDD21: rng.choice((0, 1))}
    return regs, seeds


spec('party_sprites', 0x3001, gen_party_sprites, out=(0x0010,), n=600)

def test_sound_table_matches_the_rom(self):
    run = subprocess.run([str(self.probe), 'sound_table_dump', str(ROM)],
                         input='0 0 0 0 0 0 0 0 0 0\n', capture_output=True, text=True, check=True)
    v = [int(x) for x in run.stdout.split()]
    n = v[9]
    got = {v[10 + 2 * i]: v[11 + 2 * i] for i in range(n)}
    table = self.rom[0x3466:0x3466 + 13]
    for k, b in enumerate(table):
        if b:
            self.assertEqual(got.get(0x8000 + k, 0), b, f'table byte {k}')


HomeRoutineChecks.test_sound_table_matches_the_rom = test_sound_table_matches_the_rom


def gen_sound_start(rng):
    regs = base_regs(rng)
    seeds = {0xDE24: rng.choice((0, 5, 0x20, 0x21, 0x30, 0x36, 0x37, 0x40, 0x80, rng.randrange(255))),
             0xDE1D: byte(rng), 0x4000: rng.randrange(256)}
    for i in range(0x80):
        seeds[0xDD80 + i] = byte(rng)
    for i in range(0x400):
        seeds[0x4001 + i] = byte(rng)
    for i in range(0x20):
        seeds[0xDD80 + i] = rng.choice((0xFF, byte(rng)))
    return regs, seeds


spec('sound_command_start', 0x33D2, gen_sound_start, n=300)
for _k, _entry in ((2, 0x33CF), (3, 0x33CC), (4, 0x33C9)):
    spec(f'sound_command_start_n:{_k}', _entry, gen_sound_start, n=100)
spec('sound_channel_mark', 0x337A, lambda rng: gen_plain(rng, [0xDE23, 0xDE28]), n=150)


def gen_volume(rng):
    regs = base_regs(rng)
    seeds = {0xDE26: rng.choice((0, 1, 3, 5, 0x0F, byte(rng))), 0xDE28: rng.choice((0, 3, 0xFF, byte(rng))),
             0xDE27: byte(rng)}
    seeds[0xDE28] = rng.choice((seeds[0xDE26], 0xFF, byte(rng)))
    for i in range(0x80):
        seeds[0xDD84 + i] = byte(rng)
    return regs, seeds


spec('sound_volume_apply', 0x3390, gen_volume, n=300)

def gen_sound(rng):
    regs = base_regs(rng)
    seeds = {0xDE1C: byte(rng), 0xDE1F: rng.choice((0, 0, 0x03, byte(rng))),
             0xDE1E: rng.choice((0, 1, 2, 3)), 0xDE21: rng.choice((0, 5, 0x0A, 0x0F)),
             0xDE22: byte(rng), 0xDE1D: byte(rng)}
    if rng.random() < 0.5:
        seeds[0xDE1C] = 0
    for a in (0xFFEB, 0xFFF0, 0xFFF1, 0xFFF2, 0xFFF3, 0xFFF4, 0xFFF5, 0xFFF6, 0xFFF7, 0xFFFB, 0xFFFC, 0xFFE5):
        seeds[a] = byte(rng)
    seeds[0xFFFC] = rng.randrange(0x40)
    seeds[0xFFF1] = rng.choice((0, 1, 5, 0x13, 0x20, byte(rng)))
    seeds[0xFFF5] = rng.choice((0, 1, 1, 2, byte(rng)))
    seeds[0xFFF3] = rng.choice((0, 1, 2, 0x80, 0xFF, byte(rng)))
    seeds[0xFFEB] = rng.choice((0x00, 0x10, 0xE0, 0xF0, 0x0F, byte(rng)))
    seeds[0xFFFB] = rng.choice((0, 0, 1))
    seeds[0xFFE5] = rng.choice((0x80, 0xF0, 0x00, byte(rng)))
    for a in range(0xFF10, 0xFF30):
        seeds[a] = byte(rng)
    return regs, seeds


def gen_sound_c(rng):
    regs, seeds = gen_sound(rng)
    regs['c'] = rng.choice((0x12, 0x13, 0x14, 0x05))
    return regs, seeds


spec('sound_reg_write', 0x3954, gen_sound_c, n=200)
spec('sound_envelope_write', 0x393C, gen_sound, n=300)
spec('sound_silence', 0x3A30, gen_sound, n=200)
spec('sound_mask_clear', 0x3A38, gen_sound, n=200)
spec('sound_volume_step', 0x392E, gen_sound, n=300)
spec('sound_volume_plain', 0x395D, gen_sound, n=100)
spec('sound_note_on', 0x3905, gen_sound, n=400)
spec('sound_ramp', 0x38C6, gen_sound, n=500)
spec('sound_note_table', 0x398E, gen_sound, n=600)
spec('sound_note_update', 0x3974, gen_sound, n=600)

def gen_wave(rng):
    regs = base_regs(rng)
    seeds = {0xDE2B: byte(rng), 0xFFED: rng.choice((0, 1, 2, byte(rng))), 0xC9C1: byte(rng),
             0xCD90: byte(rng), 0xCCB7: byte(rng)}
    if rng.random() < 0.4:
        seeds[0xDE2B] = seeds[0xFFED]
    regs['d'] = rng.choice((0xC0, 0xC1, 0xD0, 0xDF))
    regs['e'] = byte(rng)
    regs['h'] = rng.choice((0xC0, 0xC9, 0xD0, 0x3E))
    for a in range(rng.choice((0xC000, 0xD000)), 0xFF00, 0x207):
        seeds[a] = byte(rng)
    seeds[(regs['d'] << 8) | regs['e']] = rng.choice((0, 1, 2, 0x10, byte(rng)))
    return regs, seeds


spec('wave_load', 0x3C03, gen_wave, n=200)
spec('wave_copy', 0x3C13, gen_wave, n=200)
spec('wave_select', 0x3CA7, gen_wave, out=(0x0028, 0x0020), n=200)
spec('wave_select_step', 0x3F66, gen_wave, out=(0x093D, 0x0028, 0x0020), n=200)
spec('wave_select_finish', 0x3ECB, gen_wave, out=(0x093D, 0x0028, 0x0020, 0x091E), n=200)

def gen_isr(rng):
    regs = base_regs(rng)
    seeds = {0xFF40: byte(rng), 0xDDC2: byte(rng), 0xC984: rng.choice((0, 0, 1)),
             0xC990: byte(rng), 0xDDC1: byte(rng), 0xDDC7: rng.choice((0, 1)),
             0xC999: byte(rng), 0xC8B1: rng.choice((0, 1, 5, 0x0F, byte(rng))),
             0xC8B2: rng.choice((0, 1, 6, 0x0E, byte(rng))), 0xC8A3: rng.choice((0, 1)),
             0xC824: byte(rng), 0xC86C: rng.choice((0, 1)), 0xC8C8: byte(rng),
             0xC8C9: rng.choice((0, 0, 0xFF, 1)), 0xC863: byte(rng), 0xC8A2: byte(rng),
             0xC842: byte(rng), 0xC843: byte(rng), 0xC873: rng.choice((0xFF, 0xFF, byte(rng))),
             0xC871: rng.choice((0, 0, 1)), 0xC872: rng.choice((0, 1)),
             0xC874: byte(rng), 0xC875: rng.choice((0xC0, 0xC9, 0xD0, byte(rng)))}
    for a in range(0xC991, 0xC999):
        seeds[a] = byte(rng)
    for a in range(0xC000, 0xDF00, 0x131):
        seeds[a] = byte(rng)
    regs['d'] = rng.choice((0, 1, byte(rng)))
    return regs, seeds


spec('video_latch', 0x00C2, gen_isr, out=(0x1214,), n=200)
spec('script_tick', 0x047E, gen_isr, out=(0x015A, 0x12EE, 0x126B), n=400)
spec('script_fetch', 0x04A6, gen_isr, out=(0x12EE, 0x126B), n=300)
spec('script_fetch_b', 0x04A7, gen_isr, out=(0x12EE, 0x126B), n=300)
spec('script_emit', 0x04ED, gen_isr, out=(0x126B,), n=100)
spec('screen_shake', 0x056E, gen_isr, n=300)
spec('effect_tick', 0x05AD, gen_isr, out=(0x143C,), n=100)
spec('window_prologue', 0x062F, gen_isr, out=(0x0641,), halt=(0x0641,), n=100)
spec('isr_stat', 0x0048, gen_isr, out=(0x2EEA,), n=20)
spec('isr_timer', 0x0050, gen_isr, n=20)
spec('isr_serial', 0x0058, gen_isr, out=(0x2EDD,), n=20)
spec('isr_joypad', 0x0060, gen_isr, n=20)
spec('isr_frame', 0x0066, gen_isr, frame=True, n=400, halt=(0x0081,),
     out=(0xFF90, 0x0EF7, 0x0081, 0x1214, 0x12EE, 0x126B, 0x015A))

def gen_oam(rng):
    regs, seeds = gen_sprite(rng)
    table = rng.randrange(0xC400, 0xC600)
    regs['h'], regs['l'] = divmod(table, 256)
    regs['d'], regs['e'] = 0xC0, rng.randrange(4, 8)
    n = rng.randrange(0, 45)
    for i in range(n):
        seeds[table + 4 * i] = rng.randrange(0x100) if rng.random() < 0.8 else rng.choice((0, 0x10, 0xF0))
        seeds[table + 4 * i + 1] = byte(rng)
        seeds[table + 4 * i + 2] = byte(rng)
        seeds[table + 4 * i + 3] = byte(rng)
    seeds[table + 4 * n] = 0x80
    for a, v in ((0xFFC9, byte(rng)), (0xFFCA, rng.choice((0, 0x20, 0x40, 0x60))),
                 (0xFFCB, rng.choice((0, 0x10, 0x20, 0x27))), (0xFFCD, rng.randrange(256)),
                 (0xFFCE, rng.choice((0, 0, 0xFF))), (0xFFCF, rng.randrange(256)),
                 (0xFFD0, rng.choice((0, 0, 0xFF))), (0xFFD1, rng.randrange(256)),
                 (0xFFD2, rng.choice((0, 0, 0xFF))), (0xFFD3, rng.choice((0, 1, 2, 3)))):
        seeds[a] = v
    return regs, seeds


spec('oam_build', 0x0EE3, gen_oam, n=300, budget=200000)

def gen_interp(rng):
    regs, seeds = gen_sound(rng)
    base = 0xC400
    seeds[0xFFE6], seeds[0xFFE7] = base & 255, base >> 8
    seeds[0xFFE4] = rng.randrange(0x40)
    seeds[0xFFFD] = 0
    for a in (0xFFE5, 0xFFE9, 0xFFED, 0xFFEC, 0xFFEE, 0xFFEF, 0xFFF8, 0xFFFE, 0xFFF9,
              0xFFFA, 0xFFFB, 0xDE20, 0xFF26):
        seeds[a] = byte(rng)
    seeds[0xFFEE] = rng.choice((0, 1, 2, 3, 0x81))
    seeds[0xFFEF] = rng.choice((0, 1, 2, 3, 0x81))
    seeds[0xFFF8] = rng.randrange(0x40)
    seeds[0xFFFE] = 0
    seeds[0xDE1E] = rng.choice((0, 1, 2, 3))
    commands = [0xA0, 0xA1, 0xA2, 0xA3, 0xA5, 0xA6, 0xA7, 0xA8, 0xAE, 0xAF, 0xAA, 0xFD, 0xFF]
    for i in range(0x300):
        r = rng.random()
        if r < 0.30:
            v = rng.randrange(0xA0)
        elif r < 0.45:
            v = rng.randrange(0xB0, 0xD0)
        elif r < 0.55:
            v = rng.randrange(0xD0, 0xF0)
        elif r < 0.60:
            v = rng.randrange(0xF0, 0xFC)
        else:
            v = rng.choice(commands)
        seeds[base + i] = v
    seeds[base] = rng.choice(commands + [0x00, 0x15, 0x1F])
    return regs, seeds


spec('sound_interpret', 0x35EA, gen_interp, n=1500, budget=30000, terminating=True)

register_tests()

if __name__ == '__main__':
    unittest.main()
