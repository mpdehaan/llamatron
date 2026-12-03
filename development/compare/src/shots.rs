// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The documents' screenshots: each shot's set, the keys that reach its screen, the SVG written, and the lines that changed.

use std::process::ExitCode;

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::svg::SCREENSHOT_TITLE;
use llamatron_names::{
    characters, command_names, export_kinds, file_format, fill, generator_names, keys,
    name_templates, problem_keys, spec,
};
use llamatron_strings::named;

use super::edits::{HOME_SHOWN, HOME_VARIABLE, SHOT_COLUMNS, SHOT_ROWS, VERSION_PLACEHOLDER};
use super::{screen_names, FIVE_TIMES, FOUR_TIMES, MISUSED, NO_BREAK_SPACE, SIX_TIMES};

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
pub(super) const ARP_SET: &str = "examples/learning/15_complex_gifts_chain.yml";
pub(super) const SWELL_SET: &str = "examples/learning/14_bolero_swell.yml";
pub(super) const PROGRESSION_SET: &str = "examples/learning/06_chord_progression_generator.yml";
pub(super) const HOCKET_SET: &str = "examples/learning/17_hocket_shanty.yml";
pub(super) const DRIFT_SET: &str = "examples/by_genre/rock/volcano.yml";
pub(super) const DENSITY_SET: &str = "examples/by_genre/electronic/edm_density.yml";
pub(super) const GLIDE_SET: &str = "examples/learning/12_acid_glide.yml";

/// One screenshot: its file's name, the set it shows, the keys that reach its screen from the main screen, and the place of
/// a settings page the cursor then goes to.
pub(super) struct Shot {
    name: &'static str,
    set: &'static str,
    keys: Vec<String>,
    reach: Option<Reach>,
}

