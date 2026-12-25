mod common;

use std::collections::BTreeMap;

use common::*;
use optcg_core::{Action, Event, Game, ZoneKind};
use optcg_simfmt::log::{LogMemory, log_lines_tracked};
use optcg_simfmt::{from_sim_action, import_table, log_lines};
use serde_json::Value;

fn known(pairs: &[(&str, i64)]) -> BTreeMap<String, i64> {
    pairs.iter().map(|&(k, v)| (k.to_owned(), v)).collect()
}

fn recorded_lines(m: &Value) -> Vec<String> {
    m["log"]
        .as_array()
        .expect("log")
        .iter()
        .map(|l| l.as_str().expect("a line").to_owned())
        .collect()
}

/// The game at recorded move `i` of game `id`.
fn game_at(id: i64, i: usize) -> Game {
    let saved = saved_games().iter().find(|g| g.id == id).expect("the game");
    import_table(db(), saved.state(i), saved.first, 1).expect("the table imports")
}

fn uid_of_id(g: &Game, seat: optcg_core::Seat, zone: ZoneKind, id: &str) -> i32 {
    let db = db();
    g.zone(seat, zone)
        .into_iter()
        .find(|&(_, c)| db.def(c).id == id)
        .unwrap_or_else(|| panic!("{id} in {seat:?}'s {zone:?}"))
        .0
}

fn fields(line: &str) -> Vec<&str> {
    line.split('|').collect()
}

/// The first recorded counter the engine takes: the game before and after it, its events and the card.
fn first_counter() -> (Game, Game, Vec<Event>, i32) {
    for saved in saved_games() {
        for m in &saved.moves {
            if m["state"]["phase"] != "Attack_WaitOnCounters" {
                continue;
            }
            let Ok(mut g) = import_table(db(), &m["state"], saved.first, 1) else {
                continue;
            };
            let v = &m["actions"][m["chosen"].as_u64().unwrap() as usize];
            let before = g.clone();
            if let Ok(Action::Pick(uid)) = from_sim_action(&g, v)
                && let Ok(events) = g.apply(&Action::Pick(uid))
                && events.iter().any(|e| matches!(e, Event::Countered { .. }))
            {
                return (before, g, events, uid);
            }
        }
    }
    panic!("no recorded counter");
}

#[test]
fn rz1_format_parses_like_reveals_py() {
    use optcg_core::Seat::P0;
    // 1000006 move 2: seat 0 has Mr.3 (OP09-056) in hand and 1 active DON!!.
    let mut g = game_at(1000006, 2);
    let mr3 = uid_of_id(&g, P0, ZoneKind::Hand, "OP09-056");
    let mut seq = 0;

    // A draw (that the table shows as a hand card) and a reveal of it.
    let drawn = log_lines(
        &g,
        &[
            Event::Drew { seat: P0, uid: mr3 },
            Event::Revealed { uid: mr3 },
        ],
        &mut seq,
    );
    let draw = drawn
        .iter()
        .find(|l| l.starts_with("RZ1|"))
        .expect("a move record");
    let f = fields(draw);
    assert_eq!(f.len(), 14, "{draw}");
    assert_eq!(
        (f[2], f[3], f[4], f[6]),
        ("1", "OP09-056", "0", "1"),
        "owner 1 draws a card from deck 0 to hand 1"
    );
    assert_eq!((f[8], f[9]), ("1", "0"), "the reveal text, not the flags, says seat 1 saw it");
    assert_eq!(seq, 1);

    // A play: hand 1 to the Character area 2, after the DON!! that paid for it.
    let events = g.apply(&Action::Deploy(mr3)).expect("deploy");
    let played = log_lines(&g, &events, &mut seq);
    let records: Vec<Vec<&str>> = played
        .iter()
        .filter(|l| l.starts_with("RZ1|"))
        .map(|l| fields(l))
        .collect();
    assert_eq!(records.len(), 2, "{played:?}");
    assert!(records.iter().all(|f| f.len() == 14));
    assert_eq!(
        (records[0][3], records[0][4], records[0][6], records[0][10]),
        ("Don", "5", "5", "1"),
        "a DON!! rests in place"
    );
    assert_eq!(
        (records[1][2], records[1][3], records[1][4], records[1][6]),
        ("1", "OP09-056", "1", "2")
    );

    // A trash: a counter, hand 1 to trash 6.
    let (before, c, events, counter) = first_counter();
    let owner = c.card(counter).owner;
    let trashed = log_lines(&c, &events, &mut seq);
    let record = trashed
        .iter()
        .find(|l| l.starts_with("RZ1|"))
        .expect("a move record");
    let f = fields(record);
    assert_eq!(f.len(), 14);
    let id = db().def(c.card(counter).card).id.clone();
    assert_eq!(
        (f[2], f[3], f[4], f[6]),
        (if owner == P0 { "1" } else { "2" }, id.as_str(), "1", "6")
    );

    // The real tracker reads them the same way: the reveal makes the card known in hand, and the
    // play and the trash take it out again.
    let seen = log_lines(
        &before,
        &[
            Event::Drew {
                seat: owner,
                uid: counter,
            },
            Event::Revealed { uid: counter },
        ],
        &mut seq,
    );
    let after = python_known_in_hand(&[drawn, played, seen, trashed]);
    let mine = |n| {
        if owner == P0 {
            [known(&[(id.as_str(), n)]), known(&[])]
        } else {
            [known(&[]), known(&[(id.as_str(), n)])]
        }
    };
    assert_eq!(
        after[0],
        [known(&[("OP09-056", 1)]), known(&[])],
        "revealed on drawing"
    );
    assert_eq!(
        after[1],
        [known(&[]), known(&[])],
        "left the hand by a play"
    );
    assert_eq!(
        after[2],
        mine(1),
        "a card is known to be in its owner's hand"
    );
    assert_eq!(
        after[3],
        [known(&[]), known(&[])],
        "left the hand by a counter"
    );
}

