//! Bank `$51` routine catalogue: where the cartridge's battle setup, write-back,
//! post-battle exchange and tilemap helpers land in the native port.
//!
//! The port keeps a battle's monsters as [`crate::game::PartyMonster`] values
//! (`Game::party`, the opponents in `battle.rs`) instead of the cartridge's
//! parallel RAM arrays (`DB93`-`DD5F`), and draws through `render.rs` instead of
//! uploading tiles and tilemap rows to VRAM. A routine that only moves data
//! between those arrays or into VRAM therefore has no code of its own; each line
//! below says which native item replaces it. "Unverified" marks a routine whose
//! behavior was read from the disassembly but not compared against the port.
//!
//! Setup and record copy (`$4000`-`$4CB3`)
//! - `$51:$40D1` copies the party's species (far `$01:$0107`) to `DA15`-`DA17`: `PartyMonster::species`.
//! - `$51:$4107` builds the battle screen, loading portraits to `$9000`/`$9240`/`$9480`: `render.rs`.
//! - `$51:$419F` loads the party's and opponents' names and tiles: `render.rs`, `PartyMonster::display_name`.
//! - `$51:$423E` runs `$4245` then `$4027` (the screen draw): `render.rs`.
//! - `$51:$43F4` packs a record's twelve 2-bit colours into palette bytes: `render.rs` palettes.
//! - `$51:$4452` counts the party (`DB74`) and, in link play, the second side (`DB75`): `Game::party.len()`.
//! - `$51:$44A9` and `$51:$44B2` load record `C` into battle slot `C`: `PartyMonster::from_enemy` and the party itself.
//! - `$51:$4627` loads opponent slot `C - 4` from the enemy row (far call to bank `$14`, entry 1): `PartyMonster::from_enemy`.
//! - `$51:$4669` and `$51:$4688` mirror a species into WRAM bank 2 (`DB00`) for the tile loader: none, render-only.
//! - `$51:$4692` and `$51:$469C` copy one or two record bytes into a slot array: struct fields of `PartyMonster`.
//! - `$51:$46AA` and `$51:$46FF` rebuild a slot's skill list `DC64` (id, group): `battle::available_skills`.
//! - `$51:$494C` rolls an opponent's `DB93` (1 with probability `$19`/`$80`/`$E6` of 256 by the species' ratio class, always 0 for class 0 with no draw), the flag `$14:$42E2` sets in a new record's byte +`$0C` (the female flag), and packs `DA42` into `DD28` (`$4404`): `Game::roll_opponent_flag`, stored per slot at `$F7F4`.
//! - `$51:$499F` runs `$4A00` on every standing slot whose `DB93` is 0 and, outside link play, turns an opponent's skill ids `$97`, `$19`, `$2A` into `$DB`, `$DA`, `$DC` (`$4A1F`/`$4A22`/`$4A25`); checked on the ROM in `tests/test_rom_skill_substitution.py`: `setup_skill_id` in `battle.rs` for Ahhh. `$19`/`$DA` share the handler `$52:$42D8` and `$DC` is `$2A` aimed at the caster (what `enemy_cast_ward` does), so those rewrites change nothing.
//! - `$51:$4A00` rewrites a male slot's skill id `$70` (Ahhh, a stun) as `$DD` (handler `$52:$4E6D`, a strike at half damage, 2 MP): `setup_skill_id`, `Game::confused_strike`; `tests/ahhh_strike.rs`.
//! - `$51:$4A96` is the write-back loop over the party (calls `$4AC0`, `$4AF0`, `$4B36`, `$4B50`, `$4B83`, `$4B96`): `Game::finish_battle`.
//! - `$51:$4B36` and `$51:$4B50` copy HP and MP back; `$4B70` clamps them to the maximum: the monster's own `hp`/`mp`.
//! - `$51:$4B83` copies two record bytes back (`DC23`): kept in the struct.
//! - `$51:$4B96` copies the four tendencies back unless the slot fell: `PartyMonster::tendencies` (always kept here).
//! - `$51:$4BE8` and `$51:$4C26` join and clear a slot mid-battle (the called monster): `Game::call_guest`, `dismiss_guest`.
//! - `$51:$4CA0` plays the effect `$50:$5110` when the joining slot's old `DB03` has bit 4 or 5 (the `DB03 & $30` states), before `$4C26` zeroes them: no native counterpart, it is an animation.
//! - `$51:$4CB3` numbers opponents that share a species (digit tile `$0B` + the count of earlier ones; none when the species is unique): `Game::opponent_name` in `formation.rs`, verified by reading both.
//!
//! Called monster and slot helpers (`$524A`-`$5569`)
//! - `$51:$524A` builds a called monster in the caller's slot 3 from fixed values: `Game::call_guest`.
//! - `$51:$5339` and `$51:$5355` store its species in `DB00` and keep bit 7 of `C1CD+n`: render-only.
//! - `$51:$537A` and `$51:$5384` are the jump table and states of a monster joining mid-battle (`D9F1`): `Game::call_guest`.
//! - `$51:$5400` queues the entry sound/effect (`$58:$01`): `audio.rs`.
//! - `$51:$547F` picks `DB88` or `DB89` by link side: single-side port, none.
//! - `$51:$548C` clears the `DA33` block (43 bytes): `PartyMonster::reset_battle`.
//! - `$51:$54F6` loads a party portrait's name tiles: `render.rs`.
//! - `$51:$5507` fills `DA0A`-`DA11` with `$FF` (the opponent list): `Vec` of opponents.
//! - `$51:$5569` draws the portrait for the `C0DC` list: `render.rs`.
//!
//! Experience, level-up and the INFO screen (`$55A0`-`$5B1C`)
//! - `$51:$55A0` starts a member's experience award, skipping level 99: `PartyMonster::grant_experience`.
//! - `$51:$5602` prints the "grew to level" line: `Game::grant_experience` text.
//! - `$51:$5638` marks the stats that sit at their caps (`$03E7`, `$01FF`, `$00FF`) before the gains page: `STAT_CAPS`.
//! - `$51:$57BA`, `$57C4`, `$57CE`, `$57D8` and `$57E2` wait for the text window then advance `D9F4`: the message scene.
//! - `$51:$57E7` leaves the join list when it holds fewer than nine monsters: `JoinStage::Release`.
//! - `$51:$580D` compacts the party list `C0D8` (drops `$FF`): `Game::normalize_roster`.
//! - `$51:$583F` redraws the INFO screen after a page change: `JoinStage::Info`, `render.rs`.
//! - `$51:$5867`, `$58A9`, `$58F3`, `$590D`, `$592A` draw INFO's name, stats and skill tiles: `render.rs`.
//! - `$51:$5987`, `$59E3`, `$5A1A`, `$5A53`, `$5ABC` step INFO's pages and exit: `Game::answer_join` (`JoinStage::Info`).
//! - `$51:$5B1C` copies the 8 name bytes of `C0D8` into the record (`CAEA`): `PartyMonster::nickname`.
//!
//! Join, release and swap exchange (`$5C81`-`$6A7E`, state `D9F4`)
//! - `$51:$5C81` opens the exchange, loading its window tiles: `Game::offer_join`.
//! - `$51:$5D4D`, `$5DEA` and `$5E4D` ask, handle the answer, and start the name/quest question: `JoinStage::Ask`, `Name`, `Quest`.
//! - `$51:$5F07`, `$5FA8`, `$5FBB`, `$5FEC`, `$6020`, `$605B`, `$609F`, `$60B9` draw the release list rows: `Game::join_choices`.
//! - `$51:$61BD` and `$61C2` advance the state after a draw: `JoinStage` transitions in `answer_join`.
//! - `$51:$61CF` draws the Release/INFO box: `Game::join_menu`.
//! - `$51:$6353` and `$6380` run the Release/INFO choice: `JoinStage::ReleaseMenu`.
//! - `$51:$63C2` prints the release question for the chosen monster: `Game::join_prompt`.
//! - `$51:$63E8` counts the farm records in `CAC1`: `Game::reserve`.
//! - `$51:$6401` and `$643C` check for a free party slot and show the swap list: `JoinStage::Swap`.
//! - `$51:$646C`, `$6482`, `$6499`, `$64D9` draw the swap list: `Game::join_choices`.
//! - `$51:$6531`, `$6567`, `$6574` take the chosen farm monster and draw its box: `JoinStage::SwapMenu`.
//! - `$51:$6789`, `$67A6`, `$67B6`, `$67C3` finish the exchange and return to the field: `Game::answer_join`.
//! - `$51:$687E` saves the menu bytes (`$6903`), runs the naming screen (`$09` entry 1, `naming.rs`) and, once it ends, rebuilds the join screen and enters state `$0E`: `JoinStage::Name` then `JoinStage::Quest` in `Game::answer_join`.
//! - `$51:$6903` swaps eight bytes `C8DA` with `C876`: menu-state save, none.
//! - `$51:$6915` appends a gender sign to a name (`$A7` + sex): `render.rs` name draw.
//! - `$51:$6928` copies a `$95`-byte farm record from `D665` into the roster: `Game::reserve`.
//! - `$51:$6943` requests a portrait draw (`C81E`-`C821`, far `$17:$1706`): `render.rs`.
//! - `$51:$69AA` and `$69D4` place an enemy's portrait and palette (`$DC3C` species): `render.rs`.
//! - `$51:$6A0D` and `$6A7E` run `$50:$5004` for each of the three party slots: `render.rs` party draw.
//! - `$51:$6A67` loads one species' tiles from `$2B:$9F + 2n`: `render.rs`.
//!
//! Tilemap and window primitives (`$7247`-`$7A5B`), replaced by `render.rs` and `text_window.rs`
//! - `$51:$7247`, `$7256`, `$726A`, `$7273` address a tilemap cell in the `C500` shadow map.
//! - `$51:$72CC`, `$736A`, `$738E` draw a window from its table and copy the shadow map to VRAM.
//! - `$51:$73A3` and `$73DC` draw a tile strip and a name (`$0C80` into `C180`).
//! - `$51:$742A` and `$7439` clear the shadow map and `$9800` to tile `$E0`.
//! - `$51:$744A`, `$7524`, `$7529`, `$758C`, `$75C5`, `$75E7` run a cursor menu over a table: `Game::move_join_cursor`.
//! - `$51:$7628`, `$7672`, `$768A`, `$7697`, `$76A7` draw the party status panel (`$775B` table, three rows).
//! - `$51:$78E2`, `$78F8`, `$7906` look up a panel cell, colour byte and offset table.
//! - `$51:$7929` and `$7A5B` fill one slot's panel entry (name, HP and MP bars, status icon).
//! - `$51:$79C9` stores a byte and returns; `$51:$79CB` copies the shadow map to VRAM bank 1 for the colours.
//! - `$51:$7A0A` and `$7A0E` choose the name row for slot `n` and print it.
