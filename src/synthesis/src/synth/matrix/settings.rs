// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Mod Matrix route's settings as an object: what it reads, what scales it, what it moves, which way and how far.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::synths;

use super::{AMOUNT, DESTINATION, POLARITY, SOURCE, VIA};
use crate::constants::spec;
use crate::registry::part_heading;

/// Whether a route that reads a source swinging both ways moves its destination both ways, or one way alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    Bipolar,
    Unipolar,
}

impl ClosedSet for Polarity {
    const ALL: &'static [Polarity] = &[Polarity::Bipolar, Polarity::Unipolar];
    const WORDS: &'static [&'static str] = &[spec::BIPOLAR, spec::UNIPOLAR];
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatrixRoute {
    settings: Settings,
}

impl HasSettings for MatrixRoute {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for MatrixRoute {
    fn of(settings: Settings) -> MatrixRoute {
        MatrixRoute { settings }
    }

    fn layout() -> ObjectLayout<MatrixRoute> {
        let entries = vec![
            ObjectSetting::of(&SOURCE),
            ObjectSetting::of(&VIA),
            ObjectSetting::of(&DESTINATION),
            ObjectSetting::of(&POLARITY),
            ObjectSetting::of(&AMOUNT),
        ];
        ObjectLayout::column(synths::MSG_MATRIX_TAB, entries)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::MATRIX)
    }
}
