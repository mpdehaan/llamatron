// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ramps a clip's velocity and a scene's tempo take in and out, the parts each is set by, and a ramp's keys.

use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format;

/// Which end of a clip or scene a ramp works on: easing in or easing out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RampWay {
    In,
    Out,
}

impl ClosedSet for RampWay {
    const ALL: &'static [RampWay] = &[RampWay::In, RampWay::Out];
    const WORDS: &'static [&'static str] =
        &[file_format::RampWayWords::IN, file_format::RampWayWords::OUT];
}

impl RampWay {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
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

impl ClosedSet for RampPart {
    const ALL: &'static [RampPart] = &[RampPart::Start, RampPart::End, RampPart::Over];
    const WORDS: &'static [&'static str] = &[
        file_format::RampPartWords::START,
        file_format::RampPartWords::END,
        file_format::RampPartWords::OVER,
    ];
}

impl RampPart {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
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

    /// The keys of its parts, in the file's order.
    pub fn ids(&self) -> Vec<SettingId> {
        vec![self.start.id(), self.end.id(), self.over.id()]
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
