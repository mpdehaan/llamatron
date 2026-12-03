# Playing Live

Play a song from Arrange, launch scenes and clips by hand, and edit while it
plays. [Instruments](INSTRUMENTS.md) describes setting up the sound, and
[MIDI Setup](MIDI_SETUP.md) describes connecting a Mac to a synthesizer or
Ableton Live.

## Playing and Stopping

| Where on Arrange | What `Space` does |
| --- | --- |
| The top left corner, `▶ song` | Plays the song from the top, or stops everything |
| A scene's name | Plays the song from that scene, or stops everything |
| A clip | Plays that clip in place of whatever its track was playing, or stops the track |

The controls appear when at least one track can sound. `Ctrl+T` stops
everything from any page.

While something plays, a launch waits for the next bar, and the status line
says `scene 2 starts at the next bar`. With nothing playing, it starts at once.
A scene or clip shorter than a bar hands over at its end.

When a scene is done, the next one starts. Change this for one clip with
[Follow action](CLIPS.md#follow-action). A scene whose clips all loop plays on
until something else is launched, unless Launch together on the scene below
starts it.

A track whose instrument is off is silent, and the song keeps its shape. If a
MIDI device is not connected, a dialog names it. Choose another on the
[Instrument side](INSTRUMENTS.md#midi) of the track page.

## Playback Lights

| On Arrange | What it means |
| --- | --- |
| `■ song` in the corner | Something is playing |
| A red `■` on a clip | The clip is playing. Its mark counts down the repeats left. |
| A green `●` after a track's name | A note is sounding on that track |
| A bar filling from the left | How far the scene or clip has played |
| `▶ 0:22 / 3:00` at the top | The time, and the song's length |
| `synth 12%` at the top | How busy the built-in synths are |
| `2 dropouts` at the top | How many times the computer was too slow and the sound was interrupted |

## Live Editing

Edits are heard while the song plays. Choose when with Live response on the
[Song page](OBJECT_MODEL.md#song-page): at the next bar, at the clip's next
repeat, or at once.

An edit does not change random choices already made. A scene or clip that is
launched again, or a clip that loops, makes new ones.

A track or scene with clips cannot be deleted while the song plays.

Nothing done while playing changes an export.
