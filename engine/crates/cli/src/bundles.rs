//! `optcg pieces --bundles`: which missing pieces to build next, taken together.
//!
//! Many pieces free no card alone, so ranking them one by one hides them. A row here is a bundle:
//! the pieces that, for their number, let the most cards be shown working. A card can be shown when
//! the engine has every piece it uses and a Leader that works lets each of its effects act, which is
//! what `optcg playlist --cards` asks for too.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use optcg_cards::{CardDb, CardDef, CardIdx, CardKind};

use crate::playlist::{leader_fits, leader_needs, on_play_negated, shares_a_color};

const PIECE_WORDS: usize = 10;
const LEADER_WORDS: usize = 4;

/// Some of the missing pieces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Pieces([u64; PIECE_WORDS]);

impl Pieces {
    fn with(mut self, n: usize) -> Pieces {
        self.0[n / 64] |= 1 << (n % 64);
        self
    }
    fn or(self, other: Pieces) -> Pieces {
        Pieces(std::array::from_fn(|i| self.0[i] | other.0[i]))
    }
    fn without(self, other: Pieces) -> Pieces {
        Pieces(std::array::from_fn(|i| self.0[i] & !other.0[i]))
    }
    fn within(&self, other: &Pieces) -> bool {
        self.0.iter().zip(&other.0).all(|(a, b)| a & !b == 0)
    }
    fn len(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
    fn each(self) -> impl Iterator<Item = usize> {
        (0..PIECE_WORDS * 64).filter(move |n| self.0[n / 64] >> (n % 64) & 1 == 1)
    }
}

/// Some of the Leaders, by their place in the list of Leaders.
type Leaders = [u64; LEADER_WORDS];

/// A card as the planner sees it.
#[derive(Clone, Debug, Default)]
struct Node {
    missing: Pieces,
    /// Its place in the list of Leaders, when it is one.
    leader: Option<usize>,
    /// For each thing the card asks of its Leader, the Leaders that meet it. One of each must work.
    needs: Vec<Leaders>,
    mine: bool,
}

impl Node {
    fn shown(&self, have: &Pieces, working: &Leaders) -> bool {
        self.missing.within(have)
            && self.needs.iter().all(|need| need.iter().zip(working).any(|(a, b)| a & b != 0))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    bundle: Pieces,
    /// All pieces built by then.
    have: Pieces,
}

fn working_leaders(nodes: &[Node], have: &Pieces) -> Leaders {
    let mut out = Leaders::default();
    for n in nodes.iter().filter(|n| n.missing.within(have)).filter_map(|n| n.leader) {
        out[n / 64] |= 1 << (n % 64);
    }
    out
}

/// How many cards can be shown, and how many have every piece, with `have` built.
fn count(nodes: &[Node], have: &Pieces) -> (usize, usize) {
    let working = working_leaders(nodes, have);
    nodes.iter().filter(|n| n.missing.within(have)).fold((0, 0), |(shown, freed), n| {
        (shown + usize::from(n.shown(have, &working)), freed + 1)
    })
}

/// a/b against c/d.
fn ratio(a: usize, b: usize, c: usize, d: usize) -> Ordering {
    (a * d).cmp(&(c * b))
}

/// The bundles in order, until every piece is built or more than `most` would be. What completes a
/// card of my decks comes first, the smallest bundle first.
fn plan(nodes: &[Node], most: usize) -> Vec<Row> {
    let (mut have, mut rows) = (Pieces::default(), Vec::new());
    loop {
        let open = |n: &&Node| !n.missing.within(&have);
        let mine = nodes.iter().filter(open).any(|n| n.mine);
        let bundles: BTreeSet<Pieces> =
            nodes.iter().filter(open).filter(|n| !mine || n.mine).map(|n| n.missing.without(have)).collect();
        let (shown, freed) = count(nodes, &have);
        let best = bundles
            .into_iter()
            .map(|b| {
                let (s, f) = count(nodes, &have.or(b));
                (b, b.len(), s - shown, f - freed)
            })
            .max_by(|(a, a_len, a_shown, a_freed), (b, b_len, b_shown, b_freed)| {
                let small = b_len.cmp(a_len);
                (if mine { small } else { Ordering::Equal })
                    .then(ratio(*a_shown, *a_len, *b_shown, *b_len))
                    .then(ratio(*a_freed, *a_len, *b_freed, *b_len))
                    .then(small)
                    .then(b.cmp(a))
            });
        let Some((bundle, ..)) = best else { return rows };
        have = have.or(bundle);
        if have.len() > most {
            return rows;
        }
        rows.push(Row { bundle, have });
    }
}

/// The cards of `db` that `wanted` keeps, as the planner sees them, and the names of the pieces.
fn nodes(db: &CardDb, wanted: impl Fn(&CardDef) -> bool, mine: &BTreeSet<String>) -> Result<(Vec<Node>, Vec<String>), String> {
    let defs: Vec<&CardDef> =
        (0..db.len()).map(|i| db.def(CardIdx(i as u16))).filter(|d| !d.id.is_empty() && wanted(d)).collect();
    let names: BTreeSet<&str> = defs.iter().flat_map(|d| &d.unsupported).map(String::as_str).collect();
    let place: BTreeMap<&str, usize> = names.iter().enumerate().map(|(i, n)| (*n, i)).collect();
    let leaders: Vec<&CardDef> = defs.iter().copied().filter(|d| d.kind == CardKind::Leader).collect();
    if names.len() > PIECE_WORDS * 64 || leaders.len() > LEADER_WORDS * 64 {
        return Err(format!("{} pieces and {} Leaders are more than the planner holds", names.len(), leaders.len()));
    }
    let that = |test: &dyn Fn(&CardDef) -> bool| {
        let mut out = Leaders::default();
        for (i, _) in leaders.iter().enumerate().filter(|(_, l)| test(l)) {
            out[i / 64] |= 1 << (i % 64);
        }
        out
    };
    let nodes = defs
        .iter()
        .map(|d| {
            let leader = leaders.iter().position(|l| l.id == d.id);
            let suits = |l: &CardDef| shares_a_color(l, d) && leader_fits(l, d) && !on_play_negated(l, d);
            let mut needs = Vec::new();
            if leader.is_none() {
                needs.push(that(&suits));
                needs.extend(leader_needs(d).iter().map(|need| that(&|l| suits(l) && need.met_by(l))));
            }
            Node {
                missing: d.unsupported.iter().fold(Pieces::default(), |m, p| m.with(place[p.as_str()])),
                leader,
                needs,
                mine: mine.contains(&d.id),
            }
        })
        .collect();
    Ok((nodes, names.into_iter().map(str::to_owned).collect()))
}

/// The bundles as text: one line each, with what works by then.
pub fn describe(
    db: &CardDb,
    wanted: impl Fn(&CardDef) -> bool,
    mine: &BTreeSet<String>,
    most: usize,
) -> Result<Vec<String>, String> {
    let (nodes, names) = nodes(db, &wanted, mine)?;
    let leaders: Vec<&CardDef> = (0..db.len())
        .map(|i| db.def(CardIdx(i as u16)))
        .filter(|d| !d.id.is_empty() && d.kind == CardKind::Leader && wanted(d))
        .collect();
    let blocked: Vec<Node> = nodes.iter().filter(|n| n.missing.len() > 0).cloned().collect();
    let mut lines = vec![format!("{} blocked cards, {} pieces missing.", blocked.len(), names.len())];
    for (i, row) in plan(&nodes, most).iter().enumerate() {
        let working = working_leaders(&nodes, &row.have);
        let shown = blocked.iter().filter(|n| n.shown(&row.have, &working)).count();
        let freed = blocked.iter().filter(|n| n.missing.within(&row.have)).count();
        let mut colors: BTreeMap<String, usize> = BTreeMap::new();
        for (n, leader) in leaders.iter().enumerate() {
            if working[n / 64] >> (n % 64) & 1 == 1 {
                for color in &leader.colors {
                    *colors.entry(format!("{color:?}")).or_default() += 1;
                }
            }
        }
        let colors: Vec<String> = colors.iter().map(|(c, n)| format!("{c} {n}")).collect();
        let bundle: Vec<&str> = row.bundle.each().map(|n| names[n].as_str()).collect();
        lines.push(format!(
            "{:>3}. {} ({} in all): {shown} cards can be shown, {freed} have every piece; Leaders that work: {}",
            i + 1,
            bundle.join(" + "),
            row.have.len(),
            if colors.is_empty() { "none".to_owned() } else { colors.join(", ") }
        ));
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(pieces: &[usize]) -> Pieces {
        pieces.iter().fold(Pieces::default(), |s, &n| s.with(n))
    }

    /// `count` cards that lack `missing` and ask for one of the Leaders `needs`.
    fn cards(count: usize, missing: &[usize], needs: &[usize]) -> Vec<Node> {
        let mut need = Leaders::default();
        for n in needs {
            need[n / 64] |= 1 << (n % 64);
        }
        vec![Node { missing: set(missing), needs: vec![need], ..Node::default() }; count]
    }

    fn leader(n: usize, missing: &[usize]) -> Vec<Node> {
        vec![Node { missing: set(missing), leader: Some(n), ..Node::default() }]
    }

    fn bundles(nodes: &[Node]) -> Vec<Pieces> {
        plan(nodes, usize::MAX).into_iter().map(|r| r.bundle).collect()
    }

    #[test]
    fn pieces_that_only_work_together_are_one_bundle() {
        let nodes = [leader(0, &[]), cards(6, &[1, 2], &[0]), cards(2, &[3], &[0])].concat();
        assert_eq!(bundles(&nodes), [set(&[1, 2]), set(&[3])], "3 cards for each piece against 2");
    }

    #[test]
    fn a_leader_is_worth_the_cards_that_wait_for_it() {
        let nodes = [leader(0, &[]), leader(1, &[7]), cards(5, &[], &[1]), cards(4, &[3], &[0])].concat();
        assert_eq!(bundles(&nodes), [set(&[7]), set(&[3])], "the Leader and 5 ready cards against 4");
    }

    #[test]
    fn a_card_counts_only_when_each_thing_it_asks_of_the_leader_is_met() {
        let mut two = cards(1, &[], &[0]);
        two[0].needs.push([2, 0, 0, 0]);
        let nodes = [leader(0, &[]), leader(1, &[5]), two].concat();
        assert_eq!(count(&nodes, &Pieces::default()), (1, 2), "only Leader 0 itself");
        assert_eq!(count(&nodes, &set(&[5])), (3, 3));
    }

    #[test]
    fn what_completes_a_card_of_my_decks_comes_first() {
        let mut mine = cards(1, &[8, 9], &[0]);
        mine[0].mine = true;
        let nodes = [leader(0, &[]), mine, cards(50, &[3], &[0])].concat();
        assert_eq!(bundles(&nodes), [set(&[8, 9]), set(&[3])]);
    }

    #[test]
    fn a_card_no_leader_suits_still_gets_its_pieces_in_the_end() {
        let nodes = [leader(0, &[]), cards(3, &[1], &[]), cards(1, &[2], &[0])].concat();
        assert_eq!(bundles(&nodes), [set(&[2]), set(&[1])]);
    }

    #[test]
    fn the_plan_stops_before_it_takes_too_many() {
        let nodes = [leader(0, &[]), cards(6, &[1, 2], &[0]), cards(2, &[3], &[0])].concat();
        assert_eq!(plan(&nodes, 2).len(), 1);
        assert!(plan(&nodes, 1).is_empty());
    }

    /// The goal of the first milestone (the card waves plan): half of the blocked Standard cards,
    /// without the older card format, with no more than 62 pieces. It counts from the start of plan
    /// 2, so what the waves did is added back: wave 1's 10 pieces, wave 2's 11 and wave 3's 11 are
    /// done (30 are left) and the cards they freed are no longer blocked, so they are no longer
    /// counted among the cards still shown. Waves 4, 5 and 6 then spent 34 more pieces and freed 239
    /// more of the cards counted here (the Standard ones that use one of their pieces and have all the
    /// rest), which are added back the same way.
    #[test]
    fn half_of_the_blocked_standard_cards_take_no_more_than_62_pieces() {
        const DONE_PIECES: usize = 32;
        const DONE_CARDS: usize = 665 + 239;
        let db = optcg_cards::testing::set_db("1.46b");
        let western = db.rules().formats.iter().find(|f| f.name == "Western").expect("the format");
        let wanted = |d: &CardDef| {
            crate::pieces::legal_in(&db, d, western) && !d.unsupported.contains("legacy.cardActions")
        };
        let (nodes, _) = nodes(&db, wanted, &BTreeSet::new()).expect("it fits");
        let have = plan(&nodes, 62 - DONE_PIECES).last().expect("some bundles").have;
        let working = working_leaders(&nodes, &have);
        let shown = nodes.iter().filter(|n| n.missing.len() > 0 && n.shown(&have, &working)).count();
        assert!(shown + DONE_CARDS >= 824, "{shown} and {DONE_CARDS} done with {} pieces", have.len());
    }
}
