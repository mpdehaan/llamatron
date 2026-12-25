// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person starts playing, as every front end starts it: the song from a scene, a clip on its own once or looped
//! to listen to it, a pattern or an instrument listened to on its own, a MIDI keyboard's keys held, each refused where
//! nothing can play and answered with what to say; what plays now; and the ticks that keep what plays ahead. One
//! `Playback` holds the song's transport, the pattern preview and the keys held, reading the open set and never
//! changing it.

use llamatron_backend::engine::metering::OutputReading;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_engine::pattern_plays::PlayingPlace;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::listened_instrument::{
    instrument_key, scale_instrument, ListenInstrument,
};
use llamatron_model::objects::instrument::owner::{instrument_label, InstrumentOwner};
use llamatron_model::objects::instrument::previews::preview_instrument;
use llamatron_model::objects::pattern::notes::note_span;
use llamatron_model::objects::song::TEMPO;
use llamatron_strings::{fill, messages, named};

use crate::error::PlaybackError;
use crate::plugins::{PluginFollower, PluginNews};
use crate::realtime::held_keys::{HeldKeys, SoundingKey};
use crate::realtime::output_meter::OutputMeter;
use crate::realtime::player::{ClipLaunch, PlayPlace};
use crate::realtime::preview::{PatternPreview, PatternToHear, PreviewSource};
#[cfg(feature = "testing")]
use crate::realtime::test_clock::TestClock;
use crate::realtime::transport::{PlaybackEnd, Transport};

/// The open set's playback: the song's transport, the pattern preview, which plays beside it, and the keys of a MIDI
/// keyboard sounding an instrument beside both.
#[derive(Default)]
pub struct Playback {
    transport: Transport,
    preview: PatternPreview,
    keys: HeldKeys,
    meter: OutputMeter,
    plugins: PluginFollower,
    /// What the plugins said since last asked that the session acts on: a pick loaded, a plugin's new state.
    plugin_news: Vec<PluginNews>,
}

impl Playback {
    /// What the plugins said since last asked that the session acts on: a pick loaded, a plugin's new state.
    pub fn take_plugin_news(&mut self) -> Vec<PluginNews> {
        std::mem::take(&mut self.plugin_news)
    }

    /// Load a plugin for a track's instrument, by the track's key, in place of its own, the set not changed until it
    /// loads as a synth; what the status line says where it cannot start.
    pub fn pick_plugin(&mut self, key: &str, name: &str) -> Option<String> {
        self.plugins.pick(key, name)
    }

    /// Whether the plugin of a track's instrument, by the track's key, is loading.
    pub fn is_plugin_loading(&self, key: &str) -> bool {
        self.plugins.is_loading(key)
    }

    /// Whether the plugin of a track's instrument, by the track's key, has loaded and plays.
    pub fn is_plugin_loaded(&self, key: &str) -> bool {
        self.plugins.is_loaded(key)
    }

    /// Open the own window of the plugin of a track's instrument, by the track's key, titled; whether one runs to open.
    pub fn open_plugin_window(&mut self, key: &str, title: &str) -> bool {
        self.plugins.open_window(key, title)
    }
    /// The keys of a MIDI keyboard sounding, for a test of what they sound now.
    #[cfg(feature = "testing")]
    pub fn held_keys(&self) -> &HeldKeys {
        &self.keys
    }

    /// Stop the keys' sender as a failing backend stops it, for a test that the next key starts it again.
    #[cfg(feature = "testing")]
    pub fn stop_keys_sender(&mut self) {
        self.keys.stop_sender();
    }

    /// Sound a key of a MIDI keyboard on an instrument until it is let go, as hard as it was struck; refused where the
    /// instrument cannot sound.
    pub fn press_key(
        &mut self,
        document: &Document,
        instrument: &ListenInstrument,
        key: SoundingKey,
    ) -> Result<(), Refused> {
        let held = instrument.key();
        match held.and_then(|held| PatternPreview::instrument_refusal(document, held)) {
            Some(refusal) => Err(refusal),
            None => {
                self.keys.set_tempo(self.song_tempo(document));
                Ok(self.keys.press(document, instrument, key)?)
            }
        }
    }

    /// The tempo the song plays at now, or the tempo it is written at while it does not play, in quarter notes a minute.
    fn song_tempo(&self, document: &Document) -> f64 {
        self.transport.tempo().unwrap_or_else(|| document.song().get(&TEMPO).to_float())
    }

    /// Let a key of a MIDI keyboard go, where it sounds.
    pub fn release_key(&mut self, note: u8) {
        self.keys.release(note);
    }

