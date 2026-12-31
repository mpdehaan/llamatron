// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a finder of the tests' reader fails a test: with the words it looked for and the words the window shows.

#[track_caller]
#[expect(clippy::panic, reason = "a finder fails the test whose thing is not shown")]
pub(super) fn expect_shown<T>(
    found: Option<T>,
    kind: &str,
    words: &str,
    shown: impl FnOnce() -> Vec<String>,
) -> T {
    let Some(found) = found else {
        panic!("no {kind} \"{words}\" on the page; it shows: {}", shown().join(", "));
    };
    found
}
