// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's page: its
//! name, its patterns with a + row, then its settings in tabs: its order and what it plays, its velocity, its shapes, the
//! draws it resets, a tab for each generator built into it and its other generators; then its Listen button, and under
//! them how long it plays.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{ClipSlot, Scene};
use llamatron_model::schema::tables::defaults::DEFAULT_FOLLOW_ACTION;
use llamatron_model::schema::tables::file_format::{
    ClipSlotSetting, PatternSetting, Section, SetlistSetting, TrackSetting, FOLLOW_ACTION_CHOICES,
    MORPH_STYLE_CHOICES, PATTERN_ORDERS,
};
use llamatron_model::schema::tables::limits::{
    MAX_CLIP_NAME_LENGTH, MAX_CLIP_REPEAT, MAX_NAME_LENGTH,
};
#[cfg(test)]
use llamatron_names::spec;
use llamatron_names::{file_format, fill, words};
use llamatron_strings::spoken::as_words;
use llamatron_strings::{errors, labels, legends, marks, messages, named, names};

use crate::dialogs::rename::{ask_song_name, SongRename};
use crate::dialogs::{Answer, ChoiceDialog, MessageDialog, PromptDialog};
use crate::forms::handlers::Change;
use crate::forms::nodes::{AtTheEnds, ChoiceField, Edit, Explained, Field, NumberField, Steps};
use crate::keybindings::{ClipPage as Keys, KeyClass};
use crate::music::lengths::Lengths;
use crate::pages::arrange::arrange_page::new_pattern_steps;
use crate::pages::arrange::arrange_page::ArrangePage;
use crate::pages::arrange::arrange_tabs::{
    self, built_in_kinds, built_in_on, tab_label_of, BUILT_IN_IDS,
};
use crate::pages::arrange::holder::Holder;
use crate::pages::field_page::{Form, Node, OwnKey, OwnOffer};
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::listening::is_listening;
use crate::pages::listening::listen;
use crate::pages::listening::listen_button;
use crate::pages::listening::stop_listening;
use crate::pages::listening::ListenKey;
use crate::pages::pattern::open_clip_pattern;
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::page::{clock, Duration, Identity};
use crate::ui::stepping::Step;
use crate::ui::text::Text;
use crate::ui::text::{cell_width, padded};
use crate::ui::themes::{self, Color};
use crate::widgets::controls::from_above::{Above, FromAbove};
use crate::widgets::panels::tab_box::{Tab, TabBox, TabColumn};

/// The fewest plays a clip morphs across, two.
const REPEATED: i64 = 2;

const NAME: usize = 0;
const PATTERN_ORDER: usize = 1;
const DIRECTION: usize = 2;
const REPEAT: usize = 3;
const LOOP: usize = 4;
const MORPH_TO: usize = 5;
const MORPH_STYLE: usize = 6;
const FOLLOW_ACTION: usize = 7;
const SCALE: usize = 8;
const GRAB_TRACK: usize = 9;
const LISTEN: usize = 10;
/// The pattern rows' ids, a row a pattern, then the + row's.
const FIRST_PATTERN: usize = 20;
const ADD_ROW: usize = 99;

/// The clip page of a track's clip in a scene, and what it is in the middle of: adding a pattern to the clip's list, or
/// carrying one of the list's patterns in Move mode.
pub struct ClipPage {
    pub clip: Clip,
    carrying: Option<Carrying>,
    cursor_wanted: std::cell::Cell<Option<usize>>,
}

/// A track's clip in a scene: the scene's place and the track.
#[derive(Clone)]
pub struct Clip {
    pub index: usize,
    pub track: String,
}

/// The pattern Move mode carries, by its place in the clip's list, and whether it has moved, so that every carry of one
/// move is one undo step.
#[derive(Clone, Copy)]
struct Carrying {
    place: usize,
    carried: bool,
}

impl ClipPage {
    /// The page of the clip on a track in the scene at an index.
    pub fn new(index: usize, track: String) -> ClipPage {
        ClipPage {
            clip: Clip { index, track },
            carrying: None,
            cursor_wanted: std::cell::Cell::new(None),
        }
    }

    /// Pick up the pattern at a place in the list, to carry it with the arrows.
    fn start_carrying(&mut self, app: &mut App, place: usize) {
        self.carrying = Some(Carrying {
            place,
            carried: false,
        });
        self.say_carrying(app);
    }

    /// Say which pattern Move mode carries.
    fn say_carrying(&self, app: &mut App) {
        let Some(carrying) = self.carrying else {
            return;
        };
        let Some(name) = self.clip.pattern_names(app).get(carrying.place).cloned() else {
            return;
        };
        let row = named(
            messages::MSG_MOVING_ROW,
            &[(fill::NAME, name.as_str().into())],
        );
        app.say(&named(
            messages::MSG_MOVING,
            &[(fill::WHAT, row.as_str().into())],
        ));
    }

    /// Carry the picked-up pattern one place up or down the list, every carry of one move making one undo step.
    fn carry(&mut self, app: &mut App, step: Step) {
        let Some(carrying) = self.carrying else {
            return;
        };
        let mut names = self.clip.pattern_names(app);
        let Some(to) = carrying
            .place
            .checked_add_signed(step.offset() as isize)
            .filter(|to| *to < names.len())
        else {
            return;
        };
        if carrying.carried {
            app.document.continue_edit();
        }
        names.swap(carrying.place, to);
        self.clip.write_patterns(app, &names);
        self.carrying = Some(Carrying {
            place: to,
            carried: true,
        });
        self.cursor_wanted.set(Some(FIRST_PATTERN + to));
        self.say_carrying(app);
    }
}

fn words(name: &str) -> String {
    as_words(name)
}

