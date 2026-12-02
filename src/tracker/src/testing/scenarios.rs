// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sets the page tests start from, each named for what it holds, and the one way a test opens a page on one: from
//! the main screen, by the keys a person presses, so that tests of the same thing start alike and a page is tested
//! as a person reaches it.

use crate::document::Document;
use crate::keybindings::{
    ArrangePage as ArrangeKeys, Binding, MainPage as MainKeys, SongsPage as SongsKeys,
};
use crate::main::tracker::Tracker;
use crate::testing::screen_reader::{go_to_cell, press};
use crate::testing::sets::read_set;

/// A set a page test starts from, by its folder and file among the tests' sets.
pub(crate) struct Scenario {
    file: &'static str,
}

impl Scenario {
    /// A song of one track, lead, whose one scene, one, plays the pattern tune.
    pub(crate) const ONE_CLIP: Scenario = Scenario {
        file: "pages/one_clip_set.yml",
    };
    /// A song whose lead clip in the scene one plays tune then hook, the set also holding bridge and the drum
    /// pattern beat.
    pub(crate) const CLIP_OF_TWO_PATTERNS: Scenario = Scenario {
        file: "pages/clip_of_two_patterns.yml",
    };
    /// A song of two tracks whose bass clip in the scene one grabs from the lead.
    pub(crate) const GRAB_FROM_THE_LEAD: Scenario = Scenario {
        file: "pages/grab_into_a_circle.yml",
    };
    /// A song whose lead clip in the scene one plays tune four times, beside a pattern other.
    pub(crate) const REPEATING_CLIP: Scenario = Scenario {
        file: "pages/repeating_clip_and_another_pattern.yml",
    };

    /// A song of two tracks, bass and lead, and one scene, one.
    pub(crate) const TWO_TRACKS: Scenario = Scenario {
        file: "pages/two_track_set.yml",
    };
    /// A set of four instruments, in the file's order: sampled, away, here and unused.
    pub(crate) const FOUR_INSTRUMENTS: Scenario = Scenario {
        file: "pages/silent_instruments.yml",
    };
    /// A song of two scenes, intro and verse.
    pub(crate) const TWO_SCENES: Scenario = Scenario {
        file: "pages/two_scene_set.yml",
    };
    /// A song whose one scene, one, cannot be played, since its every clip loops.
    pub(crate) const EVERY_CLIP_LOOPS: Scenario = Scenario {
        file: "refused/every_clip_loops.yml",
    };

    /// A song of two tracks, lead and bass, and two scenes, verse and chorus, with tune on lead in the verse alone.
    pub(crate) const TWO_BY_TWO: Scenario = Scenario {
        file: "pages/two_by_two_set.yml",
    };
    /// A song whose file holds a drum track, kick, before its melodic ones, lead and bass, with a drum pattern beat on
    /// kick and a melodic pattern tune on lead in the verse.
    pub(crate) const DRUMS_FIRST: Scenario = Scenario {
        file: "pages/drums_first_set.yml",
    };
    /// A song of drum tracks alone, kick and hat, and one scene, verse.
    pub(crate) const DRUMS_ONLY: Scenario = Scenario {
        file: "pages/drums_only_set.yml",
    };
    /// A song of four tracks, lead first, each with a clip of tune in its one scene, verse: more details than Scene
    /// View's sidebar shows on a short screen.
    pub(crate) const FOUR_CLIP_SCENE: Scenario = Scenario {
        file: "pages/four_clip_scene.yml",
    };
    /// A song of one clip, with a generator the set holds that no clip runs yet.
    pub(crate) const CLIP_AND_A_GENERATOR: Scenario = Scenario {
        file: "pages/clip_and_a_generator.yml",
    };
    /// A set whose one pattern draws AD on each of its four steps, AD running forward through four slots.
    pub(crate) const ONE_DRAW_STEPPING: Scenario = Scenario {
        file: "pages/one_draw_stepping.yml",
    };
    /// A song whose lead clip in the scene one plays tune, written for a scale of five notes, under C major, of seven.
    pub(crate) const PENTATONIC_UNDER_MAJOR: Scenario = Scenario {
        file: "pages/pentatonic_pattern_under_major.yml",
    };
    /// A set of two songs, first and second, first current.
    pub(crate) const TWO_SONGS: Scenario = Scenario {
        file: "pages/two_songs_set.yml",
    };
    /// A set of one song with generators of three kinds, named so that their order by name mixes the kinds.
    pub(crate) const MIXED_KINDS: Scenario = Scenario {
        file: "pages/mixed_kinds_set.yml",
    };
    /// A set of shapes whose Density starts at 10% and lasts the shortest length, a musician with a setting for the verse,
    /// the song's one kind of section, and the drift climb, which writes nothing.
    pub(crate) const GENERATORS_WITH_CELLS: Scenario = Scenario {
        file: "pages/generators_with_cells.yml",
    };
    /// Two groups of patterns, bass and leads, the leads holding hook and tune, and a pattern in no group.
    pub(crate) const GROUPED_PATTERNS: Scenario = Scenario {
        file: "pages/grouped_patterns.yml",
    };

