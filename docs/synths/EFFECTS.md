# Effects

Effects are the last thing a sound passes through, and often what makes it
sit in a song: a delay that fills the gaps in a lead line, a drive that
roughens a bass, a reverb that puts the drums in a room. llamatron has its own
set of them, from equalizers and distortion to tape, a rotating speaker and
very large reverbs, so a song can be finished without leaving the program.

Every instrument has four effect slots, the tiles FX 1 to FX 4, and its whole
sound passes through them in order. The order matters, since a drive before a
reverb distorts the dry sound and a drive after it distorts the reverb's tail
as well. The [mixers](../MIXERS.md) have the same four slots, for an effect
that several instruments should share, such as one reverb for all the drums.

![FX 1 of an instrument](../screenshots/instrument_fx.png)

A slot is empty until an effect is chosen on its tile. To change the order,
drag one slot's tile onto another, and the two change places with all their
settings.

Most effects have a **Mix**, which sets how much of the effect is heard beside
the untreated sound, and every effect has **Bypass**, for comparing
the sound with and without it while the music plays.

## Effects List

| Effect | What it does |
| --- | --- |
| [Amplifier](effects/AMPLIFIER.md) | A guitar amplifier with its speaker cabinet and a microphone, for a guitar, an organ or a synth |
| [Bitcrush](effects/BITCRUSH.md) | Makes a sound lo-fi |
| [Chorus](effects/CHORUS.md) | Thickens a sound with copies whose delays sway |
| [Cut Filter](effects/CUT_FILTER.md) | Takes away rumble under the music and treble over it, with no color of its own |
| [Drive](effects/DRIVE.md) | Distorts the sound |
| [MultiTap](effects/MULTITAP.md) | A delay with four echoes, each with its own time and level |
| [Program EQ](effects/PROGRAM_EQ.md) | A passive program equalizer, for broad tone shaping of a bass, a drum mixer or a whole mix |
| [Reverb 1](effects/REVERB1.md) | Halls, rooms and plates with a dark, slightly grainy tail |
| [Reverb 2](effects/REVERB2.md) | A dense, smooth room or plate |
| [Rotary](effects/ROTARY.md) | A rotating speaker cabinet, with a horn for the treble and a drum for the bass |
| [Shelf EQ](effects/SHELF_EQ.md) | Lifts or cuts the bass and the treble |
| [Tape](effects/TAPE.md) | A reel-to-reel tape machine |
| [Texture Space](effects/TEXTURE_SPACE.md) | An enormous space, whose tail can last for minutes, swell, climb in octaves or hold still |
| [Tilt EQ](effects/TILT_EQ.md) | Tips the whole sound brighter or darker around a center |
| [Wow & Flutter](effects/WOW_FLUTTER.md) | Bends the pitch as an unsteady tape machine does |
| [Plugin (VST3)](#plugin-vst3) | A VST3 effect installed on the computer |

The reverbs, Chorus, Rotary and Texture Space make the instrument stereo.

## Plugin (VST3)

A VST3 effect that is installed on the computer can go in any effect slot, of an
instrument or of a mixer, in place of a built-in effect, and it
then sits in the chain like any other. This works on a Mac only.

| Setting | What it does |
| --- | --- |
| Plugin | Which VST3 effect plays, from the plugins in `/Library/Audio/Plug-Ins/VST3` and `~/Library/Audio/Plug-Ins/VST3` |
| Open | Opens the plugin's own window, where its settings are changed |
| Mix | How much of the plugin is heard. It starts at 100%, since most effect plugins have a mix of their own. |

A plugin effect behaves as a
[plugin instrument](../INSTRUMENTS.md#plugin-instruments) does: what is set
in the plugin's window is saved with the set, Undo does not take those changes
back, and the plugin stays in time with the other tracks, live and in a WAV
export. If a plugin stops working, whatever passes through it falls silent
and llamatron says so.
