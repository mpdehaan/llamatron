// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Exact numbers for lengths and times: a numerator over a denominator, so that three triplets make exactly a quarter.
//! Always in lowest terms with a positive denominator, so that equal values are equal fields.
//!
//! The parts are 128-bit, since a float read exactly, as Python's Fraction reads one, has a denominator of up to 2^1074 in
//! principle and 2^52 or so in practice, and a product of two such needs room; every result is reduced at once.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::constants::{characters, units};

/// A double's layout, by IEEE 754: its sign's place, its fraction's bits and its exponent's mask and bias; and the power
/// of two a subnormal's fraction stands over.
const SIGN_PLACE: u32 = 63;
const FRACTION_BITS: u32 = 52;
const EXPONENT_MASK: u64 = 0x7FF;
const EXPONENT_BIAS: i32 = 1023;
const SUBNORMAL_POWER: i32 = -1074;
/// The largest shift a 128-bit denominator holds; two, by which a power of two is reduced and a half rounds to even; and
/// the base of a decimal's places, in the exact numbers a fraction holds.
const LARGEST_SHIFT: i32 = 127;
const TWO: i128 = 2;
const DECIMAL: i128 = characters::DECIMAL_RADIX as i128;
/// The largest a part of a written number is, ten to the 24th, which leaves 128 bits room to compare and round it.
const LARGEST_WRITTEN: i128 = 1_000_000_000_000_000_000_000_000;

/// Why a text is not a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberTextError(pub String);

/// An exact fraction, always in lowest terms with a positive denominator, so that two equal values are equal fields:
/// every length and time of the music is one, never a float.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    numerator: i128,
    denominator: i128,
}

/// The greatest common divisor of two numbers. The music's lengths and times fit in 64 bits, which the processor
/// divides in one instruction, where a 128-bit division is a library call many times slower: the render spent half
/// its time in it. Numbers that do not fit take the wide way, to the same answer.
fn gcd(first: i128, second: i128) -> i128 {
    let narrow = i64::try_from(first).ok().zip(i64::try_from(second).ok());
    let Some((first, second)) = narrow else {
        return wide_gcd(first, second);
    };
    let (mut first, mut second) = (first.unsigned_abs(), second.unsigned_abs());
    while second != 0 {
        (first, second) = (second, first % second);
    }
    i128::from(first)
}

fn wide_gcd(first: i128, second: i128) -> i128 {
    let (mut first, mut second) = (first.abs(), second.abs());
    while second != 0 {
        (first, second) = (second, first % second);
    }
    first
}

/// A number divided by one that divides it, in 64 bits where both fit, as `gcd` works.
fn divided(value: i128, divisor: i128) -> i128 {
    if divisor == 1 {
        return value;
    }
    let narrow = i64::try_from(value).ok().zip(i64::try_from(divisor).ok());
    match narrow {
        Some((value, divisor)) => i128::from(value / divisor),
        None => value / divisor,
    }
}

impl Rational {
    /// Nothing, 0/1.
    pub const ZERO: Rational = Rational { numerator: 0, denominator: 1 };

    /// A numerator over a denominator, which must not be zero.
    pub fn new(numerator: i128, denominator: i128) -> Rational {
        assert!(denominator != 0, "a rational's denominator cannot be zero");
        let sign = if denominator < 0 { -1 } else { 1 };
        let divisor = gcd(numerator, denominator).max(1);
        Rational {
            numerator: divided(sign * numerator, divisor),
            denominator: divided(sign * denominator, divisor),
        }
    }

    /// The fraction with a whole number added, which leaves it in lowest terms on its own denominator.
    fn with_wholes_added(self, wholes: i128) -> Rational {
        Rational {
            numerator: self.numerator + wholes * self.denominator,
            denominator: self.denominator,
        }
    }

    /// A whole number as a fraction, over one.
    pub const fn whole(value: i128) -> Rational {
        Rational { numerator: value, denominator: 1 }
    }

    /// A fraction written in lowest terms with a positive denominator, such as 15/2, as a constant is built.
    pub const fn from_lowest_terms(numerator: i128, denominator: i128) -> Rational {
        Rational { numerator, denominator }
    }

    /// The numerator in lowest terms, carrying the sign.
    pub fn numerator(&self) -> i128 {
        self.numerator
    }

