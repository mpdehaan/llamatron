// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix tab: each slot's source, destination, amount and polarity.

use super::*;

impl InstrumentEditor {
    /// A Mod Matrix slot's Source or Via: the usual sources, then MIDI CC, whose number is set in the CC field beside it.
    /// An engine of one oscillator offers it as Osc 1, and Asheville each of its three by number; Per Note S&H, held for the
    /// whole note, is a source and never a Via.
    pub(super) fn source_field(
        id: usize,
        label: &str,
        current: &str,
        asheville: bool,
        via: bool,
        snails: &Snails,
    ) -> Field {
        let sources: Vec<&str> = MATRIX_SOURCES
            .iter()
            .copied()
            .filter(|source| *source == current || offered_by_slots(source, snails))
            .filter(|source| {
                if asheville {
                    *source != ONE_OSCILLATOR_SOURCE
                } else {
                    !ASHEVILLE_SOURCES.contains(source)
                }
            })
            .filter(|source| !via || !SOURCES_ONLY.contains(source))
            .collect();
        let mut choices: Vec<&str> = sources.clone();
        let mut names = names_in(labels::MSG_MATRIX_SOURCE_NAMES, &sources);
        choices.push(if control_number(current).is_some() {
            current
        } else {
            MIDI_CC_CHOICE
        });
        names.push(synths::MSG_MIDI_CC_CHOICE.to_string());
        chosen(id, label, &choices, &names, current)
    }

    /// A Mod Matrix slot's Destination: every destination, each Modulators slot's offered as what it holds, and the
    /// oscillators' as the engine has them: each of Asheville's alone, the one oscillator of any other.
    pub(super) fn destination_field(
        id: usize,
        label: &str,
        current: &str,
        asheville: bool,
        snails: &Snails,
    ) -> Field {
        let destinations: Vec<&str> = MATRIX_DESTINATIONS
            .iter()
            .copied()
            .filter(|destination| *destination == current || offered_by_slots(destination, snails))
            .filter(|destination| {
                *destination == current || offered_by_oscillators(destination, asheville)
            })
            .collect();
        chosen(
            id,
            label,
            &destinations,
            &names_in(labels::MSG_MATRIX_DESTINATION_NAMES, &destinations),
            current,
        )
    }

    /// The CC field beside a slot's Source or Via: the CC's number, typed or stepped from 0 to 127, where it reads a MIDI
    /// CC, or a dash where it reads anything else.
    pub(super) fn control_beside(of: usize, id: usize, label: &str, current: &str) -> Beside {
        let field = control_number(current).map(|number| {
            let mut field = Field::number(
                id,
                label,
                Some(number),
                Some(0),
                Some(HIGHEST_CC),
                DEFAULT_CC,
                None,
            );
            field.title = Some(messages::MSG_MIDI_CC_TITLE.to_string());
            field
        });
        Beside {
            of,
            label: synths::MSG_SLOT_CC_SHOWN_LABEL.to_string(),
            field,
        }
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

    pub(super) fn matrix_tab(sound: &Sound, not_ready: bool, ids: &mut Ids) -> Tab {
        let slot =
            |number: usize, name: &str| sound.item(spec::MATRIX, number, name, SLOT_DEFAULTS);
        let shown_label = |label: &str| named_in(labels::MSG_SLOT_SHOWN_LABELS, label);
        let asheville = sound.part_type(spec::OSCILLATORS) == ASHEVILLE;
        let snails: Snails = std::array::from_fn(|place| {
            text(&sound.lfo_setting(place + 1, spec::TYPE)) == SNAIL_TYPE
        });
        let mut columns = Vec::new();
        for number in 1..=MATRIX_SLOTS as usize {
            let numbered = |label: &str| named(label, &[(fill::NUMBER, number.into())]);
            let amount = whole(&slot(number, spec::AMOUNT));
            let fields = vec![
                Self::source_field(
                    ids.at(Write::Item(spec::MATRIX, number, spec::SOURCE)),
                    &numbered(synths::MSG_SLOT_SOURCE_LABEL),
                    &text(&slot(number, spec::SOURCE)),
                    asheville,
                    false,
                    &snails,
                )
                .with_shown_label(&shown_label(synths::MSG_SLOT_SOURCE_LABEL)),
                Self::source_field(
                    ids.at(Write::Item(spec::MATRIX, number, spec::VIA)),
                    &numbered(synths::MSG_SLOT_VIA_LABEL),
                    &text(&slot(number, spec::VIA)),
                    asheville,
                    true,
                    &snails,
                )
                .with_shown_label(&shown_label(synths::MSG_SLOT_VIA_LABEL)),
                Self::destination_field(
                    ids.at(Write::Item(spec::MATRIX, number, spec::DESTINATION)),
                    &numbered(synths::MSG_SLOT_DESTINATION_LABEL),
                    &text(&slot(number, spec::DESTINATION)),
                    asheville,
                    &snails,
                )
                .with_shown_label(&shown_label(synths::MSG_SLOT_DESTINATION_LABEL)),
                chosen(
                    ids.at(Write::Item(spec::MATRIX, number, spec::POLARITY)),
                    &numbered(synths::MSG_SLOT_POLARITY_LABEL),
                    MATRIX_POLARITIES,
                    &names_in(labels::MSG_POLARITY_NAMES, MATRIX_POLARITIES),
                    &text(&slot(number, spec::POLARITY)),
                )
                .with_shown_label(&shown_label(synths::MSG_SLOT_POLARITY_LABEL)),
                bounded_gauge(
                    ids.at(Write::Item(spec::MATRIX, number, spec::AMOUNT)),
                    &numbered(synths::MSG_SLOT_AMOUNT_LABEL),
                    amount,
                    (-MAX_MATRIX_AMOUNT, MAX_MATRIX_AMOUNT),
                    &Self::amount_range(
                        amount,
                        &text(&slot(number, spec::SOURCE)),
                        &text(&slot(number, spec::POLARITY)),
                    ),
                )
                .with_shown_label(&shown_label(synths::MSG_SLOT_AMOUNT_LABEL)),
            ];
            let (source_place, via_place) = (0, 1);
            let mut column = TabColumn::new(Some(&numbered(synths::MSG_SLOT_HEADING)), fields);
            column.beside = vec![
                Self::control_beside(
                    source_place,
                    ids.at(Write::Item(spec::MATRIX, number, spec::SOURCE_CC)),
                    &numbered(synths::MSG_SLOT_SOURCE_CC_LABEL),
                    &text(&slot(number, spec::SOURCE)),
                ),
                Self::control_beside(
                    via_place,
                    ids.at(Write::Item(spec::MATRIX, number, spec::VIA_CC)),
                    &numbered(synths::MSG_SLOT_VIA_CC_LABEL),
                    &text(&slot(number, spec::VIA)),
                ),
            ];
            column.boxed = true;
            columns.push(column);
        }
        let mut tab = Tab::new(synths::MSG_MATRIX_TAB, columns);
        tab.not_ready = not_ready;
        tab
    }
}
