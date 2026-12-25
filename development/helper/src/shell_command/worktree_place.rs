// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The worktree the hook refuses to place: one that `git worktree add` or `git worktree move` puts in a folder outside
//! the main checkout's scratch/worktrees/.

use std::iter::once;
use std::path::Path;

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::{
    command_folder, commands_in_folders, file_name, option_count, program_and_arguments, resolved,
    without_heredoc_bodies,
};
use crate::constants::shell_command::{GIT, OPTION_START};
use crate::constants::worktrees::{
    GIT_VALUE_OPTIONS, OPTIONS_END, PLACING, PLACING_VALUE_OPTIONS, WORKTREE,
};
use crate::open_lanes::WorkLanes;
use crate::text::MSG_WORKTREE_OUTSIDE;

/// Why a command run from a folder places a worktree outside the main checkout's scratch/worktrees/; None where none
/// of its commands places one, or each places it in a folder inside them.
pub(super) fn misplaced_worktree(
    command: &str,
    folder: &Path,
    lanes: &WorkLanes,
) -> Option<String> {
    let line = without_heredoc_bodies(command);
    let commands = commands_in_folders(&line, folder);
    let outside = commands.iter().find_map(|command| {
        let place = worktree_place(&command.words)?;
        let found = resolved(place, &command_folder(&command.words, &command.folder));
        lanes.lane_of(&found).is_none().then(|| place.to_string())
    })?;
    Some(named(MSG_WORKTREE_OUTSIDE, &[(fill::PATH, outside.into())]))
}

/// The folder, as typed, that one command's words place a worktree in: the path of `git worktree add`, the new path of
/// `git worktree move`; None for any other command.
fn worktree_place(words: &[String]) -> Option<&str> {
    let (program, arguments) = program_and_arguments(words)?;
    if file_name(program) != GIT {
        return None;
    }
    let command = &arguments[option_count(arguments, &GIT_VALUE_OPTIONS)..];
    let [worktree, subcommand, rest @ ..] = command else {
        return None;
    };
    if worktree != WORKTREE {
        return None;
    }
    let (_, at) = PLACING.iter().find(|(name, _)| subcommand == name)?;
    plain_words(rest).get(*at).copied()
}

/// The words of a subcommand's arguments that are no options, each option that takes a value left out with it, and
/// every word after `--`.
fn plain_words(arguments: &[String]) -> Vec<&str> {
    match arguments {
        [end, rest @ ..] if end == OPTIONS_END => rest.iter().map(String::as_str).collect(),
        [option, _, rest @ ..] if PLACING_VALUE_OPTIONS.contains(&option.as_str()) => {
            plain_words(rest)
        }
        [option, rest @ ..] if option.starts_with(OPTION_START) => plain_words(rest),
        [word, rest @ ..] => once(word.as_str()).chain(plain_words(rest)).collect(),
        [] => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_lanes::testing::test_lanes;

    /// The hook's answer to a command run from the test's main checkout.
    fn answer(lanes: &WorkLanes, command: &str) -> Option<String> {
        misplaced_worktree(command, lanes.main(), lanes)
    }

    fn refused(place: &str) -> Option<String> {
        Some(named(MSG_WORKTREE_OUTSIDE, &[(fill::PATH, place.into())]))
    }

    #[test]
    fn a_worktree_added_in_scratch_worktrees_passes() {
        let lanes = test_lanes("worktree-place-add-inside");
        let inside = "scratch/worktrees/lane5";
        assert_eq!(answer(&lanes, &format!("git worktree add {inside}")), None);
        let new_branch = format!("git worktree add -b lane5 {inside} main");
        assert_eq!(answer(&lanes, &new_branch), None);
        let options = format!("git worktree add --detach --reason why -q {inside} main");
        assert_eq!(answer(&lanes, &options), None);
        let full = lanes.main().join(inside);
        assert_eq!(
            answer(&lanes, &format!("git worktree add {}", full.display())),
            None
        );
        let after_cd = "cd scratch/worktrees && git worktree add lane5";
        assert_eq!(answer(&lanes, after_cd), None);
        let by_folder_option = format!(
            "git -C {} worktree add lane5",
            full.parent().unwrap_or(&full).display()
        );
        assert_eq!(answer(&lanes, &by_folder_option), None);
    }

    #[test]
    fn a_worktree_added_outside_scratch_worktrees_is_refused() {
        let lanes = test_lanes("worktree-place-add-outside");
        for place in [
            "../elsewhere",
            "/private/tmp/claude-tree",
            ".claude/worktrees/agent-run",
            "scratch/lane5",
            "scratch/worktrees",
            "scratch/worktrees/../../outside",
        ] {
            let added = answer(&lanes, &format!("git worktree add {place}"));
            assert_eq!(added, refused(place), "{place}");
        }
    }

    #[test]
    fn a_worktree_added_outside_scratch_worktrees_in_any_form_of_the_command_is_refused() {
        let lanes = test_lanes("worktree-place-add-forms");
        let place = "../elsewhere";
        for form in [
            "git worktree add -b scratch/worktrees/x {place} main",
            "git worktree add -f -- {place}",
            "git -c core.x=y --no-pager worktree add {place}",
            "git status; git worktree add {place}",
            "/usr/bin/git worktree add {place}",
            "cd scratch/worktrees && git worktree add {place}",
        ] {
            let command = form.replace("{place}", place);
            assert_eq!(answer(&lanes, &command), refused(place), "{command}");
        }
    }

    #[test]
    fn a_worktree_moved_into_scratch_worktrees_passes() {
        let lanes = test_lanes("worktree-place-move-inside");
        let moved = "git worktree move ../elsewhere scratch/worktrees/lane5";
        assert_eq!(answer(&lanes, moved), None);
        let forced = "git worktree move -f -f scratch/worktrees/lane scratch/worktrees/lane5";
        assert_eq!(answer(&lanes, forced), None);
    }

    #[test]
    fn a_worktree_moved_outside_scratch_worktrees_is_refused() {
        let lanes = test_lanes("worktree-place-move-outside");
        let place = "../moved";
        let moved = format!("git worktree move scratch/worktrees/lane {place}");
        assert_eq!(answer(&lanes, &moved), refused(place));
        let forced = format!("git worktree move --force scratch/worktrees/lane {place}");
        assert_eq!(answer(&lanes, &forced), refused(place));
    }

    #[test]
    fn every_other_worktree_command_passes() {
        let lanes = test_lanes("worktree-place-other");
        for command in [
            "git worktree list",
            "git worktree remove ../elsewhere",
            "git worktree prune",
            "git worktree add",
            "git status ../elsewhere",
            "cat <<'EOF'\ngit worktree add ../elsewhere\nEOF",
        ] {
            assert_eq!(answer(&lanes, command), None, "{command}");
        }
    }
}
