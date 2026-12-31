// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ready-made bars of strokes an Accompaniment offers, the bar a new one plays, and Ready-made bar, which writes one
//! over its bar.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::time::Time;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::labels;
use llamatron_strings::text::window::ActionTitle;
use llamatron_synthesis::constants::file_format::ChipDirection;
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;

use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format;
use crate::objects::choices::guitar::SingleNotes;
use crate::objects::generators::accompaniment::{played_ready_bar, ACCENTS, BAR, CELL};
use crate::objects::generators::guitar_presets::GuitarSetup;
use crate::objects::generators::GeneratorSettings;
use crate::objects::naming::name_order;
use crate::pages::own_editors::HeldSteps;

/// Ready-made bar, on an Accompaniment's bar editor: a choice of the ready-made bars by name, opened on the one its
/// bar plays where it plays one, the bar chosen written over its strokes, accents and cell as one undo step.
pub static READY_BAR: Operation = Operation::asks_once(
    ActionTitle::READY_MADE_BAR,
    ready_bar_prompt,
    Change::Edit(write_ready_bar),
);

/// The ready-made bars by name, the cursor on the one the edited bar plays, marked; else on the first, none marked.
fn ready_bar_prompt(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Edited(edited) = target else { return Ok(None) };
    let held = edited.editor().and_then(|editor| editor.held(&edited.rows, scope));
    let played = match held {
        Some(HeldSteps::Bar(bar)) => {
            let strokes: Vec<_> = bar.strokes.iter().map(|held| held.stroke).collect();
            let accents: Vec<bool> = bar.strokes.iter().map(|held| held.is_accented).collect();
            CELL.kind()
                .value_of(&bar.cell.value)
                .and_then(|cell| played_ready_bar(&strokes, &accents, cell))
        }
        _ => None,
    };
    let bars = bars_by_name();
    let current = bars.iter().position(|ready| Some(ready.shown) == played.map(|bar| bar.shown));
    let names = bars.iter().map(|ready| ready.shown);
    let dialog = Dialog::of_words(ActionTitle::READY_MADE_BAR, names);
    Ok(Some(match current {
        Some(at) => dialog.with_current(at),
        None => dialog,
    }))
}

/// The ready-made bar chosen written over the edited bar: its strokes, its accents and its cell.
fn write_ready_bar(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let chosen = match request.answers.as_slice() {
        [Answer::Word(shown)] => READY_BARS.iter().find(|ready| ready.shown == *shown),
        _ => None,
    };
    let (Some(ready), Some(rows)) = (chosen, request.target.rows()) else {
        return Ok(Outcome::default());
    };
    rows.write_data(scope, &BAR, Some(ready.strokes_data()))?;
    rows.write_data(scope, &ACCENTS, Some(ready.accents_data()))?;
    rows.write(scope, CELL.id(), CELL.kind().to_plain(&ready.cell).into_data())?;
    Ok(Outcome::default())
}

/// A ready-made bar, which is also a preset of the guitar's: its name, the settings that go with it as a preset, none
/// where the preset is the bar alone, its cell, its strokes and its accents.
#[derive(Clone, Copy, Debug)]
pub struct ReadyBar {
    pub shown: &'static str,
    pub setup: Option<GuitarSetup>,
    pub cell: Time,
    pub strokes: &'static [&'static str],
    pub accents: &'static [bool],
}

impl ReadyBar {
    /// Its strokes as an Accompaniment saves them.
    fn strokes_data(&self) -> Data {
        Data::List(self.strokes.iter().map(|stroke| Data::text(stroke)).collect())
    }

    /// Its accents as an Accompaniment saves them.
    fn accents_data(&self) -> Data {
        Data::List(self.accents.iter().map(|accent| Data::Bool(*accent)).collect())
    }

    /// Writes the bar over a guitar's.
    pub(crate) fn load(&self, guitar: &mut GeneratorSettings) -> Result<(), ValueError> {
        guitar.set(&BAR, Some(self.strokes_data()))?;
        guitar.set(&ACCENTS, Some(self.accents_data()))?;
        guitar.set(&CELL, Some(self.cell))
    }

    /// Whether its strokes, accents and cell are another's, as those of presets that share a bar are.
    pub(crate) fn has_same_bar(&self, other: &ReadyBar) -> bool {
        (self.strokes, self.accents, self.cell) == (other.strokes, other.accents, other.cell)
    }
}

/// The bars by name, each once, by the name of the first of the presets that share it.
fn bars_by_name() -> Vec<&'static ReadyBar> {
    let is_first = |(at, ready): &(usize, &ReadyBar)| {
        READY_BARS[..*at].iter().all(|earlier| !earlier.has_same_bar(ready))
    };
    let firsts = READY_BARS.iter().enumerate().filter(is_first);
    let mut bars: Vec<&ReadyBar> = firsts.map(|(_, ready)| ready).collect();
    bars.sort_by_key(|ready| name_order(ready.shown));
    bars
}

