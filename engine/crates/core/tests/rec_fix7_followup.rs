//! Follow-up of rec-fix 7: OP08-045 Thatch and P-115 Boa Hancock.

use optcg_cards::testing::set_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const THATCH: &str = "OP08-045";
const HAKUBA: &str = "OP05-087";

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn base() -> Scenario {
    let deck = [FILLER; 12];
    Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
    g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
}

/// Thatch's owner is asked "use the replacement?" (his own prompt), or not.
fn asks_thatchs_owner(g: &Game) -> bool {
    g.decision().actor == P1 && g.decision().options.iter().any(|o| matches!(o, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }))
}

/// Answers every question with its first non-Cancel option until the game waits for a move of the turn player or ends the effect.
fn settle(g: &mut Game) {
    let mut n = 0;
    while n < 12 && g.effect().is_some() {
        n += 1;
        let o = g.decision().options.clone();
        let a = o.iter().copied().find(|a| !matches!(a, Action::Button { kind: ButtonKind::Cancel, .. })).unwrap_or(o[0]);
        act(g, a);
    }
}

/// (a) Zach, 2026-12-24: "No, opponent only." His own effect K.O.s Thatch (Hakuba's price): a normal K.O., no
/// replacement, no draw.
#[test]
fn thatch_is_k_od_for_good_by_an_effect_of_his_own_owner() {
    let mut g = base().turn(3, P1).field(P1, &[HAKUBA, THATCH]).build();
    let (hakuba, thatch) = (uid(&g, P1, ZoneKind::Characters, HAKUBA), uid(&g, P1, ZoneKind::Characters, THATCH));
    let hand = ids(&g, P1, ZoneKind::Hand).len();
    act(&mut g, Action::AttachDon(hakuba));
    act(&mut g, Action::Attack(hakuba));
    let leader = ids(&g, P0, ZoneKind::Leader)[0];
    act(&mut g, Action::Pick(leader));
    let mut seen = false;
    let mut n = 0;
    while g.effect().is_some() && n < 12 {
        n += 1;
        seen |= asks_thatchs_owner(&g);
        let o = g.decision().options.clone();
        let a = if o.contains(&Action::Pick(thatch)) { Action::Pick(thatch) } else { o.iter().copied().find(|a| !matches!(a, Action::Button { kind: ButtonKind::Cancel, .. })).unwrap_or(o[0]) };
        act(&mut g, a);
    }
    assert!(!seen, "Thatch's replacement is not asked against his owner's own effect");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&thatch), "K.O.'d");
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand, "nothing was drawn");
}

/// (b) The opponent's effect removes him: replaced, he is trashed and the owner draws 1 (and is asked).
#[test]
fn thatch_is_replaced_against_an_effect_of_the_opponent() {
    let mut g = base().turn(3, P0).hand(P0, &["OP11-116"]).field(P1, &[THATCH]).life(P1, &[FILLER]).build();
    let (event, thatch) = (uid(&g, P0, ZoneKind::Hand, "OP11-116"), uid(&g, P1, ZoneKind::Characters, THATCH));
    let hand = ids(&g, P1, ZoneKind::Hand).len();
    act(&mut g, Action::Activate { card: event, choice: 0 });
    act(&mut g, Action::Pick(thatch));
    let mut asked = false;
    for _ in 0..12 {
        if g.effect().is_none() && g.decision().actor != P1 {
            break;
        }
        asked |= asks_thatchs_owner(&g);
        let o = g.decision().options.clone();
        let yes = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. })).unwrap_or(o[0]);
        act(&mut g, yes);
    }
    assert!(asked, "Thatch's owner is asked");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&thatch));
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + 1, "and drew 1");
}