impl ClipPage {
    fn name_shown(clip: &ClipSlot) -> String {
        match clip
            .get_written(ClipSlotSetting::NAME)
            .and_then(Data::as_str)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
        {
            Some(name) if cell_width(&name) <= MAX_NAME_LENGTH as usize => name,
            Some(name) => {
                let cut: String = name.chars().take(MAX_NAME_LENGTH as usize - 1).collect();
                format!("{cut}{}", marks::MSG_NAME_CUT)
            }
            None => FromAbove {
                value: &clip.first_pattern_name(),
                above: Above::Pattern,
            }
            .shown(),
        }
    }

    fn pattern_rows(clip: &ClipSlot, at: &Clip, crumbs: &[String]) -> Vec<Field> {
        let mut rows = Vec::new();
        for (place, name) in clip.get_pattern_names().iter().enumerate() {
            rows.push(pattern_row(at, place, name, crumbs));
        }
        rows.push(
            Field::custom(ADD_ROW, "", marks::MSG_NEW_ROW)
                .with_enter(legends::What::ADD)
                .on_open(at.event(Clip::ask_to_add)),
        );
        rows
    }

    fn direction_text(app: &App, clip: &ClipSlot) -> String {
        if let Some(direction) = clip.get_direction() {
            return words(&direction);
        }
        if clip.get_pattern_names().len() > 1 {
            return marks::MSG_EACH_PATTERN_DIRECTION_SHOWN.to_string();
        }
        let direction = app
            .document
            .get_setlist()
            .get_pattern(&clip.first_pattern_name())
            .and_then(|pattern| pattern.get_direction())
            .unwrap_or_else(|| file_format::Direction::FORWARD.to_string());
        FromAbove {
            value: &words(&direction),
            above: Above::Pattern,
        }
        .shown()
    }

    fn settings_tab(&self, app: &App, clip: &ClipSlot) -> Tab {
        let setlist = app.document.get_setlist();
        let order = clip
            .get_pattern_order()
            .unwrap_or_else(|| PATTERN_ORDERS[0].to_string());
        let order_names: Vec<String> = PATTERN_ORDERS
            .iter()
            .map(|choice| named_in(labels::MSG_PATTERN_ORDER_NAMES, choice))
            .collect();
        let mut order_field = Field::choice(ChoiceField {
            id: PATTERN_ORDER,
            label: labels::MSG_PATTERN_ORDER_LABEL,
            choices: PATTERN_ORDERS
                .iter()
                .map(|choice| choice.to_string())
                .collect(),
            current: &order,
            shown: Some(named_in(labels::MSG_PATTERN_ORDER_NAMES, &order)),
        });
        let at = &self.clip;
        order_field = order_field
            .with_names(order_names)
            .on_change(at.change(Clip::change_order));
        let repeat = clip.get_repeat();
        let looping = clip.loops();
        let looped = self.clip.clone();
        let mut order_fields = vec![
            order_field,
            Field::custom(
                DIRECTION,
                labels::MSG_DIRECTION_LABEL,
                &Self::direction_text(app, clip),
            )
            .with_adjust()
            .with_enter(legends::What::CHOOSE)
            .with_clear(legends::MSG_FROM_PATTERN_WHAT)
            .asks(at.asked(Clip::direction_asked))
            .on_change(at.change(Clip::change_direction))
            .steps_through(at.steps(Clip::direction_steps))
            .on_clear(at.event(Clip::clear_direction)),
            Field::number(NumberField {
                id: REPEAT,
                label: labels::MSG_REPEAT_LABEL,
                number: Some(repeat),
                lowest: Some(1),
                highest: Some(MAX_CLIP_REPEAT),
                start: 1,
                ..NumberField::default()
            })
            .on_change(at.change(Clip::change_repeat)),
            Field::toggle(LOOP, labels::MSG_LOOP_LABEL, looping)
                .on_press(move |app| looped.switch_loop(app, looping)),
        ];
        if repeat > 1 {
            order_fields.extend(morph_fields(clip, at));
        }
        order_fields.push(follow_action_field(setlist, clip, at));
        let scale = match clip.get_scale_name() {
            Some(own) => own,
            None => {
                let scene_scale = self.clip.scene(app).and_then(Scene::get_scale_name);
                let scale = scene_scale
                    .or_else(|| app.document.song().get_scale_name())
                    .unwrap_or_else(|| messages::MSG_NO_SCALE.to_string());
                FromAbove {
                    value: &scale,
                    above: Above::Scene,
                }
                .shown()
            }
        };
        let grab = clip
            .get_written(ClipSlotSetting::GRAB_TRACK)
            .and_then(Data::as_str)
            .unwrap_or(marks::MSG_NONE_SHOWN);
        let playing = vec![
            Field::custom(SCALE, labels::MSG_SCALE_LABEL, &scale)
                .with_enter(legends::What::CHOOSE)
                .with_clear(legends::MSG_FROM_SCENE_WHAT)
                .asks(at.asked(Clip::scale_asked))
                .on_change(at.change(Clip::change_scale))
                .on_clear(at.event(Clip::clear_scale)),
            Field::custom(GRAB_TRACK, labels::MSG_GRAB_TRACK_LABEL, grab)
                .with_enter(legends::What::CHOOSE)
                .with_clear(marks::MSG_NONE_SHOWN)
                .asks_or_explains(at.explained(Clip::grab_asked))
                .on_change(at.change(Clip::change_grab))
                .on_clear(at.event(Clip::clear_grab)),
        ];
        Tab::new(
            labels::MSG_SETTINGS_TAB,
            vec![
                TabColumn::new(Some(labels::MSG_ORDER_HEADING), order_fields),
                TabColumn::new(Some(labels::MSG_PLAYING_HEADING), playing),
            ],
        )
    }

