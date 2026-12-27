//! Builders for rules tests in this crate and the ones after it. Built only with the `testing`
//! feature: a scenario places any card, checked or not.

use std::sync::Arc;

use optcg_cards::testing::test_db;
use optcg_cards::{CardDb, CardKind, Deck};
use serde_json::json;

use crate::ids::{Seat, Uid, ZoneKind};
use crate::phase::Step;
use crate::rng::Rng;
use crate::state::{DonCounts, Game, Placed, TableSetup};

/// Cards with no effects. Leaders `L1` (5 Life) and `L2` (4 Life); Characters `C0` to `C9` with
/// that cost and 1000 power per cost plus 1000; Stage `S2`; Event `E1`; `X1`, a Character
/// named "Secret Pirate" for tests about hidden cards; and the three battle cards `K2` (2000
/// Counter), `B1` ([Blocker]) and `T1` (a [Trigger] with no effect), each a cost-1 Character.
/// For random play through the effect system, `F1` to `F6` carry effects (see [`effect_decks`]).
pub fn vanilla_db() -> Arc<CardDb> {
    let mut lines = String::new();
    let mut add = |id: &str, def: serde_json::Value| {
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    };
    add(
        "L1",
        json!({ "cardType": 0, "characterName": "Leader One", "cardLife": 5, "cardPower": 5000 }),
    );
    add(
        "L2",
        json!({ "cardType": 0, "characterName": "Leader Two", "cardLife": 4, "cardPower": 5000 }),
    );
    for n in 0..=9u32 {
        add(
            &format!("C{n}"),
            json!({ "cardType": 1, "characterName": format!("Char {n}"), "cardCost": n, "cardPower": 1000 * n + 1000 }),
        );
    }
    add(
        "S2",
        json!({ "cardType": 3, "characterName": "Stage Two", "cardCost": 2 }),
    );
    add(
        "E1",
        json!({ "cardType": 2, "characterName": "Event One", "cardCost": 1 }),
    );
    add(
        "X1",
        json!({ "cardType": 1, "characterName": "Secret Pirate", "cardCost": 1, "cardPower": 2000 }),
    );
    add(
        "K2",
        json!({ "cardType": 1, "characterName": "Counter Two", "cardCost": 1, "cardPower": 2000, "cardCounter": 2000 }),
    );
    add(
        "B1",
        json!({ "cardType": 1, "characterName": "Blocker One", "cardCost": 1, "cardPower": 3000, "actionV3s": [
            { "proc": { "Passive": true }, "steps": [{ "details": {}, "target": [], "effect": { "Blocker": true } }] }
        ] }),
    );
    add(
        "T1",
        json!({ "cardType": 1, "characterName": "Trigger One", "cardCost": 1, "cardPower": 2000, "actionV3s": [
            { "proc": { "Trigger": true }, "steps": [] }
        ] }),
    );
    for (id, def) in effect_cards() {
        add(id, def);
    }
    test_db(&lines)
}

/// Two full 50-card decks from [`vanilla_db`]: `L1` with `C1` to `C5`, and `L2` with the same.
pub fn vanilla_decks(db: &CardDb) -> [Deck; 2] {
    let cards = |leader: &str| Deck {
        name: format!("vanilla {leader}"),
        leader: db.idx(leader).expect("vanilla leader"),
        cards: (0..50)
            .map(|i| {
                db.idx(&format!("C{}", i % 5 + 1))
                    .expect("vanilla character")
            })
            .collect(),
    };
    [cards("L1"), cards("L2")]
}

/// As [`vanilla_decks`], with `K2`, `B1` and `T1` among the cards so that random play reaches
/// Counters, Blockers and Triggers.
pub fn battle_decks(db: &CardDb) -> [Deck; 2] {
    const CYCLE: [&str; 8] = ["C1", "C2", "C3", "C4", "C5", "K2", "B1", "T1"];
    let cards = |leader: &str| Deck {
        name: format!("battle {leader}"),
        leader: db.idx(leader).expect("vanilla leader"),
        cards: (0..50)
            .map(|i| db.idx(CYCLE[i % CYCLE.len()]).expect("battle card"))
            .collect(),
    };
    [cards("L1"), cards("L2")]
}

