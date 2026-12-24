//! Positions for the pictures and tests of choosing single DON!! cards (ruling R74): tables built
//! with the test-only builders, then played to the moment they show. Wave 2's cards can't start a
//! real game yet, so this is the only way to see their DON!! picks on the board. The tests include
//! this file as it is.

use std::sync::Arc;

use optcg_cards::CardDb;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Seat};
use optcg_play::session::{Session, Waiting};

/// Cards of the Rocks deck (`decks/rocks.txt`), which is mine in every picture.
const FILLERS: [&str; 5] = ["OP17-045", "OP17-052", "OP17-050", "OP08-051", "OP17-054"];
/// Cards of the Buggy deck (`decks/buggy_user.txt`), which is the AI's.
const AIS: [&str; 5] = ["OP09-056", "OP16-056", "ST25-001", "ST25-002", "ST25-005"];
/// My Leader (Rocks) and the AI's (Buggy), and the names of their decks as a game of these decks
/// would carry them.
const LEADERS: [&str; 2] = ["OP17-039", "OP09-042"];
const DECKS: [&str; 2] = ["rocks", "buggy_user"];

/// The table every position starts from: Rocks (mine) and Buggy, a Character each, ten cards in
/// each deck, every card of a side from its own side's deck.
fn table(db: Arc<CardDb>, leaders: [&str; 2]) -> Scenario {
    Scenario::new(db, leaders)
        .deck(Seat::P0, &[FILLERS[0]; 10])
        .deck(Seat::P1, &[AIS[0]; 10])
        .field(Seat::P0, &[FILLERS[0]])
        .field(Seat::P1, &[AIS[1], AIS[2]])
        .rested_field(Seat::P1, &[AIS[3]])
}

/// Plays option `label` (its start is enough) for me; panics when it isn't offered.
fn choose(s: &mut Session, label: &str) {
    let options = s.options();
    let o = options
        .iter()
        .find(|o| o.label.starts_with(label))
        .unwrap_or_else(|| panic!("{label:?} is offered: {options:?}"));
    let (serial, index) = (s.serial(), o.index);
    s.choose(serial, index).expect("an offered option plays");
}

/// Gives `n` DON!! to my Leader and `m` to my first Character.
fn give(s: &mut Session, leader: usize, character: usize) {
    for (n, card) in [(leader, 0), (character, 1)] {
        for _ in 0..n {
            let target = s.options().iter().filter(|o| o.label.starts_with("Give 1 DON!!")).nth(card).map(|o| o.index);
            let (serial, index) = (s.serial(), target.expect("a Give option"));
            s.choose(serial, index).expect("a DON!! is given");
        }
    }
}

/// Plays on until I decide a DON!! pick, which `labels` name in order for the moves before it.
fn to_the_pick(s: &mut Session, labels: &[&str]) {
    for label in labels {
        assert_eq!(s.waiting(), Waiting::Me, "my turn to play {label}");
        choose(s, label);
    }
    assert!(
        s.options().iter().any(|o| matches!(o.action, Action::PickDon(_))),
        "a DON!! pick is offered: {:?}",
        s.options()
    );
}

/// My table with `hand` in my hand and `don` (active, rested, in the DON!! deck) as my DON!!,
/// after I gave `given` DON!! to my Leader and to my first Character, played on with `moves` (each
/// the start of an option's words) to the moment I choose a DON!!.
pub fn moment(
    db: Arc<CardDb>,
    leaders: [&str; 2],
    hand: &[&str],
    don: (u8, u8, u8),
    given: (usize, usize),
    moves: &[&str],
) -> Session {
    let mut s = Session::around(
        table(db, leaders)
            .hand(Seat::P0, hand)
            .don(Seat::P0, don.0, don.1, don.2)
            .don(Seat::P1, 3, 2, 5)
            .build(),
        Seat::P0,
    );
    give(&mut s, given.0, given.1);
    to_the_pick(&mut s, moves);
    s
}

