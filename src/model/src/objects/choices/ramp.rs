// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ramps a clip's velocity and a scene's tempo take in and out, and the parts each is set by.

use llamatron_strings::labels;

use crate::file::constants::file_format;
use crate::objects::named_choice::NamedChoice;

/// Which end of a clip or scene a ramp works on: easing in or easing out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RampWay {
    In,
    Out,
}

impl NamedChoice for RampWay {
    fn every() -> &'static [RampWay] {
        &[RampWay::In, RampWay::Out]
    }

    fn word(self) -> &'static str {
        match self {
            RampWay::In => file_format::RampWay::IN,
            RampWay::Out => file_format::RampWay::OUT,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            RampWay::In => labels::MSG_RAMP_IN_HEADING,
            RampWay::Out => labels::MSG_RAMP_OUT_HEADING,
        }
    }
}

/// A part of a ramp: the percent it starts and ends at, and how long it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RampPart {
    Start,
    End,
    Over,
}

impl NamedChoice for RampPart {
    fn every() -> &'static [RampPart] {
        &[RampPart::Start, RampPart::End, RampPart::Over]
    }

    fn word(self) -> &'static str {
        match self {
            RampPart::Start => file_format::RampPart::START,
            RampPart::End => file_format::RampPart::END,
            RampPart::Over => file_format::RampPart::OVER,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            RampPart::Start => labels::MSG_START_RAMP_PART,
            RampPart::End => labels::MSG_END_RAMP_PART,
            RampPart::Over => labels::MSG_OVER_RAMP_PART,
        }
    }
}