    /// A built-in generator's tab, saying so where the clip's own switched on overrides the track's.
    fn built_in_tab(&self, app: &App, clip: &ClipSlot, kind: &'static str) -> Option<Tab> {
        let place = built_in_kinds()
            .iter()
            .position(|each| *each == kind)
            .unwrap_or(0);
        let built_ins = clip.get_written(ClipSlotSetting::BUILT_IN);
        let home = GeneratorHome::BuiltIn {
            holder: self.clip.holder(),
            kind,
            opener_crumbs: self.crumbs(app),
        };
        let mut tab = arrange_tabs::built_in_tab(app, &home, kind, BUILT_IN_IDS * (place + 1))?;
        let clip_on = built_in_on(built_ins.and_then(|built_ins| built_ins.get(kind)));
        let track_on = app
            .document
            .song()
            .get_track(&self.clip.track)
            .and_then(|track| track.get_written(TrackSetting::BUILT_IN))
            .is_some_and(|built_ins| built_in_on(built_ins.get(kind)));
        if clip_on && track_on {
            let word = tab_label_of(kind).to_lowercase();
            tab.remarks = vec![named(
                messages::MSG_BUILT_IN_OVERRIDES_TRACKS,
                &[(fill::WORD, word.as_str().into())],
            )];
        }
        Some(tab)
    }
}

impl Identity for ClipPage {
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        crate::ui::page::follow_name(&mut self.clip.track, Section::TRACKS, renames);
    }

    /// The clip is gone when its scene or its track is, or the cell no longer holds a clip.
    fn still_exists(&self, app: &App) -> bool {
        let song = app.document.song();
        song.scenes()
            .get(self.clip.index)
            .is_some_and(|scene| scene.get_clip_slot(&self.clip.track).is_some())
    }

    fn name(&self) -> &'static str {
        "ClipPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        let scene = self.clip.scene_name(app);
        vec![
            labels::Crumb::ARRANGE.to_string(),
            named(
                labels::MSG_CLIP_CRUMB,
                &[
                    (fill::SCENE, scene.as_str().into()),
                    (fill::TRACK, self.clip.track.as_str().into()),
                ],
            ),
        ]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let scene = self.clip.scene_name(app);
        let name = named(
            labels::MSG_CLIP_CAPTION_NAME,
            &[
                (fill::SCENE, scene.as_str().into()),
                (fill::TRACK, self.clip.track.as_str().into()),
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
        Duration::Seconds(
            Lengths::of(app.document.get_setlist(), app.document.song())
                .clip_seconds(self.clip.index, &self.clip.track),
        )
    }
}

/// Store a clip's new name, typed on its page.
fn store_clip_name(app: &mut App, index: usize, track: &str, new: &str) {
    let value = Some(Data::text(new));
    arrange_tabs::write_in_song(app, |song| {
        song.set_clip_written(index, track, ClipSlotSetting::NAME, value);
    });
}

impl Form for ClipPage {
    /// ENTER on the Name field and F2 ask for the clip's own name, up to a clip's longer limit; clips may share names.
    fn rename(&self, app: &mut App) -> Option<()> {
        let name = self
            .clip
            .clip_slot(app)
            .map(Self::name_shown)
            .unwrap_or_default();
        let index = self.clip.index;
        let track = self.clip.track.clone();
        let rename = SongRename {
            prompt: messages::MSG_RENAME_CLIP_PROMPT,
            name: &name,
            most: MAX_CLIP_NAME_LENGTH as usize,
            taken: Vec::new(),
            store: Box::new(move |app: &mut App, new: &str| {
                store_clip_name(app, index, &track, new);
            }),
        };
        ask_song_name(app, rename);
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let Some(clip) = self.clip.clip_slot(app) else {
            return Vec::new();
        };
        let scene = self.clip.scene(app);
        let data = clip.to_data();
        let own = |name: &str| clip.get_written(name).and_then(Data::as_i64);
        let above =
            |name: &str| scene.and_then(|scene| scene.get_written(name).and_then(Data::as_i64));
        let mut tabs = vec![
            self.settings_tab(app, clip),
            arrange_tabs::velocity_tab(&own, &above),
            arrange_tabs::shapes_tab(app, &data),
            arrange_tabs::reset_draws_tab(app.document.song(), &self.clip.holder()),
        ];
        for kind in built_in_kinds() {
            tabs.extend(self.built_in_tab(app, clip, kind));
        }
        tabs.push(arrange_tabs::generators_tab(
            app,
            &self.clip.holder(),
            self.crumbs(app),
        ));
        let mut nodes = vec![Node::Field(Box::new(
            Field::name(NAME, &Self::name_shown(clip))
                .with_clear(legends::MSG_FROM_PATTERN_WHAT)
                .on_clear(self.clip.event(Clip::clear_name)),
        ))];
        nodes.extend(
            Self::pattern_rows(clip, &self.clip, &self.crumbs(app))
                .into_iter()
                .map(|row| Node::Field(Box::new(row))),
        );
        nodes.push(Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs,
        }));
        let key = if is_listening(app, self.clip.index, &self.clip.track) {
            ListenKey::Stop
        } else {
            ListenKey::Listen
        };
        let listen = listen_button(LISTEN, key).on_press(self.clip.event(Clip::listen_or_stop));
        nodes.push(Node::Field(Box::new(listen)));
        nodes
    }

    fn store(&self, app: &mut App, setting: &str, value: Option<Data>) -> bool {
        self.clip.write(app, setting, value);
        true
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let Some(clip) = self.clip.clip_slot(app) else {
            return Vec::new();
        };
        let lengths = Lengths::of(app.document.get_setlist(), app.document.song());
        let length = clock(lengths.clip_seconds(self.clip.index, &self.clip.track));
        let scene_length = clock(lengths.scene_seconds(self.clip.index));
        let mut lines = vec![Text::styled(
            &named(
                messages::MSG_CLIP_LENGTH_NOTE,
                &[
                    (fill::LENGTH, length.as_str().into()),
                    (fill::SCENE, scene_length.as_str().into()),
                ],
            ),
            Style::DIM,
        )];
        if clip.loops() {
            lines.push(Text::styled(messages::MSG_LOOP_NOTE, Style::DIM));
        } else if clip.get_repeat() == 1 {
            lines.push(Text::styled(messages::MSG_MORPH_HINT_NOTE, Style::DIM));
        }
        let grabs = clip
            .get_written(ClipSlotSetting::GRAB_TRACK)
            .is_some_and(|value| !value.is_null());
        if grabs {
            let setlist = app.document.get_setlist();
            let any = clip
                .get_pattern_names()
                .iter()
                .any(|name| setlist.get_pattern(name).is_some_and(has_grab_steps));
            if !any {
                lines.push(Text::styled(messages::MSG_GRAB_HINT_NOTE, Style::DIM));
            }
        }
        lines.extend(crate::music::lengths::problem_line(
            &lengths,
            self.clip.index,
            width,
        ));
        lines
    }

    fn ends_a_list(&self, field: &Field) -> bool {
        field.id == ADD_ROW
    }

    fn carrying(&self) -> bool {
        self.carrying.is_some()
    }

    fn cursor_wanted(&self) -> Option<usize> {
        self.cursor_wanted.take()
    }

    fn offers(&self) -> &'static [OwnOffer<Self>] {
        OWN_KEYS
    }
}

