// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set file's layout beside the objects' data, and back. In the file, everything a
//! person names is an item of a list with its name first, except a song's tracks and scenes, each with its hidden id
//! first, its name only a comment; a song's clips are one list, each entry its scene's id, its track's id, then the
//! clip's settings. The objects have their named things by name.

use llamatron_core::data::Data;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

use crate::file::constants::file_format::{FileLayout, SetSectionWords};

const LISTED_SECTIONS: &[&str] = &[
    SetSectionWords::SCALES,
    SetSectionWords::PATTERNS,
    SetSectionWords::GROOVES,
    SetSectionWords::SONGS,
];

/// A refusal of the layout, with the section it was found in.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutError {
    pub section: String,
    pub problem: NearestValueError,
}

fn map(pairs: Vec<(Data, Data)>) -> Data {
    Data::Map(pairs)
}

/// Things stored by name as a list, each item the thing's settings with its name first under key.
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

/// Whether the file lists a section's items, each with its name first.
fn is_listed_section(name: &Data) -> bool {
    name.as_str().is_some_and(|name| LISTED_SECTIONS.contains(&name))
}

/// The objects' data of a set as the file lays it out.
pub fn as_file_layout(data: &Data) -> Data {
    let written = |(key, value): &(Data, Data)| match is_listed_section(key) {
        true => (key.clone(), as_items(value, FileLayout::NAME)),
        false => (key.clone(), value.clone()),
    };
    map(data.pairs().iter().map(written).collect())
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
        let value = match key.as_str().filter(|_| is_listed_section(key)) {
            Some(section) => keyed(value, section, FileLayout::NAME)?,
            None => value.clone(),
        };
        read.push((key.clone(), value));
    }
    Ok(map(read))
}

/// A list of named items as the objects have them, by name, each without its name.
pub(crate) fn keyed(items: &Data, section: &str, key: &str) -> Result<Data, LayoutError> {
    let Some(listed) = items.as_list() else {
        return Err(refusal(section, errors::ERR_EXPECTED_ITEMS, &[(fill::VALUE, items.into())]));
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
                &[(fill::VALUE, item.into())],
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
