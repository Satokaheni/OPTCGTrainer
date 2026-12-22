//! `build_board` and `card_detail`: what the screen shows for one seat.

mod common;

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::bot::{RandomBot, play_out};
use optcg_core::testing::{Scenario, uid, vanilla_db};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::detail::card_detail;
use optcg_play::options::my_options;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character that is neither {Cross Guild} nor "Baroque Works".
const FILLER: &str = "OP02-060";

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

#[test]
fn fresh_game_board() {
    let g = common::fresh_game(P0, 1);
    for me in Seat::BOTH {
        let b = build_board(&g, me, false);
        for side in [&b.me, &b.opp] {
            assert_eq!(side.hand_count, 5);
            assert_eq!(side.deck_count, 45);
            assert_eq!(side.life_count, 0, "Life is dealt after the mulligans");
            assert_eq!(side.don_deck, 10);
        }
        assert_eq!(b.me.hand.len(), 5, "my own hand is listed card by card");
        assert!(b.opp.hand.is_empty(), "the bot's hand is only a count");
        assert!(b.status.contains("Keep or redraw"), "{}", b.status);
        assert!(b.hidden.is_none());
    }
    let first = build_board(&g, P0, false);
    assert!(first.my_decision);
    assert_eq!(
        first.status,
        "Turn 0 · Your turn · Keep or redraw · You decide"
    );
    let other = build_board(&g, P1, false);
    assert!(!other.my_decision);
    assert_eq!(
        other.status,
        "Turn 0 · The bot's turn · Keep or redraw · The bot decides"
    );
}

#[test]
fn battle_banner_names_both_cards() {
    let mut g = Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(3, P0)
        .field(P0, &["C1"])
        .hand(P1, &["K2"])
        .deck(P0, &["C1"; 3])
        .deck(P1, &["C1"; 3])
        .build();
    let attacker = uid(&g, P0, ZoneKind::Characters, "C1");
    let leader = g.zone(P1, ZoneKind::Leader)[0].0;

    assert!(build_board(&g, P0, false).battle.is_none());
    act(&mut g, Action::Attack(attacker));
    let b = build_board(&g, P0, false);
    assert_eq!(
        b.battle.expect("a battle").text,
        "Char 1 is choosing a target"
    );

    act(&mut g, Action::Pick(leader));
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::NoBlocker,
            choice: -1,
        },
    );
    let b = build_board(&g, P0, false);
    let battle = b.battle.expect("the Counter step is a battle");
    assert_eq!(battle.attacker, attacker);
    assert_eq!(battle.defender, Some(leader));
    assert!(battle.text.contains("Char 1") && battle.text.contains("Leader Two"));
    assert_eq!(battle.text, "Char 1 (2000) is attacking Leader Two (5000)");

    let counter = uid(&g, P1, ZoneKind::Hand, "K2");
    act(&mut g, Action::Pick(counter));
    let b = build_board(&g, P0, false);
    assert_eq!(
        b.battle.expect("still a battle").text,
        "Char 1 (2000) is attacking Leader Two (5000) · counters +2000"
    );
}

/// PRB02-015 Shiryu is K.O.'d in battle and its [On K.O.] asks which Character to K.O.: the battle is
/// over, so the board shows no battle, though the engine still names its two cards for the table.
#[test]
fn no_battle_is_shown_while_a_kod_cards_effect_asks() {
    let mut g = Scenario::new(real_db(), ["OP09-081", "OP17-039"])
        .turn(4, P1)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .life(P0, &[FILLER])
        .life(P1, &[FILLER])
        .rested_field(P0, &["PRB02-015"])
        .field(P1, &["OP01-065", FILLER])
        .build();
    let (vergo, shiryu) = (
        uid(&g, P1, ZoneKind::Characters, "OP01-065"),
        uid(&g, P0, ZoneKind::Characters, "PRB02-015"),
    );
    act(&mut g, Action::Attack(vergo));
    act(&mut g, Action::Pick(shiryu));
    assert!(build_board(&g, P0, false).battle.is_some(), "the attack is a battle");
    for kind in [ButtonKind::NoBlocker, ButtonKind::ResolveAttack] {
        act(&mut g, Action::Button { kind, choice: -1 });
    }
    assert!(g.battle_over() && g.attacker() == Some(vergo), "Shiryu's [On K.O.] is asking");
    for me in Seat::BOTH {
        assert!(build_board(&g, me, false).battle.is_none(), "{me:?}: the battle is over");
    }
}

