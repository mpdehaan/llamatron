// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern editor's two marks of the global MIDI Input (MIDI-1.2): what each shows as the global settings stand, and
//! the edit a click on each makes, the MIDI mark stepping Recording to its next way and the headphones turning Audition
//! notes on or off.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::labels;

use super::midi_input::{MidiRecording, AUDITION_NOTES, MIDI_RECORDING};
use super::GlobalSettings;
use crate::addresses::scope::EditScope;
use crate::commands::command::Command;
use crate::commands::operation::{Change, Operation, Request};
use crate::commands::outcome::Outcome;

/// How far a click steps Recording along its ways, after the last back to the first.
const NEXT_WAY: i64 = 1;

/// What a mark's button shows: an icon and a text after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonFace {
    pub icon: Icon,
    pub text: &'static str,
}

/// A mark the pattern editor shows of a global setting: the command a click on it gives, what it shows as the global
/// settings stand, and every text it can show, whose widest it takes the room of whatever it shows.
#[derive(Clone, Copy)]
pub struct GlobalMark {
    pub command: Command,
    pub face: fn(&GlobalSettings) -> ButtonFace,
    pub texts: fn() -> Vec<&'static str>,
}

/// The pattern editor's marks at its upper right, in order: the MIDI port with Recording's word, then the headphones.
pub static PATTERN_MARKS: [GlobalMark; 2] = [
    GlobalMark { command: Command::MidiRecording, face: recording_face, texts: recording_texts },
    GlobalMark { command: Command::AuditionNotes, face: audition_face, texts: audition_texts },
];

/// A click on the MIDI mark: Recording stepped to its next way, after Cursor back to Off.
pub static CYCLE_MIDI_RECORDING: Operation =
    Operation::immediate(labels::MSG_MIDI_RECORDING_LABEL, Change::Edit(cycle_recording));

/// A click on the headphones: Audition notes turned on or off.
pub static TOGGLE_AUDITION_NOTES: Operation =
    Operation::immediate(labels::MSG_AUDITION_NOTES_LABEL, Change::Edit(toggle_audition));

impl MidiRecording {
    /// The word the MIDI mark shows for the way.
    fn mark_word(self) -> &'static str {
        match self {
            MidiRecording::Off => labels::MSG_RECORDING_OFF_MARK,
            MidiRecording::StepRecording => labels::MSG_STEP_RECORDING_MARK,
            MidiRecording::ContinuousStepRecording => labels::MSG_CONTINUOUS_STEP_RECORDING_MARK,
            MidiRecording::Cursor => labels::MSG_CURSOR_RECORDING_MARK,
        }
    }
}

/// The MIDI mark: the port's picture and Recording's word.
fn recording_face(global: &GlobalSettings) -> ButtonFace {
    ButtonFace { icon: Icon::MidiPort, text: global.get(&MIDI_RECORDING).mark_word() }
}

/// Every word the MIDI mark can show, one for each of Recording's ways.
fn recording_texts() -> Vec<&'static str> {
    MidiRecording::ALL.iter().map(|way| way.mark_word()).collect()
}

/// The one text the headphones show.
fn audition_texts() -> Vec<&'static str> {
    vec![labels::MSG_AUDITION_MARK]
}

/// The headphones, slashed while Audition notes is off.
fn audition_face(global: &GlobalSettings) -> ButtonFace {
    let icon = if global.get(&AUDITION_NOTES) { Icon::Headphones } else { Icon::HeadphonesSlashed };
    ButtonFace { icon, text: labels::MSG_AUDITION_MARK }
}

fn cycle_recording(
    scope: &mut EditScope<'_>,
    _: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let next = scope.global.get(&MIDI_RECORDING).cycle(NEXT_WAY);
    scope.global.set(&MIDI_RECORDING, Some(next))?;
    Ok(Outcome::default())
}

fn toggle_audition(
    scope: &mut EditScope<'_>,
    _: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let is_on = scope.global.get(&AUDITION_NOTES);
    scope.global.set(&AUDITION_NOTES, Some(!is_on))?;
    Ok(Outcome::default())
}
