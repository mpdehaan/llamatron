// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hook Claude Code runs before every shell command Claude issues (`.claude/settings.json`), handed the command as
//! JSON on standard input: it refuses what the shell rule of `CLAUDE.md` forbids, answering as Claude Code reads a hook's denial, and lets every
//! other command run. A saved script run by its path, such as one in `scratch/scripts/`, passes, but for one that
//! builds or tests from a lane that is not open (`lane_work.rs`), as does a write into the scratch folder, which git
//! ignores; an interpreter runs only a script saved in a copy's `scratch/scripts/`, never one from standard input; and
//! while a lane is open, a `cd` stays inside its worktree (`folder_change.rs`); and a worktree is placed only
//! in the main checkout's scratch/worktrees/ (`worktree_place.rs`).

mod folder_change;
pub(crate) mod lane_work;
mod scratch_folder;
mod scripts;
pub(crate) mod started_commands;
mod substitutions;
#[cfg(test)]
mod tests;
mod worktree_place;

use std::collections::VecDeque;
use std::env::current_exe;
use std::fs::canonicalize;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode};

use llamatron_core::data::Data;
use llamatron_model::file::data::json::json;
use llamatron_model::file::data::loading::load;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use self::folder_change::left_open_lane;
use self::lane_work::closed_lane;
use self::scratch_folder::{unlisted_path, unlisted_target};
use self::started_commands::commands_started_by;
use self::substitutions::split_substitutions;
use self::worktree_place::misplaced_worktree;
use crate::constants::shell_command::{
    ALONE, ASSIGNMENT, BOTH_OUTPUTS, CHANGE_FOLDER, CLOSED_DESCRIPTOR, COMMAND, COMMAND_BREAKS,
    COMMIT_FILES, COMMIT_SCRIPT, COMMIT_TARGET, DECISION, DENY, DOUBLE_QUOTE, ESCAPE, EVENT,
    FOLDER, FOLDER_OPTION, FOLLOWERS, FORBIDDEN, GIT, GIT_PATH, GROUP_START, HEREDOC, HERE_STRING,
    HOME, HOME_START, INLINE_OPTIONS, INTERPRETERS, IN_PLACE_EDITORS, IN_PLACE_OPTION, MAKE_CALL,
    MAKE_IN_FOLDER, NOT_FILES, NOT_IN_A_COMMIT, NOT_RULE_FILES, ONCE_PASSED, OPTION_START, OUTPUT,
    PIPE, PRE_TOOL_USE, PRINTERS, READ_ONLY_OPTIONS, REASON, REBASE_FOLDERS, REDIRECT,
    REDIRECT_MARKS, RULE_COMMIT_CALL, RULE_FILE, RULE_FOLDER, SCRATCH, SCRIPTS, SHELL,
    SINGLE_QUOTE, TABS_ALLOWED, TARGET_ENDS, TEE, TEE_APPEND, THE_CHECK, TOOL_INPUT, VALUE_OPTIONS,
    WORD_AND_NEXT, WORKTREES, WRITES, WRITTEN_FILE,
};
use crate::constants::worktrees::OPTIONS_END;
use crate::text::{
    MSG_COMMIT_FORM, MSG_EDITS_IN_PLACE, MSG_FOLLOWED, MSG_INLINE_WRITES, MSG_PRINTED_INTO,
    MSG_UNSAVED_SCRIPT, MSG_WRITES_INTO,
};
use crate::work_lanes::WorkLanes;
use crate::workspace::{BUILD_OUTPUT, PROGRAM_SOURCE};

/// When a forbidden command is refused: always; only while no rebase is stopped in its repository, since a rebase
/// stopped at a conflict is finished by staging the files resolved by hand (1969 A); or only where it is given a file
/// or a folder.
#[derive(Clone, Copy)]
pub(crate) enum RefusedWhen {
    Always,
    OutsideRebase,
    GivenAFile,
}

/// A program as its words are read: its name without its path, and its options that take the word after them as their
/// value.
pub(crate) struct Program {
    name: &'static str,
    value_options: &'static [&'static str],
}