/// (c) A K.O. in battle is replaced too (the sim's reading: `QueueUpPreKOAction` with `OnlyOppActions`, combat included).
#[test]
fn thatch_is_replaced_when_a_battle_would_k_o_him() {
    let mut g = base().turn(3, P0).field(P0, &[HAKUBA]).rested_field(P1, &[THATCH]).build();
    let (hakuba, thatch) = (uid(&g, P0, ZoneKind::Characters, HAKUBA), uid(&g, P1, ZoneKind::Characters, THATCH));
    let hand = ids(&g, P1, ZoneKind::Hand).len();
    act(&mut g, Action::Attack(hakuba));
    act(&mut g, Action::Pick(thatch));
    let mut asked = false;
    let mut n = 0;
    while n < 14 && !ids(&g, P1, ZoneKind::Trash).contains(&thatch) {
        n += 1;
        asked |= asks_thatchs_owner(&g);
        let o = g.decision().options.clone();
        let a = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }))
            .or_else(|| o.iter().copied().find(|a| matches!(a, Action::Pick(_) | Action::Button { kind: ButtonKind::NoBlocker | ButtonKind::ResolveAttack, .. })))
            .unwrap_or(o[0]);
        act(&mut g, a);
    }
    assert!(asked, "the owner is asked about Thatch's replacement in battle");
    assert!(ids(&g, P1, ZoneKind::Trash).contains(&thatch));
    assert_eq!(ids(&g, P1, ZoneKind::Hand).len(), hand + 1, "and drew 1");
    settle(&mut g);
}

/// P-115 Boa Hancock: "[Trigger] Play up to 1 yellow Character card with 5000 power or less and a [Trigger] from your
/// hand." The sim's data has no colour; the print is clear, so the print wins (by-text line `OnlyColors` [5], yellow).
#[test]
fn p_115_plays_only_a_yellow_character_with_a_trigger() {
    let mut g = base()
        .turn(3, P0)
        .field(P0, &[HAKUBA])
        .life(P1, &["P-115", FILLER])
        .hand(P1, &["ST03-010", "EB02-055"])
        .build();
    let hakuba = uid(&g, P0, ZoneKind::Characters, HAKUBA);
    let (blue, yellow) = (uid(&g, P1, ZoneKind::Hand, "ST03-010"), uid(&g, P1, ZoneKind::Hand, "EB02-055"));
    let leader = ids(&g, P1, ZoneKind::Leader)[0];
    act(&mut g, Action::Attack(hakuba));
    act(&mut g, Action::Pick(leader));
    for _ in 0..8 {
        let o = g.decision().options.clone();
        if o.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::Trigger, .. })) {
            break;
        }
        let a = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::NoBlocker | ButtonKind::ResolveAttack, .. })).unwrap_or(o[0]);
        act(&mut g, a);
    }
    let o = g.decision().options.clone();
    let trigger = o.iter().copied().find(|a| matches!(a, Action::Button { kind: ButtonKind::Trigger, .. })).expect("the Trigger is offered");
    act(&mut g, trigger);
    let picks: Vec<Uid> = g.decision().options.iter().filter_map(|a| if let Action::Pick(u) = a { Some(*u) } else { None }).collect();
    assert!(picks.contains(&yellow), "a yellow Character with a [Trigger] is offered: {picks:?}");
    assert!(!picks.contains(&blue), "a non-yellow one is not: {picks:?}");
}

/// The reviewer's Kaido probes (rec-fix 7 follow-up review, `A/rv7b`), kept as tests: an unpayable replacement plays
/// as no replacement (CR 8-1-3-4-5; OP16-018, OP17-045), and Thatch under a K.O. effect of Kaido and Linlin.
mod kaido_probes {
    use optcg_cards::testing::set_db;
    use optcg_core::actions::{Action, ButtonKind};
    use optcg_core::testing::{Scenario, uid};
    use optcg_core::{Game, Seat, Uid, ZoneKind};

    const P0: Seat = Seat::P0;
    const P1: Seat = Seat::P1;
    const FILLER: &str = "OP02-060";
    const KAIDO: &str = "OP08-119";
    const MR8: &str = "OP18-054";
    const THATCH: &str = "OP08-045";
    const LIFE: &str = "OP05-087";

    fn act(g: &mut Game, a: Action) {
        g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
    }

    fn ids(g: &Game, seat: Seat, z: ZoneKind) -> Vec<Uid> {
        g.zone(seat, z).into_iter().map(|(u, _)| u).collect()
    }