fn effect_cards() -> Vec<(&'static str, serde_json::Value)> {
    let step = |details: serde_json::Value,
                target: serde_json::Value,
                effect: serde_json::Value| {
        json!({ "details": details, "target": target, "effect": effect })
    };
    let draw = |n: u8| step(json!({}), json!([]), json!({ "DrawCards": n }));
    let trash_self = step(
        json!({}),
        json!([{ "AutoSelf": true }]),
        json!({ "TrashCard": true }),
    );
    let character = |name: &str, cost: u8, actions: serde_json::Value| {
        json!({ "cardType": 1, "characterName": name, "cardCost": cost, "cardPower": 1000 * u32::from(cost) + 1000,
                "cardCounter": 1000, "actionV3s": actions })
    };
    vec![
        (
            "F1",
            character(
                "Drawer",
                2,
                json!([{ "proc": { "OnPlay": true }, "steps": [draw(1)] }]),
            ),
        ),
        (
            "F2",
            character(
                "Striker",
                3,
                json!([{ "proc": { "OnAttack": true }, "steps": [
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true, "CostOrLess": 2 }]),
                     json!({ "TrashCard": true }))
            ] }]),
            ),
        ),
        (
            "F3",
            character(
                "Watcher",
                2,
                json!([{ "proc": { "OnOpponentAttack": true, "OncePerTurn": true }, "steps": [
                step(json!({ "Required": true, "FullTargetsRequired": [0] }),
                     json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }]),
                     json!({ "TrashCard": true })),
                draw(1)
            ] }]),
            ),
        ),
        (
            "F4",
            character(
                "Worker",
                1,
                json!([{ "proc": { "ActivateMain": true, "OncePerTurn": true }, "steps": [draw(1)] }]),
            ),
        ),
        (
            "F5",
            json!({ "cardType": 2, "characterName": "Quick Event", "cardCost": 1, "actionV3s": [
                { "proc": { "ActivateMain": true }, "steps": [trash_self.clone(), draw(1)] },
                { "proc": { "Counter": true }, "steps": [trash_self, draw(1)] },
                { "proc": { "Trigger": true }, "steps": [draw(1)] }
            ] }),
        ),
        (
            "F6",
            character(
                "Chooser",
                4,
                json!([{ "proc": { "OnPlay": true }, "steps": [
                step(json!({ "NoCancel": true }), json!([]), json!({ "Choices": [
                    { "ButtonText": "draw", "JumpToStep": 1 }, { "ButtonText": "play", "JumpToStep": 2 }
                ] })),
                step(json!({ "EndAfterStep": true }), json!([]), json!({ "DrawCards": 1 })),
                step(json!({ "NoCancel": true }),
                     json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true, "OnlyTypes": [1], "CostOrLess": 2 }]),
                     json!({ "DeployCharacter": true }))
            ] }]),
            ),
        ),
    ]
}

/// As [`battle_decks`], with the effect cards `F1` (On Play: draw 1), `F2` (When Attacking: trash
/// up to 1 opposing Character of cost 2 or less), `F3` (On Your Opponent's Attack, Once Per Turn:
/// you may trash 1: draw 1), `F4` (Activate: Main, Once Per Turn: draw 1), `F5` (an Event: Main
/// and Counter trash it and draw 1; Trigger draws 1) and `F6` (On Play: draw 1, or play up to 1
/// cost-2-or-less Character from hand).
pub fn effect_decks(db: &CardDb) -> [Deck; 2] {
    const CYCLE: [&str; 10] = ["C1", "C2", "K2", "B1", "F1", "F2", "F3", "F4", "F5", "F6"];
    let cards = |leader: &str| Deck {
        name: format!("effects {leader}"),
        leader: db.idx(leader).expect("vanilla leader"),
        cards: (0..50)
            .map(|i| db.idx(CYCLE[i % CYCLE.len()]).expect("effect card"))
            .collect(),
    };
    [cards("L1"), cards("L2")]
}

#[derive(Clone, Default)]
struct Side {
    hand: Vec<String>,
    deck: Option<Vec<String>>,
    life: Vec<String>,
    /// How many Life cards from the top lie face up.
    life_up: Vec<usize>,
    /// Hand cards, by id, that the other seat has seen.
    hand_seen: Vec<String>,
    field: Vec<String>,
    rested_field: Vec<String>,
    trash: Vec<String>,
    don: Option<DonCounts>,
    held: crate::state::HeldDon,
    leader_rested: bool,
    /// DON!! given to the Leader, taken from the DON!! deck.
    leader_don: u8,
}

