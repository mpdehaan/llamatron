// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section of a person's own form: its kind and bars, and what a person chose of its Energy, its drums, how the band
//! enters it, its fade and, for a verse that returns, its changes; with whether each player plays in it, and the changes
//! the wizard drew for it when the form became a person's.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::labels;

use crate::chart::{Chart, Fade, Section, SectionKind};
use crate::constants::wizard::ChoiceWord;
use crate::energy::{LEAST_ENERGY, MOST_ENERGY};
use crate::form::{FormSection, FEWEST_BARS, MOST_BARS};
use crate::returns::{SecondChange, VerseChange};
use crate::writing::fills::SectionEntry;
use crate::writing::section_drums::DrumShape;

/// The kind of section.
pub static KIND: SettingDeclaration<ChoiceKind<SectionKind>> =
    SettingDeclaration::new(ChoiceWord::KIND, labels::MSG_KIND_LABEL, ChoiceKind::as_written());
/// How many bars the section lasts.
pub static BARS: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    ChoiceWord::BARS,
    labels::MSG_WIZARD_BARS_LABEL,
    WholeKind::between(FEWEST_BARS as i64, MOST_BARS as i64),
);
/// The section's Energy; the arc's where it is left out.
pub static ENERGY: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    ChoiceWord::ENERGY,
    labels::MSG_WIZARD_ENERGY_LABEL,
    WholeKind::between(LEAST_ENERGY, MOST_ENERGY),
);
/// How the drums shape the section; the subgenre's for its kind where it is left out.
pub static DRUMS: SettingDeclaration<ChoiceKind<DrumShape>> = SettingDeclaration::optional(
    ChoiceWord::DRUMS,
    labels::MSG_WIZARD_SECTION_DRUMS_LABEL,
    ChoiceKind::as_written(),
);
/// How the band crosses into the section; the fill its join asks for where it is left out.
pub static ENTERS: SettingDeclaration<ChoiceKind<SectionEntry>> = SettingDeclaration::optional(
    ChoiceWord::ENTERS,
    labels::MSG_WIZARD_ENTERS_WITH_LABEL,
    ChoiceKind::as_written(),
);
/// Whether the section fades in or out; not at all where it is left out.
pub static FADE: SettingDeclaration<ChoiceKind<Fade>> = SettingDeclaration::new(
    ChoiceWord::FADE,
    labels::MSG_WIZARD_FADES_LABEL,
    ChoiceKind::as_written(),
)
.defaulting_to(Fade::Not);
/// A returning verse's first change; the wizard's draw where it is left out.
pub static CHANGE: SettingDeclaration<ChoiceKind<VerseChange>> = SettingDeclaration::optional(
    ChoiceWord::CHANGE,
    labels::MSG_WIZARD_CHANGE_LABEL,
    ChoiceKind::as_written(),
);
/// A returning verse's second change, or none; the wizard's draw where it is left out.
pub static SECOND_CHANGE: SettingDeclaration<ChoiceKind<SecondChange>> =
    SettingDeclaration::optional(
        ChoiceWord::SECOND_CHANGE,
        labels::MSG_WIZARD_SECOND_CHANGE_LABEL,
        ChoiceKind::as_written(),
    );

/// A section of a person's own form.
#[derive(Clone, Debug, PartialEq)]
pub struct ChosenSection {
    settings: Settings,
    /// For each player of the band, in the band's order, a person's choice of whether the player plays here.
    pub plays: Vec<Option<bool>>,
    /// The changes the wizard drew for the section as a returning verse when the form became a person's, kept so that
    /// the song does not change under an edit elsewhere; empty where the wizard draws them.
    pub drawn_changes: Vec<VerseChange>,
}

impl HasSettings for ChosenSection {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl ChosenSection {
    /// A section of a form's kind and bars, everything else left to the wizard.
    pub fn of(section: FormSection) -> ChosenSection {
        let mut chosen = ChosenSection {
            settings: Settings::default(),
            plays: Vec::new(),
            drawn_changes: Vec::new(),
        };
        // A form's section is a kind of section and bars within a section's limits, so neither is refused.
        let _ = chosen.set(&KIND, Some(section.part));
        let _ = chosen.set(&BARS, Some(section.bars as i64));
        chosen
    }

    /// A section of a written song as a person's own: its kind, bars, players, drums, entry and fade as the song has
    /// them, and the changes the wizard drew for it; its Energy left to the arc.
    pub fn as_written(section: &Section, chart: &Chart) -> ChosenSection {
        let mut own = ChosenSection::of(FormSection { part: section.part, bars: section.bars() });
        own.plays = section.plays.clone();
        own.drawn_changes = chart.verse_returns.drawn_of(section).to_vec();
        // The song's own drums, entry and fade are values a section takes, so none is refused.
        let _ = own.set(&DRUMS, section.drums);
        let _ = own.set(&ENTERS, section.enters);
        let _ = own.set(&FADE, Some(section.fade));
        own
    }

    /// The section's kind and bars.
    pub fn section(&self) -> FormSection {
        FormSection { part: self.get(&KIND), bars: self.get(&BARS) as usize }
    }

    /// The changes a verse takes: the person's over the drawn ones, a second that repeats the first left out.
    pub fn changes_over(&self, drawn: &[VerseChange]) -> Vec<VerseChange> {
        let drawn_first = drawn.first().copied().unwrap_or(VerseChange::NewPickups);
        let first = self.own(&CHANGE).unwrap_or(drawn_first);
        let second = match self.own(&SECOND_CHANGE) {
            Some(SecondChange::Also(change)) => Some(change),
            Some(SecondChange::Nothing) => None,
            None => drawn.get(1).copied(),
        };
        let mut changes = vec![first];
        changes.extend(second.filter(|change| *change != first));
        changes
    }
}
