// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The screen tour (internal_tools/compare_screens.py's ScreenTour) played again: the keys the Python tour pressed between
//! its stops pressed into the tracker, and the screen at each stop recorded as Textual composes it, every line's pieces of
//! text with the style each is drawn in, so that the two programs' screens compare.

use llamatron_names::characters;
use llamatron_names::environment;
use llamatron_names::fill;
use llamatron_names::keys;
use llamatron_names::name_templates;
use llamatron_names::words;
use llamatron_strings::cli;
use llamatron_strings::named;

use crate::keybindings::ListCursor as SearchKeys;
use crate::ui::app::Tracker;
use crate::ui::keys::pressed_key;
use crate::ui::keys::KeyItem;
use crate::ui::style::Style;
use crate::ui::text::Text;
use crate::widgets::geometry::{Area, Size};

/// One stop: the page on top, and every line of the screen as pieces of text, each with its style as Rich writes it.
pub struct Stop {
    pub page: String,
    pub screen: Vec<Vec<(String, String)>>,
}

/// The screen as Textual composes a page's lines: each piece over the screen's own style, the room after a line's text in
/// the background alone.
pub fn composed(tracker: &Tracker, width: usize, height: usize) -> Vec<Vec<(String, String)>> {
    composed_from(tracker.screen(), width, height)
}

/// Lines drawn, composed as `composed` composes the tracker's screen.
fn composed_from(screen: Vec<Text>, width: usize, height: usize) -> DrawnScreen {
    let base = Style::parse(&Style::words_of(&[
        words::DEFAULT,
        words::ON,
        words::DEFAULT,
    ]));
    let room = Style::parse(&Style::words_of(&[words::ON, words::DEFAULT]));
    let mut lines = Vec::new();
    for line in screen.into_iter().take(height) {
        let mut pieces = Vec::new();
        for segment in line.segments() {
            pieces.push((segment.text, base.and(&segment.style).written()));
        }
        let used = line.cell_len();
        if used < width {
            pieces.push((" ".repeat(width - used), room.written()));
        }
        lines.push(pieces);
    }
    while lines.len() < height {
        lines.push(vec![(" ".repeat(width), room.written())]);
    }
    lines
}

/// One stop of the Python's tour: the pages open there, from the main screen up, and the keys pressed since the stop before.
pub struct TourStop {
    pub stack: Vec<String>,
    /// The file the Python wrote its set to where the set changed by this stop, whether it then held unsaved changes, and
    /// its current song.
    pub set: Option<std::path::PathBuf>,
    pub dirty: bool,
    pub song: String,
    /// The types of generator the Python's Generators page showed open before the stop's keys; the Generators page has no
    /// headings now, so nothing takes them up.
    pub open_types: Vec<String>,
    /// Each key pressed, with the pages open as the Python pressed it.
    pub keys: Vec<TourKey>,
}

/// A key the Python pressed: its name, the pages and dialogs open as it pressed it, and, where the key before changed the
/// set, the file it wrote the set to then, whether the set held unsaved changes and its current song.
pub struct TourKey {
    pub key: String,
    pub stack: Vec<String>,
    pub set: Option<(std::path::PathBuf, bool, String)>,
}