    /// The tracker on the main screen, the scenario's set open and unsaved.
    pub(crate) fn open(&self) -> Tracker {
        Tracker::new(Document::new(read_set(self.file), None))
    }

    /// A page a key of the main screen opens, opened from it.
    fn opened_from_main(&self, opening: &'static Binding) -> Tracker {
        let mut tracker = self.open();
        press(&mut tracker, opening);
        tracker
    }

    /// Arrange, opened from the main screen.
    pub(crate) fn on_arrange(&self) -> Tracker {
        self.opened_from_main(&MainKeys::ARRANGE)
    }

    /// The Songs page, opened from the main screen.
    pub(crate) fn on_songs(&self) -> Tracker {
        self.opened_from_main(&MainKeys::SONGS)
    }

    /// The Patterns page, opened from the main screen.
    pub(crate) fn on_patterns(&self) -> Tracker {
        self.opened_from_main(&MainKeys::PATTERNS)
    }

    /// The Draws page, opened from the main screen.
    pub(crate) fn on_draws(&self) -> Tracker {
        self.opened_from_main(&MainKeys::DRAWS)
    }

    /// The Generators page, opened from the main screen.
    pub(crate) fn on_generators(&self) -> Tracker {
        self.opened_from_main(&MainKeys::GENERATORS)
    }

    /// The Song page of the set's first song, opened from the Songs page with the cursor on the song.
    pub(crate) fn on_song(&self) -> Tracker {
        let mut tracker = self.on_songs();
        press(&mut tracker, &SongsKeys::SETTINGS);
        tracker
    }

    /// The clip page of a track's clip in a scene, opened from Arrange with the cursor on the clip.
    pub(crate) fn on_clip(&self, scene: &str, track: &str) -> Tracker {
        self.opened_from_arrange((scene, track), &ArrangeKeys::EDIT_CLIP)
    }

    /// The pattern editor on the pattern of a track's clip in a scene, opened from Arrange with the cursor on the clip.
    pub(crate) fn on_clip_pattern(&self, scene: &str, track: &str) -> Tracker {
        self.opened_from_arrange((scene, track), &ArrangeKeys::OPEN_PATTERN)
    }

    /// The scene page of a scene, opened from Arrange with the cursor on the scene's name.
    pub(crate) fn on_scene(&self, scene: &str) -> Tracker {
        self.opened_from_arrange((scene, scene), &ArrangeKeys::SCENE_SETTINGS)
    }

    /// The track page of a track, opened from Arrange with the cursor on the track's heading.
    pub(crate) fn on_track(&self, track: &str) -> Tracker {
        self.opened_from_arrange((track, track), &ArrangeKeys::TRACK_SETTINGS)
    }

    /// Arrange, after cutting a scene and pasting it below another.
    pub(crate) fn with_scene_pasted_below(&self, scene: &str, below: &str) -> Tracker {
        let mut tracker = self.on_arrange();
        go_to_cell(&mut tracker, scene, scene);
        press(&mut tracker, &ArrangeKeys::CUT_SCENE);
        go_to_cell(&mut tracker, below, below);
        press(&mut tracker, &ArrangeKeys::PASTE);
        tracker
    }

    /// The page a key opens from Arrange with the cursor's box on the line where one text stands and under the column
    /// where another stands.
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
