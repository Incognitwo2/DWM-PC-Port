#!/usr/bin/env python3
"""Translate switchable-bank SM83 routines into native `Home` model Rust.

Each ROM routine becomes one Rust function over `home_cpu::Home`: every basic
block is a state of a `loop { match pc { .. } }`, every instruction maps to the
`Home` helper with the same effect on registers, memory and the zero / carry
flags, and every `call` into the home bank goes to the native port of that
routine (or is recorded as an outside call when none exists). The translation
is mechanical; the oracle in `tests/test_rom_bank09.py` runs the ROM bytes and
the Rust port on the same seeded state and compares them.

Besides the Rust module it writes the spec data the oracle needs (stubbed
call targets, statically referenced RAM, jump-table index ranges).

Regenerate bank $09 (then `rustfmt --edition 2024 src/bank09_routines.rs`):
    python3 tools/sm83_to_rust.py --bank 9 --rust src/bank09_routines.rs \\
        --spec tests/bank09_units.json --functions tools/bank09_functions.json
`tools/bank09_functions.json` lists the bank's routine entries (from
`bank_triage.py` before they were ported).
"""
import argparse
import importlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tests"))

from gb_disasm import instruction  # noqa: E402

R8 = {"a": "h.a", "b": "h.b", "c": "h.c", "d": "h.d", "e": "h.e", "h": "h.h", "l": "h.l"}
COND = {"nz": "!h.zero", "z": "h.zero", "nc": "!h.carry", "c": "h.carry"}
ALU = {"add": "add", "adc": "adc", "sub": "sub", "sbc": "sbc", "and": "and", "xor": "xor",
       "or": "or", "cp": "cp"}
PAIR_GET = {"bc": "h.bc()", "de": "h.de()", "hl": "h.hl()"}
PAIR_SET = {"bc": "h.set_bc", "de": "h.set_de", "hl": "h.set_hl"}


NO_NATIVE = {0x1577, 0x1589, 0x1627}
# `jp hl` addresses whose targets come from a table elsewhere (--jphl-table)
JPHL: dict[int, list[int]] = {}
# home routines recorded as outside calls even though a native port exists (--force-out): a
# callee native that logs them makes the oracle stub them on the ROM side for the whole run
HOME_OUT: set[int] = set()


def inbank(target: int) -> bool:
    return 0x4000 <= target < 0x8000


class Unsupported(Exception):
    pass


def imm(text: str) -> int:
    return int(text.lstrip("$"), 16)


def get8(r: str) -> str:
    return "h.rd(h.hl())" if r == "[hl]" else R8[r]


def set8(r: str, expr: str) -> str:
    return f"h.wr(h.hl(), {expr});" if r == "[hl]" else f"{R8[r]} = {expr};"