/// Press each stop's keys and record the screen after them, then follow the Python's stack of pages where pages not ported
/// yet made the two part, so that the pages after them compare.
pub fn tour(
    tracker: &mut Tracker,
    width: usize,
    height: usize,
    stops: &[TourStop],
) -> Result<Vec<Stop>, String> {
    // The tests that made the tour count FluidSynth as installed.
    tracker.app.fluidsynth_installed = true;
    tracker.resize(width, height);
    // A tour never makes a sound or opens a MIDI port, whatever its keys launch.
    crate::playback::realtime::backend::SENDING_ALLOWED
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let mut recorded = Vec::new();
    for stop in stops {
        let mut unported = false;
        let mut last_unported = false;
        for key in &stop.keys {
            // A key pressed on a page or dialog not ported yet that changed the set leaves the Rust's behind, so it takes
            // up the Python's.
            if let (true, Some((file, dirty, song))) = (last_unported, &key.set) {
                tracker.app.document.take_up(file, *dirty, song)?;
            }
            // A page not ported yet takes no keys: where the Python's pages went from it, or where the Python opened a page
            // or dialog the Rust has not ported, the Rust follows them.
            if !tracker.top_is_ported() || key.stack.len() > tracker.depth() {
                tracker.follow(&key.stack);
            }
            last_unported = !tracker.top_is_ported();
            unported |= last_unported;
            tracker.press(&pressed_key(&key.key));
            // The terminal draws after every key, and a page may keep its scrolling as it draws, such as Arrange's window
            // over the tracks, so the tour draws after every key too.
            composed(tracker, width, height);
        }
        // Where the Python opened a page or a dialog the Rust did not, the Rust follows it before drawing, so that the stop
        // counts as waiting on what is not ported yet rather than differing.
        if stop.stack.len() > tracker.depth() {
            tracker.follow(&stop.stack);
        }
        // The screen is drawn first, since drawing a page may find a part of it not ported yet, which names it.
        let screen = composed(tracker, width, height);
        if std::env::var(environment::TOUR_STOP)
            .ok()
            .and_then(|stop| stop.parse::<usize>().ok())
            == Some(recorded.len())
        {
            eprintln!(
                "{}",
                named(
                    cli::MSG_TOUR_STOP_DIFFERS,
                    &[
                        (fill::STOP, (recorded.len()).to_string().into()),
                        (
                            fill::DIRTY,
                            (tracker.app.document.is_dirty()).to_string().into()
                        ),
                        (
                            fill::PLACES,
                            (format!("{:?}", tracker.app.document.differences_from_clean())).into()
                        )
                    ]
                )
            );
        }
        recorded.push(Stop {
            page: tracker.top().name().to_string(),
            screen,
        });
        tracker.follow(&stop.stack);
        // A page not ported yet that changed the set leaves the Rust's behind, so it takes up the Python's, and the pages after
        // it compare.
        if let (true, Some(file)) = (unported, &stop.set) {
            tracker.app.document.take_up(file, stop.dirty, &stop.song)?;
        }
    }
    Ok(recorded)
}

/// One place a walk of the program reached: the keys that reach it from the main screen, the page on top, its screen, and,
/// where a key there panicked, what the panic said.
pub struct Explored {
    pub keys: Vec<String>,
    pub page: String,
    /// What the cursor was on there, as the page says it.
    pub kind: String,
    /// The keys the page offered there, each the name its legend shows and what it does, where this place was the first of
    /// its kind; none for the places after.
    pub offered: Vec<(String, String)>,
    /// The page's own bindings offered there, each as its legend shows it with the keys of it the walk pressed, where this
    /// place was the first of its kind; none for the places after.
    pub bindings: Vec<(String, Vec<String>)>,
    pub screen: Vec<Vec<(String, String)>>,
    /// The top layer's own lines: a dialog's box, apart from the page it lies over, or else the whole screen's text.
    pub layer: Vec<String>,
    /// The area a widget of the page reported the cursor on, where one did and no dialog stood over the page.
    pub cursor: Option<Area>,
    pub panic: Option<String>,
}

/// Every binding a place offered that did nothing there, each a line saying where: every key of it pressed left the
/// screen as it was, status line and unsaved mark included, so that the legend offered a key that does nothing where the
/// cursor is (`UX.md`'s `G2`).
pub fn inert_bindings(explored: &[Explored]) -> Vec<String> {
    let screens: ScreensByPath<'_> = explored
        .iter()
        .filter(|place| place.panic.is_none())
        .map(|place| (place.keys.as_slice(), &place.screen))
        .collect();
    let mut found = Vec::new();
    for place in explored {
        for (shown, keys) in &place.bindings {
            if does_nothing(&screens, &place.keys, keys) {
                let path = place.keys.join(characters::SPACE.to_string().as_str());
                found.push(named(
                    name_templates::TOUR_INERT_BINDING,
                    &[
                        (fill::PAGE, place.page.as_str().into()),
                        (fill::KEYS, path.as_str().into()),
                        (fill::NAME, shown.as_str().into()),
                    ],
                ));
            }
        }
    }
    found
}

/// A drawn screen: its lines, each a run of segments of text and style.
type DrawnScreen = Vec<Vec<(String, String)>>;
/// Each place's screen by the keys that reach it.
type ScreensByPath<'a> = std::collections::HashMap<&'a [String], &'a DrawnScreen>;

