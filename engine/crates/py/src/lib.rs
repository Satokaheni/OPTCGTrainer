//! The Python module `optcg_engine`: the engine's games for the training session's look-ahead.
//! It only converts types, lets go of the GIL for long calls and turns panics into Python errors.
//! A look-ahead plays a `GuessedGame`. Only a `FullGame` holds the real table, and it has no plain
//! `decision` or `copy`, so a full table can't reach the look-ahead by accident.

use std::any::Any;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use optcg_cards::{CardDb, CardIdx, Deck, Unsupported, check_deck, parse_deck, repo_path};
use optcg_conform::differences::Differences;
use optcg_conform::{Follow, FollowError, FollowSetup, FollowStatus};
use optcg_core::view::{CardView, SeatView, SideView};
use optcg_core::{Game, Seat};
use optcg_simfmt::{SeatRules, SimGame, export_state, import_table, state_version};
use pyo3::IntoPyObjectExt;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use serde_json::{Map, Value, json};

pyo3::create_exception!(optcg_engine, DeckRefused, PyValueError);
pyo3::create_exception!(optcg_engine, TableRefused, PyValueError);
pyo3::create_exception!(optcg_engine, IllegalMove, PyValueError);

/// What a call refuses, before it becomes a Python error.
enum Fail {
    Deck(Unsupported),
    Table(String),
    Illegal(String),
    Value(String),
    Runtime(String),
}

impl Fail {
    fn into_err(self, py: Python<'_>) -> PyErr {
        match self {
            Fail::Deck(u) => {
                let err = DeckRefused::new_err(u.to_string().trim_end().to_owned());
                let cards = PyDict::new(py);
                for (card, settings) in &u.cards {
                    let list = PyList::new(py, settings.iter()).and_then(|l| cards.set_item(card, l));
                    if let Err(e) = list {
                        return e;
                    }
                }
                match err.value(py).setattr("cards", cards) {
                    Ok(()) => err,
                    Err(e) => e,
                }
            }
            Fail::Table(m) => TableRefused::new_err(m),
            Fail::Illegal(m) => IllegalMove::new_err(m),
            Fail::Value(m) => PyValueError::new_err(m),
            Fail::Runtime(m) => PyRuntimeError::new_err(m),
        }
    }
}

fn panic_text(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".to_owned())
}

/// Runs `f` without the GIL. A panic comes back as a `RuntimeError`, never as a Python panic.
fn run<T: Send>(py: Python<'_>, f: impl FnOnce() -> Result<T, Fail> + Send) -> PyResult<T> {
    run_marking(py, &mut false, f)
}

/// `run`, also saying in `panicked` whether `f` panicked.
fn run_marking<T: Send>(
    py: Python<'_>,
    panicked: &mut bool,
    f: impl FnOnce() -> Result<T, Fail> + Send,
) -> PyResult<T> {
    match py.detach(|| catch_unwind(AssertUnwindSafe(f))) {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(fail)) => Err(fail.into_err(py)),
        Err(payload) => {
            *panicked = true;
            Err(PyRuntimeError::new_err(format!(
                "the engine panicked: {}",
                panic_text(payload.as_ref())
            )))
        }
    }
}

fn seat_of(n: i64) -> Result<Seat, Fail> {
    match n {
        0 => Ok(Seat::P0),
        1 => Ok(Seat::P1),
        _ => Err(Fail::Value(format!("a seat is 0 or 1, not {n}"))),
    }
}

fn to_py<'py>(py: Python<'py>, v: &Value) -> PyResult<Bound<'py, PyAny>> {
    match v {
        Value::Null => Ok(py.None().into_bound(py)),
        Value::Bool(b) => b.into_bound_py_any(py),
        Value::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) => i.into_bound_py_any(py),
            (None, Some(u)) => u.into_bound_py_any(py),
            _ => n.as_f64().unwrap_or(f64::NAN).into_bound_py_any(py),
        },
        Value::String(s) => s.as_str().into_bound_py_any(py),
        Value::Array(items) => {
            let list = PyList::empty(py);
            for item in items {
                list.append(to_py(py, item)?)?;
            }
            Ok(list.into_any())
        }
        Value::Object(map) => {
            let dict = PyDict::new(py);
            for (k, item) in map {
                dict.set_item(k, to_py(py, item)?)?;
            }
            Ok(dict.into_any())
        }
    }
}

