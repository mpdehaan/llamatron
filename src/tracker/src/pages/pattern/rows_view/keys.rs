// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows view's keys: the kinds of row, each with the keys it offers on a step and its key class, and the keys of
//! the row the cursor is on.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MIN_DEGREE;
use llamatron_names::file_format::{
    Row, CC_ROWS, DRAW_NOTE_ROWS, DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS,
};
use llamatron_names::fill;
use llamatron_strings::{legends, named};

use super::edits::{chord_prompt, number_typed, RowEdit};
use super::{RowName, Rows, DIGIT_KEYS};
use crate::document::settings::shown_octave;
use crate::keybindings::{self as bindings, KeyClass};
use crate::keys::shown::{in_order, keys_of, KeyItem};
use crate::music::keyswitches::slot_of_row;

/// The kinds of row, each with its own keys and what they do.
#[derive(Clone, Copy)]
pub(super) enum RowKind {
    Degree,
    Octave,
    /// Steps through a short list of choices: accidental, dot, inversion, doubling, a draw's register.
    Cycle,
    /// On or off at each step.
    Toggle,
    /// A keyswitch slot switched on or off at each step, among the step's keyswitches.
    KeyswitchSlot,
    /// Chosen in the Chord dialog.
    Chord,
    Gate,
    /// A number typed or stepped within the row's bounds, a CC's included.
    Number,
    /// A part of a step's statement.
    Statement,
}

/// A row by its name and the step the cursor is on.
#[derive(Clone, Copy)]
pub(super) struct RowPlace<'a> {
    pub(super) row: &'a str,
    pub(super) step: usize,
}

/// One key of a kind of row: its binding, whether it is offered at the cursor's step, what it does there, and its
/// legend entry as the pattern shapes it.
pub(super) struct RowsViewKeyEntry {
    pub(super) binding: &'static bindings::Binding,
    when: fn(&Rows<'_>, RowPlace<'_>) -> bool,
    pub(super) action: fn(&Rows<'_>, RowPlace<'_>, &RowKey<'_>) -> RowEdit,
    shown: fn(&Rows<'_>, KeyItem) -> KeyItem,
}

/// A key offered at every step of its kind of row.
fn anywhere(_: &Rows<'_>, _: RowPlace<'_>) -> bool {
    true
}

/// A key's legend entry as its binding gives it.
fn as_bound(_: &Rows<'_>, item: KeyItem) -> KeyItem {
    item
}

/// `[`, which makes the row's value less by one as its kind of row steps.
const LESS: RowsViewKeyEntry = RowsViewKeyEntry {
    binding: &bindings::PatternRow::LESS,
    when: anywhere,
    action: |rows, place, _| rows.nudge(place.row, place.step, -1),
    shown: as_bound,
};

/// `]`, which makes the row's value more by one as its kind of row steps.
const MORE: RowsViewKeyEntry = RowsViewKeyEntry {
    binding: &bindings::PatternRow::MORE,
    when: anywhere,
    action: |rows, place, _| rows.nudge(place.row, place.step, 1),
    shown: as_bound,
};

/// A key that steps the row to its next choice.
const fn next_choice(binding: &'static bindings::Binding) -> RowsViewKeyEntry {
    RowsViewKeyEntry {
        binding,
        when: anywhere,
        action: |rows, place, _| rows.nudge(place.row, place.step, 1),
        shown: as_bound,
    }
}

/// A key that takes the row's value out of the step, giving back its default.
const fn taken_out(binding: &'static bindings::Binding) -> RowsViewKeyEntry {
    RowsViewKeyEntry {
        binding,
        when: anywhere,
        action: |_, place, _| RowEdit::write(place.row, None),
        shown: as_bound,
    }
}

/// The Degree row's keys: a drum's note letters, or the digits of the scale's degrees with `[` and `]` and a note
/// switched on, and Bksp where a note is written.
static DEGREE_OFFERS: [RowsViewKeyEntry; 6] = [
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::NOTE,
        when: |rows, _| rows.is_drum(),
        action: |rows, place, pressed| rows.drum_note(place.step, pressed.key),
        shown: as_bound,
    },
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::DEGREE,
        when: |rows, _| !rows.is_drum(),
        action: |rows, place, pressed| rows.degree_typed(place.step, pressed),
        shown: |rows, item| rows.degree_digits(item),
    },
    RowsViewKeyEntry {
        when: |rows, _| !rows.is_drum(),
        ..LESS
    },
    RowsViewKeyEntry {
        when: |rows, _| !rows.is_drum(),
        ..MORE
    },
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::TOGGLE_NOTE,
        when: |rows, _| !rows.is_drum(),
        action: |rows, place, _| rows.note_switched(place.step),
        shown: as_bound,
    },
    RowsViewKeyEntry {
        binding: &bindings::DegreeRow::CLEAR,
        when: |rows, place| rows.is_note(place.step),
        action: |_, _, _| RowEdit::sound_cleared(),
        shown: as_bound,
    },
];

