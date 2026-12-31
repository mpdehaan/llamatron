// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI keyboard's key held on a built-in instrument, as playback sounds it: what playback sends the engine for it,
//! played by the backend's renderer, sounds for as long as the key is held and ends once it is let go, louder struck
//! harder, at the song's tempo, and with random choices of its own each time an instrument is taken up.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use llamatron_backend::daemon::{render, OnBackendAnswer};
use llamatron_backend::export_progress::ExportProgress;
use llamatron_backend::protocol::answers::BackendAnswer;
use llamatron_backend::protocol::offline::RenderRequest;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::found::track_named;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::LEAD;
use llamatron_document::Document;
use llamatron_engine::realizer::TEST_SEED;
use llamatron_math::Rational;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::instrument::listened_instrument::{instrument_key, ListenInstrument};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::{Instrument, PREVIEW_WORDS, SOUND_ENGINE};
use llamatron_model::objects::scene;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::settings::DEFAULT_TEMPO;
use llamatron_model::objects::song::{self, NewTrack};
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::keys::{KeyEngine, SoundingKey};
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::realtime::transport::Transport;
use llamatron_synthesis::constants::spec as sound_words;
use llamatron_synthesis::dsp::{FIRST_TEMPO, SECONDS_A_MINUTE, SEMITONES_AN_OCTAVE};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants as guitar_words;
use llamatron_synthesis::synth::oscillators::speech::SpeechCue;
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::instruments::{built_in, speech};
use llamatron_tests_sets::scenarios::{add_playing_track, pattern_of, song_of_pattern};
use llamatron_tests_sets::test_names::{AFTER, TRIED, TUNE};
use llamatron_tests_sets::track_id;
use llamatron_tests_sound::sounds::list;
use llamatron_tests_sound::synth_playing::{
    energy_of, energy_of_bin, power_at, route, sound, text, typed, RATE,
};

use super::guitar_presets::{
    preset_named, preset_without_pick_noise, BASS_MUTED_THUMB, BASS_SLAPPED, FINGERSTYLE, PICKED,
    TAPPED,
};

/// The key struck, middle C, and the C over it; how long a key is held, longer than any step, and how long it rings
/// after.
const NOTE: u8 = 60;
const HIGHER_NOTE: u8 = 72;
const HELD_SECONDS: f64 = 2.0;
const RINGING_SECONDS: f64 = 1.0;
/// How long a stretch of the sound is measured over, and the left and right samples of each moment.
const MEASURED_SECONDS: f64 = 0.1;
pub(crate) const CHANNELS: usize = 2;
/// A key struck hard and one struck softly.
const HARD: u8 = 120;
const SOFT: u8 = 30;

/// What a middle C held on the lead's built-in synth plays, struck at a velocity.
fn held_key(velocity: u8) -> Vec<f32> {
    let document = Document::new(read_set("pages/listening.yml"), None);
    held_on_lead(&document, SoundingKey { note: NOTE, velocity })
}

/// The instrument of a set's lead, as a MIDI keyboard's keys sound it.
pub(crate) fn lead_synth(document: &Document) -> ListenInstrument {
    let track = track_named(document.song(), LEAD).expect("the lead");
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    ListenInstrument::Held(key)
}

/// Playback on a clock that stands still until it is moved on, each play's seed drawn from the tests' own.
pub(crate) fn playback_on(clock: &TestClock) -> Playback {
    let mut playback = Playback::default();
    playback.use_test_clock(clock);
    playback.seed_plays(TEST_SEED);
    playback
}

/// What a key held on the lead's built-in synth of a set plays, left and right in turn: the key struck through
/// playback, held for its time and then let go.
fn held_on_lead(document: &Document, struck: SoundingKey) -> Vec<f32> {
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    playback.press_key(document, &lead_synth(document), struck).expect("the lead's synth sounds");
    clock.advance(Duration::from_secs_f64(HELD_SECONDS));
    playback.release_key(struck.note);
    rendered_keys(playback.key_transport(KeyEngine::Song), HELD_SECONDS + RINGING_SECONDS)
}

