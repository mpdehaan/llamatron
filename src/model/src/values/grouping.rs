// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Groupings, like 2+2+3: how a bar's beats, counted in its time signature's note value, are gathered into groups, and
//! the grouping each time signature is usually counted in.

use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::constants::characters::PLUS_SIGN;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, named};

use crate::file::constants::file_format::TIME_SIGNATURE_CHOICES;
use crate::values::tables::time_signature::{GROUP_SIZES, USUAL_ODD_GROUPINGS};
use crate::values::time_signature::TimeSignature;

/// The beats of each group of a bar, in order, such as 2, 2 and 3 for 7/8 counted 2+2+3.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Grouping {
    groups: Vec<i64>,
}

/// The note value at and under which each beat is its own group, as in 4/4; a beat of a shorter note is gathered.
const LONGEST_GATHERED_UNIT: i64 = 8;
/// The group a beat of a long note value stands in alone.
const ONE_BEAT: i64 = 1;
/// The groups a time signature of shorter notes is counted in, two beats each, the last three where the beats are odd.
const PAIR: i64 = 2;
const TRIPLE: i64 = 3;

impl Grouping {
    pub fn from_text(text: &str) -> Result<Grouping, ValueError> {
        let groups: Option<Vec<i64>> = text
            .split(PLUS_SIGN)
            .map(|group| i64::typed(group).ok().filter(|beats| GROUP_SIZES.contains(beats)))
            .collect();
        groups.map(|groups| Grouping { groups }).ok_or_else(|| {
            ValueError::new(named(errors::ERR_BAD_GROUPING, &[(fill::VALUE, text.into())]))
        })
    }

    pub fn to_text(&self) -> String {
        let groups: Vec<String> = self.groups.iter().map(i64::to_string).collect();
        groups.join(&PLUS_SIGN.to_string())
    }

    /// The beats from a bar's start at which each group starts, the first at none.
    pub fn starts(&self) -> Vec<i64> {
        let mut start = 0;
        let mut starts = Vec::with_capacity(self.groups.len());
        for beats in &self.groups {
            starts.push(start);
            start += beats;
        }
        starts
    }

    /// Whether the groups fill a bar of a time signature exactly.
    pub fn fits(&self, signature: TimeSignature) -> bool {
        self.groups.iter().sum::<i64>() == signature.beats()
    }

    /// The grouping a time signature is counted in where none is chosen: each beat its own group where the beat is a
    /// quarter or longer (2/4, 3/4, 4/4); threes where the beats gather in threes (6/8, 9/8, 12/8); else the meter's
    /// usual one where it has one (5/8 as 3+2, 7/8 as 2+2+3), else twos, the last a three where the beats are odd.
    pub fn usual(signature: TimeSignature) -> Grouping {
        let beats = signature.beats();
        let groups = if signature.is_compound() {
            vec![TRIPLE; (beats / TRIPLE) as usize]
        } else if signature.unit() < LONGEST_GATHERED_UNIT || beats < PAIR {
            vec![ONE_BEAT; beats as usize]
        } else if let Some(groups) = lookup(USUAL_ODD_GROUPINGS, &beats) {
            groups.to_vec()
        } else {
            let mut groups = vec![PAIR; (beats / PAIR) as usize];
            if beats % PAIR == 1 {
                groups.pop();
                groups.push(TRIPLE);
            }
            groups
        };
        Grouping { groups }
    }

    /// Every split of a bar of a time signature into groups of two and three beats, those starting with smaller groups
    /// first, such as 2+2+3, 2+3+2 and 3+2+2 for 7/8.
    pub fn every_split(signature: TimeSignature) -> Vec<Grouping> {
        splits_of(signature.beats()).into_iter().map(|groups| Grouping { groups }).collect()
    }

    /// Every grouping of every time signature that a picker lists, the usual one of each included.
    pub fn every_listed() -> impl Iterator<Item = Grouping> {
        TIME_SIGNATURE_CHOICES
            .iter()
            .filter_map(|text| TimeSignature::from_text(text).ok())
            .flat_map(|signature| {
                [vec![Grouping::usual(signature)], Grouping::every_split(signature)].concat()
            })
    }
}

/// Every way to make a count of beats from groups of two and three, in order.
fn splits_of(beats: i64) -> Vec<Vec<i64>> {
    if beats == 0 {
        return vec![Vec::new()];
    }
    let mut splits = Vec::new();
    for first in GROUP_SIZES.iter().filter(|size| **size <= beats) {
        for rest in splits_of(beats - first) {
            splits.push([vec![*first], rest].concat());
        }
    }
    splits
}

/// A grouping as a setting holds it: its text, like 2+2+3.
impl AsPlain for Grouping {
    fn to_plain(&self) -> PlainValue {
        PlainValue::Text(self.to_text())
    }

    fn from_plain(plain: &PlainValue) -> Option<Grouping> {
        match plain {
            PlainValue::Text(text) => Grouping::from_text(text).ok(),
            _ => None,
        }
    }

    fn typed(text: &str) -> Result<Grouping, ValueError> {
        Grouping::from_text(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signature(text: &str) -> TimeSignature {
        TimeSignature::from_text(text).expect("a time signature")
    }

    #[test]
    fn each_meter_is_usually_counted_as_musicians_count_it() {
        let cases = [
            ("2/4", "1+1"),
            ("3/4", "1+1+1"),
            ("4/4", "1+1+1+1"),
            ("6/8", "3+3"),
            ("9/8", "3+3+3"),
            ("12/8", "3+3+3+3"),
            ("5/8", "3+2"),
            ("7/8", "2+2+3"),
            ("11/8", "2+2+2+2+3"),
        ];
        for (meter, grouping) in cases {
            assert_eq!(Grouping::usual(signature(meter)).to_text(), grouping, "{meter}");
        }
    }

    #[test]
    fn the_splits_of_a_bar_are_every_order_of_twos_and_threes_filling_it() {
        let texts = |meter| -> Vec<String> {
            Grouping::every_split(signature(meter)).iter().map(Grouping::to_text).collect()
        };
        assert_eq!(texts("7/8"), ["2+2+3", "2+3+2", "3+2+2"]);
        assert_eq!(texts("4/4"), ["2+2"]);
        let (three, one, quarter) = (3, 1, 4);
        assert_eq!(texts("3/4"), [three.to_string()]);
        let one_quarter = TimeSignature::new(one, quarter).expect("a time signature");
        assert!(Grouping::every_split(one_quarter).is_empty());
        assert!(Grouping::every_split(signature("11/8"))
            .iter()
            .all(|split| split.fits(signature("11/8"))));
    }

    #[test]
    fn a_grouping_of_anything_but_twos_and_threes_joined_by_plus_signs_is_refused() {
        assert_eq!(
            Grouping::from_text("3+3+3+2").map(|grouping| grouping.to_text()).ok(),
            Some("3+3+3+2".into())
        );
        for wrong in ["", "4", "2+", "2+x", "1+1"] {
            assert!(Grouping::from_text(wrong).is_err(), "{wrong}");
        }
    }
}
