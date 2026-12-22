// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check for one grouping of an enum's cases written in several places: the same cases joined, in a `match`, a
//! `matches!` or a `let` of a pattern that may fail, in three or more places outside the enum's home, the file that
//! defines it and its impl blocks, where a method of the enum would answer once.
//!
//! Run with no arguments, it reads every Rust file of `src/` that holds no tests; with files named, each of them. It
//! prints each place of a grouping that names two or more cases and joins some, or takes some with `_`; two places
//! group alike whether the cases left over are named or `_`, and inside an `Option` or a `Result` too. A match that
//! gives every case an arm of its own is passed over, one that names a single case, and one that a guard decides, or
//! what stands inside a case. It reports, and fails nothing.

use std::collections::BTreeSet;
use std::process::ExitCode;

use syn::{Pat, PatIdent, PatTupleStruct, Path};

use crate::accepted_findings::AcceptedFindings;
use crate::code_text::CodePlace;
use crate::program_walk::{
    report_mode_exit_code, walk_program, CodeContext, CodeReader, MatchCode, ProgramNames,
};
use crate::repeated_code::{RepeatRule, RepeatedCode};
use crate::rust_names;
use crate::unused_items::SELF_TYPE;

/// The check's name in the table of accepted findings.
pub(crate) const CHECK: &str = "repeated-matches";
/// How many places make a finding, and what the report says of each.
const REPEATED_MATCHES: RepeatRule = RepeatRule {
    fewest_places: 3,
    said: "groups an enum's cases as other places do",
};
/// The fewest cases a grouping names.
const FEWEST_CASES: usize = 2;
/// How a grouping is written: the cases of one arm, the arms, and the arm that takes every other case.
const CASE_JOINER: &str = "|";
const ARM_JOINER: &str = " / ";
const EVERY_OTHER: &str = "_";
/// The standard library's cases a pattern is read through to the program's enum inside.
const WRAPPERS: [&str; 3] = [rust_names::SOME, rust_names::OK, rust_names::ERR];

/// A case a pattern names: its enum and its own name.
struct EnumCase {
    enum_name: String,
    case: String,
}

/// What an arm takes of an enum: the cases it names, and whether it takes every case no arm names.
#[derive(Default)]
struct ArmCases {
    named: Vec<EnumCase>,
    takes_rest: bool,
}

impl ArmCases {
    /// An arm that takes whatever no other arm names.
    fn every_other() -> ArmCases {
        ArmCases {
            takes_rest: true,
            ..ArmCases::default()
        }
    }

    /// The cases the arm names, in alphabetical order.
    fn names(&self) -> BTreeSet<&str> {
        self.named.iter().map(|case| case.case.as_str()).collect()
    }
}

/// Each grouping of a program's enum met outside the enum's home.
struct MatchFinder {
    names: ProgramNames,
    found: RepeatedCode,
}

impl CodeReader for MatchFinder {
    fn read_match(&mut self, context: &CodeContext<'_>, matched: &MatchCode<'_>) {
        let owner = context.owner.as_deref();
        let Some(arms) = arms_of(matched, owner) else {
            return;
        };
        let Some(enum_name) = one_enum(&arms) else {
            return;
        };
        let Some(defined) = self.names.defined_enum(enum_name) else {
            return;
        };
        let is_home = defined.path == context.path || owner == Some(enum_name);
        let groups = case_groups(&arms, &defined.cases);
        if !is_home && is_question(&arms, &groups) {
            let grouping = format!("{enum_name}: {}", joined_groups(&groups));
            let written = format!("{enum_name}: {}", written_groups(&arms));
            let place = CodePlace::new(context.path, (matched.start, matched.start), &written);
            self.found.add(grouping, place);
        }
    }
}

/// What each arm of a match takes of an enum, or nothing where a guard or anything but an enum's cases decides.
fn arms_of(matched: &MatchCode<'_>, owner: Option<&str>) -> Option<Vec<ArmCases>> {
    if matched.has_guard {
        return None;
    }
    matched
        .patterns
        .iter()
        .map(|pattern| arm_cases(pattern, owner))
        .collect()
}

/// What an arm's pattern takes of an enum, or nothing where it tells apart anything but an enum's cases.
fn arm_cases(pattern: &Pat, owner: Option<&str>) -> Option<ArmCases> {
    match pattern {
        Pat::Path(path) => named_case(&path.path, owner),
        Pat::TupleStruct(tuple) => tuple_cases(tuple, owner),
        Pat::Struct(structure) => {
            let values = structure.fields.iter().map(|field| &*field.pat);
            case_with_values(&structure.path, values, owner)
        }
        Pat::Or(or) => {
            let cases = or.cases.iter().map(|case| arm_cases(case, owner));
            cases.collect::<Option<Vec<ArmCases>>>().map(joined_cases)
        }
        Pat::Reference(reference) => arm_cases(&reference.pat, owner),
        Pat::Paren(inner) => arm_cases(&inner.pat, owner),
        Pat::Ident(name) if name.ident == rust_names::NONE => Some(ArmCases::default()),
        other => takes_anything(other).then(ArmCases::every_other),
    }
}

