// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of the Style generator in keys/band mode. A setting that is left out plays as the figure's row says.

use std::ops::RangeInclusive;

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectSetting};
use llamatron_core::editing::format::{Format, ReadoutKind};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_midi::{MAX_MIDI_NUMBER, MIN_MIDI_NUMBER};
use llamatron_strings::text::fill;
use llamatron_strings::{figures as texts, marks, shown};

use crate::file::constants::file_format::AccompanimentWords as Words;
use crate::objects::choices::figure::{
    ChordNotes, FigureFollows, FigureVoicing, LeadIn, LowNotes, Subdivision, CHORD_NOTES_NAMES,
    FIGURE_FOLLOWS_NAMES, FIGURE_VOICING_NAMES, LEAD_IN_NAMES, LOW_NOTES_NAMES, SUBDIVISION_NAMES,
};
use crate::objects::generators::accompaniment::{plays_keys_band, STYLE};
use crate::objects::generators::figures::{figure_of, FigurePart, StyleFigure, STYLE_CHOICES};
use crate::objects::generators::{
    GeneratorSettings, GeneratorSettingsContext, CHORDS_FROM, FOLLOW_BY,
};

const TWO_BARS: i64 = 2;
const FOUR_BARS: i64 = 4;
const FIGURE_LENGTHS: [i64; 3] = [1, TWO_BARS, FOUR_BARS];

pub static FIGURE_BARS: Setting<ListedNumberKind> = Setting::optional(
    Words::FIGURE_BARS,
    texts::MSG_FIGURE_LENGTH_LABEL,
    ListedNumberKind::shown_by(&FIGURE_LENGTHS, bars_shown),
);
pub static SUBDIVISION: Setting<ChoiceKind<Subdivision>> = Setting::optional(
    Words::SUBDIVISION,
    texts::MSG_SUBDIVISION_LABEL,
    ChoiceKind::named(SUBDIVISION_NAMES),
);
pub static LEAD_IN: Setting<ChoiceKind<LeadIn>> =
    Setting::optional(Words::LEAD_IN, texts::MSG_LEAD_IN_LABEL, ChoiceKind::named(LEAD_IN_NAMES));
pub static CHORD_NOTES: Setting<ChoiceKind<ChordNotes>> = Setting::new(
    Words::CHORD_NOTES,
    texts::MSG_CHORD_NOTES_LABEL,
    ChoiceKind::named(CHORD_NOTES_NAMES),
)
.defaulting_to(ChordNotes::Three);
pub static VOICING: Setting<ChoiceKind<FigureVoicing>> = Setting::new(
    Words::VOICING,
    texts::MSG_FIGURE_VOICING_LABEL,
    ChoiceKind::named(FIGURE_VOICING_NAMES),
);
pub static FOLLOWS: Setting<ChoiceKind<FigureFollows>> = Setting::new(
    Words::FOLLOWS,
    texts::MSG_FIGURE_FOLLOWS_LABEL,
    ChoiceKind::named(FIGURE_FOLLOWS_NAMES),
);
pub static LOW_NOTES: Setting<ChoiceKind<LowNotes>> =
    Setting::new(Words::LOW_NOTES, texts::MSG_LOW_NOTES_LABEL, ChoiceKind::named(LOW_NOTES_NAMES));
pub static LOWEST_NOTE: Setting<WholeKind> =
    midi_note(Words::LOWEST_NOTE, texts::MSG_LOWEST_NOTE_LABEL, MIN_MIDI_NUMBER);
pub static HIGHEST_NOTE: Setting<WholeKind> =
    midi_note(Words::HIGHEST_NOTE, texts::MSG_HIGHEST_NOTE_LABEL, MAX_MIDI_NUMBER);
pub static LOWEST_THIRD: Setting<WholeKind> =
    midi_note(Words::LOWEST_THIRD, texts::MSG_LOWEST_THIRD_LABEL, MIN_MIDI_NUMBER);

const fn midi_note(name: &'static str, label: &'static str, default: i64) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(MIN_MIDI_NUMBER, MAX_MIDI_NUMBER))
        .defaulting_to(default)
        .drawn(ControlKind::GAUGE)
        .formatted_as(
            Format::filled(marks::MSG_KEYSWITCH_NOTE, fill::NUMBER)
                .measured(fill::NAME, ReadoutKind::NoteName),
        )
}

