// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the fields of an effect block or a Modulators slot.

use llamatron_backend::parts::effects::{self, MixerLimits};
use llamatron_backend::parts::{Cell, Condition, Control, LayoutItem, Part, Row, Setting};
use llamatron_model::file::data::Data;
use llamatron_names::{fill, spec};
use llamatron_strings::named;

use super::controls::{ControlContext, ScaleStepsRange};
use super::fields::RateDisplay;
use super::values::{chosen, names_in, text};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::playback::instrument_sound::{condition_holds, Sound, SoundPlace};

#[derive(Clone, Copy)]
struct SlotSetting<'a> {
    setting: &'a Setting,
    label: &'a str,
    sound: &'a Sound,
}

#[derive(Clone, Copy)]
pub(super) struct Slot {
    pub list: &'static str,
    pub number: usize,
    pub value: fn(&Sound, usize, &str) -> Data,
}

impl Slot {
    pub(super) fn value(&self, sound: &Sound, key: &str) -> Data {
        (self.value)(sound, self.number, key)
    }

    pub(super) fn holds(&self, condition: &Condition, sound: &Sound) -> bool {
        condition_holds(condition, &|key| self.value(sound, key))
    }

    /// What a mixer does not offer of the effect in this slot: nothing unless the slot is a mixer's effect block.
    pub(super) fn mixer_limits(&self, sound: &Sound) -> &'static MixerLimits {
        if sound.place() != SoundPlace::Mixer || self.list != spec::EFFECTS {
            return &effects::NO_LIMITS;
        }
        effects::mixer_limits(&text(&self.value(sound, spec::EFFECT)))
    }

    /// The choices of a setting that a mixer leaves out of its picker.
    pub(super) fn left_out(&self, sound: &Sound, key: &str) -> Vec<&'static str> {
        let limits = self.mixer_limits(sound);
        let left_out = limits
            .left_out
            .iter()
            .filter(|(setting, _)| *setting == key);
        left_out.map(|(_, choice)| *choice).collect()
    }
}

impl InstrumentEditor {
    pub(super) fn described_fields(
        part: &Part,
        sound: &Sound,
        slot: Slot,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        part.settings
            .iter()
            .map(|setting| Self::labeled_field(setting, sound, slot, wiring))
            .collect()
    }

    pub(super) fn layout_fields(
        items: &[LayoutItem],
        sound: &Sound,
        slot: Slot,
        wiring: &mut Wiring,
    ) -> Vec<Field> {
        let limits = slot.mixer_limits(sound);
        let mut fields = Vec::new();
        for item in items {
            match item {
                LayoutItem::Setting(setting) => {
                    fields.extend(Self::limited_field(setting, sound, slot, wiring));
                }
                LayoutItem::When(condition, setting) => {
                    if slot.holds(condition, sound) && !limits.hidden.contains(&setting.key) {
                        fields.extend(Self::limited_field(setting, sound, slot, wiring));
                    }
                }
                LayoutItem::Row(row) => fields.push(Self::row_field(row, sound, slot, wiring)),
            }
        }
        fields
    }

    /// A setting's field as a mixer limits it: none where the mixer leaves it out, a light `/` where it cannot take a
    /// value, or the field of the setting shown in its place; as it is anywhere else.
    fn limited_field(
        setting: &Setting,
        sound: &Sound,
        slot: Slot,
        wiring: &mut Wiring,
    ) -> Option<Field> {
        let limits = slot.mixer_limits(sound);
        if limits.hidden.contains(&setting.key) {
            return None;
        }
        if limits.blocked.contains(&setting.key) {
            let label = named(setting.label, &[(fill::NUMBER, slot.number.into())]);
            let field = Field::blocked(&label);
            return Some(match setting.shown {
                Some(shown) => field.with_label_override(shown),
                None => field,
            });
        }
        let instead = limits
            .shown_instead
            .iter()
            .find(|(key, _)| *key == setting.key);
        let shown = instead.map_or(setting, |(_, instead)| *instead);
        Some(Self::labeled_field(shown, sound, slot, wiring))
    }

    pub(super) fn labeled_field(
        setting: &Setting,
        sound: &Sound,
        slot: Slot,
        wiring: &mut Wiring,
    ) -> Field {
        let label = named(setting.label, &[(fill::NUMBER, slot.number.into())]);
        let shown = SlotSetting {
            setting,
            label: &label,
            sound,
        };
        let field = Self::described_field(&shown, slot, wiring);
        match setting.shown {
            Some(shown) => field.with_label_override(shown),
            None => field,
        }
    }

    fn row_field(row: &Row, sound: &Sound, slot: Slot, wiring: &mut Wiring) -> Field {
        let placed = |label: &str| {
            named(
                label,
                &[
                    (fill::NUMBER, slot.number.into()),
                    (fill::TAP, row.place.into()),
                ],
            )
        };
        let mut cells = Vec::new();
        for cell in row.cells {
            let (setting, width) = Self::cell_setting(cell, sound, slot);
            let label = placed(setting.label);
            let shown = SlotSetting {
                setting,
                label: &label,
                sound,
            };
            let field = Self::described_field(&shown, slot, wiring);
            cells.push(field.pad_value(width));
        }
        let shown_label = named(row.shown_label, &[(fill::TAP, row.place.into())]);
        Field::with_cells(&placed(row.label), cells).with_label_override(&shown_label)
    }

    fn cell_setting<'a>(cell: &'a Cell, sound: &Sound, slot: Slot) -> (&'a Setting, usize) {
        match cell {
            Cell::Setting(setting) => (setting, 0),
            Cell::Either {
                when,
                then,
                then_width,
                otherwise,
                otherwise_width,
            } => {
                if slot.holds(when, sound) {
                    (then, *then_width)
                } else {
                    (otherwise, *otherwise_width)
                }
            }
        }
    }

    fn described_field(shown: &SlotSetting<'_>, slot: Slot, wiring: &mut Wiring) -> Field {
        let SlotSetting {
            setting,
            label,
            sound,
        } = *shown;
        let value = slot.value(sound, setting.key);
        let write = Write::Item(slot.list, slot.number, setting.key);
        if let Control::Rate { speed } = setting.control {
            let speed = text(&slot.value(sound, speed));
            let rate = RateDisplay {
                label,
                value: &value,
                speed: &speed,
            };
            return wiring.connected(write, Self::rate_field(&rate));
        }
        let left_out = slot.left_out(sound, setting.key);
        if !left_out.is_empty() {
            let field = offered_choice(label, setting.control, &left_out, &text(&value));
            return wiring.connected(write, field);
        }
        if let Control::ScaleSteps { most } = setting.control {
            let steps = ScaleStepsRange {
                most,
                notes: sound.scale_notes(),
            };
            let field = Self::scale_steps_field(label, value.as_i64().unwrap_or(0), steps);
            return wiring.connected(write, field);
        }
        let place = ControlContext {
            setting,
            label,
            value: &value,
            write,
        };
        Self::control_field(&place, wiring)
    }
}

/// A picker of a named setting's choices, those left out where it stands passed over.
fn offered_choice(label: &str, control: Control, left_out: &[&str], current: &str) -> Field {
    let Control::Named { choices, shown } = control else {
        return chosen(label, &[], &[], current);
    };
    let offered: Vec<&str> = choices
        .iter()
        .copied()
        .filter(|choice| !left_out.contains(choice))
        .collect();
    chosen(label, &offered, &names_in(shown, &offered), current)
}