/// The setup of a preset whose strings ring.
const RINGING: GuitarSetup = GuitarSetup { let_ring: Some(true), ..GuitarSetup::DEFAULTS };
/// The setup of a strum in an open tuning, its strings ringing.
const OPEN_STRUM: GuitarSetup = GuitarSetup { spread: Some(14), ..RINGING };
/// The setup of a preset of power chords, struck nearly at once.
const POWER_CHORDS: GuitarSetup = GuitarSetup {
    single_notes: Some(SingleNotes::PowerChord),
    spread: Some(2),
    ..GuitarSetup::DEFAULTS
};
/// The setup of a preset of power chords with every string as loud.
const HEAVY: GuitarSetup = GuitarSetup { fade: Some(0), ..POWER_CHORDS };

/// The bar a new Accompaniment plays, and the one a bar left out of its settings takes.
pub const DEFAULT_READY_BAR: ReadyBar = ReadyBar {
    shown: labels::MSG_FOLK_STRUM_BAR,
    setup: Some(GuitarSetup::DEFAULTS),
    cell: Time::whole_notes(1, 8),
    strokes: &[
        ChipDirection::DOWN,
        file_format::StrokeWords::NOTHING,
        ChipDirection::DOWN,
        ChipDirection::UP,
        file_format::StrokeWords::NOTHING,
        ChipDirection::UP,
        ChipDirection::DOWN,
        ChipDirection::UP,
    ],
    accents: &[true, false, false, false, false, false, true, false],
};

/// The bar in which nothing is struck, whose preset plays the notes and the chords as they are written.
pub(crate) const AS_WRITTEN_BAR: ReadyBar = ReadyBar {
    shown: labels::MSG_AS_WRITTEN_BAR,
    setup: Some(GuitarSetup {
        has_chords_on: false,
        has_strokes_on: false,
        ..GuitarSetup::DEFAULTS
    }),
    cell: Time::whole_notes(1, 4),
    strokes: &[file_format::StrokeWords::NOTHING],
    accents: &[false],
};

