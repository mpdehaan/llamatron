// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check that each crate of the program uses only the crates its line in `.claude/core/CODE.md` ("Crates") names:
//! one table of the crates each crate may use, held to the crates each crate's manifest uses and to each crate's line,
//! so that a change to the table, a manifest or a line shows.
//!
//! A line names what its crate uses in a sentence that starts `Uses` or `Use`, or in one that says it `also uses`; its
//! parts are split at `;`, and a part that starts with one of the line's crates followed by `also` names what that
//! crate alone uses. `below` in a part adds every crate the named crates may use. A line with no such sentence lets
//! its crate use any. Only a crate's dependencies are read, its development dependencies left out.
//!
//! Run with no arguments, it reads `src/Cargo.toml`'s members and `.claude/core/CODE.md`; with a workspace's folder and
//! a rules file named, those. It prints each difference, and fails where it prints any.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use toml_edit::{DocumentMut, Item};

use crate::rust_names::{
    AUDIO_THREAD, BACKEND, BELOW, CORE, DEPENDENCIES, DOCUMENT, DRAWING, ENGINE, EXPORTERS,
    IMPORTERS, MANIFEST, MATH, MEMBERS, MIDI, MODEL, MUSIC_THEORY, NAME, PACKAGE, PATH, PLAYBACK,
    PLUGIN_HOST, SESSION, SONG_WRITING, SRC, STRINGS, SYNTHESIS, TARGET, TESTS, TEST_PLUGINS, UX,
    UX_TAURI, WORKSPACE,
};
use crate::{FAILED, REPORTED, UNREADABLE};

/// What a crate may use: the crates named, or any.
#[derive(Clone, Copy)]
enum Uses {
    Crates(&'static [&'static str]),
    Any,
}

/// The crates each crate may use, every crate below a named one written out, as its line in CODE.md says.
const CRATES: [(&str, Uses); 22] = [
    (MATH, Uses::Crates(&[])),
    (STRINGS, Uses::Crates(&[MATH])),
    (MIDI, Uses::Crates(&[])),
    (MUSIC_THEORY, Uses::Crates(&[MATH])),
    (CORE, Uses::Crates(&[MATH, STRINGS])),
    (
        SYNTHESIS,
        Uses::Crates(&[CORE, MATH, MIDI, MUSIC_THEORY, STRINGS]),
    ),
    (
        MODEL,
        Uses::Crates(&[CORE, SYNTHESIS, MUSIC_THEORY, MIDI, MATH, STRINGS]),
    ),
    (
        ENGINE,
        Uses::Crates(&[MODEL, CORE, SYNTHESIS, MUSIC_THEORY, MIDI, MATH, STRINGS]),
    ),
    (
        IMPORTERS,
        Uses::Crates(&[
            ENGINE,
            MODEL,
            CORE,
            SYNTHESIS,
            MUSIC_THEORY,
            MIDI,
            MATH,
            STRINGS,
        ]),
    ),
    (
        EXPORTERS,
        Uses::Crates(&[
            ENGINE,
            MODEL,
            CORE,
            SYNTHESIS,
            MUSIC_THEORY,
            MIDI,
            MATH,
            STRINGS,
            PLAYBACK,
            DOCUMENT,
        ]),
    ),
    (
        SONG_WRITING,
        Uses::Crates(&[MODEL, CORE, SYNTHESIS, MUSIC_THEORY, MIDI, MATH, STRINGS]),
    ),
    (AUDIO_THREAD, Uses::Crates(&[])),
    (PLUGIN_HOST, Uses::Crates(&[MIDI, AUDIO_THREAD])),
    (
        BACKEND,
        Uses::Crates(&[
            SYNTHESIS,
            PLUGIN_HOST,
            AUDIO_THREAD,
            CORE,
            MATH,
            MIDI,
            MUSIC_THEORY,
            STRINGS,
        ]),
    ),
    (
        DRAWING,
        Uses::Crates(&[MODEL, SYNTHESIS, MUSIC_THEORY, CORE, MATH, STRINGS]),
    ),
    (
        DOCUMENT,
        Uses::Crates(&[MODEL, CORE, MATH, STRINGS, SONG_WRITING]),
    ),
    (
        PLAYBACK,
        Uses::Crates(&[
            DOCUMENT,
            ENGINE,
            BACKEND,
            PLUGIN_HOST,
            AUDIO_THREAD,
            MODEL,
            CORE,
            SYNTHESIS,
            MUSIC_THEORY,
            MIDI,
            MATH,
            STRINGS,
            SONG_WRITING,
        ]),
    ),
    (
        SESSION,
        Uses::Crates(&[
            DOCUMENT,
            PLAYBACK,
            EXPORTERS,
            IMPORTERS,
            SONG_WRITING,
            MODEL,
            CORE,
            STRINGS,
            MATH,
        ]),
    ),
    (
        UX,
        Uses::Crates(&[
            SESSION, DRAWING, MODEL, CORE, STRINGS, MATH, ENGINE, DOCUMENT, PLAYBACK, EXPORTERS,
        ]),
    ),
    (UX_TAURI, Uses::Crates(&[UX])),
    (TESTS, Uses::Any),
    (TEST_PLUGINS, Uses::Crates(&[])),
];

