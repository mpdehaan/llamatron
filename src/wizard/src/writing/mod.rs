// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chart written into a set as an ordinary song, through the model's song builder: its scale and style, the muted
//! `CHORDS` guide track and the band's tracks in order, each pitched player's Musician and chain, and a scene a
//! section, marked as its kind of section, holding the guide's chords and each player's figure for the part. Every
//! name the set already uses is left alone: a scale, pattern, generator or chain gets the next free name instead.

pub mod figure;
pub mod guide;
pub mod kit;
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
use llamatron_names::generator_names::{CHORDS_FROM, MUSICIAN, MUSICIANS, TUNE_FROM};
use llamatron_names::{fill, spec};
use llamatron_strings::named;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CHORDS_TRACK, MSG_WIZARD_PART_PATTERN, MSG_WIZARD_PLAYER_CHAIN, MSG_WIZARD_SCALE,
    MSG_WIZARD_SCENE, MSG_WIZARD_SECTION_PATTERN, MSG_WIZARD_TUNE_TRACK,
};

use crate::chart::{Chart, Section};
use crate::writing::figure::Figure;
use crate::writing::guide::guide_pattern;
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
    };
    writer.add_scale()?;
    writer
        .builder
        .set_style(chart.subgenre.genre, chart.subgenre.name);
    writer.add_tracks()?;
    for player in BAND {
        writer.add_musician(player)?;
    }
    for section in &chart.sections {
        writer.add_scene(section)?;
    }
    writer.builder.finish()
}

/// A scene being filled: its place among the song's scenes and its name.
struct SceneSpot<'s> {
    index: usize,
    scene: &'s str,
}

/// A song being written: the builder it goes through, its chart, each band pattern added so far by the name it
/// wanted and the name it was given, and each player's chain by its given name.
struct SongWriter<'c> {
    builder: SongBuilder,
    chart: &'c Chart,
    patterns: Vec<(String, String)>,
    chains: Vec<(Player, String)>,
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
        let generator = self.builder.free_name(MUSICIANS, player.track_name());
        self.builder
            .add_generator(MUSICIANS, &generator, musician)?;
        let mut chain = Chain::default();
        chain.add_step(MUSICIAN, &generator);
        let fills = [(fill::NAME, player.track_name().into())];
        let chain_name = self
            .builder
            .free_name(SetSection::CHAINS, &named(MSG_WIZARD_PLAYER_CHAIN, &fills));
        self.builder.add_chain(&chain_name, chain)?;
        self.chains.push((player, chain_name));
        Ok(())
    }

    /// A section's scene: the guide's chords for the section and each player's figure for its part.
    fn add_scene(&mut self, section: &Section) -> Result<(), String> {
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
        };
        self.put_own_pattern(&spot, MSG_WIZARD_CHORDS_TRACK, guide_pattern(section)?)?;
        if !section.tune.is_empty() {
            self.put_own_pattern(&spot, MSG_WIZARD_TUNE_TRACK, tune_pattern(section)?)?;
        }
        for player in BAND {
            self.put_player(player, section, index)?;
        }
        Ok(())
    }

    /// A pattern of a section's own on a track, named for the track and the scene, played once in the scene.
    fn put_own_pattern(
        &mut self,
        spot: &SceneSpot<'_>,
        track: &str,
        pattern: Pattern,
    ) -> Result<(), String> {
        let fills = [(fill::NAME, track.into()), (fill::SCENE, spot.scene.into())];
        let wanted = named(MSG_WIZARD_SECTION_PATTERN, &fills);
        let name = self.builder.free_name(SetSection::PATTERNS, &wanted);
        self.builder.add_pattern(&name, pattern)?;
        let clip = NewClip {
            pattern: &name,
            repeat: 1,
            chains: &[],
        };
        self.builder.put_clip(spot.index, track, &clip)
    }

    /// A player's clip in a section's scene, playing its figure for the part through its chain. A player who sits the
    /// part out gets no clip.
    fn put_player(
        &mut self,
        player: Player,
        section: &Section,
        index: usize,
    ) -> Result<(), String> {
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
        self.builder.put_clip(index, player.track_name(), &clip)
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