/// Whether every key of a binding, pressed at a place, left the screen as it was there; false where a key's place was
/// not walked, as a key that panicked is not.
fn does_nothing(screens: &ScreensByPath<'_>, path: &[String], keys: &[String]) -> bool {
    let Some(before) = screens.get(path) else {
        return false;
    };
    keys.iter()
        .all(|key| screens.get(path_with(path, key).as_slice()) == Some(before))
}

/// A path one key further.
fn path_with(path: &[String], key: &str) -> Vec<String> {
    let mut further = path.to_vec();
    further.push(key.to_string());
    further
}

/// The keys that work on every page, which a page's own table leaves to the tracker.
const EVERYWHERE_KEYS: [&str; 9] = [
    keys::CTRL_S,
    keys::CTRL_O,
    keys::CTRL_X,
    keys::CTRL_T,
    keys::CTRL_Z,
    keys::CTRL_Y,
    keys::F1,
    keys::F2,
    keys::F3,
];
/// The keys whose job ends at an edge or a limit: the arrows that move, the keys that step a value, and Bksp, which
/// gives a value back or erases what is typed.
const KEYS_STOPPING_AT_LIMITS: [&str; 10] = [
    keys::LEFT,
    keys::RIGHT,
    keys::UP,
    keys::DOWN,
    keys::LEFT_BRACKET,
    keys::RIGHT_BRACKET,
    keys::MINUS,
    keys::PLUS,
    keys::EQUALS,
    keys::BACKSPACE,
];
/// A binding of this many keys or fewer has each pressed, such as the four arrows; one of more, such as every letter a search
/// takes, has its first alone.
const KEYS_EACH_PRESSED: usize = 4;
/// How many places a walk reaches at most, so that a page that opens pages without end cannot hold it up.
const MOST_PLACES: usize = 100_000;

/// Walk the program from the main screen on a set's text: at each kind of place reached, every key the page offers there is
/// pressed, and the place after it recorded; each place is rebuilt from the set afresh by pressing the keys that reach it, so
/// that no place sees what another did. The places a step deeper are reached side by side, a thread for each core, each
/// with a copy of the set of its own. A key that panics is recorded, not followed.
pub fn explore(
    set: &std::path::Path,
    folder: &std::path::Path,
    width: usize,
    height: usize,
) -> Result<Vec<Explored>, String> {
    let text =
        std::fs::read_to_string(set).map_err(|problem| format!("{}: {problem}", set.display()))?;
    let name = set.file_name().unwrap_or_default().to_os_string();
    crate::playback::realtime::backend::SENDING_ALLOWED
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let walker = Walker {
        text: &text,
        folder,
        name: &name,
        size: Size { width, height },
    };
    let mut walked = Walked::default();
    let mut level: Vec<Vec<String>> = vec![Vec::new()];
    while !level.is_empty() && walked.explored.len() < MOST_PLACES {
        let mut next = Vec::new();
        for (path, place) in walker.reach_level(&level) {
            next.extend(walked.record(path, place)?);
        }
        level = next;
    }
    Ok(walked.explored)
}

/// What a walk works from: the set's text, the folder its copies go in, the set's file name, and the screen's size.
struct Walker<'a> {
    text: &'a str,
    folder: &'a std::path::Path,
    name: &'a std::ffi::OsStr,
    size: Size,
}

impl Walker<'_> {
    /// Every place a step of the walk reaches, side by side, a thread for each core, each with a copy of the set of its
    /// own.
    fn reach_level(&self, level: &[Vec<String>]) -> Vec<(Vec<String>, Reached)> {
        let threads = std::thread::available_parallelism().map_or(1, |count| count.get());
        let chunk = level.len().div_ceil(threads);
        std::thread::scope(|scope| {
            let workers: Vec<_> = level
                .chunks(chunk)
                .enumerate()
                .map(|(place, paths)| scope.spawn(move || self.reach_all(place, paths)))
                .collect();
            workers
                .into_iter()
                .flat_map(|worker| worker.join().unwrap_or_default())
                .collect()
        })
    }

    /// The places one worker reaches, by the keys of each, in a copy of the set of its own.
    fn reach_all(&self, worker: usize, paths: &[Vec<String>]) -> Vec<(Vec<String>, Reached)> {
        let folder = named(
            name_templates::TOUR_WALKER_FOLDER,
            &[(fill::NUMBER, worker.to_string().into())],
        );
        let copy = self.folder.join(folder).join(self.name);
        let _ = std::fs::create_dir_all(copy.parent().unwrap_or(std::path::Path::new(".")));
        paths
            .iter()
            .map(|path| (path.clone(), reach(self.text, &copy, path, self.size)))
            .collect()
    }
}

