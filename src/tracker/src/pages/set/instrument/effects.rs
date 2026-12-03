// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab.

use llamatron_backend::parts::effects::EFFECT_BLOCKS;
use llamatron_backend::parts::{effects, Layout};
use llamatron_model::file::data::Data;
use llamatron_names::{fill, spec};
use llamatron_strings::{named, synths};

use super::slots::Slot;
use super::values::{chosen, text};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::{PresetData, Sound};

impl InstrumentEditor {
    pub(super) fn effects_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let effect = |number: usize, name: &str| sound.effect_setting(number, name);
        let mut columns = Vec::new();
        for number in 1..=EFFECT_BLOCKS as usize {
            let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
            let chosen_effect = text(&effect(number, spec::EFFECT));
            let offered = effects::offered();
            let choices: Vec<&str> = offered.iter().map(|(name, _)| *name).collect();
            let names: Vec<String> = offered
                .iter()
                .map(|(_, shown)| (*shown).to_string())
                .collect();
            let mut fields = vec![wiring.connected(
                Write::Item(spec::EFFECTS, number, spec::EFFECT),
                chosen(
                    &numbered(effects::texts::MSG_EFFECT_BLOCK_LABEL),
                    &choices,
                    &names,
                    &chosen_effect,
                ),
            )];
            let slot = Slot {
                list: spec::EFFECTS,
                number,
                value: Sound::effect_setting,
            };
            if let Some(part) = effects::effect(&chosen_effect) {
                let own = match part.layout {
                    Layout::Items(items) => Self::layout_fields(items, sound, slot, wiring),
                    Layout::InOrder => Self::described_fields(part, sound, slot, wiring),
                    Layout::Columns(columns) => columns
                        .iter()
                        .flat_map(|column| Self::layout_fields(column.items, sound, slot, wiring))
                        .collect(),
                    Layout::List(_) => Vec::new(),
                };
                fields.extend(own);
                fields.push(Self::labeled_field(&effects::MIX, sound, slot, wiring));
            }
            let mut column = TabColumn::new(None, fields);
            column.boxed = true;
            columns.push(column);
        }
        Tab::new(synths::MSG_FX_TAB, columns)
    }
}

/// The settings that an effect changes when one of its settings takes a value, or None if it changes no others.
pub(super) fn starting_point(
    sound: &Sound,
    number: usize,
    name: &str,
    value: Option<&Data>,
) -> Option<Vec<(&'static str, Data)>> {
    let effect = text(&sound.effect_setting(number, spec::EFFECT));
    let given = value.and_then(Data::as_str)?;
    let part = effects::effect(&effect)?;
    let change = part
        .changes
        .iter()
        .find(|change| change.key == name && change.value == given)?;
    Some(
        change
            .sets
            .iter()
            .map(|(key, preset)| (*key, preset.to_data()))
            .collect(),
    )
}
