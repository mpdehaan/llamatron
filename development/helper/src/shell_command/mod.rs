// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hook Claude Code runs before every shell command Claude issues (`.claude/settings.json`), handed the command as
//! JSON on standard input: it refuses what the shell rule of `CLAUDE.md` forbids, answering as Claude Code reads a hook's denial, and lets every
//! other command run. A saved script run by its path, such as one in `scratch/scripts/`, passes, but for one that
//! builds or tests from a lane that is not open (`lane_work.rs`), as does a write into the scratch folder, which git
//! ignores; an interpreter runs only a script saved in a copy's `scratch/scripts/`, never one from standard input; and
//! while a lane is open, a `cd` stays inside an open lane's worktree (`folder_change.rs`); and a worktree is placed only
//! in the main checkout's scratch/worktrees/ (`worktree_place.rs`).

mod folder_change;
pub(crate) mod lane_work;
mod scripts;
mod worktree_place;

use std::collections::VecDeque;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode};

use llamatron_core::data::Data;
use llamatron_model::file::data::json::json;
use llamatron_model::file::data::loading::load;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use self::folder_change::left_lanes;
use self::lane_work::closed_lane;
use self::worktree_place::misplaced_worktree;
use crate::constants::shell_command::{
    ALONE, ASSIGNMENT, BOTH_OUTPUTS, CHANGE_FOLDER, CLOSED_DESCRIPTOR, COMMAND, COMMAND_BREAKS,
    COMMIT_SCRIPT, COMMIT_SCRIPT_PATH, DECISION, DENY, DOUBLE_QUOTE, ESCAPE, EVENT, FOLDER,
    FOLDER_OPTION, FOLLOWERS, FORBIDDEN, GIT, GIT_PATH, HEREDOC, HERE_STRING, HOME, HOME_START,
    INLINE_OPTIONS, INTERPRETERS, IN_PLACE_EDITORS, IN_PLACE_OPTION, NOT_FILES, NOT_IN_A_COMMIT,
    NOT_RULE_FILES, OPTION_START, OUTPUT, PIPE, PRE_TOOL_USE, PRINTERS, READ_ONLY_OPTIONS, REASON,
    REBASE_FOLDERS, REDIRECT, REDIRECT_MARKS, RULE_COMMIT_CALL, RULE_FILE, RULE_FOLDER, SCRATCH,
    SCRIPTS, SHELL, SINGLE_QUOTE, TABS_ALLOWED, TARGET_ENDS, TEE, TEE_APPEND, THE_CHECK,
    TOOL_INPUT, VALUE_OPTIONS, WORD_AND_NEXT, WORKTREES, WRITES,
};
use crate::open_lanes::WorkLanes;
use crate::text::{
    MSG_COMMIT_FORM, MSG_EDITS_IN_PLACE, MSG_FOLLOWED, MSG_INLINE_WRITES, MSG_PRINTED_INTO,
    MSG_UNSAVED_SCRIPT, MSG_WRITES_INTO,
};

/// When a forbidden command is refused: always, or only while no rebase stands stopped in its repository, since a
/// rebase stopped at a conflict is finished by staging the files resolved by hand (1969 A).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum RefusedWhen {
    Always,
    OutsideRebase,
}

/// A command refused wherever it stands on a line: its program, the word that makes it the command (`add` of `git`),
/// or none where the program alone is refused, when it is refused, and why.
pub(crate) struct ForbiddenCommand {
    program: &'static str,
    word: Option<&'static str>,
    when: RefusedWhen,
    message: &'static str,
}

