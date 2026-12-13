// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a clip.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scene;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_session::document::addresses::{ClipRef, GeneratorOwner};
use llamatron_session::document::clips::NewClipPattern;
use llamatron_session::document::history::Renames;
use llamatron_session::document::settings::sorted_names;
use llamatron_session::drawing::Styles;
use llamatron_session::music::lengths::Lengths;
use llamatron_session::playback::clock::clock;
use llamatron_strings::messages;

use crate::dialogs::rename::NameQuestion;
use crate::dialogs::{PickerDialog, PickerOption};
use crate::fields::field_page::FormKeyEntry;
use crate::fields::name_list::{
    carry, is_moving, list_index, listed_names, not_moving, on_listed_name, pick_up, put_down,
};
use crate::fields::settings_target::owner_crumbs;
use crate::fields::{
    tab_box, ButtonLayout, ColumnLayout, FieldLayout, MoveModeState, NameLayout, NameList,
    PageLayout, SettingsPage, SettingsTarget, TabLayout,
};
use crate::keybindings::{ClipPage as Keys, KeyClass};
use crate::page_core::page::{editing_caption, HasKeyClass, Identity, ReportedTime};
use crate::pages::arrange::arrange_page::new_pattern_steps;
use crate::pages::arrange::arrange_tabs::{built_in_kinds, is_built_in_on, tab_label_of};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::listening::{self, is_listening, listen, stop_listening, ListenKey};
use crate::pages::pattern::open_clip_pattern;
use crate::prelude::*;
use crate::screen::themes::{self, Color};

pub(crate) struct ClipPage {
    index: usize,
    track: String,
    moving: MoveModeState,
}

impl ClipPage {
    pub(crate) fn new(index: usize, track: String) -> ClipPage {
        ClipPage { index, track, moving: MoveModeState::default() }
    }

    fn is_playing(&self, app: &App) -> bool {
        is_listening(app, self.index, &self.track)
    }
}

const PATTERNS: NameList<ClipRef> = NameList {
    setting: clip::PATTERNS.id(),
    label: labels::MSG_PATTERNS_LABEL,
    add: ask_to_add,
    open: open_pattern,
    remove: remove_pattern,
};

impl SettingsPage for ClipPage {
    type Target = ClipRef;

    fn target(&self) -> ClipRef {
        ClipRef { scene: self.index, track: self.track.clone() }
    }

    fn layout(&self, app: &App) -> PageLayout<ClipRef> {
        let target = self.target();
        let song = app.session.document.song();
        let Some(clip) = target.clip_in(song) else {
            return PageLayout::default();
        };
        let holder = GeneratorOwner::Clip(target.clone());
        let kind = holder.track_kind(song);
        let mut columns = vec![order_column(clip, kind)];
        columns.extend(playing_column(kind));
        let settings =
            TabLayout::Columns { label: labels::MSG_SETTINGS_TAB, top: Vec::new(), columns };
        let mut tabs = vec![settings];
        tabs.extend(ClipSlot::placed().into_iter().map(TabLayout::placed));
        for kind in built_in_kinds(kind) {
            tabs.extend(self.built_in_tab(app, kind).map(TabLayout::Custom));
        }
        tabs.push(TabLayout::placed(scene::chains_tab()));
        PageLayout {
            name: Some(NameLayout::Setting(clip::NAME.id())),
            list: Some(PATTERNS),
            tabs,
            buttons: vec![self.listen_button(app)],
            ..PageLayout::default()
        }
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let Some(clip) = self.target().clip_in(app.session.document.song()) else {
            return Vec::new();
        };
        let lengths =
            Lengths::estimate(app.session.document.setlist(), app.session.document.song());
        let length = clock(lengths.clip_seconds(self.index, &self.track));
        let scene_length = clock(lengths.scene_seconds(self.index));
        let length_note = named(
            messages::MSG_CLIP_LENGTH_NOTE,
            &[(fill::LENGTH, length.as_str().into()), (fill::SCENE, scene_length.as_str().into())],
        );
        let mut lines = vec![Text::styled(&length_note, Styles::DIM)];
        if clip.get(&clip::LOOP) {
            lines.push(Text::styled(messages::MSG_LOOP_NOTE, Styles::DIM));
        } else if clip.get(&clip::REPEAT) == 1 {
            lines.push(Text::styled(messages::MSG_MORPH_HINT_NOTE, Styles::DIM));
        }
        if grabs_without_grab_steps(app, clip) {
            lines.push(Text::styled(messages::MSG_GRAB_HINT_NOTE, Styles::DIM));
        }
        lines.extend(super::problem_line(&lengths, self.index, width));
        lines
    }

    fn own_keys(&self) -> &'static [FormKeyEntry<Self>] {
        OWN_KEYS
    }

    fn moving(&self) -> Option<&MoveModeState> {
        Some(&self.moving)
    }

    fn moving_mut(&mut self) -> Option<&mut MoveModeState> {
        Some(&mut self.moving)
    }
}

