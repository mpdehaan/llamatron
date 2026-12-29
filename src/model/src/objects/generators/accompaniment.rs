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
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting, SettingsTab};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::{ChoiceKind, NamedWords};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::time::{Time, TimeKind};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::errors;
use llamatron_strings::labels::MSG_OWN_BAR;
use llamatron_strings::text::fill;
use llamatron_synthesis::synth::oscillators::guitar::fingering::OpenTuning;
use llamatron_synthesis::synth::oscillators::guitar::MSG_EVERY_TUNING_NAME;
use llamatron_synthesis::synth::oscillators::TuningSetting;

use crate::constants::tabs;
use crate::file::constants::file_format::{
    AccompanimentStyle, AccompanimentStyleWords as Styles, AccompanimentWords, ApproachWords,
    ChordColorWords, SingleNotesWords, StrumDirectionWords,
};
use crate::kinds::checked::CheckedDataKind;
use crate::objects::choices::guitar::{Approach, ChordColor, SingleNotes, StrumDirection};
use crate::objects::choices::guitar_stroke::GuitarStroke;
use crate::objects::generators::constants::generators;
use crate::objects::generators::guitar_presets::{load_preset, preset_entry, PRESET};
use crate::objects::generators::hand_playing::HandPlaying;
use crate::objects::generators::ready_bars::{
    ReadyBar, AS_WRITTEN_BAR, DEFAULT_READY_BAR, READY_BARS,
};
use crate::objects::generators::{
    enabled_entry, followed_track_entry, restart_entry, GeneratorSettings,
    GeneratorSettingsContext, CHORDS_FROM, RESTART,
};
use crate::schema::validation::{as_value_of, refused_unless, KnownNames};

/// The highest fret a capo or a hand position sits at.
const MAX_FRET: i64 = 12;
/// The most a strum fades across its strings, as a percent.
const MAX_STRUM_FADE: i64 = 50;
/// The most a strum's timing loosens, in milliseconds.
const MAX_LOOSE_TIMING: i64 = 50;
/// The longest a strum takes across its strings, in milliseconds.
const MAX_STRUM_SPREAD: i64 = 60;
/// The fewest strings a guitar chord is played on.
const MIN_GUITAR_STRINGS: i64 = 3;
/// The most strings a guitar chord is played on.
const MAX_GUITAR_STRINGS: i64 = 6;

pub const MSG_LABEL: &str = "Accompaniment";
pub const MSG_CAPTION_WORD: &str = "accompaniment";
pub const MSG_GUITAR_INFO: &str = "Plays chords as a strummed or picked guitar.";
pub const MSG_STRUM_INFO: &str = "Strums chords as written.";
pub const MSG_KEYS_BAND_INFO: &str = "Plays chords in a keyboard or band style.";
pub const MSG_DIRECTION_LABEL: &str = "Direction";
pub const MSG_TAB_LABEL: &str = "Accompaniment";
pub const MSG_MODE_LABEL: &str = "Mode";
pub const MSG_GUITAR: &str = "guitar";
pub const MSG_STRUM: &str = "strum";
pub const MSG_KEYS_BAND: &str = "keys/band";
pub const MSG_PLAYING_STYLE_HEADING: &str = "Playing style";
pub const MSG_KEYS_BAND_HEADING: &str = "Style: Keys/Band";
pub const MSG_CHORDS_HEADING: &str = "Style: Chords";
pub const MSG_STROKES_HEADING: &str = "Style: Strokes";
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
pub const MSG_STRUM_HEADING: &str = "Style: Strum";
pub const MSG_SPREAD_LABEL: &str = "Spread";
pub const MSG_NUMBER_MS_SHOWN: &str = "{number} ms";
pub const MSG_FADE_LABEL: &str = "Fade";
pub const MSG_LOOSE_TIMING_LABEL: &str = "Loose timing";
pub const MSG_UPSTROKE_STRINGS_LABEL: &str = "Upstroke strings";
pub const MSG_SHAPE_CHORDS_LABEL: &str = "Shape chords";
pub const MSG_TUNING_LABEL: &str = "Tuning";
pub const MSG_POSITION_LABEL: &str = "Chord position";
pub const MSG_FRET_NUMBER_SHOWN: &str = "fret {number}";
pub const MSG_OPEN_SHOWN: &str = "open";
pub const MSG_EVERY_STRING_SHOWN: &str = "all";
pub const MSG_CAPO_LABEL: &str = "Capo";
pub const MSG_NONE_SHOWN: &str = "(none)";
pub const MSG_STRINGS_LABEL: &str = "Strings played";
pub const MSG_SINGLE_NOTES_LABEL: &str = "Single notes";
pub const MSG_COLOR_LABEL: &str = "Color";
pub const MSG_PLAY_STROKES_LABEL: &str = "Play strokes";
pub const MSG_BAR_LABEL: &str = "Bar";
pub const MSG_LET_RING_LABEL: &str = "Let ring";
pub const MSG_APPROACH_LABEL: &str = "Approach";
pub const MSG_DOWN_UP_NAME: &str = "down up";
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
pub const MSG_STROKE_ROW_LABEL: &str = "Stroke";
pub const MSG_ACCENT_ROW_LABEL: &str = "Accent";
pub const MSG_GUITAR_BAR_NOTE: &str =
    "one stroke a cell of {cell}, played on whatever sounds, following the song's bars";
