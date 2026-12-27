// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A repeated note sounds for its full length: a note ends where the same pitch starts again, so that its end never
//! stops the note after it, under a groove, with a long Gate, strummed, handed over by a Hocket, from one repeat of a
//! clip to the next and from one scene to the next, the same in playing as in the MIDI file.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::song_events::ticks;
use llamatron_exporters::midi::SongFileKind;
use llamatron_importers::reading::{read_midi, PartNote};
use llamatron_math::Rational;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::file::constants::file_format::{PatternRowWords, SetSectionWords};
use llamatron_model::objects::choices::guitar::StrumDirection;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::accompaniment::DIRECTION;
use llamatron_model::objects::generators::constants::generators::{ACCOMPANIMENT, HOCKET};
use llamatron_model::objects::generators::hocket::SOURCE;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::{self, Pattern};
use llamatron_model::objects::scene;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::{self, NewTrack};
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::timeline::song_timeline;
use llamatron_tests::accompaniments::strum;
use llamatron_tests::scenarios::{
    list_generator, midi_device, pattern_of, rendered, song_of_pattern,
};
use llamatron_tests::{exported_track_id, test_names, track_id};

use super::midi_file;

const EIGHTH: (i128, i128) = (1, 8);
const QUARTER: (i128, i128) = (1, 4);
const HALF: (i128, i128) = (1, 2);
/// A groove that plays every second 1/8 step late.
const SWING: &str = "8th swing 66";
const LONG_GATE: Rational = Rational::from_lowest_terms(1, 2);
const EIGHTH_GATE: Rational = Rational::from_lowest_terms(1, 8);
/// The scale's root, C, and the third above it.
const ROOT: i64 = 1;
const THIRD: i64 = 3;
const TRIAD: i64 = 3;
/// How many repeated notes a tests' pattern holds, and how often its clip or its scene plays.
const REPEATED_NOTES: usize = 8;
const TIMES: usize = 2;
/// A note and the one after it.
const PAIR: usize = 2;
/// The slowest strum's milliseconds from one string to the next, and a step shorter than the strum of a triad.
const SLOWEST_STRUM: i64 = 60;
const SHORT_STEP: (i128, i128) = (1, 32);
/// The channel the song's MIDI instruments play on.
const CHANNEL: i64 = 1;

/// A note as it sounds: its pitch, when it starts and when it is ended.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
struct HeardNote {
    start: Rational,
    pitch: i64,
    end: Rational,
}

fn length(parts: (i128, i128)) -> Rational {
    Rational::new(parts.0, parts.1)
}

/// A song playing a pattern once on the lead, on a MIDI instrument.
fn song_playing(pattern: Pattern) -> Setlist {
    let instrument = Instrument::through_port(test_names::LEAD, CHANNEL).expect("an instrument");
    song_of_pattern(pattern, TrackType::Normal, instrument)
}

/// A pattern of 1/8 steps, each its degree or nothing.
fn eighths(degrees: &[Option<i64>]) -> Pattern {
    let mut pattern = pattern_of(degrees, &[]);
    pattern.set(&pattern::STEP_SIZE, Some(length(EIGHTH))).expect("the step size");
    pattern
}

/// Eight 1/8 steps of the same C.
fn repeated_root() -> Pattern {
    eighths(&[Some(ROOT); REPEATED_NOTES])
}

/// A bar of 1/8 steps with C on steps 1 and 3, each with Gate 1/2.
fn two_long_roots() -> Pattern {
    let mut pattern = eighths(&[Some(ROOT), None, Some(ROOT), None, None, None, None, None]);
    let steps_with_notes = [0, 2];
    for step in steps_with_notes {
        set_step(&mut pattern, PatternRowWords::GATE, step, Data::fraction(LONG_GATE));
    }
    pattern
}

fn set_step(pattern: &mut Pattern, row: &str, step: usize, value: Data) {
    pattern.set_value(row, step, Some(value)).expect("a value the row takes");
}

/// The song with its Groove set to the swing.
fn swung(mut set: Setlist) -> Setlist {
    let song = set.song_mut(spec::SONG).expect("the song");
    song.set(&song::GROOVE, Some(SWING.to_string())).expect("the groove");
    set
}

