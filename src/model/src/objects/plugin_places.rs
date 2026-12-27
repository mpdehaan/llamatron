// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A place that plays through a plugin, a track's instrument or a plugin effect of a track's instrument or of a mixer,
//! by ids that a rename of the song and a move to another FX slot leave as they are, so that the plugin's process stays
//! with it through both, in the set and in every step of its undo history; and the changes a loaded plugin and its
//! saved state make there.

use llamatron_core::editing::value_error::ValueError;
use llamatron_synthesis::effects::plugin::PluginEffectSettings;
use llamatron_synthesis::effects::EFFECT_BLOCKS;
use llamatron_synthesis::mixers::MixerPlace;
use llamatron_synthesis::plugins::SavedPluginState;

use crate::addresses::sound_addresses::SoundOwner;
use crate::objects::ids::{SongId, TrackId};
use crate::objects::instrument::owner::{instrument_label, InstrumentOwner};
use crate::objects::instrument::Instrument;
use crate::objects::plugin_effects::PluginEffectPlace;
use crate::objects::setlist::Setlist;

/// Whose effect block a plugin effect is: a track's instrument's, or a mixer's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectOwner {
    Track(TrackId),
    Mixer(MixerPlace),
}

impl EffectOwner {
    /// The owner of a sound's effect blocks; none for an instrument that no track has.
    pub fn from_sound_owner(owner: &SoundOwner) -> Option<EffectOwner> {
        match owner {
            SoundOwner::Instrument(key) => {
                InstrumentOwner::of_key(key).map(|owner| EffectOwner::Track(owner.track))
            }
            SoundOwner::Mixer(place) => Some(EffectOwner::Mixer(*place)),
        }
    }

    /// The sound's owner in the song of a name.
    fn sound_owner(self, song: &str) -> SoundOwner {
        match self {
            EffectOwner::Track(track) => {
                SoundOwner::Instrument(InstrumentOwner { song, track }.key())
            }
            EffectOwner::Mixer(place) => SoundOwner::Mixer(place),
        }
    }
}

/// A place that plays through a plugin: a track's instrument, which plays it as a synth, or a plugin effect, by its id
/// among the effect blocks of its owner's sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginPlace {
    Synth { song: SongId, track: TrackId },
    Effect { song: SongId, owner: EffectOwner, id: i64 },
}

impl PluginPlace {
    /// The place of an instrument in a set, by the instrument's key; none where the set has no such instrument.
    pub fn from_instrument_key(setlist: &Setlist, key: &str) -> Option<PluginPlace> {
        let owner = InstrumentOwner::of_key(key)?;
        Some(PluginPlace::Synth { song: setlist.song(owner.song)?.id(), track: owner.track })
    }

    /// The name its song has in a set now; none where the set has no such song.
    fn song_name(self, setlist: &Setlist) -> Option<&str> {
        let (PluginPlace::Synth { song, .. } | PluginPlace::Effect { song, .. }) = self;
        setlist.song_name_of(song)
    }

    /// The key now of the track's instrument that it is; none for a plugin effect, or where the song is gone.
    fn instrument_key(self, setlist: &Setlist) -> Option<String> {
        let PluginPlace::Synth { track, .. } = self else { return None };
        Some(InstrumentOwner { song: self.song_name(setlist)?, track }.key())
    }

    /// The track's instrument that it is, in a set; none for a plugin effect, or where the track is gone.
    pub fn instrument(self, setlist: &Setlist) -> Option<&Instrument> {
        let PluginPlace::Synth { track, .. } = self else { return None };
        setlist.song(self.song_name(setlist)?)?.track(track).map(|track| track.own_instrument())
    }

    /// The effect block it is in now in a set; none for a track's instrument, or where the plugin effect is gone.
    fn effect_block(self, setlist: &Setlist) -> Option<PluginEffectPlace> {
        let PluginPlace::Effect { owner, .. } = self else { return None };
        let song = self.song_name(setlist)?;
        let owner = owner.sound_owner(song);
        let blocks =
            (1..=EFFECT_BLOCKS).map(|number| PluginEffectPlace { owner: owner.clone(), number });
        let mut found = blocks.filter(|block| block.plugin_place(setlist, song) == Some(self));
        found.next()
    }

    /// Its plugin effect's settings in a set; none for a track's instrument, or where the plugin effect is gone.
    pub fn effect_settings(self, setlist: &Setlist) -> Option<PluginEffectSettings> {
        self.effect_block(setlist)?.settings(setlist, self.song_name(setlist)?)
    }

    /// The plugin it plays through in a set, by its name, where one is chosen.
    pub fn plugin(self, setlist: &Setlist) -> Option<String> {
        match self {
            PluginPlace::Synth { .. } => self.instrument(setlist)?.played_plugin(),
            PluginPlace::Effect { .. } => {
                self.effect_block(setlist)?.plugin(setlist, self.song_name(setlist)?)
            }
        }
    }

    /// What a person sees the owner of its sound called: a track or a mixer; nothing where the place is gone.
    pub fn owner_label(self, setlist: &Setlist) -> String {
        let instrument = self.instrument_key(setlist).map(|key| instrument_label(setlist, &key));
        let effect = || self.effect_block(setlist).map(|block| block.owner.label(setlist));
        instrument.or_else(effect).unwrap_or_default()
    }

    /// Play through a plugin that has loaded, by its name and its class, from its own starting state; refused where
    /// either is not one its settings take; nothing where the place is gone.
    pub fn use_plugin(
        self,
        setlist: &mut Setlist,
        (name, class): (&str, &str),
    ) -> Result<(), ValueError> {
        if let Some(key) = self.instrument_key(setlist) {
            return setlist.change_instrument(&key, |held| held.use_plugin(name, class));
        }
        let song = self.song_name(setlist).map(str::to_string);
        match self.effect_block(setlist).zip(song) {
            Some((block, song)) => block.use_plugin(setlist, &song, (name, class)),
            None => Ok(()),
        }
    }

    /// Save the state a plugin gave, where the place plays through that plugin (3957 A).
    pub fn save_plugin_state(self, setlist: &mut Setlist, state: &SavedPluginState) {
        if let Some(key) = self.instrument_key(setlist) {
            let save = |instrument: &mut Instrument| {
                instrument.save_plugin_state(state);
                Ok(())
            };
            // The saving refuses nothing.
            let _ = setlist.change_instrument(&key, save);
            return;
        }
        let song = self.song_name(setlist).map(str::to_string);
        if let Some((block, song)) = self.effect_block(setlist).zip(song) {
            block.save_plugin_state(setlist, &song, state);
        }
    }
}
