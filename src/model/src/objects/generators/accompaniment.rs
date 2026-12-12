// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Accompaniment generator's settings, each declared once and reached through its declaration
//! (`accompaniment.get(&MODE)`): its Mode; in keys/band mode its Style; in strum mode its strum's Direction; in guitar
//! mode its guitar's fretting, its bar of strokes, their accents and their cell, and how it lets them ring and
//! approaches each chord; the spread, fade, loose timing and upstroke of a strum and of a stroke; and its layout, in its
//! file's order. What reads more than one setting stays a function here: its bar's strokes and their accents, and how
//! long each stroke lasts.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::refusal::RefusalWithNearest;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::errors;
use llamatron_strings::text::fill;

use crate::file::constants::file_format::{
    AccompanimentStyle, AccompanimentWords, Approach, ChordColor, SingleNotes, StrokeWords,
    StrumDirection, TuningWords,
};
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::kinds::written_length::WrittenLengthKind;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, GeneratorSettings, GeneratorSettingsContext, CHORDS_FROM, RESTART,
};
use crate::schema::tables::limits::{
    MAX_FRET, MAX_GUITAR_STRINGS, MAX_LOOSE_TIMING, MAX_STRUM_FADE, MAX_STRUM_SPREAD,
    MIN_GUITAR_STRINGS,
};
use crate::schema::tables::settings::Check;
use crate::schema::validation::{time_length, BarsOrLength};

pub const MSG_LABEL: &str = "Accompaniment";
pub const MSG_CAPTION_WORD: &str = "accompaniment";
pub const MSG_CHANGED_WORD: &str = "Accompaniment";
pub const MSG_DIRECTION_LABEL: &str = "Direction";
pub const MSG_TAB_LABEL: &str = "Accompaniment";
pub const MSG_MODE_LABEL: &str = "Mode";
pub const MSG_GUITAR: &str = "guitar";
pub const MSG_STRUM: &str = "strum";
pub const MSG_KEYS_BAND: &str = "keys/band";
pub const MSG_FINGERING_HEADING: &str = "Fingering";
pub const MSG_STROKES_HEADING: &str = "Strokes";
pub const MSG_STYLE_LABEL: &str = "Style";
pub const MSG_ALBERTI_BASS: &str = "alberti bass";
pub const MSG_ARPEGGIO_DOWN: &str = "arpeggio down";
pub const MSG_ARPEGGIO_UP: &str = "arpeggio up";
pub const MSG_ARPEGGIO_UP_AND_DOWN: &str = "arpeggio up and down";
pub const MSG_QUARTER_NOTE_CHORDS: &str = "quarter-note chords";
pub const MSG_SHORT_BEAT_CHORDS: &str = "short beat chords";
pub const MSG_BOOM_CHICK: &str = "boom-chick";
pub const MSG_HAMMERED_EIGHTHS: &str = "hammered eighths";
pub const MSG_OCTAVE_BASS: &str = "octave bass";
pub const MSG_OOM_PAH: &str = "oom-pah";
pub const MSG_OSTINATO: &str = "ostinato";
pub const MSG_PUMPING_EIGHTHS: &str = "pumping eighths";
pub const MSG_ROCKING_BROKEN_CHORD: &str = "rocking broken chord";
pub const MSG_SHELL_VOICING: &str = "shell voicing";
pub const MSG_STRIDE: &str = "stride";
pub const MSG_TWO_FEEL: &str = "two-feel";
pub const MSG_WALKING_BASS: &str = "walking bass";
pub const MSG_STRUM_HEADING: &str = "Strum";
pub const MSG_SPREAD_LABEL: &str = "Spread";
pub const MSG_NUMBER_MS_SHOWN: &str = "{number} ms";
pub const MSG_FADE_LABEL: &str = "Fade";
pub const MSG_LOOSE_TIMING_LABEL: &str = "Loose timing";
pub const MSG_UPSTROKE_STRINGS_LABEL: &str = "Upstroke strings";
pub const MSG_SHAPE_CHORDS_LABEL: &str = "Shape chords";
pub const MSG_TUNING_LABEL: &str = "Tuning";
pub const MSG_POSITION_LABEL: &str = "Position";
pub const MSG_FRET_NUMBER_SHOWN: &str = "fret {number}";
pub const MSG_OPEN_SHOWN: &str = "open";
pub const MSG_EVERY_STRING_SHOWN: &str = "all";
pub const MSG_CAPO_LABEL: &str = "Capo";
pub const MSG_NONE_SHOWN: &str = "(none)";
pub const MSG_STRINGS_LABEL: &str = "Strings";
pub const MSG_SINGLE_NOTES_LABEL: &str = "Single notes";
pub const MSG_COLOR_LABEL: &str = "Color";
pub const MSG_PLAY_STROKES_LABEL: &str = "Play strokes";
pub const MSG_BAR_LABEL: &str = "Bar";
pub const MSG_LET_RING_LABEL: &str = "Let ring";
pub const MSG_APPROACH_LABEL: &str = "Approach";
pub const MSG_DOWN_UP_NAME: &str = "down up";
pub const MSG_DROP_D_NAME: &str = "drop D";
pub const MSG_OPEN_G_NAME: &str = "open G";
pub const MSG_OPEN_D_NAME: &str = "open D";
pub const MSG_DADGAD_NAME: &str = "DADGAD";
pub const MSG_ADD_9_NAME: &str = "add 9";
pub const MSG_SUS_2_NAME: &str = "sus 2";
pub const MSG_SUS_4_NAME: &str = "sus 4";
pub const MSG_NO_THIRD_NAME: &str = "no third";
pub const MSG_FROM_BELOW_NAME: &str = "from below";
pub const MSG_FROM_ABOVE_NAME: &str = "from above";
pub const MSG_BY_THE_BEAT_NAME: &str = "by the beat";
pub const MSG_POWER_CHORD_NAME: &str = "power chord";
pub const MSG_SCALE_CHORD_NAME: &str = "scale chord";
pub const MSG_THIRD_ABOVE_NAME: &str = "third above";
pub const MSG_DOUBLE_STOP_NAME: &str = "double stop";
pub const MSG_AS_WRITTEN_NAME: &str = "as written";