/// The clip page's own keys: in Move mode only the arrows carrying the pattern and the keys dropping it; otherwise a key
/// to add a pattern, `M` on a pattern to move it, a key to open a pattern, and the key that plays or stops the clip.
static OWN_KEYS: &[OwnOffer<ClipPage>] = &[
    OwnOffer {
        binding: &Keys::CARRY,
        on: |page, _, _| page.carrying.is_some(),
        act: |page, app, pressed| page.carry(app, pressed.item.step_of(pressed.key)),
    },
    OwnOffer {
        binding: &Keys::DROP,
        on: |page, _, _| page.carrying.is_some(),
        act: |page, _, _| page.carrying = None,
    },
    OwnOffer {
        binding: &Keys::ADD_PATTERN,
        on: ClipPage::not_carrying,
        act: |page, app, _| page.clip.ask_to_add(app),
    },
    OwnOffer {
        binding: &Keys::MOVE_PATTERN,
        on: |page, app, row| page.not_carrying(app, row) && pattern_place(row).is_some(),
        act: ClipPage::move_pattern,
    },
    OwnOffer {
        binding: &Keys::OPEN_PATTERN,
        on: ClipPage::not_carrying,
        act: ClipPage::open_pattern,
    },
    OwnOffer {
        binding: &Keys::LISTEN,
        on: |page, app, row| page.not_carrying(app, row) && !page.is_playing(app),
        act: |page, app, _| page.clip.listen_or_stop(app),
    },
    OwnOffer {
        binding: &Keys::STOP_LISTENING,
        on: |page, app, row| page.not_carrying(app, row) && page.is_playing(app),
        act: |page, app, _| page.clip.listen_or_stop(app),
    },
];

/// The place among the clip's patterns of the row under the cursor, where it is one of them.
fn pattern_place(row: Option<&Field>) -> Option<usize> {
    let row = row?;
    (FIRST_PATTERN..ADD_ROW)
        .contains(&row.id)
        .then(|| row.id - FIRST_PATTERN)
}

impl ClipPage {
    /// Whether no pattern is being carried in Move mode.
    fn not_carrying(&self, _app: &App, _row: Option<&Field>) -> bool {
        self.carrying.is_none()
    }

    /// Whether the clip is playing to be heard.
    fn is_playing(&self, app: &App) -> bool {
        is_listening(app, self.clip.index, &self.clip.track)
    }

    /// `M`: the pattern under the cursor picked up to move.
    fn move_pattern(&mut self, app: &mut App, pressed: &OwnKey<'_>) {
        if let Some(place) = pattern_place(pressed.row) {
            self.start_carrying(app, place);
        }
    }

    /// The pattern under the cursor opened, or the clip's first where the cursor is on none.
    fn open_pattern(&mut self, app: &mut App, pressed: &OwnKey<'_>) {
        let place = pattern_place(pressed.row).unwrap_or(0);
        let crumbs = self.crumbs(app);
        self.clip.open_pattern(app, place, crumbs);
    }
}

/// One line for each name and description, the descriptions lined up, for a picker's choices.
fn lined_up(rows: &[(String, String)]) -> Vec<String> {
    let widest = rows
        .iter()
        .map(|(name, _)| cell_width(name))
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|(name, description)| {
            let padded = padded(name, widest);
            named(
                marks::MSG_COLUMN_LINE,
                &[
                    (fill::NAME, padded.as_str().into()),
                    (fill::DESCRIPTION, description.as_str().into()),
                ],
            )
            .trim_end()
            .to_string()
        })
        .collect()
}