/// The lines the engine writes, compared with the recorded ones: moves of cards, moves of DON!!,
/// and the English lines the engine writes. Slots, ids and everything else the Python readers
/// don't use are left out (the power and cost deltas too: a passive that changes a played card's
/// cost, like Cabaji's, belongs to the effects), as are the records that change a card in place without moving it
/// (a refresh, a reveal marker), which the engine doesn't write.
#[derive(Debug, PartialEq)]
enum Line {
    Card(Vec<String>),
    Don(Vec<String>),
    Text(String),
}

fn classify(lines: &[String]) -> Vec<Line> {
    let pick = |f: &[&str], idx: &[usize]| idx.iter().map(|&i| f[i].to_owned()).collect::<Vec<_>>();
    let mut out = Vec::new();
    for l in lines {
        let f = fields(l);
        if f.len() == 14 && f[0] == "RZ1" && f[1].bytes().all(|b| b.is_ascii_digit()) {
            let in_place = f[4] == f[6] && f[5] == f[7];
            if f[3] == "Don" {
                if !(in_place && f[10] == "0") {
                    out.push(Line::Don(pick(&f, &[2, 4, 6, 10])));
                }
            } else if f[6] == "1" {
                // A solo sim game flags every card going to a hand as seen by both seats; the
                // engine writes who really saw it. The trackers' outputs are compared instead.
                out.push(Line::Card(pick(&f, &[2, 3, 4, 6, 10])));
            } else if !in_place {
                out.push(Line::Card(pick(&f, &[2, 3, 4, 6, 8, 9, 10])));
            }
        } else if l.starts_with("[You] Deploy ")
            || l.starts_with("[Opponent] Deploy ")
            || l.starts_with("[You] Attach ")
            || l.starts_with("[Opponent] Attach ")
            || l.starts_with("[] Drew card from deck: ")
            || l.starts_with("[You] Discard ")
            || l.starts_with("[Opponent] Discard ")
            || l.contains("Reveal and Draw")
            || l.contains(" revealed: ")
        {
            out.push(Line::Text(l.clone()));
        }
    }
    out
}

