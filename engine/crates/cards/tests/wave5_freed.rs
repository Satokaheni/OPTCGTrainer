//! The cards that wave 5 frees: every card that has all its pieces and uses one of the ten pieces
//! (`effect.TakeTopLife`, `TakeBottomLife`, `FlipTopLifeUp`, `ForcedFaceUp`, `SendToTopLife`;
//! `proc.LifeXOrLess`, `FacedownLife`; `details.LifeXOrMore`, `OppLifeXOrLess`;
//! `target.CostDonOrLess`). With `WAVE5_FREED=<file>` the ids are written there, one per line. The 91
//! are the ones the pieces were built for, 79 of them legal in Standard, nine of them Leaders.

use optcg_cards::testing::set_db;
use optcg_cards::v3::Action;
use optcg_cards::{CardIdx, DeckFormat, banned};

fn uses_a_wave5_piece(a: &Action) -> bool {
    let p = &a.proc;
    p.life_x_or_less > 0
        || p.facedown_life > 0
        || a.steps.iter().any(|s| {
            let (e, d) = (&s.effect, &s.details);
            e.take_top_life
                || e.take_bottom_life
                || e.flip_top_life_up > 0
                || e.forced_face_up
                || e.send_to_top_life
                || d.life_x_or_more > 0
                || d.opp_life_x_or_less > 0
                || s.targets.iter().any(|t| t.cost_don_or_less)
        })
}

#[test]
fn the_ten_pieces_free_91_cards() {
    let db = set_db("1.46b");
    let (mut freed, mut standard) = (Vec::new(), Vec::new());
    for i in 0..db.len() {
        let def = db.def(CardIdx(u16::try_from(i).expect("few cards")));
        if def.unsupported.is_empty() && !def.legacy && def.actions.iter().any(uses_a_wave5_piece) {
            freed.push(def.id.clone());
            if !banned(def, DeckFormat::Standard, &db) {
                standard.push(def.id.clone());
            }
        }
    }
    freed.sort();
    freed.dedup();
    standard.sort();
    standard.dedup();
    if let Ok(path) = std::env::var("WAVE5_FREED") {
        std::fs::write(path, freed.join("\n")).expect("the list is written");
    }
    assert_eq!(freed.len(), 125, "the cards of the 1.46b set that have all their pieces and use one of the ten (91 when the wave was built, wave 6 freed 17 that need one of its pieces too, wave 7 10 more, and wave 8a 7 more)");
    assert_eq!(standard.len(), 110, "of them, the Standard ones (79 when the wave was built, 105 before wave 8a)");
    for leader in
        ["EB01-040", "EB04-001", "OP07-097", "OP08-058", "OP08-098", "OP10-099", "OP11-022", "ST09-001", "ST13-001"]
    {
        assert!(freed.iter().any(|f| f == leader), "{leader} has every piece");
    }
}
