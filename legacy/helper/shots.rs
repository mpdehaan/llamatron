// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The documents' screenshots: each shot's set, the keys that reach its screen, the SVG written, and the lines that changed.

use std::process::ExitCode;

use llamatron_exporters::constants::export_kinds;
use llamatron_model::constants::problem_keys;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::{arp, chords, timing};
use llamatron_screen_reader::reader::{
    can_go_down_to, can_go_down_to_button, can_go_right_to, can_go_to_cell, can_go_to_name,
    can_press_to_label, can_press_to_line, can_turn_to_tab, Screen,
};
use llamatron_session::constants::spec::SONG;
use llamatron_strings::text::{labels, messages, synths};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::effects;
use llamatron_synthesis::synth::{amp, envelopes, filters, modulators, oscillators};
use llamatron_tracker::constants::svg::SCREENSHOT_TITLE;
use llamatron_tracker::keys::constants::keys;

use super::edits::{HOME_SHOWN, HOME_VARIABLE, SHOT_COLUMNS, SHOT_ROWS, VERSION_PLACEHOLDER};
use super::{screen_names, MISUSED, NO_BREAK_SPACE};
use crate::constants::commands;

/// The most rows a screenshot is taken at.
const MOST_SHOT_ROWS: usize = 50;

/// What a screen shows, line by line, its blank lines left out, so that two heights of one screen compare.
fn shown_lines(tracker: &llamatron_tracker::main::tracker::Tracker) -> Vec<String> {
    let mut lines = Vec::new();
    for line in crate::key_walk::composed(tracker) {
        let pieces: Vec<&str> = line.iter().map(|(piece, _)| piece.as_str()).collect();
        let shown = pieces.concat().trim().to_string();
        if !shown.is_empty() {
            lines.push(shown);
        }
    }
    lines
}

/// Give the screen the fewest rows, from a screenshot's usual to its most, at which it shows all it would show with
/// more, so that nothing in a screenshot is cut: a page cut to fit, as a tab box taller than the screen is, gets the
/// rows it needs, and so does a list or a grid that scrolls. A page that would show still more past the most rows
/// keeps the usual rows.
fn show_everything(tracker: &mut llamatron_tracker::main::tracker::Tracker) {
    tracker.resize(SHOT_COLUMNS, MOST_SHOT_ROWS + 1);
    let everything = shown_lines(tracker);
    for rows in SHOT_ROWS..=MOST_SHOT_ROWS {
        tracker.resize(SHOT_COLUMNS, rows);
        if shown_lines(tracker) == everything {
            return;
        }
    }
    tracker.resize(SHOT_COLUMNS, SHOT_ROWS);
}

/// A composed screen with the home folder written as `~`, read from the environment.
pub(super) fn home_hidden(screen: Vec<Vec<(String, String)>>) -> Vec<Vec<(String, String)>> {
    match std::env::var(HOME_VARIABLE) {
        Ok(home) => with_folder_shown_as_home(screen, &home),
        Err(_) => screen,
    }
}

/// A composed screen with a folder written as `~` wherever a path shows it, each line padded at its end with the
/// cells the path gave up, so that every line keeps its width.
pub(super) fn with_folder_shown_as_home(
    screen: Vec<Vec<(String, String)>>,
    home: &str,
) -> Vec<Vec<(String, String)>> {
    if home.is_empty() {
        return screen;
    }
    let given_up = home
        .chars()
        .count()
        .saturating_sub(HOME_SHOWN.chars().count());
    screen
        .into_iter()
        .map(|mut line| {
            let mut hidden = 0;
            for (text, _) in line.iter_mut() {
                hidden += text.matches(home).count();
                *text = text.replace(home, HOME_SHOWN);
            }
            if let Some((text, _)) = line.last_mut() {
                text.push_str(&" ".repeat(hidden * given_up));
            }
            line
        })
        .collect()
}

/// The set most shots show, and the others' sets, from the top folder.
pub(super) const SHOT_SET: &str = "examples/by_genre/electronic/minimal_techno.yml";
pub(super) const ARP_SET: &str = "examples/learning/15_complex_gifts.yml";
pub(super) const SWELL_SET: &str = "examples/learning/14_bolero_swell.yml";
pub(super) const PROGRESSION_SET: &str = "examples/learning/06_chord_progression_generator.yml";
pub(super) const HOCKET_SET: &str = "examples/learning/17_hocket_shanty.yml";
pub(super) const DRIFT_SET: &str = "examples/by_genre/rock/volcano.yml";
pub(super) const DENSITY_SET: &str = "examples/by_genre/electronic/edm_density.yml";
pub(super) const GLIDE_SET: &str = "examples/learning/12_acid_glide.yml";