impl Program {
    pub(crate) const fn new(name: &'static str, value_options: &'static [&'static str]) -> Self {
        Self {
            name,
            value_options,
        }
    }

    /// Whether a word is one of the options at the start of this program's arguments or the first argument after them,
    /// the value of each option that takes one skipped.
    fn has_leading_word(&self, arguments: &[String], word: &str) -> bool {
        match arguments {
            [] => false,
            [first, ..] if first == word => true,
            [option, rest @ ..] if takes_value(option, self.value_options) => {
                self.has_leading_word(rest.get(1..).unwrap_or_default(), word)
            }
            [option, rest @ ..] => {
                option.starts_with(OPTION_START) && self.has_leading_word(rest, word)
            }
        }
    }
}

/// A command refused anywhere on a line: its program, the word that makes it the command (`add` of `git`), or none
/// where the program alone is refused, when it is refused, and why.
pub(crate) struct ForbiddenCommand {
    program: Program,
    word: Option<&'static str>,
    when: RefusedWhen,
    message: &'static str,
}

impl ForbiddenCommand {
    pub(crate) const fn new(
        program: Program,
        word: Option<&'static str>,
        when: RefusedWhen,
        message: &'static str,
    ) -> Self {
        Self {
            program,
            word,
            when,
            message,
        }
    }

    /// Whether one command's words, run from a folder, run this command where it is refused.
    fn is_refused(&self, words: &[String], folder: &Path) -> bool {
        if !self.is_run_by(words) {
            return false;
        }
        let works_in = command_folder(words, folder);
        match self.when {
            RefusedWhen::Always => true,
            RefusedWhen::OutsideRebase => !is_rebasing(&works_in),
            RefusedWhen::GivenAFile => self.is_given_a_file(words, &works_in),
        }
    }

    /// Whether a word after this command's own is the path of a file or folder from the folder the command works in, or
    /// the mark that only paths follow.
    fn is_given_a_file(&self, words: &[String], folder: &Path) -> bool {
        let given = words
            .iter()
            .skip_while(|word| Some(word.as_str()) != self.word);
        given
            .skip(1)
            .any(|word| word == OPTIONS_END || resolved(word, folder).exists())
    }

