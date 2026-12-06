// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person has chosen on the song wizard's page so far, kept by the page until Apply, and the charts written
//! from those choices, each written once.

use std::rc::Rc;

use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song_builder::SongBuilder;
use llamatron_wizard::chart::{Chart, Choices, Frame};
use llamatron_wizard::genres::SUBGENRES;
use llamatron_wizard::subgenre::Subgenre;

/// The seed of the first take in a set with no songs; each song already in the set moves it on by one, so that two
/// songs made one after the other differ.
const FIRST_SEED: i64 = 1;

/// The charts kept, the last few asked for, which covers the chosen song and the subgenre's own draw.
const CHARTS_KEPT: usize = 4;

/// What decides a chart: the subgenre, the take, and the key and tempo where a person gave them.
#[derive(Clone, Copy)]
struct ChartKey {
    subgenre: &'static Subgenre,
    seed: i64,
    key: Option<&'static str>,
    tempo: Option<i64>,
}

impl ChartKey {
    fn is_same(&self, other: &ChartKey) -> bool {
        std::ptr::eq(self.subgenre, other.subgenre)
            && self.seed == other.seed
            && self.key == other.key
            && self.tempo == other.tempo
    }

    fn choices(&self) -> Choices {
        let mut choices = Choices::new(self.subgenre, self.seed);
        choices.set_key(self.key);
        choices.set_tempo(self.tempo);
        choices
    }
}

/// The song wizard's choices: the subgenre, the take, the key, tempo and name a person gave, and the charts written.
pub(crate) struct WizardChoices {
    subgenre: &'static Subgenre,
    seed: i64,
    key: Option<&'static str>,
    tempo: Option<i64>,
    name: Option<String>,
    charts: Vec<(ChartKey, Rc<Chart>)>,
}

impl WizardChoices {
    /// The choices a new song starts from in a set: the first subgenre, everything else left to it.
    pub(crate) fn starting_in(setlist: &Setlist) -> WizardChoices {
        WizardChoices {
            subgenre: SUBGENRES[0],
            seed: FIRST_SEED + setlist.song_names().len() as i64,
            key: None,
            tempo: None,
            name: None,
            charts: Vec::new(),
        }
    }

    pub(crate) fn subgenre(&self) -> &'static Subgenre {
        self.subgenre
    }

    pub(crate) fn set_subgenre(&mut self, subgenre: &'static Subgenre) {
        self.subgenre = subgenre;
    }

    pub(crate) fn key(&self) -> Option<&'static str> {
        self.key
    }

    pub(crate) fn set_key(&mut self, key: Option<&'static str>) {
        self.key = key;
    }

    pub(crate) fn tempo(&self) -> Option<i64> {
        self.tempo
    }

    pub(crate) fn set_tempo(&mut self, tempo: Option<i64>) {
        self.tempo = tempo;
    }

    pub(crate) fn set_name(&mut self, name: &str) {
        self.name = Some(name.to_string());
    }

    /// The song's name: the one a person typed, or else a name free in the set made from the subgenre's.
    pub(crate) fn song_name(&self, setlist: &Setlist) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => SongBuilder::free_song_name(setlist, self.subgenre.name),
        }
    }

    /// Moves on to another take, which draws everything left to the subgenre again.
    pub(crate) fn draw_another_take(&mut self) {
        self.seed += 1;
    }

    /// The choices as the wizard reads them.
    pub(crate) fn as_wizard_choices(&self) -> Choices {
        self.chosen_key().choices()
    }

    /// The chart of the song as chosen.
    pub(crate) fn chart(&mut self) -> Rc<Chart> {
        self.cached_chart(self.chosen_key())
    }

    /// The tempo and key the subgenre draws for this take, which a field shows until a person gives its own.
    pub(crate) fn drawn_frame(&mut self) -> Frame {
        let drawn = ChartKey {
            key: None,
            tempo: None,
            ..self.chosen_key()
        };
        self.cached_chart(drawn).frame
    }

    fn chosen_key(&self) -> ChartKey {
        ChartKey {
            subgenre: self.subgenre,
            seed: self.seed,
            key: self.key,
            tempo: self.tempo,
        }
    }

    fn cached_chart(&mut self, key: ChartKey) -> Rc<Chart> {
        if let Some((_, chart)) = self.charts.iter().find(|(kept, _)| kept.is_same(&key)) {
            return Rc::clone(chart);
        }
        let chart = Rc::new(Chart::write(&key.choices()));
        if self.charts.len() == CHARTS_KEPT {
            self.charts.remove(0);
        }
        self.charts.push((key, Rc::clone(&chart)));
        chart
    }
}
