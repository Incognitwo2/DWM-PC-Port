# UI, menus, text, and audio

## UI assets and native windows

The display text font is read from `$4F:$4010 + code×16` (256 2bpp tiles).
English ASCII is mapped to its ROM glyph codes; unsupported Unicode displays
as `?`. UI messages wrap at 18 characters and advance three lines per native
page. No font scaling or synthetic glyph shapes are used for these windows.

Indexed stream `$2E:0` supplies 48 UI tiles: window `$FA–$FF` correspond to
sheet offsets 42–47; horizontal edges `$EE/$EF` correspond to offsets 30/31.
The native window painter places those pieces on an 8-pixel grid. ROM layout
streams `$07:$704D` and `$50:$6ED2` provided the field and battle command-box
structure: INFO/ITEM above SKIL/OPTN, FIGHT/ITEM above PLAN/RUN.

**Battle command grid** (`$50:$4017`, state `$D9F4`; grid input `$4114`,
cursor `$C8DA`; dispatch `$4207`). Checked by driving the menu on
`tools/sm83.py` (a three-monster party, A on each command):
- FIGHT (cursor 0, `$43C8`): `$43D0` sets `$DD13` = 1 for every monster
  `$2FA5` passes and the round starts with `$C8DA` = `$80`. Each acts on its
  stored tactic (`$DD03`); COMMAND (3) attacks (`$57:$6F9A`).
- PLAN (cursor 1, `$441B`): `$4162` opens the tactic list (`$44B0`,
  `$D9F5` = 3, `$C8DB` = `$81`) on the first monster `$5B07` accepts; with
  none it prints page 2 line 0, "No monsters that can give commands!"
  (`$41B9`). `$5B07` refuses a monster that cannot act (`$2F76`), is
  confused, airborne (`$DB06 & $0C`) or held by `$DB07 & $F0`; the list skips
  those, and `$46C6` lets them act on their own. A tactic (`$45F5`) is stored
  in `$DD03` and, unless COMMAND, in `$C876` (`$473D`), and the list moves to
  the next slot; after the last the round starts. The cursor opens on the
  slot's last pick this battle (`$D9FE`-`$DA00`, cleared by `$51:$42AE`), not
  on the stored tactic. B (`$4581`) returns to the previous monster given
  orders (dropping them) or, from the first, to the grid (`$45D6`). The
  scope window (`$444F`/`$446E`, `$6F1A`) has no entry outside the arena's
  `$4550` path: no state reaches `$D9F5` = 2 from the grid.
- COMMAND (`$471F`, `$C8DA` = 4 → `$4794`): the monster's name (`$6F49`) and
  ATK/SKIL/DEF (`$70C9`, cursor `$C8DE`, starting on ATK). ATK orders Attack
  (`$DCEC` = `$3A`, the chosen opponent), DEF Defence (`$8D`), SKIL the skill
  list (`$7113`), or the no-skill message and back. A confirmed order
  (`$4EB2`) and B (`$48B7`) both return to the tactic list with `$C8DA` =
  `$81`: the next monster after an order, the same one (on COMMAND) after B.
- ITEM (cursor 2, `$4FBB`) leaves `$C8DA` = `$82`; RUN is cursor 3 (`$5712`).

Window labels in `$70C9` and `$7113` are tiles the menu loads at run time;
the port draws ATK, SKIL and DEF in the shared font.

Battle screen frame (tilemap `$9800` read after `$51:$4000` and the round
start on `tools/sm83.py`, one to three members):
- The status window is 2 + 6 × members columns wide and 6 rows high. Each
  member's six columns hold the name (four text-font tiles, then a blank) in
  row 1, the rule `$EC` `$EB`… `$ED` across row 2, and `$E1` (H) / `$E2` (M)
  with three right-aligned window digits (`$F0`-`$F9`) in rows 3 and 4. It
  shows no level.
- The command window is 13 × 5 at row 13: FIGHT in column 2 and ITEM in column
  8 above PLAN and RUN. Nothing sits to its right.
- `$50:$784D` draws the cursor `$E8` while `D9FB` bit 4 is clear and counts
  `D9FB` once a frame (16 frames shown, 16 hidden). A move (`$7817`) and a
  menu's opening (`$7848`) clear it. A pressed (`C8DA` bit 7) shows `$E9`.
- PLAN erases the command window. The tactic list (11 × 9, row 9) has the
  name window `$6F49` (6 × 3) above it at row 6. For the orders the name moves
  to row 8 over ATK/SKIL/DEF (7 × 7, row 11), and the portraits show around
  both. Native: a name longer than four letters (a species name, see the
  naming screen) widens the name window.
- During a round the text window is 20 × 5 at row 13 and prints on rows 14 and
  16.

