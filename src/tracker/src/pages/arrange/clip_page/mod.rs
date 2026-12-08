// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page that edits a clip.

use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::song::ClipSlot;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::file_format::{ClipSlotSetting, Section};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, messages, named, names};

use crate::dialogs::{Answer, ChoiceDialog, Pick, PromptDialog};
use crate::document::clips::NewClipPattern;
use crate::document::history::Renames;
use crate::document::settings::sorted_names;
use crate::fields::field_page::FormKeyEntry;
use crate::fields::name_list::{
    carry, is_moving, list_index, listed_names, not_moving, on_listed_name, pick_up, put_down,
};
use crate::fields::setting_specs::clip::patterns_of_same_kind;
use crate::fields::settings_target::{ClipRef, GeneratorHolder};
use crate::fields::{
    tab_box, ButtonLayout, ColumnLayout, FieldLayout, MoveModeState, NameLayout, NameList,
    PageLayout, SettingsPage, SettingsTarget, TabLayout,
};
use crate::keybindings::{ClipPage as Keys, KeyClass};
use crate::music::lengths::{problem_line, Lengths};
use crate::page_core::app::App;
use crate::page_core::page::{clock, editing_caption, follow_name, Duration, Identity, Named};
use crate::pages::arrange::arrange_page::new_pattern_steps;
use crate::pages::arrange::arrange_tabs::{
    self, built_in_kinds, built_in_on, tab_label_of, VelocityTab,
};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::pages::listening::{self, is_listening, listen, stop_listening, ListenKey};
use crate::pages::pattern::open_clip_pattern;
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};

pub struct ClipPage {
    index: usize,
    track: String,
    moving: MoveModeState,
}

impl ClipPage {
    pub fn new(index: usize, track: String) -> ClipPage {
        ClipPage {
            index,
            track,
            moving: MoveModeState::default(),
        }
    }

    fn is_playing(&self, app: &App) -> bool {
        is_listening(app, self.index, &self.track)
    }
}

const PATTERNS: NameList<ClipRef> = NameList {
    setting: ClipSlotSetting::PATTERNS,
    label: labels::MSG_PATTERNS_LABEL,
    add: ask_to_add,
    open: open_pattern,
    remove: remove_pattern,
};

impl SettingsPage for ClipPage {
    type Target = ClipRef;

    fn target(&self) -> ClipRef {
        ClipRef {
            scene: self.index,
            track: self.track.clone(),
        }
    }

