// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set being edited: the set, the file it came from, whether it changed since,
//! and the current song.

mod adding;
mod arrangement;
pub mod clips;
pub mod history;
pub mod named;
pub mod new_set;
pub mod patterns;
pub mod settings;
pub mod uses;

use std::path::{Path, PathBuf};

use llamatron_engine::error::RenderError;
use llamatron_engine::realizer::grid::Grid;
use llamatron_engine::realizer::SongRealizer;
use llamatron_model::file::corrections::Correction;
use llamatron_model::file::data::Data;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::migrations::Conversion;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_names::{fill, page_names};
use llamatron_strings::{errors, messages, named};

use crate::document::history::{describe_change, renamed_items, History, Renames, Snapshot};
use crate::version::PROGRAM_VERSION;

/// What a step back or forward in the history did: the set is the step's, with what the step changed and renamed; or
/// the step's set could not be read, so the set stays as it is and so does the step, with what it would have changed.
pub enum HistoryStep {
    Taken { what: String, renames: Renames },
    Refused { what: String },
}

pub struct Document {
    setlist: Setlist,
    path: Option<PathBuf>,
    dirty: bool,
    current: String,
    /// The set as each key left it, for undo and redo, and the set as its file holds it, which says whether it needs saving.
    history: History,
    clean: Data,
    /// The set as its file held it when opened or last saved here, the version aside, which says whether something else has
    /// changed the file since.
    saved: Option<Data>,
    /// Whether the next change continues the step before rather than making one of its own.
    continuing: bool,
    /// How many undo steps the set's edits have made, so that an act of several keys knows whether it has made one.
    steps_made: u64,
    /// A count moved by every change to the set or to the current song, which real-time playback follows to hear an edit
    /// made while playing.
    revision: u64,
}

impl Document {
    /// A set held, saved at a path if it has one; its first song current.
    pub fn new(setlist: Setlist, path: Option<PathBuf>) -> Document {
        let current = setlist
            .song_names()
            .first()
            .map(|name| name.to_string())
            .unwrap_or_default();
        let clean = setlist.to_data();
        let saved = path.as_ref().map(|_| without_version(&clean));
        let history = History::new(Snapshot {
            data: clean.clone(),
            song: current.clone(),
        });
        Document {
            setlist,
            path,
            dirty: false,
            current,
            history,
            clean,
            saved,
            continuing: false,
            steps_made: 0,
            revision: 0,
        }
    }

    /// A new set, as the tracker opens on when no file is named, saved nowhere yet: a song of a main track and a drum
    /// track, each playing the instrument given (`new_set.rs`).
    pub fn new_set(main_instrument: Data, drum_instrument: Data) -> Result<Document, String> {
        Ok(Document::new(
            new_set::new_set(main_instrument, drum_instrument)?,
            None,
        ))
    }

    /// The text saving writes: the set with the program's version.
    pub fn file_text(&self) -> String {
        use llamatron_names::file_format::SetlistSetting;
        let mut data = self.setlist.to_data();
        if let Data::Map(pairs) = &mut data {
            let version = Data::text(SetlistSetting::VERSION);
            match pairs.iter_mut().find(|(key, _)| *key == version) {
                Some(pair) => pair.1 = Data::text(PROGRAM_VERSION),
                None => pairs.insert(0, (version, Data::text(PROGRAM_VERSION))),
            }
        }
        let file = as_file_layout(&data);
        dump_file_layout(&file)
    }

    /// Write the set to a file, making any folders it needs; a protected set's own file is never written over.
    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        if self.file_is_protected(Some(path)) {
            let words = [(fill::PATH, path.display().to_string().as_str().into())];
            return Err(named(errors::ERR_FILE_PROTECTED, &words));
        }
        if let Some(folder) = path
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
        {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        std::fs::write(path, self.file_text()).map_err(|error| error.to_string())?;
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        self.clean = self.setlist.to_data();
        self.saved = Some(without_version(&self.clean));
        Ok(())
    }

