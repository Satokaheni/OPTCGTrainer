//! What a click, a key or a button does to the deck's list, and the steps to take back. Nothing
//! here draws, so the rules can be tested without a screen.
//!
//! Every change returns whether it changed the list. A click that can't change it (a fifth copy)
//! writes nothing to the history and doesn't mark the deck as changed.

use std::collections::VecDeque;

use optcg_cards::{CardDb, CardDef, CardKind, DeckFormat, DeckList, fits_leader};

/// How many changes Undo takes back.
pub const UNDO_STEPS: usize = 50;
/// The copies of a card a deck may hold.
const PLAYSET: u8 = 4;
/// A deck's cards besides its Leader. A card that allows any number stops here.
const DECK_SIZE: u8 = 50;

/// The most copies a click puts in the deck: 4, or 50 for a card that allows any number.
pub fn copy_limit(def: &CardDef, db: &CardDb) -> u8 {
    if db.rules().any_number.contains(&def.id) { DECK_SIZE } else { PLAYSET }
}

/// The copies of the card in the list.
pub fn copies(list: &DeckList, id: &str) -> u8 {
    list.cards.iter().find(|(known, _)| known == id).map_or(0, |(_, n)| *n)
}

fn set_copies(list: &mut DeckList, id: &str, n: u8) {
    let at = list.cards.iter().position(|(known, _)| known == id);
    match (at, n) {
        (Some(at), 0) => {
            list.cards.remove(at);
        }
        (Some(at), n) => list.cards[at].1 = n,
        (None, 0) => {}
        (None, n) => list.cards.push((id.to_owned(), n)),
    }
}

/// A Leader taken from the list becomes the deck's, when it has none, or when the one it has is
/// an id the card list doesn't know, which nothing else could replace.
fn take_the_leader(list: &mut DeckList, def: &CardDef, db: &CardDb) -> bool {
    if list.leader.as_deref().is_some_and(|id| db.idx(id).is_some()) {
        return false;
    }
    list.leader = Some(def.id.clone());
    true
}

/// A click on a card of the list: one more copy, never past the limit. A Leader becomes the
/// deck's when it has none.
pub fn add(list: &mut DeckList, def: &CardDef, db: &CardDb) -> bool {
    if def.kind == CardKind::Leader {
        return take_the_leader(list, def, db);
    }
    let have = copies(list, &def.id);
    if have >= copy_limit(def, db) {
        return false;
    }
    set_copies(list, &def.id, have + 1);
    true
}

/// Shift and a click on a card of the list: up to 4 copies, or 4 more of a card that allows any
/// number. Never past the limit.
pub fn add_many(list: &mut DeckList, def: &CardDef, db: &CardDb) -> bool {
    if def.kind == CardKind::Leader {
        return take_the_leader(list, def, db);
    }
    let have = copies(list, &def.id);
    let limit = copy_limit(def, db);
    let want = if limit > PLAYSET { have.saturating_add(PLAYSET) } else { PLAYSET }.min(limit);
    if want <= have {
        return false;
    }
    set_copies(list, &def.id, want);
    true
}

/// A click on a card in the deck: one copy out.
pub fn take_one(list: &mut DeckList, id: &str) -> bool {
    let have = copies(list, id);
    if have == 0 {
        return false;
    }
    set_copies(list, id, have - 1);
    true
}

/// Shift and a click on a card in the deck: every copy out.
pub fn take_all(list: &mut DeckList, id: &str) -> bool {
    if copies(list, id) == 0 {
        return false;
    }
    set_copies(list, id, 0);
    true
}

/// Clear deck: the Leader and every card go, the format stays.
pub fn clear(list: &mut DeckList) -> bool {
    if list.leader.is_none() && list.cards.iter().all(|(_, n)| *n == 0) {
        return false;
    }
    list.leader = None;
    list.cards.clear();
    true
}

pub fn set_leader(list: &mut DeckList, id: &str) -> bool {
    if list.leader.as_deref() == Some(id) {
        return false;
    }
    list.leader = Some(id.to_owned());
    true
}

pub fn clear_leader(list: &mut DeckList) -> bool {
    list.leader.take().is_some()
}

pub fn set_format(list: &mut DeckList, format: DeckFormat) -> bool {
    if list.format == format {
        return false;
    }
    list.format = format;
    true
}

/// Puts `new` in the place of the list.
pub fn replace(list: &mut DeckList, new: DeckList) -> bool {
    if *list == new {
        return false;
    }
    *list = new;
    true
}

