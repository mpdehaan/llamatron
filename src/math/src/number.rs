// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number as a set file's values hold one: a whole number, an exact rational, or a float, mixed by Python's rules, so
//! that llamatron rounds exactly where llamatron rounded and its exports come out byte for byte the same.
//!
//! Python's rules, which this keeps: whole numbers stay whole under +, - and *, and give a float under / (true division);
//! a rational with a whole number or a rational stays exact; anything with a float gives a float. Comparison is exact
//! across the kinds, as Python compares an int, a Fraction and a float by their exact values. Text is written as Python's
//! str() writes each kind: `3`, `5/16`, `0.25`.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::constants::characters;
use crate::rational::Rational;

/// The sizes Python writes a float plainly between, writing the rest with an exponent.
const SMALLEST_PLAIN: f64 = 1e-4;
const LARGEST_PLAIN: f64 = 1e16;

/// One of +, - and *, as each kind of number does it.
#[derive(Clone, Copy)]
struct Arithmetic {
    whole: fn(i128, i128) -> i128,
    exact: fn(Rational, Rational) -> Rational,
    float: fn(f64, f64) -> f64,
}

const ADDITION: Arithmetic = Arithmetic {
    whole: |first, second| first + second,
    exact: |first, second| first + second,
    float: |first, second| first + second,
};
const SUBTRACTION: Arithmetic = Arithmetic {
    whole: |first, second| first - second,
    exact: |first, second| first - second,
    float: |first, second| first - second,
};
const MULTIPLICATION: Arithmetic = Arithmetic {
    whole: |first, second| first * second,
    exact: |first, second| first * second,
    float: |first, second| first * second,
};

/// A number as a file or a setting holds one, kept in the kind it was written in, so that arithmetic on it mixes kinds
/// as Python's does: a whole number, an exact fraction, or a float.
#[derive(Clone, Copy, Debug)]
pub enum Number {
    /// A whole number.
    Whole(i128),
    /// An exact fraction, such as a length of 1/16.
    Exact(Rational),
    /// A float, which anything mixed with it becomes.
    Float(f64),
}

impl Number {
    /// The number as a float, as Python's float() gives it.
    pub(crate) fn to_float(self) -> f64 {
        match self {
            Number::Whole(whole) => whole as f64,
            Number::Exact(rational) => rational.to_float(),
            Number::Float(float) => float,
        }
    }

    /// The number exactly, a float read as Python's Fraction reads one.
    pub fn to_rational(&self) -> Rational {
        match self {
            Number::Whole(whole) => Rational::whole(*whole),
            Number::Exact(rational) => *rational,
            Number::Float(float) => Rational::from_float(*float),
        }
    }

    /// Whether it is neither infinite nor not a number; a whole number or a fraction always is.
    pub fn is_finite(&self) -> bool {
        !matches!(self, Number::Float(float) if !float.is_finite())
    }

    /// A rational result kept as a whole number where Python's Fraction arithmetic would have given a Fraction: exact stays
    /// exact, even when whole, so that 1/2 + 1/2 is Rational 1, written `1`, as Python writes Fraction(1).
    fn exact(rational: Rational) -> Number {
        Number::Exact(rational)
    }

    /// The number an operation gives with another, in the kind Python's rules give.
    fn mixed(self, other: Number, operation: Arithmetic) -> Number {
        match (self, other) {
            (Number::Whole(first), Number::Whole(second)) => {
                Number::Whole((operation.whole)(first, second))
            }
            (Number::Float(_), _) | (_, Number::Float(_)) => {
                Number::Float((operation.float)(self.to_float(), other.to_float()))
            }
            _ => Number::exact((operation.exact)(self.to_rational(), other.to_rational())),
        }
    }
}

impl From<i128> for Number {
    fn from(whole: i128) -> Number {
        Number::Whole(whole)
    }
}

impl From<i64> for Number {
    fn from(whole: i64) -> Number {
        Number::Whole(whole as i128)
    }
}

impl From<f64> for Number {
    fn from(float: f64) -> Number {
        Number::Float(float)
    }
}

impl From<Rational> for Number {
    fn from(rational: Rational) -> Number {
        Number::Exact(rational)
    }
}

impl Add for Number {
    type Output = Number;
    fn add(self, other: Number) -> Number {
        self.mixed(other, ADDITION)
    }
}

impl Sub for Number {
    type Output = Number;
    fn sub(self, other: Number) -> Number {
        self.mixed(other, SUBTRACTION)
    }
}

impl Mul for Number {
    type Output = Number;
    fn mul(self, other: Number) -> Number {
        self.mixed(other, MULTIPLICATION)
    }
}

impl Div for Number {
    type Output = Number;
    /// True division: two whole numbers give a float, as in Python.
    fn div(self, other: Number) -> Number {
        match (self, other) {
            (Number::Whole(first), Number::Whole(second)) => {
                Number::Float(true_divided(first, second))
            }
            (Number::Float(_), _) | (_, Number::Float(_)) => {
                Number::Float(self.to_float() / other.to_float())
            }
            _ => Number::exact(self.to_rational() / other.to_rational()),
        }
    }
}

