// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The track's own behavior beyond one setting: its two octaves never cross, and a drum track's notes never move.

use llamatron_core::editing::word::ClosedSet;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::sound::SynthSound;

use super::*;
use crate::objects::choices::sound_engine::SoundEngine;
use crate::objects::instrument::{SOUND, SOUND_ENGINE};
use crate::objects::setlist::Setlist;

/// The octaves the made-up track reaches, and a transposition.
const LOW: i64 = 3;
const HIGH: i64 = 5;
const UP_A_THIRD: i64 = 2;

/// The made-up track's name.
mod test_names {
    pub(super) const NAME_OF_TRACK: &str = "lead";
}
use test_names::NAME_OF_TRACK;

/// A new track of a type, the song's first, playing an instrument.
fn made(kind: TrackType, instrument: Instrument) -> Track {
    Track::new(TrackId::new(1), NAME_OF_TRACK, kind, instrument)
}

fn track(kind: TrackType) -> Track {
    made(kind, Instrument::off())
}

#[test]
fn a_lowest_octave_above_the_highest_is_refused_and_the_track_unchanged() {
    let mut track = track(TrackType::Normal);
    assert!(track.set_octave(&HIGHEST_OCTAVE, Some(HIGH)).is_ok());
    assert!(track.set_octave(&LOWEST_OCTAVE, Some(LOW)).is_ok());
    let before = track.clone();
    assert!(track.set_octave(&LOWEST_OCTAVE, Some(HIGH + 1)).is_err());
    assert!(track.set_octave(&HIGHEST_OCTAVE, Some(LOW - 1)).is_err());
    assert_eq!(track, before);
    let set = Setlist::empty().expect("an empty set");
    let read = Track::from_data(&track.to_data(), &set).expect("a track it wrote reads");
    assert_eq!((read.own(&LOWEST_OCTAVE), read.own(&HIGHEST_OCTAVE)), (Some(LOW), Some(HIGH)));
}

/// The type of a track's built-in synth's oscillators, as it plays.
fn oscillators_of(track: &Track) -> String {
    let sound =
        track.own_instrument().own(&SOUND).unwrap_or_else(|| SynthSound::from_data(&Data::Null));
    sound.part_type(spec::OSCILLATORS)
}

/// A built-in synth's instrument whose sound holds oscillators of a type, or no sound at all.
fn built_in(oscillators: Option<&str>) -> Instrument {
    let kind = (SOUND_ENGINE.name(), Data::text(SoundEngine::Synth.word()));
    let typed = |name: &str| Data::map_of(vec![(spec::TYPE, Data::text(name))]);
    let sound = oscillators.map(|name| Data::map_of(vec![(spec::OSCILLATORS, typed(name))]));
    let mut pairs = vec![kind];
    pairs.extend(sound.map(|sound| (SOUND.name(), sound)));
    Instrument::from_data(&Data::map_of(pairs)).expect("a built-in synth")
}

/// Every type of track, read with each type of oscillators or with no sound, made new or handed the instrument, plays
/// a type it takes: the one held where taken, else the first its picker offers, a drum track's MechaDrum's single voice
/// and a kit track's MechaDrum's kit.
#[test]
fn every_type_of_track_plays_only_oscillators_it_takes() {
    let set = Setlist::empty().expect("an empty set");
    let held = oscillators::REGISTRY.iter().map(|entry| Some(entry.name)).chain([None]);
    for oscillators in held {
        for kind in [TrackType::Normal, TrackType::Drum, TrackType::Kit] {
            let mut data = made(kind, Instrument::off()).to_data();
            data.set(TrackWords::INSTRUMENT, built_in(oscillators).to_data());
            let read = Track::from_data(&data, &set).expect("the track reads");
            let mut handed = made(kind, Instrument::off());
            handed.set_instrument(built_in(oscillators));
            let tracks = [read, made(kind, built_in(oscillators)), handed];
            let takes = kind.takes();
            let expected = match oscillators {
                Some(name) if oscillators::is_taken(name, takes) => name,
                _ => oscillators::first_taken(takes),
            };
            for track in tracks {
                assert_eq!(oscillators_of(&track), expected, "{kind:?} {oscillators:?}");
            }
        }
    }
    assert_eq!(oscillators::first_taken(TrackType::Drum.takes()), spec::DRUM);
    assert_eq!(oscillators::first_taken(TrackType::Kit.takes()), spec::KIT);
}

/// A new track's instrument is the built-in synth playing the first oscillators its type takes, and an instrument that
/// is not the built-in synth keeps its sound as it is.
#[test]
fn a_new_tracks_instrument_starts_on_the_first_oscillators_its_type_takes() {
    for kind in [TrackType::Normal, TrackType::Drum, TrackType::Kit] {
        let track = made(kind, Instrument::starting(kind));
        assert_eq!(track.own_instrument().get(&SOUND_ENGINE), SoundEngine::Synth);
        assert_eq!(oscillators_of(&track), oscillators::first_taken(kind.takes()));
    }
    let mut sampled = built_in(Some(oscillators::first_taken(TrackType::Normal.takes())));
    sampled.set(&SOUND_ENGINE, Some(SoundEngine::Fluidsynth)).expect("a sound engine");
    let track = made(TrackType::Drum, sampled.clone());
    assert_eq!(track.own_instrument(), &sampled);
}

#[test]
fn a_drum_track_plays_no_transposition_whatever_it_holds() {
    for (kind, played) in [(TrackType::Normal, UP_A_THIRD), (TrackType::Drum, 0)] {
        let mut track = track(kind);
        assert!(track.set(&TRANSPOSE, Some(UP_A_THIRD)).is_ok());
        assert_eq!(track.transpose(), played);
    }
}

/// A track whose instrument is switched off and holds nothing else writes no instrument, as one that never had one.
#[test]
fn an_instrument_switched_off_holding_nothing_is_left_out_of_the_file() {
    let mut track = track(TrackType::Normal);
    assert!(track.instrument_mut().set(&SOUND_ENGINE, Some(SoundEngine::Off)).is_ok());
    assert!(track.to_data().get(TrackWords::INSTRUMENT).is_none());
}