    /// Save the set under a name chosen for it: a copy of a protected set is the person's own, so the copy isn't protected.
    pub fn save_as(&mut self, path: &Path) -> Result<(), String> {
        use llamatron_names::file_format::SetlistSetting;
        if self.is_protected() && self.path.as_deref().is_some_and(|own| own != path) {
            self.setlist.set_written(SetlistSetting::PROTECTED, None);
        }
        self.save(path)
    }

    /// Whether the set is protected, as the demos are.
    fn is_protected(&self) -> bool {
        use llamatron_names::file_format::SetlistSetting;
        matches!(
            self.setlist.stored_value(SetlistSetting::PROTECTED),
            Some(Data::Bool(true))
        )
    }

    /// Whether saving to a path, or where the set came from, would write over a protected set's own file.
    pub fn file_is_protected(&self, path: Option<&Path>) -> bool {
        let path = path.or(self.path.as_deref());
        self.is_protected()
            && path.is_some()
            && path == self.path.as_deref()
            && path.is_some_and(Path::exists)
    }

    /// What the set's file holds now, the version aside, or None with no file or one that can't be read.
    fn file_now(&self) -> Option<Data> {
        let path = self.path.as_ref()?;
        let text = std::fs::read_to_string(path).ok()?;
        let setlist = Setlist::read_text(&text).ok()?;
        Some(without_version(&setlist.to_data()))
    }

    /// Whether the set's file already holds exactly what saving would write, in order, so that saving would change nothing;
    /// a set whose file holds it has nothing unsaved.
    pub fn file_holds_this_set(&mut self) -> bool {
        let holds = self
            .file_now()
            .is_some_and(|held| held == without_version(&self.setlist.to_data()));
        if holds {
            self.dirty = false;
        }
        holds
    }

    /// Whether something else has changed the set's file since it was opened or saved here; a file that can no longer be
    /// read counts as changed, so that saving asks before writing over it.
    pub fn file_changed_elsewhere(&self) -> bool {
        let Some(path) = self.path.as_ref() else {
            return false;
        };
        if !path.exists() {
            return false;
        }
        self.file_now() != self.saved
    }