    fn names(g: &Game, seat: Seat, z: ZoneKind, db: &optcg_cards::CardDb) -> Vec<String> {
        g.zone(seat, z).into_iter().map(|(_, c)| db.def(c).id.clone()).collect()
    }

    fn choose(o: &[Action]) -> Action {
        let is = |k: ButtonKind| move |a: &&Action| matches!(a, Action::Button { kind, .. } if *kind == k);
        o.iter()
            .find(is(ButtonKind::UseV3OnPlay))
            .or_else(|| o.iter().find(|a| matches!(a, Action::Button { kind: ButtonKind::V3Choice, choice: 1 })))
            .or_else(|| o.iter().find(is(ButtonKind::NoBlocker)))
            .or_else(|| o.iter().find(is(ButtonKind::ResolveAttack)))
            .or_else(|| o.iter().find(|a| !matches!(a, Action::Button { kind: ButtonKind::Cancel, .. } | Action::EndTurn)))
            .copied()
            .unwrap_or(o[0])
    }

    struct Run {
        /// At the first decision with Kaido's effect past its K.O. step: whether the K.O.'d card is still on the field.
        on_field_at_step_2: Option<bool>,
        p0_asked_use: bool,
        p1_asked_use: bool,
        g: Game,
    }

    /// P0's OP08-119 Kaido & Linlin attacks P1's Leader and uses "DON!! -10: K.O. all Characters other than this
    /// Character. Then, add up to 1 card ... and trash up to 1 card from the top of your opponent's Life cards."
    fn kaido(p0_field: &[&str], p1_field: &[&str], p1_hand: &[&str], victim: (Seat, &str)) -> Run {
        let deck = [FILLER; 12];
        let mut field0 = vec![KAIDO];
        field0.extend_from_slice(p0_field);
        let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
            .deck(P0, &deck)
            .deck(P1, &deck)
            .life(P0, &[FILLER, FILLER])
            .life(P1, &[LIFE, LIFE, LIFE])
            .don(P0, 10, 0, 0)
            .don(P1, 10, 0, 0)
            .hand(P1, p1_hand)
            .turn(3, P0)
            .field(P0, &field0)
            .field(P1, p1_field)
            .build();
        let k = uid(&g, P0, ZoneKind::Characters, KAIDO);
        let victim = uid(&g, victim.0, ZoneKind::Characters, victim.1);
        act(&mut g, Action::Attack(k));
        let leader = ids(&g, P1, ZoneKind::Leader)[0];
        act(&mut g, Action::Pick(leader));
        let mut run = Run { on_field_at_step_2: None, p0_asked_use: false, p1_asked_use: false, g };
        for _ in 0..80 {
            let g = &mut run.g;
            if let Some(e) = g.effect()
                && e.card == k
                && e.step >= 2
                && run.on_field_at_step_2.is_none()
            {
                run.on_field_at_step_2 = Some(g.zone(victim_seat(g, victim), ZoneKind::Characters).iter().any(|(u, _)| *u == victim));
            }
            let d = g.decision().clone();
            if g.effect().is_none() && d.options.contains(&Action::EndTurn) {
                break;
            }
            if d.options.iter().any(|a| matches!(a, Action::Button { kind: ButtonKind::UseV3OnPlay, .. }))
                && g.effect().is_some_and(|e| e.card != k)
            {
                if d.actor == P0 {
                    run.p0_asked_use = true;
                } else {
                    run.p1_asked_use = true;
                }
            }
            act(g, choose(&d.options));
        }
        run
    }

    fn victim_seat(_g: &Game, u: Uid) -> Seat {
        if u > 0 { P0 } else { P1 }
    }

