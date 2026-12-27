use crate::ids::{Seat, Uid, ZoneKind};
use crate::keywords::has_trigger;
use crate::phase::Step;
use crate::rng::Rng;
use crate::state::{CardState, Game};

const RESEED: u64 = 0x9E37_79B9_7F4A_7C15;
/// Setup shuffles the deck in uid order with `Rng::new(game seed)`, and the deal shuffles its pool
/// in uid order too, so an unsalted deal seeded with the game's seed would re-deal the real cards.
const DEAL: u64 = 0xD1B5_4A32_D192_ED03;

impl Game {
    /// Everything, hidden cards included. Look-ahead for a seat must use [`Game::seat_copy`].
    pub fn full_copy(&self) -> Game {
        self.clone()
    }

    /// A copy as `seat` sees it. The cards in a hand, deck or face-down life that `seat` doesn't
    /// know trade places at random, uid and card together, so a uid still names its real card and
    /// tells `seat` nothing about where that card really is. Known cards keep their uid and place,
    /// every place keeps its knowledge, and the copy gets a fresh random source so it can't replay
    /// the real game's future shuffles.
    pub fn seat_copy(&self, seat: Seat, seed: u64) -> Game {
        let mut deal = Rng::new(seed ^ DEAL);
        let mut to: Vec<Uid> = self.cards.iter().map(|c| c.uid).collect();
        // At a Trigger prompt the phase says the hit Life card has a [Trigger], so a seat that
        // can't see it gets one there. So does a card in the hand whose [Trigger] question waits or is
        // asked after effect damage: the question tells that much and no more.
        let mut trigger_places: Vec<Uid> = match self.step {
            Step::LifeTrigger { card, .. } => vec![card],
            _ => Vec::new(),
        };
        trigger_places.extend(self.chance_cards());
        trigger_places.retain(|&card| !self.card(card).known[seat.index()].identity);
        // A card whose effect is resolving or waiting stays where it is: the effect names its card
        // by place, so a card that moved to a secret area (OP08-094 puts itself at the bottom of its
        // deck with the others it takes from the trash) must not be traded for another card. A
        // question's card is dealt as above instead.
        let mut fixed = self.effect_sources();
        fixed.retain(|u| !trigger_places.contains(u));
        for owner in Seat::BOTH {
            let unknown = |c: &CardState| {
                c.owner == owner && !c.known[seat.index()].identity && !fixed.contains(&c.uid)
            };
            let mut places: Vec<Uid> = [ZoneKind::Hand, ZoneKind::Deck, ZoneKind::Life]
                .iter()
                .flat_map(|&z| self.zone_uids(owner, z))
                .copied()
                .filter(|&uid| unknown(self.card(uid)))
                .collect();
            // In uid order, never in place order, so the deal can't depend on where the real cards sit.
            let mut pool: Vec<Uid> = self
                .cards
                .iter()
                .filter(|c| unknown(c))
                .map(|c| c.uid)
                .collect();
            assert_eq!(
                pool.len(),
                places.len(),
                "{owner:?} has a card unknown to {seat:?} in an open area"
            );
            for &card in trigger_places.iter().filter(|&&c| self.card(c).owner == owner) {
                let triggers: Vec<usize> = (0..pool.len())
                    .filter(|&i| has_trigger(self, pool[i]))
                    .collect();
                assert!(
                    !triggers.is_empty(),
                    "the card asked about itself has a [Trigger]"
                );
                let pick = triggers[deal.below(triggers.len() as u32) as usize];
                to[self.slot(card)] = pool.remove(pick);
                places.retain(|&p| p != card);
            }
            deal.shuffle(&mut pool);
            for (&uid, dealt) in places.iter().zip(pool) {
                to[self.slot(uid)] = dealt;
            }
            // CR 3-1-8: cards `seat` knows by identity but not by place, such as the opponent's
            // Characters put at the bottom of their deck together, trade places among themselves.
            for z in [ZoneKind::Hand, ZoneKind::Deck, ZoneKind::Life] {
                let places: Vec<Uid> = self
                    .zone_uids(owner, z)
                    .iter()
                    .copied()
                    .filter(|&uid| {
                        let k = self.card(uid).known[seat.index()];
                        k.identity && !k.position && !fixed.contains(&uid)
                    })
                    .collect();
                let mut pool = places.clone();
                pool.sort_unstable();
                deal.shuffle(&mut pool);
                for (&uid, dealt) in places.iter().zip(pool) {
                    to[self.slot(uid)] = dealt;
                }
            }
        }
        let mut copy = self.clone();
        copy.relabel(&to);
        copy.renumber_chances();
        copy.rng = Rng::new(seed ^ RESEED);
        copy.forget_picks(seat);
        copy
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use optcg_cards::load_deck;
    use optcg_cards::repo_path;
    use optcg_cards::testing::real_db;

    use crate::ids::{Seat, Uid, ZoneKind};
    use crate::knowledge::{Knowledge, counts};
    use crate::rng::Rng;
    use crate::setup::new_game_unchecked;
    use crate::state::{Game, Place};

    /// A setup position pushed into states setup alone never reaches: face-down life, cards in
    /// open areas, a hand card revealed to the opponent (CR 11-2-1) and a top deck card its owner
    /// looked at (CR 11-3-1).
    fn scrambled(seed: u64) -> (Game, [Uid; 2], [Uid; 2]) {
        let db = real_db();
        let load = |f: &str| load_deck(&repo_path(f), &db).expect("deck loads");
        let decks = [load("decks/rocks.txt"), load("decks/buggy_user.txt")];
        let mut g = new_game_unchecked(db.clone(), decks, Seat::P0, seed);
        let mut r = Rng::new(seed + 500);
        let (mut revealed, mut looked_at) = ([0; 2], [0; 2]);
        for owner in Seat::BOTH {
            for _ in 0..r.below(4) {
                g.draw(owner);
            }
            for _ in 0..5 {
                let top = g.zone_uids(owner, ZoneKind::Deck)[0];
                g.move_card(top, ZoneKind::Life, Place::First);
            }
            for to in [ZoneKind::Trash, ZoneKind::Characters, ZoneKind::Trash] {
                let hand = g.zone_uids(owner, ZoneKind::Hand);
                let uid = hand[r.below(hand.len() as u32) as usize];
                g.move_card(uid, to, Place::Last);
            }
            revealed[owner.index()] = g.zone_uids(owner, ZoneKind::Hand)[0];
            let slot = g.slot(revealed[owner.index()]);
            g.cards[slot].known[owner.other().index()] = Knowledge::FULL;
            looked_at[owner.index()] = g.zone_uids(owner, ZoneKind::Deck)[0];
            let slot = g.slot(looked_at[owner.index()]);
            g.cards[slot].known[owner.index()] = Knowledge::FULL;
        }
        g.assert_invariants();
        (g, revealed, looked_at)
    }

    /// The cards whose names the resolving effect rules out (`prev_names`).
    fn ruled_out(g: &Game) -> Vec<optcg_cards::CardIdx> {
        let a = g.effects.active.as_ref().expect("an effect");
        a.prev_names.iter().map(|&uid| g.card(uid).card).collect()
    }

    /// An effect rules out the name of a card in its player's hand, which the other seat can't
    /// see. That seat's copies rule out the card each copy dealt to that place, not the real one.
    #[test]
    fn seat_copy_rules_out_its_own_cards_names() {
        let (mut g, _, _) = scrambled(3);
        let hand = g.zone_uids(Seat::P0, ZoneKind::Hand).to_vec();
        let at = hand
            .iter()
            .position(|&u| !g.card(u).known[1].identity)
            .expect("a hand card hidden from seat 1");
        let leader = g.zone_uids(Seat::P0, ZoneKind::Leader)[0];
        g.effects.active = Some(crate::effects::ActiveEffect {
            prev_names: vec![hand[at]],
            ..g.fresh_effect(leader, 0)
        });
        let mut ruled = BTreeSet::new();
        for seed in 0..40 {
            let c = g.seat_copy(Seat::P1, seed);
            let dealt = c.zone_uids(Seat::P0, ZoneKind::Hand)[at];
            assert_eq!(ruled_out(&c), [c.card(dealt).card], "seed {seed}");
            ruled.insert(ruled_out(&c));
        }
        assert!(
            ruled.len() > 1,
            "every copy rules out the same card: {ruled:?}"
        );
    }

    fn uids_in_debug(text: &str) -> BTreeSet<Uid> {
        text.match_indices("uid: ")
            .map(|(i, m)| {
                let rest = &text[i + m.len()..];
                let end = rest
                    .find(|c: char| c != '-' && !c.is_ascii_digit())
                    .unwrap_or(rest.len());
                rest[..end].parse().expect("a uid follows `uid: `")
            })
            .collect()
    }

    #[test]
    fn seat_copy_checks_hold_on_scrambled_positions() {
        for seed in 0..100 {
            let (g, revealed, looked_at) = scrambled(seed);
            for s in Seat::BOTH {
                let opp = s.other();
                let c = g.seat_copy(s, seed + 1);
                c.assert_invariants();
                assert_eq!(c.view(s), g.view(s), "seed {seed} {s:?}");
                for (owner, z) in Seat::BOTH
                    .into_iter()
                    .flat_map(|o| ZoneKind::ALL.map(|z| (o, z)))
                {
                    let (real, copied) = (g.zone_uids(owner, z), c.zone_uids(owner, z));
                    assert_eq!(real.len(), copied.len());
                    for (&uid, &cuid) in real.iter().zip(copied) {
                        if g.card(uid).known[s.index()].identity {
                            assert_eq!(
                                cuid, uid,
                                "seed {seed} {s:?}: a known card keeps its uid and place"
                            );
                        }
                    }
                }
                for owner in Seat::BOTH {
                    let all = |g: &Game| {
                        counts(
                            ZoneKind::ALL
                                .iter()
                                .flat_map(|&z| g.zone(owner, z))
                                .map(|(_, card)| card),
                        )
                    };
                    assert_eq!(all(&c), all(&g), "seed {seed} {s:?} owner {owner:?}");
                }
                for card in &g.cards {
                    if card.known[s.index()].identity {
                        assert_eq!(
                            c.card(card.uid),
                            card,
                            "seed {seed} {s:?} known uid {}",
                            card.uid
                        );
                    }
                }

                let v = g.view(s);
                assert_eq!(
                    v.opp_known_hand,
                    counts([g.card(revealed[opp.index()]).card])
                );
                assert_eq!(v.me.life_count, 5);
                assert!(v.me.life_face_up.is_empty());
                assert_eq!(
                    v.my_pool.values().map(|&n| usize::from(n)).sum::<usize>(),
                    {
                        g.zone_uids(s, ZoneKind::Deck).len() + g.zone_uids(s, ZoneKind::Life).len()
                            - 1
                    }
                );

                let shown = uids_in_debug(&format!("{v:?}"));
                for card in g
                    .cards
                    .iter()
                    .filter(|card| !card.known[s.index()].identity)
                {
                    assert!(
                        !shown.contains(&card.uid),
                        "seed {seed} {s:?}: view leaks uid {}",
                        card.uid
                    );
                }
                assert!(shown.contains(&g.zone_uids(opp, ZoneKind::Characters)[0]));

                let other_world = g.seat_copy(s, 77);
                assert_ne!(other_world.cards, g.cards);
                let (a, b) = (other_world.seat_copy(s, 5), g.seat_copy(s, 5));
                assert_eq!(
                    (a.cards, a.zones, a.rng),
                    (b.cards, b.zones, b.rng),
                    "seed {seed} {s:?}"
                );

                assert_eq!(c.card(looked_at[s.index()]), g.card(looked_at[s.index()]));
                assert_eq!(c.card(revealed[opp.index()]), g.card(revealed[opp.index()]));
            }
        }
    }

    /// CR 3-1-8: cards a seat knows by identity but not by place are dealt among their own places.
    #[test]
    fn seat_copy_redeals_cards_known_but_not_placed_among_their_places() {
        let (mut g, _, _) = scrambled(4);
        let bottom: Vec<Uid> = g
            .zone_uids(Seat::P1, ZoneKind::Deck)
            .iter()
            .rev()
            .take(3)
            .copied()
            .collect();
        let unplaced = Knowledge {
            identity: true,
            position: false,
        };
        for &u in &bottom {
            let slot = g.slot(u);
            g.cards[slot].known[Seat::P0.index()] = unplaced;
        }
        let mut orders = BTreeSet::new();
        for seed in 0..60 {
            let c = g.seat_copy(Seat::P0, seed);
            c.assert_invariants();
            let got: Vec<Uid> = c
                .zone_uids(Seat::P1, ZoneKind::Deck)
                .iter()
                .rev()
                .take(3)
                .copied()
                .collect();
            let mut sorted = got.clone();
            sorted.sort_unstable();
            let mut want = bottom.clone();
            want.sort_unstable();
            assert_eq!(
                sorted, want,
                "seed {seed}: the three stay in their own places"
            );
            for &u in &got {
                assert_eq!(c.card(u).known[Seat::P0.index()], unplaced);
            }
            orders.insert(got);
        }
        assert_eq!(orders.len(), 6, "every order of the three turns up");
    }

    #[test]
    fn seat_copy_redeals_face_down_life_for_both_owners() {
        let (g, _, _) = scrambled(3);
        for s in Seat::BOTH {
            for owner in Seat::BOTH {
                for p in 0..g.zone_uids(owner, ZoneKind::Life).len() {
                    let seen: BTreeSet<_> = (0..50)
                        .map(|k| g.seat_copy(s, k).zone(owner, ZoneKind::Life)[p].1)
                        .collect();
                    assert!(
                        seen.len() > 1,
                        "{s:?} copy: {owner:?} life place {p} always got {seen:?}"
                    );
                }
            }
        }
    }

    /// A copy's later shuffles come only from its seed, never from the real game's random state.
    #[test]
    fn seat_copy_randomness_comes_only_from_its_own_seed() {
        let (g, _, _) = scrambled(3);
        let mut other = g.clone();
        other.rng = Rng::new(0xFEED);
        assert_ne!(g.rng(), other.rng(), "the games' own random states differ");
        let later = |game: &Game, seed: u64| {
            let mut r = game.seat_copy(Seat::P0, seed).rng().clone();
            let mut deck: Vec<u32> = (0..40).collect();
            r.shuffle(&mut deck);
            (deck, r.next_u64())
        };
        assert_eq!(later(&g, 5), later(&other, 5));
        assert_ne!(later(&g, 5), later(&g, 6), "another seed shuffles another way");
    }
}
