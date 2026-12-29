// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing by where the person is: Play and Listen by the page shown and its cursor, Stop and the emergency stop, each
//! with what the status then says.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_math::Rational;
use llamatron_model::addresses::rows_address::RowsAddress;
use llamatron_model::commands::action::PlaybackRequest;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::objects::global::midi_input::AUDITION_NOTES;
use llamatron_model::objects::ids::{ClipId, SceneId, TrackId};
use llamatron_model::objects::instrument::listened_instrument::instrument_key;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::player::ClipLaunch;
use llamatron_playback::realtime::preview::{PatternToHear, PreviewSource};
use llamatron_strings::text::messages::MSG_STOPPED;

use crate::navigation::focus::{FieldId, Focus};
use crate::navigation::page_address::PageAddress;
use crate::navigation::page_context::PageContext;
use crate::prompts::{Dropdown, Reply};
use crate::set_session::SetSession;

/// The first scene, which the song plays from.
const FIRST_SCENE: usize = 0;

/// What starting to play says: the status's text, empty where it says nothing, or the refusal; none where nothing
/// started.
pub type Started = Option<Result<String, Refused>>;

/// Loop every clip of the scene at a place of a document's current song together; none where it has no such scene.
pub(crate) fn loop_scene(playback: &mut Playback, document: &Document, index: usize) -> Started {
    let song = document.song();
    let scene = song.scene(index)?;
    let has_clip = |track: &TrackId| scene.clip_slot(*track).is_some();
    let tracks = song.track_ids().into_iter().filter(has_clip).collect();
    let launch = ClipLaunch { scene: index, tracks, forever: true };
    Some(playback.loop_clips(document, launch, &song.scene_name(index)))
}

impl SetSession {
    /// Stop everything playing: the song, a clip and the pattern preview; the keys of a MIDI keyboard then say their
    /// instrument's Words from the first.
    pub fn stop(&mut self) {
        self.stop_heard_song();
        self.playback.stop();
        self.playback.restart_key_words();
        self.tell(MSG_STOPPED.to_string());
    }

    /// What starting to play says in the status, a refusal shown as every refusal is; where what plays is heard through
    /// another sound output than the one chosen, that is said in its place.
    pub fn say_started(&mut self, started: Started) {
        match started {
            Some(Ok(_)) if self.playback.missing_output_text().is_some() => {
                self.say_missing_output();
            }
            Some(Ok(said)) if said.is_empty() => {}
            Some(Ok(said)) => self.tell(said),
            Some(Err(refusal)) => self.show_refusal(refusal),
            None => {}
        }
    }

    /// Say in the status that what plays is heard through another sound output than the one chosen, where it is.
    pub(crate) fn say_missing_output(&mut self) {
        if let Some(text) = self.playback.missing_output_text().map(str::to_string) {
            self.tell(text);
        }
    }

    /// Say in the status why no sound output can be opened, where the device chosen lacks the outputs chosen.
    pub(crate) fn say_output_refusal(&mut self) {
        if let Some(text) = self.playback.output_refusal() {
            self.tell(text);
        }
    }

    /// Play through the sound output that the global settings choose from now on, what plays stopped where that is
    /// another than before.
    pub(crate) fn follow_sound_output(&mut self) {
        if self.playback.play_through_output(self.document.global().audio_output()) {
            self.stop_heard_song();
        }
    }

    /// The emergency stop: everything stopped, even where no channel needs silencing, and every channel the
    /// instruments use silenced, as the status says.
    pub fn silence(&mut self) {
        let said = self.playback.silence(&self.document);
        self.tell(said);
    }

    /// The track whose Instrument page is shown; none on any other page.
    pub(crate) fn instrument_page_track(&self) -> Option<TrackId> {
        match self.navigation.trail().top().address {
            PageAddress::Track { track, half: TrackHalf::Instrument } => Some(track),
            _ => None,
        }
    }

    /// Whether the page shown is a track's Instrument page.
    pub fn is_on_instrument_page(&self) -> bool {
        self.instrument_page_track().is_some()
    }

