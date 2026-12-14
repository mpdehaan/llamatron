// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The shapes a Shapes generator draws, the parts each is set by, and a shape's keys.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks};

use crate::file::constants::file_format;
use crate::file::constants::file_format::ShapeThenWords;
use crate::kinds::checked::CheckedKind;
use crate::schema::validation::check_time_length;
use crate::values::written_length::WrittenLength;

/// A shape a Shapes generator draws over a clip: how many notes play, how loud, how long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Density,
    Swell,
    Articulate,
}

impl ClosedSet for Shape {
    const ALL: &'static [Shape] = &[Shape::Density, Shape::Swell, Shape::Articulate];
    const WORDS: &'static [&'static str] = &[
        file_format::ShapeWords::DENSITY,
        file_format::ShapeWords::SWELL,
        file_format::ShapeWords::ARTICULATE,
    ];
}

impl Shape {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
        match self {
            Shape::Density => labels::MSG_DENSITY_SHAPE,
            Shape::Swell => labels::MSG_SWELL_SHAPE,
            Shape::Articulate => labels::MSG_ARTICULATE_SHAPE,
        }
    }

    /// The name the Arrange page's details give the shape by.
    pub fn details_name(self) -> &'static str {
        match self {
            Shape::Density => marks::MSG_DENSITY_SHAPE_DETAIL,
            Shape::Swell => marks::MSG_SWELL_SHAPE_DETAIL,
            Shape::Articulate => marks::MSG_ARTICULATE_SHAPE_DETAIL,
        }
    }
}

/// What a shape does once it has run its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeThen {
    /// Stays at its end.
    Hold,
    /// Starts again from its start.
    Repeat,
    /// Runs back to its start, then forth again.
    Bounce,
}

impl ClosedSet for ShapeThen {
    const ALL: &'static [ShapeThen] = &[ShapeThen::Hold, ShapeThen::Repeat, ShapeThen::Bounce];
    const WORDS: &'static [&'static str] =
        &[ShapeThenWords::HOLD, ShapeThenWords::REPEAT, ShapeThenWords::BOUNCE];
}

/// A shape's four keys: the percent it starts and ends at, how long it takes as written, and what it does after.
pub struct ShapeSettings {
    pub start: Setting<WholeKind>,
    pub end: Setting<WholeKind>,
    pub over: Setting<CheckedKind<WrittenLength>>,
    pub then: Setting<ChoiceKind<ShapeThen>>,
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
            start: shape_percent(start, percent).short(labels::MSG_START_SHAPE_PART),
            end: shape_percent(end, percent).short(labels::MSG_END_SHAPE_PART),
            over: Setting::optional(over.0, over.1, CheckedKind::by(check_time_length))
                .short(labels::MSG_OVER_SHAPE_PART)
                .drawn(ControlKind::Chosen),
            then: Setting::new(then.0, then.1, ChoiceKind::as_written())
                .short(labels::MSG_THEN_SHAPE_PART),
        }
    }

    /// The keys of its parts, in the file's order.
    pub(crate) fn ids(&self) -> Vec<SettingId> {
        vec![self.start.id(), self.end.id(), self.over.id(), self.then.id()]
    }
}

/// A shape's start or end, in percent, stepped from where it leaves the music as it is.
const fn shape_percent(
    (name, label): (&'static str, &'static str),
    percent: WholeKind,
) -> Setting<WholeKind> {
    Setting::optional(name, label, percent)
        .with_unset_value(UNCHANGED_PERCENT)
        .formatted_as(Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT))
}
