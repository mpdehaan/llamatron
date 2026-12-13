// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale's page: its notes, what uses it, and its notes on a keyboard.

use llamatron_session::document::Document;
use llamatron_session::drawing::scale_keyboard::scale_remarks;
use llamatron_strings::text::window::MSG_WINDOW_SCALE_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, drawn_page, UiBespokePage};

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Scales, describe };

fn describe(document: &Document, name: &str) -> Option<UiDetailsDescription> {
    let setlist = document.setlist();
    setlist.named_scale(name)?;
    let caption = named(MSG_WINDOW_SCALE_CAPTION, &[(fill::NAME, name.into())]);
    let stripe = UiPageStripe { color: UiPageColor::Scales, caption };
    Some(drawn_page(stripe, character_grid(&scale_remarks(setlist, name))))
}
