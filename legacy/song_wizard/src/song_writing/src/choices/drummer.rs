// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's choices about the drummer: the grid the band and drums play on, the swing, the Energy each of its states
//! starts at, and the drummer's rows of traits, each left out where the subgenre's applies.

use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::labels;

use crate::choices::level_starts::with_starts;
use crate::choices::trait_choice::TraitChoices;
use crate::choices::WizardChoicesContext;
use crate::constants::wizard::ChoiceWord;
use crate::grid::RhythmGrid;
use crate::swing::Swing;

/// The grid the band and the drums play on.
pub(crate) static GRID: Setting<ChoiceKind<RhythmGrid>> =
    Setting::optional(ChoiceWord::GRID, labels::MSG_WIZARD_GRID_LABEL, ChoiceKind::as_written());
/// How much the song swings.
pub(crate) static SWING: Setting<ChoiceKind<Swing>> =
    Setting::optional(ChoiceWord::SWING, labels::MSG_WIZARD_SWING_LABEL, ChoiceKind::as_written());

/// A person's choices about the drummer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrummerChoices {
    settings: Settings,
    traits: TraitChoices,
}

impl DrummerChoices {
    /// The choices for the drummer's rows of traits.
    pub(crate) fn traits(&self) -> &TraitChoices {
        &self.traits
    }

    pub(crate) fn traits_mut(&mut self) -> &mut TraitChoices {
        &mut self.traits
    }
}

impl HasSettings for DrummerChoices {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<WizardChoicesContext<'a>> for DrummerChoices {
    fn of(settings: Settings) -> DrummerChoices {
        DrummerChoices { settings, traits: TraitChoices::default() }
    }

    /// The drummer's choices, as the Drums panel on the Band tab shows them, each the subgenre's where left out, the
    /// Energy its states start at in a column of their own.
    fn layout() -> ObjectLayout<DrummerChoices, WizardChoicesContext<'a>> {
        with_starts(vec![
            ObjectSetting::of(&GRID)
                .inherited_from(InheritedFrom::Subgenre, |_, at: &WizardChoicesContext<'a>| {
                    GRID.kind().to_plain(&at.chart.subgenre.grid)
                }),
            ObjectSetting::of(&SWING)
                .inherited_from(InheritedFrom::Subgenre, |_, at: &WizardChoicesContext<'a>| {
                    SWING.kind().to_plain(&at.chart.subgenre.swing)
                }),
        ])
    }
}
