// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend compiles: a built-in instrument's sound as it plays, with what playback alone knows beside it,
//! its submixer, its pan and the note its drum is tuned from; a song's mixers; each plugin effect's block as it plays,
//! with the folder its spans cross through; and the seed a play's sound takes.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_engine::realizer::COMPARISON_SEED;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::objects::ids::SongId;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::plugin_places::{EffectOwner, PluginPlace};
use llamatron_model::objects::setlist::shown::drums_from;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_synthesis::constants::spec::{EFFECTS, OSCILLATORS};
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::effects;
use llamatron_synthesis::effects::plugin::{PluginEffectSettings, PLUGIN_ID};
use llamatron_synthesis::instrument_spec::InstrumentSpec;
use llamatron_synthesis::mixers::MixerPlace;
use llamatron_synthesis::song_mixers::{put_mixer, OutsideSounds, SongMixers};
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::sound::settings::VOLUME;
use llamatron_synthesis::synth::sound::SynthSound;

use crate::plugins::PlayingEffect;

/// The seed a play's sound takes from the play's seed, the one its draws take: counted from the export comparisons'
/// seed, which mixes nothing in, so that the sound their recorded answers hold is that seed's.
pub fn sound_seed(seed: i64) -> PlaySeed {
    PlaySeed::new((seed ^ COMPARISON_SEED) as u32)
}

/// What the set gives a built-in instrument's sound beside the instrument's own: the note a drum is tuned from, every
/// line its notes can say (`Setlist::words_lines`), and its effect blocks as they play where they differ from its own,
/// as a plugin effect's do (`PluginBlocks`).
pub struct SetGiven {
    pub drums_from: i64,
    pub words: Vec<String>,
    pub effect_blocks: Option<Vec<Data>>,
}

impl SetGiven {
    /// What a set gives an instrument of its own.
    pub fn of(setlist: &Setlist, instrument: &Instrument) -> SetGiven {
        let words = setlist.words_lines(instrument);
        SetGiven { drums_from: drums_from(setlist), words, effect_blocks: None }
    }
}

/// The loaded plugin effects of a song that effect blocks cross through, each by its place.
#[derive(Clone, Copy)]
pub struct PluginBlocks<'a> {
    pub song: SongId,
    pub playing: &'a [PlayingEffect],
}

impl PluginBlocks<'_> {
    /// An owner's effect blocks as they play: each plugin effect's as the backend plays it (`PluginEffectSettings::played`),
    /// with the folder of its block where its plugin has loaded; every other as it is.
    pub fn placed(&self, owner: &SoundOwner, blocks: Vec<Data>) -> Vec<Data> {
        let song = self.song;
        let owner = EffectOwner::from_sound_owner(owner);
        let loaded = |id: i64| {
            let place = PluginPlace::Effect { song, owner: owner?, id };
            self.playing.iter().find(|playing| playing.place == place)
        };
        let played = |block: Data| {
            let Some(settings) = PluginEffectSettings::of_block(&block) else { return block };
            let loaded = settings.own(&PLUGIN_ID).and_then(loaded);
            settings
                .played(&block, loaded.map(|loaded| loaded.block.to_string_lossy().into_owned()))
        };
        blocks.into_iter().map(played).collect()
    }
}

/// The instrument's sound as the backend compiles it, beside its submixer and pan; a drum plays at its own pitch on
/// the set's drum tuning note, refused where that is no MIDI note; a speech synth says the set's lines.
pub fn synth_spec(instrument: &Instrument, given: SetGiven) -> Result<Data, ValueError> {
    let sound = Sound::of(instrument);
    let is_drum =
        oscillators::range(&sound.part_type(OSCILLATORS)) == oscillators::Suitability::Drum;
    let tuned_from = is_drum.then_some(given.drums_from);
    let mut played = sound.synth().played();
    if let Some(blocks) = given.effect_blocks {
        played.set(EFFECTS, Data::List(blocks));
    }
    InstrumentSpec::written(played, instrument, tuned_from, given.words)
}

/// The effect blocks an instrument's sound plays through, each in its place: as `PluginBlocks` places them where the
/// instrument has a key, else as they are, a plugin effect's passing the sound as it comes.
pub fn played_effects(
    instrument: &Instrument,
    key: Option<&str>,
    plugins: PluginBlocks<'_>,
) -> Vec<Data> {
    let blocks = effects::playing_blocks(&Sound::of(instrument).synth().items(EFFECTS));
    match key {
        Some(key) => plugins.placed(&SoundOwner::Instrument(key.to_string()), blocks),
        None => blocks,
    }
}

/// The Volume an outside sound's instrument plays at, in percent of its full level.
pub fn outside_volume(instrument: &Instrument) -> i64 {
    Sound::of(instrument).synth().get(&VOLUME)
}

/// A song's mixers as the backend compiles them, with the submixer, the effect blocks and the Volume of each outside
/// sound; refused where a submixer is none of the song's.
pub fn mixers_spec(
    song: &Song,
    outside: &OutsideSounds,
    plugins: PluginBlocks<'_>,
) -> Result<Data, ValueError> {
    let mut mixers = SongMixers::of_song(song, outside)?;
    for place in MixerPlace::every() {
        let mixer = mixers.mixer(place);
        let blocks = mixer.sound().items(EFFECTS);
        if !blocks.iter().any(|block| PluginEffectSettings::of_block(block).is_some()) {
            continue;
        }
        let mut sound = mixer.sound().to_data();
        sound.set(EFFECTS, Data::List(plugins.placed(&SoundOwner::Mixer(place), blocks)));
        put_mixer(&mut mixers, place, &mixer.with_sound(&SynthSound::from_data(&sound)));
    }
    Ok(mixers.to_data())
}
