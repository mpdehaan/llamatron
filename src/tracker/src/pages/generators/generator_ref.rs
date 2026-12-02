// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the generator a row editor edits lives: a named generator of the set, or one built into a track or a clip,
//! which has no name. The offsets, step row and guitar bar editors read and store their settings, and name themselves
//! in their crumbs and title, through it.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::generator_setting_table;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_model::schema::tables::settings::Setting;
use llamatron_names::file_format::Section;
use llamatron_names::fill;
use llamatron_strings::{labels, named};

use crate::document::history::Renames;
use crate::document::settings::{named_in, with_inner_setting};
use crate::document::Document;
use crate::fields::setting_spec::SettingSpec;
use crate::fields::settings_target::{
    ClipRef, EditedSet, GeneratorHolder, SettingsTarget, TrackRef,
};
use crate::page_core::app::App;
use crate::page_core::page::{editing_caption, follow_name, item_crumb};
use crate::pages::arrange::arrange_page::scene_name;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;

/// Where a generator lives.
#[derive(Clone)]
pub enum GeneratorRef {
    /// A generator of the set, by its section and name.
    Named { section: &'static str, name: String },
    /// A generator built into a track or a clip, by its kind, with the crumbs of the page that opened its editor.
    BuiltIn {
        holder: GeneratorHolder,
        kind: &'static str,
        opener_crumbs: Vec<String>,
    },
}

impl GeneratorRef {
    /// Whether the generator is built into a track or a clip rather than one of the set's.
    pub fn is_built_in(&self) -> bool {
        matches!(self, GeneratorRef::BuiltIn { .. })
    }

    /// The generator's settings as written, an empty map where it has none.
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

    /// The generator's mode, as its kind's view chooses it, where the view has one.
    pub fn mode(&self, app: &App, kind: &'static str) -> Option<String> {
        let data = self.data(app);
        GeneratorFieldBuilder::of(app, kind, &data, self)?.mode()
    }

    /// The generator's kind.
    fn kind(&self) -> Option<&'static str> {
        match self {
            GeneratorRef::Named { section, .. } => kind_of_section(section),
            GeneratorRef::BuiltIn { kind, .. } => Some(kind),
        }
    }

    /// Follow a rename of the generator, or of the track that holds it.
    pub fn follow_renames(&mut self, renames: &Renames) {
        match self {
            GeneratorRef::Named { section, name } => {
                follow_name(name, section, renames);
            }
            GeneratorRef::BuiltIn {
                holder:
                    GeneratorHolder::Track(TrackRef { name: track })
                    | GeneratorHolder::Clip(ClipRef { track, .. }),
                ..
            } => follow_name(track, Section::TRACKS, renames),
            GeneratorRef::BuiltIn { .. } => {}
        }
    }

    /// The editor's crumbs: the generator's own, or those of the page that opened it, then the editor's.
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

    /// The editor's title, by the word for the generator's kind: "EDITING ARPEGGIATOR: name" for a named generator,
    /// "EDITING TRACK (name) ARPEGGIATOR" for one built into a track, which has no name.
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
    fn schema(&self) -> &'static [Setting] {
        let table = self.kind().and_then(generator_setting_table);
        table.unwrap_or(&[])
    }

    fn setting_specs(&self) -> &'static [SettingSpec<GeneratorRef>] {
        &[]
    }

    fn stored_value<'a>(&self, document: &'a Document, setting: &str) -> Option<&'a Data> {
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

    fn write_in(&self, edited: &mut EditedSet<'_>, setting: &str, value: Option<Data>) {
        match self {
            GeneratorRef::Named { section, name } => {
                if let Some(settings) = edited.setlist.generator_mut(section, name) {
                    settings.set_written(setting, value);
                }
            }
            GeneratorRef::BuiltIn { holder, kind, .. } => {
                let Some(built_in_setting) = holder.built_in_setting() else {
                    return;
                };
                let Some(song) = edited.song() else {
                    return;
                };
                let built_ins = built_ins_in(song, holder);
                let changed = with_inner_setting(built_ins, kind, setting, value);
                holder.write_in(edited, built_in_setting, changed);
            }
        }
    }

    fn exists(&self, document: &Document) -> bool {
        match self {
            GeneratorRef::Named { section, name } => {
                document.setlist().generator(section, name).is_some()
            }
            GeneratorRef::BuiltIn { holder, .. } => holder.exists(document.song()),
        }
    }
}

/// The kind of the generators a section of a set holds.
fn kind_of_section(section: &str) -> Option<&'static str> {
    let entry = GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)?;
    Some(entry.name)
}

/// A track's or a clip's built-in generators as written in a song; a scene holds none.
fn built_ins_in<'a>(song: &'a Song, holder: &GeneratorHolder) -> Option<&'a Data> {
    holder.written(song, holder.built_in_setting()?)
}

/// What holds a built-in generator as a title names it: the word for its kind, and its name in parentheses.
struct HolderDisplay {
    word: String,
    name: String,
}

/// What holds a built-in generator as a title names it, a clip by its scene's and its track's names.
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
