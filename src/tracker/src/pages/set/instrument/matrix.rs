// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix tab: each slot's source, destination, amount and polarity.

use llamatron_backend::parts::synth::matrix::{self, slot};
use llamatron_backend::parts::synth::{envelopes, modulators, oscillators};
use llamatron_names::midi::MAX_CC_NUMBER;
use llamatron_names::page_names;

use super::{
    chosen, control_number, fill, labels, marks, messages, named, named_in, names_in, spec, synths,
    text, ChoiceField, Data, Field, InstrumentEditor, NumberField, Sound, Tab, TabColumn, Wiring,
    Write, BIPOLAR_SOURCES, DEFAULT_CC, LFO_COUNT, MATRIX_DESTINATIONS, MATRIX_POLARITIES,
    MATRIX_SLOTS, MATRIX_SOURCES, SOURCES_ONLY,
};
use crate::fields::controls::table_row::{Caption, TableRowControl};
use crate::playback::instrument_sound::ENVELOPE_PARTS;
use crate::widgets::panels::table::{widths, TableColumn};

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
/// each kind apart; and the shown name of the type each Modulators slot holds, by its number from 1, and each
/// envelope, by its part, none for an envelope that is off.
pub(super) struct MatrixOffers {
    pub(super) oscillators: Given,
    pub(super) slots: Given,
    slot_types: Vec<String>,
    envelope_types: Vec<(&'static str, Option<&'static str>)>,
}

impl MatrixOffers {
    /// What an instrument's sound gives the matrix: its oscillators' type's names, and each slot's type's after the
    /// slot's own name.
    pub(super) fn of(sound: &Sound) -> MatrixOffers {
        let mut given = MatrixOffers {
            oscillators: Given::default(),
            slots: Given::default(),
            slot_types: slot_types(sound),
            envelope_types: envelope_types(sound),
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

    /// The shown name of the type the part a Mod Matrix name reads holds, a Modulators slot or an envelope: "Snail" for
    /// `lfo1` where slot 1 holds a Snail; None for a name of no such part or an envelope that is off.
    fn type_read(&self, name: &str) -> Option<SlotType<'_>> {
        if let Some(number) = modulators::slot_read(name) {
            let held = self.slot_types.get(number.checked_sub(1)?)?;
            let slot = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, number.into())]);
            return Some(SlotType {
                slot,
                kind: held.as_str(),
            });
        }
        let (part, held) = self.envelope_types.iter().find(|(part, _)| *part == name)?;
        Some(SlotType {
            slot: named_in(labels::MSG_MATRIX_SOURCE_NAMES, part),
            kind: (*held)?,
        })
    }

    /// A picker's names for some Mod Matrix choices: each as the cell shows it, the Modulators slot or envelope it
    /// reads named with the type it holds, "Mod 1 (Snail) / Slow X", so that the list tells the slots apart.
    fn picker_names(&self, choices: &[&str], shown: &[String]) -> Vec<String> {
        choices
            .iter()
            .zip(shown)
            .map(|(choice, name)| self.picker_name(choice, name))
            .collect()
    }

    /// One choice's name in a picker: as the cell shows it, its first part, the slot it reads, followed by the type the
    /// slot holds, and the rest after: "Mod 1 (Snail) / Slow X".
    fn picker_name(&self, choice: &str, shown: &str) -> String {
        let Some(read) = self.type_read(choice) else {
            return shown.to_string();
        };
        let Some(rest) = shown.strip_prefix(&read.slot) else {
            return shown.to_string();
        };
        let mut name = named(
            synths::MSG_MATRIX_CHOICE_WITH_TYPE,
            &[
                (fill::NAME, read.slot.as_str().into()),
                (fill::KIND, read.kind.into()),
            ],
        );
        name.push_str(rest);
        name
    }
}

/// The part a Mod Matrix name reads, by the name the matrix gives it, "Mod 1" or "Env 1", and the shown name of the
/// type it holds.
struct SlotType<'a> {
    slot: String,
    kind: &'a str,
}

