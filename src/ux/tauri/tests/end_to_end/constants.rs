// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the page's tests find what they run, each path from this crate's folder.

/// The program that runs the page headless, the runner it is started with, and the built page it loads.
pub(crate) const HEADLESS_PAGE: &str = "web/headless_page.mjs";
pub(crate) const NODE: &str = "node";
pub(crate) const BUILT_PAGE: &str = "web/dist";
/// Where Playwright keeps its browsers, fetched by `make -f Makefile.dev test-page` into the scratch folder, and the
/// variable that tells it so.
pub(crate) const BROWSERS: &str = "../../../scratch/playwright-browsers";
pub(crate) const BROWSERS_VARIABLE: &str = "PLAYWRIGHT_BROWSERS_PATH";
/// The kind of file a picture is saved as.
pub(crate) const PICTURE_EXTENSION: &str = "png";
/// The names the Roll's, the Grid's and the Kit's pictures on every glass color start with.
pub(crate) const ROLL_PICTURES: &str = "roll";
pub(crate) const GRID_PICTURES: &str = "grid";
pub(crate) const KIT_PICTURES: &str = "kit";
/// The top bar's clock's name, as the door reports it, by its mark on the page
/// (`src/ux/tauri/web/src/shell/TopBar.tsx`).
pub(crate) const CLOCK: &str = "clock";
/// What the box's boot does, by the page's names (`src/ux/tauri/web/src/shell/Boot.tsx`), which name its pictures
/// too: turning on, turning off, and off.
pub(crate) const BOOTING: &str = "boot";
pub(crate) const SHUTTING_DOWN: &str = "shutdown";
pub(crate) const OFF: &str = "off";
/// The boot's pictures in each of its stages, at a third and two thirds of the way through.
pub(crate) const PICTURES_A_STAGE: [u32; 2] = [1, 2];
/// The window the headless page opens in and the tours walk, the size of their pictures, as wide as most screens
/// (3958 A); the window's least size is the window program's (`least_window`).
pub(crate) const PICTURES_WINDOW: (u32, u32) = (1920, 1080);
/// A window between the least size and the pictures', as a laptop's screen leaves room for.
pub(crate) const MIDDLE_WINDOW: (u32, u32) = (1380, 870);
/// The clicks in a row of a click and of a double click.
pub(crate) const SINGLE_CLICK: u32 = 1;
pub(crate) const DOUBLE_CLICK: u32 = 2;
/// The word naming a track's Instrument page among the pages the tour walks, after the track's name.
pub(crate) const INSTRUMENT_PAGE: &str = "instrument";
/// The key that shows Arrange from any page.
pub(crate) const ARRANGE_KEY: &str = "Control+a";
/// What the type of a part on its tile is clicked by, after the title of the part's tab
/// (`src/ux/tauri/web/src/end_to_end/reading.ts`).
pub(crate) const TYPE_OF_TAB: &str = " type";
/// The set's file name, after the program's name, which is cut at its right where the bar is crowded.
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
/// The tabs of a track's page: as many clicks of a chevron as reach the last.
pub(crate) const TRACK_TABS: usize = 9;
/// The key that renames a list's row, as the web engine names it.
pub(crate) const RENAME: &str = "n";
/// The keys that loop a scene and mute a track on Arrange.
pub(crate) const LOOP: &str = "l";
pub(crate) const MUTE: &str = "m";
/// The keys that open the Chord dialog and the Keyswitch dialog on a pattern's Roll.
pub(crate) const CHORD_KEY: &str = "h";
pub(crate) const KEYSWITCH_KEY: &str = "k";
/// The key that opens Manipulate on a pattern's page.
pub(crate) const MANIPULATE_KEY: &str = "m";
/// The key that picks up a row of a list, which the arrows then move.
pub(crate) const MOVE_ROW: &str = "m";
/// The key that offers the ready-made bars on an Accompaniment's Bar.
pub(crate) const READY_MADE_KEY: &str = "r";
/// The keys of Jump, and of Arrange's Insert, Copy and Paste, by the web engine's names.
pub(crate) const JUMP: &str = "j";
pub(crate) const INSERT: &str = "i";
pub(crate) const COPY: &str = "c";
pub(crate) const PASTE: &str = "v";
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
/// The track of the tests' set whose clip opens a tune, one that plays no chords.
pub(crate) const TUNE_TRACK: &str = "lead";
