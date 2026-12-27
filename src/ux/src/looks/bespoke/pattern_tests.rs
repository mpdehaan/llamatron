// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's page on the wizard's song: its tabs by its kind, Details's fields, Tab going round the tabs, and the
//! steps' sections opened and closed, each heading standing in the box.

use std::collections::HashMap;

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_document::testing::fixtures;
use llamatron_document::testing::test_names::MADE_BY_THE_WIZARD;
use llamatron_document::Document;
use llamatron_drawing::drawn::{Drawing, LineKind, PlayHeadSpan, Primitive, Role, DOTS_ACROSS};
use llamatron_drawing::SPACE;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::pattern::{self, Pattern};
use llamatron_model::objects::song::Song;
use llamatron_model::values::grouping::Grouping;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{
    PageName, MSG_DETAILS_TAB, MSG_DIRECTION_LABEL, MSG_ENTRY_SIZE_LABEL, MSG_FADES_TAB,
    MSG_GROUPING_LABEL, MSG_NAME_LABEL, MSG_STEP_HEADING, MSG_STEP_SIZE_LABEL,
    MSG_TIME_SIGNATURE_LABEL,
};
use llamatron_strings::text::window::{
    MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB, MSG_WINDOW_ROLL_TAB,
};

use super::*;
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::constants::WIZARD_SEED;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiGlassRoom, UiUserInput};
use crate::window::UiWindow;

fn wizard_song() -> Document {
    fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED)
}

/// The window on a song, the sidebar on its Patterns mode.
fn on_patterns(document: Document) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(UiWindow::new(SetSession::new(document)));
    assert!(reader.click_mode(PageName::PATTERNS));
    reader
}

/// A pattern's page opened from the sidebar's Patterns list by a double click on its name.
fn open_pattern(reader: &mut UiDescriptionReader, name: &str) {
    assert!(reader.click(name, UiClickCount::Double), "the sidebar lists {name}");
}

/// The window on the wizard's song, a pattern's page open from the sidebar's Patterns mode.
fn on_pattern(name: &str) -> UiDescriptionReader {
    let mut reader = on_patterns(wizard_song());
    open_pattern(&mut reader, name);
    reader
}

/// The name of a song's first melodic pattern.
fn melodic_pattern(document: &Document) -> String {
    let setlist = document.setlist();
    let is_melodic =
        |name: &String| setlist.pattern(name).is_some_and(|pattern| !pattern.is_drum());
    let names = setlist.names_of(SetSectionWords::PATTERNS);
    names.into_iter().find(is_melodic).expect("a melodic pattern")
}

/// Every pattern's page, of every kind the song holds, opens on the first of the tabs it is drawn on, those tabs
/// first, then Details, then Fades last: a melodic pattern's Roll, Grid, Details, Fades.
#[test]
fn a_patterns_page_opens_on_its_first_drawing_with_details_after_its_drawings() {
    let document = wizard_song();
    let drawings = [MSG_WINDOW_ROLL_TAB, MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB];
    for name in document.setlist().names_of(SetSectionWords::PATTERNS) {
        let reader = on_pattern(&name);
        let titles = reader.tab_titles();
        let drawn: Vec<&str> =
            titles.iter().map(String::as_str).filter(|title| drawings.contains(title)).collect();
        assert!(!drawn.is_empty(), "{name} is drawn on a tab");
        let order = [drawn.as_slice(), &[MSG_DETAILS_TAB, MSG_FADES_TAB]].concat();
        assert_eq!(titles, order, "{name}'s tabs");
        assert_eq!(reader.chosen_tab(), Some(drawn[0]), "{name} opens on its first drawing");
    }
}

/// A pattern's Details show its name and its size first, then its settings.
#[test]
fn a_patterns_details_show_its_name_and_size_first_then_its_settings() {
    let document = wizard_song();
    let name = document.setlist().names_of(SetSectionWords::PATTERNS).swap_remove(0);
    let mut reader = on_pattern(&name);
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single));
    let pattern = document.setlist().pattern(&name).expect("the set's pattern");
    let labels: Vec<String> =
        reader.details().expect("a page").fields().map(|field| field.label.clone()).collect();
    let first = [MSG_NAME_LABEL, ActionTitle::SIZE, MSG_STEP_SIZE_LABEL, MSG_TIME_SIGNATURE_LABEL];
    assert_eq!(labels[..first.len()], first);
    assert!(labels.iter().any(|label| label == MSG_ENTRY_SIZE_LABEL));
    assert!(labels.iter().any(|label| label == MSG_DIRECTION_LABEL));
    assert_eq!(reader.value(ActionTitle::SIZE), Some(pattern.step_count().to_string().as_str()));
}

