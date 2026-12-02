// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's page: its name, its patterns with a + row, then its settings in tabs: its order and what it plays, its
//! velocity, its shapes, the draws it resets, a tab for each generator built into it and its other generators; then its
//! Listen button, and under them how long it plays.

use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::song::ClipSlot;
use llamatron_names::file_format::{ClipSlotSetting, Section, TrackSetting};
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, messages, named, names};

use crate::dialogs::{Answer, ChoiceDialog, Pick, PromptDialog};
use crate::document::clips::NewClipPattern;
use crate::document::history::Renames;
use crate::document::settings::sorted_names;
use crate::fields::field_page::FormKeyEntry;
use crate::fields::name_list::{
    carry, is_moving, listed_names, listed_place, not_moving, on_a_listed_name, pick_up, put_down,
};
use crate::fields::owner::{ClipRef, GeneratorHolder};
use crate::fields::setting_specs::clip::patterns_of_the_clips_kind;
use crate::fields::{
    tab_box, ButtonLayout, ColumnLayout, FieldLayout, MoveModeState, NameLayout, NameList, Owner,
    PageLayout, SettingsPage, TabLayout,
};
use crate::keybindings::{ClipPage as Keys, KeyClass};
use crate::music::lengths::{problem_line, Lengths};
use crate::page_core::app::App;
use crate::page_core::page::{clock, editing_caption, follow_name, Duration, Identity, Named};
use crate::pages::arrange::arrange_page::new_pattern_steps;
use crate::pages::arrange::arrange_tabs::{self, built_in_kinds, built_in_on, tab_label_of};
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::listening::{self, is_listening, listen, stop_listening, ListenKey};
use crate::pages::pattern::open_clip_pattern;
use crate::screen::drawing::Style;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};

/// The clip page of a track's clip in a scene, by the scene's place and the track.
pub struct ClipPage {
    index: usize,
    track: String,
    moving: MoveModeState,
}

impl ClipPage {
    /// The page of the clip on a track in the scene at an index.
    pub fn new(index: usize, track: String) -> ClipPage {
        ClipPage {
            index,
            track,
            moving: MoveModeState::default(),
        }
    }

    /// Whether the clip is playing to be heard.
    fn is_playing(&self, app: &App) -> bool {
        is_listening(app, self.index, &self.track)
    }
}

/// The clip's patterns: ENTER opens one, Bksp takes it out of the list, and the last one stays, since a clip plays
/// something.
const PATTERNS: NameList<ClipRef> = NameList {
    setting: ClipSlotSetting::PATTERNS,
    label: labels::MSG_PATTERNS_LABEL,
    add: ask_to_add,
    open: open_pattern,
    remove: remove_pattern,
};

impl SettingsPage for ClipPage {
    type Owner = ClipRef;

    fn owner(&self) -> ClipRef {
        ClipRef {
            scene: self.index,
            track: self.track.clone(),
        }
    }

