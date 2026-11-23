//! Why a card on the table can't do something right now, in the engine's own words.

use optcg_core::{Action, Game, Seat, Uid};

use crate::board::{Board, CardBox, build_board};
use crate::options::{my_options, option_card};

/// Rules whose answers say nothing a player needs: the action belongs to another part of the
/// turn, or the card has no such ability.
const SKIPPED: [&str; 2] = ["wrong_phase", "no_ability"];

#[derive(Clone, Copy, PartialEq)]
enum Place {
    MyHand,
    MyLeaderOrCharacter,
    MyStage,
    /// The other side's table, a card on the tray or the card resolving: a card I can only be
    /// asked to choose.
    OnlyChoosable,
}

/// Where `uid` is on the screen `board` draws, or `None` when the screen doesn't show it.
fn place_of(board: &Board, uid: Uid) -> Option<Place> {
    let is = |b: &CardBox| b.uid == Some(uid);
    if board.me.hand.iter().any(is) {
        Some(Place::MyHand)
    } else if is(&board.me.leader) || board.me.characters.iter().any(is) {
        Some(Place::MyLeaderOrCharacter)
    } else if board.me.stage.iter().any(is) {
        Some(Place::MyStage)
    } else if board.find(uid).is_some() {
        Some(Place::OnlyChoosable)
    } else {
        None
    }
}

/// One line for each thing `me` might try with this card that the engine refuses, as
/// `"<verb>: <reason>"`. Empty for a card the screen `build_board(game, me, show_all)` doesn't
/// show, or whose every try is offered.
pub fn why_not_lines(game: &Game, me: Seat, uid: Uid, show_all: bool) -> Vec<String> {
    let Some(place) = place_of(&build_board(game, me, show_all), uid) else {
        return Vec::new();
    };
    if game.outcome().is_some() {
        return vec!["The game is over.".to_owned()];
    }
    if game.decision().actor != me {
        return vec!["It is not your turn to decide.".to_owned()];
    }
    let def = game.db().def(game.card(uid).card);
    let activations = |card: Uid| -> Vec<(&'static str, Action)> {
        (0..def.actions.len())
            .map(|i| {
                let choice = u8::try_from(i).expect("a card has fewer than 256 actions");
                ("Use", Action::Activate { card, choice })
            })
            .collect()
    };
    let mut candidates: Vec<(&str, Action)> = match place {
        Place::MyHand => match def.kind {
            optcg_cards::CardKind::Event => activations(uid),
            _ => vec![("Play", Action::Deploy(uid))],
        },
        Place::MyLeaderOrCharacter => [
            vec![
                ("Attack", Action::Attack(uid)),
                ("Give DON!!", Action::AttachDon(uid)),
            ],
            activations(uid),
        ]
        .concat(),
        Place::MyStage => activations(uid),
        Place::OnlyChoosable => Vec::new(),
    };
    if game
        .decision()
        .options
        .iter()
        .any(|a| matches!(a, Action::Pick(_)) && option_card(a).is_some())
    {
        candidates.push(("Choose", Action::Pick(uid)));
    }

    let mut texts: Vec<String> = Vec::new();
    let mut lines = Vec::new();
    for (verb, action) in candidates {
        let Some(why) = game.why_not_for(me, &action) else {
            continue;
        };
        if SKIPPED.contains(&why.rule) || texts.contains(&why.text) {
            continue;
        }
        lines.push(format!("{verb}: {}", why.text));
        texts.push(why.text);
    }
    if lines.is_empty() && !my_options(game, me).iter().any(|o| o.card == Some(uid)) {
        lines.push(format!("Nothing to do with {} right now.", def.name));
    }
    lines
}