pub const MSG_GUITAR_CELL_NOTE: &str = "cell {number}: {stroke}";
pub const MSG_GUITAR_CELL_ACCENTED_NOTE: &str = "cell {number}: {stroke}, accented";

/// The most cells a guitar's bar holds.
pub const MOST_BAR_CELLS: usize = 32;
/// How long each stroke of the bar lasts where the Accompaniment names none, an eighth note.
const DEFAULT_CELL: Time = Time::whole_notes(1, 8);
/// The lengths a bar's cell steps through, in turn, in the bar's editor.
pub const CELL_LENGTHS: [Time; 5] = [
    Time::whole_notes(1, 4),
    DEFAULT_CELL,
    Time::whole_notes(1, 16),
    Time::whole_notes(1, 12),
    Time::whole_notes(1, 32),
];

/// The lengths a bar's cell steps through, in turn, each as its setting's plain value, as the bar's editor steps them.
pub fn cell_lengths() -> Vec<PlainValue> {
    CELL_LENGTHS.iter().map(|length| CELL.kind().to_plain(length)).collect()
}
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
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Each mode's word and the name a page shows it by, in the order a page lists them, by name.
static MODE_NAMES: &[(&str, &str)] = &[
    (generators::GUITAR, MSG_GUITAR),
    (generators::KEYS_BAND, MSG_KEYS_BAND),
    (generators::STRUM, MSG_STRUM),
];

/// Each keys/band style's word and the name a page shows it by.
static STYLE_NAMES: &[(&str, &str)] = &[
    (Styles::ALBERTI_BASS, MSG_ALBERTI_BASS),
    (Styles::ARPEGGIO_DOWN, MSG_ARPEGGIO_DOWN),
    (Styles::ARPEGGIO_UP, MSG_ARPEGGIO_UP),
    (Styles::ARPEGGIO_UP_AND_DOWN, MSG_ARPEGGIO_UP_AND_DOWN),
    (Styles::QUARTER_NOTE_CHORDS, MSG_QUARTER_NOTE_CHORDS),
    (Styles::SHORT_BEAT_CHORDS, MSG_SHORT_BEAT_CHORDS),
    (Styles::BOOM_CHICK, MSG_BOOM_CHICK),
    (Styles::HAMMERED_EIGHTHS, MSG_HAMMERED_EIGHTHS),
    (Styles::OCTAVE_BASS, MSG_OCTAVE_BASS),
    (Styles::OOM_PAH, MSG_OOM_PAH),
    (Styles::OSTINATO, MSG_OSTINATO),
    (Styles::PUMPING_EIGHTHS, MSG_PUMPING_EIGHTHS),
    (Styles::ROCKING_BROKEN_CHORD, MSG_ROCKING_BROKEN_CHORD),
    (Styles::SHELL_VOICING, MSG_SHELL_VOICING),
    (Styles::STRIDE, MSG_STRIDE),
    (Styles::TWO_FEEL, MSG_TWO_FEEL),
    (Styles::WALKING_BASS, MSG_WALKING_BASS),
];

/// The orders a strum runs across the strings, each by the name a page shows it by.
static DIRECTION_NAMES: &[(&str, &str)] = &[
    (StrumDirectionWords::BY_THE_BEAT, MSG_BY_THE_BEAT_NAME),
    (StrumDirectionWords::DOWN, StrumDirectionWords::DOWN),
    (StrumDirectionWords::UP, StrumDirectionWords::UP),
    (StrumDirectionWords::DOWN_UP, MSG_DOWN_UP_NAME),
];

