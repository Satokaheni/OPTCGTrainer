//! Wave 7 pieces, each tested with a real card's own words. Sim lines are 1.46b
//! `GameplayLogicScript.cs`. A line that starts `data/card_text_1.46b.jsonl` quotes the card. A test
//! that names a check (`1.9`) means `reports/wave7-check.md`.

use optcg_cards::testing::{set_db, test_db};
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::events::Event;
use optcg_core::keywords::{has_banish, has_blocker, has_rush};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const ROCKS: &str = "OP17-039";
const BUGGY: &str = "OP09-042";

fn button(kind: ButtonKind) -> Action {
    Action::Button { kind, choice: -1 }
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

fn leader(g: &Game, seat: Seat) -> Uid {
    ids(g, seat, ZoneKind::Leader)[0]
}

fn picks(g: &Game) -> Vec<Uid> {
    g.decision()
        .options
        .iter()
        .filter_map(|a| match *a {
            Action::Pick(u) => Some(u),
            _ => None,
        })
        .collect()
}

fn has_button(g: &Game, kind: ButtonKind) -> bool {
    g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
}

fn press(g: &mut Game, kind: ButtonKind) {
    act(g, button(kind));
}

fn press_offered(g: &mut Game, kind: ButtonKind) {
    let a = g
        .decision()
        .options
        .iter()
        .copied()
        .find(|a| matches!(a, Action::Button { kind: k, .. } if *k == kind))
        .unwrap_or_else(|| panic!("no {kind:?} button in {:?}", g.decision().options));
    act(g, a);
}

fn end_turn(g: &mut Game) {
    act(g, Action::EndTurn);
}

fn play(g: &mut Game, id: &str) -> Vec<Event> {
    let card = uid(g, P0, ZoneKind::Hand, id);
    act(g, Action::Deploy(card))
}

fn base_for(leaders: [&str; 2]) -> Scenario {
    let deck = [FILLER; 12];
    Scenario::new(set_db("1.46b"), leaders)
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn base() -> Scenario {
    base_for([ROCKS, BUGGY])
}

fn attack_up_to_block(g: &mut Game, attacker: Uid) {
    let them = leader(g, g.card(attacker).owner.other());
    act(g, Action::Attack(attacker));
    act(g, Action::Pick(them));
}

fn give(g: &mut Game, card: Uid) {
    act(g, Action::AttachDon(card));
}

fn activatable(g: &Game, card: Uid, choice: u8) -> bool {
    g.decision().options.contains(&Action::Activate { card, choice })
}

// ---------------------------------------------------------------------------------------------
// proc.SelfRestedCharacters

/// `data/card_text_1.46b.jsonl`, OP09-036 Monkey.D.Luffy: "[On Play] If you have 2 or more rested
/// Characters, rest up to 1 of your opponent's DON!! cards or Characters with a cost of 6 or less."
/// The count is the owner's rested Characters, read once when the effect is queued (sim 3212): the
/// card that was just played is active and doesn't count.
#[test]
fn card_op09_036_needs_two_rested_characters_when_played() {
    for (rested, asked) in [(0, false), (1, false), (2, true)] {
        let mut g = base()
            .hand(P0, &["OP09-036"])
            .rested_field(P0, &vec![FILLER; rested])
            .field(P1, &[FILLER])
            .build();
        let victim = uid(&g, P1, ZoneKind::Characters, FILLER);
        play(&mut g, "OP09-036");
        assert_eq!(picks(&g).contains(&victim), asked, "{rested} rested");
    }
}

/// OP09-036 again: a rested Leader, a rested DON!! and the opponent's rested Characters are no
/// Characters of the owner's.
#[test]
fn rested_leaders_dons_and_the_opponents_cards_do_not_count_as_rested_characters() {
    let mut g = base()
        .hand(P0, &["OP09-036"])
        .rested_field(P0, &[FILLER])
        .rested_field(P1, &[FILLER, FILLER])
        .rest_leader(P0)
        .don(P0, 5, 5, 0)
        .field(P1, &[FILLER])
        .build();
    play(&mut g, "OP09-036");
    assert!(picks(&g).is_empty(), "one rested Character of their own: not asked");
}

/// `data/card_text_1.46b.jsonl`, OP10-038 Roronoa Zoro: "[Opponent's Turn] If you have 2 or more
/// rested Characters, this Character gains +2000 power." Live (sim 3642): one standing up takes it away.
#[test]
fn card_op10_038_gains_power_in_the_opponents_turn_with_two_rested_characters() {
    for (rested, plus) in [(1, 0), (2, 2000)] {
        let mut g = base().field(P0, &["OP10-038"]).rested_field(P0, &vec![FILLER; rested]).build();
        let zoro = uid(&g, P0, ZoneKind::Characters, "OP10-038");
        assert_eq!(g.power(zoro), 6000, "{rested} rested, in its own turn: it is an [Opponent's Turn] passive");
        end_turn(&mut g);
        assert_eq!(g.turn_player(), P1);
        assert_eq!(g.power(zoro), 6000 + plus, "{rested} rested, in the opponent's turn");
    }
}

// ---------------------------------------------------------------------------------------------
// details.SelfRestedCharacters

/// `data/card_text_1.46b.jsonl`, OP09-031 Donquixote Doflamingo: "[End of Your Turn] If you have 2 or
/// more rested Characters, set this Character as active." The official answer: two of them and no
/// other Character, both rested, set only one: the second step starts after the first stood up. The
/// check is the step's (sim 3791), read when the step starts.
#[test]
fn card_op09_031_two_of_them_alone_set_only_one_active() {
    let mut g = base().rested_field(P0, &["OP09-031", "OP09-031"]).build();
    end_turn(&mut g);
    while g.turn_player() == P0 {
        let o = g.decision().options.clone();
        let a = o.iter().copied().find(|a| matches!(a, Action::Pick(_))).unwrap_or(o[0]);
        act(&mut g, a);
    }
    let now: Vec<bool> = ids(&g, P0, ZoneKind::Characters).iter().map(|&u| g.card(u).rested).collect();
    assert_eq!(now.iter().filter(|&&r| r).count(), 1, "one stands, one stays rested: {now:?}");
}

/// Beside a third rested Character both stand up (each reads at least 2 when its step starts).
#[test]
fn card_op09_031_with_a_third_rested_character_both_stand() {
    let mut g = base().rested_field(P0, &["OP09-031", "OP09-031", FILLER]).build();
    end_turn(&mut g);
    while g.turn_player() == P0 {
        let o = g.decision().options.clone();
        let a = o.iter().copied().find(|a| matches!(a, Action::Pick(_))).unwrap_or(o[0]);
        act(&mut g, a);
    }
    let doflamingos: Vec<bool> = g
        .zone(P0, ZoneKind::Characters)
        .iter()
        .filter(|&&(_, c)| c == g.card(uid(&g, P0, ZoneKind::Characters, "OP09-031")).card)
        .map(|&(u, _)| g.card(u).rested)
        .collect();
    assert_eq!(doflamingos, vec![false, false], "both stood up");
}

/// `data/card_text_1.46b.jsonl`, OP09-027 Sabo: "[When Attacking] [Once Per Turn] If you have 3 or
/// more rested Characters, draw 1 card." The attacker is rested at the declaration and counts itself.
/// An empty step 0 burns [Once Per Turn] before the `Required` check of step 1 (sim 770).
#[test]
fn card_op09_027_counts_itself_when_attacking_and_burns_its_turn_with_too_few() {
    for (others, drew) in [(1, false), (2, true)] {
        let mut g = base().field(P0, &["OP09-027"]).rested_field(P0, &vec![FILLER; others]).build();
        let sabo = uid(&g, P0, ZoneKind::Characters, "OP09-027");
        attack_up_to_block(&mut g, sabo);
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), usize::from(drew), "{others} others rested");
        assert_ne!(g.card(sabo).used, 0, "{others} others rested: the ability's turn is spent either way");
    }
}

// ---------------------------------------------------------------------------------------------
// details.OppPowerXOrMore

