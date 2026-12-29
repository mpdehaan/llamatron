// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The designs folder, a git repository of its own beside the main checkout: committing files of it by name, and
//! pushing and pulling its branch.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::designs_folder::{
    ADD_FILES, BRANCH, COMMIT_WITH, DESIGNS, FILES_IN_CONFLICT, FOLLOWED, FROM_LAST_COMMIT,
    GIT_FOLDER, LAST_COMMIT, LIST_FILES, LIST_MARK, MERGE_UNFINISHED, NO_PATTERNS_NO_QUESTIONS,
    PULL, PUSH, REJECTED, REPOSITORY, UNDO_MERGE,
};
use crate::constants::subcommands::COMMIT_DESIGNS;
use crate::constants::worktrees::OPTIONS_END;
use crate::program_output::git;
use crate::shell_command::resolved;
use crate::test_times::problem_at;
use crate::text::{
    ERR_DESIGNS_CONFLICT, ERR_DESIGNS_FOLLOWS_NONE, ERR_DESIGNS_MERGE_UNFINISHED,
    ERR_DESIGNS_NOT_A_FILE, ERR_DESIGNS_NOT_A_REPOSITORY, ERR_DESIGNS_NOT_PULLED,
    ERR_DESIGNS_NO_FILES, ERR_DESIGNS_NO_MESSAGE, ERR_DESIGNS_OUTSIDE, ERR_DESIGNS_REMOTE_HAS_MORE,
    MSG_DESIGNS_PULLED, MSG_DESIGNS_PUSHED,
};
use crate::work_lanes::WorkLanes;

/// Commit the files named, with the message read from standard input.
pub(crate) fn commit_designs(files: &[String]) -> ExitCode {
    in_designs_folder(|designs| {
        let message = io::read_to_string(io::stdin()).map_err(problem_at(COMMIT_DESIGNS))?;
        designs.commit(files, &message)
    })
}

/// Push the branch that is checked out to the one it follows.
pub(crate) fn push_designs(_: &[String]) -> ExitCode {
    in_designs_folder(DesignsFolder::push)
}

/// Merge the commits of the branch that the one checked out follows.
pub(crate) fn pull_designs(_: &[String]) -> ExitCode {
    in_designs_folder(DesignsFolder::pull)
}

