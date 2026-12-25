//! The Blackbeard deck's cards that need the Task 4 conditions: a leader's name or type read at a
//! step, the trash count, "any Character costs 12 or more", "your opponent has a Character with
//! 8000 base power or more", and "this Character was played this turn". Each test cites the card's
//! line in `data/card_text.jsonl`. The tests of invented cards check the readings no card shows
//! alone. After them come the Task 5 tests, for the effects that last: to the end of the turn, to
//! the end of someone's next turn, or while the card is in play.

use optcg_cards::testing::{real_db, test_db};
use optcg_cards::{CardDb, repo_path};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::keywords;
use optcg_core::knowledge::Knowledge;
use optcg_core::phase::Phase;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use serde_json::json;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Marshall D. Teach, a Blackbeard leader with the types The Four Emperors and Blackbeard Pirates.
const TEACH: &str = "OP09-081";
/// Buggy, a leader with the type The Four Emperors but not Blackbeard Pirates.
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";
/// Monkey D. Luffy, a leader with the type Elbaph.
const ELBAPH: &str = "OP17-079";
/// Mohji, a vanilla cost-1 Character.
const FILLER: &str = "OP02-060";
/// Vanilla Characters of cost 5 and 7000 power (Vergo) and cost 7 and 8000 power (Hina).
const VERGO: &str = "OP01-065";
const HINA: &str = "EB05-026";
/// A vanilla cost-10 Character with 12000 power.
const KAIDO: &str = "OP01-094";
/// Ripley and Rodo: "This Character gains +12 cost", Rodo only while the leader is {Elbaph}.
const RIPLEY: &str = "EB05-047";
const RODO: &str = "OP17-094";
const ZORO: &str = "OP17-095";
const YAMATO: &str = "EB05-046";
const TEACH_CHARACTER: &str = "OP09-093";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
}

fn base(leaders: [&str; 2]) -> Scenario {
    base_in(real_db(), leaders)
}

fn base_in(db: std::sync::Arc<CardDb>, leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(db, leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn act(g: &mut Game, a: Action) -> Vec<Event> {
    let ev = g
        .apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    for o in &g.decision().options {
        assert!(g.why_not(o).is_none(), "offered {o:?} is accepted");
    }
    ev
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

fn offers(g: &Game, a: Action) -> bool {
    g.decision().options.contains(&a)
}

/// The dump lines of `ids`, with `edit` applied to each card's definition.
fn dump_db(ids: &[&str], edit: impl Fn(&str, &mut serde_json::Value)) -> std::sync::Arc<CardDb> {
    test_db(&dump_lines(ids, edit))
}

fn dump_lines(ids: &[&str], edit: impl Fn(&str, &mut serde_json::Value)) -> String {
    let dump = std::fs::read_to_string(repo_path("data/cards_dump.jsonl")).expect("the dump");
    let mut lines = String::new();
    for line in dump.lines().map(|l| l.trim_start_matches('\u{feff}')) {
        let Some((id, json)) = line.split_once('\t') else {
            continue;
        };
        if ids.contains(&id) {
            let mut v: serde_json::Value = serde_json::from_str(json).expect("a dump line");
            edit(id, &mut v["cardDefinition"]);
            lines.push_str(&format!("{id}\t{v}\n"));
        }
    }
    lines
}

/// `data/card_text.jsonl:1355`, OP09-089 Stronger: "[Activate: Main] You may trash 1 card from your
/// hand and trash this Character: If your Leader has the {Blackbeard Pirates} type, draw 1 card.
/// Then, give up to 1 of your opponent's Characters –2 cost during this turn." The second step
/// needs the type and, being required, ends the effect without it. Buggy's leader shares the type
/// The Four Emperors with Teach's, which isn't enough.
#[test]
fn op09_089_draws_only_under_a_blackbeard_leader() {
    let run = |leader: &str| {
        let mut g = base([leader, ROCKS])
            .field(P0, &["OP09-089"])
            .hand(P0, &[HINA, VERGO])
            .build();
        let stronger = uid(&g, P0, ZoneKind::Characters, "OP09-089");
        let pay = uid(&g, P0, ZoneKind::Hand, HINA);
        act(
            &mut g,
            Action::Activate {
                card: stronger,
                choice: 0,
            },
        );
        act(&mut g, Action::Pick(pay));
        (g, stronger, pay)
    };
    let (g, stronger, pay) = run(TEACH);
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2, "Vergo and the drawn card");
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&pay));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&stronger));
    assert_eq!(g.phase(), Phase::Main);

    for other in [BUGGY, ELBAPH] {
        let (g, stronger, pay) = run(other);
        assert_eq!(
            ids(&g, P0, ZoneKind::Hand).len(),
            1,
            "only the cost was paid under {other}"
        );
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&pay));
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&stronger));
        assert_eq!(g.phase(), Phase::Main);
    }
}

/// `data/card_text.jsonl:2315`, OP17-095 Roronoa Zoro: "If there is a Character with a cost of 12 or
/// more, this Character gains +3000 power." Either player's Character, by current cost (sim
/// `V3PassiveInEffect` 3519, `CharacterCostXOrMoreExists` 28425, `GetCardCost` 28799): Ripley costs 4
/// and her own passive makes it 16, and Rodo's +12 needs an {Elbaph} leader.
#[test]
fn op17_095_gets_3000_while_any_character_costs_12() {
    let power = |leaders: [&str; 2], mine: &[&str], theirs: &[&str]| {
        let mut own = vec![ZORO];
        own.extend_from_slice(mine);
        let g = base(leaders).field(P0, &own).field(P1, theirs).build();
        let zoro = uid(&g, P0, ZoneKind::Characters, ZORO);
        g.power(zoro)
    };
    assert_eq!(power([TEACH, ROCKS], &[], &[]), 2000, "nothing costs 12");
    assert_eq!(
        power([TEACH, ROCKS], &[KAIDO], &[HINA]),
        2000,
        "costs 10 and 7 are short"
    );
    assert_eq!(
        power([TEACH, ROCKS], &[RIPLEY], &[]),
        5000,
        "her cost is 4 printed and 16 now: her own side counts"
    );
    assert_eq!(
        power([TEACH, ROCKS], &[], &[RIPLEY]),
        5000,
        "the opponent's side counts too"
    );
    assert_eq!(
        power([ELBAPH, ROCKS], &[], &[RODO]),
        2000,
        "Rodo costs 1 under a leader that isn't {{Elbaph}}"
    );
    assert_eq!(
        power([TEACH, ELBAPH], &[], &[RODO]),
        5000,
        "and 13 under its owner's {{Elbaph}} leader"
    );
    assert_eq!(
        power([TEACH, ELBAPH], &[RODO], &[]),
        2000,
        "and on Zoro's side, under Teach"
    );
    assert_eq!(
        power([ELBAPH, ROCKS], &[RODO], &[]),
        5000,
        "Rodo costs 13 under an {{Elbaph}} leader"
    );
}

/// OP17-095's boundary: a Character of cost 12 turns the passive on and one of cost 11 doesn't. The
/// Character is Kaido with his printed cost changed.
#[test]
fn op17_095_needs_a_cost_of_exactly_12_or_more() {
    let power = |cost: u8| {
        let db = dump_db(&[TEACH, ROCKS, ZORO, KAIDO, FILLER], |id, def| {
            if id == KAIDO {
                def["cardCost"] = cost.into();
            }
        });
        let g = Scenario::new(db, [TEACH, ROCKS])
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .field(P0, &[ZORO])
            .field(P1, &[KAIDO])
            .build();
        g.power(uid(&g, P0, ZoneKind::Characters, ZORO))
    };
    assert_eq!(power(11), 2000);
    assert_eq!(power(12), 5000);
    assert_eq!(power(13), 5000);
}

/// OP17-095's second effect, `data/card_text.jsonl:2315`: "If one of your Characters would be removed
/// from the field by your opponent's effect, you may place 3 cards from your trash at the bottom of
/// your deck in any order instead." It is offered with 3 cards in the trash and not with 2 (sim
/// `CanUseV3ActionStep` 3922, read by CR 8-1-3-4-5). OP09-051 Buggy puts one of Zoro's owner's
/// Characters at the bottom of their deck.
#[test]
fn op17_095_instead_effect_is_offered_with_3_cards_in_the_trash_and_not_with_2() {
    let setup = |trash: &[&str]| {
        let mut g = base([BUGGY, TEACH])
            .hand(P0, &["OP09-051"])
            .field(P1, &[ZORO, FILLER])
            .trash(P1, trash)
            .build();
        let remover = uid(&g, P0, ZoneKind::Hand, "OP09-051");
        let target = uid(&g, P1, ZoneKind::Characters, FILLER);
        act(&mut g, Action::Deploy(remover));
        act(&mut g, Action::Pick(target));
        (g, target)
    };
    let (g, target) = setup(&[HINA, VERGO]);
    assert_eq!(g.decision().actor, P0, "2 cards: Zoro's effect can't be carried out");
    assert!(ids(&g, P1, ZoneKind::Deck).contains(&target), "so the removal happens");

    let (mut g, target) = setup(&[HINA, VERGO, KAIDO]);
    assert_eq!(g.decision().actor, P1, "3 cards: Zoro's owner is asked");
    act(&mut g, Action::Pick(optcg_core::effects::ORDER_BASE));
    assert!(
        ids(&g, P1, ZoneKind::Characters).contains(&target),
        "the Character is still there while the owner decides"
    );
    let trash = ids(&g, P1, ZoneKind::Trash);
    assert_eq!(trash.len(), 3);
    let confirm = g.decision().options.clone();
    assert!(!confirm.is_empty(), "the owner has something to answer");
    // The owner confirms, then the three cards go to the bottom of the deck in the order shown.
    let mut guard = 0;
    while g.decision().actor == P1 && guard < 12 {
        guard += 1;
        let next = g
            .decision()
            .options
            .iter()
            .copied()
            .find(|o| !matches!(o, Action::Button { kind: ButtonKind::Cancel, .. }))
            .expect("an answer");
        act(&mut g, next);
    }
    assert!(
        ids(&g, P1, ZoneKind::Characters).contains(&target),
        "the replacement kept the Character"
    );
    assert!(ids(&g, P1, ZoneKind::Trash).is_empty(), "the trash went under the deck");
    assert_eq!(ids(&g, P1, ZoneKind::Deck).len(), 8 + 3);
}

/// `data/card_text.jsonl:291`, EB05-046 Yamato: "If your opponent has a Character with 8000 base power
/// or more, this Character gains [Blocker] and +3000 power." Base power is the printed power (sim
/// `PlayerHasXCardsWithBasePowerXOrMore` 28477, `GetCardOriginalPower` 28694), of the opponent's
/// Characters, not their Leader.
#[test]
fn eb05_046_blocks_with_3000_more_against_an_8000_base_power_character() {
    let state = |mine: &[&str], theirs: &[&str]| {
        let mut own = vec![YAMATO];
        own.extend_from_slice(mine);
        let g = base([TEACH, ROCKS])
            .field(P0, &own)
            .field(P1, theirs)
            .build();
        let yamato = uid(&g, P0, ZoneKind::Characters, YAMATO);
        (keywords::has_blocker(&g, yamato), g.power(yamato))
    };
    assert_eq!(state(&[], &[]), (false, 5000));
    assert_eq!(state(&[], &[VERGO]), (false, 5000), "7000 is short");
    assert_eq!(state(&[HINA], &[VERGO]), (false, 5000), "only the opponent's count");
    assert_eq!(state(&[], &[HINA]), (true, 8000), "8000 is enough");
    assert_eq!(state(&[], &[VERGO, KAIDO]), (true, 8000), "and 12000");
}

/// EB05-046: a printed 7000 with a DON!! given is 8000 now but not 8000 base, and an opponent's
/// Leader doesn't count whatever its power. The Leader here is Rocks with its power set to 9000.
#[test]
fn eb05_046_reads_printed_power_of_characters_only() {
    let mut g = base([TEACH, ROCKS])
        .turn(4, P1)
        .field(P0, &[YAMATO])
        .field(P1, &[VERGO])
        .build();
    let (yamato, vergo) = (
        uid(&g, P0, ZoneKind::Characters, YAMATO),
        uid(&g, P1, ZoneKind::Characters, VERGO),
    );
    act(&mut g, Action::AttachDon(vergo));
    assert_eq!(g.power(vergo), 8000, "its power now");
    assert!(!keywords::has_blocker(&g, yamato), "its base power is 7000");

    let db = dump_db(&[TEACH, ROCKS, YAMATO, FILLER], |id, def| {
        if id == ROCKS {
            def["cardPower"] = 9000.into();
        }
    });
    let g = Scenario::new(db, [TEACH, ROCKS])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .field(P0, &[YAMATO])
        .build();
    let yamato = uid(&g, P0, ZoneKind::Characters, YAMATO);
    assert!(!keywords::has_blocker(&g, yamato), "a Leader of 9000 isn't a Character");
    assert_eq!(g.power(yamato), 5000);
}

/// EB05-046 in a battle: with Hina on the other side Yamato may block and is 8000, so Vergo's 7000
/// doesn't K.O. it. Without Hina she isn't offered.
#[test]
fn eb05_046_blocks_and_survives_a_7000_attacker() {
    let battle = |theirs: &[&str]| {
        let mut g = base([TEACH, ROCKS])
            .turn(4, P1)
            .field(P0, &[YAMATO])
            .field(P1, theirs)
            .build();
        let vergo = uid(&g, P1, ZoneKind::Characters, VERGO);
        let target = ids(&g, P0, ZoneKind::Leader)[0];
        act(&mut g, Action::Attack(vergo));
        act(&mut g, Action::Pick(target));
        // Yamato's own [On Your Opponent's Attack] is asked first.
        act(&mut g, button(ButtonKind::Cancel));
        g
    };
    let mut g = battle(&[VERGO, HINA]);
    let yamato = uid(&g, P0, ZoneKind::Characters, YAMATO);
    assert!(offers(&g, Action::Pick(yamato)), "she may block");
    act(&mut g, Action::Pick(yamato));
    act(&mut g, button(ButtonKind::ResolveAttack));
    assert!(
        ids(&g, P0, ZoneKind::Characters).contains(&yamato),
        "8000 against 7000"
    );

    let g = battle(&[VERGO]);
    let yamato = uid(&g, P0, ZoneKind::Characters, YAMATO);
    assert!(!offers(&g, Action::Pick(yamato)), "not a Blocker");
}

