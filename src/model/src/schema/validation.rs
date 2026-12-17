// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the model's checks share: reading numbers, lengths and time signatures, the checks several objects' settings
//! use, and the pieces each object's own checks are made of. A value that names something, a pattern, a scale or a
//! track, is checked against the song or the set it is read in, through `KnownNames`.
//!
//! The checks refuse what the recorded answers refuse, with their messages where they are at hand; the deepest
//! ones (a built-in sound's own settings, a musician's settings by section) check the value's shape alone for now, as
//! far as the comparisons need.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_math::constants::characters;
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, TemplateValue};

use crate::file::constants::file_format;
use crate::objects::ids::TrackId;
use crate::objects::track_type::TrackType;
use crate::values::time_signature::TimeSignature;

/// What a check asks of the song or the set a value is read in.
pub(crate) trait KnownNames {
    fn has_scale(&self, name: &str) -> bool;
    fn has_pattern(&self, name: &str) -> bool;
    fn pattern_kind(&self, name: &str) -> Option<TrackType>;
    fn has_track(&self, id: TrackId) -> bool;
    fn has_groove(&self, name: &str) -> bool;
    fn has_generator_named(&self, name: &str) -> bool;
}

/// A setting's own check of a value, given the song or the set it is read in where that is known; a check that looks a
/// name up passes any name where it is not.
pub(crate) type Check = fn(&Data, Option<&dyn KnownNames>) -> Result<(), NearestValueError>;

pub(crate) fn refused(
    template: &str,
    fields: &[(&str, TemplateValue)],
) -> Result<(), NearestValueError> {
    Err(NearestValueError::new(named(template, fields)))
}

/// An exact length as a file holds it: a whole number, or text like 3/16.
pub(crate) fn fraction_data(value: Rational) -> Data {
    if value.is_whole() {
        return Data::Whole(value.numerator());
    }
    Data::Text(value.to_string())
}

/// A number written like 2 or 1/8, as an exact fraction; true and false refused.
pub(crate) fn number(value: &Data) -> Result<Rational, NearestValueError> {
    if matches!(value, Data::Bool(_)) {
        return Err(NearestValueError::new(named(
            errors::ERR_EXPECTED_NUMBER,
            &[(fill::VALUE, value.into())],
        )));
    }
    Rational::parse(&value.as_written()).map_err(|_| {
        NearestValueError::new(named(
            errors::ERR_EXPECTED_NUMBER_LIKE,
            &[(fill::VALUE, value.into())],
        ))
    })
}

/// A length in whole notes, which has to be more than zero.
pub(crate) fn positive_length(value: &Data) -> Result<Rational, NearestValueError> {
    let length = number(value)?;
    if length <= Rational::ZERO {
        return Err(NearestValueError::new(named(
            errors::ERR_LENGTH_NOT_POSITIVE,
            &[(fill::VALUE, value.into())],
        )));
    }
    Ok(length)
}

/// Whether a value is a whole number, or text of a fraction of whole numbers.
pub(crate) fn is_written_length(value: &Data) -> bool {
    match value {
        Data::Whole(_) => true,
        Data::Text(text) => {
            let (top, bottom) = text.split_once(characters::FRACTION_SLASH).unwrap_or((text, "1"));
            !top.is_empty()
                && !bottom.is_empty()
                && top.chars().chain(bottom.chars()).all(|digit| digit.is_ascii_digit())
        }
        _ => false,
    }
}

/// A length written as a whole number or a fraction, more than nothing and at most most; decimals refused.
pub fn written_length(value: &Data, most: Rational) -> Result<Rational, NearestValueError> {
    if !is_written_length(value) {
        return Err(NearestValueError::new(named(
            errors::ERR_BAD_WRITTEN_LENGTH,
            &[(fill::VALUE, value.into())],
        )));
    }
    let length = positive_length(value)?;
    if length > most {
        return Err(NearestValueError::new(named(
            errors::ERR_LENGTH_TOO_LONG,
            &[
                (fill::MOST, most.to_string().into()),
                (file_format::StatementPart::VALUE, value.into()),
            ],
        )));
    }
    Ok(length)
}

/// A length written as a whole number or a fraction, up to a longest; one too long has the longest nearest it, anything
/// else that is not a length none.
pub(crate) fn length_up_to(value: &Data, longest: Rational) -> Result<Rational, NearestValueError> {
    written_length(value, longest).map_err(|refusal| {
        let too_long = positive_length(value).is_ok_and(|length| length > longest);
        NearestValueError { nearest: too_long.then(|| fraction_data(longest)), ..refusal }
    })
}

/// A time signature written like 6/8.
pub(crate) fn time_signature(value: &Data) -> Result<TimeSignature, NearestValueError> {
    TimeSignature::from_text(&value.as_written()).map_err(NearestValueError::without_nearest)
}

/// A time setting: a count of bars, written like `2 bars`, or a length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarsOrLength {
    Bars(i64),
    Length(Rational),
}

impl BarsOrLength {
    /// The time in whole notes, a count of bars at a bar's length.
    pub fn to_whole_notes(self, bar: Rational) -> Rational {
        match self {
            BarsOrLength::Bars(count) => bar * Rational::whole(i128::from(count)),
            BarsOrLength::Length(length) => length,
        }
    }
}

