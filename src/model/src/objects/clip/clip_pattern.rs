// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An entry of a clip's list of patterns: a pattern, and how many times in a row it plays there.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, Wording};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::{errors, labels};

use crate::file::constants::file_format::ClipPatternWords;
use crate::kinds::checked::CheckedKind;
use crate::objects::clip::settings::{check_pattern_name, check_patterns};

/// How many times in a row an entry plays its pattern where it names no count.
const DEFAULT_COUNT: i64 = 1;
pub const MAX_COUNT: i64 = 99;

pub static PATTERN: Setting<CheckedKind<String>> = Setting::optional(
    ClipPatternWords::PATTERN,
    labels::PageName::PATTERN,
    CheckedKind::by(check_pattern_name),
);
pub static COUNT: Setting<WholeKind> = Setting::new(
    ClipPatternWords::COUNT,
    labels::MSG_COUNT_LABEL,
    WholeKind::between(DEFAULT_COUNT, MAX_COUNT),
)
.defaulting_to(DEFAULT_COUNT)
.error_text(errors::ERR_BAD_PATTERN_COUNT);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipPattern {
    settings: Settings,
}

impl ClipPattern {
    /// An entry that plays a pattern once.
    pub fn new(pattern: &str) -> Result<ClipPattern, ValueError> {
        let mut entry = ClipPattern::default();
        entry.set(&PATTERN, Some(pattern.to_string()))?;
        Ok(entry)
    }
}

impl HasSettings for ClipPattern {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ClipPattern {
    fn of(settings: Settings) -> ClipPattern {
        ClipPattern { settings }
    }

    fn layout() -> ObjectLayout<ClipPattern> {
        ObjectLayout::filed(vec![ObjectSetting::of(&PATTERN), ObjectSetting::of(&COUNT)])
    }
}

/// The entries of a clip's list, in order.
#[derive(Clone, Copy, Debug)]
pub struct ClipPatternsKind;

impl ValueKind for ClipPatternsKind {
    type Value = Vec<ClipPattern>;
    type Default = ();

    fn default_value(&self, _default: ()) -> Vec<ClipPattern> {
        self.kind_default()
    }

    fn kind_default(&self) -> Vec<ClipPattern> {
        Vec::new()
    }

    /// A list with a count past its limits is refused, its nearest the list with that count at the limit it passed.
    fn taken(
        &self,
        _wording: &Wording,
        data: &Data,
    ) -> Result<Vec<ClipPattern>, NearestValueError> {
        check_patterns(data, None)?;
        let entries: Vec<ClipPattern> = data.items().iter().map(ClipPattern::from_data).collect();
        let mut counts = entries.iter().filter_map(|entry| entry.settings.written(&COUNT));
        let refused = counts.find_map(|count| COUNT.taken(count).err());
        match refused {
            None => Ok(entries),
            Some(refused) => {
                Err(NearestValueError { nearest: Some(self.written(&entries)), ..refused })
            }
        }
    }

    fn written(&self, value: &Vec<ClipPattern>) -> Data {
        Data::List(value.iter().map(|entry| entry.to_data()).collect())
    }

    fn to_plain(&self, _value: &Vec<ClipPattern>) -> PlainValue {
        PlainValue::Nothing
    }

    fn value_of(&self, _plain: &PlainValue) -> Option<Vec<ClipPattern>> {
        None
    }

    fn offered(&self) -> KindValues {
        KindValues::Text
    }

    fn control(&self) -> ControlKind {
        ControlKind::OwnEditor
    }
}
