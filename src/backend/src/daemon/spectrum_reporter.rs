// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The thread that tells playback the spectrum of the output shown, its newest note and the levels of its audio input,
//! about as often as a screen is drawn, for as long as it is shown.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::daemon::{tell, OnBackendAnswer};
use crate::engine::metering::{
    InputLevels, MeteredOutput, OutputReading, OutputTap, SpectrumMeter, TappedOutput,
};
use crate::protocol::answers::BackendAnswer;

const LOOK_EVERY: Duration = Duration::from_millis(16);

/// The thread at work: it ends once this is dropped.
pub(super) struct SpectrumReporter {
    _shown: mpsc::Sender<()>,
}

impl SpectrumReporter {
    /// Start telling the spectrum and the newest note of an output played at a sample rate; and the tap that copies the output for it.
    pub(super) fn start(
        output: MeteredOutput,
        rate: f64,
        answers: OnBackendAnswer,
    ) -> (SpectrumReporter, Box<OutputTap>) {
        let (tap, tapped) = OutputTap::new(output);
        let (shown, ended) = mpsc::channel();
        std::thread::spawn(move || report(SpectrumMeter::new(rate), tapped, &answers, &ended));
        (SpectrumReporter { _shown: shown }, Box::new(tap))
    }
}

/// Tell each reading that is other than the one before it until the output is no longer shown.
fn report(
    mut meter: SpectrumMeter,
    mut tapped: TappedOutput,
    answers: &OnBackendAnswer,
    ended: &Receiver<()>,
) {
    let mut last = None;
    let mut note = None;
    let mut input = InputLevels::SILENT;
    let mut looked = Instant::now();
    while ended.recv_timeout(LOOK_EVERY) == Err(RecvTimeoutError::Timeout) {
        let since = looked.elapsed().as_secs_f64();
        looked = Instant::now();
        let spectrum = meter.read(std::iter::from_fn(|| tapped.samples.pop().ok()), since);
        note = std::iter::from_fn(|| tapped.notes.pop().ok()).last().unwrap_or(note);
        input = input.after(std::iter::from_fn(|| tapped.input_peaks.pop().ok()), since);
        let reading = OutputReading { spectrum, note, input };
        if last != Some(reading) {
            last = Some(reading);
            tell(answers, BackendAnswer::Output(Box::new(reading)));
        }
    }
}
