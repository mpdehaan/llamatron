// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writing a set's data as the text of a set file, line for line as the recorded answers hold it, so that every save of a
//! set writes the same file: the set's settings, each object's settings every key its data holds in the order its layout
//! gives them, a text of several lines as a block,
//! then what every song shares, each a list whose items begin with their names, then the songs, one setting or pattern row
//! a line, every value in braces and brackets; a song's tracks and scenes a line each, its id first, and its clips a line
//! each, `[scene id, track id, { settings }]`; and a file of settings alone, such as the global settings', a line each.

use llamatron_core::data::Data;
use llamatron_strings::characters::NEWLINE;

use crate::constants::characters;
use crate::file::constants::file_format::{FileLayout, PatternWords, SetSectionWords};
use crate::file::constants::yaml_words;
use crate::file::data::loading::load;
use crate::file::data::written::{json_text, yaml_float};

const INDENT: &str = "  ";
const LIST_ITEM: &str = "- ";
const EMPTY_LIST: &str = "[]";
const EMPTY_MAP: &str = "{}";
/// The comma between the items of a list or a map written on one line.
const FLOW_JOIN: &str = ", ";
const NULL: &str = "~";
/// How deep a list item's settings stand under a section, in indents.
const ITEM_DEPTH: usize = 2;

/// What a set's file lays out after its settings, each section its own way; every other key of the set is a setting.
const SET_SECTIONS: &[&str] = &[
    SetSectionWords::SCALES,
    SetSectionWords::PATTERNS,
    FileLayout::GENERATORS,
    SetSectionWords::GROOVES,
    SetSectionWords::SONGS,
];

/// What a song's lines lay out apart from its settings: its name first, then its draws, tracks, scenes and clips.
const SONG_SECTIONS: &[&str] = &[
    FileLayout::NAME,
    SetSectionWords::DRAWS,
    SetSectionWords::TRACKS,
    SetSectionWords::SCENES,
    FileLayout::CLIPS,
];

/// What a pattern's lines lay out apart from its settings and rows: its name first, its steps, and its voices last.
const PATTERN_PARTS: &[&str] = &[FileLayout::NAME, PatternWords::STEPS, PatternWords::VOICES];

/// Whether a value is what Python takes as true: anything but nothing, false, zero, and empty text, lists and mappings.
fn truthy(value: Option<&Data>) -> bool {
    match value {
        None | Some(Data::Null) | Some(Data::Bool(false)) => false,
        Some(Data::Whole(whole)) => *whole != 0,
        Some(Data::Float(float)) => *float != 0.0,
        Some(Data::Text(text)) => !text.is_empty(),
        Some(Data::List(items)) => !items.is_empty(),
        Some(Data::Map(pairs)) => !pairs.is_empty(),
        Some(Data::Bytes(bytes)) => !bytes.is_empty(),
        Some(Data::Bool(true)) => true,
    }
}

/// Whether text can be written without quotes and still read back as itself: plain characters, and YAML reading it back as
/// the same text inside brackets.
fn reads_back_as_itself(text: &str) -> bool {
    let mut characters = text.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    let plain_first = first.is_ascii_alphanumeric() || first == characters::WORD_JOINER;
    let plain_rest = characters
        .all(|character| character.is_ascii_alphanumeric() || "_#./ -".contains(character));
    plain_first
        && plain_rest
        && load(&format!("[{text}]")).is_ok_and(|read| read == Data::List(vec![Data::text(text)]))
}

/// A value as YAML that is safe inside brackets and braces.
pub(crate) fn text(value: &Data) -> String {
    match value {
        Data::Null => NULL.into(),
        Data::Bool(flag) => if *flag { yaml_words::TRUE } else { yaml_words::FALSE }.into(),
        Data::Whole(whole) => whole.to_string(),
        Data::Float(float) => yaml_float(*float),
        Data::Text(written) if reads_back_as_itself(written) => written.clone(),
        Data::Text(written) => json_text(written),
        Data::List(items) => {
            format!("[{}]", items.iter().map(text).collect::<Vec<_>>().join(FLOW_JOIN))
        }
        Data::Map(_) => braces(value),
        Data::Bytes(bytes) => text(&Data::text(&Data::bytes_text(bytes))),
    }
}

fn braces(settings: &Data) -> String {
    let Some(pairs) = settings.as_map().filter(|pairs| !pairs.is_empty()) else {
        return EMPTY_MAP.into();
    };
    let items: Vec<String> =
        pairs.iter().map(|(key, value)| format!("{}: {}", text(key), text(value))).collect();
    format!("{{ {} }}", items.join(FLOW_JOIN))
}

