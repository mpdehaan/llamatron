# Playing Live

A song in llamatron does not have to be played from top to bottom. Arrange can
also be played: while the song runs, any scene can start next, a
single clip can come in or go out, and notes and sounds can change
without ever stopping the music. That makes it a place to perform a finished
song in a new order each night, and just as much a way to write, with
four bars left looping while ideas are tried over them.

![Arrange as the song starts, the first scene and its clips lit green](screenshots/arrange_playing.png)

## Playing and Stopping

On Arrange, `Space` starts the music from wherever the cursor is:

| The cursor is on | What `Space` does |
| --- | --- |
| The top left corner, a track's name | Plays the song from the first scene |
| A scene's name | Plays the song from this scene |
| A clip | Plays this clip once on its own |

`Space` again stops, and `L` in place of `Space` loops a scene or a clip
instead of playing it once. If a note ever hangs, `Ctrl+T` silences everything
from any page.

## Launching

Launching means starting a scene or a clip while something else is already
playing. The key does not have to be hit exactly on the beat: whatever is launched
waits for the next bar and comes in there, in time with everything else. With
nothing playing, it starts at once.

Left alone, the song moves on by itself. When a scene is done, the one below
it starts, and a scene is done when every clip in it that does not loop has
finished. This is a simple way to set the length of a section: put its
drums and its pads on Loop, and let the one clip with a Repeat, usually the
melody, decide when the section ends. A scene in which every clip loops never
ends by itself, and plays until something else is launched, which is exactly
right for a section to improvise over.

A single clip can be given a different thing to do when it finishes, with its
[Follow action](CLIPS.md#follow-action).

## Live Editing

Every pattern and every instrument can be changed while the song plays, and
the change is heard in the music without a stop. Live response, in the
[Song Settings](MODEL.md#song-settings), chooses how soon: at the next bar,
which keeps an edit from landing in the middle of a phrase, when the clip next
starts again, or at once.

A scene that is deleted while it plays stops at once, and a track that has
clips cannot be deleted until the song is stopped. Nothing launched or stopped
by hand changes an export, which always plays the scenes in order.

## When Something Does Not Sound

If a track is silent, look first at its Engine, since a track whose Engine is
Off plays nothing. If a MIDI device that the song uses is not connected,
llamatron names it when the song starts, and another can be chosen on the
track's [page](INSTRUMENTS.md#midi).

If the sound crackles or drops out, the computer may be too slow for the
current settings. Point at the clock while the song plays to see how busy the
built-in synths are, such as `synth 12%`, and whether any sound was lost, such
as `3 dropouts`. A larger [Buffer](MODEL.md#audio-output) usually prevents it.
