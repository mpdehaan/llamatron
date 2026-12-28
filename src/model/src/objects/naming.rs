// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the things a set holds are named: a copy's name, a name nothing has yet, and the
//! order names sort in. Names compare without regard to capitals and are kept as typed.

use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::text_limit::TextLimit;
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named, names};

use crate::constants::characters;
#[cfg(test)]
use crate::file::constants::file_format;

/// The longest a name typed for a thing a set holds is, in characters.
pub const MAX_NAME_LENGTH: i64 = 30;
/// What a name typed for a thing a set holds, or read from another program's file, may hold.
pub const NAME_LIMIT: TextLimit = TextLimit::ONE_LINE.at_most(MAX_NAME_LENGTH as u32);
const FIRST_NEW_NUMBER: i64 = 1;
/// The number a copy of a name ending in no number takes.
const FIRST_COPY_NUMBER: i64 = 2;
/// What comes after a copy's number counted up from the number a name ends in: nothing.
const NOTHING_AFTER: &str = "";
/// What joins a new track's number to its word: nothing.
const NO_JOINT: &str = "";

fn is_separator(character: char) -> bool {
    character.is_whitespace()
        || character == characters::WORD_JOINER
        || character == characters::NAME_DASH
}

/// A name's words, what joins its number to them and the number it ends in, like ("verse", "-", 1), or None where it
/// ends in no number.
pub fn split_trailing_number(name: &str) -> Option<(String, String, i64)> {
    let characters: Vec<char> = name.chars().collect();
    let digits = characters.iter().rev().take_while(|character| character.is_ascii_digit()).count();
    if digits == 0 || digits == characters.len() {
        return None;
    }
    let prefix = &characters[..characters.len() - digits];
    let number =
        Rational::parse_whole(&characters[prefix.len()..].iter().collect::<String>()).ok()?;
    // The base is as short as it can be, at least a letter: then the joint is every separator after it, or nothing where the
    // base ends in a character that is neither a digit nor a separator.
    for length in 1..=prefix.len() {
        let rest = &prefix[length..];
        if !rest.is_empty() && rest.iter().all(|character| is_separator(*character)) {
            return Some((prefix[..length].iter().collect(), rest.iter().collect(), number));
        }
        if rest.is_empty() {
            let last = prefix[length - 1];
            if !last.is_ascii_digit() && !is_separator(last) {
                return Some((prefix.iter().collect(), String::new(), number));
            }
        }
    }
    None
}

/// A name's words, what opens the number in parentheses it ends in and that number, like ("8th swing 58", " (", 2) for
/// 8th swing 58 (2), or None where it ends in no number in parentheses.
fn split_number_in_parentheses(name: &str) -> Option<(String, String, i64)> {
    let open = names::MSG_COPY_NUMBER_OPEN;
    let (base, digits) = name.strip_suffix(names::MSG_COPY_NUMBER_CLOSE)?.rsplit_once(open)?;
    let is_number =
        !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit());
    if base.is_empty() || !is_number {
        return None;
    }
    Some((base.to_string(), open.to_string(), Rational::parse_whole(digits).ok()?))
}