#[test]
fn attach_line_text_matches_sim() {
    // 1000006 step 11: two DON!! went to Buggy at once. Take them back off the recorded table,
    // give them again as two engine moves, and the line is the one the sim wrote.
    let saved = saved_games()
        .iter()
        .find(|g| g.id == 1000006)
        .expect("game");
    let i = saved
        .moves
        .iter()
        .position(|m| {
            recorded_lines(m)
                .iter()
                .any(|l| l.contains("Attach 2 Don to Buggy"))
        })
        .expect("the attach line");
    let mut table = saved.state(i).clone();
    assert_eq!(table["players"][0]["leader"]["don"], 2);
    table["players"][0]["leader"]["don"] = 0.into();
    let active = table["players"][0]["don_active"].as_u64().unwrap();
    table["players"][0]["don_active"] = (active + 2).into();
    let mut g = import_table(db(), &table, saved.first, 1).expect("imports");
    let mut events = g.apply(&Action::AttachDon(1)).expect("attach");
    events.extend(g.apply(&Action::AttachDon(1)).expect("attach"));
    let mut seq = 164;
    let lines = log_lines(&g, &events, &mut seq);
    let want =
        "[You] Attach 2 Don to Buggy [<mark><link=\"OP09-042\">OP09-042</link></mark>] (2 Total)";
    assert!(
        recorded_lines(&saved.moves[i]).iter().any(|l| l == want),
        "the shape the sim wrote"
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.contains("Attach"))
            .collect::<Vec<_>>(),
        [want]
    );
    // Two records, DON!! from the cost area (5) to attached (9).
    let don: Vec<_> = classify(&lines)
        .into_iter()
        .filter(|l| matches!(l, Line::Don(_)))
        .collect();
    assert_eq!(don.len(), 2);
    assert!(
        don.iter()
            .all(|l| *l == Line::Don(["1", "5", "9", "0"].map(str::to_owned).to_vec()))
    );
    assert_eq!(seq, 166);
}

/// For every recorded action of a kind the engine writes lines for, the lines it writes for the
/// action are the start of the lines the sim logged before the next decision (an effect that
/// goes on past the action, or the rest of a turn, is more than the action itself).
#[test]
fn log_lines_match_recorded_deploys_attaches_and_draws() {
    let db = db();
    let mut counts: BTreeMap<&str, [u32; 2]> = BTreeMap::new();
    for saved in saved_games() {
        for pair in saved.moves.windows(2) {
            let (m, next) = (&pair[0], &pair[1]);
            if m["state"]["phase"] != "PlayerTurn_Action"
                || next["step"].as_i64() != Some(m["step"].as_i64().unwrap() + 1)
            {
                continue;
            }
            let Ok(mut g) = import_table(db.clone(), &m["state"], saved.first, 1) else {
                continue;
            };
            let v = &m["actions"][m["chosen"].as_u64().unwrap() as usize];
            let a = from_sim_action(&g, v).expect("translates");
            let kind = match a {
                Action::Deploy(_) => "deploy",
                Action::AttachDon(_) => "attach",
                Action::EndTurn => "end turn",
                _ => continue,
            };
            let Ok(events) = g.apply(&a) else {
                continue;
            };
            let mut seq = 0;
            let ours = classify(&log_lines(&g, &events, &mut seq));
            let mut theirs = classify(&recorded_lines(next));
            // The sim's DON!! refresh untaps come with no event; a turn's own records are only
            // compared for the cards that move.
            if kind == "end turn" {
                theirs.retain(|l| !matches!(l, Line::Don(f) if f[1] == "9"));
            }
            let ours: Vec<Line> = if kind == "end turn" {
                ours.into_iter()
                    .filter(|l| !matches!(l, Line::Don(f) if f[1] == "9"))
                    .collect()
            } else {
                ours
            };
            assert!(
                theirs.len() >= ours.len() && theirs[..ours.len()] == ours[..],
                "game {} step {} {kind}:\nengine {ours:?}\nsim    {theirs:?}",
                saved.id,
                m["step"]
            );
            counts.entry(kind).or_default()[usize::from(theirs.len() > ours.len())] += 1;
        }
    }
    println!("(exactly the sim's lines, the sim's lines went on) per action: {counts:?}");
    for kind in ["deploy", "attach", "end turn"] {
        assert!(
            counts[kind][0] > 100 || kind == "deploy",
            "{kind}: {:?}",
            counts[kind]
        );
    }
    assert!(counts["deploy"][0] > 50, "{:?}", counts["deploy"]);
}