/// The rules file with the crates' lines, which the check reads by default with the workspace of `src/`.
const RULES: &str = ".claude/core/CODE.md";
/// How a member outside the workspace's folder starts; how the program's packages' names start, and the hyphen
/// between their words, which a crate's name writes as an underscore.
const OUTSIDE: &str = "..";
const PROGRAM_PREFIX: &str = "llamatron-";
const NAME_HYPHEN: char = '-';
const NAME_MARK: &str = "_";
/// How the rules file starts the crates' lines, each line, and how a line marks a name.
const CRATES_HEADING: &str = "**Crates**";
const LINE_START: &str = "- `";
const NAME_QUOTE: char = '`';
const SUBJECT_END: &str = "`:";
/// How a sentence ends, the words that start a sentence of what a crate uses or say it uses more, how a part of one
/// is marked, and the words for one crate's own and for every crate below.
const SENTENCE_END: &str = ". ";
const FULL_STOP: char = '.';
const USES_STARTS: [&str; 2] = ["Uses ", "Use "];
const ALSO_USES: &str = "also uses ";
const PART_MARK: char = ';';
const ALSO: &str = " also ";
/// Every second piece of a text split at its backquotes stands between two of them.
const QUOTED_PIECES: usize = 2;
/// What a report says.
const NO_ROW: &str = "has no row in the table of crates in development/checks/src/crate_lines.rs";
const NO_MEMBER: &str = "the table of crates in development/checks/src/crate_lines.rs names a crate the workspace does not hold:";
const NO_LINE: &str = "has no line in the crates' lines";
const NO_PACKAGE: &str = "no package name";
const LINE_ONLY: &str = "its line names crates the table of crates does not:";
const TABLE_ONLY: &str = "the table of crates names crates its line does not:";
const NOT_NAMED: &str = "uses a crate its line in .claude/core/CODE.md (\"Crates\") does not name:";
const LIST_JOIN: &str = ", ";

/// What a crate may use, by its name, from the table; none where the table has no row for it.
fn table_uses(name: &str) -> Option<Uses> {
    CRATES
        .iter()
        .find(|(crate_name, _)| *crate_name == name)
        .map(|(_, uses)| *uses)
}

/// Every crate a crate may use, and every crate those may use in turn, by the table.
fn below(names: &BTreeSet<String>) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut waiting: Vec<String> = names.iter().cloned().collect();
    while let Some(name) = waiting.pop() {
        if let Some(Uses::Crates(used)) = table_uses(&name) {
            for each in used.iter().filter(|each| found.insert(each.to_string())) {
                waiting.push(each.to_string());
            }
        }
    }
    found
}

/// The names a text writes between backquotes that are crates of the table, in order.
fn crate_names(text: &str) -> Vec<String> {
    text.split(NAME_QUOTE)
        .skip(1)
        .step_by(QUOTED_PIECES)
        .filter(|name| table_uses(name).is_some())
        .map(str::to_string)
        .collect()
}

/// The part of a sentence that says what a crate uses, none where it says nothing of it.
fn uses_clause(sentence: &str) -> Option<&str> {
    if USES_STARTS.iter().any(|start| sentence.starts_with(start)) {
        return Some(sentence);
    }
    sentence.find(ALSO_USES).map(|at| &sentence[at..])
}

