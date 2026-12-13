// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A visualizer showing over Arrange's clip area: its mode, when it began, when it last heard the notes, and the mode's
//! name, which shows for NAME_SECONDS each time it changes, by a key or by a mode of modes moving on.

use std::time::{Duration, Instant};

use super::{cycle, made, VisualizerDrawing};
use crate::prelude::*;
use crate::screen::constants::styles;
use crate::widgets::geometry::Size;

/// How long a mode's name shows when it changes.
const NAME_SECONDS: f64 = 8.0;
/// How often the page draws a frame while the visualizer shows.
pub(crate) const FRAME_INTERVAL: Duration = Duration::from_millis(50);
/// A name is shown with a space either side, in reverse video.
const NAME_PADDING: &str = " ";

/// Whether a mode has the screen some seconds after it began showing, in a take whose visualizer fills it: always, but
/// for Cycle, which takes turns with Arrange, Arrange first, each turn as long as one of Cycle's modes shows, so that
/// each of its turns shows the next mode.
fn has_screen_at(option: &str, seconds: f64) -> bool {
    if option != cycle::OPTION {
        return true;
    }
    let turn = (seconds / cycle::CYCLE_SECONDS) as u64;
    let arrange_and_visualizer = 2;
    turn % arrange_and_visualizer == 1
}

/// A visualizer showing: its mode, and what it needs to draw each frame.
pub(crate) struct RunningVisualizer {
    mode: Box<dyn VisualizerDrawing>,
    began: Instant,
    /// The player's clock when the mode last heard the notes, so that each frame hears what started since.
    heard_since: Option<f64>,
    /// The name last shown, and since when.
    name: String,
    name_since: Instant,
}

impl RunningVisualizer {
    /// A mode by its name in a set file, fresh, hidden naming the modes the set leaves out; None for a mode not built.
    pub(crate) fn of(option: &str, hidden: &[String]) -> Option<RunningVisualizer> {
        let mode = made(option, hidden)?;
        let name = mode.shown_name();
        let now = Instant::now();
        Some(RunningVisualizer { mode, began: now, heard_since: None, name, name_since: now })
    }

    /// The mode's name in a set file.
    pub(crate) fn option(&self) -> &'static str {
        self.mode.option()
    }

    /// Whether the visualizer has the screen now, in a take whose visualizer fills it (has_screen_at).
    pub(crate) fn has_screen(&self) -> bool {
        has_screen_at(self.option(), self.began.elapsed().as_secs_f64())
    }

    /// The lines of the frame for an area, from what the song playing has sounded since the last frame.
    pub(crate) fn frame(&mut self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let (heard_at, heard) =
            app.session.transport.heard(&app.session.document, self.heard_since);
        self.heard_since = heard_at;
        let now = self.began.elapsed().as_secs_f64();
        self.mode.frame(Size { width, height }, now, &heard)
    }

    /// The mode's name to show now, in reverse video with a space either side, for NAME_SECONDS after it changes; None
    /// after that.
    pub(crate) fn name_to_show(&mut self) -> Option<Text> {
        let name = self.mode.shown_name();
        if name != self.name {
            self.name = name;
            self.name_since = Instant::now();
        }
        if self.name_since.elapsed().as_secs_f64() >= NAME_SECONDS {
            return None;
        }
        Some(Text::styled(&format!("{NAME_PADDING}{}{NAME_PADDING}", self.name), styles::REVERSE))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::choices::constants::visualizers;

    use super::*;

    /// Cycle takes turns with Arrange, Arrange first, a turn as long as one of its modes shows; any other mode keeps
    /// the screen throughout.
    #[test]
    fn cycle_takes_turns_with_arrange_and_any_other_mode_keeps_the_screen() {
        let turn = cycle::CYCLE_SECONDS;
        let halfway = 0.5;
        let turns_before_the_third = 2.0;
        let arrange_first = halfway * turn;
        let visualizer_second = (1.0 + halfway) * turn;
        let arrange_third = (turns_before_the_third + halfway) * turn;
        assert!(!has_screen_at(cycle::OPTION, arrange_first));
        assert!(has_screen_at(cycle::OPTION, visualizer_second));
        assert!(!has_screen_at(cycle::OPTION, arrange_third));
        for seconds in [arrange_first, visualizer_second, arrange_third] {
            assert!(has_screen_at(visualizers::LAVA_LAMP, seconds));
        }
    }
}
