// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The plugin effects of a song: each effect block whose effect is Plugin (VST3), of its tracks' own instruments and
//! of its mixers, by its place, with the key its plugin's process is found by, and the changes a loaded plugin and its
//! saved state make to it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_synthesis::constants::spec::{EFFECTS, MASTER};
use llamatron_synthesis::effects::plugin::PluginEffectSettings;
use llamatron_synthesis::effects::EFFECT_BLOCKS;
use llamatron_synthesis::instrument_spec::MIXER;
use llamatron_synthesis::mixers::{MixerPlace, FIRST_SUBMIXER};
use llamatron_synthesis::plugins::{self, SavedPluginState, PLUGIN};

use crate::addresses::rows_address::RowsAddress;
use crate::addresses::sound_addresses::{SoundOwner, VoicePlace};
use crate::objects::ids::TrackId;
use crate::objects::instrument::owner::InstrumentOwner;
use crate::objects::setlist::Setlist;

/// A character no name typed or read from a file has, which parts a key.
const KEY_MARK: char = '\u{3}';

/// One effect block of a song's sound, by whose sound it is (an instrument by its key, or one of the song's mixers)
/// and its number, counted from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginEffectPlace {
    pub owner: SoundOwner,
    pub number: usize,
}

impl PluginEffectPlace {
    /// The block a page's rows are of, where they are an effect block's own rows or its effect's settings; none for
    /// any other rows.
    pub fn of_rows(rows: &RowsAddress) -> Option<PluginEffectPlace> {
        match rows {
            RowsAddress::SoundItem { owner, list: EFFECTS, number } => {
                Some(PluginEffectPlace { owner: owner.clone(), number: *number })
            }
            RowsAddress::VoicePart(part) => {
                let VoicePlace::Item { list: EFFECTS, number } = part.place else { return None };
                Some(PluginEffectPlace { owner: part.owner.clone(), number })
            }
            _ => None,
        }
    }

    /// The key its plugin's process is found by, on a song: its owner's and its number.
    pub fn key(&self, song: &str) -> String {
        let owner = match &self.owner {
            SoundOwner::Instrument(key) => key.clone(),
            SoundOwner::Mixer(MixerPlace::Master) => format!("{song}{KEY_MARK}{MASTER}"),
            SoundOwner::Mixer(MixerPlace::Submixer(index)) => format!("{song}{KEY_MARK}{index}"),
        };
        format!("{owner}{KEY_MARK}{}", self.number)
    }

    /// Its block's plugin effect settings in a set, on a song, where its effect is Plugin (VST3).
    pub fn settings(&self, setlist: &Setlist, song: &str) -> Option<PluginEffectSettings> {
        let sound = self.owner.sound(setlist, song)?;
        PluginEffectSettings::of_block(&sound.item(EFFECTS, self.number))
    }

    /// The plugin it plays through, by its name, where one is chosen.
    pub fn plugin(&self, setlist: &Setlist, song: &str) -> Option<String> {
        self.settings(setlist, song)?.own(&PLUGIN)
    }

    /// Play through a plugin that has loaded as an effect, by its name and its class, from its own starting state at
    /// a Mix of 100%; refused where either is not one the settings take; nothing where the block is no plugin effect.
    pub fn use_plugin(
        &self,
        setlist: &mut Setlist,
        song: &str,
        (name, class): (&str, &str),
    ) -> Result<(), ValueError> {
        self.change(setlist, song, |settings| settings.use_plugin(name, class))
    }

    /// Save the state a plugin gave, where it plays through that plugin (3957 A).
    pub fn save_plugin_state(&self, setlist: &mut Setlist, song: &str, state: &SavedPluginState) {
        if self.plugin(setlist, song).as_deref() != Some(state.plugin.as_str()) {
            return;
        }
        let save = |settings: &mut PluginEffectSettings| {
            plugins::save_plugin_state(settings, state);
            Ok(())
        };
        // The saving refuses nothing.
        let _ = self.change(setlist, song, save);
    }

    /// Store a change of its block's plugin effect settings in a set, on a song.
    fn change(
        &self,
        setlist: &mut Setlist,
        song: &str,
        change: impl FnOnce(&mut PluginEffectSettings) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let Some(sound) = self.owner.sound(setlist, song) else { return Ok(()) };
        let block = sound.item(EFFECTS, self.number);
        let Some(mut settings) = PluginEffectSettings::of_block(&block) else { return Ok(()) };
        change(&mut settings)?;
        let changed = sound.with_item(EFFECTS, self.number, settings.into_block(&block));
        self.owner.store_in_set(setlist, song, &changed)
    }
}

/// The plugin effects of a song that a track's sound passes through on its way out: its instrument's own, then its
/// submixer's, then the master's, each in its blocks' order; none for a track the song does not have.
pub fn track_plugin_effects(
    setlist: &Setlist,
    song: &str,
    track: TrackId,
) -> Vec<PluginEffectPlace> {
    let Some(owner) = setlist.song(song).and_then(|held| held.instrument_owner(track)) else {
        return Vec::new();
    };
    let key = InstrumentOwner { song, track: owner }.key();
    let submixer = setlist.instrument(&key).map(|instrument| instrument.get(&MIXER));
    let is_on_way = |place: &PluginEffectPlace| match &place.owner {
        SoundOwner::Instrument(own) => *own == key,
        SoundOwner::Mixer(MixerPlace::Master) => true,
        SoundOwner::Mixer(MixerPlace::Submixer(index)) => {
            i64::try_from(*index).ok().map(|index| index + FIRST_SUBMIXER) == submixer
        }
    };
    song_plugin_effects(setlist, song).into_iter().filter(is_on_way).collect()
}

/// The plugin effect of a song whose process a key finds; none where no plugin effect has that key.
pub fn plugin_effect_of_key(setlist: &Setlist, song: &str, key: &str) -> Option<PluginEffectPlace> {
    song_plugin_effects(setlist, song).into_iter().find(|place| place.key(song) == key)
}

/// Every plugin effect of a song, a plugin chosen or not: its tracks' own instruments' first, in the tracks' order,
/// then its mixers', each in its blocks' order.
pub fn song_plugin_effects(setlist: &Setlist, song: &str) -> Vec<PluginEffectPlace> {
    let Some(held) = setlist.song(song) else { return Vec::new() };
    let mut owners: Vec<TrackId> = Vec::new();
    for owner in held.track_ids().into_iter().filter_map(|track| held.instrument_owner(track)) {
        if !owners.contains(&owner) {
            owners.push(owner);
        }
    }
    let instruments = owners
        .into_iter()
        .map(|track| SoundOwner::Instrument(InstrumentOwner { song, track }.key()));
    let mixers = MixerPlace::every().into_iter().map(SoundOwner::Mixer);
    let places = instruments.chain(mixers).flat_map(|owner| {
        (1..=EFFECT_BLOCKS).map(move |number| PluginEffectPlace { owner: owner.clone(), number })
    });
    places.filter(|place| place.settings(setlist, song).is_some()).collect()
}
