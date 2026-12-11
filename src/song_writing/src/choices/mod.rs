// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person chose in the song wizard, or left to the subgenre: the song's own choices, each a declared setting
//! reached through its declaration (`choices.own(&TEMPO)`, `choices.set(&ARC, value)`), left out where the subgenre's
//! stands; and the choices of its form's sections, its players, its drummer and its composition, each an object of its
//! own. Nothing here is written to a file.

pub mod composition;
pub mod drummer;
pub mod member;
pub mod section;
#[cfg(test)]
mod tests;

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::kinds::checked::CheckedKind;
use llamatron_model::schema::tables::limits::{MAX_TEMPO, MIN_TEMPO};
use llamatron_model::schema::tables::settings::Check;
use llamatron_model::values::scale::ScaleType;
use llamatron_model::values::tables::note::ROOT_NAMES;
use llamatron_music_theory::numeral::Numeral;
use llamatron_strings::labels;

use crate::chart::SectionKind;
use crate::choices::composition::Composition;
use crate::choices::drummer::DrummerChoices;
use crate::choices::member::MemberChoices;
use crate::choices::section::ChosenSection;
use crate::constants::wizard::ChoiceWord;
use crate::contrast::{ContrastStrengths, Strength};
use crate::energy::{Arc, LEAST_CONTRAST, MOST_CONTRAST};
use crate::own_chords::ChosenChords;
use crate::song_kind::SongKind;
use crate::subgenre::Subgenre;

/// Whether a person chose that the last chorus rises a whole step, or keeps the song's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChosenLift {
    Rises,
    Kept,
}

/// Each choice of the last chorus's key, by the name a person sees.
impl ClosedSet for ChosenLift {
    const ALL: &'static [ChosenLift] = &[ChosenLift::Rises, ChosenLift::Kept];
    const WORDS: &'static [&'static str] =
        &[labels::MSG_WIZARD_KEY_RISES, labels::MSG_WIZARD_KEY_KEPT];
}

/// The key the song is in, by its root; the subgenre's draw where it is left out.
pub static KEY: SettingDeclaration<WordListKind> = SettingDeclaration::optional(
    ChoiceWord::KEY,
    labels::MSG_WIZARD_KEY_LABEL,
    WordListKind::as_written(ROOT_NAMES),
);
/// The song's tempo, in beats a minute.
pub static TEMPO: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    ChoiceWord::TEMPO,
    labels::MSG_TEMPO_LABEL,
    WholeKind::between(MIN_TEMPO, MAX_TEMPO),
);
/// The scale the song is played in, by its type's name: any type of seven notes, whatever the subgenre's (SW20).
pub static SCALE: SettingDeclaration<CheckedKind<String>> = SettingDeclaration::optional(
    ChoiceWord::SCALE,
    labels::MSG_SCALE_LABEL,
    CheckedKind::by(Check::ScaleKind),
);
/// The shape of the song's Energy.
pub static ARC: SettingDeclaration<ChoiceKind<Arc>> = SettingDeclaration::optional(
    ChoiceWord::ARC,
    labels::MSG_WIZARD_ARC_LABEL,
    ChoiceKind::as_written(),
);
/// How far the arc's Energy is stretched about its middle.
pub static CONTRAST: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    ChoiceWord::CONTRAST,
    labels::MSG_WIZARD_CONTRAST_LABEL,
    WholeKind::between(LEAST_CONTRAST, MOST_CONTRAST),
);
/// The kind of song.
pub static KIND: SettingDeclaration<ChoiceKind<SongKind>> = SettingDeclaration::optional(
    ChoiceWord::KIND,
    labels::MSG_WIZARD_KIND_OF_SONG_LABEL,
    ChoiceKind::as_written(),
);
/// Whether the last chorus rises a whole step.
pub static KEY_CHANGE: SettingDeclaration<ChoiceKind<ChosenLift>> = SettingDeclaration::optional(
    ChoiceWord::KEY_CHANGE,
    labels::MSG_WIZARD_KEY_CHANGE_LABEL,
    ChoiceKind::as_written(),
);
/// How far the chorus's tune stands above the verse's.
pub static HEIGHT: SettingDeclaration<ChoiceKind<Strength>> = SettingDeclaration::optional(
    ChoiceWord::HEIGHT,
    labels::MSG_WIZARD_HEIGHT_LABEL,
    ChoiceKind::as_written(),
);
/// How much busier the verse's tune is than the chorus's.
pub static BUSYNESS: SettingDeclaration<ChoiceKind<Strength>> = SettingDeclaration::optional(
    ChoiceWord::BUSYNESS,
    labels::MSG_WIZARD_BUSYNESS_LABEL,
    ChoiceKind::as_written(),
);
/// How much more the chorus's tune holds long notes.
pub static LONG_NOTES: SettingDeclaration<ChoiceKind<Strength>> = SettingDeclaration::optional(
    ChoiceWord::LONG_NOTES,
    labels::MSG_WIZARD_LONG_NOTES_LABEL,
    ChoiceKind::as_written(),
);
/// How much more of the band plays in the chorus.
pub static BAND: SettingDeclaration<ChoiceKind<Strength>> = SettingDeclaration::optional(
    ChoiceWord::BAND,
    labels::MSG_WIZARD_BAND_CONTRAST_LABEL,
    ChoiceKind::as_written(),
);

