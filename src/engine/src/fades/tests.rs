// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a clip's fades are placed, and the gain they come to at each moment.

use llamatron_math::Rational;
use llamatron_model::objects::choices::placed_ramps::{PlacedRamp, PlacedRamps};
use llamatron_synthesis::dsp::fade_decibels;

use super::{gain_at, gain_changes, ClipSpan, FadePair, FadeParts};

const SILENT: i128 = 0;
const FULL: i128 = 100;

fn whole(value: i128) -> Rational {
    Rational::whole(value)
}

/// A fade from one percent to another over a number of whole notes.
fn parts(start: i128, end: i128, over: i128) -> FadeParts {
    FadeParts { start: whole(start), end: whole(end), over: whole(over) }
}

/// Where each fade begins and the end level lasts until.
fn begins_and_lasts(fades: &PlacedRamps<f64>) -> Vec<(Rational, Rational)> {
    fades.ramps().map(|fade| (fade.begins, fade.lasts_until)).collect()
}

/// A scene's fade in starts where the scene's play starts, before a later repeat's clip, and its fade out ends where
/// the scene ends, its end level lasting to the clip's end.
#[test]
fn a_scenes_fades_are_placed_across_the_scenes_play() {
    let (scene_start, scene_end, clip_end) = (-4, 4, 6);
    let (fade_in_over, fade_out_over) = (1, 2);
    let pair = FadePair {
        fade_in: Some(parts(SILENT, FULL, fade_in_over)),
        fade_out: Some(parts(FULL, SILENT, fade_out_over)),
    };
    let scene = ClipSpan { start: whole(scene_start), end: whole(scene_end) };
    let fades = pair.across(scene, whole(clip_end), fade_decibels);
    assert_eq!(
        begins_and_lasts(&fades),
        [
            (whole(scene_start), whole(scene_start + fade_in_over)),
            (whole(scene_end - fade_out_over), whole(clip_end)),
        ]
    );
}

/// How long the tests' fades take and until when a fade out's end level lasts, in whole notes, and how long their clip
/// is.
const FADE_SPAN: i128 = 4;
const FADE_LASTS: i128 = 6;
const CLIP_LENGTH: i128 = 8;
const NEAREST_GAIN: f64 = 1.0e-9;
const FULL_GAIN: f64 = 1.0;
const NO_GAIN: f64 = 0.0;

/// An object's one fade between two percents, from the clip's start over four whole notes.
fn fade_between(start: i128, end: i128, lasts_until: i128) -> PlacedRamps<f64> {
    let fade = PlacedRamp {
        begins: Rational::ZERO,
        ends: whole(FADE_SPAN),
        from: fade_decibels(whole(start)),
        to: fade_decibels(whole(end)),
        lasts_until: whole(lasts_until),
    };
    PlacedRamps::new(None, Some(fade), fade_decibels(whole(FULL)))
}

/// A fade that stays at a level: its start and end percents alike.
fn level_fade(percent: i128) -> PlacedRamps<f64> {
    fade_between(percent, percent, FADE_SPAN)
}

/// A fade out from full to silence, its end level lasting two whole notes more.
fn fade_out_to_silence() -> PlacedRamps<f64> {
    fade_between(FULL, SILENT, FADE_LASTS)
}

/// A scene's fade at 50% and the clip's own at 50% multiply, giving 25% of full gain, about 12 dB down.
#[test]
fn two_fades_at_half_multiply_to_a_quarter() {
    let half_way = 50;
    let fades = [level_fade(half_way), level_fade(half_way)];
    let quarter = 0.25;
    let at = whole(1);
    assert!((gain_at(&fades, at) - quarter).abs() < NEAREST_GAIN, "{}", gain_at(&fades, at));
}

/// A fade from full to silence is even in decibels down to -60 dB: half way it is at -30 dB, and at its end it is
/// silent, staying so while its end level lasts; after that the clip plays at full gain again.
#[test]
fn a_fade_out_is_even_in_decibels_and_silent_at_its_end() {
    let fades = [fade_out_to_silence()];
    let thirty_down = 0.031_622_776_601_683_79;
    let (half_way, lasting) = (2, 5);
    assert!((gain_at(&fades, whole(half_way)) - thirty_down).abs() < NEAREST_GAIN);
    assert_eq!(gain_at(&fades, whole(FADE_SPAN)), NO_GAIN);
    assert_eq!(gain_at(&fades, whole(lasting)), NO_GAIN);
    assert_eq!(gain_at(&fades, whole(FADE_LASTS)), FULL_GAIN);
}

/// A clip's gain changes start at its start, step along each fade a 128th note apart, and leave out a gain equal to
/// the one before: a fade over four whole notes takes 512 steps, then silence, then full gain where its end level
/// stops lasting.
#[test]
fn a_clips_gain_changes_step_along_its_fades_and_leave_out_repeats() {
    let clip_length = whole(CLIP_LENGTH);
    let changes = gain_changes(&[fade_out_to_silence()], clip_length);
    let (steps, silence, return_to_full) = (512, 1, 1);
    assert_eq!(changes.len(), steps + silence + return_to_full);
    assert_eq!(changes[0], (Rational::ZERO, FULL_GAIN));
    assert_eq!(changes[steps], (whole(FADE_SPAN), NO_GAIN));
    assert_eq!(changes[steps + silence], (whole(FADE_LASTS), FULL_GAIN));
    assert!(
        gain_changes(&[], clip_length) == [(Rational::ZERO, FULL_GAIN)],
        "a clip with no fades plays at full gain"
    );
}

/// Where neither fade is set, nothing is placed.
#[test]
fn no_fade_set_places_no_fade() {
    let pair = FadePair::default();
    let (start, end) = (0, 4);
    let play = ClipSpan { start: whole(start), end: whole(end) };
    assert!(pair.across(play, whole(end), fade_decibels).is_empty());
}
