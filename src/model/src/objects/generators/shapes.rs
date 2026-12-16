// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shapes generator's settings, each declared once and reached through its declaration (`shapes.get(&SWELL_ACCENT)`):
//! three shapes, Density, Swell and Articulate, each a start and an end in percent, how long it takes and what it does
//! after, the Density and the Articulate under the scene's own declarations; and the Swell's accent. Its layout lists
//! them in its file's order, its page showing each shape under its heading.

use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::visibility::UnsetText;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{labels, marks};

use crate::constants::tabs;
use crate::objects::choices::shape::{Shape, ShapeSettings};
use crate::objects::choices::time_lengths::bar_choices;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, GeneratorSettings, GeneratorSettingsContext, RESTART,
};
use crate::objects::scene::{ARTICULATE, DENSITY};
use crate::values::note::{MAX_VELOCITY_PERCENT, MIN_VELOCITY_PERCENT};
use crate::values::written_length::WrittenLength;

/// The most a swell adds on an accent.
const MAX_SWELL_ACCENT: i64 = 50;

pub const MSG_LABEL: &str = "Shapes";
pub const MSG_CAPTION_WORD: &str = "shapes";
pub const MSG_CHANGED_WORD: &str = "Shapes";
pub const MSG_SWELL_ACCENT_LABEL: &str = "Swell accent";

/// The Swell: how loud the notes play, from its start to its end in percent of their velocity.
pub static SWELL: ShapeSettings = ShapeSettings::of(
    [
        (generators::SWELL_START, labels::MSG_SWELL_START_LABEL),
        (generators::SWELL_END, labels::MSG_SWELL_END_LABEL),
        (generators::SWELL_OVER, labels::MSG_SWELL_OVER_LABEL),
        (generators::SWELL_THEN, labels::MSG_SWELL_THEN_LABEL),
    ],
    WholeKind::between(MIN_VELOCITY_PERCENT, MAX_VELOCITY_PERCENT),
);
/// How much louder the Swell plays an accented step; none where left out, and none shown at zero.
pub static SWELL_ACCENT: Setting<WholeKind> = Setting::new(
    generators::SWELL_ACCENT,
    MSG_SWELL_ACCENT_LABEL,
    WholeKind::between(0, MAX_SWELL_ACCENT),
)
.formatted_as(Format::plain().with_zero(Some(marks::MSG_NONE_SHOWN)));

/// Each shape's declarations, in the order of the shapes, the Density and the Articulate the scene's.
static SHAPE_SETTINGS: [&ShapeSettings; 3] = [&DENSITY, &SWELL, &ARTICULATE];

/// A shape's declarations by its word; None for a word no shape has.
pub fn shape_settings(shape: &str) -> Option<&'static ShapeSettings> {
    Shape::from_word(shape).map(|shape| SHAPE_SETTINGS[shape as usize])
}

/// The entries of the shape of a place among the shapes, in the file's order: its start and end showing none while left
/// out, and its length chosen among the lengths in bars and the one it holds.
pub(crate) fn shape_entries<O: HasSettings, C, const SHAPE: usize>() -> Vec<ObjectSetting<O, C>> {
    let shape = SHAPE_SETTINGS[SHAPE];
    let none: UnsetText<O, C> = |_, _| Some(marks::MSG_NONE_SHOWN.to_string());
    vec![
        ObjectSetting::of(&shape.start).unset_label(none),
        ObjectSetting::of(&shape.end).unset_label(none),
        ObjectSetting::of(&shape.over)
            .offering(|object: &O, _: &C| {
                let held = object.own(&SHAPE_SETTINGS[SHAPE].over);
                bar_choices(held.as_ref().map(WrittenLength::as_written))
            })
            .none_labeled(labels::MSG_WHOLE_SPAN),
        ObjectSetting::of(&shape.then),
    ]
}

/// A Shapes generator's settings in its file's order, each shape's parts and then the Swell's accent; its page showing
/// each shape under its heading, the accent after the Swell's parts, and its Restart after them all.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let shown = [
        (Shape::Density, shape_entries::<_, _, { Shape::Density as usize }>(), None),
        (Shape::Swell, shape_entries::<_, _, { Shape::Swell as usize }>(), Some(SWELL_ACCENT.id())),
        (Shape::Articulate, shape_entries::<_, _, { Shape::Articulate as usize }>(), None),
    ];
    let mut entries = vec![enabled_entry()];
    let mut columns = Vec::new();
    for (shape, parts, accent) in shown {
        let ids: Vec<SettingId> = parts.iter().map(ObjectSetting::id).collect();
        columns.push((Some(shape.shown_name()), ids));
        columns.extend(accent.map(|accent| (None, vec![accent])));
        entries.extend(parts);
    }
    columns.push((None, vec![RESTART.id()]));
    entries.extend([ObjectSetting::of(&SWELL_ACCENT), ObjectSetting::of(&RESTART)]);
    ObjectLayout::filed(entries).tab(tabs::SHAPES_GENERATOR, columns)
}