/// A repeating clip's morph: the pattern it morphs to, and, where it has one, how.
fn morph_fields(clip: &ClipSlot, at: &Clip) -> Vec<Field> {
    let mut fields = Vec::new();
    let target = clip
        .get_written(ClipSlotSetting::MORPH_TO)
        .and_then(Data::as_str);
    fields.push(
        Field::custom(
            MORPH_TO,
            labels::MSG_MORPH_TO_LABEL,
            target.unwrap_or(marks::MSG_NONE_SHOWN),
        )
        .with_enter(legends::What::CHOOSE)
        .with_clear(marks::MSG_NONE_SHOWN)
        .asks_or_explains(at.explained(Clip::morph_asked))
        .on_change(at.change(Clip::change_morph))
        .on_clear(at.event(Clip::clear_morph)),
    );
    if target.is_some() {
        let style = clip
            .get_written(ClipSlotSetting::MORPH_STYLE)
            .and_then(Data::as_str)
            .unwrap_or(words::LEFT);
        fields.push(
            Field::choice(ChoiceField {
                id: MORPH_STYLE,
                label: labels::MSG_MORPH_DIRECTION_LABEL,
                choices: MORPH_STYLE_CHOICES
                    .iter()
                    .map(|choice| choice.to_string())
                    .collect(),
                current: style,
                shown: None,
            })
            .on_change(at.change(Clip::change_morph_style)),
        );
    }
    fields
}

/// The clip's follow action, from the set's default where the clip has none of its own, each choice shown by its name.
fn follow_action_field(setlist: &Setlist, clip: &ClipSlot, at: &Clip) -> Field {
    let written_action = clip
        .get_written(ClipSlotSetting::FOLLOW_ACTION)
        .and_then(Data::as_str);
    let action = written_action
        .or_else(|| {
            setlist
                .get_written(SetlistSetting::DEFAULT_FOLLOW_ACTION)
                .and_then(Data::as_str)
        })
        .unwrap_or(DEFAULT_FOLLOW_ACTION)
        .to_string();
    let action_name = named_in(labels::MSG_FOLLOW_ACTION_NAMES, &action);
    let shown = if written_action.is_none() {
        FromAbove {
            value: &action_name,
            above: Above::Set,
        }
        .shown()
    } else {
        action_name
    };
    let mut action_field = Field::choice(ChoiceField {
        id: FOLLOW_ACTION,
        label: labels::MSG_FOLLOW_ACTION_LABEL,
        choices: FOLLOW_ACTION_CHOICES
            .iter()
            .map(|choice| choice.to_string())
            .collect(),
        current: &action,
        shown: Some(shown),
    });
    action_field = action_field.with_names(
        FOLLOW_ACTION_CHOICES
            .iter()
            .map(|choice| named_in(labels::MSG_FOLLOW_ACTION_NAMES, choice))
            .collect(),
    );
    let held = at.clone();
    action_field.on_change(move |app, change| {
        held.change_choice(app, ClipSlotSetting::FOLLOW_ACTION, change);
    })
}

/// The picker of the way the clip plays its pattern, or the pattern's own way, opening on the current one.
fn play_direction_asked(current: &str) -> Edit {
    use llamatron_model::schema::tables::file_format::DIRECTIONS;
    let mut rows = vec![(
        labels::MSG_PATTERN_DIRECTION_OPTION.to_string(),
        legends::MSG_PATTERN_DIRECTION_WHAT.to_string(),
    )];
    rows.extend(DIRECTIONS.iter().map(|direction| {
        (
            words(direction),
            named_in(labels::MSG_DIRECTION_NAMES, direction),
        )
    }));
    let mut choices = vec![arrange_tabs::FROM_ABOVE.to_string()];
    choices.extend(DIRECTIONS.iter().map(|direction| direction.to_string()));
    Edit::choice_on(
        messages::MSG_PLAY_DIRECTION_TITLE,
        lined_up(&rows),
        choices,
        current,
    )
}

/// Whether a pattern has a step whose Grab row is on.
fn has_grab_steps(pattern: &llamatron_model::objects::pattern::Pattern) -> bool {
    pattern
        .row(file_format::Row::GRAB)
        .is_some_and(|steps| steps.iter().any(|step| step.is_true()))
}

impl Clip {
    /// The clip's patterns, in its list's order.
    fn pattern_names(&self, app: &App) -> Vec<String> {
        self.clip_slot(app)
            .map(ClipSlot::get_pattern_names)
            .unwrap_or_default()
    }

    /// Store the clip's list of patterns.
    fn write_patterns(&self, app: &mut App, names: &[String]) {
        let list = Data::List(names.iter().map(|name| Data::text(name)).collect());
        self.write(app, ClipSlotSetting::PATTERNS, Some(list));
    }

