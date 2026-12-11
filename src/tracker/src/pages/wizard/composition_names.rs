// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the song wizard's Composition tab shows for the wizard's writers, line plans, threads, the roles and
//! endings of a plan's lines, the operations that make a line from another, and the pre-chorus's plans.

use llamatron_song_writing::chorus_methods::lines::Ending;
use llamatron_song_writing::chorus_methods::operations::Operation;
use llamatron_song_writing::chorus_methods::plans::{LinePlan, LineRole};
use llamatron_song_writing::chorus_methods::ChorusWriter;
use llamatron_song_writing::pre_chorus_tune::PreChorusPlan;
use llamatron_song_writing::verse_tune::HookBorrowing;

use crate::prelude::*;

/// The writers, in the order a person is offered them.
pub(super) const WRITERS: [ChorusWriter; 3] =
    [ChorusWriter::StockFigures, ChorusWriter::Expectation, ChorusWriter::StockHookExpectedRest];

/// The threads a verse may borrow from the hook, in the order a person is offered them.
pub(super) const THREADS: [HookBorrowing; 4] = [
    HookBorrowing::Nothing,
    HookBorrowing::RhythmEcho,
    HookBorrowing::OppositeShape,
    HookBorrowing::SameFigureThinner,
];

pub(super) fn writer_name(writer: ChorusWriter) -> &'static str {
    match writer {
        ChorusWriter::StockFigures => labels::MSG_WIZARD_WRITER_STOCK_FIGURES,
        ChorusWriter::Expectation => labels::MSG_WIZARD_WRITER_EXPECTATION,
        ChorusWriter::StockHookExpectedRest => labels::MSG_WIZARD_WRITER_MIXED,
    }
}

pub(super) fn plan_name(plan: LinePlan) -> &'static str {
    match plan {
        LinePlan::StatementRestatementDepartureReturn => labels::MSG_WIZARD_PLAN_OUT_AND_BACK,
        LinePlan::HookEveryLine => labels::MSG_WIZARD_PLAN_HOOK_EVERY_LINE,
        LinePlan::ThreeHooksAndATail => labels::MSG_WIZARD_PLAN_THREE_HOOKS,
        LinePlan::QuestionAndAnswerTwice => labels::MSG_WIZARD_PLAN_ASK_AND_ANSWER,
        LinePlan::HookAnswerHookClose => labels::MSG_WIZARD_PLAN_HOOK_AND_ANSWER,
        LinePlan::TwoPairs | LinePlan::VerseTwoPairs => labels::MSG_WIZARD_PLAN_TWO_PAIRS,
        LinePlan::BuildToTheHook => labels::MSG_WIZARD_PLAN_BUILD_TO_HOOK,
        LinePlan::Chant => labels::MSG_WIZARD_PLAN_CHANT,
        LinePlan::VerseWithRefrain => labels::MSG_WIZARD_PLAN_ENDS_ON_REFRAIN,
        LinePlan::LineRefrainLineRefrain => labels::MSG_WIZARD_PLAN_REFRAIN_TWICE,
        LinePlan::VerseLineAndAnswer => labels::MSG_WIZARD_PLAN_LINE_AND_ANSWER,
        LinePlan::VerseOneLineTurning => labels::MSG_WIZARD_PLAN_ONE_LINE_TURNS,
    }
}

pub(super) fn pre_chorus_plan_name(plan: PreChorusPlan) -> &'static str {
    match plan {
        PreChorusPlan::ShortShortLong => labels::MSG_WIZARD_PLAN_CELL_CELL_RUN,
        PreChorusPlan::ClimbingSteps => labels::MSG_WIZARD_PLAN_CLIMBING_STEPS,
        PreChorusPlan::LongRisingNotes => labels::MSG_WIZARD_PLAN_LONG_NOTES_RISE,
        PreChorusPlan::OneNoteTightening => labels::MSG_WIZARD_PLAN_ONE_NOTE_BUILDS,
        PreChorusPlan::LineAndLineRaised => labels::MSG_WIZARD_PLAN_LINE_RAISED,
    }
}

pub(super) fn thread_name(thread: HookBorrowing) -> &'static str {
    match thread {
        HookBorrowing::Nothing => labels::MSG_WIZARD_THREAD_NONE,
        HookBorrowing::RhythmEcho => labels::MSG_WIZARD_THREAD_RHYTHM_ECHO,
        HookBorrowing::OppositeShape => labels::MSG_WIZARD_THREAD_OPPOSITE_SHAPE,
        HookBorrowing::SameFigureThinner => labels::MSG_WIZARD_THREAD_FIGURE_THINNER,
    }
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