/// Do something in the designs folder beside the main checkout, saying what was done or why it was not.
fn in_designs_folder(work: impl FnOnce(&DesignsFolder) -> Result<String, String>) -> ExitCode {
    let designs = DesignsFolder::beside(WorkLanes::of_this_build().main());
    match designs.and_then(|designs| work(&designs)) {
        Ok(done) => {
            println!("{done}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

/// The designs folder, by its path.
struct DesignsFolder {
    folder: PathBuf,
}

/// A file of the designs folder that a commit names: its path from that folder, and whether git has it already.
struct NamedFile {
    path: PathBuf,
    is_new: bool,
}

/// The branch of a remote that a branch follows.
struct FollowedBranch {
    remote: String,
    branch: String,
}

impl DesignsFolder {
    /// The designs folder beside a main checkout; an error where it is no git repository of its own, so that git never
    /// works on another one around it.
    fn beside(main_checkout: &Path) -> Result<DesignsFolder, String> {
        let folder = main_checkout.with_file_name(DESIGNS);
        let designs = DesignsFolder { folder };
        let shown = designs.folder.display().to_string();
        let own = designs.folder.join(GIT_FOLDER).canonicalize();
        let own = own.map_err(problem_at(&shown))?;
        if Path::new(&designs.git(&REPOSITORY)?) != own {
            let folder = (fill::PATH, shown.as_str().into());
            return Err(named(ERR_DESIGNS_NOT_A_REPOSITORY, &[folder]));
        }
        Ok(designs)
    }

    /// What git prints, run in the folder.
    fn git<A: AsRef<OsStr>>(&self, arguments: &[A]) -> Result<String, String> {
        let options = NO_PATTERNS_NO_QUESTIONS.iter().map(OsStr::new);
        let all: Vec<&OsStr> = options.chain(arguments.iter().map(AsRef::as_ref)).collect();
        git(&self.folder, &all)
    }

    /// What git prints, run in the folder with files after its command.
    fn git_on(&self, command: &[&str], files: &[&NamedFile]) -> Result<String, String> {
        let words = command.iter().map(OsStr::new);
        let paths = files.iter().map(|file| file.path.as_os_str());
        self.git(&words.chain(paths).collect::<Vec<_>>())
    }

    /// Commit the files named and no other, whatever else is changed or staged; what git says of the commit.
    fn commit(&self, names: &[String], message: &str) -> Result<String, String> {
        if names.is_empty() {
            return Err(ERR_DESIGNS_NO_FILES.to_string());
        }
        if message.trim().is_empty() {
            return Err(ERR_DESIGNS_NO_MESSAGE.to_string());
        }
        let files = names.iter().map(|name| self.named_file(name));
        let files = files.collect::<Result<Vec<_>, _>>()?;
        let new: Vec<&NamedFile> = files.iter().filter(|file| file.is_new).collect();
        if !new.is_empty() {
            self.git_on(&ADD_FILES, &new)?;
        }
        let command = [&COMMIT_WITH[..], &[message, OPTIONS_END]].concat();
        self.git_on(&command, &files.iter().collect::<Vec<_>>())
    }

    /// The file that a path from the folder, or a full path, names: one on disk, or one that git has and that is gone
    /// from disk. An error for a folder, a pattern and a file outside.
    fn named_file(&self, name: &str) -> Result<NamedFile, String> {
        let refused = |why| named(why, &[(fill::FILE, name.into())]);
        let full = resolved(name, &self.folder);
        let inside = full.strip_prefix(&self.folder);
        let path = inside.map_err(|_| refused(ERR_DESIGNS_OUTSIDE))?;
        let is_new = !self.has_file(path);
        if full.is_dir() || (is_new && !full.exists()) {
            return Err(refused(ERR_DESIGNS_NOT_A_FILE));
        }
        Ok(NamedFile {
            path: path.to_path_buf(),
            is_new,
        })
    }

    /// Whether git has a file at a path, in its index or in the last commit.
    fn has_file(&self, path: &Path) -> bool {
        let words = LIST_FILES.iter().map(OsStr::new);
        let command: Vec<&OsStr> = words.chain([path.as_os_str()]).collect();
        self.git(&command)
            .is_ok_and(|listed| Path::new(listed.trim_end_matches(LIST_MARK)) == path)
    }

    /// The branch of a remote that the branch checked out follows; an error where it follows none.
    fn followed_branch(&self) -> Result<FollowedBranch, String> {
        let checked_out = self.git(&BRANCH)?;
        let followed = self.git(&[&FOLLOWED[..], &[&checked_out]].concat())?;
        let names = followed.split_once(' ');
        let (remote, branch) = names.ok_or_else(|| ERR_DESIGNS_FOLLOWS_NONE.to_string())?;
        Ok(FollowedBranch {
            remote: remote.to_string(),
            branch: branch.to_string(),
        })
    }

    /// Push the branch checked out to the one it follows, never by force; where the remote has commits that are not
    /// here, git refuses it and nothing changes.
    fn push(&self) -> Result<String, String> {
        let followed = self.followed_branch()?;
        let to = format!("{FROM_LAST_COMMIT}{}", followed.branch);
        let remote = (fill::NAME, followed.remote.as_str().into());
        match self.git(&[PUSH, &followed.remote, &to]) {
            Ok(_) => {
                let commit = (fill::TEXT, self.git(&LAST_COMMIT)?.into());
                Ok(named(MSG_DESIGNS_PUSHED, &[remote, commit]))
            }
            Err(said) if said.contains(REJECTED) => {
                Err(named(ERR_DESIGNS_REMOTE_HAS_MORE, &[remote]))
            }
            Err(said) => Err(said),
        }
    }

    /// Merge the commits of the branch that the one checked out follows; an error names the files with changes not
    /// committed that the merge would write over, or those in conflict, and leaves every file as it was.
    fn pull(&self) -> Result<String, String> {
        if self.is_merging() {
            return Err(ERR_DESIGNS_MERGE_UNFINISHED.to_string());
        }
        let followed = self.followed_branch()?;
        let from = [followed.remote.as_str(), &followed.branch];
        if let Err(said) = self.git(&[&PULL[..], &from].concat()) {
            let why = (fill::ERROR, self.undo_merge(said)?.into());
            return Err(named(ERR_DESIGNS_NOT_PULLED, &[why]));
        }
        let remote = (fill::NAME, followed.remote.as_str().into());
        let commit = (fill::TEXT, self.git(&LAST_COMMIT)?.into());
        Ok(named(MSG_DESIGNS_PULLED, &[remote, commit]))
    }

    /// Put back what was there before a merge that stopped, where one did; why it stopped, from what git said and the
    /// files in conflict.
    fn undo_merge(&self, said: String) -> Result<String, String> {
        if !self.is_merging() {
            return Ok(said);
        }
        let files = self.git(&FILES_IN_CONFLICT)?;
        self.git(&UNDO_MERGE)?;
        if files.is_empty() {
            return Ok(said);
        }
        let files = files.lines().collect::<Vec<_>>().join(", ");
        Ok(named(
            ERR_DESIGNS_CONFLICT,
            &[(fill::FILE, files.as_str().into())],
        ))
    }

    /// Whether a merge is not finished.
    fn is_merging(&self) -> bool {
        self.git(&MERGE_UNFINISHED).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::shell_command::testing::{run_git, test_repository};

    /// The files of a designs folder at its first commit, each with its own name as its text.
    const FILES: [&str; 4] = ["changed.md", "notes/removed.md", "queue.md", "staged.md"];
    const NEW: &str = "notes/new.md";
    const CHANGED: &str = "changed.md";
    const REMOVED: &str = "notes/removed.md";
    const QUEUE: &str = "queue.md";
    const STAGED: &str = "staged.md";

    mod test_names {
        use crate::constants::designs_folder::PUSH;
        use crate::constants::worktrees::{ADD, MAIN_BRANCH, QUIET};

        pub(super) const FOLDER: &str = "notes";
        pub(super) const REMOTE: &str = "origin";
        /// The folder of the main checkout, and of the second copy of the remote's repository.
        pub(super) const MAIN_CHECKOUT: &str = "llamatron";
        pub(super) const COPY: &str = "copy";
        /// git's commands that the tests make the repositories with.
        pub(super) const CLONE_BARE: [&str; 3] = ["clone", QUIET, "--bare"];
        pub(super) const CLONE: [&str; 2] = ["clone", QUIET];
        pub(super) const ADD_REMOTE: [&str; 3] = ["remote", ADD, REMOTE];
        pub(super) const PUSH_FIRST: [&str; 5] = [PUSH, QUIET, "-u", REMOTE, MAIN_BRANCH];
        pub(super) const SIGNED_AS: [[&str; 3]; 2] = [
            ["config", "user.name", "test"],
            ["config", "user.email", "test"],
        ];
        /// git's questions that the tests ask of a repository.
        pub(super) const LAST: [&str; 2] = ["rev-parse", "HEAD"];
        pub(super) const PARENTS: [&str; 3] = ["rev-parse", "HEAD^1", "HEAD^2"];
        pub(super) const CHANGES: [&str; 2] = ["status", "--porcelain=v2"];
        pub(super) const COMMITTED: [&str; 3] = ["show", "--name-status", "--format=%B"];
        pub(super) const STAGED_FILES: [&str; 3] = ["diff", "--cached", "--name-only"];
        pub(super) const CHANGED_FILES: [&str; 2] = ["diff", "--name-only"];
    }
    use test_names::{
        ADD_REMOTE, CHANGED_FILES, CHANGES, CLONE, CLONE_BARE, COMMITTED, COPY, FOLDER, LAST,
        MAIN_CHECKOUT, PARENTS, PUSH_FIRST, REMOTE, SIGNED_AS, STAGED_FILES,
    };

    /// A designs folder beside a main checkout in a scratch folder of the test's own, its first commit pushed to a
    /// bare repository that stands for the remote, and a second copy of that repository.
    struct TestRepositories {
        designs: DesignsFolder,
        remote: PathBuf,
        copy: PathBuf,
    }

    impl TestRepositories {
        fn new(name: &str) -> TestRepositories {
            let folder = test_repository(&format!("{name}/{DESIGNS}"));
            let beside = |name: &str| folder.with_file_name(name);
            let (remote, copy) = (beside("remote.git"), beside(COPY));
            for made in [&remote, &copy].into_iter().filter(|made| made.exists()) {
                fs::remove_dir_all(made).expect("the last run's repository is removed");
            }
            let (from, to) = (folder.to_string_lossy(), copy.to_string_lossy());
            let bare = remote.to_string_lossy();
            for file in FILES {
                write(&folder, file, file);
            }
            sign(&folder);
            stage(&folder, ".");
            run_git(
                &folder,
                &[&COMMIT_WITH[..], &["The first commit."]].concat(),
            );
            run_git(&folder, &[&CLONE_BARE[..], &[&from, &bare]].concat());
            run_git(&folder, &[&ADD_REMOTE[..], &[&bare]].concat());
            run_git(&folder, &PUSH_FIRST);
            run_git(&folder, &[&CLONE[..], &[&bare, &to]].concat());
            sign(&copy);
            let designs = DesignsFolder::beside(&beside(MAIN_CHECKOUT));
            let designs = designs.expect("it is a repository");
            TestRepositories {
                designs,
                remote,
                copy,
            }
        }

        fn folder(&self) -> &Path {
            &self.designs.folder
        }

        /// Commit a file with a text in the folder.
        fn commit(&self, file: &str, text: &str) {
            write(self.folder(), file, text);
            let committed = self.designs.commit(&[file.to_string()], "A commit here.");
            committed.expect("it is committed");
        }

        /// Commit a file with a text in the second copy, and push it to the remote.
        fn commit_in_copy(&self, file: &str, text: &str) {
            write(&self.copy, file, text);
            stage(&self.copy, file);
            let message = ["A commit of the copy."];
            run_git(&self.copy, &[&COMMIT_WITH[..], &message].concat());
            run_git(&self.copy, &[PUSH]);
        }

        fn text(&self, file: &str) -> String {
            fs::read_to_string(self.folder().join(file)).expect("the file is there")
        }

        /// The last commit, and what is changed and staged since.
        fn state(&self) -> (String, String) {
            let changes = run_git(self.folder(), &CHANGES);
            (run_git(self.folder(), &LAST), changes)
        }
    }

    /// Give a repository the name and address that its commits are signed with.
    fn sign(folder: &Path) {
        for setting in SIGNED_AS {
            run_git(folder, &setting);
        }
    }

    fn stage(folder: &Path, path: &str) {
        run_git(folder, &[&ADD_FILES[..], &[path]].concat());
    }

    fn write(folder: &Path, file: &str, text: &str) {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().expect("it is in a folder")).expect("its folder is made");
        fs::write(path, text).expect("the file is written");
    }

    #[test]
    fn a_commit_takes_the_files_named_and_leaves_what_else_is_changed_or_staged() {
        let test = TestRepositories::new("designs-commit");
        let folder = test.folder();
        for file in [CHANGED, NEW, QUEUE, STAGED] {
            write(folder, file, "another text");
        }
        fs::remove_file(folder.join(REMOVED)).expect("the file is removed");
        stage(folder, STAGED);
        let full_path = folder.join(NEW).display().to_string();
        let names = [CHANGED.to_string(), REMOVED.to_string(), full_path];
        let message = "Two lines.\n\n# The second.\n";
        test.designs.commit(&names, message).expect("it commits");
        let committed = run_git(folder, &COMMITTED);
        let files = "M\tchanged.md\nA\tnotes/new.md\nD\tnotes/removed.md";
        // git shows an empty line after the message and one before the files.
        assert_eq!(committed, format!("{message}\n\n{files}"));
        let staged = run_git(folder, &STAGED_FILES);
        let changed = run_git(folder, &CHANGED_FILES);
        assert_eq!((staged.as_str(), changed.as_str()), (STAGED, QUEUE));
    }

    #[test]
    fn a_commit_of_no_file_a_folder_a_pattern_or_a_file_outside_is_refused_and_changes_nothing() {
        let test = TestRepositories::new("designs-refused");
        for file in [CHANGED, NEW] {
            write(test.folder(), file, "another text");
        }
        write(test.folder(), "../llamatron/CLAUDE.md", "a rule");
        let before = test.state();
        let message = "A message.";
        let refusals = [
            (None, message, ERR_DESIGNS_NO_FILES),
            (Some(CHANGED), "\n", ERR_DESIGNS_NO_MESSAGE),
            (Some(FOLDER), message, ERR_DESIGNS_NOT_A_FILE),
            (Some("."), message, ERR_DESIGNS_NOT_A_FILE),
            (Some("*.md"), message, ERR_DESIGNS_NOT_A_FILE),
            (Some("missing.md"), message, ERR_DESIGNS_NOT_A_FILE),
            (Some("../llamatron/CLAUDE.md"), message, ERR_DESIGNS_OUTSIDE),
        ];
        for (name, message, why) in refusals {
            // A file that could be committed is named first, and is not committed either.
            let names: Vec<String> = name
                .iter()
                .flat_map(|name| [NEW, name])
                .map(str::to_string)
                .collect();
            let file = (fill::FILE, name.unwrap_or_default().into());
            let refused = test.designs.commit(&names, message);
            assert_eq!(refused, Err(named(why, &[file])), "{name:?}");
            assert_eq!(test.state(), before, "{name:?}");
        }
    }

    #[test]
    fn a_push_brings_the_remote_to_the_last_commit() {
        let test = TestRepositories::new("designs-push");
        test.commit(QUEUE, "a text of this side");
        test.designs.push().expect("it pushes");
        assert_eq!(run_git(&test.remote, &LAST), test.state().0);
    }

    #[test]
    fn a_push_to_a_remote_with_more_commits_is_refused_and_changes_neither_side() {
        let test = TestRepositories::new("designs-push-refused");
        test.commit_in_copy(CHANGED, "a text of the copy");
        test.commit(QUEUE, "a text of this side");
        let before = (test.state(), run_git(&test.remote, &LAST));
        let why = named(ERR_DESIGNS_REMOTE_HAS_MORE, &[(fill::NAME, REMOTE.into())]);
        assert_eq!(test.designs.push(), Err(why));
        assert_eq!((test.state(), run_git(&test.remote, &LAST)), before);
    }

    #[test]
    fn a_pull_merges_the_remotes_commits_with_those_of_this_side() {
        let test = TestRepositories::new("designs-pull");
        test.commit_in_copy(CHANGED, "a text of the copy");
        test.commit(QUEUE, "a text of this side");
        write(test.folder(), STAGED, "not committed");
        let own_commit = test.state().0;
        test.designs.pull().expect("it pulls");
        let parents = run_git(test.folder(), &PARENTS);
        let copys_commit = run_git(&test.copy, &LAST);
        assert_eq!(parents, format!("{own_commit}\n{copys_commit}"));
        let texts = [CHANGED, QUEUE, STAGED].map(|file| test.text(file));
        let expected = ["a text of the copy", "a text of this side", "not committed"];
        assert_eq!(texts, expected);
    }

    #[test]
    fn a_pull_with_a_conflict_names_the_files_and_leaves_the_folder_as_it_was() {
        let test = TestRepositories::new("designs-pull-conflict");
        test.commit_in_copy(QUEUE, "a text of the copy");
        test.commit(QUEUE, "a text of this side");
        write(test.folder(), STAGED, "not committed");
        let before = test.state();
        let refused = test.designs.pull().expect_err("it conflicts");
        assert!(refused.contains(QUEUE), "{refused}");
        assert_eq!(test.state(), before);
        assert!(!test.designs.is_merging());
        let texts = [QUEUE, STAGED].map(|file| test.text(file));
        assert_eq!(texts, ["a text of this side", "not committed"]);
    }

    #[test]
    fn a_pull_over_changes_not_committed_names_the_files_and_leaves_them_as_they_were() {
        let test = TestRepositories::new("designs-pull-uncommitted");
        test.commit_in_copy(QUEUE, "a text of the copy");
        test.commit_in_copy(NEW, "a text of the copy");
        for (file, is_staged) in [(QUEUE, false), (NEW, false), (QUEUE, true)] {
            write(test.folder(), file, "not committed");
            if is_staged {
                stage(test.folder(), file);
            }
            let before = test.state();
            let refused = test
                .designs
                .pull()
                .expect_err("it would write over the file");
            assert!(refused.contains(file), "{refused}");
            assert_eq!(test.state(), before, "{file}");
            assert_eq!(test.text(file), "not committed");
        }
    }

    #[test]
    fn a_designs_folder_that_is_no_repository_of_its_own_is_refused() {
        let test = TestRepositories::new("designs-no-repository");
        let git_folder = test.folder().join(GIT_FOLDER);
        fs::remove_dir_all(git_folder).expect("its git folder is removed");
        let main_checkout = test.folder().with_file_name(MAIN_CHECKOUT);
        assert!(DesignsFolder::beside(&main_checkout).is_err());
    }
}
