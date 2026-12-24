// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The spectrum of the instrument whose output is shown, put together from everything that plays it, and what each
//! instrument last played, so that it is shown again when the instrument's page is.

use std::collections::HashMap;

use llamatron_backend::engine::metering::{SpectrumReading, SPECTRUM_BANDS};

/// The instrument shown, by its key, and the highest level each band of each instrument's last sound reached.
#[derive(Default)]
pub(crate) struct OutputMeter {
    shown: Option<String>,
    last_played: HashMap<String, [f32; SPECTRUM_BANDS]>,
}

/// Each band's higher level of two.
fn louder(one: [f32; SPECTRUM_BANDS], other: [f32; SPECTRUM_BANDS]) -> [f32; SPECTRUM_BANDS] {
    std::array::from_fn(|band| one[band].max(other[band]))
}

/// The two spectra as one sound's.
fn joined(one: SpectrumReading, other: SpectrumReading) -> SpectrumReading {
    SpectrumReading {
        levels: louder(one.levels, other.levels),
        peaks: louder(one.peaks, other.peaks),
        is_sounding: one.is_sounding || other.is_sounding,
    }
}

impl OutputMeter {
    /// Show an instrument's output, by its key, or none.
    pub(crate) fn show(&mut self, instrument: Option<&str>) {
        if self.shown.as_deref() != instrument {
            self.shown = instrument.map(str::to_string);
        }
    }

    /// The key of the instrument shown.
    pub(crate) fn shown(&self) -> Option<&str> {
        self.shown.as_deref()
    }

    /// What the instrument shown plays, from the spectra of all that may play it: those that sound now, as one; else
    /// what it last played. None where it has played nothing.
    pub(crate) fn read(
        &mut self,
        spectra: impl IntoIterator<Item = Option<SpectrumReading>>,
    ) -> Option<SpectrumReading> {
        let shown = self.shown.as_ref()?;
        let sounding = spectra.into_iter().flatten().filter(|reading| reading.is_sounding);
        if let Some(reading) = sounding.reduce(joined) {
            self.last_played.insert(shown.clone(), reading.peaks);
            return Some(reading);
        }
        let peaks = *self.last_played.get(shown)?;
        Some(SpectrumReading { levels: [0.0; SPECTRUM_BANDS], peaks, is_sounding: false })
    }
}
