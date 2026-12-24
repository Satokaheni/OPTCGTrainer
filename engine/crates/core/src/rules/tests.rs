use optcg_cards::load_deck;
use optcg_cards::repo_path;
use optcg_cards::testing::real_db;

use crate::ids::Seat;
use crate::ids::ZoneKind;
use crate::rng::Rng;
use crate::setup::new_game_unchecked;
use crate::state::{Game, Place};

fn setup(seed: u64) -> Game {
    let db = real_db();
    let load = |f: &str| load_deck(&repo_path(f), &db).expect("deck loads");
    let decks = if seed.is_multiple_of(2) {
        [load("decks/rocks.txt"), load("decks/buggy_user.txt")]
    } else {
        [load("decks/buggy_user.txt"), load("decks/rocks.txt")]
    };
    new_game_unchecked(
        db.clone(),
        decks,
        if seed.is_multiple_of(3) {
            Seat::P1
        } else {
            Seat::P0
        },
        seed,
    )
}

/// Every offered action is accepted, and the table's invariants hold after each of them, along
/// uniformly random games with real decks played as vanilla cards.
#[test]
fn random_play_keeps_the_table_invariants() {
    for seed in 0..60 {
        let mut g = setup(seed);
        let mut rng = Rng::new(seed + 99);
        g.assert_invariants();
        for step in 0..400 {
            if g.outcome().is_some() {
                break;
            }
            let opts = g.decision().options.clone();
            assert!(
                !opts.is_empty(),
                "seed {seed} step {step}: a live game always has a choice"
            );
            assert_eq!(opts.len(), g.decision().labels.len());
            let a = opts[rng.below(opts.len() as u32) as usize];
            assert!(g.why_not(&a).is_none());
            g.apply(&a)
                .unwrap_or_else(|e| panic!("seed {seed} step {step}: {a:?}: {e}"));
            g.assert_invariants();
        }
    }
}

/// A Life card that goes to the hand is seen by its owner only, unless a card reveals it.
#[test]
fn life_to_hand_is_a_hidden_move() {
    let mut g = setup(1);
    let top = g.zone_uids(Seat::P0, ZoneKind::Deck)[0];
    g.move_card(top, ZoneKind::Life, Place::First);
    g.move_card(top, ZoneKind::Hand, Place::Last);
    assert!(g.card(top).known[0].identity);
    assert!(!g.card(top).known[1].identity);
    g.assert_invariants();
}

/// The options of `g`'s decision that name no card `s` can't identify: buttons, order handles,
/// and open or known cards.
fn public_options(g: &Game, s: Seat) -> Vec<crate::actions::Action> {
    use crate::actions::Action;
    g.decision()
        .options
        .iter()
        .copied()
        .filter(|a| {
            let uid = match *a {
                Action::Deploy(u) | Action::Attack(u) | Action::AttachDon(u) | Action::Pick(u) => u,
                Action::Activate { card, .. } => card,
                Action::Button { .. } | Action::EndTurn | Action::PickDon(_) => return true,
            };
            g.find(uid).is_none_or(|c| c.known[s.index()].identity)
        })
        .collect()
}