    fn layout(&self, app: &App) -> PageLayout<ClipRef> {
        let target = self.target();
        let song = app.document.song();
        let Some(clip) = target.clip_in(song) else {
            return PageLayout::default();
        };
        let holder = GeneratorHolder::Clip(target.clone());
        let kind = holder.track_kind(song);
        let mut columns = vec![order_column(clip, kind)];
        columns.extend(playing_column(kind));
        let settings = TabLayout::Columns {
            label: labels::MSG_SETTINGS_TAB,
            columns,
        };
        let velocity = VelocityTab {
            document: &app.document,
            target: &target,
            above: Some(target.scene_ref()),
        };
        let mut tabs = vec![
            settings,
            TabLayout::Custom(velocity.build()),
            TabLayout::Custom(arrange_tabs::shapes_tab(app, &clip.to_data(), &target)),
            TabLayout::Custom(arrange_tabs::reset_draws_tab(&app.document, &holder)),
        ];
        for kind in built_in_kinds(kind) {
            tabs.extend(self.built_in_tab(app, kind).map(TabLayout::Custom));
        }
        let crumbs = self.crumbs(app);
        tabs.push(TabLayout::Custom(arrange_tabs::generators_tab(
            app, &holder, crumbs,
        )));
        PageLayout {
            name: Some(NameLayout::Setting(ClipSlotSetting::NAME)),
            list: Some(PATTERNS),
            tabs,
            buttons: vec![self.listen_button(app)],
            ..PageLayout::default()
        }
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let Some(clip) = self.target().clip_in(app.document.song()) else {
            return Vec::new();
        };
        let lengths = Lengths::estimate(app.document.setlist(), app.document.song());
        let length = clock(lengths.clip_seconds(self.index, &self.track));
        let scene_length = clock(lengths.scene_seconds(self.index));
        let length_note = named(
            messages::MSG_CLIP_LENGTH_NOTE,
            &[
                (fill::LENGTH, length.as_str().into()),
                (fill::SCENE, scene_length.as_str().into()),
            ],
        );
        let mut lines = vec![Text::styled(&length_note, Style::DIM)];
        if clip.loops() {
            lines.push(Text::styled(messages::MSG_LOOP_NOTE, Style::DIM));
        } else if clip.repeat() == 1 {
            lines.push(Text::styled(messages::MSG_MORPH_HINT_NOTE, Style::DIM));
        }
        if grabs_without_grab_steps(app, clip) {
            lines.push(Text::styled(messages::MSG_GRAB_HINT_NOTE, Style::DIM));
        }
        lines.extend(problem_line(&lengths, self.index, width));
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
    FormKeyEntry {
        binding: &Keys::CARRY,
        when: is_moving,
        action: carry,
    },
    FormKeyEntry {
        binding: &Keys::DROP,
        when: is_moving,
        action: put_down,
    },
    FormKeyEntry {
        binding: &Keys::ADD_PATTERN,
        when: not_moving,
        action: |page, app, _| ask_to_add(app, &page.target()),
    },
    FormKeyEntry {
        binding: &Keys::MOVE_PATTERN,
        when: on_listed_name,
        action: pick_up,
    },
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
fn order_column(clip: &ClipSlot, track: TrackKind) -> ColumnLayout {
    let mut fields = vec![
        FieldLayout::new(ClipSlotSetting::PATTERN_ORDER),
        FieldLayout::new(ClipSlotSetting::DIRECTION),
        FieldLayout::new(ClipSlotSetting::REPEAT),
        FieldLayout::new(ClipSlotSetting::LOOP),
    ];
    let repeats = clip.repeat() > 1 && track != TrackKind::Kit;
    if repeats {
        fields.push(FieldLayout::new(ClipSlotSetting::MORPH_TO));
    }
    let morph_to = clip.stored_value(ClipSlotSetting::MORPH_TO);
    if repeats && morph_to.is_some_and(|pattern| pattern.as_str().is_some()) {
        fields.push(FieldLayout::new(ClipSlotSetting::MORPH_STYLE));
    }
    fields.push(FieldLayout::new(ClipSlotSetting::FOLLOW_ACTION));
    ColumnLayout {
        heading: Some(labels::MSG_ORDER_HEADING),
        fields,
    }
}

/// A kit pattern has no scale and no step that grabs a note.
fn playing_column(track: TrackKind) -> Option<ColumnLayout> {
    if track == TrackKind::Kit {
        return None;
    }
    Some(ColumnLayout {
        heading: Some(labels::MSG_PLAYING_HEADING),
        fields: vec![
            FieldLayout::new(ClipSlotSetting::SCALE),
            FieldLayout::new(ClipSlotSetting::GRAB_TRACK),
        ],
    })
}

fn has_built_in_on(built_ins: Option<&Data>, kind: &str) -> bool {
    built_in_on(built_ins.and_then(|held| held.get(kind)))
}

impl ClipPage {
    fn built_in_tab(&self, app: &App, kind: &'static str) -> Option<tab_box::Tab> {
        let generator_ref = GeneratorRef::BuiltIn {
            holder: GeneratorHolder::Clip(self.target()),
            kind,
            opener_crumbs: self.crumbs(app),
        };
        let mut tab = arrange_tabs::built_in_tab(app, &generator_ref, kind)?;
        let document = &app.document;
        let own = self
            .target()
            .stored_value(document, ClipSlotSetting::BUILT_IN);
        let track = self.target().track_ref();
        let tracks = track.track_in(document.song()).and_then(Track::built_ins);
        if has_built_in_on(own.as_ref(), kind) && has_built_in_on(tracks, kind) {
            let word = tab_label_of(kind).to_lowercase();
            tab.remarks = vec![named(
                messages::MSG_BUILT_IN_OVERRIDES_TRACKS,
                &[(fill::WORD, word.as_str().into())],
            )];
        }
        Some(tab)
    }

    fn listen_button(&self, app: &App) -> ButtonLayout<ClipRef> {
        let key = if self.is_playing(app) {
            ListenKey::Stop
        } else {
            ListenKey::Listen
        };
        ButtonLayout {
            face: listening::listen_button(key),
            press: listen_or_stop,
        }
    }
}

fn has_grab_steps(pattern: &Pattern) -> bool {
    let steps = pattern.row(file_format::Row::GRAB);
    steps.is_some_and(|steps| steps.iter().any(|step| step.is_true()))
}

fn grabs_without_grab_steps(app: &App, clip: &ClipSlot) -> bool {
    let grab = clip.stored_value(ClipSlotSetting::GRAB_TRACK);
    if !grab.is_some_and(|value| !value.is_null()) {
        return false;
    }
    let setlist = app.document.setlist();
    let grabbing = |name: &String| setlist.pattern(name).is_some_and(has_grab_steps);
    !clip.pattern_names().iter().any(grabbing)
}

fn scene_name(app: &App, index: usize) -> String {
    let scene = app.document.song().scenes().get(index);
    let own = scene.and_then(|scene| scene.name());
    own.unwrap_or_else(|| {
        named(
            names::MSG_NEW_SCENE_NAME,
            &[(fill::NUMBER, (index + 1).into())],
        )
    })
}

fn crumbs_of(app: &App, clip: &ClipRef) -> Vec<String> {
    let scene = scene_name(app, clip.scene);
    let crumb = named(
        labels::MSG_CLIP_CRUMB,
        &[
            (fill::SCENE, scene.as_str().into()),
            (fill::TRACK, clip.track.as_str().into()),
        ],
    );
    vec![labels::Crumb::ARRANGE.to_string(), crumb]
}

impl Named for ClipPage {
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
        follow_name(&mut self.track, Section::TRACKS, renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        self.target().exists(&app.document)
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        crumbs_of(app, &self.target())
    }

    fn caption(&self, app: &App) -> Option<String> {
        let scene = scene_name(app, self.index);
        let name = named(
            labels::MSG_CLIP_CAPTION_NAME,
            &[
                (fill::SCENE, scene.as_str().into()),
                (fill::TRACK, self.track.as_str().into()),
            ],
        );
        let what = labels::MSG_CLIP_CAPTION_WORD.to_uppercase();
        Some(editing_caption(&what, name.as_str()))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }

    fn duration(&self, app: &App) -> Duration {
        let lengths = Lengths::estimate(app.document.setlist(), app.document.song());
        Duration::Seconds(lengths.clip_seconds(self.index, &self.track))
    }
}

fn listen_or_stop(app: &mut App, clip: &ClipRef) {
    if is_listening(app, clip.scene, &clip.track) {
        stop_listening(app);
        return;
    }
    let slot = clip.clip_in(app.document.song());
    let name = slot.map(ClipSlot::display_name).unwrap_or_default();
    listen(app, clip.scene, &clip.track, &name);
}

fn open_pattern(app: &mut App, clip: &ClipRef, place: usize) {
    let names = listed_names(app, clip, ClipSlotSetting::PATTERNS);
    let Some(name) = names.get(place) else {
        return;
    };
    let crumbs = crumbs_of(app, clip);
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
        picks.push(Pick::of(shown, added));
    }
    let clip = clip.clone();
    let first = 0;
    let dialog = ChoiceDialog::running(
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
    let dialog = ChoiceDialog::running(
        labels::MSG_ADD_PATTERN_TITLE,
        Pick::names(&names),
        first,
        move |app: &mut App, name: &String| add_named(app, &clip, name),
    );
    app.show_dialog(Box::new(dialog));
}

fn ask_new_name(app: &mut App, clip: &ClipRef) {
    let suggested = app.document.new_name(Section::PATTERNS, &clip.track);
    let clip = clip.clone();
    let prompt = PromptDialog::new(messages::MSG_NEW_PATTERN_PROMPT, &suggested);
    let dialog = prompt.then(Box::new(move |app: &mut App, answer: &Answer| {
        add_new_typed(app, &clip, answer);
    }));
    app.show_dialog(Box::new(dialog));
}

fn add_new_typed(app: &mut App, clip: &ClipRef, answer: &Answer) {
    if let Answer::Typed(text) = answer {
        add_new(app, clip, text.trim());
    }
}

fn add_named(app: &mut App, clip: &ClipRef, name: &str) {
    app.document.add_clip_pattern(clip.scene, &clip.track, name);
}

fn remove_pattern(app: &mut App, clip: &ClipRef, place: usize) {
    let removed = app
        .document
        .remove_clip_pattern(clip.scene, &clip.track, place);
    if let Err(refusal) = removed {
        app.refuse(refusal);
    }
}

fn add_new(app: &mut App, clip: &ClipRef, name: &str) {
    if name.is_empty() {
        return;
    }
    let new = NewClipPattern {
        name,
        steps: new_pattern_steps(app),
    };
    let added = app
        .document
        .add_new_clip_pattern(clip.scene, &clip.track, &new);
    if let Err(problem) = added {
        app.refuse(&problem);
    }
}

#[cfg(test)]
mod tests;
