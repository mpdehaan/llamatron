// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's choices as the shared field builder reaches them: the song's own, one section's of its form, one
//! player's of the band or the drummer's, read from the page's state where the songs written from them stand, and
//! changed through the state's one door.

use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, SettingsTab};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_session::document::Document;
use llamatron_song_writing::choices::composition::{Composition, TuneNode};
use llamatron_song_writing::choices::drummer::DrummerChoices;
use llamatron_song_writing::choices::member::MemberChoices;
use llamatron_song_writing::choices::section::ChosenSection;
use llamatron_song_writing::choices::{WizardChoices, WizardChoicesContext};

use super::composition_editing::change_rewriting;
use super::state::ChartPurpose;
use super::SharedState;
use crate::fields::field::Field;
use crate::fields::field_builder::{build_tab, TargetContext};
use crate::fields::layout::TabLayout;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::SettingsTarget;
use crate::fields::tab_box::FieldTab;
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// Whose choices a field changes: the song's own, the section's at a place in the form, the player's at a place in
/// the band, the drummer's, or the composition's on the panel of a node of its chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WizardPlace {
    Song,
    Section(usize),
    Player(usize),
    Drummer,
    Composition(TuneNode),
}

/// The wizard's choices of a place, in the page's state.
#[derive(Clone)]
pub(super) struct WizardRef {
    pub(super) state: SharedState,
    pub(super) place: WizardPlace,
}

/// The object a row of the wizard's choices belongs to, as its layout describes it.
trait WizardObject: for<'a> HasLayout<WizardChoicesContext<'a>> {}

impl WizardObject for WizardChoices {}

impl WizardObject for ChosenSection {}

impl WizardObject for MemberChoices {}

impl WizardObject for DrummerChoices {}

impl WizardObject for Composition {}

/// What an object's row of a setting says where the object stands; None where it has no such row.
fn resolved<O: WizardObject>(
    object: &O,
    context: &WizardChoicesContext<'_>,
    setting: SettingId,
) -> Option<ResolvedRow> {
    let row = <O as HasLayout<WizardChoicesContext<'_>>>::layout().into_setting(setting)?;
    // The wizard's objects stand on nothing but their own settings, so the object itself gives its defaults.
    Some(ResolvedRow::of(&row, object, context, object))
}

/// Stores a value through an object's row of a setting.
fn stored<O: WizardObject>(
    object: &mut O,
    setting: SettingId,
    value: &PlainValue,
) -> Result<(), ValueError> {
    match <O as HasLayout<WizardChoicesContext<'_>>>::layout().into_setting(setting) {
        Some(row) => row.value().store(object, value),
        None => Ok(()),
    }
}

impl WizardRef {
    pub(super) fn at(state: &SharedState, place: WizardPlace) -> WizardRef {
        WizardRef { state: state.clone(), place }
    }

    /// The place's tab of a label, as its object's layout places its settings, drawn by the shared builder.
    pub(super) fn tab(&self, app: &App, label: &str) -> Option<FieldTab> {
        let placed = match self.place {
            WizardPlace::Song => placed_tabs::<WizardChoices>(),
            WizardPlace::Section(_) => placed_tabs::<ChosenSection>(),
            WizardPlace::Player(_) => placed_tabs::<MemberChoices>(),
            WizardPlace::Drummer => placed_tabs::<DrummerChoices>(),
            WizardPlace::Composition(_) => placed_tabs::<Composition>(),
        };
        let tab = placed.into_iter().find(|tab| tab.label == label)?;
        let context = TargetContext { app, target: self };
        Some(build_tab(TabLayout::placed(tab), &context))
    }

    /// The fields of the place's tab of a label, its columns one after another.
    pub(super) fn fields(&self, app: &App, label: &str) -> Vec<Field> {
        let tab = self.tab(app, label).unwrap_or_default();
        tab.columns.into_iter().flat_map(|column| column.fields).collect()
    }

    /// What the row of a setting says where the place's object stands.
    fn facts(&self, setting: SettingId) -> Option<ResolvedRow> {
        let mut state = self.state.borrow_mut();
        let chart = state.chart(ChartPurpose::Chosen);
        let drawn_key = state.chart(ChartPurpose::DrawnKey);
        let drawn_scale = state.chart(ChartPurpose::DrawnScale);
        let drawn_composition = state.chart(ChartPurpose::DrawnComposition);
        let (place, node) = match self.place {
            WizardPlace::Song | WizardPlace::Drummer => (0, None),
            WizardPlace::Section(place) | WizardPlace::Player(place) => (place, None),
            WizardPlace::Composition(node) => (0, Some(node)),
        };
        let context = WizardChoicesContext {
            chart: &chart,
            drawn_key: &drawn_key,
            drawn_scale: &drawn_scale,
            drawn_composition: &drawn_composition,
            place,
            node,
        };
        match self.place {
            WizardPlace::Song => resolved(state.choices(), &context, setting),
            WizardPlace::Player(place) => {
                resolved(state.choices().players().get(place)?, &context, setting)
            }
            WizardPlace::Drummer => resolved(state.choices().drummer(), &context, setting),
            WizardPlace::Composition(_) => {
                resolved(state.choices().composition(), &context, setting)
            }
            WizardPlace::Section(place) => {
                let form = state.own_form();
                resolved(form.get(place)?, &context, setting)
            }
        }
    }

    /// Stores a value of a setting of the place's object; nothing changes where the object refuses it. A composition's
    /// change that writes a node's notes again asks first where a person wrote them by hand.
    /// Stores a value in the page's state alone, which Apply makes a song of; a refusal is said on the status line.
    fn store(&self, app: &mut App, setting: SettingId, value: &PlainValue) {
        let mut state = self.state.borrow_mut();
        let changed = match self.place {
            WizardPlace::Song => state.change(|choices| stored(choices, setting, value)),
            WizardPlace::Section(place) => {
                state.change_section(place, |section| stored(section, setting, value))
            }
            WizardPlace::Player(place) => {
                state.change_player(place, |player| stored(player, setting, value))
            }
            WizardPlace::Drummer => {
                state.change(|choices| stored(choices.drummer_mut(), setting, value))
            }
            WizardPlace::Composition(_) => {
                drop(state);
                let value = value.clone();
                let change = Rc::new(move |composition: &mut Composition| {
                    stored(composition, setting, &value)
                });
                change_rewriting(app, &self.state, TuneNode::rewritten_by(setting), change);
                return;
            }
        };
        app.taken(changed);
    }
}

fn placed_tabs<O: WizardObject>() -> Vec<SettingsTab> {
    <O as HasLayout<WizardChoicesContext<'_>>>::layout().tab_placements()
}

impl SettingsTarget for WizardRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<WizardRef>] {
        &[]
    }

    fn stored_value(&self, _document: &Document, setting: SettingId) -> Option<Data> {
        self.facts(setting)?.own.into_data()
    }

    /// The wizard's choices are no part of the set until Apply, so the page's state alone changes.
    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        self.store(app, setting, &PlainValue::of(value.as_ref()));
    }

    fn exists(&self, _document: &Document) -> bool {
        true
    }

    fn row_facts(&self, _document: &Document, setting: SettingId) -> Option<ResolvedRow> {
        self.facts(setting)
    }

    /// The wizard's gauges are as wide as their numbers are many, a cell a step.
    fn gauge_layout(&self, facts: &ResolvedRow) -> Option<GaugeLayout> {
        let (lowest, highest) = facts.range?;
        Some(GaugeLayout::Bare((highest - lowest).max(1) as usize))
    }
}