/// What a track of the song sounds as it plays, each note's end ending every note of its pitch that sounds, as an
/// instrument hears it.
fn heard(set: &Setlist, track: &str) -> Vec<HeardNote> {
    let grid = rendered(set);
    let track = exported_track_id(&grid, track);
    let mut sounding: Vec<HeardNote> = Vec::new();
    let mut ended = Vec::new();
    for event in song_timeline(&grid, &[(track, midi_device())]).expect("the timeline") {
        if event.kind == i64::from(NOTE_ON) {
            let (start, pitch) = (event.whole, event.number);
            sounding.push(HeardNote { start, pitch, end: start });
        } else if event.kind == i64::from(NOTE_OFF) {
            let of_pitch = |note: &mut HeardNote| note.pitch == event.number;
            let ending = sounding.extract_if(.., of_pitch);
            ended.extend(ending.map(|note| HeardNote { end: event.whole, ..note }));
        }
    }
    assert!(sounding.is_empty(), "every note is ended: {sounding:?}");
    in_time_order(ended)
}

/// The notes of a MIDI file's one track, read back, each end taken as that of the earliest note of its pitch still
/// sounding, so that a file that starts a note before the one before it is ended reads as two that overlap.
fn read_back(file: &[u8]) -> Vec<HeardNote> {
    let contents = read_midi(file).expect("the file reads back");
    let notes = &contents.parts[0].notes;
    let heard_note =
        |note: &PartNote| HeardNote { start: note.start, pitch: note.pitch, end: note.end };
    in_time_order(notes.iter().map(heard_note).collect())
}

/// How many times a MIDI file ends a note of a pitch and then, at the same tick, starts the next.
fn ends_written_before_starts(file: &[u8], pitch: i64) -> usize {
    let pitch = pitch as u8;
    let no_wait = 0;
    let ends_then_starts = |bytes: &&[u8]| {
        matches!(bytes, [ended, _velocity, wait, NOTE_ON, started]
            if *ended == pitch && *wait == no_wait && *started == pitch)
    };
    let end_wait_and_start = 5;
    file.windows(end_wait_and_start).filter(ends_then_starts).count()
}

fn in_time_order(mut notes: Vec<HeardNote>) -> Vec<HeardNote> {
    notes.sort_by_key(|note| (note.start, note.pitch));
    notes
}

/// Every C of the swung pattern sounds an eighth, or until the next C starts where that comes first, over a number of
/// notes.
fn assert_each_sounds_until_the_next(notes: &[HeardNote], count: usize) {
    assert_eq!(notes.len(), count, "every C sounds");
    for pair in notes.windows(PAIR) {
        let own_end = pair[0].start + length(EIGHTH);
        assert_eq!(pair[0].end, own_end.min(pair[1].start), "{pair:?}");
    }
    let cut_short = notes.windows(PAIR).filter(|pair| pair[0].end == pair[1].start).count();
    assert!(cut_short > 0, "the swing makes a C reach the next: {notes:?}");
}

#[test]
fn a_repeated_note_under_a_groove_is_never_ended_by_the_one_before_it() {
    let set = swung(song_playing(repeated_root()));
    assert_each_sounds_until_the_next(&heard(&set, test_names::LEAD), REPEATED_NOTES);
}

#[test]
fn a_repeated_note_is_never_ended_by_a_long_gate_before_it() {
    let notes = heard(&song_playing(two_long_roots()), test_names::LEAD);
    let second_starts = length(QUARTER);
    let bounds: Vec<(Rational, Rational)> =
        notes.iter().map(|note| (note.start, note.end)).collect();
    let expected = [(Rational::ZERO, second_starts), (second_starts, second_starts + length(HALF))];
    assert_eq!(bounds, expected, "the first ends where the second starts, which sounds 1/2");
}

#[test]
fn a_repeated_note_sounds_in_full_from_one_repeat_of_a_clip_to_the_next() {
    let mut set = swung(song_playing(repeated_root()));
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let clip = song.scene_mut(0).and_then(|scene| scene.clip_slot_mut(lead)).expect("the clip");
    clip.set_repeat(Some(TIMES as i64)).expect("a repeat");
    assert_each_sounds_until_the_next(&heard(&set, test_names::LEAD), TIMES * REPEATED_NOTES);
}

#[test]
fn a_repeated_note_sounds_in_full_from_one_scene_to_the_next() {
    let mut set = swung(song_playing(repeated_root()));
    let song = set.song_mut(spec::SONG).expect("the song");
    let first = song.scene_mut(0).expect("the scene");
    first.set(&scene::REPEAT, Some(TIMES as i64)).expect("a repeat");
    assert_each_sounds_until_the_next(&heard(&set, test_names::LEAD), TIMES * REPEATED_NOTES);
}