    /// The set a file holds with each value that cannot be used but has an allowed value near it changed to that value,
    /// the corrections made, and what the status line says of a file in an older layout, converted. A set that took
    /// corrections or a conversion is unsaved, since its file still holds what it did.
    pub fn open_corrected(path: &Path) -> Result<OpenedSet, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let read = Setlist::read_text_corrected(&text).map_err(|error| error.message)?;
        let note = conversion_note(&read.conversion);
        let mut document = Document::new(with_a_song(read.setlist)?, Some(path.to_path_buf()));
        if !read.corrections.is_empty() || note.is_some() {
            document.dirty = true;
        }
        Ok(OpenedSet {
            document,
            corrections: read.corrections,
            note,
        })
    }

    /// The set a file holds, opened as the tracker opens it.
    pub fn open(path: &Path) -> Result<Document, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let setlist = with_a_song(Setlist::read_text(&text).map_err(|error| error.message)?)?;
        Ok(Document::new(setlist, Some(path.to_path_buf())))
    }

    pub fn setlist(&self) -> &Setlist {
        &self.setlist
    }

    /// The current song. The document keeps it in the set: it refuses to delete a set's last song, follows a rename of
    /// the current one, and after an undo or a redo makes the first song current where the one before is gone.
    #[expect(
        clippy::expect_used,
        reason = "the document's own methods keep the current song in the set"
    )]
    pub fn song(&self) -> &Song {
        self.setlist
            .song(&self.current)
            .expect("the current song is always in the set")
    }

    pub fn current_song_name(&self) -> &str {
        &self.current
    }

    /// Make another of the set's songs current, which changes nothing in the file.
    pub fn select_song(&mut self, name: &str) {
        if self.setlist.song(name).is_some() {
            self.current = name.to_string();
            self.revision += 1;
        }
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// The file's name without its folders, for the header's crumb, or None before the set is saved.
    pub fn file_name(&self) -> Option<String> {
        self.path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().to_string())
    }

    /// Take up the set another program's file holds in place of this one's, keeping this one's own file, as the screen tour
    /// does where a page not ported yet changed the set.
    pub fn take_up(&mut self, file: &Path, dirty: bool, song: &str) -> Result<(), String> {
        let text = std::fs::read_to_string(file)
            .map_err(|error| format!("{}: {error}", file.display()))?;
        let setlist = Setlist::read_text(&text)
            .map_err(|error| format!("{}: {}", file.display(), error.message))?;
        self.setlist =
            with_a_song(setlist).map_err(|problem| format!("{}: {problem}", file.display()))?;
        self.dirty = dirty;
        self.current = song.to_string();
        self.record_edit();
        Ok(())
    }

    /// The count every change to the set or the current song moves.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Make one change to the set, and note that it needs saving.
    pub fn change_set(&mut self, change: impl FnOnce(&mut Setlist)) {
        change(&mut self.setlist);
        self.dirty = true;
        self.revision += 1;
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            data: self.setlist.to_data(),
            song: self.current.clone(),
        }
    }

    /// Note the set as a key left it, a step to undo where it changed.
    pub fn record_edit(&mut self) -> bool {
        let snapshot = self.snapshot();
        if std::mem::take(&mut self.continuing) {
            let recorded = self.history.record_continuing(snapshot);
            // A step taken back to where it began may leave the set as its file holds it.
            self.dirty = self.setlist.to_data() != self.clean;
            return recorded;
        }
        let recorded = self.history.record(snapshot);
        if recorded {
            self.steps_made += 1;
        }
        recorded
    }

    /// How many undo steps the set's edits have made.
    pub fn undo_step_count(&self) -> u64 {
        self.steps_made
    }

    /// Have the next change continue the step before, as the carries of one move do, so that undo takes them back at once.
    pub fn continue_edit(&mut self) {
        self.continuing = true;
    }

    /// Take the last step back, or None when there is nothing to undo. A step whose set cannot be read is refused and
    /// stays the last step.
    pub fn undo(&mut self) -> Option<HistoryStep> {
        let leaving = self.snapshot();
        let arriving = self.history.undo()?;
        let step = self.restore(&leaving, arriving);
        if matches!(step, HistoryStep::Refused { .. }) {
            self.history.redo();
        }
        Some(step)
    }

    /// Make again the last step undone, or None when there is nothing to redo. A step whose set cannot be read is
    /// refused and stays the next to redo.
    pub fn redo(&mut self) -> Option<HistoryStep> {
        let leaving = self.snapshot();
        let arriving = self.history.redo()?;
        let step = self.restore(&leaving, arriving);
        if matches!(step, HistoryStep::Refused { .. }) {
            self.history.undo();
        }
        Some(step)
    }

    /// Make the set the one a step of the history holds, refusing, with the set as it is, where the step's cannot be
    /// read.
    fn restore(&mut self, leaving: &Snapshot, arriving: Snapshot) -> HistoryStep {
        let what = describe_change(leaving, &arriving);
        let renames = renamed_items(leaving, &arriving);
        let Ok(setlist) = Setlist::from_data(&arriving.data) else {
            return HistoryStep::Refused { what };
        };
        self.setlist = setlist;
        self.revision += 1;
        self.current = if self.setlist.song(&arriving.song).is_some() {
            arriving.song
        } else {
            self.setlist
                .song_names()
                .first()
                .map(|name| name.to_string())
                .unwrap_or_default()
        };
        self.dirty = self.setlist.to_data() != self.clean;
        HistoryStep::Taken { what, renames }
    }

    /// Where the set's data differs from the data it opened or was last saved with, by its top-level names, for the screen
    /// tour to say why a stop's unsaved mark differs.
    pub fn differences_from_clean(&self) -> Vec<String> {
        let now = self.setlist.to_data();
        let names = |data: &Data| -> Vec<String> {
            data.as_map().map_or(Vec::new(), |pairs| {
                pairs
                    .iter()
                    .filter_map(|(key, _)| key.as_str().map(str::to_string))
                    .collect()
            })
        };
        let mut keys = names(&now);
        keys.extend(
            names(&self.clean)
                .into_iter()
                .filter(|key| !names(&now).contains(key)),
        );
        keys.into_iter()
            .filter(|key| now.get(key) != self.clean.get(key))
            .collect()
    }

    /// Note that the set changed, so that it needs saving.
    pub fn changed(&mut self) {
        self.dirty = true;
    }
}

