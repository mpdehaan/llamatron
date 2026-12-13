// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the song wizard's page holds until Apply: the wizard's choices, the song's name, the chart written from the
//! choices (written once for each change), the node each tree's panel shows, and the section carried in Move mode.

use std::rc::Rc;

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::SetSectionWords as SetSection;
use llamatron_model::objects::setlist::Setlist;
use llamatron_song_writing::chart::Chart;
use llamatron_song_writing::choices::composition::Composition;
use llamatron_song_writing::choices::member::MemberChoices;
use llamatron_song_writing::choices::own_form::SectionRequest;
use llamatron_song_writing::choices::section::ChosenSection;
use llamatron_song_writing::choices::{WizardChoices, KEY, SCALE};
use llamatron_song_writing::genres::SUBGENRES;

use super::composition_editing::TuneEdit;
use super::names::section_name;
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
    /// objects refuses changes nothing, and the refusal is handed back; a change that cannot be refused says so by its
    /// refusal's type, Infallible.
    pub(super) fn change<E>(
        &mut self,
        change: impl FnOnce(&mut WizardChoices) -> Result<(), E>,
    ) -> Result<(), E> {
        change(&mut self.choices)?;
        self.revision += 1;
        Ok(())
    }

    /// Changes a person's choices about one player of the band.
    pub(super) fn change_player(
        &mut self,
        player: usize,
        change: impl FnOnce(&mut MemberChoices) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        self.change(|choices| choices.player_mut(player).map_or(Ok(()), change))
    }

    pub(super) fn set_editing(&mut self, editing: Option<TuneEdit>) {
        self.editing = editing;
    }

    /// The notes being edited, handed over once.
    pub(super) fn take_editing(&mut self) -> Option<TuneEdit> {
        self.editing.take()
    }

    /// Changes the Composition tab's choices.
    pub(super) fn change_composition<E>(
        &mut self,
        change: impl FnOnce(&mut Composition) -> Result<(), E>,
    ) -> Result<(), E> {
        self.change(|choices| change(choices.composition_mut()))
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
            ChartPurpose::DrawnKey => choices.unset(&KEY),
            ChartPurpose::DrawnScale => choices.unset(&SCALE),
            ChartPurpose::DrawnComposition => {
                choices.composition_mut().leave_choices_to_the_subgenre();
            }
        }
        choices
    }

    /// The form as a person's own: the one already made, or the chart's as it stands.
    pub(super) fn own_form(&mut self) -> Vec<ChosenSection> {
        let chart = self.chart(ChartPurpose::Chosen);
        self.choices.own_form(&chart)
    }

    /// Changes one section of the form, which makes the form a person's own; a value the section refuses changes
    /// nothing, and the refusal is handed back.
    pub(super) fn change_section(
        &mut self,
        place: usize,
        change: impl FnOnce(&mut ChosenSection) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let mut form = self.own_form();
        form.get_mut(place).map_or(Ok(()), change)?;
        self.set_form(form);
        Ok(())
    }

    /// Makes a form the person's own.
    fn set_form(&mut self, form: Vec<ChosenSection>) {
        self.choices.set_form(Some(form));
        self.revision += 1;
    }

    /// The name of the form's section at a place, as the tree shows it.
    pub(super) fn section_name_at(&mut self, place: usize) -> Option<String> {
        let chart = self.chart(ChartPurpose::Chosen);
        chart.sections.get(place).map(|section| section_name(&chart.sections, section))
    }

    /// Why the form refuses an action on its sections; none where it takes it.
    pub(super) fn form_refusal(&mut self, kind: ListActionKind) -> Option<ValueError> {
        let chart = self.chart(ChartPurpose::Chosen);
        self.choices.form_refusal(&chart, kind)
    }

    /// Does an action on the form's sections; the place of the section it leaves, none where nothing changed.
    pub(super) fn perform_on_form(&mut self, request: SectionRequest) -> Option<usize> {
        let chart = self.chart(ChartPurpose::Chosen);
        let left = self.choices.perform_on_form(&chart, request).ok().flatten();
        if left.is_some() {
            self.revision += 1;
        }
        left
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

    /// Carries the section in Move mode one place up or down, and returns its place where it moved.
    pub(super) fn carry(&mut self, step: StepWay) -> Option<usize> {
        let request = SectionRequest::carrying(self.carrying.place, step.offset());
        let to = self.perform_on_form(request)?;
        self.carrying.place = to;
        self.carrying.cursor_step = Some(step);
        Some(to)
    }

    pub(super) fn put_down(&mut self) {
        self.carrying.mode.put_down();
    }

    pub(super) fn take_cursor_step(&mut self) -> Option<StepWay> {
        self.carrying.cursor_step.take()
    }
}