/// The shown name of the type each Modulators slot holds, slot 1 first.
fn slot_types(sound: &Sound) -> Vec<String> {
    (1..=LFO_COUNT as usize)
        .map(|number| slot_type(sound, number))
        .collect()
}

/// The shown name of the type a Modulators slot holds, by its number from 1.
fn slot_type(sound: &Sound, number: usize) -> String {
    let held = text(&sound.lfo_setting(number, spec::TYPE));
    let part = modulators::REGISTRY.iter().find(|part| part.name == held);
    part.map_or(held.clone(), |part| part.shown_name.to_string())
}

/// The shown name of the type each envelope holds, by its part; None for one that is off, which holds no part.
fn envelope_types(sound: &Sound) -> Vec<(&'static str, Option<&'static str>)> {
    ENVELOPE_PARTS
        .iter()
        .map(|part| (*part, envelope_type(sound, part)))
        .collect()
}

/// The shown name of the type an envelope holds, by its part; None where it is off.
fn envelope_type(sound: &Sound, part: &str) -> Option<&'static str> {
    let held = sound.part_type(part);
    let entry = envelopes::REGISTRY
        .iter()
        .find(|entry| entry.name == held)?;
    entry.part.map(|part| part.shown_name)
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

/// A Mod Matrix slot's Source or Via cell: its label, the source it holds, and whether it is the Via,
/// which offers no source that is a Source only.
pub(super) struct SourceCell<'a> {
    pub label: &'a str,
    pub current: &'a str,
    pub via: bool,
}

impl InstrumentEditor {
    /// A Mod Matrix slot's Source or Via: the usual sources, then MIDI CC, whose number stands on a row under the slot.
    /// The oscillators and each Modulators slot give the sources their types offer; Per Note S&H, held for the whole
    /// note, is a source and never a Via.
    pub(super) fn source_field(cell: &SourceCell<'_>, offers: &MatrixOffers) -> Field {
        let SourceCell {
            label,
            current,
            via,
        } = *cell;
        let sources: Vec<&str> = MATRIX_SOURCES
            .iter()
            .copied()
            .filter(|source| *source == current || offers.slots.offers(source))
            .filter(|source| offers.oscillators.offers(source))
            .filter(|source| !via || !SOURCES_ONLY.contains(source))
            .collect();
        let mut choices: Vec<&str> = sources.clone();
        let mut names = names_in(labels::MSG_MATRIX_SOURCE_NAMES, &sources);
        // MIDI CC, last, stands for the CC read now, whose number is on the row under the slot.
        let cc_choice = if control_number(current).is_some() {
            current
        } else {
            page_names::MIDI_CC
        };
        choices.push(cc_choice);
        names.push(synths::MSG_MIDI_CC_CHOICE.to_string());
        let listed = offers.picker_names(&choices, &names);
        chosen(label, &choices, &names, current).with_names(listed)
    }

    /// A Mod Matrix slot's Destination: every destination, those the oscillators and each Modulators slot give as their
    /// types offer them.
    pub(super) fn destination_field(label: &str, current: &str, offers: &MatrixOffers) -> Field {
        let destinations: Vec<&str> = MATRIX_DESTINATIONS
            .iter()
            .copied()
            .filter(|destination| *destination == current || offers.slots.offers(destination))
            .filter(|destination| *destination == current || offers.oscillators.offers(destination))
            .collect();
        let names = names_in(labels::MSG_MATRIX_DESTINATION_NAMES, &destinations);
        let listed = offers.picker_names(&destinations, &names);
        chosen(label, &destinations, &names, current).with_names(listed)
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
        let both_ways = polarity != spec::UNIPOLAR && BIPOLAR_SOURCES.contains(&source);
        let low = if both_ways { -amount } else { 0 };
        let (low, high) = (Self::amount_shown(low), Self::amount_shown(amount));
        named(
            synths::MSG_PERCENT_RANGE_SHOWN,
            &[
                (fill::LOW, low.as_str().into()),
                (fill::HIGH, high.as_str().into()),
            ],
        )
    }

