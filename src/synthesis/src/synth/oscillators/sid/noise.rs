// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's noise: its shift register of 23 bits, run live, each word it shows a level of the chip's converter.
//!
//! After reSID's shift register (wave.h, Dag Lem, GPL-2.0-or-later), as
//! ../llamatron_designs/notes/synthesis/CHIP_TABLES.md, 4.4, records it. The implementation is our own.

/// The register's bits, and the two of them fed back into its lowest.
const BITS: u32 = 23;
const MASK: u32 = (1 << BITS) - 1;
const TAPS: (u32, u32) = (22, 17);
/// The register's bits its output reads, the output's lowest first.
const READ_BITS: [u32; 8] = [0, 2, 5, 9, 11, 14, 18, 20];

/// The times the register shifts in a cycle of the note, and how far into the wait between two shifts a cycle starts.
pub(super) const SHIFTS_A_CYCLE: f64 = 16.0;
pub(super) const CYCLE_START: f64 = 0.5;

/// The chip's noise register, which never holds nothing.
#[derive(Clone, Copy)]
pub(crate) struct NoiseRegister(u32);

impl Default for NoiseRegister {
    fn default() -> NoiseRegister {
        NoiseRegister(MASK)
    }
}

impl NoiseRegister {
    /// The register where a note finds it, since on the chip it runs on between notes: any of its states, by a share.
    pub(crate) fn from_share(share: f64) -> NoiseRegister {
        NoiseRegister(1 + (share * f64::from(MASK - 1)) as u32)
    }

    #[inline]
    pub(super) fn shift(&mut self) {
        let fed_back = ((self.0 >> TAPS.0) ^ (self.0 >> TAPS.1)) & 1;
        self.0 = ((self.0 << 1) | fed_back) & MASK;
    }

    /// The word of eight bits the register shows.
    #[inline]
    pub(super) fn word(self) -> usize {
        let bit = |(to, from): (usize, &u32)| ((self.0 >> from & 1) as usize) << to;
        READ_BITS.iter().enumerate().map(bit).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The register comes back to where it started after its 8388607 states, not before.
    #[test]
    fn the_noise_repeats_only_after_every_state_of_its_register() {
        let start = NoiseRegister::default();
        let mut register = start;
        let mut shifts = 0;
        loop {
            register.shift();
            shifts += 1;
            if register.0 == start.0 {
                break;
            }
        }
        assert_eq!(shifts, MASK);
    }
}
