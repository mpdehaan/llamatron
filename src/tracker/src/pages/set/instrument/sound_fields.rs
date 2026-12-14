// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of a built-in sound's page, an instrument's or a mixer's: each row of its tabs as the session places it,
//! drawn from the row's object and stored back into its owner's sound, each putting back the part it belongs to with
//! the reset key.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::RowIndex;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::setting::SettingId;
use llamatron_session::document::addresses::InstrumentRef;
use llamatron_session::document::sound_addresses::{
    kit_of, FieldLabels, SoundItemRef, SoundOwner, SoundRef, VoicePartRef, VoicePlace,
};
use llamatron_session::document::sound_resets::ResetTarget;
use llamatron_session::document::sound_tabs::{
    SoundColumn, SoundField, SoundPage, SoundRow, SoundTab, SoundTabKind,
};
use llamatron_session::document::Document;
use llamatron_synthesis::synth::matrix::settings::MatrixRoute;
use llamatron_synthesis::synth::sound::block::EffectBlock;
use llamatron_synthesis::synth::sound::list_item::SoundListItem;
use llamatron_synthesis::synth::sound::modulator_slot::ModulatorSlot;

use super::kit::name_field;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{change_set, SettingsTarget};
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// A kit voice's gauges are narrow, so that its settings fit beside the list of voices at 80 columns.
const KIT_GAUGE_CELLS: usize = 8;

impl SettingsTarget for SoundRef {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<SoundRef>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        SoundRef::stored_value(self, document, setting)
    }

    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        change_set(app, |edited| self.change_in(edited, setting, value.as_ref()));
    }

    fn exists(&self, document: &Document) -> bool {
        SoundRef::exists(self, document)
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow> {
        SoundRef::row_facts(self, document, setting)
    }

    fn field_labels(&self, facts: &ResolvedRow) -> Option<FieldLabels> {
        SoundRef::labels(facts)
    }
}

impl<I: SoundListItem + 'static> SettingsTarget for SoundItemRef<I> {
    type SettingId = SettingId;

    fn setting_specs(&self) -> &'static [SettingSpec<SoundItemRef<I>>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: SettingId) -> Option<Data> {
        SoundItemRef::stored_value(self, document, setting)
    }

    fn write(&self, app: &mut App, setting: SettingId, value: Option<Data>) {
        change_set(app, |edited| self.change_in(edited, setting, value.as_ref()));
    }

    fn exists(&self, document: &Document) -> bool {
        self.owner().sound_in(document).is_some()
    }

    fn row_facts(&self, document: &Document, setting: SettingId) -> Option<ResolvedRow> {
        SoundItemRef::row_facts(self, document, setting)
    }

    fn field_labels(&self, facts: &ResolvedRow) -> Option<FieldLabels> {
        Some(self.labels(facts))
    }
}

impl SettingsTarget for VoicePartRef {
    type SettingId = RowIndex;

    fn setting_specs(&self) -> &'static [SettingSpec<VoicePartRef>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: RowIndex) -> Option<Data> {
        VoicePartRef::stored_value(self, document, setting)
    }

    fn write(&self, app: &mut App, setting: RowIndex, value: Option<Data>) {
        change_set(app, |edited| self.change_in(edited, setting, value.as_ref()));
    }

    fn exists(&self, document: &Document) -> bool {
        VoicePartRef::exists(self, document)
    }

    fn row_facts(&self, document: &Document, setting: RowIndex) -> Option<ResolvedRow> {
        VoicePartRef::row_facts(self, document, setting)
    }

    fn field_labels(&self, facts: &ResolvedRow) -> Option<FieldLabels> {
        Some(self.labels(facts))
    }

    fn gauge_layout(&self, _facts: &ResolvedRow) -> Option<GaugeLayout> {
        let is_kit_voice = matches!(self.place, VoicePlace::KitVoice { .. });
        is_kit_voice.then_some(GaugeLayout::InARow(KIT_GAUGE_CELLS))
    }
}

impl InstrumentEditor {
    /// The instrument's tab of a kind as the session places it; the Mod Matrix drawn as its table.
    pub(super) fn sound_tab(&self, app: &App, kind: SoundTabKind, wiring: &mut Wiring) -> FieldTab {
        let Some(page) = SoundPage::of_instrument(&app.session.document, &self.name) else {
            return FieldTab::new(kind.label(), Vec::new());
        };
        let mut tab = match kind {
            SoundTabKind::Matrix => self.matrix_tab(app, page.sound(), wiring),
            _ => {
                let placed = page.tab(&app.session.document, kind, app.view.kit_voice + 1);
                sound_field_tab(app, &page, &placed, wiring)
            }
        };
        tab.starts_group = kind.starts_group();
        tab
    }
}