    /// The song's transport, for what it plays now.
    pub fn transport(&self) -> &Transport {
        &self.transport
    }

    /// The pattern preview, for what it plays now.
    pub fn preview(&self) -> &PatternPreview {
        &self.preview
    }

    /// Draw each new play's seed, the song's, the preview's and the keys', from one seeded from this, so that a test of a
    /// random outcome plays the same each time.
    #[cfg(feature = "testing")]
    pub fn seed_plays(&mut self, seed: i64) {
        self.transport.seed_plays(seed);
        self.preview.seed_plays(seed);
        self.keys.seed_plays(seed);
    }

    /// Run what plays, the song, the pattern preview and a MIDI keyboard's keys, on a test's clock from now on, which
    /// stands still until the test moves it on, so that where a play head stands repeats exactly from run to run
    /// (3917 A).
    #[cfg(feature = "testing")]
    pub fn use_test_clock(&mut self, clock: &TestClock) {
        self.transport.use_test_clock(clock);
        self.preview.use_test_clock(clock);
        self.keys.use_test_clock(clock);
    }

    /// Whether anything plays: the song, a clip or the pattern preview.
    pub fn is_playing(&self) -> bool {
        self.transport.is_playing() || self.preview.is_playing()
    }

    /// Whether a key of a MIDI keyboard is down, or was so lately that its sound may still be on its way.
    pub fn is_key_playing(&self) -> bool {
        self.keys.is_playing()
    }

    /// Whether a Listen plays: a pattern, an instrument, a scale or a sound in the preview, or one clip looping, which
    /// a Listen and Arrange's Loop start alike.
    pub fn is_listening(&self) -> bool {
        self.preview.playing().is_some_and(PreviewSource::is_listen) || self.is_clip_looping()
    }

    /// Whether the song, a scene or a clip of it plays, but a clip listened to.
    pub fn is_song_playing(&self) -> bool {
        self.transport.is_playing() && !self.is_clip_looping()
    }

    /// Whether one clip loops on its own.
    fn is_clip_looping(&self) -> bool {
        matches!(self.transport.looping_clips().as_slice(), [_])
    }

    /// Where a pattern plays now: in the pattern's Listen, else in a playing clip that plays it.
    pub fn playing_place(&self, pattern: &str) -> Option<PlayingPlace> {
        let place = self.preview.playing_place(pattern);
        place.or_else(|| self.transport.playing_place(pattern))
    }

    /// Start something playing: refused where nothing can play or it does not start; else every preview stopped and
    /// `play` run, which says whether it waits for the next bar, answered with what to say: that `what` starts at the
    /// next bar, or `message`.
    fn play_through(
        &mut self,
        document: &Document,
        said: (&str, &str),
        play: impl FnOnce(&mut Transport) -> Result<bool, PlaybackError>,
    ) -> Result<String, Refused> {
        if let Some(refusal) = self.transport.refusal(document) {
            return Err(refusal);
        }
        self.stop_every_preview();
        let (what, message) = said;
        match play(&mut self.transport)? {
            true => Ok(named(messages::MSG_STARTS_AT_NEXT_BAR, &[(fill::WHAT, what.into())])),
            false => Ok(message.to_string()),
        }
    }

    /// Start the clips of a launch, answered with what to say as `play_through` answers.
    fn play_launch(
        &mut self,
        document: &Document,
        launch: ClipLaunch,
        said: (&str, &str),
    ) -> Result<String, Refused> {
        self.play_through(document, said, |transport| transport.play_clips(document, launch))
    }

    /// Play the current song from a scene, by its place.
    pub fn play_from_scene(
        &mut self,
        document: &Document,
        index: usize,
    ) -> Result<String, Refused> {
        let scene = document.song().scene_name(index);
        let message = Playback::playing_from(document, index);
        self.play_through(document, (&scene, &message), |transport| {
            transport.play_scene(document, index)
        })
    }

    /// What playing from a scene, by its place, says once it starts at once.
    pub fn playing_from(document: &Document, index: usize) -> String {
        let scene = document.song().scene_name(index);
        named(messages::MSG_PLAYING_FROM, &[(fill::SCENE, scene.as_str().into())])
    }

    /// Play a scene's clip on a track on its own, once, as its scene would.
    pub fn play_clip(
        &mut self,
        document: &Document,
        index: usize,
        track: TrackId,
    ) -> Result<String, Refused> {
        let clip = Playback::clip_on_track(document, index, track);
        let message = named(messages::MSG_PLAYING_CLIP, &[(fill::CLIP, clip.as_str().into())]);
        let launch = ClipLaunch { scene: index, tracks: vec![track], forever: false };
        self.play_launch(document, launch, (&clip, &message))
    }