/// The cards the Leader can't use, each with its copies. Cards the card list doesn't know are
/// not judged. With no Leader there are none.
pub fn misfits(list: &DeckList, db: &CardDb) -> Vec<(String, u8)> {
    let Some(leader) = list.leader.as_deref().and_then(|id| db.idx(id)).map(|i| db.def(i)) else {
        return Vec::new();
    };
    list.cards
        .iter()
        .filter(|(_, n)| *n > 0)
        .filter(|(id, _)| db.idx(id).is_some_and(|i| !fits_leader(leader, db.def(i), list.format, db)))
        .cloned()
        .collect()
}

/// How many copies the Leader can't use.
pub fn misfit_copies(list: &DeckList, db: &CardDb) -> u32 {
    misfits(list, db).iter().map(|(_, n)| u32::from(*n)).sum()
}

/// Take them out: the cards the Leader can't use.
pub fn take_out_misfits(list: &mut DeckList, db: &CardDb) -> bool {
    let out: Vec<String> = misfits(list, db).into_iter().map(|(id, _)| id).collect();
    out.iter().fold(false, |any, id| take_all(list, id) | any)
}

/// The lists the deck had before each of its last changes, newest last.
#[derive(Clone, Debug, Default)]
pub struct History {
    steps: VecDeque<DeckList>,
}

impl History {
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn clear(&mut self) {
        self.steps.clear();
    }

    /// Runs `change` on the list. When it changed it, the list as it was is a step to take back,
    /// the oldest step goes after `UNDO_STEPS`, and this says so.
    pub fn edit(&mut self, list: &mut DeckList, change: impl FnOnce(&mut DeckList) -> bool) -> bool {
        let before = list.clone();
        if !change(list) {
            return false;
        }
        if self.steps.len() == UNDO_STEPS {
            self.steps.pop_front();
        }
        self.steps.push_back(before);
        true
    }