/// What a walk has found: every place, the kinds of place seen, each of which has its keys tried once.
#[derive(Default)]
struct Walked {
    explored: Vec<Explored>,
    seen: std::collections::HashSet<Vec<String>>,
}

impl Walked {
    /// Record what a place's keys came to, and give the places a step deeper to walk from it, if its kind is new; a set
    /// refused ends the walk.
    fn record(&mut self, path: Vec<String>, place: Reached) -> Result<Vec<Vec<String>>, String> {
        let place = match place {
            Reached::Refused(problem) => return Err(problem),
            Reached::Panicked(said) => {
                self.explored.push(Explored {
                    keys: path,
                    page: String::new(),
                    kind: String::new(),
                    offered: Vec::new(),
                    bindings: Vec::new(),
                    screen: Vec::new(),
                    layer: Vec::new(),
                    cursor: None,
                    panic: Some(said),
                });
                return Ok(Vec::new());
            }
            Reached::Place(place) => place,
        };
        let is_new = !self.seen.contains(&place.kind);
        self.explored.push(Explored {
            keys: path.clone(),
            page: place.page,
            kind: place.kind[1].clone(),
            offered: if is_new { place.shown } else { Vec::new() },
            bindings: if is_new { place.bindings } else { Vec::new() },
            screen: place.screen,
            layer: place.layer,
            cursor: place.cursor,
            panic: None,
        });
        if !self.seen.insert(place.kind) {
            return Ok(Vec::new());
        }
        Ok(deeper_paths(&path, place.offered))
    }
}

/// The top layer's own lines: a dialog's box as it draws it, apart from the page under it, so that the edges of one do
/// not read as cutting the lines of the other; or the screen's text where the top is a page.
fn top_layer(tracker: &Tracker, screen: &[Vec<(String, String)>], width: usize) -> Vec<String> {
    if let Some(dialog) = tracker.top_dialog() {
        // A flyout open over its dialog is a layer of its own, its box from as far down and across as it is shifted.
        let shift = dialog.shift();
        let lines = dialog.box_lines(&tracker.app, width);
        return lines
            .iter()
            .skip(shift)
            .map(|line| line.slice(shift, line.cell_len()).text())
            .collect();
    }
    // A page's layer is its body alone, in its own area, so that a box its scrolling cuts at the area's edge meets that
    // edge rather than the status line, and drawn without what it lays over the whole screen, such as an Inset Window.
    let Some(top) = tracker.top_page() else {
        return Vec::new();
    };
    let height = screen.len();
    let first = crate::ui::page::header_lines(top, height);
    let room = crate::ui::page::body_room(top, &tracker.app, width, height);
    let page = crate::ui::page::page_lines(top, &tracker.app, width, height);
    page.iter().skip(first).take(room).map(Text::text).collect()
}

/// What pressing a place's keys from the main screen came to: the place, with its page, screen, kind and the keys it offers;
/// the set refused; or a panic, with what it said.
enum Reached {
    Place(PlaceSeen),
    Refused(String),
    Panicked(String),
}

/// A place reached: its page, its screen and top layer, its kind, the keys to press there, and the keys it shows.
struct PlaceSeen {
    page: String,
    screen: Vec<Vec<(String, String)>>,
    layer: Vec<String>,
    cursor: Option<Area>,
    kind: Vec<String>,
    offered: Vec<String>,
    shown: Vec<(String, String)>,
    bindings: Vec<(String, Vec<String>)>,
}

