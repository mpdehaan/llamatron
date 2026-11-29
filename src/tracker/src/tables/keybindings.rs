// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.

#![expect(
    non_snake_case,
    reason = "each page's bindings are a module named for the page's class, as the key map and F1 name it"
)]

/// The keys a binding answers to: one, several, or a key or keys each way for one that steps.
#[derive(Debug, PartialEq)]
pub enum Keys {
    One(&'static str),
    Many(&'static [&'static str]),
    Steps {
        back: &'static [&'static str],
        forward: &'static [&'static str],
    },
}

/// A binding: its keys, the name the legend shows for them, and what they are said to do.
#[derive(Debug, PartialEq)]
pub struct Binding {
    pub keys: Keys,
    pub name: &'static str,
    pub what: &'static str,
}

/// A class of bindings: its name, every binding in the order the F1 dialog lists them, and those the legend shows.
#[derive(Debug)]
pub struct KeyClass {
    pub name: &'static str,
    pub in_help: &'static [&'static Binding],
    pub in_legend: &'static [&'static Binding],
}

/// The keys by their names.
pub mod Key {
    pub const ENTER: &str = "enter";
    pub const TAB: &str = "tab";
    pub const SHIFT_TAB: &str = "shift+tab";
    pub const BACKSPACE: &str = "backspace";
    pub const DELETE: &str = "delete";
    pub const ESCAPE: &str = "escape";
    pub const SPACE: &str = "space";
    pub const UP: &str = "up";
    pub const DOWN: &str = "down";
    pub const LEFT: &str = "left";
    pub const RIGHT: &str = "right";
    pub const SHIFT_UP: &str = "shift+up";
    pub const SHIFT_DOWN: &str = "shift+down";
    pub const SHIFT_LEFT: &str = "shift+left";
    pub const SHIFT_RIGHT: &str = "shift+right";
    pub const HOME: &str = "home";
    pub const END: &str = "end";
    pub const PAGE_UP: &str = "pageup";
    pub const PAGE_DOWN: &str = "pagedown";
    pub const F1: &str = "f1";
    pub const F2: &str = "f2";
    pub const F3: &str = "f3";
    pub const F4: &str = "f4";
    pub const CTRL_O: &str = "ctrl+o";
    pub const CTRL_S: &str = "ctrl+s";
    pub const CTRL_X: &str = "ctrl+x";
    pub const CTRL_T: &str = "ctrl+t";
    pub const CTRL_C: &str = "ctrl+c";
    pub const CTRL_Y: &str = "ctrl+y";
    pub const CTRL_Z: &str = "ctrl+z";
    pub const A: &str = "a";
    pub const B: &str = "b";
    pub const C: &str = "c";
    pub const D: &str = "d";
    pub const E: &str = "e";
    pub const F: &str = "f";
    pub const G: &str = "g";
    pub const H: &str = "h";
    pub const I: &str = "i";
    pub const J: &str = "j";
    pub const K: &str = "k";
    pub const L: &str = "l";
    pub const M: &str = "m";
    pub const N: &str = "n";
    pub const O: &str = "o";
    pub const P: &str = "p";
    pub const Q: &str = "q";
    pub const R: &str = "r";
    pub const S: &str = "s";
    pub const T: &str = "t";
    pub const U: &str = "u";
    pub const V: &str = "v";
    pub const W: &str = "w";
    pub const X: &str = "x";
    pub const Y: &str = "y";
    pub const Z: &str = "z";
    pub const DIGIT_0: &str = "0";
    pub const DIGIT_1: &str = "1";
    pub const DIGIT_2: &str = "2";
    pub const DIGIT_3: &str = "3";
    pub const DIGIT_4: &str = "4";
    pub const DIGIT_5: &str = "5";
    pub const DIGIT_6: &str = "6";
    pub const DIGIT_7: &str = "7";
    pub const DIGIT_8: &str = "8";
    pub const DIGIT_9: &str = "9";
    pub const PLUS: &str = "+";
    pub const EQUALS: &str = "=";
    pub const MINUS: &str = "-";
    pub const SLASH: &str = "/";
    pub const PERIOD: &str = ".";
    pub const LEFT_BRACKET: &str = "[";
    pub const RIGHT_BRACKET: &str = "]";
}

