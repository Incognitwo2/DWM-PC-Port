#!/usr/bin/env python3
"""Installer for the Dragon Warrior Monsters native port.

The port builds its game data from the cartridge image at compile time, so the installer asks
for your own ``Dragon_Warrior_Monsters.gbc``, checks it, builds the game on this computer and
installs it. No game data is shipped with the installer.

    python3 dwm_installer.py                 # window (needs tkinter), else the prompts below
    python3 dwm_installer.py --rom PATH [--dest DIR] [--source DIR_OR_TARBALL]
"""
from __future__ import annotations

import argparse
import hashlib
import os
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
from pathlib import Path
from typing import Callable

ROM_MD5 = "1ca6579359f21d8e27b446f865bf6b83"
ROM_NAME = "Dragon_Warrior_Monsters.gbc"
EXE = ".exe" if os.name == "nt" else ""
Log = Callable[[str], None]


class InstallError(Exception):
    pass


def resource(name: str) -> Path:
    """A file next to the installer, or inside a frozen (PyInstaller) bundle."""
    base = Path(getattr(sys, "_MEIPASS", Path(__file__).resolve().parent))
    return base / name


def default_dest() -> Path:
    if os.name == "nt":
        return Path(os.environ.get("LOCALAPPDATA", Path.home())) / "DragonWarriorMonstersPort"
    return Path.home() / ".local" / "share" / "dwm-port"


def check_rom(path: Path) -> None:
    if not path.is_file():
        raise InstallError(f"The ROM file does not exist: {path}")
    digest = hashlib.md5(path.read_bytes()).hexdigest()
    if digest != ROM_MD5:
        raise InstallError(
            "This is not the expected Dragon Warrior Monsters (GBC) image.\n"
            f"Expected MD5 {ROM_MD5}, got {digest}."
        )


def find_python() -> str:
    """The interpreter the build uses for its extractors (the frozen installer has none)."""
    if not getattr(sys, "frozen", False):
        return sys.executable
    for name in ("python3", "python", "py"):
        found = shutil.which(name)
        if found:
            return found
    raise InstallError("Python 3 is needed to extract the game data. Install it from python.org.")


def missing_tools() -> list[str]:
    missing = []
    for tool, hint in (("cargo", "Rust (https://rustup.rs)"),):
        if not shutil.which(tool):
            missing.append(f"{tool}: install {hint}")
    pkg = shutil.which("pkg-config")
    if platform.system() == "Linux" and pkg:
        for lib, package in (("sdl2", "SDL2"), ("freetype2", "FreeType"), ("libgme", "game-music-emu")):
            if subprocess.run([pkg, "--exists", lib]).returncode != 0:
                missing.append(f"{package} development files (pkg-config: {lib})")
    elif platform.system() == "Darwin" and shutil.which("brew"):
        out = subprocess.run(["brew", "list"], capture_output=True, text=True).stdout.split()
        for package in ("sdl2", "freetype", "game-music-emu"):
            if package not in out:
                missing.append(f"{package}: brew install {package}")
    return missing


def unpack_source(source: Path | None, work: Path, log: Log) -> Path:
    """The port's source in WORK: a checkout directory, a tarball, or the bundled archive."""
    target = work / "dwm-port-src"
    if target.exists():
        shutil.rmtree(target)
    if source is None:
        bundled = resource("dwm-port-source.tar.gz")
        if bundled.is_file():
            source = bundled
        elif (Path(__file__).resolve().parent.parent / "Cargo.toml").is_file():
            source = Path(__file__).resolve().parent.parent
        else:
            raise InstallError("No source archive was bundled with this installer.")
    if source.is_dir():
        log(f"Copying the source from {source}")
        shutil.copytree(
            source, target,
            ignore=shutil.ignore_patterns("target", "build", ".git", "__pycache__", "*.gbc", "work"),
        )
    else:
        log(f"Unpacking {source.name}")
        target.mkdir(parents=True)
        with tarfile.open(source) as tar:
            tar.extractall(target, filter="data")
    if not (target / "Cargo.toml").is_file():
        raise InstallError("The source archive does not contain Cargo.toml.")
    return target


def run(command: list[str], cwd: Path, log: Log, env: dict[str, str] | None = None) -> None:
    log("$ " + " ".join(command))
    proc = subprocess.Popen(
        command, cwd=cwd, env={**os.environ, **(env or {})},
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace",
    )
    assert proc.stdout is not None
    for line in proc.stdout:
        log(line.rstrip())
    if proc.wait() != 0:
        raise InstallError(f"`{command[0]}` failed (exit {proc.returncode}); see the log above.")


