// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts of the dialog that chooses a file or a folder, and of the questions about the set's file.

/// The titles of the dialog, by what it chooses a file for.
pub const MSG_OPEN_SET_TITLE: &str = "Open a set";
pub const MSG_SAVE_SET_TITLE: &str = "Save the set";
pub const MSG_IMPORT_MIDI_TITLE: &str = "Import MIDI";
pub const MSG_EXPORT_STEMS_TITLE: &str = "Export stems to a folder";
pub const MSG_EXPORT_MULTITRACK_TITLE: &str = "Export multitrack MIDI";
pub const MSG_EXPORT_GENERAL_MIDI_TITLE: &str = "Export General MIDI";
pub const MSG_EXPORT_WAV_TITLE: &str = "Export WAV";

/// The dialog's buttons.
pub const MSG_NEW_FOLDER_BUTTON: &str = "New folder";
pub const MSG_OPEN_FOLDER_BUTTON: &str = "Open folder";
pub const MSG_EXPORT_HERE_BUTTON: &str = "Export here";
pub const MSG_REPLACE_BUTTON: &str = "Replace";

/// The row that goes to the folder above, and a folder's row.
pub const MSG_FOLDER_ABOVE: &str = "..";
pub const MSG_FOLDER_SHOWN: &str = "{name}/";

/// The kinds of files the dialog lists, as the line that counts the others names them, and what it says of a folder
/// with none of a kind.
pub const MSG_SETS: &str = "sets";
pub const MSG_MIDI: &str = "MIDI";
pub const MSG_WAV: &str = "WAV";
pub const MSG_NO_SET_IN_FOLDER: &str = "No set is in this folder.";
pub const MSG_NO_MIDI_IN_FOLDER: &str = "No MIDI file is in this folder.";
pub const MSG_NO_WAV_IN_FOLDER: &str = "No WAV file is in this folder.";
/// The line under the dialog's files: how many others the folder contains, one or several, and the files of a dialog
/// that chooses a folder.
pub static MSG_FILES_NOT_SHOWN: &[&str] = &[
    "{count} file other than {kind} ({endings}) is not shown",
    "{count} files that are not {kind} ({endings}) are not shown",
];
pub const MSG_NO_FILES_SHOWN: &str = "Files are not shown: a folder is chosen";
/// The ending of a file's name, and what is between two of them.
pub const MSG_FILE_ENDING: &str = ".{name}";

/// A file's size, in thousands, millions or billions of bytes, and the date and time it was changed, in the form chrono
/// reads.
pub static MSG_FILE_SIZES: [&str; 3] = ["{number} K", "{number} M", "{number} G"];
pub const MSG_FILE_TIME: &str = "%Y-%m-%d %H:%M";

/// The questions before a file, or the stems in a folder, are replaced.
pub const MSG_FILE_EXISTS: &str = "{name} already exists. Replace it?";
pub const MSG_STEMS_EXIST: &str = "{name} already contains stems of this song. Replace them?";
/// The question before Save writes over the set's own file, changed elsewhere, and its title.
pub const MSG_FILE_CHANGED_ELSEWHERE_TITLE: &str = "Write over the changed file?";
pub const MSG_FILE_CHANGED_ELSEWHERE: &str =
    "{name} has changed since it was opened or saved here.";

/// The questions before the program quits, starts a new set, or opens another one, with changes that are not saved, and
/// their buttons.
pub const MSG_QUIT_TITLE: &str = "Quit llamatron?";
pub const MSG_NEW_SET_TITLE: &str = "Start a new set?";
pub const MSG_OPEN_ANOTHER_SET_TITLE: &str = "Open another set?";
pub const MSG_SET_HAS_CHANGES: &str = "{name} has changes that are not saved.";
pub const MSG_THIS_SET: &str = "This set";
pub const MSG_SAVE_THEN_QUIT_BUTTON: &str = "Save, then Quit";
pub const MSG_QUIT_WITHOUT_SAVING_BUTTON: &str = "Quit without saving";
pub const MSG_SAVE_THEN_NEW_SET_BUTTON: &str = "Save, then New set";
pub const MSG_NEW_SET_WITHOUT_SAVING_BUTTON: &str = "New set without saving";
pub const MSG_SAVE_THEN_OPEN_BUTTON: &str = "Save, then Open";
pub const MSG_OPEN_WITHOUT_SAVING_BUTTON: &str = "Open without saving";

/// Why the dialog cannot do what is asked.
pub const ERR_NAME_MISSING: &str = "{action} requires a name";
pub const ERR_SET_PROTECTED: &str = "Set is protected: {name} (Protected, on the Set Info tab)";
pub const ERR_FOLDER_NOT_READ: &str = "Folder cannot be read: {path} ({error})";
pub const ERR_FOLDER_NOT_MADE: &str = "Folder cannot be made: {path} ({error})";
pub const ERR_FILE_NOT_FOUND: &str = "No file at {path}";