    /// Whether one command's words run this command: its program, by its name or its path, after any variables set for
    /// it, then its word as one of the options or as the first word after them.
    fn is_run_by(&self, words: &[String]) -> bool {
        let Some((program, arguments)) = program_and_arguments(words) else {
            return false;
        };
        file_name(program) == self.program.name
            && self
                .word
                .is_none_or(|word| self.program.has_leading_word(arguments, word))
    }
}

/// The folder a command works in: the one its `-C` names, from the folder it runs in, or that folder.
fn command_folder(words: &[String], folder: &Path) -> PathBuf {
    let mut pairs = words.windows(WORD_AND_NEXT);
    let given = pairs.find(|pair| pair[0] == FOLDER_OPTION);
    given.map_or_else(|| folder.to_path_buf(), |pair| resolved(&pair[1], folder))
}

/// Whether a rebase stands stopped in the repository a folder lies in: its git folder holds one of the folders a
/// rebase leaves while it runs, as `git rev-parse --git-path` finds it, a worktree's own git folder included.
fn is_rebasing(folder: &Path) -> bool {
    REBASE_FOLDERS.iter().any(|name| {
        let asked = Command::new(GIT)
            .arg(FOLDER_OPTION)
            .arg(folder)
            .args(GIT_PATH)
            .arg(name)
            .output();
        let Ok(answer) = asked else {
            return false;
        };
        let path = String::from_utf8_lossy(&answer.stdout);
        answer.status.success() && resolved(path.trim(), folder).is_dir()
    })
}

/// Read the command that Claude Code gives, or the file that its editing tool is to write, and answer with a denial where
/// a rule refuses it; anything unreadable passes, since a hook must never stop work it cannot judge.
pub(crate) fn run(_arguments: &[String]) -> ExitCode {
    let mut asked = String::new();
    if std::io::stdin().read_to_string(&mut asked).is_err() {
        return ExitCode::SUCCESS;
    }
    let Ok(asked) = load(&asked) else {
        return ExitCode::SUCCESS;
    };
    let given = |name: &str| asked.get(TOOL_INPUT)?.get(name)?.as_str();
    let command = given(COMMAND).unwrap_or_default();
    let named_folder = asked.get(FOLDER).and_then(Data::as_str).map(PathBuf::from);
    let folder = named_folder
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default();
    let lanes = WorkLanes::of_this_build();
    let refused = match given(WRITTEN_FILE) {
        Some(file) => unlisted_path(file, &folder, &lanes),
        None => refused_by_rules(command, &folder, &lanes),
    };
    if let Some(why) = refused {
        println!("{}", json(&denial(&why)));
    }
    ExitCode::SUCCESS
}

/// Why a rule refuses a command run from a folder, or None where it lets it pass.
type FolderRule = fn(&str, &Path, &WorkLanes) -> Option<String>;

/// The rules of the lanes and of the scratch folder.
const FOLDER_RULES: [FolderRule; 4] = [
    closed_lane,
    left_open_lane,
    misplaced_worktree,
    unlisted_target,
];

/// Why a command run from a folder is refused, or None where every rule lets it pass.
fn refused_by_rules(command: &str, folder: &Path, lanes: &WorkLanes) -> Option<String> {
    let refused = |rule: &FolderRule| rule(command, folder, lanes);
    refusal(command, folder).or_else(|| FOLDER_RULES.iter().find_map(refused))
}

/// The answer that refuses a command, saying why.
fn denial(why: &str) -> Data {
    let output = Data::map_of(vec![
        (EVENT, Data::text(PRE_TOOL_USE)),
        (DECISION, Data::text(DENY)),
        (REASON, Data::text(why)),
    ]);
    Data::map_of(vec![(OUTPUT, output)])
}

/// Why the shell rule refuses a command run from a folder, or None where it passes.
pub(crate) fn refusal(command: &str, folder: &Path) -> Option<String> {
    let commands = without_heredoc_bodies(command);
    run_refusal(&commands, folder)
        .or_else(|| unsaved_script(&commands, folder))
        .or_else(|| write_refusal(&commands, folder))
        .or_else(|| inline_writes(command, &commands))
}

/// Why a line runs a command the shell rule refuses anywhere on it: a commit in another form than its own, one
/// followed after it ran, or a forbidden one, but for a commit of rule files alone in its one form.
fn run_refusal(line: &str, folder: &Path) -> Option<String> {
    misformed_commit(line)
        .or_else(|| followed(line))
        .or_else(|| forbidden(line, folder).filter(|_| !is_rule_commit_call(line)))
}

/// Whether a line commits rule files alone in its one form: `git commit -F - --`, then each file's path typed out,
/// every one a rule file, and no redirect but the one heredoc of the message.
fn is_rule_commit_call(line: &str) -> bool {
    let Some(rest) = line.trim().strip_prefix(RULE_COMMIT_CALL) else {
        return false;
    };
    let Some((paths, _)) = rest.split_once(HEREDOC) else {
        return false;
    };
    let files = words_of(paths);
    let typed_out = rest.replacen(HEREDOC, "", 1);
    typed_out.starts_with(is_space)
        && !typed_out.contains(NOT_IN_A_COMMIT)
        && !files.is_empty()
        && files.iter().all(|file| is_rule_file(file))
}

/// Whether a path from the top folder names a rule file, never climbing out of the folder it names.
fn is_rule_file(path: &str) -> bool {
    let climbs = Path::new(path)
        .components()
        .any(|part| part == Component::ParentDir);
    let is_rule_folders = path.starts_with(RULE_FOLDER) && !NOT_RULE_FILES.contains(&path);
    !climbs && (path == RULE_FILE || is_rule_folders)
}

/// Why a line commits in another form than a call of the commit target that has each file's path typed out, its message
/// in a heredoc and nothing joined to it; None where it does not commit, or commits so.
fn misformed_commit(line: &str) -> Option<String> {
    let bare = unquoted(line);
    let commits = bare.contains(COMMIT_TARGET) || places_run(&bare, COMMIT_SCRIPT).next().is_some();
    (commits && !is_commit_call(line)).then(|| MSG_COMMIT_FORM.to_string())
}

/// Whether a line is a call of the commit target in its one form: the target and its files first, in the copy of the
/// repository that make's own option names or in the shell's folder, then nothing the shell would put something else in
/// the place of, and no redirect but the one heredoc of the message.
fn is_commit_call(line: &str) -> bool {
    let line = line.trim();
    let in_a_folder = line
        .strip_prefix(MAKE_IN_FOLDER)
        .and_then(|rest| rest.split_once(is_space));
    let given = in_a_folder
        .map(|(_, given)| given)
        .or_else(|| line.strip_prefix(MAKE_CALL));
    let Some(files) = given.and_then(|given| given.strip_prefix(COMMIT_FILES)) else {
        return false;
    };
    let typed_out = files.replacen(HEREDOC, "", 1);
    files.contains(HEREDOC) && !typed_out.contains(NOT_IN_A_COMMIT)
}

/// Why a line writes a file from the shell: by `echo`, `printf` or a heredoc anywhere, or into the repository by a
/// redirect, `tee` or an edit in place.
fn write_refusal(line: &str, folder: &Path) -> Option<String> {
    printed_into(line)
        .or_else(|| written(line, folder))
        .or_else(|| edited_in_place(line, folder))
}

/// The command without its heredocs' bodies, which are text handed to a command, never commands: the lines after a line
/// that opens heredocs are their bodies, each ending at a line holding its terminator alone.
fn without_heredoc_bodies(command: &str) -> String {
    let mut kept = Vec::new();
    let mut terminators = VecDeque::new();
    for line in command.lines() {
        if let Some(terminator) = terminators.front() {
            if line.trim() == terminator {
                terminators.pop_front();
            }
            continue;
        }
        terminators.extend(heredoc_terminators(line));
        kept.push(line);
    }
    kept.join("\n")
}

/// The words that end the bodies of the heredocs a line opens, then of those its command substitutions open, in order,
/// their quotes taken off: `EOF` of `<<'EOF'`. A mark inside quotes is text, as it is in arithmetic, `$((1 << 2))`,
/// and a here-string (`<<<`) has no body.
fn heredoc_terminators(line: &str) -> Vec<String> {
    let split = split_substitutions(line);
    let inside = split
        .substitutions
        .iter()
        .filter(|substitution| !substitution.starts_with(GROUP_START))
        .flat_map(|substitution| heredoc_terminators(substitution));
    let mut terminators = terminators_outside_substitutions(&split.line);
    terminators.extend(inside);
    terminators
}

/// The words that end the bodies of the heredocs opened by a line without command substitutions.
fn terminators_outside_substitutions(line: &str) -> Vec<String> {
    let bare = unquoted(line);
    // The quote-blanked line has a character for each of the line's, so a mark's place is counted in characters.
    let starts: Vec<usize> = line.char_indices().map(|(at, _)| at).collect();
    bare.match_indices(HEREDOC)
        .map(|(at, _)| starts[bare[..at].chars().count()] + HEREDOC.len())
        .filter(|after| !line[*after..].starts_with(HERE_STRING))
        .filter_map(|after| {
            let rest = line[after..].trim_start_matches(TABS_ALLOWED);
            let word = words_of(rest).into_iter().next()?;
            let terminator: String = word
                .chars()
                .take_while(|ending| !TARGET_ENDS.contains(ending))
                .collect();
            (!terminator.is_empty()).then_some(terminator)
        })
        .collect()
}

/// The command with what is inside its quotes blanked, and each character after a backslash outside single quotes, since
/// a `>`, a `;` or a `|` there is text, such as a pattern to search for, and never a redirect or another command, and
/// a quote there neither opens nor closes.
fn unquoted(line: &str) -> String {
    let mut bare = String::new();
    let mut quote = None;
    let mut escaped = false;
    for character in line.chars() {
        let is_text = escaped;
        escaped = !escaped && character == ESCAPE && quote != Some(SINGLE_QUOTE);
        if !is_text {
            quote = next_quote(quote, character);
        }
        let is_quote = character == SINGLE_QUOTE || character == DOUBLE_QUOTE;
        let is_blank = is_text || quote.is_some() || is_quote;
        bare.push(if is_blank { ' ' } else { character });
    }
    bare
}

/// The quote a character leaves the reading in: opening one, closing the one open, or none.
fn next_quote(quote: Option<char>, character: char) -> Option<char> {
    match quote {
        Some(open) if open == character => None,
        Some(open) => Some(open),
        None if character == SINGLE_QUOTE || character == DOUBLE_QUOTE => Some(character),
        None => None,
    }
}

/// Why what follows a build, the check or a push on a line hides whether it failed; None where nothing does. Another
/// command may follow after `&&`, which runs it only where the one before it passed.
fn followed(line: &str) -> Option<String> {
    let bare = unquoted(line);
    let hidden = ALONE.iter().find(|alone| {
        let mut places = places_run(&bare, alone);
        places.any(|at| is_failure_hidden(alone, &bare[at + alone.len()..]))
    })?;
    Some(named(MSG_FOLLOWED, &[(fill::NAME, (*hidden).into())]))
}

/// Whether what follows a command on its line hides whether it failed: a command that runs in any case, or, of the
/// check, a pipe that its own output goes into.
fn is_failure_hidden(alone: &str, after: &str) -> bool {
    let own = after.split(ONCE_PASSED).next().unwrap_or_default();
    let is_piped_check = THE_CHECK.contains(&alone) && own.contains(PIPE);
    is_piped_check || FOLLOWERS.iter().any(|follower| after.contains(follower))
}

/// Where a line runs one of the commands that run alone, as a command and not as a word handed to another, such as a
/// file `sed` reads.
fn places_run<'line>(bare: &'line str, alone: &'line str) -> impl Iterator<Item = usize> + 'line {
    let found = bare.match_indices(alone).map(|(at, _)| at);
    found.filter(|at| starts_command(bare, *at))
}

/// Whether the word at a byte starts a command: first on the line, or after a separator, an `sh`, or a variable set for
/// the command, such as `PATH=...`; a path before the name, such as `development/scripts/`, belongs to the word.
fn starts_command(bare: &str, at: usize) -> bool {
    let word_start = bare[..at].rfind(is_word_break).map_or(0, |found| found + 1);
    let path = &bare[word_start..at];
    if !(path.is_empty() || path.ends_with('/')) {
        return false;
    }
    let mut before = bare[..word_start].trim_end_matches(is_space);
    while !(before.is_empty() || before.ends_with(COMMAND_BREAKS)) {
        let last_start = before.rfind(is_word_break).map_or(0, |found| found + 1);
        let last = &before[last_start..];
        if last != SHELL && !last.contains(ASSIGNMENT) {
            return false;
        }
        before = before[..last_start].trim_end_matches(is_space);
    }
    true
}

/// Whether a character ends a word of a command: a space, or a character that separates commands.
fn is_word_break(character: char) -> bool {
    character.is_whitespace() || COMMAND_BREAKS.contains(&character)
}

/// Whether a character is a space between words, never one that separates commands, such as a newline.
fn is_space(character: char) -> bool {
    character.is_whitespace() && !COMMAND_BREAKS.contains(&character)
}

/// Why one of the commands that a line run from a folder starts is a forbidden command where it is refused; None where
/// none is.
fn forbidden(line: &str, folder: &Path) -> Option<String> {
    let commands = commands_started_by(line, folder);
    let found = commands.iter().find_map(|command| {
        FORBIDDEN
            .iter()
            .find(|forbidden| forbidden.is_refused(&command.words, &command.folder))
    })?;
    Some(found.message.to_string())
}

/// Why `echo`, `printf` or a heredoc writes into a file, even one in the scratch folder; None where it writes none.
/// A line opening a heredoc is judged whole, since what writes may be the command the heredoc is handed to, such as
/// `cat`.
fn printed_into(line: &str) -> Option<String> {
    let bare = unquoted(line);
    let heredoc_targets = bare
        .lines()
        .filter(|text| text.contains(HEREDOC))
        .flat_map(redirect_targets);
    let printer_targets = command_texts(line)
        .into_iter()
        .filter(|text| is_printer(&words_of(text)))
        .flat_map(|text| redirect_targets(&unquoted(text)));
    let into = heredoc_targets.chain(printer_targets).next()?;
    Some(named(
        MSG_PRINTED_INTO,
        &[(fill::FILE, into.as_str().into())],
    ))
}

/// Whether one command's words run `echo` or `printf`.
fn is_printer(words: &[String]) -> bool {
    program_and_arguments(words).is_some_and(|(program, _)| PRINTERS.contains(&program))
}

/// One command's program and the words after it, the variables set for it before it, such as `PATH=...`, skipped.
fn program_and_arguments(words: &[String]) -> Option<(&str, &[String])> {
    let at = words.iter().position(|word| !is_assignment(word))?;
    Some((words[at].as_str(), &words[at + 1..]))
}

/// Whether a word sets a variable for the command after it, such as `PATH=...`.
fn is_assignment(word: &str) -> bool {
    word.contains(ASSIGNMENT) && !word.starts_with(OPTION_START)
}

/// Why the command writes into the repository by a redirect or `tee`, each target found from the folder its command
/// runs in; None where it does not.
fn written(line: &str, folder: &Path) -> Option<String> {
    let commands = commands_in_folders(line, folder);
    let into = commands.into_iter().find_map(|command| {
        let bare = unquoted(command.text);
        let mut targets = redirect_targets(&bare);
        targets.extend(tee_target(&bare));
        targets
            .into_iter()
            .find(|target| is_in_repository(target, &command.folder))
    })?;
    Some(named(
        MSG_WRITES_INTO,
        &[(fill::FILE, into.as_str().into())],
    ))
}

/// What each redirect of a command writes into, the descriptors and the null device left out.
fn redirect_targets(bare: &str) -> Vec<String> {
    let starts = bare
        .match_indices(REDIRECT)
        .filter(|(at, _)| is_redirect_start(bare, *at));
    starts
        .filter_map(|(at, _)| redirect_target(bare[at..].trim_start_matches(REDIRECT)))
        .collect()
}

/// The file a redirect writes into, from what follows its `>`: past a mark such as the `&` of `>&`; None for a
/// descriptor, which only `>&` names, and for the null device.
fn redirect_target(after: &str) -> Option<String> {
    let named = after.strip_prefix(REDIRECT_MARKS).unwrap_or(after);
    let target: String = named
        .trim_start()
        .chars()
        .take_while(|ending| !TARGET_ENDS.contains(ending))
        .collect();
    let is_descriptor = after.starts_with(BOTH_OUTPUTS)
        && (target == CLOSED_DESCRIPTOR || target.chars().all(|digit| digit.is_ascii_digit()));
    let is_file = !(target.is_empty() || is_descriptor || NOT_FILES.contains(&target.as_str()));
    is_file.then_some(target)
}

/// Whether a `>` at a byte starts a redirect, a descriptor's number or `&` before it or not: not the second of `>>`.
fn is_redirect_start(bare: &str, at: usize) -> bool {
    !bare[..at].ends_with(REDIRECT)
}

/// What `tee` copies into, where the command holds one.
fn tee_target(bare: &str) -> Option<String> {
    let words: Vec<&str> = bare.split_whitespace().collect();
    let at = words.iter().position(|word| *word == TEE)?;
    let rest = words.get(at + 1..)?;
    let target = rest.iter().find(|word| **word != TEE_APPEND)?;
    Some((*target).to_string())
}

/// Why the command edits a file of the repository in place with `sed -i` or `perl -i`, each file found from the folder
/// its command runs in; None where it does not.
fn edited_in_place(line: &str, folder: &Path) -> Option<String> {
    let commands = commands_in_folders(line, folder);
    let edits_inside = commands.iter().any(|command| {
        let folder = &command.folder;
        let mut files = command
            .words
            .iter()
            .filter(|word| names_a_file(word, folder));
        is_edit_in_place(&command.words) && files.any(|word| is_in_repository(word, folder))
    });
    edits_inside.then(|| MSG_EDITS_IN_PLACE.to_string())
}

/// Whether one command's words are an editor run with its option to edit in place: `sed -i`, never `grep -i` beside
/// a `sed` in another command of the line.
fn is_edit_in_place(words: &[String]) -> bool {
    let editing = words
        .first()
        .is_some_and(|first| IN_PLACE_EDITORS.contains(&first.as_str()));
    editing && words.iter().any(|word| is_in_place_option(word))
}

/// One command of a line: its text, its words, and the folder it runs in.
struct ShellCommand<'line> {
    text: &'line str,
    words: Vec<String>,
    folder: PathBuf,
}

