// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A style a piece of the screen is drawn in, as the Rich library holds one, and written as Rich writes it, so that the
//! screens compare with the frozen screens: its attributes, then its color, then `on` its background.

use llamatron_model::objects::generators::names::generator_names;
use llamatron_names::characters;

use crate::screen::names::style_names;

const STYLE_WORD_GAP: &str = " ";
const HEX_DIGITS: usize = 2;
pub const HEX_PLACES: [usize; 3] = [0, 2, 4];
const ATTRIBUTES: [&str; 13] = [
    style_names::BOLD,
    style_names::DIM,
    style_names::ITALIC,
    style_names::UNDERLINE,
    style_names::BLINK,
    style_names::BLINK2,
    style_names::REVERSE,
    style_names::CONCEAL,
    style_names::STRIKE,
    style_names::UNDERLINE2,
    style_names::FRAME,
    style_names::ENCIRCLE,
    style_names::OVERLINE,
];

pub fn hex_channel(hex: &str, start: usize) -> Option<u8> {
    let digits = hex.get(start..start + HEX_DIGITS)?;
    u8::from_str_radix(digits, characters::HEX_RADIX).ok()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Style {
    /// An attribute that is None is left to the style under this one.
    attributes: [Option<bool>; ATTRIBUTES.len()],
    pub color: Option<String>,
    pub bgcolor: Option<String>,
}

impl Style {
    pub fn parse(text: &str) -> Style {
        let mut style = Style::default();
        let mut words = text.split_whitespace().peekable();
        while let Some(word) = words.next() {
            if word == style_names::ON {
                style.bgcolor = words.next().map(str::to_string);
                continue;
            }
            if word == style_names::NOT {
                if let Some(place) =
                    words.next().and_then(|name| ATTRIBUTES.iter().position(|found| *found == name))
                {
                    style.attributes[place] = Some(false);
                }
                continue;
            }
            match ATTRIBUTES.iter().position(|found| *found == word) {
                Some(place) => style.attributes[place] = Some(true),
                None if word != generator_names::NONE => style.color = Some(word.to_string()),
                None => {}
            }
        }
        style
    }

    pub fn is_null(&self) -> bool {
        *self == Style::default()
    }

    pub fn is_on(&self, attribute: &str) -> bool {
        ATTRIBUTES
            .iter()
            .position(|found| *found == attribute)
            .is_some_and(|place| self.attributes[place] == Some(true))
    }

    pub fn and(&self, over: &Style) -> Style {
        let mut combined = self.clone();
        for (place, setting) in over.attributes.iter().enumerate() {
            if setting.is_some() {
                combined.attributes[place] = *setting;
            }
        }
        if over.color.is_some() {
            combined.color = over.color.clone();
        }
        if over.bgcolor.is_some() {
            combined.bgcolor = over.bgcolor.clone();
        }
        combined
    }

    pub fn written(&self) -> String {
        let mut words: Vec<String> = Vec::new();
        for (place, setting) in self.attributes.iter().enumerate() {
            match setting {
                Some(true) => words.push(ATTRIBUTES[place].to_string()),
                Some(false) => words.push(Style::words_of(&[style_names::NOT, ATTRIBUTES[place]])),
                None => {}
            }
        }
        if let Some(color) = &self.color {
            words.push(color.clone());
        }
        if let Some(background) = &self.bgcolor {
            words.push(Style::words_of(&[style_names::ON, background]));
        }
        words.join(STYLE_WORD_GAP)
    }

    pub fn rgb_parts(red: i64, green: i64, blue: i64) -> String {
        let mut written = String::from(style_names::RGB_START);
        written.push_str(&red.to_string());
        written.push(characters::LIST_SEPARATOR);
        written.push_str(&green.to_string());
        written.push(characters::LIST_SEPARATOR);
        written.push_str(&blue.to_string());
        written.push(characters::CLOSING_PARENTHESIS);
        written
    }

    pub fn words_of(parts: &[&str]) -> String {
        parts.join(STYLE_WORD_GAP)
    }

    pub fn rgb((red, green, blue): (u8, u8, u8)) -> String {
        format!("#{red:02x}{green:02x}{blue:02x}")
    }
}
