// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a page shows a whole-number setting: as written or filled into a text, with or without its plus sign, in the
//! set's numbering of octaves, in tenths, by a word at zero, by the text of the zone it is in, and with a measure the
//! object works out beside it. A front end draws every number from these alone, so that no page keeps a way of showing
//! a number of its own.

use llamatron_strings::fill;

/// How a page numbers a whole number it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Numbering {
    /// As the object holds it.
    AsHeld,
    /// As an octave in the set's numbering of octaves, which says where middle C falls.
    Octave,
}

/// Whether a page shows a positive number's plus sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// Only a negative number's minus sign.
    AsWritten,
    /// A plus sign before every number above zero.
    Always,
}

/// A text a number is filled into, by the name of the text's one field: "{percent}%" by "percent".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Template {
    pub text: &'static str,
    pub field: &'static str,
}

/// What fills a template's second field, a measure beside the number, and how a page writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadoutKind {
    /// A frequency the object works out, written in hertz or kilohertz to suit its size, such as an LFO's rate.
    Hertz,
    /// A whole number the list holds at the place of the number shown, such as the milliseconds each step of a chip's
    /// rate table takes; nothing for a number past the list.
    Listed(&'static [i64]),
    /// The name of the MIDI note the number is, in the set's numbering of octaves, such as a drum voice's note.
    NoteName,
    /// A number the object works out, written whole where it is whole and in its fewest decimals where it is not, such
    /// as the tempo a scene's percent comes to.
    Exact,
}

/// The template's second field, which a measure beside the number fills, and what that measure is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadoutField {
    pub field: &'static str,
    pub kind: ReadoutKind,
}

/// The part of a gauge that starts at a number, and the text a number in it is filled into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zone {
    pub(crate) from: i64,
    pub(crate) shown: &'static str,
}

impl Zone {
    pub const fn from(from: i64, shown: &'static str) -> Zone {
        Zone { from, shown }
    }

    /// The text of the zone that a number is in; empty where it is in none.
    pub(crate) fn shown_of(zones: &[Zone], number: i64) -> &'static str {
        let reached = zones.iter().rev().find(|zone| zone.from <= number);
        reached.map_or("", |zone| zone.shown)
    }
}

/// How a page shows a whole-number setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    template: Option<Template>,
    sign: Sign,
    numbering: Numbering,
    /// What the number is divided by where it is shown, such as ten for a number held in tenths.
    divisor: i64,
    /// The word shown in place of zero, such as "held".
    zero: Option<&'static str>,
    /// The zones whose texts the number is filled into in place of the template's, from the lowest up.
    zones: &'static [Zone],
    /// The template's second field, which a measure beside the number fills, such as the hertz an LFO's Rate gives at
    /// its Speed.
    measure: Option<ReadoutField>,
    /// The words a yes or no is shown by in place of its mark.
    flag_words: Option<FlagWords>,
}

/// The words a yes or no is shown by: on's and off's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FlagWords {
    on: &'static str,
    off: &'static str,
}

impl Format {
    /// A number shown as it is held.
    pub const fn plain() -> Format {
        Format {
            template: None,
            sign: Sign::AsWritten,
            numbering: Numbering::AsHeld,
            divisor: 1,
            zero: None,
            zones: &[],
            measure: None,
            flag_words: None,
        }
    }

    /// A yes or no shown by a word for each, such as whether a file's chords come in as chords or as tracks.
    pub const fn worded(on: &'static str, off: &'static str) -> Format {
        Format { flag_words: Some(FlagWords { on, off }), ..Format::plain() }
    }

    /// Whether the number is shown as a percentage, filled into its template's percent.
    pub fn is_percent(&self) -> bool {
        self.template.is_some_and(|template| template.field == fill::PERCENT)
    }

    /// The word a yes or no is shown by, where the format names one.
    pub fn flag_word(&self, on: bool) -> Option<&'static str> {
        let words = self.flag_words?;
        Some(if on { words.on } else { words.off })
    }

    /// A number filled into a text, such as a percent or a time in milliseconds.
    pub const fn filled(text: &'static str, field: &'static str) -> Format {
        Format { template: Some(Template { text, field }), ..Format::plain() }
    }

    /// A number filled into the text of the zone it is in, by the name of the texts' one field.
    pub const fn zoned(zones: &'static [Zone], field: &'static str) -> Format {
        Format { template: Some(Template { text: "", field }), zones, ..Format::plain() }
    }

    /// A number shown with its plus sign above zero, such as a transposition.
    pub const fn signed() -> Format {
        Format { sign: Sign::Always, ..Format::plain() }
    }

    /// An octave, shown in the set's numbering of octaves.
    pub const fn octave() -> Format {
        Format { numbering: Numbering::Octave, ..Format::plain() }
    }

    /// The same format, the number divided by a divisor where it is shown, such as ten for tenths.
    pub const fn divided_by(self, divisor: i64) -> Format {
        Format { divisor, ..self }
    }

    /// The same format, a plus sign shown before a number above zero, such as a lift in decibels.
    pub const fn with_plus_sign(self) -> Format {
        Format { sign: Sign::Always, ..self }
    }

    /// The same format, zero shown by a word of its own.
    pub const fn with_zero(self, zero: Option<&'static str>) -> Format {
        Format { zero, ..self }
    }

    /// The same format, a measure of a kind filling the template's field of this name.
    pub const fn measured(self, field: &'static str, kind: ReadoutKind) -> Format {
        Format { measure: Some(ReadoutField { field, kind }), ..self }
    }

    /// The text a number is filled into: its zone's where the format has zones, else its template's.
    pub fn template_for(&self, number: i64) -> Option<Template> {
        let template = self.template?;
        if self.zones.is_empty() {
            return Some(template);
        }
        Some(Template { text: Zone::shown_of(self.zones, number), field: template.field })
    }

    pub fn template(&self) -> Option<Template> {
        self.template
    }

    pub fn sign(&self) -> Sign {
        self.sign
    }

    pub fn numbering(&self) -> Numbering {
        self.numbering
    }

    pub fn divisor(&self) -> i64 {
        self.divisor
    }

    pub fn zero(&self) -> Option<&'static str> {
        self.zero
    }

    pub fn measure(&self) -> Option<ReadoutField> {
        self.measure
    }
}
