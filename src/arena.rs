//! Arena registration $09:$5B64 and authored match setup $04:$5D5B.
#![forbid(unsafe_code)]
use crate::{data::*, game::*, input::*};
pub const CLASS_NAMES: [&str; 8] = ["G", "F", "E", "D", "C", "B", "A", "S"];
impl Game {
    pub fn arena_battle(&self) -> bool {
        self.story.get(0xf770) != 0
    }
    pub fn arena_classes(&self) -> Vec<usize> {
        let cleared = usize::from(self.story.get(0xcab4)).min(8);
        let last = if cleared < 4 { 3 } else { 7 };
        (cleared..=last).collect()
    }
    pub fn open_arena(&mut self) {
        self.story.set(0xfff1, 4);
        self.story.set(
            0xf780,
            self.arena_classes().first().copied().unwrap_or(7) as u8,
        );
        self.story.set(0xf781, 0);
        // The script's text base (`$FF04 4 $710`, bank 13 `$47FE`) lives at `C8F0`.
        self.story.set(0xc8f0, 0x10);
        self.story.set(0xc8f1, 0x07);
        self.status.clear();
        self.scene = Scene::Arena;
        self.return_scene = Scene::Farm;
    }
    fn arena_text(&mut self, offset: u16) {
        let base = u16::from(self.story.get(0xc8f0)) | u16::from(self.story.get(0xc8f1)) << 8;
        self.story_say(usize::from(base + offset));
    }
    /// The answer to `$5E0A`'s question once its text and YES/NO window have closed:
    /// YES (`C83C` = 0) takes the fee (`$2424`) and enters the class (`D9CE`, `$5E99`); NO or B
    /// redraws the page and prints text +1 (`$5E40`).
    pub fn tick_arena(&mut self) {
        if self.scene != Scene::Arena
            || !matches!(self.story.get(0xf781), 2 | 3)
            || !self.story.pages.is_empty()
        {
            return;
        }
        let notice = self.story.get(0xf781) == 3;
        self.story.set(0xf781, 0);
        if notice {
            self.arena_text(1);
            return;
        }
        if self.story.get(0xc83c) != 0 {
            self.arena_text(1);
            return;
        }
        let current = usize::from(self.story.get(0xf780));
        let fee = u32::from(ROM_ARENA_FEES[current]);
        self.set_gold(self.gold().saturating_sub(fee));
        self.story.set(0xd9ce, current as u8);
        self.story.set(0xd9cd, 0);
        self.story.set(0xfff1, 0);
        self.scene = Scene::Farm;
        self.save_game();
    }
    pub fn arena_input(&mut self, key: i32) {
        // `$5C43`-`$5D33`: the page waits while a text prints (state 8 returns to the cursor).
        if !self.story.pages.is_empty() || self.story.get(0xf781) >= 2 {
            return;
        }
        let classes = self.arena_classes();
        if matches!(key, 27 | 120) {
            self.story.set(0xd9cd, 255);
            self.story.set(0xfff1, 0);
            self.scene = Scene::Farm;
            self.save_game();
            return;
        }
        if classes.is_empty() {
            return;
        }
        let current = usize::from(self.story.get(0xf780));
        if matches!(key, UP | 119 | DOWN | 115) {
            // `$5B64`: the cursor wraps over the page's four rows, cleared classes included
            // (`tests/rom_screens.rs`); only an uncleared class can be chosen.
            let first = if current < 4 { 0 } else { 4 };
            let row = current.saturating_sub(first) % 4;
            let row = if matches!(key, UP | 119) {
                row + 3
            } else {
                row + 1
            } % 4;
            self.story.set(0xf780, (first + row) as u8);
            self.status.clear();
        } else if matches!(key, 13 | 32 | 122) {
            let cleared = usize::from(self.story.get(0xcab4)).min(8);
            // `$5D6F`/`$5DD5`: a cleared class (star) says text +6, a fee above the purse text
            // +5; both set state 8, which prints text +1 once the text is done (`$5EB6`).
            let notice = if current < cleared {
                Some(6)
            } else if self.gold() < u32::from(ROM_ARENA_FEES[current]) {
                Some(5)
            } else {
                None
            };
            if let Some(offset) = notice {
                self.arena_text(offset);
                self.story.set(0xf781, 3);
            } else {
                // `$5DFA`: the class letter goes to `C180`; text +4 asks, then YES/NO.
                self.set_subject_text(0xc180, CLASS_NAMES[current]);
                self.arena_text(4);
                self.story.choice = true;
                self.story.answer = 0;
                self.story.set(0xf781, 2);
            }
        }
        self.save_game();
    }
    pub fn arena_enemies(&self) -> [usize; 3] {
        if self.story.get(0xd9ce) == 9 {
            return [481, 482, 483];
        }
        let class = usize::from(self.story.get(0xd9ce)).min(8);
        // $1F is called after the last match too; no fourth roster is needed.
        let round = usize::from(self.story.get(0xd9cd)).min(2);
        let first = 224 + class * 9 + round * 3;
        [first, first + 1, first + 2]
    }
    /// `$50:$66D3`, after an arena battle (`$643D`, `D999` 0 or 1): the
    /// next match's team `$E0` + 3 × (class × 3 + match) (`DA03`-`DA08`,
    /// `DA02` = 2), its master `D7CA` from `$6778` (the same words as bank
    /// bank `$04`'s `$5E22`, which the port reads; `$04:$5E10` maps enemy id to `DA18 + $10`) and `$6766`'s species + `$10`
    /// for the field sprites (`D7CC`-`D7D1`, here the aliases at `$F790`).
    pub fn setup_arena_actors(&mut self) {
        let class = usize::from(self.story.get(0xd9ce)).min(9);
        let round = usize::from(self.story.get(0xd9cd)).min(2);
        let master = ROM_ARENA_MASTERS[class * 3 + round].to_le_bytes();
        self.story.set(0xd7ca, master[0]);
        self.story.set(0xd7cb, master[1]);
        let team = self.arena_enemies();
        for (i, id) in team.into_iter().enumerate() {
            // The field aliases E4..E6 are the opposing monster slots.
            self.story.set(0xf790 + i as u16 * 2, id as u8);
            self.story.set(0xf791 + i as u16 * 2, (id >> 8) as u8);
        }
    }
    pub fn start_arena_match(&mut self) {
        let class = usize::from(self.story.get(0xd9ce)).min(9);
        let round = usize::from(self.story.get(0xd9cd).saturating_sub(1)).min(2);
        let first = 224 + class.min(8) * 9 + round * 3;
        let team = if class == 9 {
            [481, 482, 483]
        } else {
            [first, first + 1, first + 2]
        };
        self.start_formation(&team);
        // `$51:$4769` restores no poison or curse in an arena match
        // (`DB73` = 2); `$4AF0` then writes the clean state back.
        for m in &mut self.party {
            m.ailments
                .clear(Ailments::POISON | Ailments::POISON_AIR | Ailments::CURSED);
        }
        self.story.set(0xf770, 1);
        self.story.services = true;
    }
    /// `$50:$6435`-`$64DF`: in the arena hall (`C968` = `$5D`) the battle's
    /// end loads the next team (`$66D3`) while `D999` is 0 or 1. A loss
    /// (`DB55` = 1) at `D999` = 0 sets `D9CD` = `$FF` and warps to map 6
    /// (`C96C`-`C972`); at `D999` 1 or 2 (the story's arena run, 2 after
    /// its third match) it sets `D92B` = 8 and warps to map 0 (`$64AF`).
    pub fn finish_arena_match(&mut self, won: bool, result: &mut String) {
        self.story.set(0xf770, 0);
        self.story.services = false;
        self.story.set(0xc88b, u8::from(won));
        if won {
            result.push_str(" Your team wins the match!");
            self.visit_rom_room(93, 7, 5);
            self.setup_arena_actors();
        } else {
            result.push_str(" Your team withdraws from the tournament.");
            self.story.set(0xd9cd, 255);
            self.visit_rom_room(6, 14, 4);
        }
        self.story
            .memory
            .retain(|&a, _| !(0xf700..0xf770).contains(&a));
        self.scene = Scene::Message;
        self.return_scene = Scene::Farm;
        self.save_game();
    }
    /// ITEM and RUN in an arena match (`$DB73` = 2). `$50:$4FE2` refuses
    /// items (`$F4`). `$571E` asks "Give up the battle?" (page 2 line 5,
    /// YES/NO window `$7213` with the cursor on NO) in the arena hall,
    /// room `$5D`, and anywhere else refuses with `$F5`. Returns whether
    /// the command was handled here.
    pub fn arena_command(&mut self) -> bool {
        if !self.arena_battle() || self.resolving_round {
            return false;
        }
        let refusal = match self.menu_choice {
            2 => 0xf4,
            3 if self.rom_room == Some(0x5d) => {
                self.give_up = Some(false);
                return true;
            }
            3 => 0xf5,
            _ => return false,
        };
        self.battle_message = crate::battle::rom_text(refusal, "", "", "");
        self.scene = Scene::Message;
        self.return_scene = Scene::Battle;
        true
    }
    /// `$50:$583B`: YES prints page 2 line 6 with the master's name
    /// (`$CA42`), plays `$6D` and ends the match as a withdrawal; NO or B
    /// return to the grid on FIGHT (`$5895`).
    pub fn answer_give_up(&mut self, yes: bool) {
        self.give_up = None;
        if !yes {
            self.menu_choice = 0;
            return;
        }
        self.play_sound(0x6d);
        let text = crate::battle::fill_text(BATTLE_TEXT_2[6], &self.hero_text("{HERO}"), "", "");
        self.finish_arena_match(false, &mut String::new());
        self.battle_message = text;
    }
}
