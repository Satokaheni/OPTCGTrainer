use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Args as ClapArgs;
use optcg_cards::{CardDb, CardDef, CardIdx, CardKind, check_pieces, parse_deck, tested_ids};
use serde_json::json;

/// Copies of one card in a deck the sim allows.
const COPIES: usize = 4;
/// Different cards a deck is built around, at most.
const FOCUS: usize = 12;
const DECK_SIZE: usize = 50;

#[derive(ClapArgs)]
pub struct Args {
    /// The cards to record: ids separated by commas, or `@FILE` for a tested list such as
    /// `@engine/cards/tested-1.46a.txt`.
    #[arg(long, conflicts_with = "deck", required_unless_present = "deck")]
    cards: Option<String>,
    /// Two deck files, which play each other in every game.
    #[arg(long, num_args = 1, conflicts_with = "cards")]
    deck: Vec<PathBuf>,
    #[arg(long)]
    games: usize,
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Where to write the playlist: pairs of deck texts, which `record_sim_games.py --playlist` plays.
    #[arg(long)]
    out: PathBuf,
}

/// splitmix64, so that one seed always gives one playlist.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

pub fn run(root: &Path, set: Option<&str>, args: Args) -> Result<ExitCode, String> {
    let db = crate::load_db(root, set)?;
    if args.games == 0 {
        return Err("--games must be at least 1".to_owned());
    }
    let pairs = match &args.cards {
        Some(cards) => {
            let asked = read_cards(root, &db, cards)?;
            let (pairs, left_out) = build(&db, &asked, args.games, args.seed)?;
            for (id, why) in left_out {
                eprintln!("optcg: {id} is left out: {why}");
            }
            pairs
        }
        None => {
            let [a, b] = <[PathBuf; 2]>::try_from(args.deck).map_err(|_| "--deck takes two deck files".to_owned())?;
            let texts = [a, b].map(|path| {
                let path = crate::bots::deck_file(root, &path.to_string_lossy());
                fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
            });
            let texts = [texts[0].clone()?, texts[1].clone()?];
            for text in &texts {
                let deck = parse_deck(text, &db).map_err(|e| e.to_string())?;
                check_pieces(&deck, &db).map_err(|u| format!("the engine can't play this deck, so its games could not be replayed:\n{u}"))?;
            }
            vec![texts; args.games]
        }
    };
    let name = db.set_name().to_owned();
    let playlist = json!({"set": name, "seed": args.seed, "games": pairs.len(), "pairs": pairs});
    if let Some(dir) = args.out.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(&args.out, serde_json::to_string(&playlist).expect("a playlist is JSON"))
        .map_err(|e| format!("{}: {e}", args.out.display()))?;
    println!("wrote {} games for the set {name} to {}", pairs.len(), args.out.display());
    Ok(ExitCode::SUCCESS)
}

fn read_cards(root: &Path, db: &CardDb, spec: &str) -> Result<Vec<CardIdx>, String> {
    let ids: Vec<String> = match spec.strip_prefix('@') {
        Some(file) => {
            let direct = Path::new(file);
            let path = if direct.is_file() { direct.to_owned() } else { root.join(file) };
            let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            tested_ids(&text).into_iter().map(str::to_owned).collect()
        }
        None => spec.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect(),
    };
    let mut seen = BTreeSet::new();
    ids.iter()
        .filter(|id| seen.insert(id.as_str()))
        .map(|id| db.idx(id).ok_or_else(|| format!("no card {id} in the set {}", db.set_name())))
        .collect()
}

/// A card that plays now, whatever the tested list says about its set: it has every piece, and
/// either no effect data or a place on the list.
fn works(def: &CardDef) -> bool {
    has_every_piece(def) && (def.actions.is_empty() || def.tested)
}

/// A card the engine can replay, listed or not: a game with it is how it earns its place.
fn has_every_piece(def: &CardDef) -> bool {
    !def.id.is_empty() && def.unsupported.is_empty()
}

