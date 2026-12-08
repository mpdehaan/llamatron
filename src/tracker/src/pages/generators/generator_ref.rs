// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds and writes a generator's settings, whether it is the set's or is built into a track or a clip.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::generator_setting_table;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_model::schema::tables::settings::{Described, Setting};
use llamatron_names::file_format::Section;
use llamatron_names::fill;
use llamatron_strings::{labels, named};

use crate::document::history::Renames;
use crate::document::settings::{named_in, with_inner_setting};
use crate::document::Document;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{
    shape_setting, static_key, EditedSet, GeneratorHolder, SettingsTarget, TrackRef,
};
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

    pub fn data(&self, app: &App) -> Data {
        let written = match self {
            GeneratorRef::Named { section, name } => app
                .document
                .setlist()
                .generator(section, name)
                .map(|settings| settings.written_data().clone()),
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                let built_ins = built_ins_in(app.document.song(), holder);
                built_ins.and_then(|built_ins| built_ins.get(kind).cloned())
            }
        };
        written.unwrap_or_else(|| Data::Map(Vec::new()))
    }

    pub fn mode(&self, app: &App, kind: &'static str) -> Option<String> {
        let data = self.data(app);
        GeneratorFieldBuilder::of(app, kind, &data, self)?.mode()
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
    type Key = &'static str;

    fn described(&self, setting: &'static str) -> Option<&'static Described> {
        let found = self.schema().iter().find(|each| each.name == setting)?;
        Some(&found.described)
    }

    fn shape_key(&self, shape: &str, part: &str) -> Option<&'static str> {
        static_key(self.schema(), &shape_setting(shape, part))
    }

    fn setting_specs(&self) -> &'static [SettingSpec<GeneratorRef>] {
        &[]
    }

    fn stored_value(&self, document: &Document, setting: &'static str) -> Option<Data> {
        self.stored_in(document, setting).cloned()
    }

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &'static str, value: Option<Data>) {
        self.write_in_place(edited, setting, value);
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

    /// A setting's name as the generator's table holds it, for a name composed at run time.
    pub(crate) fn key_named(&self, name: &str) -> Option<&'static str> {
        static_key(self.schema(), name)
    }

    /// The value of a setting named at run time, through the name the generator's table gives it.
    pub(crate) fn stored_named(&self, document: &Document, name: &str) -> Option<Data> {
        let key = self.key_named(name)?;
        self.stored_value(document, key)
    }

    /// Stores a value for a setting named at run time, through the name the generator's table gives it.
    pub(crate) fn write_named(&self, app: &mut App, name: &str, value: Option<Data>) {
        if let Some(key) = self.key_named(name) {
            self.write(app, key, value);
        }
    }

    fn stored_in<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
        match self {
            GeneratorRef::Named { section, name } => {
                let settings = document.setlist().generator(section, name)?;
                settings.stored_value(setting)
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                let built_ins = built_ins_in(document.song(), holder)?;
                built_ins.get(kind)?.get(setting)
            }
        }
    }

    fn write_in_place(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        match self {
            GeneratorRef::Named { section, name } => {
                if let Some(settings) = edited.setlist.generator_mut(section, name) {
                    settings.set_written(setting, value);
                }
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                let Some(song) = edited.song() else {
                    return;
                };
                let built_ins = built_ins_in(song, holder);
                let changed = with_inner_setting(built_ins, kind, setting, value);
                holder.write_built_ins_in(edited, changed);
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

fn built_ins_in<'a>(song: &'a Song, holder: &GeneratorHolder) -> Option<&'a Data> {
    holder.built_ins(song)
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