/// What the engine the keys sounded in plays of everything it was sent, for so many seconds, left and right in turn.
pub(crate) fn rendered_keys(engine: &Transport, seconds: f64) -> Vec<f32> {
    let mut requests = engine.sent_requests();
    requests.extend([RenderRequest::Render { seconds }, RenderRequest::Close]);
    let (to_renderer, inbox) = std::sync::mpsc::channel();
    for request in requests {
        to_renderer.send(request).expect("the renderer takes the request");
    }
    drop(to_renderer);
    let answers = Arc::new(Mutex::new(Vec::new()));
    let given = answers.clone();
    let callback: OnBackendAnswer = Arc::new(move |answer: BackendAnswer| {
        given.lock().expect("the answers").push(answer);
    });
    render(RATE, &callback, &inbox, &ExportProgress::default());
    let answers = answers.lock().expect("the answers");
    let rendered = answers.iter().find_map(|answer| match answer {
        BackendAnswer::Rendered(report) => Some(report.samples().to_vec()),
        _ => None,
    });
    rendered.expect("the renderer plays the key")
}

/// The energy of the measured stretch that ends at a moment, in seconds.
fn energy_before(samples: &[f32], seconds: f64) -> f64 {
    let end = (seconds * RATE) as usize * CHANNELS;
    let start = end - (MEASURED_SECONDS * RATE) as usize * CHANNELS;
    energy_of(&samples[start..end])
}

/// A key played live on a Guitar track sounds: playback places it on a string and fret as it is played, and the
/// guitar's string plays it.
#[test]
fn a_key_played_on_a_guitar_track_sounds() {
    let guitar = built_in(sound(&[(sound_words::OSCILLATORS, typed(guitar_words::NAME))]));
    let samples = held_on_lead(&guitar_set(guitar), SoundingKey { note: NOTE, velocity: HARD });
    assert!(energy_before(&samples, MEASURED_SECONDS) > 0.0, "the key is heard");
}

/// A set whose lead is a Guitar, its one pattern a bar of rests.
pub(crate) fn guitar_set(guitar: Instrument) -> Document {
    Document::new(song_of_pattern(pattern_of(&REST_BAR, &[]), TrackType::Normal, guitar), None)
}

/// The events of the keys' notes sent to the engine the keys sound in: each one's kind and the second it is due at.
fn sent_notes(playback: &Playback) -> Vec<(u8, f64)> {
    let sent = playback.key_transport(KeyEngine::Song).sent_events();
    let notes = sent.iter().map(|event| (event.kind as u8, event.seconds));
    notes.filter(|(kind, _)| [NOTE_ON, NOTE_OFF].contains(kind)).collect()
}

/// Assert that the keys' notes were sent in an order, each due at its second.
fn assert_sent(playback: &Playback, expected: &[(u8, f64)], what: &str) {
    let sent = sent_notes(playback);
    let kinds = |notes: &[(u8, f64)]| -> Vec<u8> { notes.iter().map(|(kind, _)| *kind).collect() };
    assert_eq!(kinds(&sent), kinds(expected), "{what}");
    let nearly = 1e-9;
    for ((_, sent), (_, expected)) in sent.iter().zip(expected) {
        assert!((sent - expected).abs() < nearly, "{what}: at {sent} s, not {expected} s");
    }
}

/// How long a key is down before it is let go or pressed again, long enough for its string to sound; and a moment
/// shorter than any hand's rest.
const DOWN: Duration = Duration::from_millis(500);
const A_MOMENT: Duration = Duration::from_millis(4);

/// A key's note on a Guitar starts the time its hand rests on the string after the key, 8 ms for a pick and 10 ms for a
/// fingertip that plucks or taps, on a silent string and on one that sounds alike, and ends as long after the key comes
/// up; a slapped note starts at the key.
#[test]
fn a_key_on_a_guitar_starts_and_ends_its_note_a_hands_rest_after_the_key() {
    let (low_bass, high_bass) = (28, 45);
    let hands = [
        (PICKED, NOTE, 0.008),
        (FINGERSTYLE, NOTE, 0.010),
        (TAPPED, NOTE, 0.010),
        (BASS_MUTED_THUMB, low_bass, 0.010),
        (BASS_SLAPPED, low_bass, 0.0),
        // A slapping hand pops the higher strings.
        (BASS_SLAPPED, high_bass, 0.010),
    ];
    for (preset, note, rest) in hands {
        let document = guitar_set(preset_named(preset));
        let clock = TestClock::default();
        let mut playback = playback_on(&clock);
        let struck = SoundingKey { note, velocity: HARD };
        let mut expected = Vec::new();
        for _ in ["a silent string", "a string that sounds"] {
            playback.press_key(&document, &lead_synth(&document), struck).expect("it sounds");
            expected.push((NOTE_ON, clock.seconds() + rest));
            clock.advance(DOWN);
            playback.release_key(note);
            expected.push((NOTE_OFF, clock.seconds() + rest));
        }
        assert_sent(&playback, &expected, &format!("{preset}, key {note}"));
    }
}