/// A place of a settings page a shot goes to, by what the page says the cursor is on.
#[derive(Clone, Copy)]
pub(super) enum Reach {
    /// From the row of tabs, the tab whose first field is the one named.
    Tab(&'static str),
}

/// The set of the built-in synths' screenshots: an instrument on each engine, and a lead using every part.
pub(super) const SYNTH_SET: &str = "development/comparisons/sets/synths.yml";
/// The most tabs a shot tries before it gives up on finding its place.
pub(super) const MOST_TABS: usize = 16;
/// The first field of an instrument's Oscillators tab, which finds it.
pub(super) const OSCILLATORS_FIELD: &str = "Osc Type";
/// The first fields of the Envelopes and Filter tabs.
pub(super) const ENVELOPES_FIELD: &str = "Env 1 Type";
pub(super) const FILTER_FIELD: &str = "Filter Type";
/// The first field of the LFOs tab, the first LFO's type.
pub(super) const LFOS_FIELD: &str = "LFO 1 type";

/// Turn a settings page, its cursor on the row of tabs, to the tab whose first field is the one named: Down goes into the
/// tab under the cursor and the page says which field it reached; Up comes back to the row and Right moves along it.
pub(super) fn turn_to_tab(
    tracker: &mut llamatron_tracker::main::tracker::Tracker,
    first_field: &str,
) -> Result<(), String> {
    let mut tried = Vec::new();
    for _ in 0..MOST_TABS {
        press_and_draw(tracker, keys::DOWN);
        let drawn = tracker.screen_drawn();
        let place = drawn.map.place().trim();
        if is_tabs_field(place, first_field) {
            return Ok(());
        }
        tried.push(place.to_string());
        press_and_draw(tracker, keys::UP);
        press_and_draw(tracker, keys::RIGHT);
    }
    Err(format!(
        "no tab starting with the field {first_field}: the tabs tried start with {tried:?}"
    ))
}

/// Whether a place a settings page says its cursor is on is a tab's field of a name: the page names such a field after
/// its tab, since two tabs may hold fields of one name.
fn is_tabs_field(place: &str, field: &str) -> bool {
    let after_any_tab = named(
        name_templates::PLACE_IN_TAB,
        &[
            (fill::KIND, "".into()),
            (fill::TAB, "".into()),
            (fill::NAME, field.into()),
        ],
    );
    place.ends_with(after_any_tab.trim())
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
    /// A key pressed a number of times.
    Repeat(&'static str, usize),
    /// The bass line the pattern editor's shots show, found by the Patterns page's search.
    BassLine,
    /// A generator opened from the Generators page by searching for its name, then Down past the names found before it
    /// that hold the same text.
    Generator(&'static str, usize),
}

/// How a shot's screen is reached from the main screen: by steps, or by opening the Instrument side of a track of the
/// synths' set.
enum Route {
    Legs(&'static [Leg]),
    Instrument(&'static str),
}

/// One of the documents' screenshots in the table: its file's name, its set, how its screen is reached, and the place of
/// a settings page the cursor then goes to.
struct ShotEntry {
    name: &'static str,
    set: &'static str,
    route: Route,
    reach: Option<Reach>,
}

/// A shot reached by steps alone.
const fn shot(name: &'static str, set: &'static str, legs: &'static [Leg]) -> ShotEntry {
    ShotEntry {
        name,
        set,
        route: Route::Legs(legs),
        reach: None,
    }
}

/// A shot of an instrument of the synths' set, on the tab whose first field is named.
const fn synth(
    name: &'static str,
    instrument: &'static str,
    first_field: &'static str,
) -> ShotEntry {
    ShotEntry {
        name,
        set: SYNTH_SET,
        route: Route::Instrument(instrument),
        reach: Some(Reach::Tab(first_field)),
    }
}

/// The first field of an instrument's Engine tab, the field that chooses a built-in synth.
const ENGINE_FIELD: &str = "Engine";
/// The first fields of the Effects tab, and of the Mod Matrix table, headed by its first slot's number.
const EFFECTS_FIELD: &str = "FX 1";
const MATRIX_FIELD: &str = "1";
/// The instruments of the synths' set the parts are shown on: a lead using every part, and one for each envelope and
/// filter type.
const WOBBLE_LEAD: &str = "wobble lead";

/// Each of the documents' screenshots, as the retired tool took them; the song wizard's wait for the wizard.
const SHOTS: &[ShotEntry] = &[
    shot(screen_names::MAIN, SHOT_SET, &[]),
    shot(
        screen_names::FILE,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::F])],
    ),
    shot(
        file_format::Section::SONGS,
        SHOT_SET,
        &[Leg::Keys(&[export_kinds::S])],
    ),
    shot(
        spec::SONG,
        SHOT_SET,
        &[Leg::Keys(&[export_kinds::S, keys::ENTER])],
    ),
    shot(
        file_format::Section::SCALES,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::Z])],
    ),
    shot(
        file_format::SongSetting::SCALE,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::Z, keys::ENTER])],
    ),
    shot(
        file_format::Section::PATTERNS,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::P])],
    ),
    shot(screen_names::PATTERN_EDITOR, SHOT_SET, &[Leg::BassLine]),
    shot(
        screen_names::PATTERN_EDITOR_ROWS,
        SHOT_SET,
        &[Leg::BassLine, Leg::Keys(&[keys::TAB])],
    ),
    // PgDn jumps from heading to heading; Space opens the fifth, Advanced, and Down goes to its first row.
    shot(
        screen_names::PATTERN_EDITOR_ADVANCED,
        SHOT_SET,
        &[
            Leg::BassLine,
            Leg::Keys(&[keys::TAB]),
            Leg::Repeat(keys::PAGEDOWN, FOUR_TIMES),
            Leg::Keys(&[keys::SPACE, keys::DOWN]),
        ],
    ),
    // The Chord section's Chord row opens the Chord Selector, where Right four times reaches the scales and Down and
    // ENTER open the flyout of Common.
    shot(
        screen_names::CHORD_SELECTOR,
        SHOT_SET,
        &[
            Leg::BassLine,
            Leg::Keys(&[
                keys::TAB,
                keys::PAGEDOWN,
                keys::PAGEDOWN,
                keys::SPACE,
                keys::DOWN,
                keys::ENTER,
            ]),
            Leg::Repeat(keys::RIGHT, FOUR_TIMES),
            Leg::Keys(&[keys::DOWN, keys::ENTER]),
        ],
    ),
    shot(
        screen_names::PATTERN_EDITOR_CC,
        SHOT_SET,
        &[
            Leg::BassLine,
            Leg::Keys(&[keys::TAB]),
            Leg::Repeat(keys::PAGEDOWN, FIVE_TIMES),
            Leg::Keys(&[keys::SPACE, keys::DOWN]),
        ],
    ),
    // Up from the first scene's name reaches Arrange's corner, and Right the first track's name.
    shot(
        screen_names::TRACK_EDITOR,
        SHOT_SET,
        &[Leg::Keys(&[keys::A, keys::UP, keys::RIGHT, keys::ENTER])],
    ),
    shot(
        file_format::FileLayout::GENERATORS,
        ARP_SET,
        &[Leg::Keys(&[screen_names::G])],
    ),
    shot(
        screen_names::ARP_EDITOR,
        ARP_SET,
        &[Leg::Generator(screen_names::TRILL_IN_THIRDS, 0)],
    ),
    // Offsets is the sixth setting of an arpeggiator after its Name.
    shot(
        screen_names::OFFSETS_EDITOR,
        ARP_SET,
        &[
            Leg::Generator(screen_names::TRILL_IN_THIRDS, 0),
            Leg::Repeat(keys::DOWN, SIX_TIMES),
            Leg::Keys(&[keys::ENTER]),
        ],
    ),
    shot(
        screen_names::CHAIN_EDITOR,
        ARP_SET,
        &[Leg::Generator(screen_names::SHRED, 1)],
    ),
    shot(
        file_format::Section::GROOVES,
        SHOT_SET,
        &[Leg::Keys(&[screen_names::V])],
    ),
    shot(
        screen_names::GROOVE_EDITOR,
        SHOT_SET,
        &[Leg::Keys(&[
            screen_names::V,
            keys::DOWN,
            keys::DOWN,
            keys::ENTER,
        ])],
    ),
    shot(screen_names::ARRANGE, SHOT_SET, &[Leg::Keys(&[keys::A])]),
    shot(
        screen_names::ARRANGE_DETAILS,
        DRIFT_SET,
        &[Leg::Keys(&[keys::A, keys::D])],
    ),
    shot(
        screen_names::ARRANGE_DETAILS_LOCKED,
        DRIFT_SET,
        &[Leg::Keys(&[
            keys::A,
            file_format::GateModifier::DOTTED,
            keys::RIGHT,
            keys::DOWN,
            keys::TAB,
        ])],
    ),
    shot(
        command_names::SCENE_VIEW,
        DENSITY_SET,
        &[Leg::Keys(&[keys::A, screen_names::P])],
    ),
    shot(
        screen_names::SCENE_VIEW_PLAYED,
        DENSITY_SET,
        &[Leg::Keys(&[keys::A, screen_names::P, screen_names::V])],
    ),
    shot(
        problem_keys::SCENE,
        SHOT_SET,
        &[Leg::Keys(&[keys::A, keys::ENTER])],
    ),
    shot(
        problem_keys::CLIP,
        SHOT_SET,
        &[Leg::Keys(&[keys::A, keys::RIGHT, keys::ENTER])],
    ),
    // The Scene page's Velocity tab, the second, and Shapes, the fourth, gone into with Down.
    shot(
        screen_names::SCENE_SWELL,
        SWELL_SET,
        &[Leg::Keys(&[
            keys::A,
            keys::ENTER,
            keys::TAB,
            keys::RIGHT,
            keys::DOWN,
        ])],
    ),
    shot(
        screen_names::SCENE_DENSITY,
        DENSITY_SET,
        &[Leg::Keys(&[
            keys::A,
            keys::ENTER,
            keys::TAB,
            keys::RIGHT,
            keys::RIGHT,
            keys::RIGHT,
            keys::DOWN,
        ])],
    ),
    shot(
        screen_names::INSTRUMENT_EDITOR,
        SHOT_SET,
        &[Leg::Keys(&[
            keys::A,
            keys::UP,
            keys::RIGHT,
            keys::ENTER,
            screen_names::I,
        ])],
    ),
    // The instrument page with the cursor on Engine, the field that chooses a built-in synth, first on its tab.
    synth(
        screen_names::SYNTH_ENGINE_FIELD,
        file_format::OscillatorType::BASIC,
        ENGINE_FIELD,
    ),
    synth(
        screen_names::SYNTH_BASIC,
        file_format::OscillatorType::BASIC,
        OSCILLATORS_FIELD,
    ),
    synth(
        screen_names::SYNTH_SID,
        file_format::OscillatorType::SID,
        OSCILLATORS_FIELD,
    ),
    synth(
        screen_names::SYNTH_POCKET,
        file_format::OscillatorType::POCKET,
        OSCILLATORS_FIELD,
    ),
    synth(
        screen_names::SYNTH_OH3,
        file_format::SoundEngine::OH3,
        OSCILLATORS_FIELD,
    ),
    synth(
        screen_names::SYNTH_ASHEVILLE,
        file_format::OscillatorType::ASHEVILLE,
        OSCILLATORS_FIELD,
    ),
    synth(
        screen_names::SYNTH_MECHADRUM,
        screen_names::MECHADRUM,
        OSCILLATORS_FIELD,
    ),
    synth(
        screen_names::SYNTH_OSCILLATORS,
        WOBBLE_LEAD,
        OSCILLATORS_FIELD,
    ),
    synth(screen_names::SYNTH_ENVELOPES, WOBBLE_LEAD, ENVELOPES_FIELD),
    synth(screen_names::ENVELOPE_ADSR, "env adsr", ENVELOPES_FIELD),
    synth(screen_names::ENVELOPE_AR, "env ar", ENVELOPES_FIELD),
    synth(screen_names::ENVELOPE_ASR, "env asr", ENVELOPES_FIELD),
    synth(
        screen_names::ENVELOPE_SID_ADSR,
        "env sid adsr",
        ENVELOPES_FIELD,
    ),
    synth(
        screen_names::ENVELOPE_VACTROL,
        "env vactrol",
        ENVELOPES_FIELD,
    ),
    synth(
        screen_names::ENVELOPE_ACID_GATE,
        "env acid gate",
        ENVELOPES_FIELD,
    ),
    synth(
        screen_names::ENVELOPE_CHIP_STEPS,
        "env chip steps",
        ENVELOPES_FIELD,
    ),
    synth(screen_names::FILTER_LADDER, "filter ladder", FILTER_FIELD),
    synth(
        screen_names::FILTER_MULTIMODE,
        "filter multimode",
        FILTER_FIELD,
    ),
    synth(
        screen_names::FILTER_SALLEN_KEY,
        "filter sallen key",
        FILTER_FIELD,
    ),
    synth(screen_names::FILTER_DIODE, "filter diode", FILTER_FIELD),
    synth(screen_names::FILTER_OTA, "filter ota", FILTER_FIELD),
    synth(
        screen_names::FILTER_LOW_PASS_GATE,
        "filter low pass gate",
        FILTER_FIELD,
    ),
    synth(screen_names::SYNTH_LFOS, WOBBLE_LEAD, LFOS_FIELD),
    synth(screen_names::SYNTH_FILTER, WOBBLE_LEAD, FILTER_FIELD),
    synth(screen_names::SYNTH_EFFECTS, WOBBLE_LEAD, EFFECTS_FIELD),
    synth(screen_names::SYNTH_MATRIX, WOBBLE_LEAD, MATRIX_FIELD),
    shot(
        screen_names::CHORDS_GENERATOR,
        PROGRESSION_SET,
        &[Leg::Generator(file_format::NamedProgression::POP, 1)],
    ),
    // The fourth setting after the Name opens the chords editor.
    shot(
        screen_names::CHORDS_EDITOR,
        PROGRESSION_SET,
        &[
            Leg::Generator(file_format::NamedProgression::POP, 1),
            Leg::Repeat(keys::DOWN, FOUR_TIMES),
            Leg::Keys(&[keys::ENTER]),
        ],
    ),
    shot(
        screen_names::DRIFT_EDITOR,
        DRIFT_SET,
        &[Leg::Generator(generator_names::CLIMB, 0)],
    ),
    shot(
        screen_names::HOCKET_EDITOR,
        HOCKET_SET,
        &[Leg::Generator(screen_names::TRADE, 1)],
    ),
    shot(
        screen_names::SHAPES_EDITOR,
        SWELL_SET,
        &[Leg::Generator(generator_names::HITS, 1)],
    ),
    // A clip's Timing tab: the second scene's acid track's clip, the row of tabs, and Right to Timing.
    shot(
        screen_names::TIMING_EDITOR,
        GLIDE_SET,
        &[
            Leg::Keys(&[keys::A, keys::DOWN]),
            Leg::Repeat(keys::RIGHT, FOUR_TIMES),
            Leg::Keys(&[keys::ENTER, keys::TAB]),
            Leg::Repeat(keys::RIGHT, FIVE_TIMES),
        ],
    ),
    shot(
        screen_names::CHAIN_LIST,
        PROGRESSION_SET,
        &[
            Leg::Keys(&[keys::A]),
            Leg::Repeat(keys::DOWN, FIVE_TIMES),
            Leg::Repeat(keys::RIGHT, FIVE_TIMES),
            Leg::Keys(&[keys::ENTER, keys::TAB]),
            Leg::Repeat(keys::RIGHT, FOUR_TIMES),
        ],
    ),
];