/// A set's data without the version that wrote it, which saving always brings up to date, for comparing.
fn without_version(data: &Data) -> Data {
    use llamatron_names::file_format::SetlistSetting;
    match data {
        Data::Map(pairs) => Data::Map(
            pairs
                .iter()
                .filter(|(key, _)| key.as_str() != Some(SetlistSetting::VERSION))
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

impl Document {
    /// The set's name, its file's name without the ending, or untitled until it is saved.
    pub fn title(&self) -> String {
        self.path
            .as_ref()
            .and_then(|path| path.file_stem())
            .map_or(page_names::UNTITLED.to_string(), |stem| {
                stem.to_string_lossy().to_string()
            })
    }

    /// The folder the current song's exports go in, the set's file's, or None until the set is saved.
    pub fn export_directory(&self) -> Option<PathBuf> {
        let path = self.path.as_ref()?;
        let folder = path.parent().map(Path::to_path_buf).unwrap_or_default();
        Some(if folder.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            folder
        })
    }

    /// What the current song's exports are named after: <set>_<song>.
    pub fn export_name(&self) -> String {
        format!("{}_{}", self.title(), self.current)
    }

    /// The current song played into its clips, from its own seed, as an export plays it.
    pub fn rendered(&self) -> Result<Grid, String> {
        SongRealizer::new(&self.setlist, self.song(), None)
            .render()
            .map_err(|error| match error {
                RenderError::Refused(problem) => problem,
            })
    }
}

/// A set opened from its file: the document, the corrections its values took, and what the status line says of a file
/// converted from an older layout, if it was.
pub struct OpenedSet {
    pub document: Document,
    pub corrections: Vec<Correction>,
    pub note: Option<String>,
}

/// A set the tracker can open: one holding a song, since every page works on the current song; a file with none is
/// refused.
fn with_a_song(setlist: Setlist) -> Result<Setlist, String> {
    if setlist.song_names().is_empty() {
        return Err(errors::ERR_LAST_SONG.to_string());
    }
    Ok(setlist)
}

/// What the status line says of a file converted from an older layout, or None for a file read as it is.
fn conversion_note(conversion: &Conversion) -> Option<String> {
    conversion
        .moved
        .then(|| messages::MSG_CONVERTED.to_string())
}

#[cfg(test)]
mod conversion_tests {
    use super::*;

    /// A file saved by an older version opens converted, unsaved, its note for the status line saying so; a current file
    /// opens with no note.
    #[test]
    fn an_older_file_opens_converted_and_unsaved() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let older = Document::open_corrected(&folder.join("older_version.yml"))
            .expect("the older set opens");
        assert!(
            older
                .note
                .as_deref()
                .is_some_and(|note| note.starts_with(messages::MSG_CONVERTED)),
            "{:?}",
            older.note
        );
        assert!(older.document.is_dirty());
        let current = Document::open_corrected(&folder.join("clip_of_two_patterns.yml"))
            .expect("the set opens");
        assert_eq!(current.note, None);
    }

    /// A set opened without a generator of an unknown kind holds no use of it: it plays, and what saving writes opens
    /// again with nothing to correct.
    #[test]
    fn a_set_opened_without_an_unknown_kind_plays_and_opens_again() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data")
            .join("generator_of_unknown_kind.yml");
        let opened = Document::open_corrected(&path).expect("the set opens corrected");
        assert_eq!(opened.corrections.len(), 1);
        let chain = "both";
        let chain = opened.document.setlist().chain(chain);
        let steps = chain.expect("the chain stays").steps();
        assert_eq!(steps.len(), 1, "the chain's other step stays");
        assert!(opened.document.rendered().is_ok());
        let text = opened.document.file_text();
        let again = Setlist::read_text_corrected(&text).expect("the saved set opens");
        assert_eq!(again.corrections, Vec::new());
        assert!(Setlist::read_text(&text).is_ok());
    }
}
