// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set being edited, with its file, its current song and its history.

mod adding;
pub mod arrangement;
pub mod clip_slots;
pub mod clips;
pub mod history;
pub mod lists;
pub mod matrix_columns;
pub mod named;
pub mod patterns;
pub mod sound_tabs;
#[cfg(any(test, feature = "testing"))]
mod testing;
pub mod whole_pattern;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::error::RenderError;
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::realizer::SongRealizer;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::file::constants::file_format;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::migrations::Conversion;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::new_set::new_set;
use llamatron_model::objects::setlist::{self, Setlist};
use llamatron_model::objects::song::Song;
use llamatron_strings::{errors, messages};

use crate::document::history::{describe_change, renamed_items, History, Renames, Snapshot};
use crate::prelude::*;
use crate::version::PROGRAM_VERSION;

/// What an undo or a redo did: what it changed, as its message says it, and the items it renamed.
pub struct HistoryStep {
    pub what: String,
    pub renames: Renames,
}

/// Where a gesture began in the undo history, so that every edit it makes joins one undo step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GestureStart(u64);

pub struct Document {
    setlist: Setlist,
    path: Option<PathBuf>,
    dirty: bool,
    current: String,
    history: History,
    /// The set as it was opened or last saved, to tell whether it has unsaved changes.
    clean: Setlist,
    /// The same without the version, or None if there is no file. Used to notice that something
    /// else changed the file.
    saved: Option<Data>,
    continues_last_step: bool,
    steps_made: u64,
    /// What the set is at, told apart from every other set's, so that what was worked out from it is known to stand
    /// until it changes, even where another set is opened in its place.
    revision: u64,
}

