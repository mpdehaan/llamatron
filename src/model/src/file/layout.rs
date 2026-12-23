// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set file's layout beside the objects' data, and back. In the file, everything a
//! person names is an item of a list with its name first, except a song's tracks and scenes, each with its hidden id
//! first, its name only a comment; a song's clips are one list, each entry its scene's id, its track's id, then the
//! clip's settings; every generator of every kind is one list, each item saying its kind, and a clip, a scene and a
//! track name the generators they run, each `{ name: x }`. The objects keep their named things by name, each kind of
//! generator apart.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::put;
use llamatron_strings::{errors, messages, named};

use crate::file::constants::file_format::{FileLayout, SceneWords, SetSectionWords, TrackWords};
use crate::file::constants::{file_format, yaml_words};
use crate::objects::generators::registry::{GeneratorEntry, GENERATOR_REGISTRY};

/// The key under which a clip, a scene or a track written by objects holds the names of the generators it runs.
pub(crate) const OBJECT_GENERATORS: &str = SceneWords::CHAINS;
/// The key under which a file's generators of a kind llamatron has no generator for are set apart as it is read.
pub(crate) const GENERATORS_OF_UNKNOWN_KIND: &str = "generators of unknown kind";

const LISTED_SECTIONS: &[&str] =
    &[SetSectionWords::SCALES, SetSectionWords::PATTERNS, SetSectionWords::GROOVES];

/// A refusal of the layout, with the section it was found in.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutError {
    pub section: String,
    pub problem: NearestValueError,
}

/// Whether a kind a file writes is one there is a generator for.
pub(crate) fn is_known_kind(kind: &str) -> bool {
    GeneratorEntry::of_kind(kind).is_some()
}

fn map(pairs: Vec<(Data, Data)>) -> Data {
    Data::Map(pairs)
}

/// Things kept by name as a list, each item the thing's settings with its name first under key.
pub(crate) fn as_items(mapping: &Data, key: &str) -> Data {
    let items = mapping
        .pairs()
        .iter()
        .map(|(name, settings)| {
            let mut pairs = vec![(Data::text(key), name.clone())];
            pairs.extend(settings.pairs().iter().cloned());
            map(pairs)
        })
        .collect();
    Data::List(items)
}

/// Settings with one key put in place of another, in its place, holding a value.
fn with_key_replaced(settings: &Data, old: &str, new: &str, value: &Data) -> Data {
    let pairs = settings
        .pairs()
        .iter()
        .map(|(key, held)| {
            if key.as_str() == Some(old) {
                (Data::text(new), value.clone())
            } else {
                (key.clone(), held.clone())
            }
        })
        .collect();
    map(pairs)
}

fn name_references(names: &Data) -> Data {
    Data::List(
        names
            .items()
            .iter()
            .map(|name| map(vec![(Data::text(FileLayout::NAME), name.clone())]))
            .collect(),
    )
}

/// The objects' data of a set as the file lays it out.
pub fn as_file_layout(data: &Data) -> Data {
    let mut written: Vec<(Data, Data)> = Vec::new();
    let mut generators: Vec<Data> = Vec::new();
    for (key, value) in data.pairs() {
        let name = key.as_str().unwrap_or("");
        if let Some(entry) = GeneratorEntry::of_section(name) {
            generators.extend(generator_items(entry.name, value));
        } else if LISTED_SECTIONS.contains(&name) {
            written.push((key.clone(), as_items(value, FileLayout::NAME)));
        } else if name == SetSectionWords::SONGS {
            written.push((key.clone(), named_items(value, FileLayout::NAME, song_in_file)));
        } else {
            written.push((key.clone(), value.clone()));
        }
    }
    if !generators.is_empty() {
        written.push((Data::text(FileLayout::GENERATORS), Data::List(generators)));
    }
    map(written)
}

fn generator_items(kind: &str, generators: &Data) -> Vec<Data> {
    generators
        .pairs()
        .iter()
        .map(|(name, settings)| {
            let mut pairs = vec![
                (Data::text(FileLayout::NAME), name.clone()),
                (Data::text(FileLayout::KIND), Data::text(kind)),
            ];
            pairs.extend(settings.pairs().iter().cloned());
            map(pairs)
        })
        .collect()
}

fn named_items(mapping: &Data, key: &str, laid_out: fn(&Data) -> Data) -> Data {
    let items = mapping
        .pairs()
        .iter()
        .map(|(name, settings)| {
            let mut pairs = vec![(Data::text(key), name.clone())];
            pairs.extend(laid_out(settings).pairs().iter().cloned());
            map(pairs)
        })
        .collect();
    Data::List(items)
}