/// `data/card_text.jsonl:1359`, OP09-093 Marshall.D.Teach: "[Activate: Main] [Once Per Turn] If your
/// Leader has the {Blackbeard Pirates} type and this Character was played on this turn, ..." Offered
/// the turn it is played (sim `CanUseV3Action` 3089: `bFirstTurn`, set when it is played and cleared
/// when its owner's turn begins) and no later, under a Blackbeard leader only.
#[test]
fn op09_093_activates_only_on_the_turn_it_was_played() {
    let activate = |teach| Action::Activate {
        card: teach,
        choice: 1,
    };
    let mut g = base([TEACH, ROCKS])
        .hand(P0, &[TEACH_CHARACTER])
        .field(P1, &[FILLER])
        .build();
    let teach = uid(&g, P0, ZoneKind::Hand, TEACH_CHARACTER);
    act(&mut g, Action::Deploy(teach));
    assert!(offers(&g, activate(teach)), "on the turn it was played");
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.decision().actor, P0);
    assert!(!offers(&g, activate(teach)), "on the next turn of its owner");

    let g = base([TEACH, ROCKS]).field(P0, &[TEACH_CHARACTER]).build();
    let teach = uid(&g, P0, ZoneKind::Characters, TEACH_CHARACTER);
    assert!(!offers(&g, activate(teach)), "a Character that was already there");

    let mut g = base([BUGGY, ROCKS]).hand(P0, &[TEACH_CHARACTER]).build();
    let teach = uid(&g, P0, ZoneKind::Hand, TEACH_CHARACTER);
    act(&mut g, Action::Deploy(teach));
    assert!(!offers(&g, activate(teach)), "played, but under a leader that isn't Blackbeard");
}

/// OP09-093's use goes through: the Leader step runs for a Character played this turn, and the
/// next turn's [Once Per Turn] is a new use only for a Character played that turn.
#[test]
fn op09_093_negates_the_leader_on_the_turn_it_was_played() {
    let mut g = base([TEACH, ROCKS]).hand(P0, &[TEACH_CHARACTER]).build();
    let teach = uid(&g, P0, ZoneKind::Hand, TEACH_CHARACTER);
    act(&mut g, Action::Deploy(teach));
    act(
        &mut g,
        Action::Activate {
            card: teach,
            choice: 1,
        },
    );
    let their_leader = ids(&g, P1, ZoneKind::Leader)[0];
    assert!(offers(&g, Action::Pick(their_leader)));
    act(&mut g, Action::Pick(their_leader));
    assert!(g.card(their_leader).silenced);
}

/// The invented cards: a Leader `LA` with the type 10, `LB` with the types 10 and 11, `LC` with 12, and
/// Characters that run one step behind each reading.
fn invented() -> std::sync::Arc<CardDb> {
    let leader = |id: &str, types: &[u16]| {
        let def = json!({ "cardType": 0, "characterName": id, "cardLife": 5, "cardPower": 5000,
            "cardCategories": types });
        format!("{id}\t{}\n", json!({ "cardDefinition": def }))
    };
    let draw = |details: serde_json::Value| {
        json!({ "details": details, "target": [], "effect": { "DrawCards": 1 } })
    };
    let character = |id: &str, cost: u8, action: serde_json::Value| {
        let def = json!({ "cardType": 1, "characterName": id, "cardCost": cost, "cardPower": 3000,
            "actionV3s": [action] });
        format!("{id}\t{}\n", json!({ "cardDefinition": def }))
    };
    let on_play = |steps: serde_json::Value| json!({ "proc": { "OnPlay": true }, "steps": steps });
    test_db(
        &[
            leader("LA", &[10]),
            leader("LB", &[10, 11]),
            leader("LC", &[12]),
            character(
                "ANY_OF_TWO",
                1,
                on_play(json!([draw(json!({ "LeaderCategoryRequired": [11, 12] }))])),
            ),
            character(
                "NAMED_LC",
                1,
                on_play(json!([draw(json!({ "LeaderNameRequired": ["LC", "Nobody"] }))])),
            ),
            character(
                "TRASH_3",
                1,
                on_play(json!([draw(json!({})), draw(json!({ "TrashXOrMore": 3 }))])),
            ),
            character(
                "TRASH_3_REQUIRED",
                1,
                on_play(json!([draw(json!({ "Required": true, "TrashXOrMore": 3 })), draw(json!({}))])),
            ),
            character(
                "PASSIVE_NEEDS_LC",
                1,
                json!({ "proc": { "Passive": true }, "steps": [{
                    "details": { "LeaderCategoryRequired": [12] }, "target": [],
                    "effect": { "PassivePowerChange": 2000 } }] }),
            ),
            character(
                "PASSIVE_NEEDS_NAME",
                1,
                json!({ "proc": { "Passive": true }, "steps": [{
                    "details": { "LeaderNameRequired": ["LB"] }, "target": [],
                    "effect": { "PassivePowerChange": 2000 } }] }),
            ),
        ]
        .concat(),
    )
}

fn invented_hand(leader: &str, card: &str, trash: usize) -> usize {
    let mut g = Scenario::new(invented(), [leader, "LA"])
        .deck(P0, &["ANY_OF_TWO"; 8])
        .deck(P1, &["ANY_OF_TWO"; 8])
        .hand(P0, &[card])
        .trash(P0, &vec!["ANY_OF_TWO"; trash])
        .don(P0, 10, 0, 0)
        .build();
    let c = uid(&g, P0, ZoneKind::Hand, card);
    act(&mut g, Action::Deploy(c));
    ids(&g, P0, ZoneKind::Hand).len()
}

/// A leader needs only one of the listed types (sim `CardHasCategories` 31622, not requiring all),
/// and a name is the whole name (`CardHasNames` 31643), at the step that carries them (sim
/// `CanUseV3ActionStep` 3620-3631).
#[test]
fn a_step_asks_for_one_of_the_leaders_types_or_names() {
    assert_eq!(invented_hand("LA", "ANY_OF_TWO", 0), 0, "type 10 is neither 11 nor 12");
    assert_eq!(invented_hand("LB", "ANY_OF_TWO", 0), 1, "type 11 is one of two");
    assert_eq!(invented_hand("LC", "ANY_OF_TWO", 0), 1, "type 12 is the other");
    assert_eq!(invented_hand("LC", "NAMED_LC", 0), 1);
    assert_eq!(invented_hand("LB", "NAMED_LC", 0), 0);
}

/// A step that needs 3 cards in its player's trash runs with 3 and is skipped with 2, or ends the
/// effect when it is required (sim `CanUseV3ActionStep` 3922 and `V3ActionStepFailed`, as
/// `Details::required` says).
#[test]
fn a_step_needs_the_trash_count_when_it_starts() {
    assert_eq!(invented_hand("LA", "TRASH_3", 2), 1, "the second draw is skipped");
    assert_eq!(invented_hand("LA", "TRASH_3", 3), 2, "both draw");
    assert_eq!(invented_hand("LA", "TRASH_3_REQUIRED", 2), 0, "the effect ends at once");
    assert_eq!(invented_hand("LA", "TRASH_3_REQUIRED", 3), 2);
}

/// A passive reads its first step's leader conditions as well (sim `V3PassiveInEffect` 3403, 3419).
#[test]
fn a_passive_reads_the_leader_conditions_of_its_first_step() {
    let power = |leader: &str, card: &str| {
        let g = Scenario::new(invented(), [leader, "LA"])
            .deck(P0, &["ANY_OF_TWO"; 8])
            .deck(P1, &["ANY_OF_TWO"; 8])
            .field(P0, &[card])
            .build();
        g.power(uid(&g, P0, ZoneKind::Characters, card))
    };
    assert_eq!(power("LC", "PASSIVE_NEEDS_LC"), 5000);
    assert_eq!(power("LB", "PASSIVE_NEEDS_LC"), 3000);
    assert_eq!(power("LB", "PASSIVE_NEEDS_NAME"), 5000);
    assert_eq!(power("LC", "PASSIVE_NEEDS_NAME"), 3000);
}

