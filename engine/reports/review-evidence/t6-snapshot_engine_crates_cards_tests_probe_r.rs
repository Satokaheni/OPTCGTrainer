use optcg_cards::testing::real_db;
use optcg_cards::CardIdx;
#[test]
fn list_supported() {
    let db = real_db();
    let mut n=0; let mut vanilla_with_text=0;
    for i in 0..db.len() {
        let d = db.def(CardIdx(i as u16));
        if !d.unsupported.is_empty() { continue; }
        if d.actions.is_empty() {
            if d.text.as_ref().map_or(false,|t| !format!("{:?}",t).is_empty()) { vanilla_with_text+=1; }
            continue;
        }
        n+=1;
        println!("SUPPORTED {} {} legacy={} text={:?}", d.id, d.name, d.legacy_only, d.text);
        for a in &d.actions { println!("   ACTION {:?}", a); }
    }
    println!("count with actions {n}; no actions supported {vanilla_with_text}");
}

#[test]
fn buggy_leader_is_refused() {
    let db = real_db();
    let d = db.def(db.idx("OP09-042").unwrap());
    println!("OP09-042 unsupported: {:?}", d.unsupported);
    let deck = optcg_cards::load_deck(&optcg_cards::testing::repo_path("decks/buggy_user.txt"), &db).unwrap();
    match optcg_cards::check_deck(&deck, &db) { Ok(()) => println!("buggy deck OK?!"), Err(e) => println!("buggy deck refused: {} cards", e.cards.len()) }
    let deck = optcg_cards::load_deck(&optcg_cards::testing::repo_path("decks/rocks.txt"), &db).unwrap();
    match optcg_cards::check_deck(&deck, &db) { Ok(()) => println!("rocks deck OK?!"), Err(e) => println!("rocks deck refused: {} cards", e.cards.len()) }
    // does the DonTap in the data have a non-default value?
}
