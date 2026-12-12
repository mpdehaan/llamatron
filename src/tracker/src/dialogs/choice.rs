// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog that picks one choice from a list, which can be searched by typing.

use super::{DialogAnswer, PickerOption};
use crate::keybindings::{ChoiceDialog as ChoiceKeys, KeyClass};
use crate::keys::shown::{in_order, KeyItem};
use crate::page_core::page::{Dialog, HasKeyClass, Keyed};
use crate::prelude::*;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};
use crate::widgets::panels::picker::PickerList;
use crate::widgets::{PressOutcome, Widget};

pub(crate) struct PickerDialog {
    pub(crate) title: String,
    pub(crate) list: PickerList,
    when_chosen: OnChoice,
}

/// Sends the chosen value to the page that opened the dialog, or calls a function with it.
pub(crate) enum OnChoice {
    Answers(Vec<String>),
    Runs(OnIndexChosen),
}

type OnIndexChosen = Box<dyn FnMut(&mut App, usize)>;

impl OnChoice {
    pub(crate) fn running<T: 'static>(
        values: Vec<T>,
        mut then: impl FnMut(&mut App, &T) + 'static,
    ) -> OnChoice {
        OnChoice::Runs(Box::new(move |app, place| {
            if let Some(value) = values.get(place) {
                then(app, value);
            }
        }))
    }

    pub(crate) fn chosen(&mut self, app: &mut App, place: usize) {
        match self {
            OnChoice::Answers(values) => {
                if let Some(value) = values.get(place) {
                    app.answer(DialogAnswer::Chosen(value.clone()));
                }
            }
            OnChoice::Runs(then) => then(app, place),
        }
    }
}

fn split_picks<T>(picks: Vec<PickerOption<T>>) -> (Vec<String>, Vec<T>) {
    let mut shown = Vec::new();
    let mut values = Vec::new();
    for pick in picks {
        shown.push(pick.shown);
        values.push(pick.value);
    }
    (shown, values)
}

impl PickerDialog {
    pub(crate) fn answering(
        title: &str,
        picks: Vec<PickerOption<String>>,
        opens_on: usize,
    ) -> PickerDialog {
        let (shown, values) = split_picks(picks);
        PickerDialog {
            title: title.to_string(),
            list: PickerList::new(shown, opens_on),
            when_chosen: OnChoice::Answers(values),
        }
    }

    pub(crate) fn running<T: 'static>(
        title: &str,
        picks: Vec<PickerOption<T>>,
        opens_on: usize,
        then: impl FnMut(&mut App, &T) + 'static,
    ) -> PickerDialog {
        let (shown, values) = split_picks(picks);
        PickerDialog {
            title: title.to_string(),
            list: PickerList::new(shown, opens_on),
            when_chosen: OnChoice::running(values, then),
        }
    }

    pub(crate) fn chosen(&mut self, app: &mut App, place: usize) {
        self.when_chosen.chosen(app, place);
    }

    fn choose(&mut self, app: &mut App, chosen: usize) {
        app.go_back();
        self.chosen(app, chosen);
    }

    pub(crate) fn lines(&self, width: usize) -> Vec<Text> {
        self.list.lines(width)
    }
}

impl HasKeyClass for PickerDialog {
    fn name(&self) -> &'static str {
        "ChoiceDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &ChoiceKeys::CLASS
    }
}

impl Keyed for PickerDialog {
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

impl Dialog for PickerDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        DialogFrame::titled(&self.title, TitleKind::Confirm, &|inner| self.lines(inner), &keys)
            .drawn(width)
    }
}
