// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one table of the places a test starts from, on a set built by the operations a person's edits run.

use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::Document;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::objects::generators::chords::{ChordsMode, MODE};
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::new_generator::ADD_GENERATOR;
use llamatron_model::objects::groove::new_groove::ADD_GROOVE;
use llamatron_model::objects::scene::new_scene::INSERT_SCENE;
use llamatron_model::objects::setlist::pattern_groups::ADD_PATTERN;
use llamatron_model::objects::song::clip_patterns::{ADD_CLIP, ADD_TO_CLIP};
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_model::objects::song::ADD_TRACK;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_strings::labels::MSG_NEW_PATTERN_SOURCE_CHOICE;
use llamatron_strings::messages::MSG_NEW_PATTERN_CHOICE;

use crate::chord_dialog::home::ChordHome;
use crate::history::HistoryDirection;
use crate::navigation::focus::Focus;
use crate::navigation::page_address::PageAddress;
use crate::set_session::SetSession;
use crate::testing::constants::{
    BASS, CHORUS, DRUM_TRACK, EFFECT, EFFECTS, LEAD, MULTITAP, SECOND_SCENE, SOLO, TUNE,
};
use crate::testing::places::{effect_owner, progression, scene_id, track_id};

/// Where a case starts: Arrange; the patterns of main1's clip on scene-1, the cursor on the first; the first step of
/// that pattern, its Chord dialog or its Keyswitch dialog open; the only chord of the set's progression, its Chord dialog
/// open; main1's Instrument page; or the Keyswitch Map open on that page.
#[derive(Clone, Copy, Debug)]
pub enum CaseStart {
    Arrange,
    ClipPatterns,
    ChordDialog,
    ProgressionChordDialog,
    KeyswitchDialog,
    Instrument,
    KeyswitchMap,
}

impl CaseStart {
    /// The session at the start.
    pub(super) fn session(self) -> Option<SetSession> {
        let mut session = self.page()?;
        match self {
            CaseStart::ChordDialog => {
                let home = ChordHome::Step { pattern: TUNE.to_string(), step: 0 };
                session.pick_chord(home, ChordList::Quality);
            }
            CaseStart::ProgressionChordDialog => {
                let home = ChordHome::Progression { edited: progression(), chord: 0 };
                session.pick_chord(home, ChordList::Quality);
            }
            CaseStart::KeyswitchDialog => session.pick_keyswitches(TUNE, 0),
            CaseStart::KeyswitchMap => session.open_keyswitch_map(),
            CaseStart::Arrange | CaseStart::ClipPatterns | CaseStart::Instrument => {}
        }
        Some(session)
    }

    /// The session on the page of the start, no dialog open, a scene added and undone for Redo to add, what it plays
    /// running on a clock that does not move.
    pub fn page(self) -> Option<SetSession> {
        let mut session = SetSession::new(tests_set()?);
        session.playback.use_test_clock(&TestClock::default());
        add_scene(&mut session)?;
        session.step_history(HistoryDirection::Undo);
        let (track, scene) = (track_id(1)?, scene_id(1)?);
        session.navigation.open(match self {
            CaseStart::Arrange => return Some(session),
            CaseStart::ClipPatterns => PageAddress::Clip { track, scene },
            CaseStart::ChordDialog | CaseStart::KeyswitchDialog => PageAddress::pattern(TUNE),
            CaseStart::ProgressionChordDialog => PageAddress::OwnEditor(progression()),
            CaseStart::Instrument | CaseStart::KeyswitchMap => {
                PageAddress::Track { track, half: TrackHalf::Instrument }
            }
        });
        session.navigation.trail_mut().top_mut().cursor = match self {
            CaseStart::ClipPatterns => Some(Focus::Row(ListRowId::new(TUNE))),
            CaseStart::ChordDialog
            | CaseStart::ProgressionChordDialog
            | CaseStart::KeyswitchDialog => Some(Focus::GridCell),
            CaseStart::Arrange | CaseStart::Instrument | CaseStart::KeyswitchMap => None,
        };
        Some(session)
    }
}

/// The set every case starts from: scene-1 to scene-3; the melodic tracks main1 and main2 and the kit drum1; main1's
/// clips, of pattern-1, bass and lead on scene-1 and of pattern-1 on scene-2; the kit's clip of drum1-1 on scene-1; the
/// pattern solo, which no clip plays; groove-1 and scale-1; the Chords generator chords-1, its Mode Progression; and an
/// effect in each of the first two slots of main1's instrument.
fn tests_set() -> Option<Document> {
    let mut session = SetSession::new(Document::new_set().ok()?);
    let cell = |track, scene| {
        let place = ArrangePlace::Cell { scene: scene_id(scene)?, track: track_id(track)? };
        Some(Target::Arranged { place, is_playing: false })
    };
    let new_pattern = Answer::Word(MSG_NEW_PATTERN_SOURCE_CHOICE);
    let text = |name: &str| Answer::Text(name.to_string());
    let edits: Vec<(&'static Operation, Target, Vec<Answer>)> = vec![
        (&INSERT_SCENE, Target::NewScene { after: None }, Vec::new()),
        (&INSERT_SCENE, Target::NewScene { after: None }, Vec::new()),
        (&ADD_TRACK, Target::NewTrack { after: None, is_drums: false }, Vec::new()),
        (&ADD_TO_CLIP, cell(1, 1)?, vec![new_pattern.clone(), text(BASS)]),
        (&ADD_TO_CLIP, cell(1, 1)?, vec![new_pattern, text(LEAD)]),
        (&ADD_CLIP, cell(1, SECOND_SCENE)?, vec![Answer::Name(TUNE.to_string())]),
        (&ADD_CLIP, cell(DRUM_TRACK, 1)?, vec![Answer::Word(MSG_NEW_PATTERN_CHOICE)]),
        (&ADD_PATTERN, Target::Song, vec![text(SOLO)]),
        (&ADD_GROOVE, Target::Song, Vec::new()),
        (&ADD_GENERATOR, Target::Song, vec![Answer::Word(generators::CHORDS)]),
    ];
    for (operation, target, answers) in edits {
        session.run(operation, Request { target, answers })?;
    }
    let mode = Some(Data::text(ChordsMode::Progression.word()));
    session.edit(|scope, _| progression().rows.write(scope, MODE.id(), mode)).ok()?;
    put_effects(&mut session)?;
    Some(Document::new(session.document.setlist().clone(), None))
}

/// A scene added after the last.
pub(super) fn add_scene(session: &mut SetSession) -> Option<Outcome> {
    session.run(&INSERT_SCENE, Request::new(Target::NewScene { after: None }))
}

/// An effect put in each of the first two slots of main1's instrument.
fn put_effects(session: &mut SetSession) -> Option<()> {
    let half = TrackHalf::Instrument;
    session.navigation.open(PageAddress::Track { track: track_id(1)?, half });
    let owner = effect_owner(session)?;
    for (number, effect) in (1..).zip([CHORUS, MULTITAP]) {
        let block = Data::map_of(vec![(EFFECT, Data::text(effect))]);
        let changed = session.edit(|scope, _| {
            Ok(owner.change_in(scope, |sound| Some(Ok(sound.with_item(EFFECTS, number, block))))?)
        });
        changed.ok()?;
    }
    Some(())
}
