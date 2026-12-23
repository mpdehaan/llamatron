// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check of unused public items: each line it must report is marked flagged.

pub const UNUSED: &str = "unused"; // flagged
pub const USED: &str = "used";
pub const IN_FORMAT: &str = "named only inside a format string";
pub const IN_MACRO: u8 = 1;
pub const NAMED_BY_UNUSED: u8 = 3; // flagged

pub fn unused_function() -> u8 { // flagged
    NAMED_BY_UNUSED
}

pub struct UnusedItemsSample {
    pub spots: u8,
}

impl UnusedItemsSample {
    pub const UNUSED_INSIDE: u8 = 2; // flagged

    pub fn spots(&self) -> u8 { // flagged
        self.spots
    }

    pub fn called_with_a_type<T: Default>(&self) -> T {
        T::default()
    }

    pub fn described() -> String {
        let held = vec![IN_MACRO];
        let plain = USED;
        format!("{IN_FORMAT}{plain}{held:?}")
    }
}

pub trait NamedByABound {}

pub trait NamedByAWhere {}

pub trait OnlyImplemented {} // flagged

impl NamedByABound for u8 {}

impl NamedByAWhere for u8 {}

impl OnlyImplemented for u8 {}

struct Bounded<Held> {
    held: Held,
}

impl<Held: NamedByABound> Bounded<Held>
where
    Held: NamedByAWhere,
{
    fn into_held(self) -> Held {
        self.held
    }
}

pub enum NamesItself { // flagged
    One,
}

impl NamesItself {
    pub fn every() -> [NamesItself; 1] { // flagged
        [NamesItself::One]
    }
}

fn private_helper(sample: UnusedItemsSample) -> u8 {
    sample.spots + sample.called_with_a_type::<u8>()
}

pub fn main() {
    private_helper(UnusedItemsSample { spots: 0 });
    UnusedItemsSample::described();
}
