//! Wave 8a fix round 1: the review's probes taken over (`reports/wave8a-review.md`, renamed without `rv_`), cases that
//! need the table itself (invariants, a step set by hand, an effect queued by hand). Since Zach's ruling of 2026-12-26
//! the [Trigger] question of effect damage comes as the sim asks it: the card goes to the hand, and its owner is asked
//! once the dealing effect is over (fix round 3, which replaced ruling 13's question inside the damage).

use optcg_cards::testing::set_db;

use crate::actions::{Action, ButtonKind};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::Step;
use crate::state::Game;
use crate::testing::{Scenario, uid};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const ROBIN: &str = "EB05-010";
const GLORIOSA: &str = "EB05-052";

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone_uids(seat, z).to_vec()
}

fn has(g: &Game, kind: ButtonKind) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

fn press(g: &mut Game, kind: ButtonKind) -> Vec<Event> {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} in {:?} {:?}", g.decision().options, g.decision().labels));
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"))
}

fn go(g: &mut Game, a: Action) -> Vec<Event> {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?}: {e}"))
}

fn base(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 12];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn asked_gloriosa(g: &Game, seat: Seat) -> bool {
    g.decision().actor == seat && has(g, ButtonKind::UseV3OnPlay) && has(g, ButtonKind::Cancel)
}

fn first_of_two(g: &mut Game) {
    let order: Vec<Action> =
        g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(p) if *p >= 1_000_000)).collect();
    assert_eq!(order.len(), 2, "both Gloriosa are listed: {:?}", g.decision());
    go(g, order[0]);
}

/// P0's Crocus attacks P1's Leader (EB05-010 Robin); P1 has `p1_field` and counters with `counter`.
fn attack_into_gloriosa(p1_field: &[&str], counter: &[&str]) -> Game {
    let mut g = base([ROCKS, ROBIN]).field(P0, &["EB01-041"]).field(P1, p1_field).hand(P1, counter).build();
    let a = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let them = ids(&g, P1, ZoneKind::Leader)[0];
    go(&mut g, Action::Attack(a));
    go(&mut g, Action::Pick(them));
    press(&mut g, ButtonKind::NoBlocker);
    for id in counter {
        let c = uid(&g, P1, ZoneKind::Hand, id);
        go(&mut g, Action::Pick(c));
    }
    press(&mut g, ButtonKind::ResolveAttack);
    g
}

/// P0's Kingdom Come K.O.s P1's EB03-055 in P0's Main Phase; P1 says yes to her damage. P0 has `p0_field`.
fn robin_kod_by_kingdom_come(p0_field: &[&str], p0_life: &[&str]) -> Game {
    let mut g = base([ROCKS, ROCKS])
        .hand(P0, &["EB01-059"])
        .field(P0, p0_field)
        .field(P1, &["EB03-055"])
        .life(P0, p0_life)
        .build();
    let kc = uid(&g, P0, ZoneKind::Hand, "EB01-059");
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    go(&mut g, Action::Activate { card: kc, choice: 0 });
    go(&mut g, Action::Pick(robin));
    press(&mut g, ButtonKind::UseV3OnPlay);
    g
}

// ------------------------------------------------------------------------------------------------
// 1. The table's invariants while the damage waits.

#[test]
fn invariants_while_gloriosa_is_asked_in_battle() {
    let g = attack_into_gloriosa(&[GLORIOSA], &[]);
    assert!(matches!(g.step, Step::DamageWaits { .. }), "{:?}", g.step);
    g.assert_invariants();
}

#[test]
fn invariants_while_gloriosa_is_asked_after_a_counter() {
    let g = attack_into_gloriosa(&[GLORIOSA], &["EB03-002"]);
    assert!(matches!(g.step, Step::DamageWaits { .. }), "{:?}", g.step);
    assert!(g.counter_amount > 0);
    g.assert_invariants();
}

