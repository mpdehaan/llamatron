// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Runs the command line's launch options: playing the song, showing a visualizer, and quitting on
//! its own. A recording starts this way, so that it needs no keys.

use std::time::{Duration, Instant};

#[cfg(test)]
use llamatron_model::objects::choices::constants::visualizers;

pub(crate) const SPLASH_SECONDS: f64 = 6.0;
const LEAD_IN: Duration = Duration::from_secs(1);
/// The last notes ring out during this time.
const LEAD_OUT: Duration = Duration::from_secs(2);
const HOLD: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartupOptions {
    pub(crate) autoplay: bool,
    pub(crate) quit_when_finished: bool,
    pub(crate) max_seconds: Option<f64>,
    pub(crate) visualizer: Option<String>,
    pub(crate) details: bool,
    pub(crate) for_recording: bool,
    pub(crate) interactive: bool,
    /// What a take is played through instead of the set's own instruments: text a MIDI output port's name holds, and
    /// each track's channel on it, as `1,1,2` or `1,-,3` lists them (take_routes).
    pub(crate) midi_port: Option<String>,
    pub(crate) track_assign: Option<String>,
    /// The audio output the set's own sound goes to, by its name, such as a loopback device a recording records.
    pub(crate) sound_output: Option<String>,
}

impl StartupOptions {
    pub(crate) fn plays(&self) -> bool {
        (self.autoplay
            || self.quit_when_finished
            || self.visualizer.is_some()
            || self.for_recording)
            && !self.interactive
    }

    pub(crate) fn opens_arrange(&self) -> bool {
        self.plays() || self.details || self.for_recording
    }

    /// Whether the visualizer fills the whole window: in a take that plays by itself, never a performed one, which
    /// needs Arrange to be played from.
    pub(crate) fn fills_screen(&self) -> bool {
        self.for_recording && !self.interactive && self.visualizer.is_some()
    }

