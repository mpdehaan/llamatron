// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The File/Global page in two tabs: File, the set's own
//! settings, General and Defaults side by side, and Global, the settings of the config file for every set; its buttons
//! New, Open, Save and Save As; and under them where the set's file is, where the current song exports, and where the
//! config file is.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::defaults;
use llamatron_model::schema::tables::file_format::{
    SetlistSetting, FOLLOW_ACTION_CHOICES, OCTAVE_LABEL_CHOICES, STEP_SIZE_CHOICES,
    VISUALIZER_NAMES,
};
use llamatron_model::schema::tables::limits::{MAX_OCTAVE, MIN_OCTAVE};
use llamatron_names::characters;
use llamatron_names::fill;
use llamatron_names::words;
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::forms::handlers::Change;
use crate::forms::nodes::{ChoiceField, Edit, Field, NumberField};
use crate::keybindings::{FilePage as Keys, KeyClass};
use crate::pages::field_page::{Form, Node};
use crate::pages::set::notes_page::NotesPage;
use crate::settings::{
    bool_of, choice_of, hidden_visualizers, mode_name, named_in, octave_labels, shown_octave,
    text_of, whole_of,
};
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::everywhere::shown_path;
use crate::ui::page::Identity;
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::panels::tab_box::{Tab, TabBox, TabColumn};

/// The fields, by id.
const TITLE: usize = 0;
const AUTHOR: usize = 1;
const DESCRIPTION: usize = 2;
const NOTES: usize = 3;
const FOLLOW: usize = 4;
const PROTECTED: usize = 5;
const DRUM_OCTAVE: usize = 6;
const OCTAVE: usize = 7;
const OCTAVE_LABELS: usize = 8;
const STEP_SIZE: usize = 9;
const VISUALIZER: usize = 10;
const HIDDEN: usize = 11;
const NEW: usize = 12;
const OPEN: usize = 13;
const SAVE: usize = 14;
const SAVE_AS: usize = 15;
const TRACK_INSTRUMENT_DEFAULT: usize = 16;

pub struct FilePage;

/// Write one setting of the set, or take it out of the file with None.
fn write_setting(app: &mut App, setting: &'static str, value: Option<Data>) {
    app.document
        .change_set(|setlist| setlist.set_written(setting, value));
}

/// A text typed, trimmed, an empty one taking the setting out.
fn change_text(app: &mut App, setting: &'static str, change: &Change) {
    if let Change::Typed(text) = change {
        let text = text.trim();
        write_setting(app, setting, (!text.is_empty()).then(|| Data::text(text)));
    }
}

/// A choice chosen, written as it is.
fn change_choice(app: &mut App, setting: &'static str, change: &Change) {
    if let Change::Chosen(chosen) = change {
        write_setting(app, setting, Some(Data::text(chosen)));
    }
}

/// A default octave and the value it has where the set names none.
#[derive(Clone, Copy)]
struct OctaveSetting {
    setting: &'static str,
    default: i64,
}

impl OctaveSetting {
    /// The default octave as a number in the set's octave labels, stepped within the octaves and never typed.
    fn field(self, setlist: &Setlist, id: usize, label: &str) -> Field {
        let shown = |octave| shown_octave(setlist, octave);
        let held = whole_of(setlist, self.setting, self.default);
        Field::number(NumberField {
            id,
            label,
            number: Some(shown(held)),
            lowest: Some(shown(MIN_OCTAVE)),
            highest: Some(shown(MAX_OCTAVE)),
            start: shown(self.default),
            shown: None,
        })
        .steps_only()
        .on_change(move |app, change| change_default_octave(app, self, change))
    }
}

/// A default octave stepped, as the set's octave labels show it.
fn change_default_octave(app: &mut App, octave: OctaveSetting, change: &Change) {
    let Change::Number(shown) = change else {
        return;
    };
    let stepped = shown - shown_octave(app.document.get_setlist(), 0);
    write_setting(app, octave.setting, Some(Data::whole(stepped)));
}

/// The set's visualizer chosen, (none) taking it out.
fn change_visualizer(app: &mut App, change: &Change) {
    let Change::Chosen(chosen) = change else {
        return;
    };
    let value = (chosen != marks::MSG_NONE_SHOWN).then(|| Data::text(chosen));
    let visualizer = llamatron_model::objects::song::sensible_visualizer(value);
    write_setting(app, SetlistSetting::VISUALIZER, visualizer);
}

