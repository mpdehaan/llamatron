// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample of Rust for the tests of the check of named values: each line the check must report ends with the comment
//! `flagged`, and every other line must pass. It breaks the rule on purpose, so the check passes over it in the program's own reading.

/// A constant names its value, and every line of a constant's table does too.
const PREVIEW_CHANNEL: i64 = 15;
const NAMED: [(&str, usize); 2] = [
    (words::BLACK, 0),
    (words::RED, 7),
];
/// A constant names its numbers, but never retypes a name, which the names crate defines once, nor does a static or an
/// associated constant.
const RETYPED: &str = "osc2_pitch"; // flagged
const RETYPED_ROWS: [&str; 2] = [
    "tie", // flagged
    file_format::Row::GLIDE,
];
static RETYPED_STATIC: &[&str] = &["glide"]; // flagged
const SHOWN: &str = "Osc 2 / Pitch";
/// A text a person reads is named by its constant, even one word in lower case.
pub const MSG_CAPTION_WORD: &str = "timing";
static MSG_CAPTION_WORDS: &[&str] = &["hocket"];
impl Sample {
    const RETYPED_ASSOCIATED: &'static str = "cutoff"; // flagged
    const NAMED_ASSOCIATED: f64 = 0.25;
    const RENAMED_ASSOCIATED: &'static str = SoundEngineWords::MIDI;
}
const MIDI_KIND: &str = file_format::SoundEngineWords::MIDI;
/// The tag of a record follows its seconds directly.
const TAG_AT: usize = SECONDS_BYTES;

fn sample(amount: f64, values: &[f64]) {
    let second = asheville("osc2_pitch", amount); // flagged
    run(cutoff, 48000); // flagged
    let first = values[0] + 1.0;
    let shown_rows = 7;
    let (resonance, drive) = (0.3, 0.5);
    let abc: &[u8] = b"abc";
    let decay = 0.06 * 50f64.powf(amount); // flagged
    let level = PREVIEW_CHANNEL as f64 * amount;
    assert!(moved, "the A gauge moves Slow"); // 48 kHz
    let knobs = vec![0.0; 128]; // flagged
    let found = matches!(value, Some(3)); // flagged
    let octal = matches!(digit, '0'..='7'); // flagged
    let words = name.split('_');
    let cells = name.split('│'); // flagged
    let joiner = '_';
    let half = shown_rows / 2;
    let twice = amount * 2.0;
    let middle = amount * 0.5;
    let mirrored = -2.0 * amount;
    let third = shown_rows / 3; // flagged
    let raised = amount + 2.0; // flagged
    let sum = [0; 3]; // flagged
    let blank = [0; CHANNELS];
}