/// Each of the documents' screenshots, with the keys that reach it.
pub(super) fn shots() -> Vec<Shot> {
    let mut shots = Vec::new();
    for entry in SHOTS {
        shots.push(Shot {
            name: entry.name,
            set: entry.set,
            keys: route_keys(&entry.route),
            reach: entry.reach,
        });
    }
    shots
}

/// The keys a route presses, in order.
fn route_keys(route: &Route) -> Vec<String> {
    match route {
        Route::Legs(legs) => legs.iter().flat_map(leg_keys).collect(),
        Route::Instrument(track) => instrument_keys(track),
    }
}

/// Up from the first scene's name to Arrange's corner, Right to a track's name, and its Instrument side.
fn instrument_keys(track: &str) -> Vec<String> {
    let mut pressed = vec![keys::A.to_string(), keys::UP.to_string()];
    let place = track_names_in(SYNTH_SET)
        .iter()
        .position(|name| name == track);
    pressed.extend(vec![keys::RIGHT.to_string(); place.unwrap_or(0) + 1]);
    pressed.extend([keys::ENTER.to_string(), screen_names::I.to_string()]);
    pressed
}

/// The tracks of a set's first song, or none for a set that does not read.
fn track_names_in(set: &str) -> Vec<String> {
    let text = std::fs::read_to_string(set).unwrap_or_default();
    let Ok(setlist) = Setlist::read_text(&text) else {
        return Vec::new();
    };
    let songs = setlist.song_names();
    let Some(song) = songs.first().and_then(|name| setlist.song(name)) else {
        return Vec::new();
    };
    song.track_names().into_iter().map(str::to_string).collect()
}

