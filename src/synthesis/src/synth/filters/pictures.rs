// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of every filter: how loud it passes each frequency where Env 2 sweeps it through its Cutoff, with its
//! curves over that sweep, and at each of many moments of Env 2, from the circuit's own response to a quiet sound; and a
//! low saw as it goes in and as it comes out, measured from the filter itself.

use super::{text, CompiledFilter, FilterModulation, FilterState, CUTOFF};
use crate::dsp::response::decibels_of;
use crate::dsp::smoother::SETTLED;
use crate::pictures::measures::Tone;
use crate::pictures::movement::{Follows, NoteOnPictures, PictureMoment};
use crate::pictures::text::{MSG_ONLY_CURVE, MSG_ONLY_VALUE, MSG_RESPONSE};
use crate::pictures::{
    responses, DrawFunction, MovedBy, Picture, PictureCurve, PictureEntry, PictureInputs,
    PictureKind, PicturePoint, PictureRoom, PictureText, PointsSource, TextValue, FREQUENCY,
    RESPONSE_POINTS,
};
use crate::synth::envelopes::pictures::drawn_levels;

/// How many curves a filter is drawn with over the sweep of Env 2; and how many moments of Env 2 its surface shows, with
/// the points of each.
const SWEEP_CURVES: usize = 7;
const SURFACE_CURVES: usize = 24;
const SURFACE_POINTS: usize = 64;

