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
mod tests {
    use llamatron_model::objects::setlist::Setlist;
    use llamatron_model::schema::tables::file_format::{MORPH_STYLE_CHOICES, PATTERN_ORDERS};
    use llamatron_names::{spec, words};
    use llamatron_strings::marks;

    use super::*;
    use crate::keybindings::{FieldPage as FieldKeys, PromptDialog as PromptKeys};
    use crate::pages::field_page::FieldPage;
    use crate::testing::screen_reader::{
        move_cursor_to, move_down_to, move_right_to, press_until_tab, Screen,
    };
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;
    use crate::widgets::controls::from_above::{Above, FromAbove};

    /// A song of one track whose one scene plays the pattern tune.
    const ONE_CLIP_SET: &str =
        include_str!("../../../../../src/tracker/tests/data/one_clip_set.yml");

    fn clip_name(tracker: &Tracker) -> Option<String> {
        let song = tracker.app.document.song();
        let clip = song.scenes()[0].get_clip_slot(words::LEAD)?;
        clip.get_written(ClipSlotSetting::NAME)
            .and_then(Data::as_str)
            .map(str::to_string)
    }

    /// ENTER on the clip page's Name names the clip, and Bksp gives it back its pattern's name.
    #[test]
    fn enter_on_the_name_names_the_clip_and_bksp_gives_back_the_patterns() {
        let setlist = Setlist::read_text(ONE_CLIP_SET).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker.app.show_page(Box::new(FieldPage::new(ClipPage::new(
            0,
            words::LEAD.to_string(),
        ))));
        tracker.settle();
        assert!(
            tracker
                .screen_drawn()
                .map
                .place()
                .ends_with(labels::MSG_NAME_LABEL),
            "the cursor on Name"
        );
        tracker.press(first_key(&FieldKeys::ENTER));
        let shown = FromAbove {
            value: spec::TUNE,
            above: Above::Pattern,
        }
        .shown();
        for _ in shown.chars() {
            tracker.press(first_key(&PromptKeys::ERASE));
        }
        for character in words::HOOK.chars() {
            tracker.press(&character.to_string());
        }
        tracker.press(first_key(&PromptKeys::DONE));
        assert_eq!(clip_name(&tracker), Some(words::HOOK.to_string()));
        tracker.press(first_key(&FieldKeys::CLEAR));
        assert_eq!(clip_name(&tracker), None);
    }

