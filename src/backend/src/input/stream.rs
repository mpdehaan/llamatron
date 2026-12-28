// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opening a sound input: a stream on the inputs a hardware synth is plugged into, at the interface's own rate, whose
//! callback allocates nothing and waits for nothing. While the run is silent no input of the computer's is opened: what
//! a test connected comes in, and else nothing.

use std::sync::Arc;

use cpal::traits::{DeviceTrait, StreamTrait};
use llamatron_strings::text::fill;
use llamatron_strings::{midi_devices, named};

use super::resampler::Frame;
use super::slot::{InputClock, InputRates, InputSlot};
#[cfg(any(test, feature = "testing"))]
use super::testing::StandInStream;
use super::{captured_queue, microphone_app, CapturedWriter, InputState};
use crate::audio::clock;
use crate::audio::devices::{device_id, with_buffer, SoundDirection};
use crate::audio::player::AudioStream;
use crate::constants::audio::STEREO;
use crate::protocol::live::PlayedInput;

/// Why an input could not be opened, in the words a person is told.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct InputStartError(String);

/// What went wrong as a device's input was opened: the sound system refused it; the device is not connected; it has only
/// so many inputs; or its samples are of a kind that is not read.
#[derive(Debug, thiserror::Error)]
enum InputOpenError {
    #[error("{0}")]
    System(#[from] cpal::Error),
    #[error("not connected")]
    NotConnected,
    #[error("{0} inputs")]
    LacksInputs(usize),
    #[error("{0}")]
    Samples(cpal::SampleFormat),
}

impl InputOpenError {
    /// What a person is told of it, for the input that was opened: where the system does not allow the program its inputs,
    /// the place they are allowed at.
    fn told_of(&self, input: &PlayedInput) -> InputStartError {
        let device = (fill::DEVICE, input.device.name.as_str().into());
        InputStartError(match self {
            InputOpenError::System(problem)
                if problem.kind() == cpal::ErrorKind::PermissionDenied =>
            {
                microphone_app::inputs_not_allowed()
            }
            InputOpenError::System(_) | InputOpenError::Samples(_) => {
                let problem = self.to_string();
                let fills = [device, (fill::PROBLEM, problem.as_str().into())];
                named(midi_devices::ERR_INPUT_NOT_OPENED, &fills)
            }
            InputOpenError::NotConnected => named(midi_devices::ERR_INPUT_NOT_CONNECTED, &[device]),
            InputOpenError::LacksInputs(count) => {
                let fills = [device, (fill::COUNT, (*count).into())];
                named(midi_devices::ERR_INPUT_LACKS_CHANNELS, &fills)
            }
        })
    }
}

/// The streams an input's sound comes from, open while they are not dropped.
enum OpenStream {
    Device {
        _stream: cpal::Stream,
    },
    #[cfg(any(test, feature = "testing"))]
    StandIn {
        _stream: StandInStream,
    },
    Nothing,
}

/// An open sound input: its stream, what was opened, and what its callback tells.
pub(crate) struct InputStream {
    _stream: OpenStream,
    input: PlayedInput,
    state: Arc<InputState>,
}

impl InputStream {
    /// Open an input beside the stream that plays, and the slot that plays it in that stream's engine.
    pub(crate) fn start(
        input: &PlayedInput,
        player: &AudioStream,
    ) -> Result<(InputStream, InputSlot), InputStartError> {
        let (writer, reader) = captured_queue(input.sides());
        let state = writer.state().clone();
        let (stream, captured, clock) = match &player.output {
            Some(output) => {
                let output = output.device.as_ref().map(|device| device.id.as_str());
                open_device(input, (output, player.buffer.size()), writer)
                    .map_err(|problem| problem.told_of(input))?
            }
            None => open_silent(input, writer),
        };
        let slot = InputSlot::new(reader, InputRates { captured, played: player.rate, clock });
        Ok((InputStream { _stream: stream, input: input.clone(), state }, slot))
    }

    /// Play the same inputs at other levels; false where others are asked for, which need a stream of their own.
    pub(crate) fn take_levels(&mut self, input: &PlayedInput) -> bool {
        if self.input.source() != input.source() || self.state.has_ended() {
            return false;
        }
        self.state.set_sides(input.sides());
        true
    }