/// Two whole numbers divided as Python divides them, correctly rounded where both are within a float's exact range.
fn true_divided(first: i128, second: i128) -> f64 {
    first as f64 / second as f64
}

impl Neg for Number {
    type Output = Number;
    fn neg(self) -> Number {
        match self {
            Number::Whole(whole) => Number::Whole(-whole),
            Number::Exact(rational) => Number::Exact(-rational),
            Number::Float(float) => Number::Float(-float),
        }
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Number) -> bool {
        self.partial_cmp(other) == Some(Ordering::Equal)
    }
}

impl PartialOrd for Number {
    /// Exact across the kinds, as Python compares them; a float that is not a number compares with nothing.
    fn partial_cmp(&self, other: &Number) -> Option<Ordering> {
        if !self.is_finite() || !other.is_finite() {
            return self.to_float().partial_cmp(&other.to_float());
        }
        match (self, other) {
            (Number::Whole(first), Number::Whole(second)) => Some(first.cmp(second)),
            (Number::Float(first), Number::Float(second)) => first.partial_cmp(second),
            _ => Some(self.to_rational().cmp(&other.to_rational())),
        }
    }
}

impl Hash for Number {
    /// Equal numbers hash alike whatever their kinds, as in Python.
    fn hash<H: Hasher>(&self, state: &mut H) {
        if self.is_finite() {
            self.to_rational().hash(state);
        } else {
            self.to_float().to_bits().hash(state);
        }
    }
}

impl fmt::Display for Number {
    /// As Python's str() writes it: `3`, `5/16`, `0.25`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Number::Whole(whole) => write!(formatter, "{whole}"),
            Number::Exact(rational) => write!(formatter, "{rational}"),
            Number::Float(float) => write!(formatter, "{}", shortest_float_text(*float)),
        }
    }
}

/// A division rounded toward minus infinity, as Python's // rounds, whatever the signs.
pub(crate) fn floor_divided(numerator: i128, denominator: i128) -> i128 {
    let quotient = numerator / denominator;
    if numerator % denominator != 0 && (numerator < 0) != (denominator < 0) {
        quotient - 1
    } else {
        quotient
    }
}

/// A float as Python's str() writes it.
pub fn shortest_float_text(value: f64) -> String {
    if value.is_nan() {
        return crate::constants::yaml_words::NAN.to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { crate::constants::yaml_words::INF } else { "-inf" }.to_string();
    }
    let size = value.abs();
    if size != 0.0 && !(SMALLEST_PLAIN..LARGEST_PLAIN).contains(&size) {
        let text = format!("{value:e}");
        let (mantissa, exponent) =
            text.split_once(characters::EXPONENT_MARK).unwrap_or((&text, "0"));
        let exponent: i32 = exponent.parse().unwrap_or(0);
        let sign = if exponent < 0 { characters::MINUS_SIGN } else { characters::PLUS_SIGN };
        return format!("{mantissa}e{sign}{:02}", exponent.abs());
    }
    let text = format!("{value:?}");
    if text.contains(characters::DECIMAL_POINT) {
        text
    } else {
        format!("{text}.0")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUARTER_NOTE: i128 = 4;
    const QUARTER_FLOAT: f64 = 0.25;

    fn quarter() -> Number {
        Number::Exact(Rational::new(1, QUARTER_NOTE))
    }

    #[test]
    fn numbers_mix_by_their_kinds() {
        let (three, two) = (3, 2);
        let (half, three_quarters, three_halves) = (0.5, 0.75, 1.5);
        let whole_three = Number::Whole(three);
        let exact_three_quarters = Rational::new(three, QUARTER_NOTE);
        assert!(
            matches!(whole_three / Number::Whole(two), Number::Float(value) if value == three_halves)
        );
        assert!(
            matches!(whole_three * quarter(), Number::Exact(value) if value == exact_three_quarters)
        );
        assert!(
            matches!(quarter() + Number::Float(half), Number::Float(value) if value == three_quarters)
        );
        assert_eq!(Number::Float(QUARTER_FLOAT), quarter());
    }

    #[test]
    fn a_floor_division_rounds_toward_minus_infinity() {
        // Each case's dividend, divisor and floor, which Python takes toward minus infinity.
        let floors = [(-7, 2, -4), (-32, -3, 10), (7, -2, -4)];
        for (dividend, divisor, floor) in floors {
            assert_eq!(floor_divided(dividend, divisor), floor);
        }
    }

    #[test]
    fn a_number_shows_as_its_kind_writes_it() {
        assert_eq!(quarter().to_string(), "1/4");
        assert_eq!(Number::Float(QUARTER_FLOAT).to_string(), "0.25");
    }

    /// A float is written as Python's str writes it: past the plain range with its exponent, else with a point.
    #[test]
    fn a_float_is_written_shortest_with_its_exponent_or_a_point() {
        let (huge, tiny, tenth, whole) = (1e16, 1.5e-05, 0.1, 3.0);
        assert_eq!(shortest_float_text(huge), "1e+16");
        assert_eq!(shortest_float_text(tiny), "1.5e-05");
        assert_eq!(shortest_float_text(tenth), "0.1");
        assert_eq!(shortest_float_text(whole), "3.0");
    }
}
