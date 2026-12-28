// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An Accompaniment in guitar mode on a Guitar track: each string it strums is played at the string and fret its
//! fretting hand chose, in its own Tuning, Position and Capo whatever the Guitar's Fingering column says, two notes of
//! one strum never on one string, its Mute stroke reaches the Guitar palm-muted, dark soon after the attack, and its
//! Squeal stroke reaches it marked Squeal, two octaves above the place it is played at.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::constants::units::PAIR;
use llamatron_midi::NOTE_ON;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::generators::{accompaniment, GeneratorSettings, ENABLED};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_playback::constants::spec;
use llamatron_playback::realtime::timeline::{song_timeline, TimelineEvent};
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::synth::note_details::{LanePlace, NoteStyle};
use llamatron_synthesis::synth::oscillators::guitar::constants::{NAME, PALM_MUTE_DEPTH, POSITION};
use llamatron_synthesis::synth::oscillators::guitar::fingering::{OpenTuning, MOST_STRINGS};
use llamatron_synthesis::synth::oscillators::guitar::{
    squeal_semitones, GuitarTechnique, TechniqueSlots, PALM_MUTE,
};
use llamatron_tests::exported_sound::exported_set;
use llamatron_tests::scenarios::{midi_device, pattern_of, rendered, song_of_pattern};
use llamatron_tests::sounds::{built_in, settings};
use llamatron_tests::{exported_track_id, test_names, track_id};

/// The steps of the bar, each a C major triad.
const STEPS: usize = 4;
const TRIAD: i64 = 3;
/// How far apart two strums start at least, in seconds: a strum's strings start closer together than this.
const STRUM_GAP: f64 = 0.1;
/// The open C major shape at the first position, each string with its fret, the A string the lowest.
const OPEN_C_SHAPE: [(usize, i64); 5] = [(1, 3), (2, 2), (3, 0), (4, 1), (5, 0)];
/// The notes of a C major chord, in half steps over C.
const C_MAJOR: [i64; 3] = [0, 4, 7];
/// The Accompaniment's own capo, and the Guitar's own position, far from where the Accompaniment plays.
const CAPO: i64 = 2;
const GUITAR_POSITION: i64 = 7;
/// How many frets above the capo a chord shape at the first position reaches.
const SHAPE_FRETS: i64 = 3;
/// When a muted strum's highs are read after its first note, in seconds, and the shallow and deep palm mutes, in percent.
const DARK_FROM: f64 = 0.015;
const DARK_TO: f64 = 0.045;
const SHALLOW: i64 = 0;
const DEEP: i64 = 100;

/// A note the Guitar is sent: when it starts, its pitch, its velocity and its style.
pub(super) struct SentNote {
    pub(super) seconds: f64,
    pub(super) pitch: i64,
    pub(super) velocity: i64,
    pub(super) style: NoteStyle,
}

impl SentNote {
    /// The place it was sent with.
    fn place(&self) -> LanePlace {
        self.style.place.expect("every strummed note has a place")
    }
}

/// A bar of C major triads, a quarter note each.
fn bar_of_triads() -> Pattern {
    let mut bar = pattern_of(&[Some(1); STEPS], &[]);
    for step in 0..STEPS {
        let triad = Some(Data::whole(TRIAD));
        bar.set_value(PatternRowWords::CHORD, step, triad).expect("a triad");
    }
    bar
}

/// An Accompaniment in guitar mode whose bar is one stroke, repeated.
pub(super) fn strumming(stroke: GuitarStroke) -> GeneratorSettings {
    style_of(&[(stroke, false)])
}

/// An Accompaniment in guitar mode whose bar is some strokes, each accented or not.
pub(super) fn style_of(bar: &[(GuitarStroke, bool)]) -> GeneratorSettings {
    let mut guitar = GeneratorSettings::of_kind(ACCOMPANIMENT).expect("an Accompaniment");
    let strokes = bar.iter().map(|(stroke, _)| Data::text(stroke.word())).collect();
    let accents = bar.iter().map(|(_, accent)| Data::Bool(*accent)).collect();
    guitar.set(&accompaniment::BAR, Some(Data::List(strokes))).expect("a bar");
    guitar.set(&accompaniment::ACCENTS, Some(Data::List(accents))).expect("its accents");
    guitar.set(&ENABLED, Some(true)).expect("switched on");
    guitar
}

