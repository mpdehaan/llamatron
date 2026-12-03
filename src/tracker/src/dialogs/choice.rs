// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choice dialog: a list to pick from, searched as a person types. The list is the picker widget, which answers its
//! own keys; the dialog adds ESC and hands back the choice.

use super::{Answer, Pick};
use crate::keybindings::{ChoiceDialog as ChoiceKeys, KeyClass};
use crate::keys::shown::{in_order, KeyItem};
use crate::page_core::app::App;
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::text::Text;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};
use crate::widgets::panels::picker::ChoiceList;
use crate::widgets::{PressOutcome, Widget};

/// A list to pick one choice from, which typing searches, a choice under a heading's place passed over.
pub struct ChoiceDialog {
    pub title: String,
    pub list: ChoiceList,
    when_chosen: WhenChosen,
}

/// What a picker does with the row chosen, which it knows by its place among its own rows: hands the row's value to
/// the layer that opened it, or runs what it was given with the row's value.
pub(crate) enum WhenChosen {
    Answers(Vec<String>),
    Runs(RunsAtPlace),
}

/// What a picker runs with the place of the row chosen, which looks up the row's value.
type RunsAtPlace = Box<dyn FnMut(&mut App, usize)>;

impl WhenChosen {
    /// What runs a function with the value of the row chosen.
    pub(crate) fn running<T: 'static>(
        values: Vec<T>,
        mut then: impl FnMut(&mut App, &T) + 'static,
    ) -> WhenChosen {
        WhenChosen::Runs(Box::new(move |app, place| {
            if let Some(value) = values.get(place) {
                then(app, value);
            }
        }))
    }

    /// Do it for the row at a place.
    pub(crate) fn chosen(&mut self, app: &mut App, place: usize) {
        match self {
            WhenChosen::Answers(values) => {
                if let Some(value) = values.get(place) {
                    app.answer(Answer::Chosen(value.clone()));
                }
            }
            WhenChosen::Runs(then) => then(app, place),
        }
    }
}

/// The rows' shown texts and their values, apart.
fn shown_and_values<T>(picks: Vec<Pick<T>>) -> (Vec<String>, Vec<T>) {
    let mut shown = Vec::new();
    let mut values = Vec::new();
    for pick in picks {
        shown.push(pick.shown);
        values.push(pick.value);
    }
    (shown, values)
}

impl ChoiceDialog {
    /// A picker that hands the value of the row chosen to the layer that opened it, opening on the row at a place.
    pub fn answering(title: &str, picks: Vec<Pick<String>>, opens_on: usize) -> ChoiceDialog {
        let (shown, values) = shown_and_values(picks);
        ChoiceDialog {
            title: title.to_string(),
            list: ChoiceList::new(shown, opens_on),
            when_chosen: WhenChosen::Answers(values),
        }
    }

    /// A picker that runs a function with the value of the row chosen, opening on the row at a place.
    pub fn running<T: 'static>(
        title: &str,
        picks: Vec<Pick<T>>,
        opens_on: usize,
        then: impl FnMut(&mut App, &T) + 'static,
    ) -> ChoiceDialog {
        let (shown, values) = shown_and_values(picks);
        ChoiceDialog {
            title: title.to_string(),
            list: ChoiceList::new(shown, opens_on),
            when_chosen: WhenChosen::running(values, then),
        }
    }

    /// Do what the picker does with the row at a place, the dialog already closed.
    pub(crate) fn chosen(&mut self, app: &mut App, place: usize) {
        self.when_chosen.chosen(app, place);
    }

    /// The dialog closed, and what it does with the row chosen done.
    fn choose(&mut self, app: &mut App, chosen: usize) {
        app.go_back();
        self.chosen(app, chosen);
    }

    /// The list's lines: what is typed while searching, then the choices around the cursor.
    pub(crate) fn lines(&self, width: usize) -> Vec<Text> {
        self.list.lines(width)
    }
}

impl Named for ChoiceDialog {
    fn name(&self) -> &'static str {
        "ChoiceDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &ChoiceKeys::CLASS
    }
}

impl Keyed for ChoiceDialog {
    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        let mut keys = vec![KeyItem::of(&ChoiceKeys::CLASS, &ChoiceKeys::CANCEL)];
        keys.extend(self.list.keys());
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&ChoiceKeys::CANCEL) {
            app.go_back();
            return;
        }
        if let PressOutcome::Chosen(chosen) = self.list.press(item, key) {
            self.choose(app, chosen);
        }
    }

    fn takes_text(&self) -> bool {
        true
    }

    fn type_text(&mut self, _app: &mut App, character: char) {
        self.list.type_key(&character.to_string());
    }
}

impl Dialog for ChoiceDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        DialogFrame::titled(
            &self.title,
            TitleKind::Confirm,
            &|inner| self.lines(inner),
            &keys,
        )
        .drawn(width)
    }
}