/// The refusal for a decision that asks the player to choose a DON!! card: an option the net has no
/// encoding for. It is refused here rather than offered as a card or left out, so no game goes on
/// with a choice the net can't make.
fn refuse_don_pick(d: &Option<Value>) -> Result<(), Fail> {
    let picks_don = d
        .as_ref()
        .and_then(|v| v["actions"].as_array())
        .is_some_and(|a| a.iter().any(|x| x["kind"] == "click_don"));
    if picks_don {
        return Err(Fail::Runtime(
            "this decision asks for a DON!! card to be chosen (a DON!! -N price, or an effect that rests, sets active or holds DON!!): the net has no way to choose one yet".to_owned(),
        ));
    }
    Ok(())
}

fn decision_to_py<'py>(py: Python<'py>, d: Option<Value>) -> PyResult<Bound<'py, PyAny>> {
    match d {
        Some(v) => to_py(py, &v),
        None => Ok(py.None().into_bound(py)),
    }
}

fn json_text(py: Python<'_>, obj: &Bound<'_, PyAny>) -> PyResult<String> {
    py.import("json")?.call_method1("dumps", (obj,))?.extract()
}

fn parse_json(text: &str) -> Result<Value, Fail> {
    serde_json::from_str(text).map_err(|e| Fail::Value(e.to_string()))
}

fn index_of(index: i64) -> Result<usize, Fail> {
    usize::try_from(index).map_err(|_| Fail::Illegal(format!("option {index} does not exist")))
}

fn apply_move(sim: &mut SimGame, index: i64) -> Result<(), Fail> {
    sim.apply(index_of(index)?).map_err(|e| Fail::Illegal(e.to_string()))
}

#[pyclass(name = "CardDb", module = "optcg_engine", frozen)]
struct PyCardDb {
    db: Arc<CardDb>,
}

#[pymethods]
impl PyCardDb {
    /// The repo's card data, or the data folder `data_dir` names.
    #[staticmethod]
    #[pyo3(signature = (data_dir=None))]
    fn load(py: Python<'_>, data_dir: Option<&str>) -> PyResult<PyCardDb> {
        let db = run(py, || {
            let (dump, text) = match data_dir {
                Some(dir) => (Path::new(dir).join("cards_dump.jsonl"), Path::new(dir).join("card_text.jsonl")),
                None => (repo_path("data/cards_dump.jsonl"), repo_path("data/card_text.jsonl")),
            };
            CardDb::load(&dump, &text).map_err(|e| Fail::Value(e.to_string()))
        })?;
        Ok(PyCardDb { db: Arc::new(db) })
    }
}

fn read_deck(text: &str, db: &CardDb) -> Result<Deck, Fail> {
    let deck = parse_deck(text, db).map_err(|e| Fail::Value(e.to_string()))?;
    check_deck(&deck, db).map_err(Fail::Deck)?;
    Ok(deck)
}

