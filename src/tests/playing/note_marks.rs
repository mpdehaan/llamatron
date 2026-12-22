// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes a clip plays know which are accented and which glide: every note of a step with Accent or Glide on, its
//! chord's too, a kit's accented hits, the notes a generator accents and those on the Timing's Glide steps. A mark goes
//! through every generator with its note, whether or not the instrument has Glide on, and changes no exported file.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_engine::timing::timed_events;
use llamatron_exporters::midi::SongFileKind;
use llamatron_math::Rational;
use llamatron_midi::drums::GmDrum;
use llamatron_model::file::constants::file_format::{
    ChordQualityWords, PatternRowWords, SetSectionWords,
};
use llamatron_model::objects::choices::guitar_stroke::GuitarStroke;
use llamatron_model::objects::choices::musician::AccentedBeats;
use llamatron_model::objects::clip::{ClipSlot, GENERATORS};
use llamatron_model::objects::generators::constants::generators::{
    ACCOMPANIMENT, MUSICIAN, TIMING,
};
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::timing::{set_part_steps, TimingPart};
use llamatron_model::objects::generators::{accompaniment, musician, GeneratorSettings};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::kit_hits::{KitHit, NEW_HIT};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::settings::DEFAULT_TEMPO;
use llamatron_model::objects::song::{self, NewTrack};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::values::tables::note::NoteName;
use llamatron_playback::constants::spec;
use llamatron_synthesis::synth::note_details::NoteMarks;
use llamatron_tests::scenarios::first_clip;
use llamatron_tests::{test_names, track_id};

use super::midi_file;

const TRACK: &str = test_names::LEAD;
/// The steps of the tests' bar, each a quarter note, and the notes of a step's chord.
const STEPS: usize = 4;
const TRIAD: i64 = 3;
/// The steps the tests turn a row on for.
const ACCENTED_STEP: usize = 0;
const GLIDED_STEP: usize = 2;
/// How many times a ratcheted step plays its note.
const RATCHET: i64 = 3;
/// The channel the song's MIDI instrument plays on.
const CHANNEL: i64 = 1;

const PLAIN: NoteMarks = NoteMarks { accent: false, glide: false };
const ACCENTED: NoteMarks = NoteMarks { accent: true, ..PLAIN };
const GLIDED: NoteMarks = NoteMarks { glide: true, ..PLAIN };
const BOTH: NoteMarks = NoteMarks { accent: true, glide: true };

/// A bar of a kind of track with nothing on its steps.
fn empty_bar(kind: TrackType) -> Pattern {
    let quarter = Rational::new(1, STEPS as i128);
    Pattern::blank(STEPS as i64, None, kind, quarter).expect("a pattern")
}

/// A bar of triads on the scale's first notes, a step each.
fn bar_of_triads() -> Pattern {
    let mut bar = empty_bar(TrackType::Normal);
    for step in 0..STEPS {
        let degree = Data::whole(step as i64 + 1);
        bar.set_value(PatternRowWords::DEGREE, step, Some(degree)).expect("the degree");
        let chord = Data::whole(TRIAD);
        bar.set_value(PatternRowWords::CHORD, step, Some(chord)).expect("the chord");
    }
    bar
}

/// Turn a row of a bar on for a step.
fn turn_on(bar: &mut Pattern, row: &str, step: usize) {
    bar.set_value(row, step, Some(Data::Bool(true))).expect("the step turned on");
}

