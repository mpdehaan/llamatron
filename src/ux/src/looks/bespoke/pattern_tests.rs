// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page on the wizard's song: where it opens, the fields over its notes and in Details, the cells of the
//! boxes under its notes that can have no value, and the lines between its steps by its time signature and its grouping.

use std::collections::HashMap;

use llamatron_core::editing::described::HasSettings;
use llamatron_document::testing::fixtures::wizard_song;
use llamatron_document::testing::test_names::MADE_BY_THE_WIZARD;
use llamatron_document::Document;
use llamatron_drawing::drawn::{Drawing, Primitive, Role, DOTS_ACROSS};
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::pattern::{self, Pattern};
use llamatron_model::objects::song::Song;
use llamatron_model::values::grouping::Grouping;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{
    PageName, MSG_DETAILS_TAB, MSG_ENTRY_SIZE_LABEL, MSG_GROUPING_LABEL, MSG_NAME_LABEL,
    MSG_STEPS_SHORT_LABEL, MSG_STEP_HEADING, MSG_STEP_ORDER_LABEL, MSG_STEP_SIZE_LABEL,
    MSG_TIME_SHORT_LABEL,
};

use super::*;
use crate::testing::roll::glass_of;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiGlassRoom, UiUserInput};
use crate::window::UiWindow;

/// A name that the wizard's song has no pattern of.
const NEW_NAME: &str = "renamed tune";

/// The window on a song, the sidebar on its Patterns mode.
fn on_patterns(document: Document) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    reader.click_mode(PageName::PATTERNS);
    reader
}

/// A pattern's page opened from the sidebar's Patterns list by a double click on its name.
fn open_pattern(reader: &mut UiDescriptionReader, name: &str) {
    reader.click(name, UiClickCount::Double);
}

/// The window on the wizard's song, a pattern's page open from the sidebar's Patterns mode.
fn on_pattern(name: &str) -> UiDescriptionReader {
    let mut reader = on_patterns(wizard_song());
    open_pattern(&mut reader, name);
    reader
}

#[test]
fn a_patterns_page_opens_in_its_notes() {
    for name in wizard_song().setlist().names_of(SetSectionWords::PATTERNS) {
        assert!(on_pattern(&name).is_cursor_in_drawing(), "{name}");
    }
}

#[test]
fn details_shows_a_patterns_name_and_its_settings_and_changes_them() {
    let name = wizard_song().setlist().names_of(SetSectionWords::PATTERNS).swap_remove(0);
    let mut reader = on_pattern(&name);
    reader.click(MSG_DETAILS_TAB, UiClickCount::Single);
    assert_eq!(reader.value(MSG_NAME_LABEL), name);
    for label in [MSG_STEP_SIZE_LABEL, MSG_ENTRY_SIZE_LABEL, MSG_STEP_ORDER_LABEL] {
        reader.move_to(label);
        let before = reader.value(label).to_string();
        reader.press(Key::Character(']'));
        assert_ne!(reader.value(label), before, "] steps {label}");
    }
    reader.move_to(MSG_NAME_LABEL);
    reader.press(Key::Enter);
    reader.type_in_box(NEW_NAME);
    reader.press(Key::Enter);
    assert_eq!(reader.value(MSG_NAME_LABEL), NEW_NAME);
}

#[test]
fn steps_over_a_patterns_notes_adds_a_step() {
    let name = wizard_song().setlist().names_of(SetSectionWords::PATTERNS).swap_remove(0);
    let mut reader = on_pattern(&name);
    let steps = |reader: &UiDescriptionReader| {
        Rational::parse_whole::<usize>(reader.value(MSG_STEPS_SHORT_LABEL)).ok()
    };
    let before = steps(&reader);
    reader.move_to(MSG_STEPS_SHORT_LABEL);
    reader.press(Key::Character(']'));
    assert_eq!(steps(&reader), before.map(|steps| steps + 1));
}