/// `data/card_text_1.46b.jsonl`, OP06-018 Gum-Gum King Kong Gatling: "[Main] Up to 1 of your Leader or
/// Character cards gains +3000 power during this turn. Then, if your opponent has a Character with 7000
/// power or more, up to 1 of your Leader or Character cards gains +1000 power during this turn." The
/// opponent's Leader never counts; the check is the step's (sim 4150) and reads the power then.
#[test]
fn card_op06_018_gives_the_second_bonus_only_against_a_character_of_seven_thousand() {
    for (theirs, second) in [(None, false), (Some(FILLER), false), (Some("EB01-018"), true)] {
        let mut g = base().hand(P0, &["OP06-018"]).field(P1, &theirs.into_iter().collect::<Vec<_>>()).build();
        let event = uid(&g, P0, ZoneKind::Hand, "OP06-018");
        let lead = leader(&g, P0);
        act(&mut g, Action::Activate { card: event, choice: 0 });
        act(&mut g, Action::Pick(lead));
        assert_eq!(g.power(lead), 5000 + 3000, "first bonus {theirs:?}");
        assert_eq!(picks(&g).contains(&lead), second, "{theirs:?}: the second step asks only against 7000 or more");
        if second {
            act(&mut g, Action::Pick(lead));
            assert_eq!(g.power(lead), 5000 + 4000);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// details.CanUseOnPlays

const TEACH: &str = "OP09-081";

/// Takes the top Life card of P0, a [Trigger] card, with an attack of the opponent's Leader.
fn life_trigger_game(life_leader: &str, top: &str) -> Game {
    let mut g = base_for([life_leader, BUGGY]).turn(3, P1).life(P0, &[top, FILLER]).hand(P0, &["OP08-106"]).field(P1, &["OP03-101"]).build();
    let attacker = leader(&g, P1);
    let target = leader(&g, P0);
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(target));
    press(&mut g, ButtonKind::NoBlocker);
    press(&mut g, ButtonKind::ResolveAttack);
    g
}

/// `data/card_text_1.46b.jsonl`, OP08-106 Nami: "[Trigger] Activate this card's [On Play] effect." The
/// official answer (OP09, Marshall.D.Teach): the opponent may choose to activate it, nothing will happen
/// and it will be trashed. So the question is asked whatever the Leader says (a missing question tells
/// nothing), and the second step, `Required` with `CanUseOnPlays`, ends the effect (sim 3965, 34074).
#[test]
fn card_op08_106_trigger_is_asked_under_a_leader_that_negates_on_plays_and_does_nothing() {
    for (lead, kos) in [(ROCKS, true), (TEACH, false)] {
        let mut g = life_trigger_game(lead, "OP08-106");
        assert!(has_button(&g, ButtonKind::Trigger), "{lead}: the [Trigger] is asked");
        press(&mut g, ButtonKind::Trigger);
        if kos {
            assert!(!picks(&g).is_empty(), "{lead}: the hand card to trash for the [On Play] is asked");
        } else {
            assert!(picks(&g).is_empty() && !has_button(&g, ButtonKind::SelectEnemyCharacters), "{lead}: nothing happens after the card is trashed");
            assert_eq!(g.zone(P0, ZoneKind::Trash).len(), 1, "{lead}: the card is trashed all the same");
            assert_eq!(g.zone(P0, ZoneKind::Hand).len(), 1, "{lead}: the hand card stays");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// details.AllyCostOrMore

/// `data/card_text_1.46b.jsonl`, ST14-003 Sanji: "[On Play] If you have a Character with a cost of 6 or
/// more, K.O. up to 1 of your opponent's Characters with a cost of 5 or less." Own Characters only
/// (sim 4131, unlike `CharacterCostXOrMore`): a Character of the opponent's with cost 8 is not one.
#[test]
fn card_st14_003_needs_an_own_character_of_cost_six() {
    for (own, theirs, asked) in [(&[][..], &["OP02-120"][..], false), (&["OP02-120"][..], &[][..], true)] {
        let mut g = base().hand(P0, &["ST14-003"]).field(P0, own).field(P1, &[theirs, &[FILLER][..]].concat()).build();
        let victim = uid(&g, P1, ZoneKind::Characters, FILLER);
        play(&mut g, "ST14-003");
        assert_eq!(picks(&g).contains(&victim), asked, "own {own:?}, theirs {theirs:?}");
    }
}

/// `data/card_text_1.46b.jsonl`, ST14-008 Haredas: "[Activate: Main] You may rest this Character: Up to 1
/// of your black {Straw Hat Crew} type Characters gains +2 cost until the end of your opponent's next
/// turn. Then, if you have a Character with a cost of 8 or more, draw 1 card and trash 1 card from your
/// hand." The cost is read when step 2 starts, so a cost-6 Character that just gained 2 counts.
#[test]
fn card_st14_008_reads_the_cost_after_its_own_bonus() {
    let mut g = base().field(P0, &["ST14-008", "ST14-007"]).build();
    let haredas = uid(&g, P0, ZoneKind::Characters, "ST14-008");
    let robin = uid(&g, P0, ZoneKind::Characters, "ST14-007");
    act(&mut g, Action::Activate { card: haredas, choice: 0 });
    act(&mut g, Action::Pick(robin));
    assert_eq!(g.cost(robin), 8);
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 1, "drew 1");
    let card = ids(&g, P0, ZoneKind::Hand)[0];
    act(&mut g, Action::Pick(card));
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 0, "and trashed 1");
}

/// ST14-008 again: with no Character of cost 6 to raise and one of the opponent's at cost 8, nothing is
/// drawn.
#[test]
fn card_st14_008_does_not_count_the_opponents_characters() {
    let mut g = base().field(P0, &["ST14-008"]).field(P1, &["OP02-120"]).build();
    let haredas = uid(&g, P0, ZoneKind::Characters, "ST14-008");
    act(&mut g, Action::Activate { card: haredas, choice: 0 });
    press_offered(&mut g, ButtonKind::SelectFriendlyTargets);
    assert!(g.decision().options.contains(&Action::EndTurn), "step 2 is skipped: nothing is drawn or asked");
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 0);
}

// ---------------------------------------------------------------------------------------------
// proc.DonXOrLess, proc.DonXLessThanOpp

/// `data/card_text_1.46b.jsonl`, OP15-066 Satori: "[When Attacking] If you have 6 or less DON!! cards on
/// your field, look at 2 cards ..." The count is the DON!! on the field, given ones too, and 0 passes.
#[test]
fn card_op15_066_looks_at_cards_with_six_or_less_don_on_the_field() {
    for (deck, looks) in [(4, true), (3, false), (10, true)] {
        let mut g = base().field(P0, &["OP15-066"]).don(P0, 10 - deck, 0, deck).build();
        let satori = uid(&g, P0, ZoneKind::Characters, "OP15-066");
        attack_up_to_block(&mut g, satori);
        assert_eq!(!g.decision().options.contains(&Action::Button { kind: ButtonKind::NoBlocker, choice: -1 }), looks, "DON!! deck {deck}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP09-066 Jean Bart: "[On Play] If your opponent has more DON!! cards on
/// their field than you, K.O. up to 1 of your opponent's Characters with a cost of 3 or less." The
/// whole DON!! on the field counts, rested and given too (sim 2802). X = 1: own + 1 <= theirs.
#[test]
fn card_op09_066_needs_the_opponent_to_have_more_don() {
    for (own_deck, their_deck, asked) in [(3, 3, false), (3, 2, true), (3, 4, false), (1, 0, true), (5, 5, false)] {
        let mut g = base()
            .hand(P0, &["OP09-066"])
            .field(P1, &[FILLER])
            .don(P0, 10 - own_deck, 0, own_deck)
            .don(P1, 10 - their_deck, 0, their_deck)
            .build();
        let victim = uid(&g, P1, ZoneKind::Characters, FILLER);
        play(&mut g, "OP09-066");
        assert_eq!(picks(&g).contains(&victim), asked, "DON!! decks {own_deck} and {their_deck}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP06-072 Cosette: "If your Leader has the {GERMA 66} type and the number
/// of DON!! cards on your field is at least 2 less than the number on your opponent's field, this
/// Character gains [Blocker]." Live (the official answer on OP06-072: the count fell after the attack
/// began, so no Blocker).
#[test]
fn card_op06_072_has_blocker_with_two_don_less_than_the_opponent() {
    for (own, theirs, on) in [(7, 7, false), (6, 7, false), (5, 7, true), (3, 10, true)] {
        let g = base_for(["OP06-042", ROCKS]).field(P0, &["OP06-072"]).don(P0, own, 0, 10 - own).don(P1, theirs, 0, 10 - theirs).build();
        assert_eq!(has_blocker(&g, uid(&g, P0, ZoneKind::Characters, "OP06-072")), on, "{own} against {theirs}");
    }
    let g = base_for([ROCKS, ROCKS]).field(P0, &["OP06-072"]).don(P0, 3, 0, 7).build();
    assert!(!has_blocker(&g, uid(&g, P0, ZoneKind::Characters, "OP06-072")), "the Leader needs the type");
}

/// OP07-064 Sanji (cost 6): "If the number of DON!! cards on your field is at least 2 less than the
/// number on your opponent's field, give this card in your hand -3 cost." Live in the hand.
#[test]
fn card_op07_064_costs_three_less_in_the_hand_with_two_don_less() {
    for (own, theirs, cost) in [(5, 5, 6), (5, 7, 3), (6, 7, 6)] {
        let g = base().hand(P0, &["OP07-064"]).don(P0, own, 0, 10 - own).don(P1, theirs, 0, 10 - theirs).build();
        assert_eq!(g.cost(uid(&g, P0, ZoneKind::Hand, "OP07-064")), cost, "{own} against {theirs}");
    }
}

// ---------------------------------------------------------------------------------------------
// proc.HandXOrMore

/// `data/card_text_1.46b.jsonl`, OP12-043 Kuzan: "If you have 5 or more cards in your hand, this
/// Character gains +1 cost." It applies on the field only: in the hand it costs 6 (sim 3598).
#[test]
fn card_op12_043_costs_one_more_on_the_field_with_five_cards_in_hand() {
    let g = base().hand(P0, &["OP12-043", FILLER, FILLER, FILLER, FILLER]).build();
    assert_eq!(g.cost(uid(&g, P0, ZoneKind::Hand, "OP12-043")), 6, "in the hand, with 5 cards");
    for (hand, cost) in [(4, 6), (5, 7)] {
        let g = base().field(P0, &["OP12-043"]).hand(P0, &vec![FILLER; hand]).build();
        assert_eq!(g.cost(uid(&g, P0, ZoneKind::Characters, "OP12-043")), cost, "{hand} in hand");
    }
}

/// `data/card_text_1.46b.jsonl`, OP16-054 Mr.1 (Daz Bonez): "[DON!! x1] [Your Turn] If you have 5 or more
/// cards in your hand, this Character gains +3000 power."
#[test]
fn card_op16_054_gains_power_with_five_cards_in_hand_and_a_don() {
    for (hand, given, plus) in [(4, 1, 0), (5, 0, 0), (5, 1, 3000)] {
        let mut g = base().field(P0, &["OP16-054"]).hand(P0, &vec![FILLER; hand]).build();
        let daz = uid(&g, P0, ZoneKind::Characters, "OP16-054");
        if given > 0 {
            give(&mut g, daz);
        }
        assert_eq!(g.power(daz), 2000 + 1000 * given + plus, "{hand} in hand, {given} given");
    }
}

// ---------------------------------------------------------------------------------------------
// Cards of the real data beside made-up ones

/// The real cards `ids` (their lines of `data/1.46b/cards.jsonl`) beside the made-up ones in `extra`, as
/// `(id, cardDefinition)`. A made-up card is for a power or a cost the real set has no card for.
fn mixed_db(ids: &[&str], extra: &[(&str, serde_json::Value)]) -> std::sync::Arc<optcg_cards::CardDb> {
    let file = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).expect("the card data");
    let mut lines = String::new();
    for line in file.lines() {
        if let Some((id, _)) = line.split_once('\t')
            && ids.contains(&id)
        {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    for (id, def) in extra {
        lines.push_str(&format!("{id}\t{}\n", serde_json::json!({ "cardDefinition": def })));
    }
    test_db(&lines)
}

fn vanilla(name: &str, cost: u8, power: i32) -> serde_json::Value {
    serde_json::json!({ "cardType": 1, "characterName": name, "cardCost": cost, "cardPower": power })
}

// ---------------------------------------------------------------------------------------------
// proc.PreAllyOriginalPowerOrLower

const T_BONE: &str = "EB01-049";

fn removal_db(replacers: &[&str]) -> std::sync::Arc<optcg_cards::CardDb> {
    let mut real = vec![ROCKS, BUGGY, T_BONE, FILLER];
    real.extend_from_slice(replacers);
    mixed_db(&real, &[("V7000", vanilla("Seven Thousand", 1, 7000)), ("V8000", vanilla("Eight Thousand", 1, 8000))])
}

/// The opponent's [On Play] (EB01-049 T Bone: "K.O. up to 1 of your opponent's Characters with a cost of 2 or
/// less") chooses `victim` of P0's, in P1's turn.
fn opponent_kos(g: &mut Game, victim: Uid) {
    let bone = uid(g, P1, ZoneKind::Hand, T_BONE);
    act(g, Action::Deploy(bone));
    act(g, Action::Pick(victim));
}

fn replacement_game(replacer: &str, victim: &str) -> (Game, Uid) {
    let g = Scenario::new(removal_db(&[replacer]), [ROCKS, BUGGY])
        .turn(3, P1)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .hand(P1, &[T_BONE])
        .hand(P0, &[FILLER, FILLER])
        .field(P0, &[replacer, victim])
        .build();
    let v = uid(&g, P0, ZoneKind::Characters, victim);
    (g, v)
}

/// `data/card_text_1.46b.jsonl`, OP15-009 Koby, OP15-052 Leo, OP15-069 Nola, OP15-090 Perona, OP15-105
/// Bonney: "If your Character with 7000 base power or less would be removed from the field by your opponent's
/// effect, you may ... instead." The limit is the base power (`AllyMatchesPreConditions` 18986): 7000 is asked,
/// 8000 is not, whichever DON!! and gifts the Character has.
#[test]
fn the_five_replacers_cover_a_character_of_seven_thousand_base_power_and_not_eight() {
    for replacer in ["OP15-009", "OP15-052", "OP15-069", "OP15-090", "OP15-105"] {
        for (victim, asked) in [("V7000", true), ("V8000", false)] {
            let (mut g, v) = replacement_game(replacer, victim);
            opponent_kos(&mut g, v);
            assert_eq!(g.decision().actor == P0, asked, "{replacer} for {victim}");
            if !asked {
                assert!(!g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == v), "{replacer}: the 8000 one is K.O.'d");
            }
        }
    }
}

/// OP15-009 Koby: a DON!! given to a 7000 Character doesn't lift it over the limit: the base power is read
/// (no DON!!, no gift), though its power is 8000 in its owner's turn.
#[test]
fn a_given_don_does_not_change_the_base_power_the_replacer_reads() {
    let (mut g, v) = replacement_game("OP15-009", "V7000");
    act(&mut g, Action::EndTurn);
    act(&mut g, Action::AttachDon(v));
    assert_eq!(g.power(v), 8000, "7000 base and a DON!! in its owner's turn");
    act(&mut g, Action::EndTurn);
    opponent_kos(&mut g, v);
    assert_eq!(g.decision().actor, P0, "still covered: the base power is 7000");
}

fn koer() -> serde_json::Value {
    serde_json::json!({ "cardType": 1, "characterName": "K.O. Er", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [{ "details": { "NoCancel": true },
            "target": [{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true }],
            "effect": { "KOCard": true } }] }
    ] })
}

fn rest_two_db() -> std::sync::Arc<optcg_cards::CardDb> {
    mixed_db(
        &[ROCKS, BUGGY, FILLER, "OP15-035", "OP16-033"],
        &[("V7000", vanilla("Seven Thousand", 1, 7000)), ("KOER", koer())],
    )
}

/// Everything of P0's rested but what the case says: `active_cards` are Characters standing, `active_don` DON!!.
fn rested_game(field_rested: &[&str], field_active: &[&str], active_don: u8) -> Game {
    Scenario::new(rest_two_db(), [ROCKS, BUGGY])
        .turn(3, P1)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, active_don, 10 - active_don, 0)
        .don(P1, 10, 0, 0)
        .hand(P1, &["KOER"])
        .rested_field(P0, field_rested)
        .field(P0, field_active)
        .rest_leader(P0)
        .build()
}

/// `data/card_text_1.46b.jsonl`, OP15-035 Laboon: "If your Character with 7000 base power or less would be
/// removed from the field by your opponent's effect, you may rest 2 of your cards instead." and OP16-033
/// Morley: "If this Character would be K.O.'d, you may rest 2 of your cards instead." The 2 may be DON!!, a
/// Leader, a Stage or Characters, active ones only: the NUMBER of active DON!! counts (check 1.1), not the
/// kinds of them. With everything rested and 5 active DON!!, 2 is asked, 1 is not; one active card and one
/// active DON!! make two.
#[test]
fn laboon_and_morley_are_asked_when_two_cards_can_be_rested_with_don_among_them() {
    // (rested Characters, active Characters, active DON!!, asked)
    let cases: [(&[&str], &[&str], u8, bool); 5] = [
        (&["V7000", "OP15-035"], &[], 5, true),
        (&["V7000", "OP15-035"], &[], 2, true),
        (&["V7000", "OP15-035"], &[], 1, false),
        (&["V7000", "OP15-035"], &[], 0, false),
        (&["V7000"], &["OP15-035"], 1, true),
    ];
    for (rested, active, dons, asked) in cases {
        let mut g = rested_game(rested, active, dons);
        let victim = uid(&g, P0, ZoneKind::Characters, "V7000");
        let ko = uid(&g, P1, ZoneKind::Hand, "KOER");
        act(&mut g, Action::Deploy(ko));
        act(&mut g, Action::Pick(victim));
        assert_eq!(g.decision().actor == P0, asked, "Laboon, {rested:?} rested, {active:?} active, {dons} active DON!!");
        if asked {
            for _ in 0..2 {
                let o = g.decision().options.clone();
                let a = o.iter().copied().find(|a| matches!(a, Action::PickDon(_))).or_else(|| o.iter().copied().find(|a| matches!(a, Action::Pick(_)))).unwrap();
                act(&mut g, a);
            }
            assert!(g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == victim), "the Character is saved, its owner rested two cards");
        } else {
            assert!(!g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == victim), "nothing to pay with: K.O.'d with no question");
        }
    }
    for (dons, asked) in [(5, true), (2, true), (1, false)] {
        let mut g = rested_game(&["OP16-033"], &[], dons);
        let morley = uid(&g, P0, ZoneKind::Characters, "OP16-033");
        let ko = uid(&g, P1, ZoneKind::Hand, "KOER");
        act(&mut g, Action::Deploy(ko));
        act(&mut g, Action::Pick(morley));
        assert_eq!(g.decision().actor == P0, asked, "Morley, {dons} active DON!!");
    }
}

// ---------------------------------------------------------------------------------------------
// effect.Unblockable

fn offers_no_blocker(g: &Game) -> bool {
    g.decision().options.contains(&Action::Button { kind: ButtonKind::NoBlocker, choice: -1 })
}

/// Answers whatever effect question comes with the first offered way (use it, then the first pick) until the
/// Block Step, and returns the blockers it offers.
fn blockers_after_effects(g: &mut Game, prefer: Uid) -> Vec<Uid> {
    for _ in 0..12 {
        if offers_no_blocker(g) {
            break;
        }
        let o = g.decision().options.clone();
        let a = o
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }))
            .or_else(|| o.iter().copied().find(|&a| a == Action::Pick(prefer)))
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Pick(_))))
            .unwrap_or(o[0]);
        act(g, a);
    }
    assert!(offers_no_blocker(g), "the Block Step comes: {:?}", g.decision().options);
    picks(g)
}