/// A guitar's strings, and how many the Accompaniment plays where it names none.
pub const GUITAR_STRINGS: usize = 6;
/// How long each stroke of the bar lasts where the Accompaniment names none.
const DEFAULT_CELL: &str = "1/8";
/// The lengths a bar's cell steps through, in turn, in the bar's editor.
pub const CELL_LENGTHS: [&str; 5] = ["1/4", DEFAULT_CELL, "1/16", "1/12", "1/32"];
/// The bar of strokes, and which of them are accented, where the Accompaniment names none.
const DEFAULT_BAR: &[&str] = &[
    StrokeWords::DOWN,
    StrokeWords::NOTHING,
    StrokeWords::DOWN,
    StrokeWords::UP,
    StrokeWords::NOTHING,
    StrokeWords::UP,
    StrokeWords::DOWN,
    StrokeWords::UP,
];
const DEFAULT_ACCENTS: &[bool] = &[true, false, false, false, false, false, true, false];

/// How an Accompaniment plays a clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccompanimentMode {
    Guitar,
    Strum,
    KeysBand,
}

impl ClosedSet for AccompanimentMode {
    const ALL: &'static [AccompanimentMode] =
        &[AccompanimentMode::Guitar, AccompanimentMode::Strum, AccompanimentMode::KeysBand];
    const WORDS: &'static [&'static str] =
        &[generators::GUITAR, generators::STRUM, generators::KEYS_BAND];
}

/// Each mode's word and the name a page shows it by, in the order a page lists them, by name.
static MODE_NAMES: &[(&str, &str)] = &[
    (generators::GUITAR, MSG_GUITAR),
    (generators::KEYS_BAND, MSG_KEYS_BAND),
    (generators::STRUM, MSG_STRUM),
];

