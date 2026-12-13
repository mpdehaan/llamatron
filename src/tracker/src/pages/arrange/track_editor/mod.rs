// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a track.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::scene;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_session::document::history::Renames;
use llamatron_strings::{messages, names};

use crate::fields::field_page::{FormKeyEntry, PageSides};
use crate::fields::settings_target::{GeneratorOwner, TrackRef};
use crate::fields::tab_box::FieldTab;
use crate::fields::{layout, NameLayout, PageLayout, SettingsPage};
use crate::keybindings::{KeyClass, TrackEditor as Keys};
use crate::page_core::app::TrackSide;
use crate::page_core::page::{editing_caption, follow_name, named_exists, HasKeyClass, Identity};
use crate::pages::arrange::arrange_tabs::{built_in_kinds, is_built_in_on, tab_label_of};
use crate::pages::arrange::track_sides::{open_side, track_sides, SideCursor};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::prelude::*;
use crate::screen::drawing::Styles;
use crate::screen::themes::{self, Color};

const MAX_LISTED_CLIPS: usize = 3;

pub(crate) struct TrackEditor {
    pub(crate) name: String,
}

impl TrackEditor {
    fn track<'a>(&self, app: &'a App) -> Option<&'a Track> {
        app.session.document.song().track(&self.name)
    }

    fn built_in_tab(&self, app: &App, kind: &'static str) -> Option<FieldTab> {
        let generator_ref = GeneratorRef::BuiltIn {
            holder: GeneratorOwner::Track(TrackRef::named(&self.name)),
            kind,
            opener_crumbs: self.crumbs(app),
        };
        let mut tab = generator_ref.declared_tab(app)?;
        let word = tab_label_of(kind).to_lowercase();
        let song = app.session.document.song();
        let mut overriding = Vec::new();
        for (index, scene) in song.scenes().iter().enumerate() {
            let Some(clip) = scene.clip_slot(&self.name) else {
                continue;
            };
            if is_built_in_on(clip.built_in(kind)) {
                let name = scene.own(&scene::NAME).unwrap_or_else(|| {
                    named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, (index + 1).into())])
                });
                overriding.push(named(
                    messages::MSG_BUILT_IN_OVERRIDING_CLIP,
                    &[
                        (fill::SCENE, name.as_str().into()),
                        (fill::TRACK, self.name.as_str().into()),
                    ],
                ));
            }
        }
        if !overriding.is_empty() {
            let template = if overriding.len() == 1 {
                messages::MSG_BUILT_IN_OVERRIDDEN_ONCE
            } else {
                messages::MSG_BUILT_IN_OVERRIDDEN
            };
            let clips = overriding
                .iter()
                .take(MAX_LISTED_CLIPS)
                .cloned()
                .collect::<Vec<_>>()
                .join(messages::MSG_LIST_JOIN);
            tab.remarks = vec![named(
                template,
                &[
                    (fill::WORD, word.as_str().into()),
                    (fill::COUNT, overriding.len().into()),
                    (fill::CLIPS, clips.as_str().into()),
                ],
            )];
        }
        Some(tab)
    }
}

impl HasKeyClass for TrackEditor {
    fn name(&self) -> &'static str {
        "TrackEditor"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for TrackEditor {
    fn follow_renames(&mut self, renames: &Renames) {
        let section = SetSectionWords::TRACKS;
        follow_name(&mut self.name, section, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        named_exists(app, SetSectionWords::TRACKS, &self.name)
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        GeneratorOwner::Track(self.target()).crumbs(app)
    }

    fn caption(&self, _app: &App) -> Option<String> {
        let what = SetSection::Tracks.shown_name().to_uppercase();
        Some(editing_caption(&what, self.name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }
}

impl SettingsPage for TrackEditor {
    type Target = TrackRef;

    fn target(&self) -> TrackRef {
        TrackRef::named(&self.name)
    }

    fn layout(&self, app: &App) -> PageLayout<TrackRef> {
        let Some(track) = self.track(app) else {
            return PageLayout::default();
        };
        let mut tabs: Vec<_> = Track::placed().into_iter().map(layout::TabLayout::placed).collect();
        // The generators after a gap from the track's own settings.
        let generator_tabs = built_in_kinds(track.get(&TRACK_TYPE))
            .into_iter()
            .filter_map(|kind| self.built_in_tab(app, kind));
        for (place, tab) in generator_tabs.enumerate() {
            let tab = if place == 0 { tab.after_gap() } else { tab };
            tabs.push(layout::TabLayout::Custom(tab));
        }
        tabs.push(layout::TabLayout::placed(scene::chains_tab()));
        let name = NameLayout::Listed {
            section: SetSectionWords::TRACKS,
            name: self.name.clone(),
            prompt: messages::MSG_RENAME_TRACK_PROMPT,
        };
        PageLayout { name: Some(name), tabs, ..PageLayout::default() }
    }

    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        vec![Text::styled(messages::MSG_TRANSPOSE_NOTE, Styles::DIM)]
    }

    fn own_keys(&self) -> &'static [FormKeyEntry<Self>] {
        OWN_KEYS
    }

    fn sides(&self, app: &App) -> Option<PageSides> {
        track_sides(app, &self.name, TrackSide::Track)
    }

    fn open_other_side(&self, app: &mut App) {
        open_side(app, &self.name, TrackSide::Instrument, SideCursor::OnSides);
    }
}

static OWN_KEYS: &[FormKeyEntry<TrackEditor>] = &[FormKeyEntry {
    binding: &Keys::INSTRUMENT_SIDE,
    when: |page, app, _| SettingsPage::sides(page, app).is_some(),
    action: |page, app, _| {
        open_side(app, &page.name, TrackSide::Instrument, SideCursor::InSide);
    },
}];

#[cfg(test)]
mod tests;