const WANO_LEADER: &str = "EB01-001";

/// `data/card_text_1.46b.jsonl`, OP18-004 Karoo: "Apply each of the following effects based on this Character's
/// power: [...] If it has 7000 power or more, this Character gains [Unblockable]." At 4000 base with 3 DON!!
/// it has 7000 in its owner's turn. The rules read a permanent effect while it is valid (CR 10-1-7-1, 8-1-3-3-4),
/// at the Block Step, so the -2000 that EB01-002 Izo gives in the attack (it lowers the attacker to 5000 before
/// the Block Step) takes it away: the Blockers are offered. The sim reads the passive once at the declaration
/// and offers none (entry D077). Without Izo no Blocker is offered.
#[test]
fn card_op18_004_is_unblockable_while_it_has_7000_power_at_the_block_step() {
    for (izo, blockers) in [(false, false), (true, true)] {
        let field: &[&str] = if izo { &["EB01-002", "OP09-031"] } else { &["OP09-031"] };
        let mut g = base_for([ROCKS, WANO_LEADER]).field(P0, &["OP18-004"]).field(P1, field).hand(P1, &[FILLER]).build();
        let karoo = uid(&g, P0, ZoneKind::Characters, "OP18-004");
        (0..3).for_each(|_| give(&mut g, karoo));
        assert_eq!(g.power(karoo), 7000);
        attack_up_to_block(&mut g, karoo);
        let offered = blockers_after_effects(&mut g, karoo);
        assert_eq!(!offered.is_empty(), blockers, "Izo's -2000 given first: {izo}");
        if izo {
            assert_eq!(g.power(karoo), 5000);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// effect.OptionalReturnDon

fn pick_any_don(g: &mut Game) -> bool {
    let a = g.decision().options.iter().copied().find(|a| matches!(a, Action::PickDon(_)));
    a.map(|a| act(g, a)).is_some()
}

/// `data/card_text_1.46b.jsonl`, OP09-065 Sanji: "[On Play] You may return 1 or more DON!! cards from your field
/// to your DON!! deck: This Character gains [Rush] during this turn. Then, rest up to 1 of your opponent's
/// Characters with a cost of 6 or less." After the first DON!! (a price in full) the sim asks "up to 10" more,
/// one at a time, each returned at the click (17410), and ends the picking with its own button
/// `SelectOptionalReturnDon` (33010), which it still shows after the last DON!! has gone (check 1.3): there is
/// no step without a target. The DON!! deck grows by exactly the number returned, given DON!! included.
#[test]
fn card_op09_065_returns_as_many_don_as_the_player_picks_and_always_asks_after_the_first() {
    let select = |g: &Game| has_button(g, ButtonKind::SelectOptionalReturnDon);
    for extra in [0usize, 1, 2] {
        let mut g = base().hand(P0, &["OP09-065"]).field(P1, &[FILLER]).don(P0, 10, 0, 0).build();
        play(&mut g, "OP09-065");
        press(&mut g, ButtonKind::UseV3OnPlay);
        assert!(pick_any_don(&mut g), "the first DON!! is a price in full");
        assert!(select(&g), "the optional step is asked after the first DON!!");
        assert!(!has_button(&g, ButtonKind::Cancel), "no way out now");
        for _ in 0..extra {
            assert!(pick_any_don(&mut g));
            assert!(select(&g), "still asked after each");
        }
        press_offered(&mut g, ButtonKind::SelectOptionalReturnDon);
        assert_eq!(g.don(P0).deck as usize, 1 + extra, "{extra} extra: the DON!! deck grew by what was picked");
    }
}

/// OP09-065 again: with every DON!! on the field returned, the question still comes with its one button, and the
/// effect goes on after it.
#[test]
fn card_op09_065_asks_after_the_last_don_and_goes_on() {
    let mut g = base().hand(P0, &["OP09-065"]).field(P1, &[FILLER]).don(P0, 10, 0, 0).build();
    play(&mut g, "OP09-065");
    press(&mut g, ButtonKind::UseV3OnPlay);
    while pick_any_don(&mut g) {}
    assert_eq!(g.don(P0).deck, 10, "all ten went");
    assert!(has_button(&g, ButtonKind::SelectOptionalReturnDon), "the lone button, as the sim shows it");
    assert!(g.decision().options.iter().all(|a| !matches!(a, Action::Pick(_) | Action::PickDon(_))), "nothing else is left to pick");
    press_offered(&mut g, ButtonKind::SelectOptionalReturnDon);
    assert!(picks(&g).contains(&uid(&g, P1, ZoneKind::Characters, FILLER)), "the effect goes on: the rest is asked");
}

// ---------------------------------------------------------------------------------------------
// proc.OnRest

fn rester(own: bool) -> serde_json::Value {
    let side = if own { serde_json::json!({ "FriendlyOnly": true }) } else { serde_json::json!({ "EnemyOnly": true }) };
    let mut target = serde_json::json!({ "TargetCount": 1, "DeployedCharacter": true });
    target.as_object_mut().unwrap().extend(side.as_object().unwrap().clone());
    serde_json::json!({ "cardType": 1, "characterName": "Rester", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [{ "details": { "NoCancel": true }, "target": [target], "effect": { "Rest": true } }] }
    ] })
}

fn blocker_card() -> serde_json::Value {
    serde_json::json!({ "cardType": 1, "characterName": "Wall", "cardCost": 2, "cardPower": 3000, "actionV3s": [
        { "proc": { "Passive": true }, "steps": [{ "details": {}, "target": [], "effect": { "Blocker": true } }] }
    ] })
}

fn rest_db() -> std::sync::Arc<optcg_cards::CardDb> {
    mixed_db(
        &[ROCKS, BUGGY, FILLER, "OP14-028", "OP14-032", "OP14-021", "OP14-035", "OP14-119"],
        &[("OWNREST", rester(true)), ("OPPREST", rester(false)), ("WALL", blocker_card())],
    )
}

fn rest_game(turn_player: Seat) -> Scenario {
    Scenario::new(rest_db(), [ROCKS, BUGGY])
        .turn(3, turn_player)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// `data/card_text_1.46b.jsonl`, OP14-028 Johnny: "[Your Turn] When this Character becomes rested, K.O. up to 1 of
/// your opponent's rested Characters with a cost of 2 or less." It is asked when the attack rests it (after its own
/// [When Attacking], sim 10536, before the defender's effects), and the K.O. may take the very card it attacks: the
/// battle is over then, as it is when any effect removes the attacked card.
#[test]
fn card_op14_028_kos_a_rested_card_when_the_attack_rests_it_and_the_battle_ends_if_it_is_the_target() {
    let mut g = rest_game(P0).field(P0, &["OP14-028"]).rested_field(P1, &[FILLER]).build();
    let (johnny, victim) = (uid(&g, P0, ZoneKind::Characters, "OP14-028"), uid(&g, P1, ZoneKind::Characters, FILLER));
    act(&mut g, Action::Attack(johnny));
    act(&mut g, Action::Pick(victim));
    assert!(picks(&g).contains(&victim), "asked: Johnny becomes rested by attacking");
    act(&mut g, Action::Pick(victim));
    assert!(!g.zone(P1, ZoneKind::Characters).iter().any(|&(u, _)| u == victim), "K.O.'d");
    assert!(g.decision().options.contains(&Action::EndTurn), "the battle ended with its target gone: back in the Main Phase");
}

/// Johnny with nothing rested to take: the usual "up to 1" question with its one button and no card to pick, as the
/// sim shows it (the step is `NoCancel`); pressing it goes on to the Block Step.
#[test]
fn card_op14_028_with_nothing_rested_to_take_has_only_its_done_button() {
    let mut g = rest_game(P0).field(P0, &["OP14-028"]).field(P1, &[FILLER]).build();
    let johnny = uid(&g, P0, ZoneKind::Characters, "OP14-028");
    attack_up_to_block(&mut g, johnny);
    assert!(picks(&g).is_empty() && has_button(&g, ButtonKind::SelectEnemyCharacters), "{:?}", g.decision().options);
    press_offered(&mut g, ButtonKind::SelectEnemyCharacters);
    assert!(offers_no_blocker(&g), "the Block Step comes");
}

/// A card that rests a Character in its owner's turn (CR 8-3-1-5, a price or an effect) starts the [On Rest] effect
/// of the Character rested; the opponent's effect in the opponent's turn doesn't ([Your Turn]); one that is rested
/// already isn't "rested" again (sim 1568: only a card not rested).
#[test]
fn card_op14_028_is_asked_when_its_owner_rests_it_not_in_the_opponents_turn_and_not_twice() {
    let mut g = rest_game(P0).hand(P0, &["OWNREST"]).field(P0, &["OP14-028"]).rested_field(P1, &[FILLER]).build();
    let (johnny, victim) = (uid(&g, P0, ZoneKind::Characters, "OP14-028"), uid(&g, P1, ZoneKind::Characters, FILLER));
    play(&mut g, "OWNREST");
    act(&mut g, Action::Pick(johnny));
    assert!(picks(&g).contains(&victim), "rested by its owner's effect in their turn: asked");

    let mut g = rest_game(P0).hand(P0, &["OWNREST"]).rested_field(P0, &["OP14-028"]).rested_field(P1, &[FILLER]).build();
    let johnny = uid(&g, P0, ZoneKind::Characters, "OP14-028");
    play(&mut g, "OWNREST");
    act(&mut g, Action::Pick(johnny));
    assert!(g.decision().options.contains(&Action::EndTurn), "rested already: not rested again, nothing asked");

    let mut g = rest_game(P1).hand(P1, &["OPPREST"]).field(P0, &["OP14-028"]).rested_field(P1, &[FILLER]).build();
    let johnny = uid(&g, P0, ZoneKind::Characters, "OP14-028");
    let rester = uid(&g, P1, ZoneKind::Hand, "OPPREST");
    act(&mut g, Action::Deploy(rester));
    act(&mut g, Action::Pick(johnny));
    assert!(g.card(johnny).rested);
    assert_eq!(g.decision().actor, P1, "rested by the opponent in the opponent's turn: [Your Turn] stops it");
}

/// `data/card_text_1.46b.jsonl`, OP14-032 Humandrill: "[Your Turn] When this Character becomes rested, rest up to 1
/// of your opponent's Characters with a cost of 4 or less." It rests the only Blocker of the opponent's before the
/// Block Step: none is offered then.
#[test]
fn card_op14_032_rests_the_only_blocker_before_the_block_step() {
    let mut g = rest_game(P0).field(P0, &["OP14-032"]).field(P1, &["WALL"]).build();
    let (drill, wall) = (uid(&g, P0, ZoneKind::Characters, "OP14-032"), uid(&g, P1, ZoneKind::Characters, "WALL"));
    attack_up_to_block(&mut g, drill);
    act(&mut g, Action::Pick(wall));
    assert!(g.card(wall).rested);
    assert!(offers_no_blocker(&g));
    assert!(picks(&g).is_empty(), "no Blocker is offered: the only one is rested");
}

/// The [On Rest] of the attacker and the attacker's own [When Attacking] are asked of the turn player in an order
/// they choose when both wait together (sim: the same stack number, `CreateActionChoices`): not sorted.
#[test]
fn two_effects_that_wait_together_are_asked_which_goes_first() {
    let db = mixed_db(
        &[ROCKS, BUGGY, FILLER, "OP14-028"],
        &[(
            "WA",
            serde_json::json!({ "cardType": 1, "characterName": "Rested Attacker", "cardCost": 1, "cardPower": 1000, "actionV3s": [
                { "proc": { "OnRest": true, "YourTurn": true }, "steps": [{ "details": { "NoCancel": true },
                    "target": [{ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true, "RestedOnly": true }],
                    "effect": { "KOCard": true } }] },
                { "proc": { "OnAttack": true }, "steps": [{ "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }
            ] }),
        )],
    );
    let mut g = Scenario::new(db, [ROCKS, BUGGY])
        .turn(3, P0)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .field(P0, &["WA"])
        .rested_field(P1, &[FILLER])
        .build();
    let wa = uid(&g, P0, ZoneKind::Characters, "WA");
    attack_up_to_block(&mut g, wa);
    let order: Vec<Action> = g.decision().options.iter().copied().filter(|a| matches!(a, Action::Pick(u) if *u >= optcg_core::effects::ORDER_BASE)).collect();
    assert_eq!(order.len(), 2, "which goes first: {:?}", g.decision().options);
}

// ---------------------------------------------------------------------------------------------
// target.OnlyStrikeTypes

/// `data/card_text_1.46b.jsonl`, EB03-014 Kuina: "[Activate: Main] You may rest this Character: Give up to 2 rested
/// DON!! cards to your <Slash> attribute Leader." The attribute is the Leader's: a <Slash> one is offered, any other
/// isn't, and the rest is paid either way (sim 4405).
#[test]
fn card_eb03_014_gives_don_only_to_a_slash_leader() {
    for (lead, slash) in [(ROCKS, true), ("OP01-003", false)] {
        let mut g = base_for([lead, BUGGY]).field(P0, &["EB03-014"]).don(P0, 8, 2, 0).build();
        let (kuina, my_leader) = (uid(&g, P0, ZoneKind::Characters, "EB03-014"), leader(&g, P0));
        act(&mut g, Action::Activate { card: kuina, choice: 0 });
        assert!(g.card(kuina).rested, "{lead}: the price is paid");
        assert_eq!(picks(&g).contains(&my_leader), slash, "{lead}");
        if slash {
            act(&mut g, Action::Pick(my_leader));
            assert_eq!(g.card(my_leader).don, 1, "one DON!! is given");
        } else {
            press_offered(&mut g, ButtonKind::SelectFriendlyTargets);
            assert_eq!(g.card(my_leader).don, 0, "{lead}: nothing is given");
        }
    }
}

/// `data/card_text_1.46b.jsonl`, OP11-006 Zephyr: "[DON!! x1] [When Attacking] Give up to 1 of your opponent's
/// <Special> attribute Characters -5000 power during this turn." A card with several attributes counts for any of them
/// (the official answer on EB05, line 89): only the Special Characters are offered.
#[test]
fn card_op11_006_takes_only_special_attribute_characters() {
    let mut g = base().field(P0, &["OP11-006"]).field(P1, &["OP08-106", FILLER]).build();
    let (zephyr, nami, mohji) = (uid(&g, P0, ZoneKind::Characters, "OP11-006"), uid(&g, P1, ZoneKind::Characters, "OP08-106"), uid(&g, P1, ZoneKind::Characters, FILLER));
    give(&mut g, zephyr);
    attack_up_to_block(&mut g, zephyr);
    assert!(picks(&g).contains(&nami), "Nami is <Special>");
    assert!(!picks(&g).contains(&mohji), "Mohji is <Wisdom>");
    act(&mut g, Action::Pick(nami));
    assert_eq!(g.power(nami), 0);
}

// ---------------------------------------------------------------------------------------------
// target.PowerZero, ByTextPowerIsZero

fn power_db() -> std::sync::Arc<optcg_cards::CardDb> {
    mixed_db(
        &[ROCKS, BUGGY, FILLER, "OP11-002", "OP15-114", "OP06-103", "OP13-013"],
        &[
            ("V500", vanilla("Five Hundred", 1, 500)),
            ("V1000", vanilla("One Thousand", 1, 1000)),
            ("V2000", vanilla("Two Thousand", 1, 2000)),
            ("V0", vanilla("Zero", 1, 0)),
            ("VNEG", vanilla("Minus", 1, -1000)),
        ],
    )
}

fn power_game() -> Scenario {
    Scenario::new(power_db(), [ROCKS, BUGGY])
        .turn(3, P0)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// `data/card_text_1.46b.jsonl`, OP11-002 Ain: "[On Play] Give up to 1 of your opponent's Characters -1000 power
/// during this turn. Then, K.O. up to 1 of your opponent's Characters with 0 power or less." The second step reads
/// the power the first gave (sim 4413): 0 or less, a negative power included, and one at 1000 isn't.
#[test]
fn card_op11_002_kos_a_character_at_zero_or_less_after_its_own_minus() {
    for (target, offered) in [("V1000", &["V1000"][..]), ("V500", &["V500"][..]), ("V2000", &[][..])] {
        let mut g = power_game().hand(P0, &["OP11-002"]).field(P1, &["V1000", "V500", "V2000"]).build();
        play(&mut g, "OP11-002");
        let chosen = uid(&g, P1, ZoneKind::Characters, target);
        act(&mut g, Action::Pick(chosen));
        let asked: Vec<Uid> = picks(&g);
        for id in ["V1000", "V500", "V2000"] {
            let u = uid(&g, P1, ZoneKind::Characters, id);
            assert_eq!(asked.contains(&u), offered.contains(&id), "{id} after -1000 on {target}: {asked:?}");
        }
    }
}

/// `data/card_text_1.46b.jsonl`, OP15-114 Wyper: "[On Play] You may turn 1 card from the top of your Life cards
/// face-up: Give all of your opponent's Characters -2000 power during this turn. Then, K.O. all of your opponent's
/// Characters with 0 power or less." Each one that is at 0 or less after the -2000 goes, a negative one too.
#[test]
fn card_op15_114_kos_every_character_at_zero_or_less_after_minus_2000() {
    let mut g = power_game().hand(P0, &["OP15-114"]).field(P1, &["V1000", "V2000", "V500", "VNEG", FILLER]).build();
    let all: Vec<(&str, Uid)> =
        ["V1000", "V2000", "V500", "VNEG", FILLER].into_iter().map(|id| (id, uid(&g, P1, ZoneKind::Characters, id))).collect();
    play(&mut g, "OP15-114");
    press_offered(&mut g, ButtonKind::UseV3OnPlay);
    let left: Vec<&str> =
        all.iter().filter(|&&(_, u)| g.zone(P1, ZoneKind::Characters).iter().any(|&(x, _)| x == u)).map(|&(id, _)| id).collect();
    assert_eq!(left, vec![FILLER], "only Mohji (3000 - 2000 = 1000) stays: {left:?}");
}

/// `data/card_text_1.46b.jsonl`, OP06-103 Kawamatsu: "[When Attacking] You may trash 2 cards from your hand: Add up
/// to 1 of your Characters with 0 power to the top or bottom of the owner's Life cards face-up." The official answer
/// (OP06): a Character at below 0 can't be chosen, so it is exactly 0 (`ByTextPowerIsZero`, entry D069; the data's
/// `PowerZero` reads 0 or less).
#[test]
fn card_op06_103_takes_a_character_at_exactly_zero() {
    let mut g = power_game().field(P0, &["OP06-103", "V1000", "V0", "VNEG"]).hand(P0, &[FILLER, FILLER]).build();
    let kawamatsu = uid(&g, P0, ZoneKind::Characters, "OP06-103");
    attack_up_to_block(&mut g, kawamatsu);
    for h in ids(&g, P0, ZoneKind::Hand) {
        act(&mut g, Action::Pick(h));
    }
    let asked = picks(&g);
    let at = |id: &str| uid(&g, P0, ZoneKind::Characters, id);
    assert!(asked.contains(&at("V0")), "0 power: offered");
    assert!(!asked.contains(&at("V1000")), "1000 power: not");
    assert!(!asked.contains(&at("VNEG")), "-1000 power: not, as the answer says");
}

// ---------------------------------------------------------------------------------------------
// effect.LoseBlocker

fn giver_card() -> serde_json::Value {
    serde_json::json!({ "cardType": 1, "characterName": "Blocker Giver", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [{ "details": { "NoCancel": true },
            "target": [{ "TargetCount": 1, "DeployedCharacter": true }],
            "effect": { "GainBlockerToOppEnd": true } }] }
    ] })
}

fn blocker_db() -> std::sync::Arc<optcg_cards::CardDb> {
    mixed_db(
        &[ROCKS, BUGGY, FILLER, "OP16-063", "OP09-014", "OP12-051"],
        &[("WALL", blocker_card()), ("GIVER", giver_card()), ("V3000", vanilla("Three Thousand", 1, 3000)), ("V5000", vanilla("Five Thousand", 1, 5000))],
    )
}

fn blocker_game() -> Scenario {
    Scenario::new(blocker_db(), [ROCKS, BUGGY])
        .turn(3, P0)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// `data/card_text_1.46b.jsonl`, OP16-063 Kuzan: "[Activate: Main] [Once Per Turn] DON!! -1: Up to 1 of your
/// opponent's Characters cannot activate [Blocker] during this turn." The sim reads the mark first (13682): a
/// [Blocker] the card has, or is given later, does nothing; "why not" says it can't activate it this turn. The mark ends
/// when the turn changes.
#[test]
fn card_op16_063_takes_a_blockers_blocker_for_the_turn_whatever_it_gets_later() {
    let mut g = blocker_game().field(P0, &["OP16-063", "V5000"]).hand(P0, &["GIVER"]).field(P1, &["WALL"]).build();
    let (kuzan, wall, attacker) =
        (uid(&g, P0, ZoneKind::Characters, "OP16-063"), uid(&g, P1, ZoneKind::Characters, "WALL"), uid(&g, P0, ZoneKind::Characters, "V5000"));
    assert!(has_blocker(&g, wall));
    act(&mut g, Action::Activate { card: kuzan, choice: 1 });
    assert!(pick_any_don(&mut g), "the price: DON!! -1");
    act(&mut g, Action::Pick(wall));
    assert!(g.card(wall).lose_blocker && !has_blocker(&g, wall), "marked");
    play(&mut g, "GIVER");
    act(&mut g, Action::Pick(wall));
    assert!(!has_blocker(&g, wall), "a [Blocker] given after the mark does nothing");
    attack_up_to_block(&mut g, attacker);
    assert!(offers_no_blocker(&g) && picks(&g).is_empty(), "no Blocker is offered");
    let why = g.why_not(&Action::Pick(wall)).expect("refused").rule;
    assert_eq!(why, "lose_blocker", "and the board says why");
}

/// The mark ends when the next turn begins: the opponent's Character blocks again in the turn after.
#[test]
fn the_lose_blocker_mark_ends_when_the_turn_changes() {
    let mut g = blocker_game().field(P0, &["OP16-063"]).field(P1, &["WALL"]).build();
    let (kuzan, wall) = (uid(&g, P0, ZoneKind::Characters, "OP16-063"), uid(&g, P1, ZoneKind::Characters, "WALL"));
    act(&mut g, Action::Activate { card: kuzan, choice: 1 });
    pick_any_don(&mut g);
    act(&mut g, Action::Pick(wall));
    assert!(!has_blocker(&g, wall));
    end_turn(&mut g);
    assert!(has_blocker(&g, wall), "their own turn: the mark is gone");
}

// ---------------------------------------------------------------------------------------------
// effect.BuffPowerToOwnersEnd

/// `data/card_text_1.46b.jsonl`, EB05-001 Jewelry Bonney: "[Activate: Main] [Once Per Turn] Give up to 1 of your
/// opponent's Leader or Characters with 6000 power or more -1000 power until the end of your opponent's next End
/// Phase." The sim ends it at the end of the card's OWNER's turn (24857): given in my turn it lasts through their next
/// turn whole, and ends at the end of that one. A card that drops below 6000 later keeps it.
#[test]
fn card_eb05_001_lasts_through_the_opponents_whole_next_turn_then_ends() {
    let mut g = base().field(P0, &["EB05-001"]).field(P1, &["EB01-002"]).build();
    let (bonney, izo) = (uid(&g, P0, ZoneKind::Characters, "EB05-001"), uid(&g, P1, ZoneKind::Characters, "EB01-002"));
    assert_eq!(g.power(izo), 7000);
    act(&mut g, Action::Activate { card: bonney, choice: 1 });
    act(&mut g, Action::Pick(izo));
    assert_eq!(g.power(izo), 6000, "-1000 now");
    end_turn(&mut g);
    assert_eq!(g.turn_player(), P1);
    assert_eq!(g.power(izo), 6000, "in their own turn too");
    end_turn(&mut g);
    assert_eq!(g.power(izo), 7000, "gone when their turn ended");
}

/// The same on a Leader of 6000 or more, and the mark is no more than a number: two gifts add.
#[test]
fn two_gifts_to_the_owners_end_add_up_and_end_together() {
    let mut g = Scenario::new(set_db("1.46b"), [ROCKS, "OP09-001"]).turn(3, P0).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
        .field(P0, &["EB05-001"]).field(P1, &["EB01-002", "EB01-018"]).build();
    let (bonney, izo, yama) = (uid(&g, P0, ZoneKind::Characters, "EB05-001"), uid(&g, P1, ZoneKind::Characters, "EB01-002"), uid(&g, P1, ZoneKind::Characters, "EB01-018"));
    act(&mut g, Action::Activate { card: bonney, choice: 1 });
    act(&mut g, Action::Pick(izo));
    assert_eq!((g.power(izo), g.power(yama)), (6000, 7000));
    end_turn(&mut g);
    end_turn(&mut g);
    assert_eq!((g.power(izo), g.power(yama)), (7000, 7000));
}

/// `data/card_text_1.46b.jsonl`, ST10-016 Gum-Gum Kong Gatling: "[Trigger] Up to 1 of your Leader gains +1000 power
/// until the end of your next turn." Used in the opponent's turn (damage), it lasts through my next turn (24857, the
/// sim's `cardPowerToOwnersTurnEnd`), and not beyond.
#[test]
fn card_st10_016_trigger_lasts_through_its_owners_next_turn() {
    let mut g = life_trigger_game(ROCKS, "ST10-016");
    let lead = leader(&g, P0);
    press(&mut g, ButtonKind::Trigger);
    act(&mut g, Action::Pick(lead));
    assert_eq!(g.power(lead), 5000 + 1000);
    end_turn(&mut g);
    assert_eq!((g.turn_player(), g.power(lead)), (P0, 6000), "through my next turn");
    end_turn(&mut g);
    assert_eq!(g.power(lead), 5000, "and gone after it");
}

// ---------------------------------------------------------------------------------------------
// effect.TrashOppLife

/// `data/card_text_1.46b.jsonl`, OP18-113 Rob Lucci: "[On Play]/[On K.O.] Trash up to 1 card from the top of your
/// opponent's Life cards." The question ("up to 1") is asked whatever the opponent's Life (the count is public); at 0
/// Life nothing is trashed and nobody loses; at 1 the last card goes and the game goes on (no [Trigger]).
#[test]
fn card_op18_113_trashes_the_opponents_top_life_card_without_a_trigger() {
    for (life, trashed) in [(0usize, false), (1, true), (2, true)] {
        let mut g = base().hand(P0, &["OP18-113"]).life(P1, &vec![FILLER; life]).build();
        let top = ids(&g, P1, ZoneKind::Life).first().copied();
        play(&mut g, "OP18-113");
        assert!(has_button(&g, ButtonKind::V3Choice), "{life} Life: asked");
        let n = g.decision().options.iter().filter(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, .. })).count();
        assert_eq!(n, 2, "both buttons, whatever the Life");
        act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
        assert_eq!(ids(&g, P1, ZoneKind::Life).len(), life.saturating_sub(1), "{life} Life");
        if trashed {
            let top = top.expect("a top card");
            assert!(ids(&g, P1, ZoneKind::Trash).contains(&top), "the top card went to the trash");
            assert_eq!(g.card(top).known, [optcg_core::knowledge::Knowledge::FULL; 2], "open to both seats");
        }
        assert!(g.outcome().is_none(), "no loss at {life} Life");
    }
}

/// OP18-113's [On K.O.] in the opponent's turn: the card's owner is P0, so it is P1's Life that loses the card, never
/// the one who K.O.'d it by name: the opponent of the card's owner.
#[test]
fn card_op18_113_on_ko_in_the_opponents_turn_trashes_that_opponents_life() {
    let db = mixed_db(&[ROCKS, BUGGY, FILLER, "OP18-113"], &[("KOER", koer())]);
    let mut g = Scenario::new(db, [ROCKS, BUGGY]).turn(3, P1).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER]).life(P1, &[FILLER, FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
        .hand(P1, &["KOER"]).field(P0, &["OP18-113"]).build();
    let lucci = uid(&g, P0, ZoneKind::Characters, "OP18-113");
    let ko = uid(&g, P1, ZoneKind::Hand, "KOER");
    act(&mut g, Action::Deploy(ko));
    act(&mut g, Action::Pick(lucci));
    assert_eq!(g.decision().actor, P0, "the owner is asked");
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    assert_eq!((ids(&g, P0, ZoneKind::Life).len(), ids(&g, P1, ZoneKind::Life).len()), (2, 2), "P1's Life lost the card");
}

/// `data/card_text_1.46b.jsonl`, ST04-001 Kaido (Leader): "[Activate: Main] [Once Per Turn] DON!! -7: Trash up to 1 of
/// your opponent's Life cards." The words name no end; the data takes the top one (a note for Zach's list).
#[test]
fn card_st04_001_pays_seven_don_and_trashes_the_top_life_card() {
    let mut g = base_for(["ST04-001", BUGGY]).build();
    let (lead, top) = (leader(&g, P0), ids(&g, P1, ZoneKind::Life)[0]);
    act(&mut g, Action::Activate { card: lead, choice: 0 });
    for _ in 0..7 {
        assert!(pick_any_don(&mut g), "DON!! -7: one at a time");
    }
    assert_eq!(g.don(P0).deck, 7);
    act(&mut g, Action::Button { kind: ButtonKind::V3Choice, choice: 1 });
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&top), "the top card of their Life is trashed");
    assert_eq!(ids(&g, P1, ZoneKind::Life).len(), 1);
}

// ---------------------------------------------------------------------------------------------
// The cards that follow their printed text (engine/cards/by-text.jsonl)

fn text_db() -> std::sync::Arc<optcg_cards::CardDb> {
    mixed_db(
        &[ROCKS, BUGGY, FILLER, "EB01-045", "OP07-087", "OP08-086", "P-065", "OP11-019", "OP09-014", "OP17-066", "ST14-014", "OP06-090", "ST29-008"],
        &[
            ("ZERO", vanilla("Free", 0, 1000)),
            ("BIG", vanilla("Big", 10, 8000)),
            ("WALL", blocker_card()),
            ("V3000", vanilla("Three Thousand", 1, 3000)),
        ],
    )
}

fn text_game(turn: Seat) -> Scenario {
    Scenario::new(text_db(), [ROCKS, BUGGY])
        .turn(3, turn)
        .deck(P0, &[FILLER; 12])
        .deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// `data/card_text_1.46b.jsonl`, EB01-045 Brook: "[On Play] If your opponent has a Character with a cost of 0, this
/// Character gains [Rush] during this turn." EB01-045, OP07-087 Baskerville, OP08-086 Ginrummy and P-065 Chopper say
/// "your opponent has", where the data reads both sides (entry D069, `ByTextOppCostZeroExists`): a Character of the
/// owner's at cost 0 alone is not enough, one of the opponent's is. No Character is printed with cost 0, so the cards
/// here are made up.
#[test]
fn the_four_cards_that_say_your_opponent_has_a_cost_zero_character_look_at_the_opponents_side_only() {
    for (own, theirs, rush) in [(&["ZERO"][..], &[][..], false), (&[][..], &["ZERO"][..], true), (&["ZERO"][..], &["ZERO"][..], true), (&[][..], &[][..], false)] {
        let mut g = text_game(P0).hand(P0, &["EB01-045"]).field(P0, own).field(P1, theirs).build();
        play(&mut g, "EB01-045");
        let brook = uid(&g, P0, ZoneKind::Characters, "EB01-045");
        assert_eq!(!g.attack_targets(brook).is_empty(), rush, "Brook, own {own:?} theirs {theirs:?}");
    }
    for (own, theirs, plus) in [(&["ZERO"][..], &[][..], 0), (&[][..], &["ZERO"][..], 3000)] {
        let g = text_game(P0).field(P0, &[&["OP07-087"], own].concat()).field(P1, theirs).build();
        assert_eq!(g.power(uid(&g, P0, ZoneKind::Characters, "OP07-087")), 3000 + plus, "Baskerville, own {own:?} theirs {theirs:?}");
    }
    for (own, theirs, drew) in [(&["ZERO"][..], &[][..], false), (&[][..], &["ZERO"][..], true)] {
        let mut g = text_game(P0).hand(P0, &["OP08-086"]).field(P0, own).field(P1, theirs).build();
        play(&mut g, "OP08-086");
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), if drew { 2 } else { 0 }, "Ginrummy, own {own:?} theirs {theirs:?}");
    }
    for (own, theirs, plus) in [(&["ZERO"][..], &[][..], 0), (&[][..], &["ZERO"][..], 2000)] {
        let mut g = text_game(P0).field(P0, &[&["P-065"], own].concat()).field(P1, theirs).build();
        let chopper = uid(&g, P0, ZoneKind::Characters, "P-065");
        attack_up_to_block(&mut g, chopper);
        assert_eq!(g.power(chopper), 4000 + plus, "Chopper, own {own:?} theirs {theirs:?}");
    }
}

