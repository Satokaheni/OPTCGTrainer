//! "Does the attacker have a forced win before its turn ends?", as a tree search over the sim's
//! decisions. It plays what a look-ahead plays, `decision` and `apply` on copies, but builds no
//! decision dicts and writes no log, so a node costs a clone, the automatic moves and one move.

use std::time::Instant;

use optcg_core::{Action, Game, Illegal, Seat};

use crate::export::sim_turn_player;
use crate::seat_rules::SeatRules;
use crate::sim_game::{play_move, settle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Search {
    /// `None` when the node cap or the deadline stopped the search.
    pub result: Option<bool>,
    /// The nodes counted, the one that hit a cap included.
    pub nodes: u64,
}

/// What a node needs of a game. The game stays on the heap, so a deep line costs no stack.
struct Node {
    g: Box<Game>,
    rules: [SeatRules; 2],
}

impl Node {
    fn child(&self, actor: Seat, a: &Action) -> Result<Node, Stop> {
        let mut child = Node {
            g: self.g.clone(),
            rules: self.rules.clone(),
        };
        play_move(&mut child.g, &mut child.rules, actor, a, |_, _| {}).map_err(Stop::Illegal)?;
        Ok(child)
    }
}

enum Stop {
    Cap,
    Illegal(Illegal),
}

struct Walk {
    attacker: Seat,
    node_cap: u64,
    deadline: Option<Instant>,
    nodes: u64,
}

/// Searches from `g`, playing the automatic moves first as `SimGame::decision` does. The attacker needs one winning move
/// (End Turn only when it is the only one); the defender must lose to every option. A drawn game
/// is not a win, and neither is a turn that passes to the other seat.
pub(crate) fn search(
    g: &Game,
    rules: &[SeatRules; 2],
    attacker: Seat,
    node_cap: u64,
    deadline: Option<Instant>,
) -> Result<Search, Illegal> {
    let mut s = Walk {
        attacker,
        node_cap,
        deadline,
        nodes: 0,
    };
    let root = Node {
        g: Box::new(g.clone()),
        rules: rules.clone(),
    };
    match s.visit(root) {
        Ok(win) => Ok(Search {
            result: Some(win),
            nodes: s.nodes,
        }),
        Err(Stop::Cap) => Ok(Search {
            result: None,
            nodes: s.nodes,
        }),
        Err(Stop::Illegal(e)) => Err(e),
    }
}

impl Walk {
    fn visit(&mut self, mut node: Node) -> Result<bool, Stop> {
        self.nodes += 1;
        if self.nodes > self.node_cap || self.deadline.is_some_and(|d| Instant::now() > d) {
            return Err(Stop::Cap);
        }
        let Some((actor, options)) = settle(&mut node.g, &mut node.rules, |_, _| {}) else {
            return Ok(node.g.outcome().and_then(|o| o.winner) == Some(self.attacker));
        };
        if sim_turn_player(&node.g) != self.attacker {
            return Ok(false);
        }
        if actor == self.attacker {
            let moves: Vec<&Action> = options.iter().filter(|a| **a != Action::EndTurn).collect();
            let moves = if moves.is_empty() { options.iter().collect() } else { moves };
            for a in moves {
                if self.visit(node.child(actor, a)?)? {
                    return Ok(true);
                }
            }
            Ok(false)
        } else {
            for a in &options {
                if !self.visit(node.child(actor, a)?)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
}
