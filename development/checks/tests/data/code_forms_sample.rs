// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check of the forms the code never writes: each line the check must report carries the mark
//! `flagged`; the numbers written as text that the check reads as text, a person's typed text, a list's words, an
//! ordinal, a license's name, a class's hexadecimal identifier, a radix prefix and a chord's suffix, have none.

macro_rules! doubled { // flagged
    ($value:expr) => {
        $value * 2
    };
}

struct Tempo {
    beats: u32,
}

impl Tempo {
    fn get_beats(&self) -> u32 { // flagged
        self.beats
    }

    fn beats(&self) -> u32 {
        self.beats
    }

    unsafe fn raw(&self) -> u32 { // flagged
        self.beats
    }
}

trait Clock {
    fn get_time(&self) -> u64; // flagged
}

unsafe impl Send for Tempo {} // flagged

unsafe trait Unsound {} // flagged

type Callback = unsafe extern "C" fn() -> u32; // flagged

fn now() -> u64 {
    let ticks = unsafe { libc::mach_absolute_time() }; // flagged
    ticks
}

fn counted() -> usize {
    macro_rules! inner { () => { 1 }; } // flagged
    vec![1, 2].len() + inner!()
}

fn stored(map: &mut std::collections::HashMap<u32, u32>) -> u32 {
    *map.get_or_insert_with(1, || 2)
}

/// A doc comment may say 30% or 100 Hz, since it is prose.
const REVERB_MIX: &str = "30%"; // flagged
const LOW_BAND: &str = "100 Hz"; // flagged
const LIFT: &str = "+3"; // flagged
const SPEED: &str = "7.5"; // flagged
const LENGTHS: [&str; 3] = ["1/16", "1/8", "1"];
const LENGTHS_IN_WORDS: [&str; 2] = ["1/2", "2 bars"]; // flagged
const NAMES: [&str; 2] = ["a; b", "12"];
const NUMBERS: [&str; 1] = ["4"]; // flagged
const HARMONIC: &str = "2nd";
const LICENSE: &str = "0BSD";
const CLASS: &str = "00112233445566778899AABBCCDDEEFF";
const HEXADECIMAL: &str = "0x";
pub const MSG_DOMINANT7_CHORD_SUFFIX: &str = "7";

fn typed(reader: &mut Reader) {
    reader.press_all("12");
    reader.type_in_box("-3");
    reader.value(&"96".to_string()); // flagged
    let shown = format!("{} {}", reader.value("Drive"), "40 dB"); // flagged
}
