//! Round 4: the questions of the cards that only said "choose", the count when fewer DON!! are
//! there than a price names, the bot's choices in the log from Zach's side, and files whose marks
//! don't fit.

use optcg_cards::testing::real_db;
use optcg_core::actions::Action;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;
use optcg_play::step::bot_side;

const P0: Seat = Seat::P0;
const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";

fn scene(leader: &str) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), [leader, BUGGY])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(Seat::P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(Seat::P1, &[FILLER, FILLER])
        .don(P0, 6, 2, 2)
        .don(Seat::P1, 6, 3, 1)
}

fn line(g: &Game) -> Option<String> {
    build_board(g, P0, false).step.map(|s| s.text)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

/// "play up to 1 ... from your hand or trash" says what is played and from where.
#[test]
fn a_play_from_the_hand_or_the_trash_says_so() {
    let mut g = scene(BUGGY).field(P0, &["EB04-047"]).hand(P0, &["OP11-004"]).build();
    let helmeppo = uid(&g, P0, ZoneKind::Characters, "EB04-047");
    act(&mut g, Action::Activate { card: helmeppo, choice: 0 });
    // His price is trashing himself; the next step asks what to play.
    for _ in 0..3 {
        if line(&g).is_some() {
            break;
        }
        let go = g
            .decision()
            .options
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Button { kind, .. } if *kind != optcg_core::actions::ButtonKind::Cancel));
        let Some(go) = go else { break };
        act(&mut g, go);
    }
    let text = line(&g).expect("a step");
    assert!(
        text.contains("play up to 1 {SWORD} type Character card with a cost of 3 or less other than [Helmeppo] from your hand or trash"),
        "{text}"
    );
}

/// "gains [Blocker]" is a deed of its own.
#[test]
fn giving_blocker_says_what_is_given() {
    let mut g = scene(BUGGY).hand(P0, &["OP12-012"]).field(P0, &["OP02-063"]).build();
    let buggy = uid(&g, P0, ZoneKind::Hand, "OP12-012");
    act(&mut g, Action::Deploy(buggy));
    let text = line(&g).expect("a step");
    assert!(
        text.contains("give [Blocker] to up to 1 of your {Roger Pirates} or {Former Roger Pirates} type Characters other than [Buggy] until the end of your opponent's next End Phase"),
        "{text}"
    );
}


// The bot's choices in the log, from Zach's side.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use optcg_cards::{CardDb, CardIdx, CardSets, DeckFormat, DeckList, fits_leader, idle_under, parse_deck, problems};
use optcg_core::bot::RandomBot;
use optcg_core::rng::Rng;
use optcg_core::setup::new_game_unchecked;

fn current() -> Arc<CardDb> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    CardSets::find(&root).current().expect("the newest set")
}

fn random_deck(db: &CardDb, leader: CardIdx, r: &mut Rng) -> Option<optcg_cards::Deck> {
    let l = db.def(leader);
    for format in [DeckFormat::Standard, DeckFormat::Unlimited] {
        let mut pool: Vec<CardIdx> = (0..db.len() as u16)
            .map(CardIdx)
            .filter(|&i| {
                let d = db.def(i);
                d.unsupported.is_empty() && !d.actions.is_empty() && fits_leader(l, d, format, db) && !idle_under(l, d)
            })
            .collect();
        for _ in 0..30 {
            r.shuffle(&mut pool);
            let mut list = DeckList { leader: Some(l.id.clone()), format, ..DeckList::default() };
            let mut left = 50u8;
            for &i in &pool {
                let n = left.min(4);
                if n == 0 {
                    break;
                }
                list.cards.push((db.def(i).id.clone(), n));
                left -= n;
            }
            if problems(&list, db).is_empty() {
                return parse_deck(&list.copy_text(), db).ok();
            }
        }
    }
    None
}

/// The labels the bot is offered in 200 random games, turned to Zach's side: none says "your
/// opponent" or "their", and "your" stands once for each "opponent" of the label, so only Zach's
/// own things are "your".
#[test]
fn the_bots_choices_are_worded_from_zachs_side() {
    let db = current();
    let leaders: Vec<CardIdx> = (0..db.len() as u16)
        .map(CardIdx)
        .filter(|&i| db.def(i).kind == optcg_cards::CardKind::Leader && db.def(i).unsupported.is_empty())
        .collect();
    let mut seen = BTreeSet::new();
    let mut games = 0;
    let mut seed = 0u64;
    while games < 200 {
        seed += 1;
        let mut r = Rng::new(seed);
        let (a, b) = (leaders[r.below(leaders.len() as u32) as usize], leaders[r.below(leaders.len() as u32) as usize]);
        let (Some(da), Some(dbk)) = (random_deck(&db, a, &mut r), random_deck(&db, b, &mut r)) else { continue };
        games += 1;
        let mut g = new_game_unchecked(Arc::clone(&db), [da, dbk], Seat::P0, seed);
        let mut bots = RandomBot::pair(seed);
        let mut n = 0;
        while g.outcome().is_none() && n < 1500 {
            n += 1;
            let actor = g.decision().actor;
            if actor == Seat::P1 {
                for o in my_options(&g, Seat::P1) {
                    seen.insert(o.label);
                }
            }
            let options = g.decision().options.clone();
            let pick = bots[actor.index()].choose(&g.view(actor), &options);
            g.apply(&options[pick]).expect("an offered move");
        }
    }
    assert!(seen.len() > 300, "{} labels", seen.len());
    let mut bad = Vec::new();
    for label in &seen {
        let out = bot_side(label);
        // Zach is "your opponent" in the bot's words, and "their" after him as the subject. (Only
        // the lower case words count: some card names say "Your".)
        let zach_acts = label.contains("Your opponent ");
        let mentions = if zach_acts {
            label.matches("their").count()
        } else {
            label.to_lowercase().matches("opponent").count()
        };
        // "of your opponent's" with nothing after it is "of yours".
        let yours = out.matches("your ").count() + out.matches("yours").count();
        if out.to_lowercase().contains("your opponent") || out.contains("their") || yours != mentions {
            bad.push(format!("{label:?} -> {out:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} labels: {:#?}", bad.len(), seen.len(), &bad[..bad.len().min(40)]);
}