class Translator:
    def __init__(self, rom: bytes, bank: int, entries: set[int], home_native: dict[int, str],
                 table_len: dict[int, int], unwinders: frozenset[int] = frozenset()):
        self.unwinders = unwinders
        self.depth: dict[int, int] = {}
        self.pops_caller = False
        self.jphl: dict[int, list[int]] = {}
        self.indirect: dict[int, list[int]] = {}
        self.bank = bank
        self.data = bytes(0x4000) + rom[bank * 0x4000:(bank + 1) * 0x4000]
        self.entries = entries
        self.home_native = home_native
        self.table_len = table_len
        self.tails: set[int] = set()
        self.writes: set[int] = set()

    def decode(self, addr: int) -> tuple[int, str]:
        try:
            return instruction(self.data, addr)
        except (ValueError, IndexError):
            raise Unsupported(f"undecodable instruction at {addr:04X}")

    def rst00_table(self, start: int, extra: dict[int, int]) -> list[int]:
        """Targets of the inline word table after a `rst $00` at `start`."""
        if start in self.table_len:
            count = self.table_len[start]
        else:
            count, low = 0, 0x10000
            while start + 2 * count < low and count < 64:
                word = self.data[start + 2 * count] | self.data[start + 2 * count + 1] << 8
                if not 0x4000 <= word < 0x8000:
                    break
                low = min(low, word)
                count += 1
        return [self.data[start + 2 * i] | self.data[start + 2 * i + 1] << 8 for i in range(count)]

    def explore(self, entry: int):
        """Instructions reachable from `entry` without crossing into another unit."""
        instrs: dict[int, tuple[int, str]] = {}
        labels = {entry}
        tables: dict[int, list[int]] = {}
        calls: set[int] = set()
        work = [entry]
        while work:
            a = work.pop()
            while a not in instrs:
                nxt, text = self.decode(a)
                instrs[a] = (nxt, text)
                op = text.split()[0]
                m = re.match(r"(jr|jp) (?:(nz|z|nc|c),)?\$([0-9A-F]{4})$", text)
                if m:
                    target = int(m.group(3), 16)
                    cond = m.group(2)
                    if not inbank(target):
                        if not cond:
                            break
                    elif cond:
                        labels.add(target)
                        work.append(target)
                    elif target in self.entries and target != entry:
                        break
                    else:
                        labels.add(target)
                        work.append(target)
                        break
                    a = nxt
                    continue
                if op in ("ret", "reti") and text in ("ret", "reti"):
                    break
                if text == "jp hl":
                    table = JPHL.get(a) or self.rst00_table(nxt, {})
                    if not table:
                        raise Unsupported(f"jp hl without a table at {a:04X}")
                    self.jphl[a] = table
                    calls.update(table)
                    break
                m = re.match(r"call (?:(nz|z|nc|c),)?\$([0-9A-F]{4})$", text)
                if m and int(m.group(2), 16) == 8:
                    # `call $0008`: HL points at a word table slot; call the routine it names
                    prior = [x for x in sorted(instrs) if x < a][-8:]
                    base = next((int(mm.group(1), 16) for x in reversed(prior)
                                 if (mm := re.match(r"ld hl,\$([0-9A-F]{4})$", instrs[x][1]))), None)
                    if base is None or not inbank(base):
                        raise Unsupported(f"call $0008 without a table at {a:04X}")
                    table = self.rst00_table(base, {})
                    if not table:
                        raise Unsupported(f"empty call $0008 table at {a:04X}")
                    self.indirect[a] = table
                    calls.update(table)
                elif m:
                    calls.add(int(m.group(2), 16))
                if text == "rst $00":
                    table = self.rst00_table(nxt, {})
                    if not table:
                        raise Unsupported(f"empty rst $00 table at {nxt:04X}")
                    tables[a] = table
                    for t in table:
                        if t in self.entries and t != entry:
                            continue
                        labels.add(t)
                        work.append(t)
                    break
                if text == "rst $08":
                    raise Unsupported(f"rst $08 at {a:04X}")
                a = nxt
        return instrs, labels, tables, calls

    def check_stack(self, entry: int, instrs, labels) -> None:
        """Reject routines that pop more than they push (inline-argument callers)."""
        best: dict[int, int] = {}
        work = [(entry, 0)]
        while work:
            a, depth = work.pop()
            while a in instrs:
                if best.get(a, 1 << 30) <= depth:
                    break
                best[a] = depth
                nxt, text = instrs[a]
                if text.startswith("push"):
                    depth += 1
                elif text.startswith("pop"):
                    depth -= 1
                    if depth < 0:
                        if text != "pop af" or depth < -1:
                            raise Unsupported(f"pop of the caller's stack at {a:04X}")
                        self.pops_caller = True
                m = re.match(r"(jr|jp) (?:(nz|z|nc|c),)?\$([0-9A-F]{4})$", text)
                if m:
                    t = int(m.group(3), 16)
                    if t in instrs:
                        work.append((t, depth))
                    if not m.group(2):
                        break
                elif text in ("ret", "reti", "rst $00", "jp hl"):
                    break
                a = nxt
        self.depth = {k: v for k, v in best.items()}

    # ---- code generation -------------------------------------------------

    def translate(self, entry: int, doc: str):
        instrs, labels, tables, calls = self.explore(entry)
        self.check_stack(entry, instrs, labels)
        self.keeps_ret = entry in self.unwinders or self.pops_caller
        addrs = sorted(instrs)
        outside: set[int] = set()
        reads: set[int] = set()
        self.rst_ptr = []
        rst_index: list[tuple[int, int]] = []
        uses_stack = any(t.startswith(("push", "pop")) and not (t == "pop af" and self.depth.get(x, 1) == 0)
                         for x, (_, t) in instrs.items())
        lines: list[str] = []
        starts = sorted(labels | {entry})
        # block boundaries: labels, and instruction after any branch
        boundaries = set(starts)
        for a in addrs:
            nxt, text = instrs[a]
            if re.match(r"(jr|jp|ret|reti|rst \$00)", text) or text.startswith("ret"):
                boundaries.add(nxt)
        order = [a for a in addrs if a in boundaries or a == entry]
        body: list[str] = []
        prev_end = None
        for idx, start in enumerate(order):
            if start not in instrs:
                continue
            block: list[str] = []
            a = start
            terminated = False
            while a in instrs:
                if a != start and a in boundaries:
                    break
                nxt, text = instrs[a]
                out, term = self.emit(a, nxt, text, instrs, tables, outside, reads, rst_index, entry)
                block += out
                a = nxt
                if term:
                    terminated = True
                    break
            # `ld r,a` then `ld a,r` leaves both registers as they are
            slim: list[str] = []
            for ln in block:
                if slim and re.fullmatch(r"h\.[bcdehl] = h\.a;", slim[-1]) \
                        and ln == f"h.a = {slim[-1].split(' = ')[0]};":
                    continue
                slim.append(ln)
            block = slim
            if not terminated:
                if a in instrs:
                    block.append(f"pc = 0x{a:04X};")
                else:
                    raise Unsupported(f"block at {start:04X} falls off the unit at {a:04X}")
            body.append((start, block))
        name = f"b{self.bank:02x}_{entry:04x}"
        out = []
        tail_arms = sorted({t for tb in tables.values() for t in tb
                            if t in self.entries and t != entry and t not in instrs})
        out.append(doc)
        out.append(f"pub fn {name}(h: &mut Home) {{")
        if self.keeps_ret:
            out.append("    let my_ret = h.ret_addr;")
        if uses_stack:
            out.append("    let mut st: Vec<u16> = Vec::new();")
        straight = len(body) == 1 and not any(
            ln.startswith("pc =") or ln == "continue;" or "pc = " in ln for ln in body[0][1])
        if straight:
            lines_ = list(body[0][1])
            if lines_ and lines_[-1] == "return;":
                lines_.pop()
            for ln in lines_:
                out.append("    " + ln)
            if not lines_:
                out[-1] = out[-1].replace("(h: &mut Home)", "(_h: &mut Home)")
            out.append("}")
        else:
            out.append(f"    let mut pc: u16 = 0x{entry:04X};")
            out.append("    loop {")
            out.append("        match pc {")
            for start, block in body:
                out.append(f"            0x{start:04X} => {{")
                for ln in block:
                    out.append("                " + ln)
                out.append("            }")
            for t in tail_arms:
                out.append(f"            0x{t:04X} => {{")
                if self.keeps_ret and t in self.unwinders:
                    out.append("                h.ret_addr = my_ret;")
                out.append(f"                b{self.bank:02x}_{t:04x}(h);")
                out.append("                return;")
                out.append("            }")
            out.append("            _ => return,")
            out.append("        }")
            out.append("    }")
            out.append("}")
        text = "\n".join(out)
        tail_targets = set(self.tails) | set(tail_arms) | {t for tb in self.jphl.values() for t in tb}
        calls = calls | self.tails | set(tail_arms)
        return text, dict(tail_targets=tail_targets, pops=self.pops_caller, writes=self.writes, tables=tables, calls=calls, outside=outside, reads=reads, rst_index=rst_index, rst_ptr=self.rst_ptr,
                          covered=set(instrs), blocks=[s for s, _ in body])

    def native_call(self, target: int, outside: set[int]) -> str:
        if inbank(target):
            return f"b{self.bank:02x}_{target:04x}(h);"
        if target in self.home_native and target not in HOME_OUT:
            return f'dispatch("{self.home_native[target]}", h);'
        outside.add(target)
        return f"h.call_out(0x{target:04X});"

    def emit(self, a, nxt, text, instrs, tables, outside, reads, rst_index, entry):
        """Rust lines for one instruction and whether the block ends here."""
        t = text
        if t == "nop" or t in ("di", "ei"):
            return [], False
        m = re.match(r"(jr|jp) (?:(nz|z|nc|c),)?\$([0-9A-F]{4})$", t)
        if m:
            target = int(m.group(3), 16)
            cond = m.group(2)
            if not inbank(target):
                call = self.native_call(target, outside)
                if cond:
                    return [f"if {COND[cond]} {{", f"    {call}", "    return;", "}"], False
                return [call, "return;"], True
            if not cond and target in self.entries and target != entry:
                self.tails.add(target)
                pre = ["h.ret_addr = my_ret;"] if target in self.unwinders else []
                return pre + [f"b{self.bank:02x}_{target:04x}(h);", "return;"], True
            if cond:
                return [f"if {COND[cond]} {{", f"    pc = 0x{target:04X};", "    continue;", "}"], False
            return [f"pc = 0x{target:04X};", "continue;"], True
        if t == "jp hl":
            table = sorted(set(self.jphl[a]))
            self.tails.update(table)
            pre = "h.ret_addr = my_ret;" if self.keeps_ret else ""
            arms = []
            for tg in table:
                arms.append(f"0x{tg:04X} => {{")
                if tg in self.unwinders and pre:
                    arms.append("    " + pre)
                arms.append(f"    b{self.bank:02x}_{tg:04x}(h);")
                arms.append("}")
            return ["match h.hl() {"] + arms + ["_ => h.call_out(h.hl()),", "}", "return;"], True
        unwind = ["h.unwind = true;"] if self.depth.get(a, 0) < 0 else []
        if t in ("ret", "reti"):
            return unwind + ["return;"], True
        m = re.match(r"ret (nz|z|nc|c)$", t)
        if m:
            return [f"if {COND[m.group(1)]} {{"] + ["    " + u for u in unwind] + ["    return;", "}"], False
        m = re.match(r"call (?:(nz|z|nc|c),)?\$([0-9A-F]{4})$", t)
        if m:
            target = int(m.group(2), 16)
            if target == 8:
                arms = ["h.a = h.rd(h.hl());", "h.set_hl(h.hl().wrapping_add(1));", "h.h = h.rd(h.hl());",
                        "h.l = h.a;", "match h.hl() {"]
                for tg in sorted(set(self.indirect[a])):
                    arms.append(f"0x{tg:04X} => b{self.bank:02x}_{tg:04x}(h),")
                arms += ["_ => h.call_out(h.hl()),", "}"]
                if m.group(1):
                    return [f"if {COND[m.group(1)]} {{"] + ["    " + x for x in arms] + ["}"], False
                return arms, False
            call = self.native_call(target, outside)
            if inbank(target) and target in self.unwinders:
                guard = [f"h.ret_addr = 0x{nxt:04X};", call, "if h.unwind {", "    h.unwind = false;", "    return;", "}"]
            else:
                guard = [call]
            if m.group(1):
                return [f"if {COND[m.group(1)]} {{"] + ["    " + g for g in guard] + ["}"], False
            return guard, False
        m = re.match(r"rst \$([0-9A-F]{2})$", t)
        if m:
            vec = int(m.group(1), 16)
            if vec == 0:
                table = tables[a]
                lines = [
                    f"h.set_hl(0x{nxt:04X});",
                    "h.add(h.a);",
                    "h.add(h.l);",
                    "h.l = h.a;",
                    "h.a = 0;",
                    "h.adc(h.h);",
                    "h.h = h.a;",
                    "h.a = h.rd(h.hl());",
                    "h.set_hl(h.hl().wrapping_add(1));",
                    "h.h = h.rd(h.hl());",
                    "h.l = h.a;",
                    "pc = h.hl();",
                    "continue;",
                ]
                # index range for the oracle: A is usually loaded from RAM just before
                prev = [x for x in sorted(instrs) if x < a][-1:] if instrs else []
                if prev:
                    pm = re.match(r"ld a,\[\$([0-9A-F]{4})\]$", instrs[prev[0]][1])
                    if pm:
                        rst_index.append((int(pm.group(1), 16), len(table)))
                # `ldh a,[lo]; add a,K; ld l,a; ldh a,[hi]; adc a,0; ld h,a; ld a,[hl]`: an
                # index byte K bytes into the struct the HRAM pointer names
                seq = [instrs[x][1] for x in sorted(instrs) if x < a][-7:]
                pm = (re.match(r"ldh a,\[\$([0-9A-F]{2})\]$", seq[0]) if len(seq) == 7 else None)
                if pm and re.match(r"add a, ?\$([0-9A-F]{2})$", seq[1]) and seq[2] == "ld l,a" \
                        and re.match(r"ldh a,\[\$([0-9A-F]{2})\]$", seq[3]) \
                        and re.match(r"adc a, ?\$00$", seq[4]) and seq[5] == "ld h,a" and seq[6] == "ld a,[hl]":
                    hi = re.match(r"ldh a,\[\$([0-9A-F]{2})\]$", seq[3]).group(1)
                    off = re.match(r"add a, ?\$([0-9A-F]{2})$", seq[1]).group(1)
                    self.rst_ptr.append((0xFF00 + int(pm.group(1), 16), 0xFF00 + int(hi, 16), int(off, 16), len(table)))
                return lines, True
            if vec == 0x38:
                return ["h.e = 1;", "h.a = h.rd(h.de());", "h.a = h.inc8(h.a);",
                        "h.wr(h.de(), h.a);"], False
            outside.add(vec)
            return [f"h.call_out(0x{vec:04X});"], False
        # --- loads ---
        m = re.match(r"ld ([abcdehl]|\[hl\]),([abcdehl]|\[hl\])$", t)
        if m:
            d, s = m.groups()
            return [set8(d, get8(s))], False
        m = re.match(r"ld ([abcdehl]|\[hl\]),\$([0-9A-F]{2})$", t)
        if m:
            return [set8(m.group(1), f"0x{imm(m.group(2)):02X}")], False
        m = re.match(r"ld (bc|de|hl),\$([0-9A-F]{4})$", t)
        if m:
            return [f"{PAIR_SET[m.group(1)]}(0x{imm(m.group(2)):04X});"], False
        m = re.match(r"ld a,\[(bc|de)\]$", t)
        if m:
            return [f"h.a = h.rd({PAIR_GET[m.group(1)]});"], False
        m = re.match(r"ld \[(bc|de)\],a$", t)
        if m:
            return [f"h.wr({PAIR_GET[m.group(1)]}, h.a);"], False
        if t == "ld a,[hl+]":
            return ["h.a = h.rd(h.hl());", "h.set_hl(h.hl().wrapping_add(1));"], False
        if t == "ld a,[hl-]":
            return ["h.a = h.rd(h.hl());", "h.set_hl(h.hl().wrapping_sub(1));"], False
        if t == "ld [hl+],a":
            return ["h.wr(h.hl(), h.a);", "h.set_hl(h.hl().wrapping_add(1));"], False
        if t == "ld [hl-],a":
            return ["h.wr(h.hl(), h.a);", "h.set_hl(h.hl().wrapping_sub(1));"], False
        m = re.match(r"ld a,\[\$([0-9A-F]{4})\]$", t)
        if m:
            reads.add(imm(m.group(1)))
            return [f"h.a = h.rd(0x{imm(m.group(1)):04X});"], False
        m = re.match(r"ld \[\$([0-9A-F]{4})\],a$", t)
        if m:
            self.writes.add(imm(m.group(1)))
            return [f"h.wr(0x{imm(m.group(1)):04X}, h.a);"], False
        m = re.match(r"ldh a,\[\$([0-9A-F]{2})\]$", t)
        if m:
            reads.add(0xFF00 + imm(m.group(1)))
            return [f"h.a = h.rd(0xFF{imm(m.group(1)):02X});"], False
        m = re.match(r"ldh \[\$([0-9A-F]{2})\],a$", t)
        if m:
            self.writes.add(0xFF00 + imm(m.group(1)))
            return [f"h.wr(0xFF{imm(m.group(1)):02X}, h.a);"], False
        if t == "ld [$FF00+c],a":
            return ["h.wr(0xFF00 + u16::from(h.c), h.a);"], False
        if t == "ld a,[$FF00+c]":
            return ["h.a = h.rd(0xFF00 + u16::from(h.c));"], False
        # --- 16-bit ---
        m = re.match(r"(inc|dec) (bc|de|hl)$", t)
        if m:
            op = "wrapping_add" if m.group(1) == "inc" else "wrapping_sub"
            return [f"{PAIR_SET[m.group(2)]}({PAIR_GET[m.group(2)]}.{op}(1));"], False
        m = re.match(r"add hl,(bc|de|hl)$", t)
        if m:
            return [f"let v = {PAIR_GET[m.group(1)]};", "h.add_hl(v);"], False
        m = re.match(r"push (bc|de|hl|af)$", t)
        if m:
            r = m.group(1)
            if r == "af":
                return ["st.push(u16::from(h.a) << 8 | u16::from(h.zero) << 7 | u16::from(h.carry) << 4);"], False
            return [f"st.push({PAIR_GET[r]});"], False
        if t == "pop af" and self.depth.get(a, 1) == 0:
            # the caller's return address is discarded into AF: A and the flags take its bytes
            return ["h.a = (my_ret >> 8) as u8;", "h.zero = my_ret & 0x80 != 0;",
                    "h.carry = my_ret & 0x10 != 0;"], False
        m = re.match(r"pop (bc|de|hl|af)$", t)
        if m:
            r = m.group(1)
            if r == "af":
                return ["let v = st.pop().unwrap_or(0);", "h.a = (v >> 8) as u8;",
                        "h.zero = v & 0x80 != 0;", "h.carry = v & 0x10 != 0;"], False
            return ["let v = st.pop().unwrap_or(0);", f"{PAIR_SET[r]}(v);"], False
        # --- 8-bit arithmetic ---
        m = re.match(r"(inc|dec) ([abcdehl]|\[hl\])$", t)
        if m:
            fn = "inc8" if m.group(1) == "inc" else "dec8"
            return [f"let v = {get8(m.group(2))};", f"let v = h.{fn}(v);", set8(m.group(2), "v")], False
        m = re.match(r"(add a,|adc a,|sub|sbc a,|and|xor|or|cp) (?:([abcdehl]|\[hl\])|\$([0-9A-F]{2}))$", t)
        if m:
            op = m.group(1).split()[0].rstrip(",")
            src = get8(m.group(2)) if m.group(2) else f"0x{imm(m.group(3)):02X}"
            if m.group(2) == "[hl]":
                return [f"let v = {src};", f"h.{ALU[op]}(v);"], False
            if m.group(2) and m.group(2) == "a":
                return [f"let v = h.a;", f"h.{ALU[op]}(v);"], False
            return [f"h.{ALU[op]}({src});"], False
        if t == "cpl":
            return ["h.a = !h.a;"], False
        if t == "scf":
            return ["h.carry = true;"], False
        if t == "ccf":
            return ["h.carry = !h.carry;"], False
        if t == "rlca":
            return ["h.rlca();"], False
        if t == "rrca":
            return ["h.rrca();"], False
        if t == "rla":
            return ["h.rla_a();"], False
        if t == "rra":
            return ["h.rra();"], False
        m = re.match(r"(rlc|rrc|rl|rr|sla|sra|swap|srl) ([abcdehl]|\[hl\])$", t)
        if m:
            fn = {"rlc": "rlc", "rrc": "rrc", "rl": "rl", "rr": "rr", "sla": "sla", "sra": "sra",
                  "swap": "swap", "srl": "srl"}[m.group(1)]
            return [f"let v = {get8(m.group(2))};", f"let v = h.{fn}(v);", set8(m.group(2), "v")], False
        m = re.match(r"bit ([0-7]),([abcdehl]|\[hl\])$", t)
        if m:
            return [f"let v = {get8(m.group(2))};", f"h.bit(v, {m.group(1)});"], False
        m = re.match(r"(res|set) ([0-7]),([abcdehl]|\[hl\])$", t)
        if m:
            mask = f"1 << {m.group(2)}"
            op = "& !(1 << %s)" % m.group(2) if m.group(1) == "res" else "| (1 << %s)" % m.group(2)
            return [f"let v = {get8(m.group(3))} {op};", set8(m.group(3), "v")], False
        raise Unsupported(f"{t} at {a:04X}")


