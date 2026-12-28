// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Basic's settings as an object: its list of oscillators, each an object of its own. The page edits the oscillator it
//! shows through that oscillator's own editor, and puts it back in the list.

use llamatron_core::data::Data;
use llamatron_core::editing::column::ColumnHeading;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::{RowIndex, SavedObject, SavedObjectAccess, VisibleColumn};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::oscillator::{BasicOscillator, OscillatorWave};
use super::{text, PLAYED, SHOWN_NUMBER, WAVEFORM};
use crate::constants::spec;
use crate::registry::part_heading;

/// How the page edits one oscillator.
const OSCILLATOR_EDITOR: SavedObjectAccess = SavedObjectAccess::of::<BasicOscillator>();

/// How the page edits Basic's oscillators: through the one it shows.
pub(crate) const EDITOR: SavedObjectAccess = SavedObjectAccess {
    columns: shown_columns,
    most_lines: most_shown_lines,
    store: stored,
    names: BasicOscillators::names,
    tabs: OSCILLATOR_EDITOR.tabs,
};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BasicOscillators {
    /// The oscillators the part plays, its own or those it starts with, at least as many as it plays.
    oscillators: Vec<BasicOscillator>,
}

impl BasicOscillators {
    /// The oscillators a part's data holds, its own list else the one it starts with, at least as many as it plays.
    pub(crate) fn from_data(data: &Data) -> BasicOscillators {
        let own = data.get(spec::OSCILLATORS).and_then(Data::as_list);
        let mut oscillators = own
            .map_or_else(starting, |items| items.iter().map(BasicOscillator::from_data).collect());
        while oscillators.len() < PLAYED {
            oscillators.push(BasicOscillator::from_data(&Data::Null));
        }
        BasicOscillators { oscillators }
    }

    /// The part's data: its list, those at the end holding nothing of their own left out, and the whole list left out
    /// where it is the one the part starts with.
    pub(crate) fn to_data(&self) -> Data {
        let mut pairs = part_heading(spec::BASIC);
        let list = listed(&self.oscillators);
        pairs.extend((list != listed(&starting())).then_some((spec::OSCILLATORS, list)));
        Data::map_of(pairs)
    }

    /// The words of its settings in its file: its list of oscillators.
    pub(crate) fn names() -> Vec<&'static str> {
        vec![spec::OSCILLATORS]
    }

    /// The oscillators it plays, its first alone.
    pub(crate) fn played(&self) -> &[BasicOscillator] {
        &self.oscillators[..PLAYED]
    }

    /// The oscillator the page shows.
    fn shown_mut(&mut self) -> &mut BasicOscillator {
        &mut self.oscillators[SHOWN_NUMBER - 1]
    }
}

/// The oscillators a part starts with where it holds no list of its own: one saw.
fn starting() -> Vec<BasicOscillator> {
    let mut saw = BasicOscillator::from_data(&Data::map_of(Vec::new()));
    saw.put(&WAVEFORM, Some(OscillatorWave::Saw));
    vec![saw]
}

/// A list of oscillators as data, those at the end holding nothing of their own left out.
fn listed(oscillators: &[BasicOscillator]) -> Data {
    let mut items: Vec<Data> = oscillators.iter().map(BasicOscillator::to_data).collect();
    while items.last().is_some_and(|item| *item == Data::map_of(Vec::new())) {
        items.pop();
    }
    Data::List(items)
}

/// The page's columns of a part's data: the shown oscillator's, headed by its number. No engine's part config lists Basic's
/// oscillators, so the part stands on nothing its part config gives.
fn shown_columns(part: &Data, _starts: &Data) -> Vec<VisibleColumn> {
    let shown = BasicOscillators::from_data(part).shown_mut().to_data();
    let heading = named(text::MSG_OSCILLATOR_HEADING, &[(fill::NUMBER, SHOWN_NUMBER.into())]);
    let mut columns = (OSCILLATOR_EDITOR.columns)(&shown, &Data::Null);
    for column in &mut columns {
        column.heading = Some(ColumnHeading::Own(heading.clone()));
    }
    columns
}

