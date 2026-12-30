// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A note's marks as a person hears them on a built-in synth: a Mod Matrix route from Accent or Glide plays on the notes
//! whose step has it on and on no other, the Acid Gate swells an accented note, and what plays live carries the marks a
//! WAV export plays.

use libtest_mimic::Trial;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_engine::song_events::timed_track;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_midi::drums::GmDrum;
use llamatron_midi::NOTE_ON;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::kit_hits::{KitHit, PLAIN_HIT};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track::ACCENT;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec::SONG;
use llamatron_playback::export_progress::ExportProgress;
use llamatron_playback::offline::{render_song, SongToRender};
use llamatron_playback::realtime::player::Sender;
use llamatron_playback::realtime::timeline::{ClipTag, TimelineEvent};
use llamatron_synthesis::constants::spec::{self, ENVELOPES, MATRIX, OSCILLATORS};
use llamatron_synthesis::synth::matrix::Source;
use llamatron_synthesis::synth::note_details::NoteMarks;
use llamatron_synthesis::synth::oscillators::guitar::constants as guitar;
use llamatron_synthesis::synth::oscillators::{self, OscillatorEntry, Polyphony};
use llamatron_tests::scenarios::{pattern_of, player_of, rendered, song_of_pattern, STEP_SIZE};
use llamatron_tests::sounds::{built_in, list, source_word};
use llamatron_tests::synth_playing::{
    differs, energy_of, route, sound, switched_off, text, typed, whole, UNDER_THE_LIMITER,
};
use llamatron_tests::test_names::{LEAD, SAID_LINE};
use llamatron_tests::track_id;
use llamatron_tests::tried_settings::tried_in;

use crate::item_test::{test, test_of_each};

/// The steps of the tests' pattern that play, each half a second long, the notes far enough apart that each has died away
/// before the next, and how many steps the pattern has. The second note is the marked one.
const PLAYED: [usize; 3] = [0, 4, 8];
const STEPS: usize = 12;
const MARKED: usize = 1;
/// How long a step lasts at the song's tempo, in samples of the left and the right channel together at 44.1 kHz.
const STEP_SAMPLES: usize = 44_100;
/// The degree the notes play, one a fifth above it, and the notes of a chord.
const ROOT: i64 = 1;
const FIFTH: i64 = 5;
const TRIAD: i64 = 3;
const FULL_AMOUNT: i128 = 100;
const ONE_VOICE: i128 = 1;
const FOUR_VOICES: i128 = 4;
/// A Glide time slow enough that a note slid into is still on its way, in milliseconds.
const GLIDE_MS: i128 = 80;
/// The Acid Gate's Accent level at its top, in percent.
const FULL_ACCENT: i128 = 100;

/// The tests of this file, that of Accent to the Cutoff one for each type of oscillators.
pub(super) fn tests() -> Vec<Trial> {
    let mut tests = test_of_each(
        oscillators::REGISTRY.iter().collect(),
        |entry| entry.name.to_string(),
        accent_to_cutoff_opens_the_filter_on_the_accented_note_alone,
    );
    tests.extend([
        test(glide_to_resonance_plays_on_the_glided_chord_alone_whether_or_not_the_synth_glides),
        test(a_note_slid_into_goes_on_with_the_accent_of_the_note_that_started_the_voice),
        test(the_acid_gate_swells_a_note_its_step_accents),
        test(a_song_played_live_has_the_marks_its_export_plays),
    ]);
    tests
}

/// The tests' pattern: a note, or a chord of so many, on each step that plays, a row turned on for the marked one.
fn pattern_marking(row: &str, chord: Option<i64>) -> Pattern {
    let degrees: Vec<Option<i64>> =
        (0..STEPS).map(|step| PLAYED.contains(&step).then_some(ROOT)).collect();
    let mut pattern = pattern_of(&degrees, &[SAID_LINE]);
    for step in PLAYED {
        let chord = chord.map(Data::whole);
        pattern.set_value(PatternRowWords::CHORD, step, chord).expect("the chord");
    }
    turn_on(&mut pattern, row, PLAYED[MARKED]);
    pattern
}

/// Turn a row of a pattern on for a step.
fn turn_on(pattern: &mut Pattern, row: &str, step: usize) {
    pattern.set_value(row, step, Some(Data::Bool(true))).expect("the step turned on");
}

/// The tests' pattern on a kit: a snare on each step that plays, the marked one accented.
fn accented_hit() -> Pattern {
    let quarter = Rational::new(STEP_SIZE.0, STEP_SIZE.1);
    let mut pattern =
        Pattern::blank(STEPS as i64, None, TrackType::Kit, quarter).expect("a pattern");
    for (place, step) in PLAYED.into_iter().enumerate() {
        let hit = KitHit { accent: place == MARKED, ..PLAIN_HIT };
        pattern.set_hit(GmDrum::SNARE, step, Some(hit)).expect("the hit");
    }
    pattern
}

