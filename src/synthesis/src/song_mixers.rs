// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song's mixers: its submixers and its master, each declared once here, for the song that holds them and for the
//! mixers the backend plays, which also have the submixer, the effect blocks and the Volume of each sound made outside
//! llamatron's own synths (each FluidSynth channel and each plugin).

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::object::ObjectKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::{errors, labels, synths};

use crate::constants::spec;
use crate::mixers::{MixerChannel, MixerPlace, FIRST_SUBMIXER, SUBMIXERS};
use crate::synth::sound::settings::{FULL_VOLUME, MAX_VOLUME_PERCENT};
use crate::synth::sound::SoundPartKind;

/// A mixer as a setting's value: a mapping of its settings, read as a mixer.
type MixerKind = ObjectKind<MixerChannel>;

/// The submixers, in their order, each its settings.
pub static MIXERS: Setting<OptionalListKind<MixerKind>> = Setting::optional(
    spec::MIXERS,
    labels::MSG_MIXERS_LABEL,
    OptionalListKind::of(MixerKind::new()),
)
.error_text(errors::ERR_MIXERS_NOT_LIST);
/// The master mixer, which the submixers feed.
pub static MASTER: Setting<MixerKind> =
    Setting::optional(spec::MASTER, labels::MSG_MASTER_LABEL, MixerKind::new());
/// The submixer each outside sound (a FluidSynth channel or a plugin's slot) plays into, counted from 1, a list in the
/// outside sounds' order.
static OUTSIDE_SUBMIXERS: Setting<OptionalListKind<WholeKind>> = Setting::optional(
    spec::OUTSIDE_SUBMIXERS,
    synths::MSG_MIXER_LABEL,
    OptionalListKind::of(WholeKind::between(FIRST_SUBMIXER, SUBMIXERS as i64)),
);
/// The effect blocks each outside sound plays its instrument through, as they play, a list in the outside sounds'
/// order.
static OUTSIDE_EFFECTS: Setting<OptionalListKind<SoundPartKind>> = Setting::optional(
    spec::OUTSIDE_EFFECTS,
    synths::MSG_FX_TAB,
    OptionalListKind::of(SoundPartKind),
);
/// The Volume of each outside sound's instrument, in percent of its full level, a list in the outside sounds' order.
static OUTSIDE_VOLUMES: Setting<OptionalListKind<WholeKind>> = Setting::optional(
    spec::OUTSIDE_VOLUMES,
    synths::MSG_VOLUME_LABEL,
    OptionalListKind::of(WholeKind::between(0, MAX_VOLUME_PERCENT)),
);

/// What each outside sound (a FluidSynth channel, then a plugin's slot) plays into, in the outside sounds' order: the
/// submixer its instrument chose, counted from 1, its instrument's effect blocks as the backend compiles them, and its
/// instrument's Volume, in percent.
#[derive(Clone, Debug, Default)]
pub struct OutsideSounds {
    pub submixers: Vec<i64>,
    pub effects: Vec<Data>,
    pub volumes: Vec<i64>,
}

/// One of the mixers an object holds, such as a song: a plain one where it holds none.
pub fn mixer_in<O: HasSettings>(holder: &O, place: MixerPlace) -> MixerChannel {
    match place {
        MixerPlace::Submixer(index) => {
            let held = holder.get(&MIXERS).into_iter().nth(index).flatten();
            held.unwrap_or_else(|| MixerKind::new().kind_default())
        }
        MixerPlace::Master => holder.get(&MASTER),
    }
}

/// Stores one of the mixers an object holds, the submixers before it, where it holds none, plain.
pub fn put_mixer<O: HasSettings>(holder: &mut O, place: MixerPlace, mixer: &MixerChannel) {
    let MixerPlace::Submixer(index) = place else {
        return holder.put(&MASTER, Some(mixer.clone()));
    };
    let mut mixers = holder.get(&MIXERS);
    mixers.resize(mixers.len().max(SUBMIXERS), Some(MixerKind::new().kind_default()));
    if let Some(held) = mixers.get_mut(index) {
        *held = Some(mixer.clone());
    }
    holder.put(&MIXERS, Some(mixers));
}

/// A song's mixers as the backend plays them.
#[derive(Clone, Debug, PartialEq)]
pub struct SongMixers {
    settings: Settings,
}

impl SongMixers {
    /// The mixers a song has, with what each outside sound plays into; refused where a submixer is none of the song's
    /// or a Volume is out of its range.
    pub fn of_song<O: HasSettings>(
        song: &O,
        outside: &OutsideSounds,
    ) -> Result<SongMixers, ValueError> {
        let mut mixers = SongMixers::from_data(&Data::Null);
        mixers.put(&MIXERS, song.own(&MIXERS));
        mixers.put(&MASTER, song.own(&MASTER));
        mixers.put(&OUTSIDE_EFFECTS, Some(outside.effects.iter().cloned().map(Some).collect()));
        let submixers = outside.submixers.iter().copied().map(Some).collect();
        mixers.set(&OUTSIDE_SUBMIXERS, Some(submixers))?;
        mixers.set(&OUTSIDE_VOLUMES, Some(outside.volumes.iter().copied().map(Some).collect()))?;
        Ok(mixers)
    }

    /// The level the outside sound at an index plays at, as a share of its full level: its Volume, or full where none
    /// was sent.
    pub fn outside_level(&self, index: usize) -> f64 {
        let sent = self.get(&OUTSIDE_VOLUMES).get(index).copied().flatten();
        sent.map_or(1.0, |percent| percent as f64 / FULL_VOLUME as f64)
    }

    /// One of the mixers, a plain one where the song has none.
    pub fn mixer(&self, place: MixerPlace) -> MixerChannel {
        mixer_in(self, place)
    }

    /// The submixer the outside sound at an index plays into, counted from 0: the first where none was sent.
    pub fn outside_submixer(&self, index: usize) -> usize {
        let sent = self.get(&OUTSIDE_SUBMIXERS).get(index).copied().flatten();
        (sent.unwrap_or(FIRST_SUBMIXER) - FIRST_SUBMIXER) as usize
    }

    /// The effect blocks the outside sound at an index plays through: none where none were sent.
    pub fn outside_effects(&self, index: usize) -> Vec<Data> {
        let sent = self.get(&OUTSIDE_EFFECTS).get(index).cloned().flatten();
        sent.as_ref().and_then(Data::as_list).map(<[Data]>::to_vec).unwrap_or_default()
    }
}

impl HasSettings for SongMixers {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for SongMixers {
    fn of(settings: Settings) -> SongMixers {
        SongMixers { settings }
    }

    fn layout() -> ObjectLayout<SongMixers> {
        ObjectLayout::filed(vec![
            ObjectSetting::of(&MIXERS),
            ObjectSetting::of(&MASTER),
            ObjectSetting::of(&OUTSIDE_SUBMIXERS),
            ObjectSetting::of(&OUTSIDE_EFFECTS),
            ObjectSetting::of(&OUTSIDE_VOLUMES),
        ])
    }
}
