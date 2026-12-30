// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Values that move while a note sounds, as playback writes the sound and the engine plays it: each glides to its new
//! place, so that no move is heard as a click or a zipper.

use libtest_mimic::Trial;
use llamatron_backend::constants::wire::event::{CONTROL, NOTE_OFF};
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::plain::PlainValue;
use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::{Instrument, PAN};
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::MAX_CC_VALUE;
use llamatron_synthesis::instrument_spec::RIGHTMOST_PAN;
use llamatron_synthesis::synth::matrix::Source;
use llamatron_synthesis::synth::note_details::NoteMarks;
use llamatron_synthesis::synth::sound::offered_types;
use llamatron_tests::sounds::{list, source_word};
use llamatron_tests::synth_playing::{
    energy_of, engine_of, instrument, rendered, route, sharpest_turn, sound, struck, text,
    turns_of_edit, whole, with_sound, CHUNK, PITCH,
};
use llamatron_tests::tried_settings::{tried_settings, TriedRow, TriedType};

use crate::item_test::{test, test_of_each};

/// How many chunks a note is held, and the sample a move comes at, inside a chunk.
const HELD_CHUNKS: usize = 40;
const MOVED_AT: usize = 20 * CHUNK + 100;
/// How far about the move its sound is measured, before and after.
const BEFORE_MOVE: usize = 256;
const AFTER_MOVE: usize = 2048;
/// The most a glide may turn the sound, as a share of the turn a step from the old place to the new makes there.
const GLIDE_UNDER_STEP: f64 = 0.05;
/// The most a note's mark may turn the sound where it moves, against the sharpest turn the notes make there alone.
const MARK_AGAINST_NOTES: f64 = 1.1;
/// How near the moved sound's energy at its end comes to the sound played at its new place from the start.
const SETTLED_WITHIN: f64 = 0.01;

/// The mod wheel's number among the CCs, and a route's Amount on the Amp, in percent, which doubles the level with its
/// source at the top.
const MOD_WHEEL: f64 = 1.0;
const AMOUNT_ON_AMP: i128 = 100;

/// The filter the notes share, nearly closed on the test pitch, a route's Amount that opens it two octaves, in
/// percent, the voices of a synth whose notes sound over each other, and a velocity too soft to hear.
const LOW_CUTOFF: i128 = 100;
const OPENING: i128 = 33;
const TWO_VOICES: i128 = 2;
const UNHEARD: f64 = 0.01;

/// The tests of this file, that of every setting a test for each type of part.
pub(super) fn tests() -> Vec<Trial> {
    let mut tests = test_of_each(
        TriedType::every(),
        TriedType::name,
        every_setting_edited_on_a_held_note_glides_without_a_click,
    );
    tests.extend([
        test(the_mod_wheel_moved_on_a_held_note_glides_without_a_step),
        test(an_accent_that_comes_or_goes_in_a_sounding_voice_glides_without_a_step),
        test(an_accent_glides_the_filter_the_notes_share),
        test(an_instruments_volume_and_pan_edited_on_a_held_note_glide_without_a_click),
        test(a_filters_drive_and_fm_edited_on_a_held_sine_glide_without_a_click),
    ]);
    tests
}

/// Basic's oscillators: one sine.
fn one_sine() -> Data {
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE))]);
    sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))])
}

/// Basic's one sine, its level moved by a source of the Mod Matrix.
fn sine_moved_by(source: &str) -> Instrument {
    let routes = list(vec![route(source, spec::AMP, AMOUNT_ON_AMP)]);
    instrument(sound(&[(OSCILLATORS, one_sine()), (spec::MATRIX, routes)]))
}

/// A held note's sound, the mod wheel sent to its top at a sample, or never.
fn held_with_wheel(instrument: &Instrument, at: Option<usize>) -> Vec<f32> {
    let mut engine = engine_of(instrument);
    engine.schedule(struck(PITCH));
    if let Some(sample) = at {
        let mut wheel = struck(MOD_WHEEL);
        wheel.kind = CONTROL;
        wheel.sample = sample as i64;
        wheel.velocity = MAX_CC_VALUE;
        engine.schedule(wheel);
    }
    rendered(&mut engine, (HELD_CHUNKS * CHUNK) as i64).0
}

