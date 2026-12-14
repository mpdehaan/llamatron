// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys of the rows view's rows, by the kind of row.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format::{
    PatternRowWords, CC_ROWS, DRAW_NOTE_ROWS, DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS,
};
use llamatron_model::schema::tables::pattern_rows::MIN_DEGREE;
use llamatron_session::document::settings::shown_octave;
use llamatron_session::music::keyswitches::slot_of_row;
use llamatron_session::pattern_page::rows::{RowName, RowsViewInputs};
use llamatron_strings::legends;

use super::edits::{chord_prompt, type_number, RowEdit};
use super::{RowKeys, DIGIT_KEYS};
use crate::keybindings::{self as bindings, KeyClass};
use crate::keys::constants::keys;
use crate::keys::shown::{in_order, keys_of, KeyItem};
use crate::prelude::*;

#[derive(Clone, Copy)]
pub(super) enum RowKind {
    Degree,
    Octave,
    Cycle,
    Toggle,
    KeyswitchSlot,
    Chord,
    Gate,
    Number,
    Statement,
}

#[derive(Clone, Copy)]
pub(super) struct RowCell<'a> {
    pub(super) row: &'a str,
    pub(super) step: usize,
}

pub(super) struct RowsViewKeyEntry {
    pub(super) binding: &'static bindings::Binding,
    when: fn(&RowKeys<'_>, RowCell<'_>) -> bool,
    pub(super) action: fn(&RowKeys<'_>, RowCell<'_>, &RowKeyPress<'_>) -> RowEdit,
    shown: fn(&RowKeys<'_>, KeyItem) -> KeyItem,
}

fn anywhere(_: &RowKeys<'_>, _: RowCell<'_>) -> bool {
    true
}

fn as_bound(_: &RowKeys<'_>, item: KeyItem) -> KeyItem {
    item
}

const LESS: RowsViewKeyEntry = RowsViewKeyEntry {
    binding: &bindings::PatternRow::LESS,
    when: anywhere,
    action: |rows, place, _| rows.nudge(place.row, place.step, -1),
    shown: as_bound,
};

const MORE: RowsViewKeyEntry = RowsViewKeyEntry {
    binding: &bindings::PatternRow::MORE,
    when: anywhere,
    action: |rows, place, _| rows.nudge(place.row, place.step, 1),
    shown: as_bound,
};

const fn next_choice(binding: &'static bindings::Binding) -> RowsViewKeyEntry {
    RowsViewKeyEntry {
        binding,
        when: anywhere,
        action: |rows, place, _| rows.nudge(place.row, place.step, 1),
        shown: as_bound,
    }
}

const fn clear_value(binding: &'static bindings::Binding) -> RowsViewKeyEntry {
    RowsViewKeyEntry {
        binding,
        when: anywhere,
        action: |_, place, _| RowEdit::write(place.row, None),
        shown: as_bound,
    }
}

static DEGREE_KEYS: [RowsViewKeyEntry; 7] = [
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::NOTE,
        when: |rows, _| rows.rows.is_drum(),
        action: |rows, place, pressed| rows.drum_note(place.step, pressed.key),
        shown: as_bound,
    },
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::PLACE,
        when: |rows, place| rows.rows.is_drum() && !rows.rows.is_note(place.step),
        action: |rows, place, _| rows.drum_note(place.step, keys::C),
        shown: as_bound,
    },
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::DEGREE,
        when: |rows, _| !rows.rows.is_drum(),
        action: |rows, place, pressed| rows.type_degree(place.step, pressed),
        shown: |rows, item| rows.degree_digits(item),
    },
    RowsViewKeyEntry { when: |rows, _| !rows.rows.is_drum(), ..LESS },
    RowsViewKeyEntry { when: |rows, _| !rows.rows.is_drum(), ..MORE },
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::TOGGLE_NOTE,
        when: |rows, _| !rows.rows.is_drum(),
        action: |rows, place, _| rows.toggle_note(place.step),
        shown: as_bound,
    },
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::CLEAR,
        when: |rows, place| rows.rows.is_note(place.step),
        action: |_, _, _| RowEdit::clear_step_sound(),
        shown: as_bound,
    },
];

static OCTAVE_KEYS: [RowsViewKeyEntry; 4] = [
    RowsViewKeyEntry {
        binding: &bindings::OctaveRow::TYPE,
        when: anywhere,
        action: |rows, _, pressed| rows.type_octave(pressed),
        shown: |rows, item| rows.octave_digits(item),
    },
    LESS,
    MORE,
    clear_value(&bindings::OctaveRow::DEFAULT),
];

static CYCLE_KEYS: [RowsViewKeyEntry; 4] =
    [next_choice(&bindings::CycleRow::NEXT), LESS, MORE, clear_value(&bindings::CycleRow::CLEAR)];

