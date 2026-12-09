//! GreatTree shop service: $09:$45F3, stock $476B and transactions $4993/$4A6A.
#![forbid(unsafe_code)]
use crate::{data::*, game::*, input::*};
const PHASE: u16 = 0xf200;
const MENU: u16 = 0xf201;
const CURSOR: u16 = 0xf202;
const QUANTITY: u16 = 0xf203;
const SELL: u16 = 0xf204;
const ITEM: u16 = 0xf206;
/// `$C8DC`: the quantity digit being edited (0 tens, 1 units).
const DIGIT: u16 = 0xf207;
/// A deal's result text is typing; the list's prompt is printed when it is done (`$09:$4ACA`).
const AFTER: u16 = 0xf208;
/// `$09:$47CD`/`$480A`: four items per page (`$C8E3` page, `$C8E2` row).
pub const SHOP_PAGE: usize = 4;
impl Game {
    pub fn gold(&self) -> u32 {
        (0..3)
            .map(|i| u32::from(self.story.get(0xca4b + i)) << (i * 8))
            .sum()
    }
    pub fn set_gold(&mut self, amount: u32) {
        let amount = amount.min(99999);
        for i in 0..3 {
            self.story.set(0xca4b + i, (amount >> (i * 8)) as u8);
        }
    }
    pub fn shop_phase(&self) -> u8 {
        self.story.get(PHASE)
    }
    pub fn shop_cursor(&self) -> usize {
        usize::from(
            self.story
                .get(if self.shop_phase() == 0 { MENU } else { CURSOR }),
        )
    }
    pub fn shop_quantity(&self) -> usize {
        usize::from(self.story.get(QUANTITY))
    }
    pub fn shop_selling(&self) -> bool {
        self.story.get(SELL) != 0
    }
    pub fn shop_digit(&self) -> usize {
        usize::from(self.story.get(DIGIT).min(1))
    }
    /// The quantity limit: 20 when buying (`$494C` `c = $14`), the number
    /// held when selling (`$4D4C`).
    pub fn shop_max_quantity(&self) -> usize {
        if self.shop_selling() {
            self.bag
                .iter()
                .filter(|&&id| id == self.shop_item())
                .count()
        } else {
            20
        }
    }
    pub fn shop_item(&self) -> usize {
        usize::from(self.story.get(ITEM))
    }
    pub fn shop_stock(&self) -> Vec<usize> {
        if self.shop_selling() {
            let mut stock = self.bag.clone();
            stock.sort_unstable();
            stock.dedup();
            stock
        } else {
            let screen = self.story.screen;
            let index = if self.rom_room == Some(0x50) {
                4
            } else {
                // `$09:$472B`: screens 0, 2 and 4 have their own stock; every other screen ends
                // on the last table (`$4784`, the one screen 5 names).
                match screen {
                    0 => 0,
                    2 => 1,
                    4 => 2,
                    _ => 3,
                }
            };
            ROM_SHOP_STOCK[index].to_vec()
        }
    }
    pub fn shop_unit_price(&self, item: usize) -> u32 {
        let price = ITEMS[item].price.max(0) as u32;
        if !self.shop_selling() || self.rom_room == Some(0x50) {
            price
        } else if matches!(item, 0x18..=0x1c | 0x25 | 0x27) {
            price / 10
        } else {
            price - price / 4
        }
    }
    pub fn open_shop(&mut self, text_base: u16) {
        self.story.set(0xc8f0, text_base as u8);
        self.story.set(0xc8f1, (text_base >> 8) as u8);
        self.story.set(0xfff1, 1);
        self.story.set(PHASE, 0);
        self.story.set(AFTER, 0);
        self.story.set(MENU, 0);
        self.story.set(QUANTITY, 1);
        self.scene = Scene::Shop;
        self.return_scene = Scene::Farm;
    }
    fn shop_text(&mut self, offset: u16) {
        let base = u16::from(self.story.get(0xc8f0)) | u16::from(self.story.get(0xc8f1)) << 8;
        self.story_say(usize::from(base + offset));
    }
    pub fn shop_input(&mut self, key: i32) {
        // A deal's result text (state `$0A`) takes no input until the list's prompt is back.
        if self.story.get(AFTER) != 0 {
            return;
        }
        let confirm = matches!(key, 13 | 32 | 122);
        let cancel = matches!(key, 27 | 120);
        let up = matches!(key, UP | 119);
        let down = matches!(key, DOWN | 115);
        let phase = self.shop_phase();
        if cancel {
            match phase {
                0 => {
                    self.scene = Scene::Farm;
                    self.story.set(0xfff1, 0);
                    self.story.set(0xc83c, 0);
                }
                // `$09:$4890`: B in the list says text 1 and goes back to the BUY/SELL window.
                1 => {
                    self.story.set(PHASE, 0);
                    self.shop_text(1);
                }
                // B at the quantity: the list's prompt again (text 4 buying, 10 selling).
                _ => {
                    self.story.set(PHASE, 1);
                    self.shop_text(if self.shop_selling() { 10 } else { 4 });
                }
            }
            self.save_game();
            return;
        }
        match phase {
            0 => {
                let mut choice = self.story.get(MENU);
                if up {
                    choice = (choice + 2) % 3;
                } else if down {
                    choice = (choice + 1) % 3;
                }
                self.story.set(MENU, choice);
                if confirm {
                    if choice == 2 {
                        self.scene = Scene::Farm;
                        self.story.set(0xfff1, 0);
                        return;
                    }
                    self.story.set(SELL, choice);
                    self.story.set(CURSOR, 0);
                    if self.shop_stock().is_empty() {
                        // `$09:$4B0C`: nothing to sell (text 11), then text 1 back at the window.
                        self.shop_text(11);
                        self.story.set(AFTER, 1);
                        return;
                    }
                    self.story.set(PHASE, 1);
                    self.shop_text(if choice == 0 { 3 } else { 10 });
                }
            }
            1 => {
                let stock = self.shop_stock();
                if stock.is_empty() {
                    self.story.set(PHASE, 0);
                    return;
                }
                // `$09:$4256`: up/down move within the page, left/right flip
                // pages (wrapping) and keep the row when the page has it.
                let cursor = self.shop_cursor().min(stock.len() - 1);
                let pages = stock.len().div_ceil(SHOP_PAGE);
                let (mut page, mut row) = (cursor / SHOP_PAGE, cursor % SHOP_PAGE);
                let rows = |page: usize| (stock.len() - page * SHOP_PAGE).min(SHOP_PAGE);
                if up {
                    row = (row + rows(page) - 1) % rows(page);
                } else if down {
                    row = (row + 1) % rows(page);
                } else if matches!(key, LEFT | 97) {
                    page = (page + pages - 1) % pages;
                    row = row.min(rows(page) - 1);
                } else if matches!(key, RIGHT | 100) {
                    page = (page + 1) % pages;
                    row = row.min(rows(page) - 1);
                }
                let cursor = page * SHOP_PAGE + row;
                self.story.set(CURSOR, cursor as u8);
                if confirm {
                    self.story.set(ITEM, stock[cursor] as u8);
                    self.story.set(QUANTITY, 1);
                    self.story.set(DIGIT, 1);
                    self.story.set(PHASE, 2);
                    self.shop_text(if self.shop_selling() { 12 } else { 5 });
                }
            }
            2 => {
                // `$09:$434A`: two digits; left/right pick one, up/down roll it
                // (`$43FE`/`$43B7`), then the total is capped at the limit.
                let max = self.shop_max_quantity();
                let mut quantity = self.shop_quantity().min(max);
                let digit = self.shop_digit();
                if matches!(key, LEFT | 97 | RIGHT | 100) {
                    self.story.set(DIGIT, (digit ^ 1) as u8);
                } else if up || down {
                    let mut digits = [quantity / 10 % 10, quantity % 10];
                    digits[digit] = if up {
                        (digits[digit] + 1) % 10
                    } else {
                        (digits[digit] + 9) % 10
                    };
                    quantity = digits[0] * 10 + digits[1];
                    // `$43DF`: rolling the units down to a zero total gives 9.
                    if down && quantity == 0 && digit != 0 {
                        quantity = 9;
                    }
                    quantity = quantity.min(max);
                }
                // `$43AA`: a zero total becomes 1 on the spot.
                quantity = quantity.max(1);
                self.story.set(QUANTITY, quantity as u8);
                if confirm {
                    self.story.set(PHASE, 3);
                    // Text `$686` (buy) / `$68D` (sell): "{quantity} X {item}\nis {price}G." (the text's slots 16, 0 and 32 read `C190`,
                    // `C180` and `C1A0`), then the YES/NO box.
                    let item = ITEMS[self.shop_item()].name;
                    let price = self.shop_unit_price(self.shop_item()) * quantity as u32;
                    self.set_subject_text(0xc180, item);
                    self.set_subject_text(0xc190, &quantity.to_string());
                    self.set_subject_text(0xc1a0, &price.to_string());
                    self.shop_text(if self.shop_selling() { 13 } else { 6 });
                    self.story.choice = true;
                }
            }
            _ => {}
        }
        self.save_game();
    }
    pub fn tick_shop(&mut self) {
        // `$09:$4ACA`: when the result text is typed the list starts over and says its prompt.
        let next = self.story.get(AFTER);
        if next != 0 {
            if self.story.pages.is_empty() || self.story.dialogue_ready() {
                self.story.set(AFTER, 0);
                if next == 11 {
                    self.story.set(AFTER, 1);
                    self.story.set(PHASE, 0);
                }
                self.shop_text(u16::from(next));
            }
            return;
        }
        if self.shop_phase() != 3 || !self.story.pages.is_empty() {
            return;
        }
        if self.story.get(0xc83c) != 0 {
            // NO (or B): the quantity again.
            self.story.set(PHASE, 2);
            self.shop_text(if self.shop_selling() { 12 } else { 5 });
            return;
        }
        let item = self.shop_item();
        let quantity = self.shop_quantity();
        if quantity == 0 || !(1..ITEMS.len()).contains(&item) {
            self.story.set(PHASE, 2);
            return;
        }
        let total = self.shop_unit_price(item) * quantity as u32;
        let selling = self.shop_selling();
        let result = if selling {
            if self.bag.iter().filter(|&&id| id == item).count() < quantity {
                self.story.set(PHASE, 2);
                return;
            }
            if self.gold() + total > 99999 {
                14
            } else {
                for _ in 0..quantity {
                    if let Some(i) = self.bag.iter().position(|&id| id == item) {
                        self.bag.remove(i);
                    }
                }
                self.set_gold(self.gold() + total);
                15
            }
        } else if self.gold() < total {
            7
        } else if self.bag.len() + quantity > 20 {
            8
        } else {
            self.set_gold(self.gold() - total);
            self.bag.extend(std::iter::repeat_n(item, quantity));
            9
        };
        // `$09:$4ACA`: every outcome ends in state 0 (the list starts over at its first row).
        self.story.set(PHASE, 1);
        self.story.set(CURSOR, 0);
        self.shop_text(result);
        self.story.set(
            AFTER,
            match (selling, self.shop_stock().is_empty()) {
                (true, true) => 11,
                (true, false) => 10,
                _ => 3,
            } as u8,
        );
        self.save_game();
    }
}
