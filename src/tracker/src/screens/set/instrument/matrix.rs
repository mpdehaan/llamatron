// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix tab: each slot's source, destination, amount and polarity.

use llamatron_backend::parts::synth::matrix::{self, slot};
use llamatron_backend::parts::synth::{modulators, oscillators};

use super::*;
use crate::forms::drawing::{table_widths, TableColumn};

/// What one kind of part gives the Mod Matrix: every name some type of it gives, and of those the ones the types the
/// instrument holds give.
#[derive(Default)]
pub(super) struct Given {
    by_any: Vec<String>,
    by_held: Vec<String>,
}

impl Given {
    /// Whether the matrix offers a name: one no type gives always, one a type gives where a type the instrument holds
    /// gives it.
    pub(super) fn offers(&self, name: &str) -> bool {
        let named = |names: &[String]| names.iter().any(|given| given == name);
        !named(&self.by_any) || named(&self.by_held)
    }
}

/// What the Mod Matrix offers by what the instrument's parts hold: the oscillators' and the Modulators slots' names,
/// each kind apart.
pub(super) struct MatrixOffers {
    pub(super) oscillators: Given,
    pub(super) slots: Given,
}

impl MatrixOffers {
    /// What an instrument's sound gives the matrix: its oscillators' type's names, and each slot's type's after the
    /// slot's own name.
    pub(super) fn of(sound: &Sound) -> MatrixOffers {
        let mut given = MatrixOffers {
            oscillators: Given::default(),
            slots: Given::default(),
        };
        let held_oscillators = sound.part_type(spec::OSCILLATORS);
        for entry in oscillators::REGISTRY {
            let names = every_name(entry.part.offers);
            if entry.name == held_oscillators {
                given.oscillators.by_held.extend(names.clone());
            }
            given.oscillators.by_any.extend(names);
        }
        for number in 1..=LFO_COUNT as usize {
            let held = text(&sound.lfo_setting(number, spec::TYPE));
            for part in modulators::REGISTRY {
                let names = modulators::in_slot(&every_static(part.offers), number);
                if part.name == held {
                    given.slots.by_held.extend(names.clone());
                }
                given.slots.by_any.extend(names);
            }
        }
        given
    }
}

/// Every name a type's offers hold, its sources' and its destinations'.
fn every_static(offers: llamatron_backend::parts::Offers) -> Vec<&'static str> {
    offers
        .sources
        .iter()
        .chain(offers.destinations)
        .copied()
        .collect()
}

/// Every name a type's offers hold, as names.
fn every_name(offers: llamatron_backend::parts::Offers) -> Vec<String> {
    every_static(offers)
        .into_iter()
        .map(str::to_string)
        .collect()
}

impl InstrumentEditor {
    /// A Mod Matrix slot's Source or Via: the usual sources, then MIDI CC, whose number is asked for once it is picked.
    /// The oscillators and each Modulators slot give the sources their types offer; Per Note S&H, held for the whole
    /// note, is a source and never a Via.
    pub(super) fn source_field(
        id: usize,
        label: &str,
        current: &str,
        via: bool,
        offers: &MatrixOffers,
    ) -> Field {
        let sources: Vec<&str> = MATRIX_SOURCES
            .iter()
            .copied()
            .filter(|source| *source == current || offers.slots.offers(source))
            .filter(|source| offers.oscillators.offers(source))
            .filter(|source| !via || !SOURCES_ONLY.contains(source))
            .collect();
        let mut choices: Vec<&str> = sources.clone();
        let mut names = names_in(labels::MSG_MATRIX_SOURCE_NAMES, &sources);
        // A CC read now is listed as itself, "CC 74"; picking it, or MIDI CC, asks for the CC's number.
        match control_number(current) {
            Some(number) => {
                choices.push(current);
                names.push(Self::cc_shown(number));
            }
            None => {
                choices.push(MIDI_CC_CHOICE);
                names.push(synths::MSG_MIDI_CC_CHOICE.to_string());
            }
        }
        chosen(id, label, &choices, &names, current)
    }

