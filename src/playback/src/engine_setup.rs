// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the sound engine is told before its first note, the same for everything that plays: the song, a Listen, the
//! keys of a MIDI keyboard and the WAV export. The play's seed, each built-in instrument's sound and the song's mixers
//! come first; then each built-in instrument is told that playback starts, and the tempo it starts at.

use llamatron_backend::fluid::FLUID_CHANNELS;
use llamatron_backend::protocol::offline::RenderRequest;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_document::Document;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::{Instrument, MIXER};
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::mixers::FIRST_SUBMIXER;

use crate::realtime::timeline::{tempo_controls, ControlValue, TrackOutput, PLAY_STARTED};
use crate::realtime::transport::{built_in_place, fluidsynth_port, instrument};
use crate::sound_spec::{
    fluid_channel_effects, mixers_spec, sound_seed, synth_spec, FluidChannels, SetGiven,
};

/// A built-in route's port and channel, with the sound it plays as the backend compiles it.
pub(crate) type RouteSound = ((String, i64), Data);

/// An instrument and the route it plays through.
pub struct RoutedInstrument<'a> {
    pub route: TrackOutput,
    pub instrument: &'a Instrument,
}

/// The instrument each of a song's routes plays: a built-in route's by the name it carries, any other its track's own.
pub fn routed_instruments<'a>(
    document: &'a Document,
    routes: &[(TrackId, TrackOutput)],
) -> Vec<RoutedInstrument<'a>> {
    let instrument_of = |track: TrackId, route: &TrackOutput| match &route.sound {
        Some(name) => instrument(document, name),
        None => document.song().track_instrument(track),
    };
    let routed = |(track, route): &(TrackId, TrackOutput)| {
        let instrument = instrument_of(*track, route)?;
        Some(RoutedInstrument { route: route.clone(), instrument })
    };
    routes.iter().filter_map(routed).collect()
}

/// A play's seed as its sound takes it, the sound of each built-in route, and the song's mixers.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EngineSetup {
    pub(crate) seed: PlaySeed,
    pub(crate) sounds: Vec<RouteSound>,
    pub(crate) mixers: Data,
}

impl EngineSetup {
    /// The setup of a document's song playing some instruments through their routes from a play's seed; refused where a
    /// sound or the mixers cannot be compiled.
    pub(crate) fn new(
        document: &Document,
        played: &[RoutedInstrument<'_>],
        seed: i64,
    ) -> Result<EngineSetup, ValueError> {
        let mut sounds: Vec<RouteSound> = Vec::new();
        for RoutedInstrument { route, instrument } in played {
            let place = (route.port.clone(), route.channel);
            if route.sound.is_none() || sounds.iter().any(|(taken, _)| *taken == place) {
                continue;
            }
            let given = SetGiven::of(document.setlist(), instrument);
            sounds.push((place, synth_spec(instrument, given)?));
        }
        let mixers = mixers_spec(document.song(), &fluid_channels(played))?;
        Ok(EngineSetup { seed: sound_seed(seed), sounds, mixers })
    }

    /// The setup as the offline renderer is asked for it.
    pub(crate) fn into_requests(self) -> Vec<RenderRequest> {
        let mut requests =
            vec![RenderRequest::PlaySeed(self.seed), RenderRequest::Mixers(self.mixers)];
        for ((port, channel), sound) in self.sounds {
            let number = built_in_place(&port, channel);
            requests.extend(number.map(|number| RenderRequest::Instrument { number, sound }));
        }
        requests
    }
}

/// What a built-in instrument is told as playback of it starts from silence, before its first note: that it starts, then
/// the tempo it starts at.
pub(crate) fn start_controls(tempo: f64) -> Vec<ControlValue> {
    let mut controls = vec![ControlValue::new(PLAY_STARTED)];
    controls.extend(tempo_controls(tempo));
    controls
}

/// What each FluidSynth channel, counted from 0, plays into: the submixer the instrument on it chose, counted from 1,
/// and that instrument's effect blocks; the first submixer and no effects for a channel nothing plays.
pub fn fluid_channels(played: &[RoutedInstrument<'_>]) -> FluidChannels {
    let port = fluidsynth_port();
    let mut channels = FluidChannels {
        submixers: vec![FIRST_SUBMIXER; FLUID_CHANNELS],
        effects: vec![Data::List(Vec::new()); FLUID_CHANNELS],
    };
    for RoutedInstrument { route, instrument } in played {
        let place = usize::try_from(route.channel).ok().filter(|place| *place < FLUID_CHANNELS);
        let Some(place) = place.filter(|_| route.port == port) else {
            continue;
        };
        channels.submixers[place] = instrument.get(&MIXER);
        channels.effects[place] = fluid_channel_effects(instrument);
    }
    channels
}
