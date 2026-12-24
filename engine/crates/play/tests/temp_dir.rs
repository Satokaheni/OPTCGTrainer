//! Threads asking for a temp folder at once never get the same one (review: the clock steps in microseconds, so
//! pid and time alone named 378 of 2,400 folders twice).

mod common;

use std::collections::HashSet;
use std::sync::{Arc, Barrier};

#[test]
fn threads_asking_at_once_never_share_a_temp_folder() {
    let (threads, rounds) = (8, 100);
    let mut all = HashSet::new();
    for _ in 0..rounds {
        let barrier = Arc::new(Barrier::new(threads));
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                let b = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    b.wait();
                    common::temp_dir("same-tag")
                })
            })
            .collect();
        for h in handles {
            let dir = h.join().expect("thread");
            assert!(all.insert(dir.clone()), "{dir:?} was handed out twice");
        }
    }
    for d in all {
        let _ = std::fs::remove_dir_all(d);
    }
}
