// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the hook answers to a command, in one table: a row for each command it refuses, in its plain form, with the
//! refusal, and a row for each allowed command nearest to one of those.

use llamatron_strings::named;
use llamatron_strings::text::fill;

use self::TypedIn::{ClosedLane, OpenLane, StoppedRebase, TopFolder};
use super::testing::{run_git, test_repository};
use super::*;
use crate::constants::git_calls::{GIT_PATH, REBASE_FOLDERS};
use crate::constants::shell_command::SHELL;
use crate::text::{
    MSG_CARGO, MSG_CARGO_FORMAT, MSG_CHECK_RECORD, MSG_COMMIT_FORM, MSG_EDITS_IN_PLACE,
    MSG_FOLDER_OUTSIDE_LANE, MSG_FOLLOWED, MSG_GIT_ADD, MSG_GIT_BRANCH, MSG_GIT_PUSH,
    MSG_GIT_RESET, MSG_GIT_RM, MSG_GIT_STASH, MSG_GIT_UNCHECKED, MSG_GIT_UNDO, MSG_GIT_WORKTREE,
    MSG_LANE_NOT_OPEN, MSG_LANE_RECORD, MSG_MAKE_VARIABLE, MSG_NOT_ALLOWED, MSG_NOT_LISTED,
    MSG_NOT_WRITTEN_OUT, MSG_OTHER_LANGUAGE, MSG_PGREP, MSG_PRINTED_INTO, MSG_PYTHON_INLINE,
    MSG_SCRIPT_NOT_READ, MSG_SET_FOR_MAKE, MSG_UNSAVED_SCRIPT, MSG_WRITES_INTO,
};
use crate::work_lanes::testing::{record_open, test_lanes, LANES};

mod test_names {
    pub(super) const PERL: &str = "perl";
    pub(super) const PGREP: &str = "pgrep";
    pub(super) const PYTHON: &str = "python3";
    pub(super) const README: &str = "README.md";
    pub(super) const TEE: &str = "tee";
    pub(super) const TESTS: &str = "TESTS";
}

/// Where a command is typed: the top folder of a repository with no open lane, the worktree of the open lane or of one
/// that is not open, or a repository whose rebase is stopped at a conflict.
#[derive(Clone, Copy)]
enum TypedIn {
    TopFolder,
    OpenLane,
    ClosedLane,
    StoppedRebase,
}

