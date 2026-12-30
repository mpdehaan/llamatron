// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds every command that a shell's text starts, with the folder each runs in: those typed, those of loops,
//! conditions, functions and substitutions, those that another program starts, and those of the scripts that it runs.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::allowed_programs::allowed_program;
use super::program_starts::ProgramStart;
use super::python_script::{imported_scripts, started_by_python, PythonStart};
use super::resolved;
use super::shell_text::{read_tokens, Operator, Redirect, ShellWord, Token, TokenKind, WordPart};
use crate::constants::shell_text::{
    BLOCK_START, CASE, CASE_END, CHANGE_FOLDER, CLOSING_WORDS, DO, FUNCTION, HOME, HOME_START, IN,
    LOOPS, OPENING_WORDS, PREVIOUS_FOLDER, SETTERS, TEST_END, TEST_START, UNREAD,
    VARIABLE_CHANGERS, WORKING_FOLDER,
};
use crate::text::{MSG_NOT_WRITTEN_OUT, MSG_SCRIPT_NOT_READ};

/// The script that a command is in, and its line there.
#[derive(Clone)]
struct ScriptLine {
    script: PathBuf,
    line: usize,
}

impl ScriptLine {
    /// A refusal, after the place of what it refuses.
    fn placed(&self, refusal: &str) -> String {
        format!("{}:{}: {refusal}", self.script.display(), self.line)
    }
}

#[derive(Clone)]
pub(crate) struct ShellCommand {
    /// The program and its arguments, `UNREAD` in the place of what only the running shell can work out.
    pub(super) words: Vec<String>,
    /// The variables set for this command alone, each as `NAME=VALUE`.
    pub(super) assignments: Vec<String>,
    pub(super) folder: PathBuf,
    pub(super) writes_into: Vec<String>,
    pub(super) heredocs: usize,
    pub(super) redirects: usize,
    /// Whether every word is typed out, with no variable and no substitution.
    pub(super) is_typed_out: bool,
    /// The number of the group of commands that this one is in: the line typed is 0, and each substitution, script and
    /// line handed to a shell has the next.
    pub(super) group: usize,
    /// None for a command that was typed.
    source: Option<ScriptLine>,
}

impl ShellCommand {
    pub(super) fn program(&self) -> &str {
        self.words.first().map_or("", String::as_str)
    }

    pub(super) fn arguments(&self) -> &[String] {
        self.words.get(1..).unwrap_or_default()
    }

    pub(super) fn is_typed(&self) -> bool {
        self.source.is_none()
    }

    /// A refusal of this command, after its place where it is in a script.
    pub(super) fn placed(&self, refusal: String) -> String {
        match &self.source {
            Some(source) => source.placed(&refusal),
            None => refusal,
        }
    }

    /// The command that this one starts, in the same place.
    fn starting(&self, words: Vec<String>) -> ShellCommand {
        ShellCommand {
            words,
            writes_into: Vec::new(),
            heredocs: 0,
            redirects: 0,
            ..self.clone()
        }
    }
}

/// An operator of a group of commands, and how many commands were found before it.
pub(super) struct PlacedOperator {
    pub(super) operator: Operator,
    pub(super) group: usize,
    pub(super) commands_before: usize,
}

#[derive(Default)]
pub(super) struct StartedCommands {
    pub(super) commands: Vec<ShellCommand>,
    pub(super) operators: Vec<PlacedOperator>,
    pub(super) functions: BTreeSet<String>,
    /// Why a script that is run cannot be judged.
    pub(super) unread: Vec<String>,
    scripts: Vec<PathBuf>,
    groups: usize,
}

impl StartedCommands {
    pub(super) fn from_text(text: &str, folder: &Path) -> StartedCommands {
        let mut started = StartedCommands::default();
        let mut reader = GroupReader::new(&mut started, Scope::new(folder), None);
        reader.read(&read_tokens(text));
        started
    }

    pub(super) fn typed(&self) -> impl Iterator<Item = &ShellCommand> {
        self.commands.iter().filter(|command| command.is_typed())
    }
}

/// What a group of commands knows: its folder, and each variable set to a value that can be read.
#[derive(Clone)]
struct Scope {
    folder: PathBuf,
    previous_folder: PathBuf,
    variables: BTreeMap<String, String>,
}