/// Rebuild a place at a screen's size: the set written afresh to its copy, opened, and the keys pressed from the main
/// screen.
fn reach(text: &str, copy: &std::path::Path, path: &[String], size: Size) -> Reached {
    let Size { width, height } = size;
    let reached = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<Reached, String> {
            std::fs::write(copy, text).map_err(|problem| problem.to_string())?;
            let document = crate::document::Document::open(copy)?;
            let mut tracker = Tracker::new(document);
            tracker.app.fluidsynth_installed = true;
            tracker.resize(width, height);
            // The terminal draws after every key, and a page may settle its cursor as it draws, so the walk draws too.
            for key in path {
                tracker.press(key);
                composed(&tracker, width, height);
            }
            let drawn = tracker.screen_drawn();
            let cursor = drawn.map.cursor();
            let screen = composed_from(drawn.lines, width, height);
            let offered = if tracker.app.quitting {
                Vec::new()
            } else {
                keys_to_press(&tracker)
            };
            // A kind of place is its top page or dialog and what the cursor is on there: each has its keys tried once, wherever
            // it was opened from.
            let kind = vec![
                tracker.top().name().to_string(),
                tracker.top().place_kind(&tracker.app),
            ];
            let mut shown: Vec<(String, String)> = Vec::new();
            for item in tracker.offered_keys() {
                let key = (item.label.clone(), item.what);
                if !shown.contains(&key) {
                    shown.push(key);
                }
            }
            let layer = top_layer(&tracker, &screen, width);
            let bindings = if tracker.app.quitting {
                Vec::new()
            } else {
                page_bindings(&tracker)
            };
            // A key that quits ends the program, which draws nothing more, so its place shows no screen.
            let screen = if tracker.app.quitting {
                Vec::new()
            } else {
                screen
            };
            Ok(Reached::Place(PlaceSeen {
                page: tracker.top().name().to_string(),
                screen,
                layer,
                cursor,
                kind,
                offered,
                shown,
                bindings,
            }))
        },
    ));
    match reached {
        Ok(Ok(place)) => place,
        Ok(Err(problem)) => Reached::Refused(problem),
        Err(panic) => Reached::Panicked(
            panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|text| text.to_string()))
                .unwrap_or_default(),
        ),
    }
}

/// The keys of a binding the walk presses: each of a binding of a few, the first of a binding of many.
fn pressed_of(item: &KeyItem) -> Vec<&'static str> {
    if item.keys.len() <= KEYS_EACH_PRESSED {
        item.keys.clone()
    } else {
        item.keys.iter().take(1).copied().collect()
    }
}

/// Whether a binding's job ends at an edge or a limit, so that pressed there it rightly changes nothing (`UX.md`'s
/// `K9`): every key of it moves, steps a value or gives one back with Bksp; it types characters; or it completes or
/// keeps a search.
fn stops_at_limits(item: &KeyItem) -> bool {
    let bounded = item
        .keys
        .iter()
        .all(|key| KEYS_STOPPING_AT_LIMITS.contains(key));
    let types =
        item.keys.len() > KEYS_EACH_PRESSED && item.keys.iter().all(|key| key.chars().count() == 1);
    let searching = item.is(&SearchKeys::COMPLETE) || item.is(&SearchKeys::KEEP);
    bounded || types || searching
}

/// The top page's bindings that should change the screen wherever they are offered, each as its legend shows it with
/// the keys of it the walk presses, each once; a binding whose job ends at an edge or a limit is left out.
fn page_bindings(tracker: &Tracker) -> Vec<(String, Vec<String>)> {
    let mut found: Vec<(String, Vec<String>)> = Vec::new();
    for item in tracker.offered_keys() {
        if stops_at_limits(&item) {
            continue;
        }
        let shown = named(
            name_templates::TOUR_BINDING,
            &[
                (fill::KEY, item.label.as_str().into()),
                (fill::WHAT, item.what.as_str().into()),
            ],
        );
        if !found.iter().any(|(known, _)| *known == shown) {
            let keys = pressed_of(&item).into_iter().map(str::to_string).collect();
            found.push((shown, keys));
        }
    }
    found
}

/// The keys to try where the tracker is now: each key of each binding the top page offers, or the first of a binding of many,
/// and on a page, not a dialog, the keys that work everywhere.
fn keys_to_press(tracker: &Tracker) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for item in tracker.offered_keys() {
        for key in pressed_of(&item) {
            if !keys.iter().any(|known| known == key) {
                keys.push(key.to_string());
            }
        }
    }
    if tracker.top_dialog().is_none() {
        for key in EVERYWHERE_KEYS {
            if !keys.iter().any(|known| known == key) {
                keys.push(key.to_string());
            }
        }
    }
    keys
}

/// The paths one key further than a path, one for each key offered at its end.
fn deeper_paths<Key: Clone>(path: &[Key], offered: Vec<Key>) -> Vec<Vec<Key>> {
    offered
        .into_iter()
        .map(|key| {
            let mut deeper = path.to_vec();
            deeper.push(key);
            deeper
        })
        .collect()
}