/// The most lines the page's column of a part's data can take: the shown oscillator's most.
fn most_shown_lines(part: &Data, _starts: &Data) -> usize {
    let shown = BasicOscillators::from_data(part).shown_mut().to_data();
    (OSCILLATOR_EDITOR.most_lines)(&shown, &Data::Null)
}

/// A part's data with a value stored through a row of the shown oscillator; refused where that oscillator refuses it.
fn stored(
    part: &Data,
    _starts: &Data,
    key: RowIndex,
    plain: &PlainValue,
) -> Result<Data, ValueError> {
    let mut oscillators = BasicOscillators::from_data(part);
    let shown = oscillators.shown_mut();
    *shown = BasicOscillator::from_data(&(OSCILLATOR_EDITOR.store)(
        &shown.to_data(),
        &Data::Null,
        key,
        plain,
    )?);
    Ok(oscillators.to_data())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::oscillators::CompiledOscillators;
    use crate::synth::testing::part_of;

    fn listed_part(items: Vec<Data>) -> Data {
        part_of(spec::BASIC, &[(spec::OSCILLATORS, Data::List(items))])
    }

    fn oscillator(settings: Vec<(&str, Data)>) -> Data {
        Data::map_of(settings)
    }

    fn played_waves(part: &Data) -> usize {
        match crate::synth::oscillators::basic::compiled(&BasicOscillators::from_data(part)) {
            CompiledOscillators::Basic { partials } => partials.len(),
            _ => 0,
        }
    }

    #[test]
    fn basics_settings_come_back_from_their_data_with_defaults_left_out() {
        let (cents, quieter) = (-7, 60);
        let detuned_pulse = listed_part(vec![oscillator(vec![
            (spec::WAVEFORM, Data::text(spec::PULSE)),
            (spec::DETUNE, Data::whole(cents)),
            (spec::LEVEL, Data::whole(quieter)),
        ])]);
        assert_eq!(BasicOscillators::from_data(&detuned_pulse).to_data(), detuned_pulse);
        let full = 100;
        let starting_saw = listed_part(vec![oscillator(vec![
            (spec::WAVEFORM, Data::text(spec::SAW)),
            (spec::LEVEL, Data::whole(full)),
        ])]);
        let starting = BasicOscillators::from_data(&starting_saw);
        assert_eq!(starting.to_data(), part_of(spec::BASIC, &[]));
    }

    #[test]
    fn an_oscillator_after_the_first_is_kept_when_the_first_is_edited_and_is_not_played() {
        let (quiet, quieter) = (30, 40);
        let second = oscillator(vec![
            (spec::WAVEFORM, Data::text(spec::SQUARE)),
            (spec::LEVEL, Data::whole(quiet)),
        ]);
        let part =
            listed_part(vec![oscillator(vec![(spec::WAVEFORM, Data::text(spec::SINE))]), second]);
        let rows = (EDITOR.columns)(&part, &Data::Null).into_iter().flat_map(|column| column.rows);
        let level = rows.into_iter().find(|row| row.facts.setting == Some(spec::LEVEL));
        let key = level.expect("the shown oscillator has a Level").key;
        let stored = (EDITOR.store)(&part, &Data::Null, key, &PlainValue::Whole(quieter))
            .expect("a Level is taken");
        let first = oscillator(vec![
            (spec::WAVEFORM, Data::text(spec::SINE)),
            (spec::LEVEL, Data::whole(quieter)),
        ]);
        let second = oscillator(vec![
            (spec::WAVEFORM, Data::text(spec::SQUARE)),
            (spec::LEVEL, Data::whole(quiet)),
        ]);
        assert_eq!(stored, listed_part(vec![first, second]));
        assert_eq!(played_waves(&stored), PLAYED);
    }

    #[test]
    fn an_empty_list_plays_nothing_and_no_list_plays_the_starting_saw() {
        assert_eq!(played_waves(&listed_part(Vec::new())), 0);
        assert_eq!(played_waves(&part_of(spec::BASIC, &[])), PLAYED);
        let shown = (EDITOR.columns)(&part_of(spec::BASIC, &[]), &Data::Null);
        let wave = shown.into_iter().flat_map(|column| column.rows).next();
        let played = wave.map(|row| row.facts.effective);
        assert_eq!(played, Some(PlainValue::Text(spec::SAW.to_string())));
    }
}
