// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's page: its name, its patterns with a + row, then its settings in tabs: its order and what it plays, its
//! velocity, its shapes, the draws it resets, a tab for each generator built into it and its other generators; then its
//! Listen button, and under them how long it plays.

use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::song::ClipSlot;
use llamatron_model::schema::tables::file_format::{
    ClipSlotSetting, PatternSetting, Section, TrackSetting,
};
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, labels, messages, named, names};

use crate::dialogs::{Answer, ChoiceDialog, PromptDialog};
use crate::history::Renames;
use crate::keybindings::{ClipPage as Keys, KeyClass};
use crate::kit::name_list::{
    carry, is_moving, listed_names, listed_place, not_moving, on_a_listed_name, pick_up, put_down,
    write_names,
};
use crate::kit::{Button, Column, Field, Layout, Moving, NameList, Owner, SettingsPage, Tab};
use crate::music::lengths::{problem_line, Lengths};
use crate::pages::arrange::arrange_page::new_pattern_steps;
use crate::pages::arrange::arrange_tabs::{self, built_in_kinds, built_in_on, tab_label_of};
use crate::pages::field_page::OwnOffer;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::listening::{self, is_listening, listen, stop_listening, ListenKey};
use crate::pages::pattern::open_clip_pattern;
use crate::presented::clip::{clip_of, patterns_of_the_clips_kind};
use crate::settings::sorted_names;
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::page::{clock, follow_name, Duration, Identity};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::panels::tab_box;

/// The clip page of a track's clip in a scene, by the scene's place and the track.
pub struct ClipPage {
    index: usize,
    track: String,
    moving: Moving,
}

impl ClipPage {
    /// The page of the clip on a track in the scene at an index.
    pub fn new(index: usize, track: String) -> ClipPage {
        ClipPage {
            index,
            track,
            moving: Moving::default(),
        }
    }

    /// Whether the clip is playing to be heard.
    fn is_playing(&self, app: &App) -> bool {
        is_listening(app, self.index, &self.track)
    }
}

/// The clip's patterns: ENTER opens one, Bksp takes it out of the list, and the last one stays, since a clip plays
/// something.
const PATTERNS: NameList = NameList {
    setting: ClipSlotSetting::PATTERNS,
    label: labels::MSG_PATTERNS_LABEL,
    add: ask_to_add,
    open: open_pattern,
    last_stays: Some(errors::ERR_CLIP_NEEDS_A_PATTERN),
};

impl SettingsPage for ClipPage {
    fn owner(&self) -> Owner {
        Owner::Clip(self.index, self.track.clone())
    }

