// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chart written into a set as an ordinary song, through the model's song builder: its scale and style, the muted
//! `CHORDS` guide track and the band's tracks in order, each pitched player's Musician and chain, and a scene a
//! section, marked as its kind of section, holding the guide's chords and each player's figure for the part. Every
//! name the set already uses is left alone: a scale, pattern, generator or chain gets the next free name instead.

pub mod figure;
pub mod fills;
pub mod guide;
pub mod kit;
pub mod phrasing;
pub mod players;
pub mod tune;

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits::NewTrack;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::named::{Chain, GeneratorSettings, NamedScale};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song_builder::{NewClip, SongBuilder};
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::file_format::{ScaleKind, Section as SetSection, SongSetting, TrackSetting};
use llamatron_names::generator_names::{
    CHORDS_FROM, MUSICIAN, MUSICIANS, PHRASING, PHRASINGS, TUNE_FROM,
};
use llamatron_names::{fill, spec};
use llamatron_strings::named;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_PART_PATTERN, MSG_WIZARD_PLAYER_CHAIN, MSG_WIZARD_SCALE,
    MSG_WIZARD_SCENE, MSG_WIZARD_SECTION_PATTERN, MSG_WIZARD_TUNE_TRACK,
};

use crate::chart::{Chart, Section};
use crate::writing::figure::Figure;
use crate::writing::fills::{fill_bar, Fill};
use crate::writing::guide::guide_pattern;
use crate::writing::phrasing::tune_phrasing;
use crate::writing::players::{Player, Repeat, BAND};
use crate::writing::tune::tune_pattern;

/// The General MIDI sound the muted guide track keeps, a pad, so that unmuting it plays its chords plainly.
const GUIDE_SOUND: i64 = 90;

/// A set with a chart's song added under a name; or why the set refuses it.
pub fn write_song(set: &Setlist, chart: &Chart, name: &str) -> Result<Setlist, String> {
    let mut writer = SongWriter {
        builder: SongBuilder::start(set, name, chart.frame.tempo)?,
        chart,
        patterns: Vec::new(),
        chains: Vec::new(),
        tune_chain: None,
    };
    writer.add_scale()?;
    writer
        .builder
        .set_style(chart.subgenre.genre, chart.subgenre.name);
    writer.add_tracks()?;
    for player in BAND {
        writer.add_musician(player)?;
    }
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

/// A song being written: the builder it goes through, its chart, each band pattern added so far by the name it
/// wanted and the name it was given, each player's chain by its given name, and the tune's chain.
struct SongWriter<'c> {
    builder: SongBuilder,
    chart: &'c Chart,
    patterns: Vec<(String, String)>,
    chains: Vec<(Player, String)>,
    tune_chain: Option<String>,
}

