//! Random games of everything the engine plays, the 131 cards wave 7 freed and those of waves 5 and 6 among them, with a seat
//! copy and a board for each seat at every decision: what a seat is shown and told never depends on
//! a card it can't know, a DON!! pick is the same in the copy, and each seat keeps its 10 DON!!. The
//! seeds differ from wave 5's, and half of the decks lead with the wave's cards. Run with
//! `cargo test --release -p optcg_play --test wave7_games -- --ignored --nocapture` (`RV_GAMES`, `RV_SEEDS`).
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;

use optcg_cards::{DeckFormat, DeckList, fits_leader, idle_under, problems, CardSets, CardDb, CardIdx, CardKind, Deck, parse_deck};
use optcg_core::setup::new_game_unchecked;
use optcg_core::bot::RandomBot;
use optcg_core::effects::ORDER_BASE;
use optcg_core::rng::Rng;
use optcg_core::knowledge::Knowledge;
use optcg_core::{Action, Event, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;

fn db() -> Arc<CardDb> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let sets = CardSets::find(&root);
    assert_eq!(sets.current_name(), Some("1.46b"));
    sets.current().expect("the newest set")
}

fn held_back() -> Vec<String> {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cards/held-back.txt")).expect("held-back.txt");
    text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_whitespace().next()).map(str::to_owned).collect()
}

fn uses_a_wave_5_or_6_piece(a: &optcg_cards::v3::Action) -> bool {
    let p = &a.proc;
    p.self_rested_characters > 0
        || p.pre_ally_original_power_or_lower > 0
        || p.cost_zero_or_x_or_more_exists > 0
        || p.cost_zero_exists
        || p.by_text_opp_cost_zero_exists
        || p.don_x_less_than_opp > 0
        || p.don_x_or_less > 0
        || p.on_rest
        || p.power_x_or_more > 0
        || p.hand_x_or_more > 0
        || a.steps.iter().any(|s| {
            let (e, d) = (&s.effect, &s.details);
            d.self_rested_characters > 0
                || d.opp_power_x_or_more > 0
                || d.can_use_on_plays
                || d.facedown_life > 0
                || d.ally_cost_or_more > 0
                || e.lose_blocker
                || e.optional_return_don
                || e.buff_power_to_owners_end != 0
                || e.trash_opp_life > 0
                || e.unblockable
                || s.targets.iter().any(|t| t.override_ui_target_count > 0 || !t.only_strike_types.is_empty() || t.power_zero || t.by_text_power_is_zero || t.has_blocker)
        })
        || uses_a_wave_5_or_6_piece_only(a)
}

fn uses_a_wave_5_or_6_piece_only(a: &optcg_cards::v3::Action) -> bool {
    let p = &a.proc;
    p.life_x_or_less > 0
        || p.facedown_life > 0
        || p.pre_ko
        || p.on_ko_effect_only
        || !p.name_in_your_deploy.is_empty()
        || p.self_attached_don > 0
        || a.steps.iter().any(|s| {
            let (e, d) = (&s.effect, &s.details);
            e.take_top_life
                || e.take_bottom_life
                || e.flip_top_life_up > 0
                || e.forced_face_up
                || e.send_to_top_life
                || e.send_to_bottom_life
                || e.trash_top_life
                || e.gain_can_attack_active
                || e.double_attack
                || d.life_x_or_more > 0
                || d.opp_life_x_or_less > 0
                || !d.category_in_play_required.is_empty()
                || !d.field_is_only_category.is_empty()
                || d.leader_color_count_or_more > 0
                || d.character_cost_x_or_more > 0
                || s.targets.iter().any(|t| t.cost_don_or_less || t.original_power_x_or_more > 0)
        })
}