/// OP18-080 Van Augur, from the 1.45b card data (it isn't in the 1.45a dump): "[Your Turn] [Once Per
/// Turn] When a card in your hand is trashed by your Leader's effect, if your Leader is [Marshall
/// D. Teach] and you have no other [Van Augur], draw 1 card." The trigger moment is a later piece,
/// so here the draw is an [Activate: Main], and only its steps are the card's own: the Leader's
/// name on the action and the name check on the step (sim `CanUseV3ActionStep` 3780,
/// `CharacterNameIsInDeploy` 12378): another [Van Augur] on the field stops the draw, the card
/// itself doesn't.
#[test]
fn op18_080_draws_only_with_no_other_van_augur() {
    let leader = |id: &str, name: &str| {
        let def = json!({ "cardType": 0, "characterName": name, "cardLife": 5, "cardPower": 5000 });
        format!("{id}\t{}\n", json!({ "cardDefinition": def }))
    };
    let van_augur = json!({ "cardType": 1, "characterName": "Van Augur", "cardCost": 4,
        "cardPower": 5000, "cardCategories": [28, 127], "cardColors": [4], "actionV3s": [
        { "proc": { "OncePerTurn": true, "ActivateMain": true, "YourTurn": true,
            "LeaderNameRequired": ["Marshall D. Teach"] },
          "steps": [{ "details": { "AllyNameNotInPlay": ["Van Augur"] }, "target": [],
            "effect": { "DrawCards": 1 } }] },
        { "proc": { "OnKO": true }, "steps": [{ "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }
    ] });
    let other = json!({ "cardType": 1, "characterName": "Someone Else", "cardCost": 1, "cardPower": 1000 });
    let db = test_db(&format!(
        "{}{}OP18-080\t{}\nOTHER\t{}\n",
        leader("LT", "Marshall D. Teach"),
        leader("LO", "Somebody Else"),
        json!({ "cardDefinition": van_augur }),
        json!({ "cardDefinition": other }),
    ));
    let hand_after = |leader: &str, field: &[&str]| {
        let mut own = vec!["OP18-080"];
        own.extend_from_slice(field);
        let mut g = Scenario::new(db.clone(), [leader, "LO"])
            .deck(P0, &["OTHER"; 8])
            .deck(P1, &["OTHER"; 8])
            .field(P0, &own)
            .build();
        let card = uid(&g, P0, ZoneKind::Characters, "OP18-080");
        let activate = Action::Activate { card, choice: 0 };
        offers(&g, activate).then(|| {
            act(&mut g, activate);
            ids(&g, P0, ZoneKind::Hand).len()
        })
    };
    assert_eq!(hand_after("LT", &[]), Some(1), "alone: it doesn't count itself");
    assert_eq!(hand_after("LT", &["OTHER"]), Some(1), "another name doesn't stop it");
    assert_eq!(hand_after("LT", &["OP18-080"]), Some(0), "a second Van Augur does");
    assert_eq!(hand_after("LO", &[]), None, "and the Leader must be Marshall D. Teach");
}

// Task 5: the effects that last.

const STRONGER: &str = "OP09-089";
const CATARINA: &str = "OP09-084";
const BURGESS: &str = "OP09-086";
const KUZAN: &str = "OP10-082";
const BUGGY_CHARACTER: &str = "OP09-051";
/// A cost-2 Character with a passive [Blocker], and a cost-4 one with "[On Play] Draw 1 card."
const BLUENO: &str = "EB01-017";
const WEEVIL: &str = "EB01-023";

/// Real cards from the dump, with invented ones beside them. Each invented card is a Character of
/// cost 1 and 6000 power with the one action given.
fn mixed_db(real: &[&str], invented: &[(&str, serde_json::Value)]) -> std::sync::Arc<CardDb> {
    let mut lines = dump_lines(real, |_, _| {});
    for (id, action) in invented {
        let def = json!({ "cardType": 1, "characterName": id, "cardCost": 1, "cardPower": 6000,
            "actionV3s": [action] });
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    }
    test_db(&lines)
}

fn step(details: serde_json::Value, target: serde_json::Value, effect: serde_json::Value) -> serde_json::Value {
    json!({ "details": details, "target": target, "effect": effect })
}

fn on_play(steps: serde_json::Value) -> serde_json::Value {
    json!({ "proc": { "OnPlay": true }, "steps": steps })
}

fn main_action(steps: serde_json::Value) -> serde_json::Value {
    json!({ "proc": { "ActivateMain": true }, "steps": steps })
}

/// An enemy Character the effect asks for, with `effect` done to it.
fn enemy_target(effect: serde_json::Value, cost_or_less: u8) -> serde_json::Value {
    let mut target = json!({ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true });
    if cost_or_less > 0 {
        target["CostOrLess"] = cost_or_less.into();
    }
    step(json!({ "NoCancel": true }), json!([target]), effect)
}

/// What Task 5 needs beyond the real cards: a [Trigger] with no effect, cards that remove an enemy
/// Character in each of the three ways, one that removes every enemy Character, one that hands the
/// removal to the other player, one that removes the player's own Character, and own-turn
/// versions of the effects that last.
fn lasting_db() -> std::sync::Arc<CardDb> {
    let own = |effect: serde_json::Value| {
        step(
            json!({ "NoCancel": true }),
            json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
            effect,
        )
    };
    mixed_db(
        &[
            TEACH, ROCKS, BUGGY, ELBAPH, FILLER, VERGO, HINA, KAIDO, YAMATO, STRONGER, CATARINA,
            BURGESS, KUZAN, BUGGY_CHARACTER, BLUENO, WEEVIL, TEACH_CHARACTER,
        ],
        &[
            ("TRIG", json!({ "proc": { "Trigger": true }, "steps": [] })),
            ("TRASHER", on_play(json!([enemy_target(json!({ "TrashCard": true }), 0)]))),
            ("BOUNCER", on_play(json!([enemy_target(json!({ "SendToHand": true }), 0)]))),
            ("BOTTOMER", on_play(json!([enemy_target(json!({ "SendToDeckBottom": true }), 0)]))),
            ("TRASH_3", main_action(json!([enemy_target(json!({ "TrashCard": true }), 3)]))),
            (
                "TRASH_ALL",
                on_play(json!([step(
                    json!({}),
                    json!([{ "AutoAllMatchingTargets": true, "DeployedCharacter": true, "EnemyOnly": true }]),
                    json!({ "TrashCard": true })
                )])),
            ),
            (
                "FORCER",
                on_play(json!([
                    step(json!({}), json!([]), json!({ "ForceOpponent": true })),
                    own(json!({ "TrashCard": true }))
                ])),
            ),
            ("TRASH_OWN", on_play(json!([own(json!({ "TrashCard": true }))]))),
            (
                "BOTH_KEYWORDS",
                main_action(json!([
                    step(json!({}), json!([{ "AutoSelf": true }]), json!({ "GainDoubleAttack": true })),
                    step(json!({}), json!([{ "AutoSelf": true }]), json!({ "GainBanish": true }))
                ])),
            ),
            (
                "LEADER_TO_7000",
                main_action(json!([step(
                    json!({}),
                    json!([{ "AutoAllMatchingTargets": true, "Leader": true, "FriendlyOnly": true }]),
                    json!({ "SetBasePower": 7000 })
                )])),
            ),
            ("CHARACTER_TO_8000", main_action(json!([own(json!({ "SetBasePower": 8000 }))]))),
            ("NEGATE_TO_END", main_action(json!([enemy_target(json!({ "SilenceToOwnersEnd": true }), 0)]))),
        ],
    )
}

fn lasting(leaders: [&str; 2]) -> Scenario {
    base_in(lasting_db(), leaders)
}

fn deploy(g: &mut Game, seat: Seat, id: &str) -> Uid {
    let card = uid(g, seat, ZoneKind::Hand, id);
    act(g, Action::Deploy(card));
    card
}

fn field_uid(g: &Game, seat: Seat, id: &str) -> Uid {
    uid(g, seat, ZoneKind::Characters, id)
}

fn leader_of(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Leader)[0]
}

fn powers_compared(ev: &[Event]) -> Vec<(i32, i32)> {
    ev.iter()
        .filter_map(|e| match e {
            Event::PowersCompared { attacker_power, defender_power, .. } => {
                Some((*attacker_power, *defender_power))
            }
            _ => None,
        })
        .collect()
}

/// `data/card_text.jsonl:291`, EB05-046 Yamato: "[On Your Opponent's Attack] You may trash 1 card
/// from your hand: If you have 10 or more cards in your trash, your Leader's base power becomes
/// 7000 during this turn." The second step needs 10 cards in the trash when it starts, so the card
/// just paid counts (sim `CanUseV3ActionStep` 3922), and the Leader's base power is set to 7000
/// (`DoV3ActionStep` 1780), 2000 over Teach's printed 5000.
#[test]
fn eb05_046_makes_the_leaders_base_power_7000_with_10_in_the_trash() {
    let attacked = |in_trash: usize| {
        let mut g = base([TEACH, ROCKS])
            .turn(4, P1)
            .field(P0, &[YAMATO])
            .hand(P0, &[FILLER])
            .trash(P0, &vec![FILLER; in_trash])
            .field(P1, &[VERGO])
            .build();
        let vergo = field_uid(&g, P1, VERGO);
        let leader = leader_of(&g, P0);
        act(&mut g, Action::Attack(vergo));
        act(&mut g, Action::Pick(leader));
        let pay = uid(&g, P0, ZoneKind::Hand, FILLER);
        act(&mut g, Action::Pick(pay));
        (g, leader)
    };
    for (in_trash, base_power) in [(9, 7000), (10, 7000), (8, 5000), (0, 5000)] {
        let (g, leader) = attacked(in_trash);
        assert_eq!(
            g.power(leader),
            base_power,
            "{in_trash} in the trash before paying, {} after",
            in_trash + 1
        );
    }

    let (mut g, leader) = attacked(9);
    act(&mut g, button(ButtonKind::NoBlocker));
    let ev = act(&mut g, button(ButtonKind::ResolveAttack));
    assert_eq!(powers_compared(&ev), [(7000, 7000)], "the battle reads the new base power");
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0);
    assert_eq!(g.power(leader), 5000, "it lasted to the end of the turn");
}

/// Given DON!! add to a base power that was set (CR 6-5-5-2: during its owner's turn), and the
/// setting ends when the next turn begins whoever's it is (sim `RefreshCardOncePerTurns` 7230, from
/// `PlayerTurn_Untap` 30193 for both players' cards). The own-turn card is invented.
#[test]
fn a_set_base_power_takes_given_don_and_ends_with_the_turn() {
    let mut g = lasting([TEACH, ROCKS]).field(P0, &["LEADER_TO_7000"]).build();
    let (setter, leader) = (field_uid(&g, P0, "LEADER_TO_7000"), leader_of(&g, P0));
    act(&mut g, Action::AttachDon(leader));
    assert_eq!(g.power(leader), 6000);
    act(&mut g, Action::Activate { card: setter, choice: 0 });
    assert_eq!(g.power(leader), 8000, "7000 and the DON!!");
    act(&mut g, Action::AttachDon(leader));
    assert_eq!(g.power(leader), 9000, "a DON!! given afterwards adds as well");
    act(&mut g, Action::EndTurn);
    assert_eq!(g.power(leader), 5000, "the opponent's turn: no longer set, DON!! don't count");
    act(&mut g, Action::EndTurn);
    assert_eq!(g.power(leader), 5000, "its owner's next turn: the DON!! came back, nothing is set");
}

/// The base power an effect sets is the one "base power or more" conditions read (sim
/// `GetCardOriginalPower` 28694): with Vergo's set to 8000, the opponent's Yamato (EB05-046, "if
/// your opponent has a Character with 8000 base power or more") blocks and has +3000, and it goes
/// when the setting does. The setting card is invented.
#[test]
fn a_set_base_power_is_what_a_base_power_condition_reads() {
    let mut g = lasting([TEACH, ROCKS])
        .field(P0, &["CHARACTER_TO_8000", VERGO])
        .field(P1, &[YAMATO])
        .build();
    let (setter, vergo, yamato) = (
        field_uid(&g, P0, "CHARACTER_TO_8000"),
        field_uid(&g, P0, VERGO),
        field_uid(&g, P1, YAMATO),
    );
    assert!(!keywords::has_blocker(&g, yamato), "7000 is short");
    act(&mut g, Action::Activate { card: setter, choice: 0 });
    act(&mut g, Action::Pick(vergo));
    assert_eq!(g.power(vergo), 8000);
    assert!(keywords::has_blocker(&g, yamato), "8000 base power now");
    assert_eq!(g.power(yamato), 8000);
    act(&mut g, Action::EndTurn);
    assert!(!keywords::has_blocker(&g, yamato), "back to the printed 7000");
}

/// A set base power replaces the printed one, up or down, as the sim stores the change from the
/// printed power (`SetBasePower - GetCardOriginalPowerNoBasePowerChange`, 1785): a Leader printed
/// at 9000 whose base power "becomes 7000" has 7000.
#[test]
fn a_set_base_power_below_the_printed_one_lowers_it() {
    let mut lines = dump_lines(&[TEACH, ROCKS, FILLER], |id, def| {
        if id == TEACH {
            def["cardPower"] = 9000.into();
        }
    });
    let setter = json!({ "cardType": 1, "characterName": "S", "cardCost": 1, "cardPower": 3000,
        "actionV3s": [main_action(json!([step(
            json!({}),
            json!([{ "AutoAllMatchingTargets": true, "Leader": true, "FriendlyOnly": true }]),
            json!({ "SetBasePower": 7000 })
        )]))] });
    lines.push_str(&format!("S\t{}\n", json!({ "cardDefinition": setter })));
    let mut g = base_in(test_db(&lines), [TEACH, ROCKS]).field(P0, &["S"]).build();
    let (setter, leader) = (field_uid(&g, P0, "S"), leader_of(&g, P0));
    assert_eq!(g.power(leader), 9000);
    act(&mut g, Action::Activate { card: setter, choice: 0 });
    assert_eq!(g.power(leader), 7000);
}

/// `data/card_text.jsonl:1355`, OP09-089 Stronger: "... Then, give up to 1 of your opponent's
/// Characters –2 cost during this turn." The cost goes down by 2 (sim `ChangeCardCost` 11885, which
/// adds), never below 0 (`GetCardCost` 28800), is what a "cost 3 or less" check reads, adds up with a
/// second change, and is gone when the turn ends (`CheckEndOfTurnActions` 23622).
#[test]
fn op09_089_takes_2_off_a_cost_for_the_turn() {
    let stronger_on = |theirs: &[&str]| {
        let mut g = lasting([TEACH, ROCKS])
            .field(P0, &[STRONGER, "TRASH_3"])
            .hand(P0, &[HINA])
            .field(P1, theirs)
            .build();
        let stronger = field_uid(&g, P0, STRONGER);
        let pay = uid(&g, P0, ZoneKind::Hand, HINA);
        act(&mut g, Action::Activate { card: stronger, choice: 0 });
        act(&mut g, Action::Pick(pay));
        g
    };
    let mut g = stronger_on(&[VERGO]);
    let (vergo, remover) = (field_uid(&g, P1, VERGO), field_uid(&g, P0, "TRASH_3"));
    assert!(offers(&g, Action::Pick(vergo)), "it may be chosen");
    act(&mut g, Action::Pick(vergo));
    assert_eq!(g.cost(vergo), 3, "5 and -2");

    // A later effect that asks for cost 3 or less offers it now, and not without the change.
    act(&mut g, Action::Activate { card: remover, choice: 0 });
    assert!(offers(&g, Action::Pick(vergo)), "cost 3 or less");
    let mut plain = lasting([TEACH, ROCKS])
        .field(P0, &["TRASH_3"])
        .field(P1, &[VERGO])
        .build();
    let remover = field_uid(&plain, P0, "TRASH_3");
    act(&mut plain, Action::Activate { card: remover, choice: 0 });
    assert!(!offers(&plain, Action::Pick(field_uid(&plain, P1, VERGO))), "cost 5");

    act(&mut g, Action::Pick(vergo));
    assert!(!ids(&g, P1, ZoneKind::Characters).contains(&vergo), "and it was trashed");

    let mut g = stronger_on(&[FILLER]);
    let filler = field_uid(&g, P1, FILLER);
    act(&mut g, Action::Pick(filler));
    assert_eq!(g.cost(filler), 0, "a cost of 1 is not taken below 0");

    let mut g = stronger_on(&[VERGO]);
    let vergo = field_uid(&g, P1, VERGO);
    act(&mut g, Action::Pick(vergo));
    act(&mut g, Action::EndTurn);
    assert_eq!(g.cost(vergo), 5, "the opponent's turn: the cost is back");
}

/// Two changes to one Character add (sim `iCostChange += iCost`, 11882).
#[test]
fn two_cost_changes_add_up() {
    let mut g = lasting([TEACH, ROCKS])
        .field(P0, &[STRONGER, STRONGER])
        .hand(P0, &[HINA, KAIDO])
        .field(P1, &[VERGO])
        .build();
    let vergo = field_uid(&g, P1, VERGO);
    let (hina, kaido) = (uid(&g, P0, ZoneKind::Hand, HINA), uid(&g, P0, ZoneKind::Hand, KAIDO));
    for (pay, stronger) in [hina, kaido].into_iter().zip(ids(&g, P0, ZoneKind::Characters)) {
        act(&mut g, Action::Activate { card: stronger, choice: 0 });
        act(&mut g, Action::Pick(pay));
        act(&mut g, Action::Pick(vergo));
    }
    assert_eq!(g.cost(vergo), 1, "5 less 2 and 2");
}

/// `data/card_text.jsonl:1359`, OP09-093 Marshall.D.Teach: "... negate the effect of up to 1 of your
/// opponent's Leader during this turn. Then, negate the effect of up to 1 of your opponent's
/// Characters and that Character cannot attack until the end of your opponent's next turn." The
/// Leader is negated for the turn, and the Character until the end of its owner's turn (sim
/// `SilenceCardToOwnersEnd` 12043, cleared by `CheckEndOfTurnActions` 23636): the opponent's turn
/// is in between, and the "can't attack" ends then too (D014).
#[test]
fn op09_093_negates_and_stops_a_character_until_the_end_of_its_owners_next_turn() {
    let mut g = lasting([TEACH, ROCKS])
        .hand(P0, &[TEACH_CHARACTER])
        .field(P1, &[BLUENO])
        .build();
    let (teach, blueno) = (uid(&g, P0, ZoneKind::Hand, TEACH_CHARACTER), field_uid(&g, P1, BLUENO));
    let their_leader = leader_of(&g, P1);
    assert!(keywords::has_blocker(&g, blueno));
    act(&mut g, Action::Deploy(teach));
    act(&mut g, Action::Activate { card: teach, choice: 1 });
    act(&mut g, Action::Pick(their_leader));
    act(&mut g, Action::Pick(blueno));
    assert!(g.card(their_leader).silenced && g.card(blueno).silenced);
    assert!(g.cant_attack(blueno));
    assert!(!keywords::has_blocker(&g, blueno), "its [Blocker] is an effect, negated");

    // Its owner's turn: still negated and still stopped; the Leader is not.
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P1);
    assert!(!g.card(their_leader).silenced, "the Leader was negated for P0's turn only");
    assert!(g.card(blueno).silenced && g.cant_attack(blueno));
    assert!(g.attack_targets(blueno).is_empty(), "it can't attack");
    assert!(!keywords::has_blocker(&g, blueno));
    // Its owner's turn ends, and so do both.
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0);
    assert!(!g.card(blueno).silenced && !g.cant_attack(blueno));
    assert!(keywords::has_blocker(&g, blueno));
}

/// The end of "until the end of its owner's turn" belongs to the owner's turn. The invented
/// negation is used on the opponent's turn too, and ends at the end of that turn.
#[test]
fn a_negation_to_the_end_of_the_owners_turn_ends_at_the_end_of_that_turn() {
    // P0 negates P1's Blueno on P0's turn: it ends at the end of P1's turn (above). P1 negates P0's
    // Blueno on P1's own turn: it ends when P0's next turn ends.
    let mut g = lasting([TEACH, ROCKS])
        .turn(4, P1)
        .field(P0, &[BLUENO])
        .field(P1, &["NEGATE_TO_END"])
        .build();
    let (negater, blueno) = (field_uid(&g, P1, "NEGATE_TO_END"), field_uid(&g, P0, BLUENO));
    act(&mut g, Action::Activate { card: negater, choice: 0 });
    act(&mut g, Action::Pick(blueno));
    assert!(g.card(blueno).silenced);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0);
    assert!(g.card(blueno).silenced, "its owner's turn, negated");
    act(&mut g, Action::EndTurn);
    assert!(!g.card(blueno).silenced, "ended with its owner's turn");
}

/// `data/card_text.jsonl:1355`, OP09-084 Catarina Devon: "[Activate: Main] [Once Per Turn] If your
/// Leader has the {Blackbeard Pirates} type, this Character gains [Double Attack], [Banish] or
/// [Blocker] until the end of your opponent's next turn." She asks which (sim 2013, 1820, 1838).
fn catarina_chooses(g: &mut Game, which: i8) -> Uid {
    let catarina = field_uid(g, P0, CATARINA);
    act(g, Action::Activate { card: catarina, choice: 0 });
    for i in 0..3 {
        assert!(offers(g, Action::Button { kind: ButtonKind::V3Choice, choice: i }), "choice {i}");
    }
    act(g, Action::Button { kind: ButtonKind::V3Choice, choice: which });
    assert_eq!(g.decision().phase, Phase::Main, "the effect ended");
    catarina
}

fn attack_leader_with(g: &mut Game, attacker: Uid) -> Vec<Event> {
    let target = leader_of(g, g.turn_player().other());
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(target));
    act(g, button(ButtonKind::NoBlocker));
    act(g, button(ButtonKind::ResolveAttack))
}

fn catarina_game(life: &[&str]) -> Game {
    lasting([TEACH, ROCKS])
        .field(P0, &[CATARINA])
        .life(P1, life)
        .field(P1, &[VERGO])
        .build()
}

/// [Double Attack]: the attack on a Leader deals 2 damage (CR 10-1-2, 7-1-4-1-1-3), so 2 Life
/// cards go to the hand.
fn op09_084_gains_double_attack() {
    let mut g = catarina_game(&[FILLER, FILLER, FILLER]);
    let catarina = catarina_chooses(&mut g, 0);
    let hand = ids(&g, P1, ZoneKind::Hand).len();
    attack_leader_with(&mut g, catarina);
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + 2);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
    assert_eq!(g.phase(), Phase::Main);
    assert!(g.outcome().is_none());
}

