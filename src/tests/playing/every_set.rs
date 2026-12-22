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
use llamatron_synthesis::dsp::testing::threads::map_on_threads;
use llamatron_tests::sets::every_set;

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
/// sets are shared among threads, since each plays on its own and they are many.
#[test]
fn every_set_opens_and_plays() {
    let sets = every_set();
    assert!(!sets.is_empty(), "the sets are found");
    let problems = map_on_threads(&sets, |path| problem_of(path));
    let failing: Vec<String> = problems.into_iter().flatten().collect();
    assert!(failing.is_empty(), "{failing:#?}");
}