/// What every page has: the keys that work everywhere, which the F1 dialog lists first, and Esc, which goes back.
pub mod Page {
    use super::{Binding, KeyClass, Keys};
    pub static ABOUT: Binding = Binding {
        keys: Keys::One("f3"),
        name: "F3",
        what: "ABOUT",
    };
    pub static BACK: Binding = Binding {
        keys: Keys::One("escape"),
        name: "ESC",
        what: "back",
    };
    pub static EXPORT: Binding = Binding {
        keys: Keys::One("ctrl+x"),
        name: "Ctrl+X",
        what: "EXPORT",
    };
    pub static HELP: Binding = Binding {
        keys: Keys::One("f1"),
        name: "F1",
        what: "HELP",
    };
    pub static OPEN_SET: Binding = Binding {
        keys: Keys::One("ctrl+o"),
        name: "Ctrl+O",
        what: "OPEN",
    };
    pub static QUIT_NOW: Binding = Binding {
        keys: Keys::One("ctrl+c"),
        name: "Ctrl+C",
        what: "QUIT NOW",
    };
    pub static REDO: Binding = Binding {
        keys: Keys::One("ctrl+y"),
        name: "Ctrl+Y",
        what: "REDO",
    };
    pub static SAVE: Binding = Binding {
        keys: Keys::One("ctrl+s"),
        name: "Ctrl+S",
        what: "SAVE",
    };
    pub static SILENCE: Binding = Binding {
        keys: Keys::One("ctrl+t"),
        name: "Ctrl+T",
        what: "SILENCE",
    };
    pub static UNDO: Binding = Binding {
        keys: Keys::One("ctrl+z"),
        name: "Ctrl+Z",
        what: "UNDO",
    };
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK];
    pub static IN_LEGEND: &[&Binding] = &[&BACK];
    pub static CLASS: KeyClass = KeyClass {
        name: "Page",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The main screen: a letter opens each page, the arrows and Enter do the same, and Q quits, here alone.
pub mod MainPage {
    pub use super::Page::ABOUT;
    use super::{Binding, KeyClass, Keys};
    pub static ARRANGE: Binding = Binding {
        keys: Keys::One("a"),
        name: "A",
        what: "Arrange",
    };
    pub use super::Page::BACK;
    pub static DRAWS: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "Draws",
    };
    pub use super::Page::EXPORT;
    pub static EXPORT_HERE: Binding = Binding {
        keys: Keys::One("x"),
        name: "X",
        what: "EXPORT",
    };
    pub static FILE: Binding = Binding {
        keys: Keys::One("f"),
        name: "F",
        what: "File/Global",
    };
    pub static FOOTER_ABOUT: Binding = Binding {
        keys: Keys::One("f3"),
        name: "F3",
        what: "about",
    };
    pub static FOOTER_HELP: Binding = Binding {
        keys: Keys::One("f1"),
        name: "F1",
        what: "help",
    };
    pub static GENERATORS: Binding = Binding {
        keys: Keys::One("g"),
        name: "G",
        what: "Generators",
    };
    pub static GROOVES: Binding = Binding {
        keys: Keys::One("v"),
        name: "V",
        what: "Grooves",
    };
    pub use super::Page::HELP;
    pub static IMPORT_HERE: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "LOAD MIDI",
    };
    pub static INSTRUMENTS: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "Instruments",
    };
    pub static OPEN: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "open",
    };
    pub use super::Page::OPEN_SET;
    pub static OPEN_SET_HERE: Binding = Binding {
        keys: Keys::One("o"),
        name: "O",
        what: "OPEN",
    };
    pub static PATTERNS: Binding = Binding {
        keys: Keys::One("p"),
        name: "P",
        what: "Patterns",
    };
    pub static QUIT: Binding = Binding {
        keys: Keys::One("q"),
        name: "Q",
        what: "QUIT",
    };
    pub use super::Page::{QUIT_NOW, REDO, SAVE};
    pub static SCALES: Binding = Binding {
        keys: Keys::One("z"),
        name: "Z",
        what: "Scales",
    };
    pub static SELECT: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub use super::Page::SILENCE;
    pub static SONGS: Binding = Binding {
        keys: Keys::One("s"),
        name: "S",
        what: "Songs",
    };
    pub use super::Page::UNDO;
    pub static WIZARD: Binding = Binding {
        keys: Keys::One("w"),
        name: "W",
        what: "Wizard",
    };
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &FILE,
        &SONGS,
        &WIZARD,
        &PATTERNS,
        &GENERATORS,
        &SCALES,
        &GROOVES,
        &INSTRUMENTS,
        &DRAWS,
        &ARRANGE,
        &OPEN_SET_HERE,
        &EXPORT_HERE,
        &IMPORT_HERE,
        &QUIT,
        &SELECT,
        &OPEN,
    ];
    pub static IN_LEGEND: &[&Binding] = &[&SELECT, &OPEN, &FOOTER_HELP, &FOOTER_ABOUT];
    pub static PAGES: &[&Binding] = &[
        &FILE,
        &SONGS,
        &WIZARD,
        &PATTERNS,
        &GENERATORS,
        &SCALES,
        &GROOVES,
        &INSTRUMENTS,
        &DRAWS,
        &ARRANGE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "MainPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page of rows with a + row at the bottom: the keys every list of named things shares, and the keys of a search.
pub mod ListPage {
    pub use super::Page::ABOUT;
    use super::{Binding, KeyClass, Keys};
    pub static ADD: Binding = Binding {
        keys: Keys::One("a"),
        name: "A",
        what: "add",
    };
    pub static ADD_HERE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "add",
    };
    pub use super::Page::BACK;
    pub static CARRY: Binding = Binding {
        keys: Keys::Steps {
            back: &["up"],
            forward: &["down"],
        },
        name: "↑↓",
        what: "carry",
    };
    pub static COPY: Binding = Binding {
        keys: Keys::One("c"),
        name: "C",
        what: "copy",
    };
    pub static DELETE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "delete",
    };
    pub static DROP: Binding = Binding {
        keys: Keys::Many(&["enter", "escape", "m"]),
        name: "ENTER/ESC/M",
        what: "drop",
    };
    pub static EDIT: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "edit",
    };
    pub use super::Page::{EXPORT, HELP};
    pub static MOVE: Binding = Binding {
        keys: Keys::One("m"),
        name: "M",
        what: "move",
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub static RENAME: Binding = Binding {
        keys: Keys::Many(&["n", "f2"]),
        name: "N/F2",
        what: "rename",
    };
    pub use super::Page::SAVE;
    pub static SEARCH: Binding = Binding {
        keys: Keys::One("/"),
        name: "/",
        what: "search",
    };
    pub static SEARCH_CANCEL: Binding = Binding {
        keys: Keys::One("escape"),
        name: "ESC",
        what: "CANCEL",
    };
    pub static SEARCH_COMPLETE: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "complete",
    };
    pub static SEARCH_ERASE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "erase",
    };
    pub static SEARCH_KEEP: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "keep",
    };
    pub static SEARCH_TYPE: Binding = Binding {
        keys: Keys::Many(&[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
            "r", "s", "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7",
            "8", "9", "!", "\"", "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/",
            ":", ";", "<", "=", ">", "?", "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~",
            "space",
        ]),
        name: "A-Z 0-9",
        what: "search",
    };
    pub static SELECT: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub use super::Page::SILENCE;
    pub static SORT: Binding = Binding {
        keys: Keys::One("s"),
        name: "S",
        what: "sort",
    };
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ListPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page listing the named things of one section, with the list keys alone.
pub mod NamedListPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NamedListPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Songs page: Space makes the selected song the current one, and Enter opens its settings.
pub mod SongsPage {
    pub use super::ListPage::{ADD, ADD_HERE, CARRY, COPY};
    pub use super::Page::{ABOUT, BACK};
    use super::{Binding, KeyClass, Keys};
    pub static CURRENT: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "make current",
    };
    pub use super::ListPage::{
        DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE,
        SEARCH_KEEP, SEARCH_TYPE, SELECT,
    };
    pub use super::Page::{EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE};
    pub static SETTINGS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "settings",
    };
    pub use super::ListPage::SORT;
    pub use super::Page::{SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &CURRENT,
        &SETTINGS,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &CURRENT,
        &SETTINGS,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "SongsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Patterns page, which lists the patterns in a tab for each group, always sorted, so it neither moves nor sorts: the
pub mod PatternsPage {
    pub use super::ListPage::{ADD, ADD_HERE};
    pub use super::Page::ABOUT;
    use super::{Binding, KeyClass, Keys};
    pub static ALONG_TABS: Binding = Binding {
        keys: Keys::Steps {
            back: &["left", "[", "-"],
            forward: &["right", "]", "+", "="],
        },
        name: "←→",
        what: "move",
    };
    pub use super::ListPage::{CARRY, COPY, DELETE, DROP, EDIT};
    pub use super::Page::{BACK, EXPORT};
    pub static GROUP: Binding = Binding {
        keys: Keys::One("g"),
        name: "G",
        what: "group",
    };
    pub use super::Page::HELP;
    pub static INTO_TAB: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "into tab",
    };
    pub static LISTEN: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "listen",
    };
    pub use super::ListPage::MOVE;
    pub static NEW_GROUP: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "new group",
    };
    pub static NEW_PATTERN: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "new pattern",
    };
    pub use super::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub static STOP_LISTENING: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "stop  ",
    };
    pub static TAB_PAGES: Binding = Binding {
        keys: Keys::Steps {
            back: &["pageup"],
            forward: &["pagedown"],
        },
        name: "PgUp/PgDn",
        what: "next tab",
    };
    pub static TO_TABS: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "to tabs",
    };
    pub use super::Page::UNDO;
    pub static UNGROUP: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "ungroup",
    };
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ALONG_TABS,
        &NEW_PATTERN,
        &NEW_GROUP,
        &EDIT,
        &GROUP,
        &ADD,
        &RENAME,
        &COPY,
        &DELETE,
        &UNGROUP,
        &LISTEN,
        &STOP_LISTENING,
        &TO_TABS,
        &INTO_TAB,
        &TAB_PAGES,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ALONG_TABS,
        &NEW_PATTERN,
        &NEW_GROUP,
        &EDIT,
        &GROUP,
        &ADD,
        &RENAME,
        &COPY,
        &DELETE,
        &UNGROUP,
        &LISTEN,
        &STOP_LISTENING,
        &TO_TABS,
        &INTO_TAB,
        &TAB_PAGES,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Scales page, with the list keys alone.
pub mod ScalesPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ScalesPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Generators page, which lists the generators by type, always sorted, so it neither moves nor sorts: Enter edits one,
pub mod GeneratorsPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GeneratorsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The page that opens a set file: Enter opens the file or the directory under the cursor.
pub mod OpenPage {
    pub use super::ListPage::{ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE};
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{Binding, KeyClass, Keys};
    pub static OPEN: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "open",
    };
    pub use super::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &OPEN,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SEARCH_CANCEL,
        &SELECT,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &OPEN,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "OpenPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Instruments page, with the list keys alone.
pub mod InstrumentsPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "InstrumentsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Grooves page: a factory groove can only be viewed and copied.
pub mod GroovesPage {
    pub use super::ListPage::{
        ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE, RENAME, SEARCH, SEARCH_CANCEL,
        SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT, SORT,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass, Keys};
    pub static VIEW: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "view",
    };
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &VIEW,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &VIEW,
        &EDIT,
        &RENAME,
        &COPY,
        &DELETE,
        &MOVE,
        &SORT,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GroovesPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The chain editor: its rows are the chain's steps, and N renames the chain itself.