/// [Banish]: the Life card is trashed instead of going to the hand, and its [Trigger] isn't
/// activated, not even offered (CR 10-1-3).
fn op09_084_gains_banish() {
    let mut g = catarina_game(&["TRIG", FILLER]);
    let catarina = catarina_chooses(&mut g, 1);
    let (hand, trig) = (ids(&g, P1, ZoneKind::Hand).len(), ids(&g, P1, ZoneKind::Life)[0]);
    attack_leader_with(&mut g, catarina);
    assert_eq!(g.phase(), Phase::Main, "no [Trigger] is offered");
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand, "nothing went to the hand");
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [trig]);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
}

/// [Blocker] lasts until the end of the opponent's next turn (sim `bBlockerToOppTurnEnd`, set at
/// 12017 and cleared at 23525 at the end of a turn that isn't its owner's): she blocks for the
/// opponent's attack, and not in the turn after it.
fn op09_084_gains_blocker_until_the_end_of_the_opponents_next_turn() {
    let mut g = catarina_game(&[FILLER, FILLER]);
    let catarina = catarina_chooses(&mut g, 2);
    assert!(keywords::has_blocker(&g, catarina));
    act(&mut g, Action::EndTurn);
    let vergo = field_uid(&g, P1, VERGO);
    let target = leader_of(&g, P0);
    act(&mut g, Action::Attack(vergo));
    act(&mut g, Action::Pick(target));
    assert!(offers(&g, Action::Pick(catarina)), "she may block");
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    assert!(keywords::has_blocker(&g, catarina), "still, to the end of this turn");
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0);
    assert!(!keywords::has_blocker(&g, catarina), "the opponent's turn is over");
}

/// OP09-084 gains one of the three, as the player chooses.
#[test]
fn op09_084_gains_one_of_three() {
    op09_084_gains_double_attack();
    op09_084_gains_banish();
    op09_084_gains_blocker_until_the_end_of_the_opponents_next_turn();
}

/// What Catarina gains for the opponent's turn doesn't reach her next attack: [Double Attack] and
/// [Banish] end when the next turn begins (sim `RefreshCardOncePerTurns` 7257), so a turn on, her
/// attack deals 1 damage.
#[test]
fn op09_084_keywords_are_gone_by_her_next_attack() {
    let mut g = catarina_game(&[FILLER, FILLER, FILLER]);
    let catarina = catarina_chooses(&mut g, 0);
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    let hand = ids(&g, P1, ZoneKind::Hand).len();
    attack_leader_with(&mut g, catarina);
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + 1);
}

/// [Double Attack] with a [Trigger] in Life: each of the two damages offers its card's [Trigger].
/// The first card's [Trigger] is asked about and resolved, and then the second damage is dealt
/// (sim `BeginTriggerPhase(true)` 27540, `TriggerEnd_DoubleAttack` 26887).
#[test]
fn double_attack_asks_about_each_trigger_in_turn() {
    for (life, asked) in [
        (["TRIG", FILLER, FILLER], 0),
        ([FILLER, "TRIG", FILLER], 1),
    ] {
        let mut g = catarina_game(&life);
        let catarina = catarina_chooses(&mut g, 0);
        let hand = ids(&g, P1, ZoneKind::Hand).len();
        let top = ids(&g, P1, ZoneKind::Life)[asked];
        attack_leader_with(&mut g, catarina);
        assert_eq!(g.decision().phase, Phase::LifeTrigger, "{life:?}");
        assert_eq!(g.decision().actor, P1);
        assert_eq!(g.trigger_question(), Some(top));
        act(&mut g, button(ButtonKind::NoTrigger));
        assert_eq!(g.phase(), Phase::Main, "{life:?}: both damages were dealt");
        assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + 2);
        assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
    }

    // The [Trigger] activated: the card is trashed after it, and the second damage follows.
    let mut g = catarina_game(&["TRIG", FILLER, FILLER]);
    let catarina = catarina_chooses(&mut g, 0);
    let (hand, trig) = (ids(&g, P1, ZoneKind::Hand).len(), ids(&g, P1, ZoneKind::Life)[0]);
    attack_leader_with(&mut g, catarina);
    act(&mut g, button(ButtonKind::Trigger));
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(ids(&g, P1, ZoneKind::Trash), [trig]);
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + 1, "the second damage");
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);

    // Two [Trigger] cards: both are asked.
    let mut g = catarina_game(&["TRIG", "TRIG", FILLER]);
    let catarina = catarina_chooses(&mut g, 0);
    attack_leader_with(&mut g, catarina);
    act(&mut g, button(ButtonKind::NoTrigger));
    assert_eq!(g.decision().phase, Phase::LifeTrigger, "the second card is asked too");
    act(&mut g, button(ButtonKind::NoTrigger));
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
}

/// [Double Attack] with 1 Life: the first damage takes the last card and the second has nothing to
/// take, so the Leader isn't defeated (CR 7-1-4-1-1-3 repeats 7-1-4-1-1-2, which needs 1 or more
/// Life; the sim only draws again with Life left, 26209). A hit on 0 Life wins.
#[test]
fn double_attack_with_one_life_left_does_not_defeat_the_leader() {
    for life in [[FILLER], ["TRIG"]] {
        let mut g = catarina_game(&life);
        let catarina = catarina_chooses(&mut g, 0);
        attack_leader_with(&mut g, catarina);
        if g.decision().phase == Phase::LifeTrigger {
            act(&mut g, button(ButtonKind::NoTrigger));
        }
        assert_eq!(g.phase(), Phase::Main, "{life:?}");
        assert!(g.outcome().is_none(), "{life:?}: 0 Life is not a defeat by itself");
        assert!(ids(&g, P1, ZoneKind::Life).is_empty());
        let leader = leader_of(&g, P0);
        attack_leader_with(&mut g, leader);
        assert_eq!(g.outcome().and_then(|o| o.winner), Some(P0), "{life:?}: a hit on 0 Life wins");
    }
}

/// [Banish] and [Double Attack] together trash 2 Life cards with no [Trigger] (sim 26168); with
/// 1 Life left they trash that one and the Leader isn't defeated (the sim's `Count > 1`, then the
/// [Banish] branch alone).
#[test]
fn banish_with_double_attack_trashes_two_life_cards_and_one_when_one_is_left() {
    let both = |life: &[&str]| {
        let mut g = lasting([TEACH, ROCKS])
            .field(P0, &["BOTH_KEYWORDS"])
            .life(P1, life)
            .build();
        let card = field_uid(&g, P0, "BOTH_KEYWORDS");
        act(&mut g, Action::Activate { card, choice: 0 });
        let hand = ids(&g, P1, ZoneKind::Hand).len();
        attack_leader_with(&mut g, card);
        assert_eq!(g.phase(), Phase::Main, "{life:?}: no [Trigger] is offered");
        assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand, "{life:?}: nothing to the hand");
        g
    };
    let g = both(&["TRIG", "TRIG", FILLER]);
    assert_eq!(ids(&g, P1, ZoneKind::Trash).len(), 2);
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
    let g = both(&["TRIG", FILLER]);
    assert_eq!(ids(&g, P1, ZoneKind::Trash).len(), 2);
    assert!(ids(&g, P1, ZoneKind::Life).is_empty());
    let g = both(&["TRIG"]);
    assert_eq!(ids(&g, P1, ZoneKind::Trash).len(), 1);
    assert!(ids(&g, P1, ZoneKind::Life).is_empty());
    assert!(g.outcome().is_none(), "the second damage had nothing to take");
}

/// `data/card_text.jsonl:1364`, OP09-081 Marshall.D.Teach (Leader): "Your [On Play] effects are
/// negated. [Activate: Main] You may trash 1 card from your hand: Your opponent's [On Play] effects
/// are negated until the end of your opponent's next turn." Every way of playing a card asks first
/// (sim `CanUseOnPlayAbilities` 32773): Weevil's "[On Play] Draw 1 card" doesn't draw.
#[test]
fn op09_081_stops_on_play_effects() {
    let played = |leader: &str| {
        let mut g = lasting([leader, ROCKS]).hand(P0, &[WEEVIL]).build();
        let weevil = uid(&g, P0, ZoneKind::Hand, WEEVIL);
        act(&mut g, Action::Deploy(weevil));
        assert!(g.effect().is_none());
        ids(&g, P0, ZoneKind::Hand).len()
    };
    assert_eq!(played(TEACH), 0, "Zach's own, always");
    assert_eq!(played(ROCKS), 1, "and another leader's draw");

    // The opponent's, after Teach's [Activate: Main], until the end of the opponent's next turn.
    let drew = |g: &mut Game| {
        let weevil = uid(g, P1, ZoneKind::Hand, WEEVIL);
        let before = ids(g, P1, ZoneKind::Hand).len();
        act(g, Action::Deploy(weevil));
        ids(g, P1, ZoneKind::Hand).len() == before
    };
    let mut g = lasting([TEACH, ROCKS])
        .hand(P0, &[FILLER])
        .hand(P1, &[WEEVIL, WEEVIL])
        .build();
    let teach = leader_of(&g, P0);
    let pay = uid(&g, P0, ZoneKind::Hand, FILLER);
    act(&mut g, Action::Activate { card: teach, choice: 1 });
    act(&mut g, Action::Pick(pay));
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P1);
    assert!(!drew(&mut g), "P1's [On Play] was negated: Weevil drew nothing");
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P1);
    assert!(drew(&mut g), "the turn after: negated until the end of P1's next turn only");
}

/// The same effect used by the second player: the mark goes on the first player's Leader, whose
/// [On Play] effects then do nothing in their turn.
#[test]
fn op09_081_works_the_same_for_the_second_player() {
    let mut g = lasting([ROCKS, TEACH])
        .turn(4, P1)
        .hand(P1, &[FILLER])
        .hand(P0, &[WEEVIL])
        .build();
    let teach = leader_of(&g, P1);
    let pay = uid(&g, P1, ZoneKind::Hand, FILLER);
    act(&mut g, Action::Activate { card: teach, choice: 1 });
    act(&mut g, Action::Pick(pay));
    act(&mut g, Action::EndTurn);
    assert_eq!(g.turn_player(), P0);
    let weevil = uid(&g, P0, ZoneKind::Hand, WEEVIL);
    let before = ids(&g, P0, ZoneKind::Hand).len();
    act(&mut g, Action::Deploy(weevil));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), before - 1, "negated: no draw");
}

/// `data/card_text.jsonl:1362`, OP09-086 Jesus Burgess: "This Character cannot be K.O.'d by your
/// opponent's effects. If your Leader has the {Blackbeard Pirates} type, this Character gains +1000
/// power for every 4 cards in your trash." The power is the printed 5000 and 1000 for each 4 cards
/// in the owner's trash (sim 12493), under a Blackbeard leader only.
#[test]
fn op09_086_grows_1000_per_4_cards_in_the_trash() {
    let power = |leader: &str, mine: usize, theirs: usize| {
        let g = lasting([leader, ROCKS])
            .field(P0, &[BURGESS])
            .trash(P0, &vec![FILLER; mine])
            .trash(P1, &vec![FILLER; theirs])
            .build();
        g.power(field_uid(&g, P0, BURGESS))
    };
    assert_eq!(power(TEACH, 0, 0), 5000);
    assert_eq!(power(TEACH, 3, 0), 5000, "3 is short of 4");
    assert_eq!(power(TEACH, 4, 0), 6000);
    assert_eq!(power(TEACH, 7, 0), 6000);
    assert_eq!(power(TEACH, 8, 0), 7000);
    assert_eq!(power(TEACH, 13, 0), 8000);
    assert_eq!(power(TEACH, 3, 20), 5000, "only the owner's trash counts");
    assert_eq!(power(BUGGY, 12, 0), 5000, "and only under a {{Blackbeard Pirates}} leader");
}

/// OP09-086's first sentence: an effect can't K.O. it (sim `CardIsImmuneToNoncombat` 13328, read by
/// every K.O. step), and a battle can, as it isn't an effect. Trashing it with an effect isn't
/// K.O.ing it. The K.O. step itself is Task 6's: it asks `Game::immune_to_noncombat_ko`.
#[test]
fn op09_086_cannot_be_ko_d_by_an_effect_but_a_battle_ko_s_it() {
    let g = lasting([TEACH, ROCKS]).field(P0, &[BURGESS, KUZAN, FILLER]).build();
    // "cannot be K.O.'d by your opponent's effects": an effect of P1's, not one of its own owner's (the
    // card follows its words, `engine/cards/by-text.jsonl`, D074).
    assert!(g.immune_to_noncombat_ko(field_uid(&g, P0, BURGESS), P1));
    assert!(!g.immune_to_noncombat_ko(field_uid(&g, P0, BURGESS), P0), "its owner's own effect may K.O. it");
    assert!(!g.immune_to_noncombat_ko(field_uid(&g, P0, FILLER), P1));
    assert!(!g.immune_to_noncombat_ko(field_uid(&g, P0, KUZAN), P1), "Kuzan is about removal");

    let mut g = lasting([TEACH, ROCKS])
        .turn(4, P1)
        .rested_field(P0, &[BURGESS])
        .field(P1, &[VERGO])
        .build();
    let (burgess, vergo) = (field_uid(&g, P0, BURGESS), field_uid(&g, P1, VERGO));
    act(&mut g, Action::Attack(vergo));
    act(&mut g, Action::Pick(burgess));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&burgess), "7000 against 5000: K.O.'d");

    let mut g = lasting([BUGGY, ROCKS])
        .hand(P0, &["TRASHER"])
        .field(P1, &[BURGESS])
        .build();
    let (burgess, trasher) = (field_uid(&g, P1, BURGESS), uid(&g, P0, ZoneKind::Hand, "TRASHER"));
    act(&mut g, Action::Deploy(trasher));
    act(&mut g, Action::Pick(burgess));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&burgess), "trashing isn't K.O.ing");
}

/// `data/card_text.jsonl:1367`, OP10-082 Kuzan: "This Character cannot be removed from the field by
/// your opponent's effects." Not offered to an opponent's effect that trashes, returns to the hand
/// or places at the bottom of the deck (sim `CheckCardIsViableTargetV3` 4425), and not taken by
/// one that takes every match.
#[test]
fn op10_082_stays_against_every_removal_by_the_opponent() {
    for remover in ["TRASHER", "BOUNCER", "BOTTOMER"] {
        let mut g = lasting([BUGGY, ROCKS])
            .hand(P0, &[remover])
            .field(P1, &[KUZAN, FILLER])
            .build();
        let (kuzan, filler) = (field_uid(&g, P1, KUZAN), field_uid(&g, P1, FILLER));
        deploy(&mut g, P0, remover);
        assert!(!offers(&g, Action::Pick(kuzan)), "{remover}: Kuzan isn't offered");
        assert!(offers(&g, Action::Pick(filler)), "{remover}: the other Character is");
        act(&mut g, Action::Pick(filler));
        assert!(ids(&g, P1, ZoneKind::Characters).contains(&kuzan));
        assert!(!ids(&g, P1, ZoneKind::Characters).contains(&filler), "{remover}");
    }

    // With Kuzan alone nothing can be chosen, and nothing happens.
    let mut g = lasting([BUGGY, ROCKS]).hand(P0, &["TRASHER"]).field(P1, &[KUZAN]).build();
    deploy(&mut g, P0, "TRASHER");
    let kuzan = field_uid(&g, P1, KUZAN);
    assert!(!offers(&g, Action::Pick(kuzan)));
    act(&mut g, Action::Button { kind: ButtonKind::SelectTrashTargets, choice: 0 });
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&kuzan));

    // An effect that takes every match leaves it.
    let mut g = lasting([BUGGY, ROCKS])
        .hand(P0, &["TRASH_ALL"])
        .field(P1, &[KUZAN, FILLER, FILLER])
        .build();
    let kuzan = field_uid(&g, P1, KUZAN);
    deploy(&mut g, P0, "TRASH_ALL");
    assert_eq!(ids(&g, P1, ZoneKind::Characters), [kuzan]);

    // The real card: Buggy (OP09-051) places "up to 1 of your opponent's Characters" at the bottom.
    let mut g = lasting([BUGGY, ROCKS])
        .hand(P0, &[BUGGY_CHARACTER])
        .field(P1, &[KUZAN])
        .build();
    let kuzan = field_uid(&g, P1, KUZAN);
    deploy(&mut g, P0, BUGGY_CHARACTER);
    assert!(!offers(&g, Action::Pick(kuzan)));
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&kuzan));
}