/// In every box under a pattern's notes, a cell that can have no value there, such as a rest's glide, is filled as
/// blocked with no mark drawn in it, the drawing's mark left out; and the wizard's songs have such cells.
#[test]
fn a_cell_that_can_have_no_value_is_filled_with_no_mark() {
    let document = wizard_song();
    let names = document.setlist().names_of(SetSectionWords::PATTERNS);
    let mut reader = on_patterns(document);
    let mut blocked = 0;
    for name in names {
        open_pattern(&mut reader, &name);
        let buttons = reader.details().map(|page| page.box_buttons.clone()).unwrap_or_default();
        for button in buttons {
            reader.click(&button.label, UiClickCount::Single);
            let drawing = reader.drawing().expect("the pattern's drawing");
            for span in drawing.runs_of(Role::Blocked) {
                let line = drawing.lines.get(span.line as usize).map(String::as_str);
                let characters = line.unwrap_or_default().chars();
                let cell: String =
                    characters.skip(span.column as usize).take(span.width as usize).collect();
                assert!(cell.trim().is_empty(), "{name} draws {cell:?} in a blocked cell");
                blocked += 1;
            }
        }
    }
    assert!(blocked > 0, "no box under a pattern's notes has a blocked cell");
}

/// A song's or a pattern's own time signature, and its own grouping where it chooses one.
fn set_meter<O: HasSettings>(object: &mut O, signature: &str, grouping: Option<&str>) {
    let signature = TimeSignature::from_text(signature).expect("a time signature");
    object.set(&pattern::TIME_SIGNATURE, Some(signature)).expect("a time signature it takes");
    let grouping = grouping.map(|grouping| Grouping::from_text(grouping).expect("a grouping"));
    object.set(&GROUPING, grouping).expect("a grouping it takes");
}

/// The wizard's song, current, changed by an edit, with every pattern changed by an edit and at a step size, the window
/// on its Patterns mode, and the patterns' names.
fn on_patterns_edited(
    edit_song: impl Fn(&mut Song),
    edit_pattern: impl Fn(&mut Pattern),
    step_size: Rational,
) -> (UiDescriptionReader, Vec<String>) {
    let mut setlist = wizard_song().setlist().clone();
    edit_song(setlist.song_mut(MADE_BY_THE_WIZARD).expect("the wizard's song"));
    let names = setlist.names_of(SetSectionWords::PATTERNS);
    for name in &names {
        let pattern = setlist.pattern_mut(name).expect("the set's pattern");
        edit_pattern(pattern);
        pattern.set(&pattern::STEP_SIZE, Some(step_size)).expect("a step size it takes");
    }
    let mut document = Document::new(setlist, None);
    document.select_song(MADE_BY_THE_WIZARD);
    (on_patterns(document), names)
}

/// The wizard's song with every pattern in a time signature at a step size, the window on its Patterns mode, and the
/// patterns' names.
fn on_patterns_in(signature: &str, step_size: Rational) -> (UiDescriptionReader, Vec<String>) {
    on_patterns_edited(|_| {}, |pattern| set_meter(pattern, signature, None), step_size)
}

/// Whether a line of a drawing is its line of step numbers: the heading after the frame's first column.
fn is_step_numbers_line(line: &&String) -> bool {
    line.chars().skip(1).collect::<String>().starts_with(MSG_STEP_HEADING)
}

/// The roles of the lines a drawing draws down between its steps, from the lightest to the heaviest.
const STEP_LINE_ROLES: [Role; 4] = [Role::StepLine, Role::BeatLine, Role::GroupLine, Role::BarLine];

/// The columns of a drawing where its frame's sides or a line between steps is drawn as a shape, each with its role: a
/// line between steps where one stands over the frame's side.
fn step_line_columns(drawing: &Drawing) -> HashMap<usize, Role> {
    let column = |x: u32| (x / DOTS_ACROSS) as usize;
    let down = |primitive: &Primitive| match primitive {
        Primitive::Line { from, to, role } if from.x == to.x => Some((column(from.x), *role)),
        _ => None,
    };
    let lines: Vec<(usize, Role)> = drawing.primitives.iter().filter_map(down).collect();
    let sides = lines.iter().filter(|(_, role)| *role == Role::GridFrame);
    let steps = lines.iter().filter(|(_, role)| STEP_LINE_ROLES.contains(role));
    sides.chain(steps).copied().collect()
}