/// The position called `name` in `db`, 1.46b's cards, at my decision, or `None` for another name:
/// `pay` (Nico Robin's "DON!! −2", with active, rested and given DON!!), `pay-left` (the same
/// after one is returned), `opponent` (OP12-037's "rest up to 2 of your opponent's Characters or
/// DON!!"), `dons` (P-060's "rest up to 2 of your opponent's active DON!!", nothing else in it), `held` (held DON!! on both sides, at my Main Phase), `cantrest` (OP14-033 Perona played: their Characters can't be rested) and `badge` (ST05-011's "DON!! −4"
/// with DON!! given to my Leader and a Character).
pub fn session(db: Arc<CardDb>, name: &str) -> Option<Session> {
    let leaders = LEADERS;
    let session = match name {
        "pay" => moment(db, leaders, &["ST26-003"], (8, 2, 0), (2, 1), &["Play Nico Robin"]),
        "pay-left" => {
            let mut s = moment(db, leaders, &["ST26-003"], (8, 2, 0), (2, 1), &["Play Nico Robin"]);
            choose(&mut s, "Return an active DON!!");
            s
        }
        "opponent" => {
            let mut s = Session::around(
                table(db, leaders)
                    .hand(Seat::P0, &["OP12-037"])
                    .don(Seat::P0, 8, 2, 0)
                    .don(Seat::P1, 3, 2, 5)
                    .build(),
                Seat::P0,
            );
            choose(&mut s, "Use");
            choose(&mut s, "Use");
            assert!(s.options().iter().any(|o| o.label.contains("DON!! of your opponent")));
            s
        }
        // P-060: "rest up to 2 of your opponent's active DON!! cards", with no Characters in it.
        "dons" => {
            let mut s = Session::around(
                table(db, ["EB03-061", "OP17-039"])
                    .hand(Seat::P0, &["P-060"])
                    .don(Seat::P0, 8, 2, 0)
                    .don(Seat::P1, 5, 2, 3)
                    .build(),
                Seat::P0,
            );
            choose(&mut s, "Use Tot Musica");
            choose(&mut s, "Rest Uta");
            s
        }
        // OP14-033 Perona: "up to 2 of your opponent's Characters with a cost of 5 or less cannot be
        // rested", played, so their Characters carry the mark at my Main Phase.
        "cantrest" => {
            let mut s = Session::around(
                table(db, leaders).hand(Seat::P0, &["OP14-033"]).don(Seat::P0, 8, 2, 0).don(Seat::P1, 3, 2, 5).build(),
                Seat::P0,
            );
            choose(&mut s, "Play Perona");
            while s.options().iter().any(|o| o.label.starts_with("Stop ")) {
                choose(&mut s, "Stop ");
            }
            if s.options().iter().any(|o| o.label == "Done choosing") {
                choose(&mut s, "Done choosing");
            }
            s
        }
        "held" => Session::around(
            table(db, leaders)
                .don(Seat::P0, 4, 4, 2)
                .held_don(Seat::P0, 0, 2)
                .don(Seat::P1, 3, 5, 2)
                .held_don(Seat::P1, 0, 3)
                .build(),
            Seat::P0,
        ),
        // Five Characters each, ten DON!! each, at my Main Phase: mine with some DON!! given to my
        // Leader and a Character, the AI's five resting after its turn.
        "five" => {
            let mut s = Session::around(
                Scenario::new(db, leaders)
                    .deck(Seat::P0, &[FILLERS[0]; 10])
                    .deck(Seat::P1, &[AIS[0]; 10])
                    .field(Seat::P0, &FILLERS)
                    .rested_field(Seat::P1, &AIS)
                    .don(Seat::P0, 8, 2, 0)
                    .don(Seat::P1, 6, 4, 0)
                    .build(),
                Seat::P0,
            );
            give(&mut s, 2, 3);
            s
        }
        // Ten cards in my hand and twelve in the AI's, at my Main Phase.
        "ten" => Session::around(
            table(db, leaders)
                .hand(Seat::P0, &[FILLERS[0], FILLERS[1], FILLERS[2], FILLERS[3], FILLERS[4], FILLERS[0], FILLERS[1], FILLERS[2], FILLERS[3], FILLERS[4]])
                .hand(Seat::P1, &[AIS[0]; 12])
                .don(Seat::P0, 5, 0, 5)
                .build(),
            Seat::P0,
        ),
        "badge" => moment(db, ["ST05-011", "OP17-039"], &[], (8, 2, 0), (3, 2), &["Use"]),
        _ => return None,
    };
    // `dons` and `badge` use other Leaders of mine, so no deck of the pictures is theirs.
    Some(if matches!(name, "dons" | "badge") { session } else { session.named(DECKS) })
}