    /// Loop a scene's clip on a track on its own, to listen to it, after stopping whatever plays; a front end asks
    /// `clip_refusal` first.
    pub fn listen_to_clip(
        &mut self,
        document: &Document,
        index: usize,
        track: TrackId,
    ) -> Result<String, Refused> {
        let clip = Playback::clip_on_track(document, index, track);
        let words = [
            (fill::NAME, clip_name(document, index, track).into()),
            (fill::TRACK, document.song().track_name(track).into()),
        ];
        let message = named(messages::MSG_LISTENING, &words);
        let launch = ClipLaunch { scene: index, tracks: vec![track], forever: true };
        self.stop();
        self.play_launch(document, launch, (&clip, &message))
    }

    /// Loop clips of a scene, each on its track, again and again until stopped, after stopping whatever plays, so that
    /// one thing loops at a time (LOOP-1.1); `what` names them in the status.
    pub fn loop_clips(
        &mut self,
        document: &Document,
        launch: ClipLaunch,
        what: &str,
    ) -> Result<String, Refused> {
        self.stop();
        let message = named(messages::MSG_LOOPING, &[(fill::WHAT, what.into())]);
        self.play_launch(document, launch, (what, &message))
    }

    /// Loop the song from its first scene, again each time it ends, until stopped (LOOP-1.1).
    pub fn loop_song(&mut self, document: &Document) -> Result<String, Refused> {
        self.stop();
        let what = document.current_song_name().to_string();
        let message = named(messages::MSG_LOOPING, &[(fill::WHAT, what.as_str().into())]);
        self.play_through(document, (&what, &message), |transport| transport.loop_song(document))
    }

    /// What loops now, as the clock names it (LOOP-1.3): the song where it loops, else the pattern a Listen loops, else
    /// the one clip looping, else the scene whose clips loop together; none where nothing loops.
    pub fn looping_name(&self, document: &Document) -> Option<String> {
        if self.transport.is_song_looping() {
            return Some(document.current_song_name().to_string());
        }
        if let Some(PreviewSource::Pattern(listened)) = self.preview.playing() {
            return Some(listened.pattern.clone());
        }
        match self.transport.looping_clips().as_slice() {
            [] => None,
            [PlayPlace { scene, track: Some(track) }] => Some(clip_name(document, *scene, *track)),
            [first, ..] => Some(document.song().scene_name(first.scene)),
        }
    }

    /// Why a track's clips cannot be listened to, by its instrument, or None where they can.
    pub fn clip_refusal(document: &Document, track: TrackId) -> Option<Refused> {
        let key = instrument_key(document.setlist(), document.current_song_name(), track)?;
        PatternPreview::instrument_refusal(document, &key)
    }

    /// A scene's clip on a track as a message names it, by its name and its track.
    pub fn clip_on_track(document: &Document, index: usize, track: TrackId) -> String {
        let name = document.song().track_name(track);
        let words =
            [(fill::NAME, clip_name(document, index, track).into()), (fill::TRACK, name.into())];
        named(messages::MSG_CLIP_ON_TRACK, &words)
    }

    /// Listen to a pattern on its own, again and again, as every front end's Listen does: an instrument's preview pattern
    /// through its instrument, any other through the instrument it is heard on, in place of the song where it plays;
    /// answered with what to say.
    pub fn listen_to_pattern(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
    ) -> Result<String, Refused> {
        let pattern = listened.pattern.as_str();
        if let Some(instrument) = preview_instrument(pattern) {
            return self.listen_to_instrument(document, instrument);
        }
        if let Some(refusal) = PatternPreview::refusal(document, listened) {
            return Err(refusal);
        }
        self.transport.stop_all();
        self.preview.play_pattern(document, listened)?;
        Ok(match self.preview.scale() {
            None => named(messages::MSG_LISTENING_TO_PATTERN, &[(fill::NAME, pattern.into())]),
            Some(scale) => named(
                messages::MSG_LISTENING_IN_SCALE,
                &[(fill::NAME, pattern.into()), (fill::SCALE, scale.into())],
            ),
        })
    }

    /// Hear one voice of a kit pattern's instrument at a velocity, as the pattern's Listen would play it; refused where
    /// the pattern cannot be heard.
    pub fn hear_voice(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
        voice: (i64, i64),
    ) -> Result<(), Refused> {
        if let Some(refusal) = PatternPreview::refusal(document, listened) {
            return Err(refusal);
        }
        Ok(self.preview.play_voice(document, listened, voice)?)
    }

