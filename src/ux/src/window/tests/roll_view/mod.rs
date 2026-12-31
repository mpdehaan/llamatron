// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a pattern's piano roll shows beside its own notes, opened from a clip as a person opens it: the chords under
//! the pattern, the whole pattern drawn small, and the notes of another pattern compared with it.

mod chords;
mod compared;
mod constants;
mod octaves;
mod overview;

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::testing::found::track_named;
use llamatron_document::Document;
use llamatron_drawing::drawn::{DotArea, Primitive, Role};
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::addresses::{ClipRef, GeneratorOwner};
use llamatron_model::file::constants::file_format::{ChordSymbol, PatternRowWords};
use llamatron_model::objects::generators::chords::{
    self as chords_generator, ChordsMode, MSG_CHORDS_FROM_LABEL,
};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::ENABLED;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::MSG_WINDOW_ROLL_TAB;

use self::constants::{BASS, BASS_PATTERNS, CHORDS_PATTERN, CHORUS, PAIR, TUNES, VERSE};
use super::exporting::{empty_folder, export_into, files_in};
use super::test_document;
use crate::testing::constants::{JUMP_KEY, TEST_TRACK};
use crate::testing::roll::UiPatternGridShown;
use crate::testing::{window_on, UiDescriptionReader};
use crate::window::input::{UiClickCount, UiGlassRoom};
use crate::window::tests::roll_and_sound::TALL_ROOM;
use crate::window::tests::ARRANGE_KEY;

/// The tune played in the tests' set's verse, and the chorus's place among its scenes.
const VERSE_TUNE: &str = "verse tune";
const CHORUS_INDEX: usize = 3;
/// The steps of 1/8 in a bar, the length the tests give the patterns of the chords and of the bass.
const BAR_OF_EIGHTHS: usize = 8;
/// The steps of the chords' pattern that start a chord in the tests, the bar's first and its middle.
const FIRST_HALF: usize = 0;
const SECOND_HALF: usize = 4;
/// The triads written there, by their step and their degree of the scale: a bar's two.
const TWO_A_BAR: [(usize, i64); 2] = [(FIRST_HALF, 1), (SECOND_HALF, 4)];
/// A glass wide enough for all of a tune of eight bars of 1/16.
const WIDE_ROOM: UiGlassRoom = UiGlassRoom { columns: 840, ..TALL_ROOM };

/// The reader on the Roll of the pattern a clip of a set plays, opened from the clip in Arrange, the cursor in the
/// drawing.
fn on_clips_roll(document: Document, track: &str, scene: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(window_on(document));
    open_clips_roll(&mut reader, track, scene);
    reader
}

/// From Arrange, the Roll of the pattern a clip plays opened from the clip, the cursor in the drawing.
fn open_clips_roll(reader: &mut UiDescriptionReader, track: &str, scene: &str) {
    reader.click_cell(track, scene, UiClickCount::Single);
    reader.press(JUMP_KEY);
    assert!(reader.is_cursor_in_drawing(), "the pattern opens on its Roll");
}

/// The reader on the tune of a scene of a set, every step and three octaves on screen, the track of chords chosen in
/// Chords from and the cursor in the drawing.
fn on_tune_over_chords(document: Document, scene: &str) -> UiDescriptionReader {
    let mut reader = on_clips_roll(document, TUNES, scene);
    reader.resize_glass(WIDE_ROOM);
    choose_in(&mut reader, MSG_CHORDS_FROM_LABEL, &format!("{TEST_TRACK} ({scene})"));
    reader.click(MSG_WINDOW_ROLL_TAB, UiClickCount::Single);
    reader
}

/// The reader on the tune of the tests' chorus over its chords.
fn on_chorus_tune() -> UiDescriptionReader {
    on_tune_over_chords(test_document(), CHORUS)
}

/// The name of a row's note without its octave.
fn note_name(row: &str) -> &str {
    row.trim_end_matches(|c: char| c.is_ascii_digit() || c == '-')
}

/// The piano roll the page shows.
fn roll(reader: &UiDescriptionReader) -> UiPatternGridShown<'_> {
    reader.pattern_grid()
}