    /// A Mod Matrix slot's Destination: every destination, those the oscillators and each Modulators slot give as their
    /// types offer them.
    pub(super) fn destination_field(
        id: usize,
        label: &str,
        current: &str,
        offers: &MatrixOffers,
    ) -> Field {
        let destinations: Vec<&str> = MATRIX_DESTINATIONS
            .iter()
            .copied()
            .filter(|destination| *destination == current || offers.slots.offers(destination))
            .filter(|destination| *destination == current || offers.oscillators.offers(destination))
            .collect();
        chosen(
            id,
            label,
            &destinations,
            &names_in(labels::MSG_MATRIX_DESTINATION_NAMES, &destinations),
            current,
        )
    }

    /// A CC as a Source or Via cell shows it: "CC 74".
    pub(super) fn cc_shown(number: i64) -> String {
        named(
            matrix::texts::MSG_CC_SHOWN,
            &[(fill::NUMBER, number.into())],
        )
    }

    /// A Mod Matrix amount as the range it moves its destination over: from minus it to plus it for a Bipolar route of a
    /// source that swings both ways, else from nothing to it.
    pub(super) fn amount_range(amount: i64, source: &str, polarity: &str) -> String {
        let both_ways = polarity != UNIPOLAR && BIPOLAR_SOURCES.contains(&source);
        let low = if both_ways { -amount } else { 0 };
        named(
            synths::MSG_PERCENT_RANGE_SHOWN,
            &[(fill::LOW, low.into()), (fill::HIGH, amount.into())],
        )
    }