/// What a guitar may play for a single note written alone, each by the name a page shows it by.
static SINGLE_NOTE_NAMES: &[(&str, &str)] = &[
    (SingleNotesWords::LEAVE, SingleNotesWords::LEAVE),
    (SingleNotesWords::POWER_CHORD, MSG_POWER_CHORD_NAME),
    (SingleNotesWords::SCALE_CHORD, MSG_SCALE_CHORD_NAME),
    (SingleNotesWords::OCTAVE, SingleNotesWords::OCTAVE),
    (SingleNotesWords::THIRD_ABOVE, MSG_THIRD_ABOVE_NAME),
    (SingleNotesWords::DOUBLE_STOP, MSG_DOUBLE_STOP_NAME),
];

/// The colors a guitar may give each chord, each by the name a page shows it by.
static COLOR_NAMES: &[(&str, &str)] = &[
    (ChordColorWords::AS_WRITTEN, MSG_AS_WRITTEN_NAME),
    (ChordColorWords::ADD_9, MSG_ADD_9_NAME),
    (ChordColorWords::SUS_2, MSG_SUS_2_NAME),
    (ChordColorWords::SUS_4, MSG_SUS_4_NAME),
    (ChordColorWords::NO_THIRD, MSG_NO_THIRD_NAME),
];

/// How a guitar may approach each chord, each by the name a page shows it by.
static APPROACH_NAMES: &[(&str, &str)] = &[
    (ApproachWords::OFF, ApproachWords::OFF),
    (ApproachWords::FROM_BELOW, MSG_FROM_BELOW_NAME),
    (ApproachWords::FROM_ABOVE, MSG_FROM_ABOVE_NAME),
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
) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(lowest, highest)).defaulting_to(default)
}

/// How it plays a clip; as a guitar plays, fretted and struck, where left out.
pub static MODE: Setting<ChoiceKind<AccompanimentMode, NamedWords>> =
    Setting::new(AccompanimentWords::MODE, MSG_MODE_LABEL, ChoiceKind::only_named(MODE_NAMES))
        .defaulting_to(AccompanimentMode::Guitar);
/// The figure it plays each chord as in keys/band mode; short beat chords where left out.
pub static STYLE: Setting<ChoiceKind<AccompanimentStyle>> =
    Setting::new(AccompanimentWords::STYLE, MSG_STYLE_LABEL, ChoiceKind::named(STYLE_NAMES))
        .defaulting_to(AccompanimentStyle::ShortBeatChords);
/// The order a strum runs across the strings; by the beat where left out.
pub static DIRECTION: Setting<ChoiceKind<StrumDirection>> = Setting::new(
    AccompanimentWords::DIRECTION,
    MSG_DIRECTION_LABEL,
    ChoiceKind::named(DIRECTION_NAMES),
);
/// Its guitar's bar of strokes, by name; written whenever set, the folk strum where left out.
pub static BAR: Setting<CheckedDataKind> =
    Setting::optional(AccompanimentWords::BAR, MSG_BAR_LABEL, CheckedDataKind::by(check_bar))
        .drawn(ControlKind::OwnEditor);

/// A bar: at least one stroke, each a stroke known by name.
fn check_bar(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let is_stroke = |stroke: &Data| stroke.as_str().and_then(GuitarStroke::from_word).is_some();
    let fits =
        value.as_list().is_some_and(|strokes| !strokes.is_empty() && strokes.iter().all(is_stroke));
    refused_unless(fits, errors::ERR_BAD_GUITAR_BAR, || as_value_of(value))
}

/// Which of the bar's strokes are accented, one for each stroke; written whenever set. It and the cell are parts of the
/// bar, edited in the bar's editor, so they take its label.
pub static ACCENTS: Setting<CheckedDataKind> = Setting::optional(
    AccompanimentWords::ACCENTS,
    MSG_BAR_LABEL,
    CheckedDataKind::by(check_accents),
);

/// A bar's accents: each on or off.
fn check_accents(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let fits = value
        .as_list()
        .is_some_and(|accents| accents.iter().all(|accent| matches!(accent, Data::Bool(_))));
    refused_unless(fits, errors::ERR_BAD_GUITAR_ACCENTS, || as_value_of(value))
}