    /// The set's patterns that can share the clip's list: drum patterns for a clip of drums, and the others for one of
    /// notes.
    fn same_kind_patterns(&self, app: &App) -> Vec<String> {
        let setlist = app.document.get_setlist();
        let drum = self
            .pattern_names(app)
            .first()
            .and_then(|name| setlist.get_pattern(name))
            .is_some_and(|pattern| pattern.is_drum());
        setlist
            .items(Section::PATTERNS)
            .iter()
            .filter(|(name, _)| {
                setlist
                    .get_pattern(name)
                    .is_some_and(|pattern| pattern.is_drum() == drum)
            })
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Put a pattern at the end of the clip's list.
    fn add_named(&self, app: &mut App, name: &str) {
        let mut names = self.pattern_names(app);
        names.push(name.to_string());
        self.write_patterns(app, &names);
    }

    /// Make a blank pattern of the clip's kind, named as typed, and put it at the end of the clip's list; a name taken is
    /// refused.
    fn add_new(&self, app: &mut App, name: &str) {
        if name.is_empty() {
            return;
        }
        let setlist = app.document.get_setlist();
        let Some(first) = self
            .pattern_names(app)
            .first()
            .and_then(|first| setlist.get_pattern(first))
            .cloned()
        else {
            return;
        };
        let steps = new_pattern_steps(app);
        let scale_length = first
            .get_written(PatternSetting::SCALE_LENGTH)
            .and_then(Data::as_i64);
        if let Err(problem) = app.document.add_blank_pattern(
            name,
            steps,
            Some(&self.track),
            first.is_drum(),
            scale_length,
        ) {
            app.refuse(&problem);
            return;
        }
        app.document.continue_edit();
        self.add_named(app, name);
    }

    /// Take a pattern out of the clip's list, which deletes no pattern; the last one stays, since a clip plays something.
    fn remove_pattern(&self, app: &mut App, place: usize) {
        let mut names = self.pattern_names(app);
        if names.len() <= 1 {
            app.refuse(errors::ERR_CLIP_NEEDS_A_PATTERN);
            return;
        }
        names.remove(place);
        self.write_patterns(app, &names);
    }

    /// Listen to the clip, again and again, or stop it while it plays on its own.
    fn listen_or_stop(&self, app: &mut App) {
        if is_listening(app, self.index, &self.track) {
            stop_listening(app);
            return;
        }
        let name = self
            .clip_slot(app)
            .map(|clip| clip.display_name())
            .unwrap_or_default();
        listen(app, self.index, &self.track, &name);
    }

    /// What holds the clip's settings: the clip of its scene's track.
    fn holder(&self) -> Holder {
        Holder::Clip(self.index, self.track.clone())
    }

    /// Write one of the clip's settings, or take it out of the file with None.
    fn write(&self, app: &mut App, setting: &str, value: Option<Data>) {
        arrange_tabs::write_in_song(app, |song| {
            song.set_clip_written(self.index, &self.track, setting, value);
        });
    }

    /// Store how many times the clip repeats, at least once, 1 left out of the file; a clip that no longer repeats
    /// loses its morph.
    fn write_repeat(&self, app: &mut App, repeat: i64) {
        let repeat = repeat.max(1);
        self.write(
            app,
            ClipSlotSetting::REPEAT,
            (repeat != 1).then_some(Data::whole(repeat)),
        );
        if repeat < REPEATED {
            self.write(app, ClipSlotSetting::MORPH_TO, None);
            self.write(app, ClipSlotSetting::MORPH_STYLE, None);
        }
    }

    /// The picker of the track the clip grabs from, among the song's other tracks; with no other track there is nothing
    /// to grab from, which a dialog says rather than an empty picker.
    fn grab_asked(&self, app: &App) -> Result<Edit, Explained> {
        let current = self.written_name(app, ClipSlotSetting::GRAB_TRACK);
        let names: Vec<String> = app
            .document
            .song()
            .track_names()
            .into_iter()
            .filter(|name| *name != self.track)
            .map(str::to_string)
            .collect();
        let tracks = crate::settings::sorted_names(&names);
        if tracks.is_empty() {
            return Err(Explained {
                title: errors::ERR_NO_OTHER_TRACKS_TITLE,
                line: errors::ERR_ADD_ANOTHER_TRACK,
            });
        }
        Ok(arrange_tabs::name_or_above_asked(
            labels::MSG_GRAB_TRACK_LABEL,
            marks::MSG_NONE_SHOWN,
            tracks,
            current.as_deref(),
        ))
    }

    /// The picker of the pattern the clip morphs to, among the set's patterns of its kind outside its own list, or none;
    /// with no such pattern there is nothing to morph to, which a dialog says rather than an empty picker.
    fn morph_asked(&self, app: &App) -> Result<Edit, Explained> {
        let current = self.written_name(app, ClipSlotSetting::MORPH_TO);
        let own = self.pattern_names(app);
        let others: Vec<String> = self
            .same_kind_patterns(app)
            .into_iter()
            .filter(|name| !own.contains(name))
            .collect();
        let patterns = crate::settings::sorted_names(&others);
        if patterns.is_empty() {
            return Err(Explained {
                title: errors::ERR_NO_OTHER_PATTERNS_TITLE,
                line: errors::ERR_ADD_ANOTHER_PATTERN,
            });
        }
        Ok(arrange_tabs::name_or_above_asked(
            labels::MSG_MORPH_TO_LABEL,
            marks::MSG_NONE_SHOWN,
            patterns,
            current.as_deref(),
        ))
    }

    /// A name the clip has written for a setting, such as the track it grabs from.
    fn written_name(&self, app: &App, setting: &str) -> Option<String> {
        let clip = self.clip_slot(app)?;
        clip.get_written(setting)
            .and_then(Data::as_str)
            .map(str::to_string)
    }

    /// Store the track chosen to grab from, or none; a grab that would go round in a circle is refused, in a dialog
    /// naming the circle.
    fn choose_grab_track(&self, app: &mut App, chosen: &str) {
        if chosen.is_empty() {
            self.write(app, ClipSlotSetting::GRAB_TRACK, None);
            return;
        }
        let circle = ArrangePage::grab_circle(app, self.index, &self.track, chosen);
        let Some(circle) = circle else {
            self.write(app, ClipSlotSetting::GRAB_TRACK, Some(Data::text(chosen)));
            return;
        };
        let shown = circle.join(marks::MSG_CIRCLE_ARROW);
        let lines = vec![
            named(
                errors::ERR_GRAB_CIRCLE,
                &[
                    (fill::TRACK, chosen.into()),
                    (fill::CIRCLE, shown.as_str().into()),
                ],
            ),
            errors::ERR_REMOVE_OTHER_GRAB.to_string(),
        ];
        let dialog = MessageDialog::new(errors::ERR_CIRCULAR_GRAB_TITLE, lines);
        app.show_dialog(Box::new(dialog));
    }

    fn scene<'a>(&self, app: &'a App) -> Option<&'a Scene> {
        app.document.song().scenes().get(self.index)
    }

    fn clip_slot<'a>(&self, app: &'a App) -> Option<&'a ClipSlot> {
        self.scene(app)
            .and_then(|scene| scene.get_clip_slot(&self.track))
    }

    fn scene_name(&self, app: &App) -> String {
        self.scene(app)
            .and_then(Scene::get_name)
            .unwrap_or_else(|| {
                named(
                    names::MSG_NEW_SCENE_NAME,
                    &[(fill::NUMBER, (self.index + 1).into())],
                )
            })
    }

    /// Open the pattern editor on one pattern of the clip's list, with this page's crumbs before the pattern's.
    fn open_pattern(&self, app: &mut App, place: usize, crumbs: Vec<String>) {
        let Some(clip) = self.clip_slot(app) else {
            return;
        };
        let Some(name) = clip.get_pattern_names().get(place).cloned() else {
            return;
        };
        app.show_page(open_clip_pattern(&name, crumbs, &self.track));
    }
}

