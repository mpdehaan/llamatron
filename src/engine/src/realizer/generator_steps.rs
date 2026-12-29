// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's generators: its built-ins and the generators its track, its scene and the clip itself name, in the order
//! they run, and the seed of each.

use std::rc::Rc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::GeneratorKind;
use llamatron_model::objects::generators::registry::{kind_of, GeneratorEntry};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::{clip, scene, track};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, names};

use crate::error::{refused, Rendered};
use crate::realizer::{
    SceneRepeat, SongRealizer, SEED_SCENE_FACTOR, SEED_SONG_FACTOR, SEED_TRACK_FACTOR,
};

/// A step of a clip's generators: its generator's kind, the name it goes by, and its settings, a built-in's its own and a
/// named generator's the set's.
pub(crate) struct GeneratorStep {
    pub(crate) kind: GeneratorKind,
    pub(crate) name: String,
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
        let mut names = clip_slot.get(&clip::GENERATORS);
        names.extend(scene.scene.get(&scene::GENERATORS));
        names.extend(on_track.get(&track::GENERATORS));
        for name in names {
            steps.extend(self.named_step(&name, on_track)?);
        }
        Ok(steps)
    }

    /// The step of a generator the set names as it plays on a track, or None where it is switched off.
    fn named_step(&self, name: &str, on_track: &Track) -> Rendered<Option<GeneratorStep>> {
        let Some(entry) = kind_of(self.setlist, name) else {
            return Err(refused(errors::ERR_NO_GENERATOR_CALLED, &[(fill::NAME, &name)]));
        };
        match self.generator_settings(entry, name)? {
            Some(settings) => {
                let settings = on_track.tuned_to_instrument(entry.name, settings);
                Ok(Some(generator_step(entry.name, name, settings)?))
            }
            None => Ok(None),
        }
    }

    /// A named generator's settings, or None where it is switched off.
    fn generator_settings(
        &self,
        kind: &GeneratorEntry,
        name: &str,
    ) -> Rendered<Option<GeneratorSettings>> {
        let Some(settings) = self.setlist.generator(kind.section, name) else {
            return Err(refused(
                errors::ERR_NO_SUCH_GENERATOR_OF_KIND,
                &[(fill::KIND, &kind.name), (fill::NAME, &name)],
            ));
        };
        if settings.is_switched_off() {
            return Ok(None);
        }
        Ok(Some(settings.clone()))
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
