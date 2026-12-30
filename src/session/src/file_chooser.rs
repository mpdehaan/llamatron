// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A file or a folder asked for in its dialog: the dialog opened for what the program asks, what its buttons and a
//! folder's new name do, the file chosen written, and what waits until the set is saved.

use std::path::{absolute, Path, PathBuf};

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::text_limit::TextLimit;
use llamatron_document::folder::{make_folder, Folder, FolderRow};
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_importers::import::MidiImport;
use llamatron_importers::import_dialog::ImportDialog;
use llamatron_model::commands::bars::CANCEL_FIRST_BUTTONS;
use llamatron_model::commands::dialog::{Check, Dialog, FileQuestion};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::commands::outcome::{AfterSaving, Outcome, ProgramRequest};
use llamatron_model::commands::pending_object::{AnswerTitles, SharedPending};
use llamatron_model::file::file_job::{FileUse, WrittenFile, MIDI_FILES};
use llamatron_model::file::set_file::{OPEN, SAVE, WRITE_FILE};
use llamatron_strings::errors::{ERR_CANT_IMPORT_TITLE, ERR_CANT_READ_MIDI};
use llamatron_strings::named;
use llamatron_strings::text::{files, fill};

use crate::file_dialog::{ChosenPath, FileAction, FileDialog};
use crate::open_dialog::{AnswerButton, OpenDialog};
use crate::program_start::terminal_folder;
use crate::prompts::Reply;
use crate::set_session::SetSession;

/// The working folder, as a path names it.
const WORKING_FOLDER: &str = ".";
/// What a new folder's name may contain: the longest name the system takes.
const FOLDER_NAME_LIMIT: TextLimit = TextLimit::ONE_LINE.at_most(255);

/// The folders the dialog that asks for a file opens in: the one an action last used a file of, and the one it starts
/// in where the set has no file.
pub(crate) struct FileFolders {
    used: Vec<(FileAction, PathBuf)>,
    start: PathBuf,
}

impl Default for FileFolders {
    /// No action has used a file, and the dialog starts in the working folder.
    fn default() -> FileFolders {
        FileFolders { used: Vec::new(), start: PathBuf::from(WORKING_FOLDER) }
    }
}

impl FileFolders {
    /// The folder an action last used a file of; none where it used none.
    fn last_used(&self, action: FileAction) -> Option<PathBuf> {
        let used = self.used.iter().find(|(each, _)| *each == action);
        used.map(|(_, folder)| folder.clone())
    }

    /// Remember the folder an action used a file of.
    fn remember(&mut self, action: FileAction, folder: PathBuf) {
        self.used.retain(|(each, _)| *each != action);
        self.used.push((action, folder));
    }
}

/// The question that asks a new folder's name, in the look and with the buttons of the dialog it is asked over.
fn new_folder_dialog() -> Dialog {
    let title = files::MSG_NEW_FOLDER_BUTTON.to_string();
    let question = FileQuestion {
        icon: Some(Icon::FolderPlus),
        name: String::new(),
        titles: AnswerTitles::default(),
        discard: None,
    };
    Dialog {
        file: Some(question),
        buttons: CANCEL_FIRST_BUTTONS,
        ..Dialog::text_input(title, String::new(), Check::Text(FOLDER_NAME_LIMIT))
    }
}

/// The action a request of the program asks a file for; none for a request that asks for no file.
fn action_of(request: &ProgramRequest) -> Option<FileAction> {
    match request {
        ProgramRequest::ChooseSetFile => Some(FileAction::Open),
        ProgramRequest::ChooseMidiFile => Some(FileAction::Import),
        ProgramRequest::ChooseSavePath => Some(FileAction::Save),
        ProgramRequest::Export(key) => ExportKind::of_key(key).map(FileAction::Export),
        _ => None,
    }
}

impl SetSession {
    /// Start the dialog that asks for a file, where the set has none, in the folder the program was started in from a
    /// terminal, or else in a person's home folder.
    pub fn start_files_in_terminal_folder(&mut self) {
        if let Some(folder) = terminal_folder().or_else(std::env::home_dir) {
            self.start_files_in(folder);
        }
    }

    /// Start the dialog that asks for a file, where the set has none, in a folder.
    pub fn start_files_in(&mut self, folder: PathBuf) {
        self.files.start = folder;
    }

    /// Open the dialog that asks the file a request of the program is about; refused where no folder can be read.
    pub fn choose_file(&mut self, request: &ProgramRequest) {
        let Some(action) = action_of(request) else { return };
        match self.first_folder(action) {
            Ok(folder) => {
                let dialog = FileDialog::new(action, folder, self.offered_name(action));
                self.open_dialog(OpenDialog::Files(Box::new(dialog)));
            }
            Err(refused) => self.show_refusal(refused),
        }
    }

