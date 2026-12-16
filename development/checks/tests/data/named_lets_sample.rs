// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample of Rust for the test of the check's reading of `let`: each line the check must report ends with the comment
//! `flagged`. The test copies it outside the tests' folders, since a `let` names a value only in a test.

fn sample(amount: f64) -> f64 {
    let shown_rows = 7; // flagged
    let (resonance, drive) = (0.3, 0.5); // flagged
    let named = SHOWN_ROWS;
    amount * resonance * drive + named + shown_rows
}

#[test]
fn a_test_names_its_values() {
    let shown_rows = 7;
    assert_eq!(shown_rows, SHOWN_ROWS);
}

#[cfg(test)]
mod tests {
    fn helper() -> i64 {
        let seed = 7;
        seed
    }
}
