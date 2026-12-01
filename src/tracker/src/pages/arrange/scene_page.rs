// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene's page: its name, then its settings in tabs:
//! what it plays, its velocity, its tempo ramps, its shapes, the draws it resets and its other generators; under them,
//! how long it plays.

use llamatron_engine::units::{percent_of, DEFAULT_TEMPO};
use llamatron_math::rational::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::song::{Scene, Song};
use llamatron_model::schema::tables::file_format::{
    SceneSetting, SongSetting, RAMP_WAYS, SECTION_KINDS, TEMPO_RAMP_SETTINGS,
};
use llamatron_model::schema::tables::limits::MIN_RAMP_BARS;
use llamatron_model::schema::tables::limits::{
    MAX_NAME_LENGTH, MAX_RAMP_BARS, MAX_SCENE_REPEAT, MAX_TEMPO_PERCENT, MIN_TEMPO_PERCENT,
};
#[cfg(test)]
use llamatron_names::words;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, legends, marks, messages, named, names};

use crate::dialogs::rename::{ask_song_name, SongRename};
use crate::forms::handlers::Change;
use crate::forms::nodes::{ChoiceField, Edit, Field, NumberField};
use crate::keybindings::{KeyClass, ScenePage as Keys};
use crate::music::lengths::Lengths;
use crate::pages::arrange::arrange_tabs::{
    self, bars_shown, labeled, percent_shown, AS_WRITTEN, TEMPO_RAMP_IDS,
};
use crate::pages::arrange::holder::Holder;
use crate::pages::field_page::{Form, Node};
use crate::settings::named_in;
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::page::{clock, Duration, Identity};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::controls::from_above::{Above, FromAbove};
use crate::widgets::panels::tab_box::{columns_of_sections, Tab, TabBox, TabColumn};

const NAME: usize = 0;
const SECTION: usize = 1;
const REPEAT: usize = 2;
const LAUNCH_TOGETHER: usize = 3;
const SCALE: usize = 4;
const GROOVE: usize = 5;
const TEMPO: usize = 6;

pub struct ScenePage {
    pub index: usize,
}

/// A tempo as text, whole where it is, as 120 or 120.5.
fn tempo_text(tempo: Rational) -> String {
    if tempo.denominator() == 1 {
        tempo.numerator().to_string()
    } else {
        llamatron_strings::fill::shortest_float(tempo.to_float())
    }
}

/// A percentage of a tempo.
fn scaled(tempo: Rational, percent: Rational) -> Rational {
    percent_of(tempo, percent)
}

fn rational(value: Option<&Data>) -> Option<Rational> {
    value
        .filter(|value| !value.is_null())
        .and_then(|value| llamatron_model::schema::checking::number(value).ok())
}

fn percent_text(percent: Rational) -> String {
    if percent.denominator() == 1 {
        percent_shown(percent.numerator() as i64)
    } else {
        named(
            marks::MSG_PART_PERCENT_SHOWN,
            &[(fill::PERCENT, percent.to_float().into())],
        )
    }
}

