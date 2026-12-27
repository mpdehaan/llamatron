// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The record of the window's tests: while `RECORD_VARIABLE` names a folder, every description the window gives, its
//! lights, the pictures of an instrument's parts and each list of what the engine was asked for are written there in
//! order, one line an entry, one file a test, for `llamatron-helper compare-window-records` to compare two records of
//! the code.

use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use llamatron_drawing::part_drawing::PartDrawing;
use llamatron_drawing::part_picture_request::{MadePartPictures, PartPictureRequest};
use llamatron_model::commands::command::Command;
use serde::Serialize;

use crate::description::window::UiWindowDescription;
use crate::lights::UiLightReport;
use crate::testing::constants::{
    DESCRIPTION_ENTRY, PICTURE_NAMES_ENTRY, RECORD_EXTENSION, REQUESTS_ENTRY, UNNAMED,
};
use crate::window::constants::{LIGHTS_ENTRY, PART_PICTURE_ENTRY, RECORD_VARIABLE};
use crate::window::engine_request::UiEngineRequest;

/// What one window wrote to the record: the system's items of its last description, and the names of the pictures.
#[derive(Default)]
pub(crate) struct UiWindowRecord {
    system_items_taken: Vec<Command>,
    pictures: BTreeSet<String>,
}

impl UiWindowRecord {
    /// A description and the lights beside it written to the record. The pictures that a thread draws are not written
    /// in it but once each, on a line of their own under a name for what they are made from, and the names of those
    /// that the instrument shown asks for are written after it. A description that brings nothing but such pictures is
    /// not written, nor is a description's number.
    pub(crate) fn write_description<'a>(
        &mut self,
        description: &UiWindowDescription,
        pictures: impl Iterator<Item = (&'a PartPictureRequest, Option<&'a MadePartPictures>)>,
        lights: &UiLightReport,
    ) {
        if record_folder().is_none() {
            return;
        }
        let names: Vec<String> = pictures.map(|entry| self.write_picture(entry)).collect();
        let mut described = UiWindowDescription { revision: 0, ..description.clone() };
        described.part_pictures.retain(|_, drawing| !matches!(drawing, PartDrawing::Pictures(_)));
        let nothing_new = UiWindowDescription {
            system_items_taken: self.system_items_taken.clone(),
            chord_keys: described.chord_keys.clone(),
            ..UiWindowDescription::default()
        };
        if described == nothing_new {
            return;
        }
        write_entry(DESCRIPTION_ENTRY, &as_json(&described));
        if !names.is_empty() {
            write_entry(PICTURE_NAMES_ENTRY, &as_json(&names));
        }
        write_entry(LIGHTS_ENTRY, &as_json(lights));
        self.system_items_taken = described.system_items_taken;
    }

    /// The name of an entry of pictures, by its part and a digest of all that they are made from; the pictures
    /// themselves are written under it the first time that they are there.
    fn write_picture(
        &mut self,
        (request, made): (&PartPictureRequest, Option<&MadePartPictures>),
    ) -> String {
        let mut digest = DefaultHasher::new();
        format!("{request:?}").hash(&mut digest);
        let name = format!("{}.{:016x}", request.part_key().replace(' ', "_"), digest.finish());
        if let Some(made) = made.filter(|_| self.pictures.insert(name.clone())) {
            write_entry(PART_PICTURE_ENTRY, &format!("{name} {}", as_json(made.pictures())));
        }
        name
    }
}

/// What the engine was asked for, written to the record.
pub(crate) fn record_requests(requests: &[UiEngineRequest]) {
    write_entry(REQUESTS_ENTRY, &format!("{requests:?}"));
}

fn as_json(shown: &(impl Serialize + ?Sized)) -> String {
    serde_json::to_string(shown).expect("what the window shows is written as JSON")
}

/// The folder of the record, where one is being made.
fn record_folder() -> Option<PathBuf> {
    std::env::var_os(RECORD_VARIABLE).map(PathBuf::from)
}

/// One entry appended to the test's file of the record, where a record is being made.
fn write_entry(entry: &str, text: &str) {
    let Some(folder) = record_folder() else { return };
    let thread = std::thread::current();
    let test = thread.name().unwrap_or(UNNAMED).replace("::", ".");
    let path = Path::new(&folder).join(format!("{test}.{RECORD_EXTENSION}"));
    let mut file =
        OpenOptions::new().create(true).append(true).open(path).expect("the record's file opens");
    writeln!(file, "{entry} {text}").expect("the record's file is written");
}
