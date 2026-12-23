// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chart written into a set as an ordinary song, through the set's and the song's own methods: its scale and style, the muted
//! `CHORDS` guide track, the tune's track, the band's tracks and the drum tracks in order, each with its generators on
//! its built-in tabs (a player's Musician and Timing, the drummer's Musician on each drum track, the tune's Phrasing),
//! and a scene a section, marked as its kind of section, holding the guide's chords, the tune, each playing member's
//! pattern for its state with that state's Accompaniment built into the clip, and the drums for theirs. Every name
//! the set already uses is left alone: a scale or a pattern gets the next free name instead.

pub mod drummer;
pub(crate) mod figure;
pub mod fills;
pub(crate) mod guide;
pub(crate) mod guitarist;
pub(crate) mod keys_band;
pub(crate) mod kit;
pub(crate) mod phrasing;
pub(crate) mod players;
pub mod section_drums;
pub(crate) mod section_levels;
pub(crate) mod timing;
pub mod tune;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::SetSectionWords as SetSection;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::constants::generators::{
    ACCOMPANIMENT, MUSICIAN, PHRASING, TIMING,
};
use llamatron_model::objects::generators::musician::{GIVES_WAY, LOOSENESS, TUNE_FROM};
use llamatron_model::objects::generators::{GeneratorSettings, CHORDS_FROM, ENABLED};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::scene;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::{self, NewTrack, Song};
use llamatron_model::objects::track::{self, Track};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::values::tables::lists::FACTORY_GROOVE_NAMES;
use llamatron_music_theory::tune::TuneNote;
use llamatron_strings::named;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_LAST_CHORD_PATTERN, MSG_WIZARD_RIFF_PATTERN,
    MSG_WIZARD_SCALE, MSG_WIZARD_SCENE, MSG_WIZARD_SECTION_PATTERN, MSG_WIZARD_STATE_PATTERN,
    MSG_WIZARD_TUNE_TRACK,
};
use llamatron_strings::text::{errors, fill};
use llamatron_synthesis::constants::spec::{self, DRIVE_EFFECT, ROTARY};

use crate::band::{Intensity, MemberStyle, PlayerRole, STATES};
use crate::band_choices::BandMember;
use crate::chart::{Chart, Fade, Section, SectionKind};
use crate::drums::{DrumTrack, FillStyle};
use crate::grid::RhythmGrid;
use crate::last_chorus::{fitted_to_lead, last_chorus_place, moved_by_octaves, LeadLine, Pitches};
use crate::riff::Riff;
use crate::song_type::SongType;
use crate::writing::drummer::{crash, groove_on, last_snare, tracks_needed};
use crate::writing::figure::StepFigure;
use crate::writing::fills::{
    fill_bar, ChorusForm, Fill, LastChorusLeadIn, LoudnessChange, PlayedFill, SectionJoin,
    SectionTransition,
};
use crate::writing::guide::guide_pattern;
use crate::writing::guitarist::guitar_accompaniment;
use crate::writing::keys_band::keys_band_accompaniment;
use crate::writing::phrasing::tune_phrasing;
use crate::writing::players::{hits_figure, last_chord, line_figure, way_figure, LineLoudness};
use crate::writing::section_drums::{DrumShape, SectionBar, StateBars};
use crate::writing::section_levels::{fill_sections_table, SectionLevel};
use crate::writing::timing::{drum_lean, timing_for};
use crate::writing::tune::tune_pattern;

/// The General MIDI sound the muted guide track keeps, a pad, so that unmuting it plays its chords plainly.
const GUIDE_SOUND: i64 = 90;
/// How hard the lead plays its solo.
const SOLO_STRENGTH: i64 = 104;
/// How hard a solo's first note and its last are struck, the solo growing louder stage by stage toward its peak.
const SOLO_STARTS: i64 = 86;
const SOLO_PEAKS: i64 = 120;
/// The General MIDI electric guitars, counted from 1: jazz, clean, muted, overdriven, distortion and harmonics.
const ELECTRIC_GUITARS: std::ops::RangeInclusive<i64> = 27..=32;
/// The General MIDI electric organs, counted from 1: drawbar, percussive and rock.
const ELECTRIC_ORGANS: std::ops::RangeInclusive<i64> = 17..=19;
/// How much the drummer's strokes vary in loudness from bar to bar, on the Musician's Looseness, so that the written
/// accents never repeat as a machine's would.
const DRUMMER_LOOSENESS: i64 = 1;
/// How hard an electric guitar's amplifier is pushed, on the drive effect's Amount: mild, a start to improve on.
const MILD_DRIVE: i64 = 20;

/// A set with a chart's song added under a name; or why the set refuses it.
pub(crate) fn write_song(set: &Setlist, chart: &Chart, name: &str) -> Result<Setlist, ValueError> {
    let mut writer = SongWriter::start(set, chart, name)?;
    writer.add_song_settings()?;
    writer.add_tracks()?;
    for (place, member) in chart.band.iter().enumerate() {
        writer.add_musician(place, member)?;
        writer.store_accompaniments(place, member)?;
        writer.add_lean(member)?;
    }
    writer.add_drummer()?;
    writer.add_tune_phrasing()?;
    for (index, section) in chart.sections.iter().enumerate() {
        writer.add_scene(index, section)?;
    }
    writer.set.check_references()?;
    Ok(writer.set)
}

/// A scene being filled: its place among the song's scenes, and its name.
struct SceneSpot<'s> {
    index: usize,
    scene: &'s str,
}

/// What a clip's notes are written over, which says what moves them onto the chords heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WrittenOver {
    /// The home chord, as the player's part in a state, which the state's Accompaniment plays where it has one.
    HomeChordIn(Intensity),
    /// The home chord, as a riff or the last chord, which the player's Musician moves onto each chord heard.
    HomeChord,
    /// The chords heard themselves, or no chord, as a solo or a drum: nothing moves the notes.
    ChordsHeard,
}

