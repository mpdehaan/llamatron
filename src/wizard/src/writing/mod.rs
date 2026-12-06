// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chart written into a set as an ordinary song, through the model's song builder: its scale and style, the muted
//! `CHORDS` guide track, the tune's track, the band's tracks and the drum tracks in order, each melodic player's
//! Musician playing as the player's type and touch say, and a scene a section, marked as its kind of section, holding
//! the guide's chords, the tune, each playing member's pattern for its state, and the drums for theirs. Every name
//! the set already uses is left alone: a scale, pattern, generator or chain gets the next free name instead.

pub mod drummer;
pub mod figure;
pub mod fills;
pub mod guide;
pub mod guitarist;
pub mod keys_band;
pub mod kit;
pub mod phrasing;
pub mod players;
pub mod timing;
pub mod tune;

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits::NewTrack;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::named::{Chain, GeneratorSettings, NamedScale};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song_builder::{NewClip, SongBuilder};
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::file_format::{Section as SetSection, SongSetting, TrackSetting};
use llamatron_names::generator_names::{
    ACCOMPANIMENT, ACCOMPANIMENTS, BACKING_ORGAN, CHORDS_FROM, DRUMMER, LEAD_ORGAN, LOOSENESS,
    MUSICIAN, MUSICIANS, PHRASING, PHRASINGS, TIMING, TIMINGS, TUNE_FROM,
};
use llamatron_names::spec::{DRIVE_EFFECT, ROTARY};
use llamatron_names::{fill, spec};
use llamatron_strings::named;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_FULL_STATE, MSG_WIZARD_LAST_CHORD_PATTERN, MSG_WIZARD_LEAN,
    MSG_WIZARD_LIGHT_STATE, MSG_WIZARD_MEDIUM_STATE, MSG_WIZARD_PLAYER_CHAIN, MSG_WIZARD_SCALE,
    MSG_WIZARD_SCENE, MSG_WIZARD_SECTION_PATTERN, MSG_WIZARD_STATE_PATTERN,
    MSG_WIZARD_STRONG_STATE, MSG_WIZARD_TUNE_TRACK,
};

use crate::band::{Accompaniment, Job, PlayerStyle, State};
use crate::band_choices::BandMember;
use crate::chart::{Chart, Part, Section};
use crate::drums::DrumTrack;
use crate::writing::drummer::{crash, groove_on, tracks_needed};
use crate::writing::figure::Figure;
use crate::writing::fills::{fill_bar, Fill};
use crate::writing::guide::guide_pattern;
use crate::writing::guitarist::guitar_accompaniments;
use crate::writing::keys_band::keys_band_accompaniments;
use crate::writing::phrasing::tune_phrasing;
use crate::writing::players::{last_chord, line_figure, way_figure};
use crate::writing::timing::timing_for;
use crate::writing::tune::tune_pattern;

/// The General MIDI sound the muted guide track keeps, a pad, so that unmuting it plays its chords plainly.
const GUIDE_SOUND: i64 = 90;
/// How hard the lead plays its solo.
const SOLO_STRENGTH: i64 = 104;
/// The General MIDI electric guitars, counted from 1: jazz, clean, muted, overdriven, distortion and harmonics.
const ELECTRIC_GUITARS: std::ops::RangeInclusive<i64> = 27..=32;
/// How much the drummer's strokes vary in loudness from bar to bar, on the Musician's Looseness, so that the written
/// accents never repeat as a machine's would.
const DRUMMER_LOOSENESS: i64 = 1;
/// How hard an electric guitar's amplifier is pushed, on the drive effect's Amount: mild, a start to improve on.
const MILD_DRIVE: i64 = 20;

/// A set with a chart's song added under a name; or why the set refuses it.
pub fn write_song(set: &Setlist, chart: &Chart, name: &str) -> Result<Setlist, String> {
    let mut writer = SongWriter {
        builder: SongBuilder::start(set, name, chart.frame.tempo)?,
        chart,
        patterns: Vec::new(),
        chains: Vec::new(),
        tune_chain: None,
        drum_tracks: tracks_needed(&chart.subgenre.drums),
    };
    writer.add_scale()?;
    writer
        .builder
        .set_style(chart.subgenre.genre, chart.subgenre.name);
    writer.add_tracks()?;
    for (place, member) in chart.band.iter().enumerate() {
        writer.add_musician(place, member)?;
        writer.add_accompaniments(place, member)?;
        writer.add_lean(place, member)?;
    }
    writer.add_drummer()?;
    writer.add_tune_phrasing()?;
    for (index, section) in chart.sections.iter().enumerate() {
        writer.add_scene(index, section)?;
    }
    writer.builder.finish()
}