/// What lines' crates use, each crate by its name with the crates its line names, none where no sentence says.
type LineUses = Vec<(String, Option<BTreeSet<String>>)>;

/// Add a part of a sentence of what the line's crates use to each crate it speaks of.
fn add_part(part: &str, subjects: &[String], uses: &mut LineUses) {
    let mut names = crate_names(part);
    let own = names
        .first()
        .filter(|first| subjects.contains(first) && part.contains(ALSO))
        .cloned();
    if own.is_some() {
        names.remove(0);
    }
    let mut named: BTreeSet<String> = names.into_iter().collect();
    if part.contains(BELOW) {
        named.extend(below(&named));
    }
    for (subject, used) in uses.iter_mut() {
        if own.as_ref().is_none_or(|own| own == subject) {
            used.get_or_insert_with(BTreeSet::new)
                .extend(named.iter().cloned());
        }
    }
}

/// A line of the crates' lines, read: its crates, before the first colon, and what each uses.
fn read_line(line: &str) -> Option<LineUses> {
    let rest = line.strip_prefix(LINE_START.trim_end_matches(NAME_QUOTE))?;
    let end = rest.find(SUBJECT_END)? + 1;
    let subjects = crate_names(&rest[..end]);
    let mut uses: LineUses = subjects
        .iter()
        .map(|subject| (subject.clone(), None))
        .collect();
    for sentence in rest[end..].split(SENTENCE_END) {
        let sentence = sentence.trim().trim_end_matches(FULL_STOP);
        let Some(clause) = uses_clause(sentence) else {
            continue;
        };
        for part in clause.split(PART_MARK) {
            add_part(part, &subjects, &mut uses);
        }
    }
    Some(uses)
}

/// Every crate's line of a rules file, each crate with what its line says it uses, none for any.
fn read_lines(rules: &str) -> LineUses {
    let lines = rules
        .lines()
        .skip_while(|line| !line.starts_with(CRATES_HEADING))
        .skip(1)
        .take_while(|line| line.starts_with(LINE_START));
    lines.filter_map(read_line).flatten().collect()
}

/// A crate's name, by its package's name less the program's name before it, a hyphen written as an underscore:
/// `llamatron-ux-tauri` is `ux_tauri`.
fn crate_name(package: &str) -> String {
    package
        .strip_prefix(PROGRAM_PREFIX)
        .unwrap_or(package)
        .replace(NAME_HYPHEN, NAME_MARK)
}

/// A member's crate's name, by its package's name in the manifest of its folder within the workspace's.
fn member_name(workspace: &Path, member: &str) -> Result<String, String> {
    let path = workspace.join(member).join(MANIFEST);
    let document = read_manifest(&path)?;
    let package = document
        .get(PACKAGE)
        .and_then(|table| table.get(NAME))
        .and_then(Item::as_str);
    package
        .map(crate_name)
        .ok_or_else(|| format!("{}: {UNREADABLE}: {NO_PACKAGE}", path.display()))
}

/// The workspace's members within its folder, by their folders.
fn members(workspace: &Path) -> Result<Vec<String>, String> {
    let document = read_manifest(&workspace.join(MANIFEST))?;
    let listed = document
        .get(WORKSPACE)
        .and_then(|table| table.get(MEMBERS))
        .and_then(Item::as_array);
    let members = listed
        .into_iter()
        .flatten()
        .filter_map(|member| member.as_str());
    Ok(members
        .filter(|member| !member.starts_with(OUTSIDE))
        .map(str::to_string)
        .collect())
}

/// A manifest, read.
fn read_manifest(path: &Path) -> Result<DocumentMut, String> {
    let text =
        std::fs::read_to_string(path).map_err(|_| format!("{}: {UNREADABLE}", path.display()))?;
    text.parse()
        .map_err(|problem| format!("{}: {UNREADABLE}: {problem}", path.display()))
}

/// The names of the crates of a table of dependencies that the workspace has, each given by its path, by their
/// packages' names.
fn dependency_names(table: Option<&Item>, found: &mut BTreeSet<String>) {
    let Some(table) = table.and_then(Item::as_table_like) else {
        return;
    };
    for (package, dependency) in table.iter() {
        if dependency.get(PATH).is_some() {
            found.insert(crate_name(package));
        }
    }
}