/// A refusal's text, and what fills its place, where it has one.
type Refusal = (&'static str, Option<(&'static str, &'static str)>);

/// The refusal of a push in each form it is typed in.
const PUSH_REFUSED: Option<Refusal> = Some((MSG_GIT_PUSH, None));

/// Each command, where it is typed, and the refusal it gets, or none where it passes.
const ANSWERS: [(&str, TypedIn, Option<Refusal>); 107] = [
    ("git add src/lib.rs", TopFolder, Some((MSG_GIT_ADD, None))),
    ("git add src/lib.rs", StoppedRebase, None),
    ("git rm src/lib.rs", TopFolder, Some((MSG_GIT_RM, None))),
    ("git reset --hard", TopFolder, Some((MSG_GIT_RESET, None))),
    ("git log --grep add", TopFolder, None),
    ("git stash", TopFolder, Some((MSG_GIT_STASH, None))),
    (
        "git restore README.md",
        TopFolder,
        Some((MSG_GIT_UNDO, None)),
    ),
    (
        "git checkout README.md",
        TopFolder,
        Some((MSG_GIT_UNDO, None)),
    ),
    ("git checkout main", TopFolder, None),
    (
        "git --git-dir .git reset --hard",
        TopFolder,
        Some((MSG_GIT_RESET, None)),
    ),
    ("git push", TopFolder, PUSH_REFUSED),
    ("git push --force origin main", OpenLane, PUSH_REFUSED),
    ("git -C ../llamatron_designs push", TopFolder, PUSH_REFUSED),
    ("git -c push.default=current push", TopFolder, PUSH_REFUSED),
    (
        "git --git-dir .git --work-tree . push",
        TopFolder,
        PUSH_REFUSED,
    ),
    ("git --no-pager push", TopFolder, PUSH_REFUSED),
    ("git \\\n  push", TopFolder, PUSH_REFUSED),
    ("/usr/bin/git push", TopFolder, PUSH_REFUSED),
    ("\\git push", TopFolder, PUSH_REFUSED),
    ("git status && (git push)", TopFolder, PUSH_REFUSED),
    ("echo `git push`", TopFolder, PUSH_REFUSED),
    ("GIT_TRACE=1 command git push", TopFolder, PUSH_REFUSED),
    ("echo main | xargs git push origin", TopFolder, PUSH_REFUSED),
    ("timeout 60 git push", TopFolder, PUSH_REFUSED),
    ("timeout -s KILL 60 git push", TopFolder, PUSH_REFUSED),
    ("env -u NAME git push", TopFolder, PUSH_REFUSED),
    ("eval \"git push\"", TopFolder, PUSH_REFUSED),
    ("echo \"a\\\"b\"; git push", TopFolder, PUSH_REFUSED),
    ("echo \"$(git push)\"", TopFolder, PUSH_REFUSED),
    ("echo \"`git push`\"", TopFolder, PUSH_REFUSED),
    ("echo \"$(echo \"$(git push)\")\"", TopFolder, PUSH_REFUSED),
    ("git -C $(pwd) push", TopFolder, PUSH_REFUSED),
    ("git -C \"$(pwd)\" push", TopFolder, PUSH_REFUSED),
    (
        "echo \"$(cat <<'M'\nText.\nM\n)\" && git push",
        TopFolder,
        PUSH_REFUSED,
    ),
    ("echo \"$((1 << 2))\"\ngit push", TopFolder, PUSH_REFUSED),
    (
        "echo 'git push, $(git push) and `git push`'",
        TopFolder,
        None,
    ),
    ("echo \"git push and \\$(git push)\"", TopFolder, None),
    (
        "cat <<'M'\nThen $(git push) or `git push`.\nM",
        TopFolder,
        None,
    ),
    (
        "echo \"$(cat <<'M'\nIt isn't `git push`; git push\nM\n)\"",
        TopFolder,
        None,
    ),
    (
        "make -f Makefile.dev commit FILES='src/lib.rs' <<'M'\nRefuses `git push`; $(git push)\nM",
        TopFolder,
        None,
    ),
    (
        "echo \"$(make build)\"",
        ClosedLane,
        Some((MSG_LANE_NOT_OPEN, Some((fill::NAME, LANES[1])))),
    ),
    ("bash -lc 'git status; git push'", TopFolder, PUSH_REFUSED),
    ("git log --grep push", TopFolder, None),
    ("git -C push status", TopFolder, None),
    (
        "sh development/scripts/publish_docs.sh",
        TopFolder,
        Some((MSG_UNSAVED_SCRIPT, Some((fill::NAME, SHELL)))),
    ),
    ("make -f Makefile.dev push", TopFolder, None),
    (
        "make -f Makefile.dev push",
        ClosedLane,
        Some((MSG_LANE_NOT_OPEN, Some((fill::NAME, LANES[1])))),
    ),
    ("make -f Makefile.dev push-designs", ClosedLane, None),
    (
        "git commit -m text -- src/lib.rs",
        TopFolder,
        Some((MSG_COMMIT_FORM, None)),
    ),
    (
        "git commit -F - -- CLAUDE.md .claude/core/WORDS.md <<'M'\nText.\nM",
        TopFolder,
        None,
    ),
    (
        "git commit -F - -- development/test_plan.yml <<'M'\nText.\nM",
        TopFolder,
        Some((MSG_COMMIT_FORM, None)),
    ),
    ("git merge lane", TopFolder, Some((MSG_GIT_UNCHECKED, None))),
    ("git merge-base main lane", TopFolder, None),
    (
        "git fetch . lane:main",
        TopFolder,
        Some((MSG_GIT_UNCHECKED, None)),
    ),
    (
        "git rebase -x 'git log' main",
        TopFolder,
        Some((MSG_GIT_UNCHECKED, None)),
    ),
    ("git rebase main", OpenLane, None),
    (
        "git -c alias.x='commit -a' x",
        TopFolder,
        Some((MSG_NOT_WRITTEN_OUT, None)),
    ),
    (
        "make -f Makefile.dev commit FILES=src/lib.rs < scratch/run/message.txt",
        TopFolder,
        Some((MSG_COMMIT_FORM, None)),
    ),
    (
        "development/scripts/commit.sh src/lib.rs <<'M'\nText.\nM",
        TopFolder,
        Some((MSG_COMMIT_FORM, None)),
    ),
    (
        "git worktree add scratch/worktrees/lane",
        TopFolder,
        Some((MSG_GIT_WORKTREE, None)),
    ),
    (
        "git worktree move scratch/throwaway/idea ../elsewhere",
        OpenLane,
        Some((MSG_GIT_WORKTREE, None)),
    ),
    (
        "git worktree add -b idea scratch/throwaway/idea main",
        OpenLane,
        None,
    ),
    (
        "git branch -f lane main",
        TopFolder,
        Some((MSG_GIT_BRANCH, None)),
    ),
    ("git branch other", TopFolder, Some((MSG_GIT_BRANCH, None))),
    ("git branch -vv --contains main", TopFolder, None),
    (
        "cat scratch/open_lane",
        TopFolder,
        Some((MSG_LANE_RECORD, None)),
    ),
    ("grep -rn open_lane development", TopFolder, None),
    (
        "cp scratch/run/pass scratch/check_passes/",
        TopFolder,
        Some((MSG_CHECK_RECORD, None)),
    ),
    (
        "ls > scratch/run/check_steps.1_2/test_results",
        TopFolder,
        Some((MSG_CHECK_RECORD, None)),
    ),
    (
        "cd scratch && rm -r Check_Pass*",
        TopFolder,
        Some((MSG_CHECK_RECORD, None)),
    ),
    (
        "cp -r scratch/run/copy/check_runs scratch",
        TopFolder,
        Some((MSG_CHECK_RECORD, None)),
    ),
    (
        "mv scratch/run/copy/scratch .",
        TopFolder,
        Some((MSG_CHECK_RECORD, None)),
    ),
    ("cat scratch/check_passes/*", TopFolder, None),
    ("cp scratch/check_runs/lane scratch/run/", TopFolder, None),
    (
        "for f in scratch/check_passes; do touch $f/pass; done",
        TopFolder,
        Some((MSG_NOT_WRITTEN_OUT, None)),
    ),
    (
        "for f in check_steps.1_2; do touch scratch/run/$f/x; done",
        TopFolder,
        Some((MSG_CHECK_RECORD, None)),
    ),
    (
        "for f in a.png b.png; do cp $f scratch/run/; done",
        TopFolder,
        None,
    ),
    (
        "cd scratch && mkdir -p found/pictures",
        TopFolder,
        Some((MSG_NOT_LISTED, Some((fill::PATH, "found/pictures")))),
    ),
    ("mkdir -p scratch/run/pictures", TopFolder, None),
    (
        "make build; git status",
        TopFolder,
        Some((MSG_FOLLOWED, Some((fill::NAME, "make build")))),
    ),
    ("make build && git status", TopFolder, None),
    ("make build > scratch/run/build.log 2>&1", TopFolder, None),
    (
        "make build && make -f Makefile.dev check | tail -5",
        TopFolder,
        Some((
            MSG_FOLLOWED,
            Some((fill::NAME, "make -f Makefile.dev check")),
        )),
    ),
    (
        "make -f Makefile.dev check-changes | tail -5",
        TopFolder,
        Some((
            MSG_FOLLOWED,
            Some((fill::NAME, "make -f Makefile.dev check-changes")),
        )),
    ),
    (
        "make -f Makefile.dev check TESTS=gauge",
        TopFolder,
        Some((MSG_MAKE_VARIABLE, Some((fill::NAME, test_names::TESTS)))),
    ),
    ("make -f Makefile.dev check RECORD=edits", TopFolder, None),
    (
        "TESTS=gauge make -f Makefile.dev check-changes",
        TopFolder,
        Some((MSG_SET_FOR_MAKE, Some((fill::NAME, test_names::TESTS)))),
    ),
    (
        "export TESTS=gauge && make -f Makefile.dev check-changes",
        TopFolder,
        Some((MSG_SET_FOR_MAKE, Some((fill::NAME, test_names::TESTS)))),
    ),
    (
        "env TESTS=gauge make -f Makefile.dev check-changes",
        TopFolder,
        Some((MSG_SET_FOR_MAKE, Some((fill::NAME, test_names::TESTS)))),
    ),
    ("cargo build", TopFolder, Some((MSG_CARGO, None))),
    ("cargo fmt --all", TopFolder, Some((MSG_CARGO_FORMAT, None))),
    (
        "cargo build --manifest-path scratch/trials/one/Cargo.toml",
        TopFolder,
        Some((MSG_CARGO, None)),
    ),
    (
        "make build",
        ClosedLane,
        Some((MSG_LANE_NOT_OPEN, Some((fill::NAME, LANES[1])))),
    ),
    (
        "make -f Makefile.dev show-set-levels",
        ClosedLane,
        Some((MSG_LANE_NOT_OPEN, Some((fill::NAME, LANES[1])))),
    ),
    ("make -f Makefile.dev show-version", ClosedLane, None),
    ("cd ..", OpenLane, Some((MSG_FOLDER_OUTSIDE_LANE, None))),
    (
        "pgrep nextest",
        TopFolder,
        Some((MSG_PGREP, Some((fill::NAME, test_names::PGREP)))),
    ),
    (
        "python3 -c \"print(1)\"",
        TopFolder,
        Some((MSG_PYTHON_INLINE, None)),
    ),
    (
        "perl -e \"unlink('README.md')\"",
        TopFolder,
        Some((MSG_OTHER_LANGUAGE, Some((fill::NAME, test_names::PERL)))),
    ),
    (
        "python3 src/rename.py",
        TopFolder,
        Some((MSG_UNSAVED_SCRIPT, Some((fill::NAME, test_names::PYTHON)))),
    ),
    (
        "python3 scratch/scripts/not_saved_yet.py",
        TopFolder,
        Some((
            MSG_SCRIPT_NOT_READ,
            Some((fill::PATH, "scratch/scripts/not_saved_yet.py")),
        )),
    ),
    (
        "echo text > scratch/run/notes.txt",
        TopFolder,
        Some((
            MSG_PRINTED_INTO,
            Some((fill::FILE, "scratch/run/notes.txt")),
        )),
    ),
    (
        "cat <<'EOF' > scratch/run/notes.txt\ntext\nEOF",
        TopFolder,
        Some((
            MSG_PRINTED_INTO,
            Some((fill::FILE, "scratch/run/notes.txt")),
        )),
    ),
    (
        "ls > src/written.rs",
        TopFolder,
        Some((MSG_WRITES_INTO, Some((fill::FILE, "src/written.rs")))),
    ),
    (
        "ls | tee src/written.rs",
        TopFolder,
        Some((MSG_NOT_ALLOWED, Some((fill::NAME, test_names::TEE)))),
    ),
    ("ls > scratch/run/found.txt", TopFolder, None),
    (
        "sed -i '' 's/old/new/' README.md",
        TopFolder,
        Some((MSG_EDITS_IN_PLACE, None)),
    ),
];

/// A repository made for the test in which no lane is open, with the one file that the commands name as one that is there.
fn repository_with_no_lane() -> WorkLanes {
    let folder = test_repository("shell-command-top");
    std::fs::write(folder.join(test_names::README), "").expect("the file is written");
    WorkLanes::new(folder)
}

/// A repository made for the test whose git folder contains what a rebase stopped at a conflict leaves there.
fn rebasing_repository() -> PathBuf {
    let folder = test_repository("shell-command-rebasing");
    let stopped = run_git(&folder, &[&GIT_PATH[..], &REBASE_FOLDERS[..1]].concat());
    std::fs::create_dir_all(resolved(&stopped, &folder)).expect("the rebase's folder is made");
    folder
}

#[test]
fn each_forbidden_command_is_refused_with_its_reason_and_the_allowed_ones_nearest_to_it_pass() {
    let [open, closed] = LANES;
    let lanes = test_lanes("shell-command-lanes");
    record_open(&lanes, open);
    let no_lane = repository_with_no_lane();
    let rebasing = rebasing_repository();
    for (command, typed_in, refused) in ANSWERS {
        let (folder, lanes) = match typed_in {
            TopFolder => (no_lane.main().to_path_buf(), &no_lane),
            OpenLane => (lanes.worktree(open), &lanes),
            ClosedLane => (lanes.worktree(closed), &lanes),
            StoppedRebase => (rebasing.clone(), &lanes),
        };
        let started = StartedCommands::from_text(command, &folder);
        let answers = RULES.iter().filter_map(|rule| rule(&started, lanes));
        let expected = refused.map(|(text, filled)| {
            let filled = filled.map(|(place, word)| (place, word.into()));
            named(text, filled.as_slice())
        });
        let answers: Vec<String> = answers.collect();
        assert_eq!(answers, Vec::from_iter(expected), "{command}");
    }
}
