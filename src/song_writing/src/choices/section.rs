// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A section of a person's own form: its kind and bars, and what a person chose of its Energy and its direction, its
//! drums, its transition, its fade and, for a verse that returns, its variations; with the switches of the players in it,
//! and the variations the wizard drew for it when the form became a person's.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::chart::{Chart, Fade, Section, SectionKind};
use crate::choices::section_player::{SectionPlayer, SectionPlayers};
use crate::choices::{word_or_nothing, WizardChoicesContext};
use crate::constants::tabs::FORM_TAB;
use crate::constants::wizard::ChoiceWord;
use crate::energy::{EnergyDirection, LEAST_ENERGY, MOST_ENERGY};
use crate::form::{FormSection, FEWEST_BARS, MOST_BARS};
use crate::returns::{SecondVariation, VerseVariation, PICKED_VARIATIONS};
use crate::writing::fills::SectionTransition;
use crate::writing::section_drums::DrumShape;
use crate::writing::subgenre_transition;

/// The kind of section.
pub(crate) static KIND: Setting<ChoiceKind<SectionKind>> =
    Setting::new(ChoiceWord::KIND, labels::MSG_KIND_LABEL, ChoiceKind::as_written());
/// How many bars a section lasts where nothing says otherwise: a phrase of eight.
const USUAL_BARS: i64 = 8;
/// How many bars the section lasts.
pub(crate) static BARS: Setting<WholeKind> = Setting::new(
    ChoiceWord::BARS,
    labels::MSG_WIZARD_BARS_LABEL,
    WholeKind::between(FEWEST_BARS as i64, MOST_BARS as i64),
)
.defaulting_to(USUAL_BARS);
/// The section's Energy; the energy curve's where it is left out.
pub(crate) static ENERGY: Setting<WholeKind> = Setting::optional(
    ChoiceWord::ENERGY,
    labels::MSG_WIZARD_ENERGY_LABEL,
    WholeKind::between(LEAST_ENERGY, MOST_ENERGY),
)
.drawn(ControlKind::GAUGE);
/// Whether the band's loudness rises or falls through the section; the usual way of its kind where it is left out.
pub(crate) static DIRECTION: Setting<ChoiceKind<EnergyDirection>> = Setting::optional(
    ChoiceWord::DIRECTION,
    labels::MSG_WIZARD_DIRECTION_LABEL,
    ChoiceKind::as_written(),
);
/// How the drums shape the section; the subgenre's for its kind where it is left out.
pub(crate) static DRUMS: Setting<ChoiceKind<DrumShape>> = Setting::optional(
    ChoiceWord::DRUMS,
    labels::MSG_WIZARD_SECTION_DRUMS_LABEL,
    ChoiceKind::as_written(),
);
/// How the band crosses into the section; the fill its join asks for where it is left out.
pub(crate) static TRANSITION: Setting<ChoiceKind<SectionTransition>> = Setting::optional(
    ChoiceWord::TRANSITION,
    labels::MSG_WIZARD_TRANSITION_LABEL,
    ChoiceKind::as_written(),
);
/// Whether the section fades in or out; not at all where it is left out.
pub(crate) static FADE: Setting<ChoiceKind<Fade>> =
    Setting::new(ChoiceWord::FADE, labels::MSG_WIZARD_FADES_LABEL, ChoiceKind::as_written())
        .defaulting_to(Fade::Not);
/// A returning verse's first variation; the wizard's draw where it is left out.
pub(crate) static VARIATION: Setting<ChoiceKind<VerseVariation>> = Setting::optional(
    ChoiceWord::VARIATION,
    labels::MSG_WIZARD_VARIATION_LABEL,
    ChoiceKind::as_written(),
);
/// A returning verse's second variation, or none; the wizard's draw where it is left out.
pub(crate) static SECOND_VARIATION: Setting<ChoiceKind<SecondVariation>> = Setting::optional(
    ChoiceWord::SECOND_VARIATION,
    labels::MSG_WIZARD_SECOND_VARIATION_LABEL,
    ChoiceKind::as_written(),
);