/// A line's commands, the empty ones left out, each run in the folder the line runs from as every `cd` before it
/// changes it, so that a path after `cd` is found where the shell finds it.
fn commands_in_folders<'line>(line: &'line str, folder: &Path) -> Vec<ShellCommand<'line>> {
    let mut current = folder.to_path_buf();
    let mut commands = Vec::new();
    for text in command_texts(line) {
        let words = words_of(text);
        if words.is_empty() {
            continue;
        }
        let moved = changed_folder(&words, &current);
        let command = ShellCommand {
            text,
            words,
            folder: current.clone(),
        };
        current = moved.unwrap_or(current);
        commands.push(command);
    }
    commands
}

/// The folder a `cd` moves to from a folder, the home folder where it names none; None where the command is no `cd`.
fn changed_folder(words: &[String], folder: &Path) -> Option<PathBuf> {
    let (program, arguments) = program_and_arguments(words)?;
    let target = arguments.first().map_or(HOME_START, String::as_str);
    (program == CHANGE_FOLDER).then(|| resolved(target, folder))
}

/// A line's commands, each its text, split at each separator (`;`, `|`, `&`, `(`) outside quotes that is no part of a
/// redirect.
fn command_texts(line: &str) -> Vec<&str> {
    let bare = unquoted(line);
    let mut texts = Vec::new();
    let mut start = 0;
    // The quote-blanked line has a character for each of the line's, so the two are read side by side.
    for ((at, character), (bare_at, blanked)) in line.char_indices().zip(bare.char_indices()) {
        if COMMAND_BREAKS.contains(&blanked) && !is_part_of_redirect(&bare, bare_at) {
            texts.push(&line[start..at]);
            start = at + character.len_utf8();
        }
    }
    texts.push(&line[start..]);
    texts
}

