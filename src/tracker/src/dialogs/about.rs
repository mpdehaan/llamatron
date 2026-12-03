// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The About dialog, with a random quote.

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_names::{characters, file_format, fill};
use llamatron_strings::named;
use llamatron_strings::texts::about;

use crate::keybindings::{AboutDialog as Keys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::page_core::app::App;
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::drawing::wrapped;
use crate::screen::text::{cell_width, Text};
use crate::version::{BUILD_DATE, BUILD_TIME, PROGRAM_VERSION};
use crate::widgets::panels::dialog::{DialogFrame, TitleKind};

const SHORT_QUOTE_LINES: usize = 2;

const BUBBLE_TOP_CHARACTER: &str = "_";
const BUBBLE_BOTTOM_CHARACTER: &str = "-";
const BUBBLE_MARGIN: usize = 2;
const EIGHT_BALL_CHANCE: f64 = 1.0 / 3.0;
const QUOTE_LINES: usize = 4;

fn cow_saying(text: &str) -> Vec<String> {
    let rule_width = cell_width(text) + BUBBLE_MARGIN;
    let mut lines = vec![
        named(
            about::MSG_COW_BUBBLE_TOP,
            &[(
                fill::RULE,
                BUBBLE_TOP_CHARACTER.repeat(rule_width).as_str().into(),
            )],
        ),
        named(about::MSG_COW_BUBBLE_TEXT, &[(fill::TEXT, text.into())]),
        named(
            about::MSG_COW_BUBBLE_BOTTOM,
            &[(
                fill::RULE,
                BUBBLE_BOTTOM_CHARACTER.repeat(rule_width).as_str().into(),
            )],
        ),
    ];
    lines.extend(about::MSG_COW.iter().map(|line| line.to_string()));
    lines
}

fn random_quote() -> String {
    let mut random = MersenneTwister::unseeded();
    if random.random() < EIGHT_BALL_CHANCE {
        let answer = random.choice(about::MSG_EIGHT_BALL_ANSWERS);
        return named(about::MSG_EIGHT_BALL, &[(fill::ANSWER, (*answer).into())]);
    }
    random.choice(about::MSG_ABOUT_QUOTES).to_string()
}

pub struct AboutDialog {
    quote: String,
}

impl AboutDialog {
    pub fn new() -> AboutDialog {
        AboutDialog {
            quote: random_quote(),
        }
    }

    /// where it is short, and the license.
    fn lines(&self, width: usize) -> Vec<Text> {
        let quote: Vec<String> = wrapped(&self.quote, width)
            .iter()
            .take(QUOTE_LINES)
            .map(Text::text)
            .collect();
        let mut words = cow_saying(file_format::OctaveLabels::LLAMATRON);
        words.push(about::MSG_ABOUT_POWERED.to_string());
        words.push(named(
            about::MSG_ABOUT_VERSION,
            &[
                (fill::VERSION, PROGRAM_VERSION.into()),
                (fill::DATE, BUILD_DATE.into()),
                (fill::TIME, BUILD_TIME.into()),
            ],
        ));
        words.push(about::MSG_ABOUT_WEB.to_string());
        words.push(about::MSG_ABOUT_BLOG.to_string());
        words.push(named(
            about::MSG_ABOUT_MORE,
            &[(fill::SITE, about::MSG_SITE.into())],
        ));
        if quote.len() <= SHORT_QUOTE_LINES {
            words.push(String::new());
        }
        let short = quote.len() == 1;
        words.extend(quote);
        if short {
            words.push(String::new());
        }
        words.push(about::MSG_ABOUT_LICENSE.to_string());
        let year = BUILD_DATE
            .split(characters::DATE_SEPARATOR)
            .next()
            .unwrap_or_default();
        words.push(named(
            about::MSG_ABOUT_COPYRIGHT,
            &[(fill::YEAR, year.into())],
        ));
        words.iter().map(|line| Text::plain(line)).collect()
    }
}

impl Default for AboutDialog {
    fn default() -> Self {
        AboutDialog::new()
    }
}

impl Named for AboutDialog {
    fn name(&self) -> &'static str {
        "AboutDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for AboutDialog {
    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        vec![KeyItem::of(&Keys::CLASS, &Keys::CLOSE)]
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, _key: &str) {
        if item.is(&Keys::CLOSE) {
            app.go_back();
        }
    }
}

impl Dialog for AboutDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = self.keys(app);
        DialogFrame::titled(
            about::MSG_ABOUT_TITLE,
            TitleKind::Confirm,
            &|inner| self.lines(inner),
            &keys,
        )
        .drawn(width)
    }
}