fn setting(key: &str, value: &str) -> String {
    format!("{key}: {value}")
}

fn heading(key: &str) -> String {
    format!("{key}:")
}

/// A setting's lines: a text of several lines as a block, so that each line reads as it was written, and any other value
/// on one line.
fn setting_lines_of(key: &Data, value: &Data) -> Vec<String> {
    match value {
        Data::Text(written) if is_block(written) => block(&text(key), written),
        _ => vec![setting(&text(key), &text(value))],
    }
}

/// Whether a text is written as a block: it holds a line break, and more than spaces and line breaks.
fn is_block(written: &str) -> bool {
    written.contains(NEWLINE) && !written.trim().is_empty()
}

/// A text of several lines as a block under its key, each line indented.
fn block(key: &str, written: &str) -> Vec<String> {
    // A block whose first line starts with a space says how far it is indented, which YAML can't work out from that line.
    let indent = if written.trim_start_matches(NEWLINE).starts_with(' ') { "2" } else { "" };
    let mut chomp = "-";
    let mut body = written;
    if let Some(trimmed) = written.strip_suffix(NEWLINE) {
        chomp = if written.ends_with("\n\n") { "+" } else { "" };
        body = trimmed;
    }
    let mut lines = vec![format!("{key}: |{indent}{chomp}")];
    lines.extend(body.split(NEWLINE).map(|line| {
        if line.is_empty() {
            String::new()
        } else {
            format!("{INDENT}{line}")
        }
    }));
    lines
}

fn keyed(section: &str, items: &Data) -> Vec<String> {
    let mut lines = vec![heading(section)];
    for (name, item) in items.pairs() {
        lines.push(format!("{INDENT}{}", setting(&text(name), &braces(item))));
    }
    lines
}

fn items(section: &str, listed: Option<&Data>) -> Vec<String> {
    match listed.filter(|listed| listed.as_list().is_some_and(|items| !items.is_empty())) {
        Some(listed) => listed_items(section, listed),
        None => vec![setting(section, EMPTY_LIST)],
    }
}

/// A section's items under its heading, one to a line, each a list item in braces or brackets.
fn listed_items(section: &str, listed: &Data) -> Vec<String> {
    let mut lines = vec![heading(section)];
    for item in listed.items() {
        lines.push(format!("{INDENT}{LIST_ITEM}{}", text(item)));
    }
    lines
}

fn patterns(listed: &[Data]) -> Vec<String> {
    let mut lines = vec![heading(SetSectionWords::PATTERNS)];
    for pattern in listed {
        let name = pattern.get(FileLayout::NAME).cloned().unwrap_or(Data::Null);
        lines.push(format!("{INDENT}{LIST_ITEM}{}", setting(FileLayout::NAME, &text(&name))));
        lines.extend(indented(pattern_lines(pattern), ITEM_DEPTH));
    }
    lines
}

/// A pattern's steps, then its settings and its rows in the order its data holds them, one to a line, then its voices.
fn pattern_lines(pattern: &Data) -> Vec<String> {
    let steps = pattern.get(PatternWords::STEPS).cloned().unwrap_or(Data::Null);
    // The steps are written as plain text, not as YAML.
    let mut lines = vec![setting(PatternWords::STEPS, &as_written(&steps))];
    lines.extend(setting_lines(pattern, PATTERN_PARTS));
    let voices = pattern.get(PatternWords::VOICES).and_then(Data::as_list);
    if let Some(voices) = voices {
        lines.push(heading(PatternWords::VOICES));
        for voice in voices {
            lines.push(format!("{INDENT}{LIST_ITEM}{}", text(voice)));
        }
    }
    lines
}

/// A value as Python's str() writes it, for the one place the writer formats a value with no YAML: a pattern's steps.
fn as_written(value: &Data) -> String {
    match value {
        Data::Null => "None".into(),
        Data::Bool(flag) => if *flag { "True" } else { "False" }.into(),
        Data::Whole(whole) => whole.to_string(),
        Data::Float(float) => llamatron_math::number::shortest_float_text(*float),
        Data::Text(written) => written.clone(),
        other => text(other),
    }
}