    /// The denominator in lowest terms, always positive.
    pub fn denominator(&self) -> i128 {
        self.denominator
    }

    /// Whether it is a whole number, its denominator one.
    pub fn is_whole(&self) -> bool {
        self.denominator == 1
    }

    /// A float exactly, as Python's Fraction reads one: its mantissa over a power of two.
    pub fn from_float(value: f64) -> Rational {
        assert!(value.is_finite(), "only a finite float is a rational");
        if value == 0.0 {
            return Rational::ZERO;
        }
        let bits = value.to_bits();
        let negative = bits >> SIGN_PLACE == 1;
        let exponent = ((bits >> FRACTION_BITS) & EXPONENT_MASK) as i32;
        let fraction = (bits & ((1 << FRACTION_BITS) - 1)) as i128;
        let (mantissa, power) = if exponent == 0 {
            (fraction, SUBNORMAL_POWER)
        } else {
            (fraction | (1 << FRACTION_BITS), exponent - EXPONENT_BIAS - FRACTION_BITS as i32)
        };
        let signed = if negative { -mantissa } else { mantissa };
        if power >= 0 {
            return Rational::whole(signed << power);
        }
        // Reduce the power of two first, so that the denominator stays within 128 bits for every float llamatron meets.
        let mut numerator = signed;
        let mut shift = -power;
        while shift > 0 && numerator % TWO == 0 {
            numerator /= TWO;
            shift -= 1;
        }
        assert!(shift < LARGEST_SHIFT, "a float this small has no 128-bit rational");
        Rational::new(numerator, 1i128 << shift)
    }

    /// The nearest float, its numerator divided by its denominator.
    pub fn to_float(&self) -> f64 {
        self.numerator as f64 / self.denominator as f64
    }

    /// The largest whole number not above it.
    pub fn floor(&self) -> i128 {
        self.numerator.div_euclid(self.denominator)
    }

    /// The smallest whole number not below it.
    pub fn ceil(&self) -> i128 {
        -(-self.numerator).div_euclid(self.denominator)
    }

    /// The nearest whole number, a half going to the even neighbor, as Python's round() does.
    pub fn round(&self) -> i128 {
        let whole = self.floor();
        let remainder = self.numerator - whole * self.denominator;
        match (remainder * TWO).cmp(&self.denominator) {
            Ordering::Less => whole,
            Ordering::Greater => whole + 1,
            Ordering::Equal if whole % TWO == 0 => whole,
            Ordering::Equal => whole + 1,
        }
    }

    /// A percentage of it, such as a scene's tempo of its song's.
    pub fn percent_of(self, percent: Rational) -> Rational {
        self * percent / Rational::whole(units::PERCENT.into())
    }

    /// Its size without its sign.
    pub fn abs(&self) -> Rational {
        Rational { numerator: self.numerator.abs(), denominator: self.denominator }
    }

    /// The closest rational whose denominator is at most most, as Python's Fraction.limit_denominator finds it.
    pub fn limit_denominator(&self, most: i128) -> Rational {
        if self.denominator <= most {
            return *self;
        }
        let (mut p0, mut q0, mut p1, mut q1) = (0i128, 1i128, 1i128, 0i128);
        let (mut n, mut d) = (self.numerator, self.denominator);
        loop {
            let a = n.div_euclid(d);
            let q2 = q0 + a * q1;
            if q2 > most {
                break;
            }
            (p0, q0, p1, q1) = (p1, q1, p0 + a * p1, q2);
            (n, d) = (d, n - a * d);
        }
        let k = (most - q0).div_euclid(q1);
        let bound1 = Rational::new(p0 + k * p1, q0 + k * q1);
        let bound2 = Rational::new(p1, q1);
        if (bound2 - *self).abs() <= (bound1 - *self).abs() {
            bound2
        } else {
            bound1
        }
    }

    /// Read a written number as Python's Fraction reads text: a whole number, `5/16`, or a decimal such as `0.25` or `1e-3`.
    pub fn parse(text: &str) -> Result<Rational, NumberTextError> {
        Rational::from_trimmed(text.trim()).ok_or_else(|| NumberTextError(text.to_string()))
    }