    /// The key that opens a pattern opens the clip's first where the cursor is on a setting, not on a pattern.
    #[test]
    fn the_key_that_opens_a_pattern_opens_the_first_from_a_setting() {
        let mut tracker = clip_of_two_patterns();
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]));
        let pages = tracker.depth();
        tracker.press(first_key(&Keys::OPEN_PATTERN));
        tracker.settle();
        assert_eq!(tracker.depth(), pages + 1);
    }

    /// The key that opens a pattern opens the clip's first from the row of tabs too.
    #[test]
    fn the_key_that_opens_a_pattern_opens_the_first_from_the_row_of_tabs() {
        let mut tracker = clip_of_two_patterns();
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]));
        tracker.press(first_key(&FieldKeys::TO_TABS));
        let pages = tracker.depth();
        tracker.press(first_key(&Keys::OPEN_PATTERN));
        tracker.settle();
        assert_eq!(tracker.depth(), pages + 1);
    }

    /// The set of two tracks whose bass clip grabs from the lead, read from the tests' data.
    fn grab_into_a_circle() -> Tracker {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/grab_into_a_circle.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        Tracker::new(crate::document::Document::new(
            Setlist::read_text(&text).expect("the scenario's set is valid"),
            None,
        ))
    }

    /// Choosing a Grab track that would go round in a circle shows the Circular grab dialog naming the circle, and the
    /// grab is not written.
    #[test]
    fn a_grab_into_a_circle_is_refused_in_a_dialog_naming_it() {
        let mut tracker = grab_into_a_circle();
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]));
        assert!(move_right_to(&mut tracker, labels::MSG_GRAB_TRACK_LABEL));
        tracker.press(first_key(&FieldKeys::ENTER));
        assert!(move_cursor_to(
            &mut tracker,
            &[llamatron_names::scenario::BASS]
        ));
        tracker.press(first_key(&crate::keybindings::ChoiceDialog::CHOOSE));
        let screen = Screen::of(&tracker);
        let circle = [
            llamatron_names::scenario::LEAD,
            llamatron_names::scenario::BASS,
        ]
        .join(marks::MSG_CIRCLE_ARROW);
        let title = screen.dialog_title().unwrap_or_default();
        assert!(title.contains(errors::ERR_CIRCULAR_GRAB_TITLE), "{title}");
        assert!(
            screen.shows(&circle),
            "the circle shown: {:#?}",
            screen.lines()
        );
        let song = tracker.app.document.song();
        let lead = song.scenes()[0]
            .get_clip_slot(words::LEAD)
            .expect("the lead's clip");
        assert_eq!(lead.get_written(ClipSlotSetting::GRAB_TRACK), None);
    }

    /// The clip page of the lead's clip, playing tune then hook, the set also holding bridge and the drum pattern beat.
    fn clip_of_two_patterns() -> Tracker {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/clip_of_two_patterns.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker.app.show_page(Box::new(FieldPage::new(ClipPage::new(
            0,
            words::LEAD.to_string(),
        ))));
        tracker.settle();
        tracker
    }

    /// The patterns the clip's list holds, in order.
    fn clip_patterns(tracker: &Tracker) -> Vec<String> {
        tracker.app.document.song().scenes()[0]
            .get_clip_slot(words::LEAD)
            .expect("the clip")
            .get_pattern_names()
    }

    /// Bksp on a pattern of the list takes it out of the clip; the last one stays, the status line saying why.
    #[test]
    fn bksp_takes_a_pattern_out_and_keeps_the_last() {
        let mut tracker = clip_of_two_patterns();
        assert!(move_cursor_to(&mut tracker, &[words::HOOK]));
        tracker.press(first_key(&FieldKeys::CLEAR));
        assert_eq!(clip_patterns(&tracker), [spec::TUNE]);
        let first_pattern = [labels::MSG_PATTERNS_LABEL, spec::TUNE];
        assert!(move_cursor_to(&mut tracker, &first_pattern));
        tracker.press(first_key(&FieldKeys::CLEAR));
        assert_eq!(clip_patterns(&tracker), [spec::TUNE]);
        assert_eq!(
            Screen::of(&tracker).status(),
            errors::ERR_CLIP_NEEDS_A_PATTERN
        );
    }

    /// M picks a pattern up, Down carries it after the next, the cursor going with it, ENTER drops it, and one undo puts
    /// the list back.
    #[test]
    fn move_carries_a_pattern_down_the_list_in_one_undo() {
        let mut tracker = clip_of_two_patterns();
        assert!(move_cursor_to(
            &mut tracker,
            &[labels::MSG_PATTERNS_LABEL, spec::TUNE]
        ));
        tracker.press(first_key(&Keys::MOVE_PATTERN));
        tracker.press(llamatron_names::keys::DOWN);
        tracker.press(first_key(&Keys::DROP));
        assert_eq!(clip_patterns(&tracker), [words::HOOK, spec::TUNE]);
        let cursor = Screen::of(&tracker)
            .cursor_row()
            .unwrap_or_default()
            .to_string();
        assert!(
            cursor.contains(spec::TUNE),
            "the cursor goes with the pattern"
        );
        tracker.press(first_key(&crate::keybindings::Page::UNDO));
        assert_eq!(clip_patterns(&tracker), [spec::TUNE, words::HOOK]);
    }

    /// A asks whether to add an existing pattern or a new one: the existing ones offered are of the clip's kind, and a
    /// new one, named after the track, is made and added.
    #[test]
    fn a_adds_an_existing_pattern_of_the_clips_kind_or_a_new_one() {
        let mut tracker = clip_of_two_patterns();
        tracker.press(first_key(&Keys::ADD_PATTERN));
        tracker.press(first_key(&crate::keybindings::ChoiceDialog::CHOOSE));
        let screen = Screen::of(&tracker);
        assert!(
            screen.shows(file_format::SectionKind::BRIDGE) && !screen.shows(words::BEAT),
            "{:#?}",
            screen.lines()
        );
        for letter in file_format::SectionKind::BRIDGE.chars() {
            tracker.press(&letter.to_string());
        }
        tracker.press(first_key(&crate::keybindings::ChoiceDialog::CHOOSE));
        assert_eq!(
            clip_patterns(&tracker),
            [spec::TUNE, words::HOOK, file_format::SectionKind::BRIDGE]
        );
        tracker.press(first_key(&Keys::ADD_PATTERN));
        tracker.press(llamatron_names::keys::DOWN);
        tracker.press(first_key(&crate::keybindings::ChoiceDialog::CHOOSE));
        tracker.press(first_key(&PromptKeys::DONE));
        let added = clip_patterns(&tracker).last().cloned().expect("a pattern");
        assert!(added.starts_with(words::LEAD), "{added}");
        assert!(tracker
            .app
            .document
            .get_setlist()
            .get_pattern(&added)
            .is_some());
    }

    /// Adding a pattern given up with ESC leaves nothing waiting: a choice stepped after it changes its own field, and no
    /// pattern is added.
    #[test]
    fn esc_on_adding_a_pattern_leaves_the_next_edit_its_own() {
        let mut tracker = clip_of_two_patterns();
        let before = clip_patterns(&tracker);
        tracker.press(first_key(&Keys::ADD_PATTERN));
        tracker.press(first_key(&crate::keybindings::ChoiceDialog::CANCEL));
        assert!(move_cursor_to(
            &mut tracker,
            &[labels::MSG_PATTERN_ORDER_LABEL]
        ));
        tracker.press(first_key(&FieldKeys::MORE));
        let order = |tracker: &Tracker| {
            let clip = tracker.app.document.song().scenes()[0].get_clip_slot(words::LEAD)?;
            clip.get_pattern_order()
        };
        assert_eq!(order(&tracker).as_deref(), Some(PATTERN_ORDERS[1]));
        assert_eq!(clip_patterns(&tracker), before);
    }

    /// On the clip page, `[` and `]` step the Direction round its short cycle: back from the pattern's own way to the
    /// last direction, and on from there to the pattern's own way again.
    #[test]
    fn direction_steps_round_its_short_cycle() {
        use llamatron_model::schema::tables::file_format::DIRECTIONS;
        let mut tracker = clip_of_two_patterns();
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        let direction = |tracker: &Tracker| {
            let clip = tracker.app.document.song().scenes()[0].get_clip_slot(words::LEAD)?;
            clip.get_direction()
        };
        let last = DIRECTIONS.last().map(|last| last.to_string());
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]));
        assert_eq!(direction(&tracker), None, "the pattern's own way");
        tracker.press(first_key(&FieldKeys::LESS));
        assert_eq!(direction(&tracker), last);
        tracker.press(first_key(&FieldKeys::MORE));
        assert_eq!(direction(&tracker), None);
    }

    /// ENTER on Grab track with no other track to grab from says so in a dialog rather than an empty picker.
    #[test]
    fn grab_track_with_no_other_track_says_to_add_one() {
        let mut tracker = clip_of_two_patterns();
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        // Grab track stands in the column beside Direction's.
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_DIRECTION_LABEL]));
        assert!(move_right_to(&mut tracker, labels::MSG_GRAB_TRACK_LABEL));
        tracker.press(first_key(&FieldKeys::ENTER));
        let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
        assert!(title.contains(errors::ERR_NO_OTHER_TRACKS_TITLE), "{title}");
    }

    /// A clip of tune repeating four times, beside a pattern other.
    const REPEATING_CLIP_SET: &str = include_str!(
        "../../../../../src/tracker/tests/data/repeating_clip_and_another_pattern.yml"
    );

    /// On a repeating clip, ENTER on Morph to lists the set's other pattern, choosing it shows it and brings Morph
    /// direction, and `]` there steps the direction from its first to the next.
    #[test]
    fn morph_to_chooses_a_pattern_and_its_direction_steps() {
        let setlist = Setlist::read_text(REPEATING_CLIP_SET).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        let (morph_to, direction, other) = (
            labels::MSG_MORPH_TO_LABEL,
            labels::MSG_MORPH_DIRECTION_LABEL,
            "other",
        );
        assert!(move_cursor_to(&mut tracker, &[morph_to]));
        tracker.press(first_key(&FieldKeys::ENTER));
        assert_eq!(
            Screen::of(&tracker).dialog_title().as_deref(),
            Some(morph_to)
        );
        assert!(move_cursor_to(&mut tracker, &[other]));
        tracker.press(first_key(&crate::keybindings::ChoiceDialog::CHOOSE));
        // A field that opens a picker shows its mark after the choice.
        let shows = |tracker: &Tracker, label: &str, choice: &str| {
            let value = Screen::of(tracker).value_at_cursor(label);
            value.is_some_and(|shown| shown.starts_with(choice))
        };
        assert!(shows(&tracker, morph_to, other));
        assert!(move_cursor_to(&mut tracker, &[direction]));
        let [first, second, ..] = MORPH_STYLE_CHOICES else {
            panic!("the morph has directions to step through");
        };
        assert!(shows(&tracker, direction, first));
        tracker.press(first_key(&FieldKeys::MORE));
        assert!(shows(&tracker, direction, second));
    }

    /// On the clip page's Arp tab, ENTER on Offsets opens the offsets editor over the clip's own arpeggiator, titled by
    /// the clip, and `]` there raises the first step's offset on the clip.
    #[test]
    fn enter_on_a_built_in_arps_offsets_edits_the_clips_own_arpeggiator() {
        let mut tracker = clip_of_two_patterns();
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        let label = labels::MSG_OFFSETS_LABEL;
        // From the row of tabs, Right steps the tabs, past any that hold no field; Offsets may stand below the rows the
        // Arp tab's box shows.
        assert!(move_cursor_to(
            &mut tracker,
            &[labels::MSG_FOLLOW_ACTION_LABEL]
        ));
        tracker.press(first_key(&FieldKeys::TO_TABS));
        let arp_tab = llamatron_strings::plugin_texts::arp::MSG_TAB_LABEL;
        assert!(press_until_tab(
            &mut tracker,
            llamatron_names::keys::RIGHT,
            arp_tab
        ));
        assert!(move_down_to(&mut tracker, label));
        tracker.press(first_key(&FieldKeys::ENTER));
        let what = words::ARPEGGIATOR.to_uppercase();
        let shown = Screen::of(&tracker);
        let title = shown.lines().iter().find(|line| line.contains(&what));
        let title = title.expect("the editor's title shows");
        assert!(
            title.contains(&labels::MSG_CLIP_CAPTION_WORD.to_uppercase()),
            "{title}"
        );
        let first = |tracker: &Tracker| {
            let clip = tracker.app.document.song().scenes()[0].get_clip_slot(words::LEAD)?;
            let built_ins = clip.get_written(ClipSlotSetting::BUILT_IN)?;
            let offsets = built_ins.get(words::ARP)?.get(words::OFFSETS)?;
            offsets.as_list()?.first().cloned()
        };
        assert_eq!(first(&tracker), Some(Data::whole(0)));
        tracker.press(first_key(&crate::keybindings::OffsetsEditor::MORE));
        assert_eq!(first(&tracker), Some(Data::whole(1)));
    }

    /// The tracker on the clip page with the cursor on Lowest octave of the clip's own chord generator, on the Chords
    /// tab.
    fn on_the_clips_lowest_octave() -> Tracker {
        let mut tracker = clip_of_two_patterns();
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        assert!(move_cursor_to(
            &mut tracker,
            &[labels::MSG_FOLLOW_ACTION_LABEL]
        ));
        tracker.press(first_key(&FieldKeys::TO_TABS));
        let chords_tab = llamatron_strings::plugin_texts::chords::MSG_TAB_LABEL;
        assert!(press_until_tab(
            &mut tracker,
            llamatron_names::keys::RIGHT,
            chords_tab
        ));
        assert!(move_down_to(&mut tracker, labels::MSG_LOWEST_OCTAVE_LABEL));
        tracker
    }

    /// On the clip page's Chords tab, `]` steps Lowest octave of the clip's own chord generator up no further than its
    /// Highest octave.
    #[test]
    fn a_built_in_lowest_octave_steps_up_to_its_highest() {
        use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
        let mut tracker = on_the_clips_lowest_octave();
        let (lowest, highest) = (
            labels::MSG_LOWEST_OCTAVE_LABEL,
            labels::MSG_HIGHEST_OCTAVE_LABEL,
        );
        for _ in MIN_OCTAVE..=MAX_OCTAVE {
            tracker.press(first_key(&FieldKeys::MORE));
        }
        let stepped = Screen::of(&tracker).value_at_cursor(lowest);
        assert!(move_down_to(&mut tracker, highest));
        let top = Screen::of(&tracker).value_at_cursor(highest);
        assert!(stepped.is_some());
        assert_eq!(stepped, top);
    }

    /// On the clip page's Chords tab, ENTER on Lowest octave asks for the octave of the clip's own chord generator, and
    /// the octave typed is the field's value.
    #[test]
    fn enter_on_a_built_in_octave_asks_for_it() {
        let mut tracker = on_the_clips_lowest_octave();
        let label = labels::MSG_LOWEST_OCTAVE_LABEL;
        let value = |tracker: &Tracker| Screen::of(tracker).value_at_cursor(label);
        let before = value(&tracker).expect("the cursor is on Lowest octave");
        tracker.press(first_key(&FieldKeys::ENTER));
        assert_eq!(Screen::of(&tracker).dialog_title().as_deref(), Some(label));
        for _ in before.chars() {
            tracker.press(first_key(&PromptKeys::ERASE));
        }
        let typed = "4";
        tracker.press(typed);
        tracker.press(first_key(&PromptKeys::DONE));
        assert_eq!(value(&tracker).as_deref(), Some(typed));
    }

    /// In a song with no draws, PgDn turns onto the empty Reset Draws tab, which leaves the cursor on the row of tabs,
    /// and on past it to the Chords tab, the cursor back on a field in the box.
    #[test]
    fn pgdn_turns_past_an_empty_tab() {
        let mut tracker = clip_of_two_patterns();
        let page = ClipPage::new(0, words::LEAD.to_string());
        tracker.app.show_page(Box::new(FieldPage::new(page)));
        tracker.settle();
        let page_down = llamatron_names::keys::PAGEDOWN;
        assert!(move_cursor_to(
            &mut tracker,
            &[labels::MSG_FOLLOW_ACTION_LABEL]
        ));
        let empty_tab = labels::MSG_RESET_DRAWS_TAB;
        assert!(press_until_tab(&mut tracker, page_down, empty_tab));
        assert!(Screen::of(&tracker).offers(&FieldKeys::TAB_PAGES));
        let chords_tab = llamatron_strings::plugin_texts::chords::MSG_TAB_LABEL;
        tracker.press(page_down);
        let screen = Screen::of(&tracker);
        assert!(screen
            .chosen_tab()
            .is_some_and(|tab| tab.starts_with(chords_tab)));
        assert!(
            screen.cursor_row().is_some(),
            "the cursor is on a field of the Chords tab"
        );
    }
}