/// Each key of an object's data but those laid out apart, with its value, in the order the data holds them, leaving out
/// what holds nothing.
fn settings_of<'d>(
    data: &'d Data,
    apart: &'d [&str],
) -> impl Iterator<Item = &'d (Data, Data)> + 'd {
    let is_apart = |key: &Data| key.as_str().is_some_and(|key| apart.contains(&key));
    data.pairs().iter().filter(move |(key, value)| !value.is_null() && !is_apart(key))
}

/// An object's settings in the order its data holds them, each on a line or a block of its own.
fn setting_lines(data: &Data, apart: &[&str]) -> Vec<String> {
    settings_of(data, apart).flat_map(|(key, value)| setting_lines_of(key, value)).collect()
}

/// One song's lines in groups: its settings, registers, tracks and scenes, leaving out what it doesn't have.
fn song_groups(song: &Data) -> Vec<Vec<String>> {
    let mut groups = Vec::new();
    let settings = setting_lines(song, SONG_SECTIONS);
    if !settings.is_empty() {
        groups.push(settings);
    }
    if let Some(draws) = song.get(SetSectionWords::DRAWS).filter(|draws| truthy(Some(draws))) {
        groups.push(keyed(SetSectionWords::DRAWS, draws));
    }
    groups.push(items(SetSectionWords::TRACKS, song.get(SetSectionWords::TRACKS)));
    groups.push(items(SetSectionWords::SCENES, song.get(SetSectionWords::SCENES)));
    if let Some(clips) = song.get(FileLayout::CLIPS).filter(|clips| truthy(Some(clips))) {
        groups.push(listed_items(FileLayout::CLIPS, clips));
    }
    groups
}

fn songs(listed: &[Data]) -> Vec<String> {
    if listed.is_empty() {
        return vec![setting(SetSectionWords::SONGS, EMPTY_LIST)];
    }
    let mut lines = vec![heading(SetSectionWords::SONGS)];
    for (number, song) in listed.iter().enumerate() {
        if number > 0 {
            lines.push(String::new());
        }
        let name = song.get(FileLayout::NAME).cloned().unwrap_or(Data::Null);
        lines.push(format!("{INDENT}{LIST_ITEM}{}", setting(FileLayout::NAME, &text(&name))));
        for (place, group) in song_groups(song).into_iter().enumerate() {
            if place > 0 {
                lines.push(String::new());
            }
            lines.extend(indented(group, ITEM_DEPTH));
        }
    }
    lines
}

/// Lines indented, an empty line of a block left empty.
fn indented(lines: Vec<String>, depth: usize) -> Vec<String> {
    let indent = INDENT.repeat(depth);
    let indent_line = |line: String| if line.is_empty() { line } else { format!("{indent}{line}") };
    lines.into_iter().map(indent_line).collect()
}

/// A set's data, already laid out as the file is, as the text of a set file.
pub fn dump_file_layout(setlist: &Data) -> String {
    let mut sections = vec![setting_lines(setlist, SET_SECTIONS)];
    if truthy(setlist.get(SetSectionWords::SCALES)) {
        sections.push(items(SetSectionWords::SCALES, setlist.get(SetSectionWords::SCALES)));
    }
    if let Some(listed) = setlist
        .get(SetSectionWords::PATTERNS)
        .and_then(Data::as_list)
        .filter(|listed| !listed.is_empty())
    {
        sections.push(patterns(listed));
    }
    for section in [FileLayout::GENERATORS, SetSectionWords::GROOVES] {
        if truthy(setlist.get(section)) {
            sections.push(items(section, setlist.get(section)));
        }
    }
    sections
        .push(songs(setlist.get(SetSectionWords::SONGS).and_then(Data::as_list).unwrap_or(&[])));
    let written: Vec<Vec<String>> =
        sections.into_iter().filter(|section| !section.is_empty()).collect();
    joined(&written) + "\n"
}

/// A file of settings alone, such as the global settings', as its text: a setting a line, in the data's order.
pub fn dump_settings(settings: &Data) -> String {
    let lines: Vec<String> = settings
        .pairs()
        .iter()
        .map(|(key, value)| format!("{}{NEWLINE}", setting(&text(key), &text(value))))
        .collect();
    lines.concat()
}

/// Sections joined with a blank line between, except after one ending in a blank line, which a block that keeps its last line breaks would absorb.
fn joined(sections: &[Vec<String>]) -> String {
    let Some((first, rest)) = sections.split_first() else {
        return String::new();
    };
    let mut written = first.join("\n");
    for section in rest {
        written.push_str(if written.ends_with(NEWLINE) { "\n" } else { "\n\n" });
        written.push_str(&section.join("\n"));
    }
    written
}