/// ST06-004, ST08-009 and P-143 say "there is a Character with a cost of 0": both sides count (they keep the data's
/// `CostZeroExists`), the opponent's or the owner's, and the card itself.
#[test]
fn a_card_that_says_there_is_a_cost_zero_character_counts_both_sides() {
    let db = mixed_db(&[ROCKS, BUGGY, FILLER, "ST06-004"], &[("ZERO", vanilla("Free", 0, 1000))]);
    for (own, theirs, double) in [(&[][..], &[][..], false), (&["ZERO"][..], &[][..], true), (&[][..], &["ZERO"][..], true)] {
        let mut g = Scenario::new(db.clone(), [ROCKS, BUGGY]).turn(3, P0).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
            .life(P0, &[FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
            .field(P0, &[&["ST06-004"], own].concat()).field(P1, theirs).build();
        let smoker = uid(&g, P0, ZoneKind::Characters, "ST06-004");
        give(&mut g, smoker);
        assert_eq!(optcg_core::keywords::has_double_attack(&g, smoker), double, "own {own:?} theirs {theirs:?}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP11-019 Clay Web: "[Counter] Up to 1 of your Leader or Character cards gains +2000
/// power during this battle. Then, if your opponent has a Character with 6000 power or more, up to 1 of your Leader or
/// Character cards gains +1000 power during this turn." The data lets the first step choose either side's cards too
/// (`FriendlyOnly` missing); the words say "your": the opponent's Leader and Characters are not offered (D068).
#[test]
fn card_op11_019_gives_the_battle_bonus_to_own_cards_only() {
    let mut g = text_game(P1).hand(P0, &["OP11-019"]).field(P0, &[FILLER]).field(P1, &[FILLER]).build();
    let (attacker, target) = (leader(&g, P1), leader(&g, P0));
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(target));
    press(&mut g, ButtonKind::NoBlocker);
    let event = uid(&g, P0, ZoneKind::Hand, "OP11-019");
    act(&mut g, Action::Pick(event));
    let asked = picks(&g);
    let (mine, theirs) = ([leader(&g, P0), uid(&g, P0, ZoneKind::Characters, FILLER)], [leader(&g, P1), uid(&g, P1, ZoneKind::Characters, FILLER)]);
    assert!(mine.iter().all(|u| asked.contains(u)), "own Leader and Character: {asked:?}");
    assert!(theirs.iter().all(|u| !asked.contains(u)), "the opponent's are not");
}

/// `data/card_text_checks.jsonl`, OP09-014 Limejuice: "[On Play] Your opponent cannot activate up to 1 [Blocker]
/// Character that has 4000 power or less during this turn." The data lets any Character of 4000 or less be chosen; the
/// words want one with [Blocker] (D068, `HasBlocker`, the live reading with the gifts and `LoseBlocker` counted).
#[test]
fn card_op09_014_takes_only_a_blocker_character_of_four_thousand_or_less() {
    let mut g = text_game(P0).hand(P0, &["OP09-014"]).field(P1, &["WALL", FILLER, "V3000"]).build();
    play(&mut g, "OP09-014");
    let (wall, plain) = (uid(&g, P1, ZoneKind::Characters, "WALL"), uid(&g, P1, ZoneKind::Characters, FILLER));
    assert!(picks(&g).contains(&wall), "a Blocker of 3000");
    assert!(!picks(&g).contains(&plain), "a Character without [Blocker]");
    act(&mut g, Action::Pick(wall));
    assert!(g.card(wall).lose_blocker);
}

/// `data/card_text_1.46b.jsonl`, OP17-066 Kurozumi Orochi: "[On Play] DON!! -1: If you have a Character with a cost of
/// 10 or more, draw 2 cards and trash 1 card from your hand." "You have" counts the owner's own Characters only, where
/// the data reads both sides (D069; the errata of OP16-081 Otama changed the one into the other). A Character of the
/// opponent's at cost 10 is not enough.
#[test]
fn card_op17_066_needs_an_own_character_of_cost_ten() {
    for (own, theirs, drew) in [(&[][..], &["BIG"][..], false), (&["BIG"][..], &[][..], true)] {
        let mut g = text_game(P0).hand(P0, &["OP17-066"]).field(P0, own).field(P1, theirs).build();
        play(&mut g, "OP17-066");
        assert!(pick_any_don(&mut g), "DON!! -1");
        assert_eq!(!ids(&g, P0, ZoneKind::Hand).is_empty(), drew, "own {own:?} theirs {theirs:?}");
    }
}

/// `data/card_text_checks.jsonl`, ST14-014 Gum-Gum Giant Rifle: "[Counter] If there is a Character with a cost of 8 or
/// more, up to 1 of your Leader or Character cards gains +3000 power during this battle." "There is" counts both
/// sides, where the data counts the owner's only (D069).
#[test]
fn card_st14_014_counts_both_sides_for_a_character_of_cost_eight() {
    for (own, theirs, asked) in [(&[][..], &[][..], false), (&["BIG"][..], &[][..], true), (&[][..], &["BIG"][..], true)] {
        let mut g = text_game(P1).hand(P0, &["ST14-014"]).field(P0, own).field(P1, theirs).build();
        let (attacker, target) = (leader(&g, P1), leader(&g, P0));
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(target));
        press(&mut g, ButtonKind::NoBlocker);
        let event = uid(&g, P0, ZoneKind::Hand, "ST14-014");
        act(&mut g, Action::Pick(event));
        assert_eq!(picks(&g).contains(&leader(&g, P0)), asked, "own {own:?} theirs {theirs:?}");
    }
}

/// `data/card_text_1.46b.jsonl`, OP06-090 Dr. Hogback: "[On Play] You may return 2 cards from your trash to the bottom
/// of your deck in any order: Add up to 1 {Thriller Bark Pirates} type card other than [Dr. Hogback] from your trash to
/// your hand." A price that can't be paid in full can't be paid (CR 8-3-1-3): with one card in the trash nothing
/// moves, where the data's first half would put it at the bottom and end there (entry D069); with two the price is
/// paid.
#[test]
fn card_op06_090_does_not_move_a_card_when_the_price_of_two_cannot_be_paid() {
    for (trash, moved) in [(0usize, false), (1, false), (2, true)] {
        let mut g = text_game(P0).hand(P0, &["OP06-090"]).trash(P0, &vec![FILLER; trash]).build();
        let before = g.zone(P0, ZoneKind::Deck).len();
        play(&mut g, "OP06-090");
        if has_button(&g, ButtonKind::UseV3OnPlay) {
            press(&mut g, ButtonKind::UseV3OnPlay);
        }
        while !g.decision().options.contains(&Action::EndTurn) && g.decision().actor == P0 && g.decision().options.iter().any(|a| matches!(a, Action::Pick(_))) {
            let a = g.decision().options.iter().copied().find(|a| matches!(a, Action::Pick(_))).unwrap();
            act(&mut g, a);
        }
        assert_eq!(g.zone(P0, ZoneKind::Deck).len() > before, moved, "{trash} cards in the trash: {} -> {}", before, g.zone(P0, ZoneKind::Deck).len());
    }
}

// ---------------------------------------------------------------------------------------------
// proc.PowerXOrMore, and the two circles of check 3

/// `data/card_text_1.46b.jsonl`, OP18-004 Karoo: "Apply each of the following effects based on this Character's
/// power: If it has 5000 power or more, this Character gains [Rush]. If it has 6000 power or more, [Banish]. If it has
/// 7000 power or more, [Unblockable]." OP14-004 Cavendish and OP06-002 Inazuma carry one such passive each. The passives
/// read the power of their own card, which reads its passives: `Game::power` asks the sim's way (the setting first,
/// 13542), or the first read of any of them never ends.
#[test]
fn karoo_cavendish_and_inazuma_read_their_own_power_at_the_borders_in_both_turns() {
    for (don, rush, banish, unblockable) in [(0, false, false, false), (1, true, false, false), (2, true, true, false), (3, true, true, true)] {
        let mut g = base().field(P0, &["OP18-004"]).build();
        let karoo = uid(&g, P0, ZoneKind::Characters, "OP18-004");
        (0..don).for_each(|_| give(&mut g, karoo));
        assert_eq!(g.power(karoo), 4000 + 1000 * don);
        assert_eq!((has_rush(&g, karoo), has_banish(&g, karoo), optcg_core::keywords::unblockable(&g, karoo)), (rush, banish, unblockable), "{don} DON!! in its owner's turn");
        end_turn(&mut g);
        assert_eq!(g.power(karoo), 4000, "in the opponent's turn the DON!! give no power");
        assert_eq!((has_rush(&g, karoo), has_banish(&g, karoo), optcg_core::keywords::unblockable(&g, karoo)), (false, false, false));
    }
    for (don, rush) in [(2, false), (3, true), (4, true)] {
        let mut g = base().field(P0, &["OP14-004"]).build();
        let cavendish = uid(&g, P0, ZoneKind::Characters, "OP14-004");
        (0..don).for_each(|_| give(&mut g, cavendish));
        assert_eq!((g.power(cavendish), has_rush(&g, cavendish)), (2000 + 1000 * don, rush), "Cavendish, {don} DON!!");
    }
    for (don, banish) in [(1, false), (2, true)] {
        let mut g = base().field(P0, &["OP06-002"]).build();
        let inazuma = uid(&g, P0, ZoneKind::Characters, "OP06-002");
        (0..don).for_each(|_| give(&mut g, inazuma));
        assert_eq!((g.power(inazuma), has_banish(&g, inazuma)), (5000 + 1000 * don, banish), "Inazuma, {don} DON!!");
    }
}

/// A hand cost that reads a power (OP17-005 Newgate's shape, none typed yet), a power that reads a cost (P-147, OP07-087:
/// "if there is a Character with a cost of 8 or more, +2000") on the same card on the field: `Game::cost` asks the place
/// before the condition (`GetCardV3CostChanges` 28739), so the hand passive isn't read for a card on the field, and `power`
/// asks for the setting first. Read in either order the circle of cost, power, cost does not come round.
#[test]
fn a_hand_cost_that_reads_a_power_does_not_come_round_with_a_power_that_reads_a_cost() {
    let a = serde_json::json!({ "cardType": 1, "characterName": "Circle", "cardCost": 4, "cardPower": 1000, "actionV3s": [
        { "proc": { "Passive": true, "PowerXOrMore": 1000 }, "steps": [{ "details": {}, "target": [], "effect": { "HandCostChange": -1 } }] },
        { "proc": { "Passive": true, "CostZeroOrXOrMoreExists": 8 }, "steps": [{ "details": {}, "target": [], "effect": { "PassivePowerChange": 2000 } }] }
    ] });
    let db = mixed_db(&[ROCKS, BUGGY, FILLER], &[("CIRCLE", a), ("BIG", vanilla("Big", 10, 8000))]);
    let build = |field: &[&str], hand: &[&str]| {
        Scenario::new(db.clone(), [ROCKS, BUGGY]).turn(3, P0).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12]).life(P0, &[FILLER, FILLER])
            .life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0).field(P0, field).hand(P0, hand).build()
    };
    let g = build(&["CIRCLE"], &[]);
    let c = uid(&g, P0, ZoneKind::Characters, "CIRCLE");
    assert_eq!((g.power(c), g.cost(c)), (1000, 4), "alone on the field, without a cost of 8 anywhere");
    let g = build(&["CIRCLE", "BIG"], &[]);
    let c = uid(&g, P0, ZoneKind::Characters, "CIRCLE");
    assert_eq!((g.power(c), g.cost(c)), (3000, 4), "beside a cost of 10: +2000, and its cost is the printed one on the field");
    let g = build(&[], &["CIRCLE"]);
    let c = uid(&g, P0, ZoneKind::Hand, "CIRCLE");
    assert_eq!(g.cost(c), 3, "in the hand its cost reads its power (printed, off the field): 1000 or more, so -1");
}

