// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Checking a setting's value against its description, the one
//! check reading a file and a setter share. A value that names something, a pattern, a scale or a track, is checked against
//! the song or the set it is read in, through `Context`.
//!
//! The checks refuse what the frozen answers refuse, with their messages where they are at hand; the deepest
//! ones (a built-in sound's own settings, keyswitches, statements, a musician's settings by section) check the value's
//! shape alone for now, as far as the comparisons need.

use llamatron_description::refusal::Refusal;
use llamatron_math::Rational;
use llamatron_names::midi::{MAX_CC_NUMBER, MIN_CC_NUMBER};
use llamatron_names::{
    characters, file_format, fill, generator_names, genre_names, problem_keys, spec,
};
use llamatron_strings::{errors, messages, named, reprs, Value};

use crate::file::data::Data;
use crate::objects::track_kind::TrackKind;
use crate::schema::tables::limits;
use crate::schema::tables::settings::{Check, Described, Nearest, Plain, Setting};
use crate::values::tables::note::ROOT_NAMES;
use crate::values::time_signature::TimeSignature;

/// A value refused, with what is wrong with it, and the value nearest it allowed, where there is one.
#[derive(Clone, Debug, PartialEq)]
pub struct InvalidValue {
    pub message: String,
    pub nearest: NearestValue,
    /// Where inside the thing being read the value was, such as a pattern's row, said after the thing's own place.
    pub within: Option<String>,
}

/// A value refused by the schema's check, as the refusal an object's setter gives, its text kept.
impl From<InvalidValue> for Refusal {
    fn from(invalid: InvalidValue) -> Refusal {
        Refusal::new(invalid.message)
    }
}

impl InvalidValue {
    pub fn new(message: String) -> InvalidValue {
        InvalidValue {
            message,
            nearest: NearestValue::None,
            within: None,
        }
    }

    /// The same refusal, found at a place inside the thing being read.
    pub fn within(self, place: &str) -> InvalidValue {
        InvalidValue {
            within: Some(place.to_string()),
            ..self
        }
    }
}

/// The allowed value nearest a wrong one: none, leaving the setting out (its default), or a value.
#[derive(Clone, Debug, PartialEq)]
pub enum NearestValue {
    None,
    LeftOut,
    Value(Data),
}

/// What a check asks of the song or the set a value is read in.
pub trait Context {
    fn has_scale(&self, name: &str) -> bool;
    fn has_pattern(&self, name: &str) -> bool;
    fn pattern_kind(&self, name: &str) -> Option<TrackKind>;
    fn has_track(&self, name: &str) -> bool;
    fn has_groove(&self, name: &str) -> bool;
    fn has_generator_named(&self, name: &str) -> bool;
}

fn refused(template: &str, fields: &[(&str, Value)]) -> Result<(), InvalidValue> {
    Err(InvalidValue::new(named(template, fields)))
}

/// Items as text for a message, separated by commas.
pub fn listed<T: AsRef<str>>(items: &[T]) -> String {
    items
        .iter()
        .map(|item| item.as_ref().to_string())
        .collect::<Vec<_>>()
        .join(messages::MSG_LIST_JOIN)
}

fn plain_texts(choices: &[Plain]) -> Vec<String> {
    choices.iter().map(plain_text).collect()
}

fn plain_text(plain: &Plain) -> String {
    match plain {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Float(float) => llamatron_math::number::shortest_float_text(*float),
        Plain::Flag(flag) => if *flag { "True" } else { "False" }.into(),
        Plain::Null => "None".into(),
        Plain::List(items) => format!(
            "[{}]",
            items
                .iter()
                .map(plain_text)
                .collect::<Vec<_>>()
                .join(reprs::REPR_ITEMS_JOIN)
        ),
    }
}

/// Whether a value is a choice, as Python's `in` compares them: equal kinds by value, and a whole number equal to a float.
fn is_choice(value: &Data, choice: &Plain) -> bool {
    match (value, choice) {
        (Data::Text(text), Plain::Text(other)) => text == other,
        (Data::Whole(whole), Plain::Whole(other)) => *whole == *other as i128,
        (Data::Bool(flag), Plain::Flag(other)) => flag == other,
        (Data::Bool(flag), Plain::Whole(other)) => (*flag as i64) == *other,
        (Data::Whole(whole), Plain::Flag(other)) => *whole == *other as i128,
        (Data::Float(float), Plain::Float(other)) => float == other,
        (Data::Float(float), Plain::Whole(other)) => *float == *other as f64,
        (Data::Null, Plain::Null) => true,
        _ => false,
    }
}

