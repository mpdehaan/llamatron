// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! `generate-notices` and `check-notices`: the section of `docs/CREDITS.md` with the copyright lines and license of
//! every library, font and icon built into the Mac app, which their licenses ask to go with it, written between two
//! marks of the page from the crates' lock file and the page's packages, or only compared with what the page has.

mod licenses;
mod packages;
mod section;

use std::fmt;
use std::process::ExitCode;

use llamatron_checks::command_line::MISUSED;
use llamatron_checks::REPORTED;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use self::packages::built_in_packages;
use self::section::section;
use crate::text::{
    ERR_NOTICES_LICENSE, ERR_NOTICES_MARKS, ERR_NOTICES_OLD, ERR_NOTICES_TEXT, MSG_NOTICES_WRITTEN,
};

/// The page, and the lines the section is written between.
const CREDITS: &str = "docs/CREDITS.md";
const SECTION_START: &str =
    "<!-- What follows is written by make -f Makefile.dev build-notices, never edited by hand. -->\n\n";
const SECTION_END: &str = "<!-- The end of what make -f Makefile.dev build-notices writes. -->";
/// Why the section was not written, or is not right.
#[derive(Debug)]
pub(crate) enum NoticesError {
    File(String, std::io::Error),
    Json(String, serde_json::Error),
    Cargo(String),
    License(String, String),
    Text(&'static str, String),
    Marks,
    Old,
}

impl NoticesError {
    /// The error of a file or program, named, that could not be read or run.
    fn file(name: &str) -> impl FnOnce(std::io::Error) -> NoticesError + '_ {
        move |problem| NoticesError::File(name.to_string(), problem)
    }
}

impl fmt::Display for NoticesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NoticesError::File(name, problem) => write!(formatter, "{name}: {problem}"),
            NoticesError::Json(name, problem) => write!(formatter, "{name}: {problem}"),
            NoticesError::Cargo(said) => formatter.write_str(said),
            NoticesError::License(name, license) => {
                let words = [
                    (fill::NAME, name.as_str().into()),
                    (fill::TEXT, license.as_str().into()),
                ];
                formatter.write_str(&named(ERR_NOTICES_LICENSE, &words))
            }
            NoticesError::Text(license, name) => {
                let words = [
                    (fill::NAME, name.as_str().into()),
                    (fill::TEXT, (*license).into()),
                ];
                formatter.write_str(&named(ERR_NOTICES_TEXT, &words))
            }
            NoticesError::Marks => formatter.write_str(ERR_NOTICES_MARKS),
            NoticesError::Old => formatter.write_str(ERR_NOTICES_OLD),
        }
    }
}

/// Write the section.
pub(crate) fn generate_notices(arguments: &[String]) -> ExitCode {
    if !arguments.is_empty() {
        return ExitCode::from(MISUSED);
    }
    match write_notices() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

/// Reports where the page does not have the section as it would be written.
pub(crate) fn check_notices(_: &[String], report: &mut Vec<String>) -> ExitCode {
    match compare_notices() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            report.push(problem.to_string());
            ExitCode::from(REPORTED)
        }
    }
}

fn write_notices() -> Result<(), NoticesError> {
    let page = read_page()?;
    let packages = built_in_packages()?;
    let renewed = page_with(&page, &section(&packages)?)?;
    std::fs::write(CREDITS, renewed).map_err(NoticesError::file(CREDITS))?;
    println!(
        "{}",
        named(MSG_NOTICES_WRITTEN, &[(fill::COUNT, packages.len().into())])
    );
    Ok(())
}

fn compare_notices() -> Result<(), NoticesError> {
    let page = read_page()?;
    if page_with(&page, &section(&built_in_packages()?)?)? == page {
        Ok(())
    } else {
        Err(NoticesError::Old)
    }
}

fn read_page() -> Result<String, NoticesError> {
    std::fs::read_to_string(CREDITS).map_err(NoticesError::file(CREDITS))
}

/// The page with a section between its two marks.
fn page_with(page: &str, section: &str) -> Result<String, NoticesError> {
    let (before, rest) = page.split_once(SECTION_START).ok_or(NoticesError::Marks)?;
    let (_, after) = rest.split_once(SECTION_END).ok_or(NoticesError::Marks)?;
    Ok([before, SECTION_START, section, SECTION_END, after].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_section_replaces_only_what_is_between_the_marks() {
        let page = ["Before\n", SECTION_START, "old\n", SECTION_END, "\nAfter\n"].concat();
        let renewed = page_with(&page, "new\n").expect("the page has its marks");
        assert_eq!(
            renewed,
            ["Before\n", SECTION_START, "new\n", SECTION_END, "\nAfter\n"].concat()
        );
    }

    #[test]
    fn a_page_without_its_marks_is_refused() {
        for page in ["", SECTION_START, SECTION_END] {
            assert!(
                matches!(page_with(page, ""), Err(NoticesError::Marks)),
                "{page}"
            );
        }
    }
}
