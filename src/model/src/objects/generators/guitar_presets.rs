// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of an Accompaniment's guitar: each a ready-made bar with the settings that go with it. Which one a guitar
//! plays is worked out from its settings, which alone the set saves, so that a preset chosen is its settings written,
//! and a guitar whose settings a person changed plays none.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::synths::MSG_PRESET_LABEL;
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;

use crate::file::constants::file_format::AccompanimentWords;
use crate::objects::choices::guitar::SingleNotes;
use crate::objects::generators::accompaniment::{
    ready_bar, FADE, LET_RING, POSITION, SINGLE_NOTES, SPREAD, STRINGS, TUNING,
};
use crate::objects::generators::ready_bars::{ReadyBar, READY_BARS};
use crate::objects::generators::{GeneratorSettings, GeneratorSettingsContext};

/// The preset that the guitar plays, by its name; nothing where it plays none. It is a second reading of the guitar's
/// bar, so it has the bar's word, and no word of its own in the file.
pub static PRESET: Setting<TypedTextKind> =
    Setting::optional(AccompanimentWords::BAR, MSG_PRESET_LABEL, TypedTextKind);

/// The settings that a preset sets besides its bar, each left out where the preset plays it at its default.
#[derive(Clone, Copy, Debug)]
pub struct GuitarSetup {
    pub tuning: Option<OpenTuning>,
    pub position: Option<i64>,
    pub strings: Option<i64>,
    pub single_notes: Option<SingleNotes>,
    pub let_ring: Option<bool>,
    pub spread: Option<i64>,
    pub fade: Option<i64>,
}

impl GuitarSetup {
    /// Every setting at its default.
    pub const DEFAULTS: GuitarSetup = GuitarSetup {
        tuning: None,
        position: None,
        strings: None,
        single_notes: None,
        let_ring: None,
        spread: None,
        fade: None,
    };

    /// Sets a guitar's settings to these.
    fn load(&self, guitar: &mut GeneratorSettings) -> Result<(), ValueError> {
        guitar.set(&TUNING, self.tuning)?;
        guitar.set(&POSITION, self.position)?;
        guitar.set(&STRINGS, self.strings)?;
        guitar.set(&SINGLE_NOTES, self.single_notes)?;
        guitar.set(&LET_RING, self.let_ring)?;
        guitar.set(&SPREAD, self.spread)?;
        guitar.set(&FADE, self.fade)
    }

    /// Whether a guitar's settings are these already, so that setting them changes nothing.
    fn is_loaded(&self, guitar: &GeneratorSettings) -> bool {
        let mut loaded = guitar.clone();
        self.load(&mut loaded).is_ok() && loaded.to_data() == guitar.to_data()
    }
}

/// The preset that a guitar plays: the one whose bar it plays, with the settings that go with it where the preset has
/// some.
fn played_preset(guitar: &GeneratorSettings) -> Option<&'static ReadyBar> {
    let bar = ready_bar(guitar)?;
    let is_played = |preset: &&ReadyBar| {
        preset.has_same_bar(bar) && preset.setup.is_none_or(|setup| setup.is_loaded(guitar))
    };
    READY_BARS.iter().find(is_played)
}

/// Sets a guitar to a preset: its bar, and the settings that go with it where the preset has some.
fn load_preset(guitar: &mut GeneratorSettings, preset: &ReadyBar) -> Result<(), ValueError> {
    preset.load(guitar)?;
    preset.setup.map_or(Ok(()), |setup| setup.load(guitar))
}

/// Preset's entry: the presets by name, the one chosen loaded, those stepped through one undo step.
pub(crate) fn preset_entry() -> ObjectSetting<GeneratorSettings, GeneratorSettingsContext> {
    ObjectSetting::with_access(&PRESET, preset_access)
        .again()
        .offering(presets_offered)
        .in_name_order()
        .not_cleared()
        .joining_steps()
}

/// The preset read from the guitar's settings, and chosen by writing them.
fn preset_access() -> ValueAccess<GeneratorSettings> {
    let own = |guitar: &GeneratorSettings| {
        let played = played_preset(guitar);
        played.map_or(PlainValue::Nothing, |preset| PlainValue::Text(preset.shown.to_string()))
    };
    let store = |guitar: &mut GeneratorSettings, plain: &PlainValue| {
        let name = plain.choice_key();
        let chosen = READY_BARS.iter().find(|preset| name.as_deref() == Some(preset.shown));
        load_preset(guitar, chosen.ok_or_else(ValueError::wrong_kind)?)
    };
    ValueAccess::plain(own, store, own)
}

/// Every preset, by its name.
fn presets_offered(_: &GeneratorSettings, _: &GeneratorSettingsContext) -> Vec<LabeledChoice> {
    let offered = |preset: &ReadyBar| LabeledChoice::word(preset.shown, preset.shown.to_string());
    READY_BARS.iter().map(offered).collect()
}