/// Whether the character at a byte is one of a redirect's own: a mark right after its `>`, as in `2>&1` and `>|`, or
/// the `&` right before it, as in `&>`.
fn is_part_of_redirect(bare: &str, at: usize) -> bool {
    let (before, from) = bare.split_at(at);
    let is_mark = before.ends_with(REDIRECT) && from.starts_with(REDIRECT_MARKS);
    let joins = from.strip_prefix(BOTH_OUTPUTS);
    is_mark || joins.is_some_and(|after| after.starts_with(REDIRECT))
}

/// Whether a word is an editor's option that edits in place: `-i`, or a group of letters holding it, such as `-Ei`.
fn is_in_place_option(word: &str) -> bool {
    letters_of(word).contains(IN_PLACE_OPTION)
}

/// The letters of a word that is an option of one letter or a group of them, such as `-i` or `-Ei`; none of another.
fn letters_of(word: &str) -> &str {
    let letters = word.strip_prefix(OPTION_START).unwrap_or_default();
    if letters.starts_with(char::is_alphabetic) {
        letters
    } else {
        ""
    }
}

/// Whether a word names a file that is there, as an edit in place edits only such files: never an option, an editor's
/// expression such as `s/old/new/`, or the command's own name.
fn names_a_file(word: &str, folder: &Path) -> bool {
    !word.is_empty() && !word.starts_with('-') && resolved(word, folder).is_file()
}