fn bars_shown(bars: i64) -> String {
    shown::bars(Rational::whole(bars.into()))
}

pub fn figure(settings: &GeneratorSettings) -> &'static StyleFigure {
    figure_of(settings.get(&STYLE))
}

pub fn figure_bars(settings: &GeneratorSettings) -> i64 {
    settings.own(&FIGURE_BARS).unwrap_or(figure(settings).bars)
}

pub fn subdivision(settings: &GeneratorSettings) -> Subdivision {
    settings.own(&SUBDIVISION).unwrap_or(figure(settings).grid)
}

pub fn lead_in(settings: &GeneratorSettings) -> LeadIn {
    settings.own(&LEAD_IN).unwrap_or(figure(settings).lead_in.kind)
}

fn plays_strikes(settings: &GeneratorSettings) -> bool {
    !repeats_first_bars(settings)
}

fn plays_chords(settings: &GeneratorSettings) -> bool {
    plays_strikes(settings) && figure(settings).part == FigurePart::Chords
}

fn repeats_first_bars(settings: &GeneratorSettings) -> bool {
    figure(settings).is_first_bars()
}

fn lowest_notes(settings: &GeneratorSettings, _: &GeneratorSettingsContext) -> RangeInclusive<i64> {
    MIN_MIDI_NUMBER..=settings.get(&HIGHEST_NOTE)
}

fn highest_notes(
    settings: &GeneratorSettings,
    _: &GeneratorSettingsContext,
) -> RangeInclusive<i64> {
    settings.get(&LOWEST_NOTE)..=MAX_MIDI_NUMBER
}

/// The box of the figure.
pub(crate) fn figure_settings() -> Vec<SettingId> {
    vec![
        STYLE.id(),
        FIGURE_BARS.id(),
        LOWEST_NOTE.id(),
        HIGHEST_NOTE.id(),
        SUBDIVISION.id(),
        LEAD_IN.id(),
        LOW_NOTES.id(),
    ]
}

/// The box of the chords.
pub(crate) fn chord_settings() -> Vec<SettingId> {
    vec![
        CHORDS_FROM.id(),
        FOLLOWS.id(),
        LOWEST_THIRD.id(),
        CHORD_NOTES.id(),
        VOICING.id(),
        FOLLOW_BY.id(),
    ]
}

pub(crate) fn style_entry() -> ObjectSetting<GeneratorSettings, GeneratorSettingsContext> {
    ObjectSetting::of(&STYLE).offering(|_, _| STYLE_CHOICES.clone()).when(plays_keys_band)
}

/// Every setting but Style and Chords from, in the order of the file. A setting that the style does not use is gray and
/// not hidden: the page works out the room of its boxes from every choice that hides a row, which takes long with as
/// many styles as there are.
pub(crate) fn entries() -> Vec<ObjectSetting<GeneratorSettings, GeneratorSettingsContext>> {
    let entries = vec![
        ObjectSetting::of(&FIGURE_BARS)
            .defaulting_by(|settings, _| PlainValue::Whole(figure_bars(settings))),
        ObjectSetting::of(&SUBDIVISION)
            .defaulting_by(|settings, _| PlainValue::Text(subdivision(settings).word().to_string()))
            .used_while(plays_strikes),
        ObjectSetting::of(&LEAD_IN)
            .defaulting_by(|settings, _| PlainValue::Text(lead_in(settings).word().to_string()))
            .used_while(plays_strikes),
        ObjectSetting::of(&FOLLOWS).used_while(plays_strikes),
        ObjectSetting::of(&FOLLOW_BY).used_while(repeats_first_bars),
        ObjectSetting::of(&CHORD_NOTES).used_while(plays_chords),
        ObjectSetting::of(&VOICING).used_while(plays_chords),
        ObjectSetting::of(&LOWEST_NOTE).ranged(lowest_notes),
        ObjectSetting::of(&HIGHEST_NOTE).ranged(highest_notes),
        ObjectSetting::of(&LOWEST_THIRD).used_while(plays_strikes),
        ObjectSetting::of(&LOW_NOTES).used_while(plays_strikes),
    ];
    entries.into_iter().map(|entry| entry.when(plays_keys_band)).collect()
}
