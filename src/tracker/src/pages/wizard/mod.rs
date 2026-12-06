// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song wizard's page, which makes a new song from a few choices and the subgenre's presets. Nothing in the set
//! changes until Apply.

mod apply_tab;
mod choices;
mod composition_tab;
mod genre_tab;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::fill;
use llamatron_strings::{labels, messages, named};

use self::apply_tab::{apply_tab, ApplyView};
use self::choices::WizardChoices;
use self::composition_tab::composition_tab;
use self::genre_tab::{genre_tab, GenreView};
use crate::dialogs::rename::{ask_new_name, SongRename};
use crate::fields::field_page::{FieldPage, Form, Node};
use crate::fields::tab_box::TabBox;
use crate::keybindings::{KeyClass, WizardPage as Keys};
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named};
use crate::screen::themes::{self, Color};

/// The choices, shared by the page and the fields that change them.
type SharedChoices = Rc<RefCell<WizardChoices>>;

/// The song wizard's page: a tab box of Genre, Composition and Apply over the choices it keeps.
pub struct SongWizard {
    choices: SharedChoices,
}

impl SongWizard {
    fn starting_in(app: &App) -> SongWizard {
        let choices = WizardChoices::starting_in(app.document.setlist());
        SongWizard {
            choices: Rc::new(RefCell::new(choices)),
        }
    }

    fn song_name(&self, app: &App) -> String {
        self.choices.borrow().song_name(app.document.setlist())
    }
}

/// Opens the song wizard on a new song.
pub fn open_wizard(app: &mut App) {
    let page = FieldPage::new(SongWizard::starting_in(app));
    app.show_page(Box::new(page));
}

impl Named for SongWizard {
    fn name(&self) -> &'static str {
        "SongWizardPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for SongWizard {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::WIZARD.to_string()]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let name = self.song_name(app);
        Some(named(
            labels::MSG_WIZARD_CAPTION,
            &[(fill::NAME, name.as_str().into())],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::WIZARD)
    }
}

impl Form for SongWizard {
    fn form(&self, app: &App) -> Vec<Node> {
        let name = self.song_name(app);
        let drawn = self.choices.borrow_mut().drawn_frame();
        let chart = self.choices.borrow_mut().chart();
        let genre = GenreView {
            choices: &self.choices,
            drawn,
            name: &name,
        };
        let apply = ApplyView {
            choices: &self.choices,
            chart: &chart,
            name: &name,
        };
        let tabs = vec![
            genre_tab(&genre),
            composition_tab(&chart, &self.choices),
            apply_tab(&apply),
        ];
        vec![Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs,
        })]
    }

    /// Asks for the song's name, which the page keeps until Apply.
    fn rename(&self, app: &mut App) -> Option<()> {
        let name = self.song_name(app);
        let taken = app
            .document
            .setlist()
            .song_names()
            .into_iter()
            .map(str::to_string)
            .collect();
        let choices = self.choices.clone();
        let rename = SongRename {
            prompt: messages::MSG_RENAME_SONG_PROMPT,
            name: &name,
            max_length: MAX_NAME_LENGTH as usize,
            taken,
            store: Box::new(move |_, new| choices.borrow_mut().set_name(new)),
        };
        ask_new_name(app, rename);
        Some(())
    }
}
