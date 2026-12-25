//! What each side of Play vs AI may choose, and what Start game would start. Nothing here draws.

use bevy::prelude::Resource;
use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::decks::{DeckChoice, DeckFile, Origin, readable_name};
use optcg_play::session::{First, GameSetup};

use crate::commands::AtRandom;
use crate::{Library, Whose};

/// What a side plays: a deck of the library, by its place in `Library.decks`, or one of the
/// playable ones that the game picks when it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    Deck(usize),
    Random,
}

/// One row of a side's dropdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entry {
    Deck(usize),
    Random,
}

/// The decks the AI plays on Play vs AI: its trained nets know only Rocks against Buggy (the
/// training in `python/` and `runs/`), so the AI's list holds these two and Random between them.
/// Luffy and Robin are in `decks/` but the AI was never trained on them.
const AI_DECKS: [&str; 2] = ["rocks", "buggy_user"];

fn places(library: &Library, origin: Origin) -> impl Iterator<Item = usize> + '_ {
    (0..library.decks.len()).filter(move |&i| library.decks[i].origin == origin)
}

/// What `side` may choose, in the order its dropdown lists it.
///
/// - Mine: my decks, then Random.
/// - The AI's: the two decks it is trained on, then Random. My own decks are not the AI's to play.
pub(crate) fn offered(library: &Library, side: Whose) -> Vec<Entry> {
    let origin = match side {
        Whose::Mine => Origin::Mine,
        Whose::Bots => Origin::Training,
    };
    places(library, origin)
        .filter(|&i| side == Whose::Mine || AI_DECKS.contains(&library.decks[i].file.name.as_str()))
        .map(Entry::Deck)
        .chain([Entry::Random])
        .collect()
}

/// How the page names a deck: a training deck by its readable name, any other by its file's name.
pub(crate) fn shown_name(deck: &DeckChoice) -> String {
    match deck.origin {
        Origin::Training => readable_name(&deck.file.name),
        _ => deck.file.name.clone(),
    }
}

/// The name of a deck a saved game says it was played with, as the page shows it: a deck of mine
/// by its own name, else a training deck by its readable one.
pub(crate) fn name_in_a_game(library: &Library, file_name: &str) -> String {
    match deck_named(library, file_name).map(|i| &library.decks[i]) {
        Some(deck) => shown_name(deck),
        None => file_name.to_owned(),
    }
}

/// The two deck names a board's labels show, mine first: those the game itself names
/// (`Session::deck_names`, the decks whose cards it holds) as `name_in_a_game` shows them. A game
/// built around a table with no names shows its Leader's name.
pub(crate) fn deck_labels(library: &Library, board: &optcg_play::board::Board, names: &[String; 2]) -> [String; 2] {
    let shown = |name: &String, leader: &optcg_play::board::CardBox| {
        if name.is_empty() { leader.name.clone() } else { name_in_a_game(library, name) }
    };
    [shown(&names[0], &board.me.leader), shown(&names[1], &board.opp.leader)]
}

/// The decks of `side`'s dropdown that the engine can play, as places in `Library.decks`.
pub(crate) fn playable(library: &Library, side: Whose) -> Vec<usize> {
    offered(library, side)
        .into_iter()
        .filter_map(|entry| match entry {
            Entry::Deck(i) if library.decks[i].refusal.is_none() => Some(i),
            _ => None,
        })
        .collect()
}

/// The deck of this name that a flag or a saved game means: one of mine when both folders have it.
pub(crate) fn deck_named(library: &Library, name: &str) -> Option<usize> {
    let called = |i: &usize| library.decks[*i].file.name == name;
    let all = 0..library.decks.len();
    all.clone()
        .filter(called)
        .find(|&i| library.decks[i].origin == Origin::Mine)
        .or_else(|| all.into_iter().find(called))
}