/// The lines a tab of the open pattern draws down from its step numbers' line, left to right after its label's, each
/// with the number of the step at its right, none at the grid's right edge, and its role.
fn step_lines(reader: &UiDescriptionReader) -> Vec<(Option<usize>, Role)> {
    let page = reader.details().cloned().expect("the pattern's page");
    let drawing = page
        .grid
        .iter()
        .map(|grid| &grid.drawing)
        .find(|drawing| drawing.lines.iter().any(|line| is_step_numbers_line(&line)));
    let drawing = drawing.expect("a drawing of steps");
    let line = drawing.lines.iter().find(is_step_numbers_line).expect("the line of step numbers");
    let shapes = step_line_columns(drawing);
    let mut edges = Vec::new();
    let mut texts = Vec::new();
    let mut text = String::new();
    for (column, character) in line.chars().map(String::from).enumerate() {
        if let Some(role) = shapes.get(&column).copied() {
            edges.push(role);
            texts.push(std::mem::take(&mut text));
        } else {
            text.push_str(&character);
        }
    }
    texts.push(text);
    let numbered = edges.into_iter().zip(texts.into_iter().skip(1)).skip(1);
    numbered.map(|(role, text)| (Rational::parse_whole(&text).ok(), role)).collect()
}

/// The step numbers a tab of the open pattern shows, each with whether the line at its left, drawn as a shape, is a
/// bar line.
fn step_numbers_and_bar_lines(reader: &UiDescriptionReader) -> Vec<(usize, bool)> {
    let is_bar = |(number, role): (Option<usize>, Role)| Some((number?, role == Role::BarLine));
    step_lines(reader).into_iter().filter_map(is_bar).collect()
}

/// A time signature, a step size, and how many steps a bar of the one lasts at the other.
const BAR_CASES: [(&str, Rational, usize); 3] =
    [("4/4", EIGHTHS, 8), ("3/4", SIXTEENTHS, 12), ("3/4", EIGHTHS, 6)];
/// Steps of an eighth note.
const EIGHTHS: Rational = Rational::from_lowest_terms(1, 8);

/// How many bar lines a pattern's drawing has after its first step, each checked to start every so many steps.
fn later_bar_lines(reader: &mut UiDescriptionReader, name: &str, steps_a_bar: usize) -> usize {
    open_pattern(reader, name);
    let shown = step_numbers_and_bar_lines(reader);
    assert!(!shown.is_empty(), "{name} shows its steps");
    let wrong = shown.iter().find(|(number, is_bar)| *is_bar != ((number - 1) % steps_a_bar == 0));
    assert_eq!(wrong, None, "{name}: a step whose line is not as its bar says");
    shown.iter().filter(|(number, is_bar)| *is_bar && *number > 1).count()
}

/// A time signature, the grouping a pattern chooses in it, and the steps whose lines at their left start the bar, a
/// group and a beat in one bar of it at 1/16 steps, as UX-77's examples give them; every other line is a step's.
struct UiMeterCase {
    signature: &'static str,
    grouping: Option<&'static str>,
    bar_steps: usize,
    groups: &'static [usize],
    beats: &'static [usize],
}

/// The step size the meters' lines are held at.
const SIXTEENTHS: Rational = Rational::from_lowest_terms(1, 16);

const METER_CASES: [UiMeterCase; 5] = [
    UiMeterCase {
        signature: "4/4",
        grouping: None,
        bar_steps: 16,
        groups: &[5, 9, 13],
        beats: &[],
    },
    UiMeterCase { signature: "3/4", grouping: None, bar_steps: 12, groups: &[5, 9], beats: &[] },
    UiMeterCase {
        signature: "6/8",
        grouping: None,
        bar_steps: 12,
        groups: &[7],
        beats: &[3, 5, 9, 11],
    },
    UiMeterCase {
        signature: "7/8",
        grouping: None,
        bar_steps: 14,
        groups: &[5, 9],
        beats: &[3, 7, 11, 13],
    },
    UiMeterCase {
        signature: "11/8",
        grouping: Some("3+3+3+2"),
        bar_steps: 22,
        groups: &[7, 13, 19],
        beats: &[3, 5, 9, 11, 15, 17, 21],
    },
];

