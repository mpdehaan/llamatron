// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the backend compiles a built-in instrument from beside its sound as it plays: the submixer it plays into and
//! where it stands between the speakers, which the instrument holds, and the note its drum is tuned from and the lines
//! a speech synth says, which the set gives; each declared once here, for the instrument that holds it and for the patch the backend compiles.

use llamatron_core::data::Data;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::text_lines::TextLinesKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::ValueError;
use llamatron_midi::MAX_MIDI_NUMBER;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, marks, synths};

use crate::constants::spec;
use crate::mixers::{FIRST_SUBMIXER, SUBMIXERS};
use crate::pictures::PicturePlan;
use crate::synth::oscillators::{self, Suitability};
use crate::synth::sound::SynthSound;

/// Where an instrument stands between the speakers: hard left, the middle, hard right.
const LEFTMOST_PAN: i64 = 0;
pub const CENTER_PAN: i64 = 50;
pub const RIGHTMOST_PAN: i64 = 100;

/// How an instrument's output is drawn: as the frequencies in what it plays now, over where it is between the speakers.
pub const OUTPUT_PICTURE_PLAN: PicturePlan = PicturePlan::Spectrum;

/// Where an instrument stands in the stereo field, from hard left to hard right.
pub static PAN: Setting<WholeKind> =
    Setting::new(spec::PAN, synths::MSG_PAN_LABEL, WholeKind::between(LEFTMOST_PAN, RIGHTMOST_PAN))
        .defaulting_to(CENTER_PAN)
        .error_text(errors::ERR_BAD_PAN)
        .drawn(ControlKind::GAUGE)
        .formatted_as(Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT));
/// The submixer a built-in synth or FluidSynth plays into, counted from 1.
pub static MIXER: Setting<WholeKind> = Setting::new(
    spec::MIXER,
    synths::MSG_MIXER_LABEL,
    WholeKind::between(FIRST_SUBMIXER, SUBMIXERS as i64),
)
.defaulting_to(FIRST_SUBMIXER)
.error_text(errors::ERR_BAD_MIXER)
.drawn(ControlKind::GAUGE)
.formatted_as(Format::filled(synths::MSG_NUMBER_SHOWN, fill::NUMBER));
/// The MIDI note a drum plays at its own pitch, the set's drum tuning; none where the sound plays no drum.
pub static TUNED_FROM: Setting<WholeKind> = Setting::optional(
    spec::TUNED_FROM,
    synths::MSG_TUNED_FROM_LABEL,
    WholeKind::between(0, MAX_MIDI_NUMBER),
);

/// The lines a speech synth says, each bar line naming one by its place among them: every line the set's patterns give
/// (`Setlist::words_lines`); none for a set with no Words.
pub static WORDS: Setting<TextLinesKind> =
    Setting::new(spec::WORDS, synths::MSG_SAID_LINES_LABEL, TextLinesKind);

/// What the set gives a built-in instrument's sound beside the instrument's own: the note a drum is tuned from, every
/// line its notes can say (`Setlist::words_lines`), and its effect blocks as they play where they differ from its own,
/// as a plugin effect's do.
pub struct SetGiven {
    pub drums_from: i64,
    pub words: Vec<String>,
    pub effect_blocks: Option<Vec<Data>>,
}

/// What the backend compiles beside a built-in instrument's sound.
#[derive(Clone, Debug, PartialEq)]
pub struct InstrumentSpec {
    settings: Settings,
}

impl InstrumentSpec {
    /// A sound as the backend compiles it, with the submixer and the pan of its instrument beside it; a drum plays at
    /// its own pitch on the set's drum tuning note, refused where that is no MIDI note; a speech synth says the set's
    /// lines.
    pub fn written(
        sound: &SynthSound,
        instrument: &impl HasSettings,
        given: SetGiven,
    ) -> Result<Data, ValueError> {
        let is_drum = oscillators::range(&sound.part_type(spec::OSCILLATORS)) == Suitability::Drum;
        let mut beside = InstrumentSpec::from_data(&instrument.settings().to_data());
        beside.set(&TUNED_FROM, is_drum.then_some(given.drums_from))?;
        beside.set(&WORDS, Some(given.words).filter(|lines| !lines.is_empty()))?;
        let mut written = sound.played();
        if let Some(blocks) = given.effect_blocks {
            written.set(spec::EFFECTS, Data::List(blocks));
        }
        written.set_all(&beside.to_data());
        Ok(written)
    }
}

impl HasSettings for InstrumentSpec {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for InstrumentSpec {
    fn of(settings: Settings) -> InstrumentSpec {
        InstrumentSpec { settings }
    }

    fn layout() -> ObjectLayout<InstrumentSpec> {
        ObjectLayout::filed(vec![
            ObjectSetting::of(&MIXER),
            ObjectSetting::of(&PAN),
            ObjectSetting::of(&TUNED_FROM),
            ObjectSetting::of(&WORDS),
        ])
    }
}
