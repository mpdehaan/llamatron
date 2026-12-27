// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Items shared among threads, for the tests and the development tools that play or walk many: how many threads they
//! take on this computer, and a work done on each item by them.

use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};

use llamatron_math::Rational;

/// The variable that says how many jobs cargo builds with.
pub const BUILD_JOBS: &str = "CARGO_BUILD_JOBS";

/// The cores that a computer of more than the least number leaves to its other programs, and that least number.
const CORES_LEFT_FREE: usize = 3;
const LEAST_CORES: usize = 8;

/// How many cores of this computer the check, the tests and the tools use: every one up to 8, and of more than 8 all
/// but 3, never fewer than 8.
pub fn cores_to_use() -> usize {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    cores.saturating_sub(CORES_LEFT_FREE).max(cores.min(LEAST_CORES))
}

/// How many threads a test or a tool shares its items among: as many as cargo builds with where its variable is set,
/// else one for each core that is used.
pub fn thread_count() -> usize {
    let jobs = std::env::var(BUILD_JOBS).ok().and_then(|jobs| Rational::parse_whole(&jobs).ok());
    jobs.filter(|jobs| *jobs > 0).unwrap_or_else(cores_to_use)
}

/// A walk's work done on each of its items by the threads, each taking the next item left until none is, since some
/// items take far longer than others: what each came to, in the items' order.
pub fn map_on_threads<Item: Sync, Outcome: Send>(
    items: &[Item],
    work: impl Fn(&Item) -> Outcome + Sync,
) -> Vec<Outcome> {
    let threads = thread_count().min(items.len());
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