    fn layout(&self, app: &App) -> PageLayout<ClipRef> {
        let owner = self.owner();
        let song = app.document.song();
        let Some(clip) = owner.clip_in(song) else {
            return PageLayout::default();
        };
        let holder = GeneratorHolder::Clip(owner.clone());
        let settings = TabLayout::Columns {
            label: labels::MSG_SETTINGS_TAB,
            columns: vec![order_column(clip), playing_column()],
        };
        let mut tabs = vec![
            settings,
            TabLayout::Custom(velocity_tab(app, &owner)),
            TabLayout::Custom(arrange_tabs::shapes_tab(app, &clip.to_data())),
            TabLayout::Custom(arrange_tabs::reset_draws_tab(song, &holder)),
        ];
        for kind in built_in_kinds() {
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
        let Some(clip) = self.owner().clip_in(app.document.song()) else {
            return Vec::new();
        };
        let lengths = Lengths::of(app.document.get_setlist(), app.document.song());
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
        } else if clip.get_repeat() == 1 {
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

/// The clip page's own keys: in Move mode only the arrows carrying the pattern and the keys putting it down; otherwise
/// a key to add a pattern, `M` on a pattern to move it, a key to open a pattern, and the key that plays or stops the
/// clip.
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
        action: |page, app, _| ask_to_add(app, &page.owner()),
    },
    FormKeyEntry {
        binding: &Keys::MOVE_PATTERN,
        when: on_a_listed_name,
        action: pick_up,
    },
    FormKeyEntry {
        binding: &Keys::OPEN_PATTERN,
        when: not_moving,
        action: |page, app, pressed| {
            open_pattern_under(app, &page.owner(), listed_place(pressed.row));
        },
    },
    FormKeyEntry {
        binding: &Keys::LISTEN,
        when: |page, app, row| not_moving(page, app, row) && !page.is_playing(app),
        action: |page, app, _| listen_or_stop(app, &page.owner()),
    },
    FormKeyEntry {
        binding: &Keys::STOP_LISTENING,
        when: |page, app, row| not_moving(page, app, row) && page.is_playing(app),
        action: |page, app, _| listen_or_stop(app, &page.owner()),
    },
];

/// The Order column: the order and direction the clip plays its patterns in, how often, its morph while it repeats,
/// and what follows it.
fn order_column(clip: &ClipSlot) -> ColumnLayout {
    let mut fields = vec![
        FieldLayout::of(ClipSlotSetting::PATTERN_ORDER),
        FieldLayout::of(ClipSlotSetting::DIRECTION),
        FieldLayout::of(ClipSlotSetting::REPEAT),
        FieldLayout::of(ClipSlotSetting::LOOP),
    ];
    let repeats = clip.get_repeat() > 1;
    if repeats {
        fields.push(FieldLayout::of(ClipSlotSetting::MORPH_TO));
    }
    let morph_to = clip.get_written(ClipSlotSetting::MORPH_TO);
    if repeats && morph_to.is_some_and(|pattern| pattern.as_str().is_some()) {
        fields.push(FieldLayout::of(ClipSlotSetting::MORPH_STYLE));
    }
    fields.push(FieldLayout::of(ClipSlotSetting::FOLLOW_ACTION));
    ColumnLayout {
        heading: Some(labels::MSG_ORDER_HEADING),
        fields,
    }
}

/// The Playing column: the scale the clip plays in, and the track it grabs notes from.
fn playing_column() -> ColumnLayout {
    ColumnLayout {
        heading: Some(labels::MSG_PLAYING_HEADING),
        fields: vec![
            FieldLayout::of(ClipSlotSetting::SCALE),
            FieldLayout::of(ClipSlotSetting::GRAB_TRACK),
        ],
    }
}

/// The Velocity tab, a ramp the clip does not set shown as its scene's.
fn velocity_tab(app: &App, clip: &ClipRef) -> tab_box::Tab {
    let document = &app.document;
    let scene = clip.scene_ref();
    let own = |name: &str| clip.stored_value(document, name).and_then(Data::as_i64);
    let above = |name: &str| scene.stored_value(document, name).and_then(Data::as_i64);
    arrange_tabs::velocity_tab(&own, &above)
}

/// Whether a holder's built-in generators have one of a kind switched on.
fn has_built_in_on(built_ins: Option<&Data>, kind: &str) -> bool {
    built_in_on(built_ins.and_then(|held| held.get(kind)))
}

impl ClipPage {
    /// A built-in generator's tab, saying so where the clip's own switched on overrides the track's.
    fn built_in_tab(&self, app: &App, kind: &'static str) -> Option<tab_box::Tab> {
        let home = GeneratorHome::BuiltIn {
            holder: GeneratorHolder::Clip(self.owner()),
            kind,
            opener_crumbs: self.crumbs(app),
        };
        let mut tab = arrange_tabs::built_in_tab(app, &home, kind)?;
        let document = &app.document;
        let own = self
            .owner()
            .stored_value(document, ClipSlotSetting::BUILT_IN);
        let track = self.owner().track_ref();
        let tracks = track.stored_value(document, TrackSetting::BUILT_IN);
        if has_built_in_on(own, kind) && has_built_in_on(tracks, kind) {
            let word = tab_label_of(kind).to_lowercase();
            tab.remarks = vec![named(
                messages::MSG_BUILT_IN_OVERRIDES_TRACKS,
                &[(fill::WORD, word.as_str().into())],
            )];
        }
        Some(tab)
    }

    /// The Listen button, which does what `L` does: Listen, or Stop while the clip plays.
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

/// Whether a pattern has a step whose Grab row is on.
fn has_grab_steps(pattern: &Pattern) -> bool {
    let steps = pattern.row(file_format::Row::GRAB);
    steps.is_some_and(|steps| steps.iter().any(|step| step.is_true()))
}

/// Whether the clip grabs from a track while none of its patterns has a step that grabs.
fn grabs_without_grab_steps(app: &App, clip: &ClipSlot) -> bool {
    let grab = clip.get_written(ClipSlotSetting::GRAB_TRACK);
    if !grab.is_some_and(|value| !value.is_null()) {
        return false;
    }
    let setlist = app.document.get_setlist();
    let grabbing = |name: &String| setlist.get_pattern(name).is_some_and(has_grab_steps);
    !clip.get_pattern_names().iter().any(grabbing)
}

/// A scene's name, or the name a scene with none is shown by, from its number.
fn scene_name(app: &App, index: usize) -> String {
    let scene = app.document.song().scenes().get(index);
    let own = scene.and_then(|scene| scene.get_name());
    own.unwrap_or_else(|| {
        named(
            names::MSG_NEW_SCENE_NAME,
            &[(fill::NUMBER, (index + 1).into())],
        )
    })
}

/// The crumbs of a clip's page.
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
        follow_name(&mut self.track, Section::TRACKS, renames);
    }

