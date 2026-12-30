// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Import MIDI of a damaged file: a time signature or a tempo no music has is passed over and the rest imported, and a
//! file whose times cannot be read is refused, saying why; and of a sound one, all of it: a bar that no whole number of
//! steps fills is imported to its end, a controller between two steps moves no note, and a track's name and the file's are
//! taken as a name typed is.

use std::path::{Path, PathBuf};

use llamatron_document::Document;
use llamatron_midi::{midi_file, CONTROL_CHANGE, NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::input::key::Key;
use llamatron_strings::errors::{
    ERR_MIDI_LENGTH_TOO_LONG, ERR_MIDI_NO_TICKS, ERR_MIDI_TIMED_IN_FRAMES, ERR_MIDI_TOO_MANY_BARS,
};
use llamatron_strings::importing::{
    MSG_IMPORTED_TITLE, MSG_IMPORT_LONGEST, MSG_IMPORT_SONG_NAME, MSG_IMPORT_TITLE,
};

use super::import_midi::{move_to_field, STEP_UP};
use super::set_page::saved_path;
use crate::testing::constants::{INVISIBLE_TEXT, NEW_SONG, VISIBLE_TEXT};
use crate::testing::UiDescriptionReader;
use crate::window::tests::choose;

/// The header's ticks of a beat in most of these files, and a note's pitch and loudness.
const TICKS: u16 = 4;
const PITCH: u8 = 60;
const LOUDNESS: u8 = 100;
/// The controller a mod wheel sends.
const MOD_WHEEL: u8 = 1;
/// A header's ticks that say the file is timed in frames, 25 a second of 40 ticks.
const FRAMES: u16 = 0xE728;
/// The longest wait a file can write in the four bytes a length may take, and one written in five.
const LONGEST_WAIT: [u8; 4] = [0xFF, 0xFF, 0xFF, 0x7F];
const FIVE_BYTES: [u8; 5] = [0x81, 0x80, 0x80, 0x80, 0x00];
/// Time signatures as a file writes one, its beats and its unit as a power of two, then the clocks of a metronome's
/// click and the thirty-second notes of a quarter: one of 0 beats, one whose beat is no note there is, and 5/8.
const NO_BEATS: [u8; 4] = [0, 2, 24, 8];
const NO_SUCH_BEAT: [u8; 4] = [4, 200, 24, 8];
const FIVE_EIGHTHS: [u8; 4] = [5, 3, 24, 8];
/// The most keys a test presses to reach the dialog's Import button.
const MOST_PRESSES: usize = 20;

/// A note of a pitch that starts at once and lasts as long as a wait, in the bytes the file writes the wait in.
fn note_at(pitch: u8, wait: &[u8]) -> Vec<u8> {
    [&[0, NOTE_ON, pitch, LOUDNESS], wait, &[NOTE_OFF, pitch, 0]].concat()
}

/// The same note of these files' pitch.
fn note(wait: &[u8]) -> Vec<u8> {
    note_at(PITCH, wait)
}

/// A meta event at once, of a kind, with what it holds.
fn meta(kind: u8, payload: &[u8]) -> Vec<u8> {
    let length = u8::try_from(payload.len()).expect("the event is short");
    [&[0, midi_file::META, kind, length], payload].concat()
}

/// A MIDI file of one track, its header saying the ticks of a beat, written to a file of the test's own.
fn midi_of(name: &str, ticks: u16, events: &[Vec<u8>]) -> PathBuf {
    let track = events.concat();
    let length = u32::try_from(track.len()).expect("the track is short");
    let [format, tracks] = [0u16, 1];
    let bytes = [
        midi_file::HEADER_CHUNK,
        &midi_file::HEADER_LENGTH.to_be_bytes(),
        &format.to_be_bytes(),
        &tracks.to_be_bytes(),
        &ticks.to_be_bytes(),
        midi_file::TRACK_CHUNK,
        &length.to_be_bytes(),
        &track,
    ]
    .concat();
    let file = saved_path(name);
    std::fs::write(&file, bytes).expect("the file writes");
    file
}

/// Import MIDI, a file chosen in its dialog.
pub(super) fn import(file: &Path) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.send(choose(Command::ImportMidi));
    reader.choose_path(file);
    reader
}