impl Scope {
    fn new(folder: &Path) -> Scope {
        Scope {
            folder: folder.to_path_buf(),
            previous_folder: folder.to_path_buf(),
            variables: BTreeMap::new(),
        }
    }

    fn value(&self, variable: &str) -> Option<String> {
        match variable {
            WORKING_FOLDER => Some(self.folder.display().to_string()),
            HOME => std::env::var(HOME).ok(),
            _ => self.variables.get(variable).cloned(),
        }
    }

    fn set(&mut self, variable: &str, value: &str) {
        if value.contains(UNREAD) {
            self.variables.remove(variable);
        } else {
            self.variables.insert(variable.into(), value.into());
        }
    }

    fn set_each(&mut self, assignments: &[String]) {
        let pairs = assignments.iter().filter_map(|word| word.split_once('='));
        for (variable, value) in pairs {
            self.set(variable, value);
        }
    }

    fn change_folder(&mut self, arguments: &[String]) {
        let given = arguments.first().map_or(HOME_START, String::as_str);
        let folder = if given == PREVIOUS_FOLDER {
            self.previous_folder.clone()
        } else {
            resolved(given, &self.folder)
        };
        self.previous_folder = std::mem::replace(&mut self.folder, folder);
    }

    /// Do to the folder and the variables what a command does to them.
    fn run(&mut self, command: &ShellCommand) {
        let (program, arguments) = (command.program(), command.arguments());
        if program.is_empty() {
            self.set_each(&command.assignments);
        } else if program == CHANGE_FOLDER {
            self.change_folder(arguments);
        } else if SETTERS.contains(&program) {
            self.set_each(arguments);
        } else if VARIABLE_CHANGERS.contains(&program) {
            for variable in arguments {
                self.variables.remove(variable);
            }
        }
    }
}

/// What the next word is in the shell's own forms.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NextWord {
    Command,
    FunctionName,
    LoopVariable,
    LoopValues,
    CaseValue,
    CasePattern,
    Test,
}

struct GroupReader<'started> {
    started: &'started mut StartedCommands,
    scope: Scope,
    outer_scopes: Vec<Scope>,
    script: Option<PathBuf>,
    /// How many lines of the script are before the text being read.
    lines_before: usize,
    group: usize,
    next: NextWord,
    words: Vec<ShellWord>,
    redirects: Vec<Redirect>,
    line: usize,
}