Battle text pacing (bank `$56` code table at `$44CE`, entry 6 of `$4001`):
- `$EC` ends most battle lines (`$56:$4574`). With `C8EE` = 7 it waits for a
  button with the `$EA` marker (`C825` bits 2 and 5). Otherwise it sets
  `C825` bit 7 and counts `C836` = `$45A0[C8EE]` (6, 12, 20, 26, 32, 40, 48
  frames) down in ROM0 `$0794`, which no button shortens. `C8EE` is 4 from
  power-on (`$00:$0178`, `$01:$424C`); OPTN's message speed sets 0-7
  (`$07:$5D4C`), a link battle 6 (`$51:$43EE`). So round text goes on by itself.
- `$FA` (`$56:$481B`) and `$F7` (`$47B4`) wait for a button with the marker:
  the victory line and the result pages end with them. `$F1` breaks a line,
  `$F2` (`$474F`) clears the window and goes on at its top, and every message
  starts in a cleared window. `$ED` (`$45A7`, `C826` bit 7) prints the rest
  of the window at once. `$FC n` pauses (bit 6, `C835`), and a button ends
  that pause early (`$077C`). Templates mix case ("Slime\nattacks!").
- Checked by reading the window's text off rendered frames on
  `tools/sm83.py`: "Slime attacks!" types a letter every other frame;
  `$82` ("Slime takes / 2 damage pts!") appears at once; `$83` prints
  "Slime / receives" at once, pauses (`$FC $10`), waits, clears, then types
  "4 damage / pts!".
- `tools/extract_battle_text.py` keeps these codes as marker characters
  (`src/message.rs`): a window start, `\n`, instant, pause and button. The
  port splits each window into two-line pages, types them a letter every
  other frame (an `$ED` window at once), and moves battle text on after the
  `$EC` wait for the current speed (plus 16 frames after a `$FC $10`). A
  `$FA`/`$F7` page, the last page of a battle's closing text and text
  outside battle wait for A with the blinking `$EA`; a button types the
  rest of a page. `$F1` (`$56:$472B`) only moves down a line, so battle
  text never scrolls (story dialogue's `$EF` does); every template fits two
  lines a window. `$E8 x y` (`$4529`) moves to column x of line y: the stat
  pages (result text `$1E`/`$1F`) put a second column at 8, which the
  extractor keeps as a tab. Native: the port's own text has no window codes;
  a line longer than 18 letters wraps at a space and a third line starts a
  new page.
- OPTN (`$07:$5C94`, states by `C90E`) redraws the field menu and opens
  `$7A61` (11 × 11 from column 5: TEXT SPD, CH ORDER, CH PLAN, JOURNAL in
  column 7 of rows 3-9, the cursor in column 6). TEXT SPD (`$5D4D`) opens
  `$7AE7` (18 × 5 at row 11: FAST … SLOW, the digits 1-8 in columns 4-18 of
  row 14, the cursor before the chosen one, `C8DC` = `C8EE`). A stores the
  speed (`$5D9A`), plays `$59` and closes the menu; B goes back to the list.
  The port keeps the speed at `C8EE` in its saved story memory, or in a
  `SPEED n` save trailer without story state. JOURNAL saves the port's
  file.
- CH ORDER (`$5DBD`, run on `tools/sm83.py`) opens `$7B48` and `$7B89`
  (8 × 7 at row 11, columns 4 and 12). The left lists the members not yet
  placed with their old numbers (column 5, names from 7, cursor in 6); A
  (sound `$59`) moves the one under the cursor to the next place on the
  right (column 13, names from 15), and the cursor keeps its row while one
  is below it (`$5FAC`). B takes the last placed back, or with none placed
  returns to the list. With all placed the cursor goes; A (`$5FC9`) stores
  the order in `CA8E` and closes the menu.
- CH PLAN (`$634F`) walks the members without the field-faint mark (`CB0B`
  bit 7), each in the name window `$7CD7` (6 × 3 at row 6) over the tactics
  `$7C69` (11 × 9 at row 9, cursor in column 1 of rows 10-16, `$644C`),
  starting on the member's tactic (`CACC` bits 4-5). A stores it (sound
  `$59`) and moves on; after the last, and on B from the first, the list
  returns (`C90E` = 0). B otherwise goes back a member. The OPTN entry
  keeps the dimmed cursor `$E9` while its screen is open.