/// The deck Random gives `side` in the game of `seed`: one of the playable decks, the same one
/// whenever the seed and the decks are the same. Each side draws from a stream of its own, so the
/// two picks don't depend on each other.
pub(crate) fn random_pick(seed: u64, side: Whose, playable: &[usize]) -> Option<usize> {
    let stream = match side {
        Whose::Mine => 0x6d79_5f64_6563_6b21,
        Whose::Bots => 0x626f_745f_6465_636b,
    };
    let count = u32::try_from(playable.len()).ok().filter(|&n| n > 0)?;
    Some(playable[Rng::new(seed ^ stream).below(count) as usize])
}

/// `random_pick` over the decks `side`'s dropdown offers.
pub(crate) fn random_deck(library: &Library, seed: u64, side: Whose) -> Option<DeckFile> {
    let at = random_pick(seed, side, &playable(library, side))?;
    Some(library.decks[at].file.clone())
}

/// The picks on Play vs AI. A deck is an index into `Library.decks`, and only a deck the engine
/// can play is ever picked.
#[derive(Resource)]
pub(crate) struct StartForm {
    mine: Option<Pick>,
    bots: Option<Pick>,
    /// Why a side has no deck chosen, when the deck it had is gone or can't be played any more.
    pub(crate) lost: [Option<String>; 2],
    pub(crate) first: First,
    pub(crate) seed: u64,
    /// The newest unfinished game's file, and the two decks it names as the page shows them.
    pub(crate) unfinished: Option<(std::path::PathBuf, [String; 2])>,
}

impl StartForm {
    /// The page's first picks: the decks of the newest saved game, `newest`, by name. A name that
    /// no playable deck of mine has gives my first playable deck. Without a game, or when its AI
    /// deck is gone, the AI plays Rocks, else its first playable deck.
    pub(crate) fn new(library: &Library, newest: Option<&[String; 2]>) -> StartForm {
        // The playable deck of this name in the side's own list.
        let found = |side: Whose, name: &str| playable(library, side).into_iter().find(|&i| library.decks[i].file.name == name);
        let mine = newest
            .and_then(|names| found(Whose::Mine, &names[0]))
            .or_else(|| playable(library, Whose::Mine).first().copied());
        let bots = newest
            .and_then(|names| found(Whose::Bots, &names[1]))
            .or_else(|| {
                let rocks = library.decks.iter().position(|d| d.origin == Origin::Training && d.file.name == "rocks");
                rocks.filter(|i| library.decks[*i].refusal.is_none())
            })
            .or_else(|| playable(library, Whose::Bots).first().copied());
        StartForm {
            mine: mine.map(Pick::Deck),
            bots: bots.map(Pick::Deck),
            lost: [None, None],
            first: First::CoinFlip,
            seed: 0,
            unfinished: None,
        }
    }

    pub(crate) fn pick(&self, side: Whose) -> Option<Pick> {
        match side {
            Whose::Mine => self.mine,
            Whose::Bots => self.bots,
        }
    }

    fn clear(&mut self, side: Whose) {
        match side {
            Whose::Mine => self.mine = None,
            Whose::Bots => self.bots = None,
        }
    }

    /// `side` plays this from now on.
    pub(crate) fn choose(&mut self, side: Whose, pick: Pick) {
        match side {
            Whose::Mine => self.mine = Some(pick),
            Whose::Bots => self.bots = Some(pick),
        }
        self.lost[side as usize] = None;
    }

    /// Why Start game can't be pressed: the sides that have no deck chosen, in words.
    pub(crate) fn why_not(&self, library: &Library) -> String {
        let say = |side: Whose| {
            if self.pick(side).is_some() {
                return None;
            }
            Some(match (&self.lost[side as usize], side) {
                (Some(why), _) => why.clone(),
                (None, Whose::Mine) if library.decks.iter().all(|d| d.origin != Origin::Mine) => "You have no deck yet.".to_owned(),
                (None, Whose::Mine) if playable(library, side).is_empty() => "None of your decks can be played.".to_owned(),
                (None, Whose::Mine) => "Pick your deck.".to_owned(),
                (None, Whose::Bots) if playable(library, side).is_empty() => "No deck can be played.".to_owned(),
                (None, Whose::Bots) => "Pick the AI's deck.".to_owned(),
            })
        };
        [Whose::Mine, Whose::Bots].into_iter().filter_map(say).collect::<Vec<_>>().join(" ")
    }