pub(crate) fn shares_a_color(a: &CardDef, b: &CardDef) -> bool {
    a.colors.iter().any(|c| b.colors.contains(c))
}

/// Whether `leader` meets what the card's abilities ask of the Leader.
pub(crate) fn leader_fits(leader: &CardDef, card: &CardDef) -> bool {
    card.actions.iter().all(|a| {
        let p = &a.proc;
        (p.leader_name_required.is_empty()
            || p.leader_name_required.iter().any(|n| leader.name == *n || leader.extra_names.contains(n)))
            && (p.leader_category_required.is_empty()
                || p.leader_category_required.iter().any(|c| leader.categories.contains(c)))
    })
}

/// Whether the card has an [On Play] effect that this Leader negates, as OP09-081 Teach does.
pub(crate) fn on_play_negated(leader: &CardDef, card: &CardDef) -> bool {
    card.actions.iter().any(|a| a.proc.on_play)
        && leader.actions.iter().any(|a| a.proc.passive && a.steps.first().is_some_and(|s| s.effect.no_on_plays))
}

/// What a step asks of the Leader: it runs only when the Leader has one of these names or types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LeaderNeed {
    names: Vec<String>,
    categories: Vec<u16>,
}

impl LeaderNeed {
    pub(crate) fn met_by(&self, leader: &CardDef) -> bool {
        (self.names.is_empty() || self.names.iter().any(|n| leader.name == *n || leader.extra_names.contains(n)))
            && (self.categories.is_empty() || self.categories.iter().any(|c| leader.categories.contains(c)))
    }

    /// Words for a line that says what the card waits for.
    fn describe(&self, db: &CardDb) -> String {
        let types = self.categories.iter().map(|c| match db.rules().categories.get(c) {
            Some(name) => format!("type {c} ({name})"),
            None => format!("type {c}"),
        });
        let names = self.names.iter().map(|n| format!("the name {n}"));
        types.chain(names).collect::<Vec<_>>().join(" or ")
    }
}

/// What the steps of the card ask of the Leader, once each.
pub(crate) fn leader_needs(def: &CardDef) -> Vec<LeaderNeed> {
    let mut needs: Vec<LeaderNeed> = Vec::new();
    for d in def.actions.iter().flat_map(|a| &a.steps).map(|s| &s.details) {
        let need = LeaderNeed { names: d.leader_name_required.clone(), categories: d.leader_category_required.clone() };
        if (!need.names.is_empty() || !need.categories.is_empty()) && !needs.contains(&need) {
            needs.push(need);
        }
    }
    needs
}

/// What an effect step asks of the cards on the table so that it can act: it takes cards that
/// have this name, type or kind, from the effect owner's side or the opponent's.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Ask {
    names: Vec<String>,
    not_names: Vec<String>,
    categories: Vec<u16>,
    kinds: Vec<u8>,
    colors: Vec<u8>,
    cost_or_less: u8,
    cost_or_more: u8,
    from_opponent: bool,
}

impl Ask {
    fn matches(&self, def: &CardDef) -> bool {
        let named = |n: &String| def.name == *n || def.extra_names.contains(n);
        (self.names.is_empty() || self.names.iter().any(named))
            && !self.not_names.iter().any(named)
            && (self.categories.is_empty() || self.categories.iter().any(|c| def.categories.contains(c)))
            && (self.kinds.is_empty() || self.kinds.contains(&(def.kind as u8)))
            && (self.colors.is_empty() || def.colors.iter().any(|&c| self.colors.contains(&(c as u8))))
            && (self.cost_or_less == 0 || def.cost <= self.cost_or_less as i8)
            && (self.cost_or_more == 0 || def.cost >= self.cost_or_more as i8)
    }
}