    pub(crate) fn state(&self) -> &Arc<InputState> {
        &self.state
    }

    /// The name a message gives the interface.
    pub(crate) fn device_name(&self) -> &str {
        &self.input.device.name
    }
}

/// The stream of a computer's input, bringing as many samples at once as the output is asked to take, its rate, and
/// whether it runs on the clock of the output's device, by the output's id.
fn open_device(
    input: &PlayedInput,
    (output, buffer): (Option<&str>, usize),
    writer: CapturedWriter,
) -> Result<(OpenStream, f64, InputClock), InputOpenError> {
    let direction = SoundDirection::Input;
    let device = direction.device_of_id(&input.device.id)?.ok_or(InputOpenError::NotConnected)?;
    let supported = direction.config(&device)?;
    let channels = usize::from(supported.channels());
    if input.first + input.count > channels {
        return Err(InputOpenError::LacksInputs(channels));
    }
    let format = supported.sample_format();
    let config = with_buffer(&supported, buffer);
    let taken = TakenChannels { all: channels, first: input.first, count: input.count };
    let stream = match format {
        cpal::SampleFormat::F32 => build(&device, config, (taken, writer), |sample: f32| sample),
        cpal::SampleFormat::I16 => build(&device, config, (taken, writer), |sample: i16| {
            f32::from(sample) / f32::from(i16::MAX)
        }),
        cpal::SampleFormat::I32 => build(&device, config, (taken, writer), |sample: i32| {
            (f64::from(sample) / f64::from(i32::MAX)) as f32
        }),
        other => return Err(InputOpenError::Samples(other)),
    }?;
    stream.play()?;
    let is_same = output.is_some() && device_id(&device).as_deref() == output;
    let clock = if is_same { InputClock::OfOutput } else { InputClock::Own };
    Ok((OpenStream::Device { _stream: stream }, f64::from(config.sample_rate), clock))
}

/// While the run is silent: the stand-in a test connected by the input's id, else nothing.
fn open_silent(input: &PlayedInput, writer: CapturedWriter) -> (OpenStream, f64, InputClock) {
    #[cfg(any(test, feature = "testing"))]
    if let Some((stream, rate, clock)) = StandInStream::start(input, writer) {
        return (OpenStream::StandIn { _stream: stream }, rate, clock);
    }
    #[cfg(not(any(test, feature = "testing")))]
    drop(writer);
    let _ = input;
    (OpenStream::Nothing, crate::audio::player::SILENT_RATE, InputClock::OfOutput)
}

/// The inputs of an interface that are heard: how many it has, the first heard, counted from 0, and how many.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TakenChannels {
    pub(crate) all: usize,
    pub(crate) first: usize,
    pub(crate) count: usize,
}

impl TakenChannels {
    /// The two sides of one of the interface's frames: a pair of inputs, or one input on both sides alike.
    pub(crate) fn frame(self, all: impl Fn(usize) -> f32) -> Frame {
        let last = self.count.min(STEREO).saturating_sub(1);
        [all(self.first), all(self.first + last)]
    }
}

/// A stream on a device whose callback writes the inputs heard to the engine's queue.
fn build<T: cpal::SizedSample>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    (taken, mut writer): (TakenChannels, CapturedWriter),
    convert: impl Fn(T) -> f32 + Send + 'static,
) -> Result<cpal::Stream, cpal::Error> {
    let state = writer.state().clone();
    let on_error = move |problem: cpal::Error| {
        match problem.kind() {
            cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated => state.end(),
            _ => state.count_dropout(),
        }
        log::warn!("sound input stream: {problem}");
    };
    device.build_input_stream(
        config,
        move |chunk: &[T], info: &cpal::InputCallbackInfo| {
            let stamps = info.timestamp();
            let latency = stamps.callback.duration_since(stamps.capture).as_secs_f64();
            let frames = chunk.chunks_exact(taken.all.max(1));
            let sides = frames.map(|frame| taken.frame(|channel| convert(frame[channel])));
            writer.write(sides, clock::now() - latency, latency);
        },
        on_error,
        None,
    )
}
