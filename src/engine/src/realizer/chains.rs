// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's chains: the generators its track, its scene and the clip itself name, in the order they run, with
//! the state each is left in, cached for the clip that carries it on.

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{
    ClipSlotSetting, GeneratorKind, Restart, SceneSetting, TrackSetting, GENERATOR_ENABLED,
    GENERATOR_RESTART,
};
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::fill;
use llamatron_strings::{errors, names};

use crate::error::{refused, Rendered};
use crate::generators::chords::Continuation;
use crate::generators::GeneratorState;
use crate::realizer::{
    ClipAt, SongRealizer, WrittenScene, SEED_SCENE_FACTOR, SEED_SONG_FACTOR, SEED_TRACK_FACTOR,
};
use crate::render_cache::GeneratorOfClip;

/// What keeps a generator's end state apart from another's in a clip: its kind, its name, and how many times before it
/// came up in the clip's chains.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GeneratorKey {
    pub kind: GeneratorKind,
    pub name: String,
    pub times_before: i64,
}

/// The state a generator leaves a clip in, for the next to carry on from: a voicing's last chord, or none.
pub(crate) type EndState = Option<GeneratorState>;

/// A step of a clip's chains: its generator's kind, the name it goes by, and its settings, a built-in's its own and a
/// named generator's the set's.
pub struct ChainStep {
    pub kind: GeneratorKind,
    pub name: String,
    pub settings: Data,
}

impl ChainStep {
    /// When the step's generator starts its run over, as its settings say, or None where they say nothing.
    pub fn restart(&self) -> Option<Restart> {
        restart_of(&self.settings)
    }
}

/// When a generator starts its run over, as its settings say, or None where they say nothing or name no Restart.
pub(crate) fn restart_of(settings: &Data) -> Option<Restart> {
    let written = settings.get(GENERATOR_RESTART).map(Data::as_written)?;
    Restart::named(&written)
}

/// A chain step: a generator's kind, by the word a set writes it as, its name and its settings; a word that names no
/// kind is refused.
fn chain_step(kind: &str, name: &str, settings: Data) -> Rendered<ChainStep> {
    let Some(kind) = GeneratorKind::named(kind) else {
        return Err(refused(
            errors::ERR_NO_SUCH_GENERATOR_OF_KIND,
            &[(fill::KIND, &kind), (fill::NAME, &name)],
        ));
    };
    Ok(ChainStep {
        kind,
        name: name.to_string(),
        settings,
    })
}

/// Whether a built-in generator's settings switch it on: a built-in is off unless written on.
fn is_switched_on(settings: &Data) -> bool {
    settings.get(GENERATOR_ENABLED).is_some_and(Data::is_true)
}