/// A key on a track that uses the lead's Guitar starts and ends its note as long after the key as one on the lead does.
#[test]
fn a_key_on_a_track_that_uses_the_leads_guitar_waits_as_one_on_the_lead_does() {
    let mut set =
        song_of_pattern(pattern_of(&REST_BAR, &[]), TrackType::Normal, preset_named(FINGERSTYLE));
    let second = add_playing_track(&mut set, TRIED, pattern_of(&REST_BAR, &[]));
    let key = InstrumentOwner { song: spec::SONG, track: second }.key();
    let use_leads = |held: &mut Instrument| held.set(&SOUND_ENGINE, Some(SoundEngine::OtherTrack));
    set.change_instrument(&key, use_leads).expect("the track uses the lead's instrument");
    let played = instrument_key(&set, spec::SONG, second).expect("the second track plays");
    let document = Document::new(set, None);
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    let struck = SoundingKey { note: NOTE, velocity: HARD };
    playback.press_key(&document, &ListenInstrument::Held(played), struck).expect("it sounds");
    clock.advance(DOWN);
    playback.release_key(NOTE);
    let rest = 0.010;
    let expected = [(NOTE_ON, rest), (NOTE_OFF, DOWN.as_secs_f64() + rest)];
    assert_sent(&playback, &expected, "a key on the second track");
}

/// A key let go before its string is let go sounds its note for as long as the key was down, and ends it where the
/// strings ring as long as written.
#[test]
fn a_key_let_go_within_its_hands_rest_sounds_its_note_and_ends_it() {
    let as_written = (guitar_words::STRINGS_RING, text(guitar_words::WRITTEN));
    let own = sound(&[(sound_words::TYPE, text(guitar_words::NAME)), as_written]);
    let document = guitar_set(built_in(sound(&[(sound_words::OSCILLATORS, own)])));
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    let struck = SoundingKey { note: NOTE, velocity: HARD };
    playback.press_key(&document, &lead_synth(&document), struck).expect("it sounds");
    clock.advance(A_MOMENT);
    playback.release_key(NOTE);
    let rest = 0.008;
    let expected = [(NOTE_ON, rest), (NOTE_OFF, A_MOMENT.as_secs_f64() + rest)];
    assert_sent(&playback, &expected, "a key let go at once");
    let samples = rendered_keys(playback.key_transport(KeyEngine::Song), RINGING_SECONDS);
    let (heard, after) =
        (energy_before(&samples, MEASURED_SECONDS), energy_before(&samples, RINGING_SECONDS));
    let died_away = 1e-6;
    assert!(heard > 0.0, "the note is heard");
    assert!(after < heard * died_away, "the note has ended: {after} against {heard}");
}

/// A launched clip's notes on a Guitar that is picked are due when a tapped Guitar's are, whose finger rests longer, and
/// the first of them is heard within a millisecond of its time, in the clip and in the WAV export.
#[test]
fn a_clips_notes_and_an_exports_first_note_on_a_guitar_sound_on_their_time() {
    let set_on = |preset: &str| {
        let (root, fifth) = (1, 5);
        let tune = pattern_of(&[Some(root), Some(root), Some(fifth), Some(fifth)], &[]);
        song_of_pattern(tune, TrackType::Normal, preset_without_pick_noise(preset))
    };
    let launched = |preset: &str| {
        let document = Document::new(set_on(preset), None);
        let lead = track_named(document.song(), LEAD).expect("the lead");
        let mut playback = playback_on(&TestClock::default());
        playback.play_clip(&document, 0, lead).expect("the clip plays");
        playback.tick(&document);
        playback
    };
    let picked = launched(PICKED);
    let notes = sent_notes(&picked);
    assert_eq!(notes, sent_notes(&launched(TAPPED)));
    let first = notes.first().expect("the clip has notes").1;
    let samples = rendered_keys(picked.key_transport(KeyEngine::Song), HELD_SECONDS);
    let heard = samples.iter().position(|sample| *sample != 0.0).expect("the clip is heard");
    let millisecond = 0.001;
    assert!(((heard / CHANNELS) as f64 / RATE - first).abs() < millisecond);
    let (rate, exported) = exported_set(&set_on(PICKED));
    let heard = exported.iter().position(|sample| *sample != 0.0).expect("the export is heard");
    assert!(((heard / CHANNELS) as f64) / f64::from(rate) < millisecond);
}

