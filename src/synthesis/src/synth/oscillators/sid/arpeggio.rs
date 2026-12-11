// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID's Arpeggio as its object holds it: the half steps from the note it steps through, 50 times a second, typed as
//! numbers apart.

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::value::ValueAccess;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, messages, named, synths};

use super::ARPEGGIO;
use crate::settings::Written;

/// The most steps an arpeggio holds, and the most half steps one moves from the note either way.
pub const MOST_STEPS: i64 = 8;
pub const MOST_INTERVAL: i64 = 24;

#[derive(Clone, Debug, PartialEq)]
pub struct ChipArpeggio {
    own: Option<Vec<i64>>,
}

impl ChipArpeggio {
    /// The arpeggio as the data holds it, each step a whole number; nothing where the data leaves it out.
    pub fn read(data: &Data) -> ChipArpeggio {
        let steps = data.get(ARPEGGIO.key).and_then(Data::as_list);
        ChipArpeggio { own: steps.map(|steps| steps.iter().filter_map(Data::as_i64).collect()) }
    }

    /// The steps it holds, else none.
    pub fn steps(&self) -> &[i64] {
        self.own.as_deref().unwrap_or_default()
    }

    /// Stores the steps, refused where there are too many or one moves too far; None leaves the arpeggio out.
    pub fn set(&mut self, steps: Option<Vec<i64>>) -> Result<(), Refusal> {
        if let Some(steps) = &steps {
            let is_short_enough = steps.len() as i64 <= MOST_STEPS;
            let are_in_range = steps.iter().all(|step| step.abs() <= MOST_INTERVAL);
            if !(is_short_enough && are_in_range) {
                return Err(refusal(&typed(steps)));
            }
        }
        self.own = steps;
        Ok(())
    }

    /// Adds the arpeggio to the data where it holds any steps.
    pub fn write(&self, written: &mut Written) {
        let held = self.own.as_ref().filter(|steps| !steps.is_empty());
        written.extend(held.map(|steps| {
            (ARPEGGIO.key, Data::List(steps.iter().copied().map(Data::whole).collect()))
        }));
    }

    /// The arpeggio's row, its steps typed in a prompt, reading it in the object through `get` and storing it through
    /// the object's setter.
    pub fn row<O: 'static>(
        get: fn(&O) -> &ChipArpeggio,
        set: fn(&mut O, Option<Vec<i64>>) -> Result<(), Refusal>,
    ) -> SettingRow<O, ()> {
        let value = ValueAccess::of(
            move |object: &O| get(object).own.as_deref().map(typed),
            move |object: &mut O, text: Option<String>| set(object, steps_typed(text)?),
            move |object: &O| typed(get(object).steps()),
        );
        let mut row = ARPEGGIO.row(value);
        row.short_label = Some(synths::MSG_ARPEGGIO_LABEL);
        row.prompt = Some(named(messages::MSG_ARPEGGIO_PROMPT, &[(fill::MOST, MOST_STEPS.into())]));
        row
    }
}

/// The steps typed as numbers apart, or the refusal of text where one is not a whole number; None for no text.
fn steps_typed(text: Option<String>) -> Result<Option<Vec<i64>>, Refusal> {
    let Some(text) = text else {
        return Ok(None);
    };
    let words = text.split_whitespace();
    let steps: Option<Vec<i64>> = words.map(|word| word.parse().ok()).collect();
    steps.map(Some).ok_or_else(|| refusal(&text))
}

/// Steps as they are typed, numbers apart.
fn typed(steps: &[i64]) -> String {
    let words: Vec<String> = steps.iter().map(i64::to_string).collect();
    words.join(synths::MSG_ARPEGGIO_SEPARATOR)
}

/// The refusal of an arpeggio, as it was typed.
fn refusal(typed: &str) -> Refusal {
    let words = [
        (fill::MOST, MOST_STEPS.into()),
        (fill::HIGHEST, MOST_INTERVAL.into()),
        (fill::VALUE, typed.into()),
    ];
    Refusal::new(named(errors::ERR_BAD_ARPEGGIO, &words))
}
