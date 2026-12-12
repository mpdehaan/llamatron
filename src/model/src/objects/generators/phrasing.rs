// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Phrasing generator's settings, each declared once and reached through its declaration (`phrasing.get(&BREATH)`):
//! how long a line lasts, the breath after it, how far its loudness rises and falls, and whether its notes run together
//! or apart; and its layout, in its file's order.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::step::ListedNumber;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::generator_texts::phrasing;

use crate::file::constants::file_format::SetlistWords;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{GeneratorSettings, ENABLED};

/// The bars a line may last, a two-bar line where the Phrasing names none.
const TWO_BARS: i64 = 2;
const FOUR_BARS: i64 = 4;
const LINE_LENGTHS: [i64; 3] = [1, TWO_BARS, FOUR_BARS];

/// The breath taken after a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breath {
    NoBreath,
    Quick,
    Deep,
}

impl ClosedSet for Breath {
    const ALL: &'static [Breath] = &[Breath::NoBreath, Breath::Quick, Breath::Deep];
    const WORDS: &'static [&'static str] = &[generators::NONE, generators::QUICK, generators::DEEP];
}

/// How far a line's loudness rises toward its main note and falls away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiseAndFall {
    Flat,
    ALittle,
    ALot,
}

impl ClosedSet for RiseAndFall {
    const ALL: &'static [RiseAndFall] =
        &[RiseAndFall::Flat, RiseAndFall::ALittle, RiseAndFall::ALot];
    const WORDS: &'static [&'static str] =
        &[generators::NONE, generators::A_LITTLE, generators::A_LOT];
}

/// Whether a line's notes run apart, as written, or together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteJoin {
    Choppy,
    AsWritten,
    Flowing,
}

impl ClosedSet for NoteJoin {
    const ALL: &'static [NoteJoin] = &[NoteJoin::Choppy, NoteJoin::AsWritten, NoteJoin::Flowing];
    const WORDS: &'static [&'static str] =
        &[generators::CHOPPY, generators::AS_WRITTEN, generators::FLOWING];
}

/// The name a page shows a line's length by.
fn line_shown(bars: i64) -> String {
    match bars {
        1 => phrasing::MSG_N_1_BAR_NAME,
        TWO_BARS => phrasing::MSG_N_2_BARS_NAME,
        _ => phrasing::MSG_N_4_BARS_NAME,
    }
    .to_string()
}

/// How many bars a line lasts: one, two or four; two where left out.
pub static LINE_BARS: SettingDeclaration<ListedNumber> = SettingDeclaration::new(
    generators::LINE_BARS,
    phrasing::MSG_LINE_LABEL,
    ListedNumber::shown_by(&LINE_LENGTHS, line_shown),
)
.defaulting_to(TWO_BARS);
/// The breath after a line, each shown as the file writes it; a quick one where left out.
pub static BREATH: SettingDeclaration<ChoiceKind<Breath>> =
    SettingDeclaration::new(generators::BREATH, phrasing::MSG_BREATH_LABEL, ChoiceKind::named(&[]))
        .defaulting_to(Breath::Quick);
/// How far a line's loudness rises and falls; a little where left out.
pub static RISE_AND_FALL: SettingDeclaration<ChoiceKind<RiseAndFall>> = SettingDeclaration::new(
    generators::RISE_AND_FALL,
    phrasing::MSG_RISE_AND_FALL_LABEL,
    ChoiceKind::named(&[]),
)
.defaulting_to(RiseAndFall::ALittle);
/// Whether a line's notes run apart or together; as written where left out.
pub static NOTES: SettingDeclaration<ChoiceKind<NoteJoin>> =
    SettingDeclaration::new(SetlistWords::NOTES, phrasing::MSG_NOTES_LABEL, ChoiceKind::named(&[]))
        .defaulting_to(NoteJoin::AsWritten);

/// A Phrasing's settings in its file's order, its page showing all but Enabled.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings> {
    let shown = vec![
        ObjectSetting::of(&LINE_BARS),
        ObjectSetting::of(&BREATH),
        ObjectSetting::of(&RISE_AND_FALL),
        ObjectSetting::of(&NOTES),
    ];
    let placed = shown.iter().map(ObjectSetting::id).collect();
    let mut entries = vec![ObjectSetting::of(&ENABLED)];
    entries.extend(shown);
    ObjectLayout::filed(entries).tab(phrasing::MSG_TAB_LABEL, vec![(None, placed)])
}