    /// The deck `side` plays in the game this form starts now, and whether Random picked it.
    fn deck(&self, library: &Library, side: Whose) -> Option<(DeckFile, bool)> {
        match self.pick(side)? {
            Pick::Deck(i) => Some((library.decks.get(i)?.file.clone(), false)),
            Pick::Random => random_deck(library, self.seed, side).map(|file| (file, true)),
        }
    }

    /// The game Start game starts. I am always the seat that plays first in the file, P0.
    pub(crate) fn setup(&self, library: &Library) -> Option<(GameSetup, AtRandom)> {
        let (mine, random_mine) = self.deck(library, Whose::Mine)?;
        let (bots, random_bots) = self.deck(library, Whose::Bots)?;
        let setup = GameSetup { mine, bots, me: Seat::P0, first: self.first, seed: self.seed };
        Some((setup, AtRandom { mine: random_mine, bots: random_bots }))
    }

    /// A screenshot's pick: the deck of this name (a playable one in the side's own list), or Random.
    pub(crate) fn pick_for_shot(&mut self, library: &Library, side: Whose, name: &str, random: bool) {
        let from = playable(library, side);
        let deck = from.into_iter().find(|&i| library.decks[i].file.name == name);
        match if random { Some(Pick::Random) } else { deck.map(Pick::Deck) } {
            Some(pick) => self.choose(side, pick),
            None => {
                self.clear(side);
                self.lost[side as usize] = Some(format!("{name} isn't there any more. Pick a deck."));
            }
        }
    }

