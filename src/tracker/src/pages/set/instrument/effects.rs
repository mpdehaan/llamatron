// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Effects tab: each effect block, its effect's fields drawn from the effect's description (slots.rs), MultiTap's
//! and its analog echo's by their own layout.

use llamatron_backend::parts::{effects, Layout};

use super::{
    chosen, fill, named, spec, synths, text, InstrumentEditor, Slot, Sound, Tab, TabColumn, Wiring,
    Write, EFFECT_BLOCKS,
};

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
