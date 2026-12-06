#!/usr/bin/env python3
"""List the not-yet-ported functions of one ROM bank, grouped by shape, with disassembly."""
import argparse
import contextlib
import io
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HW_PREFIXES = ("[$FF", "[$FE", "ldh", "[$2100]", "[$4100]", "[$C0", "[$9", "[$8")


def progress(rom: Path, scratch: Path) -> dict:
    out = scratch / "triage_progress.json"
    subprocess.run(
        [sys.executable, str(ROOT / "tools" / "progress_report.py"), "--rom", str(rom),
         "--no-history", "--json", str(out), "--out", str(scratch / "triage_progress.html")],
        check=True, capture_output=True)
    return json.loads(out.read_text())


def disasm(rom: Path, bank: int, addr: int, length: int) -> list[str]:
    base = addr if bank == 0 else 0x4000 + (addr & 0x3FFF)
    text = subprocess.run(
        [sys.executable, str(ROOT / "tools" / "gb_disasm.py"), "--bank", hex(bank),
         "--start", hex(base), "--length", str(length), str(rom)],
        check=True, capture_output=True, text=True).stdout
    return text.splitlines()


def shape(lines: list[str], size: int) -> str:
    ops = [ln.split("  ", 2)[-1].strip() for ln in lines if ln.count("  ") >= 2]
    joined = " | ".join(ops)
    if size <= 5 and "rst $10" in joined and joined.startswith("ld hl,"):
        return "far-call trampoline"
    if size <= 3:
        return "tiny"
    if "call" not in joined and "rst" not in joined:
        return "leaf (no calls)"
    if any(h in joined for h in ("[$FF", "ldh", "[$2100]")) and size < 40:
        return "hardware/helper"
    return "calls others"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bank", help="bank number, e.g. 0 or 0x57")
    parser.add_argument("--rom", type=Path, default=ROOT / "Dragon_Warrior_Monsters.gbc")
    parser.add_argument("--scratch", type=Path, default=Path("/tmp"))
    parser.add_argument("--status", default="none", help="none, doc or all")
    parser.add_argument("--max", type=int, default=30, help="functions to show")
    parser.add_argument("--smallest-first", action="store_true")
    parser.add_argument("--summary", action="store_true", help="counts per shape only")
    args = parser.parse_args()
    bank = int(args.bank, 0)

    data = progress(args.rom, args.scratch)
    entry = next(b for b in data["banks"] if b["bank"] == bank)
    funcs = [f for f in entry["funcs"] if args.status == "all" or f[2] == args.status or
             (args.status == "none" and f[2] == "doc")]
    shown = []
    for addr, size, status, where in funcs:
        lines = disasm(args.rom, bank, addr, size)
        shown.append((addr, size, status, shape(lines, size), lines))
    done = sum(1 for f in entry["funcs"] if f[2] == "port")
    print(f"bank ${bank:02X}: {done}/{len(entry['funcs'])} ported, {len(shown)} left")
    counts: dict[str, list[int]] = {}
    for addr, size, status, kind, _ in shown:
        counts.setdefault(kind, []).append(size)
    for kind, sizes in sorted(counts.items(), key=lambda kv: -sum(kv[1])):
        print(f"  {kind:22} {len(sizes):4} funcs {sum(sizes):6} bytes")
    if args.summary:
        return 0
    shown.sort(key=lambda r: (r[1] if args.smallest_first else r[0]))
    for addr, size, status, kind, lines in shown[: args.max]:
        print(f"\n## ${bank:02X}:${addr & 0xFFFF:04X} {size} bytes [{status}] {kind}")
        print("\n".join(lines))
    return 0


if __name__ == "__main__":
    with contextlib.redirect_stderr(io.StringIO()) as _err:
        code = main()
    sys.exit(code)