// ---------------------------------------------------------------------------------------------
// proc.CostZeroOrXOrMoreExists

fn cost_db() -> std::sync::Arc<optcg_cards::CardDb> {
    mixed_db(
        &[ROCKS, BUGGY, FILLER, "P-147", "P-148", "OP14-090", "OP14-094", "EB03-046"],
        &[("ZERO", vanilla("Free", 0, 1000)), ("BIG", vanilla("Big", 10, 8000)), ("SEVEN", vanilla("Seven", 7, 7000))],
    )
}

fn cost_game() -> Scenario {
    Scenario::new(cost_db(), [ROCKS, BUGGY]).turn(3, P0).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
        .life(P0, &[FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
}

/// `data/card_text_checks.jsonl`, P-147 Miss Valentine: "If there is a Character with a cost of 0 or with a cost of 8
/// or more, this Character gains +2000 power." Both sides, the card itself too; 7 is not enough (sim 2851, 3658).
#[test]
fn card_p_147_gains_power_beside_a_character_of_cost_zero_or_eight_or_more() {
    for (own, theirs, plus) in [(&[][..], &[][..], 0), (&["SEVEN"][..], &[][..], 0), (&["BIG"][..], &[][..], 2000), (&[][..], &["ZERO"][..], 2000), (&["ZERO"][..], &["BIG"][..], 2000)] {
        let g = cost_game().field(P0, &[&["P-147"], own].concat()).field(P1, theirs).build();
        assert_eq!(g.power(uid(&g, P0, ZoneKind::Characters, "P-147")), 3000 + plus, "own {own:?} theirs {theirs:?}");
    }
}

/// `data/card_text_checks.jsonl`, P-148 Mr.3: "[Activate: Main] [Once Per Turn] If there is a Character with a cost of 0
/// or with a cost of 8 or more, give up to 1 rested DON!! card to your Leader or 1 of your Characters." Not offered
/// without such a Character (the proc's condition); and OP14-090 Mr.1: "If there is a Character with a cost of 0 or
/// with a cost of 8 or more, this Character can attack Characters on the turn in which it is played."
#[test]
fn cards_p_148_and_op14_090_read_a_cost_of_zero_or_eight_on_either_side() {
    for (theirs, on) in [(&[][..], false), (&["BIG"][..], true), (&["SEVEN"][..], false), (&["ZERO"][..], true)] {
        let g = cost_game().field(P0, &["P-148", "OP14-090"]).field(P1, theirs).build();
        let (mr3, mr1) = (uid(&g, P0, ZoneKind::Characters, "P-148"), uid(&g, P0, ZoneKind::Characters, "OP14-090"));
        assert_eq!(activatable(&g, mr3, 1), on, "P-148 against {theirs:?}");
        assert_eq!(optcg_core::keywords::has_rush_characters(&g, mr1), on, "OP14-090 against {theirs:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// details.FacedownLife and ST29-008

/// `data/card_text_1.46b.jsonl`, P-106 Monkey D. Luffy: "[End of Your Turn] You may turn 1 card from the top of your Life
/// cards face-up: Set up to 1 of your {Egghead} type Characters as active." The step asks for a face-down top card (sim
/// 4115: counted from the top down to the first face-up one): with the top card up it isn't asked, a face-up card
/// under a face-down one doesn't count.
#[test]
fn card_p_106_is_asked_at_the_end_of_the_turn_only_with_a_face_down_top_card() {
    for (up, asked) in [(None, true), (Some(0), false), (Some(1), true)] {
        let mut g = base().field(P0, &["P-106"]).life(P0, &[FILLER, FILLER]).build();
        if let Some(i) = up {
            g = base().field(P0, &["P-106"]).life(P0, &[FILLER, FILLER]).life_face_up(P0, &[i]).build();
        }
        end_turn(&mut g);
        assert_eq!(has_button(&g, ButtonKind::UseV3OnPlay), asked, "face up: {up:?}");
    }
}

fn egg() -> serde_json::Value {
    serde_json::json!({ "cardType": 1, "characterName": "Egg", "cardCost": 1, "cardPower": 1000, "cardCategories": [127] })
}

fn koall() -> serde_json::Value {
    serde_json::json!({ "cardType": 1, "characterName": "K.O. All", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [{ "details": {}, "target": [{ "AutoAllMatchingTargets": true, "DeployedCharacter": true, "EnemyOnly": true }],
            "effect": { "KOCard": true } }] }
    ] })
}

/// `data/card_text_1.46b.jsonl`, ST29-008 Nami: "If your {Egghead} type Character would be K.O.'d by your opponent's
/// effect, you may turn 1 card from the top of your Life cards face-up instead." One card for itself and every
/// {Egghead} ally: K.O.'d together with another one by one effect it is asked once and one card is flipped; with the top
/// card up it isn't asked (the price can't be paid, D039) and both go.
#[test]
fn card_st29_008_flips_one_life_card_for_every_egghead_that_would_be_ko_d_together() {
    let db = mixed_db(&[ROCKS, BUGGY, FILLER, "ST29-008"], &[("EGG", egg()), ("KOALL", koall())]);
    for (top_up, asked) in [(false, true), (true, false)] {
        let mut b = Scenario::new(db.clone(), [ROCKS, BUGGY]).turn(3, P1).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
            .life(P0, &[FILLER, FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
            .hand(P1, &["KOALL"]).field(P0, &["ST29-008", "EGG"]);
        if top_up {
            b = b.life_face_up(P0, &[0]);
        }
        let mut g = b.build();
        let (nami, egg) = (uid(&g, P0, ZoneKind::Characters, "ST29-008"), uid(&g, P0, ZoneKind::Characters, "EGG"));
        let ko = uid(&g, P1, ZoneKind::Hand, "KOALL");
        act(&mut g, Action::Deploy(ko));
        assert_eq!(g.decision().actor == P0, asked, "top card up: {top_up}");
        if asked {
            press_offered(&mut g, ButtonKind::UseV3OnPlay);
            let (kept_nami, kept_egg) = (g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == nami), g.zone(P0, ZoneKind::Characters).iter().any(|&(u, _)| u == egg));
            let up = ids(&g, P0, ZoneKind::Life).iter().filter(|&&u| g.card(u).face_up).count();
            assert!(kept_nami && kept_egg, "both are saved by the one flip");
            assert_eq!(up, 1, "one flip");
        } else {
            assert!(g.zone(P0, ZoneKind::Characters).is_empty(), "both K.O.'d");
        }
    }
}

/// A Character that rests itself as the price of its own [Activate: Main] becomes rested (the sim calls
/// `QueueUpYouRestedCharacterActions` after `RestSelf` of a Character, 1306): its [On Rest] waits.
#[test]
fn a_character_that_rests_itself_for_its_own_ability_starts_its_on_rest() {
    let both = serde_json::json!({ "cardType": 1, "characterName": "Self Rester", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnRest": true, "YourTurn": true }, "steps": [{ "details": {}, "target": [], "effect": { "DrawCards": 1 } }] },
        { "proc": { "ActivateMain": true, "Active": true }, "steps": [
            { "details": {}, "target": [], "effect": { "RestSelf": true } },
            { "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }
    ] });
    let db = mixed_db(&[ROCKS, BUGGY, FILLER], &[("SELFREST", both)]);
    let mut g = Scenario::new(db, [ROCKS, BUGGY]).turn(3, P0).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12]).life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0).field(P0, &["SELFREST"]).build();
    let card = uid(&g, P0, ZoneKind::Characters, "SELFREST");
    act(&mut g, Action::Activate { card, choice: 1 });
    while g.decision().options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay | ButtonKind::Cancel, .. }) || matches!(a, Action::Pick(u) if *u >= optcg_core::effects::ORDER_BASE)) {
        let a = g.decision().options.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }) || matches!(a, Action::Pick(_))).unwrap();
        act(&mut g, a);
    }
    assert!(g.card(card).rested);
    assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), 2, "the [On Rest] drew 1 and the ability drew 1");
}

