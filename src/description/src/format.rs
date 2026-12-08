// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a page shows a whole-number setting: as written or filled into a text, with or without its plus sign, and in the
//! set's numbering of octaves. A front end draws every number from these alone, so that no page keeps a way of showing a number of its own.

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

/// How a page shows a whole-number setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    template: Option<Template>,
    sign: Sign,
    numbering: Numbering,
}

impl Format {
    /// A number shown as it is held.
    pub const fn plain() -> Format {
        Format {
            template: None,
            sign: Sign::AsWritten,
            numbering: Numbering::AsHeld,
        }
    }

    /// A number filled into a text, such as a percent or a time in milliseconds.
    pub const fn filled(text: &'static str, field: &'static str) -> Format {
        Format {
            template: Some(Template { text, field }),
            ..Format::plain()
        }
    }

    /// A number shown with its plus sign above zero, such as a transposition.
    pub const fn signed() -> Format {
        Format {
            sign: Sign::Always,
            ..Format::plain()
        }
    }

    /// An octave, shown in the set's numbering of octaves.
    pub const fn octave() -> Format {
        Format {
            numbering: Numbering::Octave,
            ..Format::plain()
        }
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
}