/// A generator's kind and its settings.
type KindAndSettings = (&'static str, GeneratorSettings);

/// A song in C major whose one clip plays a bar once through a generator, or none, on an instrument with Glide off.
fn song_playing(bar: Pattern, kind: TrackType, generator: Option<KindAndSettings>) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(spec::SONG, DEFAULT_TEMPO).expect("a song");
    let scale = NamedScale::of(NoteName::C, ChordQualityWords::MAJOR).expect("C major");
    set.add_item(SetSectionWords::SCALES, test_names::C_MAJOR, Item::Scale(scale))
        .expect("the scale");
    set.add_item(SetSectionWords::PATTERNS, TRACK, Item::Pattern(bar)).expect("the pattern");
    let mut clip = ClipSlot::playing(TRACK).expect("a clip plays the pattern");
    clip.set_repeat(Some(1)).expect("played once");
    if let Some((name, settings)) = generator {
        let entry = GENERATOR_REGISTRY.iter().find(|entry| entry.name == name);
        let section = entry.expect("a generator's kind").section;
        set.add_item(section, test_names::TRIED, Item::Generator(settings)).expect("the generator");
        clip.set(&GENERATORS, Some(vec![test_names::TRIED.to_string()])).expect("it listed");
    }
    let song = set.song_mut(spec::SONG).expect("the song");
    song.set(&song::SCALE, Some(test_names::C_MAJOR.to_string())).expect("the scale just added");
    let new_track = NewTrack { name: TRACK, place: None, kind };
    song.add_track(
        &new_track,
        Instrument::through_port(test_names::KEYS, CHANNEL).expect("an instrument"),
    );
    let track = track_id(song, TRACK);
    song.add_scene(0, test_names::ONE);
    song.replace_or_add_clip(0, track, clip);
    set.check_references().expect("the song reads");
    set
}

/// The song's notes in time: where each starts, its MIDI number and its marks.
fn notes_of(set: &Setlist) -> Vec<(Rational, i64, NoteMarks)> {
    let (notes, _) = timed_events(&first_clip(set, TRACK)).expect("the clip's notes");
    notes.iter().map(|note| (note.start, note.midi_number, note.details.marks)).collect()
}

/// The marks of each of the song's notes, in time.
fn marks_of(set: &Setlist) -> Vec<NoteMarks> {
    notes_of(set).iter().map(|(.., marks)| *marks).collect()
}

/// A generator of a kind with its settings as they start.
fn generator(kind: &str) -> GeneratorSettings {
    GeneratorSettings::of_kind(kind).expect("a generator's kind")
}

/// A song playing a bar of triads through a generator, unmarked by its steps.
fn unmarked_through(kind: &'static str, settings: GeneratorSettings) -> Setlist {
    song_playing(bar_of_triads(), TrackType::Normal, Some((kind, settings)))
}

#[test]
fn every_note_of_a_step_with_accent_or_glide_on_is_marked_and_no_other() {
    let mut bar = bar_of_triads();
    turn_on(&mut bar, PatternRowWords::ACCENT, ACCENTED_STEP);
    turn_on(&mut bar, PatternRowWords::GLIDE, GLIDED_STEP);
    let notes = notes_of(&song_playing(bar, TrackType::Normal, None));
    assert_eq!(notes.len(), STEPS * TRIAD as usize);
    let at = |step: usize| Rational::new(step as i128, STEPS as i128);
    for (start, number, marks) in notes {
        let expected = if start == at(ACCENTED_STEP) {
            ACCENTED
        } else if start == at(GLIDED_STEP) {
            GLIDED
        } else {
            PLAIN
        };
        assert_eq!(marks, expected, "note {number} at {start}");
    }
}

/// Every slice of an accented ratchet is accented, and only the last glides, as only it runs into the next step.
#[test]
fn a_ratchets_slices_are_all_accented_and_only_its_last_glides() {
    let mut bar = empty_bar(TrackType::Normal);
    let rows = [(PatternRowWords::DEGREE, 1), (PatternRowWords::RATCHET, RATCHET)];
    for (row, value) in rows {
        bar.set_value(row, ACCENTED_STEP, Some(Data::whole(value))).expect("the step's value");
    }
    turn_on(&mut bar, PatternRowWords::ACCENT, ACCENTED_STEP);
    turn_on(&mut bar, PatternRowWords::GLIDE, ACCENTED_STEP);
    let marks = marks_of(&song_playing(bar, TrackType::Normal, None));
    assert_eq!(marks, [ACCENTED, ACCENTED, BOTH]);
}

#[test]
fn a_kits_accented_hit_is_marked_and_its_others_are_not() {
    let mut bar = empty_bar(TrackType::Kit);
    let accented = KitHit { accent: true, ..NEW_HIT };
    bar.set_hit(GmDrum::KICK, 0, Some(accented)).expect("the accented hit");
    bar.set_hit(GmDrum::SNARE, 1, Some(NEW_HIT)).expect("the plain hit");
    assert_eq!(marks_of(&song_playing(bar, TrackType::Kit, None)), [ACCENTED, PLAIN]);
}

