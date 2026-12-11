// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the song wizard's page shows for the band's jobs and the song's sections.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::word::ClosedSet;
use llamatron_song_writing::band::Job;
use llamatron_song_writing::chart::{Section, SectionKind};

use crate::prelude::*;
use crate::widgets::controls::from_above::InheritedLabel;

pub(super) fn job_name(job: Job) -> &'static str {
    match job {
        Job::Chords => labels::MSG_WIZARD_JOB_CHORDS,
        Job::Color => labels::MSG_WIZARD_JOB_COLOR,
        Job::Lead => labels::MSG_WIZARD_JOB_LEAD,
        Job::Voices => labels::MSG_WIZARD_JOB_VOICES,
        Job::Bass => labels::MSG_WIZARD_JOB_BASS,
    }
}

/// A section's name in the form: its kind alone where the song has one section of the kind, else its kind and its
/// count among them.
pub(super) fn section_name(sections: &[Section], section: &Section) -> String {
    let kind = section.part.word();
    let of_kind = sections.iter().filter(|other| other.part == section.part).count();
    if of_kind == 1 {
        return kind.to_string();
    }
    named(
        labels::MSG_WIZARD_SECTION_NODE,
        &[(fill::PART, kind.into()), (fill::NUMBER, section.number.into())],
    )
}

/// The node of the Composition tab's tree that holds a kind of section's tune: a statement of the main idea where the
/// song starts or ends, else a melody.
pub(super) fn tune_node_name(part: SectionKind) -> String {
    let template = match part {
        SectionKind::Intro | SectionKind::Ending => labels::MSG_WIZARD_STATEMENT_NODE,
        SectionKind::Verse
        | SectionKind::PreChorus
        | SectionKind::Chorus
        | SectionKind::Bridge
        | SectionKind::Solo => labels::MSG_WIZARD_MELODY_NODE,
    };
    named(template, &[(fill::PART, part.word().into())])
}

/// A value shown with where it comes from.
pub(super) fn from(above: InheritedFrom, value: &str) -> String {
    InheritedLabel { value, above }.shown()
}

/// Names joined into one line of a summary.
pub(super) fn listed(names: &[String]) -> String {
    names.join(labels::MSG_WIZARD_LIST_JOIN)
}