/// The one generator a track's clips play through: its kind, the set's section that holds generators of the kind, and
/// the track it plays.
struct PlayerChain<'p> {
    kind: &'p str,
    section: &'p str,
    track: &'p str,
}

/// A scene being filled: its place among the song's scenes, its name, and whether another section follows it.
struct SceneSpot<'s> {
    index: usize,
    scene: &'s str,
    leads_on: bool,
}

/// A clip to put: the track, its kind, the pattern's name as wanted, the figure it is made from, how often it plays,
/// and the player's state where the clip plays one, which chooses the player's Accompaniment.
struct ClipPlan<'p> {
    track: &'p str,
    kind: TrackKind,
    wanted: String,
    figure: Figure,
    repeat: i64,
    state: Option<State>,
}

/// What a chain plays: a member's Musician, by the member's place in the band; a member's Accompaniment for one state;
/// a member's Timing; or the drummer's Musician, which every drum track plays through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChainKey {
    Member(usize),
    Accompaniment(usize, State),
    Lean(usize),
    Drummer,
}

/// A song being written: the builder it goes through, its chart, each shared pattern added so far by the name it
/// wanted and the name it was given, each chain by what it plays, the tune's chain, and the drum tracks the song has.
struct SongWriter<'c> {
    builder: SongBuilder,
    chart: &'c Chart,
    patterns: Vec<(String, String)>,
    chains: Vec<(ChainKey, String)>,
    tune_chain: Option<String>,
    drum_tracks: Vec<DrumTrack>,
}

