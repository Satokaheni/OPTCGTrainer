//! The report of a run: Markdown for Zach, in plain language, and JSON for tools.

use std::collections::BTreeMap;
use std::fmt::Write;

use serde_json::{Value, json};

use crate::differences::Entry;
use crate::replay::{GameReport, Mismatch, MismatchKind, describe_action};

pub struct Report {
    pub stamp: String,
    pub games: Vec<GameReport>,
    pub entries: Vec<Entry>,
    /// Recordings the run skipped because the sim's own changes made them unreplayable, each with
    /// the reason `retired_recordings.json` gives.
    pub retired: Vec<(String, String)>,
}

#[derive(Default)]
struct Totals {
    decisions: u32,
    matched: u32,
    not_compared: u32,
    excused: BTreeMap<String, u32>,
    clean: u32,
    left_rules: u32,
    failed: u32,
}

impl Report {
    pub fn new(stamp: &str, games: Vec<GameReport>, entries: Vec<Entry>) -> Report {
        Report {
            stamp: stamp.to_owned(),
            games,
            entries,
            retired: Vec::new(),
        }
    }

    /// A game stopped at a difference no entry explains. A game an entry says left the rules is
    /// excused, not failed.
    pub fn has_failures(&self) -> bool {
        self.games.iter().any(|g| g.failure.is_some())
    }

    fn totals(&self) -> Totals {
        let mut t = Totals::default();
        for g in &self.games {
            t.decisions += g.decisions;
            t.matched += g.matched;
            t.not_compared += g.not_compared;
            for (id, n) in &g.excused {
                *t.excused.entry(id.clone()).or_default() += n;
            }
            if g.failure.is_some() {
                t.failed += 1;
            } else if g.left_rules.is_some() {
                t.left_rules += 1;
            } else {
                t.clean += 1;
            }
        }
        t
    }

    /// The failures counted by cause, the commonest first: the cause, how many games, and which.
    pub fn causes(&self) -> Vec<(String, MismatchKind, Vec<i64>)> {
        let mut by: BTreeMap<(String, String), (MismatchKind, Vec<i64>)> = BTreeMap::new();
        for g in &self.games {
            if let Some(f) = &g.failure {
                let e = by.entry((format!("{:?}", f.what), f.cause.clone())).or_insert((f.what, Vec::new()));
                e.1.push(g.game);
            }
        }
        let mut out: Vec<_> = by.into_iter().map(|((_, cause), (what, games))| (cause, what, games)).collect();
        out.sort_by(|a, b| b.2.len().cmp(&a.2.len()).then_with(|| a.0.cmp(&b.0)));
        out
    }

    pub fn to_json(&self) -> String {
        let t = self.totals();
        let v = json!({
            "stamp": self.stamp,
            "totals": {
                "games": self.games.len(),
                "clean": t.clean,
                "left_rules": t.left_rules,
                "failed": t.failed,
                "decisions": t.decisions,
                "matched": t.matched,
                "not_compared": t.not_compared,
                "excused": t.excused,
                "retired": self.retired.len(),
            },
            "retired": self.retired.iter().map(|(file, reason)| json!({"file": file, "reason": reason})).collect::<Vec<_>>(),
            "causes": self.causes().into_iter().map(|(cause, what, games)| json!({
                "cause": cause, "what": format!("{what:?}"), "count": games.len(), "games": games,
            })).collect::<Vec<_>>(),
            "games": self.games,
        });
        serde_json::to_string_pretty(&v).expect("a report is JSON")
    }

