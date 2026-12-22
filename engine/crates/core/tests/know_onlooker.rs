//! An onlooker that follows no card by its number: facts "at least n of card c lie among these places".
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use optcg_cards::testing::set_db;
use optcg_cards::{CardDb, CardIdx, CardKind, Deck, repo_path};
use optcg_core::bot::RandomBot;
use optcg_core::Event;
use optcg_core::rng::Rng;
use optcg_core::setup::new_game_unchecked;
use optcg_core::{Game, Seat, Uid, ZoneKind};

type Fact = (BTreeSet<Uid>, CardIdx, u8);
const HIDDEN: [ZoneKind; 3] = [ZoneKind::Hand, ZoneKind::Deck, ZoneKind::Life];

struct Onlooker { o: Seat, zone: BTreeMap<Uid, Option<ZoneKind>>, facts: Vec<Fact>, odd: u32 }

fn zones(g: &Game, o: Seat) -> BTreeMap<Uid, Option<ZoneKind>> {
    ZoneKind::ALL.into_iter().flat_map(|z| g.zone(o, z).into_iter().map(move |(u, _)| (u, Some(z)))).collect()
}
impl Onlooker {
    fn new(g: &Game, w: Seat) -> Self { let o = w.other(); Onlooker { o, zone: zones(g, o), facts: vec![], odd: 0 } }
    fn at(&self, z: ZoneKind) -> BTreeSet<Uid> { self.zone.iter().filter(|(_, v)| **v == Some(z)).map(|(u, _)| *u).collect() }
    /// The places of `s` can't be told apart from now on. Facts inside `s` add up to one about `s`;
    /// one that is partly outside becomes one about both, alone and together with those inside.
    fn close(&mut self, s: &BTreeSet<Uid>) {
        if s.len() < 2 { return }
        let names: BTreeSet<CardIdx> = self.facts.iter().filter(|f| !f.0.is_disjoint(s) && !s.is_subset(&f.0)).map(|f| f.1).collect();
        for c in names {
            let (hit, mut keep): (Vec<Fact>, Vec<Fact>) = self.facts.drain(..).partition(|f| f.1 == c && !f.0.is_disjoint(s) && !s.is_subset(&f.0));
            let (inside, partly): (Vec<Fact>, Vec<Fact>) = hit.into_iter().partition(|f| f.0.is_subset(s));
            let n = pack(&inside, &|f| f.2);
            if n > 0 { keep.push((s.clone(), c, n)) }
            for f in &partly {
                let u: BTreeSet<Uid> = f.0.union(s).copied().collect();
                let apart: Vec<Fact> = inside.iter().filter(|g| g.0.is_disjoint(&f.0)).cloned().collect();
                keep.push((u, c, f.2 + pack(&apart, &|f| f.2)));
            }
            if partly.len() > 1 { let u = partly.iter().flat_map(|f| f.0.iter().copied()).chain(s.iter().copied()).collect(); let all: Vec<Fact> = partly.iter().chain(&inside).cloned().collect(); keep.push((u, c, pack(&all, &|f| f.2))) }
            let mut out: Vec<Fact> = vec![];
            for f in keep { if !out.iter().any(|g| g.1 == f.1 && g.2 >= f.2 && g.0.is_subset(&f.0)) { out.retain(|g| !(g.1 == f.1 && f.2 >= g.2 && f.0.is_subset(&g.0))); out.push(f) } }
            self.facts = out;
        }
    }
    fn see(&mut self, t: Uid, c: CardIdx) {
        for (f, d, n) in &mut self.facts { if f.remove(&t) && *d == c { *n -= 1 } }
        self.facts.retain(|f| f.2 > 0);
        self.facts.retain(|f| !(f.1 == c && f.0.is_empty()));
        self.facts.push((BTreeSet::from([t]), c, 1));
    }
    fn go(&mut self, g: &Game, t: Uid, to: Option<ZoneKind>) {
        if self.zone.get(&t) == Some(&Some(ZoneKind::Hand)) && to != Some(ZoneKind::Hand) { let h = self.at(ZoneKind::Hand); self.close(&h) }
        if to.is_some_and(|z| z.is_open()) { self.see(t, g.card(t).card) }
        self.zone.insert(t, to);
    }
    fn before(&mut self, g: &Game) {
        let w = self.o.other();
        if let Some((left, _)) = g.arranging(self.o) { self.close(&left.into_iter().collect()) }
        if g.looker() == Some(self.o) {
            let deck = self.at(ZoneKind::Deck);
            let l: BTreeSet<Uid> = g.shown().iter().copied().filter(|u| deck.contains(u)).collect();
            let mine = g.shown_to(w);
            if !l.iter().all(|u| mine.contains(u)) { self.close(&l) }
        }
    }
    fn after(&mut self, g: &Game, ev: &[Event]) {
        let mut down: BTreeSet<Uid> = BTreeSet::new();
        for e in ev {
            match *e {
                Event::Mulligan { seat, redrew: true } if seat == self.o => { self.facts.clear(); self.zone = zones(g, self.o); return }
                Event::Drew { seat, uid } if seat == self.o => self.go(g, uid, Some(ZoneKind::Hand)),
                Event::Moved { uid, to, .. } if g.card(uid).owner == self.o => { self.go(g, uid, Some(to)); if to == ZoneKind::Deck { down.insert(uid); } }
                Event::Played { uid, .. } if g.card(uid).owner == self.o => { let z = if g.db().def(g.card(uid).card).kind == CardKind::Stage { ZoneKind::Stage } else { ZoneKind::Characters }; self.go(g, uid, Some(z)) }
                Event::Revealed { uid } if g.card(uid).owner == self.o => {
                    if self.zone[&uid] == Some(ZoneKind::Hand) { let h = self.at(ZoneKind::Hand); self.close(&h) }
                    self.see(uid, g.card(uid).card)
                }
                _ => {}
            }
        }
        self.close(&down);
        let now = zones(g, self.o);
        for (u, z) in self.zone.clone() { let n = now.get(&u).copied().flatten(); if n != z { self.odd += u32::from(n.is_some_and(|z| !z.is_open())); self.go(g, u, n) } }
    }
    fn sure(&self, z: ZoneKind) -> BTreeMap<CardIdx, u8> {
        let names: BTreeSet<CardIdx> = self.facts.iter().map(|f| f.1).collect();
        names.into_iter().filter_map(|c| {
            let v: Vec<Fact> = self.facts.iter().filter(|f| f.1 == c).cloned().collect();
            let n = pack(&v, &|f| f.2.saturating_sub(f.0.iter().filter(|u| self.zone.get(u) != Some(&Some(z))).count() as u8));
            (n > 0).then_some((c, n))
        }).collect()
    }
}
/// The most that facts which share no place add up to.
fn pack(v: &[Fact], worth: &dyn Fn(&Fact) -> u8) -> u8 {
    let v: Vec<(&BTreeSet<Uid>, u8)> = v.iter().map(|f| (&f.0, worth(f))).filter(|x| x.1 > 0).take(12).collect();
    (0..1u32 << v.len()).map(|m| {
        let on: Vec<usize> = (0..v.len()).filter(|i| m >> i & 1 == 1).collect();
        if on.iter().enumerate().any(|(j, a)| on[j + 1..].iter().any(|b| !v[*a].0.is_disjoint(v[*b].0))) { 0 } else { on.iter().map(|i| v[*i].1).sum() }
    }).max().unwrap_or(0)
}
fn engine(g: &Game, o: Seat, z: ZoneKind) -> BTreeMap<CardIdx, u8> {
    let mut m = BTreeMap::new();
    for (u, c) in g.zone(o, z) { if g.card(u).known[o.other().index()].identity { *m.entry(c).or_default() += 1 } }
    m
}
fn deck(db: &Arc<CardDb>, r: &mut Rng, ids: &[CardIdx], lean: &[CardIdx], leaders: &[CardIdx], kinds: u32) -> Deck {
    let leader = leaders[r.below(leaders.len() as u32) as usize];
    let pick: Vec<CardIdx> = (0..kinds).map(|j| { let from = if !lean.is_empty() && j % 4 != 3 { lean } else { ids }; from[r.below(from.len() as u32) as usize] }).collect();
    let _ = db;
    Deck { name: "rv".into(), leader, cards: (0..50).map(|i| pick[i % pick.len()]).collect() }
}
fn legal(db: &Arc<CardDb>, r: &mut Rng, ids: &[CardIdx], lean: &[CardIdx], leaders: &[CardIdx]) -> Deck {
    loop {
        let leader = leaders[r.below(leaders.len() as u32) as usize];
        let mut pool: Vec<CardIdx> = ids.iter().copied().filter(|&i| optcg_cards::fits_leader(db.def(leader), db.def(i), optcg_cards::DeckFormat::Standard, db) && !optcg_cards::banned(db.def(i), optcg_cards::DeckFormat::Standard, db)).collect();
        if pool.len() < 13 { continue }
        r.shuffle(&mut pool); pool.sort_by_key(|i| !lean.contains(i));
        return Deck { name: "rv".into(), leader, cards: (0..50).map(|i| pool[i / 4]).collect() };
    }
}
#[test]
#[ignore]
fn rv2_know() {
    let games: u64 = std::env::var("RV_GAMES").map_or(1000, |v| v.parse().unwrap());
    let from: u64 = std::env::var("RV_FROM").map_or(0, |v| v.parse().unwrap());
    let db = set_db("1.46b");
    let list = std::fs::read_to_string(repo_path("engine/cards/tested-1.46b.txt")).unwrap();
    let tested = std::env::var("RV_TESTED").is_ok();
    let all: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx)
        .filter(|&i| if tested { list.lines().any(|l| l.trim() == db.def(i).id) } else { db.def(i).unsupported.is_empty() }).collect();
    let leaders: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind == CardKind::Leader).collect();
    let lean: Vec<CardIdx> = if std::env::var("RV_LEAN").is_err() { vec![] } else { all.iter().copied().filter(|&i| db.def(i).kind != CardKind::Leader && db.def(i).actions.iter().flat_map(|a| &a.steps).any(|s| { let e = &s.effect; e.start_top_deck > 0 || e.send_to_deck_bottom || e.mill_deck > 0 || e.top_deck_to_deck_bottom || e.top_deck_to_deck_top || e.heal > 0 })).collect() };
    println!("{} lean cards", lean.len());
    let cards: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind != CardKind::Leader).collect();
    println!("{} cards, {} leaders", cards.len(), leaders.len());
    let mut flips: BTreeMap<String, (u32, Vec<String>)> = BTreeMap::new();
    let (mut decisions, mut odd, mut wrong, mut capped) = (0u64, 0, BTreeMap::<(ZoneKind, bool), u64>::new(), 0);
    for seed in from..from + games {
        let mut r = Rng::new(seed ^ 0x5EED_2222);
        let k = 5 + r.below(8);
        let decks = if std::env::var("RV_LEGAL").is_ok() { [legal(&db, &mut r, &cards, &lean, &leaders), legal(&db, &mut r, &cards, &lean, &leaders)] } else { [deck(&db, &mut r, &cards, &lean, &leaders, k), deck(&db, &mut r, &cards, &lean, &leaders, k)] };
        let mut g = new_game_unchecked(db.clone(), decks, Seat::P0, seed);
        let mut bots = RandomBot::pair(seed ^ 77);
        let mut on = Seat::BOTH.map(|w| Onlooker::new(&g, w));
        let mut last: BTreeMap<(usize, ZoneKind, CardIdx), i32> = BTreeMap::new();
        let mut n = 0;
        while g.outcome().is_none() && n < 1500 {
            n += 1; decisions += 1;
            for o in &mut on { o.before(&g) }
            let a = g.decision().actor;
            let (v, opts) = (g.view(a), g.decision().options.clone());
            let act = opts[bots[a.index()].choose(&v, &opts)];
            let ev = g.apply(&act).unwrap();
            for (i, o) in on.iter_mut().enumerate() {
                o.after(&g, &ev);
                if let Ok(t) = std::env::var("RV_TRACE") {
                    let mut it = t.split(',');
                    let (w, id): (usize, &str) = (it.next().unwrap().parse().unwrap(), it.next().unwrap());
                    if w == i {
                        let c = db.idx(id).unwrap();
                        let mine: Vec<String> = ev.iter().filter(|e| match e { Event::Moved { uid, .. } | Event::Drew { uid, .. } | Event::Played { uid, .. } | Event::Revealed { uid } | Event::EffectStarted { uid, .. } => g.card(*uid).owner == o.o && g.card(*uid).card == c, _ => false }).map(|e| format!("{e:?}")).collect();
                        let eng: Vec<_> = g.zone(o.o, ZoneKind::Hand).into_iter().filter(|(_, x)| *x == c).map(|(u, _)| (u, g.card(u).known[i].identity)).collect();
                        let ours: Vec<_> = o.facts.iter().filter(|f| f.1 == c).map(|f| (f.0.iter().map(|u| (*u, o.zone[u])).collect::<Vec<_>>(), f.2)).collect();
                        if !mine.is_empty() { println!("move {n} {act:?} phase {:?} | {} | hand {eng:?} | facts {ours:?}", g.phase(), mine.join(" ; ")) }
                    }
                }
                if g.arranging(o.o).is_some() { continue }
                for z in HIDDEN {
                    let (e, s) = (engine(&g, o.o, z), o.sure(z));
                    let names: BTreeSet<CardIdx> = e.keys().chain(s.keys()).copied().collect();
                    let mut here = BTreeMap::new();
                    for c in names { let d = i32::from(*e.get(&c).unwrap_or(&0)) - i32::from(*s.get(&c).unwrap_or(&0)); if d != 0 { here.insert(c, d); *wrong.entry((z, d > 0)).or_default() += 1 } }
                    let was: Vec<_> = last.iter().filter(|((w, y, _), _)| *w == i && *y == z).map(|((_, _, c), d)| (*c, *d)).collect();
                    for (c, d) in &here {
                        if was.iter().find(|x| x.0 == *c).is_none_or(|x| d.abs() > x.1.abs() || (d * x.1) < 0) {
                            let kinds: Vec<String> = ev.iter().filter_map(|e| match e { Event::Moved { from, to, uid, .. } if g.card(*uid).owner == o.o => Some(format!("{from:?}>{to:?}")), Event::Drew { seat, .. } if *seat == o.o => Some("draw".into()), Event::Revealed { uid } if g.card(*uid).owner == o.o => Some("reveal".into()), Event::Played { from, uid } if g.card(*uid).owner == o.o => Some(format!("played from {from:?}")), _ => None }).collect::<BTreeSet<_>>().into_iter().collect();
                            let key = format!("{} {z:?} [{}]", if *d > 0 { "MUCH" } else { "little" }, kinds.join(", "));
                            let e = flips.entry(key).or_default(); e.0 += 1;
                            if e.1.len() < 3 { e.1.push(format!("seed {seed} move {n} watcher P{i} {} {d:+} after {act:?}", db.def(*c).id)) }
                        }
                    }
                    last.retain(|(w, y, _), _| !(*w == i && *y == z));
                    for (c, d) in here { last.insert((i, z, c), d); }
                }
            }
        }
        capped += u32::from(g.outcome().is_none());
        odd += on.iter().map(|o| o.odd).sum::<u32>();
    }
    println!("{games} games, {decisions} decisions, {capped} not ended, {odd} moves without an event");
    println!("decision x card wrong, (zone, engine knows too much): {wrong:?}");
    let mut f: Vec<_> = flips.into_iter().collect(); f.sort_by_key(|x| std::cmp::Reverse(x.1.0));
    for (k, (n, ex)) in f { println!("{n:5} {k}"); for e in ex { println!("        {e}") } }
}
