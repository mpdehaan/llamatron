// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the song wizard's page holds until Apply: the wizard's choices, the song's name, the chart written from the
//! choices (written once for each change), the node each tree's panel shows, and the section carried in Move mode.

use std::rc::Rc;

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::refusal::Refusal;
use llamatron_model::file::constants::file_format::SetSectionWords as SetSection;
use llamatron_model::objects::setlist::Setlist;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::composition::Composition;
use llamatron_song_writing::choices::member::MemberChoices;
use llamatron_song_writing::choices::section::ChosenSection;
use llamatron_song_writing::choices::{WizardChoices, KEY, SCALE};
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::subgenre::Subgenre;

use super::composition_editing::TuneEdit;
use crate::keys::stepping::StepWay;
use crate::page_core::move_mode::MoveMode;

/// The seed of the first take in a set with no songs; each song already in the set moves it on by one, so that two
/// songs made one after the other differ.
const FIRST_SEED: i64 = 1;

/// The tabs that hold a tree of nodes beside a panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TreeTab {
    Form,
    Band,
    Composition,
}

/// What a chart is written to show: the song as chosen, or what the subgenre would draw for the key or for the scale
/// if a person left it, which those fields show until a person gives their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ChartPurpose {
    Chosen,
    DrawnKey,
    DrawnScale,
    /// What the subgenre would draw for the Composition tab's writer and plans, the takes and the notes written by
    /// hand kept.
    DrawnComposition,
}

/// A chart written for the choices as they stood at a revision.
struct CachedChart {
    revision: u64,
    of: ChartPurpose,
    chart: Rc<Chart>,
}

/// The section carried in Move mode, by its place in the form.
#[derive(Default)]
struct CarriedSection {
    mode: MoveMode,
    place: usize,
    cursor_step: Option<StepWay>,
}

pub(crate) struct WizardState {
    choices: WizardChoices,
    name: Option<String>,
    /// Counts every change, so that a chart written before it is written again.
    revision: u64,
    charts: Vec<CachedChart>,
    /// The node chosen in each tree, in the order of TREE_TABS.
    chosen: Vec<usize>,
    carrying: CarriedSection,
    /// The notes the pattern editor has open over the page, in a draft of the set, where any are.
    editing: Option<TuneEdit>,
}

/// The tabs that hold a tree, in the order of their tabs.
const TREE_TABS: &[TreeTab] = &[TreeTab::Form, TreeTab::Band, TreeTab::Composition];

impl TreeTab {
    fn index(self) -> usize {
        TREE_TABS.iter().position(|tab| *tab == self).unwrap_or(0)
    }
}

impl WizardState {
    /// The choices a new song starts from in a set: the first subgenre, everything else left to it.
    pub(crate) fn starting_in(setlist: &Setlist) -> WizardState {
        let seed = FIRST_SEED + setlist.song_names().len() as i64;
        WizardState {
            choices: WizardChoices::new(SUBGENRES[0], seed),
            name: None,
            revision: 0,
            charts: Vec::new(),
            chosen: vec![0; TREE_TABS.len()],
            carrying: CarriedSection::default(),
            editing: None,
        }
    }

    pub(super) fn choices(&self) -> &WizardChoices {
        &self.choices
    }

    /// Changes the choices, which every chart written before then no longer shows; a value one of the choices'
    /// objects refuses changes nothing, and the page offers none.
    pub(super) fn change(
        &mut self,
        change: impl FnOnce(&mut WizardChoices) -> Result<(), Refusal>,
    ) {
        if change(&mut self.choices).is_ok() {
            self.revision += 1;
        }
    }

    /// Changes a person's choices about one player of the band.
    pub(super) fn change_player(
        &mut self,
        player: usize,
        change: impl FnOnce(&mut MemberChoices) -> Result<(), Refusal>,
    ) {
        self.change(|choices| choices.player_mut(player).map_or(Ok(()), change));
    }

    /// Starts again from a subgenre, leaving everything to it, under the same take's seed.
    pub(super) fn set_subgenre(&mut self, subgenre: &'static Subgenre) {
        let seed = self.choices.seed();
        self.change(|choices| {
            *choices = WizardChoices::new(subgenre, seed);
            Ok(())
        });
    }

    pub(super) fn set_editing(&mut self, editing: Option<TuneEdit>) {
        self.editing = editing;
    }

    /// The notes being edited, handed over once.
    pub(super) fn take_editing(&mut self) -> Option<TuneEdit> {
        self.editing.take()
    }

    /// Changes the Composition tab's choices.
    pub(super) fn change_composition(
        &mut self,
        change: impl FnOnce(&mut Composition) -> Result<(), Refusal>,
    ) {
        self.change(|choices| change(choices.composition_mut()));
    }

    pub(super) fn set_name(&mut self, name: &str) {
        self.name = Some(name.to_string());
    }