static OWN_KEYS: &[FormKeyEntry<ClipPage>] = &[
    FormKeyEntry { binding: &Keys::CARRY, when: is_moving, action: carry },
    FormKeyEntry { binding: &Keys::DROP, when: is_moving, action: put_down },
    FormKeyEntry {
        binding: &Keys::ADD_PATTERN,
        when: not_moving,
        action: |page, app, _| ask_to_add(app, &page.target()),
    },
    FormKeyEntry { binding: &Keys::MOVE_PATTERN, when: on_listed_name, action: pick_up },
    FormKeyEntry {
        binding: &Keys::OPEN_PATTERN,
        when: not_moving,
        action: |page, app, pressed| {
            open_pattern_under(app, &page.target(), list_index(pressed.row));
        },
    },
    FormKeyEntry {
        binding: &Keys::LISTEN,
        when: |page, app, row| not_moving(page, app, row) && !page.is_playing(app),
        action: |page, app, _| listen_or_stop(app, &page.target()),
    },
    FormKeyEntry {
        binding: &Keys::STOP_LISTENING,
        when: |page, app, row| not_moving(page, app, row) && page.is_playing(app),
        action: |page, app, _| listen_or_stop(app, &page.target()),
    },
];

/// A kit's hits have no notes between two patterns to morph through.
fn order_column(clip: &ClipSlot, track: TrackType) -> ColumnLayout<SettingId> {
    let mut fields = vec![
        FieldLayout::new(clip::PATTERN_ORDER.id()),
        FieldLayout::new(clip::DIRECTION.id()),
        FieldLayout::new(clip::REPEAT.id()),
        FieldLayout::new(clip::LOOP.id()),
    ];
    let repeats = clip.get(&clip::REPEAT) > 1 && track != TrackType::Kit;
    if repeats {
        fields.push(FieldLayout::new(clip::MORPH_TO.id()));
    }
    if repeats && clip.own(&clip::MORPH_TO).is_some() {
        fields.push(FieldLayout::new(clip::MORPH_STYLE.id()));
    }
    fields.push(FieldLayout::new(clip::FOLLOW_ACTION.id()));
    ColumnLayout { heading: Some(labels::MSG_ORDER_HEADING), fields }
}

/// A kit pattern has no scale and no step that grabs a note.
fn playing_column(track: TrackType) -> Option<ColumnLayout<SettingId>> {
    if track == TrackType::Kit {
        return None;
    }
    Some(ColumnLayout {
        heading: Some(labels::MSG_PLAYING_HEADING),
        fields: vec![FieldLayout::new(clip::SCALE.id()), FieldLayout::new(clip::GRAB_TRACK.id())],
    })
}

impl ClipPage {
    fn built_in_tab(&self, app: &App, kind: &'static str) -> Option<tab_box::FieldTab> {
        let generator_ref = GeneratorRef::BuiltIn {
            holder: GeneratorOwner::Clip(self.target()),
            kind,
            opener_crumbs: self.crumbs(app),
        };
        let mut tab = generator_ref.declared_tab(app)?;
        let song = app.session.document.song();
        let own = self.target().clip_in(song).and_then(|clip| clip.built_in(kind));
        let track = self.target().track_ref();
        let tracks = track.track_in(song).and_then(|track| track.built_in(kind));
        if is_built_in_on(own) && is_built_in_on(tracks) {
            let word = tab_label_of(kind).to_lowercase();
            tab.remarks = vec![named(
                messages::MSG_BUILT_IN_OVERRIDES_TRACKS,
                &[(fill::WORD, word.as_str().into())],
            )];
        }
        Some(tab)
    }

    fn listen_button(&self, app: &App) -> ButtonLayout<ClipRef> {
        let key = if self.is_playing(app) { ListenKey::Stop } else { ListenKey::Listen };
        ButtonLayout { face: listening::listen_button(key), press: listen_or_stop }
    }
}

fn has_grab_steps(pattern: &Pattern) -> bool {
    let steps = pattern.row(file_format::PatternRowWords::GRAB);
    steps.is_some_and(|steps| steps.iter().any(|step| step.is_true()))
}

fn grabs_without_grab_steps(app: &App, clip: &ClipSlot) -> bool {
    if clip.own(&clip::GRAB_TRACK).is_none() {
        return false;
    }
    let setlist = app.session.document.setlist();
    let grabbing = |name: &String| setlist.pattern(name).is_some_and(has_grab_steps);
    !clip.get(&clip::PATTERNS).iter().any(grabbing)
}

impl HasKeyClass for ClipPage {
    fn name(&self) -> &'static str {
        "ClipPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for ClipPage {
    fn follow_renames(&mut self, renames: &Renames) {
        self.index = renames.scene_index(self.index);
        renames.follow(&mut self.track, SetSectionWords::TRACKS);
    }

    fn still_exists(&self, app: &App) -> bool {
        self.target().exists(&app.session.document)
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        owner_crumbs(&GeneratorOwner::Clip(self.target()), app)
    }

