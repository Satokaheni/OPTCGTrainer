//! `python/optcg_ai/reveals.py::RevealTracker`, ported line for line: which cards in each hand the
//! other player has seen, read from the sim's log lines.

use std::collections::{BTreeMap, VecDeque};

const HAND: i64 = 1;
const DECK: i64 = 0;
const LIFE: i64 = 3;
const PUBLIC_ZONES: [i64; 4] = [2, 6, 7, 8];
/// A reveal's text and the matching draw are logged within this many moves of each other.
const REVEAL_WINDOW: i32 = 3;

#[derive(Clone, Debug)]
struct HandEntry {
    seat: usize,
    card: String,
    known: bool,
}

#[derive(Clone, Debug, Default)]
pub struct RevealTracker {
    trust_visibility_flags: bool,
    known: [BTreeMap<String, i64>; 2],
    /// Revealed and not yet seen entering a hand: the card and the moves left to see it.
    pending: Vec<(String, i32)>,
    recent: VecDeque<Option<HandEntry>>,
}

impl RevealTracker {
    pub fn new(trust_visibility_flags: bool) -> RevealTracker {
        RevealTracker {
            trust_visibility_flags,
            ..RevealTracker::default()
        }
    }

    /// The cards in `seat`'s hand that the other seat has seen and not seen leave, with how many.
    pub fn known_in_hand(&self, seat: usize) -> BTreeMap<String, i64> {
        self.known[seat].iter().filter(|(_, n)| **n > 0).map(|(c, n)| (c.clone(), *n)).collect()
    }

    pub fn feed(&mut self, lines: &[String]) {
        for line in lines {
            if line.starts_with("RZ1|") {
                self.record(line);
            } else if let Some(at) = line.to_ascii_lowercase().find("reveal") {
                for card in links(&line[at..]) {
                    self.reveal(&card);
                }
            }
        }
    }

    fn reveal(&mut self, card: &str) {
        for entry in self.recent.iter_mut().rev().flatten() {
            if entry.card == card && !entry.known {
                entry.known = true;
                *self.known[entry.seat].entry(card.to_owned()).or_default() += 1;
                return;
            }
        }
        self.pending.push((card.to_owned(), REVEAL_WINDOW));
    }

    fn record(&mut self, line: &str) {
        let f: Vec<&str> = line.split('|').collect();
        if f.len() < 13 || f[1].is_empty() || !f[1].bytes().all(|b| b.is_ascii_digit()) {
            return;
        }
        let Some((owner, oz, dz)) = [f[2], f[4], f[6]]
            .map(|s| s.parse::<i64>().ok())
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .map(|v| (v[0], v[1], v[2]))
        else {
            return;
        };
        let (card, vp, ve) = (f[3], f[8] == "1", f[9] == "1");
        let seat = match owner - 1 {
            0 => 0,
            1 => 1,
            _ => return,
        };
        let mut entry = None;
        if dz == HAND && oz != HAND {
            let other_sees = if seat == 1 { vp } else { ve };
            let mut known = PUBLIC_ZONES.contains(&oz)
                || (self.trust_visibility_flags && (oz == DECK || oz == LIFE) && other_sees);
            if !known && let Some(i) = self.pending.iter().position(|(c, _)| c == card) {
                self.pending.remove(i);
                known = true;
            }
            if known {
                *self.known[seat].entry(card.to_owned()).or_default() += 1;
            }
            entry = Some(HandEntry { seat, card: card.to_owned(), known });
        } else if oz == HAND
            && dz != HAND
            && let Some(n) = self.known[seat].get_mut(card)
            && *n > 0
        {
            *n -= 1;
        }
        self.recent.push_back(entry);
        if self.recent.len() > REVEAL_WINDOW as usize {
            self.recent.pop_front();
        }
        for p in &mut self.pending {
            p.1 -= 1;
        }
        self.pending.retain(|p| p.1 > 0);
    }
}

/// Every `link="ID"` in `text`: the cards the line names.
fn links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("link=\"") {
        rest = &rest[at + 6..];
        let Some(end) = rest.find('"') else { break };
        if end > 0 {
            out.push(rest[..end].to_owned());
        }
        rest = &rest[end..];
    }
    out
}