/// Each seat's cards in a table, by card id, must be exactly its deck.
fn table_matches_decks(table: &Value, decks: &[Deck; 2], db: &CardDb) -> Result<(), Fail> {
    const ZONES: [&str; 6] = ["characters", "stage", "hand", "life", "trash", "deck"];
    for (seat, deck) in decks.iter().enumerate() {
        let player = &table["players"][seat];
        let mut found: BTreeMap<&str, i64> = BTreeMap::new();
        let mut cards: Vec<&Value> = vec![&player["leader"]];
        for zone in ZONES {
            cards.extend(player[zone].as_array().into_iter().flatten());
        }
        for c in cards {
            *found.entry(c["id"].as_str().unwrap_or("")).or_insert(0) += 1;
        }
        let mut want: BTreeMap<&str, i64> = BTreeMap::new();
        for idx in std::iter::once(deck.leader).chain(deck.cards.iter().copied()) {
            *want.entry(db.def(idx).id.as_str()).or_insert(0) += 1;
        }
        if found != want {
            let differ: Vec<&str> = found
                .keys()
                .chain(want.keys())
                .copied()
                .filter(|id| found.get(id) != want.get(id))
                .collect();
            return Err(Fail::Table(format!(
                "seat {seat}'s cards in the table are not its deck, they differ in {}",
                differ.join(", ")
            )));
        }
    }
    Ok(())
}

fn rules() -> [SeatRules; 2] {
    [SeatRules::new(true), SeatRules::new(true)]
}

/// The real table. A look-ahead never holds one: it plays the seat copies.
#[pyclass(name = "FullGame", module = "optcg_engine")]
struct PyFullGame {
    sim: SimGame,
    db: Arc<CardDb>,
}

#[pymethods]
impl PyFullGame {
    #[staticmethod]
    fn new(py: Python<'_>, db: &PyCardDb, deck0: &str, deck1: &str, first: i64, seed: u64) -> PyResult<PyFullGame> {
        let cards = db.db.clone();
        let sim = run(py, || {
            let decks = [parse_deck(deck0, &cards), parse_deck(deck1, &cards)];
            let [d0, d1] = decks.map(|d| d.map_err(|e| Fail::Value(e.to_string())));
            let game = Game::new(cards.clone(), [d0?, d1?], seat_of(first)?, seed).map_err(Fail::Deck)?;
            Ok(SimGame::new(game, rules()))
        })?;
        Ok(PyFullGame { sim, db: db.db.clone() })
    }

    /// A game from a decision's `state`. Refused when an effect is resolving, when the table can't
    /// be imported, or when a seat's cards in it aren't exactly its deck.
    #[staticmethod]
    fn from_sim_table(
        py: Python<'_>,
        db: &PyCardDb,
        deck0: &str,
        deck1: &str,
        table: &Bound<'_, PyAny>,
        first: i64,
        seed: u64,
    ) -> PyResult<PyFullGame> {
        let json_text = json_text(py, table)?;
        let cards = db.db.clone();
        let sim = run(py, || {
            let table: Value = serde_json::from_str(&json_text).map_err(|e| Fail::Table(e.to_string()))?;
            let [d0, d1] = [deck0, deck1].map(|t| read_deck(t, &cards));
            let decks = [d0?, d1?];
            let game = import_table(cards.clone(), &table, seat_of(first)?, seed)
                .map_err(|e| Fail::Table(e.to_string()))?;
            table_matches_decks(&table, &decks, &cards)?;
            Ok(SimGame::new(game, rules()))
        })?;
        Ok(PyFullGame { sim, db: db.db.clone() })
    }

    fn full_decision<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let d = run(py, || {
            let d = self.sim.decision();
            refuse_don_pick(&d)?;
            Ok(d)
        })?;
        decision_to_py(py, d)
    }

    fn full_table<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let t = run(py, || Ok(self.sim.table()))?;
        to_py(py, &t)
    }

    fn full_copy(&self, py: Python<'_>) -> PyResult<PyFullGame> {
        let sim = run(py, || Ok(self.sim.copy()))?;
        Ok(PyFullGame { sim, db: self.db.clone() })
    }

    fn apply(&mut self, py: Python<'_>, index: i64) -> PyResult<()> {
        run(py, || apply_move(&mut self.sim, index))
    }

    fn winner(&self, py: Python<'_>) -> PyResult<Option<usize>> {
        run(py, || Ok(self.sim.winner().map(Seat::index)))
    }

    fn seat_copy(&self, py: Python<'_>, seat: i64, seed: u64) -> PyResult<PyGuessedGame> {
        let sim = run(py, || Ok(self.sim.seat_copy(seat_of(seat)?, seed)))?;
        Ok(PyGuessedGame { sim, db: self.db.clone() })
    }
}