/// The next revision of any set the program holds, none the same as another's.
fn next_revision() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Document {
    pub fn new(setlist: Setlist, path: Option<PathBuf>) -> Document {
        let current = setlist.song_names().first().map(|name| name.to_string()).unwrap_or_default();
        let clean = setlist.clone();
        let saved = path.as_ref().map(|_| without_version(&clean.to_data()));
        let history = History::new(Snapshot { set: clean.clone(), song: current.clone() });
        Document {
            setlist,
            path,
            dirty: false,
            current,
            history,
            clean,
            saved,
            continues_last_step: false,
            steps_made: 0,
            revision: next_revision(),
        }
    }

    pub fn new_set() -> Result<Document, String> {
        Ok(Document::new(new_set()?, None))
    }

    pub fn file_text(&self) -> String {
        use file_format::SetlistWords;
        let mut data = self.setlist.to_data();
        if let Data::Map(pairs) = &mut data {
            let version = Data::text(SetlistWords::VERSION);
            match pairs.iter_mut().find(|(key, _)| *key == version) {
                Some(pair) => pair.1 = Data::text(PROGRAM_VERSION),
                None => pairs.insert(0, (version, Data::text(PROGRAM_VERSION))),
            }
        }
        let file = as_file_layout(&data);
        dump_file_layout(&file)
    }

    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        if self.file_is_protected(Some(path)) {
            let words = [(fill::PATH, path.display().to_string().as_str().into())];
            return Err(named(errors::ERR_FILE_PROTECTED, &words));
        }
        if let Some(folder) = path.parent().filter(|folder| !folder.as_os_str().is_empty()) {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        std::fs::write(path, self.file_text()).map_err(|error| error.to_string())?;
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        self.clean = self.setlist.clone();
        self.saved = Some(without_version(&self.clean.to_data()));
        Ok(())
    }

    pub fn save_as(&mut self, path: &Path) -> Result<(), String> {
        if self.setlist.get(&setlist::PROTECTED)
            && self.path.as_deref().is_some_and(|own| own != path)
        {
            self.setlist.unset(&setlist::PROTECTED);
        }
        self.save(path)
    }

    pub fn file_is_protected(&self, path: Option<&Path>) -> bool {
        let path = path.or(self.path.as_deref());
        self.setlist.get(&setlist::PROTECTED)
            && path.is_some()
            && path == self.path.as_deref()
            && path.is_some_and(Path::exists)
    }

    fn read_file_data(&self) -> Option<Data> {
        let path = self.path.as_ref()?;
        let text = std::fs::read_to_string(path).ok()?;
        let setlist = Setlist::read_text(&text).ok()?;
        Some(without_version(&setlist.to_data()))
    }

    /// Whether the set's file holds the set as it stands.
    pub fn file_holds_set(&self) -> bool {
        self.read_file_data().is_some_and(|held| held == without_version(&self.setlist.to_data()))
    }

    pub fn mark_saved_if_file_matches(&mut self) -> bool {
        let holds = self.file_holds_set();
        if holds {
            self.dirty = false;
        }
        holds
    }

    /// A file that cannot be read counts as changed, so that saving asks first.
    pub fn file_changed_elsewhere(&self) -> bool {
        let Some(path) = self.path.as_ref() else {
            return false;
        };
        if !path.exists() {
            return false;
        }
        self.read_file_data() != self.saved
    }

    /// A set opened with the note an older file's conversion gives; a converted set counts as unsaved.
    pub fn open_with_note(path: &Path) -> Result<LoadedDocument, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let read = Setlist::read_text_with_conversion(&text).map_err(|error| error.message)?;
        let note = conversion_note(&read.conversion);
        let mut document = Document::new(require_song(read.setlist)?, Some(path.to_path_buf()));
        document.dirty = note.is_some();
        Ok(LoadedDocument { document, note })
    }

    pub fn open(path: &Path) -> Result<Document, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let setlist = require_song(Setlist::read_text(&text).map_err(|error| error.message)?)?;
        Ok(Document::new(setlist, Some(path.to_path_buf())))
    }

    pub fn setlist(&self) -> &Setlist {
        &self.setlist
    }

    #[expect(
        clippy::expect_used,
        reason = "the document's own methods keep the current song in the set"
    )]
    pub fn song(&self) -> &Song {
        self.setlist.song(&self.current).expect("the current song is always in the set")
    }

    pub fn current_song_name(&self) -> &str {
        &self.current
    }

    pub fn select_song(&mut self, name: &str) {
        if self.setlist.song(name).is_some() {
            self.current = name.to_string();
            self.revision = next_revision();
        }
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn file_name(&self) -> Option<String> {
        self.path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().to_string())
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn change_set(&mut self, change: impl FnOnce(&mut Setlist)) {
        change(&mut self.setlist);
        self.dirty = true;
        self.revision = next_revision();
    }

    /// Changes the set where the change can be made, and marks it changed only then; whether it was made.
    pub fn change_set_where(&mut self, change: impl FnOnce(&mut Setlist) -> bool) -> bool {
        self.change_set_in(|edited| if change(edited.setlist) { Ok(()) } else { Err(()) }).is_ok()
    }

    /// The set as an address reads it, on the current song.
    #[expect(
        clippy::expect_used,
        reason = "the document's own methods keep the current song in the set"
    )]
    pub fn scope(&self) -> ReadScope<'_> {
        ReadScope::new(&self.setlist, &self.current).expect("the current song is always in the set")
    }

    /// Changes the set, on the current song, giving back what the change answers, the current song following its own
    /// rename or deletion; nothing changes where the change is refused, and the refusal is given back.
    pub fn change_set_in<T, E>(
        &mut self,
        change: impl FnOnce(&mut EditScope<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let mut scope = EditScope { setlist: &mut self.setlist, song: self.current.clone() };
        let answered = change(&mut scope);
        if answered.is_ok() {
            self.current = scope.song;
            self.dirty = true;
            self.revision = next_revision();
        }
        answered
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot { set: self.setlist.clone(), song: self.current.clone() }
    }

    pub fn record_edit(&mut self) -> bool {
        let snapshot = self.snapshot();
        if std::mem::take(&mut self.continues_last_step) {
            let recorded = self.history.extend_last_step(snapshot);
            // The set may be back to what its file holds.
            self.dirty = self.setlist != self.clean;
            return recorded;
        }
        let recorded = self.history.record(snapshot);
        if recorded {
            self.steps_made += 1;
        }
        recorded
    }

    pub fn continue_edit(&mut self) {
        self.continues_last_step = true;
    }

    /// The mark of a gesture, such as digits typed or a drag, starting now.
    pub fn gesture_start(&self) -> GestureStart {
        GestureStart(self.steps_made)
    }

    /// Join the next edit to the gesture's one undo step, once the gesture has made one.
    pub fn continue_gesture(&mut self, start: GestureStart) {
        if self.steps_made > start.0 {
            self.continues_last_step = true;
        }
    }

    pub fn undo(&mut self) -> Option<HistoryStep> {
        let leaving = self.snapshot();
        let arriving = self.history.undo()?;
        Some(self.restore(&leaving, arriving))
    }

    pub fn redo(&mut self) -> Option<HistoryStep> {
        let leaving = self.snapshot();
        let arriving = self.history.redo()?;
        Some(self.restore(&leaving, arriving))
    }

    fn restore(&mut self, leaving: &Snapshot, arriving: Snapshot) -> HistoryStep {
        let what = describe_change(leaving, &arriving);
        let renames = renamed_items(leaving, &arriving);
        self.setlist = arriving.set;
        self.revision = next_revision();
        self.current = if self.setlist.song(&arriving.song).is_some() {
            arriving.song
        } else {
            self.setlist.song_names().first().map(|name| name.to_string()).unwrap_or_default()
        };
        self.dirty = self.setlist != self.clean;
        HistoryStep { what, renames }
    }
}

