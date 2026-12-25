// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The commands the backend sends a plugin's process over its standard input, and the answers the process sends back
//! over its standard output, each written as a kind's byte and its fields: whole numbers little-endian, a text or a
//! block of bytes as its length and then its bytes.
//!
//! Sound never crosses here: a span crosses through the shared block (`shared_block.rs`). Only the commands that may
//! take long (loading, state, the window) and the plugin's own news cross here, an idea from rust-vst3-host's
//! `process_isolation.rs` (MIT, Helge Sverre): slow commands over a pipe, the sound apart from them.

use std::io::{Read, Write};
use std::path::PathBuf;

use crate::constants::{
    BYTES_TOO_LONG, CLASS_ID_BYTES, TEXT_NOT_UTF8, UNKNOWN_ANSWER, UNKNOWN_COMMAND,
};
use crate::error::PluginHostError;

/// A plugin class's ID: VST3's sixteen bytes.
pub type ClassId = [u8; CLASS_ID_BYTES];

/// How a class's ID is written as text: two digits of base 16 a byte.
const HEX_DIGITS_A_BYTE: usize = 2;
const HEXADECIMAL: u32 = 16;
/// The most bytes one text or block of bytes may have, so that a broken message cannot ask for all memory.
const MOST_BYTES: usize = 1 << 28;

/// Each command's and answer's kind, its first byte.
const LOAD: u8 = 1;
const SAVE_STATE: u8 = 2;
const RESTORE_STATE: u8 = 3;
const OPEN_WINDOW: u8 = 4;
const END: u8 = 5;
const LOADED: u8 = 11;
const IS_EFFECT: u8 = 12;
const FAILED: u8 = 13;
const STATE: u8 = 14;
const DELAY_CHANGED: u8 = 15;
const WINDOW_CLOSED: u8 = 16;
const EDITED: u8 = 17;
const IS_SYNTH: u8 = 18;
/// Whether a class ID follows, the processing mode and the role, as bytes.
const ABSENT: u8 = 0;
const PRESENT: u8 = 1;
const REALTIME: u8 = 0;
const OFFLINE: u8 = 1;
const SYNTH: u8 = 0;
const EFFECT: u8 = 1;

/// What the plugin is loaded to be: a synth, which plays the span's MIDI, or an effect, which shapes the span's sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginRole {
    Synth,
    Effect,
}

/// How the plugin is asked to work: a span in time for the sound card, or as fast as it can for an export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessingMode {
    Realtime,
    Offline,
}

/// The plugin's two blocks of saved state, each in the plugin's own private format: its sound engine's and its
/// controls'.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginState {
    pub component: Vec<u8>,
    pub controller: Vec<u8>,
}

/// What a plugin is loaded from and how it plays.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadRequest {
    /// The plugin's `.vst3` folder.
    pub bundle: PathBuf,
    /// The class to make, where the set names one; else the bundle's first class of the role.
    pub class: Option<ClassId>,
    pub role: PluginRole,
    /// The folder of the shared block's files (`shared_block.rs`).
    pub block: PathBuf,
    pub sample_rate: f64,
    pub mode: ProcessingMode,
    /// The state the plugin starts from, given before its delay is asked for; empty for the plugin's own first state.
    pub state: PluginState,
}

/// A command the backend sends a plugin's process.
#[derive(Clone, Debug, PartialEq)]
pub enum PluginCommand {
    Load(LoadRequest),
    SaveState,
    RestoreState(PluginState),
    OpenWindow { title: String },
    End,
}

/// An answer, or news, a plugin's process sends the backend.
#[derive(Clone, Debug, PartialEq)]
pub enum PluginAnswer {
    /// The plugin loaded in the role asked for: its class, and its delay in samples.
    Loaded {
        class: ClassId,
        delay: u32,
    },
    /// Asked for a synth, the bundle has none: every class it has is an effect.
    IsEffect,
    /// Asked for an effect, the bundle has none: every class it has is a synth.
    IsSynth,
    Failed {
        reason: String,
    },
    State(PluginState),
    /// The plugin reported a new delay, in samples.
    DelayChanged {
        delay: u32,
    },
    WindowClosed,
    /// A setting was changed in the plugin's own window.
    Edited,
}

/// A class's ID read from its 32 hexadecimal digits; none for any other text.
pub fn class_from_text(text: &str) -> Option<ClassId> {
    let mut class = [0; CLASS_ID_BYTES];
    if text.len() != CLASS_ID_BYTES * HEX_DIGITS_A_BYTE || !text.is_ascii() {
        return None;
    }
    for (place, byte) in class.iter_mut().enumerate() {
        let digits = text.get(place * HEX_DIGITS_A_BYTE..(place + 1) * HEX_DIGITS_A_BYTE)?;
        *byte = u8::from_str_radix(digits, HEXADECIMAL).ok()?;
    }
    Some(class)
}

/// A class's ID as its 32 hexadecimal digits, in capitals, as `class_from_text` reads them.
pub fn class_to_text(class: &ClassId) -> String {
    class.iter().map(|byte| format!("{byte:02X}")).collect()
}