#[test]
fn tray_shows_the_look() {
    let deck = [
        FILLER, "OP02-053", "OP16-056", "EB05-021", FILLER, FILLER, FILLER,
    ];
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .hand(P0, &["OP09-056"])
        .deck(P0, &deck)
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .build();
    assert!(build_board(&g, P0, false).tray.is_none());
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    act(&mut g, Action::Deploy(mr3));

    let b = build_board(&g, P0, false);
    let tray = b.tray.expect("the look is on the tray");
    assert_eq!(tray.title, "Cards you're looking at");
    assert_eq!(tray.cards.len(), 4);
    assert_eq!(
        b.resolving.map(|c| c.name),
        Some("Mr. 3 (Galdino)".to_owned()),
        "the effect's source is named"
    );

    let other = build_board(&g, P1, false);
    assert!(other.tray.is_none(), "the other seat sees no look");
    assert!(other.resolving.is_some(), "but it sees the card resolving");
}

/// The hidden test's 30 games reached a position like this one: the opponent's effect puts two of
/// my Characters at the bottom of my deck together, and I order them. The cards have left the
/// table, so the put-back row shows them. The engine places each one just above the others, as
/// they already sit at the bottom, and the row says they go to the bottom.
#[test]
fn my_characters_put_at_the_bottom_show_on_the_put_back_row() {
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(4, P1)
        .hand(P1, &["OP06-058"])
        .field(P0, &["ST25-002", "ST25-001"])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P1, 10, 0, 0)
        .build();
    let blade = uid(&g, P1, ZoneKind::Hand, "OP06-058");
    let cabaji = uid(&g, P0, ZoneKind::Characters, "ST25-002");
    let alvida = uid(&g, P0, ZoneKind::Characters, "ST25-001");
    act(
        &mut g,
        Action::Activate {
            card: blade,
            choice: 0,
        },
    );
    act(&mut g, Action::Pick(cabaji));
    act(&mut g, Action::Pick(alvida));
    while let [only @ Action::Pick(u)] = g.decision().options[..]
        && u >= optcg_core::effects::ORDER_BASE
    {
        act(&mut g, only);
    }
    assert_eq!(g.decision().actor, P0, "the owner orders the two");

    let b = build_board(&g, P0, false);
    assert!(b.me.characters.is_empty(), "they left the table");
    assert!(
        b.tray.is_none(),
        "the put-back row shows them, not the tray"
    );
    let row = b.arrange.expect("the two cards are on the put-back row");
    assert!(row.to_bottom, "they sit at the bottom of my deck");
    let mut on_row: Vec<_> = row.cards.iter().map(|c| c.uid).collect();
    on_row.sort();
    let mut want = vec![Some(cabaji), Some(alvida)];
    want.sort();
    assert_eq!(on_row, want);
    let deck = g.zone(P0, ZoneKind::Deck);
    let bottom: Vec<_> = deck[deck.len() - 2..]
        .iter()
        .map(|&(u, _)| Some(u))
        .collect();
    assert_eq!(
        row.cards.iter().map(|c| c.uid).collect::<Vec<_>>(),
        bottom,
        "in the order they sit, top first"
    );
    for card in &row.cards {
        let uid = card.uid.expect("a uid");
        assert!(g.card(uid).known[P0.index()].identity, "{}", card.name);
    }
    let named: Vec<_> = my_options(&g, P0)
        .into_iter()
        .filter_map(|o| o.card)
        .collect();
    assert!(named.contains(&cabaji) && named.contains(&alvida));

    let other = build_board(&g, P1, false);
    assert!(other.arrange.is_none(), "the bot isn't asked");
    assert!(other.tray.is_none());
}

