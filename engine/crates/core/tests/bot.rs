use optcg_cards::repo_path;
use optcg_cards::testing::real_db;
use optcg_cards::{CardDb, Deck, load_deck};
use optcg_core::bot::{RandomBot, play_out};
use optcg_core::{Game, Seat};

const CAP: usize = 1500;

fn decks(db: &CardDb) -> [Deck; 2] {
    let load = |f: &str| load_deck(&repo_path(f), db).expect("deck loads");
    [load("decks/rocks.txt"), load("decks/buggy_user.txt")]
}

fn game(seed: u64) -> Game {
    let db = real_db();
    let decks = decks(&db);
    let first = if seed.is_multiple_of(2) {
        Seat::P0
    } else {
        Seat::P1
    };
    Game::new(db, decks, first, seed).expect("Rocks and Buggy pass check_deck")
}

#[test]
fn bot_games_end() {
    let mut longest = 0;
    for seed in 0..200 {
        let mut g = game(seed);
        let mut choices = Vec::new();
        let ended = play_out(&mut g, &mut RandomBot::pair(seed), CAP, &mut choices);
        assert!(ended, "seed {seed} did not end in {CAP} decisions");
        assert!(
            g.outcome().is_some(),
            "seed {seed} ended without an outcome"
        );
        longest = longest.max(choices.len());
    }
    assert!(
        longest > 30,
        "200 games all shorter than {longest} decisions"
    );
}

#[test]
fn play_out_stops_at_the_cap() {
    let mut g = game(5);
    let mut choices = Vec::new();
    let ended = play_out(&mut g, &mut RandomBot::pair(5), 7, &mut choices);
    assert!(!ended);
    assert_eq!(choices.len(), 7);
    assert!(g.outcome().is_none());
}

#[test]
fn bot_choice_depends_only_on_its_seed_view_and_options() {
    let g = game(3);
    let actor = g.decision().actor;
    let view = g.view(actor);
    let options = &g.decision().options;
    let pick = |seed| {
        let mut bot = RandomBot::new(seed);
        (0..50)
            .map(|_| bot.choose(&view, options))
            .collect::<Vec<_>>()
    };
    assert_eq!(pick(9), pick(9));
    assert_ne!(pick(9), pick(10));
    assert!(pick(9).iter().all(|&i| i < options.len()));
}

#[test]
fn bot_picks_every_option_about_equally() {
    let g = game(3);
    let actor = g.decision().actor;
    let view = g.view(actor);
    let options = &g.decision().options;
    assert_eq!(options.len(), 2, "the mulligan offers keep and redraw");
    let mut bot = RandomBot::new(1);
    let mut hits = [0u32; 2];
    for _ in 0..2000 {
        hits[bot.choose(&view, options)] += 1;
    }
    assert!(hits.iter().all(|&h| (800..1200).contains(&h)), "{hits:?}");
}