/// What a person chose, or left to the subgenre: the subgenre, the seed, the song's own choices, and the choices of
/// its form, its players, its drummer, its composition and its chords.
#[derive(Clone)]
pub struct WizardChoices {
    subgenre: &'static Subgenre,
    seed: i64,
    settings: Settings,
    form: Option<Vec<ChosenSection>>,
    players: Vec<MemberChoices>,
    drummer: DrummerChoices,
    composition: Composition,
    chords: ChosenChords,
}

impl HasSettings for WizardChoices {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl WizardChoices {
    /// Choices that leave everything to the subgenre.
    pub fn new(subgenre: &'static Subgenre, seed: i64) -> WizardChoices {
        WizardChoices {
            subgenre,
            seed,
            settings: Settings::default(),
            form: None,
            players: vec![MemberChoices::default(); subgenre.players.len()],
            drummer: DrummerChoices::default(),
            composition: Composition::default(),
            chords: ChosenChords::default(),
        }
    }

    pub fn subgenre(&self) -> &'static Subgenre {
        self.subgenre
    }

    pub fn seed(&self) -> i64 {
        self.seed
    }

    /// The scale a person chose, as its type.
    pub fn scale(&self) -> Option<ScaleType> {
        self.own(&SCALE).and_then(|name| ScaleType::named(&name))
    }

    /// A person's own form, where one was made.
    pub fn form(&self) -> Option<&[ChosenSection]> {
        self.form.as_deref()
    }

    pub fn set_form(&mut self, form: Option<Vec<ChosenSection>>) {
        self.form = form;
    }

    /// A person's choices about each player of the subgenre's band, in the band's order.
    pub fn players(&self) -> &[MemberChoices] {
        &self.players
    }

    /// The choices about one player, to change.
    pub fn player_mut(&mut self, place: usize) -> Option<&mut MemberChoices> {
        self.players.get_mut(place)
    }

    /// A person's choices about the drummer.
    pub fn drummer(&self) -> &DrummerChoices {
        &self.drummer
    }

    pub fn drummer_mut(&mut self) -> &mut DrummerChoices {
        &mut self.drummer
    }

    /// The Composition tab's choices.
    pub fn composition(&self) -> &Composition {
        &self.composition
    }

    pub fn composition_mut(&mut self) -> &mut Composition {
        &mut self.composition
    }

    /// The song's four strengths of contrast: a person's where chosen, else the subgenre's.
    pub fn contrast_strengths(&self) -> ContrastStrengths {
        let given = self.subgenre.contrast;
        ContrastStrengths {
            height: self.own(&HEIGHT).unwrap_or(given.height),
            busyness: self.own(&BUSYNESS).unwrap_or(given.busyness),
            long_notes: self.own(&LONG_NOTES).unwrap_or(given.long_notes),
            band: self.own(&BAND).unwrap_or(given.band),
        }
    }

    /// The chords a person chose for each kind of section.
    pub fn chords(&self) -> &ChosenChords {
        &self.chords
    }

    /// A bar's chord for every section of a kind, or None to give the bar back to the style.
    pub fn set_chord(&mut self, part: SectionKind, bar: usize, chord: Option<Numeral>) {
        self.chords.set(part, bar, chord);
    }
}