impl<'a> SongRealizer<'a> {
    /// What a track's clip in a written-out scene runs its notes through, in order: its built-ins switched on, a clip's
    /// standing in for its track's of the same kind, then the chains of its own list, its scene's and its track's.
    ///
    /// Worked out the first time the render asks, and shared after: the set does not change while it is rendered.
    pub fn chains_of(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<Rc<Vec<ChainStep>>> {
        if let Some(kept) = self.clip_cache.chain(scene.number, track) {
            return Ok(kept);
        }
        let chain = Rc::new(self.chain_steps(scene, track)?);
        self.clip_cache
            .cache_chain(scene.number, track, Rc::clone(&chain));
        Ok(chain)
    }

    /// A clip's chain, read from the set.
    fn chain_steps(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<Vec<ChainStep>> {
        let Some(clip_slot) = scene.scene.get_clip_slot(track) else {
            return Ok(Vec::new());
        };
        let on_track = self.track(track)?;
        let mut kinds: Vec<_> = GENERATOR_REGISTRY
            .iter()
            .filter(|entry| entry.built_in_place.is_some())
            .collect();
        kinds.sort_by_key(|entry| entry.built_in_place);
        let mut steps = Vec::new();
        for entry in kinds {
            let held = [
                clip_slot.get_written(ClipSlotSetting::BUILT_IN),
                on_track.get_written(TrackSetting::BUILT_IN),
            ]
            .into_iter()
            .flatten()
            .filter_map(|built_ins| built_ins.get(entry.name))
            .find(|settings| is_switched_on(settings));
            if let Some(settings) = held {
                steps.push(chain_step(
                    entry.name,
                    names::MSG_BUILT_IN_NAME,
                    settings.clone(),
                )?);
            }
        }
        let lists = [
            clip_slot.get_written(ClipSlotSetting::CHAINS),
            scene.scene.get_written(SceneSetting::CHAINS),
            on_track.get_written(TrackSetting::CHAINS),
        ];
        for name in lists
            .into_iter()
            .flatten()
            .filter_map(Data::as_list)
            .flatten()
        {
            steps.extend(self.chain_run(&name.as_written())?);
        }
        Ok(steps)
    }

    /// The steps of a chain the set names, its generators switched off left out; or a generator of another kind, a chain of
    /// that generator alone.
    fn chain_run(&self, name: &str) -> Rendered<Vec<ChainStep>> {
        if let Some(chain) = self.setlist.get_chain(name) {
            let mut steps = Vec::new();
            for (kind, generator) in chain.get_steps() {
                if let Some(settings) = self.generator_settings(kind, generator)? {
                    steps.push(chain_step(kind, generator, settings)?);
                }
            }
            return Ok(steps);
        }
        for entry in GENERATOR_REGISTRY {
            if self.setlist.get_item(entry.section, name).is_some() {
                return match self.generator_settings(entry.name, name)? {
                    Some(settings) => Ok(vec![chain_step(entry.name, name, settings)?]),
                    None => Ok(Vec::new()),
                };
            }
        }
        Err(refused(
            errors::ERR_NO_SUCH_CHAIN_OR_GENERATOR,
            &[(fill::NAME, &name)],
        ))
    }

    /// A named generator's settings, or None where it is switched off.
    fn generator_settings(&self, kind: &str, name: &str) -> Rendered<Option<Data>> {
        let section = GENERATOR_REGISTRY
            .iter()
            .find(|entry| entry.name == kind)
            .map(|entry| entry.section)
            .unwrap_or("");
        let Some(settings) = self.setlist.get_generator(section, name) else {
            return Err(refused(
                errors::ERR_NO_SUCH_GENERATOR_OF_KIND,
                &[(fill::KIND, &kind), (fill::NAME, &name)],
            ));
        };
        let data = settings.to_data();
        if data.get(GENERATOR_ENABLED) == Some(&Data::Bool(false)) {
            return Ok(None);
        }
        Ok(Some(data))
    }

    /// Where a generator carries on from in a track's clip: how far into its run the clip starts, and the state the same
    /// track's latest clip before in the run left it in, the clips before played first if they are not yet.
    pub fn continuation(
        &self,
        clip: ClipAt<'_, 'a>,
        key: &GeneratorKey,
        restart: Option<Restart>,
    ) -> Rendered<Continuation> {
        let offset = self.run_offset(clip.scene, restart)?;
        let start = self.run_start(clip.scene, restart);
        let here = (clip.scene.number - 1) as usize;
        // The clips before are played without the grabs waiting on this one, since a clip before can't be in a grab circle with it.
        let waiting = self.grabbing.replace(Vec::new());
        let found = self.earlier_state(&self.scenes[start..here], clip.track, key);
        self.grabbing.replace(waiting);
        let state = found?;
        Ok(Continuation { offset, state })
    }

    /// The state a generator was left in by a track's latest clip among some written-out scenes, each played first if
    /// it is not yet; none where no clip of them left one.
    fn earlier_state(
        &self,
        before: &[WrittenScene<'a>],
        track: &str,
        key: &GeneratorKey,
    ) -> Rendered<EndState> {
        for written in before.iter().rev() {
            if written.scene.get_clip_slot(track).is_none() {
                continue;
            }
            self.realized_clip(written, track)?;
            if let Some(found) = self.clip_cache.end_state(written.number, track, key) {
                return Ok(found);
            }
        }
        Ok(None)
    }

    /// Cache the state a generator of a clip's chains ended in, for the clip that carries it on.
    pub fn cache_end_state(&self, clip: ClipAt<'_, '_>, key: GeneratorKey, state: EndState) {
        let generator = GeneratorOfClip {
            scene: clip.scene.number,
            track: clip.track,
            key,
        };
        self.clip_cache.cache_end_state(generator, state);
    }

    /// The seed a generator that chooses at random takes at a place in a clip's chains, or None for an unseeded render.
    pub fn chain_step_seed(
        &self,
        scene: &WrittenScene<'_>,
        track: &str,
        index: i128,
    ) -> Rendered<Option<i128>> {
        let Some(seed) = self.seed else {
            return Ok(None);
        };
        let place = self.track_index(track);
        Ok(Some(
            seed as i128 * SEED_SONG_FACTOR
                + scene.number as i128 * SEED_SCENE_FACTOR
                + place * SEED_TRACK_FACTOR
                + index,
        ))
    }
}
