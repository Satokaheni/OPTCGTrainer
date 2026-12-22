//! The words the board uses for the wave 6 effects: a card added to the top or the bottom of the Life
//! cards of its owner, the buttons of the choices that trash or add a Life card, and the line of a Life card
//! trashed. Written for the cards' own steps, in the cards' own scenes.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";

fn scene(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &["OP02-061", "OP02-062", "OP02-063"])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn labels(g: &Game, seat: Seat) -> Vec<String> {
    my_options(g, seat).into_iter().map(|o| o.label).collect()
}

fn line(g: &Game, seat: Seat) -> Option<String> {
    build_board(g, seat, false).step.map(|s| s.text)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

/// OP18-099 Kaku: the two ends are asked first, in words that say whose Life cards and which way up.
/// EB01-053 Gastino's "top or bottom" buttons say it too, of the Life cards of the owner of the Character.
#[test]
fn the_buttons_that_choose_an_end_of_the_life_cards_say_which_life_cards_and_which_way_up() {
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["OP18-099", "OP04-084"]).build();
    let kaku = uid(&g, P0, ZoneKind::Hand, "OP18-099");
    act(&mut g, Action::Deploy(kaku));
    assert_eq!(
        labels(&g, P0),
        ["Don't use it", "Add it to the bottom of your Life cards face up", "Add it to the top of your Life cards face up"]
    );
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 0 });
    assert_eq!(labels(&g, P0), ["Done choosing", "Add Stussy to the bottom of your Life cards face up"]);

    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["EB01-053"]).field(P1, &["OP04-002"]).build();
    let gastino = uid(&g, P0, ZoneKind::Hand, "EB01-053");
    let victim = uid(&g, P1, ZoneKind::Characters, "OP04-002");
    act(&mut g, Action::Deploy(gastino));
    act(&mut g, Action::Pick(victim));
    assert_eq!(
        labels(&g, P0),
        ["Add it to the bottom of its owner's Life cards face up", "Add it to the top of its owner's Life cards face up"]
    );
}

/// OP12-117 Slam Gibson lays the Character face down.
#[test]
fn a_character_laid_face_down_into_the_life_cards_says_so() {
    let mut g = scene(["OP01-002", BUGGY]).hand(P0, &["OP12-117"]).field(P1, &["OP04-003"]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP12-117");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 });
    let victim = uid(&g, P1, ZoneKind::Characters, "OP04-003");
    act(&mut g, Action::Pick(victim));
    assert_eq!(
        labels(&g, P0),
        ["Add it to the bottom of its owner's Life cards face down", "Add it to the top of its owner's Life cards face down"]
    );
}

/// ST20-005 Linlin and OP05-099 Amazon: the other player chooses between trashing a Life card and the
/// other branch, each button in plain words.
#[test]
fn the_choices_that_trash_a_life_card_have_words() {
    let mut g = scene([ROCKS, BUGGY]).turn(4, P1).field(P0, &["OP05-099"]).field(P1, &["OP02-060"]).build();
    let (attacker, target) = (uid(&g, P1, ZoneKind::Characters, "OP02-060"), g.zone(P0, ZoneKind::Leader)[0].0);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(target));
    act(&mut g, Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 });
    assert_eq!(
        labels(&g, P1),
        [
            "Trash 1 card from the top of your Life cards",
            "Don't trash it, and let the other player give a Leader or Character -2000 power",
        ]
    );
}

/// The line of a Life card trashed: the move of the card shows it when there is one, the line says so when
/// there is none.
#[test]
fn a_life_card_trashed_is_told_to_both_seats() {
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["EB03-054"]).build();
    let robin = uid(&g, P0, ZoneKind::Hand, "EB03-054");
    act(&mut g, Action::Deploy(robin));
    let ev = g.apply(&Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 }).expect("used");
    let said: Vec<String> = ev.iter().map(|e| e.describe(&g, P1)).collect();
    assert!(said.iter().any(|l| l == "Your opponent trashed the top card of their Life cards."), "{said:?}");
    let said: Vec<String> = ev.iter().map(|e| e.describe(&g, P0)).collect();
    assert!(said.iter().any(|l| l == "You trashed the top card of your Life cards."), "{said:?}");
}

