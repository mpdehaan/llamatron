// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mixers page: a tab for each of the song's submixers and one for its master, each with its Volume, its Character,
//! what plays into it and its effects.

#[cfg(test)]
mod tests;

use llamatron_session::document::sound_tabs::SoundPage;
use llamatron_synthesis::mixers::MixerPlace;

use crate::fields::field_page::{FieldPageContent, Node};
use crate::fields::tab_box::{FieldTab, TabBox};
use crate::keybindings::{KeyClass, MixersPage as Keys};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::set::instrument::sound_fields::sound_field_tab;
use crate::pages::set::instrument::wiring::Wiring;
use crate::prelude::*;
use crate::screen::themes::{self, Color};

#[derive(Clone)]
pub(crate) struct MixersPage;

impl MixersPage {
    fn tabs(app: &App) -> Vec<FieldTab> {
        MixerPlace::every().into_iter().map(|mixer| mixer_tab(app, mixer)).collect()
    }
}

/// A mixer's tab as the session places it.
fn mixer_tab(app: &App, mixer: MixerPlace) -> FieldTab {
    let page = SoundPage::of_mixer(&app.session.document, mixer);
    let tab = page.mixer_tab(&app.session.document);
    sound_field_tab(app, &page, &tab, &Wiring::of_mixer())
}

impl HasKeyClass for MixersPage {
    fn name(&self) -> &'static str {
        "MixersPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for MixersPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::MIXERS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::MIXERS)
    }
}

impl FieldPageContent for MixersPage {
    fn form(&self, app: &App) -> Vec<Node> {
        vec![Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs: MixersPage::tabs(app),
        })]
    }
}