/// Whether two names are one name, without regard to capitals.
pub fn same_name(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

/// Whether a name is one of the names taken.
pub fn is_taken<S: AsRef<str>>(name: &str, taken: &[S]) -> bool {
    taken.iter().any(|other| same_name(name, other.as_ref()))
}

/// Why a name typed for a thing cannot be taken: it is empty, longer than the most characters it may have, or one of
/// the names taken; none where it can.
pub fn name_refusal<S: AsRef<str>>(name: &str, most: usize, taken: &[S]) -> Option<String> {
    let count = name.chars().count();
    if count == 0 {
        return Some(errors::ERR_EMPTY_NAME.to_string());
    }
    if count > most {
        return Some(named(
            errors::ERR_NAME_TOO_LONG,
            &[(fill::MOST, most.into()), (fill::COUNT, count.into())],
        ));
    }
    is_taken(name, taken).then(|| named(errors::ERR_NAME_IN_USE, &[(fill::NAME, name.into())]))
}

/// Refused where a name typed for a thing is empty, longer than a name may be, or one of the names taken.
pub fn check_name<S: AsRef<str>>(name: &str, taken: &[S]) -> Result<(), Refused> {
    let most = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
    name_refusal(name, most, taken).map_or(Ok(()), |refusal| Err(Refused::said(refusal)))
}

/// Why a track or a scene may not take a name typed, its name being only a comment that another may share: it is empty or
/// too long; none for a name it may take, or for the name left out.
pub(crate) fn comment_name_refused(name: &PlainValue) -> Option<Refused> {
    let typed = name.choice_text()?;
    let taken: [&str; 0] = [];
    check_name(&typed, &taken).err()
}

/// The name a thing that may share its name, such as a track, is shown and chosen by, of the names of its kind in order:
/// its own name, or, where another shares it, its name and its place among those sharing it in that order, counted from 1, as foo (2). It is not the
/// thing's hidden id.
pub fn display_name<S: AsRef<str>>(names: &[S], at: usize) -> String {
    let Some(name) = names.get(at).map(AsRef::as_ref) else {
        return String::new();
    };
    let sharing = |other: &S| same_name(name, other.as_ref());
    let is_shared =
        names.iter().enumerate().any(|(other_at, other)| other_at != at && sharing(other));
    if !is_shared {
        return name.to_string();
    }
    let place = names[..at].iter().filter(|other| sharing(other)).count() + 1;
    named(names::MSG_DISPLAY_NAME, &[(fill::NAME, name.into()), (fill::NUMBER, place.into())])
}

/// The title of the box that renames a thing: its prompt filled with the name that a person sees the thing by, such as
/// "Rename scale (minor)".
pub(crate) fn rename_prompt(prompt: &str, shown_name: &str) -> String {
    named(prompt, &[(fill::NAME, shown_name.into())])
}

/// How a copy's name is told apart from the name it copies: the number the name ends in counted up, after what joins
/// it to the name, as main1 to main2, bass 2 to bass 3 and verse-2 to verse-3, or a hyphen and a number counted from 2
/// after a name ending in no number, as verse-2; or a number in parentheses counted from 2, as 8th swing 58 (2), for a
/// kind whose names end in a number that means something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CopyMark {
    #[default]
    TrailingNumber,
    Parentheses,
}

impl CopyMark {
    /// What joins a first copy's number to the name copied, and what comes after the number.
    fn parts(self) -> (&'static str, &'static str) {
        match self {
            CopyMark::TrailingNumber => (names::MSG_NUMBER_JOINT, NOTHING_AFTER),
            CopyMark::Parentheses => (names::MSG_COPY_NUMBER_OPEN, names::MSG_COPY_NUMBER_CLOSE),
        }
    }

    /// A name's words, what joins its number to them and the number, as ("verse", "-", 2) for verse-2; none where the
    /// name has no such mark.
    fn split(self, name: &str) -> Option<(String, String, i64)> {
        match self {
            CopyMark::TrailingNumber => split_trailing_number(name),
            CopyMark::Parentheses => split_number_in_parentheses(name),
        }
    }

    /// A name of words, a joint and a number with this mark, its words cut from the end so that the whole is at most
    /// the longest a name may be.
    fn marked(self, base: &str, joint: &str, number: i64) -> String {
        let (_, close) = self.parts();
        let suffix = format!("{joint}{number}{close}");
        let most = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
        let room = most.saturating_sub(suffix.chars().count());
        let cut: String = base.chars().take(room).collect();
        format!("{}{suffix}", cut.trim_end())
    }

    /// The name for a copy: the next free number after the one a name's mark has, else the first free number after the
    /// name.
    pub fn copy_name<S: AsRef<str>>(self, name: &str, taken: &[S]) -> String {
        let (open, _) = self.parts();
        let (base, joint, number) = match self.split(name) {
            Some((base, joint, number)) => (base, joint, FIRST_COPY_NUMBER.max(number + 1)),
            None => (name.to_string(), open.to_string(), FIRST_COPY_NUMBER),
        };
        self.free_name((&base, &joint), number, taken)
    }

    /// The first name not in use of words, a joint and a number with this mark, counted up from a number.
    fn free_name<S: AsRef<str>>(
        self,
        (base, joint): (&str, &str),
        first: i64,
        taken: &[S],
    ) -> String {
        let mut number = first;
        while is_taken(&self.marked(base, joint, number), taken) {
            number += 1;
        }
        self.marked(base, joint, number)
    }

