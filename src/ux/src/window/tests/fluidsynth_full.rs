// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's tests' scenario of a song whose melodic tracks fill FluidSynth's channels, built through the model's own
//! operations and settings, from which the tests meet the FluidSynth limit as a person does.

use llamatron_core::data::Data;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::addressed::AddressedObject as _;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::{InstrumentRef, TrackRef};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::fluidsynth_tracks::MOST_FLUIDSYNTH_TRACKS;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::SOUND_ENGINE;
use llamatron_model::objects::song::ADD_TRACK;
use llamatron_model::objects::track::{Track, MUTE};

use crate::testing::test_window;
use crate::window::UiWindow;

/// A track's Mute, on and off.
const MUTED: bool = true;
const HEARD: bool = false;

/// The window on the tests' set, its song given melodic tracks until it has one more than FluidSynth has channels:
/// every melodic track but the last of those plays through FluidSynth and is heard; the last, returned with the first,
/// is heard on no engine; any further melodic track is muted.
pub(in crate::window) struct UiFluidsynthFull {
    pub(in crate::window) window: UiWindow,
    pub(in crate::window) first: TrackId,
    pub(in crate::window) more: TrackId,
}

impl UiFluidsynthFull {
    pub(in crate::window) fn new() -> Option<UiFluidsynthFull> {
        let mut window = test_window();
        while melodic_tracks(&window).len() <= MOST_FLUIDSYNTH_TRACKS {
            let target = Target::NewTrack { after: None, is_drums: false };
            window.run_operation(&ADD_TRACK, Request::new(target));
        }
        let tracks = melodic_tracks(&window);
        let (full, rest) = tracks.split_at(MOST_FLUIDSYNTH_TRACKS);
        let more = *rest.first()?;
        let mut full_song = UiFluidsynthFull { window, first: *full.first()?, more };
        for track in &tracks {
            full_song.store_mute(*track, MUTED).ok()?;
        }
        for track in full {
            full_song.give_engine(*track, SoundEngine::Fluidsynth).ok()?;
            full_song.store_mute(*track, HEARD).ok()?;
        }
        full_song.give_engine(more, SoundEngine::Off).ok()?;
        full_song.store_mute(more, HEARD).ok()?;
        Some(full_song)
    }

    /// A track's instrument given an engine, as its Engine field stores a choice; refused as the field refuses it.
    pub(in crate::window) fn give_engine(
        &mut self,
        track: TrackId,
        engine: SoundEngine,
    ) -> Result<(), Refused> {
        let change = |scope: &mut EditScope<'_>| {
            let owner = InstrumentOwner { song: &scope.song, track };
            let instrument = InstrumentRef { name: owner.key() };
            let chosen = SOUND_ENGINE.kind().to_plain(&engine).into_data();
            instrument.write(scope, SOUND_ENGINE.id(), chosen)
        };
        self.window.session.edit(|scope, _| change(scope))
    }

    /// A track's Mute stored, as its field stores it; refused as the field refuses it.
    fn store_mute(&mut self, track: TrackId, is_muted: bool) -> Result<(), Refused> {
        let muted = Some(Data::Bool(is_muted));
        let change =
            |scope: &mut EditScope<'_>| TrackRef { id: track }.write(scope, MUTE.id(), muted);
        self.window.session.edit(|scope, _| change(scope))
    }
}

/// The song's melodic tracks, in the file's order.
fn melodic_tracks(window: &UiWindow) -> Vec<TrackId> {
    let song = window.session.document.song();
    song.tracks().iter().filter(|track| !track.is_drum()).map(Track::id).collect()
}