pub mod ChainEditor {
    pub use super::ListPage::{ADD, ADD_HERE, CARRY};
    pub use super::Page::{ABOUT, BACK};
    use super::{Binding, KeyClass, Keys};
    pub static CHANGE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "change",
    };
    pub use super::ListPage::{COPY, DELETE, DROP, EDIT, MOVE};
    pub use super::Page::{EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO};
    pub static REMOVE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "remove",
    };
    pub static RENAME: Binding = Binding {
        keys: Keys::Many(&["n", "f2"]),
        name: "N/F2",
        what: "rename chain",
    };
    pub use super::ListPage::{
        SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE, SELECT,
        SORT,
    };
    pub use super::Page::{SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &CHANGE,
        &COPY,
        &REMOVE,
        &MOVE,
        &RENAME,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &CHANGE,
        &COPY,
        &REMOVE,
        &MOVE,
        &RENAME,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChainEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The chains a clip, a scene or a track runs: A adds one, M moves it, Bksp takes it out of the list.
pub mod GeneratorListPage {
    pub use super::ListPage::{ADD, ADD_HERE, CARRY, COPY, DELETE, DROP, EDIT, MOVE};
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO};
    use super::{Binding, KeyClass, Keys};
    pub static REMOVE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "remove",
    };
    pub use super::ListPage::{
        RENAME, SEARCH, SEARCH_CANCEL, SEARCH_COMPLETE, SEARCH_ERASE, SEARCH_KEEP, SEARCH_TYPE,
        SELECT, SORT,
    };
    pub use super::Page::{SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &REMOVE,
        &MOVE,
        &SEARCH,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SEARCH_CANCEL,
        &ADD_HERE,
        &SELECT,
        &CARRY,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
        &ADD,
        &REMOVE,
        &MOVE,
    ];
    pub static SEARCHING: &[&Binding] = &[
        &SEARCH_CANCEL,
        &SEARCH_TYPE,
        &SEARCH_ERASE,
        &SEARCH_COMPLETE,
        &SEARCH_KEEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GeneratorListPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page of settings: Up and Down pick a field, [ and ] change its value, Left and Right only ever move, and what Enter and
pub mod FieldPage {
    pub use super::Page::ABOUT;
    use super::{Binding, KeyClass, Keys};
    pub static ACROSS: Binding = Binding {
        keys: Keys::Steps {
            back: &["left"],
            forward: &["right"],
        },
        name: "←→",
        what: "move",
    };
    pub static ALONG_BUTTONS: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static ALONG_CELLS: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static ALONG_TABS: Binding = Binding {
        keys: Keys::Steps {
            back: &["left", "[", "-"],
            forward: &["right", "]", "+", "="],
        },
        name: "←→",
        what: "move",
    };
    pub use super::Page::BACK;
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub static ENTER: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "edit",
    };
    pub use super::Page::{EXPORT, HELP};
    pub static INTO_TAB: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "into tab",
    };
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub static RENAME: Binding = Binding {
        keys: Keys::One("f2"),
        name: "F2",
        what: "rename",
    };
    pub use super::Page::SAVE;
    pub static SECTION: Binding = Binding {
        keys: Keys::Steps {
            back: &["pageup"],
            forward: &["pagedown"],
        },
        name: "PgUp/PgDn",
        what: "next section",
    };
    pub static SELECT: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub use super::Page::SILENCE;
    pub static TAB_PAGES: Binding = Binding {
        keys: Keys::Steps {
            back: &["pageup"],
            forward: &["pagedown"],
        },
        name: "PgUp/PgDn",
        what: "next tab",
    };
    pub static TOGGLE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "toggle",
    };
    pub static TO_TABS: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "to tabs",
    };
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "FieldPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The song wizard: a row of tabs over a box, a tab's parts listed at the left of the box and the settings of the part under
pub mod WizardPage {
    pub use super::FieldPage::ACROSS;
    pub use super::Page::ABOUT;
    use super::{Binding, KeyClass, Keys};
    pub static ADD: Binding = Binding {
        keys: Keys::One("a"),
        name: "A",
        what: "add",
    };
    pub use super::FieldPage::{ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS};
    pub static BACK: Binding = Binding {
        keys: Keys::One("pageup"),
        name: "PgUp",
        what: "back",
    };
    pub static CARRY: Binding = Binding {
        keys: Keys::Steps {
            back: &["up"],
            forward: &["down"],
        },
        name: "↑↓",
        what: "carry",
    };
    pub use super::FieldPage::CLEAR;
    pub static CLOSE: Binding = Binding {
        keys: Keys::One("escape"),
        name: "ESC",
        what: "close",
    };
    pub static COPY: Binding = Binding {
        keys: Keys::One("c"),
        name: "C",
        what: "copy",
    };
    pub static DELETE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "delete",
    };
    pub static DROP: Binding = Binding {
        keys: Keys::Many(&["enter", "escape", "m"]),
        name: "ENTER/ESC/M",
        what: "drop",
    };
    pub use super::FieldPage::ENTER;
    pub use super::Page::{EXPORT, HELP};
    pub static INSERT: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert",
    };
    pub static INTO_BOX: Binding = Binding {
        keys: Keys::Many(&["tab", "enter", "down"]),
        name: "Tab",
        what: "into tab",
    };
    pub static INTO_FIELDS: Binding = Binding {
        keys: Keys::Many(&["enter", "right"]),
        name: "ENTER",
        what: "edit",
    };
    pub use super::FieldPage::{INTO_TAB, LESS};
    pub static LISTEN: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "listen",
    };
    pub use super::FieldPage::MORE;
    pub static MOVE: Binding = Binding {
        keys: Keys::One("m"),
        name: "M",
        what: "move",
    };
    pub static NEXT: Binding = Binding {
        keys: Keys::One("pagedown"),
        name: "PgDn",
        what: "next",
    };
    pub use super::Page::OPEN_SET;
    pub static PRESS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "press",
    };
    pub use super::Page::{QUIT_NOW, REDO};
    pub static REGENERATE: Binding = Binding {
        keys: Keys::One("r"),
        name: "R",
        what: "regenerate",
    };
    pub use super::FieldPage::RENAME;
    pub static RENAME_RIFF: Binding = Binding {
        keys: Keys::One("n"),
        name: "N",
        what: "rename",
    };
    pub use super::FieldPage::{SECTION, SELECT};
    pub use super::Page::{SAVE, SILENCE};
    pub static STOP_LISTENING: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "stop  ",
    };
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub static TO_TREE: Binding = Binding {
        keys: Keys::Many(&["escape", "left"]),
        name: "ESC",
        what: "to list",
    };
    pub static TREE: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub use super::Page::UNDO;
    pub static UP_FROM_BUTTONS: Binding = Binding {
        keys: Keys::One("up"),
        name: "↑",
        what: "to list",
    };
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &CLOSE,
        &TO_TREE,
        &DROP,
        &TREE,
        &CARRY,
        &INTO_FIELDS,
        &INTO_BOX,
        &BACK,
        &NEXT,
        &PRESS,
        &UP_FROM_BUTTONS,
        &INSERT,
        &ADD,
        &COPY,
        &DELETE,
        &MOVE,
        &LISTEN,
        &STOP_LISTENING,
        &REGENERATE,
        &RENAME_RIFF,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CLOSE,
        &TO_TREE,
        &DROP,
        &TREE,
        &CARRY,
        &INTO_FIELDS,
        &INTO_BOX,
        &BACK,
        &NEXT,
        &PRESS,
        &UP_FROM_BUTTONS,
        &INSERT,
        &ADD,
        &COPY,
        &DELETE,
        &MOVE,
        &LISTEN,
        &STOP_LISTENING,
        &REGENERATE,
        &RENAME_RIFF,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "WizardPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The File page: its New and Save As buttons have no key.