/// A song whose one track, a Guitar with some of its own settings, plays the bar of triads through an Accompaniment
/// built into the track.
pub(super) fn strummed_song(guitar: &GeneratorSettings, own: &[(&str, Data)]) -> Setlist {
    strummed_song_of(bar_of_triads(), guitar, own)
}

/// A song whose one track, a Guitar with some of its own settings, plays a pattern's chords through an Accompaniment
/// built into the track.
pub(super) fn strummed_song_of(
    chords: Pattern,
    guitar: &GeneratorSettings,
    own: &[(&str, Data)],
) -> Setlist {
    let mut pairs = vec![(TYPE, Data::text(NAME))];
    pairs.extend(own.iter().cloned());
    accompanied_song_of(chords, guitar, built_in(settings(&[(OSCILLATORS, settings(&pairs))])))
}

/// A song whose one track, on an instrument, plays a pattern through an Accompaniment built into the track.
pub(super) fn accompanied_song_of(
    pattern: Pattern,
    guitar: &GeneratorSettings,
    instrument: Instrument,
) -> Setlist {
    let mut set = song_of_pattern(pattern, TrackType::Normal, instrument);
    let song = set.song_mut(spec::SONG).expect("the song");
    let lead = track_id(song, test_names::LEAD);
    let track = song.track_mut(lead).expect("the track");
    track.set_built_in(ACCOMPANIMENT, Some(guitar)).expect("the track's Accompaniment");
    set
}

/// Every note the song sends the Guitar, in time order.
fn sent_notes(set: &Setlist) -> Vec<SentNote> {
    let grid = rendered(set);
    let track = exported_track_id(&grid, test_names::LEAD);
    let timeline = song_timeline(&grid, &[(track, midi_device())]).expect("the timeline");
    let started = timeline.iter().filter(|event| event.kind == i64::from(NOTE_ON));
    let sent = |event: &TimelineEvent| SentNote {
        seconds: event.seconds,
        pitch: event.number,
        velocity: event.value,
        style: event.details.marks.style,
    };
    started.map(sent).collect()
}

/// The notes sent, a strum to a list: notes starting closer together than STRUM_GAP are one strum.
pub(super) fn strums(set: &Setlist) -> Vec<Vec<SentNote>> {
    let mut strums: Vec<Vec<SentNote>> = Vec::new();
    for note in sent_notes(set) {
        match strums.last_mut() {
            Some(strum) if note.seconds - strum[0].seconds < STRUM_GAP => strum.push(note),
            _ => strums.push(vec![note]),
        }
    }
    strums
}

/// The strings and frets of a strum, lowest string first.
fn places_of(strum: &[SentNote]) -> Vec<(usize, i64)> {
    let mut places: Vec<(usize, i64)> =
        strum.iter().map(|note| (note.place().lane(), note.place().position())).collect();
    places.sort_unstable();
    places
}

#[test]
fn each_strummed_string_plays_the_string_and_fret_the_accompaniment_chose() {
    let strums = strums(&strummed_song(&strumming(GuitarStroke::Down), &[]));
    assert!(!strums.is_empty(), "the Accompaniment strums");
    let open = OpenTuning::Standard.open_strings();
    for strum in &strums {
        assert_eq!(places_of(strum), OPEN_C_SHAPE);
        for note in strum {
            assert_eq!(note.pitch, open[note.place().lane()] + note.place().position());
        }
    }
}

#[test]
fn two_notes_of_one_strum_never_share_a_string() {
    let strums = strums(&strummed_song(&strumming(GuitarStroke::Down), &[]));
    for strum in &strums {
        let mut strings: Vec<usize> = strum.iter().map(|note| note.place().lane()).collect();
        strings.sort_unstable();
        strings.dedup();
        assert_eq!(strings.len(), strum.len(), "{:?}", places_of(strum));
    }
}

#[test]
fn the_accompaniments_own_tuning_and_capo_apply_and_not_the_guitars_position() {
    let mut guitar = strumming(GuitarStroke::Down);
    guitar.set(&accompaniment::TUNING, Some(OpenTuning::DropD)).expect("drop D");
    guitar.set(&accompaniment::CAPO, Some(CAPO)).expect("a capo");
    let own = [(POSITION, Data::whole(GUITAR_POSITION))];
    let notes = sent_notes(&strummed_song(&guitar, &own));
    assert!(!notes.is_empty(), "the Accompaniment strums");
    let open = OpenTuning::DropD.open_strings();
    for note in &notes {
        let (string, fret) = (note.place().lane(), note.place().position());
        assert_eq!(note.pitch, open[string] + fret, "string {string}, fret {fret}");
        assert!((CAPO..=CAPO + SHAPE_FRETS).contains(&fret), "string {string}, fret {fret}");
    }
}

