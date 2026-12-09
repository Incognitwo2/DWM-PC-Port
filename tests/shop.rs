mod common;
use common::*;
use dwm_port::{game::*, input::*};

/// Types the shop's prompt out: it stays up while the lists take keys (`$09:$45F3`).
fn close_text(g: &mut Game) {
    for _ in 0..100 {
        if g.story.pages.is_empty() || g.story.dialogue_ready() {
            return;
        }
        open_text_window(g);
        g.story.set(0xf502, 200);
        g.tick_text_window();
    }
    panic!("text stalled");
}
fn merchant() -> (Game, TestDir) {
    let (mut g, dir) = new_game();
    g.story.enabled = true;
    g.visit_rom_room(2, 5, 4);
    g.story.active = false;
    g.story.set(0xc850, 0);
    g.story.set(0xc856, 0);
    g.story.pages.clear();
    g.open_shop(0x680);
    (g, dir)
}

#[test]
fn the_list_pages_by_four_and_up_down_stay_on_the_page() {
    let (mut g, _dir) = merchant();
    assert_eq!(g.shop_stock().len(), 8);
    g.handle_key(13); // BUY
    close_text(&mut g);
    assert_eq!(g.shop_cursor(), 0);
    g.handle_key(UP);
    assert_eq!(g.shop_cursor(), 3, "up wraps within the first page");
    g.handle_key(RIGHT);
    assert_eq!(g.shop_cursor(), 7, "the row is kept on the next page");
    g.handle_key(DOWN);
    assert_eq!(g.shop_cursor(), 4);
    g.handle_key(LEFT);
    assert_eq!(g.shop_cursor(), 0);
    g.handle_key(LEFT);
    assert_eq!(g.shop_cursor(), 4, "pages wrap");
}

#[test]
fn quantities_are_entered_digit_by_digit_up_to_the_limit() {
    let (mut g, _dir) = merchant();
    g.handle_key(13);
    close_text(&mut g);
    g.handle_key(13);
    close_text(&mut g);
    assert_eq!((g.shop_quantity(), g.shop_digit()), (1, 1));
    // Units: 1 → 0 rolls to 9 rather than a zero total.
    g.handle_key(DOWN);
    assert_eq!(g.shop_quantity(), 9);
    g.handle_key(UP);
    assert_eq!(
        g.shop_quantity(),
        1,
        "9 + 1 wraps to a zero total, which `$43AA` makes 1"
    );
    // Tens: 1 → 11 → 21, capped at 20.
    g.handle_key(LEFT);
    assert_eq!(g.shop_digit(), 0);
    g.handle_key(UP);
    assert_eq!(g.shop_quantity(), 11);
    g.handle_key(UP);
    assert_eq!(g.shop_quantity(), 20);
    // Rolling the tens down to a zero total gives 1 again, and 1 can be confirmed.
    g.handle_key(DOWN);
    g.handle_key(DOWN);
    assert_eq!(g.shop_quantity(), 1);
    g.handle_key(13);
    assert_eq!(g.shop_phase(), 3);
}
