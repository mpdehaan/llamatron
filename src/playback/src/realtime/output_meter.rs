// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The spectrum and the newest note of the instrument whose output is shown, put together from everything that plays it, and what each
//! instrument last played, so that it is shown again when the instrument's page is.

use std::collections::HashMap;

use llamatron_backend::engine::metering::{
    InputLevels, OutputReading, SpectrumReading, SPECTRUM_BANDS,
};
use llamatron_synthesis::pictures::movement::NoteOnPictures;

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

/// The one of two notes that began last.
fn newer(one: Option<NoteOnPictures>, other: Option<NoteOnPictures>) -> Option<NoteOnPictures> {
    one.into_iter().chain(other).min_by(|one, other| one.age.total_cmp(&other.age))
}

/// The readings of two sounds as one's.
fn joined(one: OutputReading, other: OutputReading) -> OutputReading {
    let spectrum = SpectrumReading {
        levels: louder(one.spectrum.levels, other.spectrum.levels),
        peaks: louder(one.spectrum.peaks, other.spectrum.peaks),
        is_sounding: one.spectrum.is_sounding || other.spectrum.is_sounding,
    };
    let input = one.input.louder(other.input);
    OutputReading { spectrum, note: newer(one.note, other.note), input }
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

    /// What the instrument shown plays, from the readings of all that may play it: those that sound now, as one; else
    /// what it last played. None where it has played nothing.
    pub(crate) fn read(
        &mut self,
        outputs: impl IntoIterator<Item = Option<OutputReading>>,
    ) -> Option<OutputReading> {
        let shown = self.shown.as_ref()?;
        let sounding = outputs.into_iter().flatten().filter(OutputReading::is_sounding);
        if let Some(reading) = sounding.reduce(joined) {
            self.last_played.insert(shown.clone(), reading.spectrum.peaks);
            return Some(reading);
        }
        let peaks = *self.last_played.get(shown)?;
        let levels = [0.0; SPECTRUM_BANDS];
        let spectrum = SpectrumReading { levels, peaks, is_sounding: false };
        Some(OutputReading { spectrum, note: None, input: InputLevels::SILENT })
    }
}