/// What the card's effects ask of the decks, once each. A step that only filters, a target that is
/// the card itself or the cards the step before chose, and a target that is only a Leader ask
/// nothing, and neither does a target with no condition on the card: any deck has such cards. A
/// look into the trash takes no card itself, but its first target says which trash cards it looks
/// at, so it asks as if it took them.
fn asks_of(def: &CardDef) -> Vec<Ask> {
    let mut asks: Vec<Ask> = Vec::new();
    for (step, t) in def.actions.iter().flat_map(|a| &a.steps).flat_map(|s| s.targets.iter().map(move |t| (s, t))) {
        let takes = t.target_count > 0 || t.auto_all_matching_targets || step.effect.start_top_deck_from_trash;
        let in_a_deck_zone = t.hand_card || t.deployed_character || t.trash_card || t.top_deck_card;
        let ask = Ask {
            names: t.only_names.clone(),
            not_names: t.not_names.clone(),
            categories: t.only_categories.clone(),
            kinds: t.only_types.clone(),
            colors: t.only_colors.clone(),
            cost_or_less: t.cost_or_less.max(t.original_cost_or_less),
            cost_or_more: t.cost_or_more,
            from_opponent: t.enemy_only,
        };
        let restricts = !(ask.names.is_empty() && ask.categories.is_empty() && ask.kinds.is_empty());
        if takes && in_a_deck_zone && restricts && !t.auto_self && !t.auto_copy_previous_targets && !asks.contains(&ask) {
            asks.push(ask);
        }
    }
    asks
}

/// The asked cards that went into no deck, each with why.
type LeftOut = Vec<(String, String)>;

/// Cards an ask wants in a deck, at least, when its card is: enough that a random game gets to
/// have one in play.
const SUPPORT: usize = 8;

/// A deck as it is planned: its Leader and the asked cards it is built around, in the order they
/// were taken.
struct Skeleton {
    leader: CardIdx,
    focus: Vec<CardIdx>,
}

/// What the decks are built from.
struct Pools {
    /// Leaders with every piece.
    leaders: Vec<CardIdx>,
    /// Cards that work now, which fill a deck.
    fill: Vec<CardIdx>,
    /// Cards with every piece, listed or not, which a deck may hold so that an effect can act.
    pieces: Vec<CardIdx>,
}

