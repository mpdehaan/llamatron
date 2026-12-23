// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of every filter: how loud it passes each frequency, with Env 2 at nothing and at its highest where Env
//! 2 sweeps it, from the circuit's own response to a quiet sound; and a low saw as it goes in and as it comes out,
//! measured from the filter itself.

use super::{text, CompiledFilter, FilterModulation, FilterState};
use crate::dsp::smoother::SETTLED;
use crate::pictures::measures::Tone;
use crate::pictures::{
    responses, DrawFunction, MovedBy, Picture, PictureEntry, PictureInputs, PointsSource, FREQUENCY,
};

/// The picture of a filter's response.
pub(crate) const fn response(moved_by: MovedBy) -> PictureEntry {
    responses::entry(moved_by, response_picture)
}

/// The picture of a saw through a filter.
pub(crate) const fn saw(moved_by: MovedBy) -> PictureEntry {
    PictureEntry {
        heading: text::MSG_SAW_PICTURE,
        source: PointsSource::Measured,
        moved_by,
        draw: DrawFunction::Curves(saw_picture),
    }
}

fn response_picture(inputs: &PictureInputs<'_>) -> Picture {
    let filter = CompiledFilter::compiled(inputs.part, inputs.rate);
    let curve = |label: &'static str, octaves: f64| {
        let moves = FilterModulation { octaves, ..FilterModulation::default() };
        filter
            .as_ref()
            .map(|filter| responses::curve(label, |hertz| filter.quiet_response(moves, hertz)))
    };
    let swept = filter.as_ref().map_or(0.0, |filter| filter.swept_octaves(inputs.sweep, SETTLED));
    let at_rest = curve(text::MSG_AT_REST, 0.0);
    let at_highest = curve(text::MSG_SWEPT, swept).filter(|_| swept != 0.0);
    Picture::new(FREQUENCY, responses::FILTERED, at_rest.into_iter().chain(at_highest).collect())
}

fn saw_picture(inputs: &PictureInputs<'_>) -> Picture {
    let filter = CompiledFilter::compiled(inputs.part, inputs.rate);
    let mut state = FilterState::default();
    Tone::SAW.through(inputs.rate, |sample| match &filter {
        Some(filter) => filter.process(&mut state, sample, FilterModulation::default()),
        None => sample,
    })
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::response::decibels_of;
    use crate::dsp::testing::{decibels, RATE};
    use crate::pictures::measures::ClickResponse;
    use crate::synth::filters::testing::filter_data;
    use crate::synth::filters::{FilterEntry, REGISTRY};

    /// The cutoffs and the resonances that the responses are compared at, and the frequencies, whole octaves apart.
    const CUTOFFS: [f64; 3] = [300.0, 1_200.0, 6_000.0];
    const RESONANCES: [f64; 3] = [0.0, 0.5, 0.9];
    const HERTZ: [f64; 8] = [62.5, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0];
    /// How long a filter is listened to, in samples, past the end of its longest ring here.
    const HEARD: usize = 48_000;

    /// A filter's response measured from the filter itself with a click too quiet to saturate it, what it plays with
    /// nothing in it, its lean's way to rest, taken away.
    fn measured(filter: &CompiledFilter) -> ClickResponse {
        let (mut clicked, mut silent) = (FilterState::default(), FilterState::default());
        let moves = FilterModulation::default();
        ClickResponse::measured(HEARD, RATE, |sample| {
            filter.process(&mut clicked, sample, moves) - filter.process(&mut silent, 0.0, moves)
        })
    }

    /// Every filter that a slot may have, as it starts and with each choice of each of its settings.
    fn filters_and_modes() -> Vec<(&'static FilterEntry, Option<(&'static str, Data)>)> {
        let mut tried = Vec::new();
        for entry in REGISTRY.iter().filter(|entry| entry.part.is_some()) {
            let editor = entry.editor.expect("a filter's editor");
            let rows = (editor.columns)(&Data::map_of(Vec::new()), &Data::Null);
            let mut choices = vec![None];
            for row in rows.into_iter().flat_map(|column| column.rows) {
                let (Some(name), Some(keys)) = (row.facts.setting, row.facts.choice_values())
                else {
                    continue;
                };
                choices.extend(keys.into_iter().map(|key| Some((name, Data::text(&key)))));
            }
            tried.extend(choices.into_iter().map(|choice| (entry, choice)));
        }
        tried
    }

    /// The data of every filter in each of its modes, at each cutoff and resonance tried and no Drive.
    fn tried_filters() -> Vec<Data> {
        let settings = CUTOFFS.map(|cutoff| RESONANCES.map(|resonance| (cutoff, resonance)));
        let mut tried = Vec::new();
        for (entry, choice) in filters_and_modes() {
            for (cutoff, resonance) in settings.concat() {
                let own = [(spec::RESONANCE, resonance), (spec::DRIVE, 0.0)];
                let mut data = filter_data(entry.name, cutoff, &own);
                if let Some((name, value)) = &choice {
                    data.set(name, value.clone());
                }
                tried.push(data);
            }
        }
        tried
    }

    /// Every filter's drawn response, in each of its modes, at low and high cutoffs and resonances and no Drive, is
    /// within a decibel of what the filter itself does to a quiet click, wherever it is louder than 40 dB under its
    /// loudest.
    #[test]
    fn every_filters_response_is_what_the_filter_does_to_a_quiet_click() {
        let (nearest, quietest) = (1.0, -40.0);
        let mut apart = Vec::new();
        for data in tried_filters() {
            let filter = CompiledFilter::compiled(&data, RATE).expect("a filter");
            let heard = measured(&filter);
            for hertz in HERTZ {
                let drawn = decibels_of(filter.quiet_response(FilterModulation::default(), hertz));
                let played = decibels(heard.at(hertz).norm());
                if (drawn - played).abs() > nearest && played > quietest {
                    apart
                        .push(format!("{data:?}: {hertz} Hz drawn {drawn:.2}, played {played:.2}"));
                }
            }
        }
        assert!(apart.is_empty(), "{apart:#?}");
    }
}
