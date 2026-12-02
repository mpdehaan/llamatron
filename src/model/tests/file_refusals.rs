// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a set file refuses as it opens: each small set in `tests/data/refused/` holds one thing the file format does not
//! allow, and opening it fails with the message saying what.

use llamatron_model::file::corrections::Correction;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::MIN_MORPH_REPEAT;
use llamatron_model::schema::tables::limits;
use llamatron_names::{file_format, fill, midi, spec};
use llamatron_strings::{errors, named};

/// The step of tie_on_a_note.yml that both plays and ties, numbered from 1.
const TIED_STEP: i64 = 2;
/// The octaves track_octaves_backwards.yml gives a track, lowest above highest, and chords_octaves_backwards.yml gives
/// its chords.
const TRACK_LOWEST_OCTAVE: i64 = 6;
const TRACK_HIGHEST_OCTAVE: i64 = 3;
const CHORDS_LOWEST_OCTAVE: i64 = 7;
const CHORDS_HIGHEST_OCTAVE: i64 = 5;
/// The highest value draw_slot_out_of_range.yml lets its draw reach, and the slot it writes past it.
const HIGHEST_DRAW_SLOT: i64 = 11;
const OUT_OF_RANGE_SLOT: i64 = 12;

/// Each refused set, and the message its refusal holds.
fn refusals() -> Vec<(&'static str, String)> {
    vec![
        (
            "morph_with_one_repeat.yml",
            named(
                errors::ERR_MORPH_TOO_FEW_REPEATS,
                &[(fill::LOWEST, MIN_MORPH_REPEAT.into())],
            ),
        ),
        (
            "morph_without_its_style.yml",
            errors::ERR_MORPH_NEEDS_BOTH.to_string(),
        ),
        (
            "degree_not_a_degree.yml",
            named(
                errors::ERR_NOT_DEGREE,
                &[(fill::LOWEST, limits::MIN_DEGREE.into())],
            ),
        ),
        (
            "velocity_out_of_range.yml",
            named(
                errors::ERR_NOT_IN_RANGE,
                &[
                    (spec::LOWEST, midi::MIN_VELOCITY.into()),
                    (spec::HIGHEST, midi::MAX_VELOCITY.into()),
                ],
            ),
        ),
        (
            "chord_on_a_drum_pattern.yml",
            errors::ERR_CHORD_ON_DRUMS.to_string(),
        ),
        (
            "tie_on_a_note.yml",
            named(errors::ERR_TIE_ON_A_NOTE, &[(fill::STEP, TIED_STEP.into())]),
        ),
        (
            "track_octaves_backwards.yml",
            named(
                errors::ERR_OCTAVE_RANGE_BACKWARDS,
                &[
                    (fill::LOWEST, TRACK_LOWEST_OCTAVE.into()),
                    (fill::HIGHEST, TRACK_HIGHEST_OCTAVE.into()),
                ],
            ),
        ),
        (
            "chords_octaves_backwards.yml",
            named(
                errors::ERR_VOICE_LEADING_RANGE,
                &[
                    (fill::LOWEST, CHORDS_LOWEST_OCTAVE.into()),
                    (fill::HIGHEST, CHORDS_HIGHEST_OCTAVE.into()),
                ],
            ),
        ),
        (
            "draw_slot_out_of_range.yml",
            named(
                errors::ERR_DRAW_SLOT_OUT_OF_RANGE,
                &[
                    (spec::LOWEST, 0.into()),
                    (spec::HIGHEST, HIGHEST_DRAW_SLOT.into()),
                    (file_format::StatementPart::VALUE, OUT_OF_RANGE_SLOT.into()),
                ],
            ),
        ),
        (
            "groove_named_as_a_factory_groove.yml",
            "(swing 54)".to_string(),
        ),
    ]
}

/// Every refused set fails to open, saying why.
#[test]
fn each_refused_set_says_why_it_does_not_open() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/refused");
    for (file, message) in refusals() {
        let text = std::fs::read_to_string(folder.join(file)).expect("the refused set is there");
        match Setlist::read_text(&text) {
            Ok(_) => panic!("{file} opened"),
            Err(problem) => assert!(
                problem.message.contains(&message),
                "{file}: {}",
                problem.message
            ),
        }
    }
}

/// How many steps each corrected value changes, where it counts them.
fn counts_of(corrections: &[Correction]) -> Vec<Option<usize>> {
    let mut counts = Vec::new();
    for correction in corrections {
        if let Correction::Value(value) = correction {
            counts.push(value.count);
        }
    }
    counts
}

/// A set refused only for values that have an allowed value near them opens corrected, each correction listed: a row's
/// steps brought within its limits at once, counted.
#[test]
fn a_set_with_values_out_of_range_opens_corrected() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/refused");
    let text = std::fs::read_to_string(folder.join("velocity_out_of_range.yml"))
        .expect("the set is there");
    let read = Setlist::read_text_corrected(&text).expect("the set opens corrected");
    let (setlist, corrections) = (read.setlist, read.corrections);
    let pattern = setlist.pattern(spec::TUNE).expect("the pattern");
    let loudest = llamatron_model::file::data::Data::whole(midi::MAX_VELOCITY);
    assert_eq!(
        pattern
            .row(file_format::TrackSetting::VELOCITY)
            .and_then(|steps| steps.first()),
        Some(&loudest)
    );
    let changed_steps = 1;
    assert_eq!(counts_of(&corrections), [Some(changed_steps)]);
    let unfixable =
        std::fs::read_to_string(folder.join("degree_not_a_degree.yml")).expect("the set is there");
    assert!(Setlist::read_text_corrected(&unfixable).is_err());
}

/// A setting whose value is nothing like an allowed one opens with its default, left out of the set, and the correction
/// saying so.
#[test]
fn a_set_with_a_value_of_no_kind_opens_with_its_default() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/refused");
    let text =
        std::fs::read_to_string(folder.join("shape_over_no_length.yml")).expect("the set is there");
    assert!(Setlist::read_text(&text).is_err());
    let read = Setlist::read_text_corrected(&text).expect("the set opens corrected");
    let [Correction::Value(value)] = read.corrections.as_slice() else {
        panic!("one value is corrected: {:?}", read.corrections);
    };
    assert_eq!(value.used, None, "the setting takes its default");
    assert!(Setlist::from_data(&read.setlist.to_data()).is_ok());
}

/// A pattern whose on or off row leaves steps empty is refused as it is read, and opens corrected with each empty step
/// off, the row's change counted once, so that a set written that way still opens and plays.
#[test]
fn an_on_or_off_row_left_empty_opens_corrected_with_its_steps_off() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/refused");
    let text =
        std::fs::read_to_string(folder.join("glide_left_empty.yml")).expect("the set is there");
    assert!(Setlist::read_text(&text).is_err());
    let read = Setlist::read_text_corrected(&text).expect("the set opens corrected");
    let pattern = read.setlist.pattern(spec::TUNE).expect("the pattern");
    let (on, off) = (
        llamatron_model::file::data::Data::Bool(true),
        llamatron_model::file::data::Data::Bool(false),
    );
    let glide = pattern.row(file_format::Row::GLIDE).expect("the Glide row");
    assert_eq!(glide, &[on, off.clone(), off.clone(), off]);
    let empty_steps = 2;
    assert_eq!(counts_of(&read.corrections), [Some(empty_steps)]);
}
