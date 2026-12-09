#!/usr/bin/env python3
"""Build a decomp.dev-style progress page for the native port.

The port is a reimplementation, not a matching decompilation, so "progress"
is measured against the cartridge's own code:

* Functions are discovered by recursive descent from the reset and interrupt
  vectors, following calls, jumps, `rst $00` inline jump tables and the far
  call `ld hl,$BBNN; rst $10` through each bank's table at `$4001`.  Indirect
  jumps (`jp hl`, `rst $08`) are not followed, so the totals are a lower bound
  on the cartridge's real code.
* A function is "ported" when an address inside it is cited in `src/`, and
  "documented" when it is cited only in `docs/`, `tools/` or `tests/`.
  Citations are `$BB:$AAAA`, `call(0xBB, 0xAAAA)`, or a bare `$AAAA` in the
  same paragraph as a bank mention (bare `$0000`-`$3FFF` means bank 0).
* Event opcode parity comes from the status column of docs/STORY_PARITY.md.
* History replays the citation pass over every commit (cached per blob).

The page is self-contained HTML holding only addresses, sizes and counts;
no ROM bytes are embedded.
"""
from __future__ import annotations

import argparse
import bisect
import json
import re
import subprocess
import sys
from collections import defaultdict
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BANK_SIZE = 0x4000
SOURCE_DIRS = ("docs", "src", "tools", "tests")
SOURCE_SUFFIXES = (".md", ".rs", ".py")
SELF = "tools/progress_report.py"

LEN2 = {0x06, 0x0E, 0x16, 0x1E, 0x26, 0x2E, 0x36, 0x3E, 0x18, 0x20, 0x28, 0x30,
        0x38, 0xC6, 0xCE, 0xD6, 0xDE, 0xE6, 0xEE, 0xF6, 0xFE, 0xE0, 0xF0, 0xE8,
        0xF8, 0x10, 0xCB}
LEN3 = {0x01, 0x11, 0x21, 0x31, 0x08, 0xC2, 0xC3, 0xCA, 0xD2, 0xDA, 0xC4, 0xCC,
        0xCD, 0xD4, 0xDC, 0xEA, 0xFA}
# Undefined opcodes, plus $FF: in this ROM it is bank padding, never code.
INVALID = {0xD3, 0xDB, 0xDD, 0xE3, 0xE4, 0xEB, 0xEC, 0xED, 0xF4, 0xFC, 0xFD, 0xFF}
CALLS = {0xCD, 0xC4, 0xCC, 0xD4, 0xDC}
COND_JP = {0xC2, 0xCA, 0xD2, 0xDA}
JRS = {0x18, 0x20, 0x28, 0x30, 0x38}
ENDS = {0xC9, 0xD9, 0xE9, 0xCF}  # ret, reti, jp hl, rst $08 (jp [hl])
VECTORS = (0x40, 0x48, 0x50, 0x58, 0x60, 0x100)

# Bank roles taken from docs/ROM_RESEARCH.md and docs/research/*.md.
BANK_ROLES = {
    0x00: "Home: RST, far calls, shared helpers",
    0x01: "Field and gate floors",
    0x02: "Field cinemas",
    0x03: "Species data, field",
    0x04: "Event script VM",
    0x06: "Field NPCs and text window",
    0x07: "Field items and skills",
    0x09: "Menus and services",
    0x0A: "Menus, egg service, shrine",
    0x0B: "Field graphics",
    0x0C: "Event scripts",
    0x0D: "Event scripts",
    0x0E: "Event scripts",
    0x0F: "Event scripts",
    0x12: "Service menus",
    0x13: "Progression",
    0x14: "Enemies and formations",
    0x16: "Gate floors, breeding",
    0x17: "Field",
    0x50: "Battle flow",
    0x51: "Battle",
    0x52: "Special skill handlers",
    0x53: "Special skill handlers",
    0x54: "Special skill handlers",
    0x56: "UI and audio",
    0x57: "Battle action AI",
    0x58: "Battle mechanics",
    0x5F: "Battle cinemas",
}

QUALIFIED = re.compile(r"(?<![0-9A-Fa-f$])\$?([0-9A-Fa-f]{2}):\$([0-9A-Fa-f]{4})(?![0-9A-Fa-f])")
PY_PAIR = re.compile(r"\b0x([0-9A-Fa-f]{1,2}),\s*0x([0-9A-Fa-f]{4})\b")
BANK_WORD = re.compile(r"\bbank\s*`?(?:\$|0x)([0-9A-Fa-f]{2})\b", re.IGNORECASE)
BARE = re.compile(r"(?<![0-9A-Za-z$:])\$([0-9A-Fa-f]{4})(?![0-9A-Fa-f:])")
OPCODE_ROW = re.compile(r"^\| `\$[0-9A-F]{2}")