    /// The Mod Matrix tab: a table of its lanes, one a row, each cell a setting of its slot, and under the table what the
    /// cursor's lane does.
    pub(super) fn matrix_tab(sound: &Sound, wiring: &mut Wiring) -> Tab {
        let offers = MatrixOffers::of(sound);
        let widths = MatrixColumn::widths();
        let columns = matrix_columns();
        let mut rows = Vec::new();
        for number in 1..=MATRIX_SLOTS as usize {
            let lane = Lane {
                sound,
                number,
                offers: &offers,
            };
            let cells = columns
                .iter()
                .map(|column| (column.cell)(&lane, wiring))
                .collect();
            let remark = Self::lane_remark(sound, number);
            let caption = (number == 1).then(MatrixColumn::caption);
            let label = named(
                matrix::texts::MSG_LANE_LABEL,
                &[(fill::NUMBER, number.into())],
            );
            rows.push(Field::cells(&label, cells).drawn_as(TableRowControl {
                widths: widths.clone(),
                caption,
                remark: Some(remark.clone()),
            }));
            if let Some(cc_cells) = Self::cc_cells(sound, number, wiring) {
                rows.push(Field::cells("", cc_cells).drawn_as(TableRowControl {
                    widths: widths.clone(),
                    caption: None,
                    remark: Some(remark),
                }));
            }
        }
        Tab::new(synths::MSG_MATRIX_TAB, vec![TabColumn::new(None, rows)])
    }

    /// An amount as its cell shows it, with its sign, "+30%", and nothing, which moves neither way, without one: "0%".
    pub(super) fn amount_shown(amount: i64) -> String {
        let template = if amount == 0 {
            marks::MSG_PERCENT_SHOWN
        } else {
            synths::MSG_SIGNED_PERCENT_SHOWN
        };
        let fill_name = if amount == 0 {
            fill::PERCENT
        } else {
            fill::NUMBER
        };
        named(template, &[(fill_name, amount.into())])
    }

    /// What a lane does, as the box's bottom edge says it: "Mod 1 to Osc 1 / Pitch: -30% to +30%", a CC read by its
    /// number, "CC 74".
    fn lane_remark(sound: &Sound, number: usize) -> String {
        let slot_text = |name: &str| text(&sound.matrix_setting(number, name));
        let source = slot_text(spec::SOURCE);
        let source_shown = match control_number(&source) {
            Some(control) => Self::cc_shown(control),
            None => named_in(labels::MSG_MATRIX_SOURCE_NAMES, &source),
        };
        let destination = named_in(
            labels::MSG_MATRIX_DESTINATION_NAMES,
            &slot_text(spec::DESTINATION),
        );
        let range = Self::amount_range(
            sound
                .matrix_setting(number, spec::AMOUNT)
                .as_i64()
                .unwrap_or(0),
            &source,
            &slot_text(spec::POLARITY),
        );
        named(
            matrix::texts::MSG_ROUTE_REMARK,
            &[
                (fill::SOURCE, source_shown.as_str().into()),
                (fill::DESTINATION, destination.as_str().into()),
                (fill::RANGE, range.as_str().into()),
            ],
        )
    }

    /// The cells of the row under a lane whose Source or Via reads a MIDI CC: the CC's number in the column of what
    /// reads it, and an empty cell under a Source that reads none; None where neither reads a CC.
    fn cc_cells(sound: &Sound, number: usize, wiring: &mut Wiring) -> Option<Vec<Field>> {
        let read = |name: &str| control_number(&text(&sound.matrix_setting(number, name)));
        let (source, via) = (read(spec::SOURCE), read(spec::VIA));
        if source.is_none() && via.is_none() {
            return None;
        }
        let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
        let source_label = numbered(synths::MSG_SLOT_SOURCE_CC_LABEL);
        let source_cell = match source {
            Some(control) => wiring.wired(
                Write::Item(spec::MATRIX, number, spec::SOURCE_CC),
                Self::cc_cell(&source_label, control),
            ),
            None => Field::custom(&source_label, ""),
        };
        let mut cells = vec![source_cell];
        if let Some(control) = via {
            cells.push(wiring.wired(
                Write::Item(spec::MATRIX, number, spec::VIA_CC),
                Self::cc_cell(&numbered(synths::MSG_SLOT_VIA_CC_LABEL), control),
            ));
        }
        Some(cells)
    }

