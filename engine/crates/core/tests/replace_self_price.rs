//! "Instead" effects whose price is their own card. Sim `FinalizeV3Action` 16997 runs
//! `DoV3AllyCharacterPreKOEffects` 19306 once the effect has ended: it asks only whether the saved
//! Character has the same owner and meets the replacement's conditions (`AllyMatchesPreConditions`
//! 18982), never whether the card that saves it is still on the field. So a replacement that
//! trashes or puts away its own card as the price still saves the other Character.
//!
//! The cards are the 1.46b lines of OP13-047 Fossa, OP13-060 Amatsuki Toki, OP13-008 Emporio
//! Ivankov, ST37-009 Igaram and OP18-026 Sanji; the effects that move a Character are invented.

use optcg_cards::testing::test_db;
use optcg_cards::{CardDb, repo_path};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use serde_json::{Value, json};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";
const FILLER: &str = "OP02-060";

const FOSSA: &str = "OP13-047";
const TOKI: &str = "OP13-060";
const IVANKOV: &str = "OP13-008";
const IGARAM: &str = "ST37-009";
const SANJI: &str = "OP18-026";

/// The five cards of 1.46b whose "instead" effect has the card itself as its price. Whether each
/// covers more than a K.O. by an effect (Igaram and Sanji add trash, bounce and deck bottom), and
/// where its price sends it.
const SAVERS: [(&str, bool, &str); 5] = [
    (FOSSA, false, "trash"),
    (TOKI, false, "trash"),
    (IVANKOV, false, "trash"),
    (IGARAM, true, "deck"),
    (SANJI, true, "trash"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Ko,
    Trash,
    Bounce,
    Bottom,
}

/// The four moves off the field a replacement covers, the invented card that makes each, and where
/// the Character goes when nothing saves it.
const MOVES: [(Move, &str, &str, &str); 4] = [
    (Move::Ko, "MOVE_KO", "KOCard", "trash"),
    (Move::Trash, "MOVE_TRASH", "TrashCard", "trash"),
    (Move::Bounce, "MOVE_BOUNCE", "SendToHand", "hand"),
    (Move::Bottom, "MOVE_BOTTOM", "SendToDeckBottom", "deck"),
];

fn step(details: Value, target: Value, effect: Value) -> Value {
    json!({ "details": details, "target": target, "effect": effect })
}

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn card_lines(ids: &[&str]) -> String {
    let dump = std::fs::read_to_string(repo_path("data/1.46b/cards.jsonl")).expect("the 1.46b list");
    let mut lines = String::new();
    for line in dump.lines().map(|l| l.trim_start_matches('\u{feff}')) {
        if line.split_once('\t').is_some_and(|(id, _)| ids.contains(&id)) {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    lines
}

/// Every type any of the five names, so the saved Character is one they cover.
const ALL_TYPES: [u32; 8] = [0, 7, 38, 54, 60, 24, 136, 115];

fn db() -> std::sync::Arc<CardDb> {
    let mut lines = card_lines(&[BUGGY, ROCKS, FILLER, FOSSA, TOKI, IVANKOV, IGARAM, SANJI]);
    let mut add = |id: &str, categories: Value, actions: Vec<Value>| {
        let def = json!({ "cardType": 1, "characterName": id, "cardCost": 1, "cardPower": 6000,
            "cardCategories": categories, "actionV3s": actions });
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    };
    add("ALLY", json!(ALL_TYPES), vec![]);
    add("NO_TYPES", json!([]), vec![]);
    for (_, id, effect, _) in MOVES {
        let target = json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }]);
        add(
            id,
            json!([]),
            vec![json!({ "proc": { "ActivateMain": true },
                "steps": [step(json!({ "NoCancel": true }), target, json!({ effect: true }))] })],
        );
    }
    let own = json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]);
    add(
        "MOVE_OWN_KO",
        json!([]),
        vec![json!({ "proc": { "ActivateMain": true },
            "steps": [step(json!({ "NoCancel": true }), own, json!({ "KOCard": true }))] })],
    );
    test_db(&lines)
}

fn scenario(attacker: Seat) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(db(), [BUGGY, ROCKS])
        .turn(3 + u32::from(attacker == P1), attacker)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    let ev = g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    for o in &g.decision().options {
        assert!(g.why_not(o).is_none(), "offered {o:?} is accepted");
    }
    ev
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn field_uid(g: &Game, seat: Seat, id: &str) -> Uid {
    uid(g, seat, ZoneKind::Characters, id)
}

/// Where the card is, by the name of the area.
fn status(g: &Game, card: Uid) -> &'static str {
    for s in [P0, P1] {
        for (z, n) in [
            (ZoneKind::Characters, "field"),
            (ZoneKind::Trash, "trash"),
            (ZoneKind::Hand, "hand"),
            (ZoneKind::Deck, "deck"),
            (ZoneKind::Life, "life"),
        ] {
            if ids(g, s, z).contains(&card) {
                return n;
            }
        }
    }
    "nowhere"
}

/// The player who isn't taking the turn clicks even their only waiting effect.
fn open_lone(g: &mut Game) {
    if g.effect().is_none() {
        let o = g.decision().options[0];
        act(g, o);
    }
}

struct Run {
    g: Game,
    saver: Uid,
    ally: Uid,
    owner: Seat,
}