impl SongWriter<'_> {
    /// The song's key as a major scale of the set, and the song's scale set to it.
    fn add_scale(&mut self) -> Result<(), String> {
        let key = self.chart.frame.key;
        let scale = NamedScale::of(key, ScaleKind::MAJOR).map_err(|problem| problem.message)?;
        let fills = [
            (fill::ROOT, key.into()),
            (fill::KIND, ScaleKind::MAJOR.into()),
        ];
        let scale_name = self
            .builder
            .free_name(SetSection::SCALES, &named(MSG_WIZARD_SCALE, &fills));
        self.builder.add_scale(&scale_name, scale)?;
        self.builder
            .set_song_value(SongSetting::SCALE, Some(Data::text(&scale_name)));
        Ok(())
    }

    /// The guide track, muted, the tune's track, then the band's tracks in order.
    fn add_tracks(&mut self) -> Result<(), String> {
        self.add_pitched_track(MSG_WIZARD_CHORDS_TRACK, GUIDE_SOUND)?;
        let muted = Some(Data::Bool(true));
        self.builder
            .set_track_value(MSG_WIZARD_CHORDS_TRACK, TrackSetting::MUTE, muted);
        self.add_pitched_track(MSG_WIZARD_TUNE_TRACK, self.chart.subgenre.band.tune)?;
        for player in BAND {
            let track = NewTrack {
                name: player.track_name(),
                place: None,
                kind: player.kind(),
            };
            let instrument = player.instrument(&self.chart.subgenre.band);
            self.builder.add_track(&track, &instrument)?;
        }
        Ok(())
    }

    /// A track of pitched notes, playing a General MIDI sound.
    fn add_pitched_track(&mut self, name: &str, sound: i64) -> Result<(), String> {
        let track = NewTrack {
            name,
            place: None,
            kind: TrackKind::Normal,
        };
        self.builder
            .add_track(&track, &Instrument::general_midi(Some(sound)))
    }

    /// A pitched player's Musician, reading the guide track's chords, and the chain its clips play through.
    fn add_musician(&mut self, player: Player) -> Result<(), String> {
        let Some(kind) = player.musician() else {
            return Ok(());
        };
        let Some(mut musician) = GeneratorSettings::of_kind(MUSICIAN) else {
            return Ok(());
        };
        musician.set_written(spec::INSTRUMENT, Some(Data::text(kind)));
        musician.set_written(CHORDS_FROM, Some(Data::text(MSG_WIZARD_CHORDS_TRACK)));
        musician.set_written(TUNE_FROM, Some(Data::text(MSG_WIZARD_TUNE_TRACK)));
        let player_chain = PlayerChain {
            kind: MUSICIAN,
            section: MUSICIANS,
            track: player.track_name(),
        };
        let chain_name = self.add_player_chain(&player_chain, musician)?;
        self.chains.push((player, chain_name));
        Ok(())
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

    /// A section's scene: the guide's chords for the section and each player's figure for its part.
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
        self.put_own_pattern(&spot, MSG_WIZARD_CHORDS_TRACK, guide_pattern(section)?)?;
        self.put_tune(&spot, section)?;
        for player in BAND {
            self.put_player(player, section, &spot)?;
        }
        Ok(())
    }

    /// A drum's clip in a section that leads into another: its groove to the last bar, which ends in the fill, as a
    /// pattern of the section's own. Whether it put one: never for the pitched players, the crash, or the last section.
    fn put_fill(
        &mut self,
        player: Player,
        section: &Section,
        spot: &SceneSpot<'_>,
    ) -> Result<bool, String> {
        if !spot.leads_on {
            return Ok(false);
        }
        let groove = player
            .figure(section.part, self.chart)
            .map_or_else(|| Figure::of_eighths(|_| None), |(groove, _)| groove);
        let Some(fill) = fill_bar(player, &groove, Fill::at(spot.index)) else {
            return Ok(false);
        };
        let whole = groove.ending_in(section.bars().saturating_sub(1), &fill);
        let made = whole.to_pattern(player.track_name(), player.kind())?;
        self.put_own_pattern(spot, player.track_name(), made)?;
        Ok(true)
    }

    /// A pattern of a section's own on a track, named for the track and the scene, played once in the scene.
    fn put_own_pattern(
        &mut self,
        spot: &SceneSpot<'_>,
        track: &str,
        pattern: Pattern,
    ) -> Result<(), String> {
        let name = self.add_own_pattern(spot, track, pattern)?;
        let clip = NewClip {
            pattern: &name,
            repeat: 1,
            chains: &[],
        };
        self.builder.put_clip(spot.index, track, &clip)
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

    /// A player's clip in a section's scene: a drum's groove ending in the fill where the section leads on, otherwise
    /// the player's figure for the part, through its chain. A player who sits the part out gets no clip.
    fn put_player(
        &mut self,
        player: Player,
        section: &Section,
        spot: &SceneSpot<'_>,
    ) -> Result<(), String> {
        if self.put_fill(player, section, spot)? {
            return Ok(());
        }
        let Some((figure, repeat)) = player.figure(section.part, self.chart) else {
            return Ok(());
        };
        let pattern = self.part_pattern(player, section, &figure)?;
        let chains: Vec<&str> = self
            .chains
            .iter()
            .filter(|(chained, _)| *chained == player)
            .map(|(_, name)| name.as_str())
            .collect();
        let clip = NewClip {
            pattern: &pattern,
            repeat: repeat.times_in(section),
            chains: &chains,
        };
        self.builder
            .put_clip(spot.index, player.track_name(), &clip)
    }

    /// The name of a player's pattern for a section's part, which every section of that part plays: the figure is
    /// added the first time it is asked for, under the next free name where the set has its own.
    fn part_pattern(
        &mut self,
        player: Player,
        section: &Section,
        figure: &Figure,
    ) -> Result<String, String> {
        let fills = [
            (fill::NAME, player.track_name().into()),
            (fill::PART, section.part.section_kind().into()),
        ];
        let wanted = named(MSG_WIZARD_PART_PATTERN, &fills);
        if let Some((_, given)) = self.patterns.iter().find(|(asked, _)| *asked == wanted) {
            return Ok(given.clone());
        }
        let given = self.builder.free_name(SetSection::PATTERNS, &wanted);
        let made = figure.to_pattern(player.track_name(), player.kind())?;
        self.builder.add_pattern(&given, made)?;
        self.patterns.push((wanted, given.clone()));
        Ok(given)
    }
}

impl Repeat {
    /// How many times a figure a bar long plays in a section.
    fn times_in(self, section: &Section) -> i64 {
        match self {
            Repeat::EveryBar => section.bars() as i64,
            Repeat::Once => 1,
        }
    }
}
