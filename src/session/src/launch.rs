// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The launch the command line asks for, as the text UI ran it: the song played from its first scene as the program
//! opens, and the program quitting on its own once the song has played and rung out, or after so many seconds, so that
//! a recording needs no keys; a recording's song waits for a cue, given as its recorder starts. Its clock is the one
//! each tick gives, so that a test steps it by hand.

use std::time::{Duration, Instant};

use llamatron_model::objects::song::endless_scenes::loop_error_lines;
use llamatron_strings::text::messages::MSG_LINE_JOIN;

use crate::error::SessionError;
use crate::navigation::page_address::PageAddress;
use crate::set_session::SetSession;

/// How long a recording's take waits on Arrange, once cued, before the song starts.
const LEAD_IN: Duration = Duration::from_secs(1);
/// How long the last notes ring out once the song has stopped, before the program quits.
const LEAD_OUT: Duration = Duration::from_secs(2);

/// The launch options of the command line: `--autoplay` plays the song; `--autoplay-quit-when-finished` plays it and
/// quits once it has stopped; `--max-seconds` quits after so many seconds whatever plays; `--launch-for-recording`
/// plays it after a lead-in and quits once it has stopped; `--interactive`, with a recording, plays nothing and quits
/// once the person has played and stopped, or left Arrange.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaunchOptions {
    pub autoplay: bool,
    pub quit_when_finished: bool,
    pub max_seconds: Option<f64>,
    pub for_recording: bool,
    pub interactive: bool,
}

/// What a tick of the launch asks of the program: nothing, or that it quit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchStep {
    GoOn,
    Quit,
}

/// Where the launch stands: a recording waiting for its cue, waiting to start the song, the song's time, or its last
/// notes ringing out.
#[derive(Clone, Copy, Debug, PartialEq)]
enum LaunchPhase {
    Cue,
    LeadIn(Instant),
    Running,
    LeadOut(Instant),
}

/// A launch under way: its options, when it began, where it stands, and whether anything has played yet.
#[derive(Clone, Debug)]
pub struct LaunchProgress {
    launch: LaunchOptions,
    started: Instant,
    phase: LaunchPhase,
    has_played: bool,
}

impl LaunchOptions {
    /// Whether the launch plays the song on its own.
    fn plays(&self) -> bool {
        (self.autoplay || self.quit_when_finished || self.for_recording) && !self.interactive
    }

    /// Whether the launch quits once the song has ended.
    fn quits_when_done(&self) -> bool {
        self.quit_when_finished || self.for_recording
    }

    /// Whether any launch option was given, which needs a set to play.
    pub fn is_asked(&self) -> bool {
        *self != LaunchOptions::default()
    }
}

impl LaunchProgress {
    /// The launch begun at `now`: a recording that plays waits for its cue, any other song to play starts at the first
    /// tick.
    pub fn new(launch: LaunchOptions, now: Instant) -> LaunchProgress {
        let phase = match (launch.plays(), launch.for_recording) {
            (true, true) => LaunchPhase::Cue,
            (true, false) => LaunchPhase::LeadIn(now),
            (false, _) => LaunchPhase::Running,
        };
        LaunchProgress { launch, started: now, phase, has_played: false }
    }
}

impl SetSession {
    /// Begin the launch the command line asks for; a recording that plays on its own is refused where a scene of the
    /// song would never end, with the lines Play would refuse it with.
    pub fn begin_launch(
        &mut self,
        launch: LaunchOptions,
        now: Instant,
    ) -> Result<(), SessionError> {
        if launch.for_recording && launch.plays() {
            let lines = loop_error_lines(self.document.setlist(), self.document.song());
            if !lines.is_empty() {
                return Err(SessionError::new(lines.join(MSG_LINE_JOIN)));
            }
        }
        self.launch = Some(LaunchProgress::new(launch, now));
        Ok(())
    }

    /// Whether the launch is a recording waiting for its cue, so that the take starts only once its recorder runs.
    pub fn is_launch_waiting_for_cue(&self) -> bool {
        self.launch.as_ref().is_some_and(|progress| progress.phase == LaunchPhase::Cue)
    }

    /// The cue of a recording at `now`: its lead-in begins. Nothing where the launch waits for no cue.
    pub fn cue_launch(&mut self, now: Instant) {
        if let Some(progress) =
            self.launch.as_mut().filter(|progress| progress.phase == LaunchPhase::Cue)
        {
            progress.phase = LaunchPhase::LeadIn(now + LEAD_IN);
        }
    }

