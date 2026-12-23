// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ready-made bars of strokes an Accompaniment offers, the bar a new one plays, and Ready-made bar, which writes one
//! over its bar.

use llamatron_core::data::Data;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::labels;
use llamatron_strings::text::window::ActionTitle;
use llamatron_synthesis::constants::file_format::ChipDirection;

use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, ChoiceRow, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::file::constants::file_format;
use crate::objects::generators::accompaniment::{played_ready_bar, ACCENTS, BAR, CELL};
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
            played_ready_bar(&strokes, &accents, &bar.cell)
        }
        _ => None,
    };
    let current =
        READY_BARS.iter().position(|ready| Some(ready.shown) == played.map(|bar| bar.shown));
    let rows = READY_BARS
        .iter()
        .map(|ready| ChoiceRow::new(vec![ready.shown.to_string()], Answer::Word(ready.shown)));
    let dialog = Dialog::choice(ActionTitle::READY_MADE_BAR, rows.collect());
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
    let strokes = ready.strokes.iter().map(|stroke| Data::text(stroke)).collect();
    let accents = ready.accents.iter().map(|accent| Data::Bool(*accent)).collect();
    rows.write_data(scope, &BAR, Some(Data::List(strokes)))?;
    rows.write_data(scope, &ACCENTS, Some(Data::List(accents)))?;
    rows.write(scope, CELL.id(), Some(Data::text(ready.cell)))?;
    Ok(Outcome::default())
}

/// A ready-made bar: its name, its cell, its strokes and its accents.
#[derive(Clone, Copy, Debug)]
pub struct ReadyBar {
    pub shown: &'static str,
    pub cell: &'static str,
    pub strokes: &'static [&'static str],
    pub accents: &'static [bool],
}

/// The bar a new Accompaniment plays, and the one a bar left out of its settings takes.
pub const DEFAULT_READY_BAR: ReadyBar = ReadyBar {
    shown: labels::MSG_FOLK_STRUM_BAR,
    cell: "1/8",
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

/// Each ready-made bar of strokes an Accompaniment offers, by its name: its cell, its strokes and its accents.
pub static READY_BARS: &[ReadyBar] = &[
    DEFAULT_READY_BAR,
    ReadyBar {
        shown: labels::MSG_BOOM_CHICK_BAR,
        cell: "1/8",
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
        cell: "1/8",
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
        cell: "1/8",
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
        cell: "1/4",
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
        cell: "1/8",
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
        cell: "1/8",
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
        cell: "1/12",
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
        cell: "1/16",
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
        cell: "1/8",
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
        cell: "1/8",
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
        cell: "1/8",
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
        cell: "1/16",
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
        cell: "1/16",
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
        cell: "1/16",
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
        cell: "1/8",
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
        cell: "1/8",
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
        cell: "1/8",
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
        cell: "1/4",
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
        cell: "1/8",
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
        cell: "1/16",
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
        cell: "1/8",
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
        cell: "1/16",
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
        cell: "1/8",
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
        cell: "1/8",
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
        cell: "1/4",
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
        cell: "1/16",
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
];