    /// The Mod Matrix tab: a table of its lanes, one a row, each cell a setting of its slot, and under the table what the
    /// cursor's lane does.
    pub(super) fn matrix_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let offers = MatrixOffers::of(sound);
        let widths = Self::matrix_widths();
        let mut rows = Vec::new();
        for number in 1..=MATRIX_SLOTS as usize {
            let cells = Self::lane_cells(sound, number, &offers, ids);
            let remark = Self::lane_remark(sound, number, &cells);
            let caption = (number == 1).then(|| (String::new(), Self::matrix_headings()));
            let label = named(
                matrix::texts::MSG_LANE_LABEL,
                &[(fill::NUMBER, number.into())],
            );
            let row = Field::cells(ids.next(), &label, cells)
                .table_row(widths.clone(), caption)
                .with_remark(&remark);
            rows.push(row);
        }
        let mut tab = Tab::new(synths::MSG_MATRIX_TAB, vec![TabColumn::new(None, rows)]);
        tab.not_ready = not_ready;
        tab
    }

    /// The table's headings: Source, Via, Moves, the polarity's mark and Amount.
    fn matrix_headings() -> Vec<String> {
        [
            slot::SOURCE.shown.unwrap_or(slot::SOURCE.label),
            slot::VIA.shown.unwrap_or(slot::VIA.label),
            slot::DESTINATION.shown.unwrap_or(slot::DESTINATION.label),
            matrix::texts::MSG_POLARITY_HEADING,
            slot::AMOUNT.shown.unwrap_or(slot::AMOUNT.label),
        ]
        .map(str::to_string)
        .to_vec()
    }

    /// The table's column widths, every value a cell can show counted: every source and a CC of the most digits, every
    /// destination, each polarity's mark, and the amount at both ends.
    fn matrix_widths() -> Vec<usize> {
        let headings = Self::matrix_headings();
        let names = |table: &[(&str, &str)]| -> Vec<String> {
            table.iter().map(|(_, name)| name.to_string()).collect()
        };
        let mut sources = names(labels::MSG_MATRIX_SOURCE_NAMES);
        sources.push(synths::MSG_MIDI_CC_CHOICE.to_string());
        sources.push(Self::cc_shown(HIGHEST_CC));
        let amounts = [-slot::MOST_AMOUNT, slot::MOST_AMOUNT]
            .map(Self::amount_shown)
            .to_vec();
        let column = |place: usize, values: Vec<String>, picker: bool| TableColumn {
            heading: &headings[place],
            values,
            picker,
        };
        let (source, via, destination, polarity, amount) = (0, 1, 2, 3, 4);
        table_widths(&[
            column(source, sources.clone(), true),
            column(via, sources, true),
            column(
                destination,
                names(labels::MSG_MATRIX_DESTINATION_NAMES),
                true,
            ),
            column(
                polarity,
                matrix::texts::MSG_POLARITY_MARKS
                    .map(str::to_string)
                    .to_vec(),
                true,
            ),
            column(amount, amounts, false),
        ])
    }

    /// An amount as its cell shows it, with its sign: "+30%".
    fn amount_shown(amount: i64) -> String {
        named(
            synths::MSG_SIGNED_PERCENT_SHOWN,
            &[(fill::NUMBER, amount.into())],
        )
    }

    /// A lane's cells: its Source, Via, Destination, Polarity and Amount.
    fn lane_cells(
        sound: &Sound,
        number: usize,
        offers: &MatrixOffers,
        ids: &mut Ids,
    ) -> Vec<Field> {
        let slot_value = |name: &str| sound.matrix_setting(number, name);
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let write = |name: &'static str| Write::Item(spec::MATRIX, number, name);
        let polarity = text(&slot_value(spec::POLARITY));
        let polarity_place = MATRIX_POLARITIES
            .iter()
            .position(|each| *each == polarity)
            .unwrap_or(0);
        let polarity_mark = matrix::texts::MSG_POLARITY_MARKS[polarity_place].to_string();
        let amount = whole(&slot_value(spec::AMOUNT));
        let highest = slot::MOST_AMOUNT;
        vec![
            Self::source_field(
                ids.at(write(spec::SOURCE)),
                &numbered(slot::SOURCE.label),
                &text(&slot_value(spec::SOURCE)),
                false,
                offers,
            ),
            Self::source_field(
                ids.at(write(spec::VIA)),
                &numbered(slot::VIA.label),
                &text(&slot_value(spec::VIA)),
                true,
                offers,
            ),
            Self::destination_field(
                ids.at(write(spec::DESTINATION)),
                &numbered(slot::DESTINATION.label),
                &text(&slot_value(spec::DESTINATION)),
                offers,
            ),
            Field::choice(
                ids.at(write(spec::POLARITY)),
                &numbered(slot::POLARITY.label),
                MATRIX_POLARITIES
                    .iter()
                    .map(|each| each.to_string())
                    .collect(),
                &polarity,
                Some(polarity_mark),
            )
            .with_names(
                matrix::texts::MSG_POLARITY_NAMES
                    .map(str::to_string)
                    .to_vec(),
            ),
            Field::number(
                ids.at(write(spec::AMOUNT)),
                &numbered(slot::AMOUNT.label),
                Some(amount),
                Some(-highest),
                Some(highest),
                slot::AMOUNT.default.whole().unwrap_or(0),
                Some(Self::amount_shown(amount)),
            ),
        ]
    }

    /// What a lane does, as the line under the table says it: "Mod 1 to Osc 1 / Pitch: -30% to +30%".
    fn lane_remark(sound: &Sound, number: usize, cells: &[Field]) -> String {
        let (source_cell, destination_cell) = (0, 2);
        let slot_text = |name: &str| text(&sound.matrix_setting(number, name));
        let range = Self::amount_range(
            whole(&sound.matrix_setting(number, spec::AMOUNT)),
            &slot_text(spec::SOURCE),
            &slot_text(spec::POLARITY),
        );
        named(
            matrix::texts::MSG_ROUTE_REMARK,
            &[
                (fill::SOURCE, cells[source_cell].value().into()),
                (fill::DESTINATION, cells[destination_cell].value().into()),
                (fill::RANGE, range.as_str().into()),
            ],
        )
    }
}