static TOGGLE_KEYS: [RowsViewKeyEntry; 2] = [
    RowsViewKeyEntry {
        binding: &bindings::ToggleRow::TOGGLE,
        when: anywhere,
        action: |rows, place, _| rows.toggle(place.row, place.step),
        shown: as_bound,
    },
    RowsViewKeyEntry {
        binding: &bindings::ToggleRow::CLEAR,
        when: anywhere,
        action: |_, place, _| RowEdit::write(place.row, Some(Data::Bool(false))),
        shown: as_bound,
    },
];

static KEYSWITCH_SLOT_KEYS: [RowsViewKeyEntry; 2] = [
    RowsViewKeyEntry {
        binding: &bindings::ToggleRow::TOGGLE,
        when: anywhere,
        action: |rows, place, _| rows.toggle_slot(place),
        shown: as_bound,
    },
    RowsViewKeyEntry {
        binding: &bindings::ToggleRow::CLEAR,
        when: anywhere,
        action: |rows, place, _| rows.turn_slot_off(place),
        shown: as_bound,
    },
];

static CHORD_KEYS: [RowsViewKeyEntry; 5] = [
    RowsViewKeyEntry {
        binding: &bindings::ChordRow::CHOOSE,
        when: anywhere,
        action: |_, place, _| chord_prompt(place.row),
        shown: as_bound,
    },
    next_choice(&bindings::ChordRow::NEXT),
    LESS,
    MORE,
    clear_value(&bindings::ChordRow::CLEAR),
];

static GATE_KEYS: [RowsViewKeyEntry; 4] = [
    LESS,
    MORE,
    RowsViewKeyEntry {
        binding: &bindings::GateRow::TYPE,
        when: anywhere,
        action: |rows, place, _| rows.gate_prompt(place),
        shown: as_bound,
    },
    clear_value(&bindings::GateRow::ONE_STEP),
];

static NUMBER_KEYS: [RowsViewKeyEntry; 5] = [
    RowsViewKeyEntry {
        binding: &bindings::NumberRow::TYPE,
        when: anywhere,
        action: |_, place, pressed| type_number(place.row, pressed),
        shown: as_bound,
    },
    LESS,
    MORE,
    RowsViewKeyEntry {
        binding: &bindings::NumberRow::ASK,
        when: anywhere,
        action: |rows, place, _| rows.number_prompt(place),
        shown: as_bound,
    },
    clear_value(&bindings::NumberRow::DEFAULT),
];

static STATEMENT_KEYS: [RowsViewKeyEntry; 5] = [
    RowsViewKeyEntry {
        binding: &bindings::StatementRow::CHOOSE,
        when: anywhere,
        action: |rows, place, _| rows.statement_prompt(place),
        shown: as_bound,
    },
    next_choice(&bindings::StatementRow::NEXT),
    LESS,
    MORE,
    RowsViewKeyEntry {
        binding: &bindings::StatementRow::CLEAR,
        when: anywhere,
        action: |rows, place, _| rows.statement_part(place.row, place.step, None),
        shown: as_bound,
    },
];

impl RowKind {
    pub(super) fn key_entries(self) -> &'static [RowsViewKeyEntry] {
        match self {
            RowKind::Degree => &DEGREE_KEYS,
            RowKind::Octave => &OCTAVE_KEYS,
            RowKind::Cycle => &CYCLE_KEYS,
            RowKind::Toggle => &TOGGLE_KEYS,
            RowKind::KeyswitchSlot => &KEYSWITCH_SLOT_KEYS,
            RowKind::Chord => &CHORD_KEYS,
            RowKind::Gate => &GATE_KEYS,
            RowKind::Number => &NUMBER_KEYS,
            RowKind::Statement => &STATEMENT_KEYS,
        }
    }

    fn class(self, row: &str) -> &'static KeyClass {
        match self {
            RowKind::Degree => &bindings::DegreeRow::CLASS,
            RowKind::Octave => &bindings::OctaveRow::CLASS,
            RowKind::Cycle => cycle_class(row),
            RowKind::Toggle | RowKind::KeyswitchSlot => toggle_class(row),
            RowKind::Chord => chord_class(row),
            RowKind::Gate => &bindings::GateRow::CLASS,
            RowKind::Number => number_class(row),
            RowKind::Statement => &bindings::StatementRow::CLASS,
        }
    }
}

fn cycle_class(name: &str) -> &'static KeyClass {
    use bindings::{AccidentalRow, CycleRow, DotRow, InversionRow, RegisterRow};
    match name {
        _ if name == PatternRowWords::ACCIDENTAL => &AccidentalRow::CLASS,
        _ if name == PatternRowWords::DOT => &DotRow::CLASS,
        _ if name == PatternRowWords::INVERSION => &InversionRow::CLASS,
        _ if [PatternRowWords::DOUBLE, PatternRowWords::OMIT, PatternRowWords::BASS]
            .contains(&name) =>
        {
            &CycleRow::CLASS
        }
        _ => &RegisterRow::CLASS,
    }
}