/// The one pattern a file of one part and one bar imports as, its Longest pattern a choice longer, so that a bar of
/// short steps is not cut in two.
fn imported_pattern(file: &Path) -> Pattern {
    let mut reader = import(file);
    move_to_field(&mut reader, MSG_IMPORT_LONGEST);
    reader.press(STEP_UP);
    finish_import(&mut reader);
    let document = &reader.window().session.document;
    let [scene] = document.song().scenes() else { panic!("the file is one scene") };
    let [(_, clip)] = scene.clip_slots() else { panic!("the scene plays one clip") };
    let pattern = document.setlist().pattern(&clip.first_pattern_name());
    pattern.expect("the clip's pattern").clone()
}

/// A dialog under a title says some words.
fn assert_says(reader: &UiDescriptionReader, title: &str, words: &str) {
    assert_eq!(reader.subwindow_title(), Some(title), "{:?}", reader.subwindow_rows());
    let lines = [reader.subwindow_rows(), reader.dialog_lines()].concat();
    assert!(lines.iter().any(|line| line.contains(words)), "{lines:?}");
}

/// A time signature of 0 beats, or whose beat is no note there is, and a tempo of 0 are passed over: the dialog opens,
/// and the file plays in common time.
#[test]
fn a_time_signature_or_a_tempo_no_music_has_is_passed_over() {
    let common_time = "4/4";
    let ticks = [TICKS as u8];
    let events = [
        ("no_beats.mid", meta(midi_file::TIME_SIGNATURE, &NO_BEATS)),
        ("no_such_beat.mid", meta(midi_file::TIME_SIGNATURE, &NO_SUCH_BEAT)),
        ("no_tempo.mid", meta(midi_file::SET_TEMPO, &[0; midi_file::SET_TEMPO_LENGTH as usize])),
    ];
    for (name, damaged) in events {
        let reader = import(&midi_of(name, TICKS, &[damaged, note(&ticks)]));
        assert_says(&reader, MSG_IMPORT_TITLE, common_time);
    }
}

/// A file whose header gives a beat no ticks, or times it in frames, one that writes a length in more bytes than MIDI
/// allows, and one that says it lasts millions of bars are refused in the status, each saying why.
#[test]
fn a_file_whose_times_cannot_be_read_is_refused_and_says_why() {
    let short = [TICKS as u8];
    let files = [
        (midi_of("no_ticks.mid", 0, &[note(&short)]), ERR_MIDI_NO_TICKS),
        (midi_of("frames.mid", FRAMES, &[note(&short)]), ERR_MIDI_TIMED_IN_FRAMES),
        (midi_of("five_bytes.mid", TICKS, &[note(&FIVE_BYTES)]), ERR_MIDI_LENGTH_TOO_LONG),
        (midi_of("endless.mid", 1, &[note(&LONGEST_WAIT)]), ERR_MIDI_TOO_MANY_BARS),
    ];
    for (file, why) in files {
        let why = why.split('{').next().expect("a text has a start");
        let reader = import(&file);
        let status = reader.window().session.status();
        assert!(status.is_refusal && status.text.contains(why), "{:?}", status.text);
    }
}

/// The dialog's Import button chosen by the keys, which says what the import made.
fn finish_import(reader: &mut UiDescriptionReader) {
    for _ in 0..MOST_PRESSES {
        reader.press(Key::Down);
    }
    reader.press(Key::Enter);
    assert_eq!(reader.subwindow_title(), Some(MSG_IMPORTED_TITLE));
}

