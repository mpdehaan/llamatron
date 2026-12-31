# Scenes

A scene is a row of Arrange, and is usually one section of a song. Use the
Scene page to see what its tracks play together, and to change its scale, tempo
and loudness.

![The page of a scene, with the notes of its tracks](screenshots/scene.png)

## Scene Page

On Arrange, double click a scene's name, or press `ENTER` on it. The page shows
the notes of the scene as they sound, after the
[generators](GENERATORS.md) have changed them. The notes are only shown here:
to change them, open a clip.

The melodic tracks share one piano roll, each in its own color, with its name in
that color beside its first note. Under the roll each drum track has a strip of
its own. The bars are counted from 0. A scene that repeats shows its first play,
and a track that plays nothing in the scene is left out.

Where several tracks play one note at the same time, the note is striped in
their colors. Where the stripes would be too thin to see, it is hatched with
diagonal lines instead.

At the top right are three buttons. Each opens a window, which `ESC`, its X or a
click outside closes. In a narrow window the buttons are pictures without words.

| Window | What it is for |
| --- | --- |
| Settings | The scene's name, repeats, scale, groove, tempo and velocity. See [Scene Settings](#scene-settings). |
| Fades | How the volume, the velocity and the tempo fade in and out. See [Fades](#fades). |
| Reset Draws | The draws to start again. See [Draws](DRAWS.md#reset-draws-on-a-scene). |

`Space` on the page plays the song from this scene, and `N` renames the scene.

## Scene Length

A scene lasts as long as its longest clip that does not loop, times the
scene's repeats. A scene whose clips all loop shows on Arrange as long as its
longest clip played once. In live playback it plays until something else is
launched, and Play refuses it, in the Scene loop errors dialog. An export also
refuses it, naming the scene.

An empty scene stops playback. In an export it is
[a bar of silence](EXPORTING.md#export-contents).

## Scene Settings

The button Settings on the Scene page opens them.

![The window Settings over a scene's page](screenshots/scene_settings.png)

| Setting | What it does |
| --- | --- |
| Name | Renames the scene. |
| Repeat | How many times the scene plays, from 1 to 999. |
| Launch together | Starts every clip of the scene together in live playback. It is on by default. When it is off, each clip starts only when the clip above it passes on a start. See [Playing Live](PLAYING_LIVE.md). |
| Scale | A scale for this scene, in place of the song's. `Bksp` goes back to the song's. |
| Groove | A groove for this scene, in place of the song's. `(no groove)` plays it straight. `Bksp` goes back to the song's. See [Choosing a Groove](GROOVES.md#choosing-a-groove). |
| Tempo | A percentage of the song's tempo, from 10% to 400%, shown as `125% (150 BPM)`. A scene that sets none shows `100% (120 BPM)`. `Bksp` goes back to the song's. The result stays between 20 and 999 BPM. |
| Velocity | How loud the scene is, from 0% to 200%. The default is 100%. See [Velocity](#velocity). |

## Velocity

Velocity, in the window Settings, sets how loud the scene is, as a percentage of
each note's written velocity. At 100% notes play as written, at 50% they play
half as hard, and above 100% they play harder, up to MIDI's limit.

The velocities of the instrument, the track, the scene and the clip multiply.
In an example scenario, a scene at 80% has a clip at 50%, so the clip plays at
40%.

Velocity can also fade in and out: see [Fades](#fades). Some synth presets
ignore velocity.

## Fades

The button Fades on the page of a scene, and on the page of a clip, opens a
window. It has a box for each thing that can fade in and out, with a graph of it
at the right:

| Box | What fades |
| --- | --- |
| Volume | The sound itself, as a mixer's fader turns it up and down |
| Velocity | How hard each note plays |
| Tempo | The tempo, on a scene only |

![The window Fades over a scene's page](screenshots/scene_fades.png)

Each fade is off by default. Turn one on with the switch in the heading of its
box. A fade that is off changes nothing: its settings are gray, and are as you
left them when you turn it on again.

Each box has the same settings. In starts away from 100% and always reaches
100%. Out leaves from 100%. Between them the scene plays as its other settings
say.

| Setting | What it does |
| --- | --- |
| In: Start | The level at the first bar, from 0% to 100%, or a tempo from 10% to 400% of the scene's. The default is 100%. |
| In: Over | How long it takes to reach 100%, from 1/64 to 64 bars, shown as a gauge whose bar grows with the length. `[` and `]` step to the next shorter or longer length. Another length can be typed as a number of bars, such as 3/8 (three eighths of a bar) or 100. Nothing fades in until this is set. |
| Out: End | The level reached at the end of the last bar, with the same limits. The default is 100%. |
| Out: Over | How long it takes to get there, up to the end, set as In's Over is. Nothing fades out until this is set. |

`Bksp` clears a setting. The bars under a graph are counted from 0, the start.
A scene's fades run once across all of its repeats, and a clip's each time the
scene repeats. The volume and the velocity of a clip's fades multiply with its
scene's, each over its own time: 50% and 50% play at 25%. Where In and Out
overlap, the two volumes multiply, and Velocity and Tempo use In.

Volume moves evenly in decibels, as a mixing engineer's fade does, and 0% is
silence. Volume fades are heard in live playback, Listen and the WAV export. They do not
apply to MIDI exports, nor to [MIDI devices](HARDWARE_SYNTHS.md) without an
audio input, as the line under the boxes says.

In an example scenario, a scene of 8 bars has its [Velocity](#velocity) at 80%.
In has Start at 0% and Over at 2 bars. Out has End at 50% and Over at 1 bar. The
scene fades in over 2 bars to 80%, then falls to 40% through the last bar. Open
`examples/learning/14_velocity_ramp.yml` to hear one long crescendo made with
Velocity.

The tempo changes smoothly, every 1/16. The next scene starts at its own
tempo, so set that scene's Tempo to stay at the tempo that an Out reached. In an
example scenario, a song plays at 120 BPM and a scene is 8 bars long. In has
Start at 50% and Over at 2 bars. Out has End at 75% and Over at 1 bar. The scene
starts at 60 BPM, reaches 120 after 2 bars, and slows to 90 through the last
bar. Open `examples/by_genre/electronic/minimal_techno.yml` to hear a tempo that
climbs from 126 to 132 BPM, and slows to about 100 BPM at the end.
