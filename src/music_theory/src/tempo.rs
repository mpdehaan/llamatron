// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How long a length in whole notes lasts at a tempo in quarter notes a minute.

use llamatron_math::Rational;

use crate::constants::units::WHOLE_NOTE_SECONDS_AT_ONE;

/// The seconds a length in whole notes lasts at a tempo in quarter notes a minute.
pub fn seconds_at(length: Rational, tempo: Rational) -> Rational {
    length * Rational::whole(i128::from(WHOLE_NOTE_SECONDS_AT_ONE)) / tempo
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A whole note at 120 quarter notes a minute lasts two seconds.
    #[test]
    fn a_whole_note_at_a_hundred_and_twenty_lasts_two_seconds() {
        let (tempo, seconds) = (120, 2);
        assert_eq!(
            seconds_at(Rational::whole(1), Rational::whole(tempo)),
            Rational::whole(seconds)
        );
    }
}