/// Saving always updates the version, so it is left out when sets are compared.
fn without_version(data: &Data) -> Data {
    use file_format::SetlistWords;
    match data {
        Data::Map(pairs) => Data::Map(
            pairs
                .iter()
                .filter(|(key, _)| key.as_str() != Some(SetlistWords::VERSION))
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

impl Document {
    /// Without a seed every call is a new take, as playing and exporting must be; a test gives one to repeat a take.
    pub fn rendered(&self, seed: Option<i64>) -> Result<ExportedSong, String> {
        SongRealizer::new(&self.setlist, self.song(), seed).render().map_err(|error| match error {
            RenderError::Refused(problem) => problem,
        })
    }
}

pub struct LoadedDocument {
    pub document: Document,
    pub note: Option<String>,
}

/// Refuses a set without songs, because every page works on the current one.
fn require_song(setlist: Setlist) -> Result<Setlist, String> {
    if setlist.song_names().is_empty() {
        return Err(errors::ERR_LAST_SONG.to_string());
    }
    Ok(setlist)
}

fn conversion_note(conversion: &Conversion) -> Option<String> {
    conversion.moved.then(|| messages::MSG_CONVERTED.to_string())
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_model::addresses::addressed::AddressedObject as _;
    use llamatron_model::addresses::TrackRef;
    use llamatron_model::objects::track::MUTE;

    use crate::testing::fixtures::empty_set;
    use crate::testing::test_names;

    #[test]
    fn a_write_through_an_address_is_stored_refused_when_bad_and_taken_back_by_undo() {
        let mut document = empty_set();
        let track = TrackRef { id: document.song().track_ids()[0] };
        let muted = Some(Data::Bool(true));
        assert!(document.change_set_in(|edited| track.write(edited, MUTE.id(), muted)).is_ok());
        // A front end records each action a person takes as one step.
        assert!(document.record_edit());
        assert_eq!(track.stored_value(document.scope(), MUTE.id()), Some(Data::Bool(true)));
        let bad = Some(Data::text(test_names::FOO));
        assert!(document.change_set_in(|edited| track.write(edited, MUTE.id(), bad)).is_err());
        assert_eq!(track.stored_value(document.scope(), MUTE.id()), Some(Data::Bool(true)));
        assert!(document.undo().is_some());
        assert_eq!(track.stored_value(document.scope(), MUTE.id()), None);
    }
}

#[cfg(test)]
mod conversion_tests {
    use llamatron_engine::realizer::TEST_SEED;
    use llamatron_model::objects::clip;

    use super::*;
    use crate::constants::spec::SONG;
    use crate::testing::found::track_named;
    use crate::testing::sets::set_path;
    use crate::testing::test_names::{CLIMB, LEAD};

    #[test]
    fn an_older_file_opens_converted_and_unsaved() {
        let older = Document::open_with_note(&set_path("opening/older_version.yml"))
            .expect("the older set opens");
        assert!(
            older.note.as_deref().is_some_and(|note| note.starts_with(messages::MSG_CONVERTED)),
            "{:?}",
            older.note
        );
        assert!(older.document.is_dirty());
        let current = Document::open_with_note(&set_path("pages/clip_of_two_patterns.yml"))
            .expect("the set opens");
        assert_eq!(current.note, None);
    }

    #[test]
    fn a_set_opened_without_an_unknown_kind_plays_and_opens_again() {
        let path = set_path("opening/generator_of_unknown_kind.yml");
        let opened =
            Document::open_with_note(&path).expect("the set opens without the unknown kind");
        let song = opened.document.setlist().song(SONG).expect("the song stays");
        let lead = track_named(song, LEAD).expect("the lead");
        let clip = song.scenes()[0].clip_slot(lead).expect("the clip stays");
        let known = vec![CLIMB.to_string()];
        assert_eq!(clip.get(&clip::GENERATORS), known, "the clip's other generator stays");
        assert!(opened.document.rendered(Some(TEST_SEED)).is_ok());
        let text = opened.document.file_text();
        assert!(Setlist::read_text(&text).is_ok());
    }
}