/// The crates a member uses, by their names: its dependencies', every target's included.
fn used_crates(workspace: &Path, member: &str) -> Result<BTreeSet<String>, String> {
    let document = read_manifest(&workspace.join(member).join(MANIFEST))?;
    let mut names = BTreeSet::new();
    dependency_names(document.get(DEPENDENCIES), &mut names);
    let targets = document.get(TARGET).and_then(Item::as_table_like);
    for (_, target) in targets.into_iter().flat_map(|targets| targets.iter()) {
        dependency_names(target.get(DEPENDENCIES), &mut names);
    }
    Ok(names)
}

/// The names of a set, joined for a report.
fn joined<'name>(names: impl Iterator<Item = &'name String>) -> String {
    names
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(LIST_JOIN)
}

/// What the check reads: the workspace's folder, the rules file's path, and what its crates' lines say each uses.
struct Reading<'run> {
    workspace: &'run Path,
    rules: &'run str,
    lines: LineUses,
}

impl Reading<'_> {
    /// Report where a crate's line and the table differ.
    fn compare_line(&self, name: &str, allowed: &BTreeSet<String>, report: &mut Vec<String>) {
        let rules = self.rules;
        let Some((_, line)) = self.lines.iter().find(|(subject, _)| subject == name) else {
            report.push(format!("{rules}: {name} {NO_LINE}"));
            return;
        };
        let Some(line) = line else {
            return;
        };
        let line_only: Vec<&String> = line.difference(allowed).collect();
        if !line_only.is_empty() {
            report.push(format!(
                "{rules}: {name}: {LINE_ONLY} {}",
                joined(line_only.into_iter())
            ));
        }
        let table_only: Vec<&String> = allowed.difference(line).collect();
        if !table_only.is_empty() {
            report.push(format!(
                "{rules}: {name}: {TABLE_ONLY} {}",
                joined(table_only.into_iter())
            ));
        }
    }

    /// Report what one member uses that its row does not allow, and where its line and its row differ.
    fn check_member(&self, member: &str, report: &mut Vec<String>) -> Result<(), String> {
        let name = member_name(self.workspace, member)?;
        let manifest = self.workspace.join(member).join(MANIFEST);
        let Some(uses) = table_uses(&name) else {
            report.push(format!("{}: {NO_ROW}", manifest.display()));
            return Ok(());
        };
        let Uses::Crates(allowed) = uses else {
            return Ok(());
        };
        let allowed: BTreeSet<String> = allowed.iter().map(|each| each.to_string()).collect();
        self.compare_line(&name, &allowed, report);
        let used = used_crates(self.workspace, member)?;
        let not_named: Vec<&String> = used.difference(&allowed).collect();
        if !not_named.is_empty() {
            report.push(format!(
                "{}: {NOT_NAMED} {}",
                manifest.display(),
                joined(not_named.into_iter())
            ));
        }
        Ok(())
    }

    /// Report every crate that uses one its line does not name, and every difference of a line and the table.
    fn check(&self, report: &mut Vec<String>) -> Result<(), String> {
        let members = members(self.workspace)?;
        let names = members
            .iter()
            .map(|member| member_name(self.workspace, member))
            .collect::<Result<Vec<String>, String>>()?;
        for (name, _) in &CRATES {
            if !names.iter().any(|member| member == name) {
                report.push(format!(
                    "{}: {NO_MEMBER} {name}",
                    self.workspace.join(MANIFEST).display()
                ));
            }
        }
        for member in &members {
            self.check_member(member, report)?;
        }
        Ok(())
    }
}

/// Report every crate that uses one its line does not name, every difference of a line and the table, and fail where
/// there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let (workspace, rules) = match arguments {
        [workspace, rules] => (workspace.as_str(), rules.as_str()),
        _ => (SRC, RULES),
    };
    let Ok(text) = std::fs::read_to_string(rules) else {
        eprintln!("{rules}: {UNREADABLE}");
        return ExitCode::from(FAILED);
    };
    let reading = Reading {
        workspace: Path::new(workspace),
        rules,
        lines: read_lines(&text),
    };
    if let Err(problem) = reading.check(report) {
        eprintln!("{problem}");
        return ExitCode::from(FAILED);
    }
    if report.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(REPORTED)
    }
}