#[test]
fn reveal_lines_match_recorded_text() {
    use optcg_core::Seat::P1;
    // Mr.3 (OP09-056) looks, reveals Cross Guild and takes it: "Reveal and Draw". The real engine
    // plays it: deploy Mr.3, then pick the card, as the recording did.
    let saved = saved_games()
        .iter()
        .find(|g| g.id == 1000006)
        .expect("game");
    let mut g = game_at(1000006, 2);
    let mut seq = 126;
    let mut engine_lines = Vec::new();
    for mi in [2usize, 3] {
        let m = &saved.moves[mi];
        let v = &m["actions"][m["chosen"].as_u64().unwrap() as usize];
        let a = from_sim_action(&g, v).expect("translates");
        let events = g.apply(&a).expect("the recorded move");
        engine_lines.extend(log_lines(&g, &events, &mut seq));
    }
    let reveal = |lines: &[String]| -> Vec<Line> {
        classify(lines)
            .into_iter()
            .filter(|l| matches!(l, Line::Text(t) if t.contains("Reveal and Draw")))
            .collect()
    };
    let sim_lines: Vec<String> = [3usize, 4].iter().flat_map(|&i| recorded_lines(&saved.moves[i])).collect();
    assert_eq!(reveal(&engine_lines).len(), 1, "{engine_lines:?}");
    assert_eq!(reveal(&engine_lines), reveal(&sim_lines));
    assert_eq!(
        python_known_in_hand(&[engine_lines])[0][0],
        python_known_in_hand(&[sim_lines])[0][0],
        "the tracker knows the same revealed card"
    );

    // Rocks D. Xebec (OP17-039) reveals the top card, and the draw 2 takes it and the next.
    let i = saved
        .moves
        .iter()
        .position(|m| recorded_lines(m).iter().any(|l| l.contains(" revealed: ")))
        .expect("a Rocks reveal");
    let g = game_at(1000006, i);
    let hand = g.zone(P1, ZoneKind::Hand);
    let (first, second) = (hand[hand.len() - 2].0, hand[hand.len() - 1].0);
    let trashed = g
        .zone(P1, ZoneKind::Trash)
        .last()
        .expect("a trashed card")
        .0;
    let leader = g.zone(P1, ZoneKind::Leader)[0].0;
    let events = [
        Event::Moved {
            uid: trashed,
            from: ZoneKind::Hand,
            to: ZoneKind::Trash,
            visible_to: [true, true],
        },
        Event::EffectStarted {
            uid: leader,
            action: 0,
        },
        Event::Revealed { uid: first },
        Event::Drew {
            seat: P1,
            uid: first,
        },
        Event::Drew {
            seat: P1,
            uid: second,
        },
    ];
    let ours = classify(&log_lines(&g, &events, &mut seq));
    let theirs: Vec<Line> = classify(&recorded_lines(&saved.moves[i]))
        .into_iter()
        .filter(|l| !matches!(l, Line::Text(t) if t.contains("Drew card from deck")))
        .collect();
    let ours: Vec<Line> = ours
        .into_iter()
        .filter(|l| !matches!(l, Line::Text(t) if t.contains("Drew card from deck")))
        .collect();
    assert_eq!(ours, theirs);
    assert!(
        ours.iter()
            .any(|l| matches!(l, Line::Text(t) if t.contains(" revealed: ")))
    );

    // The real tracker reads the engine's lines and the sim's alike: only the revealed card is known.
    let engine: Vec<String> = log_lines(&g, &events, &mut seq);
    let sim = recorded_lines(&saved.moves[i]);
    let ours = python_known_in_hand(&[engine]);
    let theirs = python_known_in_hand(&[sim]);
    assert_eq!(ours, theirs);
    assert_eq!(ours[0][1], known(&[("OP17-040", 1)]));
}