/// Kuzan's owner can remove it: with their own effect (trashing it as a cost, as OP10-082's own
/// [Activate: Main] does, and any other effect of theirs), and when the opponent hands them a step
/// that removes one of their Characters (`ForceOpponent`, sim `bOpponentReaction` 4425, 2099).
#[test]
fn op10_082_its_owner_can_still_remove_it() {
    let mut g = lasting([TEACH, ROCKS]).field(P0, &[KUZAN]).build();
    let kuzan = field_uid(&g, P0, KUZAN);
    act(&mut g, Action::Activate { card: kuzan, choice: 1 });
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&kuzan), "its own [Activate: Main] trashes it");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "and draws 1");

    let mut g = lasting([BUGGY, ROCKS]).hand(P0, &["TRASH_OWN"]).field(P0, &[KUZAN]).build();
    let kuzan = field_uid(&g, P0, KUZAN);
    deploy(&mut g, P0, "TRASH_OWN");
    assert!(offers(&g, Action::Pick(kuzan)), "an effect of its owner's may choose it");
    act(&mut g, Action::Pick(kuzan));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&kuzan));

    let mut g = lasting([BUGGY, ROCKS]).hand(P0, &["FORCER"]).field(P1, &[KUZAN]).build();
    let kuzan = field_uid(&g, P1, KUZAN);
    deploy(&mut g, P0, "FORCER");
    assert_eq!(g.decision().actor, P1, "the opponent's player chooses their own Character");
    assert!(offers(&g, Action::Pick(kuzan)), "Kuzan may be chosen by them");
    act(&mut g, Action::Pick(kuzan));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&kuzan));
}

/// What Catarina has is in a copy of the game a seat looks ahead with, which keeps each place's
/// state (`seat_copy`, `relabel`).
#[test]
fn a_seat_copy_keeps_the_changes_that_last() {
    let mut g = lasting([TEACH, ROCKS])
        .field(P0, &[CATARINA, STRONGER])
        .hand(P0, &[HINA])
        .field(P1, &[VERGO])
        .build();
    let (catarina, stronger) = (field_uid(&g, P0, CATARINA), field_uid(&g, P0, STRONGER));
    let (vergo, pay) = (field_uid(&g, P1, VERGO), uid(&g, P0, ZoneKind::Hand, HINA));
    catarina_chooses(&mut g, 2);
    act(&mut g, Action::Activate { card: stronger, choice: 0 });
    act(&mut g, Action::Pick(pay));
    act(&mut g, Action::Pick(vergo));
    let copy = g.seat_copy(P1, 7);
    assert!(keywords::has_blocker(&copy, catarina));
    assert_eq!(copy.cost(vergo), 3);
}

/// The eleven settings of Task 5 are typed: no card of the real data is left unsupported for
/// them, and seven of the eight Blackbeard cards here need nothing else. The eighth, OP10-082
/// Kuzan, still lacks `CleanUpTopDeck`, which is Task 6's.
#[test]
fn the_lasting_settings_are_typed_on_every_real_card() {
    const TYPED: [&str; 11] = [
        "effect.SetBasePower",
        "effect.ChangeCost",
        "effect.SilenceToOwnersEnd",
        "effect.GainBanish",
        "effect.GainDoubleAttack",
        "effect.GainBlockerToOppEnd",
        "effect.NoOnPlays",
        "effect.OppNoOnPlayToTurnEnd",
        "effect.Passive1KPerXTrash",
        "effect.ImmuneToNoncombat",
        "effect.ImmuneToRemoval",
    ];
    let db = real_db();
    let mut left = Vec::new();
    for i in 0..db.len() {
        let def = db.def(optcg_cards::CardIdx(i as u16));
        left.extend(TYPED.iter().filter(|s| def.unsupported.contains(**s)).map(|s| (def.id.clone(), *s)));
    }
    assert!(left.is_empty(), "{left:?}");

    for id in [YAMATO, STRONGER, TEACH_CHARACTER, CATARINA, BURGESS, TEACH, ZORO] {
        let def = db.def(db.idx(id).expect("a Blackbeard card"));
        assert!(def.unsupported.is_empty(), "{id} {}: {:?}", def.name, def.unsupported);
    }
}

// Task 6: what a step does. K.O.s, the trashed rest of a look, a play from the trash that comes in
// rested, and the cards trashed from a hand by a Leader's effect.

const SHIRYU: &str = "PRB02-015";
const BLACK_HOLE: &str = "OP09-098";
const MY_ERA: &str = "OP09-096";
const KUZAN_ST27: &str = "ST27-003";
const RIPLEY_CARD: &str = RIPLEY;
const LAFFITTE: &str = "OP09-095";
const KYO: &str = "OP17-045";
const VAN_AUGUR: &str = "OP18-080";
/// The whole 1.45b data line of OP18-080, copied from the sim's card dump.
const VAN_AUGUR_LINE: &str = include_str!("op18_080.jsonl");

/// A card that holds an effect open, so a test can look at the table between two of its steps.
fn hold_step() -> serde_json::Value {
    step(
        json!({ "NoCancel": true }),
        json!([]),
        json!({ "Choices": [{ "ButtonText": "a", "JumpToStep": 9 }, { "ButtonText": "b", "JumpToStep": 9 }] }),
    )
}

fn own_target(effect: serde_json::Value) -> serde_json::Value {
    step(
        json!({ "NoCancel": true }),
        json!([{ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true }]),
        effect,
    )
}

fn hand_target(effect: serde_json::Value, cost_or_less: u8) -> serde_json::Value {
    step(
        json!({ "NoCancel": true }),
        json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true, "OnlyTypes": [1], "CostOrLess": cost_or_less }]),
        effect,
    )
}

/// Real cards, the invented ones each Task 6 test needs, a Leader named like OP09-081's that hands
/// a step to the other player, and the whole OP18-080 line.
fn step6_db() -> std::sync::Arc<CardDb> {
    let mut lines = dump_lines(
        &[
            TEACH, ROCKS, BUGGY, ELBAPH, FILLER, VERGO, HINA, KAIDO, STRONGER, CATARINA, BURGESS, KUZAN,
            BUGGY_CHARACTER, BLUENO, WEEVIL, TEACH_CHARACTER, SHIRYU, BLACK_HOLE, MY_ERA, KUZAN_ST27,
            RIPLEY, ZORO, KYO, LAFFITTE,
        ],
        |_, _| {},
    );
    let invented: Vec<(&str, serde_json::Value)> = vec![
        ("KO_ONE", on_play(json!([enemy_target(json!({ "KOCard": true }), 0)]))),
        ("KO_OWN", on_play(json!([own_target(json!({ "KOCard": true }))]))),
        (
            "KO_ALL",
            on_play(json!([step(
                json!({}),
                json!([{ "AutoAllMatchingTargets": true, "DeployedCharacter": true, "EnemyOnly": true }]),
                json!({ "KOCard": true })
            )])),
        ),
        (
            "KO_FORCED",
            on_play(json!([
                step(json!({}), json!([]), json!({ "ForceOpponent": true })),
                own_target(json!({ "KOCard": true }))
            ])),
        ),
        ("KO_THEN_HOLD", on_play(json!([enemy_target(json!({ "KOCard": true }), 0), hold_step()]))),
        (
            "BUFF_THEN_KO_5",
            on_play(json!([
                enemy_target(json!({ "BuffPower": 1000 }), 0),
                step(json!({}), json!([{ "AutoCopyPreviousTargets": true }]), json!({ "KOIfCostXOrLess": 5 }))
            ])),
        ),
        (
            "BUFF_TWICE",
            on_play(json!([
                enemy_target(json!({ "BuffPower": 1000 }), 0),
                step(json!({}), json!([{ "AutoCopyPreviousTargets": true }]), json!({ "BuffPower": 2000 }))
            ])),
        ),
        (
            "COPY_NOTHING",
            on_play(json!([
                step(json!({}), json!([]), json!({})),
                step(json!({}), json!([{ "AutoCopyPreviousTargets": true }]), json!({ "KOIfCostXOrLess": 9 })),
                step(json!({}), json!([]), json!({ "DrawCards": 1 }))
            ])),
        ),
        (
            "LOOK_AND_CLEAN",
            on_play(json!([
                step(json!({}), json!([]), json!({ "StartTopDeck": 3, "CleanUpTopDeck": true })),
                hold_step()
            ])),
        ),
        (
            "LOOK_AND_KEEP",
            on_play(json!([step(json!({}), json!([]), json!({ "StartTopDeck": 3 })), hold_step()])),
        ),
        (
            "LOOK_THEN_CLEAN",
            on_play(json!([
                step(json!({}), json!([]), json!({ "StartTopDeck": 3 })),
                step(json!({}), json!([]), json!({ "CleanUpTopDeck": true })),
                hold_step()
            ])),
        ),
        (
            "LOOK_AND_TRASH",
            on_play(json!([step(json!({}), json!([]), json!({ "StartTopDeck": 3, "TrashTopDeck": true }))])),
        ),
        ("PLAY_RESTED", on_play(json!([hand_target(json!({ "DeployCharacter": true, "DeploysRested": true }), 5)]))),
        ("PLAY_ACTIVE", on_play(json!([hand_target(json!({ "DeployCharacter": true }), 5)]))),
        (
            "IF_ACTIVE_DRAW",
            json!({ "proc": { "OnPlay": true, "Active": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] }),
        ),
        (
            "TRASH_HAND",
            main_action(json!([step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }]),
                json!({ "TrashCard": true })
            )])),
        ),
        (
            "KO_TWO",
            main_action(json!([
                enemy_target(json!({ "KOCard": true }), 0),
                enemy_target(json!({ "KOCard": true }), 0),
                step(json!({}), json!([]), json!({ "DrawCards": 1 }))
            ])),
        ),
        (
            "TRIG_PLAY",
            json!({ "proc": { "Trigger": true }, "steps": [hand_target(json!({ "DeployCharacter": true }), 5)] }),
        ),
        ("TRIG_NONE", json!({ "proc": { "Trigger": true }, "steps": [] })),
        ("TRASH_ONE", main_action(json!([enemy_target(json!({ "TrashCard": true }), 0)]))),
        ("NEGATE_ONE", on_play(json!([enemy_target(json!({ "Silence": true }), 0)]))),
        ("COST_MINUS_2", main_action(json!([enemy_target(json!({ "ChangeCost": -2 }), 0)]))),
        ("COST_PLUS_4", main_action(json!([enemy_target(json!({ "ChangeCost": 4 }), 0)]))),
        ("DRAW_ON_KO", json!({ "proc": { "OnKO": true }, "steps": [step(json!({}), json!([]), json!({ "DrawCards": 1 }))] })),
    ];
    for (id, action) in &invented {
        let def = json!({ "cardType": 1, "characterName": id, "cardCost": 1, "cardPower": 6000,
            "actionV3s": [action] });
        lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
    }
    // A Leader named like OP09-081 whose [Activate: Main] hands the rest of the effect to the
    // other player, who trashes a card from their own hand.
    let forcing = json!({ "cardType": 0, "characterName": "Marshall D. Teach", "cardLife": 5,
        "cardPower": 5000, "cardCategories": [5, 28], "cardColors": [4], "actionV3s": [
        { "proc": { "ActivateMain": true }, "steps": [
            step(json!({}), json!([]), json!({ "ForceOpponent": true })),
            step(
                json!({ "NoCancel": true }),
                json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }]),
                json!({ "TrashCard": true })
            )
        ] }] });
    lines.push_str(&format!("FORCING_TEACH\t{}\n", json!({ "cardDefinition": forcing })));
    // A Leader of another name that trashes a card from its own hand.
    let other = json!({ "cardType": 0, "characterName": "Somebody Else", "cardLife": 5,
        "cardPower": 5000, "cardCategories": [28], "cardColors": [4], "actionV3s": [
        { "proc": { "ActivateMain": true }, "steps": [step(
            json!({ "NoCancel": true }),
            json!([{ "TargetCount": 1, "HandCard": true, "FriendlyOnly": true }]),
            json!({ "TrashCard": true })
        )] }] });
    lines.push_str(&format!("OTHER_LEADER\t{}\n", json!({ "cardDefinition": other })));
    let two_on_play = json!({ "cardType": 1, "characterName": "TWO_ON_PLAY", "cardCost": 1, "cardPower": 6000,
        "actionV3s": [on_play(json!([step(json!({}), json!([]), json!({ "DrawCards": 1 }))])),
                      on_play(json!([step(json!({}), json!([]), json!({ "DrawCards": 1 }))]))] });
    lines.push_str(&format!("TWO_ON_PLAY\t{}\n", json!({ "cardDefinition": two_on_play })));
    lines.push_str(VAN_AUGUR_LINE);
    test_db(&lines)
}

fn step6(leaders: [&str; 2]) -> Scenario {
    base_in(step6_db(), leaders)
}

/// Presses the one button that isn't Cancel: "Done choosing".
fn done(g: &mut Game) -> Vec<Event> {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|o| matches!(o, Action::Button { kind, .. } if *kind != ButtonKind::Cancel))
        .expect("a Done button");
    act(g, a)
}

fn picks(g: &Game) -> Vec<Uid> {
    g.decision()
        .options
        .iter()
        .filter_map(|o| match o {
            Action::Pick(u) if *u < optcg_core::effects::ORDER_BASE => Some(*u),
            _ => None,
        })
        .collect()
}

fn ko_events(ev: &[Event]) -> Vec<Uid> {
    ev.iter()
        .filter_map(|e| match e {
            Event::KOd { uid } => Some(*uid),
            _ => None,
        })
        .collect()
}

/// P1 attacks P0's rested Character with their first Character (7000 power), P0 takes no action
/// and the battle resolves: whatever [On K.O.] effect the K.O.'d card has is then waiting.
fn battle_ko(g: &mut Game, attacker: Uid, victim: Uid) -> Vec<Event> {
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(victim));
    act(g, button(ButtonKind::NoBlocker));
    act(g, button(ButtonKind::ResolveAttack))
}

