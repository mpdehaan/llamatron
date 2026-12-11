// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shapes generator's settings, each declared once and reached through its declaration (`shapes.get(&SWELL_ACCENT)`):
//! three shapes, Density, Swell and Articulate, each a start and an end in percent, how long it takes and what it does
//! after, the Density and the Articulate under the scene's own declarations; and the Swell's accent. Its layout lists
//! them in its file's order, its page showing each shape under its heading.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_strings::generator_texts::shapes;
use llamatron_strings::{labels, marks};

use crate::file::constants::file_format::ShapeWords;
use crate::objects::choices::shape::ShapeSettings;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{GeneratorSettings, ENABLED, RESTART};
use crate::objects::scene::{ARTICULATE, DENSITY};
use crate::schema::tables::limits::{MAX_SWELL_ACCENT, MAX_VELOCITY_PERCENT, MIN_VELOCITY_PERCENT};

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
pub static SWELL_ACCENT: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    generators::SWELL_ACCENT,
    shapes::MSG_SWELL_ACCENT_LABEL,
    WholeKind::between(0, MAX_SWELL_ACCENT),
)
.shown_as(Format::plain().with_zero(Some(marks::MSG_NONE_SHOWN)));

/// A shape's declarations by its word, the Density and the Articulate the scene's; None for a word no shape has.
pub fn shape_settings(shape: &str) -> Option<&'static ShapeSettings> {
    match shape {
        ShapeWords::DENSITY => Some(&DENSITY),
        ShapeWords::SWELL => Some(&SWELL),
        ShapeWords::ARTICULATE => Some(&ARTICULATE),
        _ => None,
    }
}

/// A Shapes generator's settings in its file's order, each shape's parts and then the Swell's accent; its page showing
/// each shape under its heading, the accent after the Swell's parts, and its Restart after them all.
pub fn layout() -> ObjectLayout<GeneratorSettings> {
    let shown = [
        (labels::MSG_DENSITY_SHAPE, &DENSITY, None),
        (labels::MSG_SWELL_SHAPE, &SWELL, Some(SWELL_ACCENT.id())),
        (labels::MSG_ARTICULATE_SHAPE, &ARTICULATE, None),
    ];
    let mut entries = vec![ObjectSetting::of(&ENABLED)];
    let mut columns = Vec::new();
    for (heading, shape, accent) in shown {
        let parts = shape.entries();
        let ids: Vec<SettingId> = parts.iter().map(ObjectSetting::id).collect();
        columns.push((Some(heading), ids));
        columns.extend(accent.map(|accent| (None, vec![accent])));
        entries.extend(parts);
    }
    columns.push((None, vec![RESTART.id()]));
    entries.extend([ObjectSetting::of(&SWELL_ACCENT), ObjectSetting::of(&RESTART)]);
    ObjectLayout::filed(entries).tab(shapes::MSG_LABEL, columns)
}