    fn caption(&self, app: &App) -> Option<String> {
        let scene = self.target().scene_ref().name_in(app.session.document.song());
        let name = named(
            labels::MSG_CLIP_CAPTION_NAME,
            &[(fill::SCENE, scene.as_str().into()), (fill::TRACK, self.track.as_str().into())],
        );
        let what = labels::MSG_CLIP_CAPTION_WORD.to_uppercase();
        Some(editing_caption(&what, name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }

    fn duration(&self, app: &App) -> ReportedTime {
        let lengths =
            Lengths::estimate(app.session.document.setlist(), app.session.document.song());
        ReportedTime::Seconds(lengths.clip_seconds(self.index, &self.track))
    }
}

fn listen_or_stop(app: &mut App, clip: &ClipRef) {
    if is_listening(app, clip.scene, &clip.track) {
        stop_listening(app);
        return;
    }
    let slot = clip.clip_in(app.session.document.song());
    let name = slot.map(ClipSlot::display_name).unwrap_or_default();
    listen(app, clip.scene, &clip.track, &name);
}

fn open_pattern(app: &mut App, clip: &ClipRef, place: usize) {
    let names = listed_names(app, clip, clip::PATTERNS.id());
    let Some(name) = names.get(place) else {
        return;
    };
    let crumbs = owner_crumbs(&GeneratorOwner::Clip(clip.clone()), app);
    app.show_page(open_clip_pattern(name, crumbs, &clip.track));
}

fn open_pattern_under(app: &mut App, clip: &ClipRef, place: Option<usize>) {
    open_pattern(app, clip, place.unwrap_or(0));
}

#[derive(Clone, Copy)]
enum PatternSource {
    Existing,
    New,
}

const PATTERN_SOURCES: [PatternSource; 2] = [PatternSource::Existing, PatternSource::New];

fn ask_to_add(app: &mut App, clip: &ClipRef) {
    let mut picks = Vec::new();
    for (shown, added) in labels::MSG_ADD_PATTERN_CHOICES.iter().zip(PATTERN_SOURCES) {
        picks.push(PickerOption::of(shown, added));
    }
    let clip = clip.clone();
    let first = 0;
    let dialog = PickerDialog::running(
        labels::MSG_ADD_PATTERN_TITLE,
        picks,
        first,
        move |app: &mut App, added: &PatternSource| match added {
            PatternSource::Existing => ask_existing(app, &clip),
            PatternSource::New => ask_new_name(app, &clip),
        },
    );
    app.show_dialog(Box::new(dialog));
}

fn ask_existing(app: &mut App, clip: &ClipRef) {
    let names = sorted_names(&patterns_of_same_kind(app, clip));
    let first = 0;
    let clip = clip.clone();
    let dialog = PickerDialog::running(
        labels::MSG_ADD_PATTERN_TITLE,
        PickerOption::names(&names),
        first,
        move |app: &mut App, name: &String| add_named(app, &clip, name),
    );
    app.show_dialog(Box::new(dialog));
}

fn ask_new_name(app: &mut App, clip: &ClipRef) {
    let suggested = app.session.document.new_name(SetSectionWords::PATTERNS, &clip.track);
    let taken = app.session.document.names_taken(SetSectionWords::PATTERNS);
    let clip = clip.clone();
    let title = messages::MSG_NEW_PATTERN_PROMPT;
    NameQuestion::naming(title, &suggested, taken, move |app, name| add_new(app, &clip, name))
        .ask(app);
}

fn add_named(app: &mut App, clip: &ClipRef, name: &str) {
    if let Err(refusal) = app.session.document.add_clip_pattern(clip.scene, &clip.track, name) {
        app.refuse(&refusal);
    }
}

fn remove_pattern(app: &mut App, clip: &ClipRef, place: usize) {
    if let Err(refusal) = app.session.document.remove_clip_pattern(clip.scene, &clip.track, place) {
        app.refuse(&refusal);
    }
}

fn add_new(app: &mut App, clip: &ClipRef, name: &str) {
    let new = NewClipPattern { name, steps: new_pattern_steps(app) };
    let added = app.session.document.add_new_clip_pattern(clip.scene, &clip.track, &new);
    if let Err(problem) = added {
        app.refuse(&problem);
    }
}

#[cfg(test)]
mod tests;

fn pattern_names(app: &App, clip: &ClipRef) -> Vec<String> {
    let slot = clip.clip_in(app.session.document.song());
    slot.map(|slot| slot.get(&clip::PATTERNS)).unwrap_or_default()
}

fn first_pattern(app: &App, clip: &ClipRef) -> String {
    pattern_names(app, clip).into_iter().next().unwrap_or_default()
}

/// The patterns of the same kind as the clip's first, which its patterns may be picked from.
fn patterns_of_same_kind(app: &App, clip: &ClipRef) -> Vec<String> {
    let setlist = app.session.document.setlist();
    let first = setlist.pattern(&first_pattern(app, clip));
    let kind = first.map_or(TrackType::Normal, |pattern| pattern.get(&TRACK_TYPE));
    let mut names = Vec::new();
    for (name, _) in setlist.items(SetSectionWords::PATTERNS) {
        let pattern = setlist.pattern(name);
        if pattern.is_some_and(|pattern| pattern.get(&TRACK_TYPE) == kind) {
            names.push(name.clone());
        }
    }
    names
}