/// Whole games between random players: a third with effect-free cards, a third with Counters,
/// Blockers and Triggers, and a third with effect cards. Every game ends in an outcome within 1,500
/// decisions, every offered move is accepted, and the table's invariants hold after each of them.
/// At every decision each seat's copy keeps the phase, the battle, the decider, the decider's
/// whole choice, and every option that names no card the seat can't see.
#[test]
fn random_battles_end_with_an_outcome() {
    use crate::actions::Action;
    use crate::phase::Phase;
    use crate::testing::{battle_decks, effect_decks, vanilla_db, vanilla_decks};

    const MAX_DECISIONS: usize = 1_500;
    let db = vanilla_db();
    let mut longest = 0;
    let mut seen = std::collections::BTreeMap::<&str, usize>::new();
    let mut bump = |what: &'static str| *seen.entry(what).or_default() += 1;
    for seed in 0..120u64 {
        let decks = match seed % 3 {
            0 => vanilla_decks(&db),
            1 => battle_decks(&db),
            _ => effect_decks(&db),
        };
        let first = if seed % 4 == 0 { Seat::P1 } else { Seat::P0 };
        let mut g =
            Game::new(db.clone(), decks, first, seed).expect("the test decks are supported");
        let mut rng = Rng::new(seed + 4242);
        let mut decisions = 0;
        while g.outcome().is_none() {
            assert!(
                decisions < MAX_DECISIONS,
                "seed {seed}: no outcome after {MAX_DECISIONS} decisions"
            );
            decisions += 1;
            let phase = g.phase();
            for s in Seat::BOTH {
                let copy = g.seat_copy(s, seed * 1_000 + decisions as u64);
                copy.assert_invariants();
                assert_eq!(copy.phase(), phase);
                assert_eq!(copy.attacker(), g.attacker(), "battle cards are public");
                assert_eq!(copy.defender(), g.defender());
                assert_eq!(copy.decision().actor, g.decision().actor);
                assert_eq!(
                    public_options(&copy, s),
                    public_options(&g, s),
                    "seed {seed} decision {decisions} {s:?}"
                );
                if g.decision().actor == s {
                    assert_eq!(copy.decision(), g.decision(), "seed {seed} {s:?}");
                }
            }
            let in_effect = g.effect().is_some();
            let ordering = !g.action_choices().is_empty();
            let opts = g.decision().options.clone();
            let a = opts[rng.below(opts.len() as u32) as usize];
            let ev = g
                .apply(&a)
                .unwrap_or_else(|e| panic!("seed {seed}: {a:?} was offered but refused: {e}"));
            g.assert_invariants();
            for e in &ev {
                if matches!(e, crate::events::Event::EffectStarted { .. }) {
                    bump("effects");
                }
            }
            match a {
                _ if in_effect => bump("effect answers"),
                _ if ordering => bump("order choices"),
                Action::Attack(_) => {
                    assert!(
                        !g.decision().options.is_empty() && g.phase() == Phase::AttackTarget,
                        "an offered Attack always has a target"
                    );
                    bump("attacks");
                }
                Action::Activate { .. } => bump("activations"),
                Action::Pick(_) if phase == Phase::Blocker => bump("blocks"),
                Action::Pick(_) if phase == Phase::Counter => bump("counters"),
                Action::Button { .. } if phase == Phase::LifeTrigger => bump("trigger answers"),
                _ => {}
            }
        }
        longest = longest.max(decisions);
        bump(match g.outcome().map(|o| o.reason) {
            Some(crate::rules::checks::EndReason::LifeOut) => "wins by Life",
            Some(crate::rules::checks::EndReason::DeckOut) => "wins by deck out",
            _ => "other endings",
        });
    }
    for (what, least) in [
        ("attacks", 20),
        ("blocks", 20),
        ("counters", 20),
        ("trigger answers", 20),
        ("wins by Life", 20),
        ("effects", 20),
        ("effect answers", 20),
        ("activations", 20),
        ("order choices", 10),
    ] {
        assert!(
            seen.get(what).copied().unwrap_or(0) >= least,
            "random play should reach {what}: {seen:?}"
        );
    }
    println!("longest game {longest} decisions; {seen:?}");
}

fn table() -> crate::testing::Scenario {
    use crate::testing::{Scenario, vanilla_db};
    Scenario::new(vanilla_db(), ["L1", "L2"])
        .deck(Seat::P0, &["C1", "C1", "C1"])
        .deck(Seat::P1, &["C1", "C1", "C1"])
}

/// CR 3-7-4: a card can't attack "on the turn in which it is played". Like the sim, the flag lasts
/// until its owner's next refresh, so it still shows on the opponent's turn. One that entered play
/// on the opponent's turn (by a [Trigger]) can attack on its owner's next turn.
#[test]
fn summoning_sickness_ends_at_its_owners_next_turn() {
    use crate::actions::Action;
    let mut g = table()
        .turn(3, Seat::P0)
        .field(Seat::P0, &["C2"])
        .field(Seat::P1, &["C2"])
        .build();
    let mine = g.zone_uids(Seat::P0, ZoneKind::Characters)[0];
    let theirs = g.zone_uids(Seat::P1, ZoneKind::Characters)[0];
    g.card_mut(mine).sick = true;
    g.card_mut(theirs).sick = true;
    g.decision = g.decide();
    g.apply(&Action::EndTurn).unwrap();
    assert!(!g.card(theirs).sick, "P1's card is cleared when P1's turn begins");
    assert!(g.decision().options.contains(&Action::Attack(theirs)));
    assert!(g.card(mine).sick, "P0's card stays sick through P1's turn");
    g.apply(&Action::EndTurn).unwrap();
    assert!(!g.card(mine).sick, "P0's card is cleared when P0's turn begins");
    assert!(g.decision().options.contains(&Action::Attack(mine)));
}

