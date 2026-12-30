// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's generators, its own and its track's, in the order they run, and the seed of each.

use std::rc::Rc;

use llamatron_model::file::constants::file_format::GeneratorKind;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::ids::TrackId;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, names};

use crate::error::{refused, Rendered};
use crate::realizer::{
    SceneRepeat, SongRealizer, SEED_SCENE_FACTOR, SEED_SONG_FACTOR, SEED_TRACK_FACTOR,
};

/// A step of a clip's generators: its generator's kind and its settings.
pub(crate) struct GeneratorStep {
    pub(crate) kind: GeneratorKind,
    pub(crate) settings: GeneratorSettings,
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
    Ok(GeneratorStep { kind, settings })
}

impl<'a> SongRealizer<'a> {
    /// What a track's clip in a written-out scene runs its notes through, in order: its generators switched on, a clip's
    /// in place of its track's of the same kind.
    ///
    /// Worked out the first time the render asks, and shared after: the set does not change while it is rendered.
    pub(crate) fn generator_steps(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Rc<Vec<GeneratorStep>>> {
        if let Some(kept) = self.clip_cache.generator_steps.get(&(scene.number, track)) {
            return Ok(kept);
        }
        let steps = Rc::new(self.read_generator_steps(scene, track)?);
        self.clip_cache.generator_steps.put((scene.number, track), Rc::clone(&steps));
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
        Ok(steps)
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