    /// A CC's number on the row under its lane, "CC 74", typed or stepped from 0 to 127, and cleared to 74.
    fn cc_cell(label: &str, control: i64) -> Field {
        Field::number(NumberField {
            label,
            number: Some(control),
            lowest: Some(0),
            highest: Some(MAX_CC_NUMBER),
            start: DEFAULT_CC,
            shown: Some(Self::cc_shown(control)),
            prompt: Some(messages::MSG_MIDI_CC_TITLE.to_string()),
            ..NumberField::default()
        })
        .with_clear(&Self::cc_shown(DEFAULT_CC))
    }
}

/// One column of the Mod Matrix table, the one place each column is written: its heading, every value a cell of it can
/// show, from which its width is worked out, whether a cell opens a picker, and how a lane's cell is made.
struct MatrixColumn {
    heading: &'static str,
    values: fn() -> Vec<String>,
    picker: bool,
    cell: fn(&Lane<'_>, &mut Wiring) -> Field,
}

/// The Mod Matrix table's columns, in their order: Source, Via, Moves, the polarity's mark and Amount.
fn matrix_columns() -> Vec<MatrixColumn> {
    vec![
        MatrixColumn {
            heading: shown_name(&slot::SOURCE),
            values: every_source_shown,
            picker: true,
            cell: |lane, wiring| lane.source_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::VIA),
            values: every_source_shown,
            picker: true,
            cell: |lane, wiring| lane.via_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::DESTINATION),
            values: every_destination_shown,
            picker: true,
            cell: |lane, wiring| lane.destination_cell(wiring),
        },
        MatrixColumn {
            heading: matrix::texts::MSG_POLARITY_HEADING,
            values: every_polarity_shown,
            picker: true,
            cell: |lane, wiring| lane.polarity_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::AMOUNT),
            values: every_amount_shown,
            picker: false,
            cell: |lane, wiring| lane.amount_cell(wiring),
        },
    ]
}

impl MatrixColumn {
    /// The table's headings, a column each.
    fn headings() -> Vec<String> {
        matrix_columns()
            .iter()
            .map(|column| column.heading.to_string())
            .collect()
    }

    /// What stands above the table's first lane: no caption, and each column's heading.
    fn caption() -> Caption {
        Caption {
            text: String::new(),
            headings: MatrixColumn::headings(),
        }
    }

    /// The table's column widths, every value a cell can show counted, so that a column never moves as its values step.
    fn widths() -> Vec<usize> {
        let every = matrix_columns();
        let columns: Vec<TableColumn<'_>> = every
            .iter()
            .map(|column| TableColumn::fitting(column.heading, &(column.values)(), column.picker))
            .collect();
        widths(&columns)
    }
}

/// A slot setting's name as the table's heading shows it: its shown name, or its label where it has none.
fn shown_name(setting: &llamatron_backend::parts::Setting) -> &'static str {
    setting.shown.unwrap_or(setting.label)
}

/// Every name a table's entries show.
fn names_of(table: &[(&str, &str)]) -> Vec<String> {
    table.iter().map(|(_, name)| name.to_string()).collect()
}

/// Every value a Source or Via cell can show: every source, MIDI CC, and a CC of the most digits.
fn every_source_shown() -> Vec<String> {
    let mut sources = names_of(labels::MSG_MATRIX_SOURCE_NAMES);
    sources.push(synths::MSG_MIDI_CC_CHOICE.to_string());
    sources.push(InstrumentEditor::cc_shown(MAX_CC_NUMBER));
    sources
}

/// Every value a Moves cell can show: every destination.
fn every_destination_shown() -> Vec<String> {
    names_of(labels::MSG_MATRIX_DESTINATION_NAMES)
}