impl SongWriter<'_> {
    /// The song's key as a scale of the set in the song's scale, and the song's scale set to it.
    fn add_scale(&mut self) -> Result<(), String> {
        let frame = self.chart.frame;
        let kind = frame.scale_kind();
        let scale = NamedScale::of(frame.key, &kind).map_err(|problem| problem.message)?;
        let fills = [
            (fill::ROOT, frame.key.into()),
            (fill::KIND, kind.as_str().into()),
        ];
        let scale_name = self
            .builder
            .free_name(SetSection::SCALES, &named(MSG_WIZARD_SCALE, &fills));
        self.builder.add_scale(&scale_name, scale)?;
        self.builder
            .set_song_value(SongSetting::SCALE, Some(Data::text(&scale_name)));
        Ok(())
    }

    /// The guide track, muted, the tune's track, the band's tracks in order, then the drum tracks.
    fn add_tracks(&mut self) -> Result<(), String> {
        self.add_pitched_track(MSG_WIZARD_CHORDS_TRACK, GUIDE_SOUND)?;
        let muted = Some(Data::Bool(true));
        self.builder
            .set_track_value(MSG_WIZARD_CHORDS_TRACK, TrackSetting::MUTE, muted);
        self.add_pitched_track(MSG_WIZARD_TUNE_TRACK, self.chart.subgenre.tune_sound)?;
        for member in &self.chart.band {
            self.add_normal_track(member.style.track, &instrument_of(member))?;
        }
        for track in self.drum_tracks.clone() {
            let new_track = NewTrack {
                name: track.track_name(),
                place: None,
                kind: TrackKind::Drum,
            };
            self.builder.add_track(&new_track, &track.instrument())?;
        }
        Ok(())
    }

    /// A track of pitched notes, playing a General MIDI sound.
    fn add_pitched_track(&mut self, name: &str, sound: i64) -> Result<(), String> {
        self.add_normal_track(name, &Instrument::general_midi(Some(sound)))
    }

    /// A track of pitched notes playing an instrument.
    fn add_normal_track(&mut self, name: &str, instrument: &Instrument) -> Result<(), String> {
        let track = NewTrack {
            name,
            place: None,
            kind: TrackKind::Normal,
        };
        self.builder.add_track(&track, instrument)
    }

    /// A member's Musician, reading the guide track's chords and giving way to the tune, set as the member's type
    /// and touch say, and the chain its clips play through.
    fn add_musician(&mut self, place: usize, member: &BandMember) -> Result<(), String> {
        let Some(mut musician) = GeneratorSettings::of_kind(MUSICIAN) else {
            return Ok(());
        };
        musician.set_written(spec::INSTRUMENT, Some(Data::text(member.style.musician)));
        musician.set_written(CHORDS_FROM, Some(Data::text(MSG_WIZARD_CHORDS_TRACK)));
        musician.set_written(TUNE_FROM, Some(Data::text(MSG_WIZARD_TUNE_TRACK)));
        for (setting, value) in &member.touch {
            musician.set_written(setting, Some(value.clone()));
        }
        let player_chain = PlayerChain {
            kind: MUSICIAN,
            section: MUSICIANS,
            track: member.style.track,
        };
        let chain_name = self.add_player_chain(&player_chain, musician)?;
        self.chains.push((ChainKey::Member(place), chain_name));
        Ok(())
    }

    /// A member's Accompaniment for each state that has one, a guitar's strokes or a keys/band style, and the chain
    /// its clips play it through after the member's Musician.
    fn add_accompaniments(&mut self, place: usize, member: &BandMember) -> Result<(), String> {
        let accompaniments = match member.style.accompaniment {
            Accompaniment::AsWritten => return Ok(()),
            Accompaniment::Guitar(guitar) => guitar_accompaniments(guitar),
            Accompaniment::KeysBand(keys_band) => keys_band_accompaniments(keys_band),
        };
        for (state, accompaniment) in accompaniments {
            let named_for = state_pattern_name(member.style.track, state);
            let key = ChainKey::Accompaniment(place, state);
            self.add_keyed_chain(key, &named_for, accompaniment)?;
        }
        Ok(())
    }

    /// An Accompaniment generator named for a track's state, and the chain that plays it, kept under its key.
    fn add_keyed_chain(
        &mut self,
        key: ChainKey,
        named_for: &str,
        accompaniment: GeneratorSettings,
    ) -> Result<(), String> {
        let player_chain = PlayerChain {
            kind: ACCOMPANIMENT,
            section: ACCOMPANIMENTS,
            track: named_for,
        };
        let chain_name = self.add_player_chain(&player_chain, accompaniment)?;
        self.chains.push((key, chain_name));
        Ok(())
    }

    /// A member's Timing, where the member's type leans against the beat, and the chain its clips play it through
    /// last.
    fn add_lean(&mut self, place: usize, member: &BandMember) -> Result<(), String> {
        let Some(timing) = member.player_type.lean().and_then(timing_for) else {
            return Ok(());
        };
        let named_for = named(MSG_WIZARD_LEAN, &[(fill::NAME, member.style.track.into())]);
        let player_chain = PlayerChain {
            kind: TIMING,
            section: TIMINGS,
            track: &named_for,
        };
        let chain_name = self.add_player_chain(&player_chain, timing)?;
        self.chains.push((ChainKey::Lean(place), chain_name));
        Ok(())
    }

    /// The drummer's Musician, giving way to the tune, which every drum track's clips play through.
    fn add_drummer(&mut self) -> Result<(), String> {
        let Some(mut drummer) = GeneratorSettings::of_kind(MUSICIAN) else {
            return Ok(());
        };
        drummer.set_written(spec::INSTRUMENT, Some(Data::text(DRUMMER)));
        drummer.set_written(TUNE_FROM, Some(Data::text(MSG_WIZARD_TUNE_TRACK)));
        drummer.set_written(LOOSENESS, Some(Data::whole(DRUMMER_LOOSENESS)));
        let player_chain = PlayerChain {
            kind: MUSICIAN,
            section: MUSICIANS,
            track: DrumTrack::Kick.track_name(),
        };
        let chain_name = self.add_player_chain(&player_chain, drummer)?;
        self.chains.push((ChainKey::Drummer, chain_name));
        Ok(())
    }

    /// The names of the chains that play what the keys name, in the keys' order, leaving out a key with no chain.
    fn chains_of(&self, keys: &[ChainKey]) -> Vec<String> {
        keys.iter()
            .filter_map(|key| self.chains.iter().find(|(held, _)| held == key))
            .map(|(_, name)| name.clone())
            .collect()
    }

    /// A track's generator, under the next free name for the track, and the chain its clips play it through, under
    /// the next free name for the track's player; the chain's name.
    fn add_player_chain(
        &mut self,
        player_chain: &PlayerChain<'_>,
        settings: GeneratorSettings,
    ) -> Result<String, String> {
        let generator = self
            .builder
            .free_name(player_chain.section, player_chain.track);
        self.builder
            .add_generator(player_chain.section, &generator, settings)?;
        let mut chain = Chain::default();
        chain.add_step(player_chain.kind, &generator);
        let fills = [(fill::NAME, player_chain.track.into())];
        let chain_name = self
            .builder
            .free_name(SetSection::CHAINS, &named(MSG_WIZARD_PLAYER_CHAIN, &fills));
        self.builder.add_chain(&chain_name, chain)?;
        Ok(chain_name)
    }

    /// The tune's Phrasing and the chain its clips play through.
    fn add_tune_phrasing(&mut self) -> Result<(), String> {
        let Some(phrasing) = tune_phrasing() else {
            return Ok(());
        };
        let player_chain = PlayerChain {
            kind: PHRASING,
            section: PHRASINGS,
            track: MSG_WIZARD_TUNE_TRACK,
        };
        self.tune_chain = Some(self.add_player_chain(&player_chain, phrasing)?);
        Ok(())
    }

    /// A section's scene: the guide's chords, the tune, each playing member's clip and the drums.
    fn add_scene(&mut self, place: usize, section: &Section) -> Result<(), String> {
        let kind = section.part.section_kind();
        let fills = [
            (fill::PART, kind.into()),
            (fill::NUMBER, section.number.into()),
        ];
        let scene = named(MSG_WIZARD_SCENE, &fills);
        let index = self.builder.add_scene(&scene, Some(kind))?;
        let spot = SceneSpot {
            index,
            scene: &scene,
            leads_on: place + 1 < self.chart.sections.len(),
        };
        let guide = OwnClip {
            track: MSG_WIZARD_CHORDS_TRACK,
            pattern: guide_pattern(section)?,
            keys: &[],
        };
        self.put_own_pattern(&spot, guide)?;
        self.put_tune(&spot, section)?;
        for member in 0..self.chart.band.len() {
            self.put_member(member, section, &spot)?;
        }
        self.put_drums(place, section, &spot)
    }

    /// A section's tune, where it has one, played once in its scene through the tune's Phrasing.
    fn put_tune(&mut self, spot: &SceneSpot<'_>, section: &Section) -> Result<(), String> {
        if section.tune.is_empty() {
            return Ok(());
        }
        let name = self.add_own_pattern(spot, MSG_WIZARD_TUNE_TRACK, tune_pattern(section)?)?;
        let chains: Vec<&str> = self.tune_chain.iter().map(String::as_str).collect();
        let clip = NewClip {
            pattern: &name,
            repeat: 1,
            chains: &chains,
        };
        self.builder
            .put_clip(spot.index, MSG_WIZARD_TUNE_TRACK, &clip)
    }

    /// A member's clip in a section where the member plays, through the member's chain.
    fn put_member(
        &mut self,
        place: usize,
        section: &Section,
        spot: &SceneSpot<'_>,
    ) -> Result<(), String> {
        if !self.chart.plays(place, section) {
            return Ok(());
        }
        let Some(plan) = member_plan(&self.chart.band[place], section, spot) else {
            return Ok(());
        };
        let mut keys = vec![ChainKey::Member(place)];
        keys.extend(
            plan.state
                .map(|state| ChainKey::Accompaniment(place, state)),
        );
        keys.push(ChainKey::Lean(place));
        self.put_shared(spot, &plan, &keys)
    }

    /// A shared pattern's clip in a scene, through the chains the keys name.
    fn put_shared(
        &mut self,
        spot: &SceneSpot<'_>,
        plan: &ClipPlan<'_>,
        keys: &[ChainKey],
    ) -> Result<(), String> {
        let pattern = self.shared_pattern(plan)?;
        let chains = self.chains_of(keys);
        let names: Vec<&str> = chains.iter().map(String::as_str).collect();
        let clip = NewClip {
            pattern: &pattern,
            repeat: plan.repeat,
            chains: &names,
        };
        self.builder.put_clip(spot.index, plan.track, &clip)
    }

    /// The drums of a section: each drum track's groove for the drummer's state, and the crash where the section
    /// lifts the song; in the ending, the last hit.
    fn put_drums(
        &mut self,
        place: usize,
        section: &Section,
        spot: &SceneSpot<'_>,
    ) -> Result<(), String> {
        if section.part == Part::Ending {
            return self.put_last_hit(spot);
        }
        if lifts(self.chart, place) {
            self.put_own_figure(spot, DrumTrack::Crash, &crash())?;
        }
        let drums = &self.chart.subgenre.drums;
        let state = drums.state_at(section.energy);
        for track in self.drum_tracks.clone() {
            let groove = groove_on(drums.bar_in(state), track);
            let played = PlayedGroove {
                track,
                groove,
                state,
                bars: section.bars(),
            };
            self.put_groove(spot, played)?;
        }
        Ok(())
    }

    /// One drum track's clip: its groove for the section, ending in the fill where the section leads on.
    fn put_groove(&mut self, spot: &SceneSpot<'_>, played: PlayedGroove) -> Result<(), String> {
        let track = played.track;
        let fill = fill_bar(track, &played.groove, Fill::at(spot.index)).filter(|_| spot.leads_on);
        if let Some(fill) = fill {
            let whole = played
                .groove
                .ending_in(played.bars.saturating_sub(1), &fill);
            return self.put_own_figure(spot, track, &whole);
        }
        if played.groove.is_silent() {
            return Ok(());
        }
        let plan = ClipPlan {
            track: track.track_name(),
            kind: TrackKind::Drum,
            wanted: state_pattern_name(track.track_name(), played.state),
            figure: played.groove,
            repeat: played.bars as i64,
            state: None,
        };
        self.put_shared(spot, &plan, &[ChainKey::Drummer])
    }

    /// The last chord's hit: the kick and the crash together, once.
    fn put_last_hit(&mut self, spot: &SceneSpot<'_>) -> Result<(), String> {
        self.put_own_figure(spot, DrumTrack::Crash, &crash())?;
        let full = self.chart.subgenre.drums.bar_in(State::Full);
        let kick = groove_on(full, DrumTrack::Kick);
        let first_only = Figure::of_eighths(|place| kick.steps[place].filter(|_| place == 0));
        self.put_own_figure(spot, DrumTrack::Kick, &first_only)
    }

    /// A drum figure of the section's own, played once in its scene; nothing for a figure that strikes nothing.
    fn put_own_figure(
        &mut self,
        spot: &SceneSpot<'_>,
        track: DrumTrack,
        figure: &Figure,
    ) -> Result<(), String> {
        if figure.is_silent() {
            return Ok(());
        }
        let pattern = figure.to_pattern(track.track_name(), TrackKind::Drum)?;
        let own = OwnClip {
            track: track.track_name(),
            pattern,
            keys: &[ChainKey::Drummer],
        };
        self.put_own_pattern(spot, own)
    }

    /// A pattern of a section's own on a track, named for the track and the scene, played once in the scene through
    /// the chains its keys name.
    fn put_own_pattern(&mut self, spot: &SceneSpot<'_>, own: OwnClip<'_>) -> Result<(), String> {
        let name = self.add_own_pattern(spot, own.track, own.pattern)?;
        let chains = self.chains_of(own.keys);
        let names: Vec<&str> = chains.iter().map(String::as_str).collect();
        let clip = NewClip {
            pattern: &name,
            repeat: 1,
            chains: &names,
        };
        self.builder.put_clip(spot.index, own.track, &clip)
    }

    /// A pattern of a section's own, added under the next free name for the track and the scene; the name it was given.
    fn add_own_pattern(
        &mut self,
        spot: &SceneSpot<'_>,
        track: &str,
        pattern: Pattern,
    ) -> Result<String, String> {
        let fills = [(fill::NAME, track.into()), (fill::SCENE, spot.scene.into())];
        let wanted = named(MSG_WIZARD_SECTION_PATTERN, &fills);
        let name = self.builder.free_name(SetSection::PATTERNS, &wanted);
        self.builder.add_pattern(&name, pattern)?;
        Ok(name)
    }

    /// The name of a pattern every section asking for it plays: added the first time it is asked for, under the next
    /// free name where the set has its own.
    fn shared_pattern(&mut self, plan: &ClipPlan<'_>) -> Result<String, String> {
        if let Some((_, given)) = self
            .patterns
            .iter()
            .find(|(asked, _)| *asked == plan.wanted)
        {
            return Ok(given.clone());
        }
        let given = self.builder.free_name(SetSection::PATTERNS, &plan.wanted);
        let made = plan.figure.to_pattern(plan.track, plan.kind)?;
        self.builder.add_pattern(&given, made)?;
        self.patterns.push((plan.wanted.clone(), given.clone()));
        Ok(given)
    }
}

