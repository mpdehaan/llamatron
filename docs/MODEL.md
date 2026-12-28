# Model

A set is one file that can hold several songs. The songs share patterns,
scales, generators and grooves. This page covers the settings of the
set and of each song.

## Global Tab

Click the gear in the top bar, or press `Ctrl+F`, for the settings page. Its
caption is `GLOBAL/FILE SETTINGS`. It opens on the Global tab, followed by the
[Set](#set-tab) and [Song](#song-tab) tabs.

![The Global tab of the settings page](screenshots/global.png)

The Global tab contains the settings that apply to every set. Its **Audio
Output** group chooses where the sound comes out. See
[Audio Output](#audio-output). Its **MIDI Input** group sets up a MIDI keyboard
plugged into the computer. See [MIDI Input](MIDI_INPUT.md). These settings are
saved in `~/.llamatron/settings.yml`, never in a set's file, with the size of
the type that `Ctrl++` and `Ctrl+-` choose. A change is saved at once, and Undo
does not take it back. Saving the set leaves them alone, and quitting never asks
about them.

### Audio Output

To choose where llamatron's sound comes out, such as an audio interface or
headphones:

1. Click the gear in the top bar, or press `Ctrl+F`. The settings page opens on
   its Global tab.
2. In the **Audio Output** group, set **Device** to the output. The picker lists
   the computer's sound outputs as it opens. A song that is playing stops.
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
default, and the message above the page says so. The choice stays saved: plug the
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
Global tab and changes nothing that is saved. A WAV export is the same whatever
output is chosen.

## Set Tab

The Set tab holds the set's title, description and defaults.

![The Set tab of the settings page](screenshots/set.png)

**General**

| Setting | What it does |
| --- | --- |
| Title, Author | The set's name, and who wrote it. `Bksp` clears either. |
| Description | What the set is, in any number of lines. See [Description](#description). |
| Protected | Prevents the file from being saved over. The demos are protected. Saving one offers an unprotected copy instead. It is off by default for a new set. |

**Defaults**

| Setting | What it does |
| --- | --- |
| Follow action | What happens after a clip plays live, unless the clip sets its own. The choices are "With Scene", "Next" and "Off". Exports ignore it. |
| Drum octave | The octave a new drum note goes in. |
| Octave | The octave a new note goes in. |
| Step size | How long a step is, from 1/64 to 4 whole notes, with the triplet lengths 1/48, 1/24 and 1/12. Change it for one pattern on the pattern's Details tab. |

Under the settings stand the buttons **New**, **Open…**, **Save** and
**Save As**. See [Opening and Saving](GETTING_STARTED.md#opening-and-saving).

### Description

The set and each song have a Description of any length, and its field shows
every line. Press `ENTER` on it to type in a box of several lines. OK, `ESC`
or `Tab` keeps what is typed, and Cancel leaves it as it was. `Tab` also moves
on to the next field.

### Octave Numbering

Middle C is C3, as in Live, and octaves run from -2 to 8.

## Songs

The current song is the one Arrange and Draws edit and Export exports. Its
name stands in the top bar. Click the `▾` beside it to drop down the set's
songs.

![The songs dropped down from the top bar, with + Add under them](screenshots/songs_dropdown.png)

| Key | What it does |
| --- | --- |
| `ENTER` | Makes the song current |
| `Ctrl+N`, or `ENTER` on `+ Add` | Adds a song by the name typed and makes it current |
| `N` | Renames the song |
| `Ctrl+C` | Copies the song, with its tracks, scenes and draws. A copy of `verse` is named `verse-2`, and the next copy `verse-3`. A copy of a name ending in a number counts the number up, so a copy of `main1` is named `main2`. |
| `Bksp` | Deletes the song, after asking. A set needs at least one song. |

Active song at the top of the [Song tab](#song-tab) also chooses the
current song, and its last choice, `+ New Song`, adds one.

## Song Tab

Click the song's name in the top bar, or the gear in Arrange's top left
corner. The tab shows the current song. Its box at the top has the song's
Name, Description, Genre and Subgenre, which describe it. The box under it has
the settings that change the music. The Delete button under the tab deletes
the song shown, after asking. A set needs at least one song.

![The Song tab of the settings page](screenshots/song.png)

| Setting | What it does |
| --- | --- |
| Song | The current song. Choosing another shows its settings. |
| Name | The song's name. `ENTER` renames it. |
| Description | What the song is, in any number of lines. See [Description](#description). |
| Genre, Subgenre | What kind of music the song is. [About Demos](DEMOS.md) groups the demos by genre. |
| Tempo | Beats per minute, from 20 to 999. A scene can set its own. |
| Time signature | The beats in a bar, 4/4 by default. `[` and `]` step through common ones, and `ENTER` types another, such as 7/8. It sets where bars fall on screen, in live launches and in exports, and does not move any notes. A pattern can set its own on its Details tab. |
| Grouping | How the beats of a bar gather into groups of 2 and 3, such as 2+2+3 or 3+2+2 in 7/8. By default it is the time signature's usual grouping. The pattern editor draws a heavy line at the start of each group. A pattern in the song's time signature plays the song's grouping unless it sets its own. See [Patterns](PATTERNS.md). |
| Entry size | How long a note placed on the piano roll is. By default it is `(one step)`. A pattern can set its own. |
| Scale | The song's scale. A scene or a clip can use another. Patterns that use degrees need a scale to play. `Bksp` sets none. |
| Groove | The groove every clip plays with, unless its scene or track sets another. The default, `(no groove)`, plays straight. |
| Default velocity | The velocity of a step that has none of its own, from 1 to 127. The default is 100, which leaves room above it for accents. A track can set its own. |
| Live response | When an edit is heard during playback. "next bar" is the default, "clip restart" waits for each clip to start again, and "ASAP" is immediate. A deleted scene always stops at once. |
| Default Preview Instrument | The track whose sound Listen uses for a pattern that no track plays. By default it is `(Basic)`, which uses the Basic oscillators, a MechaDrum kick or a MechaDrum kit, by the pattern's kind. A pattern needs a track of its kind here. |

## Set Files

Sets are saved as YAML, a text format that works well with version control.
The files in `examples/` show every part of it. Any setting can be left out of
a file, and its default is used.