/// A game as one seat can know it, the cards it can't see dealt again from a seed. What a
/// look-ahead plays.
#[pyclass(name = "GuessedGame", module = "optcg_engine")]
struct PyGuessedGame {
    sim: SimGame,
    db: Arc<CardDb>,
}

#[pymethods]
impl PyGuessedGame {
    fn decision<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let d = run(py, || {
            let d = self.sim.decision();
            refuse_don_pick(&d)?;
            Ok(d)
        })?;
        decision_to_py(py, d)
    }

    fn apply(&mut self, py: Python<'_>, index: i64) -> PyResult<()> {
        run(py, || apply_move(&mut self.sim, index))
    }

    fn winner(&self, py: Python<'_>) -> PyResult<Option<usize>> {
        run(py, || Ok(self.sim.winner().map(Seat::index)))
    }

    fn copy(&self, py: Python<'_>) -> PyResult<PyGuessedGame> {
        let sim = run(py, || Ok(self.sim.copy()))?;
        Ok(PyGuessedGame { sim, db: self.db.clone() })
    }

    /// Whether seat `attacker` has a forced win before its turn ends: `True` or `False`, or
    /// `None` once more than `node_cap` nodes were searched or `deadline_s` seconds passed. The
    /// game is left unchanged.
    #[pyo3(signature = (attacker, node_cap, deadline_s=None))]
    fn forced_win(
        &self,
        py: Python<'_>,
        attacker: i64,
        node_cap: i64,
        deadline_s: Option<f64>,
    ) -> PyResult<Option<bool>> {
        let attacker = seat_of(attacker).map_err(|f| f.into_err(py))?;
        let node_cap = u64::try_from(node_cap)
            .map_err(|_| PyValueError::new_err(format!("node_cap must not be negative, not {node_cap}")))?;
        let deadline = deadline_s
            .map(deadline_after)
            .transpose()
            .map_err(|f| f.into_err(py))?
            .flatten();
        run(py, || {
            let found = self.sim.forced_win(attacker, node_cap, deadline);
            found.map(|s| s.result).map_err(|e| Fail::Illegal(e.to_string()))
        })
    }
}

/// The instant `seconds` from now. Zero or less is an instant already past. A span too long for
/// the clock is no deadline at all.
fn deadline_after(seconds: f64) -> Result<Option<Instant>, Fail> {
    if !seconds.is_finite() {
        return Err(Fail::Value(format!("deadline_s must be finite, not {seconds}")));
    }
    let now = Instant::now();
    if seconds <= 0.0 {
        return Ok(Some(now.checked_sub(Duration::from_millis(1)).unwrap_or(now)));
    }
    Ok(Duration::try_from_secs_f64(seconds).ok().and_then(|d| now.checked_add(d)))
}

/// The differences the follow excuses, read once from the repo's `docs/`.
fn differences() -> Result<Arc<Differences>, Fail> {
    static DIFFS: OnceLock<Result<Arc<Differences>, String>> = OnceLock::new();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/known_differences.json");
    DIFFS
        .get_or_init(|| Differences::load(&path).map(Arc::new).map_err(|e| e.to_string()))
        .clone()
        .map_err(Fail::Value)
}

fn follow_fail(e: FollowError) -> Fail {
    match e {
        FollowError::DeckRefused(cards) => Fail::Deck(Unsupported { cards }),
        FollowError::TableRefused(_) => Fail::Table(e.to_string()),
        FollowError::Broken => Fail::Runtime(e.to_string()),
        FollowError::Translate(_) => Fail::Illegal(e.to_string()),
    }
}