impl ScenePage {
    fn scene<'a>(&self, app: &'a App) -> Option<&'a Scene> {
        app.document.song().scenes().get(self.index)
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

    fn song_tempo(app: &App) -> Rational {
        rational(app.document.song().get_written(SongSetting::TEMPO))
            .unwrap_or(Rational::whole(DEFAULT_TEMPO))
    }

    /// The tempo the scene plays at: the song's, scaled by its own percentage where it has one.
    fn played_tempo(app: &App, scene: &Scene) -> Rational {
        let song = Self::song_tempo(app);
        rational(scene.get_written(SceneSetting::TEMPO))
            .map_or(song, |percent| scaled(song, percent))
    }

    fn settings_tab(&self, app: &App, scene: &Scene) -> Tab {
        let song = app.document.song();
        let section = scene
            .get_written(SceneSetting::SECTION)
            .and_then(Data::as_str)
            .unwrap_or(marks::MSG_NONE_SHOWN)
            .to_string();
        let mut sections = vec![marks::MSG_NONE_SHOWN.to_string()];
        sections.extend(SECTION_KINDS.iter().map(|kind| kind.to_string()));
        let repeat = scene
            .get_written(SceneSetting::REPEAT)
            .and_then(Data::as_i64)
            .unwrap_or(1);
        let together = !matches!(
            scene.get_written(SceneSetting::LAUNCH_TOGETHER),
            Some(Data::Bool(false))
        );
        let scale = match scene
            .get_written(SceneSetting::SCALE)
            .and_then(Data::as_str)
        {
            Some(name) => name.to_string(),
            None => {
                let song_scale = song
                    .get_scale_name()
                    .unwrap_or_else(|| messages::MSG_NO_SCALE.to_string());
                FromAbove {
                    value: &song_scale,
                    above: Above::Song,
                }
                .shown()
            }
        };
        let groove = groove_shown(song, scene);
        let index = self.index;
        let playing = vec![
            Field::choice(ChoiceField {
                id: SECTION,
                label: labels::MSG_SCENE_SECTION_LABEL,
                choices: sections,
                current: &section,
                ..ChoiceField::default()
            })
            .on_change(move |app, change| change_section(app, index, change)),
            Field::number(NumberField {
                id: REPEAT,
                label: labels::MSG_REPEAT_LABEL,
                number: Some(repeat),
                lowest: Some(1),
                highest: Some(MAX_SCENE_REPEAT),
                start: 1,
                ..NumberField::default()
            })
            .on_change(move |app, change| change_repeat(app, index, change)),
            Field::toggle(LAUNCH_TOGETHER, labels::MSG_LAUNCH_TOGETHER_LABEL, together)
                .on_press(move |app| switch_together(app, index, together)),
            Field::custom(SCALE, labels::MSG_SCALE_LABEL, &scale)
                .with_enter(legends::What::CHOOSE)
                .with_clear(legends::MSG_FROM_SONG_WHAT)
                .asks(move |app| scene_scale_asked(app, index))
                .on_change(move |app, change| change_scene_scale(app, index, change))
                .on_clear(move |app| write_scene(app, index, SceneSetting::SCALE, None)),
            Field::custom(GROOVE, labels::MSG_GROOVE_LABEL, &groove)
                .with_adjust()
                .with_enter(legends::What::CHOOSE)
                .with_clear(legends::MSG_FROM_SONG_WHAT)
                .asks(move |app| scene_groove_asked(app, index))
                .on_change(move |app, change| change_scene_groove(app, index, change))
                .on_clear(move |app| write_scene(app, index, SceneSetting::GROOVE, None)),
            Self::tempo_field(app, scene)
                .on_change(move |app, change| change_scene_tempo(app, index, change))
                .on_clear(move |app| write_scene(app, index, SceneSetting::TEMPO, None)),
        ];
        Tab::new(
            labels::MSG_SETTINGS_TAB,
            vec![TabColumn::new(Some(labels::MSG_PLAYING_HEADING), playing)],
        )
    }

    /// The scene's Tempo: a percent of the song's, shown with the tempo it plays at, or the song's own.
    fn tempo_field(app: &App, scene: &Scene) -> Field {
        let percent = rational(scene.get_written(SceneSetting::TEMPO));
        let tempo_shown = match percent {
            None => {
                let song_tempo = tempo_text(Self::song_tempo(app));
                let tempo = named(
                    marks::MSG_TEMPO_SHOWN,
                    &[(fill::TEMPO, song_tempo.as_str().into())],
                );
                FromAbove {
                    value: &tempo,
                    above: Above::Song,
                }
                .shown()
            }
            Some(percent) => named(
                marks::MSG_TEMPO_PERCENT_SHOWN,
                &[
                    (fill::PERCENT, percent_text(percent).as_str().into()),
                    (
                        fill::TEMPO,
                        tempo_text(Self::played_tempo(app, scene)).as_str().into(),
                    ),
                ],
            ),
        };
        let tempo_number = percent.map(|percent| percent.to_float().round() as i64);
        Field::number(NumberField {
            id: TEMPO,
            label: labels::MSG_TEMPO_LABEL,
            number: tempo_number,
            lowest: Some(MIN_TEMPO_PERCENT),
            highest: Some(MAX_TEMPO_PERCENT),
            start: AS_WRITTEN,
            shown: Some(tempo_shown),
        })
        .with_clear(legends::MSG_FROM_SONG_WHAT)
    }

    fn tempo_ramps_tab(&self, app: &App, scene: &Scene) -> Tab {
        let played = Self::played_tempo(app, scene);
        let blank = named(
            marks::MSG_TEMPO_PERCENT_SHOWN,
            &[
                (fill::PERCENT, percent_shown(AS_WRITTEN).as_str().into()),
                (fill::TEMPO, tempo_text(played).as_str().into()),
            ],
        );
        let mut fields = Vec::new();
        let mut id = TEMPO_RAMP_IDS;
        for way in RAMP_WAYS {
            let setting = |part: &str| labeled(TEMPO_RAMP_SETTINGS, way, part);
            let over = scene
                .get_written(setting(file_format::RampPart::OVER))
                .and_then(Data::as_i64);
            let ramps = over.is_some()
                && [file_format::RampPart::START, file_format::RampPart::END]
                    .iter()
                    .any(|part| rational(scene.get_written(setting(part))).is_some());
            id += 1;
            let heading = named_in(labels::MSG_RAMP_HEADINGS, way);
            fields.push(Field::heading(id, &heading, ramps));
            for part in [file_format::RampPart::START, file_format::RampPart::END] {
                id += 1;
                let number = rational(scene.get_written(setting(part)));
                let shown = match number {
                    None => blank.clone(),
                    Some(percent) => named(
                        marks::MSG_TEMPO_PERCENT_SHOWN,
                        &[
                            (fill::PERCENT, percent_text(percent).as_str().into()),
                            (
                                fill::TEMPO,
                                tempo_text(scaled(played, percent)).as_str().into(),
                            ),
                        ],
                    ),
                };
                fields.push(
                    Field::number(NumberField {
                        id,
                        label: labeled(labels::MSG_TEMPO_RAMP_LABELS, way, part),
                        number: number.map(|percent| percent.to_float().round() as i64),
                        lowest: Some(MIN_TEMPO_PERCENT),
                        highest: Some(MAX_TEMPO_PERCENT),
                        start: AS_WRITTEN,
                        shown: Some(shown),
                    })
                    .with_clear(&blank)
                    .with_shown_label(&named_in(labels::MSG_RAMP_PART_LABELS, part))
                    .writing(setting(part)),
                );
            }
            id += 1;
            let shown = over.map_or(marks::MSG_NONE_SHOWN.to_string(), bars_shown);
            fields.push(
                Field::number(NumberField {
                    id,
                    label: labeled(
                        labels::MSG_TEMPO_RAMP_LABELS,
                        way,
                        file_format::RampPart::OVER,
                    ),
                    number: over,
                    lowest: Some(MIN_RAMP_BARS),
                    highest: Some(MAX_RAMP_BARS),
                    start: MIN_RAMP_BARS,
                    shown: Some(shown),
                })
                .with_clear(marks::MSG_NONE_SHOWN)
                .with_shown_label(&named_in(
                    labels::MSG_RAMP_PART_LABELS,
                    file_format::RampPart::OVER,
                ))
                .writing(setting(file_format::RampPart::OVER)),
            );
        }
        Tab::new(labels::MSG_TEMPO_RAMPS_TAB, columns_of_sections(fields))
    }
}