/// What each of the clip page's fields does with its events, on the clip it shows.
impl Clip {
    /// The place of the Add Pattern picker's first choice, a pattern the set has; the second is a new one.
    const ADD_EXISTING: usize = 0;

    /// ENTER on the + row or `A`: whether to add a pattern the set has or a new one, to the end of the clip's list.
    pub(crate) fn ask_to_add(&self, app: &mut App) {
        let options = labels::MSG_ADD_PATTERN_CHOICES
            .iter()
            .map(|option| option.to_string())
            .collect();
        let mut dialog =
            ChoiceDialog::new(labels::MSG_ADD_PATTERN_TITLE, options, Self::ADD_EXISTING);
        let clip = self.clone();
        dialog.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
            clip.add_kind_chosen(app, answer);
        }));
        app.show_dialog(Box::new(dialog));
    }

    /// Go on adding a pattern: ask which of the set's, or the new one's name.
    fn add_kind_chosen(&self, app: &mut App, answer: &Answer) {
        let Answer::Chosen(place) = answer else {
            return;
        };
        if *place == Self::ADD_EXISTING {
            self.ask_existing(app);
        } else {
            self.ask_new_name(app);
        }
    }

    /// Ask which of the set's patterns of the clip's kind to add.
    fn ask_existing(&self, app: &mut App) {
        let names = crate::settings::sorted_names(&self.same_kind_patterns(app));
        let first = 0;
        let mut dialog = ChoiceDialog::new(labels::MSG_ADD_PATTERN_TITLE, names.clone(), first);
        let clip = self.clone();
        dialog.then = Some(Box::new(move |app: &mut App, answer: &Answer| {
            clip.add_existing_chosen(app, answer, &names);
        }));
        app.show_dialog(Box::new(dialog));
    }

    /// Add the pattern chosen among the names offered.
    fn add_existing_chosen(&self, app: &mut App, answer: &Answer, names: &[String]) {
        if let Answer::Chosen(place) = answer {
            if let Some(name) = names.get(*place) {
                self.add_named(app, name);
            }
        }
    }

    /// Ask the new pattern's name, suggesting one for the clip's track.
    fn ask_new_name(&self, app: &mut App) {
        let suggested = app.document.new_name(Section::PATTERNS, &self.track);
        let clip = self.clone();
        let dialog = PromptDialog::new(messages::MSG_NEW_PATTERN_PROMPT, &suggested).then(
            Box::new(move |app: &mut App, answer: &Answer| clip.add_new_typed(app, answer)),
        );
        app.show_dialog(Box::new(dialog));
    }

    /// Add a new pattern named as typed.
    fn add_new_typed(&self, app: &mut App, answer: &Answer) {
        if let Answer::Typed(text) = answer {
            self.add_new(app, text.trim());
        }
    }

    /// Pattern Order chosen, the first, the default, left out of the file.
    fn change_order(&self, app: &mut App, change: &Change) {
        if let Change::Chosen(chosen) = change {
            let value = (chosen != PATTERN_ORDERS[0]).then(|| Data::text(chosen));
            self.write(app, ClipSlotSetting::PATTERN_ORDER, value);
        }
    }

    /// ENTER on Direction: a picker of the directions, the pattern's first.
    fn direction_asked(&self, app: &App) -> Edit {
        let current = self
            .clip_slot(app)
            .and_then(ClipSlot::get_direction)
            .unwrap_or_default();
        play_direction_asked(&current)
    }

    /// Direction chosen, or stepped round its short cycle from the pattern's.
    fn change_direction(&self, app: &mut App, change: &Change) {
        if let Change::Chosen(chosen) = change {
            let value = arrange_tabs::chosen_name(chosen);
            self.write(app, ClipSlotSetting::DIRECTION, value);
        }
    }

    /// The directions `[` and `]` step through, the picker's, going round their short cycle.
    fn direction_steps(&self, app: &App) -> Steps {
        let Edit::AskChoice {
            current, choices, ..
        } = self.direction_asked(app)
        else {
            return Steps::from(Vec::new(), "");
        };
        Steps {
            choices,
            current,
            ends: AtTheEnds::GoRound,
        }
    }

    /// Repeat typed or stepped.
    fn change_repeat(&self, app: &mut App, change: &Change) {
        if let Change::Number(repeat) = change {
            self.write_repeat(app, *repeat);
        }
    }

    /// Loop switched, written only while on.
    fn switch_loop(&self, app: &mut App, looping: bool) {
        let value = (!looping).then_some(Data::Bool(true));
        self.write(app, ClipSlotSetting::LOOP, value);
    }

    /// Morph to chosen; none chosen takes the morph away with its direction.
    fn change_morph(&self, app: &mut App, change: &Change) {
        let Change::Chosen(chosen) = change else {
            return;
        };
        if chosen.is_empty() {
            self.clear_morph(app);
            return;
        }
        self.write(app, ClipSlotSetting::MORPH_TO, Some(Data::text(chosen)));
    }

    /// The morph taken away, with its direction.
    fn clear_morph(&self, app: &mut App) {
        self.write(app, ClipSlotSetting::MORPH_TO, None);
        self.write(app, ClipSlotSetting::MORPH_STYLE, None);
    }

    /// The morph's direction chosen, the first, the default, left out of the file.
    fn change_morph_style(&self, app: &mut App, change: &Change) {
        if let Change::Chosen(chosen) = change {
            let is_default = MORPH_STYLE_CHOICES.first() == Some(&chosen.as_str());
            let value = (!is_default).then(|| Data::text(chosen));
            self.write(app, ClipSlotSetting::MORPH_STYLE, value);
        }
    }

    /// A choice written as it is.
    fn change_choice(&self, app: &mut App, setting: &'static str, change: &Change) {
        if let Change::Chosen(chosen) = change {
            self.write(app, setting, Some(Data::text(chosen)));
        }
    }

    /// ENTER on Scale: a picker of the set's scales, the scene's first.
    fn scale_asked(&self, app: &App) -> Edit {
        let scales = arrange_tabs::scale_names(app);
        let current = self.written_name(app, ClipSlotSetting::SCALE);
        arrange_tabs::name_or_above_asked(
            messages::MSG_CLIP_SCALE_TITLE,
            labels::MSG_SCENE_OPTION,
            scales,
            current.as_deref(),
        )
    }

    /// Scale chosen, the scene's taking it out.
    fn change_scale(&self, app: &mut App, change: &Change) {
        if let Change::Chosen(chosen) = change {
            self.write(
                app,
                ClipSlotSetting::SCALE,
                arrange_tabs::chosen_name(chosen),
            );
        }
    }

    /// Grab Track chosen.
    fn change_grab(&self, app: &mut App, change: &Change) {
        if let Change::Chosen(chosen) = change {
            self.choose_grab_track(app, chosen);
        }
    }
}

