# Scenes

A scene is a row of Arrange, and is usually one section of a song. Use the
Scene page to change its scale, tempo, loudness and density.

![The Settings tab of a scene's page](screenshots/scene.png)

## Scene Length

A scene lasts as long as its longest clip that does not loop, times the
scene's repeats. A scene whose clips all loop shows on Arrange as long as its
longest clip played once. In live playback it plays until something else is
launched, and Play refuses it, in the Scene loop errors dialog, when none of
its patterns has a
[Stop When](PATTERNS.md#stop-when-restart-when-and-mute-when) step. An export refuses a scene whose clips all loop when no Stop When ends
one of them, naming the scene.

An empty scene stops playback. In an export it is
[a bar of silence](EXPORTING.md#export-contents).

## Scene Settings

On Arrange, double click a scene's name, or press `ENTER` on it. `Space` on
the page plays the song from this scene.

**Settings tab**

| Setting | What it does |
| --- | --- |
| Name | Renames the scene. |
| Section | What kind of section it is, such as verse or chorus. It does not change the sound. |
| Repeat | How many times the scene plays, from 1 to 999. |
| Launch together | Starts every clip of the scene together in live playback. It is on by default. When it is off, each clip starts only when the clip above it passes on a start. See [Playing Live](PLAYING_LIVE.md). |
| Scale | A scale for this scene, in place of the song's. `Bksp` goes back to the song's. |
| Groove | A groove for this scene, in place of the song's. `off` plays it straight. `Bksp` goes back to the song's. See [Choosing a Groove](GROOVES.md#choosing-a-groove). |
| Tempo | A percentage of the song's tempo, from 10% to 400%, shown as `125% (150 BPM)`. A scene that sets none shows `100% (120 BPM)`. `Bksp` goes back to the song's. The result stays between 20 and 999 BPM. |
| Velocity | How loud the scene is, from 0% to 200%. The default is 100%. See [Velocity and Velocity Ramps](#velocity-and-velocity-ramps). |

**Other tabs**

The first box of each of these tabs says what the tab does.

| Tab | What it is for |
| --- | --- |
| Velocity Ramps | Fading the scene in and out. See [Velocity and Velocity Ramps](#velocity-and-velocity-ramps). |
| Fades | Turning the scene's sound up and down. See [Fades](#fades). |
| Tempo Ramps | Speeding up and slowing down. See [Tempo Ramps](#tempo-ramps). |
| Shapes | Density and Articulate over the scene. See [Section Shapes](#section-shapes). |
| Reset Draws | The draws to start again. See [Draws](DRAWS.md#reset-draws-on-a-scene-and-a-clip). |
| More Generators | Generators that run on every clip of the scene, after the clip's own. See [Generators](GENERATORS.md). |

## Tempo Ramps

Ramp In changes the tempo from the scene's first bar. Ramp Out changes it up
to the scene's last bar.

| Setting | What it does |
| --- | --- |
| Start | The tempo the ramp starts at, from 10% to 400% of the scene's tempo. The default is 100%. |
| End | The tempo the ramp reaches. The default is 100%. |
| Over | How long the ramp takes, from 1/64 to 64 bars, shown as a gauge whose bar grows with the length. `[` and `]` step to the next shorter or longer length. Another length can be typed as a number of bars, such as 3/8 (three eighths of a bar) or 100. There is no ramp until this is set. |

`Bksp` clears a setting. The tempo changes smoothly, at every step.

![A scene's Tempo Ramps tab](screenshots/scene_tempo_ramps.png)

A ramp runs once across all of a scene's repeats. If the two overlap, Ramp In
is used. The next scene starts at its own tempo, so set that scene's Tempo to
stay at the tempo a ramp reached.

In an example scenario, a song plays at 120 BPM and a scene is 8 bars long.
Ramp In has Start at 50% and Over at 2 bars. Ramp Out has End at 75% and Over
at 1 bar. The scene starts at 60 BPM, reaches 120 at bar 3, and slows to 90
through bar 8.

Open `examples/by_genre/electronic/minimal_techno.yml` to hear ramps that climb
from 126 to 132 BPM, and slow to about 100 BPM at the end.

A Live set follows tempo ramps only in Arrangement View. See
[Exporting](EXPORTING.md#export-contents).

## Velocity and Velocity Ramps

Velocity, on the Settings tab, sets how loud the scene is, as a percentage of
each note's written velocity. At 100% notes play as written, at 50% they play
half as hard, and above 100% they play harder, up to MIDI's limit.

The velocities of the instrument, the track, the scene and the clip multiply.
In an example scenario, a scene at 80% has a clip at 50%, so the clip plays at
40%.

The ramps are on the Velocity Ramps tab. Ramp In fades the scene in from its
first bar. Ramp Out fades it up to its last bar.

| Setting | What it does |
| --- | --- |
| Start | The level the ramp starts at, from 0% to 200%. The default is 100%. |
| End | The level the ramp reaches. The default is 100%. |
| Over | How long the ramp takes, from 1/64 to 64 bars, shown as a gauge whose bar grows with the length. `[` and `]` step to the next shorter or longer length. Another length can be typed as a number of bars, such as 3/8 (three eighths of a bar) or 100. There is no ramp until this is set. |

In an example scenario, a scene of 8 bars has Velocity at 80%. Ramp In has
Start at 0% and Over at 2 bars. Ramp Out has End at 50% and Over at 1 bar. The
scene fades in over 2 bars to 80%, then falls to 40% through bar 8.

A clip has the same settings. Its Velocity multiplies with the scene's. A ramp
setting on the clip replaces the scene's, and one left blank uses the scene's,
shown as `50% (from scene)`.

Open `examples/learning/14_bolero_swell.yml` to hear one long crescendo made
this way.

![A scene's Velocity Ramps tab](screenshots/scene_velocity_ramps.png)

Some synth presets ignore velocity.

## Fades

A fade turns the sound itself up or down, as a mixer's fader does, where a
velocity ramp changes how hard each note plays. Fade In turns the scene up
from its first bar. Fade Out turns it down up to its last bar.

| Setting | What it does |
| --- | --- |
| Start | The level the fade starts at, from 0% to 200%. The default is 100%. |
| End | The level the fade reaches. The default is 100%. |
| Over | How long the fade takes, from 1/64 to 64 bars, set as a [tempo ramp's](#tempo-ramps) Over is. There is no fade until this is set. |

A fade runs once across all of a scene's repeats. The level moves evenly in
decibels, as a mixing engineer's fade does, and 0% ends in silence. A scene's
fade and a pattern's multiply: 50% and 50% play at 25%. See
[Fades](PATTERNS.md#fades) on a pattern.

Fades are heard in live playback, Listen and the WAV export. They do not apply
to MIDI and Ableton Live set exports, nor to
[MIDI devices](HARDWARE_SYNTHS.md) without an audio input, as the line under the
tab's settings says.

![A scene's Fades tab](screenshots/scene_fades.png)

## Section Shapes

Density controls how many notes play, and Articulate controls how long they
sound. Each can change across the scene, with its Start, End, Over and Then
settings ([Shapes](generators/SHAPES.md)). A shape set on a clip, or by a
generator the clip runs, replaces the scene's.

In `examples/by_genre/electronic/edm_density.yml`, the intro's Density goes
from 25 to 100 and fills in to a build.

![A scene's Shapes tab](screenshots/scene_shapes.png)
