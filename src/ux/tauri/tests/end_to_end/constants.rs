// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the page's tests find what they run, each path from this crate's folder.

/// The program that runs the page headless, the runner it is started with, and the built page it loads.
pub(crate) const HEADLESS_PAGE: &str = "web/headless_page.mjs";
pub(crate) const NODE: &str = "node";
pub(crate) const BUILT_PAGE: &str = "web/dist";
/// The folder in the scratch folder that Playwright's browsers are in, fetched by `make -f Makefile.dev
/// install-page-browser`, and the variable that tells it so.
pub(crate) const BROWSERS: &str = "../../../scratch/playwright-browsers";
pub(crate) const BROWSERS_VARIABLE: &str = "PLAYWRIGHT_BROWSERS_PATH";
/// How the file of a picture ends that shows nothing moving.
pub(crate) const PICTURE_END: &str = ".png";
/// The names the Roll's and the Kit's pictures on every glass color start with.
pub(crate) const ROLL_PICTURES: &str = "roll";
pub(crate) const KIT_PICTURES: &str = "kit";
/// A melodic pattern and a kit's pattern of the tests' set.
pub(crate) const MELODIC_PATTERN: &str = "bounce";
pub(crate) const KIT_PATTERN: &str = "busy beat";
/// A group of its patterns, and a text that the names of some of them have.
pub(crate) const PATTERN_GROUP: &str = "chords";
pub(crate) const PART_OF_PATTERN_NAMES: &str = "stab";
/// The end of a picture's name in the window's least size.
pub(crate) const LEAST_SIZE: &str = " least size";
/// What the box's boot does, by the page's names (`src/ux/tauri/web/src/shell/Boot.tsx`), which name its pictures
/// too: turning on, turning off, and off.
pub(crate) const BOOTING: &str = "boot";
pub(crate) const SHUTTING_DOWN: &str = "shutdown";
pub(crate) const OFF: &str = "off";
/// The most answers of the page a tour waits for until an instrument has rung out and been silent for a moment.
pub(crate) const MOST_ANSWERS_TO_SILENCE: usize = 1000;
/// Where the boot is stopped in each of its stages, at a third and two thirds of the way through.
pub(crate) const STOPS_A_STAGE: [u32; 2] = [1, 2];
/// The window the headless page opens in and the tours walk, the size of their pictures, as wide as most screens
/// (3958 A); the window's least size is the window program's (`least_window`).
pub(crate) const PICTURES_WINDOW: (u32, u32) = (1920, 1080);
/// The clicks in a row of a click and of a double click.
pub(crate) const SINGLE_CLICK: u32 = 1;
pub(crate) const DOUBLE_CLICK: u32 = 2;
/// The key that shows Arrange from any page.
pub(crate) const ARRANGE_KEY: &str = "Control+a";
/// The key that opens the window of the patterns.
pub(crate) const PATTERNS_KEY: &str = "Control+p";
/// What the type of a part on its tile is clicked by, after the title of the part's tab
/// (`src/ux/tauri/web/src/tests/reading.ts`).
pub(crate) const TYPE_OF_TAB: &str = " type";
/// The set's file name on the top bar, by its mark on the page (`src/ux/tauri/web/src/shell/TopBar.tsx`).
pub(crate) const NAMES: &str = "set-name";
/// The mark of a button lit on the page (`src/ux/tauri/web/src/widgets/ButtonBar.tsx`).
pub(crate) const LIT: &str = "lit";
/// Undo's key, by the web engine's name, which puts the set back as a test found it; and Redo's.
pub(crate) const UNDO: &str = "Control+z";
pub(crate) const REDO: &str = "Control+y";
/// The keys that show the next glass color, listen to the pattern shown, and add an item to a list.
pub(crate) const NEXT_GLASS: &str = "Control+k";
pub(crate) const LISTEN: &str = "l";
pub(crate) const ADD: &str = "Control+n";
/// The page's call for the lights (`src/ux/tauri/web/src/bridge.ts`), and the most answers of the page a test waits
/// for it, a frame each at least.
pub(crate) const LIGHTS_CALL: &str = "lights";
pub(crate) const MOST_ANSWERS: usize = 100;
/// ENTER, by the web engine's name, which answers a dialog with the answer the cursor is on.
pub(crate) const ENTER: &str = "Enter";
/// ESC, by the web engine's name, which puts a drag back.
pub(crate) const ESCAPE: &str = "Escape";
/// A key that does nothing, pressed so that the page shows what an input from outside it changed.
pub(crate) const NOTHING: &str = "Shift";
/// The arrows that move the cursor, by the web engine's names.
pub(crate) const UP: &str = "ArrowUp";
pub(crate) const DOWN: &str = "ArrowDown";
pub(crate) const LEFT: &str = "ArrowLeft";
pub(crate) const RIGHT: &str = "ArrowRight";
/// The key that shows the next tab, by the web engine's name.
pub(crate) const TAB: &str = "Tab";
/// The clipboard events the web engine raises for the system's Copy, Cut and Paste, in the order that leaves a clip
/// where it was.
pub(crate) const SYSTEM_ITEM_EVENTS: [&str; 3] = ["copy", "cut", "paste"];
/// The key that renames a list's row, as the web engine names it.
pub(crate) const RENAME: &str = "n";
/// The key that opens the Keyswitch Map on a track's page.
pub(crate) const KEYSWITCH_KEY: &str = "k";
/// The keys that open Manipulate and the window of the chord under the cursor on a pattern's page.
pub(crate) const MANIPULATE_KEY: &str = "m";
pub(crate) const CHORD_KEY: &str = "c";
/// The key that removes the step under the cursor on a pattern's page.
pub(crate) const REMOVE_STEP_KEY: &str = "d";
/// The key that offers the ready-made bars on an Accompaniment's Bar.
pub(crate) const READY_MADE_KEY: &str = "r";
/// The keys of Jump and of Insert, by the web engine's names.
pub(crate) const JUMP: &str = "j";
pub(crate) const INSERT: &str = "i";
/// The keys that make the glass's type a size larger and smaller, by the web engine's names, and the steps from its
/// first size to its largest, which makes a track's tallest tab taller than its glass in the window's least size, the
/// window never shorter.
pub(crate) const LARGER_TYPE: &str = "Control+=";
pub(crate) const SMALLER_TYPE: &str = "Control+-";
pub(crate) const STEPS_TO_THE_LARGEST_TYPE: usize = 5;

/// The page's call that asks what the window shows.
pub(crate) const DESCRIBE_CALL: &str = "describe";
/// A set with a drum voice pattern whose notes are in the drums' octave, and the pattern's name.
pub(crate) const DRUM_VOICE_SET: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../../examples/learning/09_groove.yml");
pub(crate) const DRUM_VOICE_PATTERN: &str = "kick_snare";
/// A set of many tracks, and one of its scenes in which more of them play one note together than a row has room for.
pub(crate) const MANY_TRACKS_SET: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../../examples/mashups/world/lagos_fugue.yml");
pub(crate) const MANY_TRACKS_SCENE: &str = "subject, higher";
/// The track of the tests' set whose clip opens a tune, one that plays no chords.
pub(crate) const TUNE_TRACK: &str = "lead";