    /// A name not in use: the name wanted, as a name typed is taken, where it is free, else its copy's name.
    pub fn unique_name<S: AsRef<str>>(self, wanted: &str, taken: &[S]) -> String {
        let name = NAME_LIMIT.fit(wanted);
        let name = name.trim();
        if is_taken(name, taken) {
            self.copy_name(name, taken)
        } else {
            name.to_string()
        }
    }
}

/// A name not in use, by the mark most kinds take: the name wanted where it is free, else its copy's name.
pub fn unique_name<S: AsRef<str>>(wanted: &str, taken: &[S]) -> String {
    CopyMark::default().unique_name(wanted, taken)
}

/// The name for a copy, by the mark most kinds take: verse-2 for verse, verse-3 for verse-2, main2 for main1.
pub fn copy_name<S: AsRef<str>>(name: &str, taken: &[S]) -> String {
    CopyMark::default().copy_name(name, taken)
}

/// The name for a new thing of a kind: its word, a dash and one more than the highest number any name of that word ends in.
pub fn new_name<S: AsRef<str>>(word: &str, taken: &[S]) -> String {
    numbered_after(word, taken, names::MSG_NUMBER_JOINT)
}

/// The name for a new track of a kind: its word and one more than the highest number any name of that word ends in, with
/// no joiner between, as main1 and drum2.
pub fn new_track_name<S: AsRef<str>>(word: &str, taken: &[S]) -> String {
    numbered_after(word, taken, NO_JOINT)
}

/// A word, a joint and one more than the highest number any taken name of that word ends in.
fn numbered_after<S: AsRef<str>>(word: &str, taken: &[S], joint: &str) -> String {
    let mut highest = FIRST_NEW_NUMBER - 1;
    for other in taken {
        if let Some((base, _, number)) = split_trailing_number(other.as_ref()) {
            if same_name(&base, word) {
                highest = highest.max(number);
            }
        }
    }
    CopyMark::default().free_name((word, joint), highest + 1, taken)
}

/// What a name sorts by: its words ignoring capitals, the number it ends in, a copy's number, and the name itself.
pub type NameOrder = (String, Option<i64>, Option<i64>, String);

/// Where a thing stands in a list or a picker of names: ahead of every other, as the groove that plays straight does,
/// or among the rest in the order of the name it shows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ListPlace {
    First,
    ByName(NameOrder),
}

impl ListPlace {
    /// The place of a thing that stands among the rest by the name it shows.
    pub fn from_name(name: &str) -> ListPlace {
        ListPlace::ByName(name_order(name))
    }
}