/// A Life card's [Trigger] is first asked about, then resolves: the tray's title says which.
#[test]
fn trigger_tray_title_follows_the_trigger() {
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .field(P0, &[FILLER])
        .life(P1, &["OP06-058", FILLER])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .build();
    let attacker = g.zone(P0, ZoneKind::Leader)[0].0;
    let leader = g.zone(P1, ZoneKind::Leader)[0].0;
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(leader));
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::NoBlocker,
            choice: -1,
        },
    );
    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::ResolveAttack,
            choice: -1,
        },
    );
    assert_eq!(g.decision().actor, P1, "the Life card's owner is asked");

    let asked = build_board(&g, P1, false)
        .tray
        .expect("the card is shown to its owner");
    assert_eq!(asked.title, "Life card: use its [Trigger]?");
    assert_eq!(asked.cards.len(), 1);
    assert!(
        build_board(&g, P0, false).tray.is_none(),
        "the attacker can't see it yet"
    );

    act(
        &mut g,
        Action::Button {
            kind: ButtonKind::Trigger,
            choice: -1,
        },
    );
    assert!(g.effect().is_some(), "its effect is resolving");
    for seat in [P1, P0] {
        let b = build_board(&g, seat, false);
        assert_eq!(
            b.tray.expect("revealed to both").title,
            "Life card: [Trigger] resolving",
            "{seat:?}"
        );
    }
}

#[test]
fn trigger_tray_says_resolving_while_no_prompt_is_open() {
    // Seed 209 of a Rocks vs Buggy game, 65 decisions in: a Life card's [Trigger] is resolving
    // (core's `trigger_question` is `None`), yet no effect prompt is open for either seat
    // (`resolving_for` is `None`). Asking "is an effect active?" would title the tray with the
    // [Trigger] question.
    let mut g = common::fresh_game(P0, 209);
    let mut bots = RandomBot::pair(209);
    play_out(&mut g, &mut bots, 65, &mut Vec::new());
    assert!(g.trigger_question().is_none());
    for seat in [P0, P1] {
        assert!(g.resolving_for(seat).is_none(), "{seat:?}");
        let tray = build_board(&g, seat, false)
            .tray
            .expect("the Life card is shown");
        assert_eq!(tray.title, "Life card: [Trigger] resolving", "{seat:?}");
    }
}

#[test]
fn show_all_lists_every_hidden_card() {
    for seed in [3, 4] {
        let mut g = common::fresh_game(Seat::P0, seed);
        let mut bots = RandomBot::pair(seed);
        // Far enough in that both Life areas and both hands are full of cards.
        play_out(&mut g, &mut bots, 60, &mut Vec::new());
        assert!(g.outcome().is_none());
        let db = common::db();
        let names = |g: &Game, seat: Seat, z: ZoneKind| -> Vec<String> {
            g.zone(seat, z)
                .into_iter()
                .map(|(_, c)| db.def(c).name.clone())
                .collect()
        };
        let b = build_board(&g, P0, true);
        let hidden = b.hidden.as_ref().expect("show_all fills `hidden`");
        let of = |cards: &[optcg_play::board::CardBox]| -> Vec<String> {
            cards.iter().map(|c| c.name.clone()).collect()
        };
        assert_eq!(of(&hidden.opp_deck), names(&g, P1, ZoneKind::Deck));
        assert_eq!(of(&hidden.opp_life), names(&g, P1, ZoneKind::Life));
        assert_eq!(of(&hidden.my_deck), names(&g, P0, ZoneKind::Deck));
        assert_eq!(of(&hidden.my_life), names(&g, P0, ZoneKind::Life));
        assert_eq!(b.opp.hand.len(), g.zone(P1, ZoneKind::Hand).len());
        assert_eq!(b.opp.hand.len(), usize::from(b.opp.hand_count));
        assert!(b.opp.hand.iter().all(|c| c.uid.is_some()));

        let plain = build_board(&g, P0, false);
        assert!(plain.hidden.is_none());
        assert!(plain.opp.hand.len() <= usize::from(plain.opp.hand_count));
        assert!(plain.opp.hand.iter().all(|c| c.uid.is_none()));
    }
}

#[test]
fn card_detail_has_official_text() {
    let db = common::db();
    let idx = |id: &str| db.idx(id).expect("card exists");
    let d = card_detail(&db, idx("OP09-042"));
    assert!(
        d.effect.starts_with("[Activate: Main] You may rest 5"),
        "{}",
        d.effect
    );
    assert_eq!(d.id, "OP09-042");
    assert_eq!(d.name, "Buggy");
    assert_eq!(d.kind, "Leader");
    assert!(d.types.contains(&"Cross Guild".to_owned()));
}