/// What a sync told the person who follows. `ok` is false after a difference the follow doesn't
/// excuse and after the game left the rules (`left_rules` names the entry), until a `restart`.
/// `difference` is the reason in words, and `None` while `ok`. Its text, like every error text of
/// a `Follower`, comes from the full sim table and can quote hidden cards: keep it out of a
/// look-ahead's search and features.
#[pyclass(name = "FollowStatus", module = "optcg_engine", frozen, get_all)]
struct PyFollowStatus {
    ok: bool,
    excused: Vec<String>,
    difference: Option<String>,
    left_rules: Option<String>,
    at_decision: bool,
}

/// A string as Python prints it.
fn py_str(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

fn py_opt_str(s: &Option<String>) -> String {
    s.as_deref().map_or_else(|| "None".to_owned(), py_str)
}

#[pymethods]
impl PyFollowStatus {
    fn __repr__(&self) -> String {
        let excused: Vec<String> = self.excused.iter().map(|e| py_str(e)).collect();
        format!(
            "FollowStatus(ok={}, excused=[{}], difference={}, left_rules={}, at_decision={})",
            if self.ok { "True" } else { "False" },
            excused.join(", "),
            py_opt_str(&self.difference),
            py_opt_str(&self.left_rules),
            if self.at_decision { "True" } else { "False" }
        )
    }
}

impl PyFollowStatus {
    fn of(s: FollowStatus) -> PyFollowStatus {
        let difference = s
            .difference
            .or_else(|| s.left_rules.map(|id| format!("the game left the rules: {id}")));
        PyFollowStatus {
            ok: s.ok,
            excused: s.excused.iter().map(|e| (*e).to_owned()).collect(),
            difference,
            left_rules: s.left_rules.map(str::to_owned),
            at_decision: s.at_decision,
        }
    }
}

/// A sim game followed decision by decision, the engine kept in step with it. A look-ahead copies
/// it at each decision of the AI seat.
#[pyclass(name = "Follower", module = "optcg_engine")]
struct PyFollower {
    follow: Follow,
    /// A call panicked, so the follow may be torn: it is broken until a restart succeeds.
    panicked: bool,
    db: Arc<CardDb>,
}

impl PyFollower {
    fn status_now(&self) -> PyFollowStatus {
        if self.panicked {
            return PyFollowStatus {
                ok: false,
                excused: Vec::new(),
                difference: Some("the engine panicked: only a restart continues the follow".to_owned()),
                left_rules: None,
                at_decision: false,
            };
        }
        PyFollowStatus::of(self.follow.status())
    }
}

#[pymethods]
impl PyFollower {
    #[new]
    #[pyo3(signature = (db, deck0, deck1, first, start, human_seat=None))]
    fn new(
        py: Python<'_>,
        db: &PyCardDb,
        deck0: &str,
        deck1: &str,
        first: i64,
        start: &Bound<'_, PyAny>,
        human_seat: Option<i64>,
    ) -> PyResult<PyFollower> {
        let text = json_text(py, start)?;
        let cards = db.db.clone();
        let follow = run(py, || {
            let start = parse_json(&text)?;
            let human = human_seat.map(seat_of).transpose()?;
            let mut setup = FollowSetup::live([deck0.to_owned(), deck1.to_owned()], seat_of(first)?, human);
            setup.version = state_version(&start["state"]);
            Follow::start(cards, differences()?, setup, &start).map_err(follow_fail)
        })?;
        Ok(PyFollower { follow, panicked: false, db: db.db.clone() })
    }

    /// The sim's next decision, before its pick, and the status there. Call it once per decision,
    /// for every decision of the game, whoever picks. While the follow is broken it keeps
    /// returning `ok=False` until `restart` succeeds. After `restart(d)`, never `sync(d)` again:
    /// that breaks the follow.
    fn sync(&mut self, py: Python<'_>, decision: &Bound<'_, PyAny>) -> PyResult<PyFollowStatus> {
        let text = json_text(py, decision)?;
        let follow = &mut self.follow;
        run_marking(py, &mut self.panicked, || {
            let decision = parse_json(&text)?;
            follow.sync(&decision);
            Ok(())
        })?;
        Ok(self.status_now())
    }

    /// The status of the newest decision taken by the constructor, `sync` or `restart`.
    fn status(&self) -> PyFollowStatus {
        self.status_now()
    }

    /// The pick the sim made for the newest decision, as one of that decision's actions. While the
    /// follow is broken it raises `RuntimeError`: skip it until a `restart` succeeds. An action
    /// that isn't one of the decision's raises `IllegalMove` and leaves the pick unapplied, so the
    /// next `sync` breaks the follow.
    fn apply(&mut self, py: Python<'_>, action: &Bound<'_, PyAny>) -> PyResult<()> {
        let text = json_text(py, action)?;
        if self.panicked {
            return Err(PyRuntimeError::new_err("the engine panicked: restart the follow first"));
        }
        let follow = &mut self.follow;
        run_marking(py, &mut self.panicked, || {
            let action = parse_json(&text)?;
            follow.apply(&action).map_err(follow_fail)
        })
    }

    /// Continues a broken follow from `decision`'s table and returns the status there.
    ///
    /// It takes a table at the first player's mulligan, the main phase, the attack target, the
    /// block step or the counter step, with `effect` empty and `shown` and `action_choices`
    /// empty. Any other table raises `TableRefused` and changes nothing: an effect resolving or
    /// waiting, the second player's mulligan, `Life_ActivateTrigger`, `Action_SelectingDeploySwap`
    /// and the like. Then keep calling `sync` and try again at a later decision.
    ///
    /// `restart(d)` takes the place of `sync(d)` for that decision (it may also follow a `sync(d)`
    /// that reported the break). Then `apply` the pick for `d` as usual, and sync the decisions
    /// after it. Calling `sync(d)` after `restart(d)` breaks the follow again.
    fn restart(&mut self, py: Python<'_>, decision: &Bound<'_, PyAny>) -> PyResult<PyFollowStatus> {
        let text = json_text(py, decision)?;
        let follow = &mut self.follow;
        let mut panicked = false;
        let done = run_marking(py, &mut panicked, || {
            let decision = parse_json(&text)?;
            follow.restart(&decision).map_err(follow_fail)
        });
        self.panicked |= panicked;
        done?;
        self.panicked = false;
        Ok(self.status_now())
    }

    /// The game as `seat` can know it at the sim's newest decision, from `seed`. Its log carries
    /// on from the follow's record numbers and log memory, as `FullGame.seat_copy` does.
    fn seat_copy(&self, py: Python<'_>, seat: i64, seed: u64) -> PyResult<PyGuessedGame> {
        let status = self.status_now();
        let sim = run(py, || {
            let seat = seat_of(seat)?;
            if !status.ok {
                return Err(Fail::Runtime("the follow is broken: restart it first".to_owned()));
            }
            if !status.at_decision {
                return Err(Fail::Runtime("the engine is not at the sim's decision".to_owned()));
            }
            let rules = Seat::BOTH.map(|s| {
                let rules = self.follow.rules(s);
                if rules.ai { rules.clone() } else { SeatRules::new(true) }
            });
            let game = self.follow.game().seat_copy(seat, seed);
            let memory = self.follow.log_memory().for_seat_copy(&game);
            Ok(SimGame::resumed(game, rules, self.follow.record_number(), memory))
        })?;
        Ok(PyGuessedGame { sim, db: self.db.clone() })
    }

    /// The whole table as the follow has it, hidden cards included.
    fn full_table<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let t = run(py, || Ok(export_state(self.follow.game())))?;
        to_py(py, &t)
    }
}

