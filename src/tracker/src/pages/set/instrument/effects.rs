// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab: each effect block, its effect's fields drawn from the effect's description (slots.rs), MultiTap's
//! and its analog echo's by their own layout.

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
            let mut fields = vec![wiring.wired(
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
                    Layout::Items(items) => Self::laid_out_fields(items, sound, slot, wiring),
                    Layout::InOrder => Self::described_fields(part, sound, slot, wiring),
                    // An effect block is one column: an effect laid out in columns stands them one under another.
                    Layout::Columns(columns) => columns
                        .iter()
                        .flat_map(|column| Self::laid_out_fields(column.items, sound, slot, wiring))
                        .collect(),
                    // A list lays out a part's own items; no slot holds one.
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

/// Where an effect block's settings start when one of them takes a value, as its effect's description says: every
/// setting set with it, or nothing where the effect starts nowhere new on it.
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