/// How long each stroke of the bar lasts, as written; an eighth where left out.
pub static CELL: Setting<TimeKind> =
    Setting::new(AccompanimentWords::CELL, MSG_BAR_LABEL, TimeKind).defaulting_to(DEFAULT_CELL);
/// The tuning its guitar's open strings are in; that of the track's instrument where left out and a hand frets that
/// instrument, else standard.
pub static TUNING: TuningSetting = Setting::optional(
    AccompanimentWords::TUNING,
    MSG_TUNING_LABEL,
    ChoiceKind::only_named(MSG_EVERY_TUNING_NAME),
);

/// How it plays through an instrument that a hand frets: as written until a person chooses a style.
pub(crate) const HAND_PLAYING: HandPlaying = HandPlaying {
    heading: MSG_PLAYING_STYLE_HEADING,
    start: as_written,
    tuning: || &TUNING,
    tuning_played: |accompaniment| {
        plays_a_guitar(accompaniment).then(|| accompaniment.get(&TUNING))
    },
};
/// Whether its guitar lets its strokes ring; not where left out.
pub static LET_RING: Setting<FlagKind> =
    Setting::new(AccompanimentWords::LET_RING, MSG_LET_RING_LABEL, FlagKind)
        .error_text(errors::ERR_LET_RING_NOT_TRUE_OR_FALSE);
/// What its guitar plays for a single note written alone; the note left as it is where left out.
pub static SINGLE_NOTES: Setting<ChoiceKind<SingleNotes>> = Setting::new(
    AccompanimentWords::SINGLE_NOTES,
    MSG_SINGLE_NOTES_LABEL,
    ChoiceKind::named(SINGLE_NOTE_NAMES),
);
/// The fret its guitar's hand stands at; open where left out.
pub static POSITION: Setting<WholeKind> =
    whole(AccompanimentWords::POSITION, MSG_POSITION_LABEL, (0, MAX_FRET), 0)
        .drawn(ControlKind::GAUGE)
        .formatted_as(fret(MSG_OPEN_SHOWN));
/// The fret its guitar's capo stands at; none where left out.
pub static CAPO: Setting<WholeKind> =
    whole(AccompanimentWords::CAPO, MSG_CAPO_LABEL, (0, MAX_FRET), 0)
        .drawn(ControlKind::GAUGE)
        .formatted_as(fret(MSG_NONE_SHOWN));
/// How many strings its guitar plays; all six where left out.
pub static STRINGS: Setting<WholeKind> = whole(
    AccompanimentWords::STRINGS,
    MSG_STRINGS_LABEL,
    (MIN_GUITAR_STRINGS, MAX_GUITAR_STRINGS),
    MAX_GUITAR_STRINGS,
)
.drawn(ControlKind::GAUGE);
/// Whether its guitar holds the chord's shape; yes where left out.
pub static SHAPE: Setting<FlagKind> =
    Setting::new(AccompanimentWords::SHAPE, MSG_SHAPE_CHORDS_LABEL, FlagKind)
        .defaulting_to(true)
        .error_text(errors::ERR_SHAPE_NOT_TRUE_OR_FALSE);
/// The color its guitar gives each chord; as written where left out.
pub static COLOR: Setting<ChoiceKind<ChordColor>> =
    Setting::new(AccompanimentWords::COLOR, MSG_COLOR_LABEL, ChoiceKind::named(COLOR_NAMES));
/// Whether its guitar strikes its bar of strokes; yes where left out.
pub static STROKES: Setting<FlagKind> =
    Setting::new(AccompanimentWords::STROKES, MSG_PLAY_STROKES_LABEL, FlagKind)
        .defaulting_to(true)
        .error_text(errors::ERR_STROKES_NOT_TRUE_OR_FALSE);
/// How many milliseconds a strum or a stroke spreads over; 8 where left out.
pub static SPREAD: Setting<WholeKind> =
    whole(AccompanimentWords::SPREAD, MSG_SPREAD_LABEL, (0, MAX_STRUM_SPREAD), 8)
        .drawn(ControlKind::GAUGE)
        .formatted_as(Format::filled(MSG_NUMBER_MS_SHOWN, fill::NUMBER));
/// The share each later string of a strum or a stroke fades by; 20 where left out.
pub static FADE: Setting<WholeKind> =
    whole(AccompanimentWords::FADE, MSG_FADE_LABEL, (0, MAX_STRUM_FADE), 20)
        .drawn(ControlKind::GAUGE);
