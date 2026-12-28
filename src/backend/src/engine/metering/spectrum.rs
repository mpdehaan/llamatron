// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The level of each band of frequencies in what an instrument plays, as a meter shows it: a level rises at once and
//! falls at an even speed, and the highest each reached stays marked until the instrument has been silent for a while and
//! sounds again.

use llamatron_synthesis::dsp::windowed_spectrum::SpectrumReader;
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_synthesis::pictures::FREQUENCY;

use crate::constants::audio::STEREO;

/// How many bands there are, each as many times as high as the one before it.
pub const SPECTRUM_BANDS: usize = 32;
/// How many samples a look reads, so that a bass note's own frequencies are apart.
const READ_SAMPLES: usize = 4096;
/// The level shown as nothing, in decibels under a sine at full level.
pub(super) const FLOOR_DECIBELS: f64 = -72.0;
/// How much of the whole height a level falls in a second.
pub(super) const FALL_A_SECOND: f64 = 1.5;
/// How long nothing comes before the instrument counts as silent, longer than a sound card's longest block; and how
/// long it is silent before its next sound marks new highest levels, both in seconds.
const SILENT_AFTER: f64 = 0.1;
const FORGOTTEN_AFTER: f64 = 1.0;

/// The level of each band now, the highest it reached since the instrument began to sound, both from 0 to 1, and whether
/// any level is over nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpectrumReading {
    pub levels: [f32; SPECTRUM_BANDS],
    pub peaks: [f32; SPECTRUM_BANDS],
    pub is_sounding: bool,
}

/// The samples read last, and the levels worked out from them.
pub(crate) struct SpectrumMeter {
    rate: f64,
    reader: SpectrumReader,
    /// The last samples, the newest written over the oldest, and where the next goes.
    samples: Vec<[f32; STEREO]>,
    next: usize,
    /// How long nothing has come, in seconds.
    quiet: f64,
    reading: SpectrumReading,
}

impl SpectrumMeter {
    /// A meter at a sample rate that has heard nothing.
    pub(crate) fn new(rate: f64) -> SpectrumMeter {
        SpectrumMeter {
            rate,
            reader: SpectrumReader::new(READ_SAMPLES),
            samples: vec![[0.0; STEREO]; READ_SAMPLES],
            next: 0,
            quiet: FORGOTTEN_AFTER,
            reading: SpectrumReading {
                levels: [0.0; SPECTRUM_BANDS],
                peaks: [0.0; SPECTRUM_BANDS],
                is_sounding: false,
            },
        }
    }

    /// The levels once some samples have come, some seconds after the last look.
    pub(crate) fn read(
        &mut self,
        samples: impl Iterator<Item = [f32; STEREO]>,
        seconds: f64,
    ) -> SpectrumReading {
        if self.take(samples) {
            if self.quiet >= FORGOTTEN_AFTER {
                self.reading.peaks = [0.0; SPECTRUM_BANDS];
            }
            self.quiet = 0.0;
        } else {
            self.quiet += seconds;
            if self.quiet >= SILENT_AFTER {
                self.samples.fill([0.0; STEREO]);
            }
        }
        let heard = self.band_levels();
        let fall = (FALL_A_SECOND * seconds) as f32;
        let SpectrumReading { levels, peaks, is_sounding } = &mut self.reading;
        for ((level, peak), heard) in levels.iter_mut().zip(peaks).zip(heard) {
            *level = heard.max(*level - fall).max(0.0);
            *peak = peak.max(*level);
        }
        *is_sounding = levels.iter().any(|level| *level > 0.0);
        self.reading
    }

    /// Take samples in; whether any was other than silence.
    fn take(&mut self, samples: impl Iterator<Item = [f32; STEREO]>) -> bool {
        let mut has_sound = false;
        for sample in samples {
            has_sound |= sample != [0.0; STEREO];
            self.samples[self.next] = sample;
            self.next = (self.next + 1) % READ_SAMPLES;
        }
        has_sound
    }