/// A sound with one of its settings as given.
fn with(sound: &Data, key: &str, value: Data) -> Data {
    let mut changed = sound.clone();
    changed.set(key, value);
    changed
}

/// A sound with one route in its Mod Matrix, from a mark at full Amount.
fn routed(sound: &Data, from: Source, to: &str) -> Data {
    with(sound, MATRIX, list(vec![route(source_word(from), to, FULL_AMOUNT)]))
}

/// A song playing a pattern on a built-in sound, turned down so that the output's limiter, which looks ahead, never acts.
fn song_on(sound: &Data, kind: TrackType, pattern: Pattern) -> Setlist {
    let quiet = with(sound, spec::VOLUME, whole(UNDER_THE_LIMITER));
    song_of_pattern(pattern, kind, built_in(quiet))
}

/// What a WAV export of a set's song holds, its left and right samples in turn.
fn exported(set: &Setlist) -> Vec<f32> {
    let document = Document::new(set.clone(), None);
    let sound = render_song(
        &SongToRender::new(&document, &rendered(set), TEST_SEED),
        &ExportProgress::default(),
    )
    .expect("the song plays offline");
    sound.samples.iter().map(|sample| *sample as f32).collect()
}

/// The part of an export from each of the tests' notes up to the next.
fn by_note(export: &[f32]) -> [&[f32]; PLAYED.len()] {
    PLAYED.map(|step| &export[step * STEP_SAMPLES..(step + PLAYED[MARKED]) * STEP_SAMPLES])
}

/// Asserts that a route changes the marked note of a song and leaves the others as they are, given the song's export
/// without the route and with it.
fn assert_only_marked_changed(without: &[f32], with_route: &[f32], what: &str) {
    let notes = by_note(without).into_iter().zip(by_note(with_route));
    for (place, (before, after)) in notes.enumerate() {
        assert!(energy_of(before) > 0.0, "{what}: note {place} is silent");
        assert_eq!(differs(before, after), place == MARKED, "{what}: note {place}");
    }
}

/// The sound a type of oscillators is tried in, a speech synth saying a word a note and a string stopped as its note is
/// written to end and with no scrape of the pick, which sounds before its note; and its track's kind and pattern.
fn accented_on(entry: &OscillatorEntry) -> (Data, TrackType, Pattern) {
    let mut sound = tried_in(OSCILLATORS, entry.name);
    if entry.name == spec::SPEECH {
        let mut speech = typed(entry.name);
        speech.set(spec::NOTE_TRIGGER, Data::Bool(true));
        sound.set(OSCILLATORS, speech);
    }
    if entry.name == guitar::NAME {
        let mut plucked = typed(entry.name);
        plucked.set(guitar::STRINGS_RING, text(guitar::WRITTEN));
        plucked.set(guitar::PICK_NOISE, whole(0));
        sound.set(OSCILLATORS, plucked);
    }
    if entry.plays == Polyphony::Kit {
        return (sound, TrackType::Kit, accented_hit());
    }
    (sound, TrackType::Normal, pattern_marking(PatternRowWords::ACCENT, None))
}

/// On every type of oscillators, a route from Accent to the Cutoff opens the filter on the accented note and leaves the
/// others as they are, a kit's hits as a synth's notes.
fn accent_to_cutoff_opens_the_filter_on_the_accented_note_alone(entry: &&'static OscillatorEntry) {
    let (sound, kind, pattern) = accented_on(entry);
    let export = |sound: &Data| exported(&song_on(sound, kind, pattern.clone()));
    let without = export(&with(&sound, MATRIX, list(Vec::new())));
    let opened = export(&routed(&sound, Source::Accent, spec::CUTOFF));
    assert_only_marked_changed(&without, &opened, entry.name);
}

/// A route from Glide to the Resonance plays on every note of the chord whose step has Glide on and on no other, with
/// the synth's own Glide off and on.
fn glide_to_resonance_plays_on_the_glided_chord_alone_whether_or_not_the_synth_glides() {
    let sound = with(&tried_in(spec::AMP, spec::CLEAN), spec::VOICES, whole(FOUR_VOICES));
    for glides in [Data::Bool(true), switched_off()] {
        let named = format!("Glide {glides:?}");
        let sound = with(&sound, spec::GLIDES, glides);
        let export = |sound: &Data| {
            let pattern = pattern_marking(PatternRowWords::GLIDE, Some(TRIAD));
            exported(&song_on(sound, TrackType::Normal, pattern))
        };
        let without = export(&with(&sound, MATRIX, list(Vec::new())));
        let rung = export(&routed(&sound, Source::Glide, spec::RESONANCE));
        assert_only_marked_changed(&without, &rung, &named);
    }
}