/// The mod wheel moved at once from its bottom to its top on a held note glides the level it moves, inside a chunk:
/// the sound turns no sharper than a twentieth of what a step from the old level to the new makes there, and it
/// settles at the level the wheel at its top plays.
fn the_mod_wheel_moved_on_a_held_note_glides_without_a_step() {
    let wheel_source = "cc1";
    let wheel = sine_moved_by(wheel_source);
    let moved = held_with_wheel(&wheel, Some(MOVED_AT));
    let (still, top) = (held_with_wheel(&wheel, None), held_with_wheel(&wheel, Some(0)));
    let stepped: Vec<f32> = still[..MOVED_AT].iter().chain(&top[MOVED_AT..]).copied().collect();
    let around = MOVED_AT - BEFORE_MOVE..MOVED_AT + AFTER_MOVE;
    let (glided, step) = (sharpest_turn(&moved[around.clone()]), sharpest_turn(&stepped[around]));
    assert!(glided < GLIDE_UNDER_STEP * step, "{glided} against a step's {step}");
    let end = moved.len() - AFTER_MOVE..moved.len();
    let (settled, at_top) = (energy_of(&moved[end.clone()]), energy_of(&top[end]));
    assert!((settled / at_top - 1.0).abs() < SETTLED_WITHIN, "{settled} against {at_top}");
}

/// Asserts that a sound a mark moves turns no sharper there than the sound before the move and the sound after it do
/// alone, where a step from the one to the other would.
fn assert_glides(moved: &[f32], [before, after]: [&[f32]; PAIR]) {
    let turn =
        |samples: &[f32]| sharpest_turn(&samples[MOVED_AT - BEFORE_MOVE..MOVED_AT + AFTER_MOVE]);
    let stepped: Vec<f32> = before[..MOVED_AT].iter().chain(&after[MOVED_AT..]).copied().collect();
    let most = MARK_AGAINST_NOTES * turn(before).max(turn(after));
    assert!(turn(moved) < most, "{} against {most}", turn(moved));
    assert!(turn(&stepped) > most, "a step is told apart: {} against {most}", turn(&stepped));
}

/// Two notes of one pitch on a one-voice sine whose level Accent doubles, the second struck as the first ends and so in
/// its sounding voice, each accented or not.
fn struck_twice(accented: [bool; PAIR]) -> Vec<f32> {
    let mut engine = engine_of(&sine_moved_by(source_word(Source::Accent)));
    let mut let_go = struck(PITCH);
    let_go.kind = NOTE_OFF;
    let_go.sample = MOVED_AT as i64;
    engine.schedule(let_go);
    for (accent, sample) in accented.into_iter().zip([0, MOVED_AT as i64]) {
        let mut note = struck(PITCH);
        note.sample = sample;
        note.details = NoteMarks { accent, ..NoteMarks::default() }.into();
        engine.schedule(note);
    }
    rendered(&mut engine, (HELD_CHUNKS * CHUNK) as i64).0
}

/// An accented note struck in a voice that sounds an unaccented one, and an unaccented one after an accented, glides
/// what its Accent moves: the sound turns no sharper than two notes alike do.
fn an_accent_that_comes_or_goes_in_a_sounding_voice_glides_without_a_step() {
    for second in [true, false] {
        let moved = struck_twice([!second, second]);
        let (before, after) = (struck_twice([!second; PAIR]), struck_twice([second; PAIR]));
        assert_glides(&moved, [&before, &after]);
    }
}

/// A sine held through a filter the notes share, and a second struck over it too softly to hear, one of the two
/// accented or neither, on a route from Accent to the Cutoff.
fn struck_over(accented: [bool; PAIR]) -> Vec<f32> {
    let filter = sound(&[(spec::TYPE, text(spec::LADDER)), (spec::CUTOFF, whole(LOW_CUTOFF))]);
    let from_accent = route(source_word(Source::Accent), spec::CUTOFF, OPENING);
    let mut engine = engine_of(&instrument(sound(&[
        (OSCILLATORS, one_sine()),
        (SoundWords::FILTER, filter),
        (spec::FILTER_SHARING, text(FilterSharingWords::SHARED)),
        (spec::VOICES, whole(TWO_VOICES)),
        (spec::MATRIX, list(vec![from_accent])),
    ])));
    let heard = struck(PITCH);
    let over = EngineEvent { sample: MOVED_AT as i64, velocity: UNHEARD, ..struck(PITCH) };
    for (note, accent) in [heard, over].into_iter().zip(accented) {
        let details = NoteMarks { accent, ..NoteMarks::default() }.into();
        engine.schedule(EngineEvent { details, ..note });
    }
    rendered(&mut engine, (HELD_CHUNKS * CHUNK) as i64).0
}

