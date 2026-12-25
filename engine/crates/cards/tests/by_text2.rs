//! Round 2 of the cards that follow their printed text: the types and attributes the print gives, and the
//! settings of the cards whose words the sim's data does more or less than.

use optcg_cards::testing::set_db;

const TYPES: [(&str, &[u16], &[u16]); 15] = [
    ("OP14-106", &[4, 121], &[4, 27]),
    ("OP06-078", &[64, 94], &[109, 94]),
    ("OP10-078", &[23, 19], &[23]),
    ("OP13-039", &[0, 8, 108], &[0, 8, 2]),
    ("OP17-037", &[48, 5], &[48]),
    ("OP17-069", &[6, 2], &[6]),
    ("ST25-004", &[137, 5], &[137]),
    ("EB04-005", &[15, 8, 19], &[15, 8]),
    ("EB04-014", &[30, 39], &[30, 40]),
    ("OP11-073", &[65, 5], &[65]),
    ("ST20-005", &[65, 5], &[65]),
    ("OP09-068", &[0, 4], &[0]),
    ("OP09-039", &[67, 0, 8], &[67, 0]),
    ("OP09-040", &[67, 0, 8], &[67, 0]),
    ("ST08-009", &[61], &[68]),
];

/// The types the official card list and the printed text give, as the sim's category numbers (Strike 0,
/// Slash 1, Ranged 2, Special 3, Wisdom 4 for the attributes). The sim's own are kept for the replay.
#[test]
fn a_card_has_the_types_of_its_print() {
    let db = set_db("1.46b");
    for (id, print, sim) in TYPES {
        let def = db.def(db.idx(id).expect(id));
        assert_eq!(def.categories, print, "{id}");
        assert_eq!(def.sim_card.as_ref().map(|s| s.categories.as_slice()), Some(sim), "{id}: the sim's");
        assert!(def.unsupported.iter().all(|u| !u.starts_with("byText")), "{id}: {:?}", def.unsupported);
    }
}

const ATTRIBUTES: [(&str, u8, u8); 15] = [
    ("EB01-015", 3, 0),
    ("EB02-047", 0, 4),
    ("OP08-064", 1, 0),
    ("OP10-017", 2, 0),
    ("OP12-044", 3, 0),
    ("OP16-044", 3, 0),
    ("P-082", 3, 0),
    ("EB03-009", 4, 5),
    ("OP07-024", 4, 3),
    ("OP07-091", 3, 0),
    ("OP11-100", 4, 3),
    ("OP12-021", 4, 1),
    ("OP16-068", 4, 1),
    ("OP17-047", 1, 3),
    ("EB03-056", 3, 2),
];

#[test]
fn a_card_has_the_attribute_of_its_print() {
    let db = set_db("1.46b");
    for (id, print, sim) in ATTRIBUTES {
        let def = db.def(db.idx(id).expect(id));
        assert_eq!(def.attributes, [print], "{id}");
        assert_eq!(def.sim_card.as_ref().map(|s| s.attributes.as_slice()), Some(&[sim][..]), "{id}: the sim's");
    }
}

/// The sim's own reading comes back on `as_the_sim`, for the replay's twin.
#[test]
fn the_sims_types_come_back_on_the_sims_cards() {
    let db = set_db("1.46b").as_the_sim();
    let salome = db.def(db.idx("OP14-106").unwrap());
    assert_eq!(salome.categories, [4, 27]);
    assert!(salome.sim_card.is_none());
}

/// The settings the lines change, read from the data with the correction in.
#[test]
fn the_corrected_settings_are_in_the_cards() {
    let db = set_db("1.46b");
    let step = |id: &str, ability: usize, step: usize| db.def(db.idx(id).expect(id)).actions[ability].steps[step].clone();
    assert!(step("ST09-015", 0, 4).effect.forced_face_up && step("ST09-015", 0, 5).effect.forced_face_up, "ST09-015: the Character goes face up");
    assert!(step("OP08-054", 0, 2).effect.reveal_top_deck_to_opponent, "OP08-054: the revealed card is shown");
    assert_eq!(step("OP10-081", 0, 2).effect.mill_deck, 2, "OP10-081: 2 cards");
    assert!(step("OP10-058", 0, 2).details.has_previous_targets, "OP10-058: rested only beside another");
    assert_eq!(step("ST38-001", 1, 0).targets[0].original_cost_or_more, 3);
    assert_eq!(step("ST38-001", 1, 0).targets[0].cost_or_more, 0);
    assert!(!db.def(db.idx("ST06-006").unwrap()).actions[0].proc.once_per_turn);
    assert!(db.def(db.idx("OP07-042").unwrap()).actions[0].proc.only_opp_actions);
    assert_eq!(db.def(db.idx("OP07-042").unwrap()).actions[0].proc.leader_category_required, [19]);
}
