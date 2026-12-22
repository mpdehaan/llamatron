// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the check for repeated chains: each line that starts a run the check must report carries the mark
//! `flagged`.

/// The program's own methods, by which the check knows its calls.
impl Navigation {
    fn trail(&self) -> &Trail {
        &self.trail
    }
    fn pages(&self) -> &Pages {
        &self.pages
    }
    fn track_type(&self) -> TrackType {
        self.track_type
    }
}

impl Trail {
    fn top(&self) -> &Page {
        &self.top
    }
    fn page_kind(&self) -> PageKind {
        self.page_kind
    }
}

impl Setting {
    fn short(self, name: &'static str) -> Setting {
        Setting { name, ..self }
    }
    fn defaulting_to(self, value: i64) -> Self {
        Setting { value, ..self }
    }
}

/// A run of two of the program's own calls in three places, whatever their arguments.
fn page(navigation: &Navigation) -> Page {
    navigation.trail().top().clone() // flagged
}

fn title(session: &Session) -> String {
    format!("{}", session.navigation.trail().top().title) // flagged
}

fn is_open(session: &Session) -> bool {
    session
        .navigation
        .trail() // flagged
        .top()
        .is_some()
}

/// A run of three in three places is reported once, and not again as its two runs of two.
fn kinds(first: &Session, second: &Session, third: &Session) -> [PageKind; 3] {
    [
        first.pages().track_type().page_kind(), // flagged
        second.pages().track_type().page_kind(), // flagged
        third.pages().track_type().page_kind(), // flagged
    ]
}

/// The same calls with the same arguments in five places, laid out otherwise in one.
fn highest(numbers: &[i64], others: &[i64]) -> i64 {
    let first = numbers.strongest.max(LOWEST).unwrap_or(0); // flagged
    let second = others.strongest.max(LOWEST).unwrap_or(0); // flagged
    let third = numbers.weakest.max(LOWEST).unwrap_or(0); // flagged
    let fourth = others.weakest.max(LOWEST).unwrap_or(0); // flagged
    let fifth = others
        .last_heard
        .max( // flagged
            LOWEST,
        )
        .unwrap_or(0);
    first + second + third + fourth + fifth
}

/// The same calls with other arguments, one place each.
fn lowest(numbers: &Numbers) -> i64 {
    let first = numbers.first.min(HIGHEST).unwrap_or(1);
    let second = numbers.second.min(HIGHEST).unwrap_or(2);
    let third = numbers.third.min(HIGHEST).unwrap_or(3);
    let fourth = numbers.fourth.min(HIGHEST).unwrap_or(4);
    first + second + third + fourth + numbers.fifth.min(HIGHEST).unwrap_or(5)
}

/// The same calls in four places.
fn sizes(names: &Names) -> [Option<u32>; 4] {
    [
        names.first.len().checked_ilog2(),
        names.second.len().checked_ilog2(),
        names.third.len().checked_ilog2(),
        names.fourth.len().checked_ilog2(),
    ]
}

/// A walk in five places, which is an idiom already.
fn lists(lists: &Lists) -> [Vec<i64>; 5] {
    [
        lists.first.iter().copied().collect(),
        lists.second.iter().copied().collect(),
        lists.third.iter().copied().collect(),
        lists.fourth.iter().copied().collect(),
        lists.fifth.iter().copied().collect(),
    ]
}

/// A call given a closure in five places: the closure is what repeats, and another check reads it.
fn found(steps: &Steps) -> [bool; 5] {
    [
        steps.first.as_ref().is_some_and(|step| step.on),
        steps.second.as_ref().is_some_and(|step| step.on),
        steps.third.as_ref().is_some_and(|step| step.on),
        steps.fourth.as_ref().is_some_and(|step| step.on),
        steps.fifth.as_ref().is_some_and(|step| step.on),
    ]
}

/// Declarations: calls that each give back the setting they are called on, in a function and in statics.
fn declared() -> [Setting; 3] {
    [
        Setting::new(RATE).short(MSG_RATE).defaulting_to(1),
        percent(DEPTH).short(MSG_DEPTH).defaulting_to(2),
        percent(MIX).short(MSG_MIX).defaulting_to(3),
    ]
}

static FIRST: PageKind = NAVIGATION.pages().top();
static SECOND: PageKind = NAVIGATION.pages().top();
static THIRD: PageKind = NAVIGATION.pages().top();

/// A run in the working code a static's table holds, in a closure of each of three rows.
static ROWS: [Row; 3] = [
    Row { read: |session| session.pages().page_kind().row() }, // flagged
    Row { read: |session| session.pages().page_kind().size() }, // flagged
    Row { read: |session| session.pages().page_kind().mark() }, // flagged
];

#[cfg(test)]
mod tests {
    fn is_first(session: &Session) -> bool {
        session.navigation.trail().top().is_first
    }
}
