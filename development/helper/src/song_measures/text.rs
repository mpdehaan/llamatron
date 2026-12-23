// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the measuring of a style's songs prints for a person.

pub(super) const MSG_STYLE: &str = "{name} ({kind}), {count} songs";
pub(super) const MSG_NO_SUCH_STYLE: &str =
    "There is no style called {name}. The styles are {choices}.";
pub(super) const MSG_NOT_MADE: &str = "{name}, song {number}: {problem}";
/// What the report of changes says.
pub(super) const MSG_RECORD_LINE: &str = "line {number} of the record cannot be read: {text}";
pub(super) const MSG_RECORD_FILE: &str = "{file}: {problem}";
pub(super) const MSG_SONGS_RECORDED: &str = "{name}: {count} songs recorded in {file}";
pub(super) const MSG_NAME_ONE_STYLE: &str = "Name one style.";
pub(super) const MSG_CHANGED_SONGS: &str =
    "{name}: songs changed since they were recorded: {count} of {total}";
pub(super) const MSG_OTHER_SECTIONS: &str =
    "  songs with other sections, or sections of another length: {count}";
pub(super) const MSG_OTHER_TEMPO: &str = "  songs at another tempo: {count}";
pub(super) const MSG_OTHER_SOUND: &str = "  {name}, songs on another sound: {count}";
pub(super) const MSG_CHANGED_TRACK: &str =
    "  {name}, songs changed: {count} (notes gone {before}, new {after}; in {names})";
pub(super) const MSG_COLUMNS: &str =
    "measure                                             value    to reach";
/// A measure in the list of them all.
pub(super) const MSG_LIST_ENTRY: &str = "  {name} (to reach: {value})\n      {text}";
/// How a goal is shown beside a measure's number.
pub(super) const MSG_AT_LEAST: &str = "at least {value}";
pub(super) const MSG_AT_MOST: &str = "at most {value}";
pub(super) const MSG_BETWEEN: &str = "{lowest} to {highest}";
pub(super) const MSG_NO_GOAL: &str = "-";
pub(super) const MSG_NONE_READ: &str = "none";
/// The mark beside a number that does not reach its goal.
pub(super) const MSG_MISSED: &str = "  missed";
pub(super) const MSG_UNREACHED: &str = "{name}: state {number} is never reached";