impl PluginCommand {
    /// Write the command to the process's input.
    pub fn write_to(&self, output: &mut impl Write) -> Result<(), PluginHostError> {
        let mut bytes = Vec::new();
        match self {
            PluginCommand::Load(request) => {
                bytes.push(LOAD);
                put_text(&mut bytes, &request.bundle.to_string_lossy());
                put_class(&mut bytes, request.class);
                bytes.push(match request.role {
                    PluginRole::Synth => SYNTH,
                    PluginRole::Effect => EFFECT,
                });
                put_text(&mut bytes, &request.block.to_string_lossy());
                bytes.extend_from_slice(&request.sample_rate.to_le_bytes());
                bytes.push(match request.mode {
                    ProcessingMode::Realtime => REALTIME,
                    ProcessingMode::Offline => OFFLINE,
                });
                put_state(&mut bytes, &request.state);
            }
            PluginCommand::SaveState => bytes.push(SAVE_STATE),
            PluginCommand::RestoreState(state) => {
                bytes.push(RESTORE_STATE);
                put_state(&mut bytes, state);
            }
            PluginCommand::OpenWindow { title } => {
                bytes.push(OPEN_WINDOW);
                put_text(&mut bytes, title);
            }
            PluginCommand::End => bytes.push(END),
        }
        send(output, &bytes)
    }

    /// Read the next command from the process's input.
    pub fn read_from(input: &mut impl Read) -> Result<PluginCommand, PluginHostError> {
        let mut reader = WireReader { input };
        Ok(match reader.byte()? {
            LOAD => PluginCommand::Load(LoadRequest {
                bundle: PathBuf::from(reader.text()?),
                class: reader.class()?,
                role: match reader.byte()? {
                    EFFECT => PluginRole::Effect,
                    _ => PluginRole::Synth,
                },
                block: PathBuf::from(reader.text()?),
                sample_rate: f64::from_le_bytes(reader.array()?),
                mode: match reader.byte()? {
                    OFFLINE => ProcessingMode::Offline,
                    _ => ProcessingMode::Realtime,
                },
                state: reader.state()?,
            }),
            SAVE_STATE => PluginCommand::SaveState,
            RESTORE_STATE => PluginCommand::RestoreState(reader.state()?),
            OPEN_WINDOW => PluginCommand::OpenWindow { title: reader.text()? },
            END => PluginCommand::End,
            _ => return Err(PluginHostError::Unreadable(UNKNOWN_COMMAND)),
        })
    }
}

impl PluginAnswer {
    /// Write the answer to the process's output.
    pub fn write_to(&self, output: &mut impl Write) -> Result<(), PluginHostError> {
        let mut bytes = Vec::new();
        match self {
            PluginAnswer::Loaded { class, delay } => {
                bytes.push(LOADED);
                bytes.extend_from_slice(class);
                bytes.extend_from_slice(&delay.to_le_bytes());
            }
            PluginAnswer::IsEffect => bytes.push(IS_EFFECT),
            PluginAnswer::IsSynth => bytes.push(IS_SYNTH),
            PluginAnswer::Failed { reason } => {
                bytes.push(FAILED);
                put_text(&mut bytes, reason);
            }
            PluginAnswer::State(state) => {
                bytes.push(STATE);
                put_state(&mut bytes, state);
            }
            PluginAnswer::DelayChanged { delay } => {
                bytes.push(DELAY_CHANGED);
                bytes.extend_from_slice(&delay.to_le_bytes());
            }
            PluginAnswer::WindowClosed => bytes.push(WINDOW_CLOSED),
            PluginAnswer::Edited => bytes.push(EDITED),
        }
        send(output, &bytes)
    }

    /// Read the next answer from the process's output.
    pub fn read_from(input: &mut impl Read) -> Result<PluginAnswer, PluginHostError> {
        let mut reader = WireReader { input };
        Ok(match reader.byte()? {
            LOADED => PluginAnswer::Loaded {
                class: reader.array()?,
                delay: u32::from_le_bytes(reader.array()?),
            },
            IS_EFFECT => PluginAnswer::IsEffect,
            IS_SYNTH => PluginAnswer::IsSynth,
            FAILED => PluginAnswer::Failed { reason: reader.text()? },
            STATE => PluginAnswer::State(reader.state()?),
            DELAY_CHANGED => {
                PluginAnswer::DelayChanged { delay: u32::from_le_bytes(reader.array()?) }
            }
            WINDOW_CLOSED => PluginAnswer::WindowClosed,
            EDITED => PluginAnswer::Edited,
            _ => return Err(PluginHostError::Unreadable(UNKNOWN_ANSWER)),
        })
    }
}

/// Write a message whole and send it on at once.
fn send(output: &mut impl Write, bytes: &[u8]) -> Result<(), PluginHostError> {
    output.write_all(bytes)?;
    output.flush()?;
    Ok(())
}