impl<'started> GroupReader<'started> {
    fn new(
        started: &'started mut StartedCommands,
        scope: Scope,
        script: Option<PathBuf>,
    ) -> GroupReader<'started> {
        let group = started.groups;
        started.groups += 1;
        GroupReader {
            started,
            scope,
            outer_scopes: Vec::new(),
            script,
            lines_before: 0,
            group,
            next: NextWord::Command,
            words: Vec::new(),
            redirects: Vec::new(),
            line: 0,
        }
    }

    fn read(&mut self, tokens: &[Token]) {
        for token in tokens {
            if self.words.is_empty() {
                self.line = self.lines_before + token.line;
            }
            match &token.kind {
                TokenKind::Word(word) => self.read_word(word),
                TokenKind::Redirect(redirect) => self.redirects.push(redirect.clone()),
                TokenKind::Operator(operator) => self.read_operator(*operator),
            }
        }
        self.end_command();
    }

    /// Read a group in a scope of its own, such as that of a substitution.
    fn read_apart(&mut self, tokens: &[Token], lines_before: usize) {
        let script = self.script.clone();
        let mut reader = GroupReader::new(self.started, self.scope.clone(), script);
        reader.lines_before = lines_before;
        reader.read(tokens);
    }

    /// Read a line that is handed to a shell.
    fn read_line(&mut self, line: &str) {
        self.read_apart(&read_tokens(line), self.line.saturating_sub(1));
    }

    fn read_word(&mut self, word: &ShellWord) {
        let text = word.plain_text().unwrap_or_default();
        match self.next {
            NextWord::Command if self.words.is_empty() => self.read_first_word(word, text),
            NextWord::Command => self.words.push(word.clone()),
            NextWord::FunctionName => {
                self.started.functions.insert(text.to_string());
                self.next = NextWord::Command;
            }
            NextWord::LoopVariable => {
                self.scope.variables.remove(text);
                self.next = NextWord::LoopValues;
            }
            NextWord::LoopValues if [DO, BLOCK_START].contains(&text) => {
                self.next = NextWord::Command;
            }
            NextWord::CaseValue if text == IN => self.next = NextWord::CasePattern,
            NextWord::CasePattern if text == CASE_END => self.next = NextWord::Command,
            NextWord::Test if text == TEST_END => self.next = NextWord::Command,
            NextWord::LoopValues | NextWord::CaseValue | NextWord::CasePattern | NextWord::Test => {
                self.values(word);
            }
        }
    }

    fn read_first_word(&mut self, word: &ShellWord, text: &str) {
        self.next = match text {
            FUNCTION => NextWord::FunctionName,
            CASE => NextWord::CaseValue,
            TEST_START => NextWord::Test,
            CASE_END => NextWord::Command,
            _ if LOOPS.contains(&text) => NextWord::LoopVariable,
            _ if OPENING_WORDS.contains(&text) || CLOSING_WORDS.contains(&text) => {
                NextWord::Command
            }
            _ => {
                self.words.push(word.clone());
                NextWord::Command
            }
        };
    }

    fn read_operator(&mut self, operator: Operator) {
        match (self.next, operator) {
            (NextWord::Command, Operator::Open) => self.open_group(),
            (NextWord::Command, Operator::Close) => {
                self.end_command();
                self.scope = self.outer_scopes.pop().unwrap_or(self.scope.clone());
            }
            (NextWord::Command, Operator::CaseEnd) => {
                self.end_command();
                self.next = NextWord::CasePattern;
            }
            (NextWord::Command, _) => {
                self.end_command();
                self.started.operators.push(PlacedOperator {
                    operator,
                    group: self.group,
                    commands_before: self.started.commands.len(),
                });
            }
            (NextWord::CasePattern, Operator::PatternEnd | Operator::Close)
            | (NextWord::LoopValues, Operator::Next | Operator::NewLine | Operator::Close) => {
                self.next = NextWord::Command;
            }
            _ => {}
        }
    }

    /// Open a group of commands, or the `()` after the name of a function that is defined there.
    fn open_group(&mut self) {
        let is_name = self.words.len() == 1 && self.redirects.is_empty();
        if is_name {
            let name = self.words.pop().unwrap_or_default();
            let name = name.plain_text().unwrap_or_default();
            self.started.functions.insert(name.to_string());
        }
        self.end_command();
        self.outer_scopes.push(self.scope.clone());
    }

    fn end_command(&mut self) {
        let command = self.take_command();
        self.scope.run(&command);
        if !(command.words.is_empty() && command.writes_into.is_empty()) {
            self.start(&command);
        }
    }

    /// The command that the words and the redirects read so far make.
    fn take_command(&mut self) -> ShellCommand {
        let mut assigned = std::mem::take(&mut self.words);
        let redirects = std::mem::take(&mut self.redirects);
        let words = assigned.split_off(assigned.iter().take_while(|word| is_setting(word)).count());
        let is_heredoc = |redirect: &&Redirect| matches!(redirect, Redirect::Heredoc(_));
        ShellCommand {
            is_typed_out: words.iter().all(is_typed_out),
            heredocs: redirects.iter().filter(is_heredoc).count(),
            redirects: redirects.len(),
            assignments: self.values_of_each(&assigned),
            words: self.values_of_each(&words),
            writes_into: self.written_files(&redirects),
            folder: self.scope.folder.clone(),
            group: self.group,
            source: self.script_line(),
        }
    }

    fn script_line(&self) -> Option<ScriptLine> {
        let script = self.script.clone()?;
        let line = self.line;
        Some(ScriptLine { script, line })
    }

    /// The files that redirects write into; the commands of the texts that they read are read too.
    fn written_files(&mut self, redirects: &[Redirect]) -> Vec<String> {
        let mut files = Vec::new();
        for redirect in redirects {
            match redirect {
                Redirect::Into(target) => files.extend(self.values(target)),
                Redirect::From(word) | Redirect::Heredoc(word) => {
                    self.values(word);
                }
            }
        }
        files
    }

    fn values_of_each(&mut self, words: &[ShellWord]) -> Vec<String> {
        words.iter().flat_map(|word| self.values(word)).collect()
    }

    /// The words that the shell makes of a word: several where a variable outside quotes has several.
    fn values(&mut self, word: &ShellWord) -> Vec<String> {
        let mut text = String::new();
        for part in &word.parts {
            match part {
                WordPart::Text(written) => text.push_str(written),
                WordPart::Variable(name) => {
                    let value = self.scope.value(name);
                    text.push_str(&value.unwrap_or(UNREAD.into()));
                }
                WordPart::Commands(tokens) => {
                    self.read_apart(tokens, self.lines_before);
                    text.push(UNREAD);
                }
                WordPart::Unread => text.push(UNREAD),
            }
        }
        let is_variable = |part: &WordPart| matches!(part, WordPart::Variable(_));
        let is_split = !(word.is_quoted || is_setting(word)) && word.parts.iter().any(is_variable);
        if is_split {
            text.split_whitespace().map(str::to_string).collect()
        } else {
            vec![text]
        }
    }

    /// Store a command, and after it every command that it starts.
    fn start(&mut self, command: &ShellCommand) {
        let row = allowed_program(command);
        let starts = row.map(|row| row.starts(command.arguments()));
        self.started.commands.push(command.clone());
        for start in starts.unwrap_or_default() {
            match start {
                ProgramStart::Words(words) => self.start(&command.starting(words)),
                ProgramStart::Line(line) => self.read_line(&line),
                ProgramStart::ShellScript(script) => self.read_script(&script, read_shell_script),
                ProgramStart::PythonScript(script) => self.read_script(&script, read_python_script),
            }
        }
    }

    /// Read a script, once.
    fn read_script(&mut self, script: &str, read: ScriptReading) {
        let path = resolved(script, &self.scope.folder);
        if self.started.scripts.contains(&path) {
            return;
        }
        self.started.scripts.push(path.clone());
        let text = path.is_file().then(|| std::fs::read_to_string(&path).ok());
        if let Some(text) = text.flatten() {
            let scope = Scope::new(&self.scope.folder);
            let mut reader = GroupReader::new(self.started, scope, Some(path));
            read(&mut reader, &text);
        } else {
            let refusal = named(MSG_SCRIPT_NOT_READ, &[(fill::PATH, script.into())]);
            self.started.unread.push(refusal);
        }
    }

    fn start_from_python(&mut self, line: usize, start: PythonStart) {
        self.line = line;
        match start {
            PythonStart::Words(words) => self.start(&ShellCommand {
                words,
                assignments: Vec::new(),
                folder: self.scope.folder.clone(),
                writes_into: Vec::new(),
                heredocs: 0,
                redirects: 0,
                is_typed_out: false,
                group: self.group,
                source: self.script_line(),
            }),
            PythonStart::Line(text) => self.read_line(&text),
            PythonStart::Unread => {
                let place = self.script_line();
                let refusal = place.map(|place| place.placed(MSG_NOT_WRITTEN_OUT));
                self.started.unread.extend(refusal);
            }
        }
    }
}

