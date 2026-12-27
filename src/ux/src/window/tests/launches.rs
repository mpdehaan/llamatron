// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Scenes played one over another, on a clock moved on by hand: which one plays at the next bar, and when its notes
//! and a device's are sent.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::testing::fixtures::add_midi_device;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::midi_devices::settings::LATENCY;
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::objects::scene;
use llamatron_playback::realtime::backend::connect_test_ports;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_playback::realtime::timeline::TimelineEvent;

use super::listening::play_through_device;
use super::on_a_clock::{edit, play_on, playing_on_clock, FIRST, FIRST_SCENE, SECOND};
use super::silent_tracks::{change_instrument, tracks};
use crate::window::UiWindow;

const THIRD: usize = 2;
/// Clock steps to a moment early in the first bar, and from it past the bar's end.
const EARLY_IN_THE_BAR: usize = 3;
const PAST_THE_BAR: usize = 16;
/// The tempo the first scene ramps to, and the bars it takes.
const RAMP_END: i64 = 240;
const RAMP_BARS: i64 = 4;
/// A device the tests connect, and the Latencies they give it, none and that of a slow device, in milliseconds and in
/// seconds.
const DEVICE_NAME: &str = "a device";
const LATENCIES: [(i64, f64); 2] = [(0, 0.0), (200, 0.2)];
/// How soon what starts at once starts, in seconds, and how near two moments worked out by two ways are to one.
const AT_ONCE: f64 = 0.01;
const SAME_MOMENT: f64 = 1e-6;

/// Play a scene over what plays.
fn play_scene(window: &mut UiWindow, scene: usize) {
    let session = &mut window.session;
    session.playback.play_from_scene(&session.document, scene).expect("the scene is played");
}

/// The events sent of a scene, in the order given.
fn sent_of(window: &UiWindow, scene: usize) -> Vec<TimelineEvent> {
    let sent = window.session.playback.transport().sent_events();
    sent.iter().filter(|event| event.tag.scene == scene).cloned().collect()
}

/// The first and the last moment among events.
fn moments(events: &[TimelineEvent]) -> (f64, f64) {
    let seconds = || events.iter().map(|event| event.seconds);
    (seconds().fold(f64::INFINITY, f64::min), seconds().fold(f64::NEG_INFINITY, f64::max))
}

/// Of two scenes played before the same bar, the one played last is heard at it.
#[test]
fn the_last_of_two_scenes_played_before_a_bar_is_the_one_heard() {
    let mut playing = playing_on_clock(|_| {});
    play_on(&mut playing, EARLY_IN_THE_BAR);
    play_scene(&mut playing.0, SECOND);
    play_scene(&mut playing.0, THIRD);
    play_on(&mut playing, PAST_THE_BAR);
    assert_eq!(playing.0.session.playback.transport().playing_scenes(), [THIRD]);
}

/// A scene played while one whose tempo ramps plays starts where that one's next bar does.
#[test]
fn a_scene_played_over_a_tempo_ramp_starts_on_the_bar() {
    let ramped = || {
        let mut playing = playing_on_clock(|window| {
            edit(
                window,
                &FIRST_SCENE,
                scene::TEMPO_IN.end.id(),
                FieldEdit::Type(&RAMP_END.to_string()),
            );
            edit(
                window,
                &FIRST_SCENE,
                scene::TEMPO_IN.over.id(),
                FieldEdit::Type(&RAMP_BARS.to_string()),
            );
        });
        play_on(&mut playing, EARLY_IN_THE_BAR);
        playing
    };
    let mut alone = ramped();
    play_on(&mut alone, PAST_THE_BAR);
    let second_bar =
        sent_of(&alone.0, FIRST).into_iter().find(|event| event.whole.to_float() == 1.0);
    let mut launched = ramped();
    play_scene(&mut launched.0, SECOND);
    play_on(&mut launched, PAST_THE_BAR);
    let (start, _) = moments(&sent_of(&launched.0, SECOND));
    let bar = second_bar.expect("a note on the second bar").seconds;
    assert!((start - bar).abs() < SAME_MOMENT, "started at {start}, the bar at {bar}");
}

/// The tests' set, its first track playing through a device with a Latency in milliseconds, played.
fn playing_through_device(latency: i64) -> (UiWindow, TestClock) {
    connect_test_ports(&[DEVICE_NAME]);
    playing_on_clock(|window| {
        let document = &mut window.session.document;
        let port = Some(DEVICE_NAME.to_string());
        let mut device = MidiDevice::new(DEVICE_NAME, port).expect("the device's settings");
        device.set(&LATENCY, Some(latency)).expect("a latency that a device takes");
        add_midi_device(document, device);
        let first = tracks(document)[0];
        change_instrument(document, first, |held| play_through_device(held, DEVICE_NAME));
    })
}

/// The events sent of a scene to the device, and those that llamatron's own sound plays.
fn sent_outside_and_inside(
    window: &UiWindow,
    scene: usize,
) -> (Vec<TimelineEvent>, Vec<TimelineEvent>) {
    sent_of(window, scene).into_iter().partition(|event| event.port == DEVICE_NAME)
}

/// A song played from silence starts after its slowest device's Latency, at once where no device has one, so that the
/// device is sent its first notes early and none late.
#[test]
fn a_song_played_from_silence_leaves_a_slow_device_its_latency() {
    for (milliseconds, latency) in LATENCIES {
        let (window, clock) = playing_through_device(milliseconds);
        let (outside, inside) = sent_outside_and_inside(&window, FIRST);
        let now = clock.seconds();
        let ((sent, _), (heard, _)) = (moments(&outside), moments(&inside));
        assert!(sent >= now, "{milliseconds} ms: the device's first note is sent at {sent}");
        let start = now + latency;
        assert!((start..start + AT_ONCE).contains(&heard), "{milliseconds} ms: heard at {heard}");
    }
}

/// A scene played over another ends that one's notes on a device its Latency before the bar, at the bar where it has
/// none, so that the device sounds none of them after the bar.
#[test]
fn a_scene_played_over_another_ends_its_notes_on_a_slow_device_a_latency_before_the_bar() {
    for (milliseconds, latency) in LATENCIES {
        let mut playing = playing_through_device(milliseconds);
        play_on(&mut playing, EARLY_IN_THE_BAR);
        play_scene(&mut playing.0, SECOND);
        play_on(&mut playing, PAST_THE_BAR);
        let (_, inside) = sent_outside_and_inside(&playing.0, SECOND);
        let (outside, _) = sent_outside_and_inside(&playing.0, FIRST);
        let ((bar, _), (_, last)) = (moments(&inside), moments(&outside));
        let end = bar - latency;
        assert!((last - end).abs() < SAME_MOMENT, "{milliseconds} ms: ends at {last}, not {end}");
    }
}
