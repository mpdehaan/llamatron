// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set file's generators of kinds there is no generator for, such as a later version's: left out as the file opens,
//! with every use of them, each said among the corrections. Nothing here changes a file.

use llamatron_names::file_format::FileLayout;

use crate::file::corrections::Correction;
use crate::file::data::Data;
use crate::file::layout::is_known_kind;

/// A file's data without its generators of unknown kinds and their uses, and a correction for each of them.
pub(crate) fn without_unknown_kinds(data: &Data) -> (Data, Vec<Correction>) {
    let mut left_out = Vec::new();
    for generator in generators(data) {
        if let Some(correction) = unknown_kind(generator) {
            left_out.push(correction);
        }
    }
    if left_out.is_empty() {
        return (data.clone(), left_out);
    }
    let mut kept = data.clone();
    if let Data::Map(_) = kept {
        let known = generators(data)
            .iter()
            .filter(|generator| unknown_kind(generator).is_none());
        kept.set(FileLayout::GENERATORS, Data::List(known.cloned().collect()));
    }
    drop_uses(&mut kept, &left_out);
    (kept, left_out)
}

/// The generators a file lists.
fn generators(data: &Data) -> &[Data] {
    let listed = data.get(FileLayout::GENERATORS).and_then(Data::as_list);
    listed.unwrap_or(&[])
}

/// The correction that leaves a generator out, where its kind is named and is none there is a generator for.
fn unknown_kind(generator: &Data) -> Option<Correction> {
    let kind = generator.get(FileLayout::KIND)?.as_str()?;
    let name = generator.get(FileLayout::NAME)?.as_str()?;
    (!is_known_kind(kind)).then(|| Correction::UnknownKind {
        name: name.to_string(),
        kind: kind.to_string(),
    })
}

/// Whether an item of a list is a use of a generator left out: its name alone.
fn is_use(item: &Data, left_out: &[Correction]) -> bool {
    let Some([(key, used)]) = item.as_map() else {
        return false;
    };
    key.as_str() == Some(FileLayout::NAME)
        && left_out.iter().any(|correction| match correction {
            Correction::UnknownKind { name, .. } => used.as_str() == Some(name),
            Correction::Value(_) => false,
        })
}

/// Take every use of the generators left out from every list of generators in some data, however deep.
fn drop_uses(data: &mut Data, left_out: &[Correction]) {
    match data {
        Data::Map(pairs) => {
            for (key, value) in pairs {
                drop_uses_under(key, value, left_out);
            }
        }
        Data::List(items) => {
            for item in items {
                drop_uses(item, left_out);
            }
        }
        _ => {}
    }
}

/// Take the uses from what one key of a map holds: from its list where the key is of generators, and from all inside.
fn drop_uses_under(key: &Data, value: &mut Data, left_out: &[Correction]) {
    drop_uses(value, left_out);
    if key.as_str() != Some(FileLayout::GENERATORS) {
        return;
    }
    if let Data::List(items) = value {
        items.retain(|item| !is_use(item, left_out));
    }
}