/// `data/card_text.jsonl`, PRB02-015 Shiryu: "If your Leader has the {Blackbeard Pirates} type, this
/// Character gains [Blocker] and +4 cost. [On K.O.] If your Leader has the {Blackbeard Pirates}
/// type, K.O. up to 1 of your opponent's Characters with a base cost of 4 or less." Base cost is
/// the printed cost: Ripley prints 4 and costs 16 now, and is still a choice; Vergo prints 5. An
/// effect can't K.O. Burgess (sim `CheckCardIsViableTargetV3` 4421), though his cost is 4.
#[test]
fn prb02_015_kos_a_base_cost_4_character_when_kod() {
    let start = |leader: &str| {
        let g = step6([leader, ROCKS])
            .turn(4, P1)
            .rested_field(P0, &[SHIRYU])
            .field(P1, &[VERGO, RIPLEY_CARD, FILLER, HINA, BURGESS])
            .build();
        let (vergo, shiryu) = (field_uid(&g, P1, VERGO), field_uid(&g, P0, SHIRYU));
        (g, vergo, shiryu)
    };
    let (mut g, vergo, shiryu) = start(TEACH);
    let (ripley, mohji, burgess) = (
        field_uid(&g, P1, RIPLEY_CARD),
        field_uid(&g, P1, FILLER),
        field_uid(&g, P1, BURGESS),
    );
    assert_eq!(g.cost(ripley), 16, "Ripley's own passive");
    let ev = battle_ko(&mut g, vergo, shiryu);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&shiryu), "7000 against 5000");
    assert_eq!(g.decision().actor, P0, "its [On K.O.] asks its owner");
    let mut offered = picks(&g);
    offered.sort_unstable();
    let mut want = vec![ripley, mohji];
    want.sort_unstable();
    assert_eq!(offered, want, "base cost 4 or less: not Vergo (5), Hina (7) or Burgess");
    assert!(ko_events(&ev) == [shiryu]);
    let ev = act(&mut g, Action::Pick(ripley));
    assert_eq!(ko_events(&ev), [ripley], "a K.O. by an effect is a K.O.");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&ripley));
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&mohji) && ids(&g, P1, ZoneKind::Characters).contains(&burgess));
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(g.decision().actor, P1, "the battle is over");

    // Not under a leader without the type: the effect doesn't activate.
    let (mut g, vergo, shiryu) = start(BUGGY);
    battle_ko(&mut g, vergo, shiryu);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&shiryu));
    assert_eq!(g.decision().actor, P1, "no effect waits");
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 5);
}

/// Sim 1.46b `CardDestroyedInBattle` 27325 and `ResolveAttack_Internal` 28868: a Character K.O.'d in
/// battle sets the state to `PlayerTurn_Action`, resets the battle's power and counters at once, and
/// leaves `go_Attacker` and `go_Defender` named until the [On K.O.] effects it queued are done
/// (`ResolveAction` 14987, `ResetActionPhase` 9552). Rules: CR 7-1-4-1-2 K.O.s the Character, 8-6-2
/// lets its effect activate after the damage processing.
#[test]
fn a_battle_ko_keeps_the_battle_named_while_its_on_ko_resolves() {
    let mut g = step6([TEACH, ROCKS])
        .turn(4, P1)
        .rested_field(P0, &[SHIRYU])
        .field(P1, &[VERGO, FILLER])
        .build();
    let (vergo, shiryu) = (field_uid(&g, P1, VERGO), field_uid(&g, P0, SHIRYU));
    battle_ko(&mut g, vergo, shiryu);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&shiryu));
    assert_eq!(g.phase(), Phase::Main, "the sim's PlayerTurn_Action");
    assert_eq!((g.attacker(), g.defender()), (Some(vergo), Some(shiryu)));
    assert!(g.battle_over(), "the battle's power and counters are gone");
    let target = picks(&g)[0];
    act(&mut g, Action::Pick(target));
    assert_eq!((g.attacker(), g.defender()), (None, None), "once the effect ended");
    assert!(!g.battle_over());
    assert_eq!(g.decision().actor, P1);

    let mut g = step6([BUGGY, ROCKS])
        .turn(4, P1)
        .rested_field(P0, &[SHIRYU])
        .field(P1, &[VERGO])
        .build();
    let (vergo, shiryu) = (field_uid(&g, P1, VERGO), field_uid(&g, P0, SHIRYU));
    battle_ko(&mut g, vergo, shiryu);
    assert_eq!((g.attacker(), g.defender()), (None, None), "no effect waited: the battle is gone");
}

/// An effect's K.O. happens when its step is done (CR 10-2-1-2, 2-8-3), before the effect's next
/// question; its [On K.O.] waits for the whole effect (CR 8-6-3). The [On K.O.] is queued while the
/// card is still there, so a card negated by then activates nothing (sim `QueueUpOnKOActions`
/// 26312), and one that isn't draws for its owner.
#[test]
fn a_ko_by_an_effect_happens_at_its_step_and_its_on_ko_waits_for_the_effect() {
    let mut g = step6([BUGGY, ROCKS])
        .hand(P0, &["KO_THEN_HOLD"])
        .field(P1, &["DRAW_ON_KO"])
        .build();
    let victim = field_uid(&g, P1, "DRAW_ON_KO");
    deploy(&mut g, P0, "KO_THEN_HOLD");
    let ev = act(&mut g, Action::Pick(victim));
    assert_eq!(ko_events(&ev), [victim], "K.O.'d at its step, while the effect still asks a question");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&victim));
    assert!(ids(&g, P1, ZoneKind::Hand).is_empty(), "its [On K.O.] waits for the effect");
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 0 });
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 1, "its [On K.O.] drew a card");

    let mut g = step6([BUGGY, ROCKS])
        .hand(P0, &["NEGATE_ONE", "KO_ONE"])
        .field(P1, &["DRAW_ON_KO"])
        .build();
    let victim = field_uid(&g, P1, "DRAW_ON_KO");
    deploy(&mut g, P0, "NEGATE_ONE");
    act(&mut g, Action::Pick(victim));
    assert!(g.card(victim).silenced);
    deploy(&mut g, P0, "KO_ONE");
    act(&mut g, Action::Pick(victim));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&victim));
    assert!(ids(&g, P1, ZoneKind::Hand).is_empty(), "negated: no [On K.O.]");
}

/// The K.O. of an effect that still runs is in a game a seat looks ahead with: in each seat's copy
/// the Character is in the trash, the copy's record names it as that effect's K.O., and finishing
/// the effect resolves its [On K.O.].
#[test]
fn a_seat_copy_keeps_the_kos_of_a_running_effect() {
    let mut g = step6([BUGGY, ROCKS])
        .hand(P0, &["KO_THEN_HOLD"])
        .field(P1, &["DRAW_ON_KO", FILLER])
        .build();
    let victim = field_uid(&g, P1, "DRAW_ON_KO");
    deploy(&mut g, P0, "KO_THEN_HOLD");
    act(&mut g, Action::Pick(victim));
    for (seat, seed) in [(P0, 3), (P1, 4), (P1, 9)] {
        let mut copy = g.seat_copy(seat, seed);
        assert!(ids(&copy, P1, ZoneKind::Trash).contains(&victim), "{seat:?}'s copy");
        assert_eq!(copy.effect_kos().map(|k| k.cards), Some(vec![(victim, 0)]), "{seat:?}'s copy");
        copy.apply(&Action::Button { kind: ButtonKind::V3Choice, choice: 0 }).expect("the choice");
        assert_eq!(ids(&copy, P1, ZoneKind::Hand).len(), 1, "{seat:?}'s copy: the [On K.O.] drew");
    }
}

/// OP09-086 Jesus Burgess "cannot be K.O.'d by your opponent's effects", and the sim reads that
/// whoever's effect it is (`CardIsImmuneToNoncombat` 13328): no K.O. step offers it, to either
/// side, and a K.O. of every match leaves it. A battle K.O.s it. OP10-082 Kuzan is about removal
/// from the field by the opponent's effects, and a K.O. is one (sim 4421, 13265).
#[test]
fn a_ko_step_does_not_offer_what_it_cannot_ko() {
    let mut g = step6([BUGGY, ROCKS])
        .hand(P0, &["KO_ONE"])
        .field(P1, &[BURGESS, KUZAN, FILLER])
        .build();
    let (burgess, kuzan, filler) = (
        field_uid(&g, P1, BURGESS),
        field_uid(&g, P1, KUZAN),
        field_uid(&g, P1, FILLER),
    );
    deploy(&mut g, P0, "KO_ONE");
    assert_eq!(picks(&g), [filler], "neither Burgess nor Kuzan");
    done(&mut g);
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&burgess));
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&kuzan));

    // "by your opponent's effects": Burgess's own owner may choose it, and Kuzan's owner too (D074).
    let mut g = step6([BUGGY, ROCKS])
        .hand(P0, &["KO_OWN"])
        .field(P0, &[BURGESS, KUZAN])
        .build();
    let (burgess, kuzan) = (field_uid(&g, P0, BURGESS), field_uid(&g, P0, KUZAN));
    let ko_own = deploy(&mut g, P0, "KO_OWN");
    let mut offered = picks(&g);
    offered.sort_unstable();
    let mut want = vec![kuzan, burgess, ko_own];
    want.sort_unstable();
    assert_eq!(offered, want, "its owner's own K.O. effect may take Kuzan and Burgess");
    act(&mut g, Action::Pick(kuzan));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&kuzan));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&burgess));

    // A K.O. of every match takes the rest and leaves both.
    let mut g = step6([BUGGY, ROCKS])
        .hand(P0, &["KO_ALL"])
        .field(P1, &[BURGESS, KUZAN, FILLER, FILLER])
        .build();
    let (burgess, kuzan) = (field_uid(&g, P1, BURGESS), field_uid(&g, P1, KUZAN));
    let ev = deploy_events(&mut g, "KO_ALL");
    assert_eq!(ko_events(&ev).len(), 2, "both Mohjis");
    assert_eq!(ids(&g, P1, ZoneKind::Characters), [burgess, kuzan]);

    // A Character the opponent's effect handed a step to can't choose its own Kuzan: the sim's
    // check at the choice (4421) has no exception for the other player's own cards.
    let mut g = step6([BUGGY, ROCKS]).hand(P0, &["KO_FORCED"]).field(P1, &[KUZAN, FILLER]).build();
    let (kuzan, filler) = (field_uid(&g, P1, KUZAN), field_uid(&g, P1, FILLER));
    deploy(&mut g, P0, "KO_FORCED");
    assert_eq!(g.decision().actor, P1);
    assert_eq!(picks(&g), [filler]);
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&kuzan));
}

fn deploy_events(g: &mut Game, id: &str) -> Vec<Event> {
    let card = uid(g, P0, ZoneKind::Hand, id);
    act(g, Action::Deploy(card))
}

/// `data/card_text.jsonl:2315` and OP17-045 Kyo, "instead" effects (CR 8-1-3-4) for a removal by
/// the opponent's effect: a K.O. by an effect is one, a K.O. in battle is not, and the owner's own
/// effects aren't (`OnlyOppActions`). Zoro asks 3 cards from the trash and isn't offered with 2; the
/// Character stays while the owner decides, and is K.O.'d, with its [On K.O.], if they decline.
#[test]
fn an_instead_effect_replaces_a_ko_by_the_opponents_effect() {
    let setup = |trash: usize| {
        let mut g = step6([BUGGY, ROCKS])
            .hand(P0, &["KO_ONE"])
            .field(P1, &[ZORO, "DRAW_ON_KO"])
            .trash(P1, &vec![KAIDO; trash])
            .build();
        let victim = field_uid(&g, P1, "DRAW_ON_KO");
        deploy(&mut g, P0, "KO_ONE");
        act(&mut g, Action::Pick(victim));
        (g, victim)
    };
    let (g, victim) = setup(2);
    assert_eq!(g.decision().actor, P0, "2 cards: not offered, so the K.O. happens");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&victim));
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 1, "and its [On K.O.] drew");

    let (mut g, victim) = setup(3);
    assert_eq!(g.decision().actor, P1, "3 cards: its owner decides");
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&victim), "still there meanwhile");
    assert!(ids(&g, P1, ZoneKind::Hand).is_empty());
    act(&mut g, Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 });
    for _ in 0..3 {
        if g.decision().actor != P1 {
            break;
        }
        let pick = picks(&g).first().copied();
        match pick {
            Some(u) => act(&mut g, Action::Pick(u)),
            None => done(&mut g),
        };
    }
    assert_eq!(g.decision().actor, P0);
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&victim), "kept by the replacement");
    assert!(ids(&g, P1, ZoneKind::Trash).is_empty(), "the 3 cards went under the deck");
    assert!(ids(&g, P1, ZoneKind::Hand).is_empty(), "it was not K.O.'d: no [On K.O.]");

    let (mut g, victim) = setup(3);
    act(&mut g, Action::Button { kind: ButtonKind::Cancel, choice: -1 });
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&victim), "declined: K.O.'d after all");
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 1);

    // Their own effect isn't "your opponent's effect".
    let mut g = step6([BUGGY, ROCKS])
        .hand(P0, &["KO_OWN"])
        .field(P0, &[ZORO, FILLER])
        .trash(P0, &[KAIDO, KAIDO, KAIDO])
        .build();
    let own = field_uid(&g, P0, FILLER);
    deploy(&mut g, P0, "KO_OWN");
    act(&mut g, Action::Pick(own));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&own), "no question: the owner's own effect");

    // A battle K.O. isn't an effect's, so Zoro's effect isn't offered for it.
    let mut g = step6([BUGGY, ROCKS])
        .turn(4, P1)
        .rested_field(P0, &[FILLER])
        .field(P0, &[ZORO])
        .trash(P0, &[KAIDO, KAIDO, KAIDO])
        .field(P1, &[VERGO])
        .build();
    let (vergo, filler) = (field_uid(&g, P1, VERGO), field_uid(&g, P0, FILLER));
    battle_ko(&mut g, vergo, filler);
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&filler));
    assert_eq!(g.decision().actor, P1, "no question");

    // Kyo (OP17-045): "trash 2 cards from your hand instead", with 2 cards in hand.
    let kyo = |hand: usize| {
        let mut g = step6([BUGGY, ROCKS])
            .hand(P0, &["KO_ONE"])
            .hand(P1, &vec![FILLER; hand])
            .field(P1, &[KYO, FILLER])
            .build();
        let victim = ids(&g, P1, ZoneKind::Characters)[1];
        deploy(&mut g, P0, "KO_ONE");
        act(&mut g, Action::Pick(victim));
        (g, victim)
    };
    let (g, victim) = kyo(1);
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&victim), "1 card in hand: not offered");
    let (g, victim) = kyo(2);
    assert_eq!(g.decision().actor, P1, "2 cards: offered");
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&victim));
}

