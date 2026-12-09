# Dragon Warrior Monsters: Native Port

Native Linux/PC reimplementation of Dragon Warrior Monsters in Rust (edition 2024), using system SDL2, FreeType, and `game-music-emu` (`libgme`) with no third-party Rust crates. See [docs/CURRENT_STATUS.md](docs/CURRENT_STATUS.md) for implemented systems and known approximations.

> **Disclaimer:** The code, tools, tests, and documentation in this repository
> were written by AI.

## Development Setup & Commands (Linux)

Install Rust 1.88 or later, Python 3.10 or later, `base-devel`, `sdl2`,
`freetype2`, `game-music-emu`, and a monospace font such as
`ttf-dejavu`. Place the canonical USA ROM (`Dragon_Warrior_Monsters.gbc`) in
the repository root. `make` regenerates ignored local data tables from it.
If the standard font paths are unavailable, the port can find an installed
monospace font through Fontconfig's `fc-match`.

```sh
make                 # Extract missing/stale data and build release binary at ./build/dwm-port
./build/dwm-port     # Launch (optional flags: --save PATH, --seed N, --mute, --frames N)
make check           # Run Rust tests, Python ROM-oracle tests, and dummy-driver SDL tests
make check-quiet     # Quiet variant of `make check`
make lint            # Run Clippy with -D warnings
make format          # Run cargo fmt --all
make clean           # Remove the installed executable and this package's Cargo artifacts
```

Direct Cargo equivalents: `cargo run --offline --release`, `cargo test --offline`, `cargo fmt --all -- --check`, `cargo clippy --offline --all-targets -- -D warnings`.
For a targeted Python oracle run, build its debug probe first with
`cargo build --offline --bin combat-probe` or
`cargo build --offline --bin breeding_probe`, then run
`python3 -m unittest tests/test_<name>.py`.

## Installer (builds from your own ROM)

The [releases](https://github.com/Incognitwo2/DWM-PC-Port/releases) carry one installer per
platform (`dwm-port-installer-windows.exe`, `-linux`, `-macos`). They contain no game data:
choose your own `Dragon_Warrior_Monsters.gbc` (the USA image, MD5
`1ca6579359f21d8e27b446f865bf6b83`) and the installer checks it, builds the game on your
computer and installs it with a launcher (`play.sh` / `Play.bat`). The build needs, on the
computer that runs it:

- Rust 1.88 or later (https://rustup.rs) and Python 3.10 or later;
- the SDL2, FreeType and `game-music-emu` development files (Linux: your package manager; macOS:
  `brew install sdl2 freetype game-music-emu`; Windows: their import libraries for your Rust
  toolchain, which the installer does not fetch yet).

The installer is the Python script `installer/dwm_installer.py`; without a window system it
takes `--rom PATH [--dest DIR]`. Building takes a few minutes. Only the Linux build has been
tried; the Windows and macOS installers are untested.

## Building on macOS and Windows

The ROM is only read at build time: its tables are embedded in the
executable, so the built game needs just the SDL2, FreeType, and `libgme`
shared libraries and a monospace font at runtime. The `Makefile` relies on GNU
`mv`/`install`, so on these platforms build with Cargo directly. Either way,
place `Dragon_Warrior_Monsters.gbc` in the repository root first.

### macOS (Homebrew)

```sh
xcode-select --install       # Apple's C toolchain and linker
brew install rustup python sdl2 freetype game-music-emu fontconfig
rustup-init -y && source "$HOME/.cargo/env"   # skip if Rust 1.88+ is installed
# Homebrew's library directory is not on the default linker path.
export RUSTFLAGS="-L $(brew --prefix)/lib"
cargo build --offline --release
./target/release/dwm-port
```

`fontconfig` provides `fc-match`, which the port uses to find a system
monospace font (such as Menlo) because the Linux font paths do not exist on
macOS.

### Windows (MSYS2)

Install [MSYS2](https://www.msys2.org/), open the **MSYS2 UCRT64** shell, and
use its MinGW toolchain (the MSVC Rust toolchain cannot find these libraries):

```sh
pacman -S --needed git mingw-w64-ucrt-x86_64-{rust,gcc,python,SDL2,freetype,libgme,fontconfig}
cargo build --offline --release
./target/release/dwm-port.exe
```

`fontconfig`'s `fc-match` locates a Windows monospace font (such as Consolas).
To launch the game outside the UCRT64 shell, add `C:\msys64\ucrt64\bin` to
`PATH`, or copy the DLLs listed by
`ldd target/release/dwm-port.exe | grep -i ucrt64` next to the executable.

`--save PATH` selects a save file. The default is `dwm-save.dat` in the working
directory. `--frames N` exits after drawing N frames, and `--frames 0` validates
the arguments without starting SDL.

## Repository Overview

- `src/`: Rust runtime (`dwm_port` library, `main.rs`, and `bin/combat_probe.rs` / `bin/breeding_probe.rs`).
- `tools/`: Python ROM extractors, Rust data emitters (`build.rs`), headless SM83 CPU reference (`sm83.py`), and read-only query/index CLI helpers (`query_data.py`, `code_index.py`, `rom_report.py`).
- `data/*.json`: Local ROM-derived tables (ignored by Git); Cargo embeds generated constants from `OUT_DIR`.
- `tests/`: Rust integration tests (`*.rs`), Python ROM-oracle suites (`test_*.py`), and save fixtures (`tests/fixtures/`).

## Documentation

- [docs/CURRENT_STATUS.md](docs/CURRENT_STATUS.md) — Summary of verified systems, approximations, and remaining gaps.
- [docs/CODE_MAP.md](docs/CODE_MAP.md) — Module-by-module map of `src/`, `tools/`, and `tests/`.
- [docs/SYSTEMS.md](docs/SYSTEMS.md) — Detailed prose on gameplay systems, save formats, ROM research commands, and verification.
- [docs/ROM_RESEARCH.md](docs/ROM_RESEARCH.md) — Topic index into `docs/research/*.md` (ROM bank addresses and formulas).
- [docs/STORY_PARITY.md](docs/STORY_PARITY.md) — Event opcode parity (`$00`–`$65`), chronology, softlock checks, and frame timing.