/// A plain choice as data.
pub fn plain_data(plain: &Plain) -> Data {
    match plain {
        Plain::Text(text) => Data::text(text),
        Plain::Whole(whole) => Data::whole(*whole),
        Plain::Float(float) => Data::Float(*float),
        Plain::Flag(flag) => Data::Bool(*flag),
        Plain::Null => Data::Null,
        Plain::List(items) => Data::List(items.iter().map(plain_data).collect()),
    }
}

/// A whole number within the bounds a setting has, refused with the nearest whole number that fits.
fn whole_number(
    name: &str,
    value: &Data,
    (lowest, highest): (Option<i64>, Option<i64>),
    error: &str,
) -> Result<(), InvalidValue> {
    let fits = value.as_whole().is_some_and(|whole| {
        lowest.is_none_or(|low| whole >= low as i128)
            && highest.is_none_or(|high| whole <= high as i128)
    });
    if fits {
        return Ok(());
    }
    let bound = |bound: Option<i64>| bound.map(Value::from).unwrap_or(Value::Text("None".into()));
    let result = refused(
        error,
        &[
            (file_format::FileLayout::NAME, name.into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
            (spec::LOWEST, bound(lowest)),
            (spec::HIGHEST, bound(highest)),
            (spec::MOST, bound(highest)),
        ],
    );
    result.map_err(|refusal| InvalidValue {
        nearest: nearest_whole(value, lowest, highest),
        ..refusal
    })
}

/// What a setting offers: its choices, the one a wrong value is nearest to, where it has one, and what is said of a
/// value that is none of them.
#[derive(Clone, Copy)]
struct Offered<'c> {
    choices: &'c [Plain],
    default: Option<Plain>,
    error: &'c str,
}

