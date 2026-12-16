// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every set the tests start from, the comparisons' sets and every demo in `examples/` opens and plays (the sets made to
//! be refused kept apart in `refused/`): each is read, a value that cannot be used taking the nearest allowed one or
//! its default, and played into clips without a problem. What lasts of a change to the layout or a
//! new setting is held here, by every set, rather than by a test of the change.

use std::path::Path;

use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_playback::testing::rendered_song;
use llamatron_tests::sets::every_set;

/// What the test reports of a thread whose set panicked as it played.
const PANICKED: &str = "a set panicked as it opened or played";

/// Why a set does not open or play its songs into clips, or None where it does.
fn problem_of(path: &Path) -> Option<String> {
    match Document::open_with_note(path) {
        Ok(opened) => rendered_song(&opened.document, Some(TEST_SEED))
            .err()
            .map(|problem| format!("{} does not play: {problem}", path.display())),
        Err(problem) => Some(format!("{} does not open: {problem}", path.display())),
    }
}

/// Every set, every demo among them, opens and plays its songs into clips: a demo that cannot is a critical bug. The
/// sets are shared among threads, one a core, since each plays on its own and they are many.
#[test]
fn every_set_opens_and_plays() {
    let sets = every_set();
    assert!(!sets.is_empty(), "the sets are found");
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let share = sets.len().div_ceil(threads);
    let mut failing: Vec<String> = std::thread::scope(|scope| {
        let workers: Vec<_> = sets
            .chunks(share)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk.iter().filter_map(|path| problem_of(path)).collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_else(|_| vec![PANICKED.to_string()]))
            .collect()
    });
    failing.sort();
    assert!(failing.is_empty(), "{failing:#?}");
}