    pub fn to_markdown(&self) -> String {
        let t = self.totals();
        let n = self.games.len();
        let mut md = String::new();
        let _ = writeln!(md, "# Replay test report {}\n", self.stamp);
        let _ = writeln!(md, "## Summary\n");
        let plural = |k: usize| if k == 1 { "game" } else { "games" };
        let _ = writeln!(
            md,
            "We replayed {n} {} recorded from the sim through the Rust engine. At every decision the engine had to offer the same options and reach the same table as the recording.\n",
            plural(n)
        );
        let _ = writeln!(
            md,
            "- {} played all the way through with every difference explained by an entry in `differences.md`.",
            t.clean
        );
        if t.left_rules > 0 {
            let _ = writeln!(
                md,
                "- {} stopped where the sim's player left the rules, which an entry says is expected.",
                t.left_rules
            );
        }
        if t.failed == 0 {
            let _ = writeln!(md, "- No game stopped at a difference nothing explains.");
        } else {
            let _ = writeln!(
                md,
                "- {} of them stopped at a difference nothing explains: so one of the engine, the card data or a missing entry is wrong.",
                t.failed
            );
        }
        let _ = writeln!(
            md,
            "- {} of the {} decisions reached matched in full. {} engine moves were found by searching and could not be compared with anything the sim recorded.",
            t.matched, t.decisions, t.not_compared
        );
        let used: u32 = t.excused.values().sum();
        let _ = writeln!(md, "- Known differences were used {used} times (the last section counts them by entry).");
        if !self.retired.is_empty() {
            let _ = writeln!(
                md,
                "- {} retired recordings were skipped: the sim itself changed what they show. They are listed at the end.",
                self.retired.len()
            );
        }
        let _ = writeln!(md);
        let unsupported = self.unsupported_cards();
        if !unsupported.is_empty() {
            let _ = writeln!(
                md,
                "Some games used cards the engine still refuses (they play only the settings it supports). That is why many of them fail:\n"
            );
            for (card, settings) in unsupported.iter().take(40) {
                let _ = writeln!(md, "- {card}: {}", settings.join(", "));
            }
            let _ = writeln!(md);
        }

        let _ = writeln!(md, "## Games\n");
        let _ = writeln!(md, "| Game | Decisions reached | Matched | Excused | Not compared | Result |");
        let _ = writeln!(md, "|---|---|---|---|---|---|");
        for g in &self.games {
            let excused: u32 = g.excused.values().sum();
            let result = match (&g.failure, &g.left_rules) {
                (Some(f), _) => format!("failed: {:?} at decision {}", f.what, f.decision),
                (None, Some((at, id))) => format!("left the rules at decision {at} ({id})"),
                (None, None) => "ok".to_owned(),
            };
            let _ = writeln!(
                md,
                "| {} | {} of {} | {} | {} | {} | {} |",
                g.game, g.decisions, g.total_decisions, g.matched, excused, g.not_compared, result
            );
        }

        let _ = writeln!(md, "\n## Why games failed\n");
        let causes = self.causes();
        if causes.is_empty() {
            let _ = writeln!(md, "No game failed.");
        }
        for (cause, what, games) in &causes {
            let shown: Vec<String> = games.iter().take(6).map(i64::to_string).collect();
            let more = if games.len() > 6 { ", ..." } else { "" };
            let _ = writeln!(
                md,
                "- **{} {}** ({what:?}): {cause}. Games {}{more}.",
                games.len(),
                plural(games.len()),
                shown.join(", ")
            );
        }

        let _ = writeln!(md, "\n## First difference in each failed game\n");
        let mut any = false;
        for g in &self.games {
            if let Some(f) = &g.failure {
                any = true;
                failure_section(&mut md, g, f);
            }
        }
        if !any {
            let _ = writeln!(md, "None.");
        }

        let _ = writeln!(md, "\n## Known differences used\n");
        let _ = writeln!(md, "| Id | What | Kind | Status | Times used |");
        let _ = writeln!(md, "|---|---|---|---|---|");
        for e in &self.entries {
            let count = if e.kind == "reading" {
                "excuses nothing (a reading for Zach to confirm)".to_owned()
            } else {
                t.excused.get(&e.id).copied().unwrap_or(0).to_string()
            };
            let _ = writeln!(md, "| {} | {} | {} | {} | {} |", e.id, cell(&e.title), e.kind, e.status, count);
        }
        if !self.retired.is_empty() {
            let _ = writeln!(md, "\n## Retired recordings\n");
            for (file, reason) in &self.retired {
                let _ = writeln!(md, "- {file}: {}", reason.trim());
            }
        }
        md
    }

    fn unsupported_cards(&self) -> Vec<(String, Vec<String>)> {
        let mut all: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
        for g in &self.games {
            for (c, s) in &g.unsupported {
                all.entry(c.clone()).or_default().extend(s.iter().cloned());
            }
        }
        all.into_iter().map(|(c, s)| (c, s.into_iter().collect())).collect()
    }
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

fn failure_section(md: &mut String, g: &GameReport, f: &Mismatch) {
    let _ = writeln!(md, "### Game {} ({})\n", g.game, g.source);
    let _ = writeln!(
        md,
        "Decision {} (sim step {}), {:?}: {}\n\n{}\n",
        f.decision, f.step, f.what, f.cause, f.detail.trim()
    );
    let _ = writeln!(md, "| The recording | The engine |\n|---|---|");
    let (left, right) = (rows(&f.expected, f.what), rows(&f.got, f.what));
    for k in 0..left.len().max(right.len()) {
        let _ = writeln!(
            md,
            "| {} | {} |",
            left.get(k).map_or(String::new(), |s| cell(s)),
            right.get(k).map_or(String::new(), |s| cell(s))
        );
    }
    let _ = writeln!(md);
}

/// One side of a failure as table rows: a list of options, one row each; anything else as JSON.
fn rows(v: &Value, what: MismatchKind) -> Vec<String> {
    match (v, what) {
        (Value::Null, _) => vec!["(nothing)".to_owned()],
        (Value::Array(list), MismatchKind::Options) => {
            list.iter().map(|a| format!("{} `{}`", describe_action(a, &Value::Null), compact(a))).collect()
        }
        (other, _) => vec![format!("`{}`", compact(other))],
    }
}

fn compact(v: &Value) -> String {
    let s = v.to_string();
    if s.chars().count() > 400 {
        format!("{}...", s.chars().take(400).collect::<String>())
    } else {
        s
    }
}
