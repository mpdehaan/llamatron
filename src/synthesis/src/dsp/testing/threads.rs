// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A walk's items shared among threads, for the tests that play much sound.

use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A walk's work done on each of its items by a thread a core, each taking the next item left until none is, since
/// some items play far more sound than others: what each came to, in the items' order.
pub fn map_on_threads<Item: Sync, Outcome: Send>(
    items: &[Item],
    work: impl Fn(&Item) -> Outcome + Sync,
) -> Vec<Outcome> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(items.len());
    let next = AtomicUsize::new(0);
    let next_outcome = || {
        let place = next.fetch_add(1, Ordering::Relaxed);
        items.get(place).map(|item| (place, work(item)))
    };
    let mut outcomes: Vec<(usize, Outcome)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| scope.spawn(|| std::iter::from_fn(next_outcome).collect::<Vec<_>>()))
            .collect();
        let ended = workers.into_iter().map(|worker| worker.join());
        ended.flat_map(|made| made.unwrap_or_else(|panic| resume_unwind(panic))).collect()
    });
    outcomes.sort_by_key(|(place, _)| *place);
    outcomes.into_iter().map(|(_, outcome)| outcome).collect()
}