    /// The clip is gone when its scene or its track is, or the cell no longer holds a clip.
    fn still_exists(&self, app: &App) -> bool {
        self.owner().exists(&app.document)
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        crumbs_of(app, &self.owner())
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
        let lengths = Lengths::of(app.document.get_setlist(), app.document.song());
        Duration::Seconds(lengths.clip_seconds(self.index, &self.track))
    }
}

/// Listen to the clip, again and again, or stop it while it plays on its own.
fn listen_or_stop(app: &mut App, clip: &ClipRef) {
    if is_listening(app, clip.scene, &clip.track) {
        stop_listening(app);
        return;
    }
    let slot = clip.clip_in(app.document.song());
    let name = slot.map(ClipSlot::display_name).unwrap_or_default();
    listen(app, clip.scene, &clip.track, &name);
}

/// Open the pattern editor on one pattern of the clip's list, with this page's crumbs before the pattern's.
fn open_pattern(app: &mut App, clip: &ClipRef, place: usize) {
    let names = listed_names(app, clip, ClipSlotSetting::PATTERNS);
    let Some(name) = names.get(place) else {
        return;
    };
    let crumbs = crumbs_of(app, clip);
    app.show_page(open_clip_pattern(name, crumbs, &clip.track));
}

/// Open the pattern under the cursor, or the clip's first where the cursor is on none.
fn open_pattern_under(app: &mut App, clip: &ClipRef, place: Option<usize>) {
    open_pattern(app, clip, place.unwrap_or(0));
}

/// Which pattern the Add Pattern picker adds: one the set has, or a new one.
#[derive(Clone, Copy)]
enum Added {
    Existing,
    New,
}

/// The Add Pattern picker's rows, in the order of its choices' texts.
const ADDED: [Added; 2] = [Added::Existing, Added::New];

/// ENTER on the + row or `A`: whether to add a pattern the set has or a new one, to the end of the clip's list.
fn ask_to_add(app: &mut App, clip: &ClipRef) {
    let mut picks = Vec::new();
    for (shown, added) in labels::MSG_ADD_PATTERN_CHOICES.iter().zip(ADDED) {
        picks.push(Pick::of(shown, added));
    }
    let clip = clip.clone();
    let first = 0;
    let dialog = ChoiceDialog::running(
        labels::MSG_ADD_PATTERN_TITLE,
        picks,
        first,
        move |app: &mut App, added: &Added| match added {
            Added::Existing => ask_existing(app, &clip),
            Added::New => ask_new_name(app, &clip),
        },
    );
    app.show_dialog(Box::new(dialog));
}

/// Ask which of the set's patterns of the clip's kind to add.
fn ask_existing(app: &mut App, clip: &ClipRef) {
    let names = sorted_names(&patterns_of_the_clips_kind(app, clip));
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

/// Ask the new pattern's name, suggesting one for the clip's track.
fn ask_new_name(app: &mut App, clip: &ClipRef) {
    let suggested = app.document.new_name(Section::PATTERNS, &clip.track);
    let clip = clip.clone();
    let prompt = PromptDialog::new(messages::MSG_NEW_PATTERN_PROMPT, &suggested);
    let dialog = prompt.then(Box::new(move |app: &mut App, answer: &Answer| {
        add_new_typed(app, &clip, answer);
    }));
    app.show_dialog(Box::new(dialog));
}

/// Add a new pattern named as typed.
fn add_new_typed(app: &mut App, clip: &ClipRef, answer: &Answer) {
    if let Answer::Typed(text) = answer {
        add_new(app, clip, text.trim());
    }
}

/// Put a pattern at the end of the clip's list.
fn add_named(app: &mut App, clip: &ClipRef, name: &str) {
    app.document.add_clip_pattern(clip.scene, &clip.track, name);
}

/// Bksp on a pattern of the list: take it out of the list, where the document lets it go.
fn remove_pattern(app: &mut App, clip: &ClipRef, place: usize) {
    let removed = app
        .document
        .remove_clip_pattern(clip.scene, &clip.track, place);
    if let Err(refusal) = removed {
        app.refuse(refusal);
    }
}

/// Make a blank pattern of the clip's kind, named as typed, and put it at the end of the clip's list; a name taken is
/// refused.
fn add_new(app: &mut App, clip: &ClipRef, name: &str) {
    if name.is_empty() {
        return;
    }
    let new = NewClipPattern {
        name,
        steps: new_pattern_steps(app),
    };
    // Both changes are made under one key, and so are one undo step.
    let added = app
        .document
        .add_new_clip_pattern(clip.scene, &clip.track, &new);
    if let Err(problem) = added {
        app.refuse(&problem);
    }
}

#[cfg(test)]
mod tests;