/// A click on a field over the Roll, which opens its list, and one on a choice of the list.
fn choose_in(reader: &mut UiDescriptionReader, field: &str, choice: &str) {
    reader.click(field, UiClickCount::Single);
    reader.click_subwindow_row(choice);
}

/// The set and its song as an export reads them, and the bytes of the song's MIDI file as Export writes it into a
/// folder of a test's own.
fn exported(reader: &mut UiDescriptionReader, test: &str) -> Vec<Vec<u8>> {
    let folder = empty_folder(test, ExportKind::GeneralMidi);
    export_into(reader, ExportKind::GeneralMidi, &folder);
    let names = files_in(&folder);
    assert!(!names.is_empty(), "the export writes files");
    names.iter().map(|name| std::fs::read(folder.join(name)).expect("a file")).collect()
}

/// A chord written in a pattern: its step, the degree of the scale it is on, and its symbol.
type UiWrittenChord = (usize, i64, &'static str);

/// The pattern made one bar long and its notes replaced by chords.
fn write_chords(pattern: &mut Pattern, chords: &[UiWrittenChord]) -> Result<(), Refused> {
    pattern.set_steps(BAR_OF_EIGHTHS as i128)?;
    for step in 0..pattern.step_count() as usize {
        pattern.clear_sound(step)?;
    }
    for (step, degree, symbol) in chords {
        pattern.set_value(PatternRowWords::DEGREE, *step, Some(Data::whole(*degree)))?;
        pattern.set_value(PatternRowWords::CHORD, *step, Some(Data::text(symbol)))?;
    }
    Ok(())
}

/// The chord of three notes of the scale on a step's degree.
const DIATONIC_TRIAD: &str = ChordSymbol::SCALE_TRIAD;

/// The tests' set, its chords' track in the chorus playing two chords a bar.
fn set_of_written_chords() -> Document {
    set_with_triads(&TWO_A_BAR)
}

/// The tests' set, its chords' track in the chorus playing triads each on a step and a degree of the scale.
fn set_with_triads(triads: &[(usize, i64)]) -> Document {
    let chord = |(step, degree): &(usize, i64)| (*step, *degree, DIATONIC_TRIAD);
    set_with_chords(&triads.iter().map(chord).collect::<Vec<_>>())
}

/// The tests' set, its chords' track in the chorus playing a pattern of one bar of some chords.
fn set_with_chords(chords: &[UiWrittenChord]) -> Document {
    let mut document = test_document();
    let written = document.change_pattern(CHORDS_PATTERN, |pattern| write_chords(pattern, chords));
    written.expect("the chords are written");
    document.record_edit();
    document
}

/// The tests' set, the patterns its bass plays in the verse and the chorus cut to their first bar.
fn set_with_bass_of_a_bar() -> Document {
    let mut document = test_document();
    for pattern in BASS_PATTERNS {
        let cut = document.change_pattern(pattern, |bass| {
            bass.set_steps(BAR_OF_EIGHTHS as i128)?;
            Ok::<_, Refused>(())
        });
        cut.expect("the pattern has a bar");
    }
    document.record_edit();
    document
}

/// The Chords generator of the chords' clip in the chorus turned on to build chords, and its Arpeggiator to play them a
/// note at a time.
fn turn_on_auto_chord_and_arp(document: &mut Document) {
    let track = track_named(document.song(), TEST_TRACK).expect("the track");
    let holder = GeneratorOwner::Clip(ClipRef { scene: CHORUS_INDEX, track });
    let written = document.change_whole_set(|scope, _| {
        for kind in [generators::CHORDS, generators::ARP] {
            let generator = GeneratorAddress { holder: holder.clone(), kind };
            generator.change_in(scope, |settings| settings.set(&ENABLED, Some(true)))?;
        }
        let chords = GeneratorAddress { holder, kind: generators::CHORDS };
        let mode = Some(ChordsMode::AutoChord);
        chords.change_in(scope, |settings| settings.set(&chords_generator::MODE, mode))
    });
    written.expect("the clip's generators are on");
    document.record_edit();
}
