//! Deck rules against the real 1.45b card set: each rule once, in the words the board shows.

use optcg_cards::testing::set_db;
use optcg_cards::{CardDb, CardKind, DeckFormat, DeckList, fits_leader, idle_under, problems, v3};

const BLACKBEARD: &str = "1xOP09-081\n4xOP09-089\n4xOP09-095\n4xOP11-083\n2xOP17-095\n4xEB05-046\n4xOP09-086\n4xOP18-080\n\
1xPRB02-015\n1xOP09-084\n4xOP10-082\n3xST27-003\n3xOP09-093\n4xOP09-096\n1xOP09-097\n3xOP09-098\n4xOP09-099\n";

const BUGGY: &str = "1xOP09-042\n4xOP09-056\n4xOP18-047\n4xOP16-056\n4xST25-002\n4xST25-004\n4xST25-005\n4xOP09-048\n2xOP16-051\n\
4xST25-003\n4xEB05-021\n4xOP09-051\n2xOP18-059\n4xOP09-057\n2xOP06-058\n";

fn db() -> std::sync::Arc<CardDb> {
    set_db("1.45b")
}

fn list(text: &str) -> DeckList {
    let (list, unread) = DeckList::read(text);
    assert!(unread.is_empty(), "{unread:?}");
    list
}

fn set_copies(list: &mut DeckList, id: &str, copies: u8) {
    match list.cards.iter_mut().find(|(c, _)| c == id) {
        Some(entry) => entry.1 = copies,
        None => list.cards.push((id.to_owned(), copies)),
    }
}

fn problems_of(list: &DeckList) -> Vec<String> {
    problems(list, &db())
}

