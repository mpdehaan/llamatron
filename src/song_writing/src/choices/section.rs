// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section of a person's own form: its kind and bars, and what a person chose of its Energy, its drums, how the band
//! enters it, its fade and, for a verse that returns, its changes; with whether each player plays in it, and the changes
//! the wizard drew for it when the form became a person's.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::chart::{Chart, Fade, Section, SectionKind};
use crate::choices::{word_or_nothing, WizardChoicesContext, GAUGED};
use crate::constants::wizard::ChoiceWord;
use crate::energy::{LEAST_ENERGY, MOST_ENERGY};
use crate::form::{FormSection, FEWEST_BARS, MOST_BARS};
use crate::returns::{SecondChange, VerseChange, PICKED_CHANGES};
use crate::writing::fills::SectionEntry;
use crate::writing::section_drums::DrumShape;
use crate::writing::subgenre_entry;

/// The kind of section.
pub(crate) static KIND: SettingDeclaration<ChoiceKind<SectionKind>> =
    SettingDeclaration::new(ChoiceWord::KIND, labels::MSG_KIND_LABEL, ChoiceKind::as_written());
/// How many bars a section lasts where nothing says otherwise: a phrase of eight.
const USUAL_BARS: i64 = 8;
/// How many bars the section lasts.
pub(crate) static BARS: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    ChoiceWord::BARS,
    labels::MSG_WIZARD_BARS_LABEL,
    WholeKind::between(FEWEST_BARS as i64, MOST_BARS as i64),
)
.defaulting_to(USUAL_BARS);
/// The section's Energy; the arc's where it is left out.
pub(crate) static ENERGY: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    ChoiceWord::ENERGY,
    labels::MSG_WIZARD_ENERGY_LABEL,
    WholeKind::between(LEAST_ENERGY, MOST_ENERGY),
)
.drawn(GAUGED);
/// How the drums shape the section; the subgenre's for its kind where it is left out.
pub(crate) static DRUMS: SettingDeclaration<ChoiceKind<DrumShape>> = SettingDeclaration::optional(
    ChoiceWord::DRUMS,
    labels::MSG_WIZARD_SECTION_DRUMS_LABEL,
    ChoiceKind::as_written(),
);
/// How the band crosses into the section; the fill its join asks for where it is left out.
pub(crate) static ENTERS: SettingDeclaration<ChoiceKind<SectionEntry>> =
    SettingDeclaration::optional(
        ChoiceWord::ENTERS,
        labels::MSG_WIZARD_ENTERS_WITH_LABEL,
        ChoiceKind::as_written(),
    );
/// Whether the section fades in or out; not at all where it is left out.
pub(crate) static FADE: SettingDeclaration<ChoiceKind<Fade>> = SettingDeclaration::new(
    ChoiceWord::FADE,
    labels::MSG_WIZARD_FADES_LABEL,
    ChoiceKind::as_written(),
)
.defaulting_to(Fade::Not);
/// A returning verse's first change; the wizard's draw where it is left out.
pub(crate) static CHANGE: SettingDeclaration<ChoiceKind<VerseChange>> =
    SettingDeclaration::optional(
        ChoiceWord::CHANGE,
        labels::MSG_WIZARD_CHANGE_LABEL,
        ChoiceKind::as_written(),
    );
/// A returning verse's second change, or none; the wizard's draw where it is left out.
pub(crate) static SECOND_CHANGE: SettingDeclaration<ChoiceKind<SecondChange>> =
    SettingDeclaration::optional(
        ChoiceWord::SECOND_CHANGE,
        labels::MSG_WIZARD_SECOND_CHANGE_LABEL,
        ChoiceKind::as_written(),
    );

/// For each player of the band, in the band's order, a person's choice of whether the player plays in the section;
/// blank where the Energy says.
pub static WHO_PLAYS: SettingDeclaration<OptionalListKind<FlagKind>> = SettingDeclaration::optional(
    ChoiceWord::PLAYS,
    labels::MSG_WIZARD_WHO_PLAYS_LABEL,
    OptionalListKind::of(FlagKind),
);

/// A section of a person's own form.
#[derive(Clone, Debug, PartialEq)]
pub struct ChosenSection {
    settings: Settings,
    /// The changes the wizard drew for the section as a returning verse when the form became a person's, kept so that
    /// the song does not change under an edit elsewhere; empty where the wizard draws them.
    pub(crate) drawn_changes: Vec<VerseChange>,
}

impl HasSettings for ChosenSection {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<WizardChoicesContext<'a>> for ChosenSection {
    fn of(settings: Settings) -> ChosenSection {
        ChosenSection { settings, drawn_changes: Vec::new() }
    }

