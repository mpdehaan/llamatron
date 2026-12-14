// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set file's layout beside the objects' data, and back. In the file, everything a
//! person names is an item of a list with its name first, every generator of every kind is one list, each item saying its
//! kind, and a clip, a scene and a track name the generators they run, each `{ name: x }`. The objects keep their
//! named things by name, each kind of generator apart.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::{errors, messages, named};

use crate::file::constants::file_format::{FileLayout, SceneWords, SetSectionWords};
use crate::file::constants::{file_format, yaml_words};
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;

/// The key under which a clip, a scene or a track written by objects holds the names of the generators it runs.
pub(crate) const OBJECT_GENERATORS: &str = SceneWords::CHAINS;
/// The key under which a scene written by objects holds its tracks' clips.
pub const OBJECT_SCENE_TRACKS: &str = SetSectionWords::TRACKS;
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

fn kind_of_section(section: &str) -> Option<&'static str> {
    GENERATOR_REGISTRY.iter().find(|entry| entry.section == section).map(|entry| entry.name)
}

/// Whether a kind a file writes is one there is a generator for.
pub(crate) fn is_known_kind(kind: &str) -> bool {
    section_of_kind(kind).is_some()
}

fn section_of_kind(name: &str) -> Option<&'static str> {
    GENERATOR_REGISTRY.iter().find(|entry| entry.name == name).map(|entry| entry.section)
}

fn map(pairs: Vec<(Data, Data)>) -> Data {
    Data::Map(pairs)
}

/// Things kept by name as a list, each item the thing's settings with its name first under key.
pub(crate) fn as_items(mapping: &Data, key: &str) -> Data {
    let items = mapping
        .as_map()
        .unwrap_or(&[])
        .iter()
        .map(|(name, settings)| {
            let mut pairs = vec![(Data::text(key), name.clone())];
            pairs.extend(settings.as_map().unwrap_or(&[]).iter().cloned());
            map(pairs)
        })
        .collect();
    Data::List(items)
}

/// Settings with one key put in place of another, in its place, holding a value.
fn with_key_replaced(settings: &Data, old: &str, new: &str, value: &Data) -> Data {
    let pairs = settings
        .as_map()
        .unwrap_or(&[])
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
            .as_list()
            .unwrap_or(&[])
            .iter()
            .map(|name| map(vec![(Data::text(FileLayout::NAME), name.clone())]))
            .collect(),
    )
}

/// The objects' data of a set as the file lays it out.
pub fn as_file_layout(data: &Data) -> Data {
    let mut written: Vec<(Data, Data)> = Vec::new();
    let mut generators: Vec<Data> = Vec::new();
    for (key, value) in data.as_map().unwrap_or(&[]) {
        let name = key.as_str().unwrap_or("");
        if let Some(kind) = kind_of_section(name) {
            generators.extend(generator_items(kind, value));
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
        .as_map()
        .unwrap_or(&[])
        .iter()
        .map(|(name, settings)| {
            let mut pairs = vec![
                (Data::text(FileLayout::NAME), name.clone()),
                (Data::text(FileLayout::KIND), Data::text(kind)),
            ];
            pairs.extend(settings.as_map().unwrap_or(&[]).iter().cloned());
            map(pairs)
        })
        .collect()
}

fn named_items(mapping: &Data, key: &str, laid_out: fn(&Data) -> Data) -> Data {
    let items = mapping
        .as_map()
        .unwrap_or(&[])
        .iter()
        .map(|(name, settings)| {
            let mut pairs = vec![(Data::text(key), name.clone())];
            pairs.extend(laid_out(settings).as_map().unwrap_or(&[]).iter().cloned());
            map(pairs)
        })
        .collect();
    Data::List(items)
}

fn song_in_file(song: &Data) -> Data {
    let mut written = song.clone();
    if let Some(tracks) =
        song.get(SetSectionWords::TRACKS).filter(|tracks| matches!(tracks, Data::Map(_)))
    {
        written.set(
            SetSectionWords::TRACKS,
            named_items(tracks, FileLayout::NAME, references_in_file),
        );
    }
    if let Some(scenes) = song.get(SetSectionWords::SCENES) {
        written.set(
            SetSectionWords::SCENES,
            Data::List(scenes.as_list().unwrap_or(&[]).iter().map(scene_in_file).collect()),
        );
    }
    written
}

fn scene_in_file(scene: &Data) -> Data {
    let written = references_in_file(scene);
    match written.get(OBJECT_SCENE_TRACKS) {
        Some(tracks) => {
            let clips = named_items(tracks, FileLayout::TRACK, references_in_file);
            with_key_replaced(&written, OBJECT_SCENE_TRACKS, FileLayout::CLIPS, &clips)
        }
        None => written,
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
                set_in(&mut read, section, generators);
            }
        } else if name == SetSectionWords::SONGS {
            let songs = keyed(value, name, FileLayout::NAME)?;
            let mut each = Vec::new();
            for (song_name, song) in songs.as_map().unwrap_or(&[]) {
                each.push((song_name.clone(), song_of_file(song)?));
            }
            read.push((key.clone(), map(each)));
        } else {
            read.push((key.clone(), value.clone()));
        }
    }
    Ok(map(read))
}