/// A pattern of a section's own to put on a track, and what its clip plays through.
struct OwnClip<'o> {
    track: &'o str,
    pattern: Pattern,
    keys: &'o [ChainKey],
}

/// A drum track's groove in a section: the track, the bar it strikes, the drummer's state and the section's bars.
struct PlayedGroove {
    track: DrumTrack,
    groove: Figure,
    state: State,
    bars: usize,
}

/// What a member plays in a section: the last chord in the ending, the solo where the lead takes one, otherwise the
/// way of the member's state; None where that state plays nothing.
fn member_plan(
    member: &BandMember,
    section: &Section,
    spot: &SceneSpot<'_>,
) -> Option<ClipPlan<'static>> {
    let style = member.style;
    if section.part == Part::Ending {
        return Some(last_chord_plan(style));
    }
    if section.part == Part::Solo && style.job == Job::Lead {
        return Some(solo_plan(style, section, spot));
    }
    let state = style.state_at(section.energy).unwrap_or(State::Light);
    Some(ClipPlan {
        track: style.track,
        kind: TrackKind::Normal,
        wanted: state_pattern_name(style.track, state),
        figure: way_figure(style.way_in(state)?, style.octave),
        repeat: section.bars() as i64,
        state: Some(state),
    })
}

/// A player's last chord, struck once.
fn last_chord_plan(style: &PlayerStyle) -> ClipPlan<'static> {
    let fills = [(fill::NAME, style.track.into())];
    ClipPlan {
        track: style.track,
        kind: TrackKind::Normal,
        wanted: named(MSG_WIZARD_LAST_CHORD_PATTERN, &fills),
        figure: last_chord(style),
        repeat: 1,
        state: None,
    }
}

