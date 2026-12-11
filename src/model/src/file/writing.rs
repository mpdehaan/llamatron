// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Writing a set's data as the text of a set file, line for line as the recorded answers hold it, so that every save of a
//! set writes the same file: the set's settings, its notes as a block,
//! then what every song shares, each a list whose items begin with their names, then the songs, one setting or pattern row
//! a line, every value in braces and brackets.

use llamatron_core::data::Data;
use llamatron_strings::characters::NEWLINE;

use crate::constants::characters;
use crate::file::constants::file_format::{
    FileLayout, PatternWords, SetSectionWords, SetlistWords, SongWords, OPEN_GENERATOR_TYPES,
    PATTERN_ROWS,
};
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
/// The settings that mark a pattern's kind, each written only where it is on.
const KIND_SETTINGS: [&str; 2] = [PatternWords::DRUM, PatternWords::KIT];
/// How deep a list item's settings stand under a section, in indents, and a scene's clips under their heading.
const ITEM_DEPTH: usize = 2;
const CLIP_DEPTH: usize = 3;

const SETTINGS_ORDER: &[&str] = &[
    SetlistWords::VERSION,
    SetlistWords::TITLE,
    SetlistWords::AUTHOR,
    SetlistWords::DESCRIPTION,
    SetlistWords::STEP_SIZE,
    SetlistWords::DEFAULT_OCTAVE,
    SetlistWords::DEFAULT_DRUM_OCTAVE,
    SetlistWords::OCTAVE_LABELS,
    SetlistWords::DEFAULT_FOLLOW_ACTION,
    SetlistWords::REAL_TIME,
    SetlistWords::VISUALIZER,
    SetlistWords::HIDDEN_VISUALIZERS,
    SetlistWords::GENERATOR_ORDER,
    SetlistWords::PROTECTED,
    OPEN_GENERATOR_TYPES,
];

const BEFORE_NOTES: &[&str] =
    &[SetlistWords::VERSION, SetlistWords::TITLE, SetlistWords::AUTHOR, SetlistWords::DESCRIPTION];

const SONG_SETTINGS: &[&str] = &[
    SongWords::TEMPO,
    SongWords::TIME_SIGNATURE,
    SongWords::ENTRY_SIZE,
    SongWords::SCALE,
    SongWords::GROOVE,
    SongWords::GENRE,
    SongWords::SUBGENRE,
    SongWords::LIVE_RESPONSIVENESS,
    SongWords::VISUALIZER,
    SongWords::PREVIEW_INSTRUMENT,
    SongWords::WIZARD,
    SongWords::MIXERS,
    SongWords::MASTER,
];

const PATTERN_SETTINGS: &[&str] = &[
    PatternWords::GROUP,
    PatternWords::STEP_SIZE,
    PatternWords::TIME_SIGNATURE,
    PatternWords::ENTRY_SIZE,
    PatternWords::DIRECTION,
];

