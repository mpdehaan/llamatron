// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of declared settings reports exactly the declarations of its sample that no object lists, and the optional
//! ones that name a default: the sample marks each such line with the comment `flagged`.

use std::path::Path;

use llamatron_checks::setting_keys::run;

use crate::marked_and_reported;

/// The sample, and another file of its crate, beside the tests.
const SAMPLE: &str = "tests/data/setting_keys_sample.rs";
const OTHER_FILE: &str = "tests/data/setting_keys_other.rs";

/// A declaration listed by a layout, directly, through a constant or an associated constant, or by another file that
/// imports it, passes; one listed by nothing, though another file lists its own of the same name, or optional with a
/// default, is reported; a list of declarations and test code are not read as declarations.
#[test]
fn an_unlisted_setting_or_an_optional_one_with_a_default_is_reported() {
    let other = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(OTHER_FILE)
        .display()
        .to_string();
    let (marked, reported) = marked_and_reported(run, SAMPLE, &[&other]);
    assert_eq!(reported, marked);
}