/// The lists of a song that hold things naming generators: its tracks, its scenes and its clips.
const SONG_LISTS: [&str; 3] = [SetSectionWords::TRACKS, SetSectionWords::SCENES, FileLayout::CLIPS];

/// A song with the generators its tracks, scenes and clips run named as the file names them.
fn song_in_file(song: &Data) -> Data {
    let mut written = song.clone();
    for key in SONG_LISTS {
        if let Some(items) = song.get(key).and_then(Data::as_list) {
            written.set(key, Data::List(items.iter().map(item_in_file).collect()));
        }
    }
    written
}

/// A track, a scene or a clip of a song's lists laid out: a clip, listed as its scene's id, its track's id and its
/// settings, has its settings laid out.
fn item_in_file(item: &Data) -> Data {
    match item {
        Data::List(parts) => {
            let mut parts = parts.clone();
            if let Some(settings) = parts.last_mut() {
                *settings = references_in_file(settings);
            }
            Data::List(parts)
        }
        settings => references_in_file(settings),
    }
}

fn references_in_file(settings: &Data) -> Data {
    match settings.get(OBJECT_GENERATORS) {
        Some(names) => with_key_replaced(
            settings,
            OBJECT_GENERATORS,
            FileLayout::GENERATORS,
            &name_references(names),
        ),
        None => settings.clone(),
    }
}

fn refusal(
    section: &str,
    template: &str,
    fields: &[(&str, llamatron_strings::TemplateValue)],
) -> LayoutError {
    LayoutError {
        section: section.to_string(),
        problem: NearestValueError::new(named(template, fields)),
    }
}

/// A set file's data, in the layout written now, as the objects read it.
pub fn as_object_layout(data: &Data) -> Result<Data, LayoutError> {
    let Some(pairs) = data.as_map() else {
        return Ok(data.clone());
    };
    let mut read: Vec<(Data, Data)> = Vec::new();
    for (key, value) in pairs {
        let name = key.as_str().unwrap_or("");
        if LISTED_SECTIONS.contains(&name) {
            read.push((key.clone(), keyed(value, name, FileLayout::NAME)?));
        } else if name == FileLayout::GENERATORS {
            for (section, generators) in generators_by_kind(value)? {
                put(&mut read, Data::Text(section), generators);
            }
        } else if name == SetSectionWords::SONGS {
            let songs = keyed(value, name, FileLayout::NAME)?;
            let mut each = Vec::new();
            for (song_name, song) in songs.pairs() {
                each.push((song_name.clone(), song_of_file(song)?));
            }
            read.push((key.clone(), map(each)));
        } else {
            read.push((key.clone(), value.clone()));
        }
    }
    Ok(map(read))
}

/// A list of named items as the objects keep them, by name, each without its name.
pub(crate) fn keyed(items: &Data, section: &str, key: &str) -> Result<Data, LayoutError> {
    let Some(listed) = items.as_list() else {
        return Err(refusal(
            section,
            errors::ERR_EXPECTED_ITEMS,
            &[(file_format::StatementPart::VALUE, items.into())],
        ));
    };
    let mut by_name: Vec<(Data, Data)> = Vec::new();
    for item in listed {
        let Some(name) = item
            .get(key)
            .filter(|name| name.as_str().is_some())
            .cloned()
            .filter(|_| matches!(item, Data::Map(_)))
        else {
            return Err(refusal(
                section,
                errors::ERR_ITEM_NEEDS_NAME,
                &[(file_format::StatementPart::VALUE, item.into())],
            ));
        };
        if by_name.iter().any(|(found, _)| *found == name) {
            return Err(refusal(
                section,
                errors::ERR_NAMED_TWICE,
                &[(FileLayout::NAME, (&name).into())],
            ));
        }
        let own: Vec<(Data, Data)> =
            item.pairs().iter().filter(|(field, _)| field.as_str() != Some(key)).cloned().collect();
        by_name.push((name, map(own)));
    }
    Ok(map(by_name))
}

/// Refuses a generator's settings that hold one its kind had in earlier versions and has no more, naming it.
fn without_removed_settings(kind: &str, settings: &Data) -> Result<(), LayoutError> {
    let removed = GeneratorEntry::of_kind(kind).map_or(&[][..], |entry| entry.removed_settings);
    match removed.iter().find(|name| settings.get(name).is_some()) {
        None => Ok(()),
        Some(name) => Err(refusal(
            FileLayout::GENERATORS,
            errors::ERR_GENERATOR_HAS_NO_SETTING,
            &[(fill::KIND, kind.into()), (fill::NAME, (*name).into())],
        )),
    }
}

