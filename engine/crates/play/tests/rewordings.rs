//! The list of deliberate rewordings (ruling R70): what a rule accepts and what it refuses.

use optcg_play::rewordings::{Rule, reworded};

#[test]
fn a_rule_accepts_its_old_and_new_forms_with_equal_values() {
    let rule = Rule::new(
        "{n} DON!! given to you cards went back.",
        &["{n} DON!! on your cards went back."],
    );
    assert!(rule.accepts(
        "2 DON!! given to you cards went back.",
        "2 DON!! on your cards went back."
    ));
    let moved = Rule::new(
        "You moved {card} from the deck to the deck.",
        &["You put {card} at the bottom of your deck.", "You put {card} on top of your deck."],
    );
    assert!(moved.accepts(
        "You moved Mr. 3 (Galdino) from the deck to the deck.",
        "You put Mr. 3 (Galdino) at the bottom of your deck."
    ));
    assert!(moved.accepts(
        "You moved Mr. 3 (Galdino) from the deck to the deck.",
        "You put Mr. 3 (Galdino) on top of your deck."
    ), "the old line didn't say where, so either new form may follow it");
}

#[test]
fn a_rule_refuses_unequal_values_other_cards_and_other_shapes() {
    let rule = Rule::new(
        "{n} DON!! given to you cards went back.",
        &["{n} DON!! on your cards went back."],
    );
    assert!(!rule.accepts(
        "2 DON!! given to you cards went back.",
        "3 DON!! on your cards went back."
    ), "another number");
    assert!(!rule.accepts(
        "two DON!! given to you cards went back.",
        "two DON!! on your cards went back."
    ), "a count is digits");
    assert!(!rule.accepts(
        "2 DON!! given to you cards went back.",
        "2 DON!! on your opponent's cards went back."
    ), "another shape");
    assert!(!rule.accepts(
        "2 DON!! on your cards went back.",
        "2 DON!! on your cards went back."
    ), "the old form is the saved one only");
    assert!(!rule.accepts(
        "2 DON!! given to you cards went back. And more.",
        "2 DON!! on your cards went back. And more."
    ), "the whole line must match");

    let moved = Rule::new(
        "You moved {card} from the deck to the deck.",
        &["You put {card} at the bottom of your deck."],
    );
    assert!(!moved.accepts(
        "You moved Buggy from the deck to the deck.",
        "You put Alvida at the bottom of your deck."
    ), "another card");
    assert!(!moved.accepts(
        "You moved Buggy from the deck to the hand.",
        "You put Buggy at the bottom of your deck."
    ), "another event");
    assert!(!moved.accepts(
        "You moved  from the deck to the deck.",
        "You put  at the bottom of your deck."
    ), "a placeholder stands for something");
}

#[test]
fn a_placeholder_only_in_the_new_pattern_stands_for_anything_of_its_kind() {
    let rule = Rule::new(
        "You: Done choosing",
        &["{name}'s effect: no card can be chosen."],
    );
    assert!(rule.accepts("You: Done choosing", "Mr. 3 (Galdino)'s effect: no card can be chosen."));
    assert!(!rule.accepts("You: Done choosing", "'s effect: no card can be chosen."));
    let power = Rule::new("Bot: Choose {card}", &["Bot: Give {card} {power} power"]);
    assert!(power.accepts("Bot: Choose Buckin", "Bot: Give Buckin +2000 power"));
    assert!(power.accepts("Bot: Choose Buckin", "Bot: Give Buckin \u{2212}3000 power"));
    assert!(!power.accepts("Bot: Choose Buckin", "Bot: Give Buckin lots power"));
}

#[test]
fn the_list_covers_the_mulligan_words() {
    assert!(reworded("You kept their opening hand.", "You kept your opening hand."));
    assert!(reworded("You redrew their opening hand.", "You redrew your opening hand."));
    assert!(!reworded("You kept their opening hand.", "You redrew your opening hand."));
    assert!(!reworded("You kept their opening hand.", "Your opponent kept their opening hand."));
    assert!(!reworded(
        "Your opponent kept their opening hand.",
        "Your opponent kept their opening hand. "
    ));
}