impl Identity for ScenePage {
    fn name(&self) -> &'static str {
        "ScenePage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        vec![
            labels::Crumb::ARRANGE.to_string(),
            named(
                labels::MSG_SCENE_CRUMB,
                &[(fill::NAME, self.scene_name(app).as_str().into())],
            ),
        ]
    }

    fn caption(&self, app: &App) -> Option<String> {
        let what = labels::MSG_SCENE_CAPTION_WORD.to_uppercase();
        Some(named(
            labels::MSG_EDITING_CAPTION,
            &[
                (fill::WHAT, what.as_str().into()),
                (fill::NAME, self.scene_name(app).as_str().into()),
            ],
        ))
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::FROM_ARRANGE)
    }

    fn duration(&self, app: &App) -> Duration {
        Duration::Seconds(
            Lengths::of(app.document.get_setlist(), app.document.song()).scene_seconds(self.index),
        )
    }
}

/// The names of the song's scenes but the one at a place, which a new name for it cannot be.
fn other_scene_names(app: &App, index: usize) -> Vec<String> {
    let mut names = Vec::new();
    for (place, scene) in app.document.song().scenes().iter().enumerate() {
        if place == index {
            continue;
        }
        names.extend(scene.get_name());
    }
    names
}

/// Store a scene's new name, typed on its page.
fn store_scene_name(app: &mut App, index: usize, new: &str) {
    let value = Some(Data::text(new));
    arrange_tabs::write_in_song(app, |song| {
        song.set_scene_written(index, SceneSetting::NAME, value);
    });
}