    /// Takes the last change back. Whether there was one.
    pub fn undo(&mut self, list: &mut DeckList) -> bool {
        match self.steps.pop_back() {
            Some(before) => {
                *list = before;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use optcg_cards::testing::set_db;

    use super::*;

    const STRONGER: &str = "OP09-089";
    const ANY: &str = "OP01-075";

    fn db() -> std::sync::Arc<CardDb> {
        set_db("1.45b")
    }

    fn def<'a>(db: &'a CardDb, id: &str) -> &'a CardDef {
        db.def(db.idx(id).expect("a card"))
    }

    #[test]
    fn a_click_never_goes_past_the_limit_of_copies() {
        let db = db();
        let mut list = DeckList::default();
        for want in 1..=4 {
            assert!(add(&mut list, def(&db, STRONGER), &db));
            assert_eq!(copies(&list, STRONGER), want);
        }
        assert!(!add(&mut list, def(&db, STRONGER), &db), "a fifth copy is no change");
        assert_eq!(copies(&list, STRONGER), 4);
        assert_eq!(copy_limit(def(&db, ANY), &db), 50, "a card that allows any number");
        for _ in 0..60 {
            add(&mut list, def(&db, ANY), &db);
        }
        assert_eq!(copies(&list, ANY), 50);
    }

    #[test]
    fn shift_fills_up_to_four_or_adds_four_of_an_any_number_card() {
        let db = db();
        let mut list = DeckList::default();
        assert!(add_many(&mut list, def(&db, STRONGER), &db));
        assert_eq!(copies(&list, STRONGER), 4);
        assert!(!add_many(&mut list, def(&db, STRONGER), &db), "already full");
        take_one(&mut list, STRONGER);
        take_one(&mut list, STRONGER);
        assert!(add_many(&mut list, def(&db, STRONGER), &db));
        assert_eq!(copies(&list, STRONGER), 4, "it fills up to 4, not 4 more");
        assert!(add_many(&mut list, def(&db, ANY), &db));
        assert_eq!(copies(&list, ANY), 4);
        assert!(add_many(&mut list, def(&db, ANY), &db));
        assert_eq!(copies(&list, ANY), 8, "4 more of a card that allows any number");
        for _ in 0..20 {
            add_many(&mut list, def(&db, ANY), &db);
        }
        assert_eq!(copies(&list, ANY), 50);
    }

    #[test]
    fn a_pasted_list_may_hold_more_and_a_click_adds_nothing_to_it() {
        let db = db();
        let (mut list, _) = DeckList::read("1xOP09-081\n6xOP09-089\n");
        assert_eq!(copies(&list, STRONGER), 6);
        assert!(!add(&mut list, def(&db, STRONGER), &db));
        assert!(!add_many(&mut list, def(&db, STRONGER), &db));
        assert!(take_one(&mut list, STRONGER));
        assert_eq!(copies(&list, STRONGER), 5, "a click in the deck still takes one out");
    }

    #[test]
    fn a_click_in_the_deck_takes_one_out_and_shift_takes_all_out() {
        let (mut list, _) = DeckList::read("1xOP09-081\n3xOP09-089\n2xOP09-095\n");
        assert!(take_one(&mut list, STRONGER));
        assert_eq!(copies(&list, STRONGER), 2);
        assert!(take_all(&mut list, STRONGER));
        assert_eq!(copies(&list, STRONGER), 0);
        assert!(list.cards.iter().all(|(id, _)| id != STRONGER), "no card with no copies is left in the list");
        assert!(!take_one(&mut list, STRONGER) && !take_all(&mut list, STRONGER), "nothing to take out");
    }

    #[test]
    fn a_leader_from_the_list_is_taken_only_while_there_is_none() {
        let db = db();
        let mut list = DeckList::default();
        assert!(add(&mut list, def(&db, "OP09-081"), &db));
        assert_eq!(list.leader.as_deref(), Some("OP09-081"));
        assert!(!add(&mut list, def(&db, "OP09-042"), &db) && !add_many(&mut list, def(&db, "OP09-042"), &db));
        assert!(clear_leader(&mut list) && !clear_leader(&mut list));
        assert!(set_leader(&mut list, "OP09-042") && !set_leader(&mut list, "OP09-042"));
    }

    #[test]
    fn clear_deck_empties_it_and_keeps_the_format() {
        let (mut list, _) = DeckList::read("// Unlimited\n1xOP09-081\n4xOP09-089\n");
        assert_eq!(list.format, DeckFormat::Unlimited);
        assert!(clear(&mut list));
        assert_eq!((list.leader.clone(), list.cards.len(), list.format), (None, 0, DeckFormat::Unlimited));
        assert!(!clear(&mut list), "an empty deck has nothing to clear");
    }

    #[test]
    fn cards_the_leader_cant_use_are_counted_and_taken_out() {
        let db = db();
        let (mut list, _) = DeckList::read("1xOP09-081\n4xOP09-089\n3xOP09-056\n2xOP09-048\n1xOP99-001\n");
        assert_eq!(misfit_copies(&list, &db), 5, "Mr. 3 and the Cross Guild card are not black: {:?}", misfits(&list, &db));
        assert!(take_out_misfits(&mut list, &db));
        assert_eq!(list.cards, [("OP09-089".to_owned(), 4), ("OP99-001".to_owned(), 1)], "an unknown card isn't judged");
        assert!(!take_out_misfits(&mut list, &db));
        list.leader = None;
        assert_eq!(misfit_copies(&list, &db), 0, "no Leader, nothing to fit");
    }

    #[test]
    fn undo_takes_back_each_change_and_keeps_fifty() {
        let db = db();
        let mut history = History::default();
        let mut list = DeckList::default();
        let start = list.clone();
        assert!(!history.undo(&mut list));
        assert!(!history.edit(&mut list, |l| take_one(l, STRONGER)), "no change, no step");
        assert!(history.is_empty());
        assert!(history.edit(&mut list, |l| add(l, def(&db, "OP09-081"), &db)));
        for _ in 0..3 {
            assert!(history.edit(&mut list, |l| add(l, def(&db, STRONGER), &db)));
        }
        assert_eq!(history.len(), 4);
        assert!(history.undo(&mut list));
        assert_eq!(copies(&list, STRONGER), 2);
        assert!(history.edit(&mut list, clear));
        assert!(history.undo(&mut list));
        assert_eq!((list.leader.as_deref(), copies(&list, STRONGER)), (Some("OP09-081"), 2), "Clear deck comes back");
        while history.undo(&mut list) {}
        assert_eq!(list, start);

        for n in 0..70u32 {
            let id = format!("OP09-{:03}", 1 + n);
            history.edit(&mut list, |l| {
                set_copies(l, &id, 1);
                true
            });
        }
        assert_eq!(history.len(), UNDO_STEPS, "the oldest steps go");
        let mut back = 0;
        while history.undo(&mut list) {
            back += 1;
        }
        assert_eq!(back, 50);
        assert_eq!(list.cards.len(), 20, "50 steps back from 70 cards leaves the first 20");
    }
}
