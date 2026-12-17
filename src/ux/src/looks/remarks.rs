// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Remarks, the lines a settings dialog or a settings tab shows beside its settings, drawn.

use llamatron_drawing::drawn::Role;
use llamatron_drawing::text::Text;
use llamatron_drawing::theme::style_of;
use llamatron_drawing::{wrapped, Styles};
use llamatron_model::commands::settings_dialog::{Remark, RemarkWeight};

use crate::description::drawing::UiDrawing;

/// The cells a remark's lines are broken at.
const REMARK_WIDTH: usize = 64;

/// Some remarks drawn, each broken into lines at the remarks' width, a detail dim.
pub(crate) fn remarks_grid(remarks: &[Remark]) -> UiDrawing {
    let lines: Vec<Text> = remarks
        .iter()
        .flat_map(|remark| {
            let style = match remark.weight {
                RemarkWeight::Main => Styles::PLAIN,
                RemarkWeight::Detail => style_of(Role::Remark),
            };
            wrapped(&remark.text, REMARK_WIDTH)
                .into_iter()
                .map(move |line| Text::styled(&line.text(), style))
        })
        .collect();
    UiDrawing::from_lines(&lines)
}

/// A settings tab's remarks drawn, each a main line; none for a tab without remarks.
pub(crate) fn tab_remarks(remarks: &[&str]) -> Option<UiDrawing> {
    let main = |text: &&str| Remark::new(text.to_string(), RemarkWeight::Main);
    (!remarks.is_empty()).then(|| remarks_grid(&remarks.iter().map(main).collect::<Vec<_>>()))
}