// ---------------------------------------------------------------------------------------------
// The edges of the replacements: battle, an empty hand

/// OP16-033 Morley's replacement is "if this Character would be K.O.'d" (PreKO): a battle too. OP15-035 Laboon's is "removed
/// from the field by your opponent's effect": never a battle, never one's own effect.
#[test]
fn morley_is_asked_in_battle_and_laboon_is_not() {
    for (replacer, asked) in [("OP16-033", true), ("OP15-035", false)] {
        let mut g = Scenario::new(rest_two_db(), [ROCKS, BUGGY]).turn(3, P1).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
            .life(P0, &[FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 5, 5, 0).don(P1, 10, 0, 0)
            .rested_field(P0, &[replacer, "V7000"]).field(P1, &["V7000"]).build();
        // P1's Character attacks the rested one of P0's; the attacker is stronger (7000 against 5000 or 2000).
        let (attacker, target) = (uid(&g, P1, ZoneKind::Characters, "V7000"), uid(&g, P0, ZoneKind::Characters, replacer));
        act(&mut g, Action::Attack(attacker));
        act(&mut g, Action::Pick(target));
        press(&mut g, ButtonKind::NoBlocker);
        press(&mut g, ButtonKind::ResolveAttack);
        assert_eq!(g.decision().actor == P0 && g.decision().options.iter().any(|a| matches!(a, Action::PickDon(_) | Action::Pick(_))), asked, "{replacer}");
    }
}

/// OP15-090 Perona: "you may trash 1 card from your hand instead": with an empty hand the replacement can't be paid and
/// isn't asked; with one card, any card pays.
#[test]
fn perona_is_asked_only_with_a_card_in_the_hand_and_any_card_pays() {
    for (hand, asked) in [(0usize, false), (1, true)] {
        let db = removal_db(&["OP15-090"]);
        let mut g = Scenario::new(db, [ROCKS, BUGGY]).turn(3, P1).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
            .life(P0, &[FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0)
            .hand(P1, &[T_BONE]).hand(P0, &vec![FILLER; hand]).field(P0, &["OP15-090", "V7000"]).build();
        let victim = uid(&g, P0, ZoneKind::Characters, "V7000");
        opponent_kos(&mut g, victim);
        assert_eq!(g.decision().actor == P0, asked, "{hand} cards in the hand");
    }
}

// ---------------------------------------------------------------------------------------------
// Hidden cards

/// `data/card_text_1.46b.jsonl`, OP08-106 Nami: "You may trash 1 card with a [Trigger] from your hand". The question comes
/// whatever the hand holds (it can't tell the opponent whether the hand has a card with a [Trigger]): the opponent's view
/// is the same with a [Trigger] card in the hand as with another until the answer.
#[test]
fn card_op08_106_asks_the_same_whatever_the_hand_holds() {
    // The same cards in both games, only which of them is in the hand and which is in the deck differs.
    let mut views = Vec::new();
    for (hand, deck) in [(["OP08-106", "OP08-106"], vec![FILLER; 12]), (["OP08-106", FILLER], [vec![FILLER; 11], vec!["OP08-106"]].concat())] {
        let mut g = base().deck(P0, &deck).hand(P0, &hand).field(P1, &[FILLER]).build();
        play(&mut g, "OP08-106");
        assert!(g.decision().actor == P0, "the owner is asked, with {hand:?} in the hand");
        views.push(g.view(P1));
    }
    assert_eq!(views[0], views[1], "the opponent sees the same until the answer");
}

/// `details.FacedownLife` on its own (the nine cards that have it also turn a card up, whose price the older check reads
/// already): a made-up [On Play] "If the top of your Life cards is face down, draw 1 card" with the step's own
/// condition. The count goes from the top down to the first face-up card (sim 4115): a face-up card below a face-down one
/// doesn't count, one on top does.
#[test]
fn a_facedown_life_condition_of_a_step_alone_reads_the_top_of_the_life_cards() {
    let card = serde_json::json!({ "cardType": 1, "characterName": "Face Down", "cardCost": 1, "cardPower": 1000, "actionV3s": [
        { "proc": { "OnPlay": true }, "steps": [
            { "details": { "Required": true, "FacedownLife": 1 }, "target": [], "effect": {} },
            { "details": {}, "target": [], "effect": { "DrawCards": 1 } }] }
    ] });
    let db = mixed_db(&[ROCKS, BUGGY, FILLER], &[("FD", card)]);
    for (up, drew) in [(None, true), (Some(0usize), false), (Some(1), true)] {
        let mut b = Scenario::new(db.clone(), [ROCKS, BUGGY]).turn(3, P0).deck(P0, &[FILLER; 12]).deck(P1, &[FILLER; 12])
            .life(P0, &[FILLER, FILLER, FILLER]).life(P1, &[FILLER, FILLER]).don(P0, 10, 0, 0).don(P1, 10, 0, 0).hand(P0, &["FD"]);
        if let Some(i) = up {
            b = b.life_face_up(P0, &[i]);
        }
        let mut g = b.build();
        play(&mut g, "FD");
        assert_eq!(ids(&g, P0, ZoneKind::Hand).len(), usize::from(drew), "face-up card at {up:?}");
    }
}