/// The instrument a new track gets, chosen, written to the config file's settings.
fn change_track_instrument_default(app: &mut App, change: &Change) {
    let Change::Chosen(chosen) = change else {
        return;
    };
    let Some(chosen) = crate::preferences::TrackInstrumentDefault::of_word(chosen) else {
        return;
    };
    if let Err(problem) = app.preferences.set_track_instrument_default(chosen) {
        app.refuse(&problem);
    }
}

/// ENTER on the Notes: the notes opened to edit.
fn open_notes(app: &mut App) {
    let editing = true;
    let page = NotesPage::new(app, editing);
    app.show_page(Box::new(page));
    app.say(messages::MSG_EDITING);
}

/// The Save button: the set saved, and the config file with it, since it holds the Global tab's settings.
fn save_with_config(app: &mut App) {
    crate::ui::everywhere::save(app, None);
    save_config(app);
}

/// The Save As button: the set saved under a name asked for, and the config file with it.
fn save_as_with_config(app: &mut App) {
    crate::ui::everywhere::save_as(app, None);
    save_config(app);
}

/// The picker of the modes the visualizer key leaves out, in a list where each can be on or off.
fn hidden_visualizers_asked(app: &App) -> Edit {
    let names: Vec<String> = VISUALIZER_NAMES
        .iter()
        .map(|name| mode_name(name))
        .collect();
    Edit::AskMany {
        title: labels::MSG_HIDE_VISUALIZERS_LABEL.to_string(),
        options: strings(VISUALIZER_NAMES),
        names,
        picked: hidden_visualizers(app.document.get_setlist()),
    }
}