/// CR 6-5-5-4: DON!! given to a card go back to the cost area, rested, whenever the card leaves
/// the field, whatever moved it.
#[test]
fn don_returns_whenever_a_card_leaves_the_field() {
    use crate::state::Place;
    for to in [ZoneKind::Trash, ZoneKind::Hand, ZoneKind::Deck] {
        let mut g = table().turn(3, Seat::P0).field(Seat::P1, &["C2"]).build();
        let c = g.zone_uids(Seat::P1, ZoneKind::Characters)[0];
        g.card_mut(c).don = 2;
        g.don[Seat::P1.index()].deck -= 2;
        g.move_card(c, to, Place::Last);
        assert_eq!(g.card(c).don, 0, "{to:?}");
        assert_eq!(g.don(Seat::P1).rested, 2, "{to:?}");
        g.assert_invariants();
    }
}

/// A Character K.O.'d in battle gives its DON!! back and says so.
#[test]
fn a_ko_returns_the_defenders_don() {
    use crate::actions::{Action, ButtonKind};
    use crate::events::Event;
    let mut g = table()
        .turn(3, Seat::P0)
        .field(Seat::P0, &["C4"])
        .rested_field(Seat::P1, &["C2"])
        .build();
    let (atk, def) = (
        g.zone_uids(Seat::P0, ZoneKind::Characters)[0],
        g.zone_uids(Seat::P1, ZoneKind::Characters)[0],
    );
    g.card_mut(def).don = 1;
    g.don[Seat::P1.index()].deck -= 1;
    let button = |kind| Action::Button { kind, choice: -1 };
    let mut ev = Vec::new();
    for a in [
        Action::Attack(atk),
        Action::Pick(def),
        button(ButtonKind::NoBlocker),
        button(ButtonKind::ResolveAttack),
    ] {
        ev.extend(g.apply(&a).unwrap());
    }
    assert!(ev.contains(&Event::DonReturned {
        seat: Seat::P1,
        n: 1
    }));
    assert_eq!(g.don(Seat::P1).rested, 1);
    g.assert_invariants();
}

/// The real Rocks and Buggy decks, every card playing as itself. Whole random games end within
/// 1,500 decisions, every offered move is accepted, the invariants hold, and each seat's copy keeps
/// its own choice and the public options.
#[test]
fn random_real_decks_with_supported_effects() {
    use crate::events::Event;

    const MAX_DECISIONS: usize = 1_500;
    let db = real_db();
    let checked = |f: &str| {
        let deck = load_deck(&repo_path(f), &db).expect("deck loads");
        optcg_cards::check_deck(&deck, &db).unwrap_or_else(|u| panic!("{f} is refused:\n{u}"));
        deck
    };
    let (rocks, buggy) = (checked("decks/rocks.txt"), checked("decks/buggy_user.txt"));
    let mut effects = 0;
    let (mut arranged, mut forced) = (0, 0);
    let (mut replacements, mut saved, mut locked, mut longest, mut rushed) = (0, 0, 0, 0, 0);
    for seed in 0..100u64 {
        let decks = if seed % 2 == 0 {
            [rocks.clone(), buggy.clone()]
        } else {
            [buggy.clone(), rocks.clone()]
        };
        let first = if seed % 3 == 0 { Seat::P1 } else { Seat::P0 };
        let mut g = new_game_unchecked(db.clone(), decks, first, seed);
        let mut rng = Rng::new(seed + 77);
        let mut decisions = 0;
        while g.outcome().is_none() {
            assert!(decisions < MAX_DECISIONS, "seed {seed}: no outcome");
            decisions += 1;
            for s in Seat::BOTH {
                let copy = g.seat_copy(s, seed * 7_919 + decisions as u64);
                assert_eq!(
                    public_options(&copy, s),
                    public_options(&g, s),
                    "seed {seed} {s:?}"
                );
                if g.decision().actor == s {
                    assert_eq!(copy.decision(), g.decision(), "seed {seed} {s:?}");
                }
            }
            let opts = g.decision().options.clone();
            if opts.iter().any(|o| {
                matches!(
                    o,
                    crate::actions::Action::Button {
                        kind: crate::actions::ButtonKind::FinalizeTopDeck,
                        ..
                    }
                )
            }) {
                arranged += 1;
            }
            if g.effect()
                .is_some_and(|e| g.action_of(e.card, e.action).proc.is_replacement())
            {
                replacements += 1;
            }
            if g.phase() == crate::phase::Phase::AttackTarget
                && Seat::BOTH
                    .into_iter()
                    .any(|s| !g.only_attackable_names(s).is_empty())
            {
                locked += 1;
            }
            if g.effect().is_some_and(|e| e.seat != g.card(e.card).owner) {
                forced += 1;
            }
            let a = opts[rng.below(opts.len() as u32) as usize];
            if let crate::actions::Action::Attack(u) = a
                && g.card(u).sick
            {
                rushed += 1;
            }
            let ev = g
                .apply(&a)
                .unwrap_or_else(|e| panic!("seed {seed}: {a:?} was offered but refused: {e}"));
            effects += ev
                .iter()
                .filter(|e| matches!(e, Event::EffectStarted { .. }))
                .count();
            g.assert_invariants();
            if !g.effects.saves.is_empty() {
                saved += 1;
            }
        }
        longest = longest.max(decisions);
    }
    assert!(effects > 100, "the real effects resolve: {effects}");
    assert!(arranged > 10, "cards put in order in a deck: {arranged}");
    assert!(forced > 10, "choices handed to the opponent: {forced}");
    assert!(
        replacements > 10,
        "replacement effects offered: {replacements}"
    );
    assert!(saved > 10, "moves waiting on a replacement: {saved}");
    assert!(locked > 10, "attacks limited to [Captain John]: {locked}");
    assert!(rushed > 10, "[Rush: Character] attacks: {rushed}");
    println!(
        "effects {effects}, arrangements {arranged}, forced choices {forced}, replacement \
         prompts {replacements}, moves waiting {saved}, John locks {locked}, rush attacks \
         {rushed}, longest game {longest} decisions"
    );
}