/// A section of a person's own form.
#[derive(Clone, Debug, PartialEq)]
pub struct ChosenSection {
    settings: Settings,
    players: SectionPlayers,
    /// The variations the wizard drew for the section as a returning verse when the form became a person's, kept so
    /// that the song does not change under an edit elsewhere; empty where the wizard draws them.
    drawn_variations: Vec<VerseVariation>,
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
        ChosenSection { settings, players: SectionPlayers::default(), drawn_variations: Vec::new() }
    }

    /// A section's choices, as its panel on the Form tab shows them.
    fn layout() -> ObjectLayout<ChosenSection, WizardChoicesContext<'a>> {
        let entries = vec![
            ObjectSetting::of(&KIND),
            ObjectSetting::of(&BARS),
            ObjectSetting::of(&ENERGY).inherited_from(InheritedFrom::EnergyCurve, curve_energy),
            ObjectSetting::of(&DIRECTION).inherited_from(InheritedFrom::Subgenre, |own, _| {
                word_or_nothing(Some(EnergyDirection::of_part(own.get(&KIND))))
            }),
            ObjectSetting::of(&TRANSITION)
                .when_in(is_joined)
                .inherited_from(InheritedFrom::Energy, joined_transition),
            ObjectSetting::of(&FADE),
            ObjectSetting::of(&DRUMS).inherited_from(InheritedFrom::Subgenre, subgenre_drums),
            ObjectSetting::of(&VARIATION)
                .when_in(returns_varied)
                .offering(picked_variations)
                .inherited_from(InheritedFrom::Subgenre, drawn_variation),
            ObjectSetting::of(&SECOND_VARIATION)
                .when_in(returns_varied)
                .inherited_from(InheritedFrom::Subgenre, drawn_second_variation),
        ];
        ObjectLayout::column(FORM_TAB, entries)
    }
}

/// The Energy the energy curve gives the section.
fn curve_energy(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    at.section().map_or(PlainValue::Nothing, |section| PlainValue::Whole(section.curve_energy))
}