#[test]
fn invariants_while_gloriosa_is_asked_against_effect_damage() {
    let g = robin_kod_by_kingdom_come(&[GLORIOSA], &[FILLER, FILLER]);
    assert!(asked_gloriosa(&g, P0));
    g.assert_invariants();
}

/// The seat copies at the battle question keep the step, the decision and the waiting damage.
#[test]
fn seat_copies_at_the_gloriosa_question() {
    for g in [attack_into_gloriosa(&[GLORIOSA], &["EB03-002"]), robin_kod_by_kingdom_come(&[GLORIOSA], &[FILLER, FILLER])] {
        for s in Seat::BOTH {
            for seed in 0..10 {
                let mut c = g.seat_copy(s, seed);
                assert_eq!(std::mem::discriminant(&c.step), std::mem::discriminant(&g.step));
                assert_eq!(c.decision(), g.decision(), "{s:?} {seed}");
                // The copy plays on as the game does: used, no damage.
                press(&mut c, ButtonKind::UseV3OnPlay);
                let mut real = g.clone();
                press(&mut real, ButtonKind::UseV3OnPlay);
                assert_eq!(c.zone_uids(P1, ZoneKind::Life).len(), real.zone_uids(P1, ZoneKind::Life).len());
                assert_eq!(c.zone_uids(P0, ZoneKind::Life).len(), real.zone_uids(P0, ZoneKind::Life).len());
                assert_eq!(c.decision().options, real.decision().options, "{s:?} {seed}");
            }
        }
    }
}

// ------------------------------------------------------------------------------------------------
// 10. The worker's "not checked": two Gloriosas against effect damage, the Block Step, EndingTurn.

#[test]
fn two_gloriosas_against_effect_damage() {
    // The first refused, the second used: no damage, the second trashed.
    let mut g = robin_kod_by_kingdom_come(&[GLORIOSA, GLORIOSA], &[FILLER, FILLER]);
    first_of_two(&mut g);
    press(&mut g, ButtonKind::Cancel);
    assert!(asked_gloriosa(&g, P0), "the second is asked: {:?}", g.decision());
    press(&mut g, ButtonKind::UseV3OnPlay);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 2, "no damage");
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 1);
    assert!(g.decision().options.contains(&Action::EndTurn));
    assert!(g.effects.saves.is_empty());

    // Both refused: the damage once.
    let mut g = robin_kod_by_kingdom_come(&[GLORIOSA, GLORIOSA], &[FILLER, FILLER]);
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    first_of_two(&mut g);
    press(&mut g, ButtonKind::Cancel);
    press(&mut g, ButtonKind::Cancel);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 1, "one damage");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1);
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 2);
    assert!(g.decision().options.contains(&Action::EndTurn));

    // The first used: the second isn't asked and stays (D088).
    let mut g = robin_kod_by_kingdom_come(&[GLORIOSA, GLORIOSA], &[FILLER, FILLER]);
    first_of_two(&mut g);
    press(&mut g, ButtonKind::UseV3OnPlay);
    assert!(!asked_gloriosa(&g, P0));
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 1, "the second stays");
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 2);
    assert!(g.decision().options.contains(&Action::EndTurn));

    // Both refused at 0 Life: the dealer wins once.
    let mut g = robin_kod_by_kingdom_come(&[GLORIOSA, GLORIOSA], &[]);
    first_of_two(&mut g);
    press(&mut g, ButtonKind::Cancel);
    press(&mut g, ButtonKind::Cancel);
    assert_eq!(g.outcome().map(|o| o.winner), Some(Some(P1)));
}