/// A clip to put: the track, its kind, the pattern's name as wanted, the figure it is made from, what that is written
/// over, and how often it plays.
struct ClipPlan<'p> {
    track: &'p str,
    kind: TrackType,
    wanted: String,
    figure: StepFigure,
    written_over: WrittenOver,
    repeat: i64,
}

/// A member's Musician in its two forms: one that reads the guide's chords and moves the notes onto them, and one that
/// leaves each note where it is written.
struct MemberMusicians {
    following: GeneratorSettings,
    as_written: GeneratorSettings,
}

/// A song being written: the set it is written into and the song's name, its chart, each shared pattern added so far by the name it
/// wanted and the name it was given, each member's Accompaniment for a state, by the member's place in the band and
/// the state, which the clips of that state have built in, each member's Musicians, in the band's order, the drum tracks
/// the song has, and each track added, by the name the wizard gave it.
struct SongWriter<'c> {
    set: Setlist,
    song: String,
    chart: &'c Chart,
    patterns: Vec<(String, String)>,
    accompaniments: Vec<((usize, Intensity), GeneratorSettings)>,
    musicians: Vec<MemberMusicians>,
    drum_tracks: Vec<DrumTrack>,
    tracks: Vec<(&'static str, TrackId)>,
    /// The scale of the key the last chorus rises to, where the song changes key.
    raised_scale: Option<String>,
}

impl<'c> SongWriter<'c> {
    /// A copy of a set with a new song of a chart's tempo added to it under a name, to write the chart into; refused
    /// where a song has the name.
    fn start(set: &Setlist, chart: &'c Chart, name: &str) -> Result<SongWriter<'c>, ValueError> {
        let mut written = set.clone();
        written.add_song(name, chart.frame.tempo)?;
        Ok(SongWriter {
            set: written,
            song: name.to_string(),
            chart,
            patterns: Vec::new(),
            accompaniments: Vec::new(),
            musicians: Vec::new(),
            drum_tracks: tracks_needed(&chart.drummer.style),
            tracks: Vec::new(),
            raised_scale: None,
        })
    }
}

impl SongWriter<'_> {
    /// The song being written.
    fn song_mut(&mut self) -> Option<&mut Song> {
        self.set.song_mut(&self.song)
    }

    /// A scene of the song being written, by its place.
    fn scene_mut(&mut self, index: usize) -> Option<&mut Scene> {
        self.song_mut()?.scene_mut(index)
    }

    /// The id of a track the wizard added, by the name it gave it, each of which it gives one track.
    fn track_id(&self, name: &str) -> TrackId {
        let found = self.tracks.iter().find(|(each, _)| *each == name);
        found.map(|(_, id)| *id).unwrap_or_default()
    }

    /// A track of the song being written, by the name the wizard gave it.
    fn track_mut(&mut self, name: &str) -> Option<&mut Track> {
        let id = self.track_id(name);
        self.song_mut()?.track_mut(id)
    }

    /// Adds an item to the set; refused where an item of its section has the name.
    fn add_item(&mut self, section: &str, name: &str, item: Item) -> Result<(), ValueError> {
        self.set.add_item(section, name, item)
    }

    /// Adds a track after the song's others under a name the wizard gives, playing an instrument.
    fn add_track(&mut self, track: &NewTrack<'static>, instrument: &Instrument) {
        if let Some(song) = self.song_mut() {
            let id = song.add_track(track, instrument.clone());
            self.tracks.push((track.name, id));
        }
    }

    /// Adds a scene after the song's others, marked as a kind of section; its place.
    fn add_section_scene(&mut self, name: &str, kind: SectionKind) -> Result<usize, ValueError> {
        let Some(song) = self.song_mut() else {
            return Ok(0);
        };
        let index = song.scenes().len();
        song.add_scene(index, name);
        let Some(scene) = song.scene_mut(index) else {
            return Ok(index);
        };
        scene.set(&scene::SECTION, Some(kind.scene_section()))?;
        Ok(index)
    }

    /// Puts a clip on a track in a scene of the song, by the scene's place.
    fn put_clip(&mut self, index: usize, track: &str, clip: ClipSlot) {
        let id = self.track_id(track);
        if let Some(song) = self.song_mut() {
            song.replace_or_add_clip(index, id, clip);
        }
    }

    /// Switches on a generator built into a track of the song, with its settings.
    fn set_track_built_in(
        &mut self,
        track: &str,
        kind: &str,
        settings: &GeneratorSettings,
    ) -> Result<(), ValueError> {
        let Some(track) = self.track_mut(track) else {
            return Ok(());
        };
        let on = switched_on(settings)?;
        track.set_built_in(kind, Some(&on))
    }

    /// The song's key as a scale of the set in the song's scale, and the song's scale set to it; and the key the last
    /// chorus rises to, where the song changes key.
    fn add_scale(&mut self) -> Result<(), ValueError> {
        let frame = self.chart.frame;
        let scale_name = self.add_key_scale(frame.key)?;
        if let Some(song) = self.song_mut() {
            song.set(&song::SCALE, Some(scale_name))?;
        }
        if let Some(raised) = frame.raised_key {
            self.raised_scale = Some(self.add_key_scale(raised)?);
        }
        Ok(())
    }

    /// The song's own settings: its key's scale, its swing and its style.
    fn add_song_settings(&mut self) -> Result<(), ValueError> {
        self.add_scale()?;
        self.add_swing()?;
        let subgenre = self.chart.subgenre;
        if let Some(song) = self.song_mut() {
            // A genre and subgenre are stored as the song makes them sensible.
            song.set_genre(Some(subgenre.genre));
            song.set_subgenre(Some(subgenre.name));
        }
        Ok(())
    }

