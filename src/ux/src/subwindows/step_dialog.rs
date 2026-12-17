// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drawn dialogs, a pattern's step's Chord dialog and Keyswitch dialog and an instrument's Keyswitch Map, each drawn
//! on the glass as the text UI draws it, its cursor marked, a fly-out laid over it where one is open, with OK and Cancel
//! at its foot; and the place of its drawing under the pointer.

use llamatron_document::Document;
use llamatron_drawing::drawn::{Drawing, DOTS_ACROSS};
use llamatron_drawing::pattern_grid::{frame, outline};
use llamatron_drawing::text::Text;
use llamatron_drawing::{Styles, SPACE};
use llamatron_model::pages::PATTERN_PAGE;
use llamatron_session::open_dialog::{DialogSpot, OpenDialog};

use crate::description::details::UiPageStripe;
use crate::description::drawing::UiDrawing;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiSubwindowStyle};
use crate::looks::bespoke::drawn_page;
use crate::subwindows::chord::chord_spot;
use crate::subwindows::confirmation::ok_cancel_buttons;
use crate::subwindows::keyswitch::keyswitch_spot;
use crate::subwindows::keyswitch_map::keyswitch_map_spot;
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// How far a fly-out stands right of its dialog's drawing, as the text UI places it.
pub const FLYOUT_SHIFT: usize = 2;
/// A fly-out's box sides, and the cells inside its box before its text.
pub const BOX_SIDES: usize = 2;
pub const BOX_INDENT: usize = 2;
/// A fly-out box's top edge, above its first line.
pub const BOX_TOP: usize = 1;
/// The column a fly-out's text starts at: past its shift, its left side and the cell inside it.
pub const FLYOUT_TEXT_COLUMN: usize = FLYOUT_SHIFT + (BOX_SIDES + BOX_INDENT) / 2;

/// A dialog's lines of a width drawn with a fly-out's lines laid over them from their top, shifted right as the text UI
/// shifts it, in a frame covering at least so many lines; the cells under the frame's lines left blank for them.
pub fn lay_flyout_over(
    mut lines: Vec<Text>,
    flyout: &[Text],
    width: usize,
    least_lines: usize,
) -> Drawing {
    let inner = width - FLYOUT_SHIFT - BOX_SIDES - BOX_INDENT;
    let mut content: Vec<Text> = flyout.to_vec();
    let shown =
        content.iter().rposition(|line| !line.text().trim().is_empty()).map_or(0, |last| last + 1);
    content.truncate(shown.max(least_lines - BOX_SIDES));
    content.resize(content.len().max(least_lines - BOX_SIDES), Text::default());
    let mut boxed = vec![Text::default()];
    for line in content {
        let mut framed = Text::plain(&SPACE.repeat(BOX_SIDES / 2 + BOX_INDENT / 2));
        framed.append_text(&line.slice_cells(inner));
        framed.append(&SPACE.repeat(inner.saturating_sub(line.cell_len())), Styles::PLAIN);
        boxed.push(framed);
    }
    boxed.push(Text::default());
    if lines.len() < boxed.len() {
        lines.resize(boxed.len(), Text::default());
    }
    let last_line = boxed.len() - 1;
    for (line, framed) in lines.iter_mut().zip(boxed) {
        let mut laid = line.slice(0, FLYOUT_SHIFT);
        laid.append(&SPACE.repeat(FLYOUT_SHIFT.saturating_sub(laid.cell_len())), Styles::PLAIN);
        laid.append_text(&framed);
        *line = laid;
    }
    let mut drawing = Drawing::from_lines(&lines);
    drawing.primitives.push(frame((FLYOUT_SHIFT, width - 1), (0, to_u32(last_line))));
    drawing
}

/// A count as the drawing's dots and lines count, the largest where it is larger.
fn to_u32(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// Where a dialog's cursor is drawn: its line, its first column and its width.
pub struct UiDrawnCursor {
    pub line: usize,
    pub column: usize,
    pub width: usize,
}

/// A dialog of a title holding a drawing in the color of a pattern's page, its target, the cursor's outline around
/// where it is drawn on it, as on the pattern's grids, and OK and Cancel under it.
pub fn drawing_dialog(
    title: &str,
    mut drawing: Drawing,
    target: UiTargetId,
    cursor: Option<&UiDrawnCursor>,
) -> UiSubwindowDescription {
    let dots = |column: usize| to_u32(column) * DOTS_ACROSS;
    drawing.primitives.extend(cursor.map(|cursor| {
        outline((dots(cursor.column), dots(cursor.column + cursor.width)), to_u32(cursor.line))
    }));
    drawing.widen_to_shapes();
    let grid = UiDrawing { target: Some(target), drawing };
    let color = PATTERN_PAGE.stripe(None).group;
    let stripe = UiPageStripe { color, caption: String::new() };
    let mut page = drawn_page(stripe, grid);
    page.cursor = Some(target);
    UiSubwindowDescription::dialog(
        title,
        UiSubwindowStyle::Plain,
        UiPageDescription::Details(Box::new(page)),
        ok_cancel_buttons(),
    )
}

/// The place of a pattern's step dialog under the pointer, on its drawing: a row of the Chord dialog or of its fly-out,
/// a slot of the Keyswitch dialog, the Keyswitch Map's place, else the drawing; none off its drawing. The second click of
/// a double click lands on the drawing alone, so that a double click flips a tension or a slot once (2554), except on
/// the Keyswitch Map, where it opens the cell its first click stood on.
pub fn step_dialog_spot(
    dialog: &OpenDialog,
    document: &Document,
    press: &UiPointerPress,
) -> Option<DialogSpot> {
    let range = match dialog {
        OpenDialog::Chord(_) => UiTargetRange::ChordDrawing,
        OpenDialog::Keyswitch(_) | OpenDialog::KeyswitchMap(_) => UiTargetRange::KeyswitchDrawing,
        OpenDialog::Help(_) | OpenDialog::Notice(_) | OpenDialog::Settings(_) => return None,
    };
    if press.target != UiTargetId(range.first()) {
        return None;
    }
    let single = press.cell.filter(|_| press.clicks == UiClickCount::Single);
    let spot = match (dialog, single) {
        (OpenDialog::KeyswitchMap(map), _) => keyswitch_map_spot(map, document, press),
        (OpenDialog::Chord(chord), Some(cell)) => chord_spot(chord, cell),
        (OpenDialog::Keyswitch(_), Some(cell)) => keyswitch_spot(cell),
        _ => None,
    };
    Some(spot.unwrap_or(DialogSpot::Drawing))
}