fn deck(db: &CardDb, leader: CardIdx, r: &mut Rng) -> Option<(Deck, DeckFormat)> {
    let held = held_back();
    let l = db.def(leader);
    for format in [DeckFormat::Standard, DeckFormat::Unlimited] {
        let mut pool: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| {
            let d = db.def(i);
            !held.contains(&d.id) && d.unsupported.is_empty() && !d.actions.is_empty() && fits_leader(l, d, format, db) && !idle_under(l, d)
        }).collect();
        for _ in 0..30 {
            r.shuffle(&mut pool);
            if r.below(4) != 0 {
                // Three decks in four are full of the cards of the waves: they come first.
                pool.sort_by_key(|&i| !db.def(i).actions.iter().any(uses_a_wave_5_or_6_piece));
            }
            let mut list = DeckList { leader: Some(l.id.clone()), format, ..DeckList::default() };
            let mut left = 50u8;
            for &i in &pool {
                let n = left.min(4);
                if n == 0 { break; }
                list.cards.push((db.def(i).id.clone(), n));
                left -= n;
            }
            if !problems(&list, db).is_empty() { continue; }
            let d = parse_deck(&list.copy_text(), db).expect("parses");
            return Some((d, format));
        }
    }
    None
}

#[derive(Default)]
struct Out { don_picks: u64, games: u64, decisions: u64, longest: usize, bad: Vec<String>, started: BTreeMap<String, u32>, forced: u64, forced_by: BTreeSet<String>, leaks: Vec<String>, boards: u64, cards: BTreeSet<String>, over: u64 }

