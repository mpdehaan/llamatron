// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sets that page tests start from, and ways to open a page by pressing keys.

use crate::document::Document;
use crate::keybindings::{
    ArrangePage as ArrangeKeys, Binding, MainPage as MainKeys, SongsPage as SongsKeys,
};
use crate::main::tracker::Tracker;
use crate::testing::screen_reader::{go_to_cell, press};
use crate::testing::sets::read_set;

pub(crate) struct Scenario {
    file: &'static str,
}

impl Scenario {
    pub(crate) const ONE_CLIP: Scenario = Scenario {
        file: "pages/one_clip_set.yml",
    };
    pub(crate) const CLIP_OF_TWO_PATTERNS: Scenario = Scenario {
        file: "pages/clip_of_two_patterns.yml",
    };
    pub(crate) const GRAB_FROM_THE_LEAD: Scenario = Scenario {
        file: "pages/grab_into_a_circle.yml",
    };
    pub(crate) const REPEATING_CLIP: Scenario = Scenario {
        file: "pages/repeating_clip_and_another_pattern.yml",
    };

    pub(crate) const TWO_TRACKS: Scenario = Scenario {
        file: "pages/two_track_set.yml",
    };
    pub(crate) const FOUR_SCALES: Scenario = Scenario {
        file: "pages/four_scales.yml",
    };
    pub(crate) const TWO_SCENES: Scenario = Scenario {
        file: "pages/two_scene_set.yml",
    };
    pub(crate) const EVERY_CLIP_LOOPS: Scenario = Scenario {
        file: "refused/every_clip_loops.yml",
    };

    pub(crate) const TWO_BY_TWO: Scenario = Scenario {
        file: "pages/two_by_two_set.yml",
    };
    pub(crate) const DRUMS_FIRST: Scenario = Scenario {
        file: "pages/drums_first_set.yml",
    };
    pub(crate) const DRUMS_ONLY: Scenario = Scenario {
        file: "pages/drums_only_set.yml",
    };
    pub(crate) const FOUR_CLIP_SCENE: Scenario = Scenario {
        file: "pages/four_clip_scene.yml",
    };
    pub(crate) const CLIP_AND_A_GENERATOR: Scenario = Scenario {
        file: "pages/clip_and_a_generator.yml",
    };
    pub(crate) const ONE_DRAW_STEPPING: Scenario = Scenario {
        file: "pages/one_draw_stepping.yml",
    };
    pub(crate) const PENTATONIC_UNDER_MAJOR: Scenario = Scenario {
        file: "pages/pentatonic_pattern_under_major.yml",
    };
    pub(crate) const TWO_SONGS: Scenario = Scenario {
        file: "pages/two_songs_set.yml",
    };
    pub(crate) const MIXED_KINDS: Scenario = Scenario {
        file: "pages/mixed_kinds_set.yml",
    };
    pub(crate) const GENERATORS_WITH_CELLS: Scenario = Scenario {
        file: "pages/generators_with_cells.yml",
    };
    pub(crate) const KITS: Scenario = Scenario {
        file: "pages/kits.yml",
    };
    pub(crate) const GROUPED_PATTERNS: Scenario = Scenario {
        file: "pages/grouped_patterns.yml",
    };

    pub(crate) fn open(&self) -> Tracker {
        Tracker::new(Document::new(read_set(self.file), None))
    }

    fn opened_from_main(&self, opening: &'static Binding) -> Tracker {
        let mut tracker = self.open();
        press(&mut tracker, opening);
        tracker
    }

    pub(crate) fn on_arrange(&self) -> Tracker {
        self.opened_from_main(&MainKeys::ARRANGE)
    }

    pub(crate) fn on_songs(&self) -> Tracker {
        self.opened_from_main(&MainKeys::SONGS)
    }

    pub(crate) fn on_patterns(&self) -> Tracker {
        self.opened_from_main(&MainKeys::PATTERNS)
    }

    pub(crate) fn on_draws(&self) -> Tracker {
        self.opened_from_main(&MainKeys::DRAWS)
    }

    pub(crate) fn on_wizard(&self) -> Tracker {
        self.opened_from_main(&MainKeys::WIZARD)
    }

    pub(crate) fn on_generators(&self) -> Tracker {
        self.opened_from_main(&MainKeys::GENERATORS)
    }

    pub(crate) fn on_song(&self) -> Tracker {
        let mut tracker = self.on_songs();
        press(&mut tracker, &SongsKeys::SETTINGS);
        tracker
    }

    pub(crate) fn on_clip(&self, scene: &str, track: &str) -> Tracker {
        self.opened_from_arrange((scene, track), &ArrangeKeys::EDIT_CLIP)
    }

    pub(crate) fn on_clip_pattern(&self, scene: &str, track: &str) -> Tracker {
        self.opened_from_arrange((scene, track), &ArrangeKeys::OPEN_PATTERN)
    }

    pub(crate) fn on_scene(&self, scene: &str) -> Tracker {
        self.opened_from_arrange((scene, scene), &ArrangeKeys::SCENE_SETTINGS)
    }

    pub(crate) fn on_track(&self, track: &str) -> Tracker {
        self.opened_from_arrange((track, track), &ArrangeKeys::TRACK_SETTINGS)
    }

    pub(crate) fn with_scene_pasted_below(&self, scene: &str, below: &str) -> Tracker {
        let mut tracker = self.on_arrange();
        go_to_cell(&mut tracker, scene, scene);
        press(&mut tracker, &ArrangeKeys::CUT_SCENE);
        go_to_cell(&mut tracker, below, below);
        press(&mut tracker, &ArrangeKeys::PASTE);
        tracker
    }

    fn opened_from_arrange(
        &self,
        (line_of, column_of): (&str, &str),
        opening: &'static Binding,
    ) -> Tracker {
        let mut tracker = self.on_arrange();
        go_to_cell(&mut tracker, line_of, column_of);
        press(&mut tracker, opening);
        tracker.process_requests();
        tracker
    }
}
