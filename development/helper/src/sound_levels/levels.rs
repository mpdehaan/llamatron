// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads how loud a song and each of its tracks alone are in each scene, in LUFS: over the whole scene, over its first
//! two bars and over its last two, by the gated loudness of Recommendation ITU-R BS.1770-4, whose gates leave out the
//! beats where the band rests.

use std::ops::Range;

use llamatron_document::Document;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::gm_sounds::gm_sound_text;
use llamatron_playback::offline::RenderedSound;
use llamatron_synthesis::dsp::testing::loudness::WeightedSound;

use super::drums::{drum_strikes, hits_of, powers_at, DrumHits, PRESENCE_HERTZ};
use super::limiter_use::LimiterUse;
use super::low_end::{LowEndReader, SongLowEnd};
use super::stems::{play_as_heard, PlayedScene, Stems};
use super::text::{MSG_BUILT_IN_SYNTH, MSG_GM_DRUMS, MSG_THE_BAND};

/// How loud a scene is, in LUFS: the whole of it, its first two bars and its last two; silence is negative infinity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SceneLevels {
    pub(crate) whole: f64,
    pub(crate) opening: f64,
    pub(crate) closing: f64,
}

/// The blocks of a scene that count: those of the whole of it, of its first two bars and of its last two, that the gates
/// of the loudness standard pass in the band's sound.
struct SceneBlocks {
    whole: Vec<Range<usize>>,
    opening: Vec<Range<usize>>,
    closing: Vec<Range<usize>>,
}

impl SceneBlocks {
    fn of_scene(band: &WeightedSound, scene: &PlayedScene) -> SceneBlocks {
        let opening = scene.start..scene.end.min(scene.start + scene.two_bars);
        let closing = scene.start.max(scene.end - scene.two_bars)..scene.end;
        SceneBlocks {
            whole: band.passed_blocks(&(scene.start..scene.end)),
            opening: band.passed_blocks(&opening),
            closing: band.passed_blocks(&closing),
        }
    }

    /// How loud a sound is over the blocks, the band's own or one player's, whose powers so add up to the band's.
    fn levels_of(&self, sound: &WeightedSound) -> SceneLevels {
        SceneLevels {
            whole: sound.loudness_over(&self.whole),
            opening: sound.loudness_over(&self.opening),
            closing: sound.loudness_over(&self.closing),
        }
    }
}

/// How loud the band is in a scene: as a person hears it, before the guard that holds a loud output down, and before it
/// with every note at one velocity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BandLevels {
    pub(crate) heard: SceneLevels,
    pub(crate) unguarded: SceneLevels,
    pub(crate) at_one_velocity: SceneLevels,
}

/// How loud a track is alone, scene by scene, and its hits, where it is a drum track.
pub(crate) struct TrackLevels {
    pub(crate) name: String,
    /// The track's General MIDI sound, or that it plays a built-in synth.
    pub(crate) sound: String,
    pub(crate) scenes: Vec<SceneLevels>,
    pub(crate) hits: Vec<DrumHits>,
}

/// How loud a song is, scene by scene: the band whole, and each track that sounds.
pub(crate) struct SongLevels {
    pub(crate) scenes: Vec<String>,
    pub(crate) band: Vec<BandLevels>,
    pub(crate) tracks: Vec<TrackLevels>,
    pub(crate) low_end: SongLowEnd,
    pub(crate) limiter: LimiterUse,
}

impl SongLevels {
    /// The levels of a document's song played from a seed; or why it cannot be played here.
    pub(crate) fn of_song(document: &Document, seed: i64) -> Result<SongLevels, String> {
        let mut stems = Stems::new(document, seed)?;
        let scenes = stems.scenes()?;
        let sounding = stems.sounding();
        let strikes = drum_strikes(&stems, &sounding, &scenes)?;
        let mut powers = Vec::new();
        let mut levels = Vec::new();
        let mix = stems.mix()?;
        let unguarded = weighted(&mix);
        let song = 0.0..scenes.last().map_or(0.0, |scene| scene.end);
        let reader = LowEndReader::new(&unguarded, song.end);
        let band_name = (MSG_THE_BAND.to_string(), String::new());
        let low_end_of_mix = reader.read(band_name, &mix);
        let mut players = Vec::new();
        let blocks: Vec<SceneBlocks> = scenes
            .iter()
            .map(|scene| SceneBlocks::of_scene(&unguarded, scene))
            .collect();
        let in_the_band = |sound: &WeightedSound| -> Vec<SceneLevels> {
            blocks
                .iter()
                .map(|blocks| blocks.levels_of(sound))
                .collect()
        };
        for track in &sounding {
            let sound = stems.alone(*track)?;
            let weighted = weighted(&sound);
            levels.push(in_the_band(&weighted));
            powers.push(powers_at(&strikes, &weighted, &presence(&sound)));
            let player = (name_of(&stems, *track), sound_of(&stems, *track));
            players.push(reader.read(player, &sound));
        }
        let played = play_as_heard(document, seed)?;
        let limiter = LimiterUse::from_sounds(&played, &mix);
        let heard = weighted(&played);
        let low_end = SongLowEnd {
            band: low_end_of_mix,
            players,
            guard: heard.loudness(&song) - unguarded.loudness(&song),
        };
        let heard = levels_in(&heard, &scenes);
        let unguarded = in_the_band(&unguarded);
        let level = Stems::at_one_velocity(document, seed)?.mix()?;
        let level = levels_in(&weighted(&level), &scenes);
        let mut band = Vec::new();
        for ((heard, unguarded), at_one_velocity) in heard.into_iter().zip(unguarded).zip(level) {
            band.push(BandLevels {
                heard,
                unguarded,
                at_one_velocity,
            });
        }
        let mut tracks = Vec::new();
        for (place, (track, scenes)) in sounding.iter().zip(levels).enumerate() {
            tracks.push(TrackLevels {
                name: name_of(&stems, *track),
                sound: sound_of(&stems, *track),
                scenes,
                hits: hits_of(place, &strikes, &powers),
            });
        }
        Ok(SongLevels {
            scenes: scenes.into_iter().map(|scene| scene.name).collect(),
            band,
            tracks,
            low_end,
            limiter,
        })
    }
}

fn weighted(sound: &RenderedSound) -> WeightedSound {
    WeightedSound::new(&sound.samples, f64::from(sound.rate))
}

fn presence(sound: &RenderedSound) -> WeightedSound {
    WeightedSound::from_band(&sound.samples, f64::from(sound.rate), PRESENCE_HERTZ)
}

/// How loud the band is in each scene, over the blocks its own gates pass.
fn levels_in(band: &WeightedSound, scenes: &[PlayedScene]) -> Vec<SceneLevels> {
    scenes
        .iter()
        .map(|scene| SceneBlocks::of_scene(band, scene).levels_of(band))
        .collect()
}

fn name_of(stems: &Stems, track: TrackId) -> String {
    let column = stems
        .song()
        .columns
        .iter()
        .find(|column| column.id == track);
    column.map(|column| column.name.clone()).unwrap_or_default()
}

/// What a track plays: its General MIDI sound's number and name, or a built-in synth.
fn sound_of(stems: &Stems, track: TrackId) -> String {
    let column = stems
        .song()
        .columns
        .iter()
        .find(|column| column.id == track);
    let is_built_in = stems
        .instrument(track)
        .is_some_and(|instrument| instrument.is_built_in());
    match column.and_then(|column| column.gm_sound) {
        _ if is_built_in => MSG_BUILT_IN_SYNTH.to_string(),
        Some(sound) => gm_sound_text(sound),
        None => MSG_GM_DRUMS.to_string(),
    }
}
