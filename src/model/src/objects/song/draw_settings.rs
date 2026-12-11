// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a draw, each declared once, in the file's order: the order it takes its slots in, its slots, the
//! lowest and highest value a slot may hold, and whether a step's condition draws again.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::kinds::whole_list::SlotListKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_strings::{errors, labels};

use crate::file::constants::file_format::{DrawWords, DRAW_DIRECTIONS};
use crate::objects::song::Draw;
use crate::schema::tables::limits::{
    MAX_DRAW_SLOTS, MAX_DRAW_VALUE, MIN_DRAW_SLOTS, MIN_DRAW_VALUE,
};

/// The order the draw takes its slots in, forward where it is left out.
pub static DIRECTION: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    DrawWords::DIRECTION,
    labels::MSG_DRAW_DIRECTION_LABEL,
    WordListKind::as_written(DRAW_DIRECTIONS),
)
.refused_with(errors::ERR_BAD_DRAW_DIRECTION);
/// The draw's slots, each a value or blank. A draw that leaves them out holds none.
pub static SLOTS: SettingDeclaration<SlotListKind> = SettingDeclaration::optional(
    DrawWords::SLOTS,
    labels::MSG_DRAW_SLOTS_LABEL,
    SlotListKind::counted(
        (MIN_DRAW_SLOTS as usize, MAX_DRAW_SLOTS as usize),
        MIN_DRAW_VALUE,
        MAX_DRAW_VALUE,
    ),
)
.refused_with(errors::ERR_BAD_DRAW_SLOTS);
/// The lowest value a slot may hold.
pub static LOWEST: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    DrawWords::VALUE_MIN,
    labels::MSG_DRAW_VALUE_MIN_LABEL,
    WholeKind::between(MIN_DRAW_VALUE, MAX_DRAW_VALUE),
)
.defaulting_to(MIN_DRAW_VALUE);
/// The highest value a slot may hold.
pub static HIGHEST: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    DrawWords::VALUE_MAX,
    labels::MSG_DRAW_VALUE_MAX_LABEL,
    WholeKind::between(MIN_DRAW_VALUE, MAX_DRAW_VALUE),
)
.defaulting_to(MAX_DRAW_VALUE);
/// Whether a step's condition draws again.
pub static CONDITIONS_REDRAW: SettingDeclaration<FlagKind> = SettingDeclaration::new(
    DrawWords::CONDITIONS_REDRAW,
    labels::MSG_DRAW_CONDITIONS_REDRAW_LABEL,
    FlagKind,
)
.refused_with(errors::ERR_DRAW_CONDITIONS_REDRAW_NOT_TRUE_OR_FALSE);

/// A draw's settings in the file's order, which is the order its page shows them in.
pub(crate) fn draw_layout() -> ObjectLayout<Draw> {
    ObjectLayout::filed(vec![
        ObjectSetting::of(&DIRECTION),
        ObjectSetting::of(&SLOTS),
        ObjectSetting::of(&LOWEST),
        ObjectSetting::of(&HIGHEST),
        ObjectSetting::of(&CONDITIONS_REDRAW),
    ])
}