    fn layout(&self, app: &App) -> Layout {
        let owner = self.owner();
        let Some(clip) = clip_of(app, &owner) else {
            return Layout::default();
        };
        let settings = Tab::Columns {
            label: labels::MSG_SETTINGS_TAB,
            columns: vec![order_column(clip), playing_column()],
        };
        let song = app.document.song();
        let mut tabs = vec![
            settings,
            Tab::Made(velocity_tab(app, &owner)),
            Tab::Made(arrange_tabs::shapes_tab(app, &clip.to_data())),
            Tab::Made(arrange_tabs::reset_draws_tab(song, &owner)),
        ];
        for kind in built_in_kinds() {
            tabs.extend(self.built_in_tab(app, kind).map(Tab::Made));
        }
        let crumbs = self.crumbs(app);
        tabs.push(Tab::Made(arrange_tabs::generators_tab(app, &owner, crumbs)));
        Layout {
            name: Some(Field::of(ClipSlotSetting::NAME)),
            list: Some(PATTERNS),
            tabs,
            buttons: vec![self.listen_button(app)],
        }
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let Some(clip) = clip_of(app, &self.owner()) else {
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

    fn own_keys(&self) -> &'static [OwnOffer<Self>] {
        OWN_KEYS
    }

    fn moving(&self) -> Option<&Moving> {
        Some(&self.moving)
    }
}

/// The clip page's own keys: in Move mode only the arrows carrying the pattern and the keys putting it down; otherwise
/// a key to add a pattern, `M` on a pattern to move it, a key to open a pattern, and the key that plays or stops the
/// clip.
static OWN_KEYS: &[OwnOffer<ClipPage>] = &[
    OwnOffer {
        binding: &Keys::CARRY,
        on: is_moving,
        act: carry,
    },
    OwnOffer {
        binding: &Keys::DROP,
        on: is_moving,
        act: put_down,
    },
    OwnOffer {
        binding: &Keys::ADD_PATTERN,
        on: not_moving,
        act: |page, app, _| ask_to_add(app, &page.owner()),
    },
    OwnOffer {
        binding: &Keys::MOVE_PATTERN,
        on: on_a_listed_name,
        act: pick_up,
    },
    OwnOffer {
        binding: &Keys::OPEN_PATTERN,
        on: not_moving,
        act: |page, app, pressed| open_pattern_under(app, &page.owner(), listed_place(pressed.row)),
    },
    OwnOffer {
        binding: &Keys::LISTEN,
        on: |page, app, row| not_moving(page, app, row) && !page.is_playing(app),
        act: |page, app, _| listen_or_stop(app, &page.owner()),
    },
    OwnOffer {
        binding: &Keys::STOP_LISTENING,
        on: |page, app, row| not_moving(page, app, row) && page.is_playing(app),
        act: |page, app, _| listen_or_stop(app, &page.owner()),
    },
];

/// The Order column: the order and direction the clip plays its patterns in, how often, its morph while it repeats,
/// and what follows it.
fn order_column(clip: &ClipSlot) -> Column {
    let mut fields = vec![
        Field::of(ClipSlotSetting::PATTERN_ORDER),
        Field::of(ClipSlotSetting::DIRECTION),
        Field::of(ClipSlotSetting::REPEAT),
        Field::of(ClipSlotSetting::LOOP),
    ];
    let repeats = clip.get_repeat() > 1;
    if repeats {
        fields.push(Field::of(ClipSlotSetting::MORPH_TO));
    }
    let morph_to = clip.get_written(ClipSlotSetting::MORPH_TO);
    if repeats && morph_to.is_some_and(|pattern| pattern.as_str().is_some()) {
        fields.push(Field::of(ClipSlotSetting::MORPH_STYLE));
    }
    fields.push(Field::of(ClipSlotSetting::FOLLOW_ACTION));
    Column {
        heading: Some(labels::MSG_ORDER_HEADING),
        fields,
    }
}

/// The Playing column: the scale the clip plays in, and the track it grabs notes from.
fn playing_column() -> Column {
    Column {
        heading: Some(labels::MSG_PLAYING_HEADING),
        fields: vec![
            Field::of(ClipSlotSetting::SCALE),
            Field::of(ClipSlotSetting::GRAB_TRACK),
        ],
    }
}

/// The Velocity tab, a ramp the clip does not set shown as its scene's.
fn velocity_tab(app: &App, owner: &Owner) -> tab_box::Tab {
    let Owner::Clip(index, _) = owner else {
        return tab_box::Tab::default();
    };
    let song = app.document.song();
    let scene = Owner::Scene(*index);
    let own = |name: &str| owner.written(song, name).and_then(Data::as_i64);
    let above = |name: &str| scene.written(song, name).and_then(Data::as_i64);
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
            holder: self.owner(),
            kind,
            opener_crumbs: self.crumbs(app),
        };
        let mut tab = arrange_tabs::built_in_tab(app, &home, kind)?;
        let song = app.document.song();
        let own = self.owner().written(song, ClipSlotSetting::BUILT_IN);
        let tracks = Owner::Track(self.track.clone()).written(song, TrackSetting::BUILT_IN);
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
    fn listen_button(&self, app: &App) -> Button {
        let key = if self.is_playing(app) {
            ListenKey::Stop
        } else {
            ListenKey::Listen
        };
        Button {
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

/// The crumbs of the page of a clip that owns settings.
fn crumbs_of(app: &App, owner: &Owner) -> Vec<String> {
    let Owner::Clip(index, track) = owner else {
        return Vec::new();
    };
    let scene = scene_name(app, *index);
    let crumb = named(
        labels::MSG_CLIP_CRUMB,
        &[
            (fill::SCENE, scene.as_str().into()),
            (fill::TRACK, track.as_str().into()),
        ],
    );
    vec![labels::Crumb::ARRANGE.to_string(), crumb]
}

impl Identity for ClipPage {
    fn follow_renames(&mut self, renames: &Renames) {
        follow_name(&mut self.track, Section::TRACKS, renames);
    }

    /// The clip is gone when its scene or its track is, or the cell no longer holds a clip.
    fn still_exists(&self, app: &App) -> bool {
        self.owner().exists(app.document.song())
    }

    fn name(&self) -> &'static str {
        "ClipPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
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
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, name.as_str().into()),
            ],
        ))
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
fn listen_or_stop(app: &mut App, owner: &Owner) {
    let Owner::Clip(index, track) = owner else {
        return;
    };
    if is_listening(app, *index, track) {
        stop_listening(app);
        return;
    }
    let clip = clip_of(app, owner);
    let name = clip.map(ClipSlot::display_name).unwrap_or_default();
    listen(app, *index, track, &name);
}