/// Each keys/band style's word and the name a page shows it by.
static STYLE_NAMES: &[(&str, &str)] = &[
    (AccompanimentStyle::AlbertiBass.word(), MSG_ALBERTI_BASS),
    (AccompanimentStyle::ArpeggioDown.word(), MSG_ARPEGGIO_DOWN),
    (AccompanimentStyle::ArpeggioUp.word(), MSG_ARPEGGIO_UP),
    (AccompanimentStyle::ArpeggioUpAndDown.word(), MSG_ARPEGGIO_UP_AND_DOWN),
    (AccompanimentStyle::QuarterNoteChords.word(), MSG_QUARTER_NOTE_CHORDS),
    (AccompanimentStyle::ShortBeatChords.word(), MSG_SHORT_BEAT_CHORDS),
    (AccompanimentStyle::BoomChick.word(), MSG_BOOM_CHICK),
    (AccompanimentStyle::HammeredEighths.word(), MSG_HAMMERED_EIGHTHS),
    (AccompanimentStyle::OctaveBass.word(), MSG_OCTAVE_BASS),
    (AccompanimentStyle::OomPah.word(), MSG_OOM_PAH),
    (AccompanimentStyle::Ostinato.word(), MSG_OSTINATO),
    (AccompanimentStyle::PumpingEighths.word(), MSG_PUMPING_EIGHTHS),
    (AccompanimentStyle::RockingBrokenChord.word(), MSG_ROCKING_BROKEN_CHORD),
    (AccompanimentStyle::ShellVoicing.word(), MSG_SHELL_VOICING),
    (AccompanimentStyle::Stride.word(), MSG_STRIDE),
    (AccompanimentStyle::TwoFeel.word(), MSG_TWO_FEEL),
    (AccompanimentStyle::WalkingBass.word(), MSG_WALKING_BASS),
];

/// The orders a strum runs across the strings, each by the name a page shows it by.
static DIRECTION_NAMES: &[(&str, &str)] = &[
    (StrumDirection::BY_THE_BEAT, MSG_BY_THE_BEAT_NAME),
    (StrumDirection::DOWN, StrumDirection::DOWN),
    (StrumDirection::UP, StrumDirection::UP),
    (StrumDirection::DOWN_UP, MSG_DOWN_UP_NAME),
];

/// The tunings a guitar's open strings may be in, each by the name a page shows it by.
static TUNING_NAMES: &[(&str, &str)] = &[
    (TuningWords::STANDARD, TuningWords::STANDARD),
    (TuningWords::DROP_D, MSG_DROP_D_NAME),
    (TuningWords::OPEN_G, MSG_OPEN_G_NAME),
    (TuningWords::OPEN_D, MSG_OPEN_D_NAME),
    (TuningWords::DADGAD, MSG_DADGAD_NAME),
];

/// What a guitar may play for a single note written alone, each by the name a page shows it by.
static SINGLE_NOTE_NAMES: &[(&str, &str)] = &[
    (SingleNotes::LEAVE, SingleNotes::LEAVE),
    (SingleNotes::POWER_CHORD, MSG_POWER_CHORD_NAME),
    (SingleNotes::SCALE_CHORD, MSG_SCALE_CHORD_NAME),
    (SingleNotes::OCTAVE, SingleNotes::OCTAVE),
    (SingleNotes::THIRD_ABOVE, MSG_THIRD_ABOVE_NAME),
    (SingleNotes::DOUBLE_STOP, MSG_DOUBLE_STOP_NAME),
];

/// The colors a guitar may give each chord, each by the name a page shows it by.
static COLOR_NAMES: &[(&str, &str)] = &[
    (ChordColor::AS_WRITTEN, MSG_AS_WRITTEN_NAME),
    (ChordColor::ADD_9, MSG_ADD_9_NAME),
    (ChordColor::SUS_2, MSG_SUS_2_NAME),
    (ChordColor::SUS_4, MSG_SUS_4_NAME),
    (ChordColor::NO_THIRD, MSG_NO_THIRD_NAME),
];

/// How a guitar may approach each chord, each by the name a page shows it by.
static APPROACH_NAMES: &[(&str, &str)] = &[
    (Approach::OFF, Approach::OFF),
    (Approach::FROM_BELOW, MSG_FROM_BELOW_NAME),
    (Approach::FROM_ABOVE, MSG_FROM_ABOVE_NAME),
];

/// A fret, shown as its number, the fret where nothing is fretted shown by a word of its own.
const fn fret(zero: &'static str) -> Format {
    Format::filled(MSG_FRET_NUMBER_SHOWN, fill::NUMBER).with_zero(Some(zero))
}