    /// The instrument of its own the track of the Instrument page shown plays; none on any other page, or where the
    /// track plays another's.
    pub(crate) fn page_instrument(&self) -> Option<&Instrument> {
        let track = self.document.song().track(self.instrument_page_track()?)?;
        Some(track.own_instrument()).filter(|instrument| instrument.other_track().is_none())
    }

    /// Whether the page shown has a sound of its own to preview, map and listen to: a track's Instrument page whose
    /// track plays an instrument of its own.
    pub fn has_own_sound(&self) -> bool {
        self.page_instrument().is_some()
    }

    /// Whether the page shown is that of an instrument that says Words, as Speech does.
    pub fn has_preview_words(&self) -> bool {
        self.page_instrument().is_some_and(Instrument::says_words)
    }

    /// Whether the page shown has something of its own that L listens to: a clip's, a pattern's, a scale's, a track's
    /// Instrument page with a sound of its own, or a page of a song being made with a part of it chosen.
    pub fn is_listened_to(&self) -> bool {
        self.page().address.is_listened_to() || self.has_own_sound() || self.has_part_to_hear()
    }

    /// Whether a request of what plays is on, its button lit and asking it again stopping what plays: Listen while a
    /// Listen plays; Play and Loop while anything does.
    pub fn is_on(&self, request: PlaybackRequest) -> bool {
        let is_part_heard = self.heard_song.is_some() && self.playback.is_playing();
        match request {
            PlaybackRequest::Listen => is_part_heard || self.playback.is_listening(),
            PlaybackRequest::Play | PlaybackRequest::Loop => self.playback.is_playing(),
            PlaybackRequest::Stop
            | PlaybackRequest::Silence
            | PlaybackRequest::OpenPlugin
            | PlaybackRequest::MeasureLatency => false,
        }
    }

    /// Play what the page shows: on Arrange, the song from the scene the cursor is on, or the clip the cursor is on, once
    /// on its own, or the song from its first scene; on a scene's page, the song from that scene; on a page reached from
    /// a clip, that clip looped; on a page of a song being made, the part of it chosen; on a pattern's or a scale's page
    /// of its own, the pattern looped or the scale once; on a page reached from a track, the track's preview pattern; and
    /// on any other, the song from its first scene.
    pub fn play(&mut self) -> Started {
        self.stop_heard_song();
        let visit = self.navigation.trail().top();
        match (visit.address.clone(), visit.context.clone()) {
            (PageAddress::Arrange, _) => self.play_on_arrange(),
            (PageAddress::Scene { scene }, _) | (_, PageContext::Scene(scene)) => {
                self.play_from_scene_of(scene)
            }
            (_, PageContext::Clip(clip)) => self.listen_to_clip(clip),
            (PageAddress::Pending(_), _) if self.has_part_to_hear() => self.listen_to_part(),
            (PageAddress::Item { mode: SidebarMode::Patterns, .. }, _) => {
                self.listen_to_pattern_shown()
            }
            (PageAddress::Item { mode: SidebarMode::Scales, name }, _) => {
                Some(self.playback.listen_to_scale(&self.document, &name))
            }
            (PageAddress::Track { track, .. }, _) | (_, PageContext::Track(track)) => {
                self.listen_to_instrument_of(track)
            }
            _ => self.play_from_first_scene(),
        }
    }

    /// Play by where Arrange's cursor is: the song from the scene it is on; the clip it is on, once on its own, and
    /// nothing on an empty cell; anywhere else, the song from its first scene.
    fn play_on_arrange(&mut self) -> Started {
        match self.navigation.trail().top().cursor {
            Some(Focus::SceneHeader(scene)) => self.play_from_scene_of(scene),
            Some(Focus::Clip { track, scene }) => {
                let index = self.document.song().clip_scene(scene, track)?;
                Some(self.playback.play_clip(&self.document, index, track))
            }
            _ => self.play_from_first_scene(),
        }
    }