/// How loose a strum's or a stroke's timing is; 10 where left out.
pub static LOOSE_TIMING: Setting<WholeKind> =
    whole(AccompanimentWords::LOOSE_TIMING, MSG_LOOSE_TIMING_LABEL, (0, MAX_LOOSE_TIMING), 10)
        .drawn(ControlKind::GAUGE);
/// How many top strings an upstroke catches, every string at nothing; 4 where left out.
pub static UPSTROKE: Setting<WholeKind> =
    whole(AccompanimentWords::UPSTROKE, MSG_UPSTROKE_STRINGS_LABEL, (0, MAX_GUITAR_STRINGS), 4)
        .drawn(ControlKind::GAUGE)
        .formatted_as(Format::plain().with_zero(Some(MSG_EVERY_STRING_SHOWN)));
/// How its guitar approaches each chord; not at all where left out.
pub static APPROACH: Setting<ChoiceKind<Approach>> = Setting::new(
    AccompanimentWords::APPROACH,
    MSG_APPROACH_LABEL,
    ChoiceKind::named(APPROACH_NAMES),
);

/// Whether it plays as a guitar plays, fretted and struck.
fn plays_a_guitar(accompaniment: &GeneratorSettings) -> bool {
    accompaniment.get(&MODE) == AccompanimentMode::Guitar
}

/// Whether it plays as a guitar plays and is tuned by a setting of its own, as one is that is not always on.
fn has_own_tuning(accompaniment: &GeneratorSettings, context: &GeneratorSettingsContext) -> bool {
    plays_a_guitar(accompaniment) && !context.is_always_on
}

/// The tunings offered: those that the track's instrument can be in where a hand frets it, else a guitar's.
fn tunings_offered(
    _: &GeneratorSettings,
    context: &GeneratorSettingsContext,
) -> Vec<LabeledChoice> {
    let is_offered = |tuning: OpenTuning| match &context.placer {
        Some(placer) => placer.can_be_in(tuning),
        None => tuning.strings() == OpenTuning::Standard.strings(),
    };
    let tunings = MSG_EVERY_TUNING_NAME
        .iter()
        .filter(|(word, _)| OpenTuning::from_word(word).is_some_and(is_offered));
    tunings.map(|(word, name)| LabeledChoice::word(word, name.to_string())).collect()
}

/// The tuning of the track's instrument, by the name of its type, where a hand frets it.
fn instrument_tuning(
    _: &GeneratorSettings,
    context: &GeneratorSettingsContext,
) -> Option<(&'static str, PlainValue)> {
    let placer = context.placer.as_ref()?;
    Some((placer.shown_name(), TUNING.kind().to_plain(&placer.hand().tuning)))
}

/// The tuning that a guitar plays in where none is set.
fn tuning_left_out(guitar: &GeneratorSettings, context: &GeneratorSettingsContext) -> PlainValue {
    let of_instrument = instrument_tuning(guitar, context).map(|(_, tuning)| tuning);
    of_instrument.unwrap_or_else(|| TUNING.kind().to_plain(&OpenTuning::Standard))
}

/// An Accompaniment whose guitar plays the notes and the chords as they are written.
pub fn as_written() -> Option<GeneratorSettings> {
    let mut accompaniment = GeneratorSettings::of_kind(generators::ACCOMPANIMENT)?;
    load_preset(&mut accompaniment, &AS_WRITTEN_BAR).ok()?;
    Some(accompaniment)
}

/// What an Accompaniment does in its mode, as its page tells a person.
pub(crate) fn info(accompaniment: &GeneratorSettings) -> &'static str {
    match accompaniment.get(&MODE) {
        AccompanimentMode::Guitar => MSG_GUITAR_INFO,
        AccompanimentMode::Strum => MSG_STRUM_INFO,
        AccompanimentMode::KeysBand => MSG_KEYS_BAND_INFO,
    }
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

/// The strokes a bar's data writes, where it writes some.
fn written_strokes(bar: Option<&Data>) -> Option<&[Data]> {
    bar?.as_list().filter(|bar| !bar.is_empty())
}

/// Its guitar's bar of strokes: as written, else the folk strum; every word a stroke's, as the bar's check holds it.
pub fn bar(accompaniment: &GeneratorSettings) -> Vec<GuitarStroke> {
    bar_of(accompaniment.own(&BAR).as_ref())
}

