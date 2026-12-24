// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Phrasing generator's settings, each declared once and reached through its declaration (`phrasing.get(&BREATH)`):
//! how long a line lasts, the breath after it, how far its loudness rises and falls, and whether its notes run together
//! or apart; and its layout, in its file's order.

use llamatron_core::editing::described::{ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::listed_number::ListedNumberKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;

use crate::constants::tabs;
use crate::file::constants::file_format::AccompanimentWords;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{enabled_entry, GeneratorSettings, GeneratorSettingsContext};

pub const MSG_LABEL: &str = "Phrasing";
pub const MSG_CAPTION_WORD: &str = "phrasing";
pub const MSG_CHANGED_WORD: &str = "Phrasing";
pub const MSG_INFO: &str = "Divides a tune into lines with breaths.";
pub const MSG_NOTES_LABEL: &str = "Notes";
pub const MSG_TAB_LABEL: &str = "Phrasing";
pub const MSG_LINE_LABEL: &str = "Line";
pub const MSG_LINES_HEADING: &str = "Lines";
pub const MSG_BREATH_LABEL: &str = "Breath";
pub const MSG_RISE_AND_FALL_LABEL: &str = "Rise and fall";
pub const MSG_N_1_BAR_NAME: &str = "1 bar";
pub const MSG_N_2_BARS_NAME: &str = "2 bars";
pub const MSG_N_4_BARS_NAME: &str = "4 bars";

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
    const ORDER: PickerOrder = PickerOrder::AsOffered;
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
    const ORDER: PickerOrder = PickerOrder::AsOffered;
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
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The name a page shows a line's length by.
fn line_shown(bars: i64) -> String {
    match bars {
        1 => MSG_N_1_BAR_NAME,
        TWO_BARS => MSG_N_2_BARS_NAME,
        _ => MSG_N_4_BARS_NAME,
    }
    .to_string()
}

/// How many bars a line lasts: one, two or four; two where left out.
pub static LINE_BARS: Setting<ListedNumberKind> = Setting::new(
    generators::LINE_BARS,
    MSG_LINE_LABEL,
    ListedNumberKind::shown_by(&LINE_LENGTHS, line_shown),
)
.defaulting_to(TWO_BARS);
/// The breath after a line, each shown as the file writes it; a quick one where left out.
pub static BREATH: Setting<ChoiceKind<Breath>> =
    Setting::new(generators::BREATH, MSG_BREATH_LABEL, ChoiceKind::named(&[]))
        .defaulting_to(Breath::Quick);
/// How far a line's loudness rises and falls; a little where left out.
pub static RISE_AND_FALL: Setting<ChoiceKind<RiseAndFall>> =
    Setting::new(generators::RISE_AND_FALL, MSG_RISE_AND_FALL_LABEL, ChoiceKind::named(&[]))
        .defaulting_to(RiseAndFall::ALittle);
/// Whether a line's notes run apart or together; as written where left out.
pub static NOTES: Setting<ChoiceKind<NoteJoin>> =
    Setting::new(AccompanimentWords::NOTES, MSG_NOTES_LABEL, ChoiceKind::named(&[]))
        .defaulting_to(NoteJoin::AsWritten);

/// A Phrasing's settings in its file's order, its page showing all but Enabled under its lines' heading.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let shown = vec![
        ObjectSetting::of(&LINE_BARS),
        ObjectSetting::of(&BREATH),
        ObjectSetting::of(&RISE_AND_FALL),
        ObjectSetting::of(&NOTES),
    ];
    let placed = shown.iter().map(ObjectSetting::id).collect();
    let mut entries = vec![enabled_entry()];
    entries.extend(shown);
    ObjectLayout::filed(entries).tab(tabs::PHRASING, vec![(MSG_LINES_HEADING, placed)])
}