    /// The level of each band in the last samples: its loudest line's.
    fn band_levels(&self) -> [f32; SPECTRUM_BANDS] {
        let (newer, older) = self.samples.split_at(self.next);
        let sizes =
            self.reader.line_sizes(older.iter().chain(newer).map(|sample| sample.map(f64::from)));
        let line_at = |edge: usize| {
            let share = edge as f64 / SPECTRUM_BANDS as f64;
            let hertz = FREQUENCY.low * (FREQUENCY.high / FREQUENCY.low).powf(share);
            (hertz * READ_SAMPLES as f64 / self.rate).round() as usize
        };
        std::array::from_fn(|band| {
            let from = line_at(band).max(1);
            let to = line_at(band + 1).max(from + 1).min(sizes.len());
            let lines = sizes.get(from..to).unwrap_or_default();
            let size = lines.iter().copied().fold(f64::MIN_POSITIVE, f64::max);
            let decibels = DECIBELS_A_DECADE * size.log10();
            (1.0 - decibels / FLOOR_DECIBELS).clamp(0.0, 1.0) as f32
        })
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::*;

    const RATE: f64 = 48_000.0;
    /// The seconds between looks, and how many looks fill what a look reads, and how many bring every level to nothing.
    const LOOK: f64 = 0.016;
    const LOOKS_TO_FILL: usize = 8;
    const LOOKS_TO_FALL: usize = 80;
    /// The level that a sine at full level reaches at least, its frequency between two lines of the spectrum.
    const NEAR_THE_TOP: f32 = 0.95;
    const LOW_HERTZ: f64 = 110.0;
    const HIGH_HERTZ: f64 = 3520.0;

    /// The samples of a look at a sine at full level on the right side.
    fn sine(hertz: f64, look: usize) -> impl Iterator<Item = [f32; STEREO]> {
        let count = (LOOK * RATE) as usize;
        (look * count..(look + 1) * count)
            .map(move |place| [0.0, (TAU * hertz * place as f64 / RATE).sin() as f32])
    }

    /// The last reading of some looks at a sine.
    fn after_sine(meter: &mut SpectrumMeter, hertz: f64) -> SpectrumReading {
        let looks = (0..LOOKS_TO_FILL).map(|look| meter.read(sine(hertz, look), LOOK));
        looks.last().expect("a look")
    }

    fn highest_band(levels: &[f32]) -> usize {
        let highest = levels.iter().enumerate().max_by(|one, other| one.1.total_cmp(other.1));
        highest.expect("a band").0
    }

    /// The band of a sine's frequency.
    fn band_of(hertz: f64) -> usize {
        let share = (hertz / FREQUENCY.low).ln() / (FREQUENCY.high / FREQUENCY.low).ln();
        (share * SPECTRUM_BANDS as f64) as usize
    }

    #[test]
    fn a_sine_fills_the_band_of_its_frequency_to_the_top() {
        for hertz in [LOW_HERTZ, HIGH_HERTZ] {
            let reading = after_sine(&mut SpectrumMeter::new(RATE), hertz);
            let band = highest_band(&reading.levels);
            assert!(band.abs_diff(band_of(hertz)) <= 1, "{hertz} Hz is in band {band}");
            assert!(reading.levels[band] > NEAR_THE_TOP, "{reading:?}");
            assert!(reading.is_sounding);
        }
    }

    /// Once the instrument is silent its levels fall to nothing and what they reached stays, until it sounds again.
    #[test]
    fn what_was_played_last_stays_marked_until_the_next_sound() {
        let mut meter = SpectrumMeter::new(RATE);
        let nothing = meter.read(std::iter::empty(), LOOK);
        assert!(!nothing.is_sounding && nothing.peaks == [0.0; SPECTRUM_BANDS]);
        let played = after_sine(&mut meter, LOW_HERTZ);
        let mut silent = played;
        for _ in 0..LOOKS_TO_FALL {
            silent = meter.read(std::iter::empty(), LOOK);
        }
        assert!(!silent.is_sounding, "{silent:?}");
        assert_eq!(silent.peaks, played.peaks);
        let again = after_sine(&mut meter, HIGH_HERTZ);
        assert!(again.peaks[band_of(LOW_HERTZ)] < played.peaks[band_of(LOW_HERTZ)], "{again:?}");
    }
}