    /// Keeps each pick on the same deck after the deck list was read again: by name and where the
    /// deck lives, following the decks of mine that were renamed (old name first). A pick whose
    /// deck is gone or can't be played any more is cleared, and the side says why: nothing is
    /// chosen in its place. Random stays while some deck in its side's list can be played.
    pub(crate) fn rebind(&mut self, old: &[DeckChoice], new: &[DeckChoice], renames: &[(String, String)]) {
        for side in [Whose::Mine, Whose::Bots] {
            let in_its_list = |d: &DeckChoice| match side {
                Whose::Mine => d.origin == Origin::Mine,
                Whose::Bots => d.origin == Origin::Training && AI_DECKS.contains(&d.file.name.as_str()),
            };
            let any = new.iter().any(|d| d.refusal.is_none() && in_its_list(d));
            let kept = match self.pick(side) {
                None => continue,
                Some(Pick::Random) if any => Ok(Pick::Random),
                Some(Pick::Random) => Err("No deck can be played any more. Pick a deck.".to_owned()),
                Some(Pick::Deck(i)) => match old.get(i) {
                    None => Err("The deck isn't there any more. Pick a deck.".to_owned()),
                    Some(before) => {
                        let mut name = before.file.name.clone();
                        if before.origin == Origin::Mine {
                            for (from, to) in renames {
                                if *from == name {
                                    name.clone_from(to);
                                }
                            }
                        }
                        let shown = if before.origin == Origin::Training { readable_name(&name) } else { name.clone() };
                        match new.iter().position(|d| d.file.name == name && d.origin == before.origin) {
                            Some(at) => match &new[at].refusal {
                                None => Ok(Pick::Deck(at)),
                                Some(why) => Err(format!("{shown} can't be played any more ({}). Pick a deck.", crate::past_games::one_line(why))),
                            },
                            None => Err(format!("{shown} isn't there any more. Pick a deck.")),
                        }
                    }
                },
            };
            match kept {
                Ok(pick) => self.choose(side, pick),
                Err(why) => {
                    self.clear(side);
                    self.lost[side as usize] = Some(why);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(name: &str, origin: Origin) -> DeckChoice {
        DeckChoice {
            file: DeckFile { name: name.to_owned(), text: String::new() },
            origin,
            list: optcg_cards::DeckList::default(),
            refusal: None,
        }
    }

    fn library_of(decks: Vec<DeckChoice>) -> Library {
        let mut library = Library::load(&optcg_cards::repo_path("")).expect("the repo's card data");
        library.decks = decks;
        library
    }

    fn names(library: &Library, rows: &[Entry]) -> Vec<String> {
        rows.iter()
            .map(|row| match row {
                Entry::Deck(i) => library.decks[*i].file.name.clone(),
                Entry::Random => "Random".to_owned(),
            })
            .collect()
    }

    fn some_decks() -> Vec<DeckChoice> {
        vec![
            choice("rocks", Origin::Training),
            choice("Aaa", Origin::Mine),
            choice("buggy_user", Origin::Training),
            choice("Bbb", Origin::Mine),
        ]
    }

    #[test]
    fn each_side_is_offered_its_own_decks() {
        let library = library_of(some_decks());
        assert_eq!(names(&library, &offered(&library, Whose::Mine)), ["Aaa", "Bbb", "Random"], "mine: my decks, then Random");
        assert_eq!(
            names(&library, &offered(&library, Whose::Bots)),
            ["rocks", "buggy_user", "Random"],
            "the AI's: its training decks, then Random, and none of mine"
        );
        let none_of_mine = library_of(vec![choice("rocks", Origin::Training)]);
        assert_eq!(names(&none_of_mine, &offered(&none_of_mine, Whose::Bots)), ["rocks", "Random"]);
        assert_eq!(names(&none_of_mine, &offered(&none_of_mine, Whose::Mine)), ["Random"]);
    }

    #[test]
    fn the_ai_offers_only_the_two_decks_it_is_trained_on() {
        let mut decks = some_decks();
        decks.push(choice("luffy_rg", Origin::Training));
        decks.push(choice("robin_gy", Origin::Training));
        let library = library_of(decks);
        assert_eq!(names(&library, &offered(&library, Whose::Bots)), ["rocks", "buggy_user", "Random"]);
        assert_eq!(names(&library, &offered(&library, Whose::Mine)), ["Aaa", "Bbb", "Random"], "my list is not narrowed");
        for seed in 0..100 {
            let bots = random_deck(&library, seed, Whose::Bots).expect("a deck").name;
            assert!(["rocks", "buggy_user"].contains(&bots.as_str()), "Random stays within them: {bots}");
        }
    }

    #[test]
    fn random_draws_only_from_its_own_side() {
        let mut decks = some_decks();
        decks[3].refusal = Some("no Leader".to_owned());
        let library = library_of(decks);
        for seed in 0..200 {
            let mine = random_deck(&library, seed, Whose::Mine).expect("a deck of mine plays");
            assert_eq!(mine.name, "Aaa", "mine draws from my playable decks only");
            let bots = random_deck(&library, seed, Whose::Bots).expect("the AI has decks").name;
            assert!(["rocks", "buggy_user"].contains(&bots.as_str()), "{bots}");
        }
        let seen: std::collections::BTreeSet<String> =
            (0..200).filter_map(|seed| random_deck(&library, seed, Whose::Bots)).map(|f| f.name).collect();
        assert_eq!(seen.len(), 2, "every playable deck of the AI's list comes up: {seen:?}");
    }

    fn picked(library: &Library, form: &StartForm) -> [Option<String>; 2] {
        [Whose::Mine, Whose::Bots].map(|side| match form.pick(side) {
            Some(Pick::Deck(i)) => Some(library.decks[i].file.name.clone()),
            Some(Pick::Random) => Some("Random".to_owned()),
            None => None,
        })
    }

    #[test]
    fn the_page_opens_with_the_last_games_decks() {
        let mut decks = some_decks();
        decks.insert(0, DeckChoice { refusal: Some("no Leader".to_owned()), ..choice("Zzz", Origin::Mine) });
        let library = library_of(decks);
        let game = |a: &str, b: &str| [a.to_owned(), b.to_owned()];
        let form = StartForm::new(&library, Some(&game("Bbb", "buggy_user")));
        assert_eq!(picked(&library, &form), [Some("Bbb".to_owned()), Some("buggy_user".to_owned())], "the newest game's two decks");
        let form = StartForm::new(&library, Some(&game("rocks", "Aaa")));
        assert_eq!(picked(&library, &form), [Some("Aaa".to_owned()), Some("rocks".to_owned())], "a name no deck of mine has: my first playable deck; my deck is never the AI's");
        let form = StartForm::new(&library, Some(&game("Zzz", "gone")));
        assert_eq!(picked(&library, &form), [Some("Aaa".to_owned()), Some("rocks".to_owned())], "a deck that can't be played, and one that is gone");
        let form = StartForm::new(&library, None);
        assert_eq!(picked(&library, &form), [Some("Aaa".to_owned()), Some("rocks".to_owned())], "no game: my first deck and Rocks");
        let no_mine = library_of(vec![choice("rocks", Origin::Training), choice("buggy_user", Origin::Training)]);
        let form = StartForm::new(&no_mine, None);
        assert_eq!(picked(&no_mine, &form), [None, Some("rocks".to_owned())], "no deck of mine leaves my side empty");
        assert_eq!(form.why_not(&no_mine), "You have no deck yet.");
    }

    #[test]
    fn the_names_the_page_shows() {
        let library = library_of(vec![
            choice("rocks", Origin::Training),
            choice("buggy_user", Origin::Training),
            choice("luffy_rg", Origin::Training),
            choice("robin_gy", Origin::Training),
            choice("other_training", Origin::Training),
            choice("Blackbeard", Origin::Mine),
            choice("rocks", Origin::Mine),
        ]);
        let shown: Vec<String> = library.decks.iter().map(shown_name).collect();
        assert_eq!(shown, ["Rocks", "Buggy", "Luffy", "Robin", "other_training", "Blackbeard", "rocks"]);
        assert_eq!(name_in_a_game(&library, "luffy_rg"), "Luffy");
        assert_eq!(name_in_a_game(&library, "rocks"), "rocks", "a deck of mine with the name wins");
        assert_eq!(name_in_a_game(&library, "vanished"), "vanished");
    }

    #[test]
    fn a_name_in_both_folders_means_the_deck_of_mine() {
        let library = library_of(vec![
            choice("rocks", Origin::Training),
            choice("rocks", Origin::Mine),
            choice("buggy_user", Origin::Training),
        ]);
        assert_eq!(deck_named(&library, "rocks"), Some(1), "mine wins whatever the order");
        assert_eq!(deck_named(&library, "buggy_user"), Some(2), "a name in one folder finds it there");
        assert_eq!(deck_named(&library, "nobody"), None);
    }

    #[test]
    fn random_comes_from_the_seed_and_each_side_draws_alone() {
        let decks = [3, 5, 8, 9];
        assert_eq!(random_pick(7, Whose::Mine, &[]), None, "no deck, no pick");
        assert_eq!(random_pick(7, Whose::Mine, &[4]), Some(4));
        for seed in 0..50 {
            for side in [Whose::Mine, Whose::Bots] {
                let pick = random_pick(seed, side, &decks).expect("a pick");
                assert!(decks.contains(&pick));
                assert_eq!(random_pick(seed, side, &decks), Some(pick), "the same seed, the same pick");
            }
        }
        let picks = |side| -> std::collections::BTreeSet<usize> {
            (0..50).filter_map(|seed| random_pick(seed, side, &decks)).collect()
        };
        assert_eq!(picks(Whose::Mine).len(), 4, "every deck comes up for mine");
        assert_eq!(picks(Whose::Bots).len(), 4, "and for the AI's");
        let apart = (0..50).filter(|&s| random_pick(s, Whose::Mine, &decks) != random_pick(s, Whose::Bots, &decks)).count();
        assert!((20..=45).contains(&apart), "the two sides draw apart: {apart} of 50 differ");
    }
}
