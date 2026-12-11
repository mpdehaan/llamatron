// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the song wizard's Composition tab shows for the wizard's line plans, the roles and endings of a plan's
//! lines, and the operations that make a line from another.

use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::chorus_methods::lines::Ending;
use llamatron_song_writing::chorus_methods::operations::Operation;
use llamatron_song_writing::chorus_methods::plans::{LinePlan, LineRole, LINE_PLAN_NAMES};
use llamatron_strings::utils::pairs::lookup;

use crate::prelude::*;

/// The name a person sees a line plan by.
pub(super) fn plan_name(plan: LinePlan) -> &'static str {
    lookup(LINE_PLAN_NAMES, &plan.word()).copied().unwrap_or_default()
}

pub(super) fn role_name(role: LineRole) -> &'static str {
    match role {
        LineRole::Hook => labels::MSG_WIZARD_ROLE_HOOK,
        LineRole::FromHook(_) => labels::MSG_WIZARD_ROLE_FROM_HOOK,
        LineRole::Answer => labels::MSG_WIZARD_ROLE_ANSWER,
        LineRole::AnswerAgain => labels::MSG_WIZARD_ROLE_ANSWER_AGAIN,
        LineRole::FromAnswer(_) => labels::MSG_WIZARD_ROLE_FROM_ANSWER,
        LineRole::Higher => labels::MSG_WIZARD_ROLE_HIGHER,
        LineRole::HigherAgain => labels::MSG_WIZARD_ROLE_HIGHER_AGAIN,
        LineRole::Build => labels::MSG_WIZARD_ROLE_BUILD,
        LineRole::FromBuild(_) => labels::MSG_WIZARD_ROLE_FROM_BUILD,
        LineRole::Chant => labels::MSG_WIZARD_ROLE_CHANT,
        LineRole::ChantTurned => labels::MSG_WIZARD_ROLE_CHANT_TURNED,
        LineRole::Closing => labels::MSG_WIZARD_ROLE_CLOSING,
    }
}

pub(super) fn operation_name(operation: Operation) -> &'static str {
    match operation {
        Operation::Exact => labels::MSG_WIZARD_OPERATION_EXACT,
        Operation::Sequence => labels::MSG_WIZARD_OPERATION_SEQUENCE,
        Operation::SequenceUp => labels::MSG_WIZARD_OPERATION_SEQUENCE_UP,
        Operation::StayPut => labels::MSG_WIZARD_OPERATION_STAY_PUT,
        Operation::SameRhythmNewNotes => labels::MSG_WIZARD_OPERATION_NEW_NOTES,
        Operation::HeadKeptNewTail => labels::MSG_WIZARD_OPERATION_NEW_TAIL,
        Operation::PeakLift => labels::MSG_WIZARD_OPERATION_PEAK_LIFT,
        Operation::CutShortAndRepeated => labels::MSG_WIZARD_OPERATION_CUT_SHORT,
        Operation::HeldLonger => labels::MSG_WIZARD_OPERATION_HELD_LONGER,
        Operation::OctaveUp => labels::MSG_WIZARD_OPERATION_OCTAVE_UP,
    }
}

pub(super) fn ending_name(ending: Ending) -> &'static str {
    match ending {
        Ending::Open => labels::MSG_WIZARD_ENDING_OPEN,
        Ending::Half => labels::MSG_WIZARD_ENDING_HALF,
        Ending::Closed => labels::MSG_WIZARD_ENDING_CLOSED,
    }
}