/// A setting on Details changes the pattern as one undo step; Size's `[` adds a step; ENTER on Name renames it.
#[test]
fn details_fields_change_the_pattern_its_size_and_its_name() {
    let document = wizard_song();
    let name = document.setlist().names_of(SetSectionWords::PATTERNS).swap_remove(0);
    let mut reader = on_pattern(&name);
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single));
    let steps =
        reader.value(ActionTitle::SIZE).and_then(|text| Rational::parse_whole::<usize>(text).ok());
    assert!(reader.move_to(ActionTitle::SIZE));
    reader.press(Key::Character(']'));
    let grown =
        reader.value(ActionTitle::SIZE).and_then(|text| Rational::parse_whole::<usize>(text).ok());
    assert_eq!(grown, steps.map(|steps| steps + 1));
    assert!(reader.move_to(MSG_DIRECTION_LABEL));
    let before = reader.value(MSG_DIRECTION_LABEL).map(str::to_string);
    reader.press(Key::Character(']'));
    assert_ne!(reader.value(MSG_DIRECTION_LABEL).map(str::to_string), before);
    assert!(reader.move_to(MSG_NAME_LABEL));
    reader.press(Key::Enter);
    let is_asked = matches!(reader.subwindow(), Some(UiSubwindowDescription::Open { .. }));
    assert!(is_asked, "ENTER asks the new name");
    reader.press(Key::Escape);
}

/// The name of a section of a pattern's steps, without its mark open or closed.
fn section_name(section: &UiPageSection) -> &'static str {
    section.section.expect("a section of the steps").shown_name()
}

/// A pattern's steps open with the sections the text UI opens at the start; a click on a closed one's heading opens it,
/// ENTER closes it and opens it again, and a second click closes it, the page keeping what is open while it stays open.
#[test]
fn a_click_or_enter_on_a_section_of_a_patterns_steps_opens_and_closes_it() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    assert!(reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single));
    let is_open = |reader: &UiDescriptionReader, title: &str| {
        let sections = reader.details().map(|page| page.sections.clone()).unwrap_or_default();
        sections
            .iter()
            .find(|section| section_name(section) == title)
            .map(|section| section.is_open)
    };
    let (opened, closed) = ("Basics", "Chord");
    assert_eq!(is_open(&reader, opened), Some(true));
    assert_eq!(is_open(&reader, closed), Some(false));
    assert!(reader.click(closed, UiClickCount::Single));
    assert_eq!(is_open(&reader, closed), Some(true), "a click opens {closed}");
    reader.press(Key::Enter);
    assert_eq!(is_open(&reader, closed), Some(false), "ENTER closes {closed}");
    reader.press(Key::Enter);
    assert_eq!(is_open(&reader, closed), Some(true), "ENTER opens {closed}");
    assert!(reader.click(closed, UiClickCount::Single));
    assert_eq!(is_open(&reader, closed), Some(false), "a second click closes {closed}");
}

/// Every heading of every pattern's steps stands in the box: its line carries the box's side at its left and at its
/// right end, closed and open alike (the user, 2026-12-14): as the page opens, then flipped by a click on the heading,
/// which ENTER flips back.
#[test]
fn every_section_heading_of_the_steps_carries_the_boxs_sides_closed_and_open() {
    let document = wizard_song();
    let names = document.setlist().names_of(SetSectionWords::PATTERNS);
    let mut reader = on_patterns(document);
    let sections = |reader: &UiDescriptionReader| {
        reader.details().map(|page| page.sections.clone()).unwrap_or_default()
    };
    // The columns the frame's sides stand on in the drawing over the sections, which the style sheet draws on down
    // each heading's first and last characters.
    let side_columns = |reader: &UiDescriptionReader| {
        let page = reader.details().cloned().expect("the pattern's page");
        let drawing = page.grid.expect("the drawing over the sections").drawing;
        let columns = step_line_columns(&drawing);
        (columns.keys().min().copied(), columns.keys().max().copied())
    };
    for name in names {
        open_pattern(&mut reader, &name);
        if !reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single) {
            continue;
        }
        for section in sections(&reader) {
            let check_heading = |reader: &UiDescriptionReader| {
                let shown =
                    sections(reader).into_iter().find(|each| each.section == section.section);
                let shown = shown.expect("the section stays");
                let at = format!("{name}: {} ({})", shown.title, shown.is_open);
                let ends = (Some(0), shown.line.chars().count().checked_sub(1));
                assert_eq!(
                    side_columns(reader),
                    ends,
                    "{at}'s ends meet the sides: {:?}",
                    shown.line
                );
                assert!(shown.line.starts_with(SPACE) && shown.line.ends_with(SPACE), "{at}");
            };
            check_heading(&reader);
            assert!(reader.click(section_name(&section), UiClickCount::Single));
            check_heading(&reader);
            reader.press(Key::Enter);
        }
    }
}

