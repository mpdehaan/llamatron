// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kind of section of a song a scene is.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;

use crate::file::constants::file_format::SectionKindWords;

/// The kind of section of a song a scene is, in the order a song's sections are listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneSection {
    Intro,
    Verse,
    PreChorus,
    Chorus,
    PostChorus,
    Bridge,
    Solo,
    Breakdown,
    Build,
    Drop,
    Groove,
    Interlude,
    Theme,
    Variation,
    Development,
    Ending,
}

impl ClosedSet for SceneSection {
    const ALL: &'static [SceneSection] = &[
        SceneSection::Intro,
        SceneSection::Verse,
        SceneSection::PreChorus,
        SceneSection::Chorus,
        SceneSection::PostChorus,
        SceneSection::Bridge,
        SceneSection::Solo,
        SceneSection::Breakdown,
        SceneSection::Build,
        SceneSection::Drop,
        SceneSection::Groove,
        SceneSection::Interlude,
        SceneSection::Theme,
        SceneSection::Variation,
        SceneSection::Development,
        SceneSection::Ending,
    ];
    const WORDS: &'static [&'static str] = &[
        SectionKindWords::INTRO,
        SectionKindWords::VERSE,
        SectionKindWords::PRE_CHORUS,
        SectionKindWords::CHORUS,
        SectionKindWords::POST_CHORUS,
        SectionKindWords::BRIDGE,
        SectionKindWords::SOLO,
        SectionKindWords::BREAKDOWN,
        SectionKindWords::BUILD,
        SectionKindWords::DROP,
        SectionKindWords::GROOVE,
        SectionKindWords::INTERLUDE,
        SectionKindWords::THEME,
        SectionKindWords::VARIATION,
        SectionKindWords::DEVELOPMENT,
        SectionKindWords::ENDING,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}