#[test]
fn zachs_two_lists_are_legal_in_standard() {
    for (name, text) in [("Blackbeard", BLACKBEARD), ("Buggy", BUGGY)] {
        let list = list(text);
        assert_eq!(list.format, DeckFormat::Standard);
        assert_eq!(problems_of(&list), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn a_deck_that_is_one_card_short() {
    let mut deck = list(BLACKBEARD);
    set_copies(&mut deck, "OP09-089", 3);
    assert_eq!(problems_of(&deck), ["49 of 50 cards"]);
}

#[test]
fn a_deck_with_no_leader_and_a_deck_with_two() {
    let mut deck = list(BLACKBEARD);
    deck.leader = None;
    assert_eq!(problems_of(&deck), ["No Leader"]);

    let mut deck = list(BLACKBEARD);
    set_copies(&mut deck, "OP13-079", 1);
    let found = problems_of(&deck);
    assert!(found.contains(&"2 Leaders".to_owned()), "{found:?}");
    assert!(!found.iter().any(|p| p.contains("cards")), "a Leader is not one of the 50: {found:?}");
}

#[test]
fn copies_are_counted_by_card_number() {
    let mut deck = list(BLACKBEARD);
    set_copies(&mut deck, "OP10-082", 5);
    set_copies(&mut deck, "OP09-089", 3);
    assert_eq!(problems_of(&deck), ["5 copies of Kuzan (OP10-082)"]);
}

#[test]
fn some_cards_have_no_limit() {
    let mut deck = list(BLACKBEARD);
    set_copies(&mut deck, "OP01-075", 9);
    let found = problems_of(&deck);
    assert!(!found.iter().any(|p| p.contains("copies")), "OP01-075 allows any number: {found:?}");
    set_copies(&mut deck, "OP01-024", 9);
    let found = problems_of(&deck);
    assert!(found.iter().any(|p| p.starts_with("9 copies of ")), "{found:?}");
}

#[test]
fn a_card_of_another_color_is_named() {
    let mut deck = list(BLACKBEARD);
    set_copies(&mut deck, "OP09-089", 3);
    set_copies(&mut deck, "OP01-016", 1);
    assert_eq!(problems_of(&deck), ["Nami (OP01-016) isn't black"]);

    let mut two = list(BLACKBEARD);
    two.leader = Some("OP13-001".to_owned());
    let found = problems_of(&two);
    assert!(found.iter().any(|p| p.ends_with("isn't red or green")), "{found:?}");
}

#[test]
fn a_leader_can_refuse_cards_in_standard_only() {
    let mut deck = list(BLACKBEARD);
    deck.cards.clear();
    deck.leader = Some("OP12-001".to_owned());
    deck.cards.push(("EB05-001".to_owned(), 4));
    let found = problems_of(&deck);
    assert!(found.contains(&"Silvers Rayleigh can't use Jewelry Bonney (EB05-001)".to_owned()), "{found:?}");

    deck.format = DeckFormat::Unlimited;
    let found = problems_of(&deck);
    assert!(!found.iter().any(|p| p.contains("can't use")), "{found:?}");
}

#[test]
fn banned_cards_sets_and_blocks_are_banned_in_standard_only() {
    let banned = |id: &str, name: &str, format| {
        let mut deck = list(BLACKBEARD);
        set_copies(&mut deck, "OP09-089", 3);
        set_copies(&mut deck, id, 1);
        deck.format = format;
        let found = problems_of(&deck);
        (found.contains(&format!("{name} ({id}) is banned in Standard")), found)
    };
    for (id, name) in [("OP06-086", "Gecko Moria"), ("ST37-006", "Portgas D. Ace"), ("OP02-094", "Isuka")] {
        let (hit, found) = banned(id, name, DeckFormat::Standard);
        assert!(hit, "{id}: {found:?}");
        let (hit, found) = banned(id, name, DeckFormat::Unlimited);
        assert!(!hit && !found.iter().any(|p| p.contains("banned")), "{id}: {found:?}");
    }
}

#[test]
fn a_block_override_decides_the_block() {
    let mut deck = list(BLACKBEARD);
    set_copies(&mut deck, "OP09-089", 3);
    set_copies(&mut deck, "OP01-120", 1);
    let found = problems_of(&deck);
    assert!(!found.iter().any(|p| p.contains("banned")), "block 999, not its set's block 1: {found:?}");
}

#[test]
fn banned_pairs_are_named_once() {
    let mut deck = list(BLACKBEARD);
    deck.leader = Some("OP13-001".to_owned());
    deck.cards = vec![("EB05-001".to_owned(), 4)];
    let found = problems_of(&deck);
    let pair = "Jewelry Bonney (EB05-001) can't be in a deck with Monkey D. Luffy (OP13-001)";
    assert_eq!(found.iter().filter(|p| p.as_str() == pair).count(), 1, "{found:?}");

    deck.format = DeckFormat::Unlimited;
    assert!(!problems_of(&deck).iter().any(|p| p.contains("in a deck with")));
}

#[test]
fn a_card_that_is_not_in_the_list_is_named() {
    let mut deck = list(BLACKBEARD);
    set_copies(&mut deck, "OP09-089", 3);
    set_copies(&mut deck, "OP99-001", 1);
    assert_eq!(problems_of(&deck), ["OP99-001 isn't in the card list"]);
}

#[test]
fn unlimited_still_holds_size_copies_color_and_one_leader() {
    let mut deck = list(BLACKBEARD);
    deck.format = DeckFormat::Unlimited;
    set_copies(&mut deck, "OP09-089", 3);
    set_copies(&mut deck, "OP10-082", 5);
    set_copies(&mut deck, "OP01-016", 1);
    set_copies(&mut deck, "OP13-079", 1);
    let found = problems_of(&deck);
    for want in ["51 of 50 cards", "2 Leaders", "5 copies of Kuzan (OP10-082)", "Nami (OP01-016) isn't black"] {
        assert!(found.contains(&want.to_owned()), "{want}: {found:?}");
    }
}

#[test]
fn a_set_without_rules_is_not_taken_for_one_without_bans() {
    let old = optcg_cards::testing::real_db();
    let found = problems(&list(BLACKBEARD), &old);
    assert!(found.iter().any(|p| p.contains("Standard")), "{found:?}");
}

#[test]
fn fits_leader_is_the_color_and_the_leaders_own_limit() {
    let db = db();
    let rules = db.rules();
    let mut asked = 0;
    for (leader_id, refused) in &rules.leader_refuses {
        let leader = db.def(db.idx(leader_id).expect("leader"));
        assert_eq!(leader.kind, CardKind::Leader);
        for idx in (0..db.len()).map(|i| optcg_cards::CardIdx(i as u16)) {
            let card = db.def(idx);
            if card.kind == CardKind::Leader || card.colors.is_empty() {
                continue;
            }
            let color = leader.colors.contains(&card.colors[0]);
            assert_eq!(fits_leader(leader, card, DeckFormat::Unlimited, &db), color, "{leader_id} {}", card.id);
            let standard = color && !refused.contains(&card.id);
            assert_eq!(fits_leader(leader, card, DeckFormat::Standard, &db), standard, "{leader_id} {}", card.id);
            asked += 1;
        }
    }
    assert!(asked > 1000);
}

fn card_with(actions: Vec<v3::Action>) -> optcg_cards::CardDef {
    let db = db();
    let mut def = db.def(db.idx("OP09-089").expect("card")).clone();
    def.actions = actions;
    def
}

fn action_needing(names: &[&str], categories: &[u16]) -> v3::Action {
    v3::Action {
        proc: v3::Proc {
            leader_name_required: names.iter().map(|n| (*n).to_owned()).collect(),
            leader_category_required: categories.to_vec(),
            ..v3::Proc::default()
        },
        ..v3::Action::default()
    }
}

#[test]
fn a_card_is_idle_when_every_ability_asks_for_another_leader() {
    let db = db();
    let teach = db.def(db.idx("OP09-081").expect("leader")).clone();
    let buggy = db.def(db.idx("OP09-042").expect("leader")).clone();
    let teach_category = teach.categories[0];

    let needs_buggy = card_with(vec![action_needing(&["Buggy"], &[])]);
    assert!(idle_under(&teach, &needs_buggy));
    assert!(!idle_under(&buggy, &needs_buggy));

    let by_type = card_with(vec![action_needing(&[], &[teach_category])]);
    assert!(!idle_under(&teach, &by_type));
    assert!(idle_under(&buggy, &by_type) == !buggy.categories.contains(&teach_category));

    let one_free = card_with(vec![action_needing(&["Buggy"], &[]), v3::Action::default()]);
    assert!(!idle_under(&teach, &one_free), "an ability with no leader asked for still works");

    assert!(!idle_under(&teach, &card_with(Vec::new())), "a card with no ability isn't idle");
}

#[test]
fn a_leader_with_a_second_name_meets_a_name_asked_for() {
    let db = db();
    let mut leader = db.def(db.idx("OP09-081").expect("leader")).clone();
    let card = card_with(vec![action_needing(&["Blackbeard"], &[])]);
    assert!(idle_under(&leader, &card));
    leader.extra_names.push("Blackbeard".to_owned());
    assert!(!idle_under(&leader, &card));
}

#[test]
fn a_pasted_list_keeps_what_it_can_and_names_the_rest() {
    let text = "Marshall D. Teach\r\n1xOP09-081\r\n\r\n4 x op09-089\r\n4xop09-095 Some Name\r\n1xDON!!\r\n// Unlimited\r\n\
10xOP09-096\r\n3 OP09-098 \r\nOP09-099 x2\r\n2xOP99-001\r\n4xOP09-08\r\njunk\r\n0xOP09-097\r\n1xOP09-081\r\n";
    let (list, unread) = DeckList::read(text);
    assert_eq!(list.format, DeckFormat::Unlimited);
    assert_eq!(list.leader.as_deref(), Some("OP09-081"));
    assert_eq!(
        list.cards,
        [
            ("OP09-089".to_owned(), 4),
            ("OP09-095".to_owned(), 4),
            ("OP09-096".to_owned(), 10),
            ("OP09-098".to_owned(), 3),
            ("OP09-099".to_owned(), 2),
            ("OP99-001".to_owned(), 2),
            ("OP09-081".to_owned(), 1),
        ]
    );
    assert_eq!(unread, ["Marshall D. Teach", "4xOP09-08", "junk", "0xOP09-097"]);

    let found = problems_of(&list);
    assert!(found.contains(&"OP99-001 isn't in the card list".to_owned()), "{found:?}");
    assert!(found.contains(&"2 Leaders".to_owned()), "{found:?}");
    assert!(found.iter().any(|p| p.ends_with(" of 50 cards")), "{found:?}");
}

/// What one line of a pasted list reads as.
enum Reading {
    /// These cards, in this order, after the line was read on its own.
    Cards(&'static [(&'static str, u8)]),
    /// A blank line, a `/` line or a DON!! line.
    Skipped,
    /// A line that couldn't be read, listed back as written.
    Unread,
}
use Reading::{Cards, Skipped, Unread};

const A89: &str = "OP09-089";
const A95: &str = "OP09-095";
const A81: &str = "OP09-081";

/// Every line either review tried, and the lines of the rules for reading, with what each must
/// come to: the whole line is one of the shapes, or it is listed back. A line is read after a
/// first line holding the Leader, as a paste is.
fn table() -> Vec<(&'static str, Reading)> {
    vec![
        // A: the count first, then the card number
        ("4xOP09-089", Cards(&[(A89, 4)])),
        ("4x OP09-089", Cards(&[(A89, 4)])),
        ("4 x op09-089", Cards(&[(A89, 4)])),
        ("4 x OP09-089", Cards(&[(A89, 4)])),
        ("4 xOP09-089", Cards(&[(A89, 4)])),
        ("4\u{d7}OP09-089", Cards(&[(A89, 4)])),
        ("4\u{a0}x\u{a0}OP09-089", Cards(&[(A89, 4)])),
        ("4\u{3000}OP09-089", Cards(&[(A89, 4)])),
        ("004xOP09-089", Cards(&[(A89, 4)])),
        ("4 OP09-089", Cards(&[(A89, 4)])),
        ("4\tOP09-089", Cards(&[(A89, 4)])),
        ("10xOP09-089", Cards(&[(A89, 10)])),
        ("99xOP09-089", Cards(&[(A89, 99)])),
        ("4xOP09-089_p1", Cards(&[(A89, 4)])),
        ("4xP-117", Cards(&[("P-117", 4)])),
        ("4xP-JOK", Cards(&[("P-JOK", 4)])),
        ("3xPRB02-015", Cards(&[("PRB02-015", 3)])),
        ("2xST10-001", Cards(&[("ST10-001", 2)])),
        ("4xP-053", Cards(&[("P-053", 4)])),
        ("* 4xOP09-089", Cards(&[(A89, 4)])),
        ("- 4xOP09-095", Cards(&[(A95, 4)])),
        ("\u{2022} 4xOP09-095", Cards(&[(A95, 4)])),
        ("-4xOP09-095", Cards(&[(A95, 4)])),
        ("4x OP09-089 Catarina Devon", Cards(&[(A89, 4)])),
        ("4 OP09-089 Catarina Devon", Cards(&[(A89, 4)])),
        ("4x OP12-111 Baby 5", Cards(&[("OP12-111", 4)])),
        ("4x OP08-003 20 Doctors", Cards(&[("OP08-003", 4)])),
        // B: the count, the name, the card number
        ("4x Baby 5 OP12-111", Cards(&[("OP12-111", 4)])),
        ("4x 20 Doctors OP08-003", Cards(&[("OP08-003", 4)])),
        ("4 Stronger (OP09-089)", Cards(&[(A89, 4)])),
        ("4 Dracule Mihawk (OP14-119)", Cards(&[("OP14-119", 4)])),
        ("4 Marshall D. Teach (OP09-093)", Cards(&[("OP09-093", 4)])),
        ("4x Donquixote Doflamingo OP14-060", Cards(&[("OP14-060", 4)])),
        ("4 Catarina Devon OP09-089", Cards(&[(A89, 4)])),
        ("4 Catarina Devon [OP09-089]", Cards(&[(A89, 4)])),
        // C: the card number, the count at the end
        ("OP09-089x4", Cards(&[(A89, 4)])),
        ("OP09-089X4", Cards(&[(A89, 4)])),
        ("OP09-089_p1x4", Cards(&[(A89, 4)])),
        ("OP09-089_p1 x4", Cards(&[(A89, 4)])),
        ("OP09-089 x4", Cards(&[(A89, 4)])),
        ("OP09-089 x 4", Cards(&[(A89, 4)])),
        ("OP09-089 X4", Cards(&[(A89, 4)])),
        ("OP09-089 \u{d7}4", Cards(&[(A89, 4)])),
        ("OP09-089 4", Cards(&[(A89, 4)])),
        ("OP09-089\t4", Cards(&[(A89, 4)])),
        ("OP09-089,4", Cards(&[(A89, 4)])),
        ("OP09-089, 4", Cards(&[(A89, 4)])),
        ("OP09-089 (4)", Cards(&[(A89, 4)])),
        ("OP09-089 [4]", Cards(&[(A89, 4)])),
        ("OP09-089 (x4)", Cards(&[(A89, 4)])),
        ("P-053x4", Cards(&[("P-053", 4)])),
        ("P-JOKx4", Cards(&[("P-JOK", 4)])),
        // D: the card number, the name, a marked count
        ("OP09-089 Stronger x4", Cards(&[(A89, 4)])),
        ("OP09-089 Catarina Devon x4", Cards(&[(A89, 4)])),
        ("OP12-111 Baby 5 x4", Cards(&[("OP12-111", 4)])),
        // E: one card number
        ("OP09-089", Cards(&[(A89, 1)])),
        ("  op09-089  ", Cards(&[(A89, 1)])),
        ("OP09-089_p1", Cards(&[(A89, 1)])),
        ("P-053", Cards(&[("P-053", 1)])),
        ("ST10-001", Cards(&[("ST10-001", 1)])),
        ("Leader: OP09-081 Marshall.D.Teach", Cards(&[(A81, 1)])),
        ("OP09-089 Catarina Devon", Cards(&[(A89, 1)])),
        ("Catarina Devon OP09-089", Cards(&[(A89, 1)])),
        ("Catarina Devon (OP09-089)", Cards(&[(A89, 1)])),
        ("four OP09-089", Cards(&[(A89, 1)])),
        ("\u{1f534}\u{1f534}\u{1f534}\u{1f534} OP09-089", Cards(&[(A89, 1)])),
        // F: several cards, each a count and a card number
        ("1xOP09-081 4xOP09-089 4xOP09-095", Cards(&[(A81, 1), (A89, 4), (A95, 4)])),
        ("1xOP09-081,4xOP09-089,4xOP09-095", Cards(&[(A81, 1), (A89, 4), (A95, 4)])),
        ("1xOP09-081, 4xOP09-089, 4xOP09-095", Cards(&[(A81, 1), (A89, 4), (A95, 4)])),
        ("1xOP09-081;4xOP09-089", Cards(&[(A81, 1), (A89, 4)])),
        ("1x OP09-081 | 4x OP09-089 | 4x OP09-095", Cards(&[(A81, 1), (A89, 4), (A95, 4)])),
        ("1xOP09-081\u{2028}4xOP09-089", Cards(&[(A81, 1), (A89, 4)])),
        ("4 OP09-089 3 OP09-095", Cards(&[(A89, 4), (A95, 3)])),
        ("4xOP09-089 4xOP09-089", Cards(&[(A89, 8)])),
        // the first review
        ("OP09-089 Catarina Devon (4)", Unread),
        ("1xOP09-081 OP09-089 x4", Unread),
        ("OP09-089 x4, OP09-095 x2", Unread),
        ("OP09-089, OP09-095", Unread),
        ("OP09-089 OP09-095", Unread),
        ("[\"Exported\",\"OP09-081\",\"OP09-089\"]", Unread),
        ("4 Dracule Mihawk (OP14-119), 4 Marshall D. Teach (OP09-093)", Unread),
        ("Catarina Devon (OP09-089) x4", Unread),
        ("Gear 5 OP05-006 x2", Unread),
        ("Mr. 3 (OP05-006) x1", Unread),
        ("4 Gear 5 OP05-006", Unread),
        ("Gear 5 OP05-006", Unread),
        ("Mr. 3 OP05-006", Unread),
        ("200xOP01-075", Unread),
        ("100xOP01-075", Unread),
        // review 2, finding 1: a count must not move to the card before it
        ("1 Marshall D. Teach OP09-081, 4 Stronger OP09-089, 2 Shiryu OP09-095, 10 DON!!", Unread),
        ("1 Marshall D. Teach OP09-081 4 Stronger OP09-089 2 Shiryu OP09-095 10 DON!!", Unread),
        ("1 Marshall D. Teach OP09-081, 4 Stronger OP09-089, 2 Shiryu OP09-095, 50 cards", Unread),
        ("1 Marshall D. Teach OP09-081,\u{b}4 Stronger OP09-089,\u{b}2 Shiryu OP09-095,\u{b}10 DON!!", Unread),
        ("1 Marshall D. Teach OP09-081, 4 Stronger OP09-089, 2 Shiryu OP09-095", Unread),
        // finding 2: digits in a name
        ("20 Doctors OP08-003", Unread),
        ("OP08-003 20 Doctors", Unread),
        ("30 Million Volt Thunderbird (OP05-116)", Unread),
        ("OP05-116 30 Million Volt Thunderbird", Unread),
        ("1. 4x OP08-003 20 Doctors", Unread),
        ("4x Baby 5 OP12-111 4x Mr. 9 OP14-095", Unread),
        ("1 OP09-081 Teach, 4 Gear 2 OP11-080", Unread),
        ("4x OP12-111 Baby 5 OP14-095", Unread),
        ("4 Baby 5 OP12-111", Unread),
        // finding 3: a row number or a cost in front
        ("1 4x OP09-089", Unread),
        ("2\t4\tOP09-089", Unread),
        ("2 | 4 | OP09-089", Unread),
        ("5 cost: 4x OP09-089", Unread),
        ("1. 4x OP09-089", Unread),
        ("1) 4x OP09-089", Unread),
        ("#1 4x OP09-089", Unread),
        ("1. OP09-089", Unread),
        // finding 4: a price, a cost or a shop's bracket after the number
        ("OP09-089 1.20", Unread),
        ("OP09-089\t1.20\t4", Unread),
        ("OP09-089 2,50 \u{20ac}", Unread),
        ("OP09-089\t3\t5000\t4", Unread),
        ("OP09-089,3,Stronger,4", Unread),
        ("OP09-089 3/4", Unread),
        ("OP09-089 98%", Unread),
        ("OP09-093 Marshall.D.Teach (093)", Unread),
        ("OP09-089 Stronger (5)", Unread),
        ("4x OP09-089 Stronger (5)", Unread),
        ("4x OP09-089 Stronger 1.20", Unread),
        ("4x OP09-089 $1.50", Unread),
        ("4 OP09-089 $1.50 OP09-095 $2.00", Unread),
        ("4 OP09-089 $1.50", Unread),
        // finding 5: a card number that can't be taken
        ("4xOP09-089SR", Unread),
        ("1xOP09-081 4xOP09-089SR 4xOP09-095", Unread),
        ("OP09-081 x1, OP09-0895 x4, OP09-095 x4", Unread),
        ("OP09-081 x1, OP09\u{2011}089 x4, OP09-095 x4", Unread),
        ("1x OP09-081 | 4x OP09-089Stronger | 4x OP09-095", Unread),
        ("4xOP09-0014xOP09-002 4xOP09-095", Unread),
        ("4xOP09-0895", Unread),
        ("4xOP09-08", Unread),
        ("4xOP09\u{2013}089", Unread),
        ("OP09-089Catarina", Unread),
        ("OP09-089SR", Unread),
        ("ABCDE01-001", Unread),
        ("OP100-001", Unread),
        // finding 6: the same number twice
        ("[OP09-089](https://example.com/cards/OP09-089)", Unread),
        ("OP09-089 Stronger (OP09-089)", Unread),
        ("OP09-089\tOP09-089_p1", Unread),
        ("4xOP09-089 (OP09-095)", Unread),
        ("OP09-089 4 OP09-095", Unread),
        ("4 OP09-089 OP09-095", Unread),
        ("4xOP09-089 x2", Unread),
        ("4xOP09-089 x4", Unread),
        ("4xOP09-089 (2)", Unread),
        ("4xOP09-089 4", Unread),
        // finding 7: a count behind an art suffix
        ("OP09-089_p1_x4", Unread),
        ("OP09-089_x4", Unread),
        ("OP09-089_p1x4_", Unread),
        // round 3, finding 1: a card number without its dash, or with a number run on after a letter
        ("4xOP09-089 4xOP09095", Unread),
        ("1xOP09-081 4xOP09089", Unread),
        ("4x OP09-089 2 OP09 095", Unread),
        ("4xOP09-089 4xOP09", Unread),
        ("4x Stronger OP09089, Shiryu OP09-095", Unread),
        ("4x OP09 089 OP09-095", Unread),
        // A number split by a space is no part of a name, also behind a dash, a comma or a count.
        ("99x Ryuma P 072 OP18-052", Unread),
        ("99x EB03-036 P- 149 Mr. 5 (Gem)", Unread),
        ("1x OP09-025 Crocodile P 012 Jellyfish Pirates", Unread),
        ("ST23-005 Yasopp,OP12 105 x4", Unread),
        ("2x ST12-017 Parrage Shot,1xOP12 112", Unread),
        ("4x OP14-049 Nico Robin,1xP- 049", Unread),
        ("4x OP14-049 Nico Robin 1xP 049", Unread),
        ("4x OP14-049 Nico Robin EB 03 036", Unread),
        ("4x OP14-049 Nico Robin OP 09 - 089", Unread),
        ("4x ST29-016 Kizaru! We're 100 Times Stronger", Cards(&[("ST29-016", 4)])),
        ("OP09-081 Teach OP09095 x4", Unread),
        ("4x OP09-089 Teach ST1-001x", Unread),
        ("OP09-081 Teach ST1-001x", Unread),
        ("4x OP09-089 Teach OP09095", Unread),
        ("4x Teach OP09089 OP09-095", Unread),
        ("4x 200,000,000V Amaru OP05-115", Cards(&[("OP05-115", 4)])),
        ("4x OP05-115 200,000,000V Amaru", Cards(&[("OP05-115", 4)])),
        ("OP05-115 200,000,000V Amaru x4", Cards(&[("OP05-115", 4)])),
        // finding 2: a lone x beside a number is never part of a name
        ("4x OP09-089 x 2", Unread),
        ("OP09-089 x 2 x4", Unread),
        ("2 x 4 x OP09-089", Unread),
        ("4x 2 x OP09-089", Unread),
        ("1 x Teach 4 x Stronger OP09-089", Unread),
        ("1x Teach 4xStronger OP09-089", Unread),
        ("4x OP09-089 Stronger 4xShiryu", Unread),
        ("4x OP09-089 Stronger 4 x", Unread),
        ("4x OP09-089 \u{d7} 2", Unread),
        ("4x OP09-089 (x) 2", Unread),
        ("4x OP09-089 X. Drake", Cards(&[(A89, 4)])),
        ("4x OP09-089 X Caliber", Cards(&[(A89, 4)])),
        ("4x OP09-089 X Calibur", Cards(&[(A89, 4)])),
        ("4x X. Drake OP09-089", Cards(&[(A89, 4)])),
        ("4 X Caliber OP09-089", Cards(&[(A89, 4)])),
        ("4 X Calibur (OP09-089)", Cards(&[(A89, 4)])),
        ("4 X. Drake OP09-089", Cards(&[(A89, 4)])),
        ("OP09-089 X Calibur x4", Cards(&[(A89, 4)])),
        ("OP09-089 X. Drake x4", Cards(&[(A89, 4)])),
        ("OP09-089 X Caliber 4x", Cards(&[(A89, 4)])),
        ("4 OP09-089 X Caliber", Cards(&[(A89, 4)])),
        // finding 4: an x in front of the card number counts only with its count right before it
        ("xOP09-089", Unread),
        ("XOP09-089 x4", Unread),
        ("4x Baby 5 xOP12-111", Unread),
        ("4x Teach, 2 xOP09-095", Unread),
        ("4 Teach xOP09-095", Unread),
        ("4xxOP09-089", Unread),
        ("4 xxOP09-089", Unread),
        ("4xOP09-089 xOP09-095", Unread),
        ("4 x OP09-089 Teach, 2 xOP09-095", Unread),
        // finding 5: a link is never a card
        ("https://onepiece.gg/cards/OP09-089", Unread),
        ("www.site.com/deck/OP09-081", Unread),
        ("WWW.Site.com OP09-081", Unread),
        ("[OP09-089](https://e.com/a)", Unread),
        ("HTTP://E.COM OP09-089", Unread),
        ("4xOP09-089 https://e.com", Unread),
        ("4x Stronger (OP09-089) www.e.com", Unread),
        ("ftp://e.com/OP09-089", Unread),
        // round 3, one comma or semicolon at the end of a line, one card only
        ("4xOP09-089,", Cards(&[(A89, 4)])),
        ("4xOP09-089;", Cards(&[(A89, 4)])),
        ("4x OP09-089,", Cards(&[(A89, 4)])),
        ("4 OP09-089;", Cards(&[(A89, 4)])),
        ("OP09-089,", Cards(&[(A89, 1)])),
        ("OP09-089 x4,", Cards(&[(A89, 4)])),
        ("OP09-089 4,", Cards(&[(A89, 4)])),
        ("OP09-089 Stronger x4;", Cards(&[(A89, 4)])),
        ("4 Stronger (OP09-089),", Cards(&[(A89, 4)])),
        ("- 4xOP09-089,", Cards(&[(A89, 4)])),
        ("1xOP09-081 4xOP09-089,", Unread),
        ("1xOP09-081, 4xOP09-089;", Unread),
        ("4xOP09-089,,", Unread),
        ("4xOP09-089;,", Unread),
        ("4xOP09-089 ,", Unread),
        (",", Unread),
        // the marked count either way round
        ("x4 OP09-089", Cards(&[(A89, 4)])),
        ("x 4 OP09-089", Cards(&[(A89, 4)])),
        ("X4 OP09-089", Cards(&[(A89, 4)])),
        ("\u{d7}4 OP09-089", Cards(&[(A89, 4)])),
        ("x4OP09-089", Cards(&[(A89, 4)])),
        ("x12 OP09-089", Cards(&[(A89, 12)])),
        ("x4 OP09-089 Catarina Devon", Cards(&[(A89, 4)])),
        ("x4 Stronger (OP09-089)", Cards(&[(A89, 4)])),
        ("OP09-089 4x", Cards(&[(A89, 4)])),
        ("OP09-089 4 x", Cards(&[(A89, 4)])),
        ("OP09-089 4X", Cards(&[(A89, 4)])),
        ("OP09-089 4\u{d7}", Cards(&[(A89, 4)])),
        ("OP09-089_p1 4x", Cards(&[(A89, 4)])),
        ("OP09-089 12x", Cards(&[(A89, 12)])),
        ("OP09-089 (4x)", Cards(&[(A89, 4)])),
        ("OP09-089 Stronger 4x", Cards(&[(A89, 4)])),
        ("OP09-089 Stronger 4 x", Cards(&[(A89, 4)])),
        ("OP09-0894x", Unread),
        ("OP09-089 100x", Unread),
        ("OP09-089 0x", Unread),
        ("x4 OP09-089 x2", Unread),
        ("x4 OP09-089 4x", Unread),
        ("4x OP09-089 4x", Unread),
        ("x1 OP09-081 x4 OP09-095", Unread),
        ("x 4 x OP09-089", Unread),
        ("x4 X Caliber OP09-089", Cards(&[(A89, 4)])),
        ("x4 x OP09-089", Unread),
        ("4x x OP09-089", Unread),
        ("4 x OP09-089 x", Unread),
        ("4x OP09-089 \u{d7}", Unread),
        ("x4 OP09-089 X Caliber", Cards(&[(A89, 4)])),
        ("x0 OP09-089", Unread),
        ("x100 OP09-089", Unread),
        ("x4", Unread),
        // a comma after a plain or marked count first
        ("4,OP09-089", Cards(&[(A89, 4)])),
        ("4, OP09-089", Cards(&[(A89, 4)])),
        ("4x,OP09-089", Cards(&[(A89, 4)])),
        ("4x, OP09-089", Cards(&[(A89, 4)])),
        ("4 x,OP09-089", Cards(&[(A89, 4)])),
        ("x4,OP09-089", Cards(&[(A89, 4)])),
        ("4,OP09-089 Catarina Devon", Cards(&[(A89, 4)])),
        ("4, Stronger (OP09-089)", Cards(&[(A89, 4)])),
        ("4,,OP09-089", Unread),
        ("4 ,OP09-089", Unread),
        ("4,Stronger (OP09-089)", Unread),
        ("1xOP09-081, 4,OP09-089", Unread),
        ("1,5 OP09-089", Unread),
        // a colon before a plain or marked count last
        ("OP09-089: 4", Cards(&[(A89, 4)])),
        ("OP09-089:4", Cards(&[(A89, 4)])),
        ("OP09-089: x4", Cards(&[(A89, 4)])),
        ("OP09-089:x4", Cards(&[(A89, 4)])),
        ("OP09-089: 4x", Cards(&[(A89, 4)])),
        ("OP09-089:12", Unread),
        ("OP09-089 : 4", Unread),
        ("OP09-089 Stronger: 4", Unread),
        ("OP09-089 Stronger 4", Unread),
        ("OP09-089 Catarina Devon 4", Unread),
        ("OP09-089::4", Unread),
        // finding 9
        ("4 xOP09-089", Cards(&[(A89, 4)])),
        // shapes tried and held
        ("(4) OP09-089", Unread),
        ("| 4 | OP09-089 |", Unread),
        ("\u{25cf} 4x OP09-089", Unread),
        ("\u{1f534} 4x OP09-089", Unread),
        ("\u{200b}4x OP09-089", Unread),
        ("OP09-089 4\u{fe0f}\u{20e3}", Unread),
        ("\u{ff14}xOP09-089", Unread),
        ("4\u{ff58}OP09-089", Unread),
        ("4xOP09-08\u{ff19}", Unread),
        ("+4xOP09-089", Unread),
        ("0xOP09-090", Unread),
        ("0 OP09-090", Unread),
        ("OP09-089 x0", Unread),
        ("1xOP09-081 0xOP09-089", Unread),
        ("999999999999999999999xOP09-089", Unread),
        ("OP09-089 10", Unread),
        ("OP09-089 x100", Unread),
        ("10 OP09-089", Unread),
        ("4x\u{e9}-123", Unread),
        ("4x-", Unread),
        ("-", Unread),
        ("x", Unread),
        ("\u{d7}", Unread),
        ("4x\u{d7}", Unread),
        ("4 x", Unread),
        ("100", Unread),
        ("A-\u{e9}12", Unread),
        ("A-1\u{e9}2", Unread),
        ("Marshall D. Teach", Unread),
        ("junk", Unread),
        ("Don Krieg", Unread),
        ("4 Don Krieg", Unread),
        ("DON!! DON!!", Unread),
        ("OP09-089 1st copy", Unread),
        ("OP09-089 2nd", Unread),
        ("", Skipped),
        ("   ", Skipped),
        ("// Unlimited", Skipped),
        ("/ comment", Skipped),
        ("/4xOP09-095", Skipped),
        ("// 4xOP09-089", Skipped),
        ("1xDON!!", Skipped),
        ("10xDon", Skipped),
        ("10xDON!!", Skipped),
        ("1x DON!! x10", Skipped),
        ("DON!! x10", Skipped),
        ("DON!!x10", Skipped),
        ("DON", Skipped),
        ("don!!", Skipped),
        ("\u{d7}10 DON!!", Skipped),
        ("4 Don", Skipped),
        ("DON!! 10", Skipped),
    ]
}

#[test]
fn how_a_line_is_read() {
    let mut wrong = Vec::new();
    for (line, expected) in table() {
        let (deck, unread) = DeckList::read(&format!("1xOP09-081\n{line}\n"));
        let got = if !unread.is_empty() {
            format!("unread {unread:?}")
        } else if deck.cards.is_empty() {
            "skipped".to_owned()
        } else {
            format!("{:?}", deck.cards)
        };
        let want = match expected {
            Cards(cards) => format!("{:?}", cards.iter().map(|&(id, n)| (id.to_owned(), n)).collect::<Vec<_>>()),
            Skipped => "skipped".to_owned(),
            Unread => format!("unread {:?}", [line.trim()]),
        };
        if got != want {
            wrong.push(format!("{line:?}: read as {got}, should be {want}"));
        }
    }
    assert!(wrong.is_empty(), "{} lines read wrongly:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_spreadsheet_with_row_numbers_is_listed_line_by_line_not_read() {
    let rocks = std::fs::read_to_string(optcg_cards::repo_path("decks/rocks.txt")).expect("rocks");
    for build in [
        |n: usize, count: &str, id: &str| format!("{n}\t{count}\t{id}"),
        |n: usize, count: &str, id: &str| format!("{n} {count} {id}"),
        |n: usize, count: &str, id: &str| format!("{n} | {count}x | {id}"),
        |n: usize, count: &str, id: &str| format!("{n}\t{id}\t{count}"),
        |n: usize, count: &str, id: &str| format!("{id}\t{count}\t{n}"),
        |n: usize, count: &str, id: &str| format!("{id}\t{count}\t{}.{n}", n % 7),
    ] {
        let mut text = String::new();
        let mut lines = 0;
        for (n, line) in rocks.lines().filter(|l| !l.trim().is_empty()).enumerate() {
            let (count, id) = line.split_once('x').expect("NxID");
            text += &build(n + 10, count, id);
            text.push('\n');
            lines += 1;
        }
        let (deck, unread) = DeckList::read(&text);
        assert_eq!((deck.leader, deck.cards.len(), unread.len()), (None, 0, lines), "{text}");
    }
}

#[test]
fn a_paste_with_one_bad_line_among_good_ones_keeps_the_good_ones() {
    let text = "1xOP09-081\n4 Stronger (OP09-089)\n1 Marshall D. Teach OP09-095, 4 Shiryu OP09-096\n4xOP09-098\n3 | 4 | OP09-099\n";
    let (deck, unread) = DeckList::read_numbered(text);
    assert_eq!(deck.leader.as_deref(), Some("OP09-081"));
    assert_eq!(deck.cards, [("OP09-089".to_owned(), 4), ("OP09-098".to_owned(), 4)]);
    assert_eq!(
        unread,
        [(3, "1 Marshall D. Teach OP09-095, 4 Shiryu OP09-096".to_owned()), (5, "3 | 4 | OP09-099".to_owned())]
    );
}

#[test]
fn a_card_never_holds_more_than_99_copies_in_a_list() {
    let (deck, unread) = DeckList::read("1xOP09-081\n60xOP01-075\n60xOP01-075\n39xOP01-075\n1xOP01-075\n");
    assert_eq!(deck.cards, [("OP01-075".to_owned(), 99)]);
    assert_eq!(unread, ["60xOP01-075", "1xOP01-075"]);

    let (deck, unread) = DeckList::read("1xOP09-081\n99xOP09-081\n");
    assert_eq!((deck.cards, unread), (Vec::new(), vec!["99xOP09-081".to_owned()]), "the Leader's copy counts");
    let (deck, unread) = DeckList::read("1xOP09-081\n98xOP09-081\n");
    assert_eq!((deck.cards, unread), (vec![("OP09-081".to_owned(), 98)], Vec::new()));

    let (deck, unread) = DeckList::read("1xOP09-081\n4xOP09-089 99xOP09-095 60xOP09-095\n");
    assert_eq!((deck.cards, unread.len()), (Vec::new(), 1), "a line that would pass 99 is listed whole, none of it kept");
}

/// The sim reads one digit before the `x`, so a card with more copies goes on several lines. Our
/// own reader adds the lines up again.
#[test]
fn a_card_with_more_than_nine_copies_is_written_on_several_lines() {
    let mut deck = list(BLACKBEARD);
    for (copies, lines) in [
        (9u8, "9xOP01-075\n"),
        (10, "9xOP01-075\n1xOP01-075\n"),
        (12, "9xOP01-075\n3xOP01-075\n"),
        (18, "9xOP01-075\n9xOP01-075\n"),
        (50, "9xOP01-075\n9xOP01-075\n9xOP01-075\n9xOP01-075\n9xOP01-075\n5xOP01-075\n"),
    ] {
        set_copies(&mut deck, "OP01-075", copies);
        let text = deck.copy_text();
        assert!(text.contains(lines), "{copies} copies: {text}");
        for line in text.lines() {
            let digits = line.split('x').next().unwrap_or("");
            assert_eq!(digits.len(), 1, "{copies} copies, the line `{line}`: the sim reads one digit");
        }
        assert_eq!(DeckList::read(&text), (deck.clone(), Vec::new()), "{copies} copies read back as their sum");
        assert_eq!(DeckList::read(&deck.file_text()), (deck.clone(), Vec::new()), "{copies} copies, the file");
    }
    set_copies(&mut deck, "OP01-075", 0);
    assert!(!deck.copy_text().contains("OP01-075"), "no copies, no line");
}

/// The text a list is saved as, read back, for every card of two card sets, as a Leader, as a
/// card with 99 copies and as the one card of an unfinished deck.
#[test]
fn what_file_text_writes_reads_back_for_every_card_of_1_45b_and_1_46b() {
    let mut checked = 0;
    for set in ["1.45b", "1.46b"] {
        let cards = std::fs::read_to_string(optcg_cards::repo_path(&format!("data/{set}/cards.jsonl"))).expect("cards");
        for id in cards.lines().filter_map(|l| l.split_once('\t').map(|(id, _)| id)) {
            if id.is_empty() || id == "Don" {
                continue;
            }
            let other = if id == "OP09-089" { "OP09-095" } else { "OP09-089" };
            let lists = [
                DeckList { leader: Some(id.to_owned()), cards: vec![(other.to_owned(), 4)], ..DeckList::default() },
                DeckList { cards: vec![(id.to_owned(), 99)], ..DeckList::default() },
                DeckList { cards: vec![(id.to_owned(), 1), (other.to_owned(), 4)], ..DeckList::default() },
                DeckList { leader: Some(id.to_owned()), cards: vec![(id.to_owned(), 98)], format: DeckFormat::Unlimited },
            ];
            for list in lists {
                let text = list.file_text();
                assert_eq!(DeckList::read(&text), (list.clone(), Vec::new()), "{set} {id}: {text:?}");
                assert_eq!(DeckList::read(&list.copy_text()).1, Vec::<String>::new(), "{set} {id}");
            }
            checked += 1;
        }
    }
    assert!(checked > 6000, "{checked} cards");
}

#[test]
fn a_list_of_random_counts_reads_back_as_saved() {
    let mut rng = Lcg(77);
    let ids = ["OP09-089", "P-JOK", "PRB02-015", "ST10-001", "EB05-046", "P-117", "OP01-075", "OP99-001"];
    for round in 0..3_000 {
        let mut cards: Vec<(String, u8)> = Vec::new();
        for _ in 0..rng.below(9) {
            let id = ids[rng.below(ids.len())].to_owned();
            if cards.iter().all(|(known, _)| *known != id) {
                cards.push((id, 1 + rng.below(99) as u8));
            }
        }
        let leader = (rng.below(2) == 0).then(|| ids[rng.below(ids.len())].to_owned());
        let list = DeckList {
            format: if rng.below(2) == 0 { DeckFormat::Standard } else { DeckFormat::Unlimited },
            leader: leader.filter(|l| cards.iter().all(|(id, n)| id != l || *n < 99)),
            cards,
        };
        let text = list.file_text();
        assert_eq!(DeckList::read(&text), (list, Vec::new()), "round {round}: {text:?}");
    }
}

/// A small generator, so a failing text can be run again.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }
}

/// A second reader, written for the test alone, and only for lines with no name in them: it turns
/// each card number into `@`, folds spaces, and then matches the line against the shapes written
/// out as patterns, `#` being the count. Returns the cards, or `None` for a line it can't read.
fn second_reader(line: &str) -> Option<Vec<(String, u32)>> {
    let (flat, ids) = flatten(line);
    let text: Vec<char> = flat.chars().collect();
    if ids.is_empty() {
        return None;
    }
    if let Some(found) = count_first_pieces(&text, &ids) {
        return Some(found);
    }
    let [id] = ids.as_slice() else { return None };
    let first = [
        "#x@", "#x @", "# x@", "# x @", "# @", "x#@", "x# @", "x #@", "x # @", "#,@", "#, @", "#x,@", "#x, @", "# x,@", "# x, @", "x#,@",
        "x#, @",
    ];
    let last = [
        "@x#", "@ x#", "@ x #", "@ #", "@,#", "@, #", "@ (#)", "@ [#]", "@(#)", "@ (x#)", "@ [x#]", "@ #x", "@ # x", "@ (#x)", "@ [#x]",
        "@ (x #)", "@ (# x)", "@, (#)", "@, [#]", "@,(#)", "@, (x#)", "@, (#x)", "@,#x", "@,x#", "@, #x", "@, x#", "@, # x", "@, x #", "@: #", "@:#", "@: x#", "@:x#", "@: #x", "@:#x", "@: # x", "@:# x", "@: x #",
    ];
    let one = |text: &[char]| {
        first.iter().chain(&last).filter_map(|p| eat(p, text)).find(|(used, _)| *used == text.len()).map(|(_, count)| count)
    };
    if let Some(count) = one(&text) {
        return Some(vec![(id.clone(), count)]);
    }
    if let [rest @ .., ',' | ';'] = text.as_slice() {
        if let Some(count) = one(rest) {
            return Some(vec![(id.clone(), count)]);
        }
        if !rest.iter().any(|c| c.is_numeric()) {
            return Some(vec![(id.clone(), 1)]);
        }
    }
    (!text.iter().any(|c| c.is_numeric())).then(|| vec![(id.clone(), 1)])
}

/// One or more pieces, each a count and a card number, split by spaces, commas, semicolons or
/// bars, and nothing else on the line.
fn count_first_pieces(text: &[char], ids: &[String]) -> Option<Vec<(String, u32)>> {
    let first = ["#x@", "#x @", "# x@", "# x @", "# @"];
    let (mut at, mut found) = (0, Vec::new());
    loop {
        let (used, count) = first.iter().find_map(|p| eat(p, &text[at..]))?;
        found.push((ids.get(found.len())?.clone(), count));
        at += used;
        if at == text.len() {
            return (found.len() == ids.len()).then_some(found);
        }
        let gap = text[at..].iter().take_while(|c| matches!(c, ' ' | ',' | ';' | '|')).count();
        if gap == 0 {
            return None;
        }
        at += gap;
    }
}

/// Matches `pattern` at the start of `text`: `@` is a card number, `#` the count. A count beside
/// an `x` is one or two digits, 1 to 99; any other is one digit, 1 to 9.
fn eat(pattern: &str, text: &[char]) -> Option<(usize, u32)> {
    let marked = pattern.contains('x');
    let (mut at, mut count) = (0, 0);
    for p in pattern.chars() {
        if p == '#' {
            let run = text[at.min(text.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
            let digits: String = text[at..at + run].iter().collect();
            let ok = if marked { (1..=2).contains(&run) && !digits.starts_with('0') } else { run == 1 && digits != "0" };
            if !ok {
                return None;
            }
            count = digits.parse().ok()?;
            at += run;
        } else if text.get(at) == Some(&p) {
            at += 1;
        } else {
            return None;
        }
    }
    Some((at, count))
}

/// The line in lower case with one space between words, a single bullet gone, and each card
/// number (an art suffix with it) turned into `@`; and the numbers found, in capitals.
fn flatten(line: &str) -> (String, Vec<String>) {
    let mut t: Vec<char> = line.to_lowercase().replace('\u{d7}', "x").split_whitespace().collect::<Vec<_>>().join(" ").chars().collect();
    if matches!(t.first(), Some('-' | '*' | '\u{2022}')) {
        t.remove(0);
        while t.first() == Some(&' ') {
            t.remove(0);
        }
    }
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let (mut flat, mut ids, mut i) = (String::new(), Vec::new(), 0);
    while i < t.len() {
        let after_count = i >= 1 && t[i - 1] == 'x' && {
            let back = t[..i - 1].iter().rev().skip_while(|c| **c == ' ').count();
            let run = t[..back].iter().rev().take_while(|c| c.is_ascii_digit()).count();
            run > 0 && (run == back || !word(t[back - run - 1]))
        };
        let starts = t[i].is_ascii_lowercase() && (i == 0 || !word(t[i - 1]) || after_count);
        match starts.then(|| card_number_len(&t[i..])).flatten() {
            Some((len, base)) => {
                flat.push('@');
                ids.push(t[i..i + base].iter().collect::<String>().to_uppercase());
                i += len;
            }
            None => {
                flat.push(t[i]);
                i += 1;
            }
        }
    }
    (flat, ids)
}

/// The length of the card number at the start of `t` with its art suffix, and the length without
/// it. The next character must not run on from it, except an `x` and a digit. A number never starts
/// with an `x`.
fn card_number_len(t: &[char]) -> Option<(usize, usize)> {
    let letters = t.iter().take_while(|c| c.is_ascii_lowercase()).count();
    let digits = t[letters..].iter().take_while(|c| c.is_ascii_digit()).count();
    let at = letters + digits;
    if !(1..=4).contains(&letters) || digits > 2 || t.get(at) != Some(&'-') || t[0] == 'x' {
        return None;
    }
    let tail: String = t.get(at + 1..at + 4)?.iter().collect();
    let joker = tail == "jok" && letters == 1 && digits == 0 && t[0] == 'p';
    if !(joker || tail.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    let base = at + 4;
    let mut len = base;
    if t.get(len) == Some(&'_') && t.get(len + 1).is_some_and(|c| c.is_ascii_lowercase() && *c != 'x') {
        let more = t[len + 2..].iter().take_while(|c| c.is_ascii_digit()).count();
        if (1..=2).contains(&more) {
            len += 2 + more;
        }
    }
    let runs_on = t.get(len).is_some_and(|&c| c.is_alphanumeric() || c == '_') && !(t[len] == 'x' && t.get(len + 1).is_some_and(char::is_ascii_digit));
    (!runs_on).then_some((len, base))
}

/// The digit rule: every digit of an accepted line belongs to a card number, its art suffix or a
/// count. Only a line with a marked count (an `x` beside a number) may hold digits in a name.
fn digits_belong(line: &str, cards: &[(String, u32)]) -> bool {
    let (flat, _) = flatten(line);
    let marked = {
        let t: Vec<char> = flat.chars().collect();
        (0..t.len()).any(|i| {
            t[i].is_ascii_digit()
                && (t[..i].iter().rev().find(|c| **c != ' ') == Some(&'x')
                    || t[i..].iter().find(|c| !c.is_ascii_digit() && **c != ' ') == Some(&'x'))
        })
    };
    if marked {
        return true;
    }
    let digits: Vec<u32> = flat.chars().filter_map(|c| c.to_digit(10)).collect();
    let total: u32 = cards.iter().map(|(_, n)| n).sum();
    if digits.is_empty() {
        return cards.len() == 1 && total == 1;
    }
    digits.iter().all(|d| (1..=9).contains(d)) && digits.iter().sum::<u32>() == total
}

/// Where the count at the start of a line ends (after a bullet), for a line made count first.
fn count_ends_at(line: &str) -> Option<usize> {
    let rest = line.trim_start_matches(['-', '*', '\u{2022}', ' ']);
    let lead = line.len() - rest.len();
    let x = |c: char| matches!(c, 'x' | 'X' | '\u{d7}');
    let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if digits == 0 {
        let after = rest.strip_prefix(x)?;
        let run = after.trim_start().find(|c: char| !c.is_ascii_digit())?;
        return (run > 0).then(|| lead + (rest.len() - after.trim_start().len()) + run);
    }
    let tail = rest[digits..].trim_start();
    let marked = tail.starts_with(x);
    Some(lead + digits + if marked { rest[digits..].len() - tail.len() + tail.chars().next()?.len_utf8() } else { 0 })
}

/// A line made on purpose from counts, names, and numbers, with the cards it must read as when it
/// is one of the shapes, or `None` when something was done to break it. The last value is whether
/// the end of the line is open to a name that holds digits.
fn made_line(rng: &mut Lcg) -> (String, Option<Vec<(String, u32)>>, bool) {
    const IDS: [&str; 10] = ["OP09-089", "op09-095", "EB05-046", "ST27-003", "P-117", "PRB02-015", "P-JOK", "Op13-079", "OP09-089_p1", "st10-001_p12"];
    const WORDS: [&str; 6] = ["Stronger", "Catarina Devon", "Marshall D. Teach", "Donquixote Doflamingo", "Dracule Mihawk", "Mr. Foo's"];
    const WITH_DIGITS: [&str; 6] = ["Baby 5", "Mr. 9", "20 Doctors", "GERMA 66", "Dragon No.13", "30 Million Volt Thunderbird"];
    const WITH_X: [&str; 3] = ["X. Drake", "X Caliber", "X Calibur"];
    const PRICES: [&str; 6] = [" $1.50", " 1.20", " 2,50 \u{20ac}", " 98%", " 3/4", " (093)"];
    const BROKEN: [&str; 8] = ["OP09-0895", "OP09-08", "OP09\u{2011}089", "OP09-089SR", "ABCDE01-001", "OP09-089Stronger", "xOP09-089", "XOP09-089"];
    const SECOND_COUNTS: [&str; 9] = [" x2", " x 2", " 2x", " 2 x", "\tx3", " (2)", "; x2", ", 4x", " 2"];
    const LINKS: [&str; 6] = [" https://example.com/OP09-089", " www.example.com", " http://e.com/a", "[x](https://e.com/a) ", "WWW.E.COM ", "https://e.com/ "];
    const ROWS: [&str; 5] = ["7. ", "#7 ", "7) ", "7: ", "7\u{ff0e} "];
    let marked_value = |rng: &mut Lcg| [1u32, 2, 4, 9, 10, 12, 50, 99][rng.below(8)];
    let plain_value = |rng: &mut Lcg| 1 + rng.below(9) as u32;
    let canon = |id: &str| id.split('_').next().unwrap_or(id).to_ascii_uppercase();
    let one = |id: &str, count: u32| Some(vec![(canon(id), count)]);
    let id = rng.pick(&IDS);
    let sp = |rng: &mut Lcg| rng.pick(&[" ", " ", "\t", "\u{a0}"]);
    let x = |rng: &mut Lcg| rng.pick(&["x", "x", "X", "\u{d7}"]);
    let mut line: String;
    let mut expect: Option<Vec<(String, u32)>>;
    let mut open_tail = false;
    let mut count_first = false;
    let mut single = true;
    match rng.below(9) {
        0 => {
            let (m, gap, mark) = (marked_value(rng), rng.pick(&["", " "]), x(rng));
            line = match rng.below(5) {
                0 | 1 => format!("{m}{gap}{mark}{}{id}", rng.pick(&["", " ", "  "])),
                2 => format!("{mark}{gap}{m} {id}"),
                3 => format!("{m}{gap}{mark},{}{id}", rng.pick(&["", " "])),
                _ => {
                    open_tail = true;
                    format!("{m}{gap}{mark} {id} {}", rng.pick(&WITH_X))
                }
            };
            expect = one(id, m);
            count_first = true;
        }
        1 => {
            let c = plain_value(rng);
            line = match rng.below(4) {
                0 | 1 => format!("{c}{}{id}", sp(rng)),
                _ => format!("{c},{}{id}", rng.pick(&["", " "])),
            };
            expect = one(id, c);
            count_first = true;
        }
        2 => {
            let m = marked_value(rng);
            let name = match rng.below(4) {
                0 => rng.pick(&WORDS),
                1 => rng.pick(&WITH_X),
                _ => rng.pick(&WITH_DIGITS),
            };
            line = if rng.below(4) == 0 { format!("x{m} {id} {name}") } else { format!("{m}x {id} {name}") };
            expect = one(id, m);
            open_tail = true;
            count_first = true;
        }
        3 => {
            let inner = rng.below(2) == 0;
            let number = if inner { format!("({id})") } else { id.to_owned() };
            if rng.below(2) == 0 {
                let c = plain_value(rng);
                let name = if rng.below(3) == 0 { rng.pick(&WITH_X) } else { rng.pick(&WORDS) };
                line = format!("{c} {name} {number}");
                expect = one(id, c);
            } else {
                let (m, name) = (marked_value(rng), rng.pick(&WITH_DIGITS));
                line = if rng.below(4) == 0 { format!("x{m} {name} {number}") } else { format!("{m}x {name} {number}") };
                expect = one(id, m);
            }
            count_first = true;
        }
        4 => {
            let m = marked_value(rng);
            let c = plain_value(rng);
            let form = rng.below(13);
            line = match form {
                0 => format!("{id}{}{m}", x(rng)),
                1 => format!("{id} {}{m}", x(rng)),
                2 => format!("{id}{}{c}", rng.pick(&[" ", "\t", ",", ", "])),
                3 => format!("{id} ({c})"),
                4 => format!("{id} [{c}]"),
                5 => format!("{id} (x{m})"),
                6 => format!("{id} {} {m}", x(rng)),
                7 => format!("{id} {m}{}", x(rng)),
                8 => format!("{id} {m} {}", x(rng)),
                9 => format!("{id}:{}{c}", rng.pick(&["", " "])),
                10 => format!("{id}:{}{}{m}", rng.pick(&["", " "]), x(rng)),
                11 => format!("{id}:{}{m}{}", rng.pick(&["", " "]), x(rng)),
                _ => format!("{id}({c})"),
            };
            expect = one(id, if matches!(form, 2 | 3 | 4 | 9 | 12) { c } else { m });
        }
        5 => {
            let m = marked_value(rng);
            let name = match rng.below(4) {
                0 => rng.pick(&WORDS),
                1 => rng.pick(&WITH_X),
                _ => rng.pick(&WITH_DIGITS),
            };
            line = match rng.below(4) {
                0 => format!("{id} {name} {m}{}", x(rng)),
                1 => format!("{id} {name} {} {m}", x(rng)),
                _ => format!("{id} {name} x{m}"),
            };
            expect = one(id, m);
        }
        6 => {
            let words = ["Leader:", "Marshall.D.Teach", "four", "two copies of", "a card, called", "\u{1f534}\u{1f534}"];
            line = format!("{} {id} {}", rng.pick(&words), rng.pick(&["", "Catarina", "(the best)"]));
            line = line.trim().to_owned();
            expect = one(id, 1);
        }
        7 => {
            let mut parts = Vec::new();
            let mut cards = Vec::new();
            let want = 2 + rng.below(3);
            while parts.len() < want {
                let id = rng.pick(&IDS);
                if cards.iter().any(|(known, _)| *known == canon(id)) {
                    continue;
                }
                let (m, c) = (marked_value(rng), plain_value(rng));
                let (piece, n) = match rng.below(3) {
                    0 => (format!("{m}x{id}"), m),
                    1 => (format!("{m} x {id}"), m),
                    _ => (format!("{c} {id}"), c),
                };
                parts.push(piece);
                cards.push((canon(id), n));
            }
            let mut text = parts[0].clone();
            for part in &parts[1..] {
                text += rng.pick(&[" ", ", ", ",", ";", " | ", "\t", "; "]);
                text += part;
            }
            line = text;
            expect = Some(cards);
            single = false;
        }
        _ => {
            line = id.to_owned();
            expect = one(id, 1);
        }
    }
    if rng.below(5) == 0 {
        line = format!("{}{line}", rng.pick(&["- ", "* ", "\u{2022} ", "  ", "-"]));
    }
    if rng.below(8) == 0 {
        line += rng.pick(&[",", ";"]);
        if !single {
            expect = None;
        }
    }
    if rng.below(3) == 0 {
        match rng.below(8) {
            0 => {
                line = format!("{}{line}", rng.pick(&ROWS));
                expect = None;
            }
            1 => {
                line += rng.pick(&PRICES);
                expect = None;
            }
            2 => {
                let dashless = match rng.below(4) {
                    0 => id.replacen('-', "", 1),
                    1 => id.replacen('-', " ", 1),
                    _ => rng.pick(&BROKEN).to_owned(),
                };
                line = line.replacen(id, &dashless, 1);
                expect = None;
            }
            3 if !open_tail => {
                line += rng.pick(&[" 3", " 33", " 4.5", "\t5"]);
                expect = None;
            }
            4 => {
                line += rng.pick(&SECOND_COUNTS[..if open_tail { 8 } else { 9 }]);
                expect = None;
            }
            5 => {
                let link = rng.pick(&LINKS);
                line = if link.ends_with(' ') { format!("{link}{line}") } else { format!("{line}{link}") };
                expect = None;
            }
            6 if count_first => {
                if let Some(end) = count_ends_at(&line) {
                    line.insert_str(end, rng.pick(&["\n", "\n\n", "\n \n"]));
                    expect = None;
                }
            }
            _ => {
                line = format!("{} {line}", rng.pick(&["22", "100", "0", "1.5", "07"]));
                expect = None;
            }
        }
    }
    (line, expect, open_tail)
}

fn merged(cards: &[(String, u32)]) -> Vec<(String, u32)> {
    let mut out: Vec<(String, u32)> = Vec::new();
    for (id, n) in cards {
        match out.iter_mut().find(|(known, _)| known == id) {
            Some(entry) => entry.1 += n,
            None => out.push((id.clone(), *n)),
        }
    }
    out
}

/// Lines built from counts, names with digits, prices, row numbers, broken numbers, second counts,
/// links and real numbers. Each is either listed back, or its digits all belong and its counts are
/// those of the second reader. Lines made as one of the shapes must be read, with the counts they
/// were made from. A link is always listed back, and so is a count broken off from its card.
#[test]
fn a_line_is_listed_back_or_its_digits_belong_and_its_counts_are_the_second_readers() {
    let mut rng = Lcg(2026_1219);
    let (mut accepted, mut listed, mut by_name, mut links, mut broken_off) = (0, 0, 0, 0, 0);
    for round in 0..160_000 {
        let (line, expect, open_tail) = made_line(&mut rng);
        let (deck, unread) = DeckList::read(&format!("1xOP01-001\n{line}\n"));
        let context = || format!("round {round}: {line:?} (open tail {open_tail}) -> {deck:?} {unread:?}");
        assert!(deck.leader.as_deref() == Some("OP01-001"), "{}", context());
        let has_link = line.to_lowercase().contains("://") || line.to_lowercase().contains("www.");
        if line.contains('\n') {
            broken_off += 1;
            let lines: Vec<&str> = line.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            assert_eq!(unread, lines, "a count and the card after it: {}", context());
            assert!(deck.cards.is_empty(), "{}", context());
            continue;
        }
        if has_link {
            links += 1;
            assert_eq!(unread, [line.trim()], "a link is listed back: {}", context());
        }
        if !unread.is_empty() {
            assert_eq!(unread, [line.trim()], "{}", context());
            assert!(deck.cards.is_empty(), "a listed line keeps nothing: {}", context());
            if let Some(cards) = &expect {
                panic!("a line made as a shape was listed: {cards:?}: {}", context());
            }
            listed += 1;
            continue;
        }
        accepted += 1;
        let got: Vec<(String, u32)> = deck.cards.iter().map(|(id, n)| (id.clone(), u32::from(*n))).collect();
        assert!(!got.is_empty(), "{}", context());
        assert!(digits_belong(&line, &got), "{}", context());
        match second_reader(&line) {
            Some(second) => assert_eq!(merged(&second), got, "second reader: {}", context()),
            None => {
                by_name += 1;
                let made = expect.unwrap_or_else(|| panic!("accepted, with a name, but made as a broken line: {}", context()));
                assert_eq!(merged(&made), got, "{}", context());
            }
        }
    }
    eprintln!("{accepted} accepted ({by_name} with a name), {listed} listed back, {links} with a link, {broken_off} broken off after the count");
    assert!(accepted > 30_000 && listed > 10_000 && by_name > 5_000 && links > 1_000 && broken_off > 1_000);
}

#[test]
fn a_line_that_cant_be_read_is_listed_with_its_number() {
    let (deck, unread) = DeckList::read_numbered("1xOP09-081\r\n\r\njunk\n4xOP09-089\r+4xOP09-095\r\n");
    assert_eq!(deck.cards, [("OP09-089".to_owned(), 4)]);
    assert_eq!(unread, [(3, "junk".to_owned()), (5, "+4xOP09-095".to_owned())]);
}

#[test]
fn an_unknown_card_in_the_leaders_place_is_not_one_of_the_fifty() {
    let db = db();
    let (deck, unread) = DeckList::read(&BLACKBEARD.replacen("1xOP09-081", "1xOP99-001", 1));
    assert!(unread.is_empty());
    assert_eq!(problems(&deck, &db), ["No Leader", "OP99-001 isn't in the card list"]);

    let late_leader = DeckList { leader: Some("OP99-001".to_owned()), cards: vec![("OP09-081".to_owned(), 1)], ..deck.clone() };
    let found = problems(&late_leader, &db);
    assert!(found.contains(&"1 of 50 cards".to_owned()), "a Leader elsewhere makes it an ordinary card: {found:?}");
}

#[test]
fn putting_the_leader_first_joins_the_cards_it_moves() {
    let db = db();
    for text in ["1xOP09-089\n1xOP09-081\n3xOP09-089\n", "1xOP09-089\n2xOP09-081\n", "4xOP09-089\n1xOP09-081\n"] {
        let fixed = DeckList::read(text).0.with_leader_first(&db);
        let ids: Vec<&str> = fixed.cards.iter().map(|(id, _)| id.as_str()).collect();
        let mut once = ids.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(ids.len(), once.len(), "{text:?} -> {fixed:?}");
        assert_eq!(DeckList::read(&fixed.file_text()), (fixed.clone(), Vec::new()), "{text:?}");
    }
    let fixed = DeckList::read("1xOP09-089\n1xOP09-081\n3xOP09-089\n").0.with_leader_first(&db);
    assert_eq!(fixed.leader.as_deref(), Some("OP09-081"));
    assert_eq!(fixed.cards, [("OP09-089".to_owned(), 4)]);
}

#[test]
fn fifty_three_cards_and_two_leaders_are_named_not_trimmed() {
    let mut deck = list(BLACKBEARD);
    set_copies(&mut deck, "OP09-089", 4);
    set_copies(&mut deck, "OP09-100", 3);
    set_copies(&mut deck, "OP13-079", 1);
    let found = problems_of(&deck);
    assert!(found.contains(&"53 of 50 cards".to_owned()), "{found:?}");
    assert!(found.contains(&"2 Leaders".to_owned()), "{found:?}");
}

#[test]
fn a_leader_anywhere_in_a_pasted_list_is_found() {
    let db = db();
    let paste = |lines: &[&str]| lines.iter().map(|l| format!("{l}\n")).collect::<String>();
    let mut rest: Vec<&str> = BLACKBEARD.lines().skip(1).collect();
    rest.push("1xOP09-081");
    let (deck, _) = DeckList::read(&paste(&rest));
    assert_eq!(deck.leader, None, "a first line with four copies isn't a Leader");
    let fixed = deck.with_leader_first(&db);
    assert_eq!(fixed.leader.as_deref(), Some("OP09-081"));
    assert_eq!(problems(&fixed, &db), Vec::<String>::new());

    rest.retain(|l| !l.starts_with("1xPRB02"));
    rest.insert(0, "1xPRB02-015");
    let (deck, _) = DeckList::read(&paste(&rest));
    assert_eq!(deck.leader.as_deref(), Some("PRB02-015"), "the first line is the Leader's place, by position");
    let fixed = deck.with_leader_first(&db);
    assert_eq!(fixed.leader.as_deref(), Some("OP09-081"));
    assert_eq!(fixed.cards[0], ("PRB02-015".to_owned(), 1));
    assert_eq!(problems(&fixed, &db), Vec::<String>::new());

    let already = list(BLACKBEARD);
    assert_eq!(already.clone().with_leader_first(&db), already);
}

#[test]
fn the_file_reads_back_as_written() {
    let mut deck = list(BLACKBEARD);
    deck.format = DeckFormat::Unlimited;
    let text = deck.file_text();
    assert!(text.starts_with("// Unlimited\n1xOP09-081\n4xOP09-089\n"), "{text}");
    assert_eq!(DeckList::read(&text), (deck.clone(), Vec::new()));
    assert!(deck.copy_text().starts_with("1xOP09-081\n4xOP09-089\n"));
    assert!(!deck.copy_text().contains('/'));
    assert_eq!(list(&list(BLACKBEARD).file_text()).file_text(), list(BLACKBEARD).file_text());
}

#[test]
fn an_unfinished_deck_reads_back_as_it_was() {
    for leader in [None, Some("OP09-081".to_owned())] {
        let deck = DeckList {
            format: DeckFormat::Unlimited,
            leader,
            cards: vec![("OP09-089".to_owned(), 1), ("OP99-001".to_owned(), 2)],
        };
        assert_eq!(DeckList::read(&deck.file_text()), (deck.clone(), Vec::new()), "{}", deck.file_text());
    }
    let empty = DeckList::default();
    assert_eq!(DeckList::read(&empty.file_text()), (empty, Vec::new()));
}

#[test]
fn an_unknown_card_stays_in_the_file() {
    let (deck, unread) = DeckList::read("1xOP09-081\n2xOP99-001\n");
    assert!(unread.is_empty());
    assert!(deck.file_text().contains("2xOP99-001\n"));
    assert!(deck.copy_text().contains("2xOP99-001\n"));
}

#[test]
fn the_reader_takes_what_the_sim_writes() {
    let sim = "1xOP09-081\n4xOP09-089_p1\n1x DON!! x10\n/ comment\n";
    let (deck, unread) = DeckList::read(sim);
    assert_eq!(unread, Vec::<String>::new());
    assert_eq!(deck.leader.as_deref(), Some("OP09-081"));
    assert_eq!(deck.cards, [("OP09-089".to_owned(), 4)]);
    let (empty, unread) = DeckList::read("");
    assert_eq!((empty, unread), (DeckList::default(), Vec::new()));
    let (bom, unread) = DeckList::read("\u{feff}1xOP09-081\r\n");
    assert_eq!((bom.leader.as_deref(), unread.len()), (Some("OP09-081"), 0));
}

#[test]
fn the_engine_skips_the_comment_lines_of_a_deck_file() {
    let db = db();
    let plain = optcg_cards::parse_deck(BLACKBEARD, &db).expect("the plain list is a deck");
    let mut deck = list(BLACKBEARD);
    deck.format = DeckFormat::Unlimited;
    assert_eq!(optcg_cards::parse_deck(&deck.file_text(), &db).expect("the file is a deck"), plain);
    assert_eq!(optcg_cards::parse_deck(&deck.copy_text(), &db).expect("the copy is a deck"), plain);
    let error = optcg_cards::parse_deck("// note\ngarbage\n", &db).expect_err("not a deck");
    assert_eq!(error.to_string(), "deck line 2 is not NxCARDID: \"garbage\"");
}

/// The sim's own answers for a folder of decks, made once with `-optcgCheckDecks <folder>`: the
/// folder holds the `*.txt` decks and the `answers.json` the sim wrote, `{"deck.txt": {"Western":
/// true, "Unlimited": false}}`. Returns the decks where our rules and the sim's differ.
fn disagreements(folder: &std::path::Path, db: &CardDb) -> Vec<String> {
    let answers: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join("answers.json")).expect("answers.json")).expect("json");
    let answers = answers.as_object().expect("an object of decks");
    let mut differ = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .expect("fixture folder")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no decks in {folder:?}");
    for path in &files {
        let name = path.file_name().expect("name").to_string_lossy().into_owned();
        let sim = answers.get(&name).unwrap_or_else(|| panic!("the sim gave no answer for {name}"));
        let (list, unread) = DeckList::read(&std::fs::read_to_string(path).expect("deck"));
        for (style, format) in [("Western", DeckFormat::Standard), ("Unlimited", DeckFormat::Unlimited)] {
            let sim_says = sim[style].as_bool().unwrap_or_else(|| panic!("{name}: no {style} answer"));
            let found = problems(&DeckList { format, ..list.clone() }, db);
            let ours = unread.is_empty() && found.is_empty();
            if ours != sim_says {
                differ.push(format!("{name} as {style}: the sim says {sim_says}; ours {found:?} {unread:?}"));
            }
        }
    }
    differ
}

#[test]
fn same_answer_as_the_sim() {
    let folder = optcg_cards::repo_path("engine/crates/cards/tests/fixtures/sim-check-1.45b");
    if !folder.join("answers.json").exists() {
        eprintln!("skipped: {folder:?} has no answers.json yet (run the sim with -optcgCheckDecks and copy the folder here)");
        return;
    }
    let differ = disagreements(&folder, &db());
    assert!(differ.is_empty(), "{} decks differ:\n{}", differ.len(), differ.join("\n"));
}

#[test]
fn the_comparison_names_a_deck_the_sim_judges_differently() {
    let dir = std::env::temp_dir().join(format!("optcg-legal-compare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");
    let mut short = list(BLACKBEARD);
    set_copies(&mut short, "OP09-089", 3);
    std::fs::write(dir.join("a_whole.txt"), BLACKBEARD).expect("write");
    std::fs::write(dir.join("b_short.txt"), short.file_text()).expect("write");
    let answers = |whole: bool| {
        format!(r#"{{"a_whole.txt":{{"Western":{whole},"Unlimited":true}},"b_short.txt":{{"Western":false,"Unlimited":false}}}}"#)
    };
    std::fs::write(dir.join("answers.json"), answers(true)).expect("write");
    assert_eq!(disagreements(&dir, &db()), Vec::<String>::new());
    std::fs::write(dir.join("answers.json"), answers(false)).expect("write");
    let differ = disagreements(&dir, &db());
    assert_eq!(differ.len(), 1, "{differ:?}");
    assert!(differ[0].starts_with("a_whole.txt as Western: the sim says false"), "{differ:?}");
    std::fs::remove_dir_all(&dir).expect("clean up");
}

/// Every real name: the cards of 1.45b and 1.46b and the card text, each with a card number.
fn real_names() -> std::collections::BTreeSet<(String, String)> {
    let mut seen = std::collections::BTreeSet::new();
    for set in ["1.45b", "1.46b"] {
        let cards = std::fs::read_to_string(optcg_cards::repo_path(&format!("data/{set}/cards.jsonl"))).expect("cards");
        for line in cards.lines() {
            let Some((id, json)) = line.split_once('\t') else { continue };
            let name = serde_json::from_str::<serde_json::Value>(json).expect("json")["cardDefinition"]["characterName"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            if !id.is_empty() && id != "Don" && !name.is_empty() {
                seen.insert((id.to_owned(), name));
            }
        }
    }
    let text = std::fs::read_to_string(optcg_cards::repo_path("data/card_text.jsonl")).expect("card text");
    for line in text.lines() {
        let card: serde_json::Value = serde_json::from_str(line).expect("json");
        if let (Some(id), Some(name)) = (card["id"].as_str(), card["name"].as_str())
            && !id.is_empty()
            && !name.is_empty()
        {
            seen.insert((id.to_owned(), name.to_owned()));
        }
    }
    seen
}

/// Every real name, on the lines a person writes. A line is listed back or read with the count it
/// was written with: never another. A line with a marked count is never listed back for a real
/// name, whatever digits or x it holds.
#[test]
fn every_real_card_name_on_every_shape_is_listed_back_or_read_right() {
    let seen = real_names();
    assert!(seen.len() > 3000, "{} cards", seen.len());
    let names: std::collections::BTreeSet<&String> = seen.iter().map(|(_, name)| name).collect();
    assert!(names.len() > 1600 && names.iter().any(|n| n.as_str() == "X. Drake"), "{} names", names.len());
    let (mut wrong, mut read, mut listed, mut symbols) = (Vec::new(), 0, 0, 0);
    for (id, name) in &seen {
        if !name.chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || ".,'\u{2019}!&:?\"()\u{2022}-".contains(c)) {
            symbols += 1;
            continue;
        }
        let marked = [
            (format!("4x {id} {name}"), 4),
            (format!("4x{id} {name}"), 4),
            (format!("4 x {id} {name}"), 4),
            (format!("4x {name} {id}"), 4),
            (format!("4x {name} ({id})"), 4),
            (format!("{id} {name} x4"), 4),
            (format!("{id} {name} x 4"), 4),
            (format!("{id} {name} 4x"), 4),
            (format!("{id} {name} 4 x"), 4),
            (format!("x4 {id} {name}"), 4),
            (format!("x4 {name} {id}"), 4),
            (format!("{id} {name} x4,"), 4),
        ];
        for (line, want) in marked {
            let (deck, unread) = DeckList::read(&format!("1xOP01-001\n{line}\n"));
            if !unread.is_empty() || deck.cards != [(id.to_ascii_uppercase(), want)] {
                wrong.push(format!("a marked count, not read: {line:?} -> {:?} {unread:?}", deck.cards));
            }
        }
        let lines = [
            (format!("4 {name} ({id})"), 4),
            (format!("4 {id} {name}"), 4),
            (format!("4 {name} {id}"), 4),
            (format!("{id} {name}"), 1),
            (format!("{name} {id}"), 1),
            (format!("{name} ({id})"), 1),
            (format!("4x{id} 2x{id}"), 6),
        ];
        for (line, want) in lines {
            let (deck, unread) = DeckList::read(&format!("1xOP01-001\n{line}\n"));
            if !unread.is_empty() {
                listed += 1;
                if name.chars().all(|c| !c.is_ascii_digit()) {
                    wrong.push(format!("a name with no digit, listed: {line:?}"));
                }
                continue;
            }
            read += 1;
            let ok = deck.cards.len() == 1 && deck.cards[0] == (id.to_ascii_uppercase(), want);
            if !ok {
                wrong.push(format!("{line:?} -> {:?}", deck.cards));
            }
        }
        for line in [
            format!("{name} ({id}) x4"),
            format!("{name} {id} x4"),
            format!("{id} {name} (4)"),
            format!("{id} {name} 4"),
            format!("{id} {name}: 4"),
            format!("{id} {name} x4 x2"),
        ] {
            let (deck, unread) = DeckList::read(&format!("1xOP01-001\n{line}\n"));
            if unread.is_empty() && name.chars().all(|c| !c.is_ascii_digit()) && !deck.cards.is_empty() {
                wrong.push(format!("not a shape, yet read: {line:?} -> {:?}", deck.cards));
            }
        }
    }
    eprintln!("{} cards, {} names, {read} lines read, {listed} listed back, {symbols} cards with a symbol in the name left out", seen.len(), names.len());
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_count_alone_on_a_line_sends_it_and_the_card_after_it_back() {
    type Case = (&'static str, Option<&'static str>, &'static [(&'static str, u8)], &'static [(usize, &'static str)]);
    let cases: [Case; 12] = [
        ("1xOP09-081\n4\nOP09-089\n", Some("OP09-081"), &[], &[(2, "4"), (3, "OP09-089")]),
        ("1xOP09-081\n4x\nOP09-089 Catarina Devon\n", Some("OP09-081"), &[], &[(2, "4x"), (3, "OP09-089 Catarina Devon")]),
        ("1xOP09-081\nx4\nOP09-089\n", Some("OP09-081"), &[], &[(2, "x4"), (3, "OP09-089")]),
        ("1xOP09-081\n  4 x  \nCatarina Devon (OP09-089)\n", Some("OP09-081"), &[], &[(2, "4 x"), (3, "Catarina Devon (OP09-089)")]),
        ("1xOP09-081\n4\n\n   \n\nOP09-089\n", Some("OP09-081"), &[], &[(2, "4"), (6, "OP09-089")]),
        ("1xOP09-081\n4\n5\nOP09-089\n", Some("OP09-081"), &[], &[(2, "4"), (3, "5"), (4, "OP09-089")]),
        ("1xOP09-081\n4\nOP09-089\nOP09-095\n", Some("OP09-081"), &[("OP09-095", 1)], &[(2, "4"), (3, "OP09-089")]),
        ("1xOP09-081\n4\n1xOP09-089\n", Some("OP09-081"), &[("OP09-089", 1)], &[(2, "4")]),
        ("1xOP09-081\n4\nOP09-089 x2\n", Some("OP09-081"), &[("OP09-089", 2)], &[(2, "4")]),
        ("1xOP09-081\nOP09-089\n4\n", Some("OP09-081"), &[("OP09-089", 1)], &[(3, "4")]),
        ("1xOP09-081\n4\n// note\nOP09-089\n", Some("OP09-081"), &[("OP09-089", 1)], &[(2, "4")]),
        ("4\nOP09-081\n4xOP09-089\n", None, &[("OP09-089", 4)], &[(1, "4"), (2, "OP09-081")]),
    ];
    for (text, leader, cards, unread) in cases {
        let (deck, got) = DeckList::read_numbered(text);
        let want: Vec<(usize, String)> = unread.iter().map(|&(n, line)| (n, line.to_owned())).collect();
        let held: Vec<(String, u8)> = cards.iter().map(|&(id, n)| (id.to_owned(), n)).collect();
        assert_eq!((deck.leader.as_deref(), deck.cards, got), (leader, held, want), "{text:?}");
    }
}

#[test]
fn a_name_that_is_a_lone_x_is_read_on_the_shapes_with_every_count() {
    for name in ["X. Drake", "X Caliber", "X Calibur"] {
        for m in 1..=99u8 {
            let mut lines = vec![
                format!("{m}x OP09-089 {name}"),
                format!("{m}xOP09-089 {name}"),
                format!("{m} x OP09-089 {name}"),
                format!("{m}x {name} OP09-089"),
                format!("{m}x {name} (OP09-089)"),
                format!("x{m} {name} OP09-089"),
                format!("{m} x {name} [OP09-089]"),
                format!("OP09-089 {name} x{m}"),
                format!("OP09-089 {name} x {m}"),
                format!("OP09-089 {name} {m}x"),
                format!("OP09-089 {name} {m} x"),
                format!("x{m} OP09-089 {name}"),
            ];
            if m <= 9 {
                lines.extend([
                    format!("{m} {name} OP09-089"),
                    format!("{m} OP09-089 {name}"),
                    format!("{m} {name} (OP09-089)"),
                ]);
            }
            for line in lines {
                let (deck, unread) = DeckList::read(&format!("1xOP01-001\n{line}\n"));
                assert!(unread.is_empty(), "{line:?} was listed back");
                assert_eq!(deck.cards, [("OP09-089".to_owned(), m)], "{line:?}");
            }
        }
    }
}

/// A line of one very long word, in shapes that take it for a name, a count or a card number, is
/// read in about the time it takes to read the same word with nothing else on the line, however
/// long it is. No clock is used: a reader that took the square of the length would be thousands of
/// times slower than that, and this one is within a few times.
#[test]
fn reading_takes_time_in_proportion_to_the_length_of_the_line() {
    const LONG: usize = 200_000;
    let best = |text: &str| {
        (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                std::hint::black_box(DeckList::read(std::hint::black_box(text)));
                start.elapsed()
            })
            .min()
            .expect("five runs")
    };
    let card = |i: usize| format!("{}{}-{:03}", (b'A' + (i / 26_000 % 26) as u8) as char, (b'A' + (i / 1_000 % 26) as u8) as char, i % 1_000);
    type Shape = (&'static str, Box<dyn Fn(usize) -> String>);
    let shapes: [Shape; 12] = [
        ("a name after a count and a card", Box::new(|n| format!("4x OP09-089 {}", "a".repeat(n)))),
        ("a name before the card", Box::new(|n| format!("4 {} (OP09-089)", "a".repeat(n)))),
        ("a name before a marked count", Box::new(|n| format!("OP09-089 {} x4", "a".repeat(n)))),
        ("digits as a name", Box::new(|n| format!("4x OP09-089 {}", "1".repeat(n)))),
        ("letters then digits", Box::new(|n| format!("4x OP09-089 ab{}", "1".repeat(n)))),
        ("a word of x", Box::new(|n| format!("4x OP09-089 {}", "x".repeat(n)))),
        ("a word of count and x", Box::new(|n| format!("4x OP09-089 {}", "4x".repeat(n / 2)))),
        ("a word of card numbers", Box::new(|n| format!("4x OP09-089 {}", "OP09-089".repeat(n / 8)))),
        ("one long word", Box::new(|n| "a".repeat(n))),
        ("one card among words", Box::new(|n| format!("{} OP09-089 {}", "word ".repeat(n / 10), "w ".repeat(n / 4)))),
        ("one card repeated", Box::new(|n| "4xOP09-089 ".repeat(n / 11))),
        ("many different cards", Box::new(move |n| (0..n / 11).map(|i| format!("1x{}", card(i))).collect::<Vec<_>>().join(" "))),
    ];
    let baseline = best(&"a".repeat(LONG));
    let mut slow = Vec::new();
    for (what, make) in &shapes {
        let took = best(&make(LONG));
        let times = took.as_secs_f64() / baseline.as_secs_f64().max(1e-4);
        eprintln!("{what}: {took:?} for {LONG} characters, {times:.1} times the plain word's {baseline:?}");
        if times > 50.0 {
            slow.push(format!("{what}: {took:?} for {LONG} characters, the plain word took {baseline:?}"));
        }
    }
    assert!(slow.is_empty(), "{}", slow.join("\n"));
}