    /// Listen to what the page shows, as L does: with an instrument's sound picker open, the sound under its cursor
    /// tried once through the instrument (3465, 3561); on a clip's page, the clip looped on its own, refused where its
    /// instrument cannot sound; on a pattern's page, the pattern looped on its own; on a scale's page, the scale once on
    /// the way up; on a track's Instrument page, its instrument, or the one drum of it chosen; on a page of a song being
    /// made, the part of it chosen, looped; nothing on any other page.
    pub fn listen(&mut self) -> Started {
        if let Some((instrument, sound)) = self.sound_under_cursor() {
            let tried = self.playback.try_sound(&self.document, &instrument, sound);
            return Some(tried.map(|()| String::new()));
        }
        if let PageAddress::Pending(_) = self.page().address {
            return self.listen_to_part();
        }
        match self.navigation.trail().top().address.clone() {
            PageAddress::Clip { track, scene } => self.listen_to_clip(ClipId { scene, track }),
            PageAddress::Item { mode: SidebarMode::Patterns, .. } => self.listen_to_pattern_shown(),
            PageAddress::Item { mode: SidebarMode::Scales, name } => {
                Some(self.playback.listen_to_scale(&self.document, &name))
            }
            PageAddress::Track { track, half: TrackHalf::Instrument } => {
                self.listen_to_instrument_of(track)
            }
            _ => None,
        }
    }

    /// Loop a clip on its own, refused where its instrument cannot sound; nothing on an empty cell.
    fn listen_to_clip(&mut self, ClipId { scene, track }: ClipId) -> Started {
        let document = &self.document;
        let index = document.song().clip_scene(scene, track)?;
        match Playback::clip_refusal(document, track) {
            Some(refusal) => Some(Err(refusal)),
            None => Some(self.playback.listen_to_clip(document, index, track)),
        }
    }

    /// Loop the pattern whose page is shown on its own; nothing on any other page.
    fn listen_to_pattern_shown(&mut self) -> Started {
        let listened = self.pattern_to_hear()?;
        Some(self.playback.listen_to_pattern(&self.document, &listened))
    }

    /// Listen to the instrument that a track plays through: the drum of a kit whose tab is shown, once; else its preview
    /// pattern, again and again. Nothing where the track has no instrument.
    fn listen_to_instrument_of(&mut self, track: TrackId) -> Started {
        let document = &self.document;
        let instrument = instrument_key(document.setlist(), document.current_song_name(), track)?;
        match self.navigation.trail().top().shown_drum(document.scope()) {
            Some(drum) => {
                let struck = self.playback.listen_to_drum(document, &instrument, drum);
                Some(struck.map(|()| String::new()))
            }
            None => Some(self.playback.listen_to_instrument(document, &instrument)),
        }
    }

    /// While a pattern's Listen plays, the pattern whose page is now shown listened to in its place, at once from its
    /// first step, as the status says, where it is another pattern (3550 A); the first stopped even where the one shown
    /// is refused, so that Listen never goes on playing a pattern whose page is no longer shown. Nothing where no
    /// pattern's Listen plays or no pattern's page is shown.
    pub fn listen_to_shown_pattern(&mut self) {
        let Some(PreviewSource::Pattern(playing)) = self.playback.preview().playing() else {
            return;
        };
        let Some(shown) = self.pattern_to_hear() else { return };
        if playing.pattern == shown.pattern {
            return;
        }
        self.playback.stop();
        let started = self.listen();
        self.say_started(started);
    }

    /// Loop what Arrange's cursor is on, as L does there (LOOP-1.1): the corner the song, a scene's name every clip of
    /// the scene together, a clip on its own, refused where its instrument cannot sound; nothing anywhere else.
    pub fn loop_here(&mut self) -> Started {
        let visit = self.navigation.trail().top();
        if visit.address != PageAddress::Arrange {
            return None;
        }
        let document = &self.document;
        let song = document.song();
        match visit.cursor.clone()? {
            Focus::Corner => Some(self.playback.loop_song(document)),
            Focus::SceneHeader(scene) => {
                loop_scene(&mut self.playback, document, song.scene_index(scene)?)
            }
            Focus::Clip { track, scene } => {
                let index = song.clip_scene(scene, track)?;
                if let Some(refusal) = Playback::clip_refusal(document, track) {
                    return Some(Err(refusal));
                }
                let launch = ClipLaunch { scene: index, tracks: vec![track], forever: true };
                let what = Playback::clip_on_track(document, index, track);
                Some(self.playback.loop_clips(document, launch, &what))
            }
            _ => None,
        }
    }