/// Whether a drawing ends on a rule of its frame: a line of the frame across it, as low as any line of the frame.
fn ends_on_frame_rule(drawing: &Drawing) -> bool {
    let frame: Vec<(u32, u32)> = drawing
        .primitives
        .iter()
        .filter_map(|primitive| match primitive {
            Primitive::Line { from, to, role: Role::GridFrame } => Some((from.y, to.y)),
            _ => None,
        })
        .collect();
    let lowest = frame.iter().map(|(_, to)| *to).max();
    frame.iter().any(|(from, to)| from == to && Some(*to) == lowest)
}

/// Where the line of the moment playing stands in a drawing: its first step's dot and a step's width.
fn play_head_place(drawing: &Drawing) -> Option<(u32, u32)> {
    let step_width = |span: PlayHeadSpan| span.width / (span.last_step - span.first_step);
    drawing.play_head.map(|span| (span.left, step_width(span)))
}

/// The line of the moment playing stands at one place across the drawing over the sections and each section's, so
/// that it runs through every open section; and the steps' box closes under the last section, open or closed: in the
/// section's own drawing where it is open, and in a drawing apart where it is closed.
#[test]
fn the_play_head_runs_through_every_section_and_the_steps_box_closes_under_the_last() {
    let document = wizard_song();
    let names = document.setlist().names_of(SetSectionWords::PATTERNS);
    let mut reader = on_patterns(document);
    let name = names.iter().find(|name| {
        open_pattern(&mut reader, name);
        reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single)
    });
    let name = name.expect("a pattern with steps");
    let open_and_closed = 2;
    for _ in 0..open_and_closed {
        let page = reader.details().cloned().expect("the pattern's page");
        let above = play_head_place(&page.grid.expect("the drawing over the sections").drawing);
        assert!(above.is_some(), "{name}: the play head stands over the sections");
        for section in &page.sections {
            assert_eq!(play_head_place(&section.grid.drawing), above, "{name}: {}", section.title);
        }
        let last = page.sections.last().expect("a section");
        let closing = page.closing.as_ref().map(|closing| &closing.drawing);
        let closes = if last.is_open { Some(&last.grid.drawing) } else { closing };
        assert!(
            closes.is_some_and(ends_on_frame_rule),
            "{name}: {} ({})",
            last.title,
            last.is_open
        );
        assert_eq!(closing.is_some(), !last.is_open, "{name}: one rule closes the box");
        assert!(reader.click(section_name(last), UiClickCount::Single));
        reader.press(Key::Enter);
    }
}

/// On every pattern's Grid, a cell that can hold no value there, such as a rest's octave, is filled as blocked with no
/// mark drawn in it, the drawing's mark left out; and the wizard's songs have such cells.
#[test]
fn a_cell_that_holds_no_value_is_filled_with_no_mark() {
    let document = wizard_song();
    let names = document.setlist().names_of(SetSectionWords::PATTERNS);
    let mut reader = on_patterns(document);
    let mut blocked = 0;
    for name in names {
        open_pattern(&mut reader, &name);
        if !reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single) {
            continue;
        }
        let page = reader.details().cloned().expect("the pattern's page");
        let grids = page.grid.iter().chain(page.sections.iter().map(|section| &section.grid));
        for grid in grids {
            for span in grid.drawing.runs_of(Role::Blocked) {
                let line = grid
                    .drawing
                    .lines
                    .get(span.line as usize)
                    .map(String::as_str)
                    .unwrap_or_default();
                let cell: String =
                    line.chars().skip(span.column as usize).take(span.width as usize).collect();
                assert!(cell.trim().is_empty(), "{name} draws {cell:?} in a blocked cell");
            }
            blocked += grid.drawing.runs_of(Role::Blocked).count();
        }
    }
    assert!(blocked > 0, "no pattern's Grid has a blocked cell");
}