/// P0's Crocus attacks P1's Leader; in the Block Step P1's EB03-055 deals its damage to P0 (queued by hand, as a
/// [When Attacking] K.O. of her would). P0 has Gloriosa.
fn block_step_damage(p0_life: &[&str]) -> Game {
    let mut g = base([ROCKS, ROCKS])
        .field(P0, &["EB01-041", GLORIOSA])
        .field(P1, &["EB03-055"])
        .life(P0, p0_life)
        .build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let them = ids(&g, P1, ZoneKind::Leader)[0];
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(them));
    assert!(matches!(g.step, Step::Blocker { .. }), "{:?}", g.step);
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    g.queue_effect(robin, 1, P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    press(&mut g, ButtonKind::UseV3OnPlay);
    g
}

#[test]
fn gloriosa_in_the_block_step_against_effect_damage() {
    let mut g = block_step_damage(&[FILLER, FILLER]);
    assert!(asked_gloriosa(&g, P0), "{:?}", g.decision());
    let ev = press(&mut g, ButtonKind::UseV3OnPlay);
    assert!(!ev.iter().any(|e| matches!(e, Event::BattleEnded)), "the attacker's own attack goes on");
    assert!(matches!(g.step, Step::Blocker { .. }), "{:?}", g.step);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 2);
    assert_eq!(g.decision().actor, P1);
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1, "the attack's damage");

    let mut g = block_step_damage(&[FILLER, FILLER]);
    let hand = ids(&g, P0, ZoneKind::Hand).len();
    press(&mut g, ButtonKind::Cancel);
    assert_eq!(ids(&g, P0, ZoneKind::Life).len(), 1, "refused: the effect's damage");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), hand + 1);
    assert!(matches!(g.step, Step::Blocker { .. }), "{:?}", g.step);
    assert!(has(&g, ButtonKind::NoBlocker));
}

/// The [Trigger] question of effect damage at the end of the turn (an [End of Your Turn] K.O. of EB03-055, queued by
/// hand): asked there, once Robin's effect is over, and the turn then ends, with no second Main Phase.
#[test]
fn trigger_question_at_the_end_of_the_turn() {
    for use_it in [true, false] {
        let mut g = base([ROCKS, ROCKS]).field(P1, &["EB03-055"]).life(P0, &[GLORIOSA, FILLER]).build();
        g.step = Step::EndingTurn;
        let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
        g.queue_effect(robin, 1, P1);
        let mut ev = Vec::new();
        g.run_effects(&mut ev);
        g.decision = g.decide();
        press(&mut g, ButtonKind::UseV3OnPlay);
        assert_eq!(g.decision().actor, P0, "{:?}", g.decision());
        assert!(matches!(g.step, Step::EndingTurn), "{:?}", g.step);
        if use_it {
            press(&mut g, ButtonKind::TriggerOutOfOrder);
            let one = g.decision().options.iter().find_map(|a| match *a {
                Action::Pick(u) => Some(u),
                _ => None,
            });
            go(&mut g, Action::Pick(one.expect("a hand card to trash")));
        } else {
            press(&mut g, ButtonKind::NoTriggerOutOfOrder);
        }
        assert_eq!(g.turn_player(), P1, "use {use_it}: the turn ended, {:?}", g.decision());
        assert!(!g.decision().options.contains(&Action::EndTurn) || g.decision().actor == P1);
    }
}

// ------------------------------------------------------------------------------------------------
// 2. What the dealer sees of the card effect damage put in the hand (the sim's order, Zach's ruling of 2026-12-26).