/// Through every kind of generator as it starts, a bar with Accent and Glide on throughout sounds only marked notes, the
/// guitar accenting by its own bar: each note a generator repeats, moves, cuts or adds takes its marks from the note it
/// plays.
#[test]
fn a_mark_goes_through_every_generator_with_its_note() {
    for entry in GENERATOR_REGISTRY {
        let mut bar = bar_of_triads();
        for step in 0..STEPS {
            turn_on(&mut bar, PatternRowWords::ACCENT, step);
            turn_on(&mut bar, PatternRowWords::GLIDE, step);
        }
        let through = Some((entry.name, generator(entry.name)));
        let set = song_playing(bar, TrackType::Normal, through);
        let marks = marks_of(&set);
        assert!(!marks.is_empty(), "{}: nothing sounds", entry.name);
        assert!(marks.iter().all(|marks| marks.glide), "{}: {marks:?}", entry.name);
        let accents_itself = entry.name == ACCOMPANIMENT;
        assert!(accents_itself || marks.iter().all(|marks| marks.accent), "{}", entry.name);
    }
}

#[test]
fn a_guitars_accented_strokes_are_marked_and_its_others_are_not() {
    let mut guitar = generator(ACCOMPANIMENT);
    let down = Data::text(GuitarStroke::Down.word());
    let accents = [true, false].map(Data::Bool).to_vec();
    guitar.set(&accompaniment::BAR, Some(Data::List(vec![down.clone(), down]))).expect("a bar");
    guitar.set(&accompaniment::ACCENTS, Some(Data::List(accents))).expect("its accents");
    let marks = marks_of(&unmarked_through(ACCOMPANIMENT, guitar));
    assert!(marks.contains(&ACCENTED) && marks.contains(&PLAIN), "{marks:?}");
}

#[test]
fn the_notes_a_musician_leans_on_are_accented() {
    let mut player = generator(MUSICIAN);
    player.set(&musician::ACCENTS, Some(AccentedBeats::Downbeat)).expect("the downbeat");
    let notes = notes_of(&unmarked_through(MUSICIAN, player));
    let mut downbeats = 0;
    for (start, number, marks) in notes {
        let is_first = start < Rational::new(1, (STEPS * STEPS) as i128);
        downbeats += usize::from(is_first);
        assert_eq!(marks, if is_first { ACCENTED } else { PLAIN }, "note {number} at {start}");
    }
    assert!(downbeats > 0, "the downbeat sounds");
}

/// The Timing's Glide steps mark their notes, chords too, on an instrument with Glide off, whose notes last as they did.
#[test]
fn the_timings_glide_steps_mark_their_notes_and_lengthen_none_where_glide_is_off() {
    let mut timing = generator(TIMING);
    let lit = (0..STEPS).map(|step| step == GLIDED_STEP).collect();
    set_part_steps(&mut timing, TimingPart::Glide, Some(lit)).expect("the Glide steps");
    let (plain, glided) =
        (unmarked_through(TIMING, generator(TIMING)), unmarked_through(TIMING, timing));
    let glided_at = Rational::new(GLIDED_STEP as i128, STEPS as i128);
    for (start, number, marks) in notes_of(&glided) {
        let expected = if start == glided_at { GLIDED } else { PLAIN };
        assert_eq!(marks, expected, "note {number} at {start}");
    }
    let file = |set: &Setlist| midi_file(set, SongFileKind::Plain);
    assert_eq!(file(&glided), file(&plain));
}

/// A MIDI file holds no mark: a bar with Glide on throughout, on an instrument with Glide off, writes the same file as
/// one with none.
#[test]
fn a_midi_file_is_the_same_with_glides_marked() {
    let mut glided = bar_of_triads();
    for step in 0..STEPS {
        turn_on(&mut glided, PatternRowWords::GLIDE, step);
    }
    let file = |bar| midi_file(&song_playing(bar, TrackType::Normal, None), SongFileKind::Plain);
    assert_eq!(file(glided), file(bar_of_triads()));
}