/// Whether a value is what Python takes as true: anything but nothing, false, zero, and empty text, lists and mappings.
fn truthy(value: Option<&Data>) -> bool {
    match value {
        None | Some(Data::Null) | Some(Data::Bool(false)) => false,
        Some(Data::Whole(whole)) => *whole != 0,
        Some(Data::Float(float)) => *float != 0.0,
        Some(Data::Text(text)) => !text.is_empty(),
        Some(Data::List(items)) => !items.is_empty(),
        Some(Data::Map(pairs)) => !pairs.is_empty(),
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
pub fn text(value: &Data) -> String {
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

/// The notes as a block, so that each line reads as it was written.
fn notes(written: &str) -> Vec<String> {
    let key = SetlistWords::NOTES;
    if written.trim().is_empty() {
        return vec![setting(key, &text(&Data::text(written)))];
    }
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
    for (name, item) in items.as_map().unwrap_or(&[]) {
        lines.push(format!("{INDENT}{}", setting(&text(name), &braces(item))));
    }
    lines
}

fn items(section: &str, listed: Option<&Data>) -> Vec<String> {
    let Some(listed) = listed.and_then(Data::as_list).filter(|listed| !listed.is_empty()) else {
        return vec![setting(section, EMPTY_LIST)];
    };
    let mut lines = vec![heading(section)];
    for item in listed {
        lines.push(format!("{INDENT}{LIST_ITEM}{}", braces(item)));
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

/// A pattern's settings and then its rows, one to a line, leaving out the rows it doesn't have.
fn pattern_lines(pattern: &Data) -> Vec<String> {
    let steps = pattern.get(PatternWords::STEPS).cloned().unwrap_or(Data::Null);
    // The steps are written as plain text, not as YAML.
    let mut lines = vec![setting(PatternWords::STEPS, &as_written(&steps))];
    for kind in KIND_SETTINGS {
        if truthy(pattern.get(kind)) {
            lines.push(setting(kind, yaml_words::TRUE));
        }
    }
    for key in PATTERN_SETTINGS {
        if truthy(pattern.get(key)) {
            lines.push(setting(key, &text(pattern.get(key).unwrap_or(&Data::Null))));
        }
    }
    for row in PATTERN_ROWS {
        if let Some(value) = pattern.get(row).filter(|value| !value.is_null()) {
            lines.push(setting(row, &text(value)));
        }
    }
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

fn scenes(listed: &[Data]) -> Vec<String> {
    if listed.is_empty() {
        return vec![setting(SetSectionWords::SCENES, EMPTY_LIST)];
    }
    let mut lines = vec![heading(SetSectionWords::SCENES)];
    for scene in listed {
        lines.extend(scene_lines(scene));
    }
    lines
}

/// One scene as a list item: its settings, then its clips, each on its own line.
fn scene_lines(scene: &Data) -> Vec<String> {
    let pairs = scene.as_map().unwrap_or(&[]);
    if pairs.is_empty() {
        return vec![format!("{INDENT}{LIST_ITEM}{EMPTY_MAP}")];
    }
    let mut lines: Vec<String> = Vec::new();
    for (key, value) in pairs {
        // The first setting starts the list item, and the rest line up under it.
        let prefix = if lines.is_empty() {
            format!("{INDENT}{LIST_ITEM}")
        } else {
            INDENT.repeat(ITEM_DEPTH)
        };
        let key_text = as_written(key);
        let clips = matches!(key, Data::Text(written) if written == FileLayout::CLIPS);
        if !clips {
            lines.push(format!("{prefix}{}", setting(&key_text, &text(value))));
        } else if !truthy(Some(value)) {
            lines.push(format!("{prefix}{}", setting(&key_text, EMPTY_LIST)));
        } else {
            lines.push(format!("{prefix}{}", heading(&key_text)));
            for clip in value.as_list().unwrap_or(&[]) {
                lines.push(format!("{}{LIST_ITEM}{}", INDENT.repeat(CLIP_DEPTH), braces(clip)));
            }
        }
    }
    lines
}

fn setting_lines(data: &Data, keys: &[&str]) -> Vec<String> {
    keys.iter().filter_map(|key| data.get(key).map(|value| setting(key, &text(value)))).collect()
}

/// The set's settings, with the notes as a block straight after the title, author and description.
fn settings_lines(setlist: &Data) -> Vec<String> {
    let mut settings = setting_lines(setlist, SETTINGS_ORDER);
    if let Some(Data::Text(written)) =
        setlist.get(SetlistWords::NOTES).filter(|value| truthy(Some(value)))
    {
        let place = setting_lines(setlist, BEFORE_NOTES).len();
        let block = notes(written);
        settings.splice(place..place, block);
    }
    settings
}

/// One song's lines in groups: its settings, registers, tracks and scenes, leaving out what it doesn't have.
fn song_groups(song: &Data) -> Vec<Vec<String>> {
    let mut groups = Vec::new();
    let settings = setting_lines(song, SONG_SETTINGS);
    if !settings.is_empty() {
        groups.push(settings);
    }
    if let Some(draws) = song.get(SetSectionWords::DRAWS).filter(|draws| truthy(Some(draws))) {
        groups.push(keyed(SetSectionWords::DRAWS, draws));
    }
    groups.push(items(SetSectionWords::TRACKS, song.get(SetSectionWords::TRACKS)));
    groups.push(scenes(song.get(SetSectionWords::SCENES).and_then(Data::as_list).unwrap_or(&[])));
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

fn indented(lines: Vec<String>, depth: usize) -> Vec<String> {
    let indent = INDENT.repeat(depth);
    lines.into_iter().map(|line| format!("{indent}{line}")).collect()
}

/// A set's data, already laid out as the file is, as the text of a set file.
pub fn dump_file_layout(setlist: &Data) -> String {
    let mut sections = vec![settings_lines(setlist)];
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

/// Sections joined with a blank line between, except after one ending in a blank line, which kept notes' block would absorb.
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
