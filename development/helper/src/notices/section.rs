// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The text of the credits page's section of notices: each license's text once, under the libraries that are under it
//! with their copyright lines, and in full each text that a library words its own way.

use std::collections::{BTreeMap, BTreeSet};

use super::licenses::{chosen_licenses, licenses_in, plain_words, License};
use super::packages::BuiltInPackage;
use super::NoticesError;

/// The marks around a part of the page that is shown as it is written.
const CODE_FENCE: &str = "```";
const HEADING: &str = "#### ";
/// The heading of a license's further wordings, of which each is in full, and of a library's own notice.
const OTHER_WORDING: &str = ", as worded by ";
const OWN_NOTICE: &str = "The notice of ";
/// The start of a library's line of facts, and of each of its copyright lines below it.
const BETWEEN_FACTS: &str = ", ";
const NOTICE_INDENT: &str = "    ";
/// What is written for a library whose package names nobody.
const NAMES_NOBODY: &str = "(its package names nobody; see its address)";

/// The libraries under one text, each with its copyright lines, by their place among the packages.
struct SharedText {
    terms: String,
    users: BTreeMap<usize, Vec<String>>,
}

/// The texts found so far: of each license, by its name, its wordings by their plain words; and the libraries' own
/// notices by theirs.
#[derive(Default)]
struct NoticeTexts {
    licenses: BTreeMap<&'static str, BTreeMap<String, SharedText>>,
    own: BTreeMap<String, SharedText>,
}

/// The section's text for these packages.
pub(super) fn section(packages: &[BuiltInPackage]) -> Result<String, NoticesError> {
    let mut texts = NoticeTexts::default();
    let mut without_file = Vec::new();
    for (place, package) in packages.iter().enumerate() {
        let chosen = chosen_licenses(&package.license)
            .ok_or_else(|| NoticesError::License(package.name.clone(), package.license.clone()))?;
        let found = texts.add_files(place, package, &chosen);
        without_file.extend(
            chosen
                .into_iter()
                .filter(|license| !found.contains(license.id))
                .map(|license| (place, license)),
        );
    }
    for (place, license) in without_file {
        texts.add_to_common_text(place, &packages[place], license)?;
    }
    Ok(texts.write(packages))
}

/// Add a library to a text, which is written as the first library to have it words it.
fn add_user(
    texts: &mut BTreeMap<String, SharedText>,
    terms: &str,
    place: usize,
    notice: Vec<String>,
) {
    let shared = texts
        .entry(plain_words(terms))
        .or_insert_with(|| SharedText {
            terms: terms.to_string(),
            users: BTreeMap::new(),
        });
    let lines = shared.users.entry(place).or_default();
    lines.extend(notice);
    let mut told = BTreeSet::new();
    lines.retain(|line| told.insert(line.clone()));
}

impl NoticeTexts {
    /// Add a package's license files, but for those of a license it offers and llamatron does not choose; the names of
    /// the licenses whose text they have.
    fn add_files(
        &mut self,
        place: usize,
        package: &BuiltInPackage,
        chosen: &[&'static License],
    ) -> BTreeSet<&'static str> {
        let mut found = BTreeSet::new();
        for file in &package.files {
            match licenses_in(file)[..] {
                [license] if chosen.contains(&license) => {
                    let split = license.split_file(file);
                    let wordings = self.licenses.entry(license.id).or_default();
                    add_user(wordings, &split.terms, place, split.notice);
                    found.insert(license.id);
                }
                [license] if package.license.contains(license.id) => {}
                ref several => {
                    add_user(&mut self.own, file.trim_end(), place, Vec::new());
                    found.extend(several.iter().map(|license| license.id));
                }
            }
        }
        found
    }

    /// Add a package that has no file of its license to the license's most common wording, under the names its package
    /// gives.
    fn add_to_common_text(
        &mut self,
        place: usize,
        package: &BuiltInPackage,
        license: &License,
    ) -> Result<(), NoticesError> {
        let wordings = self.licenses.get_mut(license.id);
        let common = wordings
            .and_then(|wordings| {
                wordings
                    .values_mut()
                    .max_by_key(|shared| shared.users.len())
            })
            .ok_or_else(|| NoticesError::Text(license.id, package.name.clone()))?;
        let mut notice = package.authors.clone();
        if notice.is_empty() {
            notice.push(NAMES_NOBODY.to_string());
        }
        common.users.insert(place, notice);
        Ok(())
    }

    /// Every text under its heading, a license's most common wording first.
    fn write(&self, packages: &[BuiltInPackage]) -> String {
        let mut written = String::new();
        for (id, wordings) in &self.licenses {
            let mut wordings: Vec<&SharedText> = wordings.values().collect();
            wordings
                .sort_by_key(|shared| (std::cmp::Reverse(shared.users.len()), shared.first_user()));
            for (turn, shared) in wordings.into_iter().enumerate() {
                let heading = match turn {
                    0 => (*id).to_string(),
                    _ => format!("{id}{OTHER_WORDING}{}", shared.first_name(packages)),
                };
                shared.write(&heading, packages, &mut written);
            }
        }
        let mut own: Vec<&SharedText> = self.own.values().collect();
        own.sort_by_key(|shared| shared.first_user());
        for shared in own {
            let heading = format!("{OWN_NOTICE}{}", shared.first_name(packages));
            shared.write(&heading, packages, &mut written);
        }
        written
    }
}

impl SharedText {
    fn first_user(&self) -> Option<usize> {
        self.users.keys().next().copied()
    }