/// The Octave row's keys: its digits, as the set's octave labels show them, `[` and `]`, and its default.
static OCTAVE_OFFERS: [RowsViewKeyEntry; 4] = [
    RowsViewKeyEntry {
        binding: &bindings::OctaveRow::TYPE,
        when: anywhere,
        action: |rows, _, pressed| rows.octave_typed(pressed),
        shown: |rows, item| rows.octave_digits(item),
    },
    LESS,
    MORE,
    taken_out(&bindings::OctaveRow::DEFAULT),
];

/// A Cycle row's keys: the next choice, `[` and `]`, and Bksp.
static CYCLE_OFFERS: [RowsViewKeyEntry; 4] = [
    next_choice(&bindings::CycleRow::NEXT),
    LESS,
    MORE,
    taken_out(&bindings::CycleRow::CLEAR),
];

/// A toggle row's keys: Space or ENTER turns it over, and Bksp turns it off.
static TOGGLE_OFFERS: [RowsViewKeyEntry; 2] = [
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

/// A keyswitch slot's row's keys: Space or ENTER switches the slot at the step, and Bksp switches it off.
static KEYSWITCH_SLOT_OFFERS: [RowsViewKeyEntry; 2] = [
    RowsViewKeyEntry {
        binding: &bindings::ToggleRow::TOGGLE,
        when: anywhere,
        action: |rows, place, _| rows.slot_switched(place),
        shown: as_bound,
    },
    RowsViewKeyEntry {
        binding: &bindings::ToggleRow::CLEAR,
        when: anywhere,
        action: |rows, place, _| rows.slot_off(place),
        shown: as_bound,
    },
];

/// A chord row's keys: ENTER opens the Chord dialog on the row's list, the next choice, `[` and `]`, and Bksp.
static CHORD_OFFERS: [RowsViewKeyEntry; 5] = [
    RowsViewKeyEntry {
        binding: &bindings::ChordRow::CHOOSE,
        when: anywhere,
        action: |_, place, _| chord_prompt(place.row),
        shown: as_bound,
    },
    next_choice(&bindings::ChordRow::NEXT),
    LESS,
    MORE,
    taken_out(&bindings::ChordRow::CLEAR),
];

/// The Gate row's keys: `[` and `]`, a length asked for up to the row's most, and one step.
static GATE_OFFERS: [RowsViewKeyEntry; 4] = [
    LESS,
    MORE,
    RowsViewKeyEntry {
        binding: &bindings::GateRow::TYPE,
        when: anywhere,
        action: |rows, place, _| rows.gate_prompt(place),
        shown: as_bound,
    },
    taken_out(&bindings::GateRow::ONE_STEP),
];

/// A number row's keys: digits typed into the cell, `[` and `]`, a number asked for within the row's bounds, and its
/// default.
static NUMBER_OFFERS: [RowsViewKeyEntry; 5] = [
    RowsViewKeyEntry {
        binding: &bindings::NumberRow::TYPE,
        when: anywhere,
        action: |_, place, pressed| number_typed(place.row, pressed),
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
    taken_out(&bindings::NumberRow::DEFAULT),
];

/// A statement row's keys: ENTER picks its part's choice or asks for its number, the next choice, `[` and `]`, and Bksp
/// clears its part of the statement.
static STATEMENT_OFFERS: [RowsViewKeyEntry; 5] = [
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
    /// The kind's keys, each with where it is offered and what it does, in the legend's order.
    pub(super) fn key_entries(self) -> &'static [RowsViewKeyEntry] {
        match self {
            RowKind::Degree => &DEGREE_OFFERS,
            RowKind::Octave => &OCTAVE_OFFERS,
            RowKind::Cycle => &CYCLE_OFFERS,
            RowKind::Toggle => &TOGGLE_OFFERS,
            RowKind::KeyswitchSlot => &KEYSWITCH_SLOT_OFFERS,
            RowKind::Chord => &CHORD_OFFERS,
            RowKind::Gate => &GATE_OFFERS,
            RowKind::Number => &NUMBER_OFFERS,
            RowKind::Statement => &STATEMENT_OFFERS,
        }
    }

    /// The key class a row of the kind shows its keys under, which names the row in the help.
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

/// The key class a Cycle row's keys are shown under, which names its row in the help.
fn cycle_class(name: &str) -> &'static KeyClass {
    use bindings::{AccidentalRow, CycleRow, DotRow, InversionRow, RegisterRow};
    match name {
        _ if name == Row::ACCIDENTAL => &AccidentalRow::CLASS,
        _ if name == Row::DOT => &DotRow::CLASS,
        _ if name == Row::INVERSION => &InversionRow::CLASS,
        _ if [Row::DOUBLE, Row::OMIT, Row::BASS].contains(&name) => &CycleRow::CLASS,
        _ => &RegisterRow::CLASS,
    }
}

/// The key class a toggle row's keys are shown under.
fn toggle_class(name: &str) -> &'static KeyClass {
    use bindings::{
        AccentRow, DrawResetRow, GlideRow, GrabRow, KeyswitchSlotRow, SlideRow, TieRow, ToggleRow,
    };
    match name {
        _ if slot_of_row(name).is_some() => &KeyswitchSlotRow::CLASS,
        _ if name == Row::ACCENT => &AccentRow::CLASS,
        _ if name == Row::GLIDE => &GlideRow::CLASS,
        _ if name == Row::TIE => &TieRow::CLASS,
        _ if name == Row::GRAB => &GrabRow::CLASS,
        _ if name == Row::SLIDE => &SlideRow::CLASS,
        _ if name == Row::BASS_OCTAVE => &ToggleRow::CLASS,
        _ => &DrawResetRow::CLASS,
    }
}

