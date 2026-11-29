// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The walk of every key on every page, which the crash sweep and the key map are built from.

use super::{characters, words, ExitCode, Write, MISUSED};

/// Where a walk of the program keeps its copies of the set.
pub(super) const EXPLORE_FOLDER: &str = "/tmp/claude/llamatron/explore";
/// The screen a walk of the program draws at.
pub(super) const EXPLORE_COLUMNS: usize = 80;
pub(super) const EXPLORE_ROWS: usize = 24;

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
    let mut explored = Vec::new();
    for set in sets {
        match llamatron_tracker::tour::explore(
            std::path::Path::new(set),
            &folder,
            EXPLORE_COLUMNS,
            EXPLORE_ROWS,
        ) {
            Ok(places) => explored.extend(places),
            Err(problem) => {
                eprintln!("{set}: {problem}");
                return ExitCode::from(1);
            }
        }
    }
    let mut pages: Vec<(String, usize)> = Vec::new();
    for place in &explored {
        match pages.iter_mut().find(|(page, _)| *page == place.page) {
            Some((_, count)) => *count += 1,
            None => pages.push((place.page.clone(), 1)),
        }
    }
    let panics: Vec<&llamatron_tracker::tour::Explored> = explored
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
    if panics.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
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
pub(super) const ANY_PLACE: &str = words::ANYWHERE;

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
        let explored = match llamatron_tracker::tour::explore(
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
