// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of a song's mixers as the mixers page edits it: its settings read as a sound, so that the instrument page's
//! FX and Amp settings edit it, and written back into the song.

use std::rc::Rc;

use llamatron_backend::mixers::SUBMIXERS;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::MixerWords;
use llamatron_model::objects::song::{self, Song};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{AMP, VOLUME};

use super::wiring::Write;
use super::writing::{change_sound, value_to_write};
use crate::constants::spec::MUTE;
use crate::fields::field::{Edit, Field};
use crate::fields::handlers::with_edit_handlers;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

/// Which of a song's mixers: a submixer, counted from 0, or the master.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::pages::set) enum MixerRef {
    Submixer(usize),
    Master,
}

/// A mixer's sound and its own settings, paired as the sound names them and as the set file does.
const SOUND_KEYS: [(&str, &str); 4] = [
    (VOLUME, MixerWords::VOLUME),
    (MUTE, MixerWords::MUTE),
    (AMP, MixerWords::CHARACTER),
    (spec::EFFECTS, MixerWords::EFFECTS),
];

impl MixerRef {
    /// The mixer's settings as a song holds them, or None for a mixer it leaves out, which plays plain.
    fn stored_in(self, song: &Song) -> Option<Data> {
        match self {
            MixerRef::Submixer(index) => {
                let mixers = song.own(&song::MIXERS);
                mixers
                    .as_ref()
                    .and_then(Data::as_list)
                    .and_then(|mixers| mixers.get(index))
                    .cloned()
            }
            MixerRef::Master => song.own(&song::MASTER),
        }
    }

    /// The mixer read as a sound, for the FX and Character settings.
    pub(in crate::pages::set) fn sound(self, app: &App) -> Sound {
        self.sound_in(app.document.song())
    }

    /// The mixer of a song read as a sound.
    pub(in crate::pages::set) fn sound_in(self, song: &Song) -> Sound {
        Sound::of_mixer(self.stored_in(song).as_ref())
    }

    /// Stores a sound's own settings as the mixer's in the current song.
    pub(in crate::pages::set) fn store_sound(self, app: &mut App, sound: &Data) {
        self.store(app, mixer_of(sound));
    }

    /// A song with the mixer's settings set from a sound's own.
    pub(in crate::pages::set) fn store_sound_in(self, song: &mut Song, sound: &Data) {
        self.set_in(song, mixer_of(sound));
    }

    /// A field that writes what it edits into the mixer.
    pub(in crate::pages::set) fn handled(self, field: Field, write: Write) -> Field {
        with_edit_handlers(
            field,
            Rc::new(move |app: &mut App, edit: &Edit| self.edit_write(app, write, edit)),
        )
    }

    fn edit_write(self, app: &mut App, write: Write, edit: &Edit) {
        let no_gm_sound = 0;
        let Some(value) = value_to_write(edit.clone(), write, no_gm_sound) else {
            return;
        };
        let Some(changed) = change_sound(&self.sound(app), write, value) else {
            return;
        };
        self.store(app, mixer_of(&changed));
    }

    /// Stores the mixer's settings in the song, keeping the other submixers as they are.
    fn store(self, app: &mut App, mixer: Data) {
        let song_name = app.document.current_song_name().to_string();
        app.document.change_set(|setlist| {
            if let Some(song) = setlist.song_mut(&song_name) {
                self.set_in(song, mixer);
            }
        });
    }

    /// A song with the mixer's settings, the other submixers as they are.
    fn set_in(self, song: &mut Song, mixer: Data) {
        // A mixer is written from a sound's own settings, so the song's check passes it.
        let _ = match self {
            MixerRef::Submixer(_) => song.set(&song::MIXERS, Some(self.mixers_of(song, mixer))),
            MixerRef::Master => song.set(&song::MASTER, Some(mixer)),
        };
    }

    /// A song's submixers with this one's settings in its place, the others as they are.
    fn mixers_of(self, song: &Song, mixer: Data) -> Data {
        let stored = song.own(&song::MIXERS);
        let mut mixers = stored.as_ref().and_then(Data::as_list).unwrap_or(&[]).to_vec();
        if let MixerRef::Submixer(index) = self {
            mixers.resize(mixers.len().max(SUBMIXERS), Data::map_of(Vec::new()));
            mixers[index] = mixer;
        }
        Data::List(mixers)
    }
}

/// A mixer's settings from its sound, each as the set file names it, leaving out what the sound does not hold.
fn mixer_of(sound: &Data) -> Data {
    let mut settings = Vec::new();
    for (sound_key, mixer_key) in SOUND_KEYS {
        if let Some(value) = sound.get(sound_key).filter(|value| !value.is_null()) {
            settings.push((mixer_key, value.clone()));
        }
    }
    Data::map_of(settings)
}