fn play(db: &Arc<CardDb>, decks: [Deck; 2], seed: u64, out: &mut Out, last: &mut String) {
    let first = if seed.is_multiple_of(2) { Seat::P0 } else { Seat::P1 };
    let mut g = new_game_unchecked(Arc::clone(db), decks, first, seed);
    let mut bots = RandomBot::pair(seed);
    let mut copies = Rng::new(seed ^ 0xABCD_1234);
    let mut n = 0;
    while g.outcome().is_none() {
        assert!(n < 3000, "not over after 3000 decisions");
        let actor = g.decision().actor;
        assert!(!g.decision().options.is_empty(), "nobody can move");
        let options = g.decision().options.clone();
        let forced = g.effect().is_some_and(|e| g.card(e.card).owner != actor) && g.phase().sim_name() != "x";
        let pick = bots[actor.index()].choose(&g.view(actor), &options);
        let action = options[pick];
        *last = format!("decision {n} {actor:?} {action:?} effect {:?}", g.effect().map(|e| db.def(g.card(e.card).card).id.clone()));
        if forced {
            out.forced += 1;
            out.forced_by.insert(db.def(g.card(g.effect().unwrap().card).card).id.clone());
        }
        if std::env::var("RV_DEBUG").is_ok() {
            eprintln!("decision {n} {actor:?} phase {:?} effect {:?} shown {:?} options {:?} arranging {:?}", g.phase(), g.effect(), g.shown(), options, g.arranging(actor));
        }
        // Every decision for the seat acting, and both seats' boards.
        let mut copy = g.seat_copy(actor, copies.next_u64());
        assert_eq!(copy.view(actor), g.view(actor), "the copy's view");
        assert_eq!(copy.decision().options, options, "the copy's options");
        copy.apply(&action).unwrap_or_else(|e| panic!("the copy refused {action:?}: {e}"));
        for s in Seat::BOTH {
            let d = g.don(s);
            let given: u8 = [ZoneKind::Leader, ZoneKind::Characters]
                .into_iter()
                .flat_map(|z| g.zone(s, z))
                .map(|(u, _)| g.card(u).don)
                .sum();
            assert_eq!(d.deck + d.active + d.rested + given, 10, "{last}: {s:?} keeps its 10 DON!!");
            assert!(g.held_within_counts(), "{last}: {s:?}: held DON!! are part of the cost area");
            if matches!(action, Action::PickDon(_)) {
                out.don_picks += 1;
            }
        }
        if let Some(looker) = g.looker()
            && g.effect_step(actor).is_some_and(|s| s.target.top_deck_card)
            && !g.shown().is_empty()
        {
            assert_eq!(looker, actor, "{last}: the step's words say 'the cards you're looking at'");
        }
        let name_only: Vec<(usize, optcg_core::Uid)> = Seat::BOTH
            .into_iter()
            .flat_map(|s| {
                g.zone(s.other(), ZoneKind::Deck).into_iter().map(|(u, _)| u).map(move |u| (s.index(), u))
            })
            .filter(|&(s, u)| g.card(u).known[s].identity && !g.card(u).known[s].position)
            .collect();
        {
            for me in Seat::BOTH {
                let c = g.seat_copy(me, copies.next_u64());
                out.boards += 1;
                let what = if build_board(&g, me, false) != build_board(&c, me, false) { "board" }
                    else if my_options(&g, me) != my_options(&c, me) { "options" }
                    else { "" };
                if !what.is_empty() && out.leaks.len() < 10 { out.leaks.push(format!("seed {seed} {last} {me:?}: {what}")); }
            }
            for o in &options {
                if let Action::Pick(u) = *o && u < ORDER_BASE {
                    let c = g.card(u);
                    if c.owner != actor && g.zone(c.owner, ZoneKind::Hand).iter().any(|&(x, _)| x == u) && out.leaks.len() < 10 {
                        out.leaks.push(format!("seed {seed} {last}: {actor:?} is offered {u} in the other hand"));
                    }
                }
            }
        }
        let mut seen_before = std::collections::HashSet::new();
        for owner in Seat::BOTH {
            for z in ZoneKind::ALL {
                for (u, _) in g.zone(owner, z) {
                    for s in Seat::BOTH {
                        if g.card(u).known[s.index()].identity {
                            seen_before.insert((s.index(), u));
                        }
                    }
                }
            }
        }
        let ev = g.apply(&action).unwrap_or_else(|e| panic!("refused {action:?}: {e}"));
        let revealed: Vec<optcg_core::Uid> = ev.iter().filter_map(|e| if let Event::Revealed { uid } = *e { Some(uid) } else { None }).collect();
        for e in ev {
            for s in Seat::BOTH {
                let words = e.describe(&g, s);
                // A seat that knew the card when it moved was told its name then, though a draw in the
                // same batch may have cost it that knowledge since (one copy of each name it only knew by name).
                if let Event::Moved { uid, .. } = e && !g.card(uid).known[s.index()].identity && !seen_before.contains(&(s.index(), uid)) {
                    assert!(!words.contains(&db.def(g.card(uid).card).name), "{words}");
                }
                if let Event::Moved { uid, from: ZoneKind::Deck, to, .. } = e
                    && !to.is_open()
                    && name_only.contains(&(s.index(), uid))
                    && !revealed.contains(&uid)
                {
                    assert!(!words.contains(&db.def(g.card(uid).card).name), "{last}: {words} names a card {s:?} knew by name only");
                }
            }
            if let Event::EffectStarted { uid, .. } = e { *out.started.entry(db.def(g.card(uid).card).id.clone()).or_default() += 1; }
        }
        // Life cards: a face-up one is known to both, and a seat's view lists exactly the face-up
        // cards of the other side; a face-down card a seat doesn't know is never named to it.
        for owner in Seat::BOTH {
            let up: Vec<bool> = g.zone(owner, ZoneKind::Life).iter().map(|&(u, _)| g.card(u).face_up).collect();
            for (&(u, _), &is_up) in g.zone(owner, ZoneKind::Life).iter().zip(&up) {
                if is_up {
                    assert_eq!(g.card(u).known, [Knowledge::FULL; 2], "{last}: a face-up Life card is known to both");
                }
            }
            for s in Seat::BOTH {
                let side = if s == owner { g.view(s).me } else { g.view(s).opp };
                assert_eq!(side.life_face_up.len(), up.iter().filter(|&&x| x).count(), "{last}: the view lists the face-up cards");
                let places: Vec<u8> = up.iter().enumerate().filter(|&(_, &x)| x).map(|(i, _)| i as u8).collect();
                assert_eq!(side.life_face_up_at, places, "{last}: and where each lies");
            }
        }
        n += 1;
        out.decisions += 1;
    }
    out.longest = out.longest.max(n);
    out.games += 1;
}