/// The clip's methods as handlers of its fields' events, each holding the clip.
impl Clip {
    /// A handler of a change, doing what one of the clip's methods does with it.
    fn change(&self, act: fn(&Clip, &mut App, &Change)) -> impl Fn(&mut App, &Change) + 'static {
        let clip = self.clone();
        move |app, change| act(&clip, app, change)
    }

    /// The choices one of the clip's fields steps through, worked out by one of its methods, holding the clip.
    fn steps(&self, of: fn(&Clip, &App) -> Steps) -> impl Fn(&App) -> Steps + 'static {
        let clip = self.clone();
        move |app| of(&clip, app)
    }

    /// A handler of an event that gives no value, doing what one of the clip's methods does.
    fn event(&self, act: fn(&Clip, &mut App)) -> impl Fn(&mut App) + 'static {
        let clip = self.clone();
        move |app| act(&clip, app)
    }

    /// One of the clip's pickers as what a field's ENTER asks for, holding the clip.
    fn asked(&self, picker: fn(&Clip, &App) -> Edit) -> impl Fn(&App) -> Edit + 'static {
        let clip = self.clone();
        move |app| picker(&clip, app)
    }

    /// One of the clip's pickers that may have nothing to offer, as what a field's ENTER asks for, holding the clip.
    fn explained(
        &self,
        picker: fn(&Clip, &App) -> Result<Edit, Explained>,
    ) -> impl Fn(&App) -> Result<Edit, Explained> + 'static {
        let clip = self.clone();
        move |app| picker(&clip, app)
    }

    /// Bksp on the Name: the clip's own name taken out, its pattern's shown again.
    fn clear_name(&self, app: &mut App) {
        self.write(app, ClipSlotSetting::NAME, None);
    }

    fn clear_direction(&self, app: &mut App) {
        self.write(app, ClipSlotSetting::DIRECTION, None);
    }

    fn clear_scale(&self, app: &mut App) {
        self.write(app, ClipSlotSetting::SCALE, None);
    }

    fn clear_grab(&self, app: &mut App) {
        self.write(app, ClipSlotSetting::GRAB_TRACK, None);
    }
}

/// One pattern of the clip's list: ENTER opens it in the pattern editor, Bksp takes it out of the list.
fn pattern_row(at: &Clip, place: usize, name: &str, crumbs: &[String]) -> Field {
    let label = if place == 0 {
        labels::MSG_PATTERNS_LABEL
    } else {
        ""
    };
    let opened = at.clone();
    let removed = at.clone();
    let crumbs = crumbs.to_vec();
    Field::custom(FIRST_PATTERN + place, label, name)
        .with_enter(legends::What::EDIT)
        .with_clear(legends::What::REMOVE)
        .on_open(move |app| opened.open_pattern(app, place, crumbs.clone()))
        .on_clear(move |app| removed.remove_pattern(app, place))
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::keybindings::{FieldPage as FieldKeys, PromptDialog as PromptKeys};
    use crate::pages::field_page::FieldPage;
    use crate::testing::screen_reader::{
        move_cursor_to, move_down_to, move_right_to, press_until_tab, Screen,
    };
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;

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
        let pages = tracker.depth();
        let chosen = Change::Chosen(file_format::Row::BASS.to_string());
        page.clip.change_grab(&mut tracker.app, &chosen);
        tracker.settle();
        assert_eq!(tracker.depth(), pages + 1);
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