/// The sim takes a removal off the save queue when the replacement ends (`FinalizeV3Action` 17001,
/// `DoV3AllyCharacterPreKOEffects` 19306), not at its first step. Zoro's third step still lists the
/// Character waiting to be saved (the table's `effect.targets`).
#[test]
fn a_replacement_lists_the_removal_it_has_not_saved_yet() {
    let (g, victim) = zoro_asked_for_cards(&["KO_ONE"], 1);
    let e = g.effect().expect("Zoro's effect is asking");
    assert_eq!(e.step, 2);
    assert!(e.targets.contains(&victim), "still waiting to be saved: {:?}", e.targets);
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&victim));
}

/// P0 removes `victims` of P1's field with `removal` ("KO_ONE" or "KO_ALL" from the hand, "TRASH_ONE"
/// on the field); P1's Zoro offers its "instead", and the player says "Use" and picks `picks` cards.
fn zoro_asked_for_cards(removal: &[&str], n_picks: usize) -> (Game, Uid) {
    let mut g = step6([BUGGY, ROCKS])
        .hand(P0, &removal.iter().copied().filter(|r| r.starts_with("KO")).collect::<Vec<_>>())
        .field(P0, &removal.iter().copied().filter(|r| r.starts_with("TRASH")).collect::<Vec<_>>())
        .field(P1, &[ZORO, "DRAW_ON_KO", FILLER])
        .trash(P1, &[KAIDO; 4])
        .build();
    let victim = field_uid(&g, P1, "DRAW_ON_KO");
    match removal[0] {
        "KO_ONE" => {
            deploy(&mut g, P0, "KO_ONE");
            act(&mut g, Action::Pick(victim));
        }
        "KO_ALL" => {
            deploy(&mut g, P0, "KO_ALL");
        }
        _ => {
            let source = field_uid(&g, P0, removal[0]);
            act(&mut g, Action::Activate { card: source, choice: 0 });
            act(&mut g, Action::Pick(victim));
        }
    }
    assert_eq!(g.decision().actor, P1, "Zoro's owner decides");
    act(&mut g, Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 });
    for _ in 0..n_picks {
        let p = picks(&g)[0];
        act(&mut g, Action::Pick(p));
    }
    (g, victim)
}

/// Backing out after "Use" pays nothing, so nothing is saved: the sim carries the removal out
/// (`EndActionEarlyV3` 25223, recordings 907 move 97 and 932 move 273), for a K.O. and for a trash,
/// with no card or some picked, and for every Character that waited.
#[test]
fn backing_out_of_a_replacement_after_saying_use_saves_nothing() {
    for removal in [&["KO_ONE"][..], &["KO_ALL"], &["TRASH_ONE"]] {
        for picked in [0, 2] {
            let (mut g, victim) = zoro_asked_for_cards(removal, picked);
            act(&mut g, Action::Button { kind: ButtonKind::Cancel, choice: -1 });
            assert!(
                ids(&g, P1, ZoneKind::Trash).contains(&victim),
                "{removal:?} after {picked} picks: the Character is gone"
            );
            assert!(!ids(&g, P1, ZoneKind::Characters).contains(&victim));
            assert_eq!(
                ids(&g, P1, ZoneKind::Trash).iter().filter(|&&u| g.card(u).owner == P1).count(),
                if removal[0] == "KO_ALL" { 7 } else { 5 },
                "the 4 cards stay in the trash, with every Character that was removed"
            );
            if removal[0] == "KO_ALL" {
                assert!(ids(&g, P1, ZoneKind::Characters).is_empty(), "the others waited too");
            }
            if removal[0] == "KO_ONE" || removal[0] == "KO_ALL" {
                assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 1, "its [On K.O.] drew");
            }
        }
    }
}

/// Paid in full, Zoro still saves every Character that waited: 3 cards under the deck.
#[test]
fn a_replacement_paid_in_full_saves_every_waiting_character() {
    let (mut g, victim) = zoro_asked_for_cards(&["KO_ALL"], 1);
    for _ in 0..6 {
        if g.effect().is_none() {
            break;
        }
        match picks(&g).first().copied() {
            Some(u) => act(&mut g, Action::Pick(u)),
            None => done(&mut g),
        };
    }
    assert!(g.effect().is_none(), "the effect ended");
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 3, "Zoro, the victim and the filler stay");
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&victim));
    assert!(ids(&g, P1, ZoneKind::Hand).is_empty(), "nothing was K.O.'d");
    assert_eq!(ids(&g, P1, ZoneKind::Trash).len(), 1, "3 of the 4 cards went under the deck");
}

/// Two [On Play]s wait while the second Life card's [Trigger] is asked. The sim makes its action
/// choice cards only in `CreateActionChoices`, which it doesn't reach while it offers a [Trigger]
/// (`CheckPendingActions` 33452), so the table lists none and "why not" doesn't speak of an order.
#[test]
fn no_order_is_asked_while_the_second_trigger_is() {
    let mut g = step6([TEACH, ROCKS])
        .field(P0, &[CATARINA])
        .life(P1, &["TRIG_PLAY", "TRIG_NONE", FILLER])
        .hand(P1, &["TWO_ON_PLAY"])
        .build();
    let (catarina, leader) = (field_uid(&g, P0, CATARINA), leader_of(&g, P1));
    act(&mut g, Action::Activate { card: catarina, choice: 0 });
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 0 });
    act(&mut g, Action::Attack(catarina));
    act(&mut g, Action::Pick(leader));
    act(&mut g, button(ButtonKind::NoBlocker));
    act(&mut g, button(ButtonKind::ResolveAttack));
    act(&mut g, button(ButtonKind::Trigger));
    let played = uid(&g, P1, ZoneKind::Hand, "TWO_ON_PLAY");
    act(&mut g, Action::Pick(played));
    assert_eq!(g.phase(), Phase::LifeTrigger);
    assert!(g.trigger_question().is_some(), "the second Trigger is asked");
    assert!(g.action_choices().is_empty(), "no order is open");
    let why = g.why_not(&Action::EndTurn).expect("not offered");
    assert_ne!(why.rule, "choose_order", "{why:?}");
}

/// An effect that steps aside for a replacement twice has its number go below 0. That order is what
/// a release build gives; a debug build must not panic on it. Kyo and Zoro both cover the first
/// K.O., then the effect's second K.O. takes Kyo himself.
#[test]
fn an_effect_that_steps_aside_twice_goes_on() {
    for use_kyo in [true, false] {
        let mut g = step6([BUGGY, ROCKS])
            .field(P0, &["KO_TWO"])
            .hand(P1, &[FILLER; 4])
            .field(P1, &[KYO, ZORO, "DRAW_ON_KO"])
            .trash(P1, &[KAIDO; 6])
            .build();
        let (source, victim, kyo) =
            (field_uid(&g, P0, "KO_TWO"), field_uid(&g, P1, "DRAW_ON_KO"), field_uid(&g, P1, KYO));
        act(&mut g, Action::Activate { card: source, choice: 0 });
        act(&mut g, Action::Pick(victim));
        assert_eq!(g.decision().actor, P1, "either may be used");
        assert_eq!(g.decision().options.len(), 2);
        let first = g.decision().options[usize::from(!use_kyo)];
        act(&mut g, first);
        for _ in 0..8 {
            if g.decision().actor == P0 {
                break;
            }
            let a = *g.decision().options.last().unwrap();
            act(&mut g, a);
        }
        assert!(ids(&g, P1, ZoneKind::Characters).contains(&victim), "saved");
        assert_eq!(g.decision().actor, P0, "the effect goes on with its second K.O.");
        act(&mut g, Action::Pick(kyo));
        assert_eq!(g.decision().actor, P1);
        for _ in 0..6 {
            if g.decision().actor == P0 {
                break;
            }
            let a = g
                .decision()
                .options
                .iter()
                .copied()
                .find(|o| matches!(o, Action::Button { kind: ButtonKind::Cancel, .. }))
                .unwrap_or(g.decision().options[0]);
            act(&mut g, a);
        }
        assert!(ids(&g, P1, ZoneKind::Trash).contains(&kyo), "declined: K.O.'d");
        assert_eq!(g.phase(), Phase::Main);
    }
}

/// `data/card_text.jsonl`, OP09-098 Black Hole: "[Main] If your Leader has the {Blackbeard Pirates}
/// type, negate the effect of up to 1 of your opponent's Characters during this turn. Then, if that
/// Character has a cost of 4 or less, K.O. it." The K.O. copies the negation's target (sim
/// `RemainingTargetsToSelect` 30690) and reads the cost then, after the negation (sim 2188): Ripley's
/// +12 is an effect, so negated he costs his printed 4. At cost 5 it only negates.
#[test]
fn op09_098_negates_then_kos_at_cost_4_or_less() {
    let play = |leader: &str, theirs: &[&str], cost_change: i8, target: &str| {
        let changer = match cost_change {
            0 => None,
            n if n < 0 => Some("COST_MINUS_2"),
            _ => Some("COST_PLUS_4"),
        };
        // An [Activate: Main] changes the cost: Teach's passive would negate an [On Play].
        let mut g = step6([leader, ROCKS])
            .hand(P0, &[BLACK_HOLE])
            .field(P0, &changer.into_iter().collect::<Vec<_>>())
            .field(P1, theirs)
            .build();
        let (event, target) = (uid(&g, P0, ZoneKind::Hand, BLACK_HOLE), field_uid(&g, P1, target));
        if let Some(changer) = changer {
            let changer = field_uid(&g, P0, changer);
            act(&mut g, Action::Activate { card: changer, choice: 0 });
            act(&mut g, Action::Pick(target));
        }
        act(&mut g, Action::Activate { card: event, choice: 0 });
        assert_eq!(g.don(P0).active, 6, "4 DON!! rested");
        assert!(ids(&g, P0, ZoneKind::Trash).contains(&event), "the Event is trashed as a cost");
        let ev = act(&mut g, Action::Pick(target));
        (g, target, ev)
    };
    // Cost 4: negated, then K.O.'d.
    let (g, mohji, ev) = play(TEACH, &[FILLER], 0, FILLER);
    assert_eq!(ko_events(&ev), [mohji]);
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&mohji));
    // Cost 5 (Vergo): only negated.
    let (g, vergo, ev) = play(TEACH, &[VERGO], 0, VERGO);
    assert!(ko_events(&ev).is_empty());
    assert!(g.card(vergo).silenced && ids(&g, P1, ZoneKind::Characters).contains(&vergo));
    // The current cost counts: Vergo at -2 this turn is 3.
    let (_, vergo, ev) = play(TEACH, &[VERGO], -2, VERGO);
    assert_eq!(ko_events(&ev), [vergo]);
    // Cost 6 or more by a cost change: 4 + 1 is 5.
    let (g, filler, ev) = play(TEACH, &[FILLER], 4, FILLER);
    assert!(ko_events(&ev).is_empty() && g.card(filler).silenced, "cost 5 now");
    // Ripley: 16 before the negation, 4 after it.
    let (g, ripley, ev) = play(TEACH, &[RIPLEY_CARD], 0, RIPLEY_CARD);
    assert_eq!(ko_events(&ev), [ripley]);
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&ripley));
    // Negated Burgess and Kuzan have no immunity: Burgess (cost 4) goes, Kuzan (5) only negated.
    let (_, burgess, ev) = play(TEACH, &[BURGESS], 0, BURGESS);
    assert_eq!(ko_events(&ev), [burgess], "the negation took his immunity first");
    let (g, kuzan, ev) = play(TEACH, &[KUZAN], 0, KUZAN);
    assert!(ko_events(&ev).is_empty() && g.card(kuzan).silenced);

    // Under another leader the second step is required and fails, so the effect ends there: the
    // costs are paid and nothing else happens.
    let mut g = step6([BUGGY, ROCKS]).hand(P0, &[BLACK_HOLE]).field(P1, &[FILLER]).build();
    let (event, mohji) = (uid(&g, P0, ZoneKind::Hand, BLACK_HOLE), field_uid(&g, P1, FILLER));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&event));
    assert!(!g.card(mohji).silenced && ids(&g, P1, ZoneKind::Characters).contains(&mohji));
    assert_eq!(g.decision().actor, P0);
}

/// "Copy the previous step's targets" gives the next step the cards the step before chose, and
/// what that step does counts them as its first target slot's (sim 30690): a power change goes
/// to them, and a K.O. only to a card whose cost is low enough and that isn't immune (sim 2188).
/// With nothing chosen before, nothing is copied.
#[test]
fn the_previous_targets_are_copied_into_the_next_step() {
    let mut g = step6([BUGGY, ROCKS]).hand(P0, &["BUFF_TWICE"]).field(P1, &[FILLER, VERGO]).build();
    let (mohji, vergo) = (field_uid(&g, P1, FILLER), field_uid(&g, P1, VERGO));
    deploy(&mut g, P0, "BUFF_TWICE");
    act(&mut g, Action::Pick(vergo));
    assert_eq!((g.power(vergo), g.power(mohji)), (7000 + 3000, 3000), "1000 and 2000, the same card");

    let ko_if_5 = |theirs: &[&str], target: &str| {
        let mut g = step6([BUGGY, ROCKS]).hand(P0, &["BUFF_THEN_KO_5"]).field(P1, theirs).build();
        let target = field_uid(&g, P1, target);
        deploy(&mut g, P0, "BUFF_THEN_KO_5");
        act(&mut g, Action::Pick(target));
        (g, target)
    };
    let (g, vergo) = ko_if_5(&[VERGO], VERGO);
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&vergo), "cost 5 or less");
    let (g, hina) = ko_if_5(&[HINA], HINA);
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&hina), "cost 7");
    let (g, burgess) = ko_if_5(&[BURGESS], BURGESS);
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&burgess), "immune, and not negated this time");
    let (g, kuzan) = ko_if_5(&[KUZAN], KUZAN);
    assert!(ids(&g, P1, ZoneKind::Characters).contains(&kuzan), "an opponent's effect can't remove it");

    // Nothing chosen before: nothing copied, and the effect goes on.
    let mut g = step6([BUGGY, ROCKS]).hand(P0, &["COPY_NOTHING"]).field(P1, &[FILLER]).build();
    deploy(&mut g, P0, "COPY_NOTHING");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "the draw after it ran");
    assert_eq!(ids(&g, P1, ZoneKind::Characters).len(), 1);
}