#[test]
fn a_strum_in_every_tuning_is_the_chords_own_notes_within_the_hands_reach() {
    let guitars = OpenTuning::ALL.iter().filter(|tuning| tuning.strings() == MOST_STRINGS);
    for tuning in guitars {
        let mut guitar = strumming(GuitarStroke::Down);
        guitar.set(&accompaniment::TUNING, Some(*tuning)).expect("a guitar's tuning");
        let strums = strums(&strummed_song(&guitar, &[]));
        assert!(!strums.is_empty(), "the Accompaniment strums in {tuning:?}");
        for strum in &strums {
            assert_plays_chord(strum, *tuning);
        }
    }
}

/// Assert that a strum in a tuning is the C major chord whole and nothing else, each note at its own string and fret,
/// within the hand's reach.
fn assert_plays_chord(strum: &[SentNote], tuning: OpenTuning) {
    let places = places_of(strum);
    let is_in_reach = |(_, fret): &(usize, i64)| (0..=SHAPE_FRETS).contains(fret);
    assert!(places.iter().all(is_in_reach), "{tuning:?}: {places:?}");
    let open = tuning.open_strings();
    let is_fretted =
        |note: &SentNote| note.pitch == open[note.place().lane()] + note.place().position();
    assert!(strum.iter().all(is_fretted), "{tuning:?}: {places:?}");
    let heard: BTreeSet<i64> =
        strum.iter().map(|note| note.pitch.rem_euclid(HALF_STEPS_PER_OCTAVE)).collect();
    assert_eq!(heard, BTreeSet::from(C_MAJOR), "{tuning:?}: {places:?}");
}

#[test]
fn a_mute_stroke_reaches_the_guitar_palm_muted_and_a_down_stroke_does_not() {
    let muted = sent_notes(&strummed_song(&strumming(GuitarStroke::Mute), &[]));
    assert!(!muted.is_empty(), "the Accompaniment strums");
    assert!(muted.iter().all(|note| note.style.techniques.has(PALM_MUTE)));
    let open = sent_notes(&strummed_song(&strumming(GuitarStroke::Down), &[]));
    assert!(open.iter().all(|note| !note.style.techniques.has(PALM_MUTE)));
}

/// A squeal stroke writes the note two octaves above the chord's lowest, as before, marked Squeal and played at the
/// lowest note's place, where the Guitar pinches it into that pitch (4481 B).
#[test]
fn a_squeal_stroke_writes_two_octaves_above_the_chord_marked_squeal_at_the_lowest_notes_place() {
    let squealed = sent_notes(&strummed_song(&strumming(GuitarStroke::Squeal), &[]));
    assert!(!squealed.is_empty(), "the Accompaniment squeals");
    let squeal = TechniqueSlots::ELECTRIC.marking(GuitarTechnique::Squeal);
    let open = OpenTuning::Standard.open_strings();
    for note in &squealed {
        assert_eq!(note.style.techniques, squeal);
        let fretted = open[note.place().lane()] + note.place().position();
        assert_eq!(note.pitch, fretted + squeal_semitones(), "the place is two octaves below");
    }
}

/// The energy of one channel's changes from one sample to the next, which rise with frequency, between two times.
pub(crate) fn highs_between(rate: u32, samples: &[f64], (from, to): (f64, f64)) -> f64 {
    let frame = |seconds: f64| (seconds * f64::from(rate)) as usize * PAIR;
    let left: Vec<f64> = samples[frame(from)..frame(to)].iter().step_by(PAIR).copied().collect();
    left.windows(PAIR).map(|pair| (pair[1] - pair[0]) * (pair[1] - pair[0])).sum()
}

#[test]
fn a_mute_stroke_on_a_guitar_is_darker_soon_after_its_attack_the_deeper_its_palm_mute() {
    let highs = |depth: i64| {
        let own = [(PALM_MUTE_DEPTH, Data::whole(depth))];
        let set = strummed_song(&strumming(GuitarStroke::Mute), &own);
        let first = sent_notes(&set)[0].seconds;
        let (rate, samples) = exported_set(&set);
        highs_between(rate, &samples, (first + DARK_FROM, first + DARK_TO))
    };
    let (shallow, deep) = (highs(SHALLOW), highs(DEEP));
    assert!(deep < shallow, "deep {deep} against shallow {shallow}");
}
