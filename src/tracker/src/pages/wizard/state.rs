// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the song wizard's page holds until Apply: the wizard's choices, the song's name, the chart written from the
//! choices (written once for each change), the node each tree's panel shows, and the section carried in Move mode.

use std::rc::Rc;

use llamatron_core::editing::plain::PlainValue;
use llamatron_model::file::constants::file_format::SetSectionWords as SetSection;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::values::scale::ScaleType;
use llamatron_music_theory::numeral::Numeral;
use llamatron_song_writing::band::MemberType;
use llamatron_song_writing::band_choices::MemberChoices;
use llamatron_song_writing::chart::{
    Chart, ChosenSection, DrummerChoices, SectionKind, WizardChoices,
};
use llamatron_song_writing::composition::Composition;
use llamatron_song_writing::energy::Arc;
use llamatron_song_writing::form::FormSection;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::last_chorus::LeadDouble;
use llamatron_song_writing::returns::ChosenChanges;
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

    /// Changes the choices, which every chart written before then no longer shows.
    pub(super) fn change(&mut self, change: impl FnOnce(&mut WizardChoices)) {
        change(&mut self.choices);
        self.revision += 1;
    }

    pub(super) fn set_key(&mut self, key: Option<&'static str>) {
        self.change(|choices| choices.set_key(key));
    }

    pub(super) fn set_tempo(&mut self, tempo: Option<i64>) {
        self.change(|choices| choices.set_tempo(tempo));
    }

    pub(super) fn set_scale(&mut self, scale: Option<ScaleType>) {
        self.change(|choices| choices.set_scale(scale));
    }

    pub(super) fn set_arc(&mut self, arc: Option<Arc>) {
        self.change(|choices| choices.set_arc(arc));
    }

    pub(super) fn set_contrast(&mut self, contrast: Option<i64>) {
        self.change(|choices| choices.set_contrast(contrast));
    }

    /// A bar's chord for every section of a kind, or None to give the bar back to the subgenre.
    pub(super) fn set_chord(&mut self, part: SectionKind, bar: usize, chord: Option<Numeral>) {
        self.change(|choices| choices.set_chord(part, bar, chord));
    }

    /// Changes a person's choice about one player of the band.
    fn change_player(&mut self, player: usize, change: impl FnOnce(&mut MemberChoices)) {
        if let Some(choice) = self.choices.player_mut(player) {
            change(choice);
        }
        self.revision += 1;
    }

    pub(super) fn set_plays(&mut self, player: usize, is_in: Option<bool>) {
        self.change_player(player, |choice| choice.is_in = is_in);
    }

    pub(super) fn set_double(&mut self, player: usize, double: Option<LeadDouble>) {
        self.change_player(player, |choice| choice.double = double);
    }

    pub(super) fn set_player_type(&mut self, player: usize, player_type: Option<MemberType>) {
        self.change_player(player, |choice| choice.player_type = player_type);
    }

    /// Sets one of a person's choices about the song, kept where `keep` puts it, or gives it back with None.
    pub(super) fn set_song_choice<T>(
        &mut self,
        keep: fn(&mut WizardChoices, Option<T>),
        value: Option<T>,
    ) {
        self.change(|choices| keep(choices, value));
    }

    /// Sets one of a person's choices about the drummer, kept where `keep` puts it, or gives it back with None.
    pub(super) fn set_drummer<T>(
        &mut self,
        keep: fn(&mut DrummerChoices, Option<T>),
        value: Option<T>,
    ) {
        let mut drummer = self.choices.drummer();
        keep(&mut drummer, value);
        self.change(|choices| choices.set_drummer(drummer));
    }

    pub(super) fn set_sound(&mut self, player: usize, sound: Option<i64>) {
        self.change_player(player, |choice| choice.sound = sound);
    }

    /// Sets one of a player's Musician touch settings, or gives it back to the player's type with None.
    pub(super) fn set_touch(
        &mut self,
        player: usize,
        setting: GeneratorField,
        value: Option<PlainValue>,
    ) {
        self.change_player(player, |choice| choice.set_touch(setting, value));
    }

    /// Starts again from a subgenre, leaving everything to it, under the same take's seed.
    pub(super) fn set_subgenre(&mut self, subgenre: &'static Subgenre) {
        let seed = self.choices.seed();
        self.change(|choices| *choices = WizardChoices::new(subgenre, seed));
    }

    pub(super) fn set_editing(&mut self, editing: Option<TuneEdit>) {
        self.editing = editing;
    }

    /// The notes being edited, handed over once.
    pub(super) fn take_editing(&mut self) -> Option<TuneEdit> {
        self.editing.take()
    }

    /// Changes the Composition tab's choices.
    pub(super) fn change_composition(&mut self, change: impl FnOnce(&mut Composition)) {
        let mut composition = self.choices.composition().clone();
        change(&mut composition);
        self.change(|choices| choices.set_composition(composition));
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
            ChartPurpose::DrawnKey => choices.set_key(None),
            ChartPurpose::DrawnScale => choices.set_scale(None),
            ChartPurpose::DrawnComposition => {
                let mut drawn = choices.composition().clone();
                drawn.leave_choices_to_the_subgenre();
                choices.set_composition(drawn);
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
        chart
            .sections
            .iter()
            .map(|section| ChosenSection {
                section: FormSection { part: section.part, bars: section.bars() },
                energy: None,
                plays: section.plays.clone(),
                drums: section.drums,
                changes: ChosenChanges::default(),
                drawn_changes: chart.verse_returns.drawn_of(section).to_vec(),
                enters: section.enters,
                fade: section.fade,
            })
            .collect()
    }

    /// Changes one section of the form, which makes the form a person's own.
    pub(super) fn change_section(&mut self, place: usize, change: impl FnOnce(&mut ChosenSection)) {
        let mut form = self.own_form();
        if let Some(section) = form.get_mut(place) {
            change(section);
        }
        self.change(|choices| choices.set_form(Some(form)));
    }

    /// Adds a section at the end of the form, of the kind and length of the section at a place, its Energy and its
    /// players left to the arc.
    pub(super) fn add_section(&mut self, like: usize) -> usize {
        let mut form = self.own_form();
        let last = form.len().saturating_sub(1);
        let Some(model) = form.get(like.min(last)) else {
            return 0;
        };
        form.push(ChosenSection::of(model.section));
        let added = form.len() - 1;
        self.change(|choices| choices.set_form(Some(form)));
        added
    }

    /// Copies the section at a place, with every choice made for it, to just after it.
    pub(super) fn copy_section(&mut self, place: usize) {
        let mut form = self.own_form();
        let Some(copy) = form.get(place).cloned() else {
            return;
        };
        form.insert(place + 1, copy);
        self.change(|choices| choices.set_form(Some(form)));
    }

    pub(super) fn delete_section(&mut self, place: usize) {
        let mut form = self.own_form();
        if place < form.len() {
            form.remove(place);
        }
        self.change(|choices| choices.set_form(Some(form)));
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
        self.change(|choices| choices.set_form(Some(form)));
        true
    }

    pub(super) fn put_down(&mut self) {
        self.carrying.mode.put_down();
    }

    pub(super) fn take_cursor_step(&mut self) -> Option<StepWay> {
        self.carrying.cursor_step.take()
    }
}
