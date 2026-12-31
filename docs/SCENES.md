# Scenes

A scene is one section of a song, such as an intro, a verse or a chorus: a row
of Arrange whose clips all play together. A song is built by writing a few
scenes and putting them in order, and because each scene can have its own
scale, tempo and loudness, a chorus can lift into a new key or a bridge can
drop to half the volume without any change to the patterns it plays.

A scene also has a page of its own, the one place that shows every part of a
section at once.

![The page of a scene, with the notes of its tracks](screenshots/scene.png)

## Scene Page

To open a scene's page, double click its name on Arrange, or press `ENTER` on
it.

The page shows all the notes of the scene as they will actually sound, after
the [generators](GENERATORS.md) have done their work, so it is the place to
check how the parts fit together: whether the bass and the chords collide in
the same octave, for example, or whether the third bar has been left empty. The notes
cannot be changed here, because they belong to the patterns. To fix
something, open the clip that plays it.

`Space` plays the song from this scene, which saves listening through
everything before it.

## Scene Settings

The scene's settings apply to everything it plays. Scale, Groove and Tempo
start out as the song's, and one is set here only where this section should
differ.

| Setting | What it does |
| --- | --- |
| Name | The scene's name |
| Repeat | How many times the scene plays, from 1 to 999 |
| Launch together | Starts every clip of the scene together in live playing. See [Playing Live](PLAYING_LIVE.md). |
| Scale | A scale for this scene, in place of the song's |
| Groove | A groove for this scene, in place of the song's. `(no groove)` plays it straight. |
| Tempo | A percentage of the song's tempo, from 10% to 400%, shown as `125% (150 BPM)` |
| Velocity | How loud the scene is, from 0% to 200%. See [Velocity](#velocity). |

`Bksp` on Scale, Groove or Tempo gives the scene the song's again.

The page also has two buttons, [Fades](#fades) and
[Reset Draws](DRAWS.md#reset-draws-on-a-scene), which are described below and
on the page about draws.

## Scene Length

The length of a scene is never set directly. It lasts as long as the longest
of its clips that does not loop, and it plays that many bars as many times as
its Repeat says before the song moves on to the next scene.

A scene in which every clip loops therefore has no end. That suits
playing live, where it keeps going until something else is launched, but
an export cannot write a section that never finishes, so it stops and names
the scene. Giving one clip of the scene a Repeat in place of Loop is enough to
give it an end.

## Velocity

Velocity is how hard the notes are played, as a percentage of what each note
has in its pattern: at 100% they play as written, and at 50% half as hard. On
many sounds a softer note is also a duller one, so this is a more musical way
to bring a section down than turning its volume down.

An instrument, a track, a scene and a clip each have a Velocity, and they
multiply, so that a clip at 50% in a scene at 80% plays at 40%.

## Fades

A fade brings a section in or takes it out gradually: a crescendo into the
chorus, a last scene that slows down and fades out. Both scenes and clips have
them, behind the button Fades on their pages. The window has a box for each
thing that can fade:

| Box | What fades |
| --- | --- |
| Volume | The sound itself, as a mixer's fader does |
| Velocity | How hard each note plays |
| Tempo | The tempo, on a scene only |

![The window Fades over a scene's page](screenshots/scene_fades.png)

Each box has the same four settings, two for the way in and two for the way
out:

| Setting | What it does |
| --- | --- |
| In: Start | The level at the first bar, from 0% to 100%, or a tempo from 10% to 400% |
| In: Over | How long it takes to reach 100%, from 1/64 to 64 bars |
| Out: End | The level reached at the end of the last bar |
| Out: Over | How long it takes to get there |

A fade works on top of the scene's own level. Suppose a scene of 8 bars has
its Velocity at 80%, with an In that starts at 0% over 2 bars and an Out that
ends at 50% over 1 bar. It rises from silence to 80% across its first two
bars, stays there, and then falls to 40%, which is half of 80%, through its
last bar.

A scene's fades happen once across all of its repeats, so a scene that plays
four times fades in at the start of the first and out at the end of the
fourth. A clip's fades happen every time the scene repeats, and multiply with
the scene's.

> [!NOTE]
> A Volume fade is heard in playback and in the WAV export. It is not in a
> MIDI export, and it does not reach a [MIDI device](HARDWARE_SYNTHS.md) that
> has no audio input.

A tempo fade ends with its scene, and the next scene starts at its own tempo.
If the song should stay at the slower tempo that an Out reached, set the next
scene's Tempo to the same percentage.

To hear fades at work, open `examples/learning/14_velocity_ramp.yml`, which is
one long crescendo, and `examples/by_genre/electronic/minimal_techno.yml`,
whose tempo climbs and then slows at the end.
