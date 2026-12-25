// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the sound engine is told before its first note, the same for everything that plays: the song, a Listen, the
//! keys of a MIDI keyboard and the WAV export. The play's seed, each built-in instrument's sound and the song's mixers
//! come first; then each built-in instrument is told that playback starts, and the tempo it starts at.

use llamatron_backend::fluid::FLUID_CHANNELS;
use llamatron_backend::mixers::{OutsideSound, OUTSIDE_SOUNDS};
use llamatron_backend::protocol::live::PortKind;
use llamatron_backend::protocol::offline::RenderRequest;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_document::Document;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::{Instrument, MIXER};
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::mixers::FIRST_SUBMIXER;
use llamatron_synthesis::song_mixers::OutsideSounds;
use llamatron_synthesis::synth::sound::settings::FULL_VOLUME;

use crate::realtime::timeline::{tempo_controls, ControlValue, TrackOutput, PLAY_STARTED};
use crate::realtime::transport::{built_in_place, instrument, opened_port};
use crate::sound_spec::{
    mixers_spec, outside_effects, outside_volume, sound_seed, synth_spec, SetGiven,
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
    routes.iter().filter_map(|(track, route)| routed_instrument(document, *track, route)).collect()
}

/// The instrument a track's route plays: a built-in route's by the name it carries, any other the track's own; none
/// where the set has none.
pub(crate) fn routed_instrument<'a>(
    document: &'a Document,
    track: TrackId,
    route: &TrackOutput,
) -> Option<RoutedInstrument<'a>> {
    let instrument = match &route.sound {
        Some(name) => instrument(document, name),
        None => document.song().track_instrument(track),
    }?;
    Some(RoutedInstrument { route: route.clone(), instrument })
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
        let mixers = mixers_spec(document.song(), &outside_sounds(played))?;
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

/// What each outside sound, each FluidSynth channel from 0 and then each plugin's slot, plays into: the submixer the
/// instrument on it chose, counted from 1, that instrument's effect blocks and its Volume; the first submixer, no
/// effects and full level for one nothing plays. The lists reach as far as the last plugin's slot played, and no
/// further.
pub fn outside_sounds(played: &[RoutedInstrument<'_>]) -> OutsideSounds {
    let places: Vec<(usize, &Instrument)> = played
        .iter()
        .filter_map(|RoutedInstrument { route, instrument }| {
            Some((outside_index(route)?, *instrument))
        })
        .collect();
    let count = places.iter().map(|(index, _)| index + 1).fold(FLUID_CHANNELS, usize::max);
    let mut sounds = OutsideSounds {
        submixers: vec![FIRST_SUBMIXER; count],
        effects: vec![Data::List(Vec::new()); count],
        volumes: vec![FULL_VOLUME; count],
    };
    for (index, instrument) in places {
        sounds.submixers[index] = instrument.get(&MIXER);
        sounds.effects[index] = outside_effects(instrument);
        sounds.volumes[index] = outside_volume(instrument);
    }
    sounds
}

/// The place among the outside sounds of what a route plays through: a FluidSynth channel, or a plugin's slot after
/// them; none for any other route.
fn outside_index(route: &TrackOutput) -> Option<usize> {
    let sound = match opened_port(&route.port).kind {
        PortKind::FluidSynth => OutsideSound::FluidChannel(usize::try_from(route.channel).ok()?),
        PortKind::Plugin { slot } => OutsideSound::Plugin(slot),
        PortKind::Midi | PortKind::BuiltIn { .. } => return None,
    };
    Some(sound.index()).filter(|index| *index < OUTSIDE_SOUNDS)
}