    /// The song's groove where its subgenre swings: a factory groove where one has the swing's name, else a groove of
    /// the set made for it.
    fn add_swing(&mut self) -> Result<(), ValueError> {
        let swing = self.chart.frame.drummer.swing;
        let Some(groove) = swing.groove()? else {
            return Ok(());
        };
        let mut name = swing.word().to_string();
        if !FACTORY_GROOVE_NAMES.contains(&name.as_str()) {
            name = self.set.free_name(SetSection::GROOVES, &name);
            self.add_item(SetSection::GROOVES, &name, Item::Groove(groove))?;
        }
        if let Some(song) = self.song_mut() {
            song.set(&song::GROOVE, Some(name))?;
        }
        Ok(())
    }

    /// A key as a scale of the set in the song's scale; the scale's name.
    fn add_key_scale(&mut self, key: &str) -> Result<String, ValueError> {
        let kind = self.chart.frame.scale_kind();
        let scale = NamedScale::of(key, &kind)?;
        let fills = [(fill::ROOT, key.into()), (fill::KIND, kind.as_str().into())];
        let scale_name = self.set.free_name(SetSection::SCALES, &named(MSG_WIZARD_SCALE, &fills));
        self.add_item(SetSection::SCALES, &scale_name, Item::Scale(scale))?;
        Ok(scale_name)
    }

    /// The raised key's scale on a scene from the last chorus on, where the song changes key.
    fn raise_key_from_the_last_chorus(
        &mut self,
        place: usize,
        index: usize,
    ) -> Result<(), ValueError> {
        let from = last_chorus_place(&self.chart.sections);
        let Some(raised) =
            self.raised_scale.clone().filter(|_| from.is_some_and(|last| place >= last))
        else {
            return Ok(());
        };
        let Some(scene) = self.scene_mut(index) else {
            return Ok(());
        };
        scene.set(&scene::SCALE, Some(raised))
    }

    /// A fading section's scene: its loudness ramped from quiet to full over its bars, or from full to quiet.
    fn fade_scene(&mut self, section: &Section, index: usize) -> Result<(), ValueError> {
        let bars = Some(section.bars() as i64);
        let Some(scene) = self.scene_mut(index) else {
            return Ok(());
        };
        match section.fade {
            Fade::Not => Ok(()),
            Fade::In => fade_in(scene, bars),
            Fade::Out => fade_out(scene, bars),
        }
    }

    /// The guide track, muted, the tune's track, the band's tracks in order, then the drum tracks.
    fn add_tracks(&mut self) -> Result<(), ValueError> {
        self.add_pitched_track(MSG_WIZARD_CHORDS_TRACK, GUIDE_SOUND)?;
        if let Some(guide) = self.track_mut(MSG_WIZARD_CHORDS_TRACK) {
            guide.set(&track::MUTE, Some(true))?;
        }
        self.add_pitched_track(MSG_WIZARD_TUNE_TRACK, self.chart.subgenre.tune_sound)?;
        for member in &self.chart.band {
            let instrument = instrument_of(member)?;
            self.add_normal_track(member.style.track, &instrument)?;
        }
        for track in self.drum_tracks.clone() {
            let new_track =
                NewTrack { name: track.track_name(), place: None, kind: TrackType::Drum };
            let kick = self.track_id(DrumTrack::Kick.track_name());
            let instrument = track.instrument(kick)?;
            self.add_track(&new_track, &instrument);
        }
        Ok(())
    }

    /// A track of pitched notes, playing a General MIDI sound.
    fn add_pitched_track(&mut self, name: &'static str, sound: i64) -> Result<(), ValueError> {
        let instrument = Instrument::general_midi(Some(sound))?;
        self.add_normal_track(name, &instrument)
    }

    /// A track of pitched notes playing an instrument.
    fn add_normal_track(
        &mut self,
        name: &'static str,
        instrument: &Instrument,
    ) -> Result<(), ValueError> {
        let track = NewTrack { name, place: None, kind: TrackType::Normal };
        self.add_track(&track, instrument);
        Ok(())
    }

    /// A member's Musician on the member's track's Musician tab, giving way to the tune, set as the member's type and
    /// touch say, and reading the guide track's chords, which move what the clip writes onto them, except for a
    /// member whose Accompaniment reads the chords itself, whose figures' passing notes are left alone; the other of
    /// its two Musicians is stored for the clips that ask for it. Each says in its Sections table how the member plays
    /// each kind of section.
    fn add_musician(&mut self, place: usize, member: &BandMember) -> Result<(), ValueError> {
        let mut as_written = member_musician(member, self.track_id(MSG_WIZARD_TUNE_TRACK))?;
        fill_sections_table(
            &mut as_written,
            &self.levels(|section| self.chart.level(place, section)),
        )?;
        let guide = self.track_id(MSG_WIZARD_CHORDS_TRACK);
        let following = reading_chords_of(as_written.clone(), guide);
        let on_track = if member.style.has_accompaniment() { &as_written } else { &following };
        self.set_track_built_in(member.style.track, MUSICIAN, on_track)?;
        self.musicians.push(MemberMusicians { following, as_written });
        Ok(())
    }

    /// The level a player has in each of the song's sections, each with its section's kind.
    fn levels(&self, level: impl Fn(&Section) -> Option<Intensity>) -> Vec<SectionLevel> {
        self.chart.sections.iter().map(|section| (section.part, level(section))).collect()
    }