/// Open the pattern editor on one pattern of the clip's list, with this page's crumbs before the pattern's.
fn open_pattern(app: &mut App, owner: &Owner, place: usize) {
    let Owner::Clip(_, track) = owner else {
        return;
    };
    let names = listed_names(app, owner, ClipSlotSetting::PATTERNS);
    let Some(name) = names.get(place) else {
        return;
    };
    let crumbs = crumbs_of(app, owner);
    app.show_page(open_clip_pattern(name, crumbs, track));
}

/// Open the pattern under the cursor, or the clip's first where the cursor is on none.
fn open_pattern_under(app: &mut App, owner: &Owner, place: Option<usize>) {
    open_pattern(app, owner, place.unwrap_or(0));
}

/// The place of the Add Pattern picker's first choice, a pattern the set has; the second is a new one.
const ADD_EXISTING: usize = 0;

/// ENTER on the + row or `A`: whether to add a pattern the set has or a new one, to the end of the clip's list.
fn ask_to_add(app: &mut App, owner: &Owner) {
    let choices = labels::MSG_ADD_PATTERN_CHOICES.iter();
    let options = choices.map(|option| option.to_string()).collect();
    let mut dialog = ChoiceDialog::new(labels::MSG_ADD_PATTERN_TITLE, options, ADD_EXISTING);
    let owner = owner.clone();
    dialog.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
        add_kind_chosen(app, &owner, answer);
    }));
    app.show_dialog(Box::new(dialog));
}

/// Go on adding a pattern: ask which of the set's, or the new one's name.
fn add_kind_chosen(app: &mut App, owner: &Owner, answer: &Answer) {
    match answer {
        Answer::Chosen(place) if *place == ADD_EXISTING => ask_existing(app, owner),
        Answer::Chosen(_) => ask_new_name(app, owner),
        Answer::Typed(_) | Answer::Picked(_) => {}
    }
}

/// Ask which of the set's patterns of the clip's kind to add.
fn ask_existing(app: &mut App, owner: &Owner) {
    let names = sorted_names(&patterns_of_the_clips_kind(app, owner));
    let first = 0;
    let mut dialog = ChoiceDialog::new(labels::MSG_ADD_PATTERN_TITLE, names.clone(), first);
    let owner = owner.clone();
    dialog.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
        add_existing_chosen(app, &owner, answer, &names);
    }));
    app.show_dialog(Box::new(dialog));
}

/// Add the pattern chosen among the names offered.
fn add_existing_chosen(app: &mut App, owner: &Owner, answer: &Answer, names: &[String]) {
    let Answer::Chosen(place) = answer else {
        return;
    };
    if let Some(name) = names.get(*place) {
        add_named(app, owner, name);
    }
}

/// Ask the new pattern's name, suggesting one for the clip's track.
fn ask_new_name(app: &mut App, owner: &Owner) {
    let Owner::Clip(_, track) = owner else {
        return;
    };
    let suggested = app.document.new_name(Section::PATTERNS, track);
    let owner = owner.clone();
    let prompt = PromptDialog::new(messages::MSG_NEW_PATTERN_PROMPT, &suggested);
    let dialog = prompt.then(Box::new(move |app: &mut App, answer: &Answer| {
        add_new_typed(app, &owner, answer);
    }));
    app.show_dialog(Box::new(dialog));
}

/// Add a new pattern named as typed.
fn add_new_typed(app: &mut App, owner: &Owner, answer: &Answer) {
    if let Answer::Typed(text) = answer {
        add_new(app, owner, text.trim());
    }
}

/// Put a pattern at the end of the clip's list.
fn add_named(app: &mut App, owner: &Owner, name: &str) {
    let mut names = listed_names(app, owner, ClipSlotSetting::PATTERNS);
    names.push(name.to_string());
    write_names(app, owner, ClipSlotSetting::PATTERNS, &names);
}

/// Make a blank pattern of the clip's kind, named as typed, and put it at the end of the clip's list; a name taken is
/// refused.
fn add_new(app: &mut App, owner: &Owner, name: &str) {
    let Owner::Clip(_, track) = owner else {
        return;
    };
    if name.is_empty() {
        return;
    }
    let names = listed_names(app, owner, ClipSlotSetting::PATTERNS);
    let setlist = app.document.get_setlist();
    let first = names.first().and_then(|first| setlist.get_pattern(first));
    let Some(first) = first.cloned() else {
        return;
    };
    let steps = new_pattern_steps(app);
    let scale_length = first.get_written(PatternSetting::SCALE_LENGTH);
    let scale_length = scale_length.and_then(Data::as_i64);
    let added =
        app.document
            .add_blank_pattern(name, steps, Some(track), first.is_drum(), scale_length);
    if let Err(problem) = added {
        app.refuse(&problem);
        return;
    }
    app.document.continue_edit();
    add_named(app, owner, name);
}

#[cfg(test)]
mod tests;