/// A whole number between its limits, played where left out at a default.
const fn whole(
    name: &'static str,
    label: &'static str,
    (lowest, highest): (i64, i64),
    default: i64,
) -> SettingDeclaration<WholeKind> {
    SettingDeclaration::new(name, label, WholeKind::between(lowest, highest)).defaulting_to(default)
}

/// How it plays a clip; as a guitar plays, fretted and struck, where left out.
pub static MODE: SettingDeclaration<ChoiceKind<AccompanimentMode>> = SettingDeclaration::new(
    AccompanimentWords::MODE,
    MSG_MODE_LABEL,
    ChoiceKind::only_named(MODE_NAMES),
)
.defaulting_to(AccompanimentMode::Guitar);
/// The figure it plays each chord as in keys/band mode; short beat chords where left out.
pub static STYLE: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    AccompanimentWords::STYLE,
    MSG_STYLE_LABEL,
    WordListKind::named(STYLE_NAMES),
)
.defaulting_to(AccompanimentStyle::ShortBeatChords.word());
/// The order a strum runs across the strings; by the beat where left out.
pub static DIRECTION: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    AccompanimentWords::DIRECTION,
    MSG_DIRECTION_LABEL,
    WordListKind::named(DIRECTION_NAMES),
)
.defaulting_to(StrumDirection::BY_THE_BEAT);
/// Its guitar's bar of strokes, by name; written whenever set, the folk strum where left out.
pub static BAR: SettingDeclaration<CheckedDataKind> = SettingDeclaration::optional(
    AccompanimentWords::BAR,
    MSG_BAR_LABEL,
    CheckedDataKind::by(Check::GuitarBar),
);
/// Which of the bar's strokes are accented, one for each stroke; written whenever set. It and the cell are parts of the
/// bar, edited in the bar's editor, so they take its label.
pub static ACCENTS: SettingDeclaration<CheckedDataKind> = SettingDeclaration::optional(
    AccompanimentWords::ACCENTS,
    MSG_BAR_LABEL,
    CheckedDataKind::by(Check::GuitarAccents),
);
/// How long each stroke of the bar lasts, as written; an eighth where left out.
pub static CELL: SettingDeclaration<CheckedKind<WrittenLengthKind>> = SettingDeclaration::new(
    AccompanimentWords::CELL,
    MSG_BAR_LABEL,
    CheckedKind::by(Check::TimeLength),
)
.defaulting_to(eighth);
/// The tuning its guitar's open strings are in; standard where left out.
pub static TUNING: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    AccompanimentWords::TUNING,
    MSG_TUNING_LABEL,
    WordListKind::named(TUNING_NAMES),
)
.defaulting_to(TuningWords::STANDARD);
/// Whether its guitar lets its strokes ring; not where left out.
pub static LET_RING: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(AccompanimentWords::LET_RING, MSG_LET_RING_LABEL, FlagKind)
        .refused_with(errors::ERR_LET_RING_NOT_TRUE_OR_FALSE);
/// What its guitar plays for a single note written alone; the note left as it is where left out.
pub static SINGLE_NOTES: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    AccompanimentWords::SINGLE_NOTES,
    MSG_SINGLE_NOTES_LABEL,
    WordListKind::named(SINGLE_NOTE_NAMES),
)
.defaulting_to(SingleNotes::LEAVE);
/// The fret its guitar's hand stands at; open where left out.
pub static POSITION: SettingDeclaration<WholeKind> =
    whole(AccompanimentWords::POSITION, MSG_POSITION_LABEL, (0, MAX_FRET), 0)
        .shown_as(fret(MSG_OPEN_SHOWN));
/// The fret its guitar's capo stands at; none where left out.
pub static CAPO: SettingDeclaration<WholeKind> =
    whole(AccompanimentWords::CAPO, MSG_CAPO_LABEL, (0, MAX_FRET), 0)
        .shown_as(fret(MSG_NONE_SHOWN));
/// How many strings its guitar plays; all six where left out.
pub static STRINGS: SettingDeclaration<WholeKind> = whole(
    AccompanimentWords::STRINGS,
    MSG_STRINGS_LABEL,
    (MIN_GUITAR_STRINGS, MAX_GUITAR_STRINGS),
    GUITAR_STRINGS as i64,
);
/// Whether its guitar holds the chord's shape; yes where left out.
pub static SHAPE: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(AccompanimentWords::SHAPE, MSG_SHAPE_CHORDS_LABEL, FlagKind)
        .defaulting_to(true)
        .refused_with(errors::ERR_SHAPE_NOT_TRUE_OR_FALSE);