    /// A member's Accompaniment for each state that has one, a guitar's strokes or a keys/band style, stored for the
    /// Accompaniment tab of that state's clips, which plays before the track's Musician, each reading the guide
    /// track's chords.
    fn store_accompaniments(
        &mut self,
        place: usize,
        member: &BandMember,
    ) -> Result<(), ValueError> {
        let guide = self.track_id(MSG_WIZARD_CHORDS_TRACK);
        let grid = self.chart.frame.drummer.grid;
        for state in STATES {
            let accompaniment = accompaniment_in(&member.style, state, grid)?;
            let reading = accompaniment.map(|settings| reading_chords_of(settings, guide));
            self.accompaniments.extend(reading.map(|settings| ((place, state), settings)));
        }
        Ok(())
    }

    /// The generator built into a member's clip for what its notes are written over: a state's Accompaniment, or the
    /// member's Musician that moves the notes onto the chords, or leaves them; None where the one on the member's
    /// track does that already.
    fn clip_generator(
        &self,
        place: usize,
        written_over: WrittenOver,
    ) -> Option<(&'static str, GeneratorSettings)> {
        let accompaniment = match written_over {
            WrittenOver::HomeChordIn(state) => self.accompaniment_of(place, state),
            WrittenOver::HomeChord | WrittenOver::ChordsHeard => None,
        };
        if let Some(accompaniment) = accompaniment {
            return Some((ACCOMPANIMENT, accompaniment));
        }
        let musicians = self.musicians.get(place)?;
        let clip_follows = written_over != WrittenOver::ChordsHeard;
        let track_follows = !self.chart.band[place].style.has_accompaniment();
        let musician = if clip_follows { &musicians.following } else { &musicians.as_written };
        (clip_follows != track_follows).then(|| (MUSICIAN, musician.clone()))
    }

    /// The Accompaniment a member plays in a state, where it has one.
    fn accompaniment_of(&self, place: usize, state: Intensity) -> Option<GeneratorSettings> {
        self.accompaniments
            .iter()
            .find(|(key, _)| *key == (place, state))
            .map(|(_, settings)| settings.clone())
    }

    /// A member's Timing on the member's track's Timing tab, where the member's type leans against the beat.
    fn add_lean(&mut self, member: &BandMember) -> Result<(), ValueError> {
        let Some(lean) = member.player_type.lean() else {
            return Ok(());
        };
        self.set_track_built_in(member.style.track, TIMING, &timing_for(lean)?)
    }

    /// The drummer's Musician, giving way to the tune as the subgenre says and saying in its Sections table how the
    /// drummer plays each kind of section, on every drum track's Musician tab.
    fn add_drummer(&mut self) -> Result<(), ValueError> {
        let mut drummer = new_generator(MUSICIAN)?;
        let style = &self.chart.drummer.style;
        drummer.put(&TUNE_FROM, Some(self.track_id(MSG_WIZARD_TUNE_TRACK)));
        drummer.set(&GIVES_WAY, Some(style.gives_way))?;
        drummer.set(&LOOSENESS, Some(DRUMMER_LOOSENESS))?;
        let levels = self.levels(|section| Some(style.state_at(section.energy)));
        fill_sections_table(&mut drummer, &levels)?;
        for track in self.drum_tracks.clone() {
            self.set_track_built_in(track.track_name(), MUSICIAN, &drummer)?;
            self.add_drum_feel(track)?;
        }
        Ok(())
    }

    /// A drum track's Timing, on its Timing tab, where its drummer's feel moves it against the beat.
    fn add_drum_feel(&mut self, track: DrumTrack) -> Result<(), ValueError> {
        let feel = self.chart.drummer.style.drum_feel();
        let Some(lean) = drum_lean(feel, track, self.chart.frame.tempo) else {
            return Ok(());
        };
        self.set_track_built_in(track.track_name(), TIMING, &timing_for(lean)?)
    }

    /// The tune's Phrasing, on the tune's track's Phrasing tab.
    fn add_tune_phrasing(&mut self) -> Result<(), ValueError> {
        self.set_track_built_in(MSG_WIZARD_TUNE_TRACK, PHRASING, &tune_phrasing()?)
    }

    /// A section's scene: the guide's chords, the tune, each playing member's clip and the drums.
    fn add_scene(&mut self, place: usize, section: &Section) -> Result<(), ValueError> {
        let kind = section.part.word();
        let fills = [(fill::PART, kind.into()), (fill::NUMBER, section.number.into())];
        let scene = named(MSG_WIZARD_SCENE, &fills);
        let index = self.add_section_scene(&scene, section.part)?;
        self.raise_key_from_the_last_chorus(place, index)?;
        self.fade_scene(section, index)?;
        let spot = SceneSpot { index, scene: &scene };
        let guide =
            SectionClip { track: MSG_WIZARD_CHORDS_TRACK, pattern: guide_pattern(section)? };
        self.put_own_pattern(&spot, guide)?;
        self.put_tune(&spot, section)?;
        for member in 0..self.chart.band.len() {
            self.put_member(member, section, &spot)?;
        }
        self.put_drums(place, section, &spot)
    }

    /// A section's tune, where it has one, played once in its scene through the tune's Phrasing.
    fn put_tune(&mut self, spot: &SceneSpot<'_>, section: &Section) -> Result<(), ValueError> {
        if section.tune.is_empty() {
            return Ok(());
        }
        let name = self.add_own_pattern(spot, MSG_WIZARD_TUNE_TRACK, tune_pattern(section)?)?;
        let clip = clip_playing(&name, 1, &[])?;
        self.put_clip(spot.index, MSG_WIZARD_TUNE_TRACK, clip);
        Ok(())
    }

    /// The riff a member plays in a section, where it plays one there.
    fn riff_in(&self, place: usize, section: &Section) -> Option<&Riff> {
        self.chart.riff_of(place).filter(|_| self.chart.plays_riff(place, section))
    }