/// An accented note over one that rings through the filter they share, and an unaccented one after an accented, glides
/// the filter from where the first left it: the sound turns no sharper than two notes alike do.
fn an_accent_glides_the_filter_the_notes_share() {
    for second in [true, false] {
        let moved = struck_over([!second, second]);
        let (before, after) = (struck_over([!second; PAIR]), struck_over([second; PAIR]));
        assert_glides(&moved, [&before, &after]);
    }
}

/// An instrument's Volume turned from its top to its bottom, and its Pan from its left end to its right, while a note
/// sounds glide: the left side turns no sharper across the edit than either sound alone does, where a step from the old
/// level to the new would click.
fn an_instruments_volume_and_pan_edited_on_a_held_note_glide_without_a_click() {
    let (highest, left_end) = (100, 0);
    let at_volume = |percent: i128| {
        instrument(sound(&[(OSCILLATORS, one_sine()), (spec::VOLUME, whole(percent))]))
    };
    let at_pan = |percent: i64| {
        let mut panned = at_volume(highest);
        panned.set(&PAN, Some(percent)).expect("a pan it takes");
        panned
    };
    let edits = [
        ("Volume", at_volume(highest), at_volume(0)),
        ("Pan", at_pan(left_end), at_pan(RIGHTMOST_PAN)),
    ];
    for (setting, before, after) in edits {
        let turns = turns_of_edit(&before, &after);
        assert!(
            turns.can_click(),
            "a step of {setting} would click: {} in {}",
            turns.cut,
            turns.alone
        );
        let (across, alone) = (turns.across, turns.alone);
        assert!(!turns.is_unglided(), "{setting}: {across} against {alone} alone");
    }
}

/// What is wrong with an edit of a setting on a held note, from the lowest of its range to the highest, named by its
/// part, type and setting: a click, where a cut from the old sound to the new would click; None for a setting that is
/// not a number, or whose edit glides.
fn unglided_edit(part: &'static str, part_type: &str, setting: &str) -> Option<String> {
    let tried = TriedRow::of(part, part_type, setting)?.ok()?;
    let (lowest, highest) = tried.row.facts.range?;
    let (before, after) = (
        tried.with_value(&PlainValue::Whole(lowest))?,
        tried.with_value(&PlainValue::Whole(highest))?,
    );
    let turns = turns_of_edit(&before, &after);
    turns.is_unglided().then(|| {
        format!("{part} {part_type} {setting}: {} against {} alone", turns.across, turns.alone)
    })
}

/// Every setting of a number of a type of part, edited on a held note from the lowest of its range to the highest,
/// glides there: the note turns no sharper across the edit than CLICK_MARGIN times either sound alone, or a thousandth
/// of what a cut from the old sound to the new makes, where a cut clicks.
fn every_setting_edited_on_a_held_note_glides_without_a_click(tried: &TriedType) {
    let failures = tried.problems(unglided_edit);
    assert!(failures.is_empty(), "{} edits: {failures:#?}", failures.len());
}

/// An instrument playing Basic's one sine in place of its own oscillators, which hides no step under its overtones.
fn playing_a_sine(instrument: &Instrument) -> Instrument {
    let mut synth = Sound::of(instrument).synth().clone();
    synth.set_part(OSCILLATORS, one_sine());
    with_sound(instrument, &synth.to_data())
}

/// Every filter's Drive and Filter FM, walked from the registry, edited on a held low sine from none to a tenth, which
/// adds too few overtones to hide a step, glide there.
fn a_filters_drive_and_fm_edited_on_a_held_sine_glide_without_a_click() {
    let (none, a_tenth) = (0, 10);
    let is_pushed = |setting: &&str| [spec::DRIVE, spec::FILTER_FM].contains(setting);
    let pushed_of = |(filter, _): (&'static str, &'static str)| {
        tried_settings(SoundWords::FILTER, filter)
            .into_iter()
            .filter(is_pushed)
            .map(move |setting| (filter, setting))
    };
    for (filter, setting) in offered_types(SoundWords::FILTER).into_iter().flat_map(pushed_of) {
        let tried = TriedRow::of(SoundWords::FILTER, filter, setting)
            .expect("a filter's object")
            .expect("a row the page shows");
        let at = |percent: i64| {
            let set = tried.with_value(&PlainValue::Whole(percent)).expect("a percent it takes");
            playing_a_sine(&set)
        };
        let turns = turns_of_edit(&at(none), &at(a_tenth));
        let (across, alone) = (turns.across, turns.alone);
        assert!(turns.can_click(), "{filter} {setting}: a cut {} in {alone}", turns.cut);
        assert!(!turns.is_unglided(), "{filter} {setting}: {across} against {alone} alone");
    }
}