/// Write a block of bytes: its length, then its bytes.
fn put_bytes(bytes: &mut Vec<u8>, block: &[u8]) {
    let length = u32::try_from(block.len()).unwrap_or(u32::MAX);
    bytes.extend_from_slice(&length.to_le_bytes());
    bytes.extend_from_slice(block);
}

fn put_text(bytes: &mut Vec<u8>, text: &str) {
    put_bytes(bytes, text.as_bytes());
}

fn put_class(bytes: &mut Vec<u8>, class: Option<ClassId>) {
    match class {
        Some(class) => {
            bytes.push(PRESENT);
            bytes.extend_from_slice(&class);
        }
        None => bytes.push(ABSENT),
    }
}

fn put_state(bytes: &mut Vec<u8>, state: &PluginState) {
    put_bytes(bytes, &state.component);
    put_bytes(bytes, &state.controller);
}

/// The reading of a message's fields, in the order they were written.
struct WireReader<'a, R: Read> {
    input: &'a mut R,
}

impl<R: Read> WireReader<'_, R> {
    fn array<const LENGTH: usize>(&mut self) -> Result<[u8; LENGTH], PluginHostError> {
        let mut array = [0; LENGTH];
        self.input.read_exact(&mut array)?;
        Ok(array)
    }

    fn byte(&mut self) -> Result<u8, PluginHostError> {
        let [byte] = self.array()?;
        Ok(byte)
    }

    fn bytes(&mut self) -> Result<Vec<u8>, PluginHostError> {
        let length = u32::from_le_bytes(self.array()?) as usize;
        if length > MOST_BYTES {
            return Err(PluginHostError::Unreadable(BYTES_TOO_LONG));
        }
        let mut block = vec![0; length];
        self.input.read_exact(&mut block)?;
        Ok(block)
    }

    fn text(&mut self) -> Result<String, PluginHostError> {
        String::from_utf8(self.bytes()?).map_err(|_| PluginHostError::Unreadable(TEXT_NOT_UTF8))
    }

    fn class(&mut self) -> Result<Option<ClassId>, PluginHostError> {
        Ok(match self.byte()? {
            PRESENT => Some(self.array()?),
            _ => None,
        })
    }

    fn state(&mut self) -> Result<PluginState, PluginHostError> {
        Ok(PluginState { component: self.bytes()?, controller: self.bytes()? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_reads_back_as_written() {
        let class_byte = 7;
        let sample_rate = 48_000.0;
        let (bundle, block, title) =
            ("/plugins/Test Synth.vst3", "/blocks/one", "bass: Test Synth");
        let (component, controller) = ([1, 2], [3]);
        let commands = [
            PluginCommand::Load(LoadRequest {
                bundle: PathBuf::from(bundle),
                class: Some([class_byte; CLASS_ID_BYTES]),
                role: PluginRole::Effect,
                block: PathBuf::from(block),
                sample_rate,
                mode: ProcessingMode::Offline,
                state: PluginState { component: component.to_vec(), controller: Vec::new() },
            }),
            PluginCommand::SaveState,
            PluginCommand::RestoreState(PluginState {
                component: component.to_vec(),
                controller: controller.to_vec(),
            }),
            PluginCommand::OpenWindow { title: String::from(title) },
            PluginCommand::End,
        ];
        for command in commands {
            let mut bytes = Vec::new();
            command.write_to(&mut bytes).unwrap();
            assert_eq!(PluginCommand::read_from(&mut bytes.as_slice()).unwrap(), command);
        }
    }

    #[test]
    fn every_answer_reads_back_as_written() {
        let class_byte = 9;
        let class = [class_byte; CLASS_ID_BYTES];
        let delay = 512;
        let reason = "no factory";
        let controller = [4, 5, 6];
        let answers = [
            PluginAnswer::Loaded { class, delay },
            PluginAnswer::IsEffect,
            PluginAnswer::IsSynth,
            PluginAnswer::Failed { reason: String::from(reason) },
            PluginAnswer::State(PluginState { component: vec![], controller: controller.to_vec() }),
            PluginAnswer::DelayChanged { delay },
            PluginAnswer::WindowClosed,
            PluginAnswer::Edited,
        ];
        for answer in answers {
            let mut bytes = Vec::new();
            answer.write_to(&mut bytes).unwrap();
            assert_eq!(PluginAnswer::read_from(&mut bytes.as_slice()).unwrap(), answer);
        }
    }

    #[test]
    fn a_class_written_as_text_reads_back_as_the_same_class() {
        let step = 17;
        let class: ClassId = std::array::from_fn(|place| u8::try_from(place * step).unwrap());
        let text = class_to_text(&class);
        assert_eq!(text.len(), CLASS_ID_BYTES * HEX_DIGITS_A_BYTE);
        assert_eq!(class_from_text(&text), Some(class));
    }

    #[test]
    fn a_message_cut_short_is_refused() {
        let mut bytes = Vec::new();
        let reason = "cut";
        PluginAnswer::Failed { reason: String::from(reason) }.write_to(&mut bytes).unwrap();
        bytes.pop();
        assert!(PluginAnswer::read_from(&mut bytes.as_slice()).is_err());
    }
}
