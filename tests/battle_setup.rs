//! Battle setup and write-back rules of bank `$51`.
mod common;
use dwm_port::game::*;

#[test]
fn poison_and_curse_outlast_a_battle_and_other_ailments_do_not() {
    // `$51:$4AF0` stores poison (any kind) and curse; `$4769` restores them.
    let mut m = PartyMonster::from_enemy(1);
    m.ailments = Ailments(Ailments::POISON_AIR | Ailments::CURSED | Ailments::PARALYZED);
    m.reset_battle();
    assert!(m.ailments.has(Ailments::POISON));
    assert!(!m.ailments.has(Ailments::POISON_AIR));
    assert!(m.ailments.has(Ailments::CURSED));
    assert!(!m.ailments.has(Ailments::PARALYZED));
    let mut clean = PartyMonster::from_enemy(1);
    clean.ailments = Ailments(Ailments::ASLEEP | Ailments::CONFUSED);
    clean.reset_battle();
    assert!(clean.ailments.is_empty());
}