/// Why an inline script writes files, run by the command's commands, its heredocs' bodies left out, and written in the
/// command whole, bodies included; None where there is none or it only reads.
fn inline_writes(command: &str, commands: &str) -> Option<String> {
    let words = words_of(commands);
    let inline = words.windows(WORD_AND_NEXT).any(|pair| {
        INTERPRETERS.contains(&pair[0].as_str()) && INLINE_OPTIONS.contains(&pair[1].as_str())
    });
    let writes = WRITES.iter().any(|mark| command.contains(mark));
    (inline && writes).then(|| MSG_INLINE_WRITES.to_string())
}

/// Why one of a line's commands, run from a folder, runs an interpreter on a script that is not saved in a copy's
/// `scratch/scripts/`: one read from standard input (a heredoc, a pipe, `-`, `/dev/stdin`) or a file anywhere else.
/// None where none does, and for an interpreter handed an inline script, which the forbidden commands and the inline
/// writes judge, or asked only what it is (`--version`).
fn unsaved_script(line: &str, folder: &Path) -> Option<String> {
    let commands = commands_in_folders(line, folder);
    let program = commands.iter().find_map(|command| {
        let (program, arguments) = program_and_arguments(&command.words)?;
        if !INTERPRETERS.contains(&file_name(program)) {
            return None;
        }
        let (options, rest) = arguments.split_at(option_count(arguments, &VALUE_OPTIONS));
        let judged_elsewhere = options
            .iter()
            .any(|option| is_inline_option(option) || READ_ONLY_OPTIONS.contains(&option.as_str()));
        let saved = rest
            .first()
            .is_some_and(|script| is_saved_script(&resolved(script, &command.folder)));
        (!(judged_elsewhere || saved)).then_some(program)
    })?;
    Some(named(MSG_UNSAVED_SCRIPT, &[(fill::NAME, program.into())]))
}