def rom_offset(bank: int, addr: int) -> int:
    return addr if addr < BANK_SIZE else bank * BANK_SIZE + addr - BANK_SIZE


def local(bank: int, addr: int) -> tuple[int, int] | None:
    if addr < BANK_SIZE:
        return (0, addr)
    if addr < 0x8000 and bank != 0:
        return (bank, addr)
    return None


def discover_code(rom: bytes) -> tuple[list[tuple[int, int]], dict[tuple[int, int], int]]:
    """Return (function starts, instruction start -> length) for reachable code."""
    banks = len(rom) // BANK_SIZE

    def far_entry(bank: int, index: int) -> tuple[int, int] | None:
        if not 1 <= bank < banks or rom[bank * BANK_SIZE] != bank:
            return None
        at = bank * BANK_SIZE + 1 + 2 * index
        word = rom[at] | rom[at + 1] << 8
        return (bank, word) if 0x4000 <= word < 0x8000 else None

    code: dict[tuple[int, int], int] = {}
    funcs: set[tuple[int, int]] = set()
    pending: list[tuple[int, int]] = []

    def add_func(target: tuple[int, int] | None) -> None:
        if target and target not in funcs:
            funcs.add(target)
            pending.append(target)

    for vector in VECTORS:
        add_func((0, vector))
    while pending:
        branches = [pending.pop()]
        h = l = None
        while branches:
            bank, addr = branches.pop()
            while (bank, addr) not in code and addr < 0x8000 and not (bank == 0 and addr >= BANK_SIZE):
                at = rom_offset(bank, addr)
                op = rom[at]
                if op in INVALID:
                    break
                size = 3 if op in LEN3 else 2 if op in LEN2 else 1
                code[(bank, addr)] = size
                imm16 = rom[at + 1] | rom[at + 2] << 8 if size == 3 else 0
                nxt = addr + size
                if op == 0x21:
                    h, l = rom[at + 2], rom[at + 1]
                elif op == 0x26:
                    h = rom[at + 1]
                elif op == 0x2E:
                    l = rom[at + 1]
                if op == 0xC3 or op in COND_JP:
                    target = local(bank, imm16)
                    if target:
                        branches.append(target)
                    if op == 0xC3:
                        break
                elif op in CALLS:
                    add_func(local(bank, imm16))
                elif op in JRS:
                    rel = rom[at + 1] - 256 if rom[at + 1] > 127 else rom[at + 1]
                    target = local(bank, nxt + rel)
                    if target:
                        branches.append(target)
                    if op == 0x18:
                        break
                elif op in ENDS:
                    break
                elif op == 0xD7 and h is not None and l is not None:
                    add_func(far_entry(h, l))
                elif op == 0xC7:
                    # rst $00: jump table of words inline after the call.
                    at_word, targets = nxt, []
                    while len(targets) < 256 and at_word < (BANK_SIZE if bank == 0 else 0x8000) - 1:
                        q = rom_offset(bank, at_word)
                        target = local(bank, rom[q] | rom[q + 1] << 8)
                        if not target or (bank != 0 and target[0] not in (0, bank)):
                            break
                        targets.append(target)
                        at_word += 2
                        if any(nxt < t[1] <= at_word for t in targets if t[0] == bank):
                            break
                    for target in targets:
                        add_func(target)
                    break
                addr = nxt
    return sorted(funcs), code


def build_functions(funcs: list[tuple[int, int]], code: dict[tuple[int, int], int]) -> dict[int, list[dict]]:
    """Attribute each instruction to the nearest preceding function start."""
    starts: dict[int, list[int]] = defaultdict(list)
    for bank, addr in funcs:
        starts[bank].append(addr)
    out: dict[int, list[dict]] = {}
    for bank, addrs in starts.items():
        addrs.sort()
        out[bank] = [{"addr": a, "bytes": 0, "end": a} for a in addrs]
    for (bank, addr), size in code.items():
        rows = out[bank]
        index = max(bisect.bisect_right(starts[bank], addr) - 1, 0)
        row = rows[index]
        row["bytes"] += size
        row["end"] = max(row["end"], addr + size)
    return out