    /// The song's name: the one a person typed, or else a name free in the set made from the subgenre's.
    pub(super) fn song_name(&self, setlist: &Setlist) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => setlist.free_name(SetSection::SONGS, self.choices.subgenre().name),
        }
    }

    /// A chart of the song, written once for each change.
    pub(super) fn chart(&mut self, of: ChartPurpose) -> Rc<Chart> {
        let revision = self.revision;
        let cached =
            self.charts.iter().find(|cached| cached.revision == revision && cached.of == of);
        if let Some(cached) = cached {
            return Rc::clone(&cached.chart);
        }
        let chart = Rc::new(Chart::write(&self.choices_for(of)));
        self.charts.retain(|cached| cached.revision == revision);
        self.charts.push(CachedChart { revision, of, chart: Rc::clone(&chart) });
        chart
    }

    fn choices_for(&self, of: ChartPurpose) -> WizardChoices {
        let mut choices = self.choices.clone();
        match of {
            ChartPurpose::Chosen => {}
            // Taking a setting out is never refused.
            ChartPurpose::DrawnKey => choices.set(&KEY, None).unwrap_or_default(),
            ChartPurpose::DrawnScale => choices.set(&SCALE, None).unwrap_or_default(),
            ChartPurpose::DrawnComposition => {
                choices.composition_mut().leave_choices_to_the_subgenre();
            }
        }
        choices
    }

    /// The form as a person's own: the one already made, or the chart's as it stands.
    pub(super) fn own_form(&mut self) -> Vec<ChosenSection> {
        if let Some(own) = self.choices.form() {
            return own.to_vec();
        }
        let chart = self.chart(ChartPurpose::Chosen);
        chart.sections.iter().map(|section| ChosenSection::as_written(section, &chart)).collect()
    }

    /// Changes one section of the form, which makes the form a person's own; a value the section refuses changes
    /// nothing.
    pub(super) fn change_section(
        &mut self,
        place: usize,
        change: impl FnOnce(&mut ChosenSection) -> Result<(), Refusal>,
    ) {
        let mut form = self.own_form();
        if form.get_mut(place).map_or(Ok(()), change).is_ok() {
            self.set_form(form);
        }
    }

    /// Makes a form the person's own.
    fn set_form(&mut self, form: Vec<ChosenSection>) {
        self.change(|choices| {
            choices.set_form(Some(form));
            Ok(())
        });
    }

    /// Adds a section at the end of the form, of the kind and length of the section at a place, its Energy and its
    /// players left to the arc.
    pub(super) fn add_section(&mut self, like: usize) -> usize {
        let mut form = self.own_form();
        let last = form.len().saturating_sub(1);
        let Some(model) = form.get(like.min(last)) else {
            return 0;
        };
        form.push(ChosenSection::of(model.section()));
        let added = form.len() - 1;
        self.set_form(form);
        added
    }

    /// Copies the section at a place, with every choice made for it, to just after it.
    pub(super) fn copy_section(&mut self, place: usize) {
        let mut form = self.own_form();
        let Some(copy) = form.get(place).cloned() else {
            return;
        };
        form.insert(place + 1, copy);
        self.set_form(form);
    }

    pub(super) fn delete_section(&mut self, place: usize) {
        let mut form = self.own_form();
        if place < form.len() {
            form.remove(place);
        }
        self.set_form(form);
    }

    /// The node whose panel a tree shows.
    pub(super) fn chosen(&self, tab: TreeTab) -> usize {
        self.chosen[tab.index()]
    }

    pub(super) fn choose(&mut self, tab: TreeTab, node: usize) {
        self.chosen[tab.index()] = node;
    }

    pub(super) fn is_carrying(&self) -> bool {
        self.carrying.mode.is_carrying()
    }

    pub(super) fn carried(&self) -> Option<usize> {
        self.is_carrying().then_some(self.carrying.place)
    }

    pub(super) fn pick_up(&mut self, place: usize, mode: impl FnOnce(&mut MoveMode)) {
        self.carrying.place = place;
        mode(&mut self.carrying.mode);
    }

    /// Carries the section in Move mode one place up or down, and returns whether it moved.
    pub(super) fn carry(&mut self, step: StepWay) -> bool {
        let mut form = self.own_form();
        let from = self.carrying.place;
        let Some(to) =
            from.checked_add_signed(step.offset() as isize).filter(|to| *to < form.len())
        else {
            return false;
        };
        form.swap(from, to);
        self.carrying.place = to;
        self.carrying.cursor_step = Some(step);
        self.set_form(form);
        true
    }

    pub(super) fn put_down(&mut self) {
        self.carrying.mode.put_down();
    }

    pub(super) fn take_cursor_step(&mut self) -> Option<StepWay> {
        self.carrying.cursor_step.take()
    }
}
