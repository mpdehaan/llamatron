// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's tabs, which its choices are placed on, each named once.

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::labels;

pub(crate) const GENRE_TAB: TabName =
    TabName::new("wizard_genre", labels::MSG_WIZARD_GENRE_TAB).with_icon(Icon::Music);
pub(crate) const FORM_TAB: TabName =
    TabName::new("wizard_form", labels::MSG_WIZARD_FORM_TAB).with_icon(Icon::Layers);
pub(crate) const BAND_TAB: TabName =
    TabName::new("wizard_band", labels::MSG_WIZARD_BAND_TAB).with_icon(Icon::Guitar);
pub(crate) const COMPOSITION_TAB: TabName =
    TabName::new("wizard_composition", labels::MSG_WIZARD_COMPOSITION_TAB)
        .with_icon(Icon::Keyboard);
pub(crate) const APPLY_TAB: TabName =
    TabName::new("wizard_apply", labels::MSG_WIZARD_APPLY_TAB).with_icon(Icon::Wand);
