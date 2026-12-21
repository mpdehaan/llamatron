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
use llamatron_document::testing::found::track_named;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names::LEAD;
use llamatron_document::Document;
use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::held_keys::{HeldKeys, SoundingKey};
use llamatron_playback::realtime::transport::fluid_channels;
use llamatron_playback::sound_spec::mixers_spec;

use super::testing::{energy_of, RATE};

/// The key struck, middle C; how long it is held, longer than any step, and how long it rings after.
const NOTE: u8 = 60;
const HELD_SECONDS: f64 = 2.0;
const RINGING_SECONDS: f64 = 1.0;
/// How long a stretch of the sound is measured over, and the left and right samples of each moment.
const MEASURED_SECONDS: f64 = 0.1;
const CHANNELS: usize = 2;
/// A key struck hard and one struck softly.
const HARD: u8 = 120;
const SOFT: u8 = 30;

/// What a key held on the lead's built-in synth plays, left and right in turn: the key struck at a velocity through
/// playback, and the sound and the key it sends played by the renderer, held for its time and then let go.
fn held_key(velocity: u8) -> Vec<f32> {
    let document = Document::new(read_set("pages/listening.yml"), None);
    let song = document.song();
    let lead = track_named(song, LEAD).expect("the lead");
    let key = InstrumentOwner { song: document.current_song_name(), track: lead }.key();
    let lead_synth = ListenInstrument::Held(key);
    let mut playback = Playback::default();
    let struck = SoundingKey { note: NOTE, velocity };
    playback.press_key(&document, &lead_synth, struck).expect("the lead's synth sounds");
    let [sounding] = playback.held_keys().sounding()[..] else {
        panic!("one key sounds");
    };
    let sound = HeldKeys::sound(&document, &lead_synth).expect("a built-in sound");
    let mixers = mixers_spec(song, &fluid_channels(song, &[])).expect("the song's mixers");
    let note = |seconds: f64, kind: i64, velocity: u8| ScheduledNote {
        seconds,
        kind,
        instrument: 0,
        pitch: f64::from(sounding.note),
        velocity: f64::from(velocity),
        words_line: None,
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