/// The count of bars a text like `2 bars` or `1 bar` says, or None.
pub(crate) fn bars_written(value: &Data) -> Option<i64> {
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
pub fn time_length(value: &Data) -> Result<BarsOrLength, NearestValueError> {
    if let Some(count) = bars_written(value) {
        return Ok(BarsOrLength::Bars(count));
    }
    let refusal =
        || NearestValueError::new(named(errors::ERR_BAD_TIME, &[(fill::VALUE, value.into())]));
    let length = number(value).map_err(|_| refusal())?;
    if length <= Rational::ZERO {
        return Err(refusal());
    }
    Ok(BarsOrLength::Length(length))
}

pub(crate) fn names_in(value: &Data) -> Option<Vec<&str>> {
    value.as_list()?.iter().map(Data::as_str).collect()
}

fn named_in(names: Option<&dyn KnownNames>, test: impl Fn(&dyn KnownNames) -> bool) -> bool {
    names.is_none_or(test)
}

/// Passed where it fits, otherwise refused with a message and the fields it is filled with, made only when refused.
pub(crate) fn refused_unless(
    fits: bool,
    template: &str,
    fields: impl FnOnce() -> Vec<(&'static str, TemplateValue)>,
) -> Result<(), NearestValueError> {
    if fits {
        return Ok(());
    }
    refused(template, &fields())
}

/// A value as the only field of a refusal.
pub(crate) fn as_value_of(value: &Data) -> Vec<(&'static str, TemplateValue)> {
    vec![(file_format::StatementPart::VALUE, TemplateValue::from(value))]
}

/// Whether a check that looks a name up takes a value left blank.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Blank {
    Allowed,
    Refused,
}

/// A check that a value names something the set or song has: whether it may be blank, the question asked of the set
/// or song, and the refusal and the field it names the value in.
pub(crate) struct Lookup {
    pub(crate) blank: Blank,
    pub(crate) has: fn(&dyn KnownNames, &str) -> bool,
    pub(crate) refusal: &'static str,
    pub(crate) fill: &'static str,
}

impl Lookup {
    /// Passed where the value names something the set or song has, or where there is nothing to ask; a blank value
    /// passed only where blank is allowed.
    pub(crate) fn check(
        &self,
        value: &Data,
        names: Option<&dyn KnownNames>,
    ) -> Result<(), NearestValueError> {
        let fits = match value {
            Data::Null => self.blank == Blank::Allowed,
            Data::Text(name) => named_in(names, |song| (self.has)(song, name)),
            _ => false,
        };
        refused_unless(fits, self.refusal, || vec![(self.fill, TemplateValue::from(value))])
    }
}

/// A check that a value is the id of a track the song has, such as a clip's grab track, where the song is known: whether
/// it may be blank, and the refusal.
pub(crate) fn check_track_id(
    value: &Data,
    names: Option<&dyn KnownNames>,
    blank: Blank,
    refusal: &'static str,
) -> Result<(), NearestValueError> {
    let fits = match value {
        Data::Null => blank == Blank::Allowed,
        _ => TrackId::from_data(value).is_some_and(|id| named_in(names, |song| song.has_track(id))),
    };
    refused_unless(fits, refusal, || vec![(fill::TRACK, TemplateValue::from(value))])
}

/// A number written like 2 or 1/8, such as a song's tempo.
pub(crate) fn check_number(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    number(value).map(drop)
}

/// A time setting, bars or a length, such as an Arp's step.
pub(crate) fn check_time_length(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    time_length(value).map(drop)
}

/// Settings kept as their data, such as a clip's built-in generators' or a Musician's by section: a map.
pub(crate) fn check_settings_map(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    refused_unless(matches!(value, Data::Map(_)), errors::ERR_NOT_SETTINGS, || as_value_of(value))
}

/// Any value, such as the Generators page's order, which the set keeps as it is.
pub(crate) fn accept_anything(
    _value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    Ok(())
}

/// The generators a scene, a track or a clip runs: names, each a generator the set has.
pub(crate) fn check_generator_names(
    value: &Data,
    names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    let Some(listed) = names_in(value) else {
        return refused(errors::ERR_NOT_GENERATOR_NAMES, &as_value_of(value));
    };
    match listed.into_iter().find(|name| !named_in(names, |set| set.has_generator_named(name))) {
        Some(missing) => refused(errors::ERR_NO_GENERATOR_CALLED, &[(fill::NAME, missing.into())]),
        None => Ok(()),
    }
}

/// A groove chosen: blank, off, or a groove the song has.
pub(crate) fn check_groove_choice(
    value: &Data,
    names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    match value {
        Data::Null | Data::Bool(false) => Ok(()),
        Data::Text(name) if named_in(names, |song| song.has_groove(name)) => Ok(()),
        Data::Text(_) => {
            refused(errors::ERR_NO_SUCH_GROOVE, &[(fill::NAME, TemplateValue::from(value))])
        }
        _ => refused(errors::ERR_GROOVE_NOT_NAME_OR_FALSE, &as_value_of(value)),
    }
}
