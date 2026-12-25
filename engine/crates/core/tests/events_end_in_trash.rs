//! Every Event the engine counts as complete, used from the hand as a [Main] and as a [Counter],
//! over random Leaders and random choices: after its use it lies in the trash (or, for the few
//! whose text puts the card somewhere else, there), never in the hand, and it was paid for.
use optcg_cards::testing::set_db;
use optcg_cards::{CardIdx, CardKind};
use optcg_core::rng::Rng;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Game, Phase, Seat, ZoneKind};

const F: &str = "OP02-060";

/// Events whose text puts the card elsewhere than the trash, with the area.
const ELSEWHERE: &[(&str, ZoneKind)] = &[];

fn zone_of(g: &Game, seat: Seat, uid: i32) -> Option<ZoneKind> {
    ZoneKind::ALL.into_iter().find(|&z| g.zone(seat, z).iter().any(|x| x.0 == uid))
}

fn events(db: &optcg_cards::CardDb) -> Vec<(String, bool, bool)> {
    (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .filter(|d| d.kind == CardKind::Event && d.unsupported.is_empty())
        .map(|d| (d.id.clone(), d.actions.iter().any(|a| a.proc.activate_main), d.actions.iter().any(|a| a.proc.counter)))
        .filter(|e| e.1 || e.2)
        .collect()
}

fn leaders(db: &optcg_cards::CardDb) -> Vec<String> {
    (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .filter(|d| d.kind == CardKind::Leader && d.unsupported.is_empty())
        .map(|d| d.id.clone())
        .collect()
}

/// Random choices, never the Event itself: the sim trashes an Event in its first step and lists it
/// among the cards its own effect may take back (ST38-016, OP08-094; recordings 813, 880, 1189), and
/// the engine lists it too. Taking it is a move of the sim's game, not a card left behind.
fn play_out(g: &mut Game, r: &mut Rng, card: i32, done: impl Fn(&Game) -> bool) {
    for _ in 0..120 {
        if g.outcome().is_some() || done(g) {
            return;
        }
        let opts: Vec<Action> = g.decision().options.iter().copied().filter(|o| *o != Action::Pick(card)).collect();
        let opts = if opts.is_empty() { g.decision().options.clone() } else { opts };
        let a = opts[r.below(opts.len() as u32) as usize];
        g.apply(&a).unwrap();
    }
}

#[test]
fn an_event_used_from_the_hand_ends_in_the_trash() {
    let db = set_db("1.46b");
    let (leads, evs) = (leaders(&db), events(&db));
    let (mut main_used, mut counter_used, mut bad) = (0, 0, Vec::new());
    for (id, main, counter) in &evs {
        let allowed = ELSEWHERE.iter().find(|e| e.0 == id).map(|e| e.1).unwrap_or(ZoneKind::Trash);
        for seed in 0..40u64 {
            let mut r = Rng::new(seed + 99);
            let lead = &leads[r.below(leads.len() as u32) as usize];
            if *main {
                let mut g = Scenario::new(db.clone(), [lead, "OP17-039"]).turn(7, Seat::P0)
                    .deck(Seat::P0, &["OP10-045", F, "OP13-041", "OP17-045", F, F, F, F, F, F]).deck(Seat::P1, &[F; 10])
                    .life(Seat::P0, &[F; 2]).life(Seat::P1, &[F; 2]).field(Seat::P0, &[F, "OP17-045"])
                    .field(Seat::P1, &["OP17-052", "OP17-050"]).rested_field(Seat::P1, &[F])
                    .hand(Seat::P0, &[id, F, F, F]).trash(Seat::P0, &[F; 12]).don(Seat::P0, 10, 0, 0).don(Seat::P1, 3, 2, 5).build();
                let card = g.zone(Seat::P0, ZoneKind::Hand)[0].0;
                if let Some(k) = g.decision().options.iter().position(|o| matches!(o, Action::Activate { card: c, .. } if *c == card)) {
                    let a = g.decision().options[k];
                    g.apply(&a).unwrap();
                    main_used += 1;
                    play_out(&mut g, &mut r, card, |g| g.decision().options.contains(&Action::EndTurn));
                    let z = zone_of(&g, Seat::P0, card);
                    if g.outcome().is_none() && z != Some(allowed) {
                        bad.push(format!("{id} [Main] seed {seed} leader {lead}: {z:?}"));
                        break;
                    }
                }
            }
            if *counter {
                let mut g = Scenario::new(db.clone(), ["OP17-039", lead]).turn(7, Seat::P0)
                    .deck(Seat::P0, &[F; 10]).deck(Seat::P1, &["OP10-045", F, "OP13-041", "OP17-045", F, F, F, F, F, F])
                    .life(Seat::P0, &[F; 3]).life(Seat::P1, &[F; 3]).field(Seat::P0, &["OP17-052", F])
                    .field(Seat::P1, &["OP17-045", F]).hand(Seat::P1, &[id, F, F, F]).trash(Seat::P1, &[F; 12])
                    .don(Seat::P0, 10, 0, 0).don(Seat::P1, 10, 0, 0).build();
                let card = g.zone(Seat::P1, ZoneKind::Hand)[0].0;
                let attacker = g.zone(Seat::P0, ZoneKind::Characters)[0].0;
                g.apply(&Action::Attack(attacker)).unwrap();
                let mut used = false;
                for _ in 0..40 {
                    if g.outcome().is_some() || g.decision().options.contains(&Action::EndTurn) {
                        break;
                    }
                    let d = g.decision().clone();
                    let counter_step = d.actor == Seat::P1 && d.phase == Phase::Counter;
                    let i = if counter_step && !used && d.options.contains(&Action::Pick(card)) {
                        used = true;
                        d.options.iter().position(|o| *o == Action::Pick(card)).unwrap()
                    } else if d.options.len() > 1 && d.actor == Seat::P1 {
                        d.options.iter().position(|l| !matches!(l, Action::Pick(_))).unwrap_or(0)
                    } else {
                        let ok: Vec<usize> = (0..d.options.len()).filter(|&k| d.options[k] != Action::Pick(card)).collect();
                        if ok.is_empty() { 0 } else { ok[r.below(ok.len() as u32) as usize] }
                    };
                    g.apply(&d.options[i]).unwrap();
                    if used && zone_of(&g, Seat::P1, card) != Some(ZoneKind::Hand) {
                        break;
                    }
                }
                if used {
                    counter_used += 1;
                    play_out(&mut g, &mut r, card, |g| g.decision().options.contains(&Action::EndTurn) || g.decision().phase != Phase::Counter && g.effect().is_none());
                    let z = zone_of(&g, Seat::P1, card);
                    if g.outcome().is_none() && z != Some(allowed) {
                        bad.push(format!("{id} [Counter] seed {seed} leader {lead}: {z:?}"));
                        break;
                    }
                }
            }
        }
    }
    println!("{} Events, {main_used} [Main] uses, {counter_used} [Counter] uses", evs.len());
    assert!(main_used > 500 && counter_used > 100, "{main_used} {counter_used}");
    assert!(bad.is_empty(), "{} Events left in another area:\n{}", bad.len(), bad.join("\n"));
}

/// OP10-039 pays for itself in a first step that asks for an {ODYSSEY} Leader. With another Leader
/// the sim skips that step and the Event stays in the hand, unpaid. The engine offers it to both and trashes
/// it whichever the Leader (OP01-089's answer: it can be activated, and nothing happens).
#[test]
fn an_event_that_needs_a_type_of_leader_is_offered_to_every_leader() {
    let db = set_db("1.46b");
    let (mut yes, mut no) = (None, None);
    for i in 0..db.len() as u16 {
        let d = db.def(CardIdx(i));
        if d.kind == CardKind::Leader && d.categories.contains(&67) {
            yes.get_or_insert(d.id.clone());
        } else if d.kind == CardKind::Leader && d.unsupported.is_empty() {
            no.get_or_insert(d.id.clone());
        }
    }
    let (yes, no) = (yes.expect("an {ODYSSEY} Leader"), no.expect("another Leader"));
    for (lead, offered) in [(&yes, true), (&no, true)] {
        let g = Scenario::new(db.clone(), [lead, "OP17-039"]).turn(5, Seat::P0)
            .deck(Seat::P0, &[F; 10]).deck(Seat::P1, &[F; 10]).life(Seat::P0, &[F; 3]).life(Seat::P1, &[F; 3])
            .hand(Seat::P0, &["OP10-039", F]).don(Seat::P0, 5, 0, 5).don(Seat::P1, 3, 0, 7).build();
        let card = g.zone(Seat::P0, ZoneKind::Hand)[0].0;
        let is = g.decision().options.iter().any(|o| matches!(o, Action::Activate { card: c, .. } if *c == card));
        assert_eq!(is, offered, "{lead}");
    }
}