/// A table for one rules test, built at the turn player's Main Phase with coverage checks skipped.
/// Each seat's decklist is exactly the cards placed for it, in the order hand, deck, life, field,
/// rested field, trash.
///
/// Every seat needs a `.deck(..)` call: an empty deck loses at the first rule check, so say so
/// with `.deck(seat, &[])` when that is the point.
#[derive(Clone)]
pub struct Scenario {
    db: Arc<CardDb>,
    leaders: [String; 2],
    turn: u32,
    turn_player: Seat,
    sides: [Side; 2],
}

impl Scenario {
    pub fn new(db: Arc<CardDb>, leaders: [&str; 2]) -> Scenario {
        Scenario {
            db,
            leaders: leaders.map(str::to_owned),
            turn: 3,
            turn_player: Seat::P0,
            sides: Default::default(),
        }
    }

    fn owned(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| (*s).to_owned()).collect()
    }

    pub fn turn(mut self, n: u32, seat: Seat) -> Scenario {
        self.turn = n;
        self.turn_player = seat;
        self
    }

    pub fn hand(mut self, seat: Seat, ids: &[&str]) -> Scenario {
        self.sides[seat.index()].hand = Self::owned(ids);
        self
    }

    /// Top first.
    pub fn deck(mut self, seat: Seat, ids: &[&str]) -> Scenario {
        self.sides[seat.index()].deck = Some(Self::owned(ids));
        self
    }

    /// Top first.
    pub fn life(mut self, seat: Seat, ids: &[&str]) -> Scenario {
        self.sides[seat.index()].life = Self::owned(ids);
        self
    }

    /// The Life cards at these places (0 is the top) lie face up, known to both seats.
    pub fn life_face_up(mut self, seat: Seat, places: &[usize]) -> Scenario {
        self.sides[seat.index()].life_up = places.to_vec();
        self
    }

    /// The first card of each of these ids in `seat`'s hand is known by name to the other seat.
    pub fn hand_seen(mut self, seat: Seat, ids: &[&str]) -> Scenario {
        self.sides[seat.index()].hand_seen = Self::owned(ids);
        self
    }

    /// Characters and a Stage, active and not summoning-sick.
    pub fn field(mut self, seat: Seat, ids: &[&str]) -> Scenario {
        self.sides[seat.index()].field = Self::owned(ids);
        self
    }

    /// As [`Scenario::field`], but rested.
    pub fn rested_field(mut self, seat: Seat, ids: &[&str]) -> Scenario {
        self.sides[seat.index()].rested_field = Self::owned(ids);
        self
    }

    pub fn rest_leader(mut self, seat: Seat) -> Scenario {
        self.sides[seat.index()].leader_rested = true;
        self
    }

    /// `n` DON!! given to `seat`'s Leader, out of the DON!! deck that [`Scenario::don`] sets.
    pub fn leader_don(mut self, seat: Seat, n: u8) -> Scenario {
        self.sides[seat.index()].leader_don = n;
        self
    }

    pub fn trash(mut self, seat: Seat, ids: &[&str]) -> Scenario {
        self.sides[seat.index()].trash = Self::owned(ids);
        self
    }

    /// The 10 DON!! of a seat, which must add up to 10 (none are given to cards).
    pub fn don(mut self, seat: Seat, active: u8, rested: u8, deck: u8) -> Scenario {
        assert_eq!(active + rested + deck, 10, "a seat has 10 DON!!");
        self.sides[seat.index()].don = Some(DonCounts {
            deck,
            active,
            rested,
        });
        self
    }

    /// How many of a seat's active and rested DON!! an effect holds (they stay as they are in the
    /// seat's next Refresh Phase).
    pub fn held_don(mut self, seat: Seat, active: u8, rested: u8) -> Scenario {
        self.sides[seat.index()].held = crate::state::HeldDon { active, rested };
        self
    }

    pub fn build(self) -> Game {
        let db = &self.db;
        let idx = |id: &str| {
            db.idx(id)
                .unwrap_or_else(|| panic!("the scenario names {id}, which the card database lacks"))
        };
        let mut cards = Vec::new();
        let mut decks = Vec::new();
        let mut rested = Vec::new();
        for seat in Seat::BOTH {
            let side = &self.sides[seat.index()];
            let sign: Uid = if seat == Seat::P0 { 1 } else { -1 };
            let deck = side.deck.clone().unwrap_or_else(|| {
                panic!("{seat:?} needs .deck(..): an empty deck loses at the first rule check")
            });
            let leader = idx(&self.leaders[seat.index()]);
            cards.push(Placed {
                uid: sign,
                card: leader,
                owner: seat,
                zone: ZoneKind::Leader,
            });
            let mut list = Vec::new();
            let mut place = |ids: &[String], zone_of: &dyn Fn(CardKind) -> ZoneKind, rest: bool| {
                for id in ids {
                    let card = idx(id);
                    let uid = sign * 10 * (list.len() as Uid + 1);
                    let zone = zone_of(db.def(card).kind);
                    cards.push(Placed {
                        uid,
                        card,
                        owner: seat,
                        zone,
                    });
                    if rest {
                        rested.push(uid);
                    }
                    list.push(card);
                }
            };
            place(&side.hand, &|_| ZoneKind::Hand, false);
            place(&deck, &|_| ZoneKind::Deck, false);
            place(&side.life, &|_| ZoneKind::Life, false);
            let on_field = |k: CardKind| {
                if k == CardKind::Stage {
                    ZoneKind::Stage
                } else {
                    ZoneKind::Characters
                }
            };
            place(&side.field, &on_field, false);
            place(&side.rested_field, &on_field, true);
            place(&side.trash, &|_| ZoneKind::Trash, false);
            if side.leader_rested {
                rested.push(sign);
            }
            decks.push(Deck {
                name: format!("scenario {seat:?}"),
                leader,
                cards: list,
            });
        }
        let setup = TableSetup {
            db: self.db.clone(),
            decks: decks.try_into().expect("two decks"),
            don: [0, 1].map(|i| {
                self.sides[i].don.unwrap_or(DonCounts {
                    deck: 10,
                    active: 0,
                    rested: 0,
                })
            }),
            rng: Rng::new(0),
            turn: self.turn,
            turn_player: self.turn_player,
            step: Step::Main,
        };
        let mut g = Game::from_table(setup, cards);
        g.held = [self.sides[0].held, self.sides[1].held];
        for seat in Seat::BOTH {
            let mut marked: Vec<Uid> = Vec::new();
            for id in &self.sides[seat.index()].hand_seen {
                let card = idx(id);
                let uid = g
                    .zone(seat, ZoneKind::Hand)
                    .into_iter()
                    .find(|&(u, c)| c == card && !marked.contains(&u))
                    .unwrap_or_else(|| panic!("{seat:?} has no unseen {id} in the hand"))
                    .0;
                marked.push(uid);
                g.card_mut(uid).known[seat.other().index()] =
                    crate::knowledge::Knowledge { identity: true, position: false };
            }
            for &place in &self.sides[seat.index()].life_up {
                let uid = g.zone_uids(seat, ZoneKind::Life)[place];
                let c = g.card_mut(uid);
                c.face_up = true;
                c.known = [crate::knowledge::Knowledge::FULL; 2];
            }
        }
        for uid in rested {
            g.card_mut(uid).rested = true;
        }
        for seat in Seat::BOTH {
            let n = self.sides[seat.index()].leader_don;
            let d = &mut g.don[seat.index()];
            assert!(d.deck >= n, "{seat:?} gives {n} DON!! to the Leader from a DON!! deck of {}", d.deck);
            d.deck -= n;
            let leader = g.zone_uids(seat, ZoneKind::Leader)[0];
            g.card_mut(leader).don = n;
        }
        // What may be attacked or played depends on the rested flags just set.
        g.decision = g.decide();
        g
    }
}

/// The first card of `id` in `seat`'s zone `z`.
pub fn uid(g: &Game, seat: Seat, z: ZoneKind, id: &str) -> Uid {
    let idx = g.db.idx(id).unwrap_or_else(|| panic!("no card {id}"));
    g.zone(seat, z)
        .into_iter()
        .find(|&(_, card)| card == idx)
        .unwrap_or_else(|| panic!("{seat:?} has no {id} in {z:?}"))
        .0
}