    fn quits_when_done(&self) -> bool {
        self.quit_when_finished || self.for_recording
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum LaunchPhase {
    Opening(Instant),
    LeadIn(Instant),
    Running,
    LeadOut(Instant),
    Closing(Instant),
    Holding(Instant),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LaunchAction {
    Title { elapsed: f64, seconds: f64 },
    Tracker,
    Start,
    Quit,
}

pub(crate) struct LaunchProgress {
    launch: StartupOptions,
    started: Instant,
    phase: LaunchPhase,
    has_played: bool,
    lead_out: Duration,
}

impl LaunchProgress {
    pub(crate) fn new(launch: StartupOptions) -> LaunchProgress {
        let now = Instant::now();
        let phase =
            if launch.for_recording { LaunchPhase::Opening(now) } else { LaunchPhase::Running };
        LaunchProgress { launch, started: now, phase, has_played: false, lead_out: LEAD_OUT }
    }

    pub(crate) fn tick(&mut self, playing: bool, on_arrange: bool) -> LaunchAction {
        let now = Instant::now();
        if let Some(max_seconds) = self.launch.max_seconds {
            if now.duration_since(self.started) >= Duration::from_secs_f64(max_seconds.max(0.0)) {
                return LaunchAction::Quit;
            }
        }
        let title_duration = Duration::from_secs_f64(SPLASH_SECONDS);
        let title = |since: Instant| LaunchAction::Title {
            elapsed: now.duration_since(since).as_secs_f64(),
            seconds: SPLASH_SECONDS,
        };
        match self.phase {
            LaunchPhase::Opening(since) if now.duration_since(since) < title_duration => {
                title(since)
            }
            LaunchPhase::Opening(_) => {
                self.phase = if self.launch.plays() {
                    LaunchPhase::LeadIn(now)
                } else {
                    LaunchPhase::Running
                };
                LaunchAction::Start
            }
            LaunchPhase::LeadIn(since) if now.duration_since(since) < LEAD_IN => {
                LaunchAction::Tracker
            }
            LaunchPhase::LeadIn(_) => {
                self.phase = LaunchPhase::Running;
                LaunchAction::Start
            }
            LaunchPhase::Running => self.tick_while_running(now, playing, on_arrange),
            LaunchPhase::LeadOut(since) if now.duration_since(since) < self.lead_out => {
                LaunchAction::Tracker
            }
            LaunchPhase::LeadOut(_) if self.launch.for_recording => {
                self.phase = LaunchPhase::Closing(now);
                title(now)
            }
            LaunchPhase::LeadOut(_) => LaunchAction::Quit,
            LaunchPhase::Closing(since) if now.duration_since(since) < title_duration => {
                title(since)
            }
            LaunchPhase::Closing(_) => {
                self.phase = LaunchPhase::Holding(now);
                LaunchAction::Title { elapsed: SPLASH_SECONDS, seconds: SPLASH_SECONDS }
            }
            LaunchPhase::Holding(since) if now.duration_since(since) < HOLD => {
                LaunchAction::Title { elapsed: SPLASH_SECONDS, seconds: SPLASH_SECONDS }
            }
            LaunchPhase::Holding(_) => LaunchAction::Quit,
        }
    }

    fn tick_while_running(
        &mut self,
        now: Instant,
        playing: bool,
        on_arrange: bool,
    ) -> LaunchAction {
        if playing {
            self.has_played = true;
            return LaunchAction::Tracker;
        }
        let has_ended = self.has_played || (self.launch.interactive && !on_arrange);
        if self.launch.quits_when_done() && has_ended {
            self.phase = LaunchPhase::LeadOut(now);
        }
        LaunchAction::Tracker
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quitting_when_finished_waits_for_the_song_to_play_and_stop() {
        let launch = StartupOptions { quit_when_finished: true, ..StartupOptions::default() };
        let mut progress = LaunchProgress::new(launch);
        progress.lead_out = Duration::ZERO;
        assert_eq!(progress.tick(false, true), LaunchAction::Tracker, "nothing has played yet");
        assert_eq!(progress.tick(true, true), LaunchAction::Tracker, "the song plays");
        assert_eq!(
            progress.tick(false, true),
            LaunchAction::Tracker,
            "the song has stopped and rings out"
        );
        assert_eq!(progress.tick(false, true), LaunchAction::Quit, "its lead-out has passed");
    }

    #[test]
    fn each_launch_plays_and_opens_as_its_flags_say() {
        let recording = StartupOptions { for_recording: true, ..StartupOptions::default() };
        assert!(matches!(
            LaunchProgress::new(recording.clone()).tick(false, false),
            LaunchAction::Title { .. }
        ));
        let interactive =
            StartupOptions { for_recording: true, interactive: true, ..StartupOptions::default() };
        let visual = StartupOptions {
            visualizer: Some(visualizers::LAVA_LAMP.to_string()),
            ..StartupOptions::default()
        };
        let details = StartupOptions { details: true, ..StartupOptions::default() };
        for (launch, plays, opens_arrange) in [
            (recording, true, true),
            (interactive, false, true),
            (visual, true, true),
            (details, false, true),
        ] {
            assert_eq!(
                (launch.plays(), launch.opens_arrange()),
                (plays, opens_arrange),
                "{launch:?}"
            );
        }
    }

    /// A take's visualizer fills the window when the take plays by itself, never when it is performed or shows clips.
    #[test]
    fn a_takes_visualizer_fills_the_window_only_when_the_take_plays_by_itself() {
        let visualizer = Some(visualizers::LAVA_LAMP.to_string());
        let take = StartupOptions {
            for_recording: true,
            visualizer: visualizer.clone(),
            ..StartupOptions::default()
        };
        let performed = StartupOptions { interactive: true, ..take.clone() };
        let clips = StartupOptions { for_recording: true, ..StartupOptions::default() };
        let tracker = StartupOptions { visualizer, ..StartupOptions::default() };
        assert!(take.fills_screen());
        for launch in [performed, clips, tracker] {
            assert!(!launch.fills_screen(), "{launch:?}");
        }
    }
}