impl Form for ScenePage {
    /// ENTER on the Name field and F2 ask for the scene's new name, refusing one another scene of the song has.
    fn rename(&self, app: &mut App) -> Option<()> {
        let name = self.scene_name(app);
        let index = self.index;
        let rename = SongRename {
            prompt: messages::MSG_RENAME_SCENE_PROMPT,
            name: &name,
            most: MAX_NAME_LENGTH as usize,
            taken: other_scene_names(app, index),
            store: Box::new(move |app: &mut App, new: &str| store_scene_name(app, index, new)),
        };
        ask_song_name(app, rename);
        Some(())
    }

    fn form(&self, app: &App) -> Vec<Node> {
        let Some(scene) = self.scene(app) else {
            return Vec::new();
        };
        let data = scene.to_data();
        let own = |name: &str| scene.get_written(name).and_then(Data::as_i64);
        let above = |_: &str| None;
        let tabs = vec![
            self.settings_tab(app, scene),
            arrange_tabs::velocity_tab(&own, &above),
            self.tempo_ramps_tab(app, scene),
            arrange_tabs::shapes_tab(app, &data),
            arrange_tabs::reset_draws_tab(app.document.song(), &Holder::Scene(self.index)),
            arrange_tabs::generators_tab(app, &Holder::Scene(self.index), self.crumbs(app)),
        ];
        let name = scene.get_name().unwrap_or_default();
        vec![
            Node::Field(Box::new(Field::name(NAME, &name))),
            Node::TabBox(TabBox {
                label: labels::MSG_TABS_LABEL.to_string(),
                tabs,
            }),
        ]
    }

    fn store(&self, app: &mut App, setting: &str, value: Option<Data>) -> bool {
        write_scene(app, self.index, setting, value);
        true
    }

    fn remarks(&self, app: &App, width: usize) -> Vec<Text> {
        let lengths = Lengths::of(app.document.get_setlist(), app.document.song());
        let length = clock(lengths.scene_seconds(self.index));
        let mut lines = vec![Text::styled(
            &named(
                messages::MSG_SCENE_LENGTH_NOTE,
                &[(fill::LENGTH, length.as_str().into())],
            ),
            Style::DIM,
        )];
        lines.extend(crate::music::lengths::problem_line(
            &lengths, self.index, width,
        ));
        lines
    }
}