/// Rocks D. Xebec (OP17-039) reveals the top card as its look starts (the sim logs
/// `Log.ActionReveal` in `StartV3TopDeck` 28236), and the draw 2 that takes it comes after the next
/// question. The real engine plays game 1000000's trash pick and that question.
#[test]
fn rocks_reveal_is_written_as_it_happens_not_with_the_draw() {
    use optcg_core::Seat::P1;
    let saved = saved_games().iter().find(|g| g.id == 1000000).expect("game");
    let mut g = game_at(1000000, 16);
    g.apply(&Action::Attack(-1)).expect("Rocks attacks");
    g.apply(&Action::Pick(1)).expect("the Leader");
    let m = &saved.moves[17];
    let v = &m["actions"][m["chosen"].as_u64().unwrap() as usize];
    let mut seq = 135;
    let events = g.apply(&from_sim_action(&g, v).expect("translates")).expect("the trash pick");
    assert!(!events.iter().any(|e| matches!(e, Event::Drew { .. })), "{events:?}");
    let revealing = log_lines(&g, &events, &mut seq);
    assert!(revealing.iter().any(|l| l.contains(" revealed: ")), "{revealing:?}");
    let choice = g.decision().options[0];
    assert!(matches!(choice, Action::Button { .. }), "{choice:?}");
    let drew = g.apply(&choice).expect("draw 2");
    let drawing = log_lines(&g, &drew, &mut seq);
    let ours = python_known_in_hand(&[revealing, drawing]);
    let theirs = python_known_in_hand(&[recorded_lines(&saved.moves[18])]);
    assert_eq!(ours.last().unwrap()[P1.index()], theirs[0][P1.index()]);
    assert_eq!(ours.last().unwrap()[P1.index()], known(&[("OP08-051", 1)]));
}

/// Each card Mr.3 or Cross Guild puts at the bottom is recorded as a move from the deck to the
/// deck, as the sim records it (game 1000012 move 10: three `RZ1|n|1|ID|0|..|0|0|0|0|...` records).
#[test]
fn cards_put_at_the_deck_bottom_are_recorded_as_deck_to_deck_moves() {
    use optcg_core::Seat::P0;
    let saved = saved_games().iter().find(|g| g.id == 1000012).expect("game");
    let g = game_at(1000012, 10);
    let deck = g.zone(P0, ZoneKind::Deck);
    let placed: Vec<i32> = deck[deck.len() - 3..].iter().map(|&(u, _)| u).collect();
    let events: Vec<Event> = placed
        .iter()
        .map(|&uid| Event::Moved { uid, from: ZoneKind::Deck, to: ZoneKind::Deck, visible_to: [true, false] })
        .collect();
    let mut seq = 98;
    let shape = |l: &str| -> Option<Vec<String>> {
        let f = fields(l);
        (f.len() >= 13 && f[1].bytes().all(|b| b.is_ascii_digit()) && f[4] == "0" && f[6] == "0")
            .then(|| [2, 3, 4, 6, 8, 9].iter().map(|&i| f[i].to_owned()).collect())
    };
    let ours: Vec<Vec<String>> = log_lines(&g, &events, &mut seq).iter().filter_map(|l| shape(l)).collect();
    let theirs: Vec<Vec<String>> = recorded_lines(&saved.moves[10]).iter().filter_map(|l| shape(l)).collect();
    assert_eq!(ours.len(), 3, "{ours:?}");
    assert_eq!(ours, theirs);
}

/// A tracker reads any "reveal" as a card in hand being seen. A card shown for a Deploy swap or
/// a [Trigger] never goes to hand by it, so no line may say so.
#[test]
fn reveals_that_are_not_of_a_card_going_to_hand_write_no_line() {
    use optcg_core::Seat::P0;
    let g = game_at(1000006, 2);
    let in_hand = uid_of_id(&g, P0, ZoneKind::Hand, "OP09-056");
    let in_life = g.zone(P0, ZoneKind::Life)[0].0;
    let mut seq = 0;
    for uid in [in_hand, in_life] {
        assert!(
            log_lines(&g, &[Event::Revealed { uid }], &mut seq).is_empty(),
            "{uid}"
        );
    }
    assert_eq!(seq, 0);

    // A real Deploy swap: the engine reveals the card to play, and the lines say nothing of it.
    let db = db();
    let mut swaps = 0;
    for saved in saved_games() {
        for pair in saved.moves.windows(2) {
            if pair[1]["state"]["phase"] != "Action_SelectingDeploySwap"
                || pair[0]["state"]["phase"] != "PlayerTurn_Action"
            {
                continue;
            }
            let mut g =
                import_table(db.clone(), &pair[0]["state"], saved.first, 1).expect("imports");
            let v = &pair[0]["actions"][pair[0]["chosen"].as_u64().unwrap() as usize];
            let Ok(events) = g.apply(&from_sim_action(&g, v).expect("translates")) else {
                continue;
            };
            assert!(
                events.iter().any(|e| matches!(e, Event::Revealed { .. })),
                "the engine reveals it"
            );
            let lines = log_lines(&g, &events, &mut seq);
            assert!(
                lines.iter().all(|l| !l.to_lowercase().contains("reveal")),
                "{lines:?}"
            );
            swaps += 1;
        }
    }
    assert!(swaps >= 3, "{swaps}");

    // And the tracker, fed a drawn card and then the silent reveal, still knows nothing.
    let drawn = log_lines(
        &g,
        &[Event::Drew {
            seat: P0,
            uid: in_hand,
        }],
        &mut seq,
    );
    let silent = log_lines(&g, &[Event::Revealed { uid: in_hand }], &mut seq);
    let after = python_known_in_hand(&[drawn, silent]);
    assert_eq!(after[1], [known(&[]), known(&[])]);
}

