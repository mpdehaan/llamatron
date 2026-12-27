// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The computer's sound devices as the system lists them, its outputs and its inputs alike, read without opening any;
//! and one of them found by its id.

use cpal::traits::{DeviceTrait, HostTrait};

/// Which way sound crosses a device: out of the computer, or into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SoundDirection {
    Output,
    Input,
}

/// A sound device a stream can be opened on: the system's id of it, its name, which another may share, how many outputs,
/// or inputs, it has, and whether it is the computer's default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundDevice {
    pub id: String,
    pub name: String,
    pub channels: usize,
    pub is_default: bool,
}

/// The sound output devices a stream can be opened on: those whose settings can be read, in the system's order.
pub fn output_devices() -> Vec<SoundDevice> {
    SoundDirection::Output.devices()
}

/// The sound input devices a stream can be opened on: those whose settings can be read, in the system's order.
pub fn input_devices() -> Vec<SoundDevice> {
    SoundDirection::Input.devices()
}

impl SoundDirection {
    /// The computer's devices of this direction.
    fn devices(self) -> Vec<SoundDevice> {
        let default = self.default_device().and_then(|device| device_id(&device));
        let listed = |device: cpal::Device| {
            let config = self.config(&device).ok()?;
            let (id, name) = (device_id(&device)?, device_name(&device)?);
            let is_default = default.as_ref() == Some(&id);
            Some(SoundDevice { id, name, channels: usize::from(config.channels()), is_default })
        };
        self.system_devices().unwrap_or_default().into_iter().filter_map(listed).collect()
    }

    /// The system's devices of this direction, their settings not read yet.
    fn system_devices(self) -> Result<Vec<cpal::Device>, cpal::Error> {
        let host = cpal::default_host();
        match self {
            SoundDirection::Output => host.output_devices().map(Iterator::collect),
            SoundDirection::Input => host.input_devices().map(Iterator::collect),
        }
    }

    /// The device of an id; none where the computer does not list it.
    pub(crate) fn device_of_id(self, id: &str) -> Result<Option<cpal::Device>, cpal::Error> {
        let devices = self.system_devices()?;
        Ok(devices.into_iter().find(|device| device_id(device).as_deref() == Some(id)))
    }

    /// The computer's default device; none where it has none.
    pub(crate) fn default_device(self) -> Option<cpal::Device> {
        let host = cpal::default_host();
        match self {
            SoundDirection::Output => host.default_output_device(),
            SoundDirection::Input => host.default_input_device(),
        }
    }

    /// The settings that a device of this direction runs at as it is now.
    pub(crate) fn config(
        self,
        device: &cpal::Device,
    ) -> Result<cpal::SupportedStreamConfig, cpal::Error> {
        match self {
            SoundDirection::Output => device.default_output_config(),
            SoundDirection::Input => device.default_input_config(),
        }
    }

    /// Whether the computer lists a device of an id.
    pub(crate) fn is_listed(self, id: &str) -> bool {
        self.devices().iter().any(|device| device.id == id)
    }
}

/// The settings of a stream that a device brings or takes so many samples at once on, or as near to that many as it can.
pub(crate) fn with_buffer(
    supported: &cpal::SupportedStreamConfig,
    size: usize,
) -> cpal::StreamConfig {
    let mut config = supported.config();
    let size = nearest_buffer(*supported.buffer_size(), size as u32);
    config.buffer_size = cpal::BufferSize::Fixed(size);
    config
}

/// The buffer size nearest to one that a device can do; that size where it does not say what it can do.
fn nearest_buffer(supported: cpal::SupportedBufferSize, size: u32) -> u32 {
    match supported {
        cpal::SupportedBufferSize::Range { min, max } => size.min(max).max(min),
        cpal::SupportedBufferSize::Unknown => size,
    }
}

/// The system's id of a device, which no other device has; none where the device has gone.
pub(crate) fn device_id(device: &cpal::Device) -> Option<String> {
    device.id().ok().map(|id| id.to_string())
}

/// A device's name, as the system names it, such as "Multi-Output Device".
pub(crate) fn device_name(device: &cpal::Device) -> Option<String> {
    device.description().ok().map(|description| description.name().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A device asked for more or fewer samples at once than it can do is asked for the nearest it can.
    #[test]
    fn a_device_is_asked_for_the_nearest_buffer_it_can_do() {
        let cases = [((15, 4096), 256, 256), ((512, 512), 128, 512), ((512, 512), 1024, 512)];
        for ((min, max), chosen, asked) in cases {
            let supported = cpal::SupportedBufferSize::Range { min, max };
            assert_eq!(nearest_buffer(supported, chosen), asked, "{chosen} of {supported:?}");
        }
        let chosen = 128;
        assert_eq!(nearest_buffer(cpal::SupportedBufferSize::Unknown, chosen), chosen);
    }
}