    /// CR 8-1-3-4-5 (and the OP16-018 Rockstar and OP17-045 Kyo answers): a replacement that can't be carried out
    /// can't be applied, so the game goes as with no replacement. The same Kaido K.O., once of a Character no
    /// replacement covers (Mohji) and once of OP18-054 Mr. 8, whose own "trash 1 card from your hand instead"
    /// covers it with an empty hand. In both the K.O. happens at its own step (CR 10-2-1-2, 2-8-3): the card is in the
    /// trash at Kaido's step 2, and so before the Life card Kaido trashes at step 6.
    #[test]
    fn an_unpayable_replacement_plays_like_no_replacement() {
        let db = set_db("1.46b");
        let plain = kaido(&[], &[FILLER], &[], (P1, FILLER));
        let unpaid = kaido(&[], &[MR8], &[], (P1, MR8));
        let order = |r: &Run, victim: &str| {
            let t = names(&r.g, P1, ZoneKind::Trash, &db);
            (t.iter().position(|c| c == victim), t.iter().position(|c| c == LIFE), t)
        };
        let (pv, pl, pt) = order(&plain, FILLER);
        let (uv, ul, ut) = order(&unpaid, MR8);
        assert!(!unpaid.p1_asked_use, "no replacement is offered with an empty hand");
        assert_eq!(
            (plain.on_field_at_step_2, unpaid.on_field_at_step_2),
            (Some(false), Some(false)),
            "the K.O.'d card is off the field at Kaido's step 2, with and without the unpayable replacement"
        );
        assert!(pv.zip(pl).is_some_and(|(v, l)| v < l), "no replacement: K.O.'d card, then the Life card: {pt:?}");
        assert!(uv.zip(ul).is_some_and(|(v, l)| v < l), "unpayable replacement: the same: {ut:?}");
    }

    /// D082 (a) by an effect, not a price: Thatch's own owner's Kaido & Linlin K.O.s him with "K.O. all Characters other
    /// than this Character". Zach: "No, opponent only": a normal K.O., no question, no draw.
    #[test]
    fn thatch_is_k_od_for_good_by_his_owners_own_kaido_effect() {
        let r = kaido(&[THATCH], &[], &[], (P0, THATCH));
        let hand_before = 0;
        assert!(!r.p0_asked_use, "Thatch's owner is not asked");
        assert!(names(&r.g, P0, ZoneKind::Trash, &set_db("1.46b")).iter().any(|c| c == THATCH), "K.O.'d");
        assert_eq!(ids(&r.g, P0, ZoneKind::Hand).len(), hand_before, "nothing drawn");
    }

    /// D082 (b) with a K.O., not a removal: the opponent's Kaido & Linlin K.O.s Thatch: asked, trashed, draw 1.
    #[test]
    fn thatch_is_replaced_against_the_opponents_kaido() {
        let r = kaido(&[], &[THATCH], &[], (P1, THATCH));
        assert!(r.p1_asked_use, "Thatch's owner is asked");
        assert!(names(&r.g, P1, ZoneKind::Trash, &set_db("1.46b")).iter().any(|c| c == THATCH), "trashed");
        // P1 took 1 Life card in the battle and drew 1 for Thatch.
        assert_eq!(ids(&r.g, P1, ZoneKind::Hand).len(), 2, "drew 1 (and took 1 Life)");
    }

    /// A payable K.O. replacement beside another K.O. of the same step: Thatch (payable) and Mohji or Mr. 8 (unpayable,
    /// empty hand) on P1's side. Thatch's replacement comes first and trashes him (Q&A OP11-001 Koby: the step's
    /// replacements before its other K.O.s; sim `StillResolvingPreKO`, which counts the replacement running now); then
    /// the other card is K.O.'d, before Kaido's step 2; then Kaido trashes the Life card. The same with Mohji or Mr. 8.
    #[test]
    fn a_payable_replacement_beside_it_goes_first_then_the_other_k_o() {
        let db = set_db("1.46b");
        for (victim, run) in [(FILLER, kaido(&[], &[THATCH, FILLER], &[], (P1, FILLER))), (MR8, kaido(&[], &[THATCH, MR8], &[], (P1, MR8)))] {
            let t = names(&run.g, P1, ZoneKind::Trash, &db);
            let at = |c: &str| t.iter().position(|x| x == c);
            assert!(at(THATCH) < at(victim) && at(victim) < at(LIFE) && at(THATCH).is_some(), "Thatch, then {victim}, then the Life card: {t:?}");
            assert_eq!(run.on_field_at_step_2, Some(false), "{victim} is off the field at Kaido's step 2");
        }
    }
}