fn set_in(pairs: &mut Vec<(Data, Data)>, key: String, value: Data) {
    match pairs.iter_mut().find(|(found, _)| found.as_str() == Some(key.as_str())) {
        Some(pair) => pair.1 = value,
        None => pairs.push((Data::Text(key), value)),
    }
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
        let own: Vec<(Data, Data)> = item
            .as_map()
            .unwrap_or(&[])
            .iter()
            .filter(|(field, _)| field.as_str() != Some(key))
            .cloned()
            .collect();
        by_name.push((name, map(own)));
    }
    Ok(map(by_name))
}

/// The list of generators as the objects keep them, each kind's under its section.
fn generators_by_kind(items: &Data) -> Result<Vec<(String, Data)>, LayoutError> {
    let by_name = keyed(items, FileLayout::GENERATORS, FileLayout::NAME)?;
    let mut read: Vec<(String, Data)> = Vec::new();
    for (name, settings) in by_name.as_map().unwrap_or(&[]) {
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
        let own: Vec<(Data, Data)> = settings
            .as_map()
            .unwrap_or(&[])
            .iter()
            .filter(|(field, _)| field.as_str() != Some(FileLayout::KIND))
            .cloned()
            .collect();
        // A kind this program has no generator for is set apart by its kind alone.
        let (section, value) = match section_of_kind(kind) {
            Some(section) => (section, map(own)),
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

fn song_of_file(song: &Data) -> Result<Data, LayoutError> {
    if !matches!(song, Data::Map(_)) {
        return Ok(song.clone());
    }
    let mut read = song.clone();
    if let Some(tracks) = song.get(SetSectionWords::TRACKS) {
        let keyed_tracks = keyed(tracks, SetSectionWords::TRACKS, FileLayout::NAME)?;
        let mut each = Vec::new();
        for (name, track) in keyed_tracks.as_map().unwrap_or(&[]) {
            each.push((name.clone(), references_of_file(track)?));
        }
        read.set(SetSectionWords::TRACKS, map(each));
    }
    if let Some(scenes) = song.get(SetSectionWords::SCENES).and_then(Data::as_list) {
        let mut each = Vec::new();
        for scene in scenes {
            each.push(scene_of_file(scene)?);
        }
        read.set(SetSectionWords::SCENES, Data::List(each));
    }
    Ok(read)
}

fn scene_of_file(scene: &Data) -> Result<Data, LayoutError> {
    if !matches!(scene, Data::Map(_)) {
        return Ok(scene.clone());
    }
    let read = references_of_file(scene)?;
    let Some(clips) = read.get(FileLayout::CLIPS) else {
        return Ok(read);
    };
    let keyed_clips = keyed(clips, FileLayout::CLIPS, FileLayout::TRACK)?;
    let mut each = Vec::new();
    for (track, clip) in keyed_clips.as_map().unwrap_or(&[]) {
        each.push((track.clone(), references_of_file(clip)?));
    }
    Ok(with_key_replaced(&read, FileLayout::CLIPS, OBJECT_SCENE_TRACKS, &map(each)))
}

fn references_of_file(settings: &Data) -> Result<Data, LayoutError> {
    let Some(references) =
        settings.get(FileLayout::GENERATORS).filter(|_| matches!(settings, Data::Map(_)))
    else {
        return Ok(settings.clone());
    };
    let names = names_of(references)?;
    Ok(with_key_replaced(settings, FileLayout::GENERATORS, OBJECT_GENERATORS, &Data::List(names)))
}
