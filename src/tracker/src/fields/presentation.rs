// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a setting is shown and asked for, besides what the schema says of it: its label, the names of its choices, where
//! its value comes from where its owner has none, what Bksp gives back, and the names it is chosen among where it names
//! something of the set. One entry a setting, for every page that shows it.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_model::schema::tables::settings::Plain;
use llamatron_strings::spoken::as_words;

use crate::document::settings::named_in;
use crate::fields::field::{AtTheEnds, Explained, Field};
use crate::fields::owner::Owner;
use crate::page_core::app::App;
use crate::widgets::controls::from_above::Above;

/// How a setting's choices are named on screen.
#[derive(Clone, Copy)]
pub enum Names {
    /// As the file writes them.
    AsWritten,
    /// As the file writes them, with spaces between the words.
    Words,
    /// By a table of each choice's name.
    Table(&'static [(&'static str, &'static str)]),
}

impl Names {
    /// A choice as shown.
    pub fn shown(self, choice: &str) -> String {
        match self {
            Names::AsWritten => choice.to_string(),
            Names::Words => as_words(choice),
            Names::Table(table) => named_in(table, choice),
        }
    }
}

/// Where a setting's value comes from where its owner has none of its own, and what that value is.
pub struct Inherited<O> {
    pub above: Above,
    pub value: fn(&App, &O) -> String,
}

impl<O> Clone for Inherited<O> {
    fn clone(&self) -> Inherited<O> {
        *self
    }
}

impl<O> Copy for Inherited<O> {}

/// What Bksp gives back: the words the legend says it by, the picker's first row, which gives it back too, and what
/// that row is said to do, where the picker says what each row does.
#[derive(Clone, Copy)]
pub struct GivenBack {
    pub legend: &'static str,
    pub option: &'static str,
    pub described: &'static str,
}

/// One setting as its owner's pages show it.
pub struct Presentation<O> {
    pub setting: &'static str,
    pub label: &'static str,
    /// The title of its picker or prompt, where that is not its label.
    pub title: Option<&'static str>,
    pub names: Names,
    /// What each choice does, said beside it in the picker.
    pub descriptions: Option<&'static [(&'static str, &'static str)]>,
    /// The value left out of the file, where the schema names none.
    pub left_out: Option<Plain>,
    pub inherited: Option<Inherited<O>>,
    /// What it shows in place of the value from above, where it has something else to say.
    pub absent: Option<fn(&App, &O) -> Option<String>>,
    pub given_back: Option<GivenBack>,
    /// The names it is chosen among, where it names something of the set.
    pub offered: Option<fn(&App, &O) -> Vec<String>>,
    /// Why nothing can be chosen where nothing is offered.
    pub nothing_offered: Option<Explained>,
    /// What `[` and `]` do at the ends of its choices.
    pub ends: AtTheEnds,
    /// What storing it does, where that is more than writing it.
    pub storing: Option<fn(&mut App, &O, Option<Data>)>,
    /// The most characters it takes, where it is typed.
    pub longest: usize,
    /// The value it has where the file names none, which is written all the same once chosen.
    pub assumed: Option<Plain>,
    /// What the first of its choices is called, which leaves it out of the file, where it has such a choice.
    pub none_shown: Option<&'static str>,
    /// The names a new name cannot be, where it is its owner's name.
    pub taken: Option<fn(&App, &O) -> Vec<String>>,
    /// The name a new one is typed over, where that is not the name its field shows.
    pub typed_over: Option<fn(&App, &O) -> String>,
    /// Its field, where it is shown, stepped, asked for or stored as none of the schema's kinds is.
    pub made: Option<fn(&App, &O) -> Field>,
}

impl<O> Clone for Presentation<O> {
    fn clone(&self) -> Presentation<O> {
        *self
    }
}

impl<O> Copy for Presentation<O> {}

impl<O: Owner> Presentation<O> {
    /// A setting shown by its label, with nothing more to say of it than the schema does.
    pub const fn of(setting: &'static str, label: &'static str) -> Presentation<O> {
        Presentation {
            setting,
            label,
            title: None,
            names: Names::AsWritten,
            descriptions: None,
            left_out: None,
            inherited: None,
            absent: None,
            given_back: None,
            offered: None,
            nothing_offered: None,
            ends: AtTheEnds::Stop,
            storing: None,
            longest: MAX_NAME_LENGTH as usize,
            assumed: None,
            none_shown: None,
            taken: None,
            typed_over: None,
            made: None,
        }
    }

    /// Store a value of the setting for an owner, or take it out of the file with None.
    pub fn store(&self, app: &mut App, owner: &O, value: Option<Data>) {
        match self.storing {
            Some(storing) => storing(app, owner, value),
            None => owner.write(app, self.setting, value),
        }
    }

    /// The title of the setting's picker or prompt.
    pub fn title(&self) -> &'static str {
        self.title.unwrap_or(self.label)
    }
}