/// `games` pairs of decks, built so that every asked card is in as many games as it can be. Each
/// deck takes the asked cards furthest from the bar (the fewest games planned so far), 4 copies
/// each and at most 12 different ones, and a Leader of their color that meets their Leader
/// conditions: any Leader with every piece, the tested ones first. A card whose effect takes cards
/// of a name, type or kind it names brings enough of them, and one that takes the opponent's
/// brings them to the other deck of the pair, where its colors allow. The rest is filled to 50
/// with cards of that color that already work. Decks follow Unlimited, so no card is banned. Also
/// returns the asked cards that went into no deck, with why.
pub fn build(db: &CardDb, asked: &[CardIdx], games: usize, seed: u64) -> Result<(Vec<[String; 2]>, LeftOut), String> {
    let mut rng = Rng(seed);
    let mut left_out = Vec::new();
    let mut wanted: Vec<CardIdx> = Vec::new();
    for &idx in asked {
        let def = db.def(idx);
        if def.unsupported.is_empty() {
            wanted.push(idx);
        } else {
            let pieces: Vec<&str> = def.unsupported.iter().map(String::as_str).collect();
            left_out.push((def.id.clone(), format!("the engine lacks {}, so no game with it could be replayed", pieces.join(", "))));
        }
    }
    if wanted.is_empty() {
        return Err("none of the cards can be played by the engine yet".to_owned());
    }
    let all = || (0..db.len() as u16).map(CardIdx);
    let pools = Pools {
        leaders: all().filter(|&i| db.def(i).kind == CardKind::Leader && has_every_piece(db.def(i))).collect(),
        fill: all().filter(|&i| db.def(i).kind != CardKind::Leader && works(db.def(i))).collect(),
        pieces: all().filter(|&i| db.def(i).kind != CardKind::Leader && has_every_piece(db.def(i))).collect(),
    };

    let mut planned: BTreeMap<CardIdx, usize> = wanted.iter().map(|&i| (i, 0)).collect();
    let mut pairs: Vec<[String; 2]> = Vec::with_capacity(games);
    while pairs.len() < games {
        if planned.is_empty() {
            return Err("none of the asked cards can be put in a deck with a Leader that suits it".to_owned());
        }
        let mut skeletons: Vec<Skeleton> = Vec::new();
        while skeletons.len() < 2 {
            if planned.is_empty() {
                break;
            }
            let mut need: Vec<(usize, u64, CardIdx)> = planned.iter().map(|(&i, &n)| (n, rng.next(), i)).collect();
            need.sort();
            let anchor = need[0].2;
            let sk = match skeleton_around(db, anchor, &need, &pools, &mut rng) {
                Ok(sk) => sk,
                Err(why) => {
                    left_out.push((db.def(anchor).id.clone(), why));
                    planned.remove(&anchor);
                    continue;
                }
            };
            for idx in sk.focus.iter().chain([&sk.leader]) {
                if let Some(n) = planned.get_mut(idx) {
                    *n += 1;
                }
            }
            skeletons.push(sk);
        }
        let [a, b] = <[Skeleton; 2]>::try_from(skeletons)
            .map_err(|_| "none of the asked cards can be put in a deck with a Leader that suits it".to_owned())?;
        let decks = [(&a, assemble(db, &a, &b.focus, &pools, &mut rng)), (&b, assemble(db, &b, &a.focus, &pools, &mut rng))];
        let mut failed = false;
        for (sk, deck) in &decks {
            if deck.is_none() {
                let anchor = sk.focus.first().copied().unwrap_or(sk.leader);
                left_out.push((db.def(anchor).id.clone(), "too few cards of its Leader's color work to fill a deck".to_owned()));
                planned.remove(&anchor);
                failed = true;
            }
        }
        if failed {
            continue;
        }
        for (sk, deck) in &decks {
            let deck = deck.as_ref().expect("both decks were built");
            for idx in sk.focus.iter().filter(|i| !deck.cards.iter().any(|c| c.0 == **i)) {
                if let Some(n) = planned.get_mut(idx) {
                    *n = n.saturating_sub(1);
                }
            }
            for idx in deck.cards.iter().map(|c| &c.0).filter(|i| !sk.focus.contains(i)) {
                if let Some(n) = planned.get_mut(idx) {
                    *n += 1;
                }
            }
        }
        let [(_, Some(deck_a)), (_, Some(deck_b))] = decks else { unreachable!("both decks were built") };
        pairs.push([deck_a.text(db), deck_b.text(db)]);
    }
    Ok((pairs, left_out))
}

struct Deck {
    leader: CardIdx,
    /// Every card but the Leader, with its copies.
    cards: Vec<(CardIdx, usize)>,
}

impl Deck {
    fn text(&self, db: &CardDb) -> String {
        let mut text = format!("1x{}\n", db.def(self.leader).id);
        for &(idx, n) in &self.cards {
            text.push_str(&format!("{n}x{}\n", db.def(idx).id));
        }
        text
    }
}