    /// A member of the band as it plays a section in a state: the riff where it carries one, on the subgenre's grid.
    fn member_part(&self, place: usize, section: &Section, state: Intensity) -> MemberPart<'_> {
        MemberPart {
            member: &self.chart.band[place],
            state,
            riff: self.riff_in(place, section),
            grid: self.chart.frame.drummer.grid,
            line: self.own_line_of(place, section),
        }
    }

    /// The lead's own line in a section, written so that its Musician's Range brings it where it is meant: its double
    /// of the tune in the last chorus, in the octave that fits its instrument, else its solo or its answers, in the
    /// instrument's range; None for any other member, or where the section gives the lead no line.
    fn own_line_of(&self, place: usize, section: &Section) -> Option<Vec<TuneNote>> {
        let member = &self.chart.band[place];
        let frame = self.chart.frame;
        match self.chart.lead_line(place, section)? {
            LeadLine::Double(double) => {
                let heard = double.line(&section.tune)?;
                Some(moved_by_octaves(&heard, -member.range_octaves()))
            }
            LeadLine::Solo => {
                let pitches = Pitches::of(frame.key, frame.shape());
                Some(fitted_to_lead(&section.solo, member, &pitches))
            }
        }
    }

    /// A member's clip in a section where the member plays, the generator its notes need built in.
    fn put_member(
        &mut self,
        place: usize,
        section: &Section,
        spot: &SceneSpot<'_>,
    ) -> Result<(), ValueError> {
        let Some(state) = self.chart.level(place, section) else {
            return Ok(());
        };
        let Some(plan) = member_plan(&self.member_part(place, section, state), section, spot)
        else {
            return Ok(());
        };
        let built_in = self.clip_generator(place, plan.written_over);
        let built_ins: Vec<(&str, &GeneratorSettings)> =
            built_in.iter().map(|(kind, settings)| (*kind, settings)).collect();
        self.put_shared(spot, &plan, &built_ins)
    }

    /// A shared pattern's clip in a scene, with the generators built into it.
    fn put_shared(
        &mut self,
        spot: &SceneSpot<'_>,
        plan: &ClipPlan<'_>,
        built_ins: &[(&str, &GeneratorSettings)],
    ) -> Result<(), ValueError> {
        let pattern = self.shared_pattern(plan)?;
        let clip = clip_playing(&pattern, plan.repeat, built_ins)?;
        self.put_clip(spot.index, plan.track, clip);
        Ok(())
    }

    /// The drums of a section: each drum track's groove for the drummer's state, and the crash where the section
    /// lifts the song; in the ending, the last hit.
    fn put_drums(
        &mut self,
        place: usize,
        section: &Section,
        spot: &SceneSpot<'_>,
    ) -> Result<(), ValueError> {
        if section.part == SectionKind::Ending {
            return self.put_last_hit(spot);
        }
        let shape = self.chart.drum_shape(section);
        let drums = &self.chart.drummer.style;
        let state = drums.state_at(section.energy);
        let grid = self.chart.frame.drummer.grid;
        let section_bars =
            drum_bars_of(self.chart, place, shape, &StateBars::of(drums, state, grid));
        let ending = SectionEnds {
            fill: fill_after(self.chart, place, spot.index),
            crashes: crashes(self.chart, place, shape),
        };
        for track in self.drum_tracks.clone() {
            let played = PlayedGroove {
                track,
                grid,
                groove: groove_on(&drums.bar_in(state), track, grid),
                state,
                bars: section_bars.iter().map(|bar| bar.on_track(track)).collect(),
                ending,
            };
            self.put_groove(spot, played)?;
        }
        Ok(())
    }

    /// One drum track's clip: its groove for the section, the riding cymbal giving its first stroke to the crash where
    /// the section opens on one, ending in the fill where its join asks for one.
    fn put_groove(&mut self, spot: &SceneSpot<'_>, played: PlayedGroove) -> Result<(), ValueError> {
        let track = played.track;
        if let Some(whole) = played.own_figure() {
            return self.put_own_figure(spot, track, &whole);
        }
        if played.groove.is_silent() {
            return Ok(());
        }
        let plan = ClipPlan {
            track: track.track_name(),
            kind: TrackType::Drum,
            wanted: state_pattern_name(track.track_name(), played.state),
            figure: played.groove,
            written_over: WrittenOver::ChordsHeard,
            repeat: played.bars.len() as i64,
        };
        self.put_shared(spot, &plan, &[])
    }

    /// The last chord's hit: the crash, the snare and the kick together, once (WIZ-26.22).
    fn put_last_hit(&mut self, spot: &SceneSpot<'_>) -> Result<(), ValueError> {
        let grid = self.chart.frame.drummer.grid;
        self.put_own_figure(spot, DrumTrack::Crash, &crash(grid))?;
        if self.drum_tracks.contains(&DrumTrack::Snare) {
            self.put_own_figure(spot, DrumTrack::Snare, &last_snare(grid))?;
        }
        let full = self.chart.drummer.style.bar_in(Intensity::Peak);
        let kick = groove_on(&full, DrumTrack::Kick, grid);
        let first_only =
            StepFigure::of_steps(grid, |place| kick.steps[place].filter(|_| place == 0));
        self.put_own_figure(spot, DrumTrack::Kick, &first_only)
    }

    /// A drum figure of the section's own, played once in its scene; nothing for a figure that strikes nothing.
    fn put_own_figure(
        &mut self,
        spot: &SceneSpot<'_>,
        track: DrumTrack,
        figure: &StepFigure,
    ) -> Result<(), ValueError> {
        if figure.is_silent() {
            return Ok(());
        }
        let pattern = figure.to_pattern(track.track_name(), TrackType::Drum)?;
        let own = SectionClip { track: track.track_name(), pattern };
        self.put_own_pattern(spot, own)
    }

    /// A pattern of a section's own on a track, named for the track and the scene, played once in the scene.
    fn put_own_pattern(
        &mut self,
        spot: &SceneSpot<'_>,
        own: SectionClip<'_>,
    ) -> Result<(), ValueError> {
        let name = self.add_own_pattern(spot, own.track, own.pattern)?;
        let clip = clip_playing(&name, 1, &[])?;
        self.put_clip(spot.index, own.track, clip);
        Ok(())
    }

    /// A pattern of a section's own, added under the next free name for the track and the scene; the name it was given.
    fn add_own_pattern(
        &mut self,
        spot: &SceneSpot<'_>,
        track: &str,
        pattern: Pattern,
    ) -> Result<String, ValueError> {
        let fills = [(fill::NAME, track.into()), (fill::SCENE, spot.scene.into())];
        let wanted = named(MSG_WIZARD_SECTION_PATTERN, &fills);
        let name = self.set.free_name(SetSection::PATTERNS, &wanted);
        self.add_item(SetSection::PATTERNS, &name, Item::Pattern(pattern))?;
        Ok(name)
    }

    /// The name of a pattern every section asking for it plays: added the first time it is asked for, under the next
    /// free name where the set has its own.
    fn shared_pattern(&mut self, plan: &ClipPlan<'_>) -> Result<String, ValueError> {
        if let Some((_, given)) = self.patterns.iter().find(|(asked, _)| *asked == plan.wanted) {
            return Ok(given.clone());
        }
        let given = self.set.free_name(SetSection::PATTERNS, &plan.wanted);
        let made = plan.figure.to_pattern(plan.track, plan.kind)?;
        self.add_item(SetSection::PATTERNS, &given, Item::Pattern(made))?;
        self.patterns.push((plan.wanted.clone(), given.clone()));
        Ok(given)
    }
}

