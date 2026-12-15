// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's own behavior beyond one setting: made a drum pattern, it loses the scale length it was written for.

use super::*;

/// The steps of the made-up pattern, and the scale length it is written for.
const STEPS: i64 = 4;
const PENTATONIC: i64 = 5;

#[test]
fn a_pattern_made_a_drum_pattern_loses_its_scale_length() {
    let mut pattern = Pattern::blank_for_scale(STEPS, None, TrackType::Normal, Some(PENTATONIC))
        .expect("a blank tuned pattern");
    assert_eq!(pattern.own(&SCALE_LENGTH), Some(PENTATONIC));
    assert!(pattern.set_track_type(Some(TrackType::Drum)).is_ok());
    assert!(pattern.is_drum());
    assert_eq!(pattern.own(&SCALE_LENGTH), None);
    let data = pattern.to_data();
    assert_eq!(data.get(PatternWords::SCALE_LENGTH), None);
    assert_eq!(data.get(TRACK_TYPE.name()), Some(&Data::text(TrackType::Drum.word())));
}

#[test]
fn a_tuned_pattern_keeps_its_scale_length() {
    let mut pattern = Pattern::blank_for_scale(STEPS, None, TrackType::Normal, Some(PENTATONIC))
        .expect("a blank tuned pattern");
    assert!(pattern.set_track_type(Some(TrackType::Normal)).is_ok());
    assert!(!pattern.is_drum());
    assert_eq!(pattern.own(&SCALE_LENGTH), Some(PENTATONIC));
    assert_eq!(pattern.to_data().get(TRACK_TYPE.name()), None);
}