/// One of a setting's choices, refused with its default nearest, or with the setting left out where it has none.
fn choice(name: &str, value: &Data, offered: &Offered<'_>) -> Result<(), InvalidValue> {
    let Offered {
        choices,
        default,
        error,
    } = *offered;
    if choices.iter().any(|choice| is_choice(value, choice)) {
        return Ok(());
    }
    let nearest = default
        .map(|choice| NearestValue::Value(plain_data(&choice)))
        .unwrap_or(NearestValue::LeftOut);
    let result = refused(
        error,
        &[
            (file_format::FileLayout::NAME, name.into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
            (problem_keys::CHOICES, listed(&plain_texts(choices)).into()),
        ],
    );
    result.map_err(|refusal| InvalidValue { nearest, ..refusal })
}

/// Check a value against a setting's description, the song or set given for one that names something.
pub fn check(
    setting: &Setting,
    value: &Data,
    context: Option<&dyn Context>,
) -> Result<(), InvalidValue> {
    let name = setting.name;
    let shown = || Value::from(value);
    match setting.described {
        Described::Flag { error } | Described::Text { error } => {
            let fits = matches!(
                (setting.described, value),
                (Described::Flag { .. }, Data::Bool(_)) | (Described::Text { .. }, Data::Text(_))
            );
            if fits {
                return Ok(());
            }
            refused(
                error,
                &[
                    (file_format::FileLayout::NAME, name.into()),
                    (file_format::StatementPart::VALUE, shown()),
                ],
            )
        }
        Described::WholeNumber {
            lowest,
            highest,
            error,
        } => whole_number(name, value, (lowest, highest), error),
        Described::Choice {
            choices,
            default,
            error,
        } => {
            let offered = Offered {
                choices,
                default,
                error,
            };
            choice(name, value, &offered)
        }
        Described::TimeLength {
            most,
            blank_allowed,
        } => {
            if value.is_null() && blank_allowed {
                return Ok(());
            }
            let longest = Rational::new(most.0 as i128, most.1 as i128);
            // A length too long has the longest allowed nearest it; anything else that is not a length has none.
            written_length(value, longest)
                .map(|_| ())
                .map_err(|refusal| {
                    let too_long = positive_length(value).is_ok_and(|length| length > longest);
                    let nearest = if too_long {
                        NearestValue::Value(fraction_data(longest))
                    } else {
                        NearestValue::None
                    };
                    InvalidValue { nearest, ..refusal }
                })
        }
        Described::Checked {
            check: function,
            arguments,
            needs_song,
            nearest,
        } => {
            let context = if needs_song { context } else { None };
            let result = checked(function, arguments, value, context);
            result.map_err(|refusal| InvalidValue {
                nearest: nearest
                    .map(|kind| nearest_of(kind, value))
                    .unwrap_or(NearestValue::None),
                ..refusal
            })
        }
    }
}

fn nearest_whole(value: &Data, lowest: Option<i64>, highest: Option<i64>) -> NearestValue {
    let Some(whole) = value.as_whole() else {
        return NearestValue::None;
    };
    if let Some(low) = lowest.filter(|low| whole < *low as i128) {
        return NearestValue::Value(Data::whole(low));
    }
    if let Some(high) = highest.filter(|high| whole > *high as i128) {
        return NearestValue::Value(Data::whole(high));
    }
    NearestValue::Value(value.clone())
}

fn nearest_of(kind: Nearest, value: &Data) -> NearestValue {
    match kind {
        Nearest::TempoPercent => match number(value) {
            Ok(percent) => {
                let lowest = Rational::whole(limits::MIN_TEMPO_PERCENT as i128);
                let highest = Rational::whole(limits::MAX_TEMPO_PERCENT as i128);
                NearestValue::Value(fraction_data(percent.clamp(lowest, highest)))
            }
            Err(_) => NearestValue::None,
        },
        Nearest::ArpOffsets => NearestValue::None,
        Nearest::GrooveCells => match groove_amounts(value) {
            Some(amounts) => NearestValue::Value(Data::List(
                amounts
                    .into_iter()
                    .map(|amount| {
                        Data::Whole(amount.clamp(
                            limits::MIN_GROOVE_AMOUNT as i128,
                            limits::MAX_GROOVE_AMOUNT as i128,
                        ))
                    })
                    .collect(),
            )),
            None => NearestValue::None,
        },
    }
}

/// A groove's amounts, where a value is a list of as many whole numbers as a groove may hold.
fn groove_amounts(value: &Data) -> Option<Vec<i128>> {
    let cells = value.as_list()?;
    if !(limits::MIN_GROOVE_CELLS as usize..=limits::MAX_GROOVE_CELLS as usize)
        .contains(&cells.len())
    {
        return None;
    }
    cells.iter().map(Data::as_whole).collect()
}

/// An exact length as a file holds it: a whole number, or text like 3/16.
pub fn fraction_data(value: Rational) -> Data {
    if value.is_whole() {
        return Data::Whole(value.numerator());
    }
    Data::Text(value.to_string())
}

/// A number written like 2 or 1/8, as an exact fraction; true and false refused.
pub fn number(value: &Data) -> Result<Rational, InvalidValue> {
    if matches!(value, Data::Bool(_)) {
        return Err(InvalidValue::new(named(
            errors::ERR_EXPECTED_NUMBER,
            &[(fill::VALUE, value.into())],
        )));
    }
    Rational::parse(&value.as_written()).map_err(|_| {
        InvalidValue::new(named(
            errors::ERR_EXPECTED_NUMBER_LIKE,
            &[(fill::VALUE, value.into())],
        ))
    })
}

/// A length in whole notes, which has to be more than zero.
pub fn positive_length(value: &Data) -> Result<Rational, InvalidValue> {
    let length = number(value)?;
    if length <= Rational::ZERO {
        return Err(InvalidValue::new(named(
            errors::ERR_LENGTH_NOT_POSITIVE,
            &[(fill::VALUE, value.into())],
        )));
    }
    Ok(length)
}

/// Whether a value is a whole number, or text of a fraction of whole numbers.
pub fn is_written_length(value: &Data) -> bool {
    match value {
        Data::Whole(_) => true,
        Data::Text(text) => {
            let (top, bottom) = text
                .split_once(characters::FRACTION_SLASH)
                .unwrap_or((text, "1"));
            !top.is_empty()
                && !bottom.is_empty()
                && top
                    .chars()
                    .chain(bottom.chars())
                    .all(|digit| digit.is_ascii_digit())
        }
        _ => false,
    }
}

/// A length written as a whole number or a fraction, more than nothing and at most most; decimals refused.
pub fn written_length(value: &Data, most: Rational) -> Result<Rational, InvalidValue> {
    if !is_written_length(value) {
        return Err(InvalidValue::new(named(
            errors::ERR_BAD_WRITTEN_LENGTH,
            &[(fill::VALUE, value.into())],
        )));
    }
    let length = positive_length(value)?;
    if length > most {
        return Err(InvalidValue::new(named(
            errors::ERR_LENGTH_TOO_LONG,
            &[
                (spec::MOST, most.to_string().into()),
                (file_format::StatementPart::VALUE, value.into()),
            ],
        )));
    }
    Ok(length)
}

/// A time signature written like 6/8.
pub fn time_signature(value: &Data) -> Result<TimeSignature, InvalidValue> {
    TimeSignature::from_text(&value.as_written()).map_err(|problem| InvalidValue::new(problem.0))
}

/// A time setting: a count of bars, written like `2 bars`, or a length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimeLength {
    Bars(i64),
    Length(Rational),
}