pub mod FilePage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "FilePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Song page, with the settings keys alone.
pub mod SongPage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "SongPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Scale page, with the settings keys alone.
pub mod ScalePage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ScalePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Draws page: each draw a section of settings over its strip, where Left and Right move between slots and [ and ] change one.
pub mod DrawsPage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT,
    };
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    use super::{Binding, KeyClass, Keys};
    pub static SLOT_LESS: Binding = Binding {
        keys: Keys::Many(&["[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static SLOT_MORE: Binding = Binding {
        keys: Keys::Many(&["]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub static TYPE_SLOT: Binding = Binding {
        keys: Keys::Many(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
        name: "0-9",
        what: "type",
    };
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_CELLS,
        &LESS,
        &MORE,
        &SLOT_LESS,
        &SLOT_MORE,
        &TYPE_SLOT,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_CELLS,
        &LESS,
        &MORE,
        &SLOT_LESS,
        &SLOT_MORE,
        &TYPE_SLOT,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "DrawsPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The scene page, with the settings keys alone.
pub mod ScenePage {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ScenePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The clip page: the settings keys, and J, which jumps to the clip's pattern in the pattern editor from any field, since the page has one pattern.
pub mod ClipPage {
    pub use super::FieldPage::ACROSS;
    pub use super::Page::ABOUT;
    use super::{Binding, KeyClass, Keys};
    pub static ADD_PATTERN: Binding = Binding {
        keys: Keys::One("a"),
        name: "A",
        what: "add pattern",
    };
    pub use super::FieldPage::{ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS};
    pub use super::Page::BACK;
    pub static CARRY: Binding = Binding {
        keys: Keys::Steps {
            back: &["up"],
            forward: &["down"],
        },
        name: "↑↓",
        what: "carry",
    };
    pub use super::FieldPage::CLEAR;
    pub static DROP: Binding = Binding {
        keys: Keys::Many(&["enter", "escape", "m"]),
        name: "ENTER/ESC/M",
        what: "drop",
    };
    pub use super::FieldPage::{ENTER, INTO_TAB, LESS};
    pub use super::Page::{EXPORT, HELP};
    pub static LISTEN: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "listen",
    };
    pub use super::FieldPage::MORE;
    pub static MOVE_PATTERN: Binding = Binding {
        keys: Keys::One("m"),
        name: "M",
        what: "move pattern",
    };
    pub static OPEN_PATTERN: Binding = Binding {
        keys: Keys::One("j"),
        name: "J",
        what: "jump to pattern",
    };
    pub use super::FieldPage::{RENAME, SECTION, SELECT};
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub static STOP_LISTENING: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "stop  ",
    };
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &DROP,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
        &CARRY,
        &ADD_PATTERN,
        &MOVE_PATTERN,
        &OPEN_PATTERN,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &DROP,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &CARRY,
        &ADD_PATTERN,
        &MOVE_PATTERN,
        &OPEN_PATTERN,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ClipPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The track editor: the settings keys.
pub mod TrackEditor {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT, TAB_PAGES, TOGGLE, TO_TABS,
    };
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "TrackEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The instrument editor: the settings keys, K, which opens the Keyswitch Map from any field, as its button does, and L, which
pub mod InstrumentEditor {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB,
    };
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{Binding, KeyClass, Keys};
    pub static KEYSWITCH_MAP: Binding = Binding {
        keys: Keys::One("k"),
        name: "K",
        what: "keyswitch map",
    };
    pub use super::FieldPage::LESS;
    pub static LISTEN: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "listen",
    };
    pub use super::FieldPage::{MORE, RENAME, SECTION, SELECT};
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub static STOP_LISTENING: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "stop  ",
    };
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &RENAME,
        &KEYSWITCH_MAP,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_BUTTONS,
        &ALONG_CELLS,
        &ALONG_TABS,
        &ACROSS,
        &LESS,
        &MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &TAB_PAGES,
        &TO_TABS,
        &INTO_TAB,
        &KEYSWITCH_MAP,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "InstrumentEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A chain's statements about the draws, with the settings keys alone.
/// A built-in generator's statements about the draws, with the settings keys alone.
/// A generator's page drawn from its plugin's view: the settings keys, and on a row of cells, such as a drift's two versions
pub mod PluginEditor {
    pub use super::FieldPage::{
        ACROSS, ALONG_BUTTONS, ALONG_CELLS, ALONG_TABS, CLEAR, ENTER, INTO_TAB, LESS, MORE, RENAME,
        SECTION, SELECT,
    };
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    use super::{Binding, KeyClass, Keys};
    pub static SLOT_LESS: Binding = Binding {
        keys: Keys::Many(&["[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static SLOT_MORE: Binding = Binding {
        keys: Keys::Many(&["]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub use super::FieldPage::{TAB_PAGES, TOGGLE, TO_TABS};
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_CELLS,
        &LESS,
        &MORE,
        &SLOT_LESS,
        &SLOT_MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &RENAME,
        &ALONG_BUTTONS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &SELECT,
        &ALONG_CELLS,
        &LESS,
        &MORE,
        &SLOT_LESS,
        &SLOT_MORE,
        &TOGGLE,
        &ENTER,
        &CLEAR,
        &SECTION,
        &ALONG_BUTTONS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PluginEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Description page: reading, it scrolls and E edits; editing, Tab moves between the text and the Save and Cancel buttons.
pub mod NotesPage {
    pub use super::Page::{ABOUT, BACK};
    use super::{Binding, KeyClass, Keys};
    pub static CANCEL: Binding = Binding {
        keys: Keys::One("escape"),
        name: "ESC",
        what: "CANCEL",
    };
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub static EDIT: Binding = Binding {
        keys: Keys::One("e"),
        name: "E",
        what: "edit",
    };
    pub static ERASE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "erase",
    };
    pub use super::Page::{EXPORT, HELP};
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static NEW_LINE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "new line",
    };
    pub use super::Page::OPEN_SET;
    pub static PRESS_BUTTON: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub use super::Page::{QUIT_NOW, REDO, SAVE};
    pub static SCROLL: Binding = Binding {
        keys: Keys::Steps {
            back: &["up"],
            forward: &["down"],
        },
        name: "↑↓",
        what: "scroll",
    };
    pub static SELECT_BUTTON: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub use super::Page::SILENCE;
    pub static TO_BUTTONS: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "Save or CANCEL",
    };
    pub static TO_TEXT: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "back to the text",
    };
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &CANCEL,
        &SCROLL,
        &MOVE,
        &SELECT_BUTTON,
        &NEW_LINE,
        &PRESS_BUTTON,
        &EDIT,
        &CLEAR,
        &ERASE,
        &TO_BUTTONS,
        &TO_TEXT,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &CANCEL,
        &SCROLL,
        &MOVE,
        &SELECT_BUTTON,
        &NEW_LINE,
        &PRESS_BUTTON,
        &EDIT,
        &CLEAR,
        &ERASE,
        &TO_BUTTONS,
        &TO_TEXT,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NotesPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A page that edits steps under a cursor, with no keys of its own.
pub mod StepEditor {
    pub use super::Page::{
        ABOUT, BACK, EXPORT, HELP, OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE, UNDO,
    };
    use super::{Binding, KeyClass};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK];
    pub static IN_LEGEND: &[&Binding] = &[&BACK];
    pub static CLASS: KeyClass = KeyClass {
        name: "StepEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// An editor of one row of numbers: Left and Right move along the row, and Up and Down change the number, since no row lies below the cursor.
pub mod OneRowEditor {
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{Binding, KeyClass, Keys};
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["down", "[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["up", "]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO, SAVE, SILENCE};
    pub static TYPE: Binding = Binding {
        keys: Keys::Many(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
        name: "0-9",
        what: "type",
    };
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK, &MOVE, &LESS, &MORE, &TYPE];
    pub static IN_LEGEND: &[&Binding] = &[&BACK, &MOVE, &LESS, &MORE, &TYPE];
    pub static CLASS: KeyClass = KeyClass {
        name: "OneRowEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The offsets editor, one row of an arp's offsets.
pub mod OffsetsEditor {
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{Binding, KeyClass, Keys};
    pub static INSERT_STEP: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert step",
    };
    pub use super::OneRowEditor::{LESS, MORE, MOVE};
    pub use super::Page::OPEN_SET;
    pub static PLAY: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "play",
    };
    pub use super::Page::{QUIT_NOW, REDO};
    pub static REMOVE_STEP: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "remove step",
    };
    pub use super::Page::{SAVE, SILENCE};
    pub static SILENT: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "silent",
    };
    pub use super::OneRowEditor::TYPE;
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &SILENT,
        &PLAY,
        &INSERT_STEP,
        &REMOVE_STEP,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &SILENT,
        &PLAY,
        &INSERT_STEP,
        &REMOVE_STEP,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "OffsetsEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The chord editor, a progression's chords: the arrows move along the chords and between the Chord, #/b and Inv. rows.
pub mod ChordsEditor {
    pub use super::Page::{ABOUT, BACK};
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub use super::Page::{EXPORT, HELP};
    pub static INSERT_STEP: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert step",
    };
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static NEXT: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "next",
    };
    pub static NEXT_CHOICE: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "next",
    };
    pub use super::Page::OPEN_SET;
    pub static PICK: Binding = Binding {
        keys: Keys::One("h"),
        name: "H",
        what: "pick progression",
    };
    pub use super::Page::{QUIT_NOW, REDO};
    pub static REMOVE_STEP: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "remove step",
    };
    pub use super::Page::{SAVE, SILENCE};
    pub static TYPE: Binding = Binding {
        keys: Keys::Many(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
        name: "0-9",
        what: "type",
    };
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &NEXT,
        &CHOOSE,
        &NEXT_CHOICE,
        &CLEAR,
        &INSERT_STEP,
        &REMOVE_STEP,
        &PICK,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &NEXT,
        &CHOOSE,
        &NEXT_CHOICE,
        &CLEAR,
        &INSERT_STEP,
        &REMOVE_STEP,
        &PICK,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordsEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of on-or-off steps: Left and Right move, Space or Enter turns a step on or off, I and D insert and remove.
pub mod StepRowEditor {
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{Binding, KeyClass, Keys};
    pub static INSERT_STEP: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert step",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub static REMOVE_STEP: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "remove step",
    };
    pub use super::Page::{SAVE, SILENCE};
    pub static TOGGLE: Binding = Binding {
        keys: Keys::Many(&["space", "enter", "up", "down"]),
        name: "Space/ENTER",
        what: "toggle",
    };
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK, &MOVE, &TOGGLE, &INSERT_STEP, &REMOVE_STEP];
    pub static IN_LEGEND: &[&Binding] = &[&BACK, &MOVE, &TOGGLE, &INSERT_STEP, &REMOVE_STEP];
    pub static CLASS: KeyClass = KeyClass {
        name: "StepRowEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A Guitarify's bar of strokes: Left and Right move, [ and ] change the stroke, Space or ENTER accents, I and D insert and remove, S the cell length, R a ready-made bar.
pub mod GuitarBarEditor {
    pub use super::Page::ABOUT;
    use super::{Binding, KeyClass, Keys};
    pub static ACCENT: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "accent",
    };
    pub use super::Page::BACK;
    pub static CELL_LENGTH: Binding = Binding {
        keys: Keys::One("s"),
        name: "S",
        what: "cell length",
    };
    pub use super::Page::{EXPORT, HELP};
    pub static INSERT_CELL: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert cell",
    };
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["down", "[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["up", "]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW};
    pub static READY_BARS: Binding = Binding {
        keys: Keys::One("r"),
        name: "R",
        what: "ready-made",
    };
    pub use super::Page::REDO;
    pub static REMOVE_CELL: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "remove cell",
    };
    pub use super::Page::{SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &ACCENT,
        &INSERT_CELL,
        &REMOVE_CELL,
        &CELL_LENGTH,
        &READY_BARS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &ACCENT,
        &INSERT_CELL,
        &REMOVE_CELL,
        &CELL_LENGTH,
        &READY_BARS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GuitarBarEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The groove editor, one row of a groove's cells, with S for the cell length and N to rename.
pub mod GrooveEditor {
    pub use super::Page::{ABOUT, BACK};
    use super::{Binding, KeyClass, Keys};
    pub static CELL_LENGTH: Binding = Binding {
        keys: Keys::One("s"),
        name: "S",
        what: "cell length",
    };
    pub use super::Page::{EXPORT, HELP};
    pub static INSERT_CELL: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert cell",
    };
    pub use super::OneRowEditor::{LESS, MORE, MOVE};
    pub use super::Page::{OPEN_SET, QUIT_NOW, REDO};
    pub static REMOVE_CELL: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "remove cell",
    };
    pub static RENAME: Binding = Binding {
        keys: Keys::Many(&["n", "f2"]),
        name: "N/F2",
        what: "rename",
    };
    pub use super::OneRowEditor::TYPE;
    pub use super::Page::{SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &CELL_LENGTH,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &MOVE,
        &LESS,
        &MORE,
        &TYPE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &CELL_LENGTH,
        &RENAME,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GrooveEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// Arrange: the keys change with what the cursor is on, a track's name, a scene's name, a clip or a +, so each meaning has a binding of its own.
pub mod ArrangePage {
    pub use super::Page::ABOUT;
    use super::{Binding, KeyClass, Keys};
    pub static ADD_CHAIN: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "add chain",
    };
    pub static ADD_CLIP: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "add clip",
    };
    pub use super::Page::BACK;
    pub static BLANK_PATTERN: Binding = Binding {
        keys: Keys::One("b"),
        name: "B",
        what: "blank pattern",
    };
    pub static CLOSE_DETAILS: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "close details",
    };
    pub static COPY_CLIP: Binding = Binding {
        keys: Keys::One("c"),
        name: "C",
        what: "copy clip",
    };
    pub static COPY_SCENE: Binding = Binding {
        keys: Keys::One("c"),
        name: "C",
        what: "copy scene",
    };
    pub static COPY_TRACK: Binding = Binding {
        keys: Keys::One("c"),
        name: "C",
        what: "copy track",
    };
    pub static DELETE_CLIP: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "delete clip",
    };
    pub static DELETE_SCENE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "delete scene",
    };
    pub static DELETE_TRACK: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "delete track",
    };
    pub static EDIT_CLIP: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "edit clip",
    };
    pub static ESCAPE_CELL: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "leave cell",
    };
    pub static ESCAPE_INSET: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "close",
    };
    pub use super::Page::EXPORT;
    pub static FRACTURE: Binding = Binding {
        keys: Keys::One("f"),
        name: "F",
        what: "fracture",
    };
    pub use super::Page::HELP;
    pub static HIDE_DETAILS: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "hide details",
    };
    pub static INSERT_SCENE: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert scene",
    };
    pub static INSERT_TRACK: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert track",
    };
    pub static INSET_BARS: Binding = Binding {
        keys: Keys::Steps {
            back: &["pageup"],
            forward: &["pagedown"],
        },
        name: "PgUp/PgDn",
        what: "bar",
    };
    pub static INSET_MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static INSET_SCROLL: Binding = Binding {
        keys: Keys::Steps {
            back: &["["],
            forward: &["]"],
        },
        name: "[/]",
        what: "scroll tracks",
    };
    pub static INSET_ZOOM: Binding = Binding {
        keys: Keys::Steps {
            back: &["-"],
            forward: &["="],
        },
        name: "-/=",
        what: "zoom",
    };
    pub static INTO_DETAILS: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "cell details",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static CUT_CLIP: Binding = Binding {
        keys: Keys::One("t"),
        name: "T",
        what: "cut clip",
    };
    pub static CUT_SCENE: Binding = Binding {
        keys: Keys::One("t"),
        name: "T",
        what: "cut scene",
    };
    pub static CUT_TRACK: Binding = Binding {
        keys: Keys::One("t"),
        name: "T",
        what: "cut track",
    };
    pub static OPEN_DETAIL: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "open",
    };
    pub static OPEN_PATTERN: Binding = Binding {
        keys: Keys::One("j"),
        name: "J",
        what: "jump to pattern",
    };
    pub use super::Page::OPEN_SET;
    pub static OUT_OF_DETAILS: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "leave cell",
    };
    pub static MUTE_TRACK: Binding = Binding {
        keys: Keys::One("m"),
        name: "M",
        what: "mute",
    };
    pub static UNMUTE_TRACK: Binding = Binding {
        keys: Keys::One("m"),
        name: "M",
        what: "unmute",
    };
    pub static SOLO_TRACK: Binding = Binding {
        keys: Keys::One("s"),
        name: "S",
        what: "solo",
    };
    pub static UNSOLO_TRACK: Binding = Binding {
        keys: Keys::One("s"),
        name: "S",
        what: "unsolo",
    };
    pub static PASTE: Binding = Binding {
        keys: Keys::One("p"),
        name: "P",
        what: "paste",
    };
    pub static PICK_DETAIL: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub static PLAY_CLIP: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "play clip",
    };
    pub static PLAY_SCENE: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "play scene",
    };
    pub static PLAY_SONG: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "play song",
    };
    pub use super::Page::{QUIT_NOW, REDO};
    pub static REMOVE_CHAIN: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "remove chain",
    };
    pub use super::Page::SAVE;
    pub static SCENE_SETTINGS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "scene settings",
    };
    pub static SCENE_VIEW: Binding = Binding {
        keys: Keys::One("v"),
        name: "V",
        what: "scene view",
    };
    pub static SHOW_DETAILS: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "details",
    };
    pub use super::Page::SILENCE;
    pub static STEP_VISUALIZER: Binding = Binding {
        keys: Keys::Steps {
            back: &["["],
            forward: &["]"],
        },
        name: "[/]",
        what: "mode",
    };
    pub static STOP_CLIP: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "stop clip",
    };
    pub static STOP_PLAYING: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "stop",
    };
    pub static TO_CLIPS: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "to clips",
    };
    pub static TO_PLAYED: Binding = Binding {
        keys: Keys::One("v"),
        name: "V",
        what: "played",
    };
    pub static TO_WRITTEN: Binding = Binding {
        keys: Keys::One("v"),
        name: "V",
        what: "written",
    };
    pub static TRACK_SETTINGS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "track settings",
    };
    pub use super::Page::UNDO;
    pub static VISUALIZER: Binding = Binding {
        keys: Keys::One("z"),
        name: "Z",
        what: "visualizer",
    };
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &TO_CLIPS,
        &ESCAPE_CELL,
        &ESCAPE_INSET,
        &INSET_MOVE,
        &INSET_BARS,
        &TO_PLAYED,
        &TO_WRITTEN,
        &INSET_ZOOM,
        &INSET_SCROLL,
        &STEP_VISUALIZER,
        &OUT_OF_DETAILS,
        &MOVE,
        &PICK_DETAIL,
        &OPEN_DETAIL,
        &ADD_CHAIN,
        &REMOVE_CHAIN,
        &CLOSE_DETAILS,
        &PLAY_SONG,
        &PLAY_SCENE,
        &PLAY_CLIP,
        &STOP_PLAYING,
        &STOP_CLIP,
        &TRACK_SETTINGS,
        &COPY_TRACK,
        &INSERT_TRACK,
        &CUT_TRACK,
        &DELETE_TRACK,
        &SCENE_SETTINGS,
        &SCENE_VIEW,
        &COPY_SCENE,
        &DELETE_SCENE,
        &ADD_CLIP,
        &BLANK_PATTERN,
        &EDIT_CLIP,
        &OPEN_PATTERN,
        &CUT_CLIP,
        &COPY_CLIP,
        &DELETE_CLIP,
        &PASTE,
        &MUTE_TRACK,
        &UNMUTE_TRACK,
        &SOLO_TRACK,
        &UNSOLO_TRACK,
        &INSERT_SCENE,
        &CUT_SCENE,
        &SHOW_DETAILS,
        &HIDE_DETAILS,
        &INTO_DETAILS,
        &VISUALIZER,
        &FRACTURE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &TO_CLIPS,
        &ESCAPE_CELL,
        &ESCAPE_INSET,
        &INSET_MOVE,
        &INSET_BARS,
        &TO_PLAYED,
        &TO_WRITTEN,
        &INSET_ZOOM,
        &INSET_SCROLL,
        &STEP_VISUALIZER,
        &OUT_OF_DETAILS,
        &MOVE,
        &PICK_DETAIL,
        &OPEN_DETAIL,
        &ADD_CHAIN,
        &REMOVE_CHAIN,
        &CLOSE_DETAILS,
        &PLAY_SONG,
        &PLAY_SCENE,
        &PLAY_CLIP,
        &STOP_PLAYING,
        &STOP_CLIP,
        &TRACK_SETTINGS,
        &COPY_TRACK,
        &INSERT_TRACK,
        &CUT_TRACK,
        &DELETE_TRACK,
        &SCENE_SETTINGS,
        &SCENE_VIEW,
        &COPY_SCENE,
        &DELETE_SCENE,
        &ADD_CLIP,
        &BLANK_PATTERN,
        &EDIT_CLIP,
        &OPEN_PATTERN,
        &CUT_CLIP,
        &COPY_CLIP,
        &DELETE_CLIP,
        &PASTE,
        &MUTE_TRACK,
        &UNMUTE_TRACK,
        &SOLO_TRACK,
        &UNSOLO_TRACK,
        &INSERT_SCENE,
        &CUT_SCENE,
        &SHOW_DETAILS,
        &HIDE_DETAILS,
        &INTO_DETAILS,
        &VISUALIZER,
        &FRACTURE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ArrangePage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The pattern editor's own keys, whichever view shows: Tab switches the view, S sizes the pattern and R opens Reconfigure.