/// The keys a step presses, in order.
fn leg_keys(leg: &Leg) -> Vec<String> {
    match leg {
        Leg::Keys(keys) => keys.iter().map(|key| key.to_string()).collect(),
        Leg::Repeat(key, times) => vec![key.to_string(); *times],
        Leg::BassLine => searched(screen_names::P, screen_names::TUMBLE, 0),
        Leg::Generator(name, before) => searched(screen_names::G, name, *before),
    }
}

/// A list page opened by its key and searched for a name, Down past the names found before it that hold the same text,
/// and the name found opened.
fn searched(page: &str, name: &str, before: usize) -> Vec<String> {
    let mut pressed = vec![page.to_string(), keys::SLASH.to_string()];
    pressed.extend(name.chars().map(typed_key));
    pressed.extend(vec![keys::DOWN.to_string(); before]);
    pressed.extend([keys::ENTER.to_string(), keys::ENTER.to_string()]);
    pressed
}

/// The key that types a character: Space for a space, and the character itself for any other.
fn typed_key(character: char) -> String {
    if character == characters::SPACE {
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
        eprintln!("usage: llamatron-compare shot-changes BEFORE AFTER");
        return ExitCode::from(MISUSED);
    };
    let Ok(entries) = std::fs::read_dir(after) else {
        eprintln!("llamatron-compare: cannot read {after}");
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
    let folder = std::path::PathBuf::from(folder.unwrap_or("docs/screenshots"));
    llamatron_tracker::playback::realtime::backend::SENDING_ALLOWED
        .store(false, std::sync::atomic::Ordering::SeqCst);
    for shot in shots() {
        // The set is opened by its whole path, as a person opens one, which the File page shows.
        let path =
            std::fs::canonicalize(shot.set).unwrap_or_else(|_| std::path::PathBuf::from(shot.set));
        let document = match llamatron_tracker::document::Document::open(&path) {
            Ok(document) => document,
            Err(problem) => {
                eprintln!("{}: {problem}", shot.set);
                return ExitCode::from(1);
            }
        };
        let mut tracker = llamatron_tracker::main::tracker::Tracker::new(document);
        tracker.app.fluidsynth_installed = true;
        tracker.resize(SHOT_COLUMNS, SHOT_ROWS);
        crate::key_walk::composed(&tracker);
        for key in &shot.keys {
            tracker.press(&llamatron_tracker::keys::shown::pressed_key(key));
            crate::key_walk::composed(&tracker);
        }
        let reached = match shot.reach {
            Some(Reach::Tab(first_field)) => turn_to_tab(&mut tracker, first_field),
            None => Ok(()),
        };
        {
            if let Err(problem) = reached {
                eprintln!("{}: {problem}", shot.name);
                return ExitCode::from(1);
            }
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
            llamatron_tracker::version::PROGRAM_VERSION,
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