/// The lead's solo in a section, a pattern of the section's own.
fn solo_plan(style: &PlayerStyle, section: &Section, spot: &SceneSpot<'_>) -> ClipPlan<'static> {
    let fills = [
        (fill::NAME, style.track.into()),
        (fill::SCENE, spot.scene.into()),
    ];
    ClipPlan {
        track: style.track,
        kind: TrackKind::Normal,
        wanted: named(MSG_WIZARD_SECTION_PATTERN, &fills),
        figure: line_figure(&section.solo, section.bars(), SOLO_STRENGTH),
        repeat: 1,
        state: None,
    }
}

/// A member's instrument: its General MIDI sound, an organ's played through the rotating speaker cabinet and an
/// electric guitar's through a mild drive.
fn instrument_of(member: &BandMember) -> Instrument {
    let sound = member.sound;
    if matches!(member.style.musician, BACKING_ORGAN | LEAD_ORGAN) {
        return Instrument::general_midi_through(sound, ROTARY, &[]);
    }
    if ELECTRIC_GUITARS.contains(&sound) && member.style.job != Job::Bass {
        let mild = [(spec::AMOUNT, Data::whole(MILD_DRIVE))];
        return Instrument::general_midi_through(sound, DRIVE_EFFECT, &mild);
    }
    Instrument::general_midi(Some(sound))
}

/// Whether a section lifts the song, so that the drums land it with the crash: a chorus, a solo, or a section louder
/// than the one before it.
fn lifts(chart: &Chart, place: usize) -> bool {
    let section = &chart.sections[place];
    let louder = place
        .checked_sub(1)
        .is_some_and(|before| chart.sections[before].energy < section.energy);
    louder || matches!(section.part, Part::Chorus | Part::Solo)
}

/// The name a track's pattern for a state wants.
fn state_pattern_name(track: &str, state: State) -> String {
    let fills = [
        (fill::NAME, track.into()),
        (fill::STATE, state.word().into()),
    ];
    named(MSG_WIZARD_STATE_PATTERN, &fills)
}

impl State {
    /// The state's word in a pattern's name.
    fn word(self) -> &'static str {
        match self {
            State::Light => MSG_WIZARD_LIGHT_STATE,
            State::Medium => MSG_WIZARD_MEDIUM_STATE,
            State::Strong => MSG_WIZARD_STRONG_STATE,
            State::Full => MSG_WIZARD_FULL_STATE,
        }
    }
}