/// The modes the visualizer key leaves out, picked together, none leaving the setting out of the file.
fn change_hidden_visualizers(app: &mut App, change: &Change) {
    let Change::Picked(picked) = change else {
        return;
    };
    let names = picked.iter().map(|name| Data::text(name)).collect();
    let value = (!picked.is_empty()).then_some(Data::List(names));
    app.document.change_set(|setlist| {
        setlist.set_written(SetlistSetting::HIDDEN_VISUALIZERS, value);
    });
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// Where the set's exports go, as the File page says it: beside the set, named for it and its current song, or that the
/// set is saved first.
fn exports_note(document: &crate::document::Document) -> String {
    let Some(path) = document.get_path() else {
        return marks::MSG_EXPORTS_AFTER_SAVING.to_string();
    };
    let directory = path
        .parent()
        .map(|parent| shown_path(&parent.to_string_lossy()))
        .filter(|parent| !parent.is_empty())
        .unwrap_or_else(|| words::THIS_FOLDER.to_string());
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default();
    let prefix = format!("{directory}/{stem}_{}", document.get_current_song_name());
    named(
        marks::MSG_EXPORTS_BESIDE,
        &[(fill::PREFIX, prefix.as_str().into())],
    )
}

impl FilePage {
    /// The File tab's General column: what the set is, and how it shows.
    fn general_fields(&self, app: &App) -> Vec<Field> {
        let mut fields = self.settings_fields(app);
        let defaults = self.notes_and_octaves_fields(app);
        // Octave labels say how the set's notes show, so they stand with the set's other ways of showing.
        fields.extend(
            defaults
                .into_iter()
                .filter(|field| field.id == OCTAVE_LABELS),
        );
        fields.extend(self.visualizer_fields(app));
        fields
    }

    /// The File tab's Defaults column: what a new clip, note or step takes unless it sets its own.
    fn defaults_fields(&self, app: &App) -> Vec<Field> {
        let mut fields: Vec<Field> = self.settings_fields_of(app, &[FOLLOW]);
        fields.extend(
            self.notes_and_octaves_fields(app)
                .into_iter()
                .filter(|field| field.id != OCTAVE_LABELS),
        );
        fields
    }

    /// The set's own settings of some ids.
    fn settings_fields_of(&self, app: &App, ids: &[usize]) -> Vec<Field> {
        self.all_settings_fields(app)
            .into_iter()
            .filter(|field| ids.contains(&field.id))
            .collect()
    }

    /// The settings of what the set is, without the follow action, which is a default.
    fn settings_fields(&self, app: &App) -> Vec<Field> {
        self.all_settings_fields(app)
            .into_iter()
            .filter(|field| field.id != FOLLOW)
            .collect()
    }

    /// The Global tab's fields: the config file's settings.
    fn global_fields(&self, app: &App) -> Vec<Field> {
        use crate::preferences::TrackInstrumentDefault;
        // FluidSynth is offered only where it is installed.
        let offered: Vec<TrackInstrumentDefault> = TrackInstrumentDefault::ALL
            .into_iter()
            .filter(|choice| {
                *choice != TrackInstrumentDefault::FluidSynth || app.fluidsynth_installed
            })
            .collect();
        let words: Vec<String> = offered
            .iter()
            .map(|choice| choice.word().to_string())
            .collect();
        let current = app
            .preferences
            .track_instrument_default(app.fluidsynth_installed)
            .word();
        let mut field = Field::choice(ChoiceField {
            id: TRACK_INSTRUMENT_DEFAULT,
            label: labels::MSG_TRACK_INSTRUMENT_DEFAULT_LABEL,
            choices: words.clone(),
            current,
            shown: Some(named_in(
                labels::MSG_TRACK_INSTRUMENT_DEFAULT_NAMES,
                current,
            )),
        });
        field = field.with_names(
            words
                .iter()
                .map(|word| named_in(labels::MSG_TRACK_INSTRUMENT_DEFAULT_NAMES, word))
                .collect(),
        );
        vec![field.on_change(change_track_instrument_default)]
    }

    fn all_settings_fields(&self, app: &App) -> Vec<Field> {
        let setlist = app.document.get_setlist();
        let follow = choice_of(
            setlist,
            SetlistSetting::DEFAULT_FOLLOW_ACTION,
            defaults::DEFAULT_FOLLOW_ACTION,
        );
        let mut follow_field = Field::choice(ChoiceField {
            id: FOLLOW,
            label: labels::MSG_DEFAULT_FOLLOW_ACTION_LABEL,
            choices: strings(FOLLOW_ACTION_CHOICES),
            current: &follow,
            shown: Some(named_in(labels::MSG_FOLLOW_ACTION_NAMES, &follow)),
        });
        follow_field = follow_field.with_names(
            FOLLOW_ACTION_CHOICES
                .iter()
                .map(|choice| named_in(labels::MSG_FOLLOW_ACTION_NAMES, choice))
                .collect(),
        );
        follow_field = follow_field.on_change(|app, change| {
            change_choice(app, SetlistSetting::DEFAULT_FOLLOW_ACTION, change);
        });
        let protected = bool_of(
            setlist,
            SetlistSetting::PROTECTED,
            defaults::DEFAULT_PROTECTED,
        );
        let turned = Some(Data::Bool(!protected));
        let notes = text_of(setlist, SetlistSetting::NOTES);
        let first = notes
            .split(characters::NEWLINE)
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        vec![
            Field::text(
                TITLE,
                labels::MSG_TITLE_LABEL,
                &text_of(setlist, SetlistSetting::TITLE),
                "",
            )
            .on_change(|app, change| change_text(app, SetlistSetting::TITLE, change)),
            Field::text(
                AUTHOR,
                labels::MSG_AUTHOR_LABEL,
                &text_of(setlist, SetlistSetting::AUTHOR),
                "",
            )
            .on_change(|app, change| change_text(app, SetlistSetting::AUTHOR, change)),
            Field::text(
                DESCRIPTION,
                labels::MSG_DESCRIPTION_LABEL,
                &text_of(setlist, SetlistSetting::DESCRIPTION),
                "",
            )
            .on_change(|app, change| change_text(app, SetlistSetting::DESCRIPTION, change)),
            Field::custom(
                NOTES,
                labels::MSG_NOTES_LABEL,
                if first.is_empty() {
                    marks::MSG_NONE_SHOWN
                } else {
                    &first
                },
            )
            .with_enter(legends::What::EDIT)
            .on_open(open_notes),
            follow_field,
            Field::toggle(PROTECTED, labels::MSG_PROTECTED_LABEL, protected)
                .on_press(move |app| write_setting(app, SetlistSetting::PROTECTED, turned.clone())),
        ]
    }

    fn notes_and_octaves_fields(&self, app: &App) -> Vec<Field> {
        let setlist = app.document.get_setlist();
        let labels_now = octave_labels(setlist);
        let mut octave_labels_field = Field::choice(ChoiceField {
            id: OCTAVE_LABELS,
            label: labels::MSG_OCTAVE_LABELS_LABEL,
            choices: strings(OCTAVE_LABEL_CHOICES),
            current: &labels_now,
            shown: Some(named_in(labels::MSG_OCTAVE_LABEL_NAMES, &labels_now)),
        });
        octave_labels_field = octave_labels_field.with_names(
            OCTAVE_LABEL_CHOICES
                .iter()
                .map(|choice| named_in(labels::MSG_OCTAVE_LABEL_NAMES, choice))
                .collect(),
        );
        octave_labels_field = octave_labels_field
            .on_change(|app, change| change_choice(app, SetlistSetting::OCTAVE_LABELS, change));
        let drum_octave = OctaveSetting {
            setting: SetlistSetting::DEFAULT_DRUM_OCTAVE,
            default: defaults::DEFAULT_DRUM_OCTAVE,
        };
        let melodic_octave = OctaveSetting {
            setting: SetlistSetting::DEFAULT_OCTAVE,
            default: defaults::DEFAULT_OCTAVE,
        };
        let step_size = choice_of(
            setlist,
            SetlistSetting::STEP_SIZE,
            defaults::DEFAULT_STEP_SIZE,
        );
        vec![
            drum_octave.field(setlist, DRUM_OCTAVE, labels::MSG_DEFAULT_DRUM_OCTAVE_LABEL),
            melodic_octave.field(setlist, OCTAVE, labels::MSG_DEFAULT_OCTAVE_LABEL),
            octave_labels_field,
            Field::choice(ChoiceField {
                id: STEP_SIZE,
                label: labels::MSG_STEP_SIZE_LABEL,
                choices: strings(STEP_SIZE_CHOICES),
                current: &step_size,
                ..ChoiceField::default()
            })
            .on_change(|app, change| change_choice(app, SetlistSetting::STEP_SIZE, change)),
        ]
    }

    fn visualizer_fields(&self, app: &App) -> Vec<Field> {
        let setlist = app.document.get_setlist();
        let current = setlist
            .get_written(SetlistSetting::VISUALIZER)
            .and_then(|value| value.as_str())
            .map(str::to_string);
        let first = marks::MSG_NONE_SHOWN;
        let mut choices = vec![first.to_string()];
        choices.extend(strings(VISUALIZER_NAMES));
        let mut names = vec![first.to_string()];
        names.extend(VISUALIZER_NAMES.iter().map(|name| mode_name(name)));
        let shown = current.as_deref().map_or(first.to_string(), mode_name);
        let mut visualizer = Field::choice(ChoiceField {
            id: VISUALIZER,
            label: labels::MSG_VISUALIZER_LABEL,
            choices,
            current: current.as_deref().unwrap_or(first),
            shown: Some(shown),
        });
        visualizer = visualizer.with_names(names).on_change(change_visualizer);
        let hidden = hidden_visualizers(setlist);
        let hidden_shown = if hidden.is_empty() {
            marks::MSG_NONE_SHOWN.to_string()
        } else {
            hidden
                .iter()
                .map(|name| mode_name(name))
                .collect::<Vec<_>>()
                .join(messages::MSG_LIST_JOIN)
        };
        vec![
            visualizer,
            Field::custom(HIDDEN, labels::MSG_HIDE_VISUALIZERS_LABEL, &hidden_shown)
                .with_enter(legends::What::CHOOSE)
                .asks(hidden_visualizers_asked)
                .on_change(change_hidden_visualizers),
        ]
    }

    fn buttons(&self) -> Vec<Field> {
        vec![
            Field::button(NEW, labels::MSG_NEW_SET_BUTTON, "", legends::MSG_NEW_WHAT)
                .on_press(App::new_set),
            Field::button(
                OPEN,
                labels::PageName::OPEN,
                Keys::OPEN_SET.name,
                Keys::OPEN_SET.what,
            )
            .on_press(App::open_set),
            Field::button(
                SAVE,
                labels::PageName::SAVE,
                Keys::SAVE.name,
                Keys::SAVE.what,
            )
            .on_press(save_with_config),
            Field::button(
                SAVE_AS,
                labels::MSG_SAVE_AS_BUTTON,
                "",
                legends::MSG_SAVE_AS_WHAT,
            )
            .on_press(save_as_with_config),
        ]
    }
}

/// Write the config file, refusing with why where it cannot be written.
fn save_config(app: &mut App) {
    if let Err(problem) = app.preferences.save() {
        app.refuse(&problem);
    }
}

impl Identity for FilePage {
    fn name(&self) -> &'static str {
        "FilePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::FILE.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SET_FILE)
    }
}

