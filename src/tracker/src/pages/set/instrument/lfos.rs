// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Modulators tab.

use llamatron_backend::parts::synth::modulators;
use llamatron_backend::parts::Layout;
use llamatron_model::schema::tables::limits::LFO_COUNT;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, named, synths};

use super::slots::Slot;
use super::values::{chosen, text};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::field::Field;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::Sound;

impl InstrumentEditor {
    pub(super) fn slot_type_field(sound: &Sound, wiring: &mut Wiring, number: usize) -> Field {
        let label = named(synths::MSG_LFO_TYPE_LABEL, &[(fill::NUMBER, number.into())]);
        let types: Vec<&str> = modulators::REGISTRY.iter().map(|part| part.name).collect();
        let names: Vec<String> = modulators::REGISTRY
            .iter()
            .map(|part| part.shown_name.to_string())
            .collect();
        wiring.connected(
            Write::Item(spec::LFOS, number, spec::TYPE),
            chosen(
                &label,
                &types,
                &names,
                &text(&sound.lfo_setting(number, spec::TYPE)),
            )
            .with_label_override(&named_in(
                labels::MSG_LFO_SHOWN_LABELS,
                synths::MSG_LFO_TYPE_LABEL,
            )),
        )
    }

    pub(super) fn lfos_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let mut columns = Vec::new();
        for number in 1..=LFO_COUNT as usize {
            let slot = Slot {
                list: spec::LFOS,
                number,
                value: Sound::lfo_setting,
            };
            let mut fields = vec![Self::slot_type_field(sound, wiring, number)];
            let kind = text(&sound.lfo_setting(number, spec::TYPE));
            if let Some(part) = modulators::modulator(&kind) {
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
            }
            let heading = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, number.into())]);
            let mut column = TabColumn::new(Some(&heading), fields);
            column.boxed = true;
            columns.push(column);
        }
        Tab::new(synths::MSG_LFOS_TAB, columns)
    }
}