fn card_json(db: &CardDb, c: &CardView) -> Value {
    json!({
        "uid": c.uid, "id": db.def(c.card).id, "power": c.power, "cost": c.cost,
        "rested": c.rested, "don": c.don, "sick": c.sick, "silenced": c.silenced,
    })
}

fn ids_json(db: &CardDb, cards: &[CardIdx]) -> Value {
    Value::Array(cards.iter().map(|&c| json!(db.def(c).id)).collect())
}

fn counts_json(db: &CardDb, counts: &BTreeMap<CardIdx, u8>) -> Value {
    Value::Object(counts.iter().map(|(&c, &n)| (db.def(c).id.clone(), json!(n))).collect::<Map<_, _>>())
}

fn side_json(db: &CardDb, s: &SideView) -> Value {
    let list = |cards: &[CardView]| Value::Array(cards.iter().map(|c| card_json(db, c)).collect());
    json!({
        "leader": card_json(db, &s.leader), "characters": list(&s.characters), "stage": list(&s.stage),
        "trash": ids_json(db, &s.trash), "life_count": s.life_count,
        "life_face_up": ids_json(db, &s.life_face_up), "life_face_up_at": s.life_face_up_at,
        "hand_count": s.hand_count,
        "deck_count": s.deck_count, "don_active": s.don_active, "don_rested": s.don_rested,
        "don_deck": s.don_deck,
    })
}