impl Form for FilePage {
    fn form(&self, app: &App) -> Vec<Node> {
        let tabs = vec![
            Tab::new(
                labels::MSG_FILE_TAB,
                vec![
                    TabColumn::new(Some(labels::MSG_GENERAL_HEADING), self.general_fields(app)),
                    TabColumn::new(
                        Some(labels::MSG_DEFAULTS_HEADING),
                        self.defaults_fields(app),
                    ),
                ],
            ),
            Tab::new(
                labels::MSG_GLOBAL_TAB,
                vec![TabColumn::new(None, self.global_fields(app))],
            ),
        ];
        let mut nodes = vec![Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs,
        })];
        nodes.extend(
            self.buttons()
                .into_iter()
                .map(|field| Node::Field(Box::new(field))),
        );
        nodes
    }

    fn remarks(&self, app: &App, _width: usize) -> Vec<Text> {
        let document = &app.document;
        let path = document
            .get_path()
            .map_or(marks::MSG_NOT_SAVED_YET.to_string(), |path| {
                shown_path(&path.to_string_lossy())
            });
        let exports = exports_note(document);
        let config = crate::preferences::Preferences::config_path()
            .map_or(String::new(), |path| shown_path(&path.to_string_lossy()));
        vec![
            Text::styled(
                &named(
                    messages::MSG_FILE_NOTE,
                    &[(fill::PATH, path.as_str().into())],
                ),
                Style::DIM,
            ),
            Text::styled(
                &named(
                    messages::MSG_EXPORTS_NOTE,
                    &[(fill::WHERE, exports.as_str().into())],
                ),
                Style::DIM,
            ),
            Text::styled(
                &named(
                    messages::MSG_CONFIG_NOTE,
                    &[(fill::PATH, config.as_str().into())],
                ),
                Style::DIM,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::TrackInstrumentDefault;

    fn new_set() -> App {
        let unconfigured = crate::track_instrument::new_track_instrument(
            TrackInstrumentDefault::FluidSynth,
            false,
            false,
            None,
        );
        let drums = crate::track_instrument::new_track_instrument(
            TrackInstrumentDefault::FluidSynth,
            true,
            false,
            None,
        );
        App::new(crate::document::Document::new_set(unconfigured, drums).expect("a new set"))
    }

    /// Track Inst. Default offers FluidSynth only where it is installed, starts on BuiltIn where it is not, and takes
    /// the choice made in its picker.
    #[test]
    fn track_inst_default_offers_fluidsynth_only_where_installed() {
        use crate::keybindings::{ChoiceDialog as PickerKeys, FieldPage as FieldKeys};
        use crate::pages::field_page::FieldPage;
        use crate::testing::screen_reader::{move_cursor_to, press_until_shown, Screen};
        use crate::ui::keys::first_key;
        use llamatron_names::keys;
        let shown = |choice: TrackInstrumentDefault| {
            named_in(labels::MSG_TRACK_INSTRUMENT_DEFAULT_NAMES, choice.word())
        };
        let mut tracker = crate::ui::app::Tracker::new(new_set().document);
        tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
        tracker.settle();
        let label = labels::MSG_TRACK_INSTRUMENT_DEFAULT_LABEL;
        tracker.press(first_key(&FieldKeys::INTO_TAB));
        assert!(press_until_shown(&mut tracker, keys::PAGEDOWN, label));
        let built_in = shown(TrackInstrumentDefault::BuiltIn);
        assert!(move_cursor_to(&mut tracker, &[label, &built_in]));
        tracker.press(first_key(&FieldKeys::ENTER));
        let fluidsynth = shown(TrackInstrumentDefault::FluidSynth);
        let external = shown(TrackInstrumentDefault::ExternalMidi);
        let picker = Screen::of(&tracker);
        assert!(picker.shows(&external) && !picker.shows(&fluidsynth));
        tracker.press(first_key(&PickerKeys::CANCEL));
        tracker.app.fluidsynth_installed = true;
        assert!(move_cursor_to(&mut tracker, &[label]));
        tracker.press(first_key(&FieldKeys::ENTER));
        assert!(Screen::of(&tracker).shows(&fluidsynth));
        assert!(move_cursor_to(&mut tracker, &[&external]));
        tracker.press(first_key(&PickerKeys::CHOOSE));
        assert_eq!(
            tracker.app.preferences.track_instrument_default(true),
            TrackInstrumentDefault::ExternalMidi
        );
    }

    /// The Default octave steps with `[` and `]` and stops at the highest octave; it is never typed, so ENTER is not
    /// offered on it.
    #[test]
    fn default_octave_steps_to_the_highest_octave_and_stops() {
        use crate::keybindings::FieldPage as FieldKeys;
        use crate::pages::field_page::FieldPage;
        use crate::testing::screen_reader::{move_cursor_to, move_right_to, Screen};
        use crate::ui::keys::first_key;
        let mut tracker = crate::ui::app::Tracker::new(new_set().document);
        tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
        tracker.settle();
        let label = labels::MSG_DEFAULT_OCTAVE_LABEL;
        // Octave stands in the Defaults column, beside the General column's field on its line.
        assert!(move_cursor_to(&mut tracker, &[label]));
        assert!(move_right_to(&mut tracker, label));
        assert!(!Screen::of(&tracker).offers(&FieldKeys::ENTER));
        for _ in MIN_OCTAVE..=MAX_OCTAVE {
            tracker.press(first_key(&FieldKeys::MORE));
        }
        let setlist = tracker.app.document.get_setlist();
        let written = setlist.get_written(SetlistSetting::DEFAULT_OCTAVE);
        assert_eq!(written.and_then(Data::as_i64), Some(MAX_OCTAVE));
    }

    /// Hide visualizers picks the modes the visualizer key leaves out together, and picking none leaves the setting out
    /// of the file.
    #[test]
    fn hide_visualizers_picks_modes_together_and_none_leaves_the_setting_out() {
        use crate::keybindings::{FieldPage as FieldKeys, PickManyDialog as PickKeys};
        use crate::pages::field_page::FieldPage;
        use crate::testing::screen_reader::{move_cursor_to, Screen};
        use crate::ui::keys::first_key;
        let mut tracker = crate::ui::app::Tracker::new(new_set().document);
        tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
        tracker.settle();
        let label = labels::MSG_HIDE_VISUALIZERS_LABEL;
        let hidden_mode = VISUALIZER_NAMES[1];
        let shown_mode = mode_name(hidden_mode);
        let flip_the_mode = |tracker: &mut crate::ui::app::Tracker| {
            assert!(move_cursor_to(tracker, &[label]));
            tracker.press(first_key(&FieldKeys::ENTER));
            assert_eq!(Screen::of(tracker).dialog_title().as_deref(), Some(label));
            assert!(move_cursor_to(tracker, &[&shown_mode]));
            tracker.press(first_key(&PickKeys::FLIP));
            tracker.press(first_key(&PickKeys::DONE));
        };
        flip_the_mode(&mut tracker);
        let hidden = hidden_visualizers(tracker.app.document.get_setlist());
        assert_eq!(hidden, vec![hidden_mode.to_string()]);
        assert!(Screen::of(&tracker)
            .value_at_cursor(label)
            .is_some_and(|shown| shown.starts_with(&shown_mode)));
        flip_the_mode(&mut tracker);
        let setlist = tracker.app.document.get_setlist();
        assert!(setlist
            .get_written(SetlistSetting::HIDDEN_VISUALIZERS)
            .is_none());
    }

    /// The New button asks first where the set has unsaved changes, and on YES starts a new set in its place.
    #[test]
    fn new_asks_about_unsaved_changes_then_starts_a_new_set() {
        use crate::keybindings::{ConfirmDialog as ConfirmKeys, FieldPage as FieldKeys};
        use crate::pages::field_page::FieldPage;
        use crate::testing::screen_reader::{move_cursor_to, Screen};
        use crate::ui::keys::first_key;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/clip_of_two_patterns.yml");
        let mut document =
            crate::document::Document::open(&path).expect("the scenario's set opens");
        document.change_set(|setlist| {
            setlist.set_written(SetlistSetting::TITLE, Some(Data::text(words::CHANGED)));
        });
        let mut tracker = crate::ui::app::Tracker::new(document);
        tracker.app.show_page(Box::new(FieldPage::new(FilePage)));
        tracker.settle();
        assert!(move_cursor_to(&mut tracker, &[labels::MSG_NEW_SET_BUTTON]));
        tracker.press(first_key(&FieldKeys::ENTER));
        let title = Screen::of(&tracker).dialog_title().unwrap_or_default();
        assert!(title.contains(messages::MSG_UNSAVED_TITLE), "{title}");
        assert_eq!(
            tracker.app.document.get_path(),
            Some(path.as_path()),
            "nothing changes before the answer"
        );
        tracker.press(first_key(&ConfirmKeys::ANSWER));
        assert_eq!(tracker.app.document.get_path(), None);
        assert_eq!(tracker.app.status.text(), messages::MSG_STARTED_NEW);
    }
}