/// A key held sounds until the moment it is let go, however long that is, and the sound dies away once it is let go.
#[test]
fn a_held_key_sounds_until_it_is_let_go() {
    let samples = held_key(HARD);
    let struck = energy_before(&samples, MEASURED_SECONDS);
    let before_release = energy_before(&samples, HELD_SECONDS);
    let rung = energy_before(&samples, HELD_SECONDS + RINGING_SECONDS);
    let still_heard = 0.01;
    assert!(
        before_release > still_heard * struck,
        "still sounding as it is let go: {before_release} against {struck}"
    );
    assert!(rung < before_release, "dying away once let go: {rung} against {before_release}");
}

/// A key struck harder sounds louder.
#[test]
fn a_key_struck_harder_sounds_louder() {
    let hard = energy_before(&held_key(HARD), HELD_SECONDS);
    let soft = energy_before(&held_key(SOFT), HELD_SECONDS);
    assert!(hard > soft, "struck hard {hard}, softly {soft}");
}

/// The song's tempo, and those of its two scenes, in quarter notes a minute, none the tempo an instrument starts at.
const SONG_TEMPO: i128 = 90;
const FIRST_SCENE_TEMPO: i128 = 60;
const SECOND_SCENE_TEMPO: i128 = 240;
/// Every tempo a key could sound at here, that of an instrument told none among them.
const TEMPOS: [i128; 4] = [FIRST_SCENE_TEMPO, SONG_TEMPO, FIRST_TEMPO as i128, SECOND_SCENE_TEMPO];
/// How long a scene lasts, a bar at the first tempo and four at the second, and each stretch the loudness is measured
/// over.
const SCENE_SECONDS: f64 = 4.0;
const SECOND_SCENE_BARS: i64 = 4;
const LOUDNESS_SECONDS: f64 = 0.01;
/// The time between two ticks of playback.
const TICK: Duration = Duration::from_millis(30);

/// A set whose lead's level an LFO moves in time with the tempo, a quarter note a cycle, playing two scenes, each at a
/// tempo of its own.
fn trembling_in_time() -> Document {
    let (first_lfo, half_way) = ("lfo1", 50);
    let in_time = [(sound_words::ON, Data::Bool(true)), (sound_words::SYNC, Data::Bool(true))];
    let trembling = built_in(sound(&[
        (sound_words::OSCILLATORS, typed(sound_words::BASIC)),
        (sound_words::LFOS, list(vec![sound(&in_time)])),
        (sound_words::MATRIX, list(vec![route(first_lfo, sound_words::AMP, half_way)])),
    ]));
    let mut set = song_of_pattern(pattern_of(&REST_BAR, &[]), TrackType::Normal, trembling);
    let song = set.song_mut(spec::SONG).expect("the song");
    song.set(&song::TEMPO, Some(Rational::whole(SONG_TEMPO))).expect("a tempo");
    let second_scene = 1;
    song.add_scene(second_scene, AFTER);
    let mut clip = ClipSlot::playing(LEAD).expect("a clip plays a pattern");
    clip.set_repeat(Some(SECOND_SCENE_BARS)).expect("a count");
    song.replace_or_add_clip(second_scene, track_id(song, LEAD), clip);
    for (place, tempo) in [FIRST_SCENE_TEMPO, SECOND_SCENE_TEMPO].into_iter().enumerate() {
        let scene = song.scene_mut(place).expect("the scene");
        scene.set(&scene::TEMPO, Some(Rational::whole(tempo))).expect("a tempo");
    }
    Document::new(set, None)
}

/// The tempo the level of a sound moves in time with, of those a key could sound at: the one whose cycle its loudness
/// follows the most.
fn heard_tempo(samples: &[f32]) -> i128 {
    let stretch = (LOUDNESS_SECONDS * RATE) as usize * CHANNELS;
    let loudness: Vec<f64> = samples.chunks(stretch).map(|part| energy_of(part).sqrt()).collect();
    let mean = loudness.iter().sum::<f64>() / loudness.len() as f64;
    let about_mean: Vec<f64> = loudness.iter().map(|level| level - mean).collect();
    // The loudness has a sample a stretch, and energy_of_bin counts its frequency at RATE samples a second.
    let followed = |tempo: i128| {
        let hertz = tempo as f64 / SECONDS_A_MINUTE;
        energy_of_bin(&about_mean, hertz * LOUDNESS_SECONDS * RATE)
    };
    let most = |one: &i128, other: &i128| followed(*one).total_cmp(&followed(*other));
    TEMPOS.into_iter().max_by(most).expect("a tempo")
}

/// A key held while the song does not play sounds at the song's written tempo.
#[test]
fn a_key_sounds_at_the_songs_written_tempo_while_it_does_not_play() {
    let struck = SoundingKey { note: NOTE, velocity: HARD };
    let samples = held_on_lead(&trembling_in_time(), struck);
    let held = (HELD_SECONDS * RATE) as usize * CHANNELS;
    assert_eq!(heard_tempo(&samples[..held]), SONG_TEMPO);
}