/// `data/card_text.jsonl`, OP09-096: "[Main] Look at 3 cards from the top of your deck; reveal up to
/// 1 {Blackbeard Pirates} type card other than [My Era...Begins!!] and add it to your hand. Then,
/// trash the rest." The rest go to the trash in the order they were looked at, top first; both
/// players then see them. Another copy of the Event has the type and not the name, so it can't be
/// the one taken.
#[test]
fn op09_096_takes_one_and_trashes_the_rest() {
    let start = |top: &[&str]| {
        let mut deck = top.to_vec();
        deck.extend([FILLER; 5]);
        let mut g = step6([TEACH, ROCKS]).hand(P0, &[MY_ERA]).deck(P0, &deck).build();
        let event = uid(&g, P0, ZoneKind::Hand, MY_ERA);
        let looked: Vec<Uid> = ids(&g, P0, ZoneKind::Deck)[..top.len()].to_vec();
        act(&mut g, Action::Activate { card: event, choice: 0 });
        assert_eq!(g.don(P0).active, 9, "1 DON!! rested");
        (g, event, looked)
    };
    let (mut g, event, looked) = start(&[VERGO, LAFFITTE, MY_ERA]);
    assert_eq!(g.shown(), looked, "3 cards looked at");
    assert_eq!(picks(&g), [looked[1]], "Laffitte only: Vergo has no type, the Event has the name");
    for &u in &looked {
        assert_eq!(g.card(u).known, [Knowledge::FULL, Knowledge::NONE], "only P0 has seen them");
    }
    let ev = act(&mut g, Action::Pick(looked[1]));
    assert_eq!(ids(&g, P0, ZoneKind::Hand), [looked[1]], "added to the hand");
    assert_eq!(g.card(looked[1]).known, [Knowledge::FULL; 2], "revealed");
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [event, looked[0], looked[2]], "the rest, top first");
    assert!(g.shown().is_empty());
    for &u in &[looked[0], looked[2]] {
        assert_eq!(g.card(u).known, [Knowledge::FULL; 2], "the trash is open to both");
        assert!(ev.iter().any(|e| matches!(e, Event::Moved { uid, to: ZoneKind::Trash, visible_to: [true, true], .. } if *uid == u)));
    }
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 5, "3 left the deck, 1 to the hand, 2 to the trash");
    assert_eq!(g.decision().actor, P0);
    assert_eq!(g.phase(), Phase::Main);

    // Taking none trashes all 3.
    let (mut g, event, looked) = start(&[LAFFITTE, VERGO, HINA]);
    done(&mut g);
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty());
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [event, looked[0], looked[1], looked[2]]);

    // A deck of 2: it looks at 2 and trashes what is left.
    let mut g = step6([TEACH, ROCKS]).hand(P0, &[MY_ERA]).deck(P0, &[VERGO, HINA]).build();
    let (event, deck) = (uid(&g, P0, ZoneKind::Hand, MY_ERA), ids(&g, P0, ZoneKind::Deck));
    act(&mut g, Action::Activate { card: event, choice: 0 });
    done(&mut g);
    assert_eq!(ids(&g, P0, ZoneKind::Trash), [event, deck[0], deck[1]]);
}

/// A look followed by "trash the rest", or by "clean up", in one step or two: the order the sim runs
/// them in a step is `StartTopDeck` (695), `CleanUpTopDeck` (819), `TrashTopDeck` (1107).
#[test]
fn the_look_list_is_trashed_or_cleared_in_the_sims_order() {
    let play = |card: &str| {
        let mut g = step6([BUGGY, ROCKS])
            .hand(P0, &[card])
            .deck(P0, &[VERGO, HINA, KAIDO, FILLER, FILLER])
            .build();
        let top: Vec<Uid> = ids(&g, P0, ZoneKind::Deck)[..3].to_vec();
        deploy(&mut g, P0, card);
        (g, top)
    };
    let (g, top) = play("LOOK_AND_KEEP");
    assert_eq!(g.shown(), top, "kept for the next step");
    let (g, _) = play("LOOK_AND_CLEAN");
    assert!(g.shown().is_empty(), "a clean-up in the same step runs after the look");
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 5, "nothing moved");
    let (g, _) = play("LOOK_THEN_CLEAN");
    assert!(g.shown().is_empty());
    assert_eq!(ids(&g, P0, ZoneKind::Deck).len(), 5);
    let (g, top) = play("LOOK_AND_TRASH");
    assert_eq!(ids(&g, P0, ZoneKind::Trash), top, "all 3, top first");
    assert!(g.shown().is_empty());
}

/// `data/card_text.jsonl`, ST27-003 Kuzan: "[On K.O.] Play up to 1 {Blackbeard Pirates} type
/// Character card with a cost of 5 or less from your trash rested." Rested means it can't Block, and
/// can be attacked. Only Characters of the type with a cost of 5 or less in the trash are offered.
#[test]
fn st27_003_plays_a_card_from_the_trash_rested() {
    let start = |trash: &[&str]| {
        let mut g = step6([TEACH, ROCKS])
            .turn(4, P1)
            .rested_field(P0, &[KUZAN_ST27])
            .trash(P0, trash)
            .field(P1, &[VERGO, HINA])
            .build();
        let (vergo, kuzan) = (field_uid(&g, P1, VERGO), field_uid(&g, P0, KUZAN_ST27));
        battle_ko(&mut g, vergo, kuzan);
        g
    };
    let mut g = start(&[LAFFITTE, BURGESS, MY_ERA, TEACH_CHARACTER, VERGO, CATARINA, FILLER]);
    let (laffitte, burgess, catarina) = (
        uid(&g, P0, ZoneKind::Trash, LAFFITTE),
        uid(&g, P0, ZoneKind::Trash, BURGESS),
        uid(&g, P0, ZoneKind::Trash, CATARINA),
    );
    assert_eq!(g.decision().actor, P0);
    let mut offered = picks(&g);
    offered.sort_unstable();
    let mut want = vec![laffitte, burgess, catarina];
    want.sort_unstable();
    assert_eq!(offered, want, "{{Blackbeard Pirates}} Characters of cost 5 or less");
    let ev = act(&mut g, Action::Pick(burgess));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&burgess));
    assert!(g.card(burgess).rested, "played rested");
    assert!(ev.iter().any(|e| matches!(e, Event::Played { uid, from: ZoneKind::Trash } if *uid == burgess)));
    assert!(g.effect().is_none());
    assert_eq!(g.decision().actor, P1, "the battle is over");
    // A rested Character is a legal attack target.
    let hina = field_uid(&g, P1, HINA);
    assert!(g.attack_targets(hina).contains(&burgess));

    // Nothing to play: no question.
    let g = start(&[VERGO, MY_ERA, TEACH_CHARACTER]);
    assert_eq!(g.decision().actor, P1);
    assert_eq!(ids(&g, P0, ZoneKind::Characters).len(), 0);
}

/// "Rested" is set before the card's own [On Play] is looked at (sim `MoveTrashCardToDeploy_Internal`
/// 24947, `DeployCardFromHand` 17295): an [On Play] that needs an active Character doesn't
/// activate. Played another way, the same card draws.
#[test]
fn a_card_played_rested_is_rested_when_its_on_play_is_checked() {
    let play = |player: &str| {
        let mut g = step6([BUGGY, ROCKS]).hand(P0, &[player, "IF_ACTIVE_DRAW"]).build();
        let target = uid(&g, P0, ZoneKind::Hand, "IF_ACTIVE_DRAW");
        deploy(&mut g, P0, player);
        act(&mut g, Action::Pick(target));
        (g, target)
    };
    let (g, target) = play("PLAY_RESTED");
    assert!(g.card(target).rested);
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty(), "no draw: it isn't active");
    let (g, target) = play("PLAY_ACTIVE");
    assert!(!g.card(target).rested);
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "it drew");
}

/// `data/card_text.jsonl`, OP10-082 Kuzan: "[Activate: Main] You may trash this Character: Draw 1
/// card. Then, play up to 1 {Blackbeard Pirates} type Character card with a cost of 5 or less other
/// than [Kuzan] from your trash." It is played active. The other Kuzan and anything over cost 5
/// aren't choices. The look at the trash is cleaned up when the effect ends.
#[test]
fn op10_082_trashes_itself_draws_and_plays_from_the_trash() {
    let mut g = step6([TEACH, ROCKS])
        .field(P0, &[KUZAN])
        .trash(P0, &[LAFFITTE, KUZAN_ST27, CATARINA, TEACH_CHARACTER, FILLER, BURGESS])
        .deck(P0, &[FILLER; 4])
        .build();
    let kuzan = field_uid(&g, P0, KUZAN);
    let (laffitte, catarina, burgess) = (
        uid(&g, P0, ZoneKind::Trash, LAFFITTE),
        uid(&g, P0, ZoneKind::Trash, CATARINA),
        uid(&g, P0, ZoneKind::Trash, BURGESS),
    );
    act(&mut g, Action::Activate { card: kuzan, choice: 1 });
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&kuzan), "trashed as a cost");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "drew 1");
    let mut offered = picks(&g);
    offered.sort_unstable();
    let mut want = vec![laffitte, catarina, burgess];
    want.sort_unstable();
    assert_eq!(offered, want, "not the other Kuzan, not the cost-10 Teach, not Mohji");
    act(&mut g, Action::Pick(catarina));
    assert!(ids(&g, P0, ZoneKind::Characters).contains(&catarina));
    assert!(!g.card(catarina).rested, "played active");
    assert!(g.effect().is_none() && g.shown().is_empty(), "the look was cleaned up");
    assert_eq!(g.phase(), Phase::Main);
    assert_eq!(g.decision().actor, P0);
}

/// OP18-080 Van Augur, whole from the 1.45b data (it isn't in the 1.45a dump): "[Your Turn] [Once Per
/// Turn] When a card in your hand is trashed by your Leader's effect, if your Leader is [Marshall
/// D. Teach] and you have no other [Van Augur], draw 1 card." The trigger is `HandSentToTrash
/// MyLeaderEffect` (sim `CheckForMyHandTrashEffects` 27484, called at 2094): the effect must be a
/// Leader's, the card from the hand of the player taking the step, and not a step handed over to
/// the other player.
#[test]
fn op18_080_draws_when_the_leader_trashes_a_card_from_hand() {
    let teach = |leader: &str, field: &[&str], hand: &[&str]| {
        let mut own = vec![VAN_AUGUR];
        own.extend_from_slice(field);
        let mut g = step6([leader, ROCKS])
            .field(P0, &own)
            .hand(P0, hand)
            .deck(P0, &[VERGO; 6])
            .build();
        let leader_uid = leader_of(&g, P0);
        let ev = act(&mut g, Action::Activate { card: leader_uid, choice: 1 });
        let first = ids(&g, P0, ZoneKind::Hand)[0];
        (g, first, ev)
    };
    // Teach's [Activate: Main] trashes a card from hand: Van Augur draws.
    let (mut g, first, _) = teach(TEACH, &[], &[HINA, FILLER]);
    act(&mut g, Action::Pick(first));
    let hand = ids(&g, P0, ZoneKind::Hand);
    assert_eq!(hand.len(), 2, "1 trashed, 1 left, 1 drawn");
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&first));
    let van_augur = field_uid(&g, P0, VAN_AUGUR);
    assert!(g.card(van_augur).used != 0, "its [Once Per Turn] is spent");
    // Teach again: [Once Per Turn], so no second draw.
    let leader_uid = leader_of(&g, P0);
    act(&mut g, Action::Activate { card: leader_uid, choice: 1 });
    let second = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Pick(second));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "trashed another, no draw");

    // Another Van Augur: the effect is queued and its step is skipped.
    let (mut g, first, _) = teach(TEACH, &[VAN_AUGUR], &[HINA, FILLER]);
    act(&mut g, Action::Pick(first));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1);

    // Not under a Leader of another name: its action asks for [Marshall D. Teach].
    let mut g = step6(["OTHER_LEADER", ROCKS])
        .field(P0, &[VAN_AUGUR])
        .hand(P0, &[HINA, FILLER])
        .deck(P0, &[VERGO; 6])
        .build();
    let leader_uid = leader_of(&g, P0);
    act(&mut g, Action::Activate { card: leader_uid, choice: 0 });
    let first = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Pick(first));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "trashed 1, no draw");
}

/// The same trigger for the cases that don't count: a Character's effect trashing a card from the
/// hand, the Leader's step handed to the other player, the other player's own hand and Leader.
#[test]
fn op18_080_ignores_trashes_that_are_not_its_leaders_own() {
    // A Character's [Activate: Main] (Teach's own passive would negate an [On Play]).
    let mut g = step6([TEACH, ROCKS])
        .field(P0, &[VAN_AUGUR, "TRASH_HAND"])
        .hand(P0, &[HINA])
        .deck(P0, &[VERGO; 6])
        .build();
    let hina = uid(&g, P0, ZoneKind::Hand, HINA);
    let trasher = field_uid(&g, P0, "TRASH_HAND");
    act(&mut g, Action::Activate { card: trasher, choice: 0 });
    act(&mut g, Action::Pick(hina));
    assert!(ids(&g, P0, ZoneKind::Trash).contains(&hina));
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty(), "no draw");

    // The Leader hands the step to P1, who trashes from their own hand: no draw for either.
    let mut g = step6(["FORCING_TEACH", TEACH])
        .field(P0, &[VAN_AUGUR])
        .field(P1, &[VAN_AUGUR])
        .hand(P1, &[HINA, FILLER])
        .deck(P0, &[VERGO; 6])
        .deck(P1, &[VERGO; 6])
        .build();
    let leader_uid = leader_of(&g, P0);
    act(&mut g, Action::Activate { card: leader_uid, choice: 0 });
    assert_eq!(g.decision().actor, P1);
    let first = ids(&g, P1, ZoneKind::Hand)[0];
    act(&mut g, Action::Pick(first));
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&first));
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 1, "P1's own Van Augur didn't draw either");
    assert!(ids(&g, P0, ZoneKind::Hand).is_empty());
}

/// OP18-080's other effect: "[On K.O.] Draw 1 card", whoever K.O.s it, battle or effect.
#[test]
fn op18_080_draws_when_it_is_kod_by_an_effect() {
    let mut g = step6([BUGGY, ROCKS]).hand(P0, &["KO_ONE"]).field(P1, &[VAN_AUGUR]).deck(P1, &[VERGO; 4]).build();
    let van_augur = field_uid(&g, P1, VAN_AUGUR);
    deploy(&mut g, P0, "KO_ONE");
    let ev = act(&mut g, Action::Pick(van_augur));
    assert_eq!(ko_events(&ev), [van_augur]);
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), 1);
}

/// The seven settings of Task 6 are typed on every real card's data, and the five Blackbeard cards
/// that used them have nothing else missing.
#[test]
fn the_step_settings_are_typed_on_every_real_card() {
    const TYPED: [&str; 7] = [
        "effect.KOCard",
        "effect.KOIfCostXOrLess",
        "effect.TrashTopDeck",
        "effect.CleanUpTopDeck",
        "effect.DeploysRested",
        "target.AutoCopyPreviousTargets",
        "proc.HandSentToTrashMyLeaderEffect",
    ];
    let db = real_db();
    let mut left = Vec::new();
    for i in 0..db.len() {
        let def = db.def(optcg_cards::CardIdx(i as u16));
        left.extend(TYPED.iter().filter(|s| def.unsupported.contains(**s)).map(|s| (def.id.clone(), *s)));
    }
    assert!(left.is_empty(), "{left:?}");
    for id in [SHIRYU, BLACK_HOLE, MY_ERA, KUZAN_ST27, KUZAN] {
        let def = db.def(db.idx(id).expect("a Blackbeard card"));
        assert!(def.unsupported.is_empty(), "{id} {}: {:?}", def.name, def.unsupported);
    }
    let db = step6_db();
    let def = db.def(db.idx(VAN_AUGUR).expect("Van Augur"));
    assert!(def.unsupported.is_empty(), "{:?}", def.unsupported);
}