/// The sim logs "Reveal and Draw X" after the record of X going to the hand, and the tracker links
/// the text to the last hand entry of X within 3 records, whatever the seat. Written before the
/// draw, in a mirror match it would link to the other seat's earlier copy of X.
#[test]
fn reveal_and_draw_text_follows_the_draw_record() {
    let saved = saved_games().iter().find(|g| g.id == 1000006).expect("game");
    let mut g = game_at(1000006, 2);
    let mut seq = 126;
    let mut engine_lines = Vec::new();
    for mi in [2usize, 3] {
        let m = &saved.moves[mi];
        let v = &m["actions"][m["chosen"].as_u64().unwrap() as usize];
        let a = from_sim_action(&g, v).expect("translates");
        let events = g.apply(&a).expect("the recorded move");
        engine_lines.extend(log_lines(&g, &events, &mut seq));
    }
    let sim_lines: Vec<String> = [3usize, 4].iter().flat_map(|&i| recorded_lines(&saved.moves[i])).collect();
    let after_draw = |lines: &[String]| {
        let text = lines.iter().position(|l| l.contains("Reveal and Draw")).expect("the reveal text");
        let card = lines[text].split("link=\"").nth(2).and_then(|s| s.split('"').next()).expect("the drawn card");
        let draw = lines
            .iter()
            .position(|l| {
                let f = fields(l);
                f.len() >= 13 && f[3] == card && f[6] == "1" && f[4] != "1"
            })
            .expect("the record of the card going to hand");
        draw < text
    };
    assert!(after_draw(&sim_lines), "the sim's own order: {sim_lines:?}");
    assert!(after_draw(&engine_lines), "the engine's order: {engine_lines:?}");
}

/// Characters whose power changes in the same move (the cards an effect trashes make them grow) get
/// their records after the reveal's text, as in the sim: three of them in between, and the tracker
/// no longer links the text to its draw (recording 1.46b/176, decision 206).
#[test]
fn nothing_comes_between_a_revealed_draw_and_its_text() {
    let saved = saved_games().iter().find(|g| g.id == 1000006).expect("game");
    let mut g = game_at(1000006, 2);
    // Both Leaders stood the other way when the lines were last written: their records are due now.
    let mut was = saved.state(2).clone();
    for p in was["players"].as_array_mut().expect("two players") {
        let rested = p["leader"]["rested"].as_bool().expect("rested");
        p["leader"]["rested"] = (!rested).into();
    }
    let mut memory = LogMemory::new(&import_table(db(), &was, saved.first, 1).expect("the table imports"));
    let mut events = Vec::new();
    // Only the second move, the one that takes the card, is written.
    for mi in [2usize, 3] {
        let m = &saved.moves[mi];
        let v = &m["actions"][m["chosen"].as_u64().unwrap() as usize];
        let a = from_sim_action(&g, v).expect("translates");
        events = g.apply(&a).expect("the recorded move");
    }
    let lines = log_lines_tracked(&g, &events, &mut 126, &mut memory);
    let due = lines.iter().filter(|l| fields(l).get(4) == Some(&"8")).count();
    assert_eq!(due, 2, "a record for each Leader: {lines:?}");
    let text = lines.iter().position(|l| l.contains("Reveal and Draw")).expect("the reveal text");
    let draw = fields(&lines[text - 1]);
    assert!(draw.len() >= 13 && draw[6] == "1" && draw[4] != "1", "the draw comes right before: {lines:?}");
}