/// `attacker` moves `owner`'s Character with `source`; `owner` has `saver_id` and `ally_id` on the
/// field. Stops where the saver's owner is asked, or, when nothing is offered, after the move.
fn start(attacker: Seat, saver_id: &str, ally_id: &str, source: &str) -> Run {
    let owner = attacker.other();
    let mut g = scenario(attacker)
        .field(attacker, &[source])
        .field(owner, &[saver_id, ally_id])
        .build();
    let (src, saver, ally) = (
        field_uid(&g, attacker, source),
        field_uid(&g, owner, saver_id),
        field_uid(&g, owner, ally_id),
    );
    act(&mut g, Action::Activate { card: src, choice: 0 });
    act(&mut g, Action::Pick(ally));
    Run { g, saver, ally, owner }
}

fn use_it(r: &mut Run) {
    assert_eq!(r.g.decision().actor, r.owner, "the saver's owner is asked");
    open_lone(&mut r.g);
    act(&mut r.g, button(ButtonKind::UseV3OnPlay));
}

fn back_out(r: &mut Run) {
    assert_eq!(r.g.decision().actor, r.owner, "the saver's owner is asked");
    open_lone(&mut r.g);
    act(&mut r.g, button(ButtonKind::Cancel));
}

/// OP13-047 Fossa and the four after it, K.O. by an opponent's effect: the price is paid and the
/// other Character stays. Both seats, and each removal the card's text covers.
#[test]
fn a_saver_that_is_its_own_price_saves_the_other_character() {
    let mut wrong = Vec::new();
    for attacker in [P0, P1] {
        for (saver_id, covers_all, price) in SAVERS {
            for (kind, source, _, destination) in MOVES {
                let mut r = start(attacker, saver_id, "ALLY", source);
                if kind != Move::Ko && !covers_all {
                    let got = (status(&r.g, r.saver), status(&r.g, r.ally));
                    if got != ("field", destination) {
                        wrong.push(format!("{saver_id} {kind:?} {attacker:?}: not covered, got {got:?}"));
                    }
                    continue;
                }
                use_it(&mut r);
                let got = (status(&r.g, r.saver), status(&r.g, r.ally));
                if got != (price, "field") {
                    wrong.push(format!("{saver_id} {kind:?} {attacker:?}: used, got {got:?}"));
                }
                if r.g.decision().actor != attacker || r.g.effect().is_some() {
                    wrong.push(format!("{saver_id} {kind:?} {attacker:?}: the turn doesn't go on"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Backing out before the price is paid: the saver stays, and the move happens.
#[test]
fn backing_out_of_a_self_price_lets_the_move_happen() {
    let mut wrong = Vec::new();
    for attacker in [P0, P1] {
        for (saver_id, covers_all, _) in SAVERS {
            for (kind, source, _, destination) in MOVES {
                if kind != Move::Ko && !covers_all {
                    continue;
                }
                let mut r = start(attacker, saver_id, "ALLY", source);
                back_out(&mut r);
                let got = (status(&r.g, r.saver), status(&r.g, r.ally));
                if got != ("field", destination) {
                    wrong.push(format!("{saver_id} {kind:?} {attacker:?}: backed out, got {got:?}"));
                }
                if r.g.decision().actor != attacker || r.g.effect().is_some() {
                    wrong.push(format!("{saver_id} {kind:?} {attacker:?}: the turn doesn't go on"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Near-misses: a Character of no type the card names isn't covered, and an effect of the card's
/// own owner isn't "the opponent's".
#[test]
fn a_self_price_saver_covers_only_what_its_text_says() {
    for attacker in [P0, P1] {
        for (saver_id, _, _) in SAVERS {
            let r = start(attacker, saver_id, "NO_TYPES", "MOVE_KO");
            assert_eq!(
                (status(&r.g, r.saver), status(&r.g, r.ally), r.g.decision().actor),
                ("field", "trash", attacker),
                "{saver_id}: another type isn't covered"
            );
        }
        for (saver_id, _, _) in SAVERS {
            let mut g = scenario(attacker)
                .field(attacker, &["MOVE_OWN_KO", saver_id, "ALLY"])
                .build();
            let (src, saver, ally) = (
                field_uid(&g, attacker, "MOVE_OWN_KO"),
                field_uid(&g, attacker, saver_id),
                field_uid(&g, attacker, "ALLY"),
            );
            act(&mut g, Action::Activate { card: src, choice: 0 });
            act(&mut g, Action::Pick(ally));
            assert_eq!(
                (status(&g, saver), status(&g, ally), g.decision().actor),
                ("field", "trash", attacker),
                "{saver_id}: the owner's own effect isn't the opponent's"
            );
        }
    }
}

/// OP13-060 Toki is one of the Characters she covers: K.O.'d by an effect she is trashed as the
/// price, once, and the K.O. doesn't happen as well.
#[test]
fn toki_covering_herself_is_trashed_once_and_not_knocked_out() {
    for attacker in [P0, P1] {
        let owner = attacker.other();
        let mut g = scenario(attacker)
            .field(attacker, &["MOVE_KO"])
            .field(owner, &[TOKI, "ALLY"])
            .build();
        let (src, toki, ally) = (
            field_uid(&g, attacker, "MOVE_KO"),
            field_uid(&g, owner, TOKI),
            field_uid(&g, owner, "ALLY"),
        );
        act(&mut g, Action::Activate { card: src, choice: 0 });
        act(&mut g, Action::Pick(toki));
        assert_eq!(g.decision().actor, owner);
        open_lone(&mut g);
        let ev = act(&mut g, button(ButtonKind::UseV3OnPlay));
        assert_eq!((status(&g, toki), status(&g, ally)), ("trash", "field"));
        assert!(
            !ev.iter().any(|e| matches!(e, Event::KOd { uid } if *uid == toki)),
            "trashed as the price, not K.O.'d"
        );
        assert_eq!(ids(&g, owner, ZoneKind::Trash).iter().filter(|u| **u == toki).count(), 1);
    }
}
