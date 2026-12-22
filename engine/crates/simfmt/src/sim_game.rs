//! A game in the sim's format: decision dicts, the moves the bridge makes by itself, and the log
//! lines since the last call. What a look-ahead plays on.

use std::time::Instant;

use optcg_core::{Action, Event, Game, Illegal, Seat, WhyNot};
use serde_json::{Value, json};

use crate::actions::{order_like_sim, to_sim_action};
use crate::export::export_state;
use crate::forced_win::{self, Search};
use crate::log::{LogMemory, log_lines_tracked};
use crate::seat_rules::{SeatRules, observe_move};

#[derive(Clone)]
pub struct SimGame {
    g: Game,
    rules: [SeatRules; 2],
    seq: u32,
    memory: LogMemory,
    /// The log lines written since the last `decision`.
    pending: Vec<String>,
    /// The options of the decision last returned, in the order it listed them.
    options: Vec<Action>,
}

fn illegal(rule: &'static str, text: String) -> Illegal {
    Illegal {
        why: WhyNot { rule, text },
    }
}

/// Plays `a` for `actor` and tells the rules. `on_events` sees the events the move made.
pub(crate) fn play_move(
    g: &mut Game,
    rules: &mut [SeatRules; 2],
    actor: Seat,
    a: &Action,
    on_events: impl FnOnce(&Game, &[Event]),
) -> Result<(), Illegal> {
    let events = g.apply(a)?;
    on_events(g, &events);
    observe_move(rules, actor, a, false);
    Ok(())
}

/// Plays the moves the bridge plays by itself, then returns the seat that decides and its options
/// in the order the sim lists them. `None` once the game is over. `on_events` sees the events of
/// each move played. `decision` and the forced-win search both go through here.
pub(crate) fn settle(
    g: &mut Game,
    rules: &mut [SeatRules; 2],
    mut on_events: impl FnMut(&Game, &[Event]),
) -> Option<(Seat, Vec<Action>)> {
    loop {
        if g.outcome().is_some() {
            return None;
        }
        let actor = g.decision().actor;
        let listed = rules[actor.index()].filter(g, &g.decision().options);
        match rules[actor.index()].auto(&listed) {
            Some(a) => play_move(g, rules, actor, &a, &mut on_events)
                .expect("an option the engine offers is legal"),
            None => return Some((actor, order_like_sim(g, &listed))),
        }
    }
}

impl SimGame {
    pub fn new(mut game: Game, rules: [SeatRules; 2]) -> SimGame {
        // The sim keeps a put-back open with one card left and asks for Finalize.
        game.set_wait_for_finalize(true);
        let memory = LogMemory::new(&game);
        SimGame {
            g: game,
            rules,
            seq: 0,
            memory,
            pending: Vec::new(),
            options: Vec::new(),
        }
    }

    /// A game that carries on from log state kept elsewhere: the record number `seq` and the
    /// `memory` the log lines so far left. A game built by [`SimGame::new`] starts both afresh.
    pub fn resumed(mut game: Game, rules: [SeatRules; 2], seq: u32, memory: LogMemory) -> SimGame {
        game.set_wait_for_finalize(true);
        SimGame {
            g: game,
            rules,
            seq,
            memory,
            pending: Vec::new(),
            options: Vec::new(),
        }
    }

    /// Plays the moves the bridge plays by itself, then returns the decision as the sim writes it.
    /// `None` once the game is over.
    pub fn decision(&mut self) -> Option<Value> {
        self.options.clear();
        let (seq, memory, pending) = (&mut self.seq, &mut self.memory, &mut self.pending);
        let (actor, options) = settle(&mut self.g, &mut self.rules, |g, events| {
            pending.extend(log_lines_tracked(g, events, seq, memory));
        })?;
        self.options = options;
        Some(json!({
            "state": export_state(&self.g),
            "actions": self.options.iter().map(|a| to_sim_action(&self.g, a)).collect::<Vec<_>>(),
            "actor": actor.index(),
            "log": std::mem::take(&mut self.pending),
        }))
    }

    /// Plays option `index` of the decision last returned.
    pub fn apply(&mut self, index: usize) -> Result<(), Illegal> {
        if self.is_over() {
            return Err(illegal("sim.over", "the game is over".to_owned()));
        }
        let Some(&a) = self.options.get(index) else {
            return Err(illegal(
                "sim.index",
                format!("option {index} is not among the {} last listed", self.options.len()),
            ));
        };
        let actor = self.g.decision().actor;
        self.play(actor, &a)?;
        self.options.clear();
        Ok(())
    }

    fn play(&mut self, actor: Seat, a: &Action) -> Result<(), Illegal> {
        let (seq, memory, pending) = (&mut self.seq, &mut self.memory, &mut self.pending);
        play_move(&mut self.g, &mut self.rules, actor, a, |g, events| {
            pending.extend(log_lines_tracked(g, events, seq, memory));
        })
    }

    /// Whether `attacker` has a forced win before its turn ends, as `forced_win::search` defines
    /// it. The game is left unchanged.
    pub fn forced_win(
        &self,
        attacker: Seat,
        node_cap: u64,
        deadline: Option<Instant>,
    ) -> Result<Search, Illegal> {
        forced_win::search(&self.g, &self.rules, attacker, node_cap, deadline)
    }

    /// The winner, or `None` for a draw and for a game still running.
    pub fn winner(&self) -> Option<Seat> {
        self.g.outcome().and_then(|o| o.winner)
    }

    pub fn is_over(&self) -> bool {
        self.g.outcome().is_some()
    }

    /// The whole table, hidden cards included.
    pub fn table(&self) -> Value {
        export_state(&self.g)
    }

    pub fn game(&self) -> &Game {
        &self.g
    }

    /// An exact copy: the same cards, random state, rules state and log position.
    pub fn copy(&self) -> SimGame {
        self.clone()
    }

    /// The game as `seat` can know it, with the cards it can't see dealt again from `seed`. Both
    /// seats play by an AI seat's rules, and an AI seat keeps its rules state. Its log starts empty.
    pub fn seat_copy(&self, seat: Seat, seed: u64) -> SimGame {
        let g = self.g.seat_copy(seat, seed);
        SimGame {
            rules: [0, 1].map(|i| {
                if self.rules[i].ai {
                    self.rules[i].clone()
                } else {
                    SeatRules::new(true)
                }
            }),
            seq: self.seq,
            memory: self.memory.for_seat_copy(&g),
            pending: Vec::new(),
            options: Vec::new(),
            g,
        }
    }
}