/// The color its guitar gives each chord; as written where left out.
pub static COLOR: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    AccompanimentWords::COLOR,
    MSG_COLOR_LABEL,
    WordListKind::named(COLOR_NAMES),
)
.defaulting_to(ChordColor::AS_WRITTEN);
/// Whether its guitar strikes its bar of strokes; yes where left out.
pub static STROKES: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(AccompanimentWords::STROKES, MSG_PLAY_STROKES_LABEL, FlagKind)
        .defaulting_to(true)
        .refused_with(errors::ERR_STROKES_NOT_TRUE_OR_FALSE);
/// How many milliseconds a strum or a stroke spreads over; 8 where left out.
pub static SPREAD: SettingDeclaration<WholeKind> =
    whole(AccompanimentWords::SPREAD, MSG_SPREAD_LABEL, (0, MAX_STRUM_SPREAD), 8)
        .shown_as(Format::filled(MSG_NUMBER_MS_SHOWN, fill::NUMBER));
/// The share each later string of a strum or a stroke fades by; 20 where left out.
pub static FADE: SettingDeclaration<WholeKind> =
    whole(AccompanimentWords::FADE, MSG_FADE_LABEL, (0, MAX_STRUM_FADE), 20);
/// How loose a strum's or a stroke's timing is; 10 where left out.
pub static LOOSE_TIMING: SettingDeclaration<WholeKind> =
    whole(AccompanimentWords::LOOSE_TIMING, MSG_LOOSE_TIMING_LABEL, (0, MAX_LOOSE_TIMING), 10);
/// How many top strings an upstroke catches, every string at nothing; 4 where left out.
pub static UPSTROKE: SettingDeclaration<WholeKind> =
    whole(AccompanimentWords::UPSTROKE, MSG_UPSTROKE_STRINGS_LABEL, (0, MAX_GUITAR_STRINGS), 4)
        .shown_as(Format::plain().with_zero(Some(MSG_EVERY_STRING_SHOWN)));
/// How its guitar approaches each chord; not at all where left out.
pub static APPROACH: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    AccompanimentWords::APPROACH,
    MSG_APPROACH_LABEL,
    WordListKind::named(APPROACH_NAMES),
)
.defaulting_to(Approach::OFF);

/// An eighth, the cell a bar's strokes last where the Accompaniment names none.
fn eighth() -> WrittenLengthKind {
    WrittenLengthKind::from_plain(&PlainValue::Text(DEFAULT_CELL.to_string())).unwrap_or_default()
}

/// Whether it plays as a guitar plays, fretted and struck.
fn plays_a_guitar(accompaniment: &GeneratorSettings) -> bool {
    accompaniment.get(&MODE) == AccompanimentMode::Guitar
}

/// Whether it strums the chords as written.
fn strums(accompaniment: &GeneratorSettings) -> bool {
    accompaniment.get(&MODE) == AccompanimentMode::Strum
}

/// Whether it plays a keys/band style's figure.
fn plays_keys_band(accompaniment: &GeneratorSettings) -> bool {
    accompaniment.get(&MODE) == AccompanimentMode::KeysBand
}

/// Whether it follows the chords of another track: as a guitar does and as keys/band do.
fn follows_chords(accompaniment: &GeneratorSettings) -> bool {
    !strums(accompaniment)
}

/// Whether it strums or strikes strings, as a guitar does and in strum mode.
fn plays_strings(accompaniment: &GeneratorSettings) -> bool {
    !plays_keys_band(accompaniment)
}

/// The bar of strokes it writes, where it writes one that is not empty.
fn written_bar(accompaniment: &GeneratorSettings) -> Option<Vec<Data>> {
    let bar = accompaniment.own(&BAR)?;
    bar.as_list().filter(|bar| !bar.is_empty()).map(<[Data]>::to_vec)
}

