// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A drum track through FluidSynth sounds where its Pan places it, alike in the song, by Listen and from a MIDI
//! keyboard's keys.

use std::collections::BTreeSet;

use llamatron_document::testing::test_names::OTHER;
use llamatron_math::constants::units::PAIR;
use llamatron_midi::{CONTROL_CHANGE, DRUM_CHANNEL, PAN_CONTROL};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::{PAN, SOUND_ENGINE};
use llamatron_model::objects::track;
use llamatron_playback::realtime::keys::KeyEngine;
use llamatron_playback::realtime::timeline::TimelineEvent;

use super::on_a_clock::{play_on, playing_on_clock};
use super::silent_tracks::{change_instrument, tracks, use_computer_with, UiFluidsynthPresence};
use super::*;
use crate::window::keyboard_keys_tests::pressed;

/// The Pan the drums are given, in percent from the left, and the value of the pan controller that says so.
const PAN_TO_THE_LEFT: i64 = 20;
const PAN_SENT: i64 = 25;
/// The key pressed, General MIDI's bass drum; and how many steps of the clock take the song into its first bar.
const BASS_DRUM: u8 = 36;
const INTO_THE_SONG: usize = 4;

fn drum_tracks(document: &Document) -> Vec<TrackId> {
    let is_drum =
        |track: &TrackId| document.song().track(*track).is_some_and(track::Track::is_drum);
    tracks(document).into_iter().filter(is_drum).collect()
}

fn play_through_fluidsynth(document: &mut Document, track: TrackId, pan: i64) {
    change_instrument(document, track, |held| {
        held.set(&SOUND_ENGINE, Some(SoundEngine::Fluidsynth))?;
        held.set(&PAN, Some(pan))
    });
}

/// Every drum track of the song played through FluidSynth, panned to the left; and the first of them.
fn pan_drums_on_fluidsynth(window: &mut UiWindow) -> TrackId {
    let document = &mut window.session.document;
    let drums = drum_tracks(document);
    for track in &drums {
        play_through_fluidsynth(document, *track, PAN_TO_THE_LEFT);
    }
    *drums.first().expect("the song has a drum track")
}

/// The song's first drum track and a copy of it, made right after it.
fn drum_track_and_its_copy(document: &mut Document) -> [TrackId; PAIR] {
    let first = *drum_tracks(document).first().expect("the song has a drum track");
    let song = document.current_song_name().to_string();
    let mut copy = None;
    document.change_set(|set| {
        copy = set.song_mut(&song).and_then(|song| song.copy_track(first, OTHER));
    });
    [first, copy.expect("the track is copied")]
}

#[test]
fn each_fluidsynth_drum_track_is_placed_by_its_own_pan() {
    use_computer_with(UiFluidsynthPresence::Installed);
    // The Pan each is given, in percent from the left, and the value of the pan controller that says so.
    let pans = [(0, 0), (100, 127)];
    let mut drums = None;
    let mut playing = playing_on_clock(|window| {
        let document = &mut window.session.document;
        let tracks = drum_track_and_its_copy(document);
        for (track, (pan, _)) in tracks.iter().zip(pans) {
            play_through_fluidsynth(document, *track, pan);
        }
        drums = Some(tracks);
    });
    play_on(&mut playing, INTO_THE_SONG);
    let sent = playing.0.session.playback.transport().sent_events();
    for (track, (_, expected)) in drums.expect("two drum tracks").iter().zip(pans) {
        let of_track = sent.iter().find(|event| event.tag.track == *track);
        let played = of_track.expect("the drum is played");
        let is_placed = |event: &&TimelineEvent| {
            (&event.port, event.channel) == (&played.port, played.channel)
                && event.kind == i64::from(CONTROL_CHANGE)
                && event.number == i64::from(PAN_CONTROL)
        };
        let placed: BTreeSet<i64> = sent.iter().filter(is_placed).map(|each| each.value).collect();
        assert_eq!(placed, BTreeSet::from([expected]), "{} {}", played.port, played.channel);
    }
}

/// Where the pan messages among some events place FluidSynth's drums.
fn drums_placed(sent: &[TimelineEvent]) -> BTreeSet<i64> {
    let places_drums = |event: &&TimelineEvent| {
        event.channel == i64::from(DRUM_CHANNEL)
            && event.kind == i64::from(CONTROL_CHANGE)
            && event.number == i64::from(PAN_CONTROL)
    };
    sent.iter().filter(places_drums).map(|event| event.value).collect()
}

#[test]
fn a_fluidsynth_drum_is_heard_at_its_pan_in_the_song_by_listen_and_from_a_keyboard() {
    use_computer_with(UiFluidsynthPresence::Installed);
    let mut drums = None;
    let mut playing = playing_on_clock(|window| drums = Some(pan_drums_on_fluidsynth(window)));
    play_on(&mut playing, INTO_THE_SONG);
    let (mut window, _) = playing;
    let panned = BTreeSet::from([PAN_SENT]);
    let track = drums.expect("the drums are panned");
    assert_eq!(drums_placed(window.session.playback.transport().sent_events()), panned);
    window.perform(choose(Command::Stop));

    assert!(window.open(PageAddress::Track { track }));
    window.perform(choose(Command::Listen));
    let listened = drums_placed(window.session.playback.preview().sent_events());
    window.perform(choose(Command::Stop));
    window.take_key(pressed(BASS_DRUM));
    let engine = window.session.playback.key_transport(KeyEngine::Song);
    let from_the_keys = drums_placed(engine.sent_events());
    assert_eq!([&listened, &from_the_keys], [&panned, &panned], "Listen, then the keys");
}