fn toggle_class(name: &str) -> &'static KeyClass {
    use bindings::{
        AccentRow, DrawResetRow, GlideRow, GrabRow, KeyswitchSlotRow, SlideRow, TieRow, ToggleRow,
    };
    match name {
        _ if slot_of_row(name).is_some() => &KeyswitchSlotRow::CLASS,
        _ if name == PatternRowWords::ACCENT => &AccentRow::CLASS,
        _ if name == PatternRowWords::GLIDE => &GlideRow::CLASS,
        _ if name == PatternRowWords::TIE => &TieRow::CLASS,
        _ if name == PatternRowWords::GRAB => &GrabRow::CLASS,
        _ if name == PatternRowWords::SLIDE => &SlideRow::CLASS,
        _ if name == PatternRowWords::BASS_OCTAVE => &ToggleRow::CLASS,
        _ => &DrawResetRow::CLASS,
    }
}

fn chord_class(name: &str) -> &'static KeyClass {
    use bindings::{ChordRow, ChordScaleRow, TensionRow};
    match name {
        _ if name == PatternRowWords::CHORD => &ChordRow::CLASS,
        _ if name == PatternRowWords::TENSION => &TensionRow::CLASS,
        _ => &ChordScaleRow::CLASS,
    }
}

fn number_class(name: &str) -> &'static KeyClass {
    use bindings::{CcRow, NumberRow};
    if CC_ROWS.contains(&name) {
        &CcRow::CLASS
    } else {
        &NumberRow::CLASS
    }
}

pub(crate) struct RowKeyPress<'a> {
    pub(crate) item: &'a KeyItem,
    pub(crate) key: &'a str,
    pub(crate) typed: &'a str,
}

impl<'a> RowKeys<'a> {
    pub(super) fn kind_of(name: &str) -> RowKind {
        let draw_register =
            DRAW_NOTE_ROWS.iter().chain(DRAW_VELOCITY_ROWS).any(|(_, row)| *row == name);
        let toggled = [
            PatternRowWords::ACCENT,
            PatternRowWords::GLIDE,
            PatternRowWords::TIE,
            PatternRowWords::GRAB,
            PatternRowWords::SLIDE,
            PatternRowWords::BASS_OCTAVE,
        ];
        let cycled = [
            PatternRowWords::ACCIDENTAL,
            PatternRowWords::DOT,
            PatternRowWords::INVERSION,
            PatternRowWords::DOUBLE,
            PatternRowWords::OMIT,
            PatternRowWords::BASS,
        ];
        let chords =
            [PatternRowWords::CHORD, PatternRowWords::TENSION, PatternRowWords::CHORD_SCALE];
        match name {
            _ if name == PatternRowWords::DEGREE => RowKind::Degree,
            _ if name == PatternRowWords::OCTAVE => RowKind::Octave,
            _ if cycled.contains(&name) || draw_register => RowKind::Cycle,
            _ if slot_of_row(name).is_some() => RowKind::KeyswitchSlot,
            _ if toggled.contains(&name) => RowKind::Toggle,
            _ if DRAW_RESET_ROWS.iter().any(|(_, row)| *row == name) => RowKind::Toggle,
            _ if chords.contains(&name) => RowKind::Chord,
            _ if name == PatternRowWords::GATE => RowKind::Gate,
            _ if RowsViewInputs::statement_place(name).is_some() => RowKind::Statement,
            _ => RowKind::Number,
        }
    }

    pub(crate) fn keys(&self, row: &RowName, step: usize) -> Vec<KeyItem> {
        let RowName::Row(name) = row else {
            let RowName::Section(section) = row else { unreachable!() };
            return vec![self.section_key(section)];
        };
        if self.rows.blocked(row, step) {
            return Vec::new();
        }
        let kind = Self::kind_of(name);
        let class = kind.class(name);
        let place = RowCell { row: name, step };
        let mut keys = Vec::new();
        for entry in kind.key_entries() {
            if (entry.when)(self, place) {
                keys.push((entry.shown)(self, KeyItem::of(class, entry.binding)));
            }
        }
        in_order(class, keys)
    }

    fn section_key(&self, section: &str) -> KeyItem {
        use bindings::SectionRow;
        let opens = if self.rows.is_open(section) { &SectionRow::CLOSE } else { &SectionRow::OPEN };
        KeyItem::of(&SectionRow::CLASS, opens)
    }

    fn degree_digits(&self, item: KeyItem) -> KeyItem {
        use bindings::DegreeRow;
        let limit = self.rows.degree_limit();
        let digits: Vec<&'static str> = if limit > DIGIT_KEYS.len() {
            keys_of(&DegreeRow::DEGREE.keys)
        } else {
            DIGIT_KEYS[..limit].to_vec()
        };
        let label = named(
            legends::MSG_DIGITS_RANGE_LABEL,
            &[(fill::LOW, MIN_DEGREE.into()), (fill::HIGH, limit.into())],
        );
        item.with_keys(digits).named(&label)
    }

    fn octave_digits(&self, item: KeyItem) -> KeyItem {
        let (_, highest) = Self::octave_range();
        let label = named(
            legends::MSG_DIGITS_RANGE_LABEL,
            &[
                (fill::LOW, "0".into()),
                (fill::HIGH, shown_octave(self.rows.setlist(), highest).into()),
            ],
        );
        item.named(&label)
    }
}