type ScriptReading = fn(&mut GroupReader<'_>, &str);

fn read_shell_script(reader: &mut GroupReader<'_>, text: &str) {
    reader.read(&read_tokens(text));
}

/// Read what a Python script starts, and the scripts beside it that it imports.
fn read_python_script(reader: &mut GroupReader<'_>, text: &str) {
    let script = reader.script.clone().unwrap_or_default();
    for (line, start) in started_by_python(text) {
        reader.start_from_python(line, start);
    }
    for imported in imported_scripts(text, &script) {
        reader.read_script(&imported.to_string_lossy(), read_python_script);
    }
}

fn is_typed_out(word: &ShellWord) -> bool {
    word.parts
        .iter()
        .all(|part| matches!(part, WordPart::Text(_)))
}

/// Whether a word before a command sets a variable.
fn is_setting(word: &ShellWord) -> bool {
    matches!(word.parts.first(), Some(WordPart::Text(text)) if is_assignment(text))
}

/// Whether a text sets a variable, such as `NAME=value` or `NAMES[1]=value`.
pub(super) fn is_assignment(text: &str) -> bool {
    let Some((name, _)) = text.split_once('=') else {
        return false;
    };
    let name = name.trim_end_matches('+');
    let is_letter =
        |character: char| character.is_ascii_alphanumeric() || "_[]".contains(character);
    name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(is_letter)
}
