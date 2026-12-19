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

A click on a scene's or a clip's play button does the same. Play and Stop in
the top bar play the song and stop it from any page, and a click on Play
while the song plays also stops it. `Space` plays and stops the song only on
Arrange and a scene's page. Elsewhere, `L` starts and stops a listen to the
clip, pattern, scale or instrument on the page ([Arrange](ARRANGE.md#keys)
lists every key). `Ctrl+T` silences everything from any page.

While something plays, a launch waits for the next bar. With nothing playing,
it starts at once. A scene or clip shorter than a bar hands over at its end.

When a scene is done, the next one starts. Change this for one clip with
[Follow action](CLIPS.md#follow-action). A scene whose clips all loop plays on
until something else is launched, unless Launch together on the scene below
starts it.

A track whose instrument is off is silent, and the song keeps its shape. If a
MIDI device is not connected, a dialog names it. Choose another on the
[Instrument side](INSTRUMENTS.md#midi) of the track page.

## Playback Lights

A track's light and the play buttons of scenes and clips show what plays:
green while playing, green and blinking while waiting to start, amber and
blinking while waiting to stop, red for a muted track and blue for a soloed
one. [Lights](ARRANGE.md#lights) describes them in full. The clock at the
right of the top bar shows the time.

![Arrange as the song starts, the first scene and its clips lit green and the clock at 0:00 of 1:57](screenshots/arrange_playing.png)

How busy the built-in synths are, and how often the sound was interrupted
because the computer was too slow: (not available in the application yet,
porting in progress)

## Live Editing

Edits are heard while the song plays. Choose when with Live response on the
[Song tab](MODEL.md#song-tab): at the next bar, at the clip's next
repeat, or at once.

An edit does not change random choices already made. A scene or clip that is
launched again, or a clip that loops, makes new ones.

A track or scene with clips cannot be deleted while the song plays.

Nothing done while playing changes an export.