/// A track's name in the file is taken as one typed is: its invisible characters left out, cut to a name's longest, a
/// name written as UTF-8 or as Latin-1 read as it is, and one with marks a file or a path gives a meaning left whole;
/// the set saved and read again holds it.
#[test]
fn a_tracks_name_in_the_file_is_taken_as_one_typed_is() {
    let longest = usize::try_from(MAX_NAME_LENGTH).expect("a name's longest is a count");
    // Longer than a name, and short enough that one byte writes its length.
    let longer = "lead ".repeat(longest / 2);
    let names: Vec<(&[u8], &str)> = vec![
        (INVISIBLE_TEXT.as_bytes(), VISIBLE_TEXT),
        (longer.as_bytes(), longer[..longest].trim()),
        ("caf\u{e9}".as_bytes(), "caf\u{e9}"),
        (b"caf\xe9", "caf\u{e9}"),
        (b"{a}/b; <c> # d", "{a}/b; <c> # d"),
    ];
    for (written, taken) in names {
        let events = [meta(midi_file::TRACK_NAME, written), note(&[TICKS as u8])];
        let mut reader = import(&midi_of("track_name.mid", TICKS, &events));
        finish_import(&mut reader);
        reader.press(Key::Enter);
        assert_eq!(reader.track_names(), [taken], "{written:?}");
        let saved = reader.window().session.document.file_text();
        let opened = Setlist::read_text(&saved).expect("the saved set opens");
        let again = Document::new(opened, None).file_text();
        assert_eq!(again, saved, "{taken} is read back the same");
    }
}

/// The dialog names the song by the file's name cut to a name's longest, which a person sees and can type anew before
/// the import, and the song added has the name typed.
#[test]
fn a_long_file_name_is_shown_cut_to_a_name_and_can_be_typed_anew() {
    let file_name = "a_file_name_longer_than_a_songs_name_is";
    let longest = usize::try_from(MAX_NAME_LENGTH).expect("a name's longest is a count");
    let cut = &file_name[..longest];
    let file = midi_of(&format!("{file_name}.mid"), TICKS, &[note(&[TICKS as u8])]);
    let shown = |reader: &UiDescriptionReader| {
        reader.dialog_field(MSG_IMPORT_SONG_NAME).map(|field| field.value_text.clone())
    };
    let mut as_offered = import(&file);
    assert_eq!(shown(&as_offered).as_deref(), Some(cut), "the name is shown before the import");
    finish_import(&mut as_offered);
    assert_eq!(as_offered.window().session.document.current_song_name(), cut);

    let mut typed_anew = import(&file);
    typed_anew.press(Key::Enter);
    assert_eq!(typed_anew.box_text(), Some(cut), "ENTER opens the name's box on it");
    assert!(typed_anew.type_in_box(NEW_SONG));
    typed_anew.press(Key::Enter);
    assert_eq!(shown(&typed_anew).as_deref(), Some(NEW_SONG));
    finish_import(&mut typed_anew);
    assert_eq!(typed_anew.window().session.document.current_song_name(), NEW_SONG);
}

/// A bar of 5/8 whose notes start on quarters is imported whole: the last note, half a step before the bar's end, is
/// there with the two before it.
#[test]
fn a_bar_no_whole_number_of_steps_fills_is_imported_to_its_end() {
    let notes = 3;
    let quarter = [TICKS as u8];
    let eighth = [TICKS as u8 / 2];
    let signature = meta(midi_file::TIME_SIGNATURE, &FIVE_EIGHTHS);
    let events = [signature, note(&quarter), note_at(PITCH + 1, &quarter), note(&eighth)];
    let pattern = imported_pattern(&midi_of("five_eighths.mid", TICKS, &events));
    assert_eq!(pattern.step_count(), notes, "a step for each note");
}

/// A mod wheel moved between two steps, a sixteenth triplet after a file's sixteenth notes start, leaves every note
/// where the file has it.
#[test]
fn a_controller_between_two_steps_leaves_the_notes_where_they_are() {
    let ticks = 12;
    let (sixteenth, triplet) = (3, 2);
    let (notes, sixteenths) = (4, 16);
    let first = [
        vec![0, NOTE_ON, PITCH, LOUDNESS, triplet, CONTROL_CHANGE, MOD_WHEEL, LOUDNESS],
        vec![sixteenth - triplet, NOTE_OFF, PITCH, 0],
    ];
    let later: Vec<Vec<u8>> =
        (1..notes).map(|above| note_at(PITCH + above, &[sixteenth])).collect();
    let events = [first.to_vec(), later].concat();
    let pattern = imported_pattern(&midi_of("wheel.mid", ticks, &events));
    let steps_of_the_bar = usize::try_from(pattern.step_count()).expect("a bar of steps");
    let written: Vec<usize> = (0..notes).map(|note| usize::from(note) * steps_of_the_bar).collect();
    let starts: Vec<usize> =
        note_steps(&pattern).into_iter().map(|step| step * sixteenths).collect();
    assert_eq!(starts, written);
}