fn view_json(db: &CardDb, v: &SeatView) -> Value {
    json!({
        "seat": v.seat.index(), "phase": format!("{:?}", v.phase), "turn": v.turn,
        "my_turn": v.my_turn, "counter_amount": v.counter_amount,
        "me": side_json(db, &v.me), "opp": side_json(db, &v.opp),
        "my_hand": v.my_hand.iter().map(|c| card_json(db, c)).collect::<Vec<_>>(),
        "opp_known_hand": counts_json(db, &v.opp_known_hand),
        "my_pool": counts_json(db, &v.my_pool), "opp_pool": counts_json(db, &v.opp_pool),
        "trigger": v.trigger.map(|c| db.def(c).id.clone()),
    })
}

/// What `seat` may know of a game, as core's `SeatView`: for tests of what a copy shows. On a
/// `FullGame` it is a full-information call: it lists that seat's real hand. For tests only: a
/// look-ahead must not call it on a `FullGame`, and has no reason to hold one.
#[pyfunction]
fn seat_view<'py>(py: Python<'py>, game: &Bound<'py, PyAny>, seat: i64) -> PyResult<Bound<'py, PyAny>> {
    let (full, guessed) = (game.cast::<PyFullGame>().ok(), game.cast::<PyGuessedGame>().ok());
    let full = full.map(|g| g.try_borrow()).transpose()?;
    let guessed = guessed.map(|g| g.try_borrow()).transpose()?;
    let (sim, db) = match (&full, &guessed) {
        (Some(g), _) => (&g.sim, &g.db),
        (_, Some(g)) => (&g.sim, &g.db),
        _ => return Err(PyValueError::new_err("seat_view takes a FullGame or a GuessedGame")),
    };
    let v = run(py, || Ok(view_json(db, &sim.game().view(seat_of(seat)?))))?;
    to_py(py, &v)
}

/// Applies `indices[i]` to `games[i]`, the GIL released. The games before a bad index keep their
/// moves. A game listed twice is borrowed twice, which is a `RuntimeError`.
#[pyfunction]
fn step_many(py: Python<'_>, games: Vec<Bound<'_, PyGuessedGame>>, indices: Vec<i64>) -> PyResult<()> {
    if games.len() != indices.len() {
        return Err(PyValueError::new_err(format!(
            "{} games but {} indices",
            games.len(),
            indices.len()
        )));
    }
    let mut guards = games.iter().map(|g| g.try_borrow_mut()).collect::<Result<Vec<_>, _>>()?;
    let mut sims: Vec<&mut SimGame> = guards.iter_mut().map(|g| &mut g.sim).collect();
    run(py, || {
        for (i, (sim, &index)) in sims.iter_mut().zip(&indices).enumerate() {
            apply_move(sim, index).map_err(|f| match f {
                Fail::Illegal(m) => Fail::Illegal(format!("game {i}: {m}")),
                other => other,
            })?;
        }
        Ok(())
    })
}

