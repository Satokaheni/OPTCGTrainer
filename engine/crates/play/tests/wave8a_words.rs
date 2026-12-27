//! The words the board uses for the wave 8a effects: EB03-055's "add 2" button, Gloriosa's refusal, the [Trigger]
//! question that effect damage asks, Kin'emon's Leader beside the DON!!, and Luffy's power for each DON!! rested.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind, DonSpot};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;
use optcg_play::popup::PopUpKind;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const ROBIN: &str = "EB05-010";
const LUFFY: &str = "OP13-001";

fn scene(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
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

fn press(g: &mut Game, kind: ButtonKind) {
    let a = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind));
    act(g, a.unwrap_or_else(|| panic!("no {kind:?} in {:?}", g.decision())));
}

/// EB03-055 Nico Robin: "add up to 2 cards from the top of your deck to the top of your Life cards". The three
/// buttons say it, and no key reaches the screen.
#[test]
fn eb03_055_says_how_many_cards_go_to_the_life() {
    let mut g = scene([ROBIN, ROCKS]).hand(P0, &["EB03-055"]).build();
    let robin = uid(&g, P0, ZoneKind::Hand, "EB03-055");
    act(&mut g, Action::Deploy(robin));
    press(&mut g, ButtonKind::UseV3OnPlay);
    let all = labels(&g, P0);
    assert!(all.iter().any(|l| l == "Add 2 cards from the top of your deck to your Life"), "{all:?}");
    assert!(all.iter().any(|l| l == "Add 1 card from the top of your deck to your Life"), "{all:?}");
    assert!(!all.iter().any(|l| l.contains("Choice") || l.contains("Gain")), "no key on the screen: {all:?}");
}

/// EB05-052 Gloriosa: "If you would take damage, you may trash this Character instead." Saying no reads "Take the
/// damage" (ruling 1).
#[test]
fn gloriosa_refusal_reads_take_the_damage() {
    let mut g = scene([ROCKS, ROCKS]).field(P0, &["EB01-041"]).field(P1, &["EB05-052"]).build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let them = uid(&g, P1, ZoneKind::Leader, ROCKS);
    act(&mut g, Action::Attack(crocus));
    act(&mut g, Action::Pick(them));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    let all = labels(&g, P1);
    assert!(all.iter().any(|l| l == "Take the damage"), "{all:?}");
    assert!(all.iter().any(|l| l.contains("Gloriosa")), "{all:?}");
}

/// EB03-055's "[On K.O.] You may deal 1 damage to your opponent" takes a Life card with a [Trigger] into the hand: once
/// her effect is over (the sim's order), its owner sees the card in the [Trigger] window, titled for a card in the hand,
/// with the question's two buttons; the dealer sees no window.
#[test]
fn the_trigger_left_by_effect_damage_opens_the_window() {
    let mut g = scene([ROCKS, ROCKS])
        .field(P0, &["EB01-041"])
        .rested_field(P1, &["EB03-055"])
        .life(P0, &["EB05-052", FILLER])
        .build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    act(&mut g, Action::Attack(crocus));
    act(&mut g, Action::Pick(robin));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    press(&mut g, ButtonKind::UseV3OnPlay);
    let board = build_board(&g, P0, false);
    let p = board.popup.expect("the window opens");
    assert_eq!(p.kind, PopUpKind::Trigger);
    assert_eq!(p.title, "Life card now in your hand: use its [Trigger]?", "the card is in the hand by then (M6)");
    let choice = p.trigger.expect("the two buttons");
    let options = my_options(&g, P0);
    assert!(matches!(options[choice.use_it].action, Action::Button { kind: ButtonKind::TriggerOutOfOrder, .. }));
    assert!(matches!(options[choice.dont].action, Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, .. }));
    assert!(build_board(&g, P1, false).popup.is_none_or(|p| p.kind != PopUpKind::Trigger), "the dealer sees no window");
    let all = labels(&g, P0);
    assert!(all.iter().all(|l| !l.contains("OutOfOrder")), "{all:?}");
}