/// Review I1: a base power with both limits is exactly that ("with 7000 base power"), where "or less" stays
/// for a card with no lower limit. EB03-027 Marguerite and OP16-008 Squard.
#[test]
fn a_base_power_with_both_limits_reads_as_exactly_that() {
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["EB03-027"]).build();
    let marguerite = uid(&g, P0, ZoneKind::Hand, "EB03-027");
    act(&mut g, Action::Deploy(marguerite));
    let said = line(&g, P0).expect("a question");
    assert!(said.contains("with 7000 base power to the owner's hand"), "{said}");
    assert!(!said.contains("or less"), "{said}");
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["OP16-008"]).field(P0, &["OP01-120"]).build();
    let squard = uid(&g, P0, ZoneKind::Hand, "OP16-008");
    act(&mut g, Action::Deploy(squard));
    if g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })) {
        act(&mut g, Action::Button { kind: ButtonKind::UseV3OnPlay, choice: -1 });
    }
    let said = line(&g, P0).expect("a question");
    assert!(said.contains("with 10000 base power"), "{said}");
    assert!(!said.contains("base power or less"), "{said}");
}

/// Review I1: the seven cards that give "can also attack active Characters" say what the choice does, on the
/// question and on the button. EB04-050 I'll Whip You Into Shape (a {SWORD} Leader of OP11-001).
#[test]
fn a_choice_that_lets_a_card_attack_active_characters_says_so() {
    let mut g = scene(["OP11-001", BUGGY]).hand(P0, &["EB04-050"]).build();
    let event = uid(&g, P0, ZoneKind::Hand, "EB04-050");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    let said = line(&g, P0).expect("a question");
    assert!(said.contains("also attack active Characters during this turn"), "{said}");
    let labels = labels(&g, P0);
    assert!(labels.iter().any(|l| l.starts_with("Let ") && l.ends_with("also attack active Characters during this turn")), "{labels:?}");
}

/// Review round 2, M6: Yamato OP06-022 ("[Activate: Main] [Once Per Turn] If your opponent has 3 or less Life cards, give
/// up to 2 rested DON!! cards to 1 of your Characters") gives the second DON!! to the card of the step before, and the
/// question says so plainly, like Brook's.
#[test]
fn yamatos_second_rested_don_asks_in_plain_words() {
    let mut g = scene(["OP06-022", BUGGY]).field(P0, &["OP04-003"]).don(P0, 5, 5, 0).build();
    let (me, own) = (g.zone(P0, ZoneKind::Leader)[0].0, uid(&g, P0, ZoneKind::Characters, "OP04-003"));
    act(&mut g, Action::Activate { card: me, choice: 1 });
    act(&mut g, Action::Pick(own));
    let said = line(&g, P0).expect("a question");
    assert!(said.ends_with("give a rested DON!! to the card you chose in the step before."), "{said}");
}

/// Round 4: Edward.Newgate OP13-042, "give your Leader and 1 Character up to 2 rested DON!! cards each": the second
/// DON!! goes to the Leader of the step before, and both the line and the button say so with the Leader.
#[test]
fn a_rested_don_for_the_leader_of_the_step_before_says_the_leader() {
    let mut g = scene([ROCKS, BUGGY]).hand(P0, &["OP13-042", FILLER, FILLER, FILLER]).deck(P0, &[FILLER; 8]).field(P0, &["OP04-003"]).build();
    let edward = uid(&g, P0, ZoneKind::Hand, "OP13-042");
    act(&mut g, Action::Deploy(edward));
    let mut seen = Vec::new();
    for _ in 0..8 {
        let said = line(&g, P0).unwrap_or_default();
        seen.push((said.clone(), labels(&g, P0)));
        if said.contains("step 4 of 6") {
            break;
        }
        let at = labels(&g, P0).iter().position(|l| l.starts_with("Give") || l.starts_with("Trash")).unwrap_or(0);
        let pick = g.decision().options[at];
        act(&mut g, pick);
    }
    let (said, buttons) = seen.last().expect("a question").clone();
    assert_eq!(said, "Edward Newgate's effect, step 4 of 6: give a rested DON!! to the Leader you chose in the step before.");
    assert!(buttons.iter().any(|l| l == "Give Rocks D. Xebec a rested DON!!"), "{buttons:?}");
}
