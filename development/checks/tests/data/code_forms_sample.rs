// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check of the forms the code never writes: each line the check must report carries the mark
//! `flagged`.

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