/// The Leader and the asked cards of a deck built around `anchor`. An asked Leader that suits the
/// card is its Leader, else a Leader with every piece, preferring one that meets what the card's
/// steps ask of the Leader, then one with cards of its color for everything the card's effects ask
/// for, then a tested one. `Err` says why no Leader will do, naming the type or name a step of the
/// card waits for when no Leader with every piece has it.
fn skeleton_around(
    db: &CardDb,
    anchor: CardIdx,
    need: &[(usize, u64, CardIdx)],
    pools: &Pools,
    rng: &mut Rng,
) -> Result<Skeleton, String> {
    let anchor_def = db.def(anchor);
    let is_leader = anchor_def.kind == CardKind::Leader;
    let leader = if is_leader {
        anchor
    } else {
        let suits = |l: &CardIdx| shares_a_color(db.def(*l), anchor_def) && leader_fits(db.def(*l), anchor_def);
        let asked = need.iter().map(|n| n.2).find(|&i| db.def(i).kind == CardKind::Leader && suits(&i));
        match asked {
            Some(l) => l,
            None => {
                let asks: Vec<Ask> = asks_of(anchor_def).into_iter().filter(|a| !a.from_opponent).collect();
                let supported = |l: &CardIdx| {
                    asks.iter().all(|ask| {
                        pools.pieces.iter().any(|&c| shares_a_color(db.def(*l), db.def(c)) && ask.matches(db.def(c)))
                    })
                };
                let fits: Vec<CardIdx> = pools.leaders.iter().copied().filter(suits).collect();
                let needs = leader_needs(anchor_def);
                if let Some(waits) = needs.iter().find(|n| !fits.iter().any(|&l| n.met_by(db.def(l)))) {
                    return Err(format!("no Leader with every piece of its color is of {}, which a step of it waits for", waits.describe(db)));
                }
                let rank = |l: &CardIdx| {
                    let unmet = needs.iter().filter(|n| !n.met_by(db.def(*l))).count();
                    let negated = on_play_negated(db.def(*l), anchor_def);
                    (unmet + usize::from(negated), !supported(l), !works(db.def(*l)))
                };
                let best = fits.iter().map(rank).min().ok_or("no Leader with every piece meets what it needs")?;
                let best: Vec<CardIdx> = fits.into_iter().filter(|l| rank(l) == best).collect();
                best[rng.below(best.len())]
            }
        }
    };
    let leader_def = db.def(leader);
    let mut focus: Vec<CardIdx> = Vec::new();
    if !is_leader {
        focus.push(anchor);
    }
    for &(_, _, idx) in need {
        let def = db.def(idx);
        if focus.len() >= FOCUS {
            break;
        }
        if def.kind != CardKind::Leader
            && !focus.contains(&idx)
            && shares_a_color(leader_def, def)
            && !on_play_negated(leader_def, def)
            && leader_fits(leader_def, def)
            && leader_needs(def).iter().all(|n| n.met_by(leader_def))
        {
            focus.push(idx);
        }
    }
    Ok(Skeleton { leader, focus })
}

