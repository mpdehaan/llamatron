// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A key's root, by its name: each of the twelve, sharp and flat spellings both where the root is black.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;

use crate::values::tables::note::ROOT_NAMES;

/// A key's root, spelled as a person names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootName {
    C,
    CSharp,
    DFlat,
    D,
    DSharp,
    EFlat,
    E,
    F,
    FSharp,
    GFlat,
    G,
    GSharp,
    AFlat,
    A,
    ASharp,
    BFlat,
    B,
}

impl ClosedSet for RootName {
    const ALL: &'static [RootName] = &[
        RootName::C,
        RootName::CSharp,
        RootName::DFlat,
        RootName::D,
        RootName::DSharp,
        RootName::EFlat,
        RootName::E,
        RootName::F,
        RootName::FSharp,
        RootName::GFlat,
        RootName::G,
        RootName::GSharp,
        RootName::AFlat,
        RootName::A,
        RootName::ASharp,
        RootName::BFlat,
        RootName::B,
    ];
    const WORDS: &'static [&'static str] = ROOT_NAMES;
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}