/// What names sort by everywhere: the words ignoring capitals, then the number a name ends in read as a number, then
/// the number of a copy in parentheses, so that x-2 comes before x-10 and x (2) before x (10).
pub fn name_order(name: &str) -> NameOrder {
    let (copied, copy) = match split_number_in_parentheses(name) {
        Some((base, _, number)) => (base, Some(number)),
        None => (name.to_string(), None),
    };
    let (base, number) = match split_trailing_number(&copied) {
        Some((base, _, number)) => (base, Some(number)),
        None => (copied, None),
    };
    (base.to_lowercase(), number, copy, name.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The made-up names these tests give what they make.
    mod test_names {
        pub(super) const A1: &str = "a1";
        pub(super) const FOO: &str = "foo";
        pub(super) const NAME1: &str = "name1";
        pub(super) const MAIN1: &str = "main1";
        pub(super) const MAIN2: &str = "main2";
        pub(super) const VERSE: &str = "verse";
        pub(super) const SWING: &str = "8th swing 58";
        /// One letter, repeated to make a name as long as a name may be.
        pub(super) const LONG_WORD: &str = "a";
        pub(super) const X: &str = "x";
        /// How many characters a space and the suffix -2 take.
        pub(super) const SPACE_AND_SUFFIX: usize = 3;
    }

    #[test]
    fn a_name_splits_at_the_number_it_ends_in_and_a_new_name_counts_up_from_the_highest() {
        let second = 2;
        assert_eq!(
            split_trailing_number("bass-2"),
            Some((file_format::PatternRowWords::BASS.into(), "-".into(), second))
        );
        assert_eq!(
            split_trailing_number(test_names::NAME1),
            Some((file_format::FileLayout::NAME.into(), "".into(), 1))
        );
        assert_eq!(
            split_trailing_number("bass 2"),
            Some((file_format::PatternRowWords::BASS.into(), " ".into(), second))
        );
        let only_a_number = 12;
        assert_eq!(split_trailing_number(&only_a_number.to_string()), None);
        assert_eq!(
            split_trailing_number("a1-2"),
            Some((test_names::A1.into(), "-".into(), second))
        );
        assert_eq!(new_name(names::MSG_NEW_PATTERN_WORD, &["pattern-3", "other-9"]), "pattern-4");
    }

    #[test]
    fn a_copy_of_a_name_with_no_number_takes_a_hyphen_and_the_next_free_number_from_2() {
        let none: [&str; 0] = [];
        assert_eq!(copy_name(test_names::VERSE, &none), "verse-2");
        assert_eq!(copy_name(test_names::VERSE, &["Verse-2"]), "verse-3");
        assert_eq!(copy_name(test_names::VERSE, &["Verse-2", "verse-3"]), "verse-4");
        assert_eq!(unique_name(test_names::FOO, &[test_names::FOO]), "foo-2");
        assert_eq!(unique_name(test_names::FOO, &none), test_names::FOO);
    }

    #[test]
    fn a_copy_counts_up_the_number_a_name_ends_in_keeping_its_joint() {
        let none: [&str; 0] = [];
        assert_eq!(copy_name(test_names::MAIN1, &none), test_names::MAIN2);
        assert_eq!(copy_name("bass 2", &none), "bass 3");
        assert_eq!(copy_name("verse-2", &none), "verse-3");
        assert_eq!(copy_name("verse-2", &["Verse-3", "verse-4"]), "verse-5");
        assert_eq!(copy_name("a1-2", &none), "a1-3");
    }

    #[test]
    fn a_name_of_only_a_number_or_a_separator_and_a_number_is_copied_whole() {
        let none: [&str; 0] = [];
        let (twelve, minus_three, second) = (12, -3, 2);
        for number in [twelve, minus_three] {
            assert_eq!(copy_name(&number.to_string(), &none), format!("{number}-{second}"));
        }
    }

    #[test]
    fn a_copy_in_parentheses_counts_from_2_keeping_the_number_its_name_ends_in() {
        let none: [&str; 0] = [];
        let marks = CopyMark::Parentheses;
        assert_eq!(marks.copy_name(test_names::SWING, &none), "8th swing 58 (2)");
        assert_eq!(marks.copy_name("8th swing 58 (2)", &none), "8th swing 58 (3)");
        assert_eq!(marks.copy_name(test_names::SWING, &["8th swing 58 (2)"]), "8th swing 58 (3)");
        assert_eq!(marks.unique_name(test_names::SWING, &[test_names::SWING]), "8th swing 58 (2)");
    }

    #[test]
    fn a_copy_of_a_long_name_cuts_the_name_from_its_end_to_fit() {
        let none: [&str; 0] = [];
        let most = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
        let long = test_names::LONG_WORD.repeat(most);
        let copied = copy_name(&long, &none);
        assert_eq!(copied.chars().count(), most);
        let (second, third) = (2, 3);
        assert!(copied.ends_with(&format!("-{second}")));
        assert_eq!(copy_name(&copied, &none).chars().count(), most);
        assert!(copy_name(&copied, &none).ends_with(&format!("-{third}")));
        let swing = CopyMark::Parentheses.copy_name(&long, &none);
        assert_eq!(swing.chars().count(), most);
        assert!(swing.ends_with(" (2)"));
        // A name cut just after a space leaves no space before the hyphen.
        let before_space = most - test_names::SPACE_AND_SUFFIX;
        let spaced =
            format!("{} {}", test_names::LONG_WORD.repeat(before_space), test_names::LONG_WORD);
        assert_eq!(
            copy_name(&spaced, &none),
            format!("{}-2", test_names::LONG_WORD.repeat(before_space))
        );
    }

    #[test]
    fn names_sort_by_the_number_after_a_hyphen_and_in_parentheses() {
        let mut hyphens = vec!["x-10", "x-2", test_names::X, "x-1"];
        hyphens.sort_by_key(|name| name_order(name));
        assert_eq!(hyphens, [test_names::X, "x-1", "x-2", "x-10"]);
        let mut grooves =
            vec!["8th swing 62", "8th swing 58 (10)", "8th swing 58 (2)", test_names::SWING];
        grooves.sort_by_key(|name| name_order(name));
        assert_eq!(
            grooves,
            [test_names::SWING, "8th swing 58 (2)", "8th swing 58 (10)", "8th swing 62"]
        );
    }
}