/// `bench`'s own stream for seat-copy seeds and moves: splitmix64.
struct Stream(u64);

impl Stream {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// How fast the look-ahead's calls run on `game`: seat copies for a quarter of `seconds`, then
/// random playouts of seat copies for the rest, timing `decision` (which builds the decision, as
/// the look-ahead uses it, and dropping it) and `apply` apart. The conversion to Python objects
/// isn't in the figures. A finished game is refused.
/// The seeds and moves come from a stream seeded with `seed`, never from the game.
#[pyfunction(name = "bench")]
#[pyo3(signature = (game, seat, seconds=1.0, seed=1))]
fn bench_game<'py>(
    py: Python<'py>,
    game: &Bound<'py, PyFullGame>,
    seat: i64,
    seconds: f64,
    seed: u64,
) -> PyResult<Bound<'py, PyDict>> {
    if !(seconds > 0.0 && seconds.is_finite()) {
        return Err(PyValueError::new_err(format!("seconds must be positive, not {seconds}")));
    }
    let guard = game.try_borrow()?;
    let real = &guard.sim;
    let rates = run(py, || {
        let seat = seat_of(seat)?;
        if real.is_over() {
            return Err(Fail::Illegal("the game is over: there is nothing to time".to_owned()));
        }
        let mut stream = Stream(seed);
        let copy_window = Duration::from_secs_f64(seconds / 4.0);
        let play_window = Duration::from_secs_f64(seconds * 0.75);
        let started = Instant::now();
        let mut copies = 0u64;
        while started.elapsed() < copy_window {
            std::hint::black_box(real.seat_copy(seat, stream.next()));
            copies += 1;
        }
        let copy_time = started.elapsed();

        let (mut decisions, mut steps) = (0u64, 0u64);
        let (mut decision_time, mut step_time) = (Duration::ZERO, Duration::ZERO);
        let started = Instant::now();
        let mut sim = real.seat_copy(seat, stream.next());
        while started.elapsed() < play_window {
            let t = Instant::now();
            let d = sim.decision();
            let Some(d) = d else {
                sim = real.seat_copy(seat, stream.next());
                continue;
            };
            let n = d["actions"].as_array().map_or(0, Vec::len);
            drop(d);
            decision_time += t.elapsed();
            decisions += 1;
            let pick = (stream.next() % n.max(1) as u64) as usize;
            let t = Instant::now();
            apply_move(&mut sim, pick as i64)?;
            step_time += t.elapsed();
            steps += 1;
        }
        let rate = |n: u64, t: Duration| n as f64 / t.as_secs_f64().max(1e-9);
        Ok([rate(copies, copy_time), rate(steps, step_time), rate(decisions, decision_time)])
    })?;
    let out = PyDict::new(py);
    out.set_item("seat_copies_per_s", rates[0])?;
    out.set_item("steps_per_s", rates[1])?;
    out.set_item("decisions_per_s", rates[2])?;
    Ok(out)
}

#[pymodule]
fn optcg_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add_class::<PyCardDb>()?;
    m.add_class::<PyFullGame>()?;
    m.add_class::<PyGuessedGame>()?;
    m.add_class::<PyFollower>()?;
    m.add_class::<PyFollowStatus>()?;
    m.add("DeckRefused", py.get_type::<DeckRefused>())?;
    m.add("TableRefused", py.get_type::<TableRefused>())?;
    m.add("IllegalMove", py.get_type::<IllegalMove>())?;
    m.add_function(wrap_pyfunction!(seat_view, m)?)?;
    m.add_function(wrap_pyfunction!(step_many, m)?)?;
    m.add_function(wrap_pyfunction!(bench_game, m)?)?;
    Ok(())
}