/// The Accompaniment that plays a player's part in a state on a grid: a guitar's strokes, or a keys/band style; None
/// where the state's part is played as written.
fn accompaniment_in(
    player: &MemberStyle,
    state: Intensity,
    grid: RhythmGrid,
) -> Result<Option<GeneratorSettings>, ValueError> {
    let part = player.part_in(state);
    if let Some(style) = part.style() {
        return keys_band_accompaniment(style).map(Some);
    }
    let strummed = part.strokes().zip(player.strum());
    strummed.map(|(strokes, strum)| guitar_accompaniment(&strokes, strum, grid)).transpose()
}

/// A pattern of a section's own to put on a track.
struct SectionClip<'o> {
    track: &'o str,
    pattern: Pattern,
}

/// A drum track's groove in a section: the track, the state's bar it strikes, the drummer's state, and each bar it
/// strikes as the section's shape plays it.
struct PlayedGroove {
    track: DrumTrack,
    grid: RhythmGrid,
    groove: StepFigure,
    state: Intensity,
    bars: Vec<StepFigure>,
    ending: SectionEnds,
}

impl PlayedGroove {
    /// The groove through the section as a figure of its own, where the section's shape changes a bar, its first bar
    /// opens on the crash, the riding cymbal giving the crash its first stroke, or its last bar ends in a fill; None
    /// where the shared groove plays unchanged.
    fn own_figure(&self) -> Option<StepFigure> {
        let (first, last) = (self.bars.first()?, self.bars.last()?);
        let fill = self.ending.fill.and_then(|fill| fill_bar(self.track, last, fill));
        let opening = self.opening(first);
        let shaped = self.bars.iter().any(|bar| *bar != self.groove);
        if !shaped && fill.is_none() && opening.is_none() {
            return None;
        }
        let mut bars = self.bars.clone();
        if let Some(opening) = opening {
            bars[0] = opening;
        }
        if let (Some(fill), Some(ending)) = (fill, bars.last_mut()) {
            *ending = fill;
        }
        Some(StepFigure::joined(self.grid, &bars))
    }

    /// The section's first bar where it opens on the crash: the crash itself on the crash's track, the groove resting
    /// on its first eighth on the riding cymbal's; None elsewhere, or where the section has no crash.
    fn opening(&self, first: &StepFigure) -> Option<StepFigure> {
        if self.ending.crashes == OpensOnCrash::None {
            return None;
        }
        match self.track {
            DrumTrack::Crash => Some(crash(self.grid)),
            DrumTrack::Hats | DrumTrack::Ride => Some(first.with_rest_at(0)),
            _ => None,
        }
    }
}

/// How a section's drums open and end: on the crash or not, and in a fill or not.
#[derive(Clone, Copy)]
struct SectionEnds {
    fill: Option<PlayedFill>,
    crashes: OpensOnCrash,
}

/// Whether a section opens on the crash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpensOnCrash {
    OnTheOne,
    None,
}

/// A member of the band as it plays: the member, its state, the song's riff where the member carries it, and the grid it
/// plays on.
struct MemberPart<'a> {
    member: &'a BandMember,
    state: Intensity,
    riff: Option<&'a Riff>,
    grid: RhythmGrid,
    /// The lead's own line in the section, in its own register.
    line: Option<Vec<TuneNote>>,
}

impl MemberPart<'_> {
    /// The lead's own line in a section, where it has one: its double of the tune in the last chorus, else its solo
    /// or its answers.
    fn own_line(&self) -> Option<&[TuneNote]> {
        self.line.as_deref()
    }
}

/// What a member plays in a section: the last chord in the ending, the lead's own line where it has one there (its
/// double of the tune in the last chorus, its solo, or its answers in a twelve-bar chorus), otherwise the way of the member's state; None where that state plays
/// nothing.
fn member_plan(
    part: &MemberPart<'_>,
    section: &Section,
    spot: &SceneSpot<'_>,
) -> Option<ClipPlan<'static>> {
    let (style, grid) = (&part.member.style, part.grid);
    if section.part == SectionKind::Ending {
        return Some(last_chord_plan(style, grid));
    }
    if let Some(riff) = part.riff {
        return style.state_at(section.energy).map(|_| riff_plan(style, riff, section, grid));
    }
    if let Some(line) = part.own_line() {
        let line = SectionLine::of(line, section);
        return Some(own_line_plan(style, &line, spot, grid));
    }
    let state = part.state;
    Some(ClipPlan {
        track: style.track,
        kind: TrackType::Normal,
        wanted: state_pattern_name(style.track, state),
        figure: way_figure(&style.way_in(state)?, style.octave, grid),
        written_over: WrittenOver::HomeChordIn(state),
        repeat: section.bars() as i64,
    })
}