    /// The name the dialog of an action opens with: the set's own, or the one an export is given; none where a file is
    /// read or a folder is asked for.
    fn offered_name(&self, action: FileAction) -> String {
        match action {
            FileAction::Save => self.document.offered_name(),
            FileAction::Export(kind) => {
                let target = kind.target_in(&self.document, Path::new(""));
                target.display().to_string()
            }
            FileAction::Open | FileAction::Import => String::new(),
        }
    }

    /// The folder an action's dialog opens on: the set's own for Save; for any other the one it last used, then the
    /// set's; and last the one the program starts in. A folder that cannot be read is passed over; refused where none
    /// can.
    fn first_folder(&self, action: FileAction) -> Result<Folder, Refused> {
        let used = (action != FileAction::Save).then(|| self.files.last_used(action)).flatten();
        let own = self.document.path().and_then(Path::parent).map(Path::to_path_buf);
        let folders = used.into_iter().chain(own);
        let read = |folder: PathBuf| Folder::read(whole_path(&folder), action.job().listed);
        folders.map(read).find(Result::is_ok).unwrap_or_else(|| read(self.files.start.clone()))
    }

    /// The dialog that asks for a file, where it is open.
    pub fn file_dialog(&self) -> Option<&FileDialog> {
        match &self.dialog {
            Some(OpenDialog::Files(dialog)) => Some(dialog),
            _ => None,
        }
    }

    /// The dialog that asks for a file taken out of the session, where it is open.
    pub(crate) fn take_file_dialog(&mut self) -> Option<Box<FileDialog>> {
        match self.dialog.take() {
            Some(OpenDialog::Files(dialog)) => Some(dialog),
            other => {
                self.dialog = other;
                None
            }
        }
    }

    /// The dialog that asks for a file answered with one of its buttons: it closes on Cancel, asks a new folder's name,
    /// or does what is chosen in it, staying open until that is done.
    pub(crate) fn answer_files(
        &mut self,
        dialog: Box<FileDialog>,
        button: AnswerButton,
    ) -> Option<Reply> {
        if button == AnswerButton::No {
            return None;
        }
        let (action, chosen) = (dialog.action(), dialog.chosen());
        self.dialog = Some(OpenDialog::Files(dialog));
        if button == AnswerButton::NewFolder {
            self.ask_new_folder(new_folder_dialog());
            return None;
        }
        let outcome = match chosen {
            Some(ChosenPath::Show(path)) => {
                self.show_folder(&path);
                None
            }
            Some(ChosenPath::Use(path)) => self.use_file(action, &path),
            None => {
                let words = [(fill::ACTION, action.job().accept.into())];
                self.show_refusal(Refused::said(named(files::ERR_NAME_MISSING, &words)));
                None
            }
        };
        Some(Reply::Applied(Box::new(outcome?)))
    }

    /// Show another folder in the dialog, a folder that cannot be read refused.
    fn show_folder(&mut self, path: &Path) {
        if let Some(OpenDialog::Files(dialog)) = self.dialog.as_mut() {
            if let Err(refused) = dialog.show_folder(path) {
                self.show_refusal(refused);
            }
        }
    }

    /// A row clicked twice: its folder shown, or its file chosen as the main button chooses it.
    pub(crate) fn open_folder_row(&mut self, row: usize) -> Option<Reply> {
        let Some(OpenDialog::Files(dialog)) = self.dialog.as_mut() else { return None };
        let folder = dialog.folder();
        let clicked = folder.rows().get(row)?;
        if matches!(clicked, FolderRow::File(_)) {
            dialog.mark(row);
            return self.answer_with(AnswerButton::Yes);
        }
        let path = folder.row_path(clicked);
        self.show_folder(&path);
        None
    }

    /// Use a file, or the folder of an export, as an action does: what the program does next, none where it is asked
    /// about first, was refused, or needs nothing more.
    fn use_file(&mut self, action: FileAction, path: &Path) -> Option<Outcome> {
        let shown = path.display().to_string();
        if action.job().usage == FileUse::Reads && !path.exists() {
            let said = named(files::ERR_FILE_NOT_FOUND, &[(fill::PATH, shown.as_str().into())]);
            self.show_refusal(Refused::said(said));
            return None;
        }
        if let Some(folder) = path.ancestors().find(|folder| folder.is_dir()) {
            self.files.remember(action, folder.to_path_buf());
        }
        match action {
            FileAction::Open => {
                let file = self.document.set_file();
                self.run(&OPEN, Request::new(Target::Opening { file, path: shown }))
            }
            FileAction::Import => {
                self.offer_import(path);
                None
            }
            FileAction::Save if self.document.is_own_file(path) => self.save_own_file(path),
            FileAction::Save => self.write_file(action, path, path.exists()),
            FileAction::Export(kind) => {
                let exists = kind.existing(&self.document, path).is_some();
                self.write_file(action, path, exists)
            }
        }
    }

