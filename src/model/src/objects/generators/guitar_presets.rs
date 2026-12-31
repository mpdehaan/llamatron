// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of an Accompaniment's guitar: each a ready-made bar with the settings that go with it. Which one a guitar
//! plays is worked out from its settings, which alone the set saves, so that a preset chosen is its settings written,
//! and a guitar whose settings a person changed plays none.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::synths::MSG_PRESET_LABEL;
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;
use llamatron_synthesis::synth::oscillators::NotePlacer;

use crate::file::constants::file_format::AccompanimentWords;
use crate::objects::choices::guitar::SingleNotes;
use crate::objects::generators::accompaniment::{
    ready_bar, CHORDS_SWITCH, FADE, LET_RING, POSITION, SINGLE_NOTES, SPREAD, STRINGS,
    STROKES_SWITCH, TUNING,
};
use crate::objects::generators::ready_bars::{ReadyBar, AS_WRITTEN_BAR, READY_BARS};
use crate::objects::generators::{GeneratorSettings, GeneratorSettingsContext, ENABLED};

/// The preset that the guitar plays, by its name; nothing where it plays none. It is a second reading of the guitar's
/// bar, so it has the bar's word, and no word of its own in the file.
pub static PRESET: Setting<TypedTextKind> =
    Setting::optional(AccompanimentWords::BAR, MSG_PRESET_LABEL, TypedTextKind);

/// The settings that a preset sets besides its bar, each left out where the preset plays it at its default, and which of
/// the guitar's two hands it turns on.
#[derive(Clone, Copy, Debug)]
pub struct GuitarSetup {
    pub tuning: Option<OpenTuning>,
    pub position: Option<i64>,
    pub strings: Option<i64>,
    pub single_notes: Option<SingleNotes>,
    pub let_ring: Option<bool>,
    pub spread: Option<i64>,
    pub fade: Option<i64>,
    pub has_chords_on: bool,
    pub has_strokes_on: bool,
}

impl GuitarSetup {
    /// Every setting at its default, both hands on.
    pub const DEFAULTS: GuitarSetup = GuitarSetup {
        tuning: None,
        position: None,
        strings: None,
        single_notes: None,
        let_ring: None,
        spread: None,
        fade: None,
        has_chords_on: true,
        has_strokes_on: true,
    };

    /// Sets a guitar's settings to these.
    fn load(&self, guitar: &mut GeneratorSettings) -> Result<(), ValueError> {
        guitar.set(&TUNING, self.tuning)?;
        guitar.set(&POSITION, self.position)?;
        guitar.set(&STRINGS, self.strings)?;
        guitar.set(&SINGLE_NOTES, self.single_notes)?;
        guitar.set(&LET_RING, self.let_ring)?;
        guitar.set(&SPREAD, self.spread)?;
        guitar.set(&FADE, self.fade)?;
        guitar.set(&CHORDS_SWITCH, Some(self.has_chords_on))?;
        guitar.set(&STROKES_SWITCH, Some(self.has_strokes_on))
    }

    /// Whether a guitar plays by these settings already, so that setting them changes nothing that it plays.
    fn is_loaded(&self, guitar: &GeneratorSettings) -> bool {
        let mut loaded = guitar.clone();
        self.load(&mut loaded).is_ok()
            && loaded.get(&TUNING) == guitar.get(&TUNING)
            && data_without_tuning(loaded) == data_without_tuning(guitar.clone())
    }

    /// Whether a guitar may be set to these where its notes are placed as given: whether the instrument can be in the
    /// tuning, where the settings name one.
    fn fits(&self, placer: Option<&NotePlacer>) -> bool {
        match (self.tuning, placer) {
            (Some(tuning), Some(placer)) => placer.can_be_in(tuning),
            _ => true,
        }
    }
}

/// A guitar's settings as its file writes them, the tuning left out.
fn data_without_tuning(mut guitar: GeneratorSettings) -> Data {
    guitar.unset(&TUNING);
    guitar.to_data()
}

/// The preset that a guitar plays: the one that plays what is written where neither hand is on, else the one whose bar it
/// plays, with the settings that go with it where the preset has some.
fn played_preset(guitar: &GeneratorSettings) -> Option<&'static ReadyBar> {
    if !guitar.get(&CHORDS_SWITCH) && !guitar.get(&STROKES_SWITCH) {
        return Some(&AS_WRITTEN_BAR);
    }
    let bar = ready_bar(guitar)?;
    let is_played = |preset: &&ReadyBar| {
        preset.has_same_bar(bar) && preset.setup.is_none_or(|setup| setup.is_loaded(guitar))
    };
    READY_BARS.iter().find(is_played)
}

/// Sets a guitar to a preset and turns it on: its bar, and the settings that go with it where the preset has some, else
/// both hands on, without which the bar is not heard.
pub(crate) fn load_preset(
    guitar: &mut GeneratorSettings,
    preset: &ReadyBar,
) -> Result<(), ValueError> {
    guitar.set(&ENABLED, Some(true))?;
    preset.load(guitar)?;
    match preset.setup {
        Some(setup) => setup.load(guitar)?,
        None => {
            guitar.set(&CHORDS_SWITCH, Some(true))?;
            guitar.set(&STROKES_SWITCH, Some(true))?;
        }
    }
    Ok(())
}

/// Preset's entry: the presets by name, the one chosen loaded, those stepped through one undo step.
pub(crate) fn preset_entry() -> ObjectSetting<GeneratorSettings, GeneratorSettingsContext> {
    ObjectSetting::with_access(&PRESET, preset_access)
        .again()
        .offering(presets_offered)
        .in_name_order()
        .not_cleared()
        .not_switched_off()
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

/// Every preset that the track's instrument can play, by its name.
fn presets_offered(
    _: &GeneratorSettings,
    context: &GeneratorSettingsContext,
) -> Vec<LabeledChoice> {
    let fits =
        |preset: &&ReadyBar| preset.setup.is_none_or(|setup| setup.fits(context.placer.as_ref()));
    let offered = |preset: &ReadyBar| LabeledChoice::word(preset.shown, preset.shown.to_string());
    READY_BARS.iter().filter(fits).map(offered).collect()
}