impl UiMeterCase {
    /// The role of the line at the left of a step of the bar, from 1, the line at the right of its last step a bar's.
    fn role(&self, step: usize) -> Role {
        match step {
            _ if (step - 1).is_multiple_of(self.bar_steps) => Role::BarLine,
            _ if self.groups.contains(&step) => Role::GroupLine,
            _ if self.beats.contains(&step) => Role::BeatLine,
            _ => Role::StepLine,
        }
    }
}

/// Checks that the drawing of the open one-bar pattern shows the whole bar, its lines as a case gives them and the line at
/// the right of its last step a bar's.
#[track_caller]
fn assert_lines_of(reader: &UiDescriptionReader, case: &UiMeterCase) {
    let lines = step_lines(reader);
    let numbers: Vec<Option<usize>> = (1..=case.bar_steps).map(Some).chain([None]).collect();
    let shown: Vec<Option<usize>> = lines.iter().map(|(number, _)| *number).collect();
    assert_eq!(shown, numbers, "{} shows the whole bar", case.signature);
    let end = case.bar_steps + 1;
    let wrong = lines.iter().find(|(number, role)| *role != case.role(number.unwrap_or(end)));
    assert_eq!(wrong, None, "{}: a line not as its meter says", case.signature);
}

/// A glass wide enough for every view of a bar of 11/8 at 1/16 steps.
const WIDE: UiGlassRoom = glass_of(40, 200);

/// The window on the wizard's song with every pattern one bar long at 1/16 steps, changed by an edit of the song and of
/// each pattern, the first pattern open on a glass wide enough for every view of the bar.
fn on_one_bar_patterns(
    edit_song: impl Fn(&mut Song),
    edit_pattern: impl Fn(&mut Pattern),
    bar_steps: usize,
) -> UiDescriptionReader {
    let one_bar = |pattern: &mut Pattern| {
        edit_pattern(pattern);
        pattern.set_steps(bar_steps as i128).expect("a bar's steps");
    };
    let (mut reader, names) = on_patterns_edited(edit_song, one_bar, SIXTEENTHS);
    reader.send(UiUserInput::Room(WIDE));
    open_pattern(&mut reader, &names[0]);
    reader
}

/// The Roll and the Kit draw four weights of line from a pattern's time signature and grouping: a bar's line
/// at its start and its end, a group's at each group of beats, a beat's at each beat and a step's between: 3/4 a bar at
/// steps 1 and 13 and groups at 5 and 9; 6/8 a group at 7 and beats at 3, 5, 9 and 11; 7/8, counted 2+2+3, a bar at 1
/// and 15, groups at 5 and 9; 11/8 counted 3+3+3+2.
#[test]
fn every_view_of_a_pattern_draws_its_bars_groups_beats_and_steps_by_four_weights_of_line() {
    for case in &METER_CASES {
        let in_meter = |pattern: &mut Pattern| set_meter(pattern, case.signature, case.grouping);
        assert_lines_of(&on_one_bar_patterns(|_| {}, in_meter, case.bar_steps), case);
    }
}

/// The song in 7/8 counted 3+2+2 and its patterns at 1/16 steps.
const SONG_METER: (&str, &str) = ("7/8", "3+2+2");
const SONG_GROUPING_CASE: UiMeterCase = UiMeterCase {
    signature: "7/8",
    grouping: None,
    bar_steps: 14,
    groups: &[7, 11],
    beats: &[3, 5, 9, 13],
};

/// Bksp on a pattern's Time and then on its Grouping copies the song's 3+2+2.
#[test]
fn a_pattern_in_the_songs_time_signature_copies_the_songs_grouping() {
    let (signature, grouping) = SONG_METER;
    let in_song_meter = |song: &mut Song| set_meter(song, signature, Some(grouping));
    let mut reader = on_one_bar_patterns(in_song_meter, |_| {}, SONG_GROUPING_CASE.bar_steps);
    for label in [MSG_TIME_SHORT_LABEL, MSG_GROUPING_LABEL] {
        reader.move_to(label);
        reader.press(Key::Backspace);
    }
    let field = reader.field(MSG_GROUPING_LABEL);
    assert_eq!((field.value_text.as_str(), field.source_text.clone()), (grouping, None));
    assert_lines_of(&reader, &SONG_GROUPING_CASE);
}

