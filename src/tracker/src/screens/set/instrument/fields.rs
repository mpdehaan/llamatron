// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields every tab is built from: a part's type, its settings by their kinds, and the voices.

use llamatron_backend::parts::{Condition, Layout, LayoutItem, Part, Setting};

use super::*;
use crate::tables::sounds::Control;

impl InstrumentEditor {
    pub(super) fn type_field(sound: &Sound, part: &'static str, ids: &mut Ids) -> Field {
        let label = part_label(part, synths::MSG_PART_TYPE_LABEL);
        let types = listed_types(part);
        let kinds: Vec<&str> = types.iter().map(|(kind, _)| *kind).collect();
        let names: Vec<String> = types.into_iter().map(|(_, name)| name).collect();
        chosen(
            ids.at(Write::PartType(part)),
            &label,
            &kinds,
            &names,
            &sound.part_type(part),
        )
        .with_shown_label(synths::MSG_PART_TYPE_LABEL)
    }

    pub(super) fn setting_fields(sound: &Sound, part: &'static str, ids: &mut Ids) -> Vec<Field> {
        let kind = sound.part_type(part);
        if let Some(described) = crate::tables::sounds::described(&kind) {
            return Self::described_part_fields(described, sound, part, ids);
        }
        let settings = crate::tables::sounds::type_settings(&kind);
        // A modded setting shows only with the part's Circuit set to Modded.
        let modded = sound.part_value(part, CIRCUIT).as_str() == Some(MODDED);
        settings
            .iter()
            .filter(|name| modded || !crate::tables::sounds::modded_only(&kind, name))
            .filter(|name| Self::acts_with(sound, part, name))
            .map(|name| Self::setting_field(sound, part, &kind, name, ids))
            .collect()
    }

    /// A part's fields as its type's description lays them out: each setting in order, or each item of its own layout,
    /// a setting shown only while its condition holds among the part's settings.
    fn described_part_fields(
        described: &Part,
        sound: &Sound,
        part: &'static str,
        ids: &mut Ids,
    ) -> Vec<Field> {
        let shown: Vec<&Setting> = match described.layout {
            Layout::InOrder => described.settings.to_vec(),
            Layout::Items(items) => items
                .iter()
                .filter_map(|item| match item {
                    LayoutItem::Setting(setting) => Some(*setting),
                    LayoutItem::When(condition, setting) => {
                        part_holds(condition, sound, part).then_some(*setting)
                    }
                    LayoutItem::Row(_) => None,
                })
                .collect(),
        };
        shown
            .into_iter()
            .map(|setting| {
                let label = part_label(part, setting.label);
                let value = sound.part_value(part, setting.key);
                let write = Write::Part(part, setting.key);
                Self::control_field(setting.control, &label, &value, write, ids, GAUGE_CELLS)
                    .with_shown_label(setting.label)
            })
            .collect()
    }

    /// Whether a setting acts with the part's other settings as they stand: a vactrol's or a gate's Trigger time only
    /// with its Trigger lighting it by a flash, and a gate's Ping time only with a Ping in its Signal.
    pub(super) fn acts_with(sound: &Sound, part: &str, name: &str) -> bool {
        let chosen = |setting: &str| sound.part_value(part, setting).as_str().map(str::to_string);
        match name {
            spec::TRIGGER_TIME => chosen(spec::TRIGGER).as_deref() == Some(spec::TRIGGER),
            spec::PING_TIME => chosen(spec::SIGNAL).as_deref() != Some(spec::OSCILLATOR),
            _ => true,
        }
    }

    pub(super) fn setting_field(
        sound: &Sound,
        part: &'static str,
        kind: &str,
        name: &'static str,
        ids: &mut Ids,
    ) -> Field {
        let value = sound.part_value(part, name);
        let shown_label = named_in(labels::MSG_PART_SETTING_NAMES, name);
        let label = part_label(part, &shown_label);
        if name == ARPEGGIO {
            return arpeggio_field(ids.at(Write::Part(part, ARPEGGIO)), &value);
        }
        let how = crate::tables::sounds::setting_control(kind, name).unwrap_or(Control::Toggle);
        let write = Write::Part(part, name);
        let field = Self::control_field(how, &label, &value, write, ids, GAUGE_CELLS);
        field.with_shown_label(&shown_label)
    }

    pub(super) fn voice_fields(sound: &Sound, ids: &mut Ids) -> Vec<Field> {
        let sharing = text(&sound.value(spec::FILTER_SHARING));
        let mut fields = vec![
            Field::toggle(
                ids.at(Write::Sound(spec::GLIDES)),
                synths::MSG_GLIDE_LABEL,
                glides_on(sound),
            ),
            gauge(
                ids.at_gauge(Write::Sound(spec::GLIDE), TIME_STRIDES),
                synths::MSG_GLIDE_TIME_LABEL,
                whole(&sound.value(spec::GLIDE)),
                (0, MAX_GLIDE_MS),
                GAUGE_CELLS,
                synths::MSG_MILLISECONDS_SHOWN,
                (true, 1),
            ),
            chosen(
                ids.at(Write::Sound(spec::FILTER_SHARING)),
                synths::MSG_FILTER_SHARING_LABEL,
                FILTER_SHARINGS,
                &names_in(labels::MSG_FILTER_SHARING_NAMES, FILTER_SHARINGS),
                &sharing,
            ),
        ];
        // A note's own filter or a shared one differ only while two notes sound at once, which one voice never does.
        if whole(&sound.value(spec::VOICES)) <= 1 {
            fields.retain(|field| field.label != synths::MSG_FILTER_SHARING_LABEL);
        }
        fields
    }

    /// Voices, how many notes sound at once, beside the oscillators that play them, from 1 to 8, the Type's own unless
    /// set; none for a drum, whose hits are its own.
    pub(super) fn voices_field(sound: &Sound, ids: &mut Ids) -> Option<Field> {
        if sound.part_type(spec::OSCILLATORS) == spec::DRUM {
            return None;
        }
        Some(Field::number(
            ids.at(Write::Sound(spec::VOICES)),
            synths::MSG_VOICES_LABEL,
            Some(whole(&sound.value(spec::VOICES))),
            Some(1),
            Some(MAX_VOICES),
            1,
            None,
        ))
    }
}

/// Whether a layout's condition holds among a voice part's settings.
fn part_holds(condition: &Condition, sound: &Sound, part: &str) -> bool {
    match condition {
        Condition::On(key) => flag_or_on(&sound.part_value(part, key)),
        Condition::Is(key, value) => text(&sound.part_value(part, key)) == *value,
        Condition::IsNot(key, value) => text(&sound.part_value(part, key)) != *value,
    }
}