/// The tray holds the same card under the same title (`board.rs`, review of fix round 3, N4): after effect damage the
/// card is in the hand by then.
#[test]
fn the_tray_of_a_trigger_left_by_effect_damage_says_the_card_is_in_the_hand() {
    let mut g = scene([ROCKS, ROCKS])
        .field(P0, &["EB01-041"])
        .rested_field(P1, &["EB03-055"])
        .life(P0, &["EB05-052", FILLER])
        .build();
    let crocus = uid(&g, P0, ZoneKind::Characters, "EB01-041");
    let robin = uid(&g, P1, ZoneKind::Characters, "EB03-055");
    act(&mut g, Action::Attack(crocus));
    act(&mut g, Action::Pick(robin));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    press(&mut g, ButtonKind::UseV3OnPlay);
    let card = g.trigger_chance().expect("asked");
    let tray = build_board(&g, P0, false).tray.expect("the card is on the tray");
    assert_eq!(tray.title, "Life card now in your hand: use its [Trigger]?");
    assert_eq!(tray.cards.iter().map(|c| c.card).collect::<Vec<_>>(), [g.card(card).card], "the card asked about, printed");
}

/// ST32-001 Kin'emon: "You may rest your <Slash> attribute Leader or 1 of your DON!! cards". The question names both in
/// the print's order, and that each must be active (`ActiveOnly` on both).
#[test]
fn kinemon_names_the_slash_leader_beside_the_don() {
    let mut g = scene([ROCKS, ROCKS]).hand(P0, &["ST32-001"]).build();
    let k = uid(&g, P0, ZoneKind::Hand, "ST32-001");
    act(&mut g, Action::Deploy(k));
    let text = line(&g, P0).expect("a question");
    assert!(text.contains("rest your active <Slash> Leader or 1 of your active DON!! cards"), "{text}");
}

/// OP13-001 Monkey.D.Luffy: "For every DON!! card rested this way, this Leader or up to 1 of your {Straw Hat Crew}
/// type Characters gains +2000 power during this battle."
#[test]
fn luffy_says_the_power_is_for_each_don_rested() {
    let mut g = scene([ROCKS, LUFFY]).field(P0, &[FILLER]).don(P1, 5, 0, 5).leader_don(P1, 1).build();
    let attacker = uid(&g, P0, ZoneKind::Characters, FILLER);
    let them = uid(&g, P1, ZoneKind::Leader, LUFFY);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(them));
    act(&mut g, Action::PickDon(DonSpot::Active { seat: P1, held: false }));
    press(&mut g, ButtonKind::SelectFriendlyTargets);
    let text = line(&g, P1).expect("a question");
    assert!(text.contains("+2000 power during this battle for each"), "{text}");
}

/// ST16-002 Gordon ("You may trash any number of {Music} type cards from your hand") and OP13-001 Luffy ("you may rest
/// any number of your DON!! cards"): the data's 999 and 99 read "any number of", with no count of what is left.
#[test]
fn any_number_reads_as_the_print_says() {
    let mut g = scene([ROCKS, ROCKS]).field(P0, &[FILLER]).field(P1, &["ST16-002"]).hand(P1, &["P-057"]).build();
    let attacker = uid(&g, P0, ZoneKind::Characters, FILLER);
    let them = uid(&g, P1, ZoneKind::Leader, ROCKS);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(them));
    let text = line(&g, P1).expect("a question");
    assert!(text.contains("trash any number of {Music} type cards"), "{text}");

    let mut g = scene([ROCKS, LUFFY]).field(P0, &[FILLER]).don(P1, 5, 0, 5).leader_don(P1, 1).build();
    let attacker = uid(&g, P0, ZoneKind::Characters, FILLER);
    let them = uid(&g, P1, ZoneKind::Leader, LUFFY);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(them));
    let text = line(&g, P1).expect("a question");
    assert!(text.contains("rest any number of your active DON!! cards") && !text.contains("left"), "{text}");
}

/// Review M3: a step the board can't put in words falls back to "choose N cards"; with the data's 99 or 999 that reads
/// "any number of cards", as the print would.
#[test]
fn the_fallback_reads_any_number_too() {
    use optcg_cards::v3::{Effect, Target};
    use optcg_core::effects::EffectStep;
    for n in [99, 999] {
        let target = Target { target_count: n, deployed_character: true, only_categories: vec![60000], ..Target::default() };
        let step = EffectStep {
            effect: Effect { trash_card: true, ..Effect::default() },
            target,
            target_overrides: Vec::new(),
            exact: false,
            make_room: false,
            number: 1,
            steps: 1,
            picked: 0,
            left: usize::from(n),
            chosen_dons: Vec::new(),
            chosen_cards: Vec::new(),
            next_turn: false,
        };
        let line = optcg_play::step::question(&set_db("1.46b"), &step, "X's effect", "Trash any number of cards.", None);
        assert_eq!(line.text, "X's effect: choose any number of cards.");
    }
}
