# Playing Live

Play a song from Arrange, launch scenes and clips by hand, and edit while it
plays. [Instruments](INSTRUMENTS.md) describes setting up the sound, and
[MIDI Output](MIDI_OUTPUT.md) describes connecting a Mac to a synthesizer or
Ableton Live.

## Playing and Stopping

| Where on Arrange | What `Space` does |
| --- | --- |
| The top left corner, a track's name | Plays the song from the first scene, or stops it |
| A scene's name | Plays the song from this scene, or stops it |
| A clip | Plays this clip once on its own, or stops it |

A click on a scene's or a clip's play button does the same.

Play in the top bar starts the song from any page, and the page stays open. On
Arrange and a scene's page it plays what `Space` plays. On every other page it
plays the song from the first scene. A click on Play while the song plays
stops it, and so does Stop. `Space` plays and stops the song only on Arrange
and a scene's page.

On the page of a clip, a pattern, a scale or an instrument, the Listen button
at the foot of the page, or `L`, plays what is on the page. A click on Listen
while it is lit stops it, and so does Stop. Play and Listen take each other's
place: a click on Listen while the song plays stops the song and plays what is
on the page.
[Arrange](ARRANGE.md#keys) lists every key. `Ctrl+T` silences everything from
any page.

While something plays, a launch waits for the next bar. With nothing playing,
it starts at once. A scene or clip shorter than a bar hands over at its end.

When a scene is done, the next one starts. Change this for one clip with
[Follow action](CLIPS.md#follow-action). A scene whose clips all loop plays on
until something else is launched.

A track whose instrument is off is silent, and the song keeps its shape. If a
MIDI device is not connected, a dialog names it. Choose another on the
track's [Instrument page](INSTRUMENTS.md#midi). An
[audio input](HARDWARE_SYNTHS.md) that is not connected does not stop the
song.

## Playback Lights

The play buttons of scenes and clips show what plays: a green square while
playing, a green triangle blinking while waiting to start, and an amber square
blinking while waiting to stop. A track's light is green while a note of
the track sounds, red for a muted track and blue for a soloed one.
[Lights](ARRANGE.md#lights) describes them in full. The clock at the right of
the top bar shows the time.

![Arrange as the song starts, the first scene and its clips lit green and the clock at 0:00 of 1:57](screenshots/arrange_playing.png)

While the built-in synths play, the clock also shows how busy they are, such
as `synth 12%`. Once the sound has been interrupted because the computer was
too slow, it shows how often as well, such as `synth 12%, 3 dropouts`.

## Live Editing

Edits are heard while the song plays. Choose when with Live response on the
[Song tab](MODEL.md#song-tab): at the next bar, at the clip's next
repeat, or at once.

An edit does not change random choices already made. A scene or clip that is
launched again, or a clip that loops, makes new ones.

A track with clips cannot be deleted while the song plays. A scene deleted
while it plays stops at once.

Nothing done while playing changes an export.