#[test]
#[ignore]
fn random_games_of_the_wave_7_cards_show_each_seat_only_what_it_may_know() {
    let games: u64 = std::env::var("RV_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(2000);
    let db = db();
    let leaders: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| db.def(i).kind == CardKind::Leader && db.def(i).unsupported.is_empty()).collect();
    let mut r = Rng::new(20_261_231);
    let usable: Vec<CardIdx> = leaders.iter().copied().filter(|&l| deck(&db, l, &mut r).is_some()).collect();
    println!("leaders on the list {:?}, with a legal deck {:?}", leaders.iter().map(|&l| db.def(l).id.clone()).collect::<Vec<_>>(), usable.iter().map(|&l| db.def(l).id.clone()).collect::<Vec<_>>());
    // RV_SEEDS=1736,287 plays only those seeds.
    let seeds: Vec<u64> = match std::env::var("RV_SEEDS") {
        Ok(list) => list.split(',').filter_map(|s| s.trim().parse().ok()).collect(),
        Err(_) => (0..games).collect(),
    };
    let outs: Vec<Out> = std::thread::scope(|s| {
        let seeds = &seeds;
        let hs: Vec<_> = (0..2u64).map(|t| { let (db, usable) = (&db, &usable); s.spawn(move || {
            let mut out = Out::default();
            for seed in seeds.iter().copied().skip(t as usize).step_by(2) {
                let mut r = Rng::new(seed * 104_729 + 11);
                let mut two = || { let l = usable[r.below(usable.len() as u32) as usize]; deck(db, l, &mut r).expect("a deck").0 };
                let decks = [two(), two()];
                for d in &decks { for &c in &d.cards { out.cards.insert(db.def(c).id.clone()); } }
                let mut last = String::new();
                let res = catch_unwind(AssertUnwindSafe(|| play(db, decks.clone(), seed, &mut out, &mut last)));
                if let Err(e) = res {
                    let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
                    if out.bad.len() < 20 { out.bad.push(format!("seed {seed} {last}: {}", m.chars().take(300).collect::<String>())); }
                    out.over += 1;
                }
            }
            out
        }) }).collect();
        hs.into_iter().map(|h| h.join().expect("thread")).collect()
    });
    let (mut cards, mut started, mut fb) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut bad = 0;
    for o in &outs {
        println!("games {} decisions {} longest {} failed {} boards {} forced {} DON!! picks {} leaks {:#?} bad {:#?}", o.games, o.decisions, o.longest, o.over, o.boards, o.forced, o.don_picks, o.leaks, o.bad);
        cards.extend(o.cards.iter().cloned()); started.extend(o.started.keys().cloned()); fb.extend(o.forced_by.iter().cloned());
        bad += o.over as usize + o.leaks.len();
    }
    let listed: BTreeSet<String> = (0..db.len() as u16).map(|i| db.def(CardIdx(i))).filter(|d| d.unsupported.is_empty() && !d.actions.is_empty()).map(|d| d.id.clone()).collect();
    let freed: BTreeSet<String> = (0..db.len() as u16)
        .map(|i| db.def(CardIdx(i)))
        .filter(|d| d.unsupported.is_empty() && d.actions.iter().any(uses_a_wave_5_or_6_piece))
        .map(|d| d.id.clone())
        .collect();
    println!("wave 5 to 7 cards: {} in decks, {} started an effect, of {}; never started: {:?}", freed.intersection(&cards).count(), freed.intersection(&started).count(), freed.len(), freed.difference(&started).collect::<Vec<_>>());
    println!("cards in decks {} of {} playable; effects started by {} cards; effects of the other player resolved: {fb:?}", cards.len(), listed.len(), started.len());
    println!("never in a deck: {:?}", listed.difference(&cards).collect::<Vec<_>>());
    assert_eq!(bad, 0);
}