KNOWN = {
    0x4005: "the service-menu dispatcher: `$C8EF` selects one of 16 services (bazaar, vault, arena registration, gate list, naming, ...)",
    0x45F3: "bazaar service 0 (the GreatTree shop), `src/shop.rs`",
    0x4BC8: "the sell transaction: pays `price - floor(price / 4)`",
    0x4EF9: "the Vault service (`src/story.rs`)",
    0x5B64: "arena registration (service 4, `src/arena.rs`), states in `$C905`",
    0x5ECA: "the Travelers' Gates list (service 13)",
    0x5F24: "one page of the Travelers' Gates list",
    0x604D: "the gates whose list flag is set",
    0x6120: "the naming screen (service 15, `src/naming.rs`), states in `$C905`",
}


def describe(bank: int, entry: int, info: dict) -> str:
    parts = []
    if entry in KNOWN:
        parts.append(KNOWN[entry])
    facts = []
    if info["reads"]:
        facts.append("reads " + ", ".join(f"`${a:04X}`" for a in sorted(info["reads"])[:8])
                     + (" ..." if len(info["reads"]) > 8 else ""))
    if info["writes"]:
        facts.append("writes " + ", ".join(f"`${a:04X}`" for a in sorted(info["writes"])[:8])
                     + (" ..." if len(info["writes"]) > 8 else ""))
    if info["tables"]:
        facts.append("dispatches through `rst $00` jump tables of "
                     + ", ".join(str(len(t)) for t in info["tables"].values()) + " entries")
    homes = sorted(c for c in info["calls"] if c < 0x4000)
    ram = sorted(c for c in info["calls"] if c >= 0x8000)
    if ram:
        facts.append("calls RAM/HRAM " + ", ".join(f"`${c:04X}`" for c in ram))
    if homes:
        facts.append("calls home routines " + ", ".join(f"`$00:${c:04X}`" for c in homes))
    banks = sorted(c for c in info["calls"] if inbank(c))
    if banks:
        facts.append("calls " + ", ".join(f"`${bank:02X}:${c:04X}`" for c in banks[:8])
                     + (" ..." if len(banks) > 8 else ""))
    if info["outside"] - {0x10}:
        facts.append("hands off to " + ", ".join(f"`${c:04X}`" for c in sorted(info["outside"] - {0x10})))
    if 0x10 in info["outside"]:
        facts.append("far-calls through `rst $10`")
    if facts:
        parts.append("; ".join(facts))
    return "; ".join(parts)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bank", type=lambda s: int(s, 0), required=True)
    parser.add_argument("--rom", type=Path, default=ROOT / "Dragon_Warrior_Monsters.gbc")
    parser.add_argument("--rust", type=Path, required=True)
    parser.add_argument("--spec", type=Path, required=True)
    parser.add_argument("--functions", type=Path, required=True,
                        help="JSON list of {addr, size, doc, ported} for the bank")
    parser.add_argument("--outside", type=lambda v: int(v, 0), action="append", default=[],
                        help="home-bank routine to record as an outside call instead of running natively")
    parser.add_argument("--jphl-table", type=Path,
                        help="JSON {jp_hl_address: [target, ..]} for dispatchers fed from a table elsewhere")
    parser.add_argument("--force-out", type=lambda v: int(v, 0), action="append", default=[],
                        help="home routine to record as an outside call even where a native port exists "
                             "(for units whose callees make the oracle stub it)")
    parser.add_argument("--table-len", type=Path, help="JSON {addr_of_table: count}")
    args = parser.parse_args()
    rom = args.rom.read_bytes()
    if args.jphl_table:
        JPHL.update({int(k, 16): v for k, v in json.loads(args.jphl_table.read_text()).items()})
    funcs = json.loads(args.functions.read_text())
    table_len = {int(k, 16): v for k, v in json.loads(args.table_len.read_text()).items()} \
        if args.table_len else {}

    home = importlib.import_module("test_rom_home_routines")
    home_native = {}
    for name, sp in home.SPECS.items():
        # the LZ loaders read their source through a bank switch the oracle does not model
        if sp["entry"] in NO_NATIVE or sp["entry"] in args.outside:
            continue
        if not sp["ignore"] and not sp["halt"] and not sp["frame"] and sp["bank"] == 1:
            home_native.setdefault(sp["entry"], sp["native"])
    HOME_OUT.update(args.force_out)

    entries = {f["addr"] for f in funcs}
    docs = {f["addr"]: f.get("doc", "") for f in funcs}
    done: dict[int, tuple[str, dict]] = {}
    failed: dict[int, str] = {}
    queue = sorted(f["addr"] for f in funcs if not f.get("ported"))
    while queue:
        entry = queue.pop(0)
        if entry in done or entry in failed:
            continue
        tr = Translator(rom, args.bank, entries, home_native, table_len)
        try:
            text, info = tr.translate(entry, "")
        except Unsupported as exc:
            failed[entry] = str(exc)
            continue
        done[entry] = (text, info)
        for target in sorted(info["calls"]):
            if inbank(target) and target not in done and target not in failed:
                entries.add(target)
                queue.append(target)
    # a unit calls another unit natively, so units that failed poison their callers
    changed = True
    while changed:
        changed = False
        for entry in list(done):
            if any(c in failed for c in done[entry][1]["calls"] if inbank(c)):
                failed[entry] = f"calls an unsupported unit"
                del done[entry]
                changed = True
    # re-translate now that the entry set is final (tail-jump targets)
    final = {}
    for entry in sorted(done):
        tr = Translator(rom, args.bank, entries, home_native, table_len)
        final[entry] = tr.translate(entry, "")
    # units that discard their caller's return address make the caller return too
    unwinders = {e for e, (_, i) in final.items() if i["pops"]}
    grew = True
    while grew:
        grew = False
        for e, (_, i) in final.items():
            if e not in unwinders and i["tail_targets"] & unwinders:
                unwinders.add(e)
                grew = True
    if unwinders:
        for entry in sorted(final):
            tr = Translator(rom, args.bank, entries, home_native, table_len, frozenset(unwinders))
            final[entry] = tr.translate(entry, "")
    names = {e: f"b{args.bank:02x}_{e:04x}" for e in final}
    rust = [
        "//! Bank `$%02X` routines translated onto the `Home` register model by `tools/sm83_to_rust.py`." % args.bank,
        "//!",
        "//! Every function is a mechanical translation of one ROM routine: its basic blocks are",
        "//! the states of the `match pc` loop and each instruction is the `Home` helper with the",
        "//! same effect on registers, memory and the zero / carry flags. Calls into the home bank",
        "//! go to the native ports in `home_routines`, or are logged as outside calls when none",
        "//! exists. `tests/test_rom_bank%02x.py` runs each routine against the ROM bytes." % args.bank,
        "",
        "#![allow(clippy::self_assignment, clippy::almost_swapped, clippy::vec_init_then_push, dead_code)]",
        "",
        "use crate::home_cpu::Home;",
        "use crate::home_routines::dispatch as home_dispatch;",
        "",
        "fn dispatch_home(name: &str, h: &mut Home) {",
        "    home_dispatch(name, h);",
        "}",
        "",
    ]
    for entry in sorted(final):
        text, info = final[entry]
        cited = sorted(a for a in entries if a in info["covered"] and a != entry)
        head = f"/// `${args.bank:02X}:${entry:04X}`"
        if cited:
            head += " (also entered at " + ", ".join(f"`${args.bank:02X}:${a:04X}`" for a in cited) + ")"
        d = docs.get(entry, "") or describe(args.bank, entry, info)
        rust.append(head + (": " + d + "." if d else "."))
        rust.append("/// Translated from the ROM bytes; checked against them by the bank oracle.")
        body = text.replace("\n", "\n")
        body = body.split("\n", 1)[1]
        rust.append(body.replace('dispatch("', 'dispatch_home("'))
        rust.append("")
    rust.append("pub fn dispatch(name: &str, h: &mut Home) -> bool {")
    rust.append("    match name {")
    for entry in sorted(final):
        rust.append(f'        "{names[entry]}" => {names[entry]}(h),')
    rust.append("        _ => return false,")
    rust.append("    }")
    rust.append("    true")
    rust.append("}")
    args.rust.write_text("\n".join(rust) + "\n")
    # spec data
    def transitive(entry, seen=None):
        seen = seen if seen is not None else set()
        if entry in seen or entry not in final:
            return seen
        seen.add(entry)
        for c in final[entry][1]["calls"]:
            if inbank(c):
                transitive(c, seen)
        return seen
    specs = []
    for entry in sorted(final):
        units = transitive(entry)
        out: set[int] = set()
        reads: set[int] = set()
        rst_index: list[tuple[int, int]] = []
        rst_ptr: list[tuple[int, int, int, int]] = []
        home_calls: set[int] = set()
        for u in units:
            info = final[u][1]
            out |= info["outside"]
            reads |= info["reads"]
            rst_index += info["rst_index"]
            rst_ptr += info["rst_ptr"]
            home_calls |= {c for c in info["calls"] if not inbank(c) and c in home_native}
        for c in home_calls:
            sp = next(s for s in home.SPECS.values() if s["entry"] == c)
            out |= set(sp["out"])
            reads |= set(getattr(sp.get("gen"), "reads", ()))
        out.add(0x0010)
        specs.append(dict(addr=entry, name=names[entry], out=sorted(out), reads=sorted(reads),
                          rst_index=sorted(set(rst_index)), rst_ptr=sorted(set(rst_ptr)),
                          blocks=final[entry][1]["blocks"],
                          home_calls=sorted(home_calls)))
    args.spec.write_text(json.dumps(dict(bank=args.bank, units=specs, failed={f"{k:04X}": v for k, v in failed.items()}), indent=1))
    print(f"translated {len(final)} units, {len(failed)} failed", file=sys.stderr)
    for k, v in sorted(failed.items()):
        print(f"  {k:04X}: {v}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
