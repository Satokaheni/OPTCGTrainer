use optcg_core::rng::Rng;

#[test]
fn same_seed_same_stream() {
    let (mut a, mut b) = (Rng::new(7), Rng::new(7));
    let xs: Vec<u64> = (0..100).map(|_| a.next_u64()).collect();
    let ys: Vec<u64> = (0..100).map(|_| b.next_u64()).collect();
    assert_eq!(xs, ys);

    let mut c = Rng::new(8);
    let zs: Vec<u64> = (0..100).map(|_| c.next_u64()).collect();
    assert_ne!(xs, zs, "a different seed gives a different stream");
}

/// Saved games replay only if the generator never changes. These values come from an independent
/// Python implementation of SplitMix64 seeding and xoshiro256** that reproduces both algorithms'
/// published test vectors.
#[test]
fn stream_is_pinned() {
    let mut r = Rng::new(42);
    let xs: Vec<u64> = (0..3).map(|_| r.next_u64()).collect();
    assert_eq!(
        xs,
        [
            0x1578_0b2e_0c2e_c716,
            0x6104_d986_6d11_3a7e,
            0xae17_5332_39e4_99a1
        ]
    );
}

#[test]
fn below_in_range() {
    let mut r = Rng::new(1);
    for n in [1, 2, 3, 7, 10, 51, 1 << 31, u32::MAX] {
        for _ in 0..2000 {
            assert!(r.below(n) < n, "below({n})");
        }
    }
    let mut seen = [false; 7];
    for _ in 0..2000 {
        seen[r.below(7) as usize] = true;
    }
    assert!(
        seen.iter().all(|&s| s),
        "below(7) reaches every value: {seen:?}"
    );
}

#[test]
fn shuffle_is_permutation() {
    let mut r = Rng::new(3);
    let mut xs: Vec<u32> = (0..100).collect();
    r.shuffle(&mut xs);
    assert_ne!(
        xs,
        (0..100).collect::<Vec<_>>(),
        "a shuffle of 100 moves something"
    );
    xs.sort_unstable();
    assert_eq!(xs, (0..100).collect::<Vec<_>>());

    let mut empty: Vec<u32> = Vec::new();
    r.shuffle(&mut empty);
    let mut one = vec![9];
    r.shuffle(&mut one);
    assert_eq!(one, [9]);
}

/// Fisher-Yates done right gives each of the 6 orders of 3 cards equally often; the usual
/// off-by-one (Sattolo's algorithm) gives only 2 of them.
#[test]
fn shuffle_hits_every_order_evenly() {
    let mut r = Rng::new(11);
    let mut counts = std::collections::BTreeMap::new();
    let trials = 60_000;
    for _ in 0..trials {
        let mut xs = [0u8, 1, 2];
        r.shuffle(&mut xs);
        *counts.entry(xs).or_insert(0u32) += 1;
    }
    assert_eq!(counts.len(), 6, "{counts:?}");
    for (order, &n) in &counts {
        // Expected 10,000 each; the standard deviation is about 91.
        assert!(
            n.abs_diff(trials / 6) < 600,
            "order {order:?} came up {n} times"
        );
    }
}