/// A card an effect shows from the look list while it is still on the deck (a deploy-swap look) is
/// not going to hand, so no "Reveal and Draw" line may say it is.
#[test]
fn reveal_of_a_card_still_on_the_deck_writes_no_line() {
    use optcg_core::Seat::P0;
    let g = game_at(1000006, 2);
    let mr3 = uid_of_id(&g, P0, ZoneKind::Hand, "OP09-056");
    let top = g.zone(P0, ZoneKind::Deck)[0].0;
    let mut seq = 0;
    let lines = log_lines(
        &g,
        &[Event::EffectStarted { uid: mr3, action: 0 }, Event::Revealed { uid: top }],
        &mut seq,
    );
    assert!(lines.is_empty(), "{lines:?}");
}

/// A card played from the trash or the deck by an effect starts its record there, not in the hand.
#[test]
fn a_play_record_starts_where_the_card_came_from() {
    use optcg_core::Seat::P0;
    let g = game_at(1000006, 7);
    let uid = g.zone(P0, ZoneKind::Characters)[0].0;
    for (from, zone) in [(ZoneKind::Hand, "1"), (ZoneKind::Trash, "6")] {
        let mut seq = 0;
        let lines = log_lines(&g, &[Event::Played { uid, from }], &mut seq);
        let record = lines.iter().find(|l| l.starts_with("RZ1|")).expect("a move record");
        assert_eq!(fields(record)[4], zone, "{from:?}: {record}");
        assert_eq!(fields(record)[6], "2", "it ends in the Character area");
    }
}

/// The numbered move records of `lines`, without their sequence number, slots and instance id:
/// owner, card, from, to, rested, power and cost.
fn record_shapes(lines: &[String]) -> Vec<[String; 7]> {
    lines
        .iter()
        .map(|l| fields(l))
        .filter(|f| f.len() >= 13 && !f[1].is_empty() && f[1].bytes().all(|b| b.is_ascii_digit()))
        .map(|f| [f[2], f[3], f[4], f[6], f[10], f[11], f[12]].map(str::to_owned))
        .collect()
}

/// The sim records a field card again whenever its place, rest, power or cost changes, and its
/// DON!! as they stand up (`ReplaySync_FlushFieldState`, 1.45a 34239). The reveal tracker counts
/// every record, so the engine writes them too. Game 1000000: the refresh stands 2 DON!! up before
/// the draw (move 15), and the attack rests the Leader (move 17).
#[test]
fn changes_in_place_on_the_field_are_recorded_like_the_sim() {
    let saved = saved_games().iter().find(|g| g.id == 1000000).expect("game");
    let mut g = game_at(1000000, 14);
    let mut fields = LogMemory::new(&g);
    let mut seq = 0;
    let mut play = |g: &mut Game, a: Action| {
        let events = g.apply(&a).expect("legal");
        log_lines_tracked(g, &events, &mut seq, &mut fields)
    };
    let pick = |g: &Game, i: usize| {
        let m = &saved.moves[i];
        from_sim_action(g, &m["actions"][m["chosen"].as_u64().unwrap() as usize]).expect("translates")
    };
    for i in [14, 15] {
        let a = pick(&g, i);
        let ours = play(&mut g, a);
        assert_eq!(record_shapes(&ours), record_shapes(&recorded_lines(&saved.moves[i + 1])), "move {}: {ours:?}", i + 1);
    }
    let mut ours = play(&mut g, Action::Attack(-1));
    ours.extend(play(&mut g, Action::Pick(1)));
    assert_eq!(record_shapes(&ours), record_shapes(&recorded_lines(&saved.moves[17])), "{ours:?}");
}

/// Rocks D. Xebec's reveal is recorded as the top card moving from the deck to the deck, before
/// the "revealed" line (game 1000000 move 18: `RZ1|137|2|OP08-051|0|37|0|37|0|0|...`).
#[test]
fn rocks_reveal_records_the_top_card_before_its_line() {
    let saved = saved_games().iter().find(|g| g.id == 1000000).expect("game");
    let mut g = game_at(1000000, 16);
    g.apply(&Action::Attack(-1)).expect("Rocks attacks");
    g.apply(&Action::Pick(1)).expect("the Leader");
    let mut fields = LogMemory::new(&g);
    let m = &saved.moves[17];
    let v = &m["actions"][m["chosen"].as_u64().unwrap() as usize];
    let events = g.apply(&from_sim_action(&g, v).expect("translates")).expect("the trash pick");
    let ours = log_lines_tracked(&g, &events, &mut 135, &mut fields);
    let upto_reveal = |lines: &[String]| -> Vec<String> {
        let end = lines.iter().position(|l| l.contains(" revealed: ")).expect("a reveal line");
        lines[..=end].to_vec()
    };
    let theirs = recorded_lines(&saved.moves[18]);
    assert_eq!(record_shapes(&upto_reveal(&ours)), record_shapes(&upto_reveal(&theirs)), "{ours:?}");
}

