//! Names by the printed card. The sim's data spells one printed name several ways ("Mr. 2 Bon Clay
//! (Bentham)" and "Mr. 2 Bon Kurei (Bentham)" are both "Mr.2.Bon.Kurei(Bentham)" in print), and the
//! rules say one printed name is one name. The engine compares and shows the printed one: at load,
//! every card's name and every name a card asks for (a Leader's, "other than [X]", "a Character named
//! [X]", the attack lock) are put through [`printed_names`] and [`Names::of`].
//!
//! `engine/cards/printed-names.tsv` holds the printed name of each card by id, made by
//! `tools/printed_names.py` from the official card list and the card texts. A card without a line
//! keeps the sim's name.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

use crate::def::{CardDef, SimNames};
use crate::v3;

const FILE: &str = include_str!("../../../cards/printed-names.tsv");

/// The printed name of each card id the file knows.
pub fn printed_names() -> &'static HashMap<&'static str, &'static str> {
    static NAMES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        FILE.lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .filter_map(|l| l.split_once('\t'))
            .collect()
    })
}

/// The printed names that stand behind each spelling of the sim's data, for one set of cards.
pub struct Names {
    of_spelling: BTreeMap<String, BTreeSet<String>>,
}

impl Names {
    /// Reads `(id, sim's name)` of every card of a set.
    pub fn new<'a>(cards: impl IntoIterator<Item = (&'a str, &'a str)>) -> Names {
        let printed = printed_names();
        let mut of_spelling: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (id, data) in cards {
            if let Some(&name) = printed.get(id) {
                of_spelling.entry(data.to_owned()).or_default().insert(name.to_owned());
            }
        }
        Names { of_spelling }
    }

    /// The printed name a spelling of the sim's data stands for, as the cards that have a printed name
    /// say. Where the sim's data has it for no such card, or for several printed names, the spelling
    /// itself stays (the cards of one spelling that print differently are `split`'s to list).
    pub fn of(&self, spelling: &str) -> String {
        match self.of_spelling.get(spelling) {
            Some(set) if set.len() == 1 => set.iter().next().cloned().unwrap_or_default(),
            _ => spelling.to_owned(),
        }
    }

    /// The printed names that stand behind more than one spelling of the sim's data: `(printed name,
    /// spellings)`. A new set that brings one is for a person to look at (`tests/names.rs`).
    pub fn split(cards: impl IntoIterator<Item = (String, String)>) -> BTreeMap<String, BTreeSet<String>> {
        let printed = printed_names();
        let mut by_printed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (id, data) in cards {
            if let Some(&p) = printed.get(id.as_str()) {
                by_printed.entry(p.to_owned()).or_default().insert(data);
            }
        }
        by_printed.retain(|_, spellings| spellings.len() > 1);
        by_printed
    }
}

/// Puts every card of a set under its printed name, and every name its abilities ask for.
pub(crate) fn print_names(defs: &mut [CardDef]) {
    let printed = printed_names();
    let names = Names::new(defs.iter().map(|d| (d.id.as_str(), d.name.as_str())));
    for d in defs.iter_mut() {
        let own = printed.get(d.id.as_str()).map_or_else(|| names.of(&d.name), |p| (*p).to_owned());
        d.sim_names = spelled_by_the_sim(d.sim_actions.as_deref().unwrap_or(&d.actions));
        d.extra_names = d.extra_names.iter().map(|n| names.of(n)).collect();
        d.name = own;
        for action in d.actions.iter_mut().chain(d.sim_actions.iter_mut().flatten()) {
            print_action(action, &names);
        }
    }
}

/// The names the targets of `actions` ask for, as they stand before they are printed.
fn spelled_by_the_sim(actions: &[v3::Action]) -> Vec<SimNames> {
    let mut out = Vec::new();
    for (action, a) in actions.iter().enumerate() {
        for (step, s) in a.steps.iter().enumerate() {
            for (target, t) in s.targets.iter().enumerate() {
                if !(t.only_names.is_empty() && t.not_names.is_empty() && t.name_overrides.is_empty()) {
                    out.push(SimNames { action, step, target, only: t.only_names.clone(), not: t.not_names.clone(), overrides: t.name_overrides.clone() });
                }
            }
        }
    }
    out
}

fn print_action(a: &mut v3::Action, names: &Names) {
    let fix = |list: &mut Vec<String>| {
        for n in list.iter_mut() {
            *n = names.of(n);
        }
    };
    fix(&mut a.proc.leader_name_required);
    fix(&mut a.proc.name_in_your_deploy);
    for step in &mut a.steps {
        fix(&mut step.details.leader_name_required);
        fix(&mut step.details.ally_name_not_in_play);
        for t in &mut step.targets {
            fix(&mut t.only_names);
            fix(&mut t.not_names);
            fix(&mut t.name_overrides);
        }
    }
}
