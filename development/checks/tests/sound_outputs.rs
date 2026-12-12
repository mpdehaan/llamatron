// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of the computer's outputs reports exactly the lines of its sample that choose a sound output device or
//! name a library that opens an output: the sample marks each such line with the comment `flagged`.

use llamatron_checks::sound_outputs::run;

use crate::marked_and_reported;

/// The sample, beside the tests.
const SAMPLE: &str = "tests/data/sound_outputs_sample.rs";

/// A device chosen, in a test too, and a library named by a use line, a type or a call are reported; a device matched,
/// silence chosen and a crate's own module of the library's name pass.
#[test]
fn a_device_chosen_or_an_output_library_named_outside_its_files_is_reported() {
    let (marked, reported) = marked_and_reported(run, SAMPLE, &[]);
    assert_eq!(reported, marked);
}