    /// Hear one note of a melodic pattern once, by the step it starts on, as the pattern's Listen would play it; refused
    /// where the pattern cannot be heard. While the preview plays something again and again, such as a pattern's
    /// Listen, the note is left to it, heard from its next time round, so that the listening goes on (2937).
    pub fn hear_note(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
        start: usize,
    ) -> Result<(), Refused> {
        if let Some(refusal) = PatternPreview::refusal(document, listened) {
            return Err(refusal);
        }
        if self.preview.playing().is_some_and(|source| !source.is_heard_once()) {
            return Ok(());
        }
        let setlist = document.setlist();
        let span = setlist
            .pattern(&listened.pattern)
            .map_or(1, |pattern| note_span(pattern, start, setlist.pattern_step_size(pattern)));
        let steps: Vec<usize> = (start..start + span).collect();
        Ok(self.preview.play_note(document, listened, &steps)?)
    }

    /// Listen to a scale once, a note a beat on the way up from its root to the octave above, through the Default
    /// Preview Instrument (1485 B), in place of the song where it plays; answered with what to say, in the words a
    /// pattern's Listen says.
    pub fn listen_to_scale(&mut self, document: &Document, scale: &str) -> Result<String, Refused> {
        let instrument = scale_instrument(document.scope());
        let key = instrument.key();
        if let Some(refusal) = key.and_then(|key| PatternPreview::instrument_refusal(document, key))
        {
            return Err(refusal);
        }
        self.transport.stop_all();
        self.preview.play_scale(document, scale, &instrument)?;
        Ok(named(messages::MSG_LISTENING_TO_PATTERN, &[(fill::NAME, scale.into())]))
    }

    /// Listen to an instrument, by its key, through its preview pattern, again and again, in place of the song where it
    /// plays; answered with what to say.
    pub fn listen_to_instrument(
        &mut self,
        document: &Document,
        instrument: &str,
    ) -> Result<String, Refused> {
        if let Some(refusal) = PatternPreview::instrument_refusal(document, instrument) {
            return Err(refusal);
        }
        self.transport.stop_all();
        self.preview.play_instrument(document, instrument)?;
        let name = instrument_label(document.setlist(), instrument);
        Ok(named(messages::MSG_LISTENING_TO_INSTRUMENT, &[(fill::NAME, name.into())]))
    }

    /// Listen to one drum of a kit once, by its General MIDI number, through the kit's instrument, by its key, at the
    /// Default velocity of the instrument's track, in place of the song where it plays; refused where the instrument
    /// cannot sound.
    pub fn listen_to_drum(
        &mut self,
        document: &Document,
        instrument: &str,
        drum: i64,
    ) -> Result<(), Refused> {
        if let Some(refusal) = PatternPreview::instrument_refusal(document, instrument) {
            return Err(refusal);
        }
        self.transport.stop_all();
        let track = InstrumentOwner::of_key(instrument).map(|owner| owner.track);
        let velocity = document.song().default_velocity_of(track);
        Ok(self.preview.play_drum(document, instrument, (drum, velocity))?)
    }

    /// Try a General MIDI sound once, by its number, through an instrument's own route with its program set to the
    /// sound, in place of the song where it plays; refused where the instrument cannot sound.
    pub fn try_sound(
        &mut self,
        document: &Document,
        instrument: &str,
        sound: i64,
    ) -> Result<(), Refused> {
        if let Some(refusal) = PatternPreview::instrument_refusal(document, instrument) {
            return Err(refusal);
        }
        self.transport.stop_all();
        Ok(self.preview.play_sound(document, instrument, sound)?)
    }

    /// Stop a sound's trial, where one plays, leaving anything else playing.
    pub fn stop_sound_trial(&mut self) {
        if self.preview.playing_sound().is_some() {
            self.preview.stop();
        }
    }

    /// Stop every preview, leaving a song that plays from Arrange alone.
    pub fn stop_every_preview(&mut self) {
        if self.preview.playing().is_some() {
            self.preview.stop();
        }
        if self.transport.is_previewing() {
            self.transport.stop_all();
        }
    }

    /// Have the next key of a MIDI keyboard say the first of its instrument's Words.
    pub fn restart_key_words(&mut self) {
        self.keys.restart_words();
    }

    /// Stop everything playing: the song, a clip and the pattern preview.
    pub fn stop(&mut self) {
        self.preview.stop();
        self.transport.stop_all();
    }

    /// The emergency stop: everything stopped, every key of a MIDI keyboard let go, every channel the instruments use
    /// silenced, and every output the safety guard has muted sounding again; what to say of it.
    pub fn silence(&mut self, document: &Document) -> String {
        self.preview.silence();
        self.keys.silence();
        self.transport.silence_everything(document)
    }

