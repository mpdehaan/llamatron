// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the Chord window's lists choose for a step of a pattern: read from the step's rows and written to them.

use llamatron_core::data::Data;

use crate::file::constants::file_format::PatternRowWords;
use crate::objects::pattern::chord_tones::{chord_symbol_data, value_text};
use crate::objects::pattern::notes::value;
use crate::objects::pattern::step_rows::StepRows;
use crate::objects::pattern::Pattern;

/// A step's chord as the lists choose it, each part unset where none is chosen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChordChoice {
    /// The chord symbol; none for a single note.
    pub quality: Option<String>,
    pub inversion: Option<i64>,
    pub tensions: Vec<String>,
    /// The scale type borrowed.
    pub kind: Option<String>,
    pub doubling: Option<String>,
}

impl ChordChoice {
    pub fn from_step(pattern: &Pattern, step: usize) -> ChordChoice {
        let tensions = value(pattern, PatternRowWords::TENSION, step).and_then(Data::as_list);
        let names = tensions.unwrap_or_default().iter().filter_map(Data::as_str);
        ChordChoice {
            quality: value_text(pattern, PatternRowWords::CHORD, step),
            inversion: value(pattern, PatternRowWords::INVERSION, step).and_then(Data::as_i64),
            tensions: names.map(str::to_string).collect(),
            kind: value_text(pattern, PatternRowWords::CHORD_SCALE, step),
            doubling: value_text(pattern, PatternRowWords::DOUBLE, step),
        }
    }

    /// Adds a tension, or takes it away where the chord has it.
    pub fn toggle_tension(&mut self, tension: &str) {
        match self.tensions.iter().position(|each| each == tension) {
            Some(found) => {
                self.tensions.remove(found);
            }
            None => self.tensions.push(tension.to_string()),
        }
    }

    /// The choice as a write to a step's rows, a single note's without an inversion and tensions, which a chord alone
    /// has.
    pub fn to_step_rows(&self) -> StepRows {
        let quality = self.quality.as_ref();
        let tensions = quality.and_then(|_| self.tension_data());
        let writes = [
            (PatternRowWords::CHORD, quality.map(|symbol| chord_symbol_data(symbol))),
            (PatternRowWords::TENSION, tensions),
            (PatternRowWords::INVERSION, quality.and(self.inversion).map(Data::whole)),
            (PatternRowWords::CHORD_SCALE, self.kind.as_ref().map(|kind| Data::text(kind))),
            (PatternRowWords::DOUBLE, self.doubling.as_ref().map(|doubling| Data::text(doubling))),
        ];
        let writes = writes.into_iter().map(|(row, value)| (row.to_string(), value)).collect();
        StepRows { writes }
    }

    fn tension_data(&self) -> Option<Data> {
        let names: Vec<Data> = self.tensions.iter().map(|name| Data::text(name)).collect();
        (!names.is_empty()).then_some(Data::List(names))
    }
}