/// A bar's strokes as its data writes them, else the folk strum's.
pub fn bar_of(bar: Option<&Data>) -> Vec<GuitarStroke> {
    match written_strokes(bar) {
        Some(bar) => {
            bar.iter().filter_map(|stroke| GuitarStroke::from_word(stroke.as_str()?)).collect()
        }
        None => DEFAULT_READY_BAR
            .strokes
            .iter()
            .filter_map(|stroke| GuitarStroke::from_word(stroke))
            .collect(),
    }
}

/// Which of the bar's strokes are accented, one for each stroke.
pub fn accents(accompaniment: &GeneratorSettings) -> Vec<bool> {
    accents_of(accompaniment.own(&BAR).as_ref(), accompaniment.own(&ACCENTS).as_ref())
}

/// Which of a bar's strokes are accented, by the data of its strokes and of its accents: the folk strum's where neither
/// is written, else each stroke as its accents say, a stroke past them unaccented.
pub fn accents_of(bar: Option<&Data>, accents: Option<&Data>) -> Vec<bool> {
    if written_strokes(bar).is_none() && accents.is_none() {
        return DEFAULT_READY_BAR.accents.to_vec();
    }
    let listed: Vec<bool> =
        accents.and_then(Data::as_list).unwrap_or(&[]).iter().map(Data::is_true).collect();
    (0..bar_of(bar).len())
        .map(|place| listed.get(place).is_some_and(|accented| *accented))
        .collect()
}

/// Its bar's name: the name of the ready-made bar it plays, else the word for a bar of its own.
pub fn bar_name(accompaniment: &GeneratorSettings) -> &'static str {
    ready_bar(accompaniment).map_or(MSG_OWN_BAR, |ready| ready.shown)
}

/// The ready-made bar it plays; none where its bar is one of its own.
pub(crate) fn ready_bar(accompaniment: &GeneratorSettings) -> Option<&'static ReadyBar> {
    played_ready_bar(&bar(accompaniment), &accents(accompaniment), accompaniment.get(&CELL))
}

/// The ready-made bar that plays strokes, accented as given, each lasting a cell; none where they are a bar of its
/// own.
pub fn played_ready_bar(
    strokes: &[GuitarStroke],
    accents: &[bool],
    cell: Time,
) -> Option<&'static ReadyBar> {
    let is_played = |ready: &&ReadyBar| {
        ready.strokes.iter().copied().eq(strokes.iter().map(|stroke| stroke.word()))
            && ready.accents == accents
            && ready.cell == cell
    };
    READY_BARS.iter().find(is_played)
}

/// How long each stroke of its bar lasts; its store takes no time that cannot be read, so this is never refused.
pub fn cell(accompaniment: &GeneratorSettings) -> Result<Time, NearestValueError> {
    Ok(accompaniment.get(&CELL))
}

/// An Accompaniment's settings in its file's order; its page showing its Mode with a guitar's Preset under it, then the
/// column of its mode: keys/band's Style, a strum's settings, or a guitar's chords beside its strokes.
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
    let chords = vec![
        CHORDS_FROM.id(),
        SHAPE.id(),
        POSITION.id(),
        CAPO.id(),
        STRINGS.id(),
        SINGLE_NOTES.id(),
        COLOR.id(),
        TUNING.id(),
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
        followed_track_entry(&CHORDS_FROM).when(follows_chords),
        ObjectSetting::of(&DIRECTION).when(strums),
        ObjectSetting::of(&BAR).when(plays_a_guitar).shown_by(|bar, _| bar_name(bar).to_string()),
        preset_entry().when(plays_a_guitar),
        ObjectSetting::of(&ACCENTS),
        ObjectSetting::of(&CELL),
        ObjectSetting::of(&TUNING)
            .when_in(has_own_tuning)
            .offering(tunings_offered)
            .defaulting_by(tuning_left_out)
            .inherited_from_named(instrument_tuning),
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
        restart_entry().when(plays_strings),
    ])
    .with_tab(SettingsTab {
        top: vec![MODE.id(), PRESET.id().again()],
        ..SettingsTab::new(
            tabs::ACCOMPANIMENT,
            vec![
                (MSG_KEYS_BAND_HEADING, keys_band),
                (MSG_STRUM_HEADING, strum),
                (MSG_CHORDS_HEADING, chords),
                (MSG_STROKES_HEADING, strokes),
            ],
        )
    })
}