- BeastTail in battle (the hero's turn with `DB78` = `$D5`, `$52:$727A`)
  runs `$54:$5405` instead of the item handler: page 4 texts 0 and 1, then
  for each species among the opponents standing (`$2FA5`; a slot repeating
  a standing slot's species is passed over) text 2 if it has been owned
  (`CA94`, `$267E`) or 3. After each text's `$EC` wait it holds `DA33`
  frames: `$20` + 10 × speed after the first (`$55A0`), 10 × (speed + 1)
  after the others (`$5591`), none at speed 7. Read from the code; the
  port carries the holds as markers in the message. The other
  `C8EE` reader, `$53:$4F32`, follows a skipped turn's text (`$462C`, texts
  `$11`-`$18`): it holds speed + 3 frames (`DB4C`, `$4F3F`) without waiting
  for `C825`, so the hold runs while the text prints; the port has no
  separate hold for it.

Battle sub-menus (tilemaps read on `tools/sm83.py` after PLAN → COMMAND →
SKIL and ITEM, bag `CA51`):
- SKIL and ITEM share an 11 × 9 list at row 9: four names a page in column 2
  of rows 10, 12, 14 and 16, the cursor in column 1, no costs. Up and down
  wrap on the page; left and right turn it and keep the row. A list of more than
  one page shows its number and `$E7` in columns 9-10 of the bottom border.
  Checked with eight and with six skills: the skill list pages the same
  way, and a turn to a shorter page stops on its last row.
- Opponent targets: 13 × 7 at row 11, names in column 2 of rows 12, 14 and
  16. Ally targets: 7 × 9 at row 9 with "WHO", a rule (`$EC`/`$EB`/`$ED`) and
  4-letter names in rows 12, 14 and 16. Either-side items first show WHO with
  US and FOE (7 × 7 at row 11). Each target window replaces the list.
- Battle colours: with `C81D` = 1 set before `$51:$4000` the palettes land
  in the shadow buffer at `C797` (BG then OBJ, 8 bytes each), which the
  frame's VBlank would upload. The port's battle screen matches the frame
  rendered with them pixel for pixel in the portraits, paper and frame.

Native field menus preserve the underlying exploration scene and route into
existing party/item/skill screens. SAVE from the menu retains dungeon location;
Escape returns through windows instead of immediately leaving the dungeon or
quitting from the farm. Battle arrows follow the visible two-column geometry.
Story dialogue reveals characters on the ROM's letter delay (`$00:$07DB`,
see Typewriter text), with the cartridge's scrolls; a press during the
reveal prints the rest of the page from the next frame.
The original screen-specific menu font and complete window tile maps remain
partially translated. Table leads came from the upstream
[text-system reference](https://github.com/banner88/dwm1_disassembly/blob/master/documentation/TEXT_SYSTEM.md);
font and border pixels are extracted from the user's canonical ROM.

## Original sound playback

ROM0 `$3331` initializes the sound engine; `$3473` updates it each VBlank.
`$1AE5` requests background music and `$1B30` requests effects with the original
one/two/three-channel splits. The local extractor isolates only the waveforms,
engine, request wrappers and banks `$1C–$1E` into GBS resources. No gameplay
code is present. System libgme interprets that audio driver and produces PCM;
gameplay and sound-request orchestration remain Rust.

Room music IDs come from `$01:$432D/$4373`; battle theme `$27` is requested
at `$51:$4073`, and title theme `$24` at `$15:$412D`. Event `$41` saves the
previous track; `$4B` restores it. Effect voice masks come from the original
request records. Effect lengths are measured from complete playback, preserving
rests rather than terminating at the first quiet interval. Native SDL output
uses a bounded stereo queue and owns device/decoder lifetimes.

Audio isolation tests compare PCM against the full cartridge resource through
the same decoder, including one minute of tracks `$09/$9D`. This verifies the
isolated data path, not the full live mix: sound-effect priority, shared-channel
state, volume fades and battle cue timing still need direct comparison and
translation. GameMusicEmu's chip model is not a claim of analog hardware identity.

## Shop windows (bank `$09` `$45F3`)

`$40C9` draws tile streams (tilemap offset, tiles, `$D8` new row, `$D9` end); the shop's are in bank `$09`.
- `$465A` keeps the menu `$6F3C` (column 0, row 0, 8×7: BUY/SELL/EXIT on rows 1/3/5, cursor table `$46DF`) and gold `$6F1F` (column 12, row 0, 8×3: a `$DD` "G" tile in column 13, then the amount from column 14) under every later window.
- The list `$6F7D` (column 1, row 4, 19×9) shows four items per page (`$47CD`/`$480A` from `$C0D8` + 4 × page `$C8E3`): name tiles from column 3, prices from column 13 with a `$DD` "G" after five digits, cursor in column 2 (`$48EC`). `$4256`: up/down move within the page, left/right flip pages with wraparound and keep the row when the new page has it.
- The quantity editor `$09:$434A` is the port's `number_input` (the Vault's item quantity; compared with the emulator for every place, value, cap and direction, 1,688 cases, `tests/rom_screens.rs`). The place's cell shows `$E6` while the cursor blinks (`$45B2`; the box matches the emulator in both blink phases, run without the typewriter, which never finishes there; the harness holds none of the item, so the cap prints 0).
- Quantity (`$434A`, two digits from `$C8DC` = 1, the units): left/right choose the digit, up/down roll it 0–9 (`$43FE`/`$43B7`), rolling the units down to a zero total gives 9 (`$43DF`), and the total is capped at 20 when buying (`$494C`) or the number held when selling. The buy box is `$7033` (column 0, row 10, 4×3), the sell box `$7044` (7×3, two fields around the shared sheet's `$E5` "/" tile).
- With the list up the main menu's cursor becomes `$E9` on the chosen entry, and with more than one page the list's bottom border shows the page digit and `$E7` in columns 17 and 18 (`$43C0`). The shop text window `$2E07` stays at rows 13-17 wherever the player stands. `tests/rom_screens.rs` compares the main window, the buy and sell lists (pages, cursor `$E8`, dimmed to `$E9` under the quantity box), and the quantity boxes (digits, Right/Left digit choice, Up/Down rolls, the edited digit blinking to `$E6`) with the emulator. The harness runs the typewriter (`$0618`) until each text finishes, after which no press is dropped; the sell list's first Up/Down is not dropped either. With the quantity box open the emulator's list shows a wrong first-row price and the sell box a wrong held count, which looks like a scratch byte at `$C0D8` being overwritten by the harness (it is not confirmed on hardware), so those cells are skipped.
- Texts are the script's base + n (base `$680` for the GreatTree shop): 0 greeting, 3/4 what would you like, 5 how many, 6/13 the quote, 7 no money, 8 20 items, 9 thank you, 10–12 selling, 14 the 99,999 G limit.
- The YES/NO box after the quote is `$6EFA` (column 14, row 8, 6×5, cursor in column 15). The quote's buffers (`C180` item name, `C190` quantity, `C1A0` price; slots 16/0/32 of text `$686`/`$68D`) are compared with the emulator's as strings. `$43AA` turns a zero total into 1 after every press, so a zero quantity never exists.
- Item names in the list are typed by `$47E7` (`$412F`, string group 8, id = item) into the runtime tiles `$80`-`$A3`, nine per row, one letter a tile. `tests/rom_screens.rs` compares the port's names for all five stocks and both pages with the typer's own output (`tools/rom_menu_screen.py names 8 9 ID..`, a fresh machine per name: the typer keeps state between calls and drops letters of a second string). The harness' shop screens themselves show wrong names, because the typewriter overwrites the stock at `$C0D8`.

## Typewriter text (ROM0 `$07B0`–`$0853`, codes bank `$56`)

- The field calls the routine once per completed frame while `C825` is set (`$03:$441B`; ROM0 `$03BF` elsewhere). Each call takes one byte. A code (`$E0` and up, `$8D`/`$8E`) runs at once. A letter waits until `C839` reaches 2 (`$07DB`), or `C833` when `C825` bit 3 is set; `C825` bit 1 prints instantly. `C839` counts every call (`$0853`), waits included, and is zeroed by the text's start (`$05F2`) and each letter (`$07F1`). So letters come every other frame, and the first one comes two calls after the start.
- Any pressed or held button but Start (`$C846 | $C84A`, `and $F7`, `$07CA`) sets `$C826` bit 7 as that frame's letter is typed. From the next frame `$0618` loops the routine until a wait code clears it, so the rest of the page prints in one main-loop pass, which overruns VBlanks (the opening's 25 letters overrun one). Native: held buttons are not tracked across pages.
- Every newline is `$EF $EE` (`$56:$4640`, `$45AD`). On the window's first line `$EF` moves down and skips the `$EE` (`$0954`). On the second it scrolls the window: that pass overruns a VBlank and sets `C825` bit 7 with `C836` = 4 (`$0794` counts it down). Then `$EE` clears the bottom line in a pass that overruns another VBlank, so the next byte runs 8 frames after the `$EF`. `extract_story.text_tail` keeps the count of a text's trailing newlines, which still scroll before the text ends.
- Contractions are single tiles (`$66`-`$71`: `'l 't 's 'r 'm 'y 'v 'd 'e 'c 'n 'T`, 1,867 uses against 3 plain apostrophes between letters), so the port types a letter, an apostrophe and one of those letters as one tile. `...` is mostly three `.` tiles; the 22 `$A4` tiles are typed as three.
- Control codes dispatch through `$56:$44C7` (table `$44CE`, from `$E0`): `$E9 n` plays sound n inline, `$EA`/`$EB` set `$C826` bit 0 with voice sound `$5B`/`$5A` (`$C840`), which `$0815` plays per character except tiles `$90`/`$9A`; `$FD`/`$FE` turn the voice on/off and opening a text (`$05EE`) clears it. All 2343 voice codes and the 7 `$E9 $60` sounds but one sit before the first character, so `extract_story.text_sounds` gives each `RomText` one `voice` and one `sound`; the one mid-text `$EA` is treated as starting the voice early.

