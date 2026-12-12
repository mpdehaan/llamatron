// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's choices about the drummer: the grid the band and drums play on, the swing, the drummer's feel and how the
//! drummer fills, each left out where the subgenre's stands.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::labels;

use crate::choices::WizardChoicesContext;
use crate::constants::wizard::ChoiceWord;
use crate::drums::{DrumFeel, FillStyle};
use crate::grid::RhythmGrid;
use crate::swing::Swing;

/// The grid the band and the drums play on.
pub(crate) static GRID: SettingDeclaration<ChoiceKind<RhythmGrid>> = SettingDeclaration::optional(
    ChoiceWord::GRID,
    labels::MSG_WIZARD_GRID_LABEL,
    ChoiceKind::as_written(),
);
/// How much the song swings.
pub(crate) static SWING: SettingDeclaration<ChoiceKind<Swing>> = SettingDeclaration::optional(
    ChoiceWord::SWING,
    labels::MSG_WIZARD_SWING_LABEL,
    ChoiceKind::as_written(),
);
/// Where the drummer sits against the beat.
pub(crate) static FEEL: SettingDeclaration<ChoiceKind<DrumFeel>> = SettingDeclaration::optional(
    ChoiceWord::FEEL,
    labels::MSG_WIZARD_FEEL_LABEL,
    ChoiceKind::as_written(),
);
/// How the drummer fills.
pub(crate) static FILLS: SettingDeclaration<ChoiceKind<FillStyle>> = SettingDeclaration::optional(
    ChoiceWord::FILLS,
    labels::MSG_WIZARD_FILLS_LABEL,
    ChoiceKind::as_written(),
);

/// A person's choices about the drummer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrummerChoices {
    settings: Settings,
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
        DrummerChoices { settings }
    }

    /// The drummer's choices, as the Drums panel on the Band tab shows them, each the subgenre's where left out.
    fn layout() -> ObjectLayout<DrummerChoices, WizardChoicesContext<'a>> {
        ObjectLayout::column(
            labels::MSG_WIZARD_BAND_TAB,
            vec![
                ObjectSetting::of(&GRID).from_above(InheritedFrom::Subgenre, |_, at| {
                    GRID.kind().to_plain(&at.chart.subgenre.grid)
                }),
                ObjectSetting::of(&SWING).from_above(InheritedFrom::Subgenre, |_, at| {
                    SWING.kind().to_plain(&at.chart.subgenre.swing)
                }),
                ObjectSetting::of(&FEEL).from_above(InheritedFrom::Subgenre, |_, at| {
                    FEEL.kind().to_plain(&at.chart.subgenre.drums.feel)
                }),
                ObjectSetting::of(&FILLS).from_above(InheritedFrom::Subgenre, |_, at| {
                    FILLS.kind().to_plain(&at.chart.subgenre.drums.fills)
                }),
            ],
        )
    }
}