/// A song's or a pattern's own time signature, and its own grouping where it chooses one.
fn set_meter<O: HasSettings>(object: &mut O, signature: &str, grouping: Option<&str>) {
    let signature = TimeSignature::from_text(signature).expect("a time signature");
    object.set(&pattern::TIME_SIGNATURE, Some(signature)).expect("a time signature it takes");
    let grouping = grouping.map(|grouping| Grouping::from_text(grouping).expect("a grouping"));
    object.set(&pattern::GROUPING, grouping).expect("a grouping it takes");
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

/// The bar lines of a pattern's views it shows, each held to start every so many steps: how many of them stand after
/// the first step.
fn later_bar_lines(reader: &mut UiDescriptionReader, name: &str, steps_a_bar: usize) -> usize {
    open_pattern(reader, name);
    let mut later = 0;
    for tab in [MSG_WINDOW_ROLL_TAB, MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB] {
        if !reader.click(tab, UiClickCount::Single) {
            continue;
        }
        let shown = step_numbers_and_bar_lines(reader);
        assert!(!shown.is_empty(), "{name}'s {tab} shows its steps");
        let wrong =
            shown.iter().find(|(number, is_bar)| *is_bar != ((number - 1) % steps_a_bar == 0));
        assert_eq!(wrong, None, "{name}'s {tab}: a step whose line is not as its bar says");
        later += shown.iter().filter(|(number, is_bar)| *is_bar && *number > 1).count();
    }
    later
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

/// The views of the open one-bar pattern that show it, each held to show the whole bar and draw its lines as a case
/// gives them, the line at the right of its last step a bar's; how many views were held.
fn views_held_to(reader: &mut UiDescriptionReader, case: &UiMeterCase) -> usize {
    let mut held = 0;
    for tab in [MSG_WINDOW_ROLL_TAB, MSG_WINDOW_GRID_TAB, MSG_WINDOW_KIT_TAB] {
        if !reader.click(tab, UiClickCount::Single) {
            continue;
        }
        let lines = step_lines(reader);
        let numbers: Vec<Option<usize>> = (1..=case.bar_steps).map(Some).chain([None]).collect();
        let shown: Vec<Option<usize>> = lines.iter().map(|(number, _)| *number).collect();
        assert_eq!(shown, numbers, "{} {tab} shows the whole bar", case.signature);
        let end = case.bar_steps + 1;
        let wrong = lines.iter().find(|(number, role)| *role != case.role(number.unwrap_or(end)));
        assert_eq!(wrong, None, "{} {tab}: a line not as its meter says", case.signature);
        held += 1;
    }
    held
}

/// A glass wide enough for every view of a bar of 11/8 at 1/16 steps.
const WIDE: UiGlassRoom = UiGlassRoom { lines: 40, columns: 200 };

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

/// The Roll, the Grid and the Kit draw four weights of line from a pattern's time signature and grouping: a bar's line
/// at its start and its end, a group's at each group of beats, a beat's at each beat and a step's between: 3/4 a bar at
/// steps 1 and 13 and groups at 5 and 9; 6/8 a group at 7 and beats at 3, 5, 9 and 11; 7/8, counted 2+2+3, a bar at 1
/// and 15, groups at 5 and 9; 11/8 counted 3+3+3+2.
#[test]
fn every_view_of_a_pattern_draws_its_bars_groups_beats_and_steps_by_four_weights_of_line() {
    for case in &METER_CASES {
        let in_meter = |pattern: &mut Pattern| set_meter(pattern, case.signature, case.grouping);
        let mut reader = on_one_bar_patterns(|_| {}, in_meter, case.bar_steps);
        assert!(views_held_to(&mut reader, case) > 0, "{} shows no view of steps", case.signature);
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

/// A pattern that leaves its time signature and grouping out takes the song's grouping: its Details show the song's
/// 3+2+2 from the song, and its views draw its groups at steps 7 and 11.
#[test]
fn a_pattern_in_the_songs_time_signature_takes_the_songs_grouping() {
    let (signature, grouping) = SONG_METER;
    let in_song_meter = |song: &mut Song| set_meter(song, signature, Some(grouping));
    let mut reader = on_one_bar_patterns(in_song_meter, |_| {}, SONG_GROUPING_CASE.bar_steps);
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single));
    let field = reader.field(MSG_GROUPING_LABEL).expect("Details's Grouping");
    let source = InheritedFrom::Song.source_text();
    assert_eq!((field.value_text.as_str(), field.source_text.clone()), (grouping, source));
    assert!(views_held_to(&mut reader, &SONG_GROUPING_CASE) > 0);
}

/// A pattern in a time signature of its own other than the song's leaves the song's grouping: at 5/8 its Details show
/// 5/8's usual 3+2, from nowhere above, and its views a group at step 7; Grouping's `]` chooses 2+3, a group at step 5.
#[test]
fn a_pattern_in_its_own_time_signature_plays_its_own_grouping_or_its_meters_usual_one() {
    let (signature, grouping) = SONG_METER;
    let in_song_meter = |song: &mut Song| set_meter(song, signature, Some(grouping));
    let in_five = |pattern: &mut Pattern| set_meter(pattern, FIVE_EIGHT.signature, None);
    let usual = FIVE_EIGHT;
    let mut reader = on_one_bar_patterns(in_song_meter, in_five, usual.bar_steps);
    let shown = |reader: &UiDescriptionReader| {
        let field = reader.field(MSG_GROUPING_LABEL).expect("Details's Grouping");
        (field.value_text.clone(), field.source_text.clone())
    };
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single));
    assert_eq!(shown(&reader), ("3+2".to_string(), None));
    assert!(views_held_to(&mut reader, &usual) > 0);
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single));
    assert!(reader.move_to(MSG_GROUPING_LABEL));
    reader.press(Key::Character(']'));
    assert_eq!(shown(&reader), ("2+3".to_string(), None));
    assert!(views_held_to(&mut reader, &FIVE_EIGHT_TWO_THREE) > 0);
}