/// The list of generators as the objects keep them, each kind's under its section.
fn generators_by_kind(items: &Data) -> Result<Vec<(String, Data)>, LayoutError> {
    let by_name = keyed(items, FileLayout::GENERATORS, FileLayout::NAME)?;
    let mut read: Vec<(String, Data)> = Vec::new();
    for (name, settings) in by_name.pairs() {
        let Some(kind) = settings.get(FileLayout::KIND).and_then(Data::as_str) else {
            let choices: Vec<&str> = GENERATOR_REGISTRY.iter().map(|entry| entry.name).collect();
            return Err(refusal(
                FileLayout::GENERATORS,
                errors::ERR_NO_SUCH_KIND,
                &[
                    (FileLayout::NAME, name.into()),
                    (yaml_words::KINDS, choices.join(messages::MSG_LIST_JOIN).into()),
                    (
                        file_format::StatementPart::VALUE,
                        (&settings.get(FileLayout::KIND).cloned().unwrap_or(Data::Null)).into(),
                    ),
                ],
            ));
        };
        without_removed_settings(kind, settings)?;
        let own: Vec<(Data, Data)> = settings
            .pairs()
            .iter()
            .filter(|(field, _)| field.as_str() != Some(FileLayout::KIND))
            .cloned()
            .collect();
        // A kind this program has no generator for is set apart by its kind alone.
        let (section, value) = match GeneratorEntry::of_kind(kind) {
            Some(entry) => (entry.section, map(own)),
            None => (GENERATORS_OF_UNKNOWN_KIND, Data::text(kind)),
        };
        match read.iter_mut().find(|(found, _)| found == section) {
            Some((_, Data::Map(items))) => items.push((name.clone(), value)),
            _ => read.push((section.to_string(), map(vec![(name.clone(), value)]))),
        }
    }
    Ok(read)
}

/// The names a list of `{ name: x }` holds.
fn names_of(references: &Data) -> Result<Vec<Data>, LayoutError> {
    let refused = || {
        refusal(
            FileLayout::GENERATORS,
            errors::ERR_EXPECTED_NAMES,
            &[(file_format::StatementPart::VALUE, references.into())],
        )
    };
    let Some(listed) = references.as_list() else {
        return Err(refused());
    };
    let mut names = Vec::new();
    for reference in listed {
        match reference.as_map() {
            Some([(key, name)]) if key.as_str() == Some(FileLayout::NAME) => {
                names.push(name.clone());
            }
            _ => return Err(refused()),
        }
    }
    Ok(names)
}

/// A song as the objects read it: the generators its tracks, scenes and clips run named by name alone.
fn song_of_file(song: &Data) -> Result<Data, LayoutError> {
    if !matches!(song, Data::Map(_)) {
        return Ok(song.clone());
    }
    let mut read = song.clone();
    for key in SONG_LISTS {
        if let Some(items) = song.get(key).and_then(Data::as_list) {
            let mut each = Vec::new();
            for item in items {
                each.push(item_of_file(item)?);
            }
            read.set(key, Data::List(each));
        }
    }
    Ok(read)
}

/// A track, a scene or a clip of a song's lists as the objects read it, a clip's settings read as its own.
fn item_of_file(item: &Data) -> Result<Data, LayoutError> {
    match item {
        Data::List(parts) => {
            let mut parts = parts.clone();
            if let Some(settings) = parts.last_mut() {
                *settings = references_of_file(settings)?;
            }
            Ok(Data::List(parts))
        }
        settings => references_of_file(settings),
    }
}

/// A track's, a scene's or a clip's settings as the objects read them, the generators it runs named by name alone.
fn references_of_file(settings: &Data) -> Result<Data, LayoutError> {
    for (kind, own) in settings.get(TrackWords::BUILT_IN).map(Data::pairs).unwrap_or_default() {
        without_removed_settings(kind.as_str().unwrap_or_default(), own)?;
    }
    let Some(references) =
        settings.get(FileLayout::GENERATORS).filter(|_| matches!(settings, Data::Map(_)))
    else {
        return Ok(settings.clone());
    };
    let names = names_of(references)?;
    Ok(with_key_replaced(settings, FileLayout::GENERATORS, OBJECT_GENERATORS, &Data::List(names)))
}