/// The deck for `sk`: each asked card with 4 copies and the cards its effects ask for, as many
/// asked cards as fit, then the cards the other deck's asked cards ask the opponent for, then cards
/// that work to fill it to 50. `None` when too few cards of its color work to fill it.
fn assemble(db: &CardDb, sk: &Skeleton, opponent_focus: &[CardIdx], pools: &Pools, rng: &mut Rng) -> Option<Deck> {
    let leader_def = db.def(sk.leader);
    let allowed = |idx: CardIdx| {
        let def = db.def(idx);
        shares_a_color(leader_def, def) && leader_fits(leader_def, def) && !on_play_negated(leader_def, def)
    };
    let total = |cards: &[(CardIdx, usize)]| cards.iter().map(|c| c.1).sum::<usize>();
    let holding = |cards: &[(CardIdx, usize)], ask: &Ask| {
        cards.iter().filter(|(i, _)| ask.matches(db.def(*i))).map(|c| c.1).sum::<usize>()
    };
    // Adds cards that satisfy `ask`, the ones that already work first, until the deck holds enough.
    let support = |cards: &mut Vec<(CardIdx, usize)>, ask: &Ask, rng: &mut Rng| {
        let mut options: Vec<(bool, u64, CardIdx)> = pools
            .pieces
            .iter()
            .copied()
            .filter(|&i| allowed(i) && ask.matches(db.def(i)) && !cards.iter().any(|c| c.0 == i))
            .map(|i| (!works(db.def(i)), rng.next(), i))
            .collect();
        options.sort();
        for (_, _, idx) in options {
            if holding(cards, ask) >= SUPPORT || total(cards) + COPIES > DECK_SIZE {
                break;
            }
            cards.push((idx, COPIES));
        }
    };
    let mut cards: Vec<(CardIdx, usize)> = Vec::new();
    for &f in &sk.focus {
        if cards.iter().any(|c| c.0 == f) {
            continue;
        }
        let mut tried = cards.clone();
        tried.push((f, COPIES));
        for ask in asks_of(db.def(f)).iter().filter(|a| !a.from_opponent) {
            support(&mut tried, ask, rng);
        }
        if total(&tried) <= DECK_SIZE {
            cards = tried;
        }
    }
    for ask in opponent_focus.iter().flat_map(|&f| asks_of(db.def(f))).filter(|a| a.from_opponent) {
        support(&mut cards, &ask, rng);
    }
    let mut left = DECK_SIZE - total(&cards);
    let mut candidates: Vec<CardIdx> =
        pools.fill.iter().copied().filter(|&i| allowed(i) && !cards.iter().any(|c| c.0 == i)).collect();
    while left > 0 && !candidates.is_empty() {
        let idx = candidates.swap_remove(rng.below(candidates.len()));
        let n = left.min(COPIES);
        cards.push((idx, n));
        left -= n;
    }
    (left == 0).then_some(Deck { leader: sk.leader, cards })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use optcg_cards::testing::test_db;
    use serde_json::{Value, json};

    use super::*;

    fn step(target: Value, effect: Value) -> Value {
        json!({ "details": {}, "target": target, "effect": effect })
    }

    /// A blue and a red Leader, 20 plain Characters of each color, and cards whose effects ask for
    /// others: NEEDY (blue) takes a friendly Character named Helper, SMASH (red) takes an opposing
    /// Character of type 5, and LONELY (blue) takes one named Nobody, which no card is.
    fn db() -> Arc<CardDb> {
        let mut lines = String::new();
        let mut add = |id: &str, def: Value| lines.push_str(&format!("{id}\t{}\n", json!({ "cardDefinition": def })));
        let leader = |name: &str, color: u8| {
            json!({ "cardType": 0, "characterName": name, "cardLife": 5, "cardPower": 5000, "cardColors": [color] })
        };
        let character = |name: &str, color: u8, category: u16, actions: Value| {
            json!({ "cardType": 1, "characterName": name, "cardCost": 2, "cardPower": 3000, "cardColors": [color],
                    "cardCategories": [category], "actionV3s": actions })
        };
        let takes = |target: Value, effect: Value| json!([{ "proc": { "OnPlay": true }, "steps": [step(json!([target]), effect)] }]);
        add("LB", leader("Blue Leader", 2));
        add("LR", leader("Red Leader", 0));
        for i in 0..20 {
            add(&format!("VB{i}"), character(&format!("Blue {i}"), 2, 1, json!([])));
            add(&format!("VR{i}"), character(&format!("Red {i}"), 0, 1, json!([])));
        }
        let friendly = |name: &str| json!({ "TargetCount": 1, "DeployedCharacter": true, "FriendlyOnly": true, "OnlyNames": [name] });
        add("NEEDY", character("Needy", 2, 1, takes(friendly("Helper"), json!({ "BuffPower": 1000 }))));
        add("LONELY", character("Lonely", 2, 1, takes(friendly("Nobody"), json!({ "BuffPower": 1000 }))));
        add("HELP-B1", character("Helper", 2, 1, json!([])));
        add("HELP-B2", character("Helper", 2, 1, json!([])));
        add("HELP-R", character("Helper", 0, 1, json!([])));
        let enemy = json!({ "TargetCount": 1, "DeployedCharacter": true, "EnemyOnly": true, "OnlyCategories": [5] });
        add("SMASH", character("Smash", 0, 1, takes(enemy, json!({ "TrashCard": true }))));
        let leader_of_type = json!({ "cardType": 0, "characterName": "Typed Leader", "cardLife": 5, "cardPower": 5000,
                                      "cardColors": [2], "cardCategories": [9] });
        add("LB9", leader_of_type);
        for i in 0..3 {
            add(&format!("TRB{i}"), character(&format!("Trashed B{i}"), 2, 7, json!([])));
            add(&format!("TRR{i}"), character(&format!("Trashed R{i}"), 0, 7, json!([])));
        }
        // Looks into the trash for type 7, then takes one of what it saw.
        let dig = json!([{ "proc": { "OnPlay": true }, "steps": [
            { "details": {}, "target": [{ "TargetCount": 0, "TrashCard": true, "OnlyCategories": [7] }],
              "effect": { "StartTopDeckFromTrash": true } },
            { "details": {}, "target": [{ "TargetCount": 1, "TopDeckCard": true }], "effect": { "SendToHand": true } }
        ] }]);
        add("DIG", character("Dig", 2, 1, dig));
        // A second step that only a Leader of type `n` allows.
        let waits = |n: u16| json!([{ "proc": { "OnPlay": true }, "steps": [
            step(json!([]), json!({ "BuffPower": 1000 })),
            { "details": { "LeaderCategoryRequired": [n] }, "target": [], "effect": { "DrawCards": 1 } }
        ] }]);
        add("STEPPY", character("Steppy", 2, 1, waits(9)));
        add("NOWAY", character("Noway", 2, 1, waits(77)));
        for i in 0..3 {
            add(&format!("FOE-B{i}"), character(&format!("Foe B{i}"), 2, 5, json!([])));
            add(&format!("FOE-R{i}"), character(&format!("Foe R{i}"), 0, 5, json!([])));
        }
        test_db(&lines)
    }

    fn asked(db: &CardDb, ids: &[&str]) -> Vec<CardIdx> {
        ids.iter().map(|id| db.idx(id).expect("a card")).collect()
    }

    /// How many copies of the cards whose id starts with one of `prefixes` a deck text lists.
    fn copies(text: &str, prefixes: &[&str]) -> usize {
        text.lines()
            .filter_map(|l| l.split_once('x'))
            .filter(|(_, id)| prefixes.iter().any(|p| id.starts_with(p)))
            .map(|(n, _)| n.parse::<usize>().expect("a count"))
            .sum()
    }

    fn total(text: &str) -> usize {
        copies(text, &[""]) - 1
    }

    #[test]
    fn an_effect_that_takes_cards_by_name_brings_enough_of_them_of_the_leaders_color() {
        let db = db();
        let (pairs, _) = build(&db, &asked(&db, &["NEEDY"]), 12, 1).expect("builds");
        let decks: Vec<&String> = pairs.iter().flatten().collect();
        assert_eq!(decks.len(), 24);
        for text in decks {
            assert_eq!(total(text), 50, "{text}");
            assert_eq!(copies(text, &["NEEDY"]), 4, "{text}");
            assert!(copies(text, &["HELP-B"]) >= 8, "enough Helpers to have one in play: {text}");
            assert_eq!(copies(text, &["HELP-R"]), 0, "a red Helper can't be in a blue deck: {text}");
        }
    }

    #[test]
    fn an_effect_that_takes_the_opponents_cards_brings_them_to_the_other_deck_of_the_pair() {
        let db = db();
        let (pairs, _) = build(&db, &asked(&db, &["SMASH", "NEEDY"]), 20, 3).expect("builds");
        let mut checked = 0;
        for [a, b] in &pairs {
            assert_eq!((total(a), total(b)), (50, 50));
            for (mine, theirs) in [(a, b), (b, a)] {
                if copies(mine, &["SMASH"]) > 0 {
                    checked += 1;
                    assert!(copies(theirs, &["FOE-"]) >= 8, "the opponent has Characters of the type SMASH takes: {theirs}");
                    let their_color = if theirs.starts_with("1xLB") { "FOE-B" } else { "FOE-R" };
                    let other = if their_color == "FOE-B" { "FOE-R" } else { "FOE-B" };
                    assert_eq!(copies(theirs, &[other]), 0, "only cards of the opponent's own colors: {theirs}");
                }
            }
        }
        assert!(checked >= 10, "{checked} decks held SMASH");
    }

    #[test]
    fn a_card_whose_effect_asks_for_a_card_nobody_has_still_gets_a_deck() {
        let db = db();
        let (pairs, left_out) = build(&db, &asked(&db, &["LONELY"]), 4, 1).expect("builds");
        assert_eq!(pairs.len(), 4);
        assert!(left_out.is_empty(), "{left_out:?}");
        assert!(pairs.iter().flatten().all(|t| total(t) == 50 && copies(t, &["LONELY"]) == 4));
    }

    #[test]
    fn a_look_into_the_trash_for_a_type_brings_enough_cards_of_it() {
        let db = db();
        let (pairs, left_out) = build(&db, &asked(&db, &["DIG"]), 8, 2).expect("builds");
        assert!(left_out.is_empty(), "{left_out:?}");
        for text in pairs.iter().flatten() {
            assert_eq!(copies(text, &["DIG"]), 4, "{text}");
            assert!(copies(text, &["TRB"]) >= 8, "cards of the type its look takes from the trash: {text}");
            assert_eq!(copies(text, &["TRR"]), 0, "{text}");
        }
    }

    /// Teach (OP09-081) negates his own player's [On Play] effects, so Caribou's can't work under him.
    #[test]
    fn a_leader_that_negates_the_cards_own_on_play_is_passed_over() {
        let db = optcg_cards::testing::set_db("1.46b");
        let (pairs, left_out) = build(&db, &asked(&db, &["OP11-083"]), 20, 5).expect("builds");
        assert!(left_out.is_empty(), "{left_out:?}");
        for text in pairs.iter().flatten().filter(|t| copies(t, &["OP11-083"]) > 0) {
            assert!(!text.starts_with("1xOP09-081\n"), "{text}");
        }
    }

    /// Also when Caribou comes into a deck built around another asked card.
    #[test]
    fn no_deck_holds_an_asked_on_play_its_leader_negates() {
        let db = optcg_cards::testing::set_db("1.46b");
        let (pairs, _) = build(&db, &asked(&db, &["OP09-097", "OP11-083"]), 20, 5).expect("builds");
        let with: Vec<&String> = pairs.iter().flatten().filter(|t| copies(t, &["OP11-083"]) > 0).collect();
        assert!(!with.is_empty());
        assert_eq!(with.iter().filter(|t| t.starts_with("1xOP09-081\n")).count(), 0);
    }

    #[test]
    fn a_leader_that_meets_a_steps_own_condition_is_preferred() {
        let db = db();
        let (pairs, left_out) = build(&db, &asked(&db, &["STEPPY"]), 12, 5).expect("builds");
        assert!(left_out.is_empty(), "{left_out:?}");
        for text in pairs.iter().flatten() {
            assert!(text.starts_with("1xLB9\n"), "the Leader of type 9, which the second step asks for: {text}");
        }
    }

    #[test]
    fn a_card_whose_step_waits_for_a_type_no_ready_leader_has_is_left_out_and_says_which() {
        let db = db();
        let (pairs, left_out) = build(&db, &asked(&db, &["NOWAY", "NEEDY"]), 4, 5).expect("builds");
        assert!(pairs.iter().flatten().all(|t| copies(t, &["NEEDY"]) == 4), "the other card still gets its decks");
        let (id, why) = left_out.iter().find(|(id, _)| id == "NOWAY").expect("it is named");
        assert_eq!(id, "NOWAY");
        assert!(why.contains("77"), "the line names the type it waits for: {why}");
    }

    #[test]
    fn what_a_step_takes_is_read_from_its_targets() {
        let db = db();
        let needy = asks_of(db.def(db.idx("NEEDY").unwrap()));
        assert_eq!(needy.len(), 1);
        assert_eq!((needy[0].names.as_slice(), needy[0].from_opponent), (&["Helper".to_owned()][..], false));
        let smash = asks_of(db.def(db.idx("SMASH").unwrap()));
        assert_eq!((smash[0].categories.as_slice(), smash[0].from_opponent), (&[5u16][..], true));
        assert!(asks_of(db.def(db.idx("VB0").unwrap())).is_empty(), "a card with no effect asks for nothing");
        assert!(smash[0].matches(db.def(db.idx("FOE-B0").unwrap())) && !smash[0].matches(db.def(db.idx("VB0").unwrap())));
    }
}