/// A one-voice synth with Glide on, whose first note slides into its second, one of the two accented: whether a route
/// from Accent to the Cutoff changes each of them.
fn is_moved_by_accent(accented: usize) -> [bool; PAIR] {
    let mut pattern = pattern_of(&[Some(ROOT), Some(FIFTH), None, None], &[]);
    turn_on(&mut pattern, PatternRowWords::GLIDE, 0);
    turn_on(&mut pattern, PatternRowWords::ACCENT, accented);
    let sound = with(&tried_in(spec::AMP, spec::CLEAN), spec::GLIDES, Data::Bool(true));
    let sound = with(&sound, spec::VOICES, whole(ONE_VOICE));
    let sound = with(&sound, spec::GLIDE, whole(GLIDE_MS));
    let export = |sound: &Data| exported(&song_on(sound, TrackType::Normal, pattern.clone()));
    let without = export(&with(&sound, MATRIX, list(Vec::new())));
    let opened = export(&routed(&sound, Source::Accent, spec::CUTOFF));
    [0, 1].map(|step| {
        let note = step * STEP_SAMPLES..(step + 1) * STEP_SAMPLES;
        differs(&without[note.clone()], &opened[note])
    })
}

/// A note slid into on a one-voice synth goes on with the marks of the note that started the voice, as with its
/// velocity: accented where that one is, and not where only the note slid into is.
fn a_note_slid_into_goes_on_with_the_accent_of_the_note_that_started_the_voice() {
    let (started, slid_into) = (0, 1);
    assert_eq!(is_moved_by_accent(started), [true, true], "the note that started it accented");
    assert_eq!(is_moved_by_accent(slid_into), [false, false], "the note slid into accented");
}

/// The Acid Gate swells a note whose step has Accent on though its velocity stays under its Accent at, the track's
/// Accent at 0 so that both notes are struck alike.
fn the_acid_gate_swells_a_note_its_step_accents() {
    let accent_level = "accent";
    let gate = sound(&[(spec::TYPE, text(spec::ACID_GATE)), (accent_level, whole(FULL_ACCENT))]);
    let gated = with(&tried_in(spec::AMP, spec::CLEAN), ENVELOPES, list(vec![gate]));
    let gated = with(&gated, MATRIX, list(Vec::new()));
    let mut set =
        song_on(&gated, TrackType::Normal, pattern_marking(PatternRowWords::ACCENT, None));
    let song = set.song_mut(SONG).expect("the song");
    let lead = track_id(song, LEAD);
    song.track_mut(lead).expect("the lead").set(&ACCENT, Some(0)).expect("no louder");
    let export = exported(&set);
    let [plain, accented, after] = by_note(&export).map(energy_of);
    let swells = 1.1;
    assert!(accented > plain * swells, "{accented} against {plain}");
    assert!(after < plain * swells, "{after} against {plain}");
}

/// The live player's clock, stepped a hundredth of a second at a time past the song's end.
const TICK_SECONDS: f64 = 0.01;
const TICKS: u32 = 800;

/// A note as playback sends it: its pitch, its velocity and its marks.
type SentNote = (i64, i64, NoteMarks);

/// A sender that stores the notes it is handed.
#[derive(Default)]
struct NoteRecorder {
    notes: Vec<SentNote>,
}

impl Sender for NoteRecorder {
    fn add(&mut self, events: Vec<TimelineEvent>) {
        let struck =
            events.iter().filter(|event| event.kind == i64::from(NOTE_ON) && event.value > 0);
        self.notes.extend(struck.map(|event| (event.number, event.value, event.details.marks)));
    }

    fn forget(&mut self, _tag: &ClipTag, _after: f64) {}

    fn stop_tag(&mut self, _tag: &ClipTag) {}

    fn stop_all(&mut self) {}
}

/// The notes the live player sends to the synths of a song have the marks that the notes of its WAV export have.
fn a_song_played_live_has_the_marks_its_export_plays() {
    let mut pattern = pattern_marking(PatternRowWords::ACCENT, Some(TRIAD));
    turn_on(&mut pattern, PatternRowWords::GLIDE, PLAYED[MARKED + 1]);
    let set = song_on(&tried_in(spec::AMP, spec::CLEAN), TrackType::Normal, pattern);
    let lead = track_id(set.song(SONG).expect("the song"), LEAD);
    let timed = timed_track(&rendered(&set), lead).expect("the song's times").expect("the lead");
    let struck = timed.notes.iter().filter(|note| note.velocity > 0);
    let in_export: Vec<SentNote> =
        struck.map(|note| (note.pitch, note.velocity, note.details.marks)).collect();
    let mut recorder = NoteRecorder::default();
    let mut player = player_of(set);
    player.play_song(&mut recorder, 0.0);
    for tick in 1..TICKS {
        player.tick(&mut recorder, f64::from(tick) * TICK_SECONDS);
    }
    assert!(in_export.iter().any(|(.., marks)| marks.accent));
    assert!(in_export.iter().any(|(.., marks)| marks.glide));
    assert_eq!(recorder.notes, in_export);
}
