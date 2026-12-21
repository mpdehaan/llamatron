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
/// Where each page's picture is saved, in the scratch folder, never committed, and its kind of file.
pub(crate) const PICTURES: &str = "../../../scratch/pictures";
pub(crate) const PICTURE_EXTENSION: &str = "png";
/// The keys list's picture's name.
pub(crate) const KEYS_LIST_PICTURE: &str = "keys_list";
/// The picture's name of a choice field's dropdown open.
pub(crate) const DROPDOWN_PICTURE: &str = "dropdown";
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
/// The clicks in a row of a click and of a double click.
pub(crate) const SINGLE_CLICK: u32 = 1;
pub(crate) const DOUBLE_CLICK: u32 = 2;
/// The word naming a track's Instrument page among the pages the tour walks, after the track's name.
pub(crate) const INSTRUMENT_PAGE: &str = "instrument";
/// The key that shows Arrange from any page.
pub(crate) const ARRANGE_KEY: &str = "Control+a";
/// The set's file name, after the program's name, which is cut at its right where the bar is crowded.
pub(crate) const NAMES: &str = "set-name";
/// The mark of a button lit on the page (`src/ux/tauri/web/src/widgets/ButtonBar.tsx`).
pub(crate) const LIT: &str = "lit";
/// Undo's key, by the web engine's name, which puts the set back as a test found it.
pub(crate) const UNDO: &str = "Control+z";
/// The keys that show the next glass color, listen to the pattern shown, and add an item to a list.
pub(crate) const NEXT_GLASS: &str = "Control+k";
pub(crate) const LISTEN: &str = "l";
pub(crate) const ADD: &str = "a";
/// ENTER, by the web engine's name, which answers a dialog with the answer the cursor is on.
pub(crate) const ENTER: &str = "Enter";
/// ESC, by the web engine's name, which puts a drag back.
pub(crate) const ESCAPE: &str = "Escape";
/// The arrows that move the cursor, by the web engine's names.
pub(crate) const UP: &str = "ArrowUp";
pub(crate) const DOWN: &str = "ArrowDown";
pub(crate) const LEFT: &str = "ArrowLeft";
pub(crate) const RIGHT: &str = "ArrowRight";
/// The clipboard events the web engine raises for the system's Copy, Cut and Paste, in the order that leaves a clip
/// where it was.
pub(crate) const SYSTEM_ITEM_EVENTS: [&str; 3] = ["copy", "cut", "paste"];
/// The tabs of a track's page: as many clicks of a chevron as reach the last.
pub(crate) const TRACK_TABS: u32 = 9;
/// The key that renames a list's row, as the web engine names it.
pub(crate) const RENAME: &str = "n";
/// The keys that open the Chord dialog and the Keyswitch dialog on a pattern's Roll.
pub(crate) const CHORD_KEY: &str = "h";
pub(crate) const KEYSWITCH_KEY: &str = "k";
/// The key that opens Munge on a pattern's page.
pub(crate) const MUNGE_KEY: &str = "m";
/// The keys of Jump, and of Arrange's Insert, Copy and Paste, by the web engine's names.
pub(crate) const JUMP: &str = "j";
pub(crate) const INSERT: &str = "i";
pub(crate) const COPY: &str = "c";
pub(crate) const PASTE: &str = "v";
/// The pictures of the Chord dialog, its fly-out, the Keyswitch dialog, the Keyswitch Map and the map's note picker.
pub(crate) const CHORD_PICTURE: &str = "chord_dialog";
pub(crate) const FLYOUT_PICTURE: &str = "chord_dialog_flyout";
pub(crate) const KEYSWITCH_PICTURE: &str = "keyswitch_dialog";
pub(crate) const KEYSWITCH_MAP_PICTURE: &str = "keyswitch_map";
pub(crate) const NOTE_PICKER_PICTURE: &str = "keyswitch_map_note_picker";

/// The page's call that asks what the window shows.
pub(crate) const DESCRIBE_CALL: &str = "describe";