#[test]
fn the_dealer_learns_nothing_of_the_damage_card() {
    for use_it in [false, true] {
        let mut g = base([ROCKS, ROCKS]).field(P1, &["EB03-055"]).life(P0, &["OP16-119", FILLER]).build();
        let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
        g.queue_effect(robin, 1, P1);
        let mut all = Vec::new();
        g.run_effects(&mut all);
        g.decision = g.decide();
        all.extend(press(&mut g, ButtonKind::UseV3OnPlay));
        let card = g.trigger_chance().expect("asked");
        assert!(ids(&g, P0, ZoneKind::Hand).contains(&card), "in the hand");
        assert!(!g.card(card).known[P1.index()].identity);
        assert_eq!(g.view(P1).trigger, None, "the dealer's view");
        let text: Vec<String> = all.iter().map(|e| e.describe(&g, P1)).collect();
        assert!(!text.iter().any(|t| t.contains("Teach")), "{text:?}");
        let why = g.why_not_for(P1, &Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, choice: -1 });
        assert!(why.as_ref().is_none_or(|w| !w.text.contains("Teach")), "{why:?}");
        if use_it {
            press(&mut g, ButtonKind::TriggerOutOfOrder);
            assert!(g.card(card).known[P1.index()].identity, "revealed");
        } else {
            let ev = press(&mut g, ButtonKind::NoTriggerOutOfOrder);
            let text: Vec<String> = ev.iter().map(|e| e.describe(&g, P1)).collect();
            assert!(!text.iter().any(|t| t.contains("Teach")), "{text:?}");
            assert!(!g.card(card).known[P1.index()].identity);
            assert!(ids(&g, P0, ZoneKind::Hand).contains(&card));
        }
    }
}

/// Review I3, in the sim's order: both seats' log of a [Trigger] used after effect damage say what was revealed, from
/// where, and where it went. The card went to the hand unnamed for the dealer, the dealing effect ended, then Gloriosa
/// was revealed from the hand, and trashed from there once her [Trigger] was done.
#[test]
fn log_of_a_trigger_used_after_effect_damage() {
    let mut g = base([ROCKS, ROCKS]).field(P1, &["EB03-055"]).life(P0, &[GLORIOSA, FILLER]).build();
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    g.queue_effect(robin, 1, P1);
    let mut all = Vec::new();
    g.run_effects(&mut all);
    g.decision = g.decide();
    all.extend(press(&mut g, ButtonKind::UseV3OnPlay));
    all.extend(press(&mut g, ButtonKind::TriggerOutOfOrder));
    let one = g.decision().options.iter().find_map(|a| match *a {
        Action::Pick(u) => Some(u),
        _ => None,
    });
    all.extend(go(&mut g, Action::Pick(one.expect("a hand card to trash"))));
    for seat in Seat::BOTH {
        let text: Vec<String> = all.iter().map(|e| e.describe(&g, seat)).collect();
        let to_hand = text.iter().position(|t| t.contains("from the Life area to the hand")).unwrap_or_else(|| panic!("{seat:?}: {text:?}"));
        let ended = text.iter().position(|t| t.contains("Nico Robin's effect ended")).unwrap_or_else(|| panic!("{seat:?}: {text:?}"));
        let revealed = text.iter().position(|t| t.contains("revealed Gloriosa")).unwrap_or_else(|| panic!("{seat:?}: {text:?}"));
        let trashed = text
            .iter()
            .position(|t| t.contains("Gloriosa from the hand to the trash"))
            .unwrap_or_else(|| panic!("{seat:?}: {text:?}"));
        assert!(to_hand < ended && ended < revealed && revealed < trashed, "{seat:?}: {text:?}");
        if seat == P1 {
            assert!(!text[..revealed].iter().any(|t| t.contains("Gloriosa")), "named before the reveal: {text:?}");
        }
        assert!(!text.iter().any(|t| t.contains("Gloriosa from the Life area to the trash")), "{seat:?}: {text:?}");
        println!("{seat:?}: {text:?}");
    }
}

