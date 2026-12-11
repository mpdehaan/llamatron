// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The shapes a Shapes generator draws, the parts each is set by, and a shape's keys.

use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_strings::{labels, marks};

use crate::file::constants::file_format;
use crate::file::constants::file_format::SHAPE_THENS;
use crate::kinds::checked::CheckedKind;
use crate::kinds::written_length::WrittenLengthKind;
use crate::objects::named_choice::NamedChoice;
use crate::schema::tables::settings::Check;

/// A shape a Shapes generator draws over a clip: how many notes play, how loud, how long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Density,
    Swell,
    Articulate,
}

impl NamedChoice for Shape {
    fn every() -> &'static [Shape] {
        &[Shape::Density, Shape::Swell, Shape::Articulate]
    }

    fn word(self) -> &'static str {
        match self {
            Shape::Density => file_format::ShapeWords::DENSITY,
            Shape::Swell => file_format::ShapeWords::SWELL,
            Shape::Articulate => file_format::ShapeWords::ARTICULATE,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            Shape::Density => labels::MSG_DENSITY_SHAPE,
            Shape::Swell => labels::MSG_SWELL_SHAPE,
            Shape::Articulate => labels::MSG_ARTICULATE_SHAPE,
        }
    }
}

impl Shape {
    /// The name the Arrange page's details give the shape by.
    pub fn details_name(self) -> &'static str {
        match self {
            Shape::Density => marks::MSG_DENSITY_SHAPE_DETAIL,
            Shape::Swell => marks::MSG_SWELL_SHAPE_DETAIL,
            Shape::Articulate => marks::MSG_ARTICULATE_SHAPE_DETAIL,
        }
    }
}

/// A part of a shape: where it starts and ends, how long it takes and what it does after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapePart {
    Start,
    End,
    Over,
    Then,
}

impl NamedChoice for ShapePart {
    fn every() -> &'static [ShapePart] {
        &[ShapePart::Start, ShapePart::End, ShapePart::Over, ShapePart::Then]
    }

    fn word(self) -> &'static str {
        match self {
            ShapePart::Start => file_format::RampPartWords::START,
            ShapePart::End => file_format::RampPartWords::END,
            ShapePart::Over => file_format::RampPartWords::OVER,
            ShapePart::Then => file_format::ShapePartWords::THEN,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            ShapePart::Start => labels::MSG_START_SHAPE_PART,
            ShapePart::End => labels::MSG_END_SHAPE_PART,
            ShapePart::Over => labels::MSG_OVER_SHAPE_PART,
            ShapePart::Then => labels::MSG_THEN_SHAPE_PART,
        }
    }
}

impl ShapePart {
    /// The label of the part's field, a template filled with the shape's name.
    pub fn field_label(self) -> &'static str {
        match self {
            ShapePart::Start => labels::MSG_START_SHAPE_FIELD,
            ShapePart::End => labels::MSG_END_SHAPE_FIELD,
            ShapePart::Over => labels::MSG_OVER_SHAPE_FIELD,
            ShapePart::Then => labels::MSG_THEN_SHAPE_FIELD,
        }
    }
}

/// A shape's four keys: the percent it starts and ends at, how long it takes as written, and what it does after.
pub struct ShapeSettings {
    pub start: SettingDeclaration<WholeKind>,
    pub end: SettingDeclaration<WholeKind>,
    pub over: SettingDeclaration<CheckedKind<WrittenLengthKind>>,
    pub then: SettingDeclaration<WordListKind>,
}

/// How many parts a shape is set by: its start, end, length and what it does after.
const PARTS_A_SHAPE: usize = 4;

impl ShapeSettings {
    /// A shape's keys, by its four file words and labels, its start and end held within a range of its own.
    pub(crate) const fn of(
        [start, end, over, then]: [(&'static str, &'static str); PARTS_A_SHAPE],
        percent: WholeKind,
    ) -> ShapeSettings {
        ShapeSettings {
            start: SettingDeclaration::optional(start.0, start.1, percent),
            end: SettingDeclaration::optional(end.0, end.1, percent),
            over: SettingDeclaration::optional(over.0, over.1, CheckedKind::by(Check::TimeLength)),
            then: SettingDeclaration::optional(
                then.0,
                then.1,
                WordListKind::as_written(SHAPE_THENS),
            ),
        }
    }

    /// The key of a part, by the file's word for it.
    pub fn id_of(&self, part: &str) -> Option<SettingId> {
        let parts = [
            (file_format::RampPartWords::START, self.start.id()),
            (file_format::RampPartWords::END, self.end.id()),
            (file_format::RampPartWords::OVER, self.over.id()),
            (file_format::ShapePartWords::THEN, self.then.id()),
        ];
        parts.into_iter().find(|(word, _)| *word == part).map(|(_, id)| id)
    }

    /// The shape's entries, in the file's order.
    pub fn entries<O: HasSettings, C>(&'static self) -> Vec<ObjectSetting<O, C>> {
        let start_and_end = [ObjectSetting::of(&self.start), ObjectSetting::of(&self.end)];
        let over_and_then = [ObjectSetting::of(&self.over), ObjectSetting::of(&self.then)];
        start_and_end.into_iter().chain(over_and_then).collect()
    }
}
