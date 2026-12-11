// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ramps a clip's velocity and a scene's tempo take in and out, the parts each is set by, and a ramp's keys.

use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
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
            RampWay::In => file_format::RampWayWords::IN,
            RampWay::Out => file_format::RampWayWords::OUT,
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
            RampPart::Start => file_format::RampPartWords::START,
            RampPart::End => file_format::RampPartWords::END,
            RampPart::Over => file_format::RampPartWords::OVER,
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

/// A ramp's three keys: the percent it starts and ends at, of a kind of its own, and the bars it takes.
pub struct RampSettings<K: ValueKind> {
    pub start: SettingDeclaration<K>,
    pub end: SettingDeclaration<K>,
    pub over: SettingDeclaration<WholeKind>,
}

impl<K: ValueKind> RampSettings<K> {
    /// The key of a part, by the file's word for it.
    pub fn id_of(&self, part: &str) -> Option<SettingId> {
        let parts = [
            (file_format::RampPartWords::START, self.start.id()),
            (file_format::RampPartWords::END, self.end.id()),
            (file_format::RampPartWords::OVER, self.over.id()),
        ];
        parts.into_iter().find(|(word, _)| *word == part).map(|(_, id)| id)
    }

    /// The ramp's entries, in the file's order.
    pub fn entries<O: HasSettings, C>(&'static self) -> Vec<ObjectSetting<O, C>> {
        vec![
            ObjectSetting::of(&self.start),
            ObjectSetting::of(&self.end),
            ObjectSetting::of(&self.over),
        ]
    }
}