/// Random games of two deck files (`WAVE8A_DECKS=a:b`, `WAVE8A_GAMES`), counting how often the wave's new moments come up;
/// at each decision every seat copy keeps the decision of its own seat, and every offered option is accepted.
#[test]
fn random_games_reach_the_new_moments() {
    use optcg_cards::{CardDb, parse_deck};
    let Ok(pair) = std::env::var("WAVE8A_DECKS") else { return };
    let games: u64 = std::env::var("WAVE8A_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let db = std::sync::Arc::new(
        CardDb::load(&optcg_cards::repo_path("data/1.46b/cards.jsonl"), &optcg_cards::repo_path("data/card_text.jsonl")).expect("db"),
    );
    let decks: Vec<_> = pair.split(':').map(|p| parse_deck(&std::fs::read_to_string(p).expect("deck"), &db).expect("deck")).collect();
    let (mut damage_waits, mut chances, mut chance_used, mut queued_drains, mut kinemon_leader, mut decisions, mut done) = (0, 0, 0, 0, 0, 0, 0);
    for seed in 0..games {
        let pair = if seed % 2 == 0 { [decks[0].clone(), decks[1].clone()] } else { [decks[1].clone(), decks[0].clone()] };
        let mut g = crate::setup::new_game_unchecked(db.clone(), pair, if seed % 3 == 0 { P1 } else { P0 }, seed);
        let mut rng = crate::rng::Rng::new(seed + 777);
        while g.outcome().is_none() {
            decisions += 1;
            assert!(decisions < 3_000 * (seed + 1), "seed {seed}: no outcome");
            if matches!(g.step, Step::DamageWaits { .. }) {
                damage_waits += 1;
            }
            if g.trigger_chance().is_some() {
                chances += 1;
            }
            if matches!(g.step, Step::EndingTurn)
                && g.effects.active.as_ref().is_some_and(|a| g.action_of(a.source, a.action).proc.queued_end_of_turn)
            {
                queued_drains += 1;
            }
            if let Some(a) = &g.effects.active
                && !g.step_of(a).target_overrides.is_empty()
                && g.decision().options.iter().any(|o| matches!(o, Action::Pick(u) if g.zone_of_opt(*u) == Some(ZoneKind::Leader)))
            {
                kinemon_leader += 1;
            }
            for s in Seat::BOTH {
                let c = g.seat_copy(s, seed * 31 + decisions);
                if g.decision().actor == s {
                    assert_eq!(c.decision(), g.decision(), "seed {seed} {s:?}");
                }
            }
            let opts = g.decision().options.clone();
            let a = opts[rng.below(opts.len() as u32) as usize];
            assert!(g.why_not(&a).is_none(), "seed {seed}: {a:?}");
            if g.trigger_chance().is_some() && matches!(a, Action::Button { kind: ButtonKind::TriggerOutOfOrder, .. }) {
                chance_used += 1;
            }
            g.apply(&a).unwrap_or_else(|e| panic!("seed {seed}: {a:?}: {e}"));
        }
        done += 1;
    }
    println!(
        "{done} games, {decisions} decisions: damage waits {damage_waits}, [Trigger] questions after effect damage {chances} (used {chance_used}), queued end-of-turn actions asked {queued_drains}, Kin'emon with the Leader offered {kinemon_leader}"
    );
}

/// OP06-006 Saga: "[DON!! x1] [When Attacking] This Character gains +1000 power until the start of your next turn.
/// Then, trash 1 of your {FILM} type Characters at the end of this turn." Saga is the only {FILM} Character: she is
/// trashed at the end of the turn, after the attack.
#[test]
fn saga_trashes_a_film_character_at_the_end_of_the_turn() {
    let mut g = base([ROCKS, ROCKS]).field(P0, &["OP06-006"]).build();
    let saga = uid(&g, P0, ZoneKind::Characters, "OP06-006");
    go(&mut g, Action::AttachDon(saga));
    let them = ids(&g, P1, ZoneKind::Leader)[0];
    go(&mut g, Action::Attack(saga));
    go(&mut g, Action::Pick(them));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    assert_eq!(g.effects.end_of_turn.len(), 1, "queued once");
    assert!(g.decision().options.contains(&Action::EndTurn));
    go(&mut g, Action::EndTurn);
    if g.turn_player() == P0 {
        assert_eq!(g.decision().actor, P0, "{:?}", g.decision());
        go(&mut g, Action::Pick(saga));
    }
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&saga), "Saga trashed at the end of the turn");
    assert_eq!(g.turn_player(), P1);
}

