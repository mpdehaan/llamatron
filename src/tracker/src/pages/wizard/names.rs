// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the song wizard's page shows for the wizard's arcs, kinds of player, jobs and sections.

use llamatron_names::fill;
use llamatron_strings::{labels, named};
use llamatron_wizard::band::{Job, PlayerType};
use llamatron_wizard::chart::{Part, Section};
use llamatron_wizard::energy::Arc;

use crate::widgets::controls::from_above::{Above, FromAbove};

pub(super) fn arc_name(arc: Arc) -> &'static str {
    match arc {
        Arc::RisingInSteps => labels::MSG_WIZARD_ARC_RISING_IN_STEPS,
        Arc::OneLongClimb => labels::MSG_WIZARD_ARC_ONE_LONG_CLIMB,
        Arc::BigStart => labels::MSG_WIZARD_ARC_BIG_START,
        Arc::LoudChoruses => labels::MSG_WIZARD_ARC_LOUD_CHORUSES,
        Arc::PlayerEachSection => labels::MSG_WIZARD_ARC_PLAYER_EACH_SECTION,
        Arc::BuildAndDropTwice => labels::MSG_WIZARD_ARC_BUILD_AND_DROP_TWICE,
        Arc::OneLongBreakdown => labels::MSG_WIZARD_ARC_ONE_LONG_BREAKDOWN,
        Arc::PeakAndQuietClose => labels::MSG_WIZARD_ARC_PEAK_AND_QUIET_CLOSE,
        Arc::SwellAndFade => labels::MSG_WIZARD_ARC_SWELL_AND_FADE,
        Arc::Level => labels::MSG_WIZARD_ARC_LEVEL,
    }
}

pub(super) fn type_name(player_type: PlayerType) -> &'static str {
    match player_type {
        PlayerType::Anchors => labels::MSG_WIZARD_TYPE_ANCHORS,
        PlayerType::Busy => labels::MSG_WIZARD_TYPE_BUSY,
        PlayerType::Melodic => labels::MSG_WIZARD_TYPE_MELODIC,
        PlayerType::LeavesMostOut => labels::MSG_WIZARD_TYPE_LEAVES_MOST_OUT,
        PlayerType::ShowsOff => labels::MSG_WIZARD_TYPE_SHOWS_OFF,
    }
}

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
    let kind = section.part.section_kind();
    let of_kind = sections
        .iter()
        .filter(|other| other.part == section.part)
        .count();
    if of_kind == 1 {
        return kind.to_string();
    }
    named(
        labels::MSG_WIZARD_SECTION_NODE,
        &[
            (fill::PART, kind.into()),
            (fill::NUMBER, section.number.into()),
        ],
    )
}

/// The node of the Composition tab's tree that holds a kind of section's tune: a statement of the main idea where the
/// song starts or ends, else a melody.
pub(super) fn tune_node_name(part: Part) -> String {
    let template = match part {
        Part::Intro | Part::Ending => labels::MSG_WIZARD_STATEMENT_NODE,
        Part::Verse | Part::PreChorus | Part::Chorus | Part::Bridge | Part::Solo => {
            labels::MSG_WIZARD_MELODY_NODE
        }
    };
    named(template, &[(fill::PART, part.section_kind().into())])
}

/// A value shown with where it comes from.
pub(super) fn from(above: Above, value: &str) -> String {
    FromAbove { value, above }.shown()
}

/// Names joined into one line of a summary.
pub(super) fn listed(names: &[String]) -> String {
    names.join(labels::MSG_WIZARD_LIST_JOIN)
}
