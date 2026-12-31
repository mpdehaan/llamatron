# Model

A set is one file that can hold several songs. The songs share patterns,
scales and grooves. This page covers the settings of the
set and of each song.

## Global Settings

Press `Ctrl+F`, or click the gear in the top bar, to open the Global window.
Press `Ctrl+F` or `ESC`, or click its X or anywhere outside it, to close it.

![The Audio tab of the Global window](screenshots/global_audio.png)

The Global window contains the settings that apply to every set. Its **Audio**
tab chooses where the sound comes out. See [Audio Output](#audio-output). On a
Mac, its **MIDI** tab sets up a MIDI keyboard plugged into the computer. See
[MIDI Input](MIDI_INPUT.md). These settings are saved in
`~/.llamatron/settings.yml`, never in a set's file, with the size of the type
that `Ctrl++` and `Ctrl+-` choose. A change is saved at once, and Undo does not
take it back. Saving the set leaves them alone, and quitting never asks about
them.

### Audio Output

To choose where llamatron's sound comes out, such as an audio interface or
headphones:

1. Press `Ctrl+F`, or click the gear in the top bar.
2. On the **Audio** tab, set **Device** to the output. The picker lists the
   computer's sound outputs as it opens. A song that is playing stops.
3. Where the device has more than two outputs, set **Outputs** to the two that
   the speakers are plugged into.
4. Press Play. Everything that llamatron plays comes out of the output chosen:
   songs, clips, Listen, the keys of a MIDI keyboard, FluidSynth and plugins.

| Setting | What it does |
| --- | --- |
| Device | The sound output that plays. By default it is `System default`, the output that the computer's own sound settings choose. A saved device that is not connected now reads `(not connected)`. |
| Outputs | Which two of the device's outputs play, such as `1 & 2` or `3 & 4`. By default they are `1 & 2`, and choosing another Device goes back to them. Saved outputs that the device does not have now read `(not connected)`. |
| Buffer | How many samples the device takes at once: `128`, `256`, `512` or `1024`. By default it is `256`. Changing it stops a song that is playing. |

A larger **Buffer** gives synths and plugins more time to work out their sound.
Choose one if you hear clicks or gaps. Keys that you play by hand then sound
later, most of all through plugins, but the tracks of a song stay in time with
each other. If the device cannot do the size you choose, it does the nearest one
that it can.

While the chosen device is not connected, llamatron plays through the system
default, and a message over the page says so. The choice stays saved: plug the
device back in, and the next Play comes out of it.

Two connected devices with the same name are listed with a number, such as
`USB Audio (1)` and `USB Audio (2)`. The numbers can swap when you unplug one of
them, so check **Device** after you plug it back in.

> [!NOTE]
> Where the device is connected but does not have the chosen outputs, nothing
> plays, so that the sound never comes out of the wrong ones. A message names the
> missing outputs. Choose others in **Outputs**.

To play through another output for one run only, start llamatron with
`--sound-output` and the output's name
([Starting llamatron](GETTING_STARTED.md#starting-llamatron)). It wins over the
Global window and changes nothing that is saved. A WAV export is the same whatever
output is chosen.

## Set Info

Click the eighth notes before the song's name in the top bar, or those in
Arrange's top left corner, to open the page of the set and its current song. Its
tabs are Set Info, Set Defaults, Song Info and Song Settings, and it opens on
Song Info.

![The Set Info tab](screenshots/set_info.png)

| Setting | What it does |
| --- | --- |
| Name, Author | The set's name, and who wrote it. `Bksp` clears either. |
| Description | What the set is, in any number of lines. See [Description](#description). |
| Protected | Prevents the file from being saved over. The demos are protected. Saving one offers an unprotected copy instead. It is off by default for a new set. |

## Set Defaults

![The Set Defaults tab](screenshots/set_defaults.png)

| Setting | What it does |
| --- | --- |
| Step size | How long a step of a new pattern is, from 1/64 to 4 whole notes, with the triplet lengths 1/48, 1/24 and 1/12. |
| Entry size | How long a note placed on the piano roll of a new pattern is. By default it is `(one step)`. |
| Drum octave | The octave a new drum note goes in. |

A new pattern copies Step size and Entry size. A change here does not change the
patterns already in the set. Change one pattern with the button
[Details](PATTERNS.md#pattern-page) on its page.

### Description

The set and each song have a Description of any length, and its field shows
every line. Press `ENTER` on it to type in a box of several lines. OK, `ESC`
or `Tab` keeps what is typed, and Cancel leaves it as it was. `Tab` also moves
on to the next field.

### Octave Numbering

Middle C is C3, as in Live, and octaves run from -2 to 8.

## Songs

The current song is the one Arrange and Draws edit and Export exports. Its
name is in the top bar. Click the name or its `▼` to open the window Songs,
which lists the set's songs with the tempo, the scale, the number of scenes and
the length of each. The current song is lighter.

![The window Songs, with + Song under the list](screenshots/songs.png)

Click a song to make it current, which closes the window. Click `del` at the end
of its row to delete it, after a question. Click `+ Song` to add one. `ESC`, the
X or a click outside closes the window.

| Key | What it does |
| --- | --- |
| `ENTER` | Makes the song current |
| `Ctrl+N`, or `ENTER` on `+ Song` | Adds a song by the name typed and makes it current |
| `N` | Renames the song |
| `Ctrl+C` | Copies the song, with its tracks, scenes and draws. A copy of `verse` is named `verse-2`, and the next copy `verse-3`. A copy of a name ending in a number counts the number up, so a copy of `main1` is named `main2`. |
| `Bksp` | Deletes the song, after asking. A set needs at least one song. |

## Song Info

Click the eighth notes in the top bar or in Arrange's top left corner. The tab
describes the current song.

![The Song Info tab](screenshots/song_info.png)

| Setting | What it does |
| --- | --- |
| Name | The song's name. `ENTER` renames it. |
| Author | Who wrote the song. `Bksp` clears it. |
| Description | What the song is, in any number of lines. See [Description](#description). |

## Song Settings

The tab beside Song Info has the settings that change the current song's music.

![The Song Settings tab](screenshots/song_settings.png)

**Timing**

| Setting | What it does |
| --- | --- |
| Tempo | Beats per minute, from 20 to 999. A scene can set its own. |
| Time signature | The beats in a bar, 4/4 by default. `[` and `]` step through common ones, and `ENTER` types another, such as 7/8. It sets where bars fall in live launches and in exports, and does not move any notes. A new pattern copies it, and a change here does not change the patterns already in the set. |
| Grouping | How the beats of a bar gather into groups of 2 and 3, such as 2+2+3 or 3+2+2 in 7/8. By default it is the time signature's usual grouping. The pattern editor draws a heavy line at the start of each group. A new pattern copies it, as it copies the time signature. See [Patterns](PATTERNS.md). |
| Groove | The groove every clip plays with, unless its scene or track sets another. The default, `(no groove)`, plays straight. |

**Notes**

| Setting | What it does |
| --- | --- |
| Scale | The song's scale. A scene or a clip can use another. Patterns that use degrees need a scale to play. `Bksp` sets none. |
| Default velocity | The velocity that a new note or hit starts with, from 1 to 127. A change here does not change the notes already in the patterns. The default is 100, which leaves room above it for accents. |

**Performance**

| Setting | What it does |
| --- | --- |
| Follow action | The [Follow action](CLIPS.md#follow-action) that a new clip starts with: "With Scene", "Next" or "Off". A change here does not change the clips already in the song. Exports ignore it. |
| Live response | When an edit is heard during playback. "next bar" is the default, "clip restart" waits for each clip to start again, and "ASAP" is immediate. A deleted scene always stops at once. |
| Default Preview Instrument | The track whose sound Listen uses for a pattern that no track plays. By default it is `(Basic)`, which uses the Basic oscillators, a MechaDrum kick or a MechaDrum kit, by the pattern's kind. A pattern needs a track of its kind here. |

## Set Files

Sets are saved as YAML, a text format that works well with version control.
The files in `examples/` show every part of it. Any setting can be left out of
a file, and its default is used.