    /// Read a written whole number, such as 12 or -3, as `parse` reads a number, as the whole type asked for; refused
    /// where the text writes no number, a number that is not whole, or one that type cannot store.
    pub fn parse_whole<T: TryFrom<i128>>(text: &str) -> Result<T, NumberTextError> {
        let number = Rational::parse(text)?;
        let whole = number.is_whole().then(|| T::try_from(number.numerator()).ok()).flatten();
        whole.ok_or_else(|| NumberTextError(text.to_string()))
    }

    /// The number a trimmed text writes, None where it writes none or one with a part larger than a written number's.
    fn from_trimmed(trimmed: &str) -> Option<Rational> {
        let fits = |part: &i128| (-LARGEST_WRITTEN..=LARGEST_WRITTEN).contains(part);
        if let Some((top, bottom)) = trimmed.split_once(characters::FRACTION_SLASH) {
            let part = |text: &str| text.trim().parse().ok().filter(fits);
            let (numerator, denominator) = (part(top)?, part(bottom)?);
            return (denominator != 0).then(|| Rational::new(numerator, denominator));
        }
        let (mantissa, exponent) =
            match trimmed.find([characters::EXPONENT_MARK, characters::EXPONENT_MARK_CAPITAL]) {
                Some(place) => (&trimmed[..place], trimmed[place + 1..].parse::<i32>().ok()?),
                None => (trimmed, 0),
            };
        let (sign, digits) = match mantissa.strip_prefix(characters::MINUS_SIGN) {
            Some(rest) => (-1, rest),
            None => (1, mantissa.strip_prefix(characters::PLUS_SIGN).unwrap_or(mantissa)),
        };
        let (whole, fraction) =
            digits.split_once(characters::DECIMAL_POINT).unwrap_or((digits, ""));
        let joined = format!("{whole}{fraction}");
        if joined.is_empty() || !joined.chars().all(is_grouped_digit) {
            return None;
        }
        let digits = joined.replace(characters::DIGIT_GROUPING, "").parse().ok().filter(fits)?;
        let power = exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?;
        let scale = DECIMAL.checked_pow(power.unsigned_abs()).filter(fits)?;
        let value = if power >= 0 {
            Rational::whole(digits.checked_mul(scale).filter(fits)?)
        } else {
            Rational::new(digits, scale)
        };
        Some(Rational::whole(sign) * value)
    }
}

/// Whether a character may stand in a written number's digits: a digit, or the mark that groups them, as in 10_000.
pub fn is_grouped_digit(character: char) -> bool {
    character.is_ascii_digit() || character == characters::DIGIT_GROUPING
}

impl Default for Rational {
    fn default() -> Rational {
        Rational::ZERO
    }
}

impl fmt::Display for Rational {
    /// The way a song file writes a length: a whole number, or 5/16.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.denominator == 1 {
            write!(formatter, "{}", self.numerator)
        } else {
            write!(formatter, "{}/{}", self.numerator, self.denominator)
        }
    }
}

impl Add for Rational {
    type Output = Rational;
    fn add(self, other: Rational) -> Rational {
        // Nothing added leaves a fraction as it is, already in lowest terms.
        if other.numerator == 0 {
            return self;
        }
        if self.numerator == 0 {
            return other;
        }
        // A whole number added to a fraction in lowest terms leaves it in lowest terms, on the same denominator.
        if other.denominator == 1 {
            return self.with_wholes_added(other.numerator);
        }
        if self.denominator == 1 {
            return other.with_wholes_added(self.numerator);
        }
        if self.denominator == other.denominator {
            return Rational::new(self.numerator + other.numerator, self.denominator);
        }
        Rational::new(
            self.numerator * other.denominator + other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }
}

impl Sub for Rational {
    type Output = Rational;
    fn sub(self, other: Rational) -> Rational {
        self + -other
    }
}

impl Mul for Rational {
    type Output = Rational;
    fn mul(self, other: Rational) -> Rational {
        // Cross-reducing first keeps the parts small, as two lengths multiplied often share a factor. Each fraction is
        // in lowest terms, so once each numerator has given up what it shares with the other's denominator, the
        // product shares nothing either and is in lowest terms as it stands, its denominator positive as both were.
        let first = gcd(self.numerator, other.denominator).max(1);
        let second = gcd(other.numerator, self.denominator).max(1);
        Rational {
            numerator: divided(self.numerator, first) * divided(other.numerator, second),
            denominator: divided(self.denominator, second) * divided(other.denominator, first),
        }
    }
}

impl Div for Rational {
    type Output = Rational;
    fn div(self, other: Rational) -> Rational {
        assert!(other.numerator != 0, "division by zero");
        self * Rational::new(other.denominator, other.numerator)
    }
}

impl Neg for Rational {
    type Output = Rational;
    fn neg(self) -> Rational {
        Rational { numerator: -self.numerator, denominator: self.denominator }
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.numerator * other.denominator).cmp(&(other.numerator * self.denominator))
    }
}

