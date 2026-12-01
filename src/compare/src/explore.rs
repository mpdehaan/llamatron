// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The walk of every key on every page, which the crash sweep and the key map are built from.

use llamatron_names::command_names;

use super::{characters, ExitCode, Write, MISUSED};

/// Where a walk of the program keeps its copies of the set.
pub(super) const EXPLORE_FOLDER: &str = "/tmp/claude/llamatron/explore";
/// The screen a walk of the program draws at, and the wide one its layout is checked at too.
pub(super) const EXPLORE_COLUMNS: usize = 80;
pub(super) const EXPLORE_ROWS: usize = 24;
const WIDE_COLUMNS: usize = 160;
const WIDE_ROWS: usize = 50;

/// A screen's size in cells.
#[derive(Clone, Copy)]
struct Size {
    width: usize,
    height: usize,
}

/// Every place a walk of the program reaches on each set named, at a size, or why a set could not be walked.
fn walked(sets: &[&str], folder: &std::path::Path, size: Size) -> Result<Walk, String> {
    let mut walk = Walk::default();
    for set in sets {
        let path = std::path::Path::new(set);
        let places =
            llamatron_tracker::testing::tour::explore(path, folder, size.width, size.height)
                .map_err(|problem| format!("{set}: {problem}"))?;
        // Each set's walk is its own: a path of keys means another place on another set.
        walk.inert
            .extend(llamatron_tracker::testing::tour::inert_bindings(&places));
        walk.places.extend(places);
    }
    Ok(walk)
}

/// What a walk of the sets found: every place, and each binding a place offered that did nothing there.
#[derive(Default)]
struct Walk {
    places: Vec<llamatron_tracker::testing::tour::Explored>,
    inert: Vec<String>,
}

