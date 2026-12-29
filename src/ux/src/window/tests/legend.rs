// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legend at the foot of the glass and the square that shows and hides it: shown the first time the program starts,
//! the choice remembered the next; the key that goes back first; and no key that only does what a click on the page
//! does.

use std::path::Path;

use llamatron_document::global_file::GlobalFile;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_strings::labels::{MSG_GROOVE_LABEL, MSG_REPEAT_LABEL};
use llamatron_strings::text::window::ActionTitle;

use super::choose;
use super::context_bar::{on_clip, on_scene};
use super::set_page::saved_path;
use super::song_wizard::is_on_arrange;
use crate::testing::{test_window, UiDescriptionReader};

/// The file of the test's global settings.
const SETTINGS_FILE: &str = "legend settings.yml";

/// The window as the program starts it under the global settings of a file.
fn start(settings: &Path) -> UiDescriptionReader {
    let mut window = test_window();
    window.session.use_global_file(GlobalFile::open(settings));
    UiDescriptionReader::of(window)
}

/// The state the legend's square shows, and whether the legend has keys.
fn square_and_keys(reader: &UiDescriptionReader) -> (Option<Availability>, bool) {
    let squares = reader.legend_squares();
    let square = squares.iter().find(|button| button.action == Command::Legend);
    (square.map(|button| button.availability), !reader.legend_entries().is_empty())
}

/// Help's square is beside the legend's, which is in the corner, whether the legend is shown or not, and a click on it
/// opens Help.
#[test]
fn help_is_beside_the_legends_square_and_a_click_on_it_opens_help() {
    let mut reader = UiDescriptionReader::of(test_window());
    let squares = |reader: &UiDescriptionReader| -> Vec<Command> {
        reader.legend_squares().iter().map(|button| button.action).collect()
    };
    let help_and_legend = [Command::KeysList, Command::Legend];
    assert_eq!(squares(&reader), help_and_legend, "while the legend is shown");
    reader.send(choose(Command::Legend));
    assert_eq!(squares(&reader), help_and_legend, "while it is hidden");
    reader.send(choose(Command::KeysList));
    assert_eq!(reader.subwindow_title(), Some(ActionTitle::HELP));
}

/// The legend is shown the first time the program starts; a click on its square hides it, and it is hidden the next time
/// the program starts; a second click shows it again. The file of the global settings names the choice only while the
/// legend is hidden.
#[test]
fn a_click_on_the_square_hides_and_shows_the_legend_and_the_choice_is_remembered() {
    let settings = saved_path(SETTINGS_FILE);
    // An earlier run of the test may have left it.
    let _ = std::fs::remove_file(&settings);
    let saved = || std::fs::read_to_string(&settings).unwrap_or_default();
    let (shown, hidden) =
        ((Some(Availability::Active), true), (Some(Availability::Enabled), false));

    let mut reader = start(&settings);
    assert_eq!(square_and_keys(&reader), shown, "the first time");
    reader.send(choose(Command::Legend));
    assert_eq!(square_and_keys(&reader), hidden, "a click hides it");
    let with_choice = saved();

    let mut reader = start(&settings);
    assert_eq!(square_and_keys(&reader), hidden, "the next time");
    reader.send(choose(Command::Legend));
    assert_eq!(square_and_keys(&reader), shown, "a second click shows it");
    assert!(with_choice.len() > saved().len(), "the choice is written only while it is hidden");
}

/// Back is the legend's first entry on every page over Arrange, and a click on it goes back.
#[test]
fn back_is_the_legends_first_entry_and_a_click_on_it_goes_back() {
    let mut reader = on_clip();
    let first = reader.legend_entries().first().map(|(_, title)| *title);
    assert_eq!(first, Some(ActionTitle::BACK));
    assert!(reader.click_legend(ActionTitle::BACK));
    assert!(is_on_arrange(&reader));
}

/// The legend changes with the cursor and leaves out what a click on the page does: on a dropdown neither adjust nor
/// clear is there, on a number typed both are.
#[test]
fn the_legend_leaves_out_what_a_dropdown_does() {
    let mut reader = on_scene();
    for (field, is_offered) in [(MSG_GROOVE_LABEL, false), (MSG_REPEAT_LABEL, true)] {
        assert!(reader.move_to(field), "the scene has {field}");
        let titles: Vec<&str> =
            reader.legend_entries().into_iter().map(|(_, title)| title).collect();
        for title in [ActionTitle::ADJUST, ActionTitle::CLEAR] {
            assert_eq!(titles.contains(&title), is_offered, "{field}: {title} in {titles:?}");
        }
    }
}