def file_citations(path: str, text: str) -> list[tuple[int, int]]:
    """ROM (bank, addr) pairs cited in one file."""
    found: list[tuple[int, int]] = []
    context: int | None = None
    parity = path.endswith("STORY_PARITY.md")
    for line in text.splitlines():
        if not line.strip():
            context = None
            continue
        if line.lstrip().startswith("|"):
            # Table rows stand alone; the opcode table's ROM column is bank $04.
            context = 0x04 if parity and OPCODE_ROW.match(line) else None
        for match in BANK_WORD.finditer(line):
            context = int(match.group(1), 16)
        for match in QUALIFIED.finditer(line):
            bank, addr = int(match.group(1), 16), int(match.group(2), 16)
            found.append((bank, addr))
            if addr >= BANK_SIZE:
                context = bank
        for match in PY_PAIR.finditer(line):
            found.append((int(match.group(1), 16), int(match.group(2), 16)))
        for match in BARE.finditer(line):
            addr = int(match.group(1), 16)
            if addr < BANK_SIZE:
                found.append((0, addr))
            elif addr < 0x8000 and context is not None:
                found.append((context, addr))
    return found


class Locator:
    """Maps a cited ROM address to the discovered function containing it."""

    def __init__(self, functions: dict[int, list[dict]]):
        self.functions = functions
        self.starts = {bank: [f["addr"] for f in rows] for bank, rows in functions.items()}

    def find(self, bank: int, addr: int) -> tuple[int, int] | None:
        if bank != 0 and addr < BANK_SIZE:
            bank = 0
        starts = self.starts.get(bank)
        if not starts:
            return None
        index = bisect.bisect_right(starts, addr) - 1
        if index < 0 or addr >= self.functions[bank][index]["end"]:
            return None
        return (bank, index)


def is_port(path: str) -> bool:
    return path.startswith("src/")


def coverage(citations: dict[str, list[tuple[int, int]]], locator: Locator) -> tuple[dict, dict]:
    """Return ({func: 'port'|'doc'}, {func: first citing path})."""
    status: dict[tuple[int, int], str] = {}
    where: dict[tuple[int, int], str] = {}
    for path in sorted(citations, key=lambda p: (not is_port(p), p)):
        for bank, addr in citations[path]:
            key = locator.find(bank, addr)
            if key is None:
                continue
            if key not in status:
                status[key] = "port" if is_port(path) else "doc"
                where[key] = path
    return status, where


def totals(status: dict, functions: dict[int, list[dict]]) -> dict:
    out = {"port_bytes": 0, "doc_bytes": 0, "port_funcs": 0, "doc_funcs": 0}
    for (bank, index), kind in status.items():
        out[f"{kind}_bytes"] += functions[bank][index]["bytes"]
        out[f"{kind}_funcs"] += 1
    return out


def worktree_sources() -> dict[str, str]:
    files = {}
    for top in SOURCE_DIRS:
        for path in sorted((ROOT / top).rglob("*")):
            if path.suffix in SOURCE_SUFFIXES and path.is_file():
                rel = path.relative_to(ROOT).as_posix()
                if rel != SELF and "__pycache__" not in rel:
                    files[rel] = path.read_text(encoding="utf-8", errors="replace")
    return files


def opcode_parity(text: str) -> list[dict]:
    """One record per event opcode in the STORY_PARITY table."""
    ops = []
    for line in text.splitlines():
        if not OPCODE_ROW.match(line):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        status_text = cells[-1].lower()
        lead = status_text.lstrip("* ")
        if lead.startswith(("unused", "approximated", "verified")):
            status = lead.split()[0].rstrip(".:;,*")
        elif "verified" in status_text and "approximated" in status_text:
            status = "partial"
        elif "verified" in status_text:
            status = "verified"
        else:
            status = "elsewhere"
        codes: list[int] = []
        for match in re.finditer(r"`\$([0-9A-F]{2})`(?:\s*[–-]\s*`\$([0-9A-F]{2})`)?", cells[0]):
            first = int(match.group(1), 16)
            last = int(match.group(2), 16) if match.group(2) else first
            codes.extend(range(first, last + 1))
        meaning = re.sub(r"[`*]", "", cells[2])[:90]
        for code in codes:
            ops.append({"op": code, "status": status, "meaning": meaning})
    return sorted(ops, key=lambda o: o["op"])


def git(*args: str) -> str:
    return subprocess.run(["git", "-C", str(ROOT), *args], check=True,
                          capture_output=True, text=True).stdout