/// Two chords of the same notes, the second starting while the first is still being strummed, with a Gate as long as
/// both.
#[test]
fn a_strummed_chord_played_again_sounds_in_full() {
    let mut chords = eighths(&[Some(ROOT), Some(ROOT), None, None, None, None, None, None]);
    let step_size = length(SHORT_STEP);
    chords.set(&pattern::STEP_SIZE, Some(step_size)).expect("the step size");
    let steps_with_chords = [0, 1];
    for step in steps_with_chords {
        set_step(&mut chords, PatternRowWords::CHORD, step, Data::whole(TRIAD));
        set_step(&mut chords, PatternRowWords::GATE, step, Data::fraction(EIGHTH_GATE));
    }
    let mut set = song_playing(chords);
    let mut downward = strum(SLOWEST_STRUM);
    downward.set(&DIRECTION, Some(StrumDirection::Down)).expect("both strummed down");
    list_generator(&mut set, test_names::LEAD, ACCOMPANIMENT, downward);
    let notes = heard(&set, test_names::LEAD);
    assert_eq!(notes.len(), TIMES * TRIAD as usize, "every note of both chords sounds: {notes:?}");
    let second_chord_ends = step_size + length(EIGHTH);
    for (place, note) in notes.iter().enumerate() {
        let next = notes[place + 1..].iter().find(|later| later.pitch == note.pitch);
        let ends = next.map_or(second_chord_ends, |next| next.start);
        assert_eq!(note.end, ends, "it ends where its pitch starts again, or with its Gate");
    }
}

/// A Hocket hands the keys a C of a quarter where their own pattern plays a C of an eighth: one C sounds, the longer,
/// and the third after it.
#[test]
fn of_two_notes_of_a_pitch_starting_together_the_longer_sounds() {
    let mut set = song_playing(pattern_of(&[Some(ROOT), Some(THIRD)], &[]));
    let mut own = pattern_of(&[Some(ROOT), None], &[]);
    set_step(&mut own, PatternRowWords::GATE, 0, Data::fraction(EIGHTH_GATE));
    set.add_item(SetSectionWords::PATTERNS, test_names::KEYS, Item::Pattern(own))
        .expect("the keys' pattern");
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let instrument = Instrument::through_port(test_names::KEYS, CHANNEL).expect("an instrument");
    let keys = NewTrack { name: test_names::KEYS, place: None, kind: TrackType::Normal };
    song.add_track(&keys, instrument);
    let keys = track_id(song, test_names::KEYS);
    let mut clip = ClipSlot::playing(test_names::KEYS).expect("a clip plays the pattern");
    clip.set_repeat(Some(1)).expect("played once");
    song.replace_or_add_clip(0, keys, clip);
    let mut hocket = GeneratorSettings::of_kind(HOCKET).expect("a Hocket");
    hocket.set(&SOURCE, Some(lead)).expect("the lead as its source");
    list_generator(&mut set, test_names::KEYS, HOCKET, hocket);
    let bounds: Vec<(Rational, Rational)> =
        heard(&set, test_names::KEYS).iter().map(|note| (note.start, note.end)).collect();
    let quarter = length(QUARTER);
    assert_eq!(bounds, [(Rational::ZERO, quarter), (quarter, quarter + quarter)]);
}

#[test]
fn the_midi_file_holds_each_repeated_note_as_it_sounds() {
    for pattern in [repeated_root(), two_long_roots()] {
        let set = swung(song_playing(pattern));
        let file = midi_file(&set, SongFileKind::Plain);
        let written = read_back(&file);
        let overlapping: Vec<&[HeardNote]> =
            written.windows(PAIR).filter(|pair| pair[0].end > pair[1].start).collect();
        assert!(overlapping.is_empty(), "a C starts before the last is ended: {overlapping:?}");
        let meeting = written.windows(PAIR).filter(|pair| pair[0].end == pair[1].start).count();
        assert!(meeting > 0, "a C is ended where the next starts: {written:?}");
        assert_eq!(ends_written_before_starts(&file, written[0].pitch), meeting);
        let in_ticks = |notes: &[HeardNote]| -> Vec<(i128, i64, i128)> {
            notes.iter().map(|note| (ticks(note.start), note.pitch, ticks(note.end))).collect()
        };
        assert_eq!(in_ticks(&written), in_ticks(&heard(&set, test_names::LEAD)));
    }
}

#[test]
fn a_repeated_note_with_no_groove_and_no_long_gate_sounds_its_step() {
    let notes = heard(&song_playing(repeated_root()), test_names::LEAD);
    let bounds: Vec<(Rational, Rational)> =
        notes.iter().map(|note| (note.start, note.end)).collect();
    let step = |count: usize| length(EIGHTH) * Rational::whole(count as i128);
    let expected: Vec<(Rational, Rational)> =
        (0..REPEATED_NOTES).map(|count| (step(count), step(count + 1))).collect();
    assert_eq!(bounds, expected);
}