/// The groove a scene's field shows: its own, off, or the song's where it has none.
fn groove_shown(song: &Song, scene: &Scene) -> String {
    match scene.get_written(SceneSetting::GROOVE) {
        None | Some(Data::Null) => {
            let song_groove = song
                .get_written(SongSetting::GROOVE)
                .and_then(Data::as_str)
                .unwrap_or(file_format::MatrixSource::NONE);
            FromAbove {
                value: song_groove,
                above: Above::Song,
            }
            .shown()
        }
        Some(Data::Bool(false)) => marks::MSG_GROOVE_OFF_SHOWN.to_string(),
        Some(value) => value.as_str().unwrap_or("").to_string(),
    }
}

/// Write a setting of the scene at a place, or take it out of the file with None.
fn write_scene(app: &mut App, scene: usize, setting: &str, value: Option<Data>) {
    Holder::Scene(scene).write(app, setting, value);
}

/// A setting of the scene at a place, as written.
fn scene_written(app: &App, scene: usize, setting: &str) -> Option<Data> {
    Holder::Scene(scene)
        .written(app.document.song(), setting)
        .cloned()
}

/// The Section chosen, (none) taking it out.
fn change_section(app: &mut App, scene: usize, change: &Change) {
    if let Change::Chosen(chosen) = change {
        let value = (chosen != marks::MSG_NONE_SHOWN).then(|| Data::text(chosen));
        write_scene(app, scene, SceneSetting::SECTION, value);
    }
}

/// The Repeat typed or stepped, once taking it out.
fn change_repeat(app: &mut App, scene: usize, change: &Change) {
    if let Change::Number(repeat) = change {
        let value = (*repeat != 1).then_some(Data::whole(*repeat));
        write_scene(app, scene, SceneSetting::REPEAT, value);
    }
}

/// Launch Together switched: off written as false, on taken out, since on is the default.
fn switch_together(app: &mut App, scene: usize, together: bool) {
    let value = together.then_some(Data::Bool(false));
    write_scene(app, scene, SceneSetting::LAUNCH_TOGETHER, value);
}

/// ENTER on the Scale: a picker of the set's scales, the song's first.
fn scene_scale_asked(app: &App, scene: usize) -> Edit {
    let scales = arrange_tabs::scale_names(app);
    let current = scene_written(app, scene, SceneSetting::SCALE);
    let current = current.as_ref().and_then(Data::as_str);
    arrange_tabs::name_or_above_asked(
        messages::MSG_SCENE_SCALE_TITLE,
        labels::MSG_SONG_OPTION,
        scales,
        current,
    )
}

/// The Scale chosen, the song's taking it out.
fn change_scene_scale(app: &mut App, scene: usize, change: &Change) {
    if let Change::Chosen(chosen) = change {
        write_scene(
            app,
            scene,
            SceneSetting::SCALE,
            arrange_tabs::chosen_name(chosen),
        );
    }
}

/// ENTER on the Groove: a picker of the grooves, the song's first and off after it.
fn scene_groove_asked(app: &App, scene: usize) -> Edit {
    let current = scene_written(app, scene, SceneSetting::GROOVE);
    arrange_tabs::groove_asked(
        app,
        messages::MSG_SCENE_GROOVE_TITLE,
        labels::MSG_SONG_OPTION,
        current.as_ref(),
    )
}

/// The Groove chosen or stepped along the grooves.
fn change_scene_groove(app: &mut App, scene: usize, change: &Change) {
    let value = match change {
        Change::Chosen(chosen) => arrange_tabs::groove_answer(chosen),
        Change::Stepped(offset) => {
            let current = scene_written(app, scene, SceneSetting::GROOVE);
            arrange_tabs::groove_choice_after(app, current.as_ref(), *offset)
        }
        Change::Number(_) | Change::Typed(_) | Change::Picked(_) => return,
    };
    write_scene(app, scene, SceneSetting::GROOVE, value);
}