pub mod PatternEditor {
    pub use super::Page::{ABOUT, BACK, EXPORT, HELP};
    use super::{Binding, KeyClass, Keys};
    pub static LISTEN: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "listen",
    };
    pub static MUNGE: Binding = Binding {
        keys: Keys::One("m"),
        name: "M",
        what: "munge",
    };
    pub use super::Page::{OPEN_SET, QUIT_NOW};
    pub static RECONFIGURE: Binding = Binding {
        keys: Keys::One("r"),
        name: "R",
        what: "reconfigure",
    };
    pub use super::Page::REDO;
    pub static RENAME: Binding = Binding {
        keys: Keys::One("f2"),
        name: "F2",
        what: "rename",
    };
    pub static RESIZE: Binding = Binding {
        keys: Keys::One("s"),
        name: "S",
        what: "size",
    };
    pub use super::Page::{SAVE, SILENCE};
    pub static STOP_LISTENING: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "stop  ",
    };
    pub static TO_EDITOR: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "to editor",
    };
    pub static TO_ROLL: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "to piano roll",
    };
    pub use super::Page::UNDO;
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[
        &BACK,
        &TO_ROLL,
        &TO_EDITOR,
        &RESIZE,
        &MUNGE,
        &RECONFIGURE,
        &LISTEN,
        &STOP_LISTENING,
        &RENAME,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &BACK,
        &TO_ROLL,
        &TO_EDITOR,
        &RESIZE,
        &MUNGE,
        &RECONFIGURE,
        &LISTEN,
        &STOP_LISTENING,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternEditor",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The rows view of the pattern editor: the cursor's keys, and the keys that insert and remove a step, which its legend shows.
pub mod PatternRows {
    use super::{Binding, KeyClass, Keys};
    pub static ENDS: Binding = Binding {
        keys: Keys::Steps {
            back: &["home"],
            forward: &["end"],
        },
        name: "Home/End",
        what: "ends",
    };
    pub static INSERT_STEP: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert step",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static REMOVE_STEP: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "remove step",
    };
    pub static SECTION: Binding = Binding {
        keys: Keys::Steps {
            back: &["pageup"],
            forward: &["pagedown"],
        },
        name: "PgUp/PgDn",
        what: "next section",
    };
    pub static IN_HELP: &[&Binding] = &[&MOVE, &ENDS, &SECTION, &INSERT_STEP, &REMOVE_STEP];
    pub static IN_LEGEND: &[&Binding] = &[&MOVE, &SECTION, &INSERT_STEP, &REMOVE_STEP];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRows",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The piano roll: one pencil, where every key does one thing, and Space or Enter on a note takes the note out as Bksp does. Its legend keeps to drawing, so X and G are listed by F1 alone. It neither inserts nor removes a step, as Live's piano roll never did.
pub mod PianoRoll {
    use super::{Binding, KeyClass, Keys};
    pub static ACCIDENTAL: Binding = Binding {
        keys: Keys::One("."),
        name: ".",
        what: "#/b",
    };
    pub static CHORD: Binding = Binding {
        keys: Keys::One("h"),
        name: "H",
        what: "chord",
    };
    pub static ENDS: Binding = Binding {
        keys: Keys::Steps {
            back: &["home"],
            forward: &["end"],
        },
        name: "Home/End",
        what: "ends",
    };
    pub static ENTRY_SIZE: Binding = Binding {
        keys: Keys::One("e"),
        name: "E",
        what: "entry size",
    };
    pub static ERASE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "erase",
    };
    pub static GRAB: Binding = Binding {
        keys: Keys::One("g"),
        name: "G",
        what: "grab",
    };
    pub static KEYSWITCH: Binding = Binding {
        keys: Keys::One("k"),
        name: "K",
        what: "keyswitch",
    };
    pub static KNIFE: Binding = Binding {
        keys: Keys::One("x"),
        name: "X",
        what: "split",
    };
    pub static LONGER: Binding = Binding {
        keys: Keys::One("]"),
        name: "]",
        what: "stretch",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static PLACE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "note",
    };
    pub static SHORTER: Binding = Binding {
        keys: Keys::One("["),
        name: "[",
        what: "shrink",
    };
    pub static IN_HELP: &[&Binding] = &[
        &MOVE,
        &ENDS,
        &PLACE,
        &CHORD,
        &KEYSWITCH,
        &SHORTER,
        &LONGER,
        &KNIFE,
        &ACCIDENTAL,
        &ERASE,
        &GRAB,
        &ENTRY_SIZE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &MOVE,
        &PLACE,
        &CHORD,
        &KEYSWITCH,
        &SHORTER,
        &LONGER,
        &ACCIDENTAL,
        &ERASE,
        &ENTRY_SIZE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "PianoRoll",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What the rows share: [ and ] step the value under the cursor, with -, + and = working too, as two legend entries, less and more.
pub mod PatternRow {
    use super::{Binding, KeyClass, Keys};
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static IN_HELP: &[&Binding] = &[&LESS, &MORE];
    pub static IN_LEGEND: &[&Binding] = &[&LESS, &MORE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PatternRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Degree row: digits type a degree, or on a drum pattern, where the row is called Note, letters type a note.
pub mod DegreeRow {
    use super::{Binding, KeyClass, Keys};
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub static DEGREE: Binding = Binding {
        keys: Keys::Many(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
        name: "0-9",
        what: "degree",
    };
    pub use super::PatternRow::{LESS, MORE};
    pub static NOTE: Binding = Binding {
        keys: Keys::Many(&["a", "b", "c", "d", "e", "f", "g"]),
        name: "A-G",
        what: "note",
    };
    pub static TOGGLE_NOTE: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "toggle",
    };
    pub static IN_HELP: &[&Binding] = &[&NOTE, &DEGREE, &LESS, &MORE, &TOGGLE_NOTE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NOTE, &DEGREE, &LESS, &MORE, &TOGGLE_NOTE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DegreeRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Octave row: digits type an octave, and Bksp goes back to the default.
pub mod OctaveRow {
    use super::{Binding, KeyClass, Keys};
    pub static DEFAULT: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "default",
    };
    pub use super::PatternRow::{LESS, MORE};
    pub static TYPE: Binding = Binding {
        keys: Keys::Many(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
        name: "0-9",
        what: "type octave",
    };
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "OctaveRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Gate row: Enter types a length, and Bksp goes back to one step.
pub mod GateRow {
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass, Keys};
    pub static ONE_STEP: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "one step",
    };
    pub static TYPE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "type",
    };
    pub static IN_HELP: &[&Binding] = &[&LESS, &MORE, &TYPE, &ONE_STEP];
    pub static IN_LEGEND: &[&Binding] = &[&LESS, &MORE, &TYPE, &ONE_STEP];
    pub static CLASS: KeyClass = KeyClass {
        name: "GateRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of numbers, like Velocity: digits type into the cell, and Enter asks for the number.
pub mod NumberRow {
    use super::{Binding, KeyClass, Keys};
    pub static ASK: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "type",
    };
    pub static DEFAULT: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "default",
    };
    pub use super::PatternRow::{LESS, MORE};
    pub static TYPE: Binding = Binding {
        keys: Keys::Many(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
        name: "0-9",
        what: "type",
    };
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "NumberRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of numbers that a rest can hold too.
pub mod ControlRow {
    pub use super::NumberRow::{ASK, DEFAULT, TYPE};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "ControlRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A CC row.
pub mod CcRow {
    pub use super::NumberRow::{ASK, DEFAULT, TYPE};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static IN_LEGEND: &[&Binding] = &[&TYPE, &LESS, &MORE, &ASK, &DEFAULT];
    pub static CLASS: KeyClass = KeyClass {
        name: "CcRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row with a cycle of choices, like Dot: Space or Enter goes to the next, and [ and ] step back and forward as on every row, the one adjust system.
pub mod CycleRow {
    use super::{Binding, KeyClass, Keys};
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub use super::PatternRow::{LESS, MORE};
    pub static NEXT: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "next",
    };
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "CycleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The #/b row.
pub mod AccidentalRow {
    pub use super::CycleRow::{CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "AccidentalRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Dot row.
pub mod DotRow {
    pub use super::CycleRow::{CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DotRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Inversion row.
pub mod InversionRow {
    pub use super::CycleRow::{CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "InversionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Chord row: Enter opens the chord picker, so Space alone goes to the next chord, and [ and ] step through them.
pub mod ChordRow {
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub use super::PatternRow::{LESS, MORE};
    pub static NEXT: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "next",
    };
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Tension row: Enter opens the Chord dialog, Space goes to the next single tension, and [ and ] step through them.
pub mod TensionRow {
    pub use super::ChordRow::{CHOOSE, CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "TensionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Scale row: Enter opens the Chord dialog, Space goes to the next scale type, and [ and ] step through them.
pub mod ChordScaleRow {
    pub use super::ChordRow::{CHOOSE, CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordScaleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row that's on or off on each step: Space or Enter toggles.
pub mod ToggleRow {
    use super::{Binding, KeyClass, Keys};
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub use super::PatternRow::{LESS, MORE};
    pub static TOGGLE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "toggle",
    };
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "ToggleRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Accent row.
pub mod AccentRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "AccentRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of the Keyswitch section, one slot of the instrument's Keyswitch Map.
pub mod KeyswitchSlotRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchSlotRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Glide row.
pub mod GlideRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "GlideRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Grab row.
pub mod GrabRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "GrabRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Slide row.
pub mod SlideRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "SlideRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Tie row.
pub mod TieRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "TieRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A draw's Reset row, in the Use Draws section.
pub mod DrawResetRow {
    pub use super::PatternRow::{LESS, MORE};
    pub use super::ToggleRow::{CLEAR, TOGGLE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&TOGGLE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "DrawResetRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A register's +Note or +Vel row: Space or Enter cycles add, subtract and off, and [ and ] step back and forward.
pub mod RegisterRow {
    pub use super::CycleRow::{CLEAR, NEXT};
    pub use super::PatternRow::{LESS, MORE};
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "RegisterRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A row of a step's statement about the registers: Enter opens the picker of the part, Space goes to the next choice or number, and [ and ] step.
pub mod StatementRow {
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub use super::PatternRow::{LESS, MORE};
    pub static NEXT: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "next",
    };
    pub static IN_HELP: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static IN_LEGEND: &[&Binding] = &[&CHOOSE, &NEXT, &LESS, &MORE, &CLEAR];
    pub static CLASS: KeyClass = KeyClass {
        name: "StatementRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A section's heading: Space or Enter opens a closed section and closes an open one.
pub mod SectionRow {
    use super::{Binding, KeyClass, Keys};
    pub static CLOSE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "close section",
    };
    pub use super::PatternRow::{LESS, MORE};
    pub static OPEN: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "open section",
    };
    pub static IN_HELP: &[&Binding] = &[&OPEN, &CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&OPEN, &CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "SectionRow",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What every dialog has: Esc cancels.
pub mod Dialog {
    use super::{Binding, KeyClass, Keys};
    pub static CANCEL: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "CANCEL",
    };
    pub static IN_HELP: &[&Binding] = &[&CANCEL];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL];
    pub static CLASS: KeyClass = KeyClass {
        name: "Dialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The start screen: Enter starts.
pub mod StartScreen {
    use super::{Binding, KeyClass, Keys};
    pub static START: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "start",
    };
    pub static IN_HELP: &[&Binding] = &[&START];
    pub static IN_LEGEND: &[&Binding] = &[&START];
    pub static CLASS: KeyClass = KeyClass {
        name: "StartScreen",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A message: Enter or Esc closes it.
pub mod MessageDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CLOSE: Binding = Binding {
        keys: Keys::Many(&["enter", "escape"]),
        name: "ENTER",
        what: "close",
    };
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "MessageDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A Yes or No question: Left and Right move between the buttons, Enter presses the selected one, and Esc answers No. A
pub mod ConfirmDialog {
    use super::{Binding, KeyClass, Keys};
    pub static ANSWER: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "answer",
    };
    pub use super::Dialog::CANCEL;
    pub use super::MessageDialog::CLOSE;
    pub static NO: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "NO",
    };
    pub static SELECT: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static IN_HELP: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static IN_LEGEND: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static CLASS: KeyClass = KeyClass {
        name: "ConfirmDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// Quitting with unsaved changes: Left and Right choose a button, Enter presses it, Q quits without saving, S saves and then quits, and Esc cancels.
pub mod QuitDialog {
    pub use super::Dialog::CANCEL;
    pub use super::MessageDialog::CLOSE;
    use super::{Binding, KeyClass, Keys};
    pub static PRESS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "answer",
    };
    pub static QUIT: Binding = Binding {
        keys: Keys::One("q"),
        name: "Q",
        what: "quit without saving",
    };
    pub static SAVE: Binding = Binding {
        keys: Keys::One("s"),
        name: "S",
        what: "save, then quit",
    };
    pub static SELECT: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &SELECT, &PRESS, &QUIT, &SAVE];
    pub static IN_LEGEND: &[&Binding] = &[&SELECT, &PRESS];
    pub static CLASS: KeyClass = KeyClass {
        name: "QuitDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The question asked before a set opens with its values corrected: the Yes or No dialog's keys.
pub mod CorrectionsDialog {
    pub use super::ConfirmDialog::{ANSWER, NO, SELECT};
    pub use super::Dialog::CANCEL;
    pub use super::MessageDialog::CLOSE;
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static IN_LEGEND: &[&Binding] = &[&NO, &SELECT, &ANSWER];
    pub static CLASS: KeyClass = KeyClass {
        name: "CorrectionsDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// What an import made and what it had to change: Enter or Esc closes it, as its one OK button.
pub mod ImportedDialog {
    pub use super::Dialog::CANCEL;
    pub use super::MessageDialog::CLOSE;
    use super::{Binding, KeyClass};
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "ImportedDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The MIDI import's dialog of fields: Up and Down pick a field, [ and ] step one, Space or Enter flips a toggle, Enter renames the song, and on the buttons Left and Right choose and Enter presses.
pub mod ImportDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE_BUTTON: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["left", "[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["right", "]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static PRESS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "press",
    };
    pub static RENAME: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "rename",
    };
    pub static SELECT: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub static TOGGLE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "toggle",
    };
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &RENAME,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &RENAME,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ImportDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The New Pattern dialog: Up and Down pick a row, [ and ] step the scale length, where Enter is OK, Space or Enter flips the drum toggle, and on the buttons Left and Right choose and Enter presses.
pub mod NewPatternDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE_BUTTON: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["left", "[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["right", "]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static OK: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "OK",
    };
    pub static PRESS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "press",
    };
    pub static SELECT: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub static TOGGLE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "toggle",
    };
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &OK,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &OK,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NewPatternDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The New Riff dialog: Up and Down pick a row, [ and ] step a choice, where Enter writes the riff, Space or Enter flips the toggle, and on the buttons Left and Right choose and Enter presses.
pub mod NewRiffDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE_BUTTON: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["left", "[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["right", "]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static PRESS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "press",
    };
    pub static SELECT: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub static TOGGLE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "toggle",
    };
    pub static WRITE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "write riff",
    };
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &WRITE,
        &PRESS,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &SELECT,
        &CHOOSE_BUTTON,
        &LESS,
        &MORE,
        &TOGGLE,
        &WRITE,
        &PRESS,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "NewRiffDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A prompt for text: Left and Right move the cursor in it.
pub mod PromptDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static DONE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "done",
    };
    pub static ERASE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "erase",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &DONE, &ERASE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &DONE, &ERASE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PromptDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker, which searches as you type: Tab completes and Bksp erases once something is typed.
pub mod ChoiceDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub static COMPLETE: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "complete",
    };
    pub static ERASE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "erase",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub static SEARCH: Binding = Binding {
        keys: Keys::Many(&[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
            "r", "s", "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7",
            "8", "9", "!", "\"", "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/",
            ":", ";", "<", "=", ">", "?", "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~",
            "space",
        ]),
        name: "A-Z 0-9",
        what: "search",
    };
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &SEARCH, &ERASE, &COMPLETE];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The PDF export page: the arrows move, Space or ENTER ticks a page or a track or presses a button, [ and ] step the
pub mod PdfExportPage {
    pub use super::Page::{ABOUT, BACK};
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "choose",
    };
    pub use super::Page::{EXPORT, HELP};
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static NEXT_PART: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "next part",
    };
    pub use super::Page::OPEN_SET;
    pub static PICK: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub use super::Page::{QUIT_NOW, REDO, SAVE, SILENCE, UNDO};
    pub static EVERYWHERE: &[&Binding] = &[
        &SAVE, &OPEN_SET, &EXPORT, &SILENCE, &UNDO, &REDO, &HELP, &ABOUT, &QUIT_NOW,
    ];
    pub static IN_HELP: &[&Binding] = &[&BACK, &MOVE, &CHOOSE, &LESS, &MORE, &PICK, &NEXT_PART];
    pub static IN_LEGEND: &[&Binding] = &[&BACK, &MOVE, &CHOOSE, &LESS, &MORE, &PICK, &NEXT_PART];
    pub static CLASS: KeyClass = KeyClass {
        name: "PdfExportPage",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Export dialog: the kinds of export by category, ENTER on MIDI opening a flyout of its kinds, where ENTER exports.
pub mod ExportDialog {
    pub use super::ChoiceDialog::CHOOSE;
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CLOSE_FLYOUT: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "back",
    };
    pub use super::ChoiceDialog::{COMPLETE, ERASE};
    pub static EXPORT: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "export",
    };
    pub use super::ChoiceDialog::{MOVE, SEARCH};
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &CHOOSE,
        &EXPORT,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &CHOOSE,
        &EXPORT,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ExportDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker under headings: Space or Enter opens and closes a heading, PgUp and PgDn jump between headings, and typing searches every choice.
pub mod GroupedChoiceDialog {
    pub use super::ChoiceDialog::CHOOSE;
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CLOSE: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "close",
    };
    pub use super::ChoiceDialog::{COMPLETE, ERASE};
    pub static HEADING: Binding = Binding {
        keys: Keys::Steps {
            back: &["pageup"],
            forward: &["pagedown"],
        },
        name: "PgUp/PgDn",
        what: "next section",
    };
    pub use super::ChoiceDialog::MOVE;
    pub static OPEN: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "open",
    };
    pub use super::ChoiceDialog::SEARCH;
    pub static START_SEARCH: Binding = Binding {
        keys: Keys::Many(&[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
            "r", "s", "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7",
            "8", "9", "!", "\"", "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/",
            ":", ";", "<", "=", ">", "?", "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~",
        ]),
        name: "A-Z 0-9",
        what: "search",
    };
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &OPEN,
        &CLOSE,
        &CHOOSE,
        &HEADING,
        &START_SEARCH,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &OPEN,
        &CLOSE,
        &CHOOSE,
        &HEADING,
        &START_SEARCH,
        &SEARCH,
        &ERASE,
        &COMPLETE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "GroupedChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Sound dialog: Up and Down move, Space or Enter opens a group's flyout, where Enter takes a sound and Esc or Left closes it; / searches every
pub mod SoundDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub static CLOSE: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "close",
    };
    pub static COMPLETE: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "complete",
    };
    pub static ERASE: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "erase",
    };
    pub static FIND: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "open",
    };
    pub static LISTEN: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "listen",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub static MOVE_IN_FLYOUT: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static NOTE_LESS: Binding = Binding {
        keys: Keys::Many(&["[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static NOTE_MORE: Binding = Binding {
        keys: Keys::Many(&["]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static OPEN: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "open",
    };
    pub static SEARCH: Binding = Binding {
        keys: Keys::One("/"),
        name: "/",
        what: "search",
    };
    pub static STOP_LISTENING: Binding = Binding {
        keys: Keys::One("l"),
        name: "L",
        what: "stop  ",
    };
    pub static TAKE_NOTE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub static TYPE: Binding = Binding {
        keys: Keys::Many(&[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
            "r", "s", "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7",
            "8", "9", "!", "\"", "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/",
            ":", ";", "<", "=", ">", "?", "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~",
            "space",
        ]),
        name: "A-Z 0-9",
        what: "search",
    };
    pub static TYPE_NOTE: Binding = Binding {
        keys: Keys::Many(&[
            "a", "b", "c", "d", "e", "f", "g", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9",
            "#",
        ]),
        name: "A-G",
        what: "type a note",
    };
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE,
        &MOVE,
        &MOVE_IN_FLYOUT,
        &OPEN,
        &CHOOSE,
        &SEARCH,
        &TYPE,
        &FIND,
        &ERASE,
        &COMPLETE,
        &LISTEN,
        &STOP_LISTENING,
        &NOTE_LESS,
        &NOTE_MORE,
        &TYPE_NOTE,
        &TAKE_NOTE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE,
        &MOVE,
        &MOVE_IN_FLYOUT,
        &OPEN,
        &CHOOSE,
        &SEARCH,
        &TYPE,
        &FIND,
        &ERASE,
        &COMPLETE,
        &LISTEN,
        &STOP_LISTENING,
        &NOTE_LESS,
        &NOTE_MORE,
        &TYPE_NOTE,
        &TAKE_NOTE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "SoundDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A list where several choices can be picked: Up and Down move, Space turns one on or off, Enter finishes and Esc cancels.
pub mod PickManyDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static DONE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "done",
    };
    pub static FLIP: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "toggle",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &DONE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &DONE];
    pub static CLASS: KeyClass = KeyClass {
        name: "PickManyDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// An instrument's Keyswitch Map: Up and Down move through the ten slots and down to the buttons, Left and Right move between the slot's name and its note, N names the slot, Enter opens its note picker, Bksp empties it, and Esc is CANCEL; OK is Enter on its button.
pub mod KeyswitchMapDialog {
    use super::{Binding, KeyClass, Keys};
    pub static ALONG_BUTTONS: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub use super::Dialog::CANCEL;
    pub static CLEAR: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "clear",
    };
    pub static CLOSE_PICKER: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "close",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "move",
    };
    pub static NOTE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "note",
    };
    pub static PICK_NOTE: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "note",
    };
    pub static PICK_OCTAVE: Binding = Binding {
        keys: Keys::Many(&["up", "down"]),
        name: "↑↓",
        what: "octave",
    };
    pub static PRESS: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "answer",
    };
    pub static RENAME: Binding = Binding {
        keys: Keys::Many(&["n", "f2"]),
        name: "N/F2",
        what: "rename",
    };
    pub static TAKE_NOTE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub static TO_NAME: Binding = Binding {
        keys: Keys::One("left"),
        name: "←",
        what: "name",
    };
    pub static TO_NOTE: Binding = Binding {
        keys: Keys::One("right"),
        name: "→",
        what: "note",
    };
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &TO_NOTE,
        &TO_NAME,
        &RENAME,
        &NOTE,
        &CLEAR,
        &ALONG_BUTTONS,
        &PRESS,
        &PICK_NOTE,
        &PICK_OCTAVE,
        &TAKE_NOTE,
        &CLOSE_PICKER,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &TO_NOTE,
        &TO_NAME,
        &RENAME,
        &NOTE,
        &CLEAR,
        &ALONG_BUTTONS,
        &PRESS,
        &PICK_NOTE,
        &PICK_OCTAVE,
        &TAKE_NOTE,
        &CLOSE_PICKER,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchMapDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Row dialog, one row of numbers: Left and Right move, [ and ] change the number, I inserts a cell and D removes one, Bksp puts back the usual row, Enter is OK and Esc is CANCEL.
pub mod RowDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static DONE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "done",
    };
    pub static INSERT_CELL: Binding = Binding {
        keys: Keys::One("i"),
        name: "I",
        what: "insert cell",
    };
    pub static LESS: Binding = Binding {
        keys: Keys::Many(&["down", "[", "-"]),
        name: "[",
        what: "dec",
    };
    pub static MORE: Binding = Binding {
        keys: Keys::Many(&["up", "]", "+", "="]),
        name: "]",
        what: "inc",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right"]),
        name: "←→",
        what: "move",
    };
    pub static REMOVE_CELL: Binding = Binding {
        keys: Keys::One("d"),
        name: "D",
        what: "remove cell",
    };
    pub static USUAL: Binding = Binding {
        keys: Keys::One("backspace"),
        name: "Bksp",
        what: "usual row",
    };
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &LESS,
        &MORE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &USUAL,
        &DONE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &MOVE,
        &LESS,
        &MORE,
        &INSERT_CELL,
        &REMOVE_CELL,
        &USUAL,
        &DONE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "RowDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The dialog that picks a step's keyswitches: Up and Down move, Space turns the slot under the cursor on or off, a digit turns its slot on or off, Enter is OK and Esc is CANCEL, the two shown as buttons.
pub mod KeyswitchDialog {
    pub use super::Dialog::CANCEL;
    pub use super::PickManyDialog::{DONE, FLIP, MOVE};
    use super::{Binding, KeyClass, Keys};
    pub static TOGGLE_SLOT: Binding = Binding {
        keys: Keys::Many(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
        name: "0-9",
        what: "toggle",
    };
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &TOGGLE_SLOT, &DONE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &FLIP, &TOGGLE_SLOT, &DONE];
    pub static CLASS: KeyClass = KeyClass {
        name: "KeyswitchDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The Chord dialog, three lists side by side: the arrows move, Tab goes to the next list, Space turns a tension on or off, Space or Enter on a category of scales opens its flyout, where Enter picks, and Enter elsewhere takes the chord.
pub mod ChordDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CHOOSE: Binding = Binding {
        keys: Keys::One("enter"),
        name: "ENTER",
        what: "choose",
    };
    pub static CLOSE_FLYOUT: Binding = Binding {
        keys: Keys::Many(&["escape"]),
        name: "ESC",
        what: "close",
    };
    pub static FLIP: Binding = Binding {
        keys: Keys::One("space"),
        name: "Space",
        what: "toggle",
    };
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static NEXT_LIST: Binding = Binding {
        keys: Keys::One("tab"),
        name: "Tab",
        what: "next list",
    };
    pub static OPEN: Binding = Binding {
        keys: Keys::Many(&["space", "enter"]),
        name: "Space/ENTER",
        what: "open",
    };
    pub static IN_HELP: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &NEXT_LIST,
        &FLIP,
        &OPEN,
        &CHOOSE,
    ];
    pub static IN_LEGEND: &[&Binding] = &[
        &CANCEL,
        &CLOSE_FLYOUT,
        &MOVE,
        &NEXT_LIST,
        &FLIP,
        &OPEN,
        &CHOOSE,
    ];
    pub static CLASS: KeyClass = KeyClass {
        name: "ChordDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// A picker laid out as a grid, which all four arrows move over and which doesn't search: Tab and Shift+Tab turn its pages.
pub mod GridChoiceDialog {
    pub use super::ChoiceDialog::{CHOOSE, COMPLETE, ERASE};
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static MOVE: Binding = Binding {
        keys: Keys::Many(&["left", "right", "up", "down"]),
        name: "←↑↓→",
        what: "move",
    };
    pub static OTHER_PAGE: Binding = Binding {
        keys: Keys::Steps {
            back: &["shift+tab"],
            forward: &["tab"],
        },
        name: "Tab/Shift+Tab",
        what: "other page",
    };
    pub use super::ChoiceDialog::SEARCH;
    pub static IN_HELP: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &OTHER_PAGE];
    pub static IN_LEGEND: &[&Binding] = &[&CANCEL, &MOVE, &CHOOSE, &OTHER_PAGE];
    pub static CLASS: KeyClass = KeyClass {
        name: "GridChoiceDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The F1 dialog: Tab, Left and Right turn between its two panels, and F1 closes it like Enter and Esc, off the legend.
pub mod HelpDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CLOSE: Binding = Binding {
        keys: Keys::Many(&["enter", "escape", "f1"]),
        name: "ENTER/ESC",
        what: "close",
    };
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "HelpDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}

/// The About dialog: Enter or Esc closes it.
pub mod AboutDialog {
    pub use super::Dialog::CANCEL;
    use super::{Binding, KeyClass, Keys};
    pub static CLOSE: Binding = Binding {
        keys: Keys::Many(&["enter", "escape"]),
        name: "ENTER/ESC",
        what: "close",
    };
    pub static IN_HELP: &[&Binding] = &[&CLOSE];
    pub static IN_LEGEND: &[&Binding] = &[&CLOSE];
    pub static CLASS: KeyClass = KeyClass {
        name: "AboutDialog",
        in_help: IN_HELP,
        in_legend: IN_LEGEND,
    };
}