/// The riff, a bar said through the section: written over the home chord, so that the player's Musician moves each note
/// onto the chord heard, keeping its role, instead of an accompaniment playing it again.
fn riff_plan(
    style: &MemberStyle,
    riff: &Riff,
    section: &Section,
    grid: RhythmGrid,
) -> ClipPlan<'static> {
    ClipPlan {
        track: style.track,
        kind: TrackType::Normal,
        wanted: named(MSG_WIZARD_RIFF_PATTERN, &[(fill::NAME, style.track.into())]),
        figure: hits_figure(&riff.hits, style.octave, grid),
        written_over: WrittenOver::HomeChord,
        repeat: section.bars() as i64,
    }
}

/// A player's last chord, struck once.
fn last_chord_plan(style: &MemberStyle, grid: RhythmGrid) -> ClipPlan<'static> {
    let fills = [(fill::NAME, style.track.into())];
    ClipPlan {
        track: style.track,
        kind: TrackType::Normal,
        wanted: named(MSG_WIZARD_LAST_CHORD_PATTERN, &fills),
        figure: last_chord(style, grid),
        written_over: WrittenOver::HomeChord,
        repeat: 1,
    }
}

/// The lead's own line in a section, its solo, its answers or its double of the tune, a pattern of the section's own.
fn own_line_plan(
    style: &MemberStyle,
    line: &SectionLine<'_>,
    spot: &SceneSpot<'_>,
    grid: RhythmGrid,
) -> ClipPlan<'static> {
    let fills = [(fill::NAME, style.track.into()), (fill::SCENE, spot.scene.into())];
    ClipPlan {
        track: style.track,
        kind: TrackType::Normal,
        wanted: named(MSG_WIZARD_SECTION_PATTERN, &fills),
        figure: line_figure(line.notes, line.bars, line.loudness, grid),
        written_over: WrittenOver::ChordsHeard,
        repeat: 1,
    }
}

/// A line the lead plays as a section's own pattern, its solo, its answers or its double of the tune, over the
/// section's bars.
struct SectionLine<'a> {
    notes: &'a [TuneNote],
    bars: usize,
    loudness: LineLoudness,
}

