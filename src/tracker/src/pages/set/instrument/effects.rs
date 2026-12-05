// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab.

use llamatron_backend::parts::effects::EFFECT_BLOCKS;
use llamatron_backend::parts::{effects, Column, Layout};
use llamatron_model::file::data::Data;
use llamatron_names::{fill, spec};
use llamatron_strings::{named, synths};

use super::slots::Slot;
use super::values::{flag, sorted_by_name, text, type_choice};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::{PresetData, Sound};

impl InstrumentEditor {
    pub(super) fn effects_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let blocks = EFFECT_BLOCKS as usize;
        Tab::new(
            synths::MSG_FX_TAB,
            Self::effect_columns(sound, wiring, blocks),
        )
    }

    /// The boxes of a sound's effect slots, one for each, each with the columns of its effect inside it.
    pub(in crate::pages::set) fn effect_columns(
        sound: &Sound,
        wiring: &mut Wiring,
        blocks: usize,
    ) -> Vec<TabColumn> {
        let effect = |number: usize, name: &str| sound.effect_setting(number, name);
        let mut columns = Vec::new();
        for number in 1..=blocks {
            let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
            let chosen_effect = text(&effect(number, spec::EFFECT));
            let label = numbered(effects::texts::MSG_EFFECT_BLOCK_LABEL);
            let effect_types = sorted_by_name(effects::offered());
            let mut fields = vec![wiring.connected(
                Write::Item(spec::EFFECTS, number, spec::EFFECT),
                type_choice(&label, effect_types, &chosen_effect),
            )];
            let slot = Slot {
                list: spec::EFFECTS,
                number,
                value: Sound::effect_setting,
            };
            let mut further = Vec::new();
            let mut first_heading = None;
            if let Some(part) = effects::effect(&chosen_effect) {
                let own = match part.layout {
                    Layout::Items(items) => Self::layout_fields(items, sound, slot, wiring),
                    Layout::InOrder => Self::described_fields(part, sound, slot, wiring),
                    Layout::Columns([first, rest @ ..]) => {
                        first_heading = first.heading;
                        let lowered = usize::from(first_heading.is_some());
                        // A column whose every setting stands hidden, as a mode's own column under another mode, is
                        // left out, heading and all.
                        further = rest
                            .iter()
                            .map(|column| Self::further_column(column, sound, slot, wiring))
                            .filter(|column| !column.fields.is_empty())
                            .map(|column| lowered_by(column, lowered))
                            .collect();
                        Self::layout_fields(first.items, sound, slot, wiring)
                    }
                    Layout::Columns([]) | Layout::List(_) | Layout::OneOfList(_) => Vec::new(),
                };
                fields.extend(own);
                if effects::has_mix(&chosen_effect) {
                    fields.push(Self::labeled_field(&effects::MIX, sound, slot, wiring));
                }
                let bypassed = flag(&effect(number, spec::BYPASS));
                fields.push(
                    wiring
                        .connected(
                            Write::Item(spec::EFFECTS, number, spec::BYPASS),
                            Field::toggle(synths::MSG_BYPASS_LABEL, bypassed),
                        )
                        .with_gap_above(),
                );
            }
            let mut first = boxed(TabColumn::new(first_heading, fields));
            // The effect's choice stands above the heading of its first column of settings.
            first.fields_above_heading = 1;
            columns.push(first);
            columns.extend(further);
        }
        columns
    }

    fn further_column(
        column: &Column,
        sound: &Sound,
        slot: Slot,
        wiring: &mut Wiring,
    ) -> TabColumn {
        let fields = Self::layout_fields(column.items, sound, slot, wiring);
        let mut joined = boxed(TabColumn::new(column.heading, fields));
        joined.joined = true;
        joined
    }
}

fn boxed(mut column: TabColumn) -> TabColumn {
    column.boxed = true;
    column
}

/// A column started some blank lines lower, so that its heading stands beside the first column's.
fn lowered_by(mut column: TabColumn, lines: usize) -> TabColumn {
    column.blank_lines_above = lines;
    column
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