/// A pattern in a time signature of its own other than the song's leaves the song's grouping: at 5/8 it has 5/8's usual
/// 3+2, from nowhere above, and Grouping's `]` chooses 2+3.
#[test]
fn a_pattern_in_its_own_time_signature_plays_its_own_grouping_or_its_meters_usual_one() {
    let (signature, grouping) = SONG_METER;
    let in_song_meter = |song: &mut Song| set_meter(song, signature, Some(grouping));
    let in_five = |pattern: &mut Pattern| set_meter(pattern, FIVE_EIGHT.signature, None);
    let usual = FIVE_EIGHT;
    let mut reader = on_one_bar_patterns(in_song_meter, in_five, usual.bar_steps);
    let shown = |reader: &UiDescriptionReader| {
        let field = reader.field(MSG_GROUPING_LABEL);
        (field.value_text.clone(), field.source_text.clone())
    };
    assert_eq!(shown(&reader), ("3+2".to_string(), None));
    assert_lines_of(&reader, &usual);
    reader.move_to(MSG_GROUPING_LABEL);
    reader.press(Key::Character(']'));
    assert_eq!(shown(&reader), ("2+3".to_string(), None));
    assert_lines_of(&reader, &FIVE_EIGHT_TWO_THREE);
}

/// A field of choices over the open pattern's notes given a value as a person gives it: a click on the field opening its
/// picker, and a click on the value's row choosing it.
fn choose_value(reader: &mut UiDescriptionReader, label: &str, value: &str) {
    reader.click(label, UiClickCount::Single);
    reader.click_subwindow_row(value);
    assert_eq!(reader.value(label), value);
}

/// 7/8 in its usual 2+2+3, the meter cases' fourth.
const SEVEN_EIGHT: &UiMeterCase = &METER_CASES[3];

/// 7/8 at 1/16 steps counted 2+3+2: groups at steps 5 and 11.
const SEVEN_EIGHT_TWO_THREE_TWO: UiMeterCase = UiMeterCase {
    grouping: Some("2+3+2"),
    groups: &[5, 11],
    beats: &[3, 7, 9, 13],
    ..*SEVEN_EIGHT
};

/// 7/8 is drawn in its usual 2+2+3 until a grouping is chosen.
#[test]
fn a_patterns_lines_follow_its_grouping_chosen_after_its_time_signature() {
    let seven = SEVEN_EIGHT;
    let mut reader = on_one_bar_patterns(|_| {}, |_| {}, seven.bar_steps);
    choose_value(&mut reader, MSG_TIME_SHORT_LABEL, seven.signature);
    assert_lines_of(&reader, seven);
    let grouping = SEVEN_EIGHT_TWO_THREE_TWO.grouping.expect("a grouping");
    choose_value(&mut reader, MSG_GROUPING_LABEL, grouping);
    assert_lines_of(&reader, &SEVEN_EIGHT_TWO_THREE_TWO);
}

/// 5/8 at 1/16 steps in its usual 3+2, and counted 2+3.
const FIVE_EIGHT: UiMeterCase = UiMeterCase {
    signature: "5/8",
    grouping: None,
    bar_steps: 10,
    groups: &[7],
    beats: &[3, 5, 9],
};
const FIVE_EIGHT_TWO_THREE: UiMeterCase =
    UiMeterCase { groups: &[5], beats: &[3, 7, 9], ..FIVE_EIGHT };

/// The Roll and the Kit draw a bar line at the left of each step that starts a bar of the pattern's time
/// signature at its step size, and at no other step: every 8 steps at 4/4 in eighths, every 12 at 3/4 in sixteenths,
/// every 6 at 3/4 in eighths.
#[test]
fn every_view_of_a_pattern_draws_a_bar_line_where_each_bar_of_its_time_signature_starts() {
    for (signature, step_size, steps_a_bar) in BAR_CASES {
        let (mut reader, names) = on_patterns_in(signature, step_size);
        let later_bars: usize =
            names.iter().map(|name| later_bar_lines(&mut reader, name, steps_a_bar)).sum();
        assert!(later_bars > 0, "no pattern at {signature} in {step_size} shows a second bar");
    }
}