/// The count of bars a text like `2 bars` or `1 bar` says, or None.
pub fn bars_written(value: &Data) -> Option<i64> {
    let text = value.as_str()?;
    if text == file_format::ONE_BAR_WRITTEN {
        return Some(1);
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let pattern_words = file_format::BARS_WRITTEN.split_whitespace().count();
    if words.len() != pattern_words || !words[0].chars().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let count: i64 = words[0].parse().ok()?;
    (named(file_format::BARS_WRITTEN, &[(fill::COUNT, words[0].into())]) == text && count > 0)
        .then_some(count)
}

/// A time setting as bars or a positive length.
pub fn time_length(value: &Data) -> Result<TimeLength, InvalidValue> {
    if let Some(count) = bars_written(value) {
        return Ok(TimeLength::Bars(count));
    }
    let refusal = || InvalidValue::new(named(errors::ERR_BAD_TIME, &[(fill::VALUE, value.into())]));
    let length = number(value).map_err(|_| refusal())?;
    if length <= Rational::ZERO {
        return Err(refusal());
    }
    Ok(TimeLength::Length(length))
}

/// A version's parts, its three whole numbers.
const VERSION_PARTS: usize = 3;

/// Whether a value is three whole numbers joined by dots, a version.
pub fn is_version(value: &Data) -> bool {
    let Some(text) = value.as_str() else {
        return false;
    };
    let parts: Vec<&str> = text.split(characters::VERSION_SEPARATOR).collect();
    parts.len() == VERSION_PARTS
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|digit| digit.is_ascii_digit()))
}

fn names_in(value: &Data) -> Option<Vec<&str>> {
    value.as_list()?.iter().map(Data::as_str).collect()
}

fn named_in(context: Option<&dyn Context>, test: impl Fn(&dyn Context) -> bool) -> bool {
    context.is_none_or(test)
}

/// A setting's own check, named by its description: each check a line, the longer ones
/// functions of their own below.
fn checked(
    function: Check,
    arguments: &[Plain],
    value: &Data,
    context: Option<&dyn Context>,
) -> Result<(), InvalidValue> {
    let shown = || Value::from(value);
    let as_value = || vec![(file_format::StatementPart::VALUE, shown())];
    let named_as = |fill_name: &'static str| move || vec![(fill_name, shown())];
    match function {
        Check::Name => refused_unless(
            value.is_null() || value.as_str().is_some(),
            errors::ERR_INVALID_NAME,
            named_as(file_format::FileLayout::NAME),
        ),
        Check::Number | Check::Glide => number(value).map(|_| ()),
        Check::TimeLength => time_length(value).map(|_| ()),
        Check::TimeSignature => time_signature(value).map(|_| ()),
        Check::SceneName => refused_unless(
            value.as_str().is_some(),
            errors::ERR_SCENE_NAME_NOT_TEXT,
            as_value,
        ),
        Check::SceneScaleName => SCENE_SCALE.check(value, context),
        Check::SongScaleName => SONG_SCALE.check(value, context),
        Check::ClipScaleName => CLIP_SCALE.check(value, context),
        Check::TempoPercent => tempo_percent(value),
        Check::PatternName => CLIP_PATTERN.check(value, context),
        Check::PatternNames => pattern_names(value, context),
        Check::GrabTrackName => GRAB_TRACK.check(value, context),
        Check::ChainNames => chain_names(value, context),
        Check::GrooveChoice => groove_choice(value, context),
        Check::SongGrooveName => SONG_GROOVE.check(value, context),
        Check::PreviewInstrument => PREVIEW_INSTRUMENT.check(value, context),
        Check::WizardChoices => refused_unless(
            matches!(value, Data::Null | Data::Map(_)),
            errors::ERR_SONG_BAD_WIZARD,
            as_value,
        ),
        Check::Anything => Ok(()),
        Check::Version => refused_unless(is_version(value), errors::ERR_SONG_BAD_VERSION, as_value),
        Check::CcNumbers => cc_numbers(value),
        Check::ResetDraws => reset_draws(value),
        Check::DrawSlots => draw_slots(value),
        Check::DriftRoot => drift_root(value),
        Check::DriftScaleName => refused_unless(
            value.as_str().is_some_and(|name| !name.is_empty()),
            errors::ERR_DRIFT_BAD_SCALE,
            as_value,
        ),
        Check::ProgressionChords => progression_chords(value),
        Check::ProgressionRow => progression_row(arguments, value),
        Check::TensionsRow => progression_tensions(value),
        Check::GuitarBar => guitar_bar(value),
        Check::GuitarAccents => guitar_accents(value),
        Check::StepRow => step_row(value),
        Check::ArpOffsets => refused_unless(
            matches!(value, Data::List(_)),
            errors::ERR_GENERATOR_BAD_OFFSETS,
            named_as(problem_keys::PROBLEM),
        ),
        Check::Mixers => refused_unless(
            value
                .as_list()
                .is_some_and(|mixers| mixers.iter().all(|mixer| mixer.as_map().is_some())),
            errors::ERR_MIXERS_NOT_LIST,
            as_value,
        ),
        Check::Sound
        | Check::BuiltIns
        | Check::MusicianBySection
        | Check::InstrumentPreview
        | Check::Mixer => refused_unless(
            matches!(value, Data::Map(_)),
            errors::ERR_NOT_SETTINGS,
            as_value,
        ),
        Check::Keyswitches => keyswitches(value),
        Check::GrooveCells => groove_cells(value),
        Check::ScaleRoot => scale_root(value),
        Check::ScaleKind => scale_kind(value),
        Check::Statements => statement_count(value),
    }
}