/// The Tempo typed or stepped, a percent of the song's.
fn change_scene_tempo(app: &mut App, scene: usize, change: &Change) {
    if let Change::Number(percent) = change {
        write_scene(app, scene, SceneSetting::TEMPO, Some(Data::whole(*percent)));
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::keybindings::{FieldPage as FieldKeys, PromptDialog as PromptKeys};
    use crate::pages::field_page::FieldPage;
    use crate::testing::screen_reader::{move_cursor_to, move_down_to, press_until_tab, Screen};
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;

    /// A song of one track and two scenes, intro and verse.
    const TWO_SCENE_SET: &str =
        include_str!("../../../../../src/tracker/tests/data/two_scene_set.yml");

    /// Type a new name into the rename prompt over the old one, and press ENTER.
    fn type_name(tracker: &mut Tracker, old: &str, new: &str) {
        for _ in old.chars() {
            tracker.press(first_key(&PromptKeys::ERASE));
        }
        for character in new.chars() {
            tracker.press(&character.to_string());
        }
        tracker.press(first_key(&PromptKeys::DONE));
    }

    fn scene_names(tracker: &Tracker) -> Vec<Option<String>> {
        tracker
            .app
            .document
            .song()
            .scenes()
            .iter()
            .map(Scene::get_name)
            .collect()
    }

    /// ENTER on the scene page's Name renames the scene, and a name another scene has is refused.
    #[test]
    fn enter_on_the_name_renames_the_scene_and_refuses_a_taken_name() {
        let setlist = Setlist::read_text(TWO_SCENE_SET).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker
            .app
            .show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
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
        type_name(&mut tracker, file_format::SectionKind::INTRO, words::DAWN);
        assert_eq!(
            scene_names(&tracker),
            vec![
                Some(words::DAWN.to_string()),
                Some(file_format::SectionKind::VERSE.to_string())
            ]
        );
        tracker.press(llamatron_names::keys::F2);
        type_name(&mut tracker, words::DAWN, file_format::SectionKind::VERSE);
        assert_eq!(
            scene_names(&tracker),
            vec![
                Some(words::DAWN.to_string()),
                Some(file_format::SectionKind::VERSE.to_string())
            ]
        );
    }

    /// On the scene page's tab of other generators, Bksp on the Generators field takes every generator off the scene,
    /// as the legend's (none) says.
    #[test]
    fn bksp_on_generators_takes_them_off_the_scene() {
        let setlist = Setlist::read_text(TWO_SCENE_SET).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        let holder = Holder::Scene(0);
        let listed = Data::List(vec![Data::text(words::FILLS)]);
        holder.write(&mut tracker.app, holder.chains_setting(), Some(listed));
        tracker
            .app
            .show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
        tracker.settle();
        assert!(move_cursor_to(
            &mut tracker,
            &[labels::MSG_SCENE_SECTION_LABEL]
        ));
        tracker.press(first_key(&FieldKeys::TO_TABS));
        assert!(press_until_tab(
            &mut tracker,
            llamatron_names::keys::RIGHT,
            labels::MSG_USER_TAB
        ));
        assert!(move_down_to(
            &mut tracker,
            labels::MSG_GENERATORS_FIELD_LABEL
        ));
        tracker.press(first_key(&FieldKeys::CLEAR));
        let song = tracker.app.document.song();
        assert_eq!(holder.written(song, holder.chains_setting()), None);
    }

    /// A scene that cannot be played says why under its settings, after its length.
    #[test]
    fn a_scene_that_cannot_play_says_why() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/refused/every_clip_loops.yml");
        let text = std::fs::read_to_string(path).expect("the scenario's set is there");
        let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker
            .app
            .show_page(Box::new(FieldPage::new(ScenePage { index: 0 })));
        tracker.settle();
        let shown = named(messages::MSG_PROBLEM_NOTE, &[(fill::PROBLEM, "".into())]);
        // The remarks stand under every setting, below the bottom of 80x24.
        tracker.resize(crate::ui::app::LARGE_WIDTH, crate::ui::app::LARGE_HEIGHT);
        let screen = Screen::of(&tracker);
        assert!(
            screen
                .lines()
                .iter()
                .any(|line| line.starts_with(shown.trim_end())),
            "{:#?}",
            screen.lines()
        );
    }
}