/// The pictures of a filter's response.
pub(crate) const fn response(moved_by: MovedBy) -> PictureEntry {
    PictureEntry {
        heading: MSG_RESPONSE,
        source: PointsSource::Formula,
        moved_by,
        draw: DrawFunction::Several(response_pictures),
    }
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

/// A filter as Env 2 sweeps it: the filter, how far Env 2 at its highest moves its cutoff, in octaves, and its Cutoff in
/// hertz.
struct SweptFilter {
    filter: CompiledFilter,
    octaves: f64,
    cutoff: f64,
}

impl SweptFilter {
    /// The filter of a picture's part, swept as the picture's sound sweeps it.
    fn new(inputs: &PictureInputs<'_>) -> Option<SweptFilter> {
        let filter = CompiledFilter::compiled(inputs.part, inputs.rate)?;
        let octaves = filter.swept_octaves(inputs.sweep(), SETTLED);
        Some(SweptFilter { filter, octaves, cutoff: CUTOFF.value_in(inputs.part) as f64 })
    }

    fn is_swept(&self) -> bool {
        self.octaves != 0.0
    }

    /// The moves of a sample while Env 2 is at a level.
    fn moves_at(&self, level: f64) -> FilterModulation {
        FilterModulation { octaves: self.octaves * level, ..FilterModulation::default() }
    }

    /// The moves of a sample at the moment that Env 2 sweeps the filter through its Cutoff, or as near to it as the
    /// sweep comes: a type may start its sweep below its Cutoff.
    fn moves_at_cutoff(&self) -> FilterModulation {
        let left = (self.cutoff / self.filter.cutoff.value(SETTLED)).log2();
        let is_reached = self.is_swept() && left.is_finite();
        let level = if is_reached { (left / self.octaves).clamp(0.0, 1.0) } else { 0.0 };
        self.moves_at(level)
    }

    /// The curve of the filter's response under some moves.
    fn curve(&self, label: &'static str, points: usize, moves: FilterModulation) -> PictureCurve {
        responses::curve(label, points, |hertz| self.filter.quiet_response(moves, hertz))
    }
}

/// The curve of a filter at its Cutoff over those of its sweep, with the Cutoff marked; and, where Env 2 sweeps it, its
/// curve at each of many moments of Env 2.
fn response_pictures(inputs: &PictureInputs<'_>) -> Vec<Picture> {
    let Some(swept) = SweptFilter::new(inputs) else { return Vec::new() };
    let levels = (0..SWEEP_CURVES).map(|place| place as f64 / (SWEEP_CURVES - 1) as f64);
    let over_sweep = levels
        .filter(|_| swept.is_swept())
        .map(|level| swept.curve(text::MSG_SWEPT, RESPONSE_POINTS, swept.moves_at(level)));
    let moves = swept.moves_at_cutoff();
    let own = swept.curve(MSG_ONLY_CURVE, RESPONSE_POINTS, moves);
    let mut response =
        Picture::new(FREQUENCY, responses::FILTERED, over_sweep.chain([own]).collect())
            .following(Follows::Response);
    response.points = vec![swept.filter.point_at_cutoff(moves, CUTOFF.value_in(inputs.part))];
    let surface = swept.is_swept().then(|| surface_picture(&swept, inputs));
    [response].into_iter().chain(surface).collect()
}

/// The response of a swept filter at each of many moments of a note of Env 2, the first at the back.
fn surface_picture(swept: &SweptFilter, inputs: &PictureInputs<'_>) -> Picture {
    let levels = drawn_levels(inputs.sweeping_envelope(), SURFACE_CURVES);
    let seconds = TextValue::Seconds(levels.seconds());
    let curves = levels.levels.iter().map(|(_, level)| {
        swept.curve(MSG_ONLY_CURVE, SURFACE_POINTS, swept.moves_at(level.clamp(0.0, 1.0)))
    });
    Picture::new(FREQUENCY, responses::FILTERED, curves.collect())
        .drawn_as(PictureKind::Surface)
        .shown_on(PictureRoom::Tile)
        .with_caption(PictureText { text: text::MSG_SWEEP_SECONDS, value: seconds })
        .following(Follows::Moment(levels))
}

/// A low saw through a filter at the moment that its response is drawn at.
fn saw_picture(inputs: &PictureInputs<'_>) -> Picture {
    let swept = SweptFilter::new(inputs);
    let mut state = FilterState::default();
    let picture = Tone::SAW.through(inputs.rate, |sample| match &swept {
        Some(swept) => swept.filter.process(&mut state, sample, swept.moves_at_cutoff()),
        None => sample,
    });
    picture.shown_on(PictureRoom::Panel)
}

impl CompiledFilter {
    /// The point of the cutoff that some moves give, limited to the frequencies drawn, at the level there, with the
    /// frequency that it says, in hertz.
    fn point_at_cutoff(&self, moves: FilterModulation, said: i64) -> PicturePoint {
        let cutoff = self.tuned(moves).cutoff.clamp(FREQUENCY.low, FREQUENCY.high);
        let up = responses::FILTERED;
        let level = decibels_of(self.quiet_response(moves, cutoff)).clamp(up.low, up.high);
        let value = TextValue::Setting(CUTOFF.format(), said);
        PicturePoint { place: (cutoff, level), text: PictureText { text: MSG_ONLY_VALUE, value } }
    }

    /// Its response as a sounding note moves it.
    pub(crate) fn sounding_response(&self, note: &NoteOnPictures) -> PictureMoment {
        let NoteOnPictures { octaves, resonance, .. } = *note;
        let moves = FilterModulation { octaves, resonance, edit_left: SETTLED };
        let response = |hertz: f64| self.quiet_response(moves, hertz);
        let curve = responses::curve(MSG_ONLY_CURVE, RESPONSE_POINTS, response);
        let moment = Picture::new(FREQUENCY, responses::FILTERED, vec![curve]);
        PictureMoment::Curve {
            points: moment.curves.into_iter().flat_map(|curve| curve.points).collect(),
            cutoff: self.point_at_cutoff(moves, self.tuned(moves).cutoff.round() as i64),
        }
    }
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

    /// Each curve of a swept filter's surface is the filter's own response at the level that Env 2 has at that moment.
    #[test]
    fn each_curve_of_the_surface_is_the_response_at_that_moment_of_env_2() {
        let (nearest, half) = (1e-9, 50);
        for entry in REGISTRY.iter().filter(|entry| entry.part.is_some()) {
            let mut data = filter_data(entry.name, CUTOFFS[1], &[]);
            data.set(spec::ENV_AMOUNT, Data::whole(half));
            let inputs = PictureInputs::testing(&data);
            let pictures = response_pictures(&inputs);
            let [_, surface] = &pictures[..] else { panic!("{}: no surface", entry.name) };
            let filter = CompiledFilter::compiled(&data, inputs.rate).expect("a filter");
            let levels = drawn_levels(inputs.sweeping_envelope(), SURFACE_CURVES);
            assert_eq!(surface.curves.len(), levels.levels.len());
            for (curve, (_, level)) in surface.curves.iter().zip(&levels.levels) {
                let octaves = filter.swept_octaves(*level, SETTLED);
                let moves = FilterModulation { octaves, ..FilterModulation::default() };
                for (hertz, drawn) in &curve.points {
                    let own = decibels_of(filter.quiet_response(moves, *hertz));
                    let own = own.clamp(surface.up.low, surface.up.high);
                    assert!((own - drawn).abs() < nearest, "{} at {hertz}", entry.name);
                }
            }
        }
    }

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
