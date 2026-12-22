// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI keyboard's key held on a built-in instrument, as playback sounds it: the sound and the key it sends, played
//! by the backend's renderer, sound for as long as the key is held and end once it is let go, louder struck harder.

use std::sync::{Arc, Mutex};

use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::daemon::{render, OnBackendAnswer};
use llamatron_backend::protocol::answers::BackendAnswer;
use llamatron_backend::protocol::offline::{RenderRequest, ScheduledNote};
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::found::track_named;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::LEAD;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::PREVIEW_WORDS;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::settings::DEFAULT_TEMPO;
use llamatron_model::objects::song::NewTrack;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::held_keys::{HeldKeys, KeysInstrument, SoundingKey};
use llamatron_playback::realtime::transport::fluid_channels;
use llamatron_playback::sound_spec::mixers_spec;
use llamatron_synthesis::dsp::SEMITONES_AN_OCTAVE;
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::speech::SpeechCue;
use llamatron_tests::scenarios::pattern_of;
use llamatron_tests::sounds::speech;
use llamatron_tests::test_names::TUNE;

use super::testing::{energy_of, power_at, RATE};

/// The key struck, middle C, and the C over it; how long a key is held, longer than any step, and how long it rings
/// after.
const NOTE: u8 = 60;
const HIGHER_NOTE: u8 = 72;
const HELD_SECONDS: f64 = 2.0;
const RINGING_SECONDS: f64 = 1.0;
/// How long a stretch of the sound is measured over, and the left and right samples of each moment.
const MEASURED_SECONDS: f64 = 0.1;
const CHANNELS: usize = 2;
/// A key struck hard and one struck softly.
const HARD: u8 = 120;
const SOFT: u8 = 30;

/// What a middle C held on the lead's built-in synth plays, struck at a velocity.
fn held_key(velocity: u8) -> Vec<f32> {
    let document = Document::new(read_set("pages/listening.yml"), None);
    held_on_lead(&document, SoundingKey { note: NOTE, velocity })
}

/// What a key held on the lead's built-in synth of a set plays, left and right in turn: the key struck through
/// playback, and the sound and the note it sends played by the renderer, held for its time and then let go.
fn held_on_lead(document: &Document, struck: SoundingKey) -> Vec<f32> {
    let song = document.song();
    let lead = track_named(song, LEAD).expect("the lead");
    let key = InstrumentOwner { song: document.current_song_name(), track: lead }.key();
    let lead_synth = KeysInstrument { listened: ListenInstrument::Held(key), preset: None };
    let mut playback = Playback::default();
    playback.press_key(document, &lead_synth, struck).expect("the lead's synth sounds");
    let [sounding] = playback.held_keys().sounding()[..] else {
        panic!("one key sounds");
    };
    let sound = HeldKeys::sound(document, &lead_synth).expect("a built-in sound");
    let mixers = mixers_spec(song, &fluid_channels(song, &[])).expect("the song's mixers");
    let words_line = playback.held_keys().said_lines().first().copied();
    let note = |seconds: f64, kind: i64, velocity: u8| ScheduledNote {
        seconds,
        kind,
        instrument: 0,
        pitch: f64::from(sounding.note),
        velocity: f64::from(velocity),
        details: NoteDetails { words_line, ..NoteDetails::default() },
    };
    let requests = [
        RenderRequest::Mixers(mixers),
        RenderRequest::Instrument { number: 0, sound },
        RenderRequest::Notes(vec![
            note(0.0, NOTE_ON, sounding.velocity),
            note(HELD_SECONDS, NOTE_OFF, 0),
        ]),
        RenderRequest::Render { seconds: HELD_SECONDS + RINGING_SECONDS },
        RenderRequest::Close,
    ];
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
    render(RATE, &callback, &inbox);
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
