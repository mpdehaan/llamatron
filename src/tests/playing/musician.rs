// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a Musician plays, in the notes heard: at its defaults the pattern as it is written, no note moved into an
//! instrument's range, and on any sound but drums the chords of the track Chords from names.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::timing::{timed_events, NoteEvent};
use llamatron_exporters::midi::SongFileKind;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::choices::musician::PlayingRange;
use llamatron_model::objects::generators::constants::generators::MUSICIAN;
use llamatron_model::objects::generators::musician::RANGE;
use llamatron_model::objects::generators::{GeneratorSettings, CHORDS_FROM};
use llamatron_model::objects::instrument::sound_ranges::sound_range;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_tests::scenarios::{
    add_playing_track, first_clip, list_generator, pattern_of, song_of_pattern,
};
use llamatron_tests::test_names::{GUIDE, KIT, LEAD};

use super::midi_file;

/// A General MIDI fingered bass, whose range ends well under the notes the tests write for it, and a flute.
const BASS: i64 = 34;
pub(super) const FLUTE: i64 = 74;
/// The melody's degrees and octave; and a degree and octave some octaves over the bass's highest note.
const MELODY: [i64; BEATS] = [1, 3, 5, 2];
const MELODY_OCTAVE: i64 = 4;
const FIFTH: i64 = 5;
const HIGH_OCTAVE: i64 = 6;
const OCTAVES_ABOVE: i64 = 2;
/// A part written over chord I, its root and third, and the same part over chord IV.
const ON_CHORD_I: [i64; 2] = [1, 3];
const ON_CHORD_IV: [i64; 2] = [4, 6];
/// The key a drum pattern strikes, a kick.
const KICK: &str = "C";
const KICK_OCTAVE: i64 = 2;
/// The beats of a bar, the degree of the chord the guide track plays, and the notes of it.
const BEATS: usize = 4;
const FOURTH: i64 = 4;
const TRIAD: i64 = 3;

/// A Musician at its defaults.
pub(super) fn musician() -> GeneratorSettings {
    GeneratorSettings::of_kind(MUSICIAN).expect("a Musician")
}

/// A pattern of quarter notes on degrees in an octave.
fn quarters(degrees: &[i64], octave: i64) -> Pattern {
    let played: Vec<Option<i64>> = degrees.iter().map(|degree| Some(*degree)).collect();
    let mut pattern = pattern_of(&played, &[]);
    for step in 0..degrees.len() {
        pattern
            .set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(octave)))
            .expect("the octave");
    }
    pattern
}

/// The length of a quarter note, a beat of the scenario's bars.
fn quarter() -> Rational {
    Rational::new(1, BEATS as i128)
}

/// A drum pattern of a kick on each beat of a bar, the second softer than the rest.
fn kicks() -> Pattern {
    let (softer, velocity) = (1, 70);
    let mut pattern =
        Pattern::blank(BEATS as i64, None, TrackType::Drum, quarter()).expect("a drum pattern");
    for step in 0..BEATS {
        pattern.set_value(PatternRowWords::DEGREE, step, Some(Data::text(KICK))).expect("the kick");
        pattern
            .set_value(PatternRowWords::OCTAVE, step, Some(Data::whole(KICK_OCTAVE)))
            .expect("the octave");
    }
    let velocity = Some(Data::whole(velocity));
    pattern.set_value(PatternRowWords::VELOCITY, softer, velocity).expect("a softer kick");
    pattern
}

/// A song of a pattern on a General MIDI sound.
pub(super) fn song_on(sound: i64, pattern: Pattern) -> Setlist {
    let instrument = Instrument::general_midi(Some(sound)).expect("the sound");
    song_of_pattern(pattern, TrackType::Normal, instrument)
}

/// A song of the drum pattern on the drum kit.
fn song_of_kicks() -> Setlist {
    song_of_pattern(kicks(), TrackType::Drum, Instrument::general_midi(None).expect("the kit"))
}

/// A song with the lead's clip played through a Musician.
pub(super) fn played_by(mut set: Setlist, musician: GeneratorSettings) -> Setlist {
    list_generator(&mut set, LEAD, MUSICIAN, musician);
    set
}

/// The notes the lead's clip sounds.
pub(super) fn heard(set: &Setlist) -> Vec<NoteEvent> {
    timed_events(&first_clip(set, LEAD)).expect("the clip's notes").0
}

/// The pitches the lead's clip sounds, in order.
fn pitches(set: &Setlist) -> Vec<i64> {
    heard(set).iter().map(|note| note.midi_number).collect()
}

/// The song's lead played by a Musician at its defaults but for its Chords from, a guide track that plays one chord on
/// every beat of the bar.
fn following_the_guide(mut set: Setlist) -> Setlist {
    let mut chords = quarters(&[FOURTH; BEATS], MELODY_OCTAVE);
    for step in 0..BEATS {
        chords.set_value(PatternRowWords::CHORD, step, Some(Data::whole(TRIAD))).expect("a chord");
    }
    let guide = add_playing_track(&mut set, GUIDE, chords);
    let mut follower = musician();
    follower.set(&CHORDS_FROM, Some(guide)).expect("the guide track");
    played_by(set, follower)
}

#[test]
fn a_musician_at_its_defaults_leaves_a_melody_and_a_drum_part_as_they_are_written() {
    let melody = song_on(FLUTE, quarters(&MELODY, MELODY_OCTAVE));
    for (part, written) in [(LEAD, melody), (KIT, song_of_kicks())] {
        let played = played_by(written.clone(), musician());
        for kind in [SongFileKind::Plain, SongFileKind::GeneralMidi] {
            assert_eq!(midi_file(&played, kind), midi_file(&written, kind), "{part}");
        }
    }
}

#[test]
fn a_musician_moves_no_note_into_its_instruments_range() {
    let set = song_on(BASS, quarters(&[FIFTH], HIGH_OCTAVE));
    let written = pitches(&set);
    let highest = *sound_range(BASS).expect("a bass's range").end();
    assert_eq!(written, [highest + OCTAVES_ABOVE * HALF_STEPS_PER_OCTAVE]);
    assert_eq!(pitches(&played_by(set.clone(), musician())), written);
    for (range, moved) in
        [(PlayingRange::Low, -HALF_STEPS_PER_OCTAVE), (PlayingRange::High, HALF_STEPS_PER_OCTAVE)]
    {
        let mut mover = musician();
        mover.set(&RANGE, Some(range)).expect("a range");
        assert_eq!(pitches(&played_by(set.clone(), mover)), [written[0] + moved], "{range:?}");
    }
}

#[test]
fn a_musician_on_any_sound_follows_the_chords_of_the_track_it_names() {
    for sound in [BASS, FLUTE] {
        let written = song_on(sound, quarters(&ON_CHORD_I, MELODY_OCTAVE));
        let on_the_fourth = song_on(sound, quarters(&ON_CHORD_IV, MELODY_OCTAVE));
        assert_eq!(pitches(&following_the_guide(written)), pitches(&on_the_fourth), "{sound}");
    }
}

#[test]
fn a_musician_on_a_drum_track_follows_no_chords_and_moves_no_octave() {
    let written = pitches(&song_of_kicks());
    assert_eq!(pitches(&following_the_guide(song_of_kicks())), written);
    let mut lower = musician();
    lower.set(&RANGE, Some(PlayingRange::Low)).expect("a range");
    assert_eq!(pitches(&played_by(song_of_kicks(), lower)), written);
}