/// Walk the program on a set from the main screen, pressing every key every page offers at each kind of place, and say how
/// many places it reached, on which pages, and every key that panicked, with the keys that reach it.
pub(super) fn explore(set: Option<&str>) -> ExitCode {
    let Some(set) = set else {
        eprintln!("usage: llamatron-compare explore SET");
        return ExitCode::from(MISUSED);
    };
    // The places on every set named, separated by commas, are reported together.
    let sets: Vec<&str> = set.split(characters::LIST_SEPARATOR).collect();
    // The walk's copies of the set go where every working file of the project's tools goes.
    let folder = std::path::PathBuf::from(EXPLORE_FOLDER);
    if let Err(problem) = std::fs::create_dir_all(&folder) {
        eprintln!("{}: {problem}", folder.display());
        return ExitCode::from(1);
    }
    // A panic is a finding the walk records, not a message to print as it happens.
    std::panic::set_hook(Box::new(|_| {}));
    let small = Size {
        width: EXPLORE_COLUMNS,
        height: EXPLORE_ROWS,
    };
    let wide = Size {
        width: WIDE_COLUMNS,
        height: WIDE_ROWS,
    };
    let (walk, wide_walk) = match (walked(&sets, &folder, small), walked(&sets, &folder, wide)) {
        (Ok(walk), Ok(wide_walk)) => (walk, wide_walk),
        (Err(problem), _) | (_, Err(problem)) => {
            eprintln!("{problem}");
            return ExitCode::from(1);
        }
    };
    // A key counts as doing nothing only where it changed nothing at both sizes, since a change may fall outside what
    // the small screen shows.
    let inert: Vec<&String> = walk
        .inert
        .iter()
        .filter(|found| wide_walk.inert.contains(found))
        .collect();
    let widened = wide_walk.places;
    let explored = walk.places;
    let mut pages: Vec<(String, usize)> = Vec::new();
    for place in &explored {
        match pages.iter_mut().find(|(page, _)| *page == place.page) {
            Some((_, count)) => *count += 1,
            None => pages.push((place.page.clone(), 1)),
        }
    }
    let panics: Vec<&llamatron_tracker::testing::tour::Explored> = explored
        .iter()
        .filter(|place| place.panic.is_some())
        .collect();
    println!(
        "{} places on {} pages, {} panics",
        explored.len(),
        pages.len(),
        panics.len()
    );
    for (page, count) in &pages {
        println!("  {page}: {count}");
    }
    // EXPLORE_SHOW names a page whose places are listed, each with the keys that reach it, to see where a walk goes.
    if let Ok(shown) = std::env::var("EXPLORE_SHOW") {
        for place in explored.iter().filter(|place| place.page == shown) {
            println!("{shown} after {} [{}]", place.keys.join(" "), place.kind);
        }
    }
    for place in &panics {
        println!(
            "panic after {}: {}",
            place.keys.join(" "),
            place.panic.clone().unwrap_or_default()
        );
    }
    let layout_problems = layout_report(&explored, small) + layout_report(&widened, wide);
    // EXPLORE_SCREEN names the keys that reach a place, separated by spaces, whose screen is printed, to see what a layout
    // problem reported there looks like.
    if let Ok(keys) = std::env::var("EXPLORE_SCREEN") {
        let both = explored.iter().chain(&widened);
        for place in both.filter(|place| place.keys.join(" ") == keys) {
            for (number, line) in place.layer.iter().enumerate() {
                println!("layer {number:>2} |{line}|");
            }
            for segments in &place.screen {
                let line: String = segments.iter().map(|(text, _)| text.as_str()).collect();
                println!("|{line}|");
            }
        }
    }
    // A binding offered that left the screen as it was where it is offered, whose job does not end at an edge or a
    // limit, breaks UX.md's G2: a legend lists only keys that do something where the cursor is.
    for found in &inert {
        println!("{found}");
    }
    // A layout problem or a key that does nothing fails the walk as a panic does (.claude/rules/UX_DRAWING.md, "Layout
    // checks").
    if panics.is_empty() && layout_problems == 0 && inert.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// Report every kind of layout problem the walk's screens at a size show, once for each page, kind of place and problem,
/// with the keys that reach it and where on the screen it is; return how many it reported.
fn layout_report(explored: &[llamatron_tracker::testing::tour::Explored], size: Size) -> usize {
    let mut seen = std::collections::HashSet::new();
    for place in explored {
        let lines: Vec<String> = place
            .screen
            .iter()
            .map(|segments| segments.iter().map(|(text, _)| text.as_str()).collect())
            .collect();
        let mut found_here =
            llamatron_tracker::testing::layout_checks::overflows(&lines, size.width);
        found_here.extend(llamatron_tracker::testing::layout_checks::broken_joints(
            &place.layer,
            size.width,
        ));
        found_here.extend(llamatron_tracker::testing::layout_checks::extra_cursors(
            &place.layer,
        ));
        found_here.extend(llamatron_tracker::testing::layout_checks::undrawn_cursor(
            &place.screen,
            place.cursor,
        ));
        for found in found_here {
            let key = (place.page.clone(), place.kind.clone(), found.problem);
            if seen.insert(key) {
                println!(
                    "layout at {}x{}: {:?} on {} [{}] at line {}, cell {}, after {}",
                    size.width,
                    size.height,
                    found.problem,
                    place.page,
                    place.kind,
                    found.line,
                    found.cell,
                    place.keys.join(" ")
                );
            }
        }
    }
    seen.len()
}

/// What KEYMAP.md says of itself above the pages.
pub(super) const KEYMAP_HEADING: &str = "# Key Map

Written by `make keymap` from a walk of llamatron (`llamatron-compare keymap`); never edit it by hand. For
every page and dialog the walk reaches, it says what each key does with the cursor at each kind of place, as the page names
the place. The keys that work everywhere are listed once:

- `Ctrl+S` SAVE
- `Ctrl+O` OPEN
- `Ctrl+X` EXPORT
- `Ctrl+T` SILENCE
- `Ctrl+Z` UNDO
- `Ctrl+Y` REDO
- `F1` HELP
- `F3` ABOUT
- `Ctrl+C` QUIT NOW
";
/// A kind of place and the keys offered there, each the name its legend shows and what it does.
pub(super) type PlaceKeys = (String, Vec<(String, String)>);
/// What a place is called where its page names no kind of place.
pub(super) const ANY_PLACE: &str = command_names::ANYWHERE;

/// Write KEYMAP.md from a walk of the program on the sets named, separated by commas: each page's keys at each kind of place.
pub(super) fn keymap(sets: Option<&str>, out: Option<&str>) -> ExitCode {
    let (Some(sets), Some(out)) = (sets, out) else {
        eprintln!("usage: llamatron-compare keymap SET,SET OUT.md");
        return ExitCode::from(MISUSED);
    };
    let folder = std::path::PathBuf::from(EXPLORE_FOLDER);
    let _ = std::fs::create_dir_all(&folder);
    std::panic::set_hook(Box::new(|_| {}));
    // Each page's kinds of place in the order the walk first reached them, each with the keys it offered there.
    let mut pages: std::collections::BTreeMap<String, Vec<PlaceKeys>> =
        std::collections::BTreeMap::new();
    for set in sets.split(characters::LIST_SEPARATOR) {
        let explored = match llamatron_tracker::testing::tour::explore(
            std::path::Path::new(set),
            &folder,
            EXPLORE_COLUMNS,
            EXPLORE_ROWS,
        ) {
            Ok(explored) => explored,
            Err(problem) => {
                eprintln!("{set}: {problem}");
                return ExitCode::from(1);
            }
        };
        for place in explored
            .into_iter()
            .filter(|place| !place.offered.is_empty() && place.page != "(not ported)")
        {
            let kinds = pages.entry(place.page).or_default();
            let kind = if place.kind.trim().is_empty() {
                ANY_PLACE.to_string()
            } else {
                place.kind.trim().to_string()
            };
            if !kinds.iter().any(|(known, _)| *known == kind) {
                kinds.push((kind, place.offered));
            }
        }
    }
    let mut text = String::from(KEYMAP_HEADING);
    for (page, kinds) in &pages {
        let _ = write!(text, "\n\n## {page}\n\n");
        for (kind, keys) in kinds {
            let shown: Vec<String> = keys
                .iter()
                .map(|(key, what)| format!("`{key}` {what}"))
                .collect();
            let _ = writeln!(text, "- **{kind}**: {}", shown.join(" · "));
        }
    }
    if let Err(problem) = std::fs::write(out, text) {
        eprintln!("{out}: {problem}");
        return ExitCode::from(1);
    }
    println!("wrote {out}: {} pages", pages.len());
    ExitCode::SUCCESS
}