/// Whether a check that looks a name up takes a value left blank.
#[derive(Clone, Copy, PartialEq)]
enum Blank {
    Allowed,
    Refused,
}

/// Passed where it fits, otherwise refused with a message and the fields it is filled with, made only when refused.
fn refused_unless(
    fits: bool,
    template: &str,
    fields: impl FnOnce() -> Vec<(&'static str, Value)>,
) -> Result<(), InvalidValue> {
    if fits {
        return Ok(());
    }
    refused(template, &fields())
}

/// A check that a value names something the set or song has: whether it may be blank, the question asked of the set
/// or song, and the refusal and the field it names the value in.
struct Lookup {
    blank: Blank,
    has: fn(&dyn Context, &str) -> bool,
    refusal: &'static str,
    fill: &'static str,
}

impl Lookup {
    /// Passed where the value names something the set or song has, or where there is nothing to ask; a blank value
    /// passed only where blank is allowed.
    fn check(&self, value: &Data, context: Option<&dyn Context>) -> Result<(), InvalidValue> {
        let fits = match value {
            Data::Null => self.blank == Blank::Allowed,
            Data::Text(name) => named_in(context, |song| (self.has)(song, name)),
            _ => false,
        };
        refused_unless(fits, self.refusal, || vec![(self.fill, Value::from(value))])
    }
}

/// A scene's scale: blank, or a scale the song has.
const SCENE_SCALE: Lookup = Lookup {
    blank: Blank::Allowed,
    has: |song, name| song.has_scale(name),
    refusal: errors::ERR_SCENE_NO_SUCH_SCALE,
    fill: fill::SCALE,
};

/// A song's scale: blank, or a scale the set has.
const SONG_SCALE: Lookup = Lookup {
    blank: Blank::Allowed,
    has: |song, name| song.has_scale(name),
    refusal: errors::ERR_SONG_NO_SUCH_SCALE,
    fill: fill::SCALE,
};

/// A clip's scale: a scale the song has.
const CLIP_SCALE: Lookup = Lookup {
    blank: Blank::Refused,
    has: |song, name| song.has_scale(name),
    refusal: errors::ERR_SCENE_NO_SUCH_SCALE,
    fill: fill::SCALE,
};

/// A clip's pattern: a pattern the song has.
const CLIP_PATTERN: Lookup = Lookup {
    blank: Blank::Refused,
    has: |song, name| song.has_pattern(name),
    refusal: errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
    fill: fill::NAME,
};

/// A clip's grab track: a track the song has.
const GRAB_TRACK: Lookup = Lookup {
    blank: Blank::Refused,
    has: |song, name| song.has_track(name),
    refusal: errors::ERR_NO_GRAB_TRACK,
    fill: fill::NAME,
};

/// A song's groove: a groove the set has.
const SONG_GROOVE: Lookup = Lookup {
    blank: Blank::Refused,
    has: |song, name| song.has_groove(name),
    refusal: errors::ERR_SONG_NO_SUCH_GROOVE,
    fill: fill::NAME,
};

/// A song's preview instrument: blank, or a track the song has.
const PREVIEW_INSTRUMENT: Lookup = Lookup {
    blank: Blank::Allowed,
    has: |song, name| song.has_track(name),
    refusal: errors::ERR_SONG_NO_SUCH_PREVIEW_INSTRUMENT,
    fill: fill::NAME,
};

/// A value as the only field of a refusal.
fn as_value_of(value: &Data) -> Vec<(&'static str, Value)> {
    vec![(file_format::StatementPart::VALUE, Value::from(value))]
}

/// A scene's tempo as a percent of the song's, within its bounds.
fn tempo_percent(value: &Data) -> Result<(), InvalidValue> {
    let percent = number(value)?;
    let fits = Rational::whole(limits::MIN_TEMPO_PERCENT as i128) <= percent
        && percent <= Rational::whole(limits::MAX_TEMPO_PERCENT as i128);
    refused_unless(fits, errors::ERR_BAD_TEMPO_PERCENT, || {
        vec![
            (spec::LOWEST, limits::MIN_TEMPO_PERCENT.into()),
            (spec::HIGHEST, limits::MAX_TEMPO_PERCENT.into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
        ]
    })
}

/// A clip's patterns: names, at least one, each a pattern the song has, all of one kind.
fn pattern_names(value: &Data, context: Option<&dyn Context>) -> Result<(), InvalidValue> {
    let Some(names) = names_in(value).filter(|names| !names.is_empty()) else {
        return refused(errors::ERR_NOT_PATTERN_NAMES, &as_value_of(value));
    };
    let Some(song) = context else { return Ok(()) };
    if let Some(missing) = names.iter().find(|name| !song.has_pattern(name)) {
        return refused(
            errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
            &[(file_format::FileLayout::NAME, (*missing).into())],
        );
    }
    let first_kind = names.first().and_then(|name| song.pattern_kind(name));
    if names
        .iter()
        .any(|name| song.pattern_kind(name) != first_kind)
    {
        return refused(errors::ERR_PATTERNS_DRUMS_AND_NOTES, &[]);
    }
    Ok(())
}

/// A chain's generators: names, each a generator the set has.
fn chain_names(value: &Data, context: Option<&dyn Context>) -> Result<(), InvalidValue> {
    let Some(names) = names_in(value) else {
        return refused(errors::ERR_NOT_CHAIN_NAMES, &as_value_of(value));
    };
    match names
        .into_iter()
        .find(|name| !named_in(context, |set| set.has_generator_named(name)))
    {
        Some(missing) => refused(
            errors::ERR_NO_GENERATOR_CALLED,
            &[(fill::NAME, missing.into())],
        ),
        None => Ok(()),
    }
}

/// A groove chosen: blank, off, or a groove the song has.
fn groove_choice(value: &Data, context: Option<&dyn Context>) -> Result<(), InvalidValue> {
    match value {
        Data::Null | Data::Bool(false) => Ok(()),
        Data::Text(name) if named_in(context, |song| song.has_groove(name)) => Ok(()),
        Data::Text(_) => refused(
            errors::ERR_NO_SUCH_GROOVE,
            &[(fill::NAME, Value::from(value))],
        ),
        _ => refused(errors::ERR_GROOVE_NOT_NAME_OR_FALSE, &as_value_of(value)),
    }
}

/// A track's CC numbers: one a lane, each blank or a CC's number.
fn cc_numbers(value: &Data) -> Result<(), InvalidValue> {
    let lanes = file_format::CC_ROWS.len();
    let is_cc_number = |number: &Data| {
        number.is_null()
            || number.as_whole().is_some_and(|whole| {
                (MIN_CC_NUMBER as i128..=MAX_CC_NUMBER as i128).contains(&whole)
            })
    };
    let fits = value
        .as_list()
        .is_some_and(|numbers| numbers.len() == lanes && numbers.iter().all(is_cc_number));
    refused_unless(fits, errors::ERR_BAD_CC_NUMBERS, || {
        vec![
            (generator_names::LANES, lanes.into()),
            (spec::LOWEST, MIN_CC_NUMBER.into()),
            (spec::HIGHEST, MAX_CC_NUMBER.into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
        ]
    })
}

/// The draws a pattern or clip resets: names of draws.
fn reset_draws(value: &Data) -> Result<(), InvalidValue> {
    let fits = names_in(value).is_some_and(|names| {
        names
            .iter()
            .all(|name| file_format::DRAW_NAMES.contains(name))
    });
    refused_unless(fits, errors::ERR_BAD_RESET_DRAWS, || {
        vec![
            (problem_keys::NAMES, listed(file_format::DRAW_NAMES).into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
        ]
    })
}

/// A draw's slots: a list of a count within its bounds.
fn draw_slots(value: &Data) -> Result<(), InvalidValue> {
    let slot_counts = limits::MIN_DRAW_SLOTS as usize..=limits::MAX_DRAW_SLOTS as usize;
    let fits = value
        .as_list()
        .is_some_and(|slots| slot_counts.contains(&slots.len()));
    refused_unless(fits, errors::ERR_BAD_DRAW_SLOTS, || {
        vec![
            (spec::LOWEST, limits::MIN_DRAW_SLOTS.into()),
            (spec::HIGHEST, limits::MAX_DRAW_SLOTS.into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
        ]
    })
}

/// A chord progression's chords: a count within its bounds, each a degree within its bounds.
fn progression_chords(value: &Data) -> Result<(), InvalidValue> {
    let counts = limits::MIN_PROGRESSION_CHORDS as usize..=limits::MAX_PROGRESSION_CHORDS as usize;
    let degrees = limits::MIN_PROGRESSION_DEGREE as i128..=limits::MAX_PROGRESSION_DEGREE as i128;
    let is_degree = |degree: &Data| {
        degree
            .as_whole()
            .is_some_and(|whole| degrees.contains(&whole))
    };
    let fits = value
        .as_list()
        .is_some_and(|chords| counts.contains(&chords.len()) && chords.iter().all(is_degree));
    refused_unless(fits, errors::ERR_BAD_PROGRESSION_CHORDS, || {
        vec![
            (spec::MOST, limits::MAX_PROGRESSION_CHORDS.into()),
            (spec::LOWEST, limits::MIN_PROGRESSION_DEGREE.into()),
            (spec::HIGHEST, limits::MAX_PROGRESSION_DEGREE.into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
        ]
    })
}

/// A chord progression's row: each value blank or one of those the row allows, given as the check's argument.
fn progression_row(arguments: &[Plain], value: &Data) -> Result<(), InvalidValue> {
    let allowed: Vec<Data> = match arguments.first() {
        Some(Plain::List(items)) => items.iter().map(plain_data).collect(),
        _ => Vec::new(),
    };
    let fits = value.as_list().is_some_and(|values| {
        values
            .iter()
            .all(|item| item.is_null() || allowed.contains(item))
    });
    refused_unless(fits, errors::ERR_BAD_PROGRESSION_ROW, || as_value_of(value))
}

/// A chord's tensions: at least one, each a tension known by name, none twice.
fn is_tensions(item: &Data) -> bool {
    let Some(tensions) = item.as_list() else {
        return false;
    };
    let mut seen: Vec<&Data> = Vec::new();
    for tension in tensions {
        let known = tension.as_str().is_some_and(|name| {
            file_format::TENSIONS
                .iter()
                .any(|(known, _)| *known == name)
        });
        if seen.contains(&tension) || !known {
            return false;
        }
        seen.push(tension);
    }
    !tensions.is_empty()
}

/// A chord progression's tensions row: each value blank or a chord's tensions.
fn progression_tensions(value: &Data) -> Result<(), InvalidValue> {
    let fits = value.as_list().is_some_and(|values| {
        values
            .iter()
            .all(|item| item.is_null() || is_tensions(item))
    });
    refused_unless(fits, errors::ERR_BAD_PROGRESSION_TENSIONS, || {
        as_value_of(value)
    })
}

/// An Accompaniment's bar: at least one stroke, each a stroke known by name.
fn guitar_bar(value: &Data) -> Result<(), InvalidValue> {
    let is_stroke = |stroke: &Data| {
        stroke
            .as_str()
            .is_some_and(|name| file_format::STROKES.contains(&name))
    };
    let fits = value
        .as_list()
        .is_some_and(|strokes| !strokes.is_empty() && strokes.iter().all(is_stroke));
    refused_unless(fits, errors::ERR_BAD_GUITAR_BAR, || as_value_of(value))
}

/// A row of steps on or off, of a count within its bounds.
fn step_row(value: &Data) -> Result<(), InvalidValue> {
    let counts = limits::MIN_STEP_ROW as usize..=limits::MAX_STEP_ROW as usize;
    let fits = value.as_list().is_some_and(|steps| {
        counts.contains(&steps.len()) && steps.iter().all(|step| matches!(step, Data::Bool(_)))
    });
    refused_unless(fits, errors::ERR_BAD_STEP_ROW, || as_value_of(value))
}

/// An instrument's keyswitches: one a slot.
fn keyswitches(value: &Data) -> Result<(), InvalidValue> {
    let fits = value
        .as_list()
        .is_some_and(|slots| slots.len() == file_format::KEYSWITCH_SLOT_COUNT as usize);
    refused_unless(fits, errors::ERR_BAD_KEYSWITCHES, || {
        vec![
            (
                problem_keys::COUNT,
                file_format::KEYSWITCH_SLOT_COUNT.into(),
            ),
            (file_format::StatementPart::VALUE, Value::from(value)),
        ]
    })
}

/// A groove's cells: a count within its bounds, each an amount within its bounds.
fn groove_cells(value: &Data) -> Result<(), InvalidValue> {
    let amounts = limits::MIN_GROOVE_AMOUNT as i128..=limits::MAX_GROOVE_AMOUNT as i128;
    let fits = groove_amounts(value)
        .is_some_and(|cells| cells.iter().all(|amount| amounts.contains(amount)));
    refused_unless(fits, errors::ERR_BAD_GROOVE_CELLS, || {
        vec![
            (generator_names::FEWEST, limits::MIN_GROOVE_CELLS.into()),
            (spec::MOST, limits::MAX_GROOVE_CELLS.into()),
            (spec::LOWEST, limits::MIN_GROOVE_AMOUNT.into()),
            (spec::HIGHEST, limits::MAX_GROOVE_AMOUNT.into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
        ]
    })
}

/// A scale's kind, read as the member name it means, so that 'natural minor' is NATURAL_MINOR.
fn scale_kind(value: &Data) -> Result<(), InvalidValue> {
    let member = value
        .as_written()
        .trim()
        .to_uppercase()
        .replace(characters::SPACE, "_");
    let fits = crate::values::scale::ScaleType::named(&member).is_some();
    refused_unless(fits, errors::ERR_UNKNOWN_SCALE_TYPE, || {
        vec![
            (file_format::FileLayout::KIND, Value::from(value)),
            (
                problem_keys::NAMES,
                crate::values::scale::ScaleType::file_names()
                    .join(messages::MSG_LIST_JOIN)
                    .into(),
            ),
        ]
    })
}

/// A step's statements: no more than its most.
fn statement_count(value: &Data) -> Result<(), InvalidValue> {
    let fits = value
        .as_list()
        .is_some_and(|statements| statements.len() <= limits::MAX_STATEMENTS as usize);
    refused_unless(fits, errors::ERR_TOO_MANY_STATEMENTS, || {
        vec![
            (spec::MOST, limits::MAX_STATEMENTS.into()),
            (file_format::StatementPart::VALUE, Value::from(value)),
        ]
    })
}

/// A Drift's root: a note's name.
fn drift_root(value: &Data) -> Result<(), InvalidValue> {
    refused_unless(
        value
            .as_str()
            .is_some_and(|name| ROOT_NAMES.contains(&name)),
        errors::ERR_DRIFT_BAD_ROOT,
        || {
            vec![
                (genre_names::ROOTS, listed(ROOT_NAMES).into()),
                (file_format::StatementPart::VALUE, Value::from(value)),
            ]
        },
    )
}

/// An Accompaniment's accents: each on or off.
fn guitar_accents(value: &Data) -> Result<(), InvalidValue> {
    refused_unless(
        value
            .as_list()
            .is_some_and(|accents| accents.iter().all(|accent| matches!(accent, Data::Bool(_)))),
        errors::ERR_BAD_GUITAR_ACCENTS,
        || as_value_of(value),
    )
}

/// A scale's root: a note's name.
fn scale_root(value: &Data) -> Result<(), InvalidValue> {
    refused_unless(
        value
            .as_str()
            .is_some_and(|root| crate::values::note::semitones_above_c(root).is_some()),
        errors::ERR_EXPECTED_ROOT_NOTE,
        || vec![(file_format::ScaleSetting::ROOT, Value::from(value))],
    )
}