def history(locator: Locator, functions: dict[int, list[dict]]) -> list[dict]:
    """Replay coverage over every commit, caching per blob."""
    commits = [line.split(" ", 2) for line in git("log", "--reverse", "--format=%H %ct %s").splitlines()]
    cache: dict[str, tuple[list, int]] = {}
    batch = subprocess.Popen(["git", "-C", str(ROOT), "cat-file", "--batch"],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    def blob(oid: str) -> str:
        batch.stdin.write(f"{oid}\n".encode())
        batch.stdin.flush()
        size = int(batch.stdout.readline().split()[2])
        data = batch.stdout.read(size + 1)[:-1]
        return data.decode("utf-8", errors="replace")

    points = []
    for sha, stamp, subject in commits:
        listing = git("ls-tree", "-r", sha, "--", *SOURCE_DIRS)
        citations: dict[str, list] = {}
        rust_lines = 0
        for row in listing.splitlines():
            meta, path = row.split("\t", 1)
            oid = meta.split()[2]
            if not path.endswith(SOURCE_SUFFIXES) or path == SELF:
                continue
            key = f"{oid}:{path}"
            if key not in cache:
                text = blob(oid)
                cache[key] = (file_citations(path, text), text.count("\n"))
            found, lines = cache[key]
            citations[path] = found
            if path.startswith("src/") and path.endswith(".rs"):
                rust_lines += lines
        status, _ = coverage(citations, locator)
        point = totals(status, functions)
        point.update(sha=sha[:7], t=int(stamp), subject=subject[:80], rust_lines=rust_lines)
        points.append(point)
    batch.stdin.close()
    batch.wait()
    return points


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--rom", type=Path, default=ROOT / "Dragon_Warrior_Monsters.gbc")
    parser.add_argument("--out", type=Path, default=ROOT / "build" / "progress" / "index.html")
    parser.add_argument("--template", type=Path, default=Path(__file__).with_name("progress_report.html"))
    parser.add_argument("--json", type=Path, help="also write the raw report data here")
    parser.add_argument("--no-history", action="store_true", help="skip the per-commit replay")
    args = parser.parse_args()

    rom = args.rom.read_bytes()
    if len(rom) != 128 * BANK_SIZE or rom[0x134:0x143].rstrip(b"\0") != b"DRAGON WMONAWQE":
        print(f"{args.rom}: not the expected 2 MiB Dragon Warrior Monsters ROM", file=sys.stderr)
        return 1

    funcs, code = discover_code(rom)
    functions = build_functions(funcs, code)
    locator = Locator(functions)
    sources = worktree_sources()
    citations = {path: file_citations(path, text) for path, text in sources.items()}
    status, where = coverage(citations, locator)

    banks = []
    for bank in sorted(functions):
        rows = []
        for index, func in enumerate(functions[bank]):
            kind = status.get((bank, index), "none")
            rows.append([func["addr"], func["bytes"], kind, where.get((bank, index), "")])
        banks.append({"bank": bank, "role": BANK_ROLES.get(bank, ""), "funcs": rows})

    padding = sum(len(rom[b * BANK_SIZE:(b + 1) * BANK_SIZE])
                  - len(rom[b * BANK_SIZE:(b + 1) * BANK_SIZE].rstrip(b"\xff")) for b in range(128))
    rust_files = sorted((ROOT / "src").rglob("*.rs"))
    rust_tests = sum((ROOT / p).read_text().count("#[test]") for p in sources if p.endswith(".rs"))
    py_tests = sum(len(re.findall(r"^\s*def test_", t, re.M)) for p, t in sources.items()
                   if p.startswith("tests/") and p.endswith(".py"))
    head = git("log", "-1", "--format=%h %ct").split()
    dirty = bool(git("status", "--porcelain", "--", *SOURCE_DIRS).strip())

    report = {
        "generated": datetime.now().strftime("%Y-%m-%d %H:%M"),
        "commit": head[0],
        "dirty": dirty,
        "rom_bytes": len(rom),
        "code_bytes": sum(code.values()),
        "padding_bytes": padding,
        "func_count": len(funcs),
        "banks": banks,
        "opcodes": opcode_parity(sources.get("docs/STORY_PARITY.md", "")),
        "rust_lines": sum(p.read_text().count("\n") for p in rust_files),
        "rust_files": len(rust_files),
        "rust_tests": rust_tests,
        "py_tests": py_tests,
        "now": totals(status, functions),
        "history": [] if args.no_history else history(locator, functions),
    }
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(json.dumps(report))
    page = args.template.read_text().replace("/*REPORT*/null", json.dumps(report, separators=(",", ":")))
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(page)
    now = report["now"]
    print(f"{args.out}: {len(funcs)} functions, {report['code_bytes']} code bytes; "
          f"ported {now['port_bytes'] / report['code_bytes']:.1%}, "
          f"documented {(now['port_bytes'] + now['doc_bytes']) / report['code_bytes']:.1%}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