/// Whether a section comes before the section, so that the band crosses into it.
fn is_joined(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> bool {
    subgenre_transition(at.chart, at.place).is_some()
}

/// How the band crosses into the section: by the fill its join asks for.
fn joined_transition(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    word_or_nothing(subgenre_transition(at.chart, at.place))
}

/// The shape the subgenre gives the section's drums.
fn subgenre_drums(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    word_or_nothing(at.section().map(|section| {
        let pre_chorus = at.chart.subgenre_draws.pre_chorus_drums;
        DrumShape::given(section.part, section.bars(), pre_chorus)
    }))
}

fn returns_varied(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> bool {
    at.returns_varied()
}

/// The variations a person picks a returning verse's first from: half length is not offered, since a verse's Bars
/// makes its length.
fn picked_variations(_: &ChosenSection, _: &WizardChoicesContext<'_>) -> Vec<LabeledChoice> {
    PICKED_VARIATIONS.iter().map(|variation| shown_word(*variation)).collect()
}

/// The first variation the wizard draws for the returning verse.
fn drawn_variation(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    let drawn = at.drawn_variations().first().copied();
    word_or_nothing(Some(drawn.unwrap_or(VerseVariation::NewPickups)))
}

/// The second variation the wizard draws for the returning verse, or none.
fn drawn_second_variation(_: &ChosenSection, at: &WizardChoicesContext<'_>) -> PlainValue {
    let drawn = at.drawn_variations().get(1).copied();
    word_or_nothing(Some(drawn.map_or(SecondVariation::Nothing, SecondVariation::Also)))
}

/// A closed set's value offered by its word, shown by it.
fn shown_word<W: ClosedSet>(value: W) -> LabeledChoice {
    LabeledChoice::word(value.word(), value.word().to_string())
}

impl WizardChoicesContext<'_> {
    /// The section of the song as written at the context's place.
    fn section(&self) -> Option<&Section> {
        self.chart.sections.get(self.place)
    }

    /// Whether the section is a verse that returns with its notes changed: a verse after the first, in a song whose
    /// main tune is not the verse's, since that tune's hook never changes.
    fn returns_varied(&self) -> bool {
        let main_tune_part = self.chart.chorus.as_ref().map(|tune| tune.plan.part);
        self.section().is_some_and(|section| {
            section.part == SectionKind::Verse
                && section.number > 1
                && main_tune_part != Some(SectionKind::Verse)
        })
    }

    /// The variations the wizard draws for the section as a returning verse.
    fn drawn_variations(&self) -> &[VerseVariation] {
        self.section()
            .map_or(&[], |section| self.chart.verse_returns.drawn_of_verse(section.number))
    }
}

impl ChosenSection {
    /// A section of a form's kind and bars, everything else left to the wizard.
    pub fn of_form(section: FormSection) -> ChosenSection {
        let mut chosen =
            <ChosenSection as HasLayout<WizardChoicesContext<'_>>>::of(Settings::default());
        chosen.put(&KIND, Some(section.part));
        // The program's own value, the wizard's form's bars, so a refusal is not guarded against.
        let _ = chosen.set(&BARS, Some(section.bars as i64));
        chosen
    }

    /// A section of a written song as a person's own: its kind, bars, players, drums, transition and fade as the song
    /// has them, and the variations the wizard drew for it; its Energy left to the energy curve.
    pub(crate) fn as_written(section: &Section, chart: &Chart) -> ChosenSection {
        let mut own =
            ChosenSection::of_form(FormSection { part: section.part, bars: section.bars() });
        own.drawn_variations = chart.verse_returns.drawn_of(section).to_vec();
        own.players = SectionPlayers::new(&section.plays);
        own.put(&DRUMS, section.drums);
        own.put(&TRANSITION, section.transition);
        own.put(&FADE, Some(section.fade));
        own
    }

    /// Whether a person switched each player on or off in the section, the drummer after the band.
    pub(crate) fn plays(&self) -> Vec<Option<bool>> {
        self.players.plays()
    }

    /// The switch of the player at a place, the drummer's after the band's.
    pub fn player(&self, place: usize) -> SectionPlayer {
        self.players.at(place)
    }

    /// The switch of the player at a place, to change.
    pub fn player_mut(&mut self, place: usize) -> &mut SectionPlayer {
        self.players.at_mut(place)
    }

    /// How the band's loudness moves through the section: as a person chose, else the usual way of its kind.
    pub(crate) fn direction(&self) -> EnergyDirection {
        self.own(&DIRECTION).unwrap_or(EnergyDirection::of_part(self.get(&KIND)))
    }

    /// The section's kind and bars.
    pub(crate) fn section(&self) -> FormSection {
        FormSection { part: self.get(&KIND), bars: self.get(&BARS) as usize }
    }

    /// The variations a verse takes: the person's over the drawn ones, a second that repeats the first left out.
    pub(crate) fn variations_over(&self, drawn: &[VerseVariation]) -> Vec<VerseVariation> {
        let drawn_first = drawn.first().copied().unwrap_or(VerseVariation::NewPickups);
        let first = self.own(&VARIATION).unwrap_or(drawn_first);
        let second = match self.own(&SECOND_VARIATION) {
            Some(SecondVariation::Also(variation)) => Some(variation),
            Some(SecondVariation::Nothing) => None,
            None => drawn.get(1).copied(),
        };
        let mut variations = vec![first];
        variations.extend(second.filter(|variation| *variation != first));
        variations
    }

    /// The variations stored for the section when the form became a person's, else the ones drawn now.
    pub(crate) fn kept_or(&self, drawn: Vec<VerseVariation>) -> Vec<VerseVariation> {
        if self.drawn_variations.is_empty() {
            drawn
        } else {
            self.drawn_variations.clone()
        }
    }
}
