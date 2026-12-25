//! Which settings of a step count as the step acting, and which never do.

use optcg_cards::v3;
use optcg_core::effects::order::{ACTS, FLAG_ORDER, NEVER_ACTS, can_act};

#[test]
fn every_setting_of_the_flags_counts_or_never_counts() {
    let never: Vec<&str> = NEVER_ACTS.iter().map(|n| n.name).collect();
    for name in FLAG_ORDER {
        assert!(
            ACTS.contains(name) != never.contains(name),
            "{name} must be in exactly one of ACTS and NEVER_ACTS"
        );
    }
    for name in ACTS {
        assert!(FLAG_ORDER.contains(name), "{name} is not a setting of FLAGS");
    }
    assert!(NEVER_ACTS.iter().all(|n| n.reason.len() > 10), "each setting that never counts says why");
}

#[test]
fn a_step_of_only_a_price_a_clean_up_or_a_choice_could_never_act() {
    let only = |f: fn(&mut v3::Effect)| {
        let mut e = v3::Effect::default();
        f(&mut e);
        e
    };
    assert!(!can_act(&v3::Effect::default()));
    assert!(!can_act(&only(|e| e.don_tap = 2)));
    assert!(!can_act(&only(|e| e.rest_self = true)));
    assert!(!can_act(&only(|e| e.clean_up_top_deck = true)));
    assert!(!can_act(&only(|e| e.top_deck_to_deck_bottom = true)));
    assert!(!can_act(&only(|e| e.choices.push(v3::Choice::default()))));
    assert!(can_act(&only(|e| e.draw_cards = 1)));
    assert!(can_act(&only(|e| e.blocker = true)), "a passive's setting is its effect");
    let mut paid_and_drew = only(|e| e.draw_cards = 1);
    paid_and_drew.don_tap = 1;
    assert!(can_act(&paid_and_drew));
}