    /// The pattern whose page is shown, heard through the instrument of the track whose clip opened its page, where one
    /// did, as the text UI heard it: what its Listen, a note put on its roll and a kit voice's hit play through; none on
    /// any other page.
    pub fn pattern_to_hear(&self) -> Option<PatternToHear> {
        let visit = self.navigation.trail().top();
        let PageAddress::Item { mode: SidebarMode::Patterns, name } = &visit.address else {
            return None;
        };
        Some(PatternToHear { pattern: name.clone(), opened_track: visit.opened_track() })
    }

    /// A note an edit just wrote on the pattern shown, heard once by the step it starts on (1008 A, 1546 A, MIDI-1.7,
    /// 3484 A), or, while a Listen plays, from its next time round (2937); one that cannot be heard, such as where no
    /// sound can play, says nothing, so that writing notes never stops for it. Nothing is heard while the global
    /// Audition notes is off (MIDI-1.15).
    pub(crate) fn hear_note(&mut self, start: usize) {
        if !self.document.global().get(&AUDITION_NOTES) {
            return;
        }
        let Some(listened) = self.pattern_to_hear() else { return };
        self.playback.hear_note(&self.document, &listened, start).ok();
    }

    /// The General MIDI sound under the cursor of an instrument's sound picker open in its dropdown, by its number, with
    /// the instrument's key: the choice its field's row stores at the cursor's row; none where no sound picker is open
    /// or its cursor is on no numbered sound.
    pub fn sound_under_cursor(&self) -> Option<(String, i64)> {
        let (_, cursor) = self.picker()?;
        let (instrument, row) = self.picked_sound_row()?;
        let key = FieldPicker::of(&row).keys.get(cursor)?.clone()?;
        Some((instrument, Rational::parse_whole(&key).ok()?))
    }

    /// The instrument whose sound picker is open, with its sound's row; none where another picker or none is open.
    pub(crate) fn picked_sound_row(&self) -> Option<(String, ResolvedRow)> {
        let state = self.prompt()?;
        let Some(Dropdown::Field(FieldId::Setting { setting, .. })) = state.dropdown() else {
            return None;
        };
        let rows = state.rows()?;
        let RowsAddress::Instrument(instrument) = rows.address() else {
            return None;
        };
        let row = rows.row(self.document.scope(), *setting)?;
        (row.control == ControlKind::SoundPicker).then_some((instrument.name, row))
    }

    /// A reply given the dialog shown, a sound's trial stopped where the reply answers it or its sound is no longer under
    /// the picker's cursor, the cursor moved or the picker closed, as the text UI stopped it.
    pub(crate) fn stop_sound_trial_left(&mut self, reply: Option<Reply>) -> Option<Reply> {
        let tried = self.playback.preview().playing_sound();
        let under_cursor = self.sound_under_cursor().map(|(_, sound)| sound);
        if tried.is_some() && (reply.is_some() || under_cursor != tried) {
            self.playback.stop_sound_trial();
        }
        reply
    }

    /// The key of the instrument the Instrument page shown plays through, its own or the one of the track it plays
    /// through; none on any other page.
    pub fn sounding_instrument(&self) -> Option<String> {
        let track = self.instrument_page_track()?;
        instrument_key(self.document.setlist(), self.document.current_song_name(), track)
    }

    /// The song from a scene of the current song, by its id; nothing where it has no such scene.
    fn play_from_scene_of(&mut self, scene: SceneId) -> Started {
        let index = self.document.song().scene_index(scene)?;
        self.play_scene(index)
    }

    /// Play the song from its first scene, as a launch, Play on Arrange's corner and Play on a page of no scene do.
    pub(crate) fn play_from_first_scene(&mut self) -> Started {
        self.play_scene(FIRST_SCENE)
    }

    /// The song from a scene of the current song, by its place, saying nothing of a scene started at once: the top
    /// bar's strip shows no "playing from"; a scene waiting for the next bar says so.
    fn play_scene(&mut self, index: usize) -> Started {
        let started = self.playback.play_from_scene(&self.document, index);
        let at_once = Playback::playing_from(&self.document, index);
        Some(started.map(|said| if said == at_once { String::new() } else { said }))
    }
}
