// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How Speech is drawn: by the robot of the voice that speaks, since a wave shows neither its words nor its voice.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject as _;

use super::settings::{SpeechMode, SpeechOscillators, SpeechVoice};
use super::{MODE, VOICE};
use crate::pictures::portrait::Portrait;
use crate::pictures::PicturePlan;

pub(super) const PLAN: PicturePlan = PicturePlan::Portrait(speaking_robot);

/// The robot of the voice that speaks: the toy's own, or that of the Computer's Voice.
fn speaking_robot(part: &Data) -> Portrait {
    let speech = SpeechOscillators::from_data(part);
    match (speech.get(&MODE), speech.get(&VOICE)) {
        (SpeechMode::Toy, _) => Portrait::WindUpRobot,
        (SpeechMode::Computer, SpeechVoice::Plain) => Portrait::TalkingComputer,
        (SpeechMode::Computer, SpeechVoice::Robot1) => Portrait::RobotWithAntenna,
    }
}