/// What a pattern written as a call takes: what stands inside a `Some` or a `Result`'s case, or else the case it names.
fn tuple_cases(tuple: &PatTupleStruct, owner: Option<&str>) -> Option<ArmCases> {
    let is_wrapper = WRAPPERS.iter().any(|name| tuple.path.is_ident(name));
    match tuple.elems.first() {
        Some(inside) if is_wrapper => arm_cases(inside, owner),
        _ => case_with_values(&tuple.path, tuple.elems.iter(), owner),
    }
}

/// The case a pattern names, or nothing where the values inside it tell more apart.
fn case_with_values<'code>(
    path: &Path,
    mut values: impl Iterator<Item = &'code Pat>,
    owner: Option<&str>,
) -> Option<ArmCases> {
    if values.all(takes_anything) {
        named_case(path, owner)
    } else {
        None
    }
}

/// The cases of a pattern's alternatives as one arm's.
fn joined_cases(alternatives: Vec<ArmCases>) -> ArmCases {
    ArmCases {
        takes_rest: alternatives.iter().any(|cases| cases.takes_rest),
        named: alternatives
            .into_iter()
            .flat_map(|cases| cases.named)
            .collect(),
    }
}

/// Whether a pattern takes whatever stands in its place: `_`, `..`, a name, or a tuple of them.
fn takes_anything(pattern: &Pat) -> bool {
    match pattern {
        Pat::Wild(_) | Pat::Rest(_) => true,
        Pat::Ident(name) => name.subpat.is_none() && !is_constant(name),
        Pat::Reference(reference) => takes_anything(&reference.pat),
        Pat::Paren(inner) => takes_anything(&inner.pat),
        Pat::Tuple(tuple) => tuple.elems.iter().all(takes_anything),
        _ => false,
    }
}

/// Whether a pattern's lone name is a constant's or a case's, which starts with a capital, and not one it gives.
fn is_constant(name: &PatIdent) -> bool {
    let text = name.ident.to_string();
    text.starts_with(char::is_uppercase)
}

/// The case a path names, as `Playable::Note` or, in the enum's impl block, `Self::Note`; nothing where the path names
/// no enum.
fn named_case(path: &Path, owner: Option<&str>) -> Option<ArmCases> {
    let mut names = path
        .segments
        .iter()
        .rev()
        .map(|part| part.ident.to_string());
    let case = names.next()?;
    let written = names.next()?;
    let enum_name = if written == SELF_TYPE {
        owner?.to_string()
    } else {
        written
    };
    Some(ArmCases {
        named: vec![EnumCase { enum_name, case }],
        takes_rest: false,
    })
}

/// The one enum the arms' cases are of, where they name cases of one alone.
fn one_enum(arms: &[ArmCases]) -> Option<&str> {
    let cases = arms.iter().flat_map(|arm| &arm.named);
    let mut names = cases.map(|case| case.enum_name.as_str());
    let first = names.next()?;
    names.all(|name| name == first).then_some(first)
}

/// Whether arms ask a question of the enum's cases: they name two or more, and take some together.
fn is_question(arms: &[ArmCases], groups: &[BTreeSet<&str>]) -> bool {
    let named: usize = arms.iter().map(|arm| arm.named.len()).sum();
    named >= FEWEST_CASES && groups.iter().any(|group| group.len() > 1)
}

/// The groups that arms part an enum's cases into, each with every case of it, in one order whatever the arms'.
fn case_groups<'code>(
    arms: &'code [ArmCases],
    cases: &'code BTreeSet<String>,
) -> Vec<BTreeSet<&'code str>> {
    let named: BTreeSet<&str> = arms.iter().flat_map(ArmCases::names).collect();
    let every: BTreeSet<&str> = cases.iter().map(String::as_str).collect();
    let mut rest = &every - &named;
    let mut groups = Vec::new();
    for arm in arms {
        let mut group = arm.names();
        if arm.takes_rest {
            group.append(&mut rest);
        }
        if !group.is_empty() {
            groups.push(group);
        }
    }
    groups.sort_unstable();
    groups
}

/// The groups of cases as arms write them, in one order whatever the arms', as `Held / New|Trial / _`.
fn written_groups(arms: &[ArmCases]) -> String {
    let mut groups: Vec<BTreeSet<&str>> = arms.iter().map(ArmCases::names).collect();
    groups.retain(|group| !group.is_empty());
    groups.sort_unstable();
    if arms.iter().any(|arm| arm.takes_rest) {
        groups.push(BTreeSet::from([EVERY_OTHER]));
    }
    joined_groups(&groups)
}

/// Groups of cases as text, as `Held / New|Trial`.
fn joined_groups(groups: &[BTreeSet<&str>]) -> String {
    let joined = groups.iter().map(|group| {
        let names: Vec<&str> = group.iter().copied().collect();
        names.join(CASE_JOINER)
    });
    joined.collect::<Vec<String>>().join(ARM_JOINER)
}

/// Report every grouping of an enum's cases written in several places, and fail only where a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let (finder, reading) = walk_program(arguments, |names| MatchFinder {
        names,
        found: RepeatedCode::default(),
    });
    let mut accepted = AcceptedFindings::new(CHECK);
    finder
        .found
        .in_files(arguments)
        .report(&REPEATED_MATCHES, &mut accepted, report);
    accepted.report_unused(arguments, report);
    report_mode_exit_code(reading)
}