/// Whether an option hands an interpreter an inline script: `-c` or `-e`, alone or last in a group of letters, such as
/// the `-pe` of `perl -pe`.
fn is_inline_option(option: &str) -> bool {
    let letters = letters_of(option);
    INLINE_OPTIONS
        .iter()
        .any(|inline| letters.ends_with(inline.trim_start_matches(OPTION_START)))
}

/// Whether an option takes the word after it as its value: it is one of those that do, or a group of letters that ends
/// with one, such as the `-euo` of `bash -euo pipefail`.
fn takes_value(option: &str, value_options: &[&str]) -> bool {
    value_options.iter().any(|value_option| {
        let letter = letters_of(value_option);
        option == *value_option || (letter.len() == 1 && letters_of(option).ends_with(letter))
    })
}

/// How many of a program's arguments are its options before its first other word (an interpreter's script, git's
/// command), each of the options that take a value with that value; `-` alone is no option, as it names standard
/// input.
fn option_count(arguments: &[String], value_options: &[&str]) -> usize {
    match arguments {
        [option, _, rest @ ..] if takes_value(option, value_options) => {
            WORD_AND_NEXT + option_count(rest, value_options)
        }
        [option, rest @ ..] if option.len() > 1 && option.starts_with(OPTION_START) => {
            1 + option_count(rest, value_options)
        }
        _ => 0,
    }
}

/// Whether a path lies in the scratch folder's scripts of a copy of the repository: the repository's own, or a
/// worktree's standing in its scratch folder's worktrees.
fn is_saved_script(path: &Path) -> bool {
    let in_scripts = |copy: &Path| path.starts_with(copy.join(SCRATCH).join(SCRIPTS));
    in_scripts(&repository()) || worktree_of(path).is_some_and(|worktree| in_scripts(&worktree))
}