impl ForbiddenCommand {
    pub(crate) const fn new(
        program: &'static str,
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

    /// Whether one command's words, run from a folder, run this command where it is refused: always, or outside a
    /// rebase stopped in the repository the command works in.
    fn is_refused(&self, words: &[String], folder: &Path) -> bool {
        self.is_run_by(words)
            && (self.when == RefusedWhen::Always || !is_rebasing(&command_folder(words, folder)))
    }

    /// Whether one command's words run this command: its program, after any variables set for it, then its word as one
    /// of the options or as the first word that is not an option, the folder option `-C` skipped with its folder.
    fn is_run_by(&self, words: &[String]) -> bool {
        let Some((program, arguments)) = program_and_arguments(words) else {
            return false;
        };
        program == self.program
            && self
                .word
                .is_none_or(|word| is_leading_word(arguments, word))
    }
}

/// Whether a word is one of the options at the start of a command's arguments or the first argument after them, the
/// folder option `-C` skipped with its folder.
fn is_leading_word(arguments: &[String], word: &str) -> bool {
    match arguments {
        [] => false,
        [first, rest @ ..] if first == FOLDER_OPTION => {
            is_leading_word(rest.get(1..).unwrap_or_default(), word)
        }
        [first, rest @ ..] => {
            first == word || (first.starts_with(OPTION_START) && is_leading_word(rest, word))
        }
    }
}

/// The folder a command works in: the one its `-C` names, from the folder it runs in, or that folder.
fn command_folder(words: &[String], folder: &Path) -> PathBuf {
    let named = words
        .windows(WORD_AND_NEXT)
        .find(|pair| pair[0] == FOLDER_OPTION);
    named.map_or_else(|| folder.to_path_buf(), |pair| resolved(&pair[1], folder))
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

/// Read the command Claude Code hands over and answer with a denial where the shell rule refuses it; anything unreadable passes,
/// since a hook must never stop work it cannot judge.
pub(crate) fn run(_arguments: &[String]) -> ExitCode {
    let mut asked = String::new();
    if std::io::stdin().read_to_string(&mut asked).is_err() {
        return ExitCode::SUCCESS;
    }
    let Ok(asked) = load(&asked) else {
        return ExitCode::SUCCESS;
    };
    let given = asked.get(TOOL_INPUT).and_then(|input| input.get(COMMAND));
    let command = given.and_then(Data::as_str).unwrap_or_default();
    let named_folder = asked.get(FOLDER).and_then(Data::as_str).map(PathBuf::from);
    let folder = named_folder
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default();
    let lanes = WorkLanes::of_this_build();
    let refused = refusal(command, &folder)
        .or_else(|| closed_lane(command, &folder, &lanes))
        .or_else(|| left_lanes(command, &folder, &lanes))
        .or_else(|| misplaced_worktree(command, &folder, &lanes));
    if let Some(why) = refused {
        println!("{}", json(&denial(&why)));
    }
    ExitCode::SUCCESS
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

/// Why a line runs a command the shell rule refuses wherever it stands: a commit in another form than its own, one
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

/// Why a line runs the commit script in another form than a call that starts with its path and has each file's path
/// typed out, its message in a heredoc and nothing joined to it; None where it does not run it, or runs it so.
fn misformed_commit(line: &str) -> Option<String> {
    run_at(&unquoted(line), COMMIT_SCRIPT)?;
    (!is_commit_call(line)).then(|| MSG_COMMIT_FORM.to_string())
}

/// Whether a line is a call of the commit script in its one form: its path first, then nothing the shell would put
/// something else in the place of, and no redirect but the one heredoc of the message.
fn is_commit_call(line: &str) -> bool {
    let Some((script, rest)) = line.trim().split_once(is_space) else {
        return false;
    };
    let typed_out = rest.replacen(HEREDOC, "", 1);
    is_commit_script(script) && !typed_out.contains(NOT_IN_A_COMMIT)
}

/// Whether a path, as typed, names the commit script: by its path from the top folder, or by the full path of a
/// worktree's own in the repository's scratch folder's worktrees.
fn is_commit_script(script: &str) -> bool {
    let path = Path::new(script);
    let is_worktrees_own = worktree_of(path)
        .is_some_and(|worktree| path.as_os_str() == worktree.join(COMMIT_SCRIPT_PATH).as_os_str());
    script == COMMIT_SCRIPT_PATH || is_worktrees_own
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

/// The words that end the bodies of the heredocs a line opens, in order, their quotes taken off: `EOF` of `<<'EOF'`.
/// A mark inside quotes is text, and a here-string (`<<<`) has no body.
fn heredoc_terminators(line: &str) -> Vec<String> {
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

/// The command with what its quotes hold blanked, since a `>`, a `;` or a `|` inside quotes is text, such as a
/// pattern to search for, and never a redirect or another command.
fn unquoted(line: &str) -> String {
    let mut bare = String::new();
    let mut quote = None;
    for character in line.chars() {
        quote = next_quote(quote, character);
        let in_quotes = quote.is_some() || character == SINGLE_QUOTE || character == DOUBLE_QUOTE;
        bare.push(if in_quotes { ' ' } else { character });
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

/// Why a build, the check, a format or a fix is followed by another command after any chaining separator
/// (`;`, `&&`, `||`), or the check by a pipe; None where it is not. A pipe after anything but the check passes.
fn followed(line: &str) -> Option<String> {
    let bare = unquoted(line);
    let (alone, at) = ALONE
        .iter()
        .find_map(|alone| run_at(&bare, alone).map(|at| (*alone, at)))?;
    let after = &bare[at + alone.len()..];
    let chained = FOLLOWERS.iter().any(|follower| after.contains(follower));
    let piped_check = THE_CHECK.contains(&alone) && after.contains(PIPE);
    if !(chained || piped_check) {
        return None;
    }
    Some(named(MSG_FOLLOWED, &[(fill::NAME, alone.into())]))
}

/// Where a command runs one of the commands that run alone, as a command and not as a word handed to another, such as
/// a file `sed` reads; None where it does not.
fn run_at(bare: &str, alone: &str) -> Option<usize> {
    let mut found = bare.match_indices(alone);
    found
        .find(|(at, _)| starts_command(bare, *at))
        .map(|(at, _)| at)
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

/// Why one of a line's commands, run from a folder, is a forbidden command where it is refused; None where none is.
fn forbidden(line: &str, folder: &Path) -> Option<String> {
    let commands = commands_in_folders(line, folder);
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

/// How many of a program's arguments are its options before its first other word (an interpreter's script, git's
/// command), each of the options that take a value with that value; `-` alone is no option, as it names standard
/// input.
fn option_count(arguments: &[String], value_options: &[&str]) -> usize {
    match arguments {
        [option, _, rest @ ..] if value_options.contains(&option.as_str()) => {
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

/// A command's words as the shell splits them: quotes keep their spaces and are taken off, and a backslash in double
/// quotes keeps the character after it.
fn words_of(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    let mut escaped = false;
    for character in line.chars() {
        if escaped {
            word.push(character);
            escaped = false;
        } else if character == ESCAPE && quote == Some(DOUBLE_QUOTE) {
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
fn resolved(target: &str, folder: &Path) -> PathBuf {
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

/// The repository's top folder, two above this crate's.
fn repository() -> PathBuf {
    resolved("../..", Path::new(env!("CARGO_MANIFEST_DIR")))
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::constants::worktrees::MAIN_BRANCH;

    /// A repository the test makes anew in the scratch folder, under a folder name of its own, its first branch main.
    pub(crate) fn test_repository(name: &str) -> PathBuf {
        let folder = repository().join(SCRATCH).join(name);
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
        let ran = Command::new(GIT)
            .arg(FOLDER_OPTION)
            .arg(folder)
            .args(arguments)
            .output()
            .expect("git runs");
        assert!(ran.status.success(), "git {arguments:?} succeeds");
        String::from_utf8_lossy(&ran.stdout).trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{commit_once, run_git, test_repository};
    use super::*;
    use crate::constants::shell_command::PYTHON3;
    use crate::open_lanes::testing::LANES;
    use crate::text::{MSG_GIT_ADD, MSG_GIT_RESET, MSG_GIT_RM, MSG_PGREP, MSG_PYTHON_INLINE};
    use crate::workspace::PROGRAM_SOURCE;

    /// A folder outside the repository, whose copy of the commit script no call may commit by.
    const TEST_OUTSIDE: &str = "/elsewhere";

    const FOLLOWED_BUILD: &str = "sh build.sh; git status";
    const PIPED_CHECK: &str = "make -f Makefile.dev check 2>&1 | tail -5";
    const PIPED_BUILD: &str = "cargo build -q 2>&1 | grep error";
    const REDIRECT_INTO_REPOSITORY: &str = "ls > src/written.rs";
    const SED_ON_A_REPOSITORY_FILE: &str = "sed -i '' 's/old/new/' README.md";
    /// A worktree standing in the scratch folder and a file of it, made by the test, since an edit in place is judged
    /// only of a file that is there; and the start of an edit of it in place.
    const TEST_WORKTREE: &str = "shell-command-test";
    const WORKTREE_FILE: &str = "lib.rs";
    const WORKTREE_SCRATCH_FILE: &str = "scratch/notes.txt";
    const SED_IN_PLACE: &str = "sed -i '' 's/old/new/'";
    const WRITE_INTO_A_WORKTREES_SCRATCH: &str = "ls > scratch/worktrees/run/scratch/notes.txt";
    const INLINE_WRITER: &str = ".venv/bin/python -c \"open('notes.txt', 'w').write('x')\"";
    const QUOTED_ARROW: &str =
        "grep -n \"(MORPH_TO, Edit::Enter) =>\" legacy/tracker/src/pages/arrange/clip_page.rs";
    const BUILD_ALONE: &str = "sh build.sh > scratch/build.log 2>&1";
    const BUILD_AFTER_A_MOVE: &str = "cd src && cargo build";
    const SED_ON_A_SCRATCH_FILE: &str = "sed -i '' 's/\"Old\"/\"New\"/' scratch/scripts/rename.py";
    const SAVED_SCRIPT: &str = "python3 scratch/scripts/rename.py --apply";
    const CHECK_SCRIPT_READ: &str =
        "sed -n 1,9p development/scripts/check_before_commit.sh; git grep -n venv";
    const READ_BESIDE_A_SEARCH: &str =
        "git grep -n -i display -- src; sed -n 1,40p src/core/src/editing/format.rs";
    const FOLLOWED_CLIPPY_ON_A_PATH: &str =
        "PATH=\"$HOME/.cargo/bin:$PATH\" cargo clippy -q > scratch/clippy.log; grep error x";
    const FOLLOWED_CHECK_SCRIPT: &str = "development/scripts/check_before_commit.sh; echo done";

    /// A worktree the test makes anew in the scratch folder's worktrees, under a folder name of its own, holding a file
    /// and a file of its own scratch folder, since an edit in place is judged only of a file that is there.
    fn test_worktree(name: &str) -> PathBuf {
        let worktree = repository().join(SCRATCH).join(WORKTREES).join(name);
        if worktree.exists() {
            std::fs::remove_dir_all(&worktree).expect("the last run's worktree is removed");
        }
        std::fs::create_dir_all(worktree.join(SCRATCH)).expect("the worktree's folders are made");
        for file in [WORKTREE_FILE, WORKTREE_SCRATCH_FILE] {
            std::fs::write(worktree.join(file), "").expect("the worktree's file is made");
        }
        worktree
    }

    /// Why the hook refuses a command run from the top folder after `cd` into a worktree made for the test, with the
    /// worktree removed after.
    fn refusal_in_worktree(name: &str, command_after_cd: &str) -> Option<String> {
        let worktree = test_worktree(name);
        let command = format!("cd {} && {command_after_cd}", worktree.display());
        let refused = refusal_at_top(&command);
        std::fs::remove_dir_all(&worktree).expect("the worktree is removed");
        refused
    }

    #[test]
    fn sed_in_place_on_a_worktrees_file_after_cd_into_it_is_refused() {
        let command = format!("{SED_IN_PLACE} {WORKTREE_FILE}");
        let refused = refusal_in_worktree("shell-command-cd-sed", &command);
        assert_eq!(refused, Some(MSG_EDITS_IN_PLACE.to_string()));
    }

    #[test]
    fn a_redirect_out_of_a_worktrees_scratch_after_cd_into_it_is_refused() {
        let name = "shell-command-cd-redirect";
        let target = format!("../{WORKTREE_FILE}");
        let command = format!("cd {SCRATCH} && ls > {target}");
        let refused = refusal_in_worktree(name, &command);
        assert_eq!(
            refused,
            Some(named(MSG_WRITES_INTO, &[(fill::FILE, target.into())]))
        );
    }

    #[test]
    fn sed_in_place_on_a_worktrees_own_scratch_file_after_cd_into_it_passes() {
        let command = format!("{SED_IN_PLACE} {WORKTREE_SCRATCH_FILE}");
        let refused = refusal_in_worktree("shell-command-cd-scratch-sed", &command);
        assert_eq!(refused, None);
    }

    #[test]
    fn a_redirect_into_a_worktrees_own_scratch_after_cd_into_it_passes() {
        let command = format!("ls > {WORKTREE_SCRATCH_FILE}");
        let refused = refusal_in_worktree("shell-command-cd-scratch-redirect", &command);
        assert_eq!(refused, None);
    }

    #[test]
    fn a_followed_build_a_piped_check_a_write_into_the_repository_and_an_inline_writer_are_refused()
    {
        let top = repository();
        let worktree = test_worktree(TEST_WORKTREE);
        let worktree_file = worktree.join(WORKTREE_FILE);
        let sed_on_a_worktrees_file = format!("{SED_IN_PLACE} {}", worktree_file.display());
        let passed: Vec<&str> = [
            FOLLOWED_BUILD,
            FOLLOWED_CLIPPY_ON_A_PATH,
            FOLLOWED_CHECK_SCRIPT,
            PIPED_CHECK,
            REDIRECT_INTO_REPOSITORY,
            SED_ON_A_REPOSITORY_FILE,
            &sed_on_a_worktrees_file,
            INLINE_WRITER,
        ]
        .into_iter()
        .filter(|command| refusal(command, &top).is_none())
        .collect();
        std::fs::remove_dir_all(&worktree).expect("the worktree's folder is removed");
        assert!(passed.is_empty(), "passed: {passed:?}");
    }

    #[test]
    fn a_quoted_arrow_a_build_alone_after_or_piped_and_an_edit_of_a_scratch_file_pass() {
        let top = repository();
        for command in [
            QUOTED_ARROW,
            BUILD_ALONE,
            PIPED_BUILD,
            BUILD_AFTER_A_MOVE,
            SED_ON_A_SCRATCH_FILE,
            WRITE_INTO_A_WORKTREES_SCRATCH,
            SAVED_SCRIPT,
            CHECK_SCRIPT_READ,
            READ_BESIDE_A_SEARCH,
        ] {
            assert_eq!(refusal(command, &top), None, "{command}");
        }
    }

    /// Why the hook refuses a command run from the top folder.
    fn refusal_at_top(command: &str) -> Option<String> {
        refusal(command, &repository())
    }

    /// Why the hook refuses cargo fmt chained to another command by a separator.
    fn chained_format_refusal(separator: &str) -> Option<String> {
        refusal_at_top(&format!("cargo fmt {separator} git status"))
    }

    /// The refusal of cargo fmt followed by another command.
    fn followed_format() -> Option<String> {
        let format = "cargo fmt";
        Some(named(MSG_FOLLOWED, &[(fill::NAME, format.into())]))
    }

    #[test]
    fn a_format_chained_by_a_semicolon_is_refused() {
        let separator = ";";
        assert_eq!(chained_format_refusal(separator), followed_format());
    }

    #[test]
    fn a_format_chained_by_and_is_refused() {
        let separator = "&&";
        assert_eq!(chained_format_refusal(separator), followed_format());
    }

    #[test]
    fn a_format_chained_by_or_is_refused() {
        let separator = "||";
        assert_eq!(chained_format_refusal(separator), followed_format());
    }

    /// The text of a refusal naming the file written.
    fn printed_into_refusal(file: &str) -> Option<String> {
        Some(named(MSG_PRINTED_INTO, &[(fill::FILE, file.into())]))
    }

    #[test]
    fn git_add_is_refused() {
        let command = "git add src/lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_add_after_the_folder_option_is_refused() {
        let command = "git -C scratch/worktrees/lane add src/lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_add_with_its_intent_option_is_refused() {
        let command = "git add -N src/lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_add_after_a_variable_set_for_it_is_refused() {
        let command = "GIT_INDEX_FILE=scratch/index git add src/lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_add_after_another_command_is_refused() {
        let command = "cd src && git add lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_add_on_the_line_after_another_command_is_refused() {
        let command = "cd src\ngit add lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_add_on_a_line_after_a_heredoc_is_refused() {
        let command = "cat <<'EOF'\ntext\nEOF\ngit add src/lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_add_in_a_heredocs_body_passes() {
        let command = "cat <<'EOF'\ngit add src/lib.rs\nEOF";
        assert_eq!(refusal_at_top(command), None);
    }

    #[test]
    fn git_add_in_a_here_string_on_a_line_before_it_is_refused() {
        let command = "cat <<< text\ngit add src/lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_ADD.to_string()));
    }

    /// Leave the folder a rebase stopped mid-way leaves, where git keeps it for the repository or worktree a folder is.
    fn stop_a_rebase_in(folder: &Path) {
        let stopped = run_git(folder, &["rev-parse", "--git-path", REBASE_FOLDERS[0]]);
        std::fs::create_dir_all(resolved(&stopped, folder)).expect("the rebase's folder is made");
    }

    #[test]
    fn git_add_in_a_worktree_whose_rebase_stands_stopped_passes() {
        let folder = test_repository("shell-command-worktree-rebase-add");
        commit_once(&folder);
        let worktree = folder.join(WORKTREES).join(TEST_WORKTREE);
        let worktree_path = worktree.display().to_string();
        let add_worktree = ["worktree", "add", "-q", "-b", TEST_WORKTREE, &worktree_path];
        run_git(&folder, &add_worktree);
        stop_a_rebase_in(&worktree);
        let by_its_folder_option = refusal_at_top(&format!("git -C {worktree_path} add f"));
        let after_cd = refusal_at_top(&format!("cd {worktree_path} && git add f"));
        let in_the_repository = refusal("git add f", &folder);
        std::fs::remove_dir_all(&folder).expect("the repository is removed");
        assert_eq!(by_its_folder_option, None);
        assert_eq!(after_cd, None);
        assert_eq!(in_the_repository, Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_add_while_a_rebase_stands_stopped_passes() {
        let folder = test_repository("shell-command-rebase-add");
        stop_a_rebase_in(&folder);
        let in_the_folder = refusal("git add src/lib.rs", &folder);
        let by_its_folder_option = refusal_at_top(&format!("git -C {} add f", folder.display()));
        std::fs::remove_dir_all(&folder).expect("the repository is removed");
        assert_eq!(in_the_folder, None);
        assert_eq!(by_its_folder_option, None);
    }

    #[test]
    fn git_add_in_a_repository_with_no_rebase_stopped_is_refused() {
        let folder = test_repository("shell-command-no-rebase-add");
        let refused = refusal("git add src/lib.rs", &folder);
        std::fs::remove_dir_all(&folder).expect("the repository is removed");
        assert_eq!(refused, Some(MSG_GIT_ADD.to_string()));
    }

    #[test]
    fn git_rm_and_git_reset_while_a_rebase_stands_stopped_are_refused() {
        let folder = test_repository("shell-command-rebase-rm");
        stop_a_rebase_in(&folder);
        let removed = refusal("git rm src/lib.rs", &folder);
        let reset = refusal("git reset src/lib.rs", &folder);
        std::fs::remove_dir_all(&folder).expect("the repository is removed");
        assert_eq!(removed, Some(MSG_GIT_RM.to_string()));
        assert_eq!(reset, Some(MSG_GIT_RESET.to_string()));
    }

    #[test]
    fn git_rm_is_refused() {
        let command = "git rm src/lib.rs";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_RM.to_string()));
    }

    #[test]
    fn git_reset_is_refused() {
        let command = "git reset --hard";
        assert_eq!(refusal_at_top(command), Some(MSG_GIT_RESET.to_string()));
    }

    #[test]
    fn python3_with_an_inline_script_is_refused() {
        let command = "python3 -c \"print(1)\"";
        assert_eq!(refusal_at_top(command), Some(MSG_PYTHON_INLINE.to_string()));
    }

    #[test]
    fn python3_with_an_option_before_its_inline_script_is_refused() {
        let command = "python3 -I -c \"print(1)\"";
        assert_eq!(refusal_at_top(command), Some(MSG_PYTHON_INLINE.to_string()));
    }

    /// The refusal of an interpreter, by the program typed, run on a script not saved in `scratch/scripts/`.
    fn unsaved_script_refusal(program: &str) -> Option<String> {
        Some(named(MSG_UNSAVED_SCRIPT, &[(fill::NAME, program.into())]))
    }

    #[test]
    fn python3_fed_its_script_by_a_heredoc_is_refused() {
        for command in [
            "python3 - <<'EOF'\nprint(1)\nEOF",
            "python3 <<EOF\nprint(1)\nEOF",
            "cd src && python3 -I - <<'EOF'\nprint(1)\nEOF",
        ] {
            let refused = unsaved_script_refusal(PYTHON3);
            assert_eq!(refusal_at_top(command), refused, "{command}");
        }
    }

    #[test]
    fn python3_fed_its_script_by_a_pipe_or_standard_input_is_refused() {
        for command in [
            "cat scratch/scripts/rename.py | python3",
            "python3 /dev/stdin < scratch/scripts/rename.py",
            "python3 < scratch/scripts/rename.py",
        ] {
            let refused = unsaved_script_refusal(PYTHON3);
            assert_eq!(refusal_at_top(command), refused, "{command}");
        }
    }

    #[test]
    fn python3_running_a_script_outside_scratch_scripts_is_refused() {
        for command in [
            "python3 src/rename.py",
            "python3 scratch/rename.py",
            "python3 scratch/scripts/../rename.py",
            "python3 /private/tmp/claude/rename.py",
            "python3 -m rename",
        ] {
            let refused = unsaved_script_refusal(PYTHON3);
            assert_eq!(refusal_at_top(command), refused, "{command}");
        }
    }

    #[test]
    fn every_interpreter_fed_an_unsaved_script_is_refused() {
        for program in INTERPRETERS {
            let command = format!("{program} - <<'EOF'\nprint 1\nEOF");
            let refused = unsaved_script_refusal(program);
            assert_eq!(refusal_at_top(&command), refused, "{command}");
        }
    }

    #[test]
    fn a_script_saved_in_scratch_scripts_or_a_worktrees_scratch_scripts_passes() {
        for command in [
            "python3 scratch/scripts/rename.py --apply",
            "python3 -W ignore scratch/scripts/rename.py",
            "cd src && python3 ../scratch/scripts/rename.py",
            "python3 scratch/worktrees/lane/scratch/scripts/rename.py",
            "perl scratch/scripts/rename.pl",
        ] {
            assert_eq!(refusal_at_top(command), None, "{command}");
        }
    }

    #[test]
    fn an_interpreter_asked_only_what_it_is_or_handed_a_reading_inline_script_passes() {
        for command in [
            "python3 --version",
            "python3 -V",
            "perl --version",
            "perl -ne 'print if /x/' README.md",
        ] {
            assert_eq!(refusal_at_top(command), None, "{command}");
        }
    }

    #[test]
    fn pgrep_is_refused() {
        let command = "pgrep -f nextest";
        assert_eq!(refusal_at_top(command), Some(MSG_PGREP.to_string()));
    }

    #[test]
    fn a_word_of_the_table_after_another_subcommand_passes() {
        let command = "git log --oneline --grep add";
        assert_eq!(refusal_at_top(command), None);
    }

    #[test]
    fn python3_running_a_script_given_the_inline_option_passes() {
        let command = "python3 scratch/scripts/rename.py -c";
        assert_eq!(refusal_at_top(command), None);
    }

    #[test]
    fn echo_into_a_scratch_file_is_refused() {
        let file = "scratch/notes.txt";
        let command = format!("echo text > {file}");
        assert_eq!(refusal_at_top(&command), printed_into_refusal(file));
    }

    #[test]
    fn printf_added_to_a_scratch_file_is_refused() {
        let file = "scratch/notes.txt";
        let command = format!("FORMAT=x printf '%s' text >> {file}");
        assert_eq!(refusal_at_top(&command), printed_into_refusal(file));
    }

    #[test]
    fn a_heredoc_whose_first_line_writes_a_file_is_refused() {
        let file = "scratch/notes.txt";
        let command = format!("cat <<'EOF' > {file}\ntext\nEOF");
        assert_eq!(refusal_at_top(&command), printed_into_refusal(file));
    }

    #[test]
    fn a_heredoc_on_a_later_line_that_writes_a_file_is_refused() {
        let file = "scratch/notes.txt";
        let command = format!("cd src\ncat <<'EOF' > {file}\ntext\nEOF");
        assert_eq!(refusal_at_top(&command), printed_into_refusal(file));
    }

    #[test]
    fn echo_on_the_line_before_another_command_writes_into_its_file_alone() {
        let file = "scratch/notes.txt";
        let command = format!("echo text > {file}\nls");
        assert_eq!(refusal_at_top(&command), printed_into_refusal(file));
    }

    #[test]
    fn echo_to_the_null_device_or_a_descriptor_passes() {
        for command in [
            "echo text > /dev/null",
            "echo text &> /dev/null",
            "echo text >&2",
            "echo text 2>&1",
            "echo text 2>&-",
        ] {
            assert_eq!(refusal_at_top(command), None, "{command}");
        }
    }

    #[test]
    fn a_redirect_in_any_form_writes_into_its_file() {
        let file = "scratch/notes.txt";
        for redirect in ["1>", "2>", "1>>", "&>", "&>>", ">&", ">& ", ">|"] {
            let command = format!("echo text {redirect}{file}");
            assert_eq!(
                refusal_at_top(&command),
                printed_into_refusal(file),
                "{command}"
            );
        }
    }

    #[test]
    fn the_commit_script_with_its_message_in_a_heredoc_passes() {
        let command =
            "development/scripts/commit.sh src/lib.rs <<'MESSAGE'\nThe code.\n\ngit add\nMESSAGE";
        assert_eq!(refusal_at_top(command), None);
    }

    #[test]
    fn a_commit_in_any_other_form_is_refused() {
        for command in [
            "cd src && development/scripts/commit.sh lib.rs <<'M'\nText.\nM",
            "development/scripts/commit.sh src/lib.rs <<'M'\nText.\nM\ngit log",
            "development/scripts/commit.sh src/lib.rs <<'M' && git log\nText.\nM",
            "development/scripts/commit.sh src/lib.rs < scratch/message.txt",
            "development/scripts/commit.sh $(git diff --name-only) <<'M'\nText.\nM",
            "development/scripts/commit.sh \"$files\" <<'M'\nText.\nM",
            "development/scripts/commit.sh src/*.rs <<'M'\nText.\nM",
            "sh development/scripts/commit.sh src/lib.rs <<'M'\nText.\nM",
            "FILE=src/lib.rs development/scripts/commit.sh src/lib.rs <<'M'\nText.\nM",
            "git commit -m text -- src/lib.rs",
        ] {
            let refused = Some(MSG_COMMIT_FORM.to_string());
            assert_eq!(refusal_at_top(command), refused, "{command}");
        }
    }

    /// The full path of the commit script below a folder of the repository's scratch folder's worktrees, as a call
    /// from anywhere types it.
    fn worktree_commit_script(below_worktrees: &Path) -> String {
        let worktrees = repository().join(SCRATCH).join(WORKTREES);
        let script = worktrees.join(below_worktrees).join(COMMIT_SCRIPT_PATH);
        script.display().to_string()
    }

    /// A commit of one file by a call that starts with a script's path.
    fn commit_by(script: &str) -> String {
        format!("{script} src/lib.rs <<'M'\nText.\nM")
    }

    #[test]
    fn a_worktrees_own_commit_script_called_by_its_full_path_passes() {
        let [lane, ..] = LANES;
        let script = worktree_commit_script(Path::new(lane));
        for command in [
            format!("{script} src/lib.rs <<'MESSAGE'\nThe code.\n\ngit add\nMESSAGE"),
            format!("{script} src/a.rs 'docs/A B.md' <<'M'\nIt says $x; a * b.\nM\n"),
        ] {
            assert_eq!(refusal(&command, Path::new("/")), None, "{command}");
            assert_eq!(refusal_at_top(&command), None, "{command}");
        }
    }

    #[test]
    fn a_call_by_full_path_in_any_other_form_or_of_any_other_commit_script_is_refused() {
        let [lane, other, ..] = LANES;
        let script = worktree_commit_script(Path::new(lane));
        let main_checkouts = repository().join(COMMIT_SCRIPT_PATH);
        let outside = Path::new(TEST_OUTSIDE).join(COMMIT_SCRIPT_PATH);
        let above_worktrees = Path::new(Component::ParentDir.as_os_str());
        let climbing = Path::new(lane).join(above_worktrees).join(other);
        let inside_a_worktree = Path::new(lane).join(PROGRAM_SOURCE);
        for command in [
            format!("{script} src/lib.rs <<'M'\nText.\nM\ngit log"),
            format!("{script} src/lib.rs <<'M' && git log\nText.\nM"),
            format!("{script} src/lib.rs < scratch/message.txt"),
            format!("{script} $(git diff --name-only) <<'M'\nText.\nM"),
            format!("{script} src/*.rs <<'M'\nText.\nM"),
            format!("sh {script} src/lib.rs <<'M'\nText.\nM"),
            commit_by(&main_checkouts.display().to_string()),
            commit_by(&outside.display().to_string()),
            commit_by(&worktree_commit_script(above_worktrees)),
            commit_by(&worktree_commit_script(&climbing)),
            commit_by(&worktree_commit_script(&inside_a_worktree)),
        ] {
            let refused = Some(MSG_COMMIT_FORM.to_string());
            assert_eq!(refusal_at_top(&command), refused, "{command}");
        }
    }

    #[test]
    fn a_git_commit_of_rule_files_alone_with_its_message_in_a_heredoc_passes() {
        for command in [
            "git commit -F - -- CLAUDE.md <<'MESSAGE'\nThe rule.\n\ngit add\nMESSAGE",
            "git commit -F - -- CLAUDE.md .claude/core/CODE.md <<'M'\nText.\nM",
            "git commit -F - -- .claude/settings.json <<'M'\nText.\nM",
        ] {
            assert_eq!(refusal_at_top(command), None, "{command}");
        }
    }

    #[test]
    fn a_git_commit_of_any_file_but_a_rule_file_or_in_any_other_form_is_refused() {
        for command in [
            "git commit -F - -- src/lib.rs <<'M'\nText.\nM",
            "git commit -F - -- CLAUDE.md src/lib.rs <<'M'\nText.\nM",
            "git commit -F - -- .claude/reference/COMMANDS.md <<'M'\nText.\nM",
            "git commit -F - -- .claude/reference/KEYMAP.md <<'M'\nText.\nM",
            "git commit -F - -- .claude/../src/lib.rs <<'M'\nText.\nM",
            "git commit -F - -- .claude/*.md <<'M'\nText.\nM",
            "git commit -F - -- $(git diff --name-only) <<'M'\nText.\nM",
            "git commit -F - -- <<'M'\nText.\nM",
            "git commit -F - -- CLAUDE.md <<'M' && git log\nText.\nM",
            "git commit -F - -- CLAUDE.md <<'M'\nText.\nM\ngit log",
            "git commit -F - -- CLAUDE.md < scratch/message.txt",
            "git commit -m text -- CLAUDE.md",
            "git commit -a -F - -- CLAUDE.md <<'M'\nText.\nM",
        ] {
            let refused = Some(MSG_COMMIT_FORM.to_string());
            assert_eq!(refusal_at_top(command), refused, "{command}");
        }
    }

    #[test]
    fn a_commit_of_several_files_or_a_read_of_the_script_passes() {
        for command in [
            "development/scripts/commit.sh src/a.rs 'docs/A B.md' <<'M'\nIt says $x; a * b.\nM\n",
            "cat development/scripts/commit.sh | head -5",
            "grep -n commit.sh CLAUDE.md; git log --grep commit",
        ] {
            assert_eq!(refusal_at_top(command), None, "{command}");
        }
    }

    #[test]
    fn a_quoted_heredoc_mark_beside_a_write_into_scratch_passes() {
        let command = "grep -n \"<<\" src/lib.rs > scratch/found.txt";
        assert_eq!(refusal_at_top(command), None);
    }
}