/// A sound's tab as its fields draw it.
pub(in crate::pages::set) fn sound_field_tab(
    app: &App,
    page: &SoundPage,
    tab: &SoundTab,
    wiring: &Wiring,
) -> FieldTab {
    let column = |column: &SoundColumn| TabColumn {
        boxed: column.is_boxed,
        joined: column.is_joined,
        reserved_lines: column.reserved_lines,
        fields_above_heading: column.fields_above_heading,
        blank_lines_above: column.blank_lines_above,
        ..TabColumn::new(column.heading.as_deref(), sound_fields(app, page, &column.fields, wiring))
    };
    let columns = tab.columns.iter().map(column).collect();
    let mut built = FieldTab::new(&tab.label, columns);
    built.top = sound_fields(app, page, &tab.top, wiring);
    built
}

/// The fields of a column's rows, the cells of a line of a part's rows joined into one field.
fn sound_fields(app: &App, page: &SoundPage, fields: &[SoundField], wiring: &Wiring) -> Vec<Field> {
    let document = &app.session.document;
    let line_of = |row: SoundRow| match row {
        SoundRow::Part { place, key } => {
            VoicePartRef { owner: page.owner().clone(), place }.row_facts(document, key)?.line
        }
        _ => None,
    };
    let mut built = Vec::new();
    let mut rows = fields.iter().peekable();
    while let Some(each) = rows.next() {
        let field = sound_field(app, page, each.row, wiring);
        let field = if each.has_gap_above { field.with_gap_above() } else { field };
        let (Some(line), SoundRow::Part { place, .. }) = (line_of(each.row), each.row) else {
            built.push(field);
            continue;
        };
        let mut cells = vec![field.pad_value(line.width)];
        while let Some(next) =
            rows.next_if(|next| line_of(next.row).is_some_and(|next| next.place == line.place))
        {
            let width = line_of(next.row).map_or(0, |next| next.width);
            cells.push(sound_field(app, page, next.row, wiring).pad_value(width));
        }
        let labels = VoicePartRef { owner: page.owner().clone(), place }.line_labels(line);
        built.push(Field::with_cells(&labels.full, cells).with_label_override(&labels.shown));
    }
    built
}

/// A row's field, putting back the part it belongs to with the reset key.
fn sound_field(app: &App, page: &SoundPage, row: SoundRow, wiring: &Wiring) -> Field {
    let owner = page.owner().clone();
    let item = |setting: SettingId, number: usize| match row {
        SoundRow::Block { .. } => item_field::<EffectBlock>(app, page, number, setting),
        SoundRow::Modulator { .. } => item_field::<ModulatorSlot>(app, page, number, setting),
        _ => item_field::<MatrixRoute>(app, page, number, setting),
    };
    let field = match (row, &owner) {
        (SoundRow::Instrument(setting), SoundOwner::Instrument(name)) => {
            let target = InstrumentRef { name: name.clone() };
            setting_field(setting, &TargetContext { app, target: &target })
        }
        (SoundRow::Sound(setting), SoundOwner::Instrument(name)) => {
            let Some(target) = SoundRef::of(&app.session.document, name) else {
                return Field::fixed("", "");
            };
            setting_field(setting, &TargetContext { app, target: &target })
        }
        (
            SoundRow::Block { number, setting }
            | SoundRow::Modulator { number, setting }
            | SoundRow::Route { number, setting },
            _,
        ) => item(setting, number),
        (SoundRow::Part { place, key }, _) => {
            setting_field(key, &TargetContext { app, target: &VoicePartRef { owner, place } })
        }
        (SoundRow::KitVoice(number), _) => {
            let voices = kit_of(page.sound()).voices();
            let chosen = page.chosen_voice(app.view.kit_voice + 1);
            let Some(voice) = voices.item(number) else { return Field::fixed("", "") };
            return name_field(voice, number, chosen, wiring);
        }
        (SoundRow::Mixer(setting), SoundOwner::Mixer(mixer)) => {
            setting_field(setting, &TargetContext { app, target: mixer })
        }
        _ => {
            let fixed = page.fixed_row(&app.session.document, row);
            let (label, text) = fixed.unwrap_or_default();
            return Field::fixed(&label, &text);
        }
    };
    wiring.with_reset(ResetTarget::of_row(row), field)
}

/// The field of a setting of an item of the sound's lists.
fn item_field<I: SoundListItem + 'static>(
    app: &App,
    page: &SoundPage,
    number: usize,
    setting: SettingId,
) -> Field {
    let target = SoundItemRef::<I>::new(page.owner().clone(), number, page.sound());
    setting_field(setting, &TargetContext { app, target: &target })
}
