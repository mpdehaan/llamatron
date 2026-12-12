// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's own chords (WIZ-59.63): for each kind of section, the chords chosen bar by bar, every section of the kind
//! playing them at the same bar, the bars left unchosen keeping the style's. The tunes are written over the same
//! chords, so that they follow them.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_music_theory::numeral::{
    Numeral, FLAT_III, FLAT_VI, FLAT_VII, I, II, III, IV, MINOR_IV, V, VI, VII,
};
use llamatron_strings::labels;

use crate::chart::SectionKind;
use crate::constants::wizard::{ChoiceWord, ChordWord};

/// A chord a person may choose for a bar: the key's own on each degree, then the four borrowed from the minor key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarChord(pub Numeral);

impl ClosedSet for BarChord {
    const ALL: &'static [BarChord] = &[
        BarChord(I),
        BarChord(II),
        BarChord(III),
        BarChord(IV),
        BarChord(V),
        BarChord(VI),
        BarChord(VII),
        BarChord(FLAT_III),
        BarChord(MINOR_IV),
        BarChord(FLAT_VI),
        BarChord(FLAT_VII),
    ];
    const WORDS: &'static [&'static str] = &[
        ChordWord::I,
        ChordWord::II,
        ChordWord::III,
        ChordWord::IV,
        ChordWord::V,
        ChordWord::VI,
        ChordWord::VII,
        ChordWord::FLAT_III,
        ChordWord::MINOR_IV,
        ChordWord::FLAT_VI,
        ChordWord::FLAT_VII,
    ];
}

/// The chords a person chose for every section of a kind, bar by bar; blank where the style's stands.
pub static CHORDS: SettingDeclaration<OptionalListKind<ChoiceKind<BarChord>>> =
    SettingDeclaration::optional(
        ChoiceWord::CHORDS,
        labels::MSG_WIZARD_CHORDS_LABEL,
        OptionalListKind::of(ChoiceKind::as_written()),
    );

/// The chords a person chose for a kind of section.
#[derive(Clone, Debug, PartialEq)]
pub struct SectionKindChords {
    settings: Settings,
}

impl HasSettings for SectionKindChords {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for SectionKindChords {
    fn of(settings: Settings) -> SectionKindChords {
        SectionKindChords { settings }
    }

    /// Its chords, drawn by the Form tab's Chords row.
    fn layout() -> ObjectLayout<SectionKindChords> {
        ObjectLayout::filed(vec![ObjectSetting::of(&CHORDS)])
    }
}

/// A person's chords, by kind of section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChosenChords {
    by_part: Vec<(SectionKind, SectionKindChords)>,
}

impl ChosenChords {
    /// The chords a person chose for a kind of section; none chosen where the person chose none.
    pub fn of(&self, part: SectionKind) -> SectionKindChords {
        let chosen = self.by_part.iter().find(|(each, _)| *each == part);
        chosen
            .map_or_else(|| SectionKindChords::from_data(&Data::Null), |(_, chords)| chords.clone())
    }

    /// A bar's chord for every section of a kind, or None to give the bar back to the style.
    pub(crate) fn set(&mut self, part: SectionKind, bar: usize, chord: Option<Numeral>) {
        let mut kind_chords = self.of(part);
        let mut chords = kind_chords.get(&CHORDS);
        if chords.len() <= bar {
            chords.resize(bar + 1, None);
        }
        chords[bar] = chord.map(BarChord);
        // A list of chords of the choices is never refused.
        let _ = kind_chords.set(&CHORDS, Some(chords));
        match self.by_part.iter_mut().find(|(each, _)| *each == part) {
            Some((_, chosen)) => *chosen = kind_chords,
            None => self.by_part.push((part, kind_chords)),
        }
    }

    /// A section's chords with its kind's chosen chords laid over them, bar by bar.
    pub(crate) fn over_section(&self, part: SectionKind, chords: &mut [Numeral]) {
        for (chord, chosen) in chords.iter_mut().zip(self.of(part).get(&CHORDS)) {
            *chord = chosen.map_or(*chord, |chosen| chosen.0);
        }
    }
}
