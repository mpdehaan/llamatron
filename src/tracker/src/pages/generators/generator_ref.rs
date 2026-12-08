// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds and writes a generator's settings, whether it is the set's or is built into a track or a clip.

use llamatron_description::refusal::Refusal;
use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::{generator_setting_table, GeneratorSettings};
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_model::schema::tables::settings::{Described, Setting};
use llamatron_names::file_format::Section;
use llamatron_names::fill;
use llamatron_strings::{labels, named};

use crate::document::history::Renames;
use crate::document::settings::named_in;
use crate::document::Document;
use crate::fields::plain_data::{data_of, plain_of};
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{EditedSet, GeneratorHolder, SettingsTarget, TrackRef};
use crate::page_core::app::App;
use crate::page_core::page::{editing_caption, follow_name, item_crumb};
use crate::pages::arrange::arrange_page::scene_name;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;

#[derive(Clone)]
pub enum GeneratorRef {
    Named {
        section: &'static str,
        name: String,
    },
    BuiltIn {
        holder: GeneratorHolder,
        kind: &'static str,
        opener_crumbs: Vec<String>,
    },
}

impl GeneratorRef {
    pub fn is_built_in(&self) -> bool {
        matches!(self, GeneratorRef::BuiltIn { .. })
    }

    /// The generator's settings; None where the set holds no such named generator. A holder's built-in generator
    /// that is not there yet reads as its kind's settings with nothing written.
    pub fn settings(&self, document: &Document) -> Option<GeneratorSettings> {
        match self {
            GeneratorRef::Named { section, name } => {
                document.setlist().generator(section, name).cloned()
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => holder
                .built_in(document.song(), kind)
                .or_else(|| GeneratorSettings::of_kind(kind)),
        }
    }

    /// Changes the generator's settings through their own setters, as one step of the set's history.
    pub fn change(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), Refusal>,
    ) {
        let song = app.document.current_song_name().to_string();
        app.document.change_set(|setlist| {
            let mut edited = EditedSet {
                setlist,
                song: &song,
            };
            self.change_in(&mut edited, change);
        });
    }

    pub fn mode(&self, app: &App, kind: &'static str) -> Option<String> {
        GeneratorFieldBuilder::of(app, kind, self)?.mode()
    }

    fn kind(&self) -> Option<&'static str> {
        match self {
            GeneratorRef::Named { section, .. } => kind_of_section(section),
            GeneratorRef::BuiltIn { kind, .. } => Some(kind),
        }
    }

    pub fn follow_renames(&mut self, renames: &Renames) {
        match self {
            GeneratorRef::Named { section, name } => {
                follow_name(name, section, renames);
            }
            GeneratorRef::BuiltIn { holder, .. } => holder.follow_renames(renames),
        }
    }

    pub fn crumbs(&self, editor: &str) -> Vec<String> {
        let mut crumbs = match self {
            GeneratorRef::Named { name, .. } => vec![
                labels::Crumb::GENERATORS.to_string(),
                item_crumb(name.as_str()),
            ],
            GeneratorRef::BuiltIn { opener_crumbs, .. } => opener_crumbs.clone(),
        };
        crumbs.push(editor.to_string());
        crumbs
    }

    pub fn caption(&self, app: &App, what: &str) -> String {
        let what = what.to_uppercase();
        match self {
            GeneratorRef::Named { name, .. } => editing_caption(&what, name.as_str()),
            GeneratorRef::BuiltIn { holder, .. } => {
                let shown = holder_display(app, holder);
                named(
                    labels::MSG_EDITING_BUILT_IN_CAPTION,
                    &[
                        (fill::KIND, shown.word.to_uppercase().as_str().into()),
                        (fill::NAME, shown.name.as_str().into()),
                        (fill::WHAT, what.as_str().into()),
                    ],
                )
            }
        }
    }
}

impl SettingsTarget for GeneratorRef {
    type Key = GeneratorField;

    fn described(&self, field: GeneratorField) -> Option<&'static Described> {
        field.described_in(self.schema())
    }

    fn shape_key(&self, shape: &str, part: &str) -> Option<GeneratorField> {
        GeneratorField::shape(shape, part)
    }

    fn setting_specs(&self) -> &'static [SettingSpec<GeneratorRef>] {
        &[]
    }

    fn stored_value(&self, document: &Document, field: GeneratorField) -> Option<Data> {
        let settings = self.settings(document)?;
        data_of(field.value().own(&settings))
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, field: GeneratorField, value: Option<Data>) {
        let plain = plain_of(value.as_ref());
        // A page's controls offer only values the setting holds, so the generator's check passes them.
        self.change_in(edited, |settings| field.value().store(settings, &plain));
    }

    fn exists(&self, document: &Document) -> bool {
        self.exists_in(document)
    }
}

impl GeneratorRef {
    /// The generator's table of settings; empty for a kind no table describes.
    fn schema(&self) -> &'static [Setting] {
        self.kind().and_then(generator_setting_table).unwrap_or(&[])
    }

    /// Changes the generator's settings in the set being edited; a refused change leaves them as they were.
    fn change_in(
        &self,
        edited: &mut EditedSet<'_>,
        change: impl FnOnce(&mut GeneratorSettings) -> Result<(), Refusal>,
    ) {
        match self {
            GeneratorRef::Named { section, name } => {
                let Some(settings) = edited.setlist.generator_mut(section, name) else {
                    return;
                };
                let mut changed = settings.clone();
                if change(&mut changed).is_ok() {
                    *settings = changed;
                }
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                let Some(song) = edited.song() else {
                    return;
                };
                let held = holder.built_in(song, kind);
                let Some(before) = held.or_else(|| GeneratorSettings::of_kind(kind)) else {
                    return;
                };
                let mut changed = before.clone();
                if change(&mut changed).is_err() {
                    return;
                }
                let written = changed.with_changes_last(&before);
                holder.write_built_in_in(edited, kind, Some(&written));
            }
        }
    }

    fn exists_in(&self, document: &Document) -> bool {
        match self {
            GeneratorRef::Named { section, name } => {
                document.setlist().generator(section, name).is_some()
            }
            GeneratorRef::BuiltIn { holder, .. } => holder.exists(document.song()),
        }
    }
}

fn kind_of_section(section: &str) -> Option<&'static str> {
    let entry = GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)?;
    Some(entry.name)
}

struct HolderDisplay {
    word: String,
    name: String,
}

fn holder_display(app: &App, holder: &GeneratorHolder) -> HolderDisplay {
    let song = app.document.song();
    match holder {
        GeneratorHolder::Track(TrackRef { name }) => HolderDisplay {
            word: named_in(labels::MSG_CAPTION_WORDS, Section::TRACKS),
            name: named(
                labels::MSG_TRACK_CAPTION_NAME,
                &[(fill::NAME, name.as_str().into())],
            ),
        },
        GeneratorHolder::Clip(clip) => {
            let track = &clip.track;
            let scene = clip.scene_ref().scene_in(song);
            let scene = scene.map(|scene| scene_name(scene, clip.scene));
            let scene = scene.unwrap_or_default();
            HolderDisplay {
                word: labels::MSG_CLIP_CAPTION_WORD.to_string(),
                name: named(
                    labels::MSG_CLIP_CAPTION_NAME,
                    &[
                        (fill::SCENE, scene.as_str().into()),
                        (fill::TRACK, track.as_str().into()),
                    ],
                ),
            }
        }
        GeneratorHolder::Scene(_) => HolderDisplay {
            word: labels::MSG_SCENE_CAPTION_WORD.to_string(),
            name: String::new(),
        },
    }
}