/// Every value a polarity cell can show: each polarity's mark.
fn every_polarity_shown() -> Vec<String> {
    matrix::texts::MSG_POLARITY_MARKS
        .map(str::to_string)
        .to_vec()
}

/// Every value an Amount cell can show, counted at both ends.
fn every_amount_shown() -> Vec<String> {
    [-slot::MOST_AMOUNT, slot::MOST_AMOUNT]
        .map(InstrumentEditor::amount_shown)
        .to_vec()
}

/// One lane of the Mod Matrix table as it is drawn: the sound, the lane's number, and what the matrix offers.
struct Lane<'a> {
    sound: &'a Sound,
    number: usize,
    offers: &'a MatrixOffers,
}

impl Lane<'_> {
    /// One of the lane's slot settings, as it stands.
    fn value(&self, name: &str) -> Data {
        self.sound.matrix_setting(self.number, name)
    }

    /// A slot setting's label, numbered for this lane.
    fn label(&self, template: &str) -> String {
        named(template, &[(fill::NUMBER, self.number.into())])
    }

    /// The write a cell of a slot setting makes.
    fn write(&self, name: &'static str) -> Write {
        Write::Item(spec::MATRIX, self.number, name)
    }

    /// The lane's Source cell.
    fn source_cell(&self, wiring: &mut Wiring) -> Field {
        let cell = SourceCell {
            label: &self.label(slot::SOURCE.label),
            current: &text(&self.value(spec::SOURCE)),
            via: false,
        };
        let field = InstrumentEditor::source_field(&cell, self.offers);
        wiring.wired(self.write(spec::SOURCE), field)
    }

    /// The lane's Via cell, which offers no source that is a Source only.
    fn via_cell(&self, wiring: &mut Wiring) -> Field {
        let cell = SourceCell {
            label: &self.label(slot::VIA.label),
            current: &text(&self.value(spec::VIA)),
            via: true,
        };
        let field = InstrumentEditor::source_field(&cell, self.offers);
        wiring.wired(self.write(spec::VIA), field)
    }

    /// The lane's Moves cell.
    fn destination_cell(&self, wiring: &mut Wiring) -> Field {
        wiring.wired(
            self.write(spec::DESTINATION),
            InstrumentEditor::destination_field(
                &self.label(slot::DESTINATION.label),
                &text(&self.value(spec::DESTINATION)),
                self.offers,
            ),
        )
    }

    /// The lane's polarity cell, shown as its mark.
    fn polarity_cell(&self, wiring: &mut Wiring) -> Field {
        let polarity = text(&self.value(spec::POLARITY));
        let place = MATRIX_POLARITIES
            .iter()
            .position(|each| *each == polarity)
            .unwrap_or(0);
        let mark = matrix::texts::MSG_POLARITY_MARKS[place].to_string();
        wiring.wired(
            self.write(spec::POLARITY),
            Field::choice(ChoiceField {
                label: &self.label(slot::POLARITY.label),
                choices: MATRIX_POLARITIES
                    .iter()
                    .map(|each| each.to_string())
                    .collect(),
                current: &polarity,
                shown: Some(mark),
            })
            .with_names(
                matrix::texts::MSG_POLARITY_NAMES
                    .map(str::to_string)
                    .to_vec(),
            ),
        )
    }

    /// The lane's Amount cell, stepped between the most either way.
    fn amount_cell(&self, wiring: &mut Wiring) -> Field {
        let amount = self.value(spec::AMOUNT).as_i64().unwrap_or(0);
        let highest = slot::MOST_AMOUNT;
        wiring.wired(
            self.write(spec::AMOUNT),
            Field::number(NumberField {
                label: &self.label(slot::AMOUNT.label),
                number: Some(amount),
                lowest: Some(-highest),
                highest: Some(highest),
                start: slot::AMOUNT.default.whole().unwrap_or(0),
                shown: Some(InstrumentEditor::amount_shown(amount)),
                ..NumberField::default()
            }),
        )
    }
}