impl<'a> SectionLine<'a> {
    /// A section's own line, struck growing louder through a solo and evenly elsewhere.
    fn of(notes: &'a [TuneNote], section: &Section) -> SectionLine<'a> {
        let loudness = if section.part == SectionKind::Solo {
            LineLoudness::Rising { from: SOLO_STARTS, to: SOLO_PEAKS }
        } else {
            LineLoudness::Even(SOLO_STRENGTH)
        };
        SectionLine { notes, bars: section.bars(), loudness }
    }
}

/// A member's instrument: its General MIDI sound, an organ's played through the rotating speaker cabinet and an
/// electric guitar's through a mild drive.
fn instrument_of(member: &BandMember) -> Result<Instrument, ValueError> {
    let sound = member.sound;
    if ELECTRIC_ORGANS.contains(&sound) {
        return Instrument::general_midi_through(sound, ROTARY, &[]);
    }
    if ELECTRIC_GUITARS.contains(&sound) && member.style.role != PlayerRole::Bass {
        let mild = [(spec::AMOUNT, Data::whole(MILD_DRIVE))];
        return Instrument::general_midi_through(sound, DRIVE_EFFECT, &mild);
    }
    Instrument::general_midi(Some(sound))
}

/// Whether a section lifts the song, so that the drums land it with the crash: a chorus, a solo, a half-time bridge
/// (WIZ-26.24), or a section louder than the one before it; never a section that opens with the drums out.
fn crashes(chart: &Chart, place: usize, shape: DrumShape) -> OpensOnCrash {
    if shape.opens_silent() {
        return OpensOnCrash::None;
    }
    if shape == DrumShape::HalfTime {
        return OpensOnCrash::OnTheOne;
    }
    let section = &chart.sections[place];
    let loudness = place
        .checked_sub(1)
        .map_or(LoudnessChange::Level, |before| loudness_between(&chart.sections[before], section));
    let arrives = matches!(section.part, SectionKind::Chorus | SectionKind::Solo);
    match loudness {
        LoudnessChange::Rising => OpensOnCrash::OnTheOne,
        LoudnessChange::Level if arrives => OpensOnCrash::OnTheOne,
        LoudnessChange::Level | LoudnessChange::Falling => OpensOnCrash::None,
    }
}

/// How the loudness moves from one section to the next, by their Energy.
fn loudness_between(before: &Section, after: &Section) -> LoudnessChange {
    match after.energy.cmp(&before.energy) {
        std::cmp::Ordering::Greater => LoudnessChange::Rising,
        std::cmp::Ordering::Equal => LoudnessChange::Level,
        std::cmp::Ordering::Less => LoudnessChange::Falling,
    }
}

/// The fill a section ends in, where its join asks for one, the two fills taking turns by the scene's place.
fn fill_after(chart: &Chart, place: usize, scene: usize) -> Option<PlayedFill> {
    fill_in_style(chart, place, scene, chart.drummer.style.fill_style())
}

/// The fill a drummer of a style of filling ends a section in, where its join asks for one.
pub(crate) fn fill_in_style(
    chart: &Chart,
    place: usize,
    scene: usize,
    style: FillStyle,
) -> Option<PlayedFill> {
    let join = join_after(chart, place)?;
    let chosen = chart.sections.get(place + 1).and_then(|next| next.transition);
    let size = match chosen {
        Some(transition) => style.sized(transition.fill_size()?),
        None => style.sized(join.fill_size()?),
    };
    let fill = if join.is_a_turnaround() && chosen.is_none() {
        Fill::Turnaround
    } else {
        Fill::ending(chart.sections[place].part, scene, style, size)
    };
    Some(PlayedFill { fill, size, grid: chart.frame.drummer.grid, style })
}

/// How the band enters the section at a place where a person chooses nothing: by the fill the join into it asks for.
/// None for the song's first section, which nothing joins.
pub(crate) fn subgenre_transition(chart: &Chart, place: usize) -> Option<SectionTransition> {
    let before = place.checked_sub(1)?;
    let join = join_after(chart, before)?;
    Some(SectionTransition::of_fill(join.fill_size()))
}

/// A scene's loudness, as a percentage of its clips', at full and where a fade starts or ends (judgment).
const FULL_LOUDNESS: i64 = 100;
const FADED_LOUDNESS: i64 = 15;

/// A scene's fade-in, from quiet to full over its bars.
fn fade_in(scene: &mut Scene, bars: Option<i64>) -> Result<(), ValueError> {
    scene.set(&scene::VELOCITY_IN.start, Some(FADED_LOUDNESS))?;
    scene.set(&scene::VELOCITY_IN.end, Some(FULL_LOUDNESS))?;
    scene.set(&scene::VELOCITY_IN.over, bars.map(|count| Rational::whole(count.into())))
}

/// A scene's fade-out, from full to quiet over its bars.
fn fade_out(scene: &mut Scene, bars: Option<i64>) -> Result<(), ValueError> {
    scene.set(&scene::VELOCITY_OUT.start, Some(FULL_LOUDNESS))?;
    scene.set(&scene::VELOCITY_OUT.end, Some(FADED_LOUDNESS))?;
    scene.set(&scene::VELOCITY_OUT.over, bars.map(|count| Rational::whole(count.into())))
}

/// The drummer's bars through the section at a place, in its shape, building through its last bars where the next
/// section enters on a build.
pub(crate) fn drum_bars_of(
    chart: &Chart,
    place: usize,
    shape: DrumShape,
    state_bars: &StateBars,
) -> Vec<SectionBar> {
    let bars = chart.sections.get(place).map_or(0, Section::bars);
    let mut section_bars = shape.bars_of(state_bars, bars);
    if builds_into_next(chart, place) {
        state_bars.build_through_the_end(&mut section_bars);
    }
    section_bars
}

/// Whether the band enters the section after a place on a build.
fn builds_into_next(chart: &Chart, place: usize) -> bool {
    let next = chart.sections.get(place + 1).and_then(|next| next.transition);
    next == Some(SectionTransition::Build)
}

/// The join at a section's end, where another section follows.
fn join_after(chart: &Chart, place: usize) -> Option<SectionJoin> {
    let section = chart.sections.get(place)?;
    let next = chart.sections.get(place + 1)?;
    let last_chorus = chart.sections.iter().rposition(|later| later.part == SectionKind::Chorus);
    let arrival = if last_chorus == Some(place + 1) {
        LastChorusLeadIn::LastChorus
    } else {
        LastChorusLeadIn::Other
    };
    Some(SectionJoin {
        from: section.part,
        to: next.part,
        loudness: loudness_between(section, next),
        arrival,
        choruses: if chart.song_type == SongType::TwelveBar {
            ChorusForm::TwelveBar
        } else {
            ChorusForm::Other
        },
    })
}

/// The name a track's pattern for a state wants.
fn state_pattern_name(track: &str, state: Intensity) -> String {
    let fills = [(fill::NAME, track.into()), (fill::STATE, state.word().into())];
    named(MSG_WIZARD_STATE_PATTERN, &fills)
}

/// The Musician a member plays by: hearing the tune, set as the member's touch says.
fn member_musician(member: &BandMember, tune: TrackId) -> Result<GeneratorSettings, ValueError> {
    let mut musician = new_generator(MUSICIAN)?;
    musician.put(&TUNE_FROM, Some(tune));
    for (setting, value) in &member.touch {
        musician.store(*setting, value)?;
    }
    Ok(musician)
}

/// A generator that reads its chords from a track.
fn reading_chords_of(mut settings: GeneratorSettings, track: TrackId) -> GeneratorSettings {
    settings.put(&CHORDS_FROM, Some(track));
    settings
}

/// A generator of a kind, every setting at its default; refused where no generator has the kind.
fn new_generator(kind: &str) -> Result<GeneratorSettings, ValueError> {
    GeneratorSettings::of_kind(kind).ok_or_else(|| {
        ValueError::new(named(errors::ERR_NO_GENERATOR_CALLED, &[(fill::NAME, kind.into())]))
    })
}

/// A clip playing a pattern a number of times, with generators built into it, switched on; refused where a setting
/// refuses its value.
fn clip_playing(
    pattern: &str,
    repeat: i64,
    built_ins: &[(&str, &GeneratorSettings)],
) -> Result<ClipSlot, ValueError> {
    let mut clip = ClipSlot::playing(pattern)?;
    clip.set_repeat(Some(repeat))?;
    for (kind, settings) in built_ins {
        clip.set_built_in(kind, Some(&switched_on(settings)?))?;
    }
    Ok(clip)
}

/// A built-in generator's settings as a track or a clip holds them, switched on.
pub(crate) fn switched_on(settings: &GeneratorSettings) -> Result<GeneratorSettings, ValueError> {
    let mut on = settings.clone();
    on.set(&ENABLED, Some(true))?;
    Ok(on)
}