impl From<i128> for Rational {
    fn from(value: i128) -> Rational {
        Rational::whole(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_triplets_make_a_quarter_and_halves_round_to_even() {
        let (triplet_eighth, quarter) = (12, 4);
        let triplet = Rational::new(1, triplet_eighth);
        assert_eq!(triplet + triplet + triplet, Rational::new(1, quarter));
        // Each case's numerator and denominator, and the whole number it rounds to.
        let rounded = [(5, 2, 2), (7, 2, 4), (-5, 2, -2)];
        for (numerator, denominator, whole) in rounded {
            assert_eq!(Rational::new(numerator, denominator).round(), whole);
        }
        let (numerator, denominator, floor) = (-7, 3, -3);
        assert_eq!(Rational::new(numerator, denominator).floor(), floor);
    }

    #[test]
    fn lengths_read_exactly_from_text_and_floats() {
        // Each text and the numerator and denominator it reads as.
        let read = [("5/16", 5, 16), ("-0.25", -1, 4), ("1e-3", 1, 1000)];
        for (text, numerator, denominator) in read {
            assert_eq!(Rational::parse(text), Ok(Rational::new(numerator, denominator)));
        }
        // A tenth as a double is a little over a tenth, exactly; held under a thousand, it is a tenth again.
        let (tenth, numerator, denominator, largest, tenths) =
            (0.1, 3602879701896397, 36028797018963968, 1000, 10);
        assert_eq!(Rational::from_float(tenth), Rational::new(numerator, denominator));
        assert_eq!(
            Rational::from_float(tenth).limit_denominator(largest),
            Rational::new(1, tenths)
        );
        let (five, sixteenths) = (5, 16);
        assert_eq!(Rational::new(five, sixteenths).to_string(), "5/16");
    }

    /// A whole number reads as the number it writes, as the whole type asked for, and a fraction, a word or one the
    /// type cannot store is refused.
    #[test]
    fn a_whole_number_reads_from_its_text_and_any_other_is_refused() {
        let (spaced, minus_twelve, byte_past) = (" -12 ", -12, 256);
        assert_eq!(Rational::parse_whole::<i64>(spaced), Ok(minus_twelve));
        assert!(Rational::parse_whole::<u8>(spaced).is_err(), "no byte is below zero");
        assert!(Rational::parse_whole::<u8>(&byte_past.to_string()).is_err());
        let refused_texts = ["5/16", "Twelve", "99999999999999999999"];
        for refused in refused_texts {
            assert!(Rational::parse_whole::<i64>(refused).is_err(), "{refused}");
        }
    }

    #[test]
    fn numbers_past_64_bits_reduce_add_and_multiply_as_small_ones_do() {
        // A number no 64 bits hold, and three, which it does not share a factor with.
        let wide_power = 80;
        let wide = TWO.pow(wide_power);
        let three = 3;
        let wide_third = Rational::new(wide, three);
        assert_eq!(Rational::new(wide * three, three), Rational::whole(wide));
        assert_eq!(wide_third * Rational::new(three, wide), Rational::new(three, three));
        assert_eq!(wide_third + wide_third + wide_third, Rational::whole(wide));
        // The same sums and products in 64 bits.
        let small = 80;
        let small_third = Rational::new(small, three);
        assert_eq!(Rational::new(small * three, three), Rational::whole(small));
        assert_eq!(small_third * Rational::new(three, small), Rational::new(three, three));
        assert_eq!(small_third + small_third + small_third, Rational::whole(small));
        assert_eq!(small_third + Rational::ZERO, small_third);
        assert_eq!(Rational::ZERO + small_third, small_third);
        // A whole number added on either side, held to the long way round: the sum made over one denominator.
        let wholes = 5;
        let summed = Rational::new(small + wholes * three, three);
        assert_eq!(small_third + Rational::whole(wholes), summed);
        assert_eq!(Rational::whole(wholes) + small_third, summed);
    }
}