/// A key held while the song plays sounds at the tempo the song plays at, and follows it as the next scene changes it.
#[test]
fn a_key_held_while_the_song_plays_follows_its_tempo_into_the_next_scene() {
    let document = trembling_in_time();
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    playback.play_from_scene(&document, 0).expect("the song plays");
    clock.advance(TICK);
    let struck = SoundingKey { note: NOTE, velocity: HARD };
    playback.press_key(&document, &lead_synth(&document), struck).expect("the synth sounds");
    while clock.seconds() < SCENE_SECONDS + SCENE_SECONDS {
        clock.advance(TICK);
        playback.tick(&document);
    }
    let samples =
        rendered_keys(playback.key_transport(KeyEngine::Song), SCENE_SECONDS + SCENE_SECONDS);
    let scene = (SCENE_SECONDS * RATE) as usize * CHANNELS;
    let (first, second) = samples.split_at(scene);
    assert_eq!(heard_tempo(first), FIRST_SCENE_TEMPO);
    assert_eq!(heard_tempo(second), SECOND_SCENE_TEMPO);
}

/// The keys make random choices of their own each time an instrument is taken up, as each play of a song does.
#[test]
fn the_keys_taken_up_again_make_other_random_choices() {
    let document = Document::new(read_set("pages/listening.yml"), None);
    let struck = SoundingKey { note: NOTE, velocity: HARD };
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    let mut played = || {
        playback.press_key(&document, &lead_synth(&document), struck).expect("the synth sounds");
        let samples = rendered_keys(playback.key_transport(KeyEngine::Song), HELD_SECONDS);
        playback.stop_key_sender(KeyEngine::Song);
        samples
    };
    let (first, second) = (played(), played());
    assert!(energy_of(&first) > 0.0, "the key is heard");
    assert_ne!(first, second, "each time with choices of its own");
}

/// A bar of steps that play nothing.
const REST_BAR: [Option<i64>; 4] = [None; 4];

/// A set whose lead is a Speech instrument, its Preview words those given, beside a pattern that holds others.
fn speech_saying(preview: &[&str], others: &[&str]) -> Document {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(spec::SONG, DEFAULT_TEMPO).expect("a song");
    let others = Item::Pattern(pattern_of(&REST_BAR, others));
    set.add_item(SetSectionWords::PATTERNS, TUNE, others).expect("the pattern");
    let mut instrument = speech(SpeechCue::EachPass);
    let lines = preview.iter().map(|line| line.to_string()).collect();
    instrument.set(&PREVIEW_WORDS, Some(lines)).expect("every text is taken");
    let lead = NewTrack { name: LEAD, place: None, kind: TrackType::Normal };
    set.song_mut(spec::SONG).expect("the song").add_track(&lead, instrument);
    Document::new(set, None)
}

/// How strong a key's own pitch is in what it plays, against the pitch an octave under it, as a ratio of their power:
/// far over 1 where the voice sounds at the key's pitch.
fn strength_at_pitch(samples: &[f32], note: u8) -> f64 {
    let left: Vec<f32> = samples.iter().step_by(CHANNELS).copied().collect();
    let power = |pitch: f64| power_at(&left, frequency_of(pitch));
    power(f64::from(note)) / power(f64::from(note) - SEMITONES_AN_OCTAVE)
}

/// A key held on a Speech instrument says its Preview words' first line at the key's pitch, whatever Words the set's
/// patterns hold before it (3892 A), and nothing where they are cleared.
#[test]
fn a_key_on_speech_says_its_previews_words_at_the_keys_pitch() {
    let (words, others) = (["hello", "goodbye"], ["danger will robinson"]);
    let played = |document: &Document, note: u8| {
        held_on_lead(document, SoundingKey { note, velocity: HARD })
    };
    let said = played(&speech_saying(&words, &others), NOTE);
    assert!(energy_of(&said) > 0.0, "the words are heard");
    assert_eq!(said, played(&speech_saying(&words[..1], &[]), NOTE), "the first line");
    let cleared = played(&speech_saying(&[], &others), NOTE);
    assert!(energy_of(&cleared) == 0.0, "cleared, they say nothing");
    let plainly_at_pitch = 10.0;
    for note in [NOTE, HIGHER_NOTE] {
        let strength = strength_at_pitch(&played(&speech_saying(&words, &others), note), note);
        assert!(strength > plainly_at_pitch, "key {note} says them at its pitch: {strength}");
    }
}
