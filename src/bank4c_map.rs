//! Bank `$4C` routine catalogue: the battle-text page bank and the far-call
//! helpers that print its pages, and where each lands in the native port.
//!
//! Bank `$4C` holds the battle message pages — the page table at `$4C:$4009`,
//! which `tools/extract_battle_text.py` decodes into `data/battle_text.json` —
//! and four far-call helpers that print them. The port reads the extracted pages
//! directly and prints each line where the cartridge's battle code raises it, so
//! the print helpers carry no code of their own; each line below names the native
//! item that replaces it. "Unverified" marks a routine read from the disassembly
//! but not compared against the port.
//!
//! Page table and print helpers (`$4009`, `$42D1`-`$4304`)
//! - `$4C:$4009` is the page table: entry `n` points at page `n`'s message list
//!   (page 0 at `$4019`, page 1 at `$4215`, page 7 at `$42CF`). The extractor
//!   decodes every page; the port indexes them as `BATTLE_TEXT` (page 0),
//!   `BATTLE_TEXT_1` (page 1) and the field/result pages.
//! - `$4C:$42D1` prints the pending battle message: `$C823` holds the message id
//!   and `$C822` the page, it returns when `$C823` is `$FF` (nothing pending),
//!   otherwise it opens the window from the page table (far `$00:$05B6`) and
//!   latches `$C823` to `$FF` so the message prints once. Native:
//!   `battle.rs::rom_text` reads `BATTLE_TEXT[id]` and fills its `{0}`/`{1}`/
//!   `{2}` arguments; the one-shot latch is the port printing each line once
//!   where it is raised. Checked on the ROM in `tests/test_rom_bank4c.py`.
//! - `$4C:$42E3` copies bytes from the page table to the window cursor (far
//!   `$00:$05F6`, until the `$F0` end marker): a text-window primitive with no
//!   code of its own, replaced by `text_window.rs`.
//! - `$4C:$42EA` prints the pending message (`$42D1`) and then waits for the
//!   print to finish (far `$00:$0609`, a hardware busy-loop on `$C825`). The
//!   credits and save-prompt scenes reach it through far entry 2 (`$59`, `$5F`);
//!   `$5F:$41DA` state 0 prints page 7 message 0, "...TO BE CONTINUED". Native:
//!   the save-prompt state machine `cinema.rs::tick_save_prompt` and the story
//!   text window — the recorder leaves "the text engine's printing ... the
//!   port's own", so `start_dialogue` types the line over frames in place of the
//!   busy-loop. Checked on the ROM in `tests/test_rom_bank4c.py`.
//! - `$4C:$42F1` is the deferred battle-event message: it reads the selector
//!   `$DD6D`, adds `$D7` for the page-0 message id, sets `$C822` to page 0,
//!   prints it (`$42D1`) and clears `$DD6D`. Battle code raises events (blow-back,
//!   wind stopped, allies gone, the devil leaves) by storing `$DD6D` and letting
//!   this dispatcher print the line. Native: each line is printed where its event
//!   resolves through `battle.rs::rom_text`/`rom_line` — `skill_effects.rs` for
//!   `$D8`/`$D9`/`$DA`/`$DF`, `battle.rs` for `$DB`/`$DC`/`$DD` — so the port has
//!   no `$DD6D` deferral of its own. Checked on the ROM in `tests/test_rom_bank4c.py`.
