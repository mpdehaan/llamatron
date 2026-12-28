// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of VST3's files and folders, and of its moduleinfo.json's keys, that the finding of plugins reads; the
//! names of a shared block's files; the size of a class's ID; how long a process may take to end; and what a message
//! that cannot be read is said to be.

use std::time::Duration;

/// How many bytes a VST3 class's ID has.
pub const CLASS_ID_BYTES: usize = 16;
/// How long a plugin's process told to end, or whose backend has gone, may take to end before it is stopped.
pub const ENDING_DEADLINE: Duration = Duration::from_secs(2);
/// What macOS is told of a bundle's path: that it names a folder.
#[cfg(target_os = "macos")]
pub const BUNDLE_IS_FOLDER: bool = true;
/// The names of a shared block's files in its folder.
pub(crate) const MEMORY: &str = "memory";
pub(crate) const WAKE: &str = "wake";
pub(crate) const DONE: &str = "done";
/// What a message from the other process that cannot be read is said to be.
pub(crate) const UNKNOWN_COMMAND: &str = "an unknown command";
pub(crate) const UNKNOWN_ANSWER: &str = "an unknown answer";
pub(crate) const BYTES_TOO_LONG: &str = "a block of bytes too long";
pub(crate) const TEXT_NOT_UTF8: &str = "a text not UTF-8";
/// Why a shared block cannot be made or opened.
pub(crate) const WRONG_BLOCK_SIZE: &str = "its size is not the block's";
pub(crate) const PATH_WITH_ZERO: &str = "a path with a zero byte";
/// The line end a moduleinfo.json's comment runs to.
pub(crate) const LINE_END: char = '\n';

/// A plugin's folder ends with this extension.
pub(crate) const BUNDLE_EXTENSION: &str = "vst3";
/// The computer's VST3 folders on macOS: everyone's, and the person's own under their home folder.
#[cfg(target_os = "macos")]
pub(crate) const SHARED_PLUGIN_FOLDER: &str = "/Library/Audio/Plug-Ins/VST3";
#[cfg(target_os = "macos")]
pub(crate) const OWN_PLUGIN_FOLDER: &str = "Library/Audio/Plug-Ins/VST3";
#[cfg(target_os = "macos")]
pub(crate) const HOME: &str = "HOME";
/// Where a bundle describes its classes without being loaded.
pub(crate) const MODULE_INFO: [&str; 3] = ["Contents", "Resources", "moduleinfo.json"];
/// The keys of moduleinfo.json that say what each class is.
pub(crate) const CLASSES: &str = "Classes";
pub(crate) const CATEGORY: &str = "Category";
pub(crate) const SUB_CATEGORIES: &str = "Sub Categories";
/// The category of a class that plays sound, VST3's kVstAudioEffectClass, synths' and effects' alike.
pub(crate) const AUDIO_MODULE_CLASS: &str = "Audio Module Class";
/// The sub-category that makes such a class a synth, as Ardour's VST3PluginInfo::is_instrument reads it.
pub(crate) const INSTRUMENT: &str = "Instrument";