/// The sim moves a hit [Trigger] card to hand before asking (D008), and to the trash as the
/// [Trigger] is used (D010), and records both moves then; it records nothing more for the card
/// afterwards. The engine's lines record the same, so the reveal tracker sees the card pass through
/// the hand as it does in the sim. Game 1000005 moves 9 to 13.
#[test]
fn a_used_trigger_card_is_recorded_through_the_hand_as_the_sim_moves_it() {
    let saved = saved_games().iter().find(|g| g.id == 1000005).expect("game");
    let mut g = game_at(1000005, 9);
    let mut fields = LogMemory::new(&g);
    let mut seq = 0;
    let mut lines_of = |g: &mut Game, i: usize| {
        let m = &saved.moves[i];
        let a = from_sim_action(g, &m["actions"][m["chosen"].as_u64().unwrap() as usize]).expect("translates");
        let events = g.apply(&a).expect("legal");
        log_lines_tracked(g, &events, &mut seq, &mut fields)
    };
    let trigger_records = |lines: &[String]| -> Vec<[String; 7]> {
        record_shapes(lines).into_iter().filter(|r| r[1] == "OP09-057").collect()
    };
    for i in [9, 10] {
        let ours = lines_of(&mut g, i);
        let theirs = recorded_lines(&saved.moves[i + 1]);
        assert_eq!(trigger_records(&ours), trigger_records(&theirs), "move {}: {ours:?}", i + 1);
    }
    let mut after = lines_of(&mut g, 11);
    after.extend(lines_of(&mut g, 12));
    assert_eq!(trigger_records(&after), Vec::<[String; 7]>::new(), "{after:?}");
}

/// The "revealed:" line follows the effect's `RevealTopDeckToOpponent` setting, as the sim's
/// `StartV3TopDeck` 28236 does, not a list of card ids: OP08-049's look reveals the top card too,
/// and Mr.3's look, which doesn't reveal, writes nothing for a card left on the deck.
#[test]
fn top_deck_reveal_line_follows_the_reveal_setting() {
    use optcg_core::Seat::P0;
    use optcg_core::testing::{Scenario, uid};
    let g = Scenario::new(db(), ["OP17-039", "OP09-042"])
        .deck(P0, &["OP02-060"; 3])
        .deck(optcg_core::Seat::P1, &["OP02-060"; 3])
        .field(P0, &["OP08-049", "OP09-056"])
        .build();
    let top = g.zone(P0, ZoneKind::Deck)[0].0;
    let lines = |source: &str| {
        let src = uid(&g, P0, ZoneKind::Characters, source);
        let events = [Event::EffectStarted { uid: src, action: 0 }, Event::Revealed { uid: top }];
        log_lines(&g, &events, &mut 0)
    };
    let revealing = lines("OP08-049");
    assert!(
        revealing.iter().any(|l| l.contains(" revealed: ") && l.contains("OP02-060")),
        "{revealing:?}"
    );
    assert!(revealing.iter().any(|l| l.starts_with("RZ1|")), "the deck record: {revealing:?}");
    assert_eq!(lines("OP09-056"), Vec::<String>::new());
}

/// The hold on a cost change until the draws are written (the sim writes OP12-043 Kuzan's +1 right after the draw that
/// brings the hand to 5) is for cards whose own passive counts the hand, and for no other card.
#[test]
fn only_a_card_whose_passive_counts_the_hand_has_its_cost_change_held_for_the_draw() {
    let db = optcg_cards::testing::set_db("1.46b");
    let def = |id: &str| db.def(db.idx(id).expect("the card"));
    assert!(optcg_simfmt::log::cost_follows_the_hand(def("OP12-043")), "Kuzan: 5 or more cards in the hand");
    assert!(!optcg_simfmt::log::cost_follows_the_hand(def("OP02-060")), "a card with no such passive");
    assert!(!optcg_simfmt::log::cost_follows_the_hand(def("OP09-068")), "Chopper's effects don't count the hand");
}