/// A field of choices on the open pattern's Details given a value as a person gives it: a click on Details's tab, a
/// click on the field opening its picker, and a click on the value's row choosing it.
fn choose_on_details(reader: &mut UiDescriptionReader, label: &str, value: &str) {
    assert!(reader.click(MSG_DETAILS_TAB, UiClickCount::Single));
    assert!(reader.click(label, UiClickCount::Single), "Details shows {label}");
    assert!(reader.click_subwindow_row(value), "{label}'s picker offers {value}");
    assert_eq!(reader.value(label), Some(value));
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

/// The user's steps: a pattern's Time signature chosen as 7/8 on its Details, its views drawing 7/8's usual 2+2+3;
/// then its Grouping chosen as 2+3+2 on its Details, its views drawing groups at steps 5 and 11.
#[test]
fn every_view_of_a_pattern_follows_its_grouping_chosen_after_its_time_signature() {
    let seven = SEVEN_EIGHT;
    let mut reader = on_one_bar_patterns(|_| {}, |_| {}, seven.bar_steps);
    choose_on_details(&mut reader, MSG_TIME_SIGNATURE_LABEL, seven.signature);
    assert!(views_held_to(&mut reader, seven) > 0);
    let grouping = SEVEN_EIGHT_TWO_THREE_TWO.grouping.expect("a grouping");
    choose_on_details(&mut reader, MSG_GROUPING_LABEL, grouping);
    assert!(views_held_to(&mut reader, &SEVEN_EIGHT_TWO_THREE_TWO) > 0);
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

/// The Roll, the Grid and the Kit draw a bar line at the left of each step that starts a bar of the pattern's time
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

/// The kind of lines the drawing of the open pattern's tab draws.
fn drawn_line_kind(reader: &UiDescriptionReader) -> Option<LineKind> {
    reader.details()?.grid.as_ref().map(|grid| grid.drawing.line_kind)
}

/// The Roll draws its rows as rows notes stand on as bars, taller than lines of text, so that a note reads as a bar
/// (3316 A); the Grid draws lines of text.
#[test]
fn the_roll_draws_rows_notes_stand_on_and_the_grid_lines_of_text() {
    let mut reader = on_pattern(&melodic_pattern(&wizard_song()));
    assert!(reader.click(MSG_WINDOW_ROLL_TAB, UiClickCount::Single));
    assert_eq!(drawn_line_kind(&reader), Some(LineKind::NoteRow));
    assert!(reader.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single));
    assert_eq!(drawn_line_kind(&reader), Some(LineKind::Text));
}