/// Each ready-made bar of strokes an Accompaniment offers, by its name, with the settings that make it a preset. Where
/// presets share a bar, the bar has the name of the first of them.
pub static READY_BARS: &[ReadyBar] = &[
    AS_WRITTEN_BAR,
    DEFAULT_READY_BAR,
    ReadyBar {
        shown: labels::MSG_OPEN_G_STRUM,
        setup: Some(GuitarSetup { tuning: Some(OpenTuning::OpenG), ..OPEN_STRUM }),
        ..DEFAULT_READY_BAR
    },
    ReadyBar {
        shown: labels::MSG_OPEN_D_STRUM,
        setup: Some(GuitarSetup { tuning: Some(OpenTuning::OpenD), ..OPEN_STRUM }),
        ..DEFAULT_READY_BAR
    },
    ReadyBar {
        shown: labels::MSG_DADGAD_STRUM,
        setup: Some(GuitarSetup { tuning: Some(OpenTuning::Dadgad), ..OPEN_STRUM }),
        ..DEFAULT_READY_BAR
    },
    ReadyBar {
        shown: labels::MSG_PICK_THEN_STRUM_BAR,
        setup: Some(RINGING),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            ChipDirection::UP,
            file_format::StrokeWords::NOTHING,
            ChipDirection::UP,
            ChipDirection::DOWN,
            ChipDirection::UP,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            ChipDirection::UP,
            file_format::StrokeWords::NOTHING,
            ChipDirection::UP,
            ChipDirection::DOWN,
            ChipDirection::UP,
        ],
        accents: &[
            false, false, false, false, false, false, false, false, false, false, false, false,
            false, false, false, false, true, false, true, false, false, false, true, false, true,
            false, true, false, false, false, true, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_BOOM_CHICK_BAR,
        setup: Some(GuitarSetup::DEFAULTS),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::ALT_BASS,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[true, false, false, false, true, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_TRAVIS_PICK_BAR,
        setup: Some(RINGING),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::ALT_BASS,
            file_format::StrokeWords::STRING_1,
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::ALT_BASS,
            file_format::StrokeWords::STRING_2,
        ],
        accents: &[false, false, false, false, false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_CROSSPICK_BAR,
        setup: Some(RINGING),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
        ],
        accents: &[true, false, false, true, false, false, true, false],
    },
    ReadyBar {
        shown: labels::MSG_FOUR_TO_THE_BAR_BAR,
        setup: Some(GuitarSetup {
            position: Some(3),
            strings: Some(4),
            spread: Some(4),
            ..GuitarSetup::DEFAULTS
        }),
        cell: Time::whole_notes(1, 4),
        strokes: &[
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
        ],
        accents: &[false, true, false, true],
    },
    ReadyBar {
        shown: labels::MSG_BACKBEAT_BAR,
        setup: Some(GuitarSetup {
            position: Some(4),
            strings: Some(4),
            spread: Some(3),
            ..GuitarSetup::DEFAULTS
        }),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[false, false, true, false, false, false, true, false],
    },
    ReadyBar {
        shown: labels::MSG_BACKBEAT_EIGHTHS_BAR,
        setup: Some(POWER_CHORDS),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
        ],
        accents: &[false, false, true, false, false, false, true, false],
    },
    ReadyBar {
        shown: labels::MSG_SHUFFLE_BAR,
        setup: Some(GuitarSetup { strings: Some(4), spread: Some(4), ..GuitarSetup::DEFAULTS }),
        cell: Time::whole_notes(1, 12),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
        ],
        accents: &[
            false, false, false, true, false, false, false, false, false, true, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_SCRATCH_BAR,
        setup: Some(GuitarSetup {
            position: Some(6),
            strings: Some(4),
            spread: Some(2),
            ..GuitarSetup::DEFAULTS
        }),
        cell: Time::whole_notes(1, 16),
        strokes: &[
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
        ],
        accents: &[
            true, false, false, false, false, false, true, false, false, false, true, false, false,
            false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_ALL_DOWN_BAR,
        setup: Some(HEAVY),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
        ],
        accents: &[false, false, false, false, false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_ARENA_BAR,
        setup: Some(GuitarSetup { let_ring: Some(true), ..POWER_CHORDS }),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[true, false, false, false, false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_CHUG_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
        ],
        accents: &[false, false, true, false, false, false, true, false],
    },
    ReadyBar {
        shown: labels::MSG_GALLOP_BAR,
        setup: Some(HEAVY),
        cell: Time::whole_notes(1, 16),
        strokes: &[
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
        ],
        accents: &[
            true, false, false, false, true, false, false, false, true, false, false, false, true,
            false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_THRASH_BAR,
        setup: Some(HEAVY),
        cell: Time::whole_notes(1, 16),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
        ],
        accents: &[
            true, false, false, false, false, false, true, false, false, false, true, false, false,
            false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_TREMOLO_BAR,
        setup: Some(GuitarSetup { position: Some(5), ..GuitarSetup::DEFAULTS }),
        cell: Time::whole_notes(1, 16),
        strokes: &[
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_1,
        ],
        accents: &[
            true, false, false, false, true, false, false, false, true, false, false, false, true,
            false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_CHIME_BAR,
        setup: Some(RINGING),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::STRING_4,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
        ],
        accents: &[false, false, false, false, false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_ROLL_UP_BAR,
        setup: Some(RINGING),
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::STRING_4,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[false, false, false, false, false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_ROLL_DOWN_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_4,
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[false, false, false, false, false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_WHOLE_NOTES_BAR,
        setup: Some(GuitarSetup { tuning: Some(OpenTuning::DropD), let_ring: Some(true), ..HEAVY }),
        cell: Time::whole_notes(1, 4),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_OFFBEAT_STABS_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
        ],
        accents: &[false, false, false, false, false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_DISCO_BAR,
        setup: None,
        cell: Time::whole_notes(1, 16),
        strokes: &[
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::StrokeWords::STAB,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::StrokeWords::STAB,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::StrokeWords::STAB,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
        ],
        accents: &[
            false, false, true, false, false, false, false, true, false, false, true, false, false,
            false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_PEDAL_RIFF_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
        ],
        accents: &[true, false, false, true, false, false, true, false],
    },
    ReadyBar {
        shown: labels::MSG_FIVE_BEAT_BAR,
        setup: None,
        cell: Time::whole_notes(1, 16),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[
            false, false, false, false, false, false, false, false, false, false, false, false,
            false, false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_STRUM_AND_CLICK_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            file_format::TrackWords::MUTE,
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            file_format::TrackWords::MUTE,
        ],
        accents: &[true, false, false, false, true, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_SLOW_PICK_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_3,
        ],
        accents: &[false, false, false, false, false, false, false, false],
    },
    ReadyBar {
        shown: labels::MSG_FOUR_STOMPS_BAR,
        setup: None,
        cell: Time::whole_notes(1, 4),
        strokes: &[
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
        ],
        accents: &[true, false, true, false],
    },
    ReadyBar {
        shown: labels::MSG_POWER_GROOVE_BAR,
        setup: None,
        cell: Time::whole_notes(1, 16),
        strokes: &[
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
        ],
        accents: &[
            false, false, false, false, false, false, true, false, false, false, false, false,
            false, false, false, true, false, false, false, false, false, false, false, true,
            false, false, false, false, true, false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_HALF_NOTES_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_ANTICIPATED_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_3_3_2_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_ALTERNATING_EIGHTHS_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            ChipDirection::UP,
            ChipDirection::DOWN,
            ChipDirection::UP,
            ChipDirection::DOWN,
            ChipDirection::UP,
            ChipDirection::DOWN,
            ChipDirection::UP,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_BACKBEAT_WITH_PICKUP_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STAB,
            file_format::StrokeWords::STAB,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_OFFBEAT_UPSTROKES_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::NOTHING,
            ChipDirection::UP,
            file_format::StrokeWords::NOTHING,
            ChipDirection::UP,
            file_format::StrokeWords::NOTHING,
            ChipDirection::UP,
            file_format::StrokeWords::NOTHING,
            ChipDirection::UP,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_SPARSE_UPSTROKES_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::UP,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::NOTHING,
            ChipDirection::UP,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_ARPEGGIO_IN_QUARTERS_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_ARPEGGIO_IN_EIGHTHS_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::PatternRowWords::BASS,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_FULL_SCRATCH_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_SPARSE_SCRATCH_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            file_format::StrokeWords::NOTHING,
            file_format::TrackWords::MUTE,
            file_format::StrokeWords::NOTHING,
            file_format::TrackWords::MUTE,
            file_format::StrokeWords::NOTHING,
            file_format::TrackWords::MUTE,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_OFFBEAT_SCRATCH_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
            file_format::TrackWords::MUTE,
            ChipDirection::UP,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_PALM_MUTES_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
            file_format::TrackWords::MUTE,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_BLUES_RHYTHM_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
            ChipDirection::DOWN,
            file_format::TrackWords::MUTE,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_REVERSE_GALLOP_BAR,
        setup: None,
        cell: Time::whole_notes(1, 16),
        strokes: &[
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
            ChipDirection::DOWN,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::MUTED_BASS,
            file_format::StrokeWords::NOTHING,
        ],
        accents: &[
            true, false, false, false, true, false, false, false, true, false, false, false, true,
            false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_MUTED_EIGHTHS_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[file_format::StrokeWords::MUTED_BASS; 8],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_MUTED_TRIPLETS_BAR,
        setup: None,
        cell: Time::whole_notes(1, 12),
        strokes: &[file_format::StrokeWords::MUTED_BASS; 12],
        accents: &[true, false, false, true, false, false, true, false, false, true, false, false],
    },
    ReadyBar {
        shown: labels::MSG_TWO_BAR_MUTES_BAR,
        setup: None,
        cell: Time::whole_notes(1, 16),
        strokes: &[file_format::StrokeWords::MUTED_BASS; 32],
        accents: &[
            true, false, false, true, false, false, true, false, false, true, false, false, true,
            false, false, false, true, false, false, false, true, false, false, false, true, false,
            false, false, true, false, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_FOUR_BAR_MUTES_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[file_format::StrokeWords::MUTED_BASS; 32],
        accents: &[
            true, false, false, true, false, false, true, false, false, true, false, false, true,
            false, false, true, false, false, true, false, false, true, false, false, true, false,
            false, true, false, false, true, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_FIFTHS_AND_SIXTHS_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            file_format::StrokeWords::SIXTH,
            file_format::StrokeWords::SIXTH,
            ChipDirection::DOWN,
            ChipDirection::DOWN,
            file_format::StrokeWords::SIXTH,
            file_format::StrokeWords::SIXTH,
        ],
        accents: &[false; 8],
    },
    ReadyBar {
        shown: labels::MSG_TRIPLET_STRUM_BAR,
        setup: None,
        cell: Time::whole_notes(1, 12),
        strokes: &[ChipDirection::DOWN; 12],
        accents: &[
            false, false, false, true, false, false, false, false, false, true, false, false,
        ],
    },
    ReadyBar {
        shown: labels::MSG_SIX_STRING_ARPEGGIO_BAR,
        setup: None,
        cell: Time::whole_notes(1, 8),
        strokes: &[
            file_format::StrokeWords::STRING_6,
            file_format::StrokeWords::STRING_5,
            file_format::StrokeWords::STRING_4,
            file_format::StrokeWords::STRING_3,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_1,
            file_format::StrokeWords::STRING_2,
            file_format::StrokeWords::STRING_3,
        ],
        accents: &[false; 8],
    },
];
