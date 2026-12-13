// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of declared settings reports exactly the declarations of its sample that no object lists, and the optional
//! ones that name a default: the sample marks each such line with the comment `flagged`.

use llamatron_checks::setting_keys::run;

use crate::marked_and_reported;

/// The sample, beside the tests.
const SAMPLE: &str = "tests/data/setting_keys_sample.rs";

/// A declaration listed by a layout, directly, through a constant or an associated constant, passes; one listed by
/// nothing, or optional with a default, is reported; a list of declarations and test code are not read as declarations.
#[test]
fn an_unlisted_setting_or_an_optional_one_with_a_default_is_reported() {
    let (marked, reported) = marked_and_reported(run, SAMPLE, &[]);
    assert_eq!(reported, marked);
}