    /// Why the song, the preview or a MIDI keyboard's keys ended by themselves since last asked, where one did.
    pub fn take_ended(&mut self) -> Option<PlaybackEnd> {
        let ended =
            [self.transport.take_ended(), self.preview.take_ended(), self.keys.take_ended()];
        ended.into_iter().flatten().next()
    }

    /// Lose the sound output as an unplugged one is lost, for a test of what a person is told.
    #[cfg(feature = "testing")]
    pub fn lose_output(&self) {
        self.transport.lose_output();
        self.preview.lose_output();
        self.keys.lose_output();
    }

    /// Plan what plays and what the preview plays ahead, hearing the edits made meanwhile, and give the MIDI keyboard's
    /// keys the sound as edited and the song's tempo; what to say of an output the safety guard has muted or of an edit
    /// that cannot be heard, if anything.
    pub fn tick(&mut self, document: &Document) -> Option<String> {
        let plugin_message = self.follow_plugins(document);
        let song_message = self.transport.tick(document).or(plugin_message);
        let preview_message = self.preview.tick(document);
        self.keys.set_tempo(self.song_tempo(document));
        self.keys.follow(document);
        self.follow_metered(document);
        let muted_message =
            self.take_newly_muted().then(|| messages::MSG_OUTPUT_SILENCED.to_string());
        muted_message.or(song_message).or(preview_message)
    }

    /// Match the plugins' processes to the document's current song and give the plugins loaded to what plays: the
    /// preview while it plays, else the song; what the status line says of them, if anything.
    fn follow_plugins(&mut self, document: &Document) -> Option<String> {
        if let Some(rate) = self.transport.rate() {
            self.plugins.use_rate(rate);
        }
        let mut said = None;
        for news in self.plugins.follow(document) {
            match news {
                PluginNews::Said(text) => said = Some(text),
                news => self.plugin_news.push(news),
            }
        }
        let playing = self.plugins.playing();
        let (song, preview) = if self.preview.is_playing() {
            (&[][..], playing.as_slice())
        } else {
            (playing.as_slice(), &[][..])
        };
        self.transport.play_plugins(song);
        self.preview.play_plugins(preview);
        said
    }

    /// Show an instrument's output, by its key, from now on, or of none: measured only while it is
    /// asked for, wherever the instrument plays.
    pub fn show_output_of(&mut self, instrument: Option<&str>) {
        self.meter.show(instrument);
    }

    /// The spectrum of the output shown, the loudest of what the song, the preview and the keys play through the
    /// instrument, with the newest note of all; or, where it has not sounded since it was shown, the spectrum of what it
    /// last played. None where it has played nothing.
    pub fn output_reading(&mut self) -> Option<OutputReading> {
        let outputs = [self.transport.output(), self.preview.output(), self.keys.output()];
        self.meter.read(outputs)
    }

    /// Have the output shown measured wherever its instrument plays now.
    fn follow_metered(&mut self, document: &Document) {
        let shown = self.meter.shown().map(str::to_string);
        let shown = shown.as_deref();
        let (setlist, song) = (document.setlist(), document.current_song_name());
        self.transport.meter(|track, _| {
            shown.is_some() && instrument_key(setlist, song, track).as_deref() == shown
        });
        self.preview.meter(shown);
        self.keys.meter(shown);
    }

    /// Whether the safety guard has muted an output since last asked: the song's, the preview's or the keys'.
    fn take_newly_muted(&self) -> bool {
        let muted = [
            self.transport.take_newly_muted(),
            self.preview.take_newly_muted(),
            self.keys.take_newly_muted(),
        ];
        muted.contains(&true)
    }
}

/// The name a scene's clip on a track shows; empty where the cell holds none.
fn clip_name(document: &Document, index: usize, track: TrackId) -> String {
    let scene = document.song().scene(index);
    let clip = scene.and_then(|scene| scene.clip_slot(track));
    clip.map(|clip| clip.display_name()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::found::track_named;
    use llamatron_document::testing::sets::read_set;
    use llamatron_document::testing::test_names::LEAD;
    use llamatron_document::Document;

    use super::Playback;

    /// A clip whose track's instrument is off cannot be listened to; one whose instrument sounds can.
    #[test]
    fn a_clip_whose_track_is_off_is_refused() {
        let document = Document::new(read_set("pages/listening.yml"), None);
        let song = document.song();
        let track_that_is_off = track_named(song, "bass track").expect("the bass track");
        let lead = track_named(song, LEAD).expect("the lead");
        assert!(Playback::clip_refusal(&document, track_that_is_off).is_some());
        assert!(Playback::clip_refusal(&document, lead).is_none());
    }
}