    /// The name of the first library to have this text.
    fn first_name<'a>(&self, packages: &'a [BuiltInPackage]) -> &'a str {
        self.first_user()
            .map_or("", |place| packages[place].name.as_str())
    }

    /// This text under a heading, below the libraries that have it, both as they are written.
    fn write(&self, heading: &str, packages: &[BuiltInPackage], written: &mut String) {
        let mut lines = vec![
            format!("{HEADING}{heading}"),
            String::new(),
            CODE_FENCE.to_string(),
        ];
        for (place, notice) in &self.users {
            lines.push(packages[*place].facts());
            lines.extend(notice.iter().map(|line| format!("{NOTICE_INDENT}{line}")));
        }
        lines.extend([CODE_FENCE, "", CODE_FENCE].map(String::from));
        lines.extend(self.terms.lines().map(|line| line.trim_end().to_string()));
        lines.extend([CODE_FENCE, "", ""].map(String::from));
        written.push_str(&lines.join("\n"));
    }
}

impl BuiltInPackage {
    /// A library's line: its name and version, its license expression and its address.
    fn facts(&self) -> String {
        let named = format!("{} {}", self.name, self.version);
        let facts = [named.trim(), &self.license, &self.address];
        let told: Vec<&str> = facts.into_iter().filter(|fact| !fact.is_empty()).collect();
        told.join(BETWEEN_FACTS)
    }
}

#[cfg(test)]
mod tests {
    use self::test_names::{ONE, TWO};
    use super::*;

    mod test_names {
        pub(super) const ONE: &str = "one";
        pub(super) const TWO: &str = "two";
    }
    const MIT: &str = "MIT";
    const TERMS: &str = "Permission is hereby granted, free of charge, to any person obtaining a copy of this software \
                         and associated documentation files, to deal in it.";

    fn package(name: &str, license: &str, authors: &[&str], files: &[&str]) -> BuiltInPackage {
        BuiltInPackage {
            name: name.to_string(),
            version: "1.0.0".to_string(),
            address: format!("https://example.org/{name}"),
            license: license.to_string(),
            authors: authors.iter().map(|author| author.to_string()).collect(),
            files: files.iter().map(|file| file.to_string()).collect(),
        }
    }

    /// A license file of the MIT license, with its title, a copyright line and its terms.
    fn mit_file(copyright: &str, terms: &str) -> String {
        format!("MIT License\n\n{copyright}\n\n{terms}\n")
    }

    #[test]
    fn a_text_two_libraries_share_is_written_once_under_both_with_their_copyright_lines() {
        let files =
            ["Copyright (c) 2019 One", "Copyright (c) 2020 Two"].map(|line| mit_file(line, TERMS));
        let packages = [
            package(ONE, MIT, &[], &[&files[0]]),
            package(TWO, MIT, &[], &[&files[1]]),
        ];
        let written = section(&packages).expect("the section is written");
        assert_eq!(written.matches(TERMS).count(), 1, "{written}");
        let listed = "one 1.0.0, MIT, https://example.org/one\n    Copyright (c) 2019 One\n\
                      two 1.0.0, MIT, https://example.org/two\n    Copyright (c) 2020 Two\n";
        assert!(written.contains(listed), "{written}");
    }

    #[test]
    fn a_text_a_library_words_its_own_way_is_written_in_full_too() {
        let own_terms = format!("{TERMS} One more sentence.");
        let files = [
            mit_file("Copyright 2019 One", TERMS),
            mit_file("Copyright 2020 Two", &own_terms),
        ];
        let packages = [
            package(ONE, MIT, &[], &[&files[0]]),
            package(TWO, MIT, &[], &[&files[1]]),
        ];
        let written = section(&packages).expect("the section is written");
        assert!(
            written.contains(TERMS) && written.contains(&own_terms),
            "{written}"
        );
        assert!(written.contains("#### MIT, as worded by two"), "{written}");
    }

    #[test]
    fn a_library_with_no_license_file_is_listed_by_the_names_its_package_gives() {
        let file = mit_file("Copyright 2019 One", TERMS);
        let packages = [
            package(ONE, MIT, &[], &[&file]),
            package(TWO, MIT, &["A Person"], &[]),
        ];
        let written = section(&packages).expect("the section is written");
        assert!(
            written.contains("https://example.org/two\n    A Person\n"),
            "{written}"
        );
    }

    #[test]
    fn a_notice_that_is_no_license_of_the_list_is_written_in_full() {
        let file = mit_file("Copyright 2019 One", TERMS);
        let notice = "Parts of this come from elsewhere.";
        let packages = [package(ONE, MIT, &[], &[&file, notice])];
        let written = section(&packages).expect("the section is written");
        assert!(
            written.contains("#### The notice of one") && written.contains(notice),
            "{written}"
        );
    }

    #[test]
    fn a_heading_inside_a_notice_is_shown_as_it_is_written_and_is_no_heading_of_the_page() {
        let file = mit_file("Copyright 2019 One", TERMS);
        let notice = "# Fonts\n\nThe fonts come from elsewhere.";
        let packages = [package(ONE, MIT, &[], &[&file, notice])];
        let written = section(&packages).expect("the section is written");
        assert!(
            written.contains(&format!("{CODE_FENCE}\n{notice}\n{CODE_FENCE}\n")),
            "{written}"
        );
    }

    #[test]
    fn a_library_under_an_unknown_license_is_refused_by_name() {
        let refused =
            section(&[package(ONE, "Proprietary", &[], &[])]).expect_err("it is not known");
        assert!(refused.to_string().contains(ONE), "{refused}");
    }
}
