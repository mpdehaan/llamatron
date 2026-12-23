// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song the wizard makes of a style and a seed, as the song writing crate's tests read it: its chart, its set, the
//! song in it, its scenes, and the pattern a track plays in a scene.

use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_song_writing::chart::{Chart, SectionKind};
use llamatron_song_writing::choices::WizardChoices;
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;

/// The made song's name in its set.
const SONG: &str = "made by the wizard";

/// A made song: its chart, and the set holding it.
pub(crate) struct MadeSong {
    pub(crate) chart: Chart,
    set: Setlist,
}

impl MadeSong {
    /// The song a style makes from a seed, every choice left to the style.
    pub(crate) fn of(subgenre: &'static Subgenre, seed: i64) -> MadeSong {
        MadeSong::from_choices(&WizardChoices::new(subgenre, seed))
    }

    #[expect(
        clippy::expect_used,
        reason = "a helper of the tests: its failure is the test's report"
    )]
    pub(crate) fn from_choices(choices: &WizardChoices) -> MadeSong {
        let empty = Setlist::empty().expect("an empty set");
        let set = make_song(&empty, choices, SONG).expect("the made song");
        MadeSong { chart: Chart::write(choices), set }
    }

    pub(crate) fn set(&self) -> &Setlist {
        &self.set
    }

    #[expect(
        clippy::expect_used,
        reason = "a helper of the tests: its failure is the test's report"
    )]
    pub(crate) fn song(&self) -> &Song {
        self.set.song(SONG).expect("the made song is in its set")
    }

    pub(crate) fn scenes(&self) -> Vec<Scene> {
        self.song().scenes().to_vec()
    }

    /// The id of the song's track a person sees by a name, where the song has one.
    pub(crate) fn track(&self, name: &str) -> Option<TrackId> {
        let song = self.song();
        song.track_ids().into_iter().find(|id| song.track_name(*id) == name)
    }

    /// The first pattern a track plays in a scene, where it plays one.
    pub(crate) fn pattern_in(&self, scene: &Scene, track: &str) -> Option<Pattern> {
        let clip = scene.clip_slot(self.track(track)?)?;
        self.set.pattern(&clip.first_pattern_name()).cloned()
    }

    /// The place of the song's last chorus.
    pub(crate) fn last_chorus(&self) -> Option<usize> {
        self.chart.sections.iter().rposition(|section| section.part == SectionKind::Chorus)
    }
}
