// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's generators: its built-ins and the generators its track, its scene and the clip itself name, in the order
//! they run, with the state each is left in, cached for the clip that carries it on.

use std::rc::Rc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{GeneratorKind, GeneratorRestart};
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::generators::{GeneratorSettings, RESTART};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::{clip, scene, track};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, names};

use crate::error::{refused, Rendered};
use crate::generators::chords::Continuation;
use crate::generators::GeneratorState;
use crate::realizer::{
    ClipLocation, SceneRepeat, SongRealizer, SEED_SCENE_FACTOR, SEED_SONG_FACTOR, SEED_TRACK_FACTOR,
};
use crate::render_cache::GeneratorOfClip;

/// What keeps a generator's end state apart from another's in a clip: its kind, its name, and how many times before it
/// came up in the clip's generators.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GeneratorRunId {
    pub(crate) kind: GeneratorKind,
    pub(crate) name: String,
    pub(crate) times_before: i64,
}

/// The state a generator leaves a clip in, for the next to carry on from: a voicing's last chord, or none.
pub(crate) type EndState = Option<GeneratorState>;

/// A step of a clip's generators: its generator's kind, the name it goes by, and its settings, a built-in's its own and a
/// named generator's the set's.
pub(crate) struct GeneratorStep {
    pub(crate) kind: GeneratorKind,
    pub(crate) name: String,
    pub(crate) settings: GeneratorSettings,
}

impl GeneratorStep {
    /// When the step's generator starts its run over, as its settings say, or None where they say nothing.
    pub(crate) fn restart(&self) -> Option<GeneratorRestart> {
        self.settings.own(&RESTART)
    }
}

/// A step: a generator's kind, by the word a set writes it as, its name and its settings; a word that names no
/// kind is refused.
fn generator_step(kind: &str, name: &str, settings: GeneratorSettings) -> Rendered<GeneratorStep> {
    let Some(kind) = GeneratorKind::named(kind) else {
        return Err(refused(
            errors::ERR_NO_SUCH_GENERATOR_OF_KIND,
            &[(fill::KIND, &kind), (fill::NAME, &name)],
        ));
    };
    Ok(GeneratorStep { kind, name: name.to_string(), settings })
}

impl<'a> SongRealizer<'a> {
    /// What a track's clip in a written-out scene runs its notes through, in order: its built-ins switched on, a clip's
    /// standing in for its track's of the same kind, then the generators its own list, its scene and its track name.
    ///
    /// Worked out the first time the render asks, and shared after: the set does not change while it is rendered.
    pub(crate) fn generator_steps(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Rc<Vec<GeneratorStep>>> {
        if let Some(kept) = self.clip_cache.generator_steps(scene.number, track) {
            return Ok(kept);
        }
        let steps = Rc::new(self.read_generator_steps(scene, track)?);
        self.clip_cache.cache_generator_steps(scene.number, track, Rc::clone(&steps));
        Ok(steps)
    }

    /// A clip's generators, read from the set.
    fn read_generator_steps(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Vec<GeneratorStep>> {
        let Some(clip_slot) = scene.scene.clip_slot(track) else {
            return Ok(Vec::new());
        };
        let on_track = self.track(track)?;
        let mut steps = Vec::new();
        for (kind, settings) in clip_slot.built_ins_played(on_track) {
            steps.push(generator_step(kind, names::MSG_BUILT_IN_NAME, settings)?);
        }
        let mut names = clip_slot.get(&clip::GENERATORS);
        names.extend(scene.scene.get(&scene::GENERATORS));
        names.extend(on_track.get(&track::GENERATORS));
        for name in names {
            steps.extend(self.named_step(&name)?);
        }
        Ok(steps)
    }

    /// The step of a generator the set names, or None where it is switched off.
    fn named_step(&self, name: &str) -> Rendered<Option<GeneratorStep>> {
        let Some(entry) = GENERATOR_REGISTRY
            .iter()
            .find(|entry| self.setlist.item(entry.section, name).is_some())
        else {
            return Err(refused(errors::ERR_NO_GENERATOR_CALLED, &[(fill::NAME, &name)]));
        };
        match self.generator_settings(entry.name, name)? {
            Some(settings) => Ok(Some(generator_step(entry.name, name, settings)?)),
            None => Ok(None),
        }
    }

    /// A named generator's settings, or None where it is switched off.
    fn generator_settings(&self, kind: &str, name: &str) -> Rendered<Option<GeneratorSettings>> {
        let section = GENERATOR_REGISTRY
            .iter()
            .find(|entry| entry.name == kind)
            .map(|entry| entry.section)
            .unwrap_or("");
        let Some(settings) = self.setlist.generator(section, name) else {
            return Err(refused(
                errors::ERR_NO_SUCH_GENERATOR_OF_KIND,
                &[(fill::KIND, &kind), (fill::NAME, &name)],
            ));
        };
        if settings.is_switched_off() {
            return Ok(None);
        }
        Ok(Some(settings.clone()))
    }

    /// Where a generator carries on from in a track's clip: how far into its run the clip starts, and the state the same
    /// track's latest clip before in the run left it in, the clips before played first if they are not yet.
    pub(crate) fn continuation(
        &self,
        clip: ClipLocation<'_, 'a>,
        key: &GeneratorRunId,
        restart: Option<GeneratorRestart>,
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
        before: &[SceneRepeat<'a>],
        track: TrackId,
        key: &GeneratorRunId,
    ) -> Rendered<EndState> {
        for written in before.iter().rev() {
            if written.scene.clip_slot(track).is_none() {
                continue;
            }
            self.realized_clip(written, track)?;
            if let Some(found) = self.clip_cache.end_state(written.number, track, key) {
                return Ok(found);
            }
        }
        Ok(None)
    }

    /// Cache the state a generator of a clip's generators ended in, for the clip that carries it on.
    pub(crate) fn cache_end_state(
        &self,
        clip: ClipLocation<'_, '_>,
        key: GeneratorRunId,
        state: EndState,
    ) {
        let generator = GeneratorOfClip { scene: clip.scene.number, track: clip.track, key };
        self.clip_cache.cache_end_state(generator, state);
    }

    /// The seed a generator that chooses at random takes at a place in a clip's generators, or None for an unseeded render.
    pub(crate) fn generator_step_seed(
        &self,
        scene: &SceneRepeat<'_>,
        track: TrackId,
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