def install(rom: Path, dest: Path, source: Path | None, log: Log) -> Path:
    log("Checking the ROM")
    check_rom(rom)
    log("ROM accepted.")
    problems = missing_tools()
    if problems:
        raise InstallError("Missing build requirements:\n  " + "\n  ".join(problems))
    dest.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="dwm-build-") as tmp:
        src = unpack_source(source, Path(tmp), log)
        shutil.copyfile(rom, src / ROM_NAME)
        log("Building the game (this takes several minutes)...")
        run(
            ["cargo", "build", "--release", "--bin", "dwm-port"], src, log,
            {"DWM_PYTHON": find_python(), "PYTHONDONTWRITEBYTECODE": "1"},
        )
        built = src / "target" / "release" / f"dwm-port{EXE}"
        if not built.is_file():
            raise InstallError("The build finished without producing dwm-port.")
        game = dest / f"dwm-port{EXE}"
        shutil.copyfile(built, game)
        game.chmod(0o755)
    # The game looks for its ROM and keeps its save in the working directory.
    launcher = dest / ("Play.bat" if os.name == "nt" else "play.sh")
    if os.name == "nt":
        launcher.write_text(f'@echo off\r\ncd /d "%~dp0"\r\n"{game.name}"\r\n')
    else:
        launcher.write_text(f'#!/bin/sh\ncd "$(dirname "$0")"\nexec "./{game.name}" "$@"\n')
        launcher.chmod(0o755)
    log(f"Installed to {dest}")
    log(f"Start it with {launcher}")
    return launcher


def gui(args: argparse.Namespace) -> bool:
    try:
        import tkinter as tk
        from tkinter import filedialog, messagebox, scrolledtext, ttk
    except ImportError:
        return False
    root = tk.Tk()
    root.title("Dragon Warrior Monsters port installer")
    rom_var = tk.StringVar(value=args.rom or "")
    dest_var = tk.StringVar(value=str(args.dest or default_dest()))
    frame = ttk.Frame(root, padding=12)
    frame.grid(sticky="nsew")
    root.columnconfigure(0, weight=1)
    root.rowconfigure(0, weight=1)
    frame.columnconfigure(1, weight=1)
    frame.rowconfigure(3, weight=1)
    ttk.Label(frame, text=f"Your {ROM_NAME}:").grid(row=0, column=0, sticky="w")
    ttk.Entry(frame, textvariable=rom_var, width=60).grid(row=0, column=1, sticky="ew", padx=6)
    ttk.Button(
        frame, text="Browse...",
        command=lambda: rom_var.set(
            filedialog.askopenfilename(title="Choose the ROM", filetypes=[("Game Boy Color", "*.gbc"), ("All", "*")]) or rom_var.get()
        ),
    ).grid(row=0, column=2)
    ttk.Label(frame, text="Install to:").grid(row=1, column=0, sticky="w", pady=6)
    ttk.Entry(frame, textvariable=dest_var).grid(row=1, column=1, sticky="ew", padx=6)
    ttk.Button(
        frame, text="Browse...",
        command=lambda: dest_var.set(filedialog.askdirectory(title="Install folder") or dest_var.get()),
    ).grid(row=1, column=2)
    button = ttk.Button(frame, text="Install")
    button.grid(row=2, column=0, columnspan=3, pady=6)
    log_box = scrolledtext.ScrolledText(frame, height=18, state="disabled")
    log_box.grid(row=3, column=0, columnspan=3, sticky="nsew")

    def log(line: str) -> None:
        def add() -> None:
            log_box.configure(state="normal")
            log_box.insert("end", line + "\n")
            log_box.see("end")
            log_box.configure(state="disabled")
        root.after(0, add)

    def work() -> None:
        try:
            launcher = install(Path(rom_var.get()), Path(dest_var.get()), args.source, log)
            root.after(0, lambda: messagebox.showinfo("Done", f"Installed.\nStart it with:\n{launcher}"))
        except InstallError as error:
            log(f"ERROR: {error}")
            root.after(0, lambda: messagebox.showerror("Installation failed", str(error)))
        finally:
            root.after(0, lambda: button.configure(state="normal"))

    def start() -> None:
        button.configure(state="disabled")
        threading.Thread(target=work, daemon=True).start()

    button.configure(command=start)
    root.mainloop()
    return True


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--rom", help=f"path to your {ROM_NAME}")
    parser.add_argument("--dest", type=Path, help="install folder")
    parser.add_argument("--source", type=Path, help="port source: a directory or tarball (default: bundled)")
    parser.add_argument("--no-gui", action="store_true")
    args = parser.parse_args()
    if not args.no_gui and not args.rom and gui(args):
        return 0
    if not args.rom:
        args.rom = input(f"Path to your {ROM_NAME}: ").strip().strip('"')
    try:
        install(Path(args.rom), args.dest or default_dest(), args.source, print)
    except InstallError as error:
        print(f"ERROR: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