/// Its guitar's bar of strokes, by name: as written, else the folk strum.
pub fn bar(accompaniment: &GeneratorSettings) -> Vec<String> {
    match written_bar(accompaniment) {
        Some(bar) => bar.iter().map(Data::as_written).collect(),
        None => DEFAULT_BAR.iter().map(|stroke| stroke.to_string()).collect(),
    }
}

/// Which of the bar's strokes are accented, one for each stroke: the folk strum's where it writes neither, else each
/// stroke as its accents say, a stroke past them unaccented.
pub fn accents(accompaniment: &GeneratorSettings) -> Vec<bool> {
    let accents = accompaniment.own(&ACCENTS);
    if written_bar(accompaniment).is_none() && accents.is_none() {
        return DEFAULT_ACCENTS.to_vec();
    }
    let listed: Vec<bool> =
        accents.as_ref().and_then(Data::as_list).unwrap_or(&[]).iter().map(Data::is_true).collect();
    (0..bar(accompaniment).len())
        .map(|place| listed.get(place).is_some_and(|accented| *accented))
        .collect()
}

/// How long each stroke of its bar lasts, or why it cannot be read.
pub fn cell(accompaniment: &GeneratorSettings) -> Result<BarsOrLength, RefusalWithNearest> {
    let cell = accompaniment.get(&CELL).to_plain().into_data().unwrap_or(Data::Null);
    time_length(&cell)
}

/// An Accompaniment's settings in its file's order; its page showing its Mode, then the column of its mode: keys/band's
/// Style, a strum's settings, or a guitar's fingering beside its strokes.
pub fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let keys_band = vec![STYLE.id(), CHORDS_FROM.id()];
    let strum = vec![
        DIRECTION.id(),
        SPREAD.id(),
        FADE.id(),
        LOOSE_TIMING.id(),
        UPSTROKE.id(),
        RESTART.id(),
    ];
    let fingering = vec![
        CHORDS_FROM.id(),
        SHAPE.id(),
        TUNING.id(),
        POSITION.id(),
        CAPO.id(),
        STRINGS.id(),
        SINGLE_NOTES.id(),
        COLOR.id(),
    ];
    let strokes = vec![
        STROKES.id(),
        BAR.id(),
        LET_RING.id(),
        SPREAD.id(),
        FADE.id(),
        LOOSE_TIMING.id(),
        UPSTROKE.id(),
        APPROACH.id(),
        RESTART.id(),
    ];
    ObjectLayout::filed(vec![
        enabled_entry(),
        ObjectSetting::of(&MODE),
        ObjectSetting::of(&STYLE).when(plays_keys_band),
        ObjectSetting::of(&CHORDS_FROM).when(follows_chords),
        ObjectSetting::of(&DIRECTION).when(strums),
        ObjectSetting::of(&BAR).when(plays_a_guitar),
        ObjectSetting::of(&ACCENTS),
        ObjectSetting::of(&CELL),
        ObjectSetting::of(&TUNING).when(plays_a_guitar),
        ObjectSetting::of(&LET_RING).when(plays_a_guitar),
        ObjectSetting::of(&SINGLE_NOTES).when(plays_a_guitar),
        ObjectSetting::of(&POSITION).when(plays_a_guitar),
        ObjectSetting::of(&CAPO).when(plays_a_guitar),
        ObjectSetting::of(&STRINGS).when(plays_a_guitar),
        ObjectSetting::of(&SHAPE).when(plays_a_guitar),
        ObjectSetting::of(&COLOR).when(plays_a_guitar),
        ObjectSetting::of(&STROKES).when(plays_a_guitar),
        ObjectSetting::of(&SPREAD).when(plays_strings),
        ObjectSetting::of(&FADE).when(plays_strings),
        ObjectSetting::of(&LOOSE_TIMING).when(plays_strings),
        ObjectSetting::of(&UPSTROKE).when(plays_strings),
        ObjectSetting::of(&APPROACH).when(plays_a_guitar),
        ObjectSetting::of(&RESTART).when(plays_strings),
    ])
    .tab(
        MSG_TAB_LABEL,
        vec![
            (None, vec![MODE.id()]),
            (None, keys_band),
            (Some(MSG_STRUM_HEADING), strum),
            (Some(MSG_FINGERING_HEADING), fingering),
            (Some(MSG_STROKES_HEADING), strokes),
        ],
    )
}