/// The worktree a path lies in, among the repository's scratch folder's worktrees, by the folder's name after them;
/// None outside them, and where that name is no folder's, such as `..`.
fn worktree_of(path: &Path) -> Option<PathBuf> {
    let worktrees = repository().join(SCRATCH).join(WORKTREES);
    let inside = path.strip_prefix(&worktrees).ok()?;
    match inside.components().next()? {
        Component::Normal(name) => Some(worktrees.join(name)),
        _ => None,
    }
}

/// A program's name without the path before it.
fn file_name(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

/// A command's words as the shell splits them: quotes are taken off and the spaces inside them are part of the word; a
/// backslash outside single quotes is taken off, and the character after it is part of the word, whatever it is.
fn words_of(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    let mut escaped = false;
    for character in line.chars() {
        if escaped {
            word.push(character);
            escaped = false;
        } else if character == ESCAPE && quote != Some(SINGLE_QUOTE) {
            escaped = true;
        } else if quote.is_none() && character.is_whitespace() {
            words.extend((!word.is_empty()).then(|| std::mem::take(&mut word)));
        } else if next_quote(quote, character) != quote {
            quote = next_quote(quote, character);
        } else {
            word.push(character);
        }
    }
    words.extend((!word.is_empty()).then_some(word));
    words
}

/// Whether a path, from the folder a command runs in, lies inside a copy of the repository, outside that copy's scratch
/// folder: the repository itself, or a worktree standing in its scratch folder's worktrees.
fn is_in_repository(target: &str, folder: &Path) -> bool {
    is_in_copy(&resolved(target, folder), &repository())
}

/// Whether a path lies inside a copy of the repository whose top folder is given, outside that copy's scratch folder.
pub(crate) fn is_in_copy(path: &Path, top: &Path) -> bool {
    let Ok(in_scratch) = path.strip_prefix(top.join(SCRATCH)) else {
        return path.starts_with(top);
    };
    let mut parts = in_scratch.components().map(|part| part.as_os_str());
    parts.next() == Some(WORKTREES.as_ref())
        && parts.next().is_some()
        && parts.next().is_some_and(|part| part != SCRATCH)
}

/// A path as the command means it: the home folder for `~/`, the command's folder for a relative path, with `.` and
/// `..` worked out.
pub(crate) fn resolved(target: &str, folder: &Path) -> PathBuf {
    let home = std::env::var(HOME).unwrap_or_default();
    let expanded = match target.strip_prefix(HOME_START) {
        Some(rest) => Path::new(&home).join(rest),
        None => PathBuf::from(target),
    };
    let joined = if expanded.is_absolute() {
        expanded
    } else {
        folder.join(expanded)
    };
    let mut path = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::ParentDir => {
                path.pop();
            }
            Component::CurDir => {}
            other => path.push(other),
        }
    }
    path
}

/// The top folder of the copy of the repository whose build folder this program is in, wherever it was built.
pub(crate) fn repository() -> PathBuf {
    let program = current_exe().and_then(canonicalize).unwrap_or_default();
    let build_output = Path::new(PROGRAM_SOURCE).join(BUILD_OUTPUT);
    let own_build = program
        .ancestors()
        .find(|folder| folder.ends_with(&build_output));
    let top = own_build.and_then(Path::parent).and_then(Path::parent);
    top.map(Path::to_path_buf).unwrap_or_default()
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::constants::worktrees::MAIN_BRANCH;
    use crate::program_output::git;

    /// The folder that the tests write in, each in a folder with a name of its own.
    pub(crate) fn tests_folder() -> PathBuf {
        repository().join("scratch/tests")
    }

    /// A repository the test makes anew, under a folder name of its own, its first branch main.
    pub(crate) fn test_repository(name: &str) -> PathBuf {
        let folder = tests_folder().join(name);
        if folder.exists() {
            std::fs::remove_dir_all(&folder).expect("the last run's repository is removed");
        }
        std::fs::create_dir_all(&folder).expect("the repository's folder is made");
        let init = ["init", "-q", "-b", MAIN_BRANCH];
        run_git(&folder, &init);
        folder
    }

    /// Make an empty commit on the branch a folder's repository is on.
    pub(crate) fn commit_once(folder: &Path) {
        let identity = ["-c", "user.name=test", "-c", "user.email=test"];
        let first_commit = ["commit", "-q", "--allow-empty", "-m", "start"];
        run_git(folder, &[&identity[..], &first_commit].concat());
    }

    /// Run git in a folder, the test failing where it fails; what it prints.
    pub(crate) fn run_git(folder: &Path, arguments: &[&str]) -> String {
        git(folder, arguments).expect("git succeeds")
    }
}