    /// A section's choices, as its panel on the Form tab shows them; its Who plays after them, drawn by the panel.
    fn layout() -> ObjectLayout<ChosenSection, WizardChoicesContext<'a>> {
        let mut entries = vec![
            ObjectSetting::of(&KIND),
            ObjectSetting::of(&BARS),
            ObjectSetting::of(&ENERGY).from_above(InheritedFrom::Arc, arc_energy),
            ObjectSetting::of(&ENTERS)
                .when_in(is_joined)
                .from_above(InheritedFrom::Energy, joined_entry),
            ObjectSetting::of(&FADE),
            ObjectSetting::of(&DRUMS).from_above(InheritedFrom::Subgenre, subgenre_drums),
            ObjectSetting::of(&CHANGE)
                .when_in(returns_changed)
                .offering(picked_changes)
                .from_above(InheritedFrom::Subgenre, drawn_change),
            ObjectSetting::of(&SECOND_CHANGE)
                .when_in(returns_changed)
                .from_above(InheritedFrom::Subgenre, drawn_second_change),
        ];
        let shown = entries.iter().map(ObjectSetting::id).collect();
        entries.push(ObjectSetting::of(&WHO_PLAYS));
        ObjectLayout::filed(entries).tab(labels::MSG_WIZARD_FORM_TAB, vec![(None, shown)])
    }
}

/// The Energy the arc gives the section.
fn arc_energy(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    at.section().map_or(PlainValue::Nothing, |section| PlainValue::Whole(section.energy))
}

/// Whether a section comes before the section, so that the band crosses into it.
fn is_joined(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> bool {
    subgenre_entry(at.chart, at.place).is_some()
}

/// How the band crosses into the section: by the fill its join asks for.
fn joined_entry(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    word_or_nothing(subgenre_entry(at.chart, at.place))
}

/// The shape the subgenre gives the section's drums.
fn subgenre_drums(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    word_or_nothing(at.section().map(|section| {
        let pre_chorus = at.chart.subgenre_draws.pre_chorus_drums;
        DrumShape::given(section.part, section.bars(), pre_chorus)
    }))
}

fn returns_changed(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> bool {
    at.returns_changed()
}

/// The changes a person picks a returning verse's first from: half its length is not offered, since a verse's Bars
/// makes its length.
fn picked_changes(_: &ChosenSection, _: &WizardChoicesContext<'_>) -> Vec<ShownChoice> {
    PICKED_CHANGES.iter().map(|change| shown_word(*change)).collect()
}

/// The first change the wizard draws for the returning verse.
fn drawn_change(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    let drawn = at.drawn_changes().first().copied();
    word_or_nothing(Some(drawn.unwrap_or(VerseChange::NewPickups)))
}

/// The second change the wizard draws for the returning verse, or none.
fn drawn_second_change(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    let drawn = at.drawn_changes().get(1).copied();
    word_or_nothing(Some(drawn.map_or(SecondChange::Nothing, SecondChange::Also)))
}

/// A closed set's value offered by its word, shown by it.
fn shown_word<W: ClosedSet>(value: W) -> ShownChoice {
    ShownChoice::word(value.word(), value.word().to_string())
}

impl WizardChoicesContext<'_> {
    /// The section of the song as written at the context's place.
    fn section(&self) -> Option<&Section> {
        self.chart.sections.get(self.place)
    }

    /// Whether the section is a verse that returns with its notes changed: a verse after the first, in a song whose
    /// main tune is not the verse's, since that tune's hook never changes.
    fn returns_changed(&self) -> bool {
        let main_tune_part = self.chart.chorus.as_ref().map(|tune| tune.part);
        self.section().is_some_and(|section| {
            section.part == SectionKind::Verse
                && section.number > 1
                && main_tune_part != Some(SectionKind::Verse)
        })
    }

    /// The changes the wizard draws for the section as a returning verse.
    fn drawn_changes(&self) -> &[VerseChange] {
        self.section()
            .map_or(&[], |section| self.chart.verse_returns.drawn_of_verse(section.number))
    }
}

impl ChosenSection {
    /// A section of a form's kind and bars, everything else left to the wizard.
    pub fn of_form(section: FormSection) -> ChosenSection {
        let mut chosen =
            <ChosenSection as HasLayout<WizardChoicesContext<'_>>>::of(Settings::default());
        // A form's section is a kind of section and bars within a section's limits, so neither is refused.
        let _ = chosen.set(&KIND, Some(section.part));
        let _ = chosen.set(&BARS, Some(section.bars as i64));
        chosen
    }

    /// A section of a written song as a person's own: its kind, bars, players, drums, entry and fade as the song has
    /// them, and the changes the wizard drew for it; its Energy left to the arc.
    pub(crate) fn as_written(section: &Section, chart: &Chart) -> ChosenSection {
        let mut own =
            ChosenSection::of_form(FormSection { part: section.part, bars: section.bars() });
        own.drawn_changes = chart.verse_returns.drawn_of(section).to_vec();
        // The song's own players, drums, entry and fade are values a section takes, so none is refused.
        let _ = own.set(&WHO_PLAYS, Some(section.plays.clone()));
        let _ = own.set(&DRUMS, section.drums);
        let _ = own.set(&ENTERS, section.enters);
        let _ = own.set(&FADE, Some(section.fade));
        own
    }

    /// The section's kind and bars.
    pub(crate) fn section(&self) -> FormSection {
        FormSection { part: self.get(&KIND), bars: self.get(&BARS) as usize }
    }

    /// The changes a verse takes: the person's over the drawn ones, a second that repeats the first left out.
    pub(crate) fn changes_over(&self, drawn: &[VerseChange]) -> Vec<VerseChange> {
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
