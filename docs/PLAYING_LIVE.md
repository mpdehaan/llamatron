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

A click on a scene's or a clip's play button does the same. The play button in
the top left corner plays the song from the first scene.

Play in the top bar plays what the page shows, and the page stays open:

| The page shown | What Play plays |
| --- | --- |
| Arrange | What `Space` plays there |
| A scene | The song from that scene |
| A clip, and the instrument, track, scene or pattern reached from it | The clip, over and over; on the scene's page, the song from the scene |
| A track or an instrument opened from the track's header | The [instrument](INSTRUMENTS.md#listening), over and over |
| A pattern opened from the sidebar, and the track or instrument reached from it | The pattern, over and over |
| A scale | The scale, once on the way up |
| Any other page | The song from the first scene |

A click on Play while it glows stops what plays, and so does Stop. `Space`
plays and stops the song only on Arrange and a scene's page. `L` plays the clip,
pattern, scale or instrument on the page by itself.
[Arrange](ARRANGE.md#keys) lists every key. `Ctrl+T` silences everything from
any page.

While something plays, a launch waits for the next bar. With nothing playing,
it starts at once. A scene or clip shorter than a bar hands over at its end.

When a scene is done, the next one starts. Change this for one clip with
[Follow action](CLIPS.md#follow-action). A scene whose clips all loop plays on
until something else is launched.

A track whose instrument is off is silent, and the song keeps its shape. If a
MIDI device that the song uses is not connected, a dialog names it. Choose
another on the track's [page](INSTRUMENTS.md#midi). An
[audio input](HARDWARE_SYNTHS.md) that is not connected does not stop the
song.

## Playback Lights

The play buttons of scenes and clips show what plays: a green square while
playing, a green triangle blinking while waiting to start, and an amber square
blinking while waiting to stop. A track's light is green while a note of
the track sounds, red for a muted track and blue for a soloed one.
[Lights](ARRANGE.md#lights) describes them in full. The clock on the top bar,
left of Play, shows the time.

![Arrange as the song starts, the first scene and its clips lit green and the clock at 0:00](screenshots/arrange_playing.png)

While the song plays, point at the clock to see how long it lasts and how busy
the built-in synths are, such as `synth 12%`. Once the sound has been
interrupted because the computer was too slow, it says how often as well, such
as `synth 12%, 3 dropouts`.

## Live Editing

Edits are heard while the song plays. Choose when with Live response on the
[Song Settings](MODEL.md#song-settings) tab: at the next bar, at the clip's next
repeat, or at once.

An edit does not change random choices already made. A scene or clip that is
launched again, or a clip that loops, makes new ones.

A track with clips cannot be deleted while the song plays. A scene deleted
while it plays stops at once.

Nothing done while playing changes an export.
