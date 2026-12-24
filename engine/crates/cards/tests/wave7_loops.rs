//! A passive that changes a power or a cost must not read, in its own condition, the thing it changes: `Game::power` and
//! `Game::cost` would ask the condition, which asks them again, without end (the sim loops on these shapes too). The
//! engine breaks the circles that real cards could make (`power` asks for the setting before the condition, `cost` asks
//! the place first), but two shapes still loop whatever it does: a power passive whose condition reads its own power
//! (`PowerXOrMore`), a field buff whose target has a power filter (`field_power` tests the target with `power()`, which asks
//! the same buff again), and a cost passive on the field whose condition reads a cost or a power. No card of 1.46b has one;
//! this test fails, naming the card, when a set brings one.

use optcg_cards::CardIdx;
use optcg_cards::testing::set_db;

fn loops(a: &optcg_cards::v3::Action) -> Option<&'static str> {
    let p = &a.proc;
    if !p.passive {
        return None;
    }
    let e = &a.steps.first()?.effect;
    let reads_power = p.power_x_or_more != 0;
    let reads_cost = p.cost_x_or_more_exists > 0 || p.cost_zero_exists || p.cost_zero_or_x_or_more_exists > 0 || p.by_text_opp_cost_zero_exists || p.ally_cost_or_more > 0;
    let power_change = e.passive_power_change != 0 || e.passive_1k_per_x_trash != 0 || e.field_power_buff != 0;
    let target_reads_power = a.steps.first().is_some_and(|s| {
        s.targets.iter().any(|t| t.power_x_or_less != 0 || t.power_x_or_more != 0 || t.power_zero || t.by_text_power_is_zero)
    });
    let cost_change = e.passive_cost_change != 0 || e.ally_field_cost_change != 0;
    if e.field_power_buff != 0 && target_reads_power {
        Some("a field buff whose target has a power filter")
    } else if power_change && reads_power {
        Some("a power passive whose condition reads its own power")
    } else if cost_change && (reads_cost || reads_power) {
        Some("a cost passive on the field whose condition reads a cost or a power")
    } else {
        None
    }
}

#[test]
fn no_passive_of_the_set_reads_what_it_changes() {
    for set in ["1.46b", "1.45b"] {
        let db = set_db(set);
        let mut bad = Vec::new();
        for i in 0..db.len() {
            let def = db.def(CardIdx(u16::try_from(i).expect("few cards")));
            if !def.unsupported.is_empty() {
                continue;
            }
            for (n, a) in def.actions.iter().enumerate() {
                if let Some(why) = loops(a) {
                    bad.push(format!("{} ability {n}: {why}", def.id));
                }
            }
        }
        assert!(bad.is_empty(), "{set}: these cards would loop in `Game::power` or `Game::cost`: {bad:#?}");
    }
}

/// The test sees a made-up shape (so that it isn't a test of nothing).
#[test]
fn the_check_sees_the_two_looping_shapes() {
    let mut a = optcg_cards::v3::Action::default();
    a.proc.passive = true;
    a.steps.push(optcg_cards::v3::Step::default());
    assert_eq!(loops(&a), None);
    a.steps[0].effect.passive_power_change = 1000;
    a.proc.power_x_or_more = 5000;
    assert!(loops(&a).is_some());
    a.proc.power_x_or_more = 0;
    a.steps[0].effect.passive_power_change = 0;
    a.steps[0].effect.passive_cost_change = -1;
    a.proc.cost_zero_exists = true;
    assert!(loops(&a).is_some());
    a.steps[0].effect.passive_cost_change = 0;
    a.proc.cost_zero_exists = false;
    a.steps[0].effect.field_power_buff = 1000;
    assert_eq!(loops(&a), None);
    a.steps[0].targets.push(optcg_cards::v3::Target { power_x_or_less: 5000, ..Default::default() });
    assert!(loops(&a).is_some_and(|w| w.contains("field buff")));
}