#[test]
fn the_list_covers_put_backs_for_either_seat() {
    for place in ["at the bottom of your deck", "on top of your deck", "back in your deck"] {
        assert!(reworded(
            "You moved Buggy from the deck to the deck.",
            &format!("You put Buggy {place}.")
        ));
    }
    assert!(reworded(
        "Your opponent moved a card from the deck to the deck.",
        "Your opponent put a card at the bottom of their deck."
    ));
    assert!(!reworded(
        "Your opponent moved a card from the deck to the deck.",
        "You put a card at the bottom of your deck."
    ), "the other seat");
    assert!(!reworded(
        "You moved Buggy from the deck to the deck.",
        "You put Alvida at the bottom of your deck."
    ), "another card");
    assert!(!reworded(
        "You moved Buggy from the deck to the hand.",
        "You put Buggy at the bottom of your deck."
    ), "another event");
}

#[test]
fn the_list_covers_returning_don_and_the_choice_words() {
    assert!(reworded(
        "3 DON!! given to your opponent cards went back to the cost area, rested.",
        "3 DON!! on your opponent's cards went back to the cost area, rested."
    ));
    assert!(reworded(
        "1 DON!! given to you cards went back to the cost area, rested.",
        "1 DON!! on your cards went back to the cost area, rested."
    ));
    assert!(!reworded(
        "1 DON!! given to you cards went back to the cost area, rested.",
        "2 DON!! on your cards went back to the cost area, rested."
    ));
    assert!(!reworded(
        "1 DON!! given to you cards went back to the cost area, rested.",
        "1 DON!! on your opponent's cards went back to the cost area, rested."
    ));
    assert!(reworded("Bot: Redraw 5 cards (once)", "Bot: Mulligan"));
    assert!(reworded("You: Redraw 5 cards (once)", "You: Mulligan"));
    assert!(reworded(
        "Bot: Choose ButtonChoiceType.ConfirmRevealedCard",
        "Bot: Confirm the reveal"
    ));
    assert!(!reworded(
        "Bot: Choose ButtonChoiceType.ConfirmRevealedCard",
        "Bot: Take the top Life card"
    ));
    assert!(reworded("You: Choose Dracule Mihawk", "You: Add Dracule Mihawk to your hand"));
    assert!(reworded("You: Choose Cross Guild", "You: Trash Cross Guild"));
    assert!(reworded("You: Choose Stussy", "You: Negate Stussy's effects"));
    assert!(!reworded("You: Choose Cross Guild", "You: Trash Buggy"), "another card");
    assert!(!reworded("You: Choose Cross Guild", "Bot: Trash Cross Guild"), "the other chooser");
    assert!(reworded("You: Don't block", "You have no Blocker that can block."));
    assert!(reworded(
        "You: Done choosing",
        "Crocodile & Mihawk's effect: no card can be chosen."
    ));
    assert!(!reworded("You: Keep this hand", "You: Mulligan"), "keeping isn't redrawing");
}

/// The words of the board's skips (R73): a "no" and the first of waiting effects it ordered itself.
#[test]
fn the_list_covers_the_boards_skips() {
    let skip = "Yamato's effect wasn't used again: it would change nothing.";
    assert!(reworded("You: Don't use it", skip));
    let first = "Yamato's effect goes first: the order doesn't matter, none would be used again.";
    assert!(reworded("You: Resolve Yamato's effect first", first));
    assert!(!reworded("You: Resolve Burgess's effect first", first), "another card");
    assert!(!reworded("You: Don't use it", first), "a no isn't an order");
}

/// A placeholder the old pattern has and a new one lacks would never be compared, so such a rule
/// is a mistake and is refused when it is made.
#[test]
#[should_panic(expected = "{card}")]
fn a_rule_whose_new_form_drops_an_old_placeholder_is_refused() {
    Rule::new(
        "You moved {card} from the deck to the deck.",
        &["You put a card at the bottom of your deck."],
    );
}
