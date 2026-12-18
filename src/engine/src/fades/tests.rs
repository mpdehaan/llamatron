// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a clip's fades are placed: a scene's across the scene's play, a pattern's once or each time it plays.

use llamatron_math::Rational;
use llamatron_model::objects::choices::fade_apply::FadeApply;

use super::{
    gain_at, gain_changes, pattern_fades, ClipFade, ClipSpan, FadePair, FadeParts, PatternFades,
};
use crate::pattern_plays::PatternPlay;

mod test_names {
    pub(super) const PATTERN_A: &str = "a";
    pub(super) const PATTERN_B: &str = "b";
}
use test_names::{PATTERN_A, PATTERN_B};

const SILENT: i128 = 0;
const FULL: i128 = 100;

fn whole(value: i128) -> Rational {
    Rational::whole(value)
}

/// Half a whole note, how long pattern A's fades take.
fn half() -> Rational {
    let (numerator, denominator) = (1, 2);
    Rational::new(numerator, denominator)
}

/// A fade from one percent to another over a number of whole notes.
fn parts(start: i128, end: i128, over: i128) -> FadeParts {
    FadeParts { start: whole(start), end: whole(end), over: whole(over) }
}

fn play(name: &str, start: i128, end: i128) -> PatternPlay {
    let place = ClipSpan { start: whole(start), end: whole(end) };
    PatternPlay { name: name.to_string(), place, steps: Vec::new() }
}

/// Patterns A, B and A again, each a whole note long.
fn a_b_a() -> Vec<PatternPlay> {
    let (first, second, third, end) = (0, 1, 2, 3);
    vec![
        play(PATTERN_A, first, second),
        play(PATTERN_B, second, third),
        play(PATTERN_A, third, end),
    ]
}

/// Pattern A's fades: in from silence and out to silence, each over half a whole note, applied as given.
fn a_fades(apply: FadeApply) -> impl Fn(&str) -> Option<PatternFades> {
    let fades = FadePair {
        fade_in: Some(FadeParts { start: whole(SILENT), end: whole(FULL), over: half() }),
        fade_out: Some(FadeParts { start: whole(FULL), end: whole(SILENT), over: half() }),
    };
    move |name: &str| {
        (name == PATTERN_A).then_some(PatternFades { fades, in_apply: apply, out_apply: apply })
    }
}

/// Where each fade begins and the end level lasts until.
fn begins_and_lasts(fades: &[ClipFade]) -> Vec<(Rational, Rational)> {
    fades.iter().map(|fade| (fade.begins, fade.lasts_until)).collect()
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
    let fades = pair.across(scene, whole(clip_end));
    assert_eq!(
        begins_and_lasts(&fades),
        [
            (whole(scene_start), whole(scene_start + fade_in_over)),
            (whole(scene_end - fade_out_over), whole(clip_end)),
        ]
    );
}

/// A pattern's Once fade in plays over the first time it plays in a clip of A, B, A, and its Once fade out ends with
/// the last time.
#[test]
fn a_patterns_once_fades_play_on_its_first_and_last_time() {
    let fades = pattern_fades(&a_b_a(), a_fades(FadeApply::Once));
    let (first_start, last_end) = (0, 3);
    assert_eq!(
        begins_and_lasts(&fades),
        [(whole(first_start), half()), (whole(last_end) - half(), whole(last_end))]
    );
}

/// A pattern's fades applied each time play every time it plays in a clip of A, B, A, and none on B.
#[test]
fn a_patterns_each_time_fades_play_every_time_it_plays() {
    let fades = pattern_fades(&a_b_a(), a_fades(FadeApply::EachTime));
    let (first_start, first_end, second_start, last_end) = (0, 1, 2, 3);
    assert_eq!(
        begins_and_lasts(&fades),
        [
            (whole(first_start), half()),
            (whole(first_end) - half(), whole(first_end)),
            (whole(second_start), whole(second_start) + half()),
            (whole(last_end) - half(), whole(last_end)),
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

/// A fade held at a level: its start and end percents alike, from the clip's start over four whole notes.
fn held_at(percent: i128) -> ClipFade {
    ClipFade {
        begins: Rational::ZERO,
        span: whole(FADE_SPAN),
        start: whole(percent),
        end: whole(percent),
        lasts_until: whole(FADE_SPAN),
    }
}

/// A fade out from full to silence over four whole notes, its end level lasting two more.
fn fade_out_to_silence() -> ClipFade {
    ClipFade {
        begins: Rational::ZERO,
        span: whole(FADE_SPAN),
        start: whole(FULL),
        end: whole(SILENT),
        lasts_until: whole(FADE_LASTS),
    }
}

/// A scene's fade at 50% and a pattern's at 50% multiply, giving 25% of full gain, about 12 dB down.
#[test]
fn two_fades_at_half_multiply_to_a_quarter() {
    let half_way = 50;
    let fades = [held_at(half_way), held_at(half_way)];
    let quarter = 0.25;
    let at = whole(1);
    assert!((gain_at(&fades, at) - quarter).abs() < NEAREST_GAIN, "{}", gain_at(&fades, at));
}

/// A fade from full to silence is even in decibels down to -60 dB: half way it stands at -30 dB, and at its end it is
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
    assert!(pair.across(play, whole(end)).is_empty());
}