/// One screenshot: its file's name, the set it shows, the keys that reach its page from the main screen, and the moves
/// that then find its place on the page by what the page shows.
pub(super) struct Shot {
    name: String,
    set: &'static str,
    keys: Vec<String>,
    instrument: Option<String>,
    reach: Vec<ShotMove>,
}

/// A move a shot makes on its page, each found by a name the page shows and never by counting keys; the shared
/// screen reader makes every move, as the tests' moves are made.
#[derive(Clone, Copy, Debug)]
pub(super) enum ShotMove {
    /// From the row of tabs, Right to the tab of a drawn name, then Down to its first field.
    Tab(&'static str),
    /// From the row of tabs, Right to the tab of a drawn name, then Down to the field of a label on it.
    NamedTab(&'static str, &'static str),
    /// From inside a tab box, PgDn to the tab of a drawn name, the cursor staying in the box.
    PageTo(&'static str),
    /// Down to the field of a label.
    Field(&'static str),
    /// From the top, Down to the list row that shows a name as words of its own.
    Row(&'static str),
    /// Down a grid to the row labeled with a text, as the pattern editor's rows view labels its rows.
    Label(&'static str),
    /// A key pressed, such as Space on an Enabled field or ENTER on a row.
    Press(&'static str),
    /// PgDn from heading to heading to the section of a name.
    Section(&'static str),
    /// Right until the cursor's row starts with a text.
    RightTo(&'static str),
    /// Down until the button of a name is under the cursor.
    Button(&'static str),
    /// On Arrange, to the name of the track of a name.
    Track(&'static str),
    /// On Arrange, to the cell of a scene and a track.
    Cell(&'static str, &'static str),
}

/// The set of the built-in synths' screenshots: an instrument on each engine, and a lead using every part.
pub(super) const SYNTH_SET: &str = "development/comparisons/sets/synths.yml";

/// Find a shot's place on its page: the instrument of its track, where it shows one, then each of its moves in order.
fn reach_place(
    tracker: &mut llamatron_tracker::main::tracker::Tracker,
    shot: &Shot,
) -> Result<(), String> {
    if let Some(track) = &shot.instrument {
        let arrived = can_go_to_cell(tracker, track, track);
        reached(tracker, arrived, track)?;
        press_and_draw(tracker, keys::ENTER);
        press_and_draw(tracker, screen_names::I);
    }
    for reach in &shot.reach {
        make_move(tracker, *reach)?;
    }
    Ok(())
}

/// Make one move on a shot's page.
fn make_move(
    tracker: &mut llamatron_tracker::main::tracker::Tracker,
    reach: ShotMove,
) -> Result<(), String> {
    let arrived = match reach {
        ShotMove::Tab(tab) => {
            can_turn_to_tab(tracker, keys::RIGHT, tab) && go_into_tab(tracker, "")
        }
        ShotMove::NamedTab(tab, field) => {
            can_turn_to_tab(tracker, keys::RIGHT, tab) && go_into_tab(tracker, field)
        }
        ShotMove::PageTo(tab) => can_turn_to_tab(tracker, keys::PAGEDOWN, tab),
        ShotMove::Field(label) => can_go_down_to(tracker, label),
        ShotMove::Row(name) => can_go_to_name(tracker, name),
        ShotMove::Label(label) => can_press_to_label(tracker, keys::DOWN, label),
        ShotMove::Press(key) => {
            press_and_draw(tracker, key);
            true
        }
        ShotMove::Section(heading) => can_press_to_line(tracker, keys::PAGEDOWN, heading),
        ShotMove::RightTo(text) => can_go_right_to(tracker, text),
        ShotMove::Button(name) => can_go_down_to_button(tracker, name),
        ShotMove::Track(name) => can_go_to_cell(tracker, name, name),
        ShotMove::Cell(scene, track) => can_go_to_cell(tracker, scene, track),
    };
    reached(tracker, arrived, &format!("{reach:?}"))
}

/// From the row of tabs, Down into the tab turned to: to a field of it, or to its first field where none is named.
fn go_into_tab(tracker: &mut llamatron_tracker::main::tracker::Tracker, field: &str) -> bool {
    if field.is_empty() {
        press_and_draw(tracker, keys::DOWN);
        return true;
    }
    can_go_down_to(tracker, field)
}

/// A move's outcome: where it did not arrive, what it sought and the screen it stopped at.
fn reached(
    tracker: &llamatron_tracker::main::tracker::Tracker,
    arrived: bool,
    sought: &str,
) -> Result<(), String> {
    if arrived {
        return Ok(());
    }
    Err(format!(
        "{sought} is not reached: {:#?}",
        Screen::of(tracker).lines()
    ))
}

/// Press a key as a person does, and draw the screen it leaves at the shots' size.
fn press_and_draw(tracker: &mut llamatron_tracker::main::tracker::Tracker, key: &str) {
    tracker.press(&llamatron_tracker::keys::shown::pressed_key(key));
    crate::key_walk::composed(tracker);
}

/// A step of the keys that reach a shot's screen from the main screen.
enum Leg {
    /// Keys pressed in order.
    Keys(&'static [&'static str]),
    /// The Patterns page searched for the bass line the pattern editor's shots show; a Row move then finds its row.
    BassLine,
    /// The Generators page searched for a name; a Row move then finds the generator's own row among those found.
    Generator(&'static str),
}

/// How a shot's screen is reached from the main screen: by steps, or by opening the Instrument side of a track of the
/// synths' set.
enum ShotPath {
    Legs(&'static [Leg]),
    Instrument(&'static str),
}

/// One of the documents' screenshots in the table: its file's name, its set, how its page is reached, and the moves
/// that then find its place on the page.
struct ShotEntry {
    name: &'static str,
    set: &'static str,
    route: ShotPath,
    reach: &'static [ShotMove],
}

/// A shot reached by steps alone.
const fn shot(name: &'static str, set: &'static str, legs: &'static [Leg]) -> ShotEntry {
    ShotEntry {
        name,
        set,
        route: ShotPath::Legs(legs),
        reach: &[],
    }
}

/// A shot reached by steps, then moved on the page it reaches.
const fn moved_shot(
    name: &'static str,
    set: &'static str,
    legs: &'static [Leg],
    reach: &'static [ShotMove],
) -> ShotEntry {
    ShotEntry {
        name,
        set,
        route: ShotPath::Legs(legs),
        reach,
    }
}

/// Arrange, where a move to a track or a cell by name starts.
const ARRANGE_CORNER: &[Leg] = &[Leg::Keys(&[keys::A])];
/// The bass line the pattern editor's shots show, found among the Patterns page's search and opened.
const OPEN_BASS_LINE: &[ShotMove] = &[
    ShotMove::Row(screen_names::BASS_LINE),
    ShotMove::Press(keys::ENTER),
];

/// A shot of an instrument of the synths' set, moved on its page, such as to the tab whose first field is named.
const fn synth(
    name: &'static str,
    instrument: &'static str,
    reach: &'static [ShotMove],
) -> ShotEntry {
    ShotEntry {
        name,
        set: SYNTH_SET,
        route: ShotPath::Instrument(instrument),
        reach,
    }
}

/// Where a kind's types are shown: each on its own track, named for the type, as oscillators are; or each chosen in
/// the first field of the kind's tab on one track, as a person tries one envelope after another.
#[derive(Clone, Copy)]
enum ShownOn {
    OwnTrack,
    ChosenOn(&'static str),
}

/// A kind of synth part whose every registered type has a screenshot of its settings: the shot is named by the kind's
/// prefix and the type's name (`effect_tape`), and is taken on the Instrument page's tab of the kind.
struct PartKind {
    shot_prefix: &'static str,
    types: fn() -> Vec<(&'static str, &'static str)>,
    tab: &'static str,
    shown_on: ShownOn,
}

/// Every kind of synth part a page offers, in the Instrument page's order of tabs.
const PART_KINDS: [PartKind; 6] = [
    PartKind {
        shot_prefix: screen_names::OSCILLATORS_SHOT,
        types: oscillators::offered,
        tab: synths::MSG_OSCILLATORS_TAB,
        shown_on: ShownOn::OwnTrack,
    },
    PartKind {
        shot_prefix: screen_names::ENVELOPE_SHOT,
        types: envelopes::offered,
        tab: synths::MSG_ENVELOPES_TAB,
        shown_on: ShownOn::ChosenOn(screen_names::BASIC_TRACK),
    },
    PartKind {
        shot_prefix: screen_names::MODULATOR_SHOT,
        types: modulators::offered,
        tab: synths::MSG_LFOS_TAB,
        shown_on: ShownOn::ChosenOn(screen_names::BASIC_TRACK),
    },
    PartKind {
        shot_prefix: screen_names::FILTER_SHOT,
        types: filters::offered,
        tab: synths::MSG_FILTER_TAB,
        shown_on: ShownOn::ChosenOn(screen_names::BASIC_TRACK),
    },
    PartKind {
        shot_prefix: screen_names::AMP_SHOT,
        types: amp::offered,
        tab: synths::MSG_AMP_TAB,
        shown_on: ShownOn::ChosenOn(screen_names::BASIC_TRACK),
    },
    PartKind {
        shot_prefix: screen_names::EFFECT_SHOT,
        types: effects::offered,
        tab: synths::MSG_FX_TAB,
        shown_on: ShownOn::ChosenOn(screen_names::BASIC_TRACK),
    },
];

/// The word between a shot's prefix and its type's name, and between the words of a track named for a type.
const SHOT_JOIN: &str = "_";
const TRACK_JOIN: &str = " ";

/// Each of the documents' screenshots, as the retired tool took them; the song wizard's wait for the wizard.
const SHOTS: &[ShotEntry] = &[
    shot(screen_names::MAIN, SHOT_SET, &[]),
    shot(
        screen_names::FILE,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::F])],
    ),
    shot(
        file_format::SetSectionWords::SONGS,
        SHOT_SET,
        &[Leg::Keys(&[export_kinds::S])],
    ),
    shot(
        SONG,
        SHOT_SET,
        &[Leg::Keys(&[export_kinds::S, keys::ENTER])],
    ),
    shot(
        file_format::SetSectionWords::SCALES,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::Z])],
    ),
    shot(
        file_format::SongWords::SCALE,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::Z, keys::ENTER])],
    ),
    shot(
        file_format::SetSectionWords::PATTERNS,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::P])],
    ),
    moved_shot(
        screen_names::PATTERN_EDITOR,
        SHOT_SET,
        &[Leg::BassLine],
        OPEN_BASS_LINE,
    ),
    moved_shot(
        screen_names::PATTERN_EDITOR_ROWS,
        SHOT_SET,
        &[Leg::BassLine],
        &[
            ShotMove::Row(screen_names::BASS_LINE),
            ShotMove::Press(keys::ENTER),
            ShotMove::Press(keys::TAB),
        ],
    ),
    // The rows view's Advanced section, opened with Space, Down going to its first row.
    moved_shot(
        screen_names::PATTERN_EDITOR_ADVANCED,
        SHOT_SET,
        &[Leg::BassLine],
        &[
            ShotMove::Row(screen_names::BASS_LINE),
            ShotMove::Press(keys::ENTER),
            ShotMove::Press(keys::TAB),
            ShotMove::Section(labels::MSG_ADVANCED_SECTION_NAME),
            ShotMove::Press(keys::SPACE),
            ShotMove::Label(labels::MSG_PROBABILITY_PATTERN_ROW_LABEL),
        ],
    ),
    // The Chord section's Chord row opens the Chord Selector, whose list of Common scales opens over it.
    moved_shot(
        screen_names::CHORD_SELECTOR,
        SHOT_SET,
        &[Leg::BassLine],
        &[
            ShotMove::Row(screen_names::BASS_LINE),
            ShotMove::Press(keys::ENTER),
            ShotMove::Press(keys::TAB),
            ShotMove::Section(labels::MSG_CHORD_SECTION_NAME),
            ShotMove::Press(keys::SPACE),
            ShotMove::Label(labels::MSG_CHORD_PATTERN_ROW_LABEL),
            ShotMove::Press(keys::ENTER),
            ShotMove::RightTo(messages::MSG_SCALE_NOT_BORROWED),
            ShotMove::Button(screen_names::COMMON_SCALES),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    moved_shot(
        screen_names::PATTERN_EDITOR_CC,
        SHOT_SET,
        &[Leg::BassLine],
        &[
            ShotMove::Row(screen_names::BASS_LINE),
            ShotMove::Press(keys::ENTER),
            ShotMove::Press(keys::TAB),
            ShotMove::Section(labels::MSG_CCS_SECTION_NAME),
            ShotMove::Press(keys::SPACE),
        ],
    ),
    moved_shot(
        screen_names::TRACK_EDITOR,
        SHOT_SET,
        ARRANGE_CORNER,
        &[
            ShotMove::Track(screen_names::BASS_TRACK),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    shot(
        file_format::FileLayout::GENERATORS,
        ARP_SET,
        &[Leg::Keys(&[screen_names::G])],
    ),
    moved_shot(
        screen_names::ARP_EDITOR,
        ARP_SET,
        &[Leg::Generator(screen_names::TRILL_IN_THIRDS)],
        &[
            ShotMove::Row(screen_names::TRILL_IN_THIRDS),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    // The arpeggiator's Offsets field opens the offsets editor.
    moved_shot(
        screen_names::OFFSETS_EDITOR,
        ARP_SET,
        &[Leg::Generator(screen_names::TRILL_IN_THIRDS)],
        &[
            ShotMove::Row(screen_names::TRILL_IN_THIRDS),
            ShotMove::Press(keys::ENTER),
            ShotMove::Field(arp::MSG_OFFSETS_LABEL),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    shot(
        file_format::SetSectionWords::GROOVES,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::V])],
    ),
    moved_shot(
        screen_names::GROOVE_EDITOR,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::V])],
        &[
            ShotMove::Row(screen_names::SWING_GROOVE),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    shot(screen_names::ARRANGE, SHOT_SET, &[Leg::Keys(&[keys::A])]),
    shot(
        screen_names::ARRANGE_DETAILS,
        DRIFT_SET,
        &[Leg::Keys(&[keys::A, keys::D])],
    ),
    // The rhythm track's cell in the scene "picking", the details locked open there, and Tab into them.
    moved_shot(
        screen_names::ARRANGE_DETAILS_LOCKED,
        DRIFT_SET,
        ARRANGE_CORNER,
        &[
            ShotMove::Cell(screen_names::PICKING_SCENE, screen_names::RHYTHM_TRACK),
            ShotMove::Press(file_format::GateModifier::DOTTED),
            ShotMove::Press(keys::TAB),
        ],
    ),
    shot(
        commands::SCENE_VIEW,
        DENSITY_SET,
        &[Leg::Keys(&[keys::A, keys::W])],
    ),
    shot(
        screen_names::SCENE_VIEW_PLAYED,
        DENSITY_SET,
        &[Leg::Keys(&[keys::A, keys::W, keys::W])],
    ),
    shot(
        problem_keys::SCENE,
        SHOT_SET,
        &[Leg::Keys(&[keys::A, keys::ENTER])],
    ),
    moved_shot(
        problem_keys::CLIP,
        SHOT_SET,
        ARRANGE_CORNER,
        &[
            ShotMove::Cell(screen_names::FLOOR_SCENE, screen_names::KICK_TRACK),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    // The first scene's page, on its Velocity tab and its Shapes tab, found by their names.
    moved_shot(
        screen_names::SCENE_SWELL,
        SWELL_SET,
        &[Leg::Keys(&[keys::A, keys::ENTER, keys::TAB])],
        &[ShotMove::PageTo(labels::MSG_VELOCITY_TAB)],
    ),
    moved_shot(
        screen_names::SCENE_DENSITY,
        DENSITY_SET,
        &[Leg::Keys(&[keys::A, keys::ENTER, keys::TAB])],
        &[ShotMove::PageTo(labels::MSG_SHAPES_TAB)],
    ),
    moved_shot(
        screen_names::INSTRUMENT_EDITOR,
        SHOT_SET,
        ARRANGE_CORNER,
        &[
            ShotMove::Track(screen_names::BASS_TRACK),
            ShotMove::Press(keys::ENTER),
            ShotMove::Press(screen_names::I),
        ],
    ),
    // The instrument page with the cursor on Engine, the field that chooses a built-in synth, first on its tab.
    synth(
        screen_names::SYNTH_ENGINE_FIELD,
        screen_names::BASIC_TRACK,
        &[ShotMove::NamedTab(
            synths::MSG_INSTRUMENT_SETTINGS_TAB,
            synths::MSG_ENGINE_LABEL,
        )],
    ),
    synth(
        screen_names::SYNTH_OSCILLATORS,
        screen_names::LEAD,
        &[ShotMove::Tab(synths::MSG_OSCILLATORS_TAB)],
    ),
    synth(
        screen_names::SYNTH_ENVELOPES,
        screen_names::LEAD,
        &[ShotMove::Tab(synths::MSG_ENVELOPES_TAB)],
    ),
    synth(
        screen_names::SYNTH_LFOS,
        screen_names::LEAD,
        &[ShotMove::Tab(synths::MSG_LFOS_TAB)],
    ),
    synth(
        screen_names::SYNTH_FILTER,
        screen_names::LEAD,
        &[ShotMove::Tab(synths::MSG_FILTER_TAB)],
    ),
    synth(
        screen_names::SYNTH_EFFECTS,
        screen_names::LEAD,
        &[ShotMove::Tab(synths::MSG_FX_TAB)],
    ),
    synth(
        screen_names::SYNTH_MATRIX,
        screen_names::LEAD,
        &[ShotMove::Tab(synths::MSG_MATRIX_TAB)],
    ),
    moved_shot(
        screen_names::CHORDS_GENERATOR,
        PROGRESSION_SET,
        &[Leg::Generator(file_format::NamedProgressionWords::POP)],
        &[
            ShotMove::Row(file_format::NamedProgressionWords::POP),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    // The chords generator's Chords field opens the chords editor.
    moved_shot(
        screen_names::CHORDS_EDITOR,
        PROGRESSION_SET,
        &[Leg::Generator(file_format::NamedProgressionWords::POP)],
        &[
            ShotMove::Row(file_format::NamedProgressionWords::POP),
            ShotMove::Press(keys::ENTER),
            ShotMove::Field(chords::MSG_LABEL),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    moved_shot(
        screen_names::DRIFT_EDITOR,
        DRIFT_SET,
        &[Leg::Generator(screen_names::CLIMB)],
        &[
            ShotMove::Row(screen_names::CLIMB),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    moved_shot(
        screen_names::HOCKET_EDITOR,
        HOCKET_SET,
        &[Leg::Generator(screen_names::TRADE)],
        &[
            ShotMove::Row(screen_names::TRADE),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    moved_shot(
        screen_names::SHAPES_EDITOR,
        SWELL_SET,
        &[Leg::Generator(generators::HITS)],
        &[
            ShotMove::Row(generators::HITS),
            ShotMove::Press(keys::ENTER),
        ],
    ),
    // A clip's Timing tab: the acid track's clip in the scene "five steps", its row of tabs, and the tab named Timing.
    moved_shot(
        screen_names::TIMING_EDITOR,
        GLIDE_SET,
        ARRANGE_CORNER,
        &[
            ShotMove::Cell(screen_names::FIVE_STEPS_SCENE, screen_names::ACID_TRACK),
            ShotMove::Press(keys::ENTER),
            ShotMove::Press(keys::TAB),
            ShotMove::NamedTab(timing::MSG_TAB_LABEL, labels::MSG_ENABLED_LABEL),
        ],
    ),
];

/// Each of the documents' screenshots, with the keys that reach it.
/// Every screenshot: the table's, then one of each type of every kind of synth part; or the first shot whose track the
/// synths' set does not hold.
pub(super) fn shots() -> Vec<Shot> {
    let mut shots = Vec::new();
    for entry in SHOTS {
        let (keys, instrument) = match &entry.route {
            ShotPath::Legs(legs) => (legs.iter().flat_map(leg_keys).collect(), None),
            ShotPath::Instrument(track) => (to_arrange_corner(), Some(track.to_string())),
        };
        shots.push(Shot {
            name: entry.name.to_string(),
            set: entry.set,
            keys,
            instrument,
            reach: entry.reach.to_vec(),
        });
    }
    for kind in &PART_KINDS {
        shots.extend(part_shots(kind));
    }
    shots
}

/// One screenshot of each type a kind of synth part offers, on the instrument of its track.
fn part_shots(kind: &PartKind) -> Vec<Shot> {
    let mut shots = Vec::new();
    for PartShot { name, track, shown } in part_shot_names(kind) {
        let mut reach = vec![ShotMove::Tab(kind.tab)];
        if let ShownOn::ChosenOn(_) = kind.shown_on {
            reach.extend([
                ShotMove::Press(keys::ENTER),
                ShotMove::Row(shown),
                ShotMove::Press(keys::ENTER),
            ]);
        }
        shots.push(Shot {
            name,
            set: SYNTH_SET,
            keys: to_arrange_corner(),
            instrument: Some(track),
            reach,
        });
    }
    shots
}

/// One type's screenshot: the shot's name, the synths' set's track it is taken on, and the type's name as its picker
/// shows it.
struct PartShot {
    name: String,
    track: String,
    shown: &'static str,
}

/// The keys of the route to Arrange's corner, where a move along the tracks' names starts.
fn to_arrange_corner() -> Vec<String> {
    ARRANGE_CORNER.iter().flat_map(leg_keys).collect()
}

/// The screenshot of each type a kind offers, the empty slot left out, since it has no settings.
fn part_shot_names(kind: &PartKind) -> Vec<PartShot> {
    let types = (kind.types)();
    let offered = types.into_iter().filter(|(name, _)| *name != spec::NONE);
    offered
        .map(|(name, shown)| part_shot_name(kind, name, shown))
        .collect()
}

/// The screenshot of one type of a kind: `effect_wow_flutter`, taken on the track the kind names, or on the track named
/// for the type with its underscores as spaces (`glitch computer`).
fn part_shot_name(kind: &PartKind, name: &str, shown: &'static str) -> PartShot {
    let track = match kind.shown_on {
        ShownOn::OwnTrack => name.replace(SHOT_JOIN, TRACK_JOIN),
        ShownOn::ChosenOn(track) => track.to_string(),
    };
    PartShot {
        name: [kind.shot_prefix, name].join(SHOT_JOIN),
        track,
        shown,
    }
}

/// The keys a step presses, in order.
fn leg_keys(leg: &Leg) -> Vec<String> {
    match leg {
        Leg::Keys(keys) => keys.iter().map(|key| key.to_string()).collect(),
        Leg::BassLine => searched(screen_names::P, screen_names::TUMBLE),
        Leg::Generator(name) => searched(screen_names::G, name),
    }
}

/// A list page opened by its key and searched for a text, ENTER keeping the cursor and showing every row again; a Row
/// move then finds the row of the name.
fn searched(page: &str, text: &str) -> Vec<String> {
    let mut pressed = vec![page.to_string(), keys::SLASH.to_string()];
    pressed.extend(text.chars().map(typed_key));
    pressed.push(keys::ENTER.to_string());
    pressed
}

/// The key that types a character: Space for a space, and the character itself for any other.
fn typed_key(character: char) -> String {
    if character == ' ' {
        keys::SPACE.to_string()
    } else {
        character.to_string()
    }
}

/// Take the documents' screenshots into a folder, docs/screenshots/ unless another is named: each shot's set opened from the
/// top folder, its keys pressed, and its screen written as an SVG named after the shot.
/// The SVG suffix of a screenshot, the element that holds a line's text, and the attribute that places it down the screen.
pub(super) const SHOT_SUFFIX: &str = ".svg";
/// The element that holds a line's text.
pub(super) const TEXT_ELEMENT: &str = screen_names::TEXT;
/// The attribute that places a line down the screen.
pub(super) const LINE_PLACE: &str = screen_names::Y;

/// A screenshot's lines as a person reads them, top to bottom: the texts drawn at each height, joined, their trailing
/// spaces cut; or none where the file is not a screenshot that reads.
pub(super) fn shot_lines(path: &std::path::Path) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(path).ok()?;
    let root = llamatron_exporters::xml::parse(&text).ok()?;
    let mut found = Vec::new();
    root.each(&mut found);
    let mut lines: Vec<(f64, String)> = Vec::new();
    for element in found
        .iter()
        .filter(|element| element.tag.ends_with(TEXT_ELEMENT))
    {
        let Some(height) = element
            .get(LINE_PLACE)
            .and_then(|place| place.parse::<f64>().ok())
        else {
            continue;
        };
        let drawn = element.text.clone().unwrap_or_default();
        match lines.iter_mut().find(|(at, _)| *at == height) {
            Some((_, line)) => line.push_str(&drawn),
            None => lines.push((height, drawn)),
        }
    }
    lines.sort_by(|first, second| first.0.total_cmp(&second.0));
    Some(
        lines
            .into_iter()
            .map(|(_, line)| line.replace(NO_BREAK_SPACE, " ").trim_end().to_string())
            .collect(),
    )
}

/// Print, for every screenshot in the folder after that differs from its copy in the folder before, the lines a person
/// sees change, each before and after, so that every change can be explained before the shots are committed.
pub(super) fn shot_changes(before: Option<&str>, after: Option<&str>) -> ExitCode {
    let (Some(before), Some(after)) = (before, after) else {
        eprintln!("usage: llamatron-helper show-screenshot-changes BEFORE AFTER");
        return ExitCode::from(MISUSED);
    };
    let Ok(entries) = std::fs::read_dir(after) else {
        eprintln!("llamatron-helper: cannot read {after}");
        return ExitCode::from(1);
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| name.ends_with(SHOT_SUFFIX))
        .collect();
    names.sort();
    for name in names {
        let (old, new) = (
            std::path::Path::new(before).join(&name),
            std::path::Path::new(after).join(&name),
        );
        if std::fs::read(&old).ok() == std::fs::read(&new).ok() {
            continue;
        }
        // A shot taken for the first time has no lines before.
        let old_lines = shot_lines(&old).unwrap_or_default();
        let Some(new_lines) = shot_lines(&new) else {
            println!("{name}: unreadable");
            continue;
        };
        let longest = old_lines.len().max(new_lines.len());
        let changed: Vec<usize> = (0..longest)
            .filter(|line| old_lines.get(*line) != new_lines.get(*line))
            .collect();
        if changed.is_empty() {
            println!(
                "{name}: no line a person sees changed; only the drawing's styles or places did"
            );
            continue;
        }
        println!("{name}: {} lines changed", changed.len());
        for line in changed {
            let shown = |lines: &[String]| lines.get(line).cloned().unwrap_or_default();
            println!("  line {} before: {}", line + 1, shown(&old_lines));
            println!("  line {} after:  {}", line + 1, shown(&new_lines));
        }
    }
    ExitCode::SUCCESS
}

pub(super) fn screenshots(folder: Option<&str>) -> ExitCode {
    let folder = folder.map_or_else(
        || {
            std::path::Path::new(screen_names::DOCUMENTS_FOLDER)
                .join(screen_names::SCREENSHOTS_FOLDER)
        },
        std::path::PathBuf::from,
    );
    for shot in shots() {
        // The set is opened by its whole path, as a person opens one, which the File page shows.
        let path =
            std::fs::canonicalize(shot.set).unwrap_or_else(|_| std::path::PathBuf::from(shot.set));
        let document = match llamatron_session::document::Document::open(&path) {
            Ok(document) => document,
            Err(problem) => {
                eprintln!("{}: {problem}", shot.set);
                return ExitCode::from(1);
            }
        };
        let mut tracker = llamatron_tracker::main::tracker::Tracker::new(document);
        tracker.app.session.fluidsynth_installed = true;
        tracker.resize(SHOT_COLUMNS, SHOT_ROWS);
        crate::key_walk::composed(&tracker);
        for key in &shot.keys {
            tracker.press(&llamatron_tracker::keys::shown::pressed_key(key));
            crate::key_walk::composed(&tracker);
        }
        if let Err(problem) = reach_place(&mut tracker, &shot) {
            eprintln!("{}: {problem}", shot.name);
            return ExitCode::from(1);
        }
        show_everything(&mut tracker);
        let screen = home_hidden(crate::key_walk::composed(&tracker));
        let unique_id = format!("terminal-{}", shot.name);
        let svg = llamatron_tracker::screen::svg::screen_svg(
            &screen,
            SHOT_COLUMNS,
            SCREENSHOT_TITLE,
            &unique_id,
        )
        .replace(
            llamatron_session::version::PROGRAM_VERSION,
            VERSION_PLACEHOLDER,
        );
        let path = folder.join(format!("{}.svg", shot.name));
        if let Err(problem) = std::fs::write(&path, svg) {
            eprintln!("{}: {problem}", path.display());
            return ExitCode::from(1);
        }
        println!("wrote {}", path.display());
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::screen_names::{
        DOCUMENTS_FOLDER as DOCUMENTS, PAGE_SUFFIX, SCREENSHOTS_FOLDER as SCREENSHOTS,
    };

    /// Whether a set's first song holds a track of a name.
    fn has_track(set: &Path, track: &str) -> bool {
        let text = std::fs::read_to_string(set).unwrap_or_default();
        let Ok(setlist) = Setlist::read_text(&text) else {
            return false;
        };
        let songs = setlist.song_names();
        let song = songs.first().and_then(|name| setlist.song(name));
        song.is_some_and(|song| song.track_names().contains(&track))
    }

    /// The repository's top folder, two above this crate's.
    fn top() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
    }

    /// The text of every page of the user guide under a folder and the folders in it.
    fn pages_under(folder: &Path, pages: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pages_under(&path, pages);
            } else if path.extension().is_some_and(|suffix| suffix == PAGE_SUFFIX) {
                pages.push(std::fs::read_to_string(&path).unwrap_or_default());
            }
        }
    }

    #[test]
    fn every_type_of_every_synth_part_has_a_screenshot_on_its_page_and_its_index() {
        let own_page_and_index = 2;
        let top = top();
        let mut pages = Vec::new();
        pages_under(&top.join(DOCUMENTS), &mut pages);
        for kind in &PART_KINDS {
            for PartShot {
                name: shot, track, ..
            } in part_shot_names(kind)
            {
                let set = top.join(SYNTH_SET);
                assert!(
                    has_track(&set, &track),
                    "{SYNTH_SET} has no track ({track}) for {shot}"
                );
                let file = format!("{shot}{SHOT_SUFFIX}");
                let taken = top.join(DOCUMENTS).join(SCREENSHOTS).join(&file);
                assert!(
                    taken.exists(),
                    "{shot} was never taken: make -f Makefile.dev shots"
                );
                let shown = [SCREENSHOTS, &file].join("/");
                let showing = pages.iter().filter(|page| page.contains(&shown)).count();
                assert!(
                    showing >= own_page_and_index,
                    "{shot} stands on {showing} pages, not its own and its kind's index"
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::with_folder_shown_as_home;

    /// A screen of one line, its pieces' styles left plain.
    fn line_of(pieces: &[&str]) -> Vec<Vec<(String, String)>> {
        vec![pieces
            .iter()
            .map(|piece| (piece.to_string(), String::new()))
            .collect()]
    }

    /// The text of a screen's one line.
    fn text_of(screen: &[Vec<(String, String)>]) -> String {
        screen[0].iter().map(|(text, _)| text.as_str()).collect()
    }

    #[test]
    fn a_shot_shows_the_home_folder_as_a_tilde_and_keeps_its_width() {
        let home = "/Users/someone";
        let path = format!("Path {home}/songs/first.yml");
        let room = "   ";
        let before = line_of(&[&path, room]);
        let width = text_of(&before).chars().count();
        let after = text_of(&with_folder_shown_as_home(before, home));
        assert!(!after.contains(home));
        assert!(after.starts_with("Path ~/songs/first.yml"));
        assert_eq!(after.chars().count(), width);
    }
}
