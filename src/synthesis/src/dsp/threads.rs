// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Items shared among threads, for the tests and the development tools that play or walk many: how many threads they
//! take, and a work done on each item by them.

use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};

use llamatron_math::Rational;

/// The variable that says how many jobs cargo builds with, which a work lane sets to its share of the computer's cores.
const BUILD_JOBS: &str = "CARGO_BUILD_JOBS";

/// How many threads a test or a tool shares its items among: as many as cargo builds with where its variable is set,
/// else one for each core of the computer.
pub fn thread_count() -> usize {
    let jobs = std::env::var(BUILD_JOBS).ok().and_then(|jobs| Rational::parse_whole(&jobs).ok());
    jobs.filter(|jobs| *jobs > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from))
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// Fewer threads than the computers that run the tests have cores, and more items than threads.
    const JOBS: usize = 1;
    const ITEMS: [usize; 4] = [1, 2, 3, 4];

    /// How many threads share the items where cargo's variable holds a text.
    fn threads_with(jobs: &str) -> usize {
        std::env::set_var(BUILD_JOBS, jobs);
        let threads = map_on_threads(&ITEMS, |_| std::thread::current().id());
        threads.into_iter().collect::<HashSet<_>>().len()
    }

    #[test]
    fn items_are_shared_among_as_many_threads_as_cargo_builds_with() {
        assert_eq!(threads_with(&JOBS.to_string()), JOBS);
        assert_eq!(thread_count(), JOBS);
        std::env::remove_var(BUILD_JOBS);
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        assert_eq!(thread_count(), cores, "the variable not set");
        std::env::set_var(BUILD_JOBS, 0.to_string());
        assert_eq!(thread_count(), cores, "a number of jobs that is none");
        assert_eq!(map_on_threads(&ITEMS, |item| *item), ITEMS, "in the items' order");
    }
}