/// The key class a chord row's keys are shown under.
fn chord_class(name: &str) -> &'static KeyClass {
    use bindings::{ChordRow, ChordScaleRow, TensionRow};
    match name {
        _ if name == Row::CHORD => &ChordRow::CLASS,
        _ if name == Row::TENSION => &TensionRow::CLASS,
        _ => &ChordScaleRow::CLASS,
    }
}

/// The key class a number row's keys are shown under: a CC's own, or the plain number row's.
fn number_class(name: &str) -> &'static KeyClass {
    use bindings::{CcRow, NumberRow};
    if CC_ROWS.contains(&name) {
        &CcRow::CLASS
    } else {
        &NumberRow::CLASS
    }
}

/// A key pressed on a row: its binding, the key as typed, and the digits typed into the cell so far.
pub struct RowKey<'a> {
    pub item: &'a KeyItem,
    pub key: &'a str,
    pub typed: &'a str,
}

impl<'a> Rows<'a> {
    /// What kind of row a row is, by its name: the one place the rows view decides it, so that the keys a row shows
    /// and what each key does there always agree. A key alone cannot say the kind, since the kinds share their keys.
    pub(super) fn kind_of(name: &str) -> RowKind {
        let draw_register = DRAW_NOTE_ROWS
            .iter()
            .chain(DRAW_VELOCITY_ROWS)
            .any(|(_, row)| *row == name);
        let toggled = [
            Row::ACCENT,
            Row::GLIDE,
            Row::TIE,
            Row::GRAB,
            Row::SLIDE,
            Row::BASS_OCTAVE,
        ];
        let cycled = [
            Row::ACCIDENTAL,
            Row::DOT,
            Row::INVERSION,
            Row::DOUBLE,
            Row::OMIT,
            Row::BASS,
        ];
        let chords = [Row::CHORD, Row::TENSION, Row::CHORD_SCALE];
        match name {
            _ if name == Row::DEGREE => RowKind::Degree,
            _ if name == Row::OCTAVE => RowKind::Octave,
            _ if cycled.contains(&name) || draw_register => RowKind::Cycle,
            _ if slot_of_row(name).is_some() => RowKind::KeyswitchSlot,
            _ if toggled.contains(&name) => RowKind::Toggle,
            _ if DRAW_RESET_ROWS.iter().any(|(_, row)| *row == name) => RowKind::Toggle,
            _ if chords.contains(&name) => RowKind::Chord,
            _ if name == Row::GATE => RowKind::Gate,
            _ if Self::statement_place(name).is_some() => RowKind::Statement,
            _ => RowKind::Number,
        }
    }

    /// The keys of the cursor's row: a section heading's opening or closing, or the keys of the row's kind, each
    /// shown under the row's own key class.
    pub fn keys(&self, row: &RowName, step: usize) -> Vec<KeyItem> {
        let RowName::Row(name) = row else {
            let RowName::Section(section) = row else {
                unreachable!()
            };
            return vec![self.section_key(section)];
        };
        if self.blocked(row, step) {
            return Vec::new();
        }
        let kind = Self::kind_of(name);
        let class = kind.class(name);
        let place = RowPlace { row: name, step };
        let mut keys = Vec::new();
        for entry in kind.key_entries() {
            if (entry.when)(self, place) {
                keys.push((entry.shown)(self, KeyItem::of(class, entry.binding)));
            }
        }
        in_order(class, keys)
    }

    /// A section heading's key: Space or ENTER opens it where closed and closes it where open.
    fn section_key(&self, section: &str) -> KeyItem {
        use bindings::SectionRow;
        let opens = if self.is_open(section) {
            &SectionRow::CLOSE
        } else {
            &SectionRow::OPEN
        };
        KeyItem::of(&SectionRow::CLASS, opens)
    }

    /// The Degree row's digits as the legend names them: the scale's degrees, from the first to its last.
    fn degree_digits(&self, item: KeyItem) -> KeyItem {
        use bindings::DegreeRow;
        let limit = self.degree_limit();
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

    /// The Octave row's digits as the legend names them: from 0 to its highest octave, as the set's octave labels show
    /// it.
    fn octave_digits(&self, item: KeyItem) -> KeyItem {
        let (_, highest) = Self::octave_range();
        let label = named(
            legends::MSG_DIGITS_RANGE_LABEL,
            &[
                (fill::LOW, "0".into()),
                (fill::HIGH, shown_octave(self.setlist, highest).into()),
            ],
        );
        item.named(&label)
    }
}