    /// Save the set in its own file, by the path chosen for it; refused where the file is protected.
    fn save_own_file(&mut self, path: &Path) -> Option<Outcome> {
        if let Err(refused) = self.document.refuse_protected(path) {
            self.show_refusal(refused);
            return None;
        }
        self.run(&SAVE, Request::new(Target::File(self.document.set_file())))
    }

    /// Write what an action writes at a path, asking first where something it writes is there.
    fn write_file(&mut self, action: FileAction, path: &Path, exists: bool) -> Option<Outcome> {
        let file = WrittenFile { job: action.job(), path: path.display().to_string(), exists };
        self.run(&WRITE_FILE, Request::new(Target::Writing(file)))
    }

    /// Write at a path what the dialog open asks a file for: what that says, or why it was not written; none where no
    /// such dialog is open, and for an export that says so once it has ended.
    pub fn write_chosen(&mut self, path: &Path) -> Option<Result<String, Refused>> {
        match self.file_dialog()?.action() {
            FileAction::Save => Some(self.document.save_copy(path)),
            FileAction::Export(kind) => {
                self.write_export(kind, path).map(|ended| ended.into_status())
            }
            FileAction::Open | FileAction::Import => None,
        }
    }

    /// Close the dialog that asks for a file, once what it asked for is done.
    pub fn close_file_dialog(&mut self) {
        self.take_file_dialog();
    }

    /// Make a folder of a name in the folder the dialog shows, and mark its row there; nothing for a name of nothing
    /// but blanks.
    pub(crate) fn make_folder(&mut self, name: &str) {
        let Some(OpenDialog::Files(dialog)) = self.dialog.as_mut() else { return };
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let typed = dialog.name().to_string();
        let (shown, path) =
            (dialog.folder().path().to_path_buf(), dialog.folder().path().join(name));
        let made = make_folder(&path).and_then(|()| dialog.show_folder(&shown));
        if let Err(refused) = made {
            return self.show_refusal(refused);
        }
        dialog.type_name(&typed);
        let is_new =
            |row: &FolderRow| matches!(row, FolderRow::Folder(entry) if entry.name == name);
        if let Some(row) = dialog.folder().rows().iter().position(is_new) {
            dialog.mark(row);
        }
    }

    /// A file dropped on the window: a MIDI file's import asked, as for one chosen for Import MIDI; any other the set
    /// file to open, which is given back.
    pub fn take_dropped(&mut self, path: String) -> Option<String> {
        if MIDI_FILES.is_name_of(&path) {
            self.offer_import(Path::new(&path));
            return None;
        }
        Some(path)
    }

    /// Open the Import MIDI dialog on a MIDI file, its song named by the file's name without its extension; a file that
    /// cannot be read as MIDI refused under its title, saying why.
    fn offer_import(&mut self, path: &Path) {
        let read = std::fs::read(path)
            .map_err(|problem| problem.to_string())
            .and_then(|bytes| MidiImport::new(&bytes).map_err(|problem| problem.0));
        match read {
            Ok(import) => {
                let song = path.file_stem().map(|stem| stem.to_string_lossy()).unwrap_or_default();
                let dialog = ImportDialog::new(import, &song, self.document.setlist());
                self.open_settings_dialog(SharedPending::new(dialog));
            }
            Err(problem) => {
                let file = path.file_name().map(|name| name.to_string_lossy()).unwrap_or_default();
                let words =
                    [(fill::FILE, file.as_ref().into()), (fill::PROBLEM, problem.as_str().into())];
                let said = named(ERR_CANT_READ_MIDI, &words);
                self.show_refusal(Refused::shown(ERR_CANT_IMPORT_TITLE, vec![said]));
            }
        }
    }

    /// Do something once the set is saved.
    pub fn wait_for_saving(&mut self, after: AfterSaving) {
        self.after_saving = Some(after);
    }

    /// What waits until the set is saved, where something does: the set is then being left, and what is asked about it
    /// is shown alone.
    pub fn after_saving(&self) -> Option<&AfterSaving> {
        self.after_saving.as_ref()
    }

    /// After an input: what waited until the set was saved, once it is saved. It is given up where saving stopped
    /// short, with no dialog left open to answer.
    pub fn take_after_saving(&mut self) -> Option<AfterSaving> {
        let is_saved = !self.document.is_dirty();
        let is_asking = self.dialog.is_some() || self.prompt.is_some();
        let after = self.after_saving.take_if(|_| is_saved || !is_asking);
        after.filter(|_| is_saved)
    }
}

/// A folder's path from the computer's first folder on, one written from the working folder included.
fn whole_path(folder: &Path) -> PathBuf {
    let folder = if folder.as_os_str().is_empty() { Path::new(WORKING_FOLDER) } else { folder };
    absolute(folder).unwrap_or_else(|_| folder.to_path_buf())
}
