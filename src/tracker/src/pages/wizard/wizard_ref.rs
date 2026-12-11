// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's choices as the shared field builder reaches them: the song's own, or one section's of its form,
//! read from the page's state where the songs written from them stand, and changed through the state's one door.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, SettingsTab};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_song_writing::choices::section::ChosenSection;
use llamatron_song_writing::choices::{WizardChoices, WizardChoicesContext};

use super::state::ChartPurpose;
use super::SharedState;
use crate::document::Document;
use crate::fields::field_builder::{build_tab, TargetContext};
use crate::fields::layout::TabLayout;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{EditScope, SettingsTarget};
use crate::fields::tab_box::FieldTab;
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// Whose choices a field changes: the song's own, or the section's at a place in the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WizardPlace {
    Song,
    Section(usize),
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

/// What an object's row of a setting says where the object stands; None where it has no such row.
fn resolved<O: WizardObject>(
    object: &O,
    context: &WizardChoicesContext<'_>,
    setting: SettingId,
) -> Option<ResolvedRow> {
    let row = <O as HasLayout<WizardChoicesContext<'_>>>::layout().row(setting)?;
    // The wizard's objects stand on nothing but their own settings, so the object itself gives its defaults.
    Some(ResolvedRow::of(&row, object, context, object))
}

/// Stores a value through an object's row of a setting.
fn stored<O: WizardObject>(
    object: &mut O,
    setting: SettingId,
    value: &PlainValue,
) -> Result<(), Refusal> {
    match <O as HasLayout<WizardChoicesContext<'_>>>::layout().row(setting) {
        Some(row) => row.value.store(object, value),
        None => Ok(()),
    }
}

impl WizardRef {
    pub(super) fn song(state: &SharedState) -> WizardRef {
        WizardRef { state: state.clone(), place: WizardPlace::Song }
    }

    pub(super) fn section(state: &SharedState, place: usize) -> WizardRef {
        WizardRef { state: state.clone(), place: WizardPlace::Section(place) }
    }

    /// The place's tab of a label, as its object's layout places its settings, drawn by the shared builder.
    pub(super) fn tab(&self, app: &App, label: &str) -> Option<FieldTab> {
        let placed = match self.place {
            WizardPlace::Song => placed_tabs::<WizardChoices>(),
            WizardPlace::Section(_) => placed_tabs::<ChosenSection>(),
        };
        let tab = placed.into_iter().find(|tab| tab.label == label)?;
        let context = TargetContext { app, target: self };
        Some(build_tab(TabLayout::placed(tab), &context))
    }

    fn facts(&self, setting: SettingId) -> Option<ResolvedRow> {
        let mut state = self.state.borrow_mut();
        let chart = state.chart(ChartPurpose::Chosen);
        let drawn_key = state.chart(ChartPurpose::DrawnKey);
        let drawn_scale = state.chart(ChartPurpose::DrawnScale);
        let place = match self.place {
            WizardPlace::Song => 0,
            WizardPlace::Section(place) => place,
        };
        let context = WizardChoicesContext {
            chart: &chart,
            drawn_key: &drawn_key,
            drawn_scale: &drawn_scale,
            place,
        };
        match self.place {
            WizardPlace::Song => resolved(state.choices(), &context, setting),
            WizardPlace::Section(place) => {
                let form = state.own_form();
                resolved(form.get(place)?, &context, setting)
            }
        }
    }

    fn store(&self, setting: SettingId, value: &PlainValue) {
        let mut state = self.state.borrow_mut();
        match self.place {
            WizardPlace::Song => state.change(|choices| stored(choices, setting, value)),
            WizardPlace::Section(place) => {
                state.change_section(place, |section| stored(section, setting, value));
            }
        }
    }
}

fn placed_tabs<O: WizardObject>() -> Vec<SettingsTab> {
    <O as HasLayout<WizardChoicesContext<'_>>>::layout().placed()
}

impl SettingsTarget for WizardRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<WizardRef>] {
        &[]
    }

    fn stored_value(&self, _document: &Document, setting: SettingId) -> Option<Data> {
        self.facts(setting)?.own.into_data()
    }

    /// The wizard's choices are no part of the set until Apply, so nothing in it is written.
    fn write_in(&self, _edited: &mut EditScope<'_>, _setting: SettingId, _value: Option<Data>) {}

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

    /// Changes the page's state alone, which Apply makes a song of.
    fn write_all(&self, _app: &mut App, written: Vec<(SettingId, Option<Data>)>) {
        for (setting, value) in written {
            self.store(setting, &PlainValue::of(value.as_ref()));
        }
    }
}