/// As `public_options`, keeping a pick only when `s` also knows where the card is: a card at the
/// bottom of a deck in an order `s` didn't see is known by name, and a seat's copy re-deals it among
/// the places it might hold.
fn located_options(g: &Game, s: Seat) -> Vec<crate::actions::Action> {
    use crate::actions::Action;
    public_options(g, s)
        .into_iter()
        .filter(|a| match *a {
            Action::Pick(u) => g.find(u).is_none_or(|c| c.known[s.index()].position),
            _ => true,
        })
        .collect()
}

/// Whole random games of the decks `PIECES_DECKS` names (separated by `:`), from the card dump
/// `PIECES_DUMP` (default `data/1.45b/cards.jsonl`), every card playing as itself and no deck
/// checked. Without them it does nothing. Each move is accepted, the table's invariants hold after
/// it, and each seat's copy keeps its own choice and the public options. `PIECES_GAMES` games, 40
/// by default, each ending within 3,000 decisions.
#[test]
fn random_games_of_the_listed_decks_keep_the_invariants() {
    use optcg_cards::{CardDb, parse_deck};

    const MAX_DECISIONS: usize = 3_000;
    let dump = std::env::var_os("PIECES_DUMP")
        .map_or_else(|| repo_path("data/1.45b/cards.jsonl"), std::path::PathBuf::from);
    let paths: Vec<_> = std::env::var("PIECES_DECKS")
        .map(|v| v.split(':').filter(|p| !p.is_empty()).map(std::path::PathBuf::from).collect())
        .unwrap_or_default();
    if !dump.exists() || paths.len() < 2 {
        eprintln!("skipped: PIECES_DECKS or the dump is missing");
        return;
    }
    let games: u64 = std::env::var("PIECES_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let db = std::sync::Arc::new(
        CardDb::load(&dump, &repo_path("data/card_text.jsonl")).expect("the card dump loads"),
    );
    let decks: Vec<_> = paths
        .iter()
        .map(|p| parse_deck(&std::fs::read_to_string(p).expect("a deck file reads"), &db).expect("a deck"))
        .collect();
    let mut longest = 0;
    for seed in 0..games {
        let pair = if seed % 2 == 0 {
            [decks[0].clone(), decks[1].clone()]
        } else {
            [decks[1].clone(), decks[0].clone()]
        };
        let first = if seed % 3 == 0 { Seat::P1 } else { Seat::P0 };
        let mut g = new_game_unchecked(db.clone(), pair, first, seed);
        let mut rng = Rng::new(seed + 31);
        let mut decisions = 0;
        while g.outcome().is_none() {
            assert!(decisions < MAX_DECISIONS, "seed {seed}: no outcome");
            decisions += 1;
            for s in Seat::BOTH {
                let copy = g.seat_copy(s, seed * 7_919 + decisions as u64);
                copy.assert_invariants();
                assert_eq!(
                    located_options(&copy, s),
                    located_options(&g, s),
                    "seed {seed} {s:?} decision {decisions}"
                );
                if g.decision().actor == s {
                    assert_eq!(copy.decision(), g.decision(), "seed {seed} {s:?}");
                }
            }
            let opts = g.decision().options.clone();
            let a = opts[rng.below(opts.len() as u32) as usize];
            assert!(g.why_not(&a).is_none(), "seed {seed}: {a:?} is offered");
            g.apply(&a)
                .unwrap_or_else(|e| panic!("seed {seed}: {a:?} was offered but refused: {e}"));
            g.assert_invariants();
        }
        longest = longest.max(decisions);
    }
    println!("{games} games, longest {longest} decisions");
}