    /// The launch at `now`: the song started once its lead-in has passed, and the program asked to quit once its
    /// seconds are up, or once the song has played and rung out where the launch quits when done.
    pub fn tick_launch(&mut self, now: Instant) -> LaunchStep {
        let is_playing = self.playback.is_playing();
        let is_on_arrange = self.navigation.trail().top().address == PageAddress::Arrange;
        let Some(progress) = self.launch.as_mut() else {
            return LaunchStep::GoOn;
        };
        // Seconds too many for a duration never come up.
        let max = progress
            .launch
            .max_seconds
            .map(|seconds| Duration::try_from_secs_f64(seconds.max(0.0)).unwrap_or(Duration::MAX));
        if max.is_some_and(|max| now.duration_since(progress.started) >= max) {
            return LaunchStep::Quit;
        }
        match progress.phase {
            LaunchPhase::Cue => LaunchStep::GoOn,
            LaunchPhase::LeadIn(until) if now < until => LaunchStep::GoOn,
            LaunchPhase::LeadIn(_) => {
                progress.phase = LaunchPhase::Running;
                let started = self.play_from_first_scene();
                self.say_started(started);
                LaunchStep::GoOn
            }
            LaunchPhase::Running => {
                progress.has_played |= is_playing;
                let has_ended = !is_playing
                    && (progress.has_played || (progress.launch.interactive && !is_on_arrange));
                if progress.launch.quits_when_done() && has_ended {
                    progress.phase = LaunchPhase::LeadOut(now + LEAD_OUT);
                }
                LaunchStep::GoOn
            }
            LaunchPhase::LeadOut(until) if now < until => LaunchStep::GoOn,
            LaunchPhase::LeadOut(_) => LaunchStep::Quit,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use llamatron_core::editing::described::HasSettings as _;
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::objects::clip::LOOP;
    use llamatron_model::pages::track_half::TrackHalf;
    use llamatron_strings::text::errors::ERR_LOOP_SCENES_INTRO;

    use super::{LaunchOptions, LaunchStep, LEAD_IN, LEAD_OUT};
    use crate::navigation::page_address::PageAddress;
    use crate::set_session::SetSession;

    /// A moment shorter than any of the launch's waits.
    const MOMENT: Duration = Duration::from_millis(10);

    /// A session on the test set with a launch begun at `start`.
    fn launched(launch: LaunchOptions, start: Instant) -> SetSession {
        let mut session = SetSession::new(empty_set());
        session.begin_launch(launch, start).expect("the test set's song ends");
        session
    }

    /// The song plays and stops, then rings out for the lead-out before the program quits.
    fn assert_quits_after_lead_out(session: &mut SetSession, stopped: Instant) {
        session.stop();
        assert_eq!(session.tick_launch(stopped), LaunchStep::GoOn, "the song has stopped");
        let ringing = stopped + LEAD_OUT - MOMENT;
        assert_eq!(session.tick_launch(ringing), LaunchStep::GoOn, "its last notes ring out");
        assert_eq!(
            session.tick_launch(stopped + LEAD_OUT),
            LaunchStep::Quit,
            "the lead-out has passed"
        );
    }

    #[test]
    fn no_launch_plays_nothing_and_never_quits() {
        let start = Instant::now();
        let mut session = launched(LaunchOptions::default(), start);
        assert_eq!(session.tick_launch(start + LEAD_OUT + LEAD_IN), LaunchStep::GoOn);
        assert!(!session.playback.is_playing());
    }

    #[test]
    fn autoplay_plays_the_song_at_once_and_never_quits_by_itself() {
        let start = Instant::now();
        let mut session =
            launched(LaunchOptions { autoplay: true, ..LaunchOptions::default() }, start);
        assert_eq!(session.tick_launch(start), LaunchStep::GoOn);
        assert!(session.playback.is_playing(), "the song plays from the first tick");
        session.stop();
        let later = start + LEAD_OUT + LEAD_IN;
        assert_eq!(session.tick_launch(later), LaunchStep::GoOn);
        assert_eq!(session.tick_launch(later + LEAD_OUT), LaunchStep::GoOn, "it stays open");
    }

    #[test]
    fn quitting_when_finished_waits_for_the_song_to_play_stop_and_ring_out() {
        let start = Instant::now();
        let launch = LaunchOptions { quit_when_finished: true, ..LaunchOptions::default() };
        let mut session = launched(launch, start);
        session.tick_launch(start);
        assert!(session.playback.is_playing());
        assert_eq!(session.tick_launch(start + MOMENT), LaunchStep::GoOn, "the song plays");
        assert_quits_after_lead_out(&mut session, start + LEAD_IN);
    }

    #[test]
    fn a_recording_waits_for_its_cue_however_long() {
        let start = Instant::now();
        let mut session =
            launched(LaunchOptions { for_recording: true, ..LaunchOptions::default() }, start);
        assert!(session.is_launch_waiting_for_cue());
        let an_hour = 3600;
        let long_after = start + Duration::from_secs(an_hour);
        assert_eq!(session.tick_launch(long_after), LaunchStep::GoOn);
        assert!(!session.playback.is_playing(), "nothing plays before the cue");
        assert!(session.is_launch_waiting_for_cue());
    }

    #[test]
    fn a_recording_once_cued_waits_for_its_lead_in_then_plays_and_quits_once_rung_out() {
        let start = Instant::now();
        let mut session =
            launched(LaunchOptions { for_recording: true, ..LaunchOptions::default() }, start);
        let cued = start + LEAD_OUT;
        session.cue_launch(cued);
        assert!(!session.is_launch_waiting_for_cue());
        assert_eq!(session.tick_launch(cued + LEAD_IN - MOMENT), LaunchStep::GoOn);
        assert!(!session.playback.is_playing(), "Arrange waits through the lead-in");
        session.tick_launch(cued + LEAD_IN);
        assert!(session.playback.is_playing(), "the song starts once the lead-in has passed");
        session.tick_launch(cued + LEAD_IN + MOMENT);
        assert_quits_after_lead_out(&mut session, cued + LEAD_IN + LEAD_IN);
    }

    /// Only a recording that plays waits for a cue; a cue to any other launch changes nothing.
    #[test]
    fn a_launch_that_is_not_a_playing_recording_waits_for_no_cue() {
        let start = Instant::now();
        let interactive =
            LaunchOptions { for_recording: true, interactive: true, ..LaunchOptions::default() };
        let autoplay = LaunchOptions { autoplay: true, ..LaunchOptions::default() };
        for launch in [LaunchOptions::default(), autoplay.clone(), interactive] {
            let session = launched(launch, start);
            assert!(!session.is_launch_waiting_for_cue());
        }
        let mut session = launched(autoplay, start);
        session.cue_launch(start);
        assert_eq!(session.tick_launch(start), LaunchStep::GoOn);
        assert!(session.playback.is_playing(), "autoplay plays at the first tick, cued or not");
    }

    #[test]
    fn an_interactive_recording_plays_nothing_and_ends_once_arrange_is_left() {
        let start = Instant::now();
        let launch =
            LaunchOptions { for_recording: true, interactive: true, ..LaunchOptions::default() };
        let mut session = launched(launch, start);
        let waited = start + LEAD_IN + LEAD_OUT;
        assert_eq!(session.tick_launch(waited), LaunchStep::GoOn);
        assert!(!session.playback.is_playing(), "the person starts the song");
        let track = session.document.song().track_ids()[0];
        session.navigation.open(PageAddress::Track { track, half: TrackHalf::Track });
        assert_eq!(session.tick_launch(waited), LaunchStep::GoOn, "Arrange is left");
        assert_eq!(session.tick_launch(waited + LEAD_OUT), LaunchStep::Quit);
    }

    #[test]
    fn max_seconds_quits_once_its_seconds_are_up_whatever_plays() {
        let start = Instant::now();
        let seconds = 3.0;
        let launch = LaunchOptions {
            autoplay: true,
            max_seconds: Some(seconds),
            ..LaunchOptions::default()
        };
        let mut session = launched(launch, start);
        let up = start + Duration::from_secs_f64(seconds);
        assert_eq!(session.tick_launch(up - MOMENT), LaunchStep::GoOn);
        assert!(session.playback.is_playing());
        assert_eq!(session.tick_launch(up), LaunchStep::Quit);
    }

    /// A recording of a song with a scene whose every clip loops would never end, so the launch is refused with the
    /// lines Play refuses it with.
    #[test]
    fn a_recording_of_a_song_that_never_ends_is_refused() {
        let mut document = empty_set();
        let song = document.current_song_name().to_string();
        document.change_set(|setlist| {
            let song = setlist.song_mut(&song).expect("the current song");
            let track = song.track_ids()[0];
            let scene = song.scene_mut(0).expect("the song's first scene");
            let clip = scene.clip_slot_mut(track).expect("the first track's clip");
            clip.set(&LOOP, Some(true)).expect("a clip loops");
        });
        let mut session = SetSession::new(document);
        let launch = LaunchOptions { for_recording: true, ..LaunchOptions::default() };
        let refused = session.begin_launch(launch, Instant::now()).unwrap_err().into_message();
        assert!(refused.starts_with(ERR_LOOP_SCENES_INTRO), "{refused}");
    }
}