/// P-059 The World's Continuation: "[Counter] If your Leader is [Uta], you may return any number of Characters on your
/// field to the owner's hand. Up to 1 of your Leader or Character cards gains +2000 power during this battle for every
/// returned Character." Two returned: +4000.
#[test]
fn p_059_gives_2000_for_each_character_returned() {
    let mut g = base([ROCKS, "ST11-001"]).field(P0, &["EB01-041"]).field(P1, &[FILLER, FILLER]).hand(P1, &["P-059"]).build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let them = ids(&g, P1, ZoneKind::Leader)[0];
    let mine = ids(&g, P1, ZoneKind::Characters);
    go(&mut g, Action::Attack(crocus));
    go(&mut g, Action::Pick(them));
    press(&mut g, ButtonKind::NoBlocker);
    let card = uid(&g, P1, ZoneKind::Hand, "P-059");
    go(&mut g, Action::Pick(card));
    for _ in 0..4 {
        if has(&g, ButtonKind::UseV3OnPlay) {
            press(&mut g, ButtonKind::UseV3OnPlay);
        }
    }
    for &c in &mine {
        go(&mut g, Action::Pick(c));
    }
    if has(&g, ButtonKind::SelectFriendlyTargets) {
        press(&mut g, ButtonKind::SelectFriendlyTargets);
    }
    go(&mut g, Action::Pick(them));
    assert_eq!(g.card(them).power_this_battle, 4000, "{:?}", g.decision());
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 0);
}

/// Review M4: an end-of-turn entry never outlives its turn. One whose seat isn't the turn player's (no built card makes
/// one: none hands its queueing step to the other player) is dropped when the turn ends, as ruling 11 skips the
/// queueing outside its owner's turn, and doesn't run at the end of its owner's next turn.
#[test]
fn an_end_of_turn_entry_never_outlives_its_turn() {
    let mut g = base([ROCKS, ROCKS]).field(P1, &["OP06-006"]).build();
    let saga = uid(&g, P1, ZoneKind::Characters, "OP06-006");
    let action = g.db().def(g.card(saga).card).actions.iter().position(|a| a.proc.queued_end_of_turn).expect("Saga's queued action") as u8;
    g.effects.end_of_turn.push(super::EndOfTurn { seat: P1, source: saga, action });
    go(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P1);
    assert!(g.effects.end_of_turn.is_empty(), "dropped when P0's turn ended");
    go(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0, "P1's turn ended with nothing asked: {:?}", g.decision());
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&saga), "Saga stays");
}

/// A [Trigger] used against effect damage whose own effect steps aside (for a replacement, as any effect may) is still
/// resolving: its card stays in no area until the effect is done, and is trashed only then (CR 10-1-5-3).
#[test]
fn a_used_trigger_that_steps_aside_is_not_trashed_early() {
    let mut g = base([ROCKS, ROCKS]).field(P1, &["EB03-055"]).life(P0, &[GLORIOSA, FILLER]).build();
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    g.queue_effect(robin, 1, P1);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    g.decision = g.decide();
    press(&mut g, ButtonKind::UseV3OnPlay);
    let gloriosa = g.trigger_chance().expect("asked");
    press(&mut g, ButtonKind::TriggerOutOfOrder);
    let active = g.effects.active.as_ref().expect("Gloriosa's [Trigger] resolves");
    assert_eq!(active.source, gloriosa);
    let next = active.step;
    g.step_aside(next);
    let mut ev = Vec::new();
    g.run_effects(&mut ev);
    assert_eq!(g.zone_of_opt(gloriosa), None, "still in no area: {ev:?}");
    assert!(g.effects.active.as_ref().is_some_and(|a| a.source == gloriosa), "her effect goes on");
}
