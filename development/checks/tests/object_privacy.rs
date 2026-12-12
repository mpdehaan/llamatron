// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The object privacy check reports exactly the lines of its samples that reach a setting other than through its
//! declaration: a getter or setter of its own on an object with settings that only reads or stores one setting,
//! anywhere; and, outside the settings library, a setting reached by its word. Each sample marks each such line with
//! the comment `flagged`.

use llamatron_checks::object_privacy::run;

use crate::marked_and_reported;

/// The samples, beside the tests: one outside the settings library and one inside it.
const OUTSIDE_SAMPLE: &str = "tests/data/object_privacy_sample.rs";
const LIBRARY_SAMPLE: &str = "tests/data/object_privacy/src/core/src/editing/library_sample.rs";

/// Outside the settings library, the check reports each getter or setter of its own and each setting reached by its
/// word, and passes a method that does more, a typed read and test code.
#[test]
fn a_setting_reached_by_its_word_or_a_named_accessor_is_reported() {
    let (marked, reported) = marked_and_reported(run, OUTSIDE_SAMPLE, &[]);
    assert_eq!(reported, marked);
}

/// Inside the settings library, the check passes a setting reached by its word and reports a getter of its own.
#[test]
fn the_settings_library_reaches_settings_by_their_words() {
    let (marked, reported) = marked_and_reported(run, LIBRARY_SAMPLE, &[]);
    assert_eq!(reported, marked);
}