## Sound requests and music fades (ROM0 `$1AE5`–`$1C88`, driver `$3331`–`$3473`)

- `$1B2C` stores a sound in `$C8B8` and `$1AE1` music in `$C8B7`; `$1BB1` starts each once per frame, so the last request in a frame wins. `$1B30` starts 1–3 driver channels per id (the two/three-channel id lists), and the driver's channel slots (`$DD80`) preempt whatever holds that channel. Music masks are `ROM_EFFECT_MASKS`.
- `$1BD5(a)`, called by the screen fades (`$16BF`, `$176D`, `$17B9`) with interval `$C850 >> 2` (or `+ 2`), fades the music unless `$C88F` (warp hold) is set, the interval is 0 or above `$7F`, or NR50 is silent. On CGB (`$C81C` = 1) the interval is not halved.
- `$1C18`, every frame: after `$C895` frames both NR50 nibbles drop by 1 (max 8 steps, `$C896`); at 0 the driver stops (`$3331`, unless `$C86C`). The music then starts at full `$77` again. Native: `audio.rs` keeps the same state in `$C894`–`$C897` and sends `AudioEvent::Volume`, which `platform.rs` applies as (n + 1) / 8 per side.

## Service menus `$04` (`$09:$4005`, index `C8EF`)

- Menu 4, arena reception (`$09:$5B64`, states `C905`; checked by running it on `tools/sm83.py` and reading VRAM). `$5C53` draws `$2E07` (text), `$74A0` (17×9 at row 4) and the gold window `$6F1F`; `$2E:$11` at `$8800` has the "CLA" of each row's "CLASS". `$5C28` fills `$C0D8`-`$C0DF` with `$90` (blank) and `$AC` (★) for the first `CAB4` classes, and `$5C97` writes the page's class letters (`$5D1B`: G F E D, C B A S) and those marks through the text font into tiles `$80`-`$87`: the star in column 1, the letter in column 3. `$5CE0` right-aligns the fees (`$5D23`) to column 15. The page is classes 4-7 once four are cleared (`C8E3`), the cursor `$E8` sits in column 2 and opens on the first uncleared class, and A on a cleared class (`$C0D8` ≠ `$90`) prints the menu's text 6 instead (`$5D6F`; the port prints it too). Up/Down wrap over the page's four rows, cleared classes included (`tests/rom_screens.rs` compares the port's screen with the emulator's in eight states). The port draws this layout (`render.rs` `arena_registration`); its dialogue is the script's texts (base `$710`, `$FF04 4 $710` at bank `$0D:$47FE`): +4 asks (`C180` = the class letter) with the YES/NO window `$6ED5`, +5 follows a fee above the purse, +6 a cleared class, +1 a NO or B; the cursor shows `$E9` while a text or the question is up, and Up/Down wait for the text (state 8). YES takes the fee (`$2424`) and sets `D9CE`. `tests/rom_screens.rs` compares the text ids and the screens.
- Menu 6, the breeding shrine (`$0A:$4BC3`): choosing a parent opens INFO/OK (`$0A:$7463`, column 13, row 0, cursor `$E8` on INFO) with the list's cursor dimmed to `$E9`; INFO shows the `$07` INFO page, OK chooses the monster, and a too-low level prints its refusal under the unchanged list. `tests/rom_screens.rs` compares the menu, both parent lists, INFO/OK and the INFO page. The emulator's fresh records have level 0 and zero stats once INFO/OK is up, so the info window's digits are skipped there; the ROM accepts Up/Down under the refusal text while the port waits for a press; HATCH's egg choice (`$0A:$5B46`) opens text `$704` under INFO/OK `$79BE` (column 12, cursor in column 13; the INFO row is first, B returns to the list with `$702`): `tests/hatch_deals.rs` replays 19 press sequences on the emulator (`tools/rom_menu_screen.py hatchdeals`; the harness stubs bank `$5F:$46A6`, which would otherwise count up in the list at `C0D8`, and an A press lasts two frames). `tests/breed_deals.rs` (BREED, `breeddeals`) and `tests/npc_deals.rs` (menu 5, `npcdeals`) do the same for the parent flow and the NPC offer; the sweeps stub the harness' `$5F:$46A6` mode routine (a hook, not `C850`), and the ROM prints the first list's text twice when B leaves the second list. The `hatch` screen comparison in `tests/rom_screens.rs` already failed before this change (its 2-egg ROM list shows four rows). The parent lists and HATCH's egg list (`$0A:$7757`, 12×9 at column 7, row 4, cursor in column 8) use the shop's widget: Up/Down wrap within a page of four, Left/Right turn pages (wrapping), and with more than four entries the border shows the page digit and `$E7` (columns 4-5 of the parent list's border, 17-18 of the egg list's). The emulator drops the first Up/Down after a list opens. The "record these parents?" prompt (state `$11`, after the second parent's INFO/OK) is compared too (`record` scenario: a scripted walk with a male and a female at level 12; the second parent must differ from `CA8E`'s value, which is 0 in the harness, or the ROM refuses with text 6): the second parent's list stays up without a cursor, INFO/OK (`$7463`) stays at column 13 under the 19×6 result frame (`$748D`, name in row 2 from column 4), the info window lists both parents (rows 9 and 11), and YES/NO (`$0A:$70C5`, column 0, row 8) has the cursor `$E8`. The newborn's name entry is menu 15 (the shrine's own `NAME` phase is only the fallback outside the shrine scenes). Menu 5 (`$0A:$442D`, NPC offer; scenario `npc`; states `C906` 1 offer, 2 list, 3-5 text 5 then INFO/OK, 6-8 text 6 and YES/NO, 9-11 text 7 and the journal YES/NO) is compared for its YES/NO offer (`$6F3C`/`$70C5`-shaped, column 14, row 8, cursor `$E8` on the chosen row), the WHO list after YES (7×11 at the corner, names from column 2 of rows 3, 5, 7, 9, cursor `$E8`) over an 11×3 info window at row 10 (`L`, level, name and gender) with the YES/NO window still up and its cursor dimmed to `$E9`, the INFO/OK window (`$7463`) and INFO page for the chosen monster (text 5 sits in the bottom window; there is no separate "sure?" YES/NO, the port's former `NPC_SURE` was INFO/OK), and "start?" (text 6), where the YES/NO window opens with the cursor `$E8` over the unchanged list and INFO/OK (cursor on OK, dimmed). The journal question and the later states are drawn as the same YES/NO window and not compared. The harness note: a direction press must be one frame (two moves a two-frame hold), an A press two frames, and `CA8E` is 0 there, so choosing list row 0 as the parent is refused (text 4).
- Menu 8, the Library (`$12:$6061`): a family, then an owned species (`CA94`) of it, then its page (`$12:$63D0`). The page prints the species name (bank `$41` string group 5), the two breeding parents (bank `$4D` group 0, nine tiles each, where `$10`+n is family n's icon) and three lines of description (group 1), then the skills from `DA39`. B on a page returns to the species grid. The family list (window `$78D0`, five icons from string group 4) and species list (window `$7935`, one row per species of the family, unowned rows blank, `$6242`) are drawn from the ROM windows and compared with the cartridge's tilemap; Left/Right turn pages, Up/Down wrap within a page. The species page is a fixed 20 × 18 tile map: frame and rules from bank `$2E` entry `$14` (tiles `$01`-`$13`), the portrait's 36 tiles at `$80` (columns 1-6, rows 1-6), the name at column 9 of row 1, parents at column 10 of rows 4 and 6 (markers `$11`/`$12` at column 7), the three skills at column 10 of rows 8-10, description lines at rows 12, 14 and 16 (columns 1-18); tilemap row 8 columns 1-6 keeps the list's stale tiles `$A5`-`$AA`. The parents and description are typed by `$12:$6456` (far call `$4D:$02`; group 0 id = species, or `$FF` when unowned; DE `$1201` and `$1203`); a harness run must mask the VBlank interrupt (`IE` = 0) or its tile uploads drop letters. A contraction (`'t`, `$66`-`$71`) is one tile.
- Menu 13, the Travelers' Gates list (`$09:$5F24`, `$604D`): per gate, flag `$609E` lists it, flag `$607E` shows its boss and `$608E` names the species (`$6004`, bank `$41` group 5; otherwise group 2 entry `$6F`, empty). Eight gates a page, with a `$E7` marker when there are more than eight. The screen is the full-screen window `$6CDE`; row 2n + 1 holds the gate's name as nine tiles of bank `$56` (resource `$0F` + gate, `ROM_GATE_NAME_TILES`) from column 1 and the boss's name (nine typed tiles) from column 10, and with more than eight gates the bottom border shows the page digit and `$E7` in columns 17 and 18. `tests/rom_screens.rs` (`gate_list`) compares the window, pictures, marker and page digit with the emulator, and the boss names with the typer's own output.

- Menu 3, Pulio's farm (`$12:$442D`, `src/farm.rs`; text base `$6C0` from map 4 `$0C:$6EE7`). Roster records are 20 × `$95` bytes at `$CAC1` (status 0 empty, 1 farm, 2 party; `+$63` egg) and the party order is `CA8E`. `$01:$05` (`$46F6`) clears party entries whose record is empty, sets every used record to 1 and the party's to 2. The main window `$710C` (DROP OFF, PICK UP, CHECK, SEPARATE, SLEEP, EXIT; cursor `C8DA`, bit 7 once chosen, shown as `$E9`) stays under every later window with the text window `$2E07` (ROM0, rows 13-17); B or Start closes. Lists of farm records (`$4CE5`, `C0D8`) skip the party and eggs and follow record order, four a page (`$4241`: left/right turn pages with wraparound, `$43C0` puts the page digit and `$E7` in the bottom border when there are more than four). `$759A` shows the record under the cursor (L and level from column 10, name tiles `$65`-`$68`, gender, and `P` for a party member). INFO (`$07:$6468`) takes the list in `C930`-`C933` and returns the shown index in `C934`; up/down step through the list.
  - DROP OFF: no party prints `$6E1` ("Select [PICK UP]…", also for CHECK, SEPARATE and SLEEP); one member prints `+4` and, with a farm monster, offers `+7` YES/NO and a swap (`+8`-`+$0A`) into party place 0; otherwise WHO (`$71AA`), `+5`, INFO/OK (`$7B42`), then `CA8E[row]` = `$FF` and `+6`.
  - PICK UP: an empty farm prints `+$0C`; a full party prints `+$0D` and offers `+$10` YES/NO, then a party member (`+$11`, `+$12`) and a farm monster (`+$13`, `+$14`) to swap (`+$15`); otherwise the grid, `+$0E`, OK appends the pick (`+$0F`). With no party the pick is record 0 and flag 7 is set (`$4EB6`); the port falls back to the picked record when record 0 is not at the farm.
  - CHECK: `$7768` counts the farm's monsters and eggs and (tile `$63`) the sleeping box's (`$CA41` bit 7 marks the box made); MONSTER lists every monster record, party included (`$5670`), EGG every egg (`$77CD`), then INFO.
  - SEPARATE: the farm's monsters or eggs, `+$1D`, OK empties the record: "`+$1E` returned to the wild", or bank `$41` mode `$0B` string `$1D` ("Returns the egg to the wild.") for an egg.
  - SLEEP: `+$22` when the farm has a monster, else `+$25` when the box has one, else `$6CC`; YES (`$78AB`) prints `+$26`/`+$24`/`+$23` and (`$5F4F`) swaps the k-th record outside the party with sleeping record k (`$B124`, made by `$5FDE`), then saves (`$2128`) with no script or menu running. The port keeps the box in `Game::sleeping` (save trailer `SLEEP n`) and record indices in `PartyMonster::slot` (`SLOTS`; older saves number the roster in order, and a monster gets the first free record on the frame after it joins).
  - Native: names use the dialogue font in the windows' runtime tiles; the egg grid shows the species name in place of the record +9 mode-5 string; INFO shows page 1 (eggs show a plain EGG page); sounds `$59` (A) and `$5C` (window) play, the `$56:$05` call on B does not exist natively.

- Menu 15, the naming screen (`$09:$6120`, `src/naming.rs`; states `C905`). The caller sets `C8F4` (0 for the hero, else species + `$10`), `C8F5` the species, `C8F6` bit 0 for a female and `C8F2` the record's name: the battle join (`$51:$683D`), the Monster Namer (`$12:$6AA4`) and the shrine's newborn (`$0A:$5CE3`) all do. `$621F` copies the current name into `C0C8` (an empty monster name would take the species' two-letter code, bank `$41` group 7, but `$01:$4D4B` names every new record from group 3, sixteen per family by the species record's first byte (`$03:$4461`) and `$C899 & $0F`). The screen loads `$2E:$1E` at `$9000` (digits at tiles `$04`-`$0D`), `$2E:$1F` at `$8800` and the underline `$2E:$20` at `$8A00`; object `$0403` shows the monster at (`$19`, `$21`) with the gender sign at column 4, row 3. Windows: the name box `$7CA5` (tiles 0-3 at row 2; `$6AC8` underlines the next letter's place) and the letter page `$7DC9` (`$7CCB`, chosen when `C8DC` ≠ 0, is a leftover kana page). The grid is 17 × 5 (`C8DA`/`C8DB`, cell = row × 17 + column, positions `$6607`): left/right wrap (rows 3-4 to BACK/END), columns 6-12 have four rows, the digit column leads down to BACK and END, and `$63F5` skips the empty cells `$4A`/`$50` and the tails of BACK (`$40`) and END (`$51`). The underline blinks on `C90C` bit 4 and restarts on each move. A adds the letter (sound `$59`; `$64C8` remaps the digits to text-font tiles), at four letters the cursor jumps to END; B or BACK deletes (the hero's first B, `DF0E`, clears the whole name); Start jumps to END. END (`$66B3`) fills an empty name (`$688E`: the hero's `$D3`-`$D6`, or a group-3 name by `$C899 & 7` and the gender), refuses four identical letters or a `$6985` entry with "Please choose another name." (group 2 `$0A`), then asks `$09` (hero), `$0F` or `$45` (another record has the name, `$692A`) with C180 the name and C190 the species and gender sign. The YES/NO box `$6EB0` (cursor column 15, rows 9/11, sound `$5C`) writes the name back on YES (`$67DD`); NO or B returns to the letters. Native: the question prints at once instead of typing out; the port's records have no name until this screen, which offers a group-3 name then.

## Menu letter sheets (bank `$2E` LZ streams)

- `$2E:$00` loads at `$8D00` (tiles `$D0`–`$FF`) on every menu screen: Y E S (`$D4`–`$D6`), G L V (`$DD`–`$DF`), blank `$E0`, H M P (`$E1`–`$E3`), `:` `$E4`, `/` `$E5`, cursors `$E8`/`$E9`, separators `$EB`–`$ED`, digits `$F0`–`$F9`, and the window borders `$FA`–`$FF`.
- Each screen adds its own letters. Bank `$07` menus load `$2E:$0D` at `$9000` (tiles `$00`–`$16`: A C D F H I K M N O R T U W J X ! B and three symbols); the window streams at `$07:$704D`–`$7CEE` (INFO/ITEM/SKIL/OPTN, stats, USE/DEL, YES/NO, OPTN, tactics) decode with them. The bank `$09` shop loads `$2E:$0E` at `$8800`, with B I L O N T U X at `$A4`–`$AB`; other bank `$09` services load `$0F`, `$11` and `$1E`–`$20`.
- The field menu `$07:$704D` is 12×5, with labels in columns 2 and 7 of rows 1 and 3.
- Bank `$09` sheet `$2E:$11` (tiles `$90`–`$9F`: A C D F H I K L R T U W O N M and a "Lv" glyph) serves the services' INFO/OK, WHO and YES/NO windows (`$6ED5`, `$705E`, `$73FC`, `$758C`, `$7957`, `$79B5`, `$7C4C`); `$2E:$0F` holds only four kana tiles. Many bank `$09` windows (`$6CDE`, `$7216`–`$73A2`, `$7426`–`$7A3F`, `$7CCB`) are mostly runtime-drawn text and have no native counterpart yet.
- The INFO screen is `$07:$70AD` (INFO and three 4-tile names), `$70F7` (column 7: name, the `$12` "Lv" tile and level, ATK/DEF/AGL/INT/WLD after the colons of column 14) and `$71AF` (column 7, row 13: HP and MP current/maximum). Its runtime tiles `$30`/`$80` in column 13–14 of the name row are undecoded; the port shows the plus value there.
- `emit_graphics` emits the drawn streams as `ROM_WINDOWS`, and `rom_window` draws them with their sheet, leaving runtime tiles to the caller. The field menu, INFO screen and every shop window (`$6EFA`, `$6F1F`, `$6F3C`, `$6F7D`, `$7033`, `$7044`) use them.
- Native: `menu_text` draws a character from the screen's sheet, then from the shared sheet, then from the dialogue font. The field menu, the full-screen menu titles and the shop's labels, numbers and cursors use it; item and monster names stay in the dialogue font, as in the ROM.
- Vault pickers (`$09:$4EF9`): windows `$7838` (labels typed from group 2 ids `$0B`/`$0C`, three four-tile labels), `$6F1F` (carried gold as digit tiles `$F0`+n, right-aligned to column 18), `$7153` at (8,3) with names of group 8 at column 10 of rows 4/6/8/10, page digit and `$E7` at columns 17-18 of row 11, `$7044` at (0,10) with a two-digit quantity, `$E5`, the most held. The kind cursor dims to `$E9` while the list is open. Gold-amount windows `$71CA`/`$71E7`: the harness' typewriter never finishes the question (text `+$0A`, even with A presses), but calling `$09:$53E9` directly draws them: `$71CA` at (12,3) holds `G`(`$DD`), `$E6` (a star/multiply glyph) and four `$F0` zero digits, `$71E7` at (6,10) holds the four-tile label typed from group 4 id 1 at `$8A00` (tiles `$A0`-`$A3`), `$DD` and the vault's stored gold (`CA4E`) as digit tiles right-aligned to column 18. The entry (`$5439`, digit input `$590C`/`$5965`/`$5A30`, display `$5A67`, amount in `C8DF`): five digit cells from column 14 where the first three (ten thousands to hundreds) are editable, place `C8DC` 0-2 starting at 2, Up increments and Down decrements the digit with wrap, Left/Right wrap the place, `$E6` replaces the place's digit while the cursor blinks (`C90C`), A is ignored for a zero amount. The label in `$71E7` is "ITEM" (group 2 id `$55`).
- Egg service (`$0A:$6095`): windows `$77D7` (labels from window tiles and `$2E:$13` at `$8800`), `$6F86` (carried gold), the list `$781F` at (7,4) (four species names of group 5 at column 9 of rows 5/7/9/11, `P` at column 18 for a party monster, page digit and `$E7` at columns 17-18 of row 12) and the YES/NO window `$79ED` at (0,8). The list names species even for eggs. After the YES and the fee (state `$0D`) the ROM shows the standard `$07:$01` INFO page for the egg (`$6653`, `C8EC` = 1) before the report texts; the harness stalls on the later texts unless the typewriter is skipped after the questions (`eggint` scenario).
